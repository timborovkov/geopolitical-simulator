//! Deterrence. A war between two nuclear powers climbs a visible ladder whose last
//! step ruins both. The steps are abstract game states, nothing more.
use super::super::views::name;
use super::*;

pub const NUCLEAR_TOP: i32 = 5;
/// War score at which each of the first steps is reached.
const STEPS: [i32; 3] = [25, 45, 60];
/// Days at the brink before the war goes over it.
pub const NUCLEAR_BRINK_DAYS: u32 = 28;

pub fn ladder_name(step: i32) -> &'static str {
    match step {
        1 => "Deterrence",
        2 => "Warnings",
        3 => "Alert",
        4 => "The brink",
        5.. => "Catastrophe",
        _ => "No nuclear risk",
    }
}
pub fn ladder_text(step: i32) -> &'static str {
    match step {
        1 => "Both sides can destroy each other. War score 25 brings the first warnings.",
        2 => "Open warnings. At war score 45 both sides go on alert.",
        3 => {
            "Forces on alert. Above 60 the war ends in a standoff, unless the winning side defies it."
        }
        4 => "One more step ruins both countries. Stand down, or make peace now.",
        5.. => "Nothing was won.",
        _ => "The two leaders are not both nuclear powers.",
    }
}
impl World {
    /// Climb or descend the ladder. True when deterrence has ended the war.
    pub(crate) fn step_ladder(&mut self, content: &Content, id: u64) -> bool {
        let Some(war) = self.st().war(id).cloned() else {
            return true;
        };
        let both = [&war.attacker, &war.defender]
            .iter()
            .all(|c| self.nuclear_power(content, c));
        let cornered = if war.score > 0 {
            &war.defender
        } else {
            &war.attacker
        };
        let over = war.score.abs() > STEPS[2];
        let room = self.th().rooms.get(&id).cloned().unwrap_or_default();
        let pressing = usize::from(war.score < 0);
        if over && self.nuclear_power(content, cornered) && !(both && room.defiant[pressing]) {
            self.shift_tension(25);
            self.conclude_war(content, id, None, "Nuclear standoff");
            return true;
        }
        if !both {
            return false;
        }
        let day = self.day;
        let waited = day.units() - room.ladder_since.map_or(day.units(), CampaignDay::units);
        let step = if over {
            if room.ladder >= 4 && waited >= NUCLEAR_BRINK_DAYS {
                NUCLEAR_TOP
            } else {
                4
            }
        } else {
            // Threats made outside the fighting count as well.
            (1 + STEPS[..2].iter().filter(|s| war.score.abs() >= **s).count() as i32)
                .max(self.standoff_floor(&war.attacker, &war.defender))
        };
        if step == NUCLEAR_TOP {
            self.catastrophe(content, &war);
            return true;
        }
        if step == room.ladder {
            return false;
        }
        let rising = step > room.ladder;
        let r = self.th_mut().rooms.entry(id).or_default();
        r.ladder = step;
        r.ladder_since = Some(day);
        if step == 1 && room.ladder == 0 {
            // Deterrence starts with the war itself and needs no headline.
            if !war.leads(&self.player) {
                return false;
            }
        } else if rising {
            self.shift_tension(4 * step);
        }
        let text = format!(
            "{}: {}. {}",
            if rising {
                "Nuclear ladder"
            } else {
                "The danger recedes"
            },
            ladder_name(step),
            ladder_text(step)
        );
        for side in [&war.attacker, &war.defender] {
            let own = *side == self.player;
            self.event(side, own && rising, text.clone());
        }
        if !war.leads(&self.player) {
            let player = self.player.clone();
            self.event(
                &player,
                step == 4,
                format!(
                    "World news: {} and {}: {}.",
                    name(content, &war.attacker),
                    name(content, &war.defender),
                    ladder_name(step).to_lowercase()
                ),
            );
        }
        if step == 4 {
            self.plead(content, &war);
        }
        false
    }
    /// At the brink a cornered government asks for peace at once.
    fn plead(&mut self, _content: &Content, war: &War) {
        let (losing, winning) = if war.score > 0 {
            (&war.defender, &war.attacker)
        } else {
            (&war.attacker, &war.defender)
        };
        if winning != &self.player
            || self
                .st()
                .proposals
                .iter()
                .any(|p| matches!(p.kind, ProposalKind::Peace { war: id, .. } if id == war.id))
        {
            return;
        }
        let expires = CampaignDay::new(self.day.units() + NUCLEAR_BRINK_DAYS);
        let state = self.st_mut();
        let id = state.allocate();
        state.proposals.push(Proposal {
            id,
            from: losing.clone(),
            kind: ProposalKind::Peace {
                war: war.id,
                terms: PeaceTerms::White,
            },
            expires,
        });
    }
    fn catastrophe(&mut self, content: &Content, war: &War) {
        self.nuclear_exchange_of_war(content, war);
        for id in [&war.attacker, &war.defender] {
            self.nation_mut(id).exhaustion = 100;
        }
        self.conclude_war(content, war.id, None, CATASTROPHE);
    }
    /// Stores, courses and formations of a country that has been broken.
    pub(crate) fn ruin_command(&mut self, id: &CountryId) {
        let command = self.command_mut(id);
        command.equipment = 0;
        command.fuel = 0;
        command.course = None;
        for f in &mut command.formations {
            f.organisation = 5;
        }
    }
}
pub(crate) const CATASTROPHE: &str = "Nuclear catastrophe";
