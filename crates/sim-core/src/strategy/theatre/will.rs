//! Why a government goes on with a war or wants out of it. There is no clock: a war
//! lasts as long as the reasons to fight outweigh the dead, the bill and the people at
//! home, and those differ for every belligerent.
use super::super::views::name;
use super::*;

/// Battles looked at to say whether a front still moves.
const RECENT_BATTLES: usize = 16;
/// Chance in percent that a mediator finds an ear in a given quarter.
const MEDIATION: u64 = 30;

impl World {
    fn citizens(&self, id: &CountryId) -> i64 {
        self.population_of(&id.0).people.max(500_000)
    }
    /// Reasons of one government: above zero for peace, below for fighting on.
    pub fn war_will(&self, content: &Content, war: &War, id: &CountryId) -> Acceptance {
        let mut a = Acceptance::default();
        let Some(attacks) = war.side(id) else {
            return a;
        };
        let enemy = if attacks {
            &war.defender
        } else {
            &war.attacker
        };
        let friend = war.leader_of(id);
        let leads = war.leads(id);
        let rules = content.strategy.as_ref();
        let borders = |x: &CountryId, y: &CountryId| rules.is_some_and(|r| r.adjacent(x, y));

        // The price.
        let dead = if attacks {
            war.attacker_losses
        } else {
            war.defender_losses
        };
        let bled = (dead * 1_000_000 / self.citizens(friend)).max(0).isqrt() as i32 / 5;
        let bled = bled.min(18);
        a.add("Their dead", if leads { bled } else { bled / 2 });
        let cash = self.countries[id].available_cash().0;
        a.add(
            "What the war costs them",
            if self.in_default(id) {
                9
            } else if cash <= 0 {
                6
            } else {
                3 * i32::from(self.cash_reserve(content, id, 100) < 0)
            },
        );
        // A free press brings the war home. Elsewhere only a hated government feels it.
        let approval = self.countries[id].approval;
        if self.press_free(id) {
            a.add("Opinion at home", ((50 - approval) / 4).clamp(-6, 10));
        } else {
            a.add("Unrest at home", ((30 - approval) / 5).clamp(0, 6));
        }
        let rebels = (self.st().rebels.risings.iter())
            .filter(|r| r.country == id.0 && r.armed())
            .map(|r| r.strength)
            .max();
        a.add(
            "Rebels at home tie down the army",
            rebels.map_or(0, |s| 3 + s / 20),
        );

        // What it means to them.
        let beset = !attacks && leads;
        a.add(
            "What is at stake for them",
            match (beset, war.goal) {
                (true, WarGoal::Client) => -16,
                (true, _) => -12,
                (false, WarGoal::Client) if leads => -6,
                _ => 0,
            },
        );
        if leads && borders(id, enemy) {
            a.add("The enemy is their neighbour", -5);
        } else if !leads && (borders(id, friend) || borders(id, enemy)) {
            a.add("The war is next door", -7);
        } else {
            a.add("A war far from home", 8);
        }
        let ground = &self.th().ground;
        let ours = |c: &CountryId| war.side(c) == Some(attacks);
        let held = ground.values().filter(|h| h.war == war.id);
        let (mut taken, mut lost) = (0, 0);
        for h in held {
            if &h.by == id {
                taken += 1;
            } else if beset && !ours(&h.by) {
                lost += 1;
            }
        }
        a.add("Land they hold", -(5 * taken).min(15));
        a.add("Their own land in enemy hands", -(4 * lost).min(12));
        a.add(
            "How they see the enemy",
            (self.st().opinion(id, enemy) / 10).clamp(-9, 6),
        );

        // How it goes.
        let recent = war.battles.iter().rev().take(RECENT_BATTLES);
        let (mut sum, mut low, mut high, mut count) = (0, 0, 0, 0);
        for b in recent {
            sum += if attacks { b.change } else { -b.change };
            (low, high, count) = (low.min(sum), high.max(sum), count + 1);
        }
        if count >= RECENT_BATTLES && high - low <= 12 {
            a.add("Neither side gets forward", 7);
        } else {
            a.add("The latest battles", (-sum / 2).clamp(-10, 10));
        }

        let beaten = -war.score_for(id) - 50;
        a.add("Defeat is in sight", (beaten * 2 / 3).clamp(0, 30));

        // Friends, mediators and the person in charge.
        if leads {
            let beside = war.partners_of(id).count() as i32;
            a.add("Partners fight beside them", -(5 * beside).min(15));
        } else {
            a.add(
                "Their word to a partner",
                -(self.st().opinion(id, friend) / 5).clamp(0, 12),
            );
        }
        let arms = self.armourers(war, id).count() as i32;
        a.add("Arms and money from friends", -(4 * arms).min(8));
        if let Some(by) = self.war_mediator(war) {
            a.add(format!("{} mediates", name(content, by)), 9);
        }
        a.add(
            "Their leader's temper",
            ((22 - self.assertiveness(content, id)) / 4).clamp(-7, 5),
        );
        let office = self.polity(id).office_since;
        a.add(
            "A new government did not start this war",
            6 * i32::from(office > war.started && leads),
        );
        a.add("Opinions in their cabinet", self.cabinet_mood(war, id));
        a
    }
    /// Allies outside the war who can afford to arm a belligerent.
    fn armourers<'a>(
        &'a self,
        war: &'a War,
        id: &'a CountryId,
    ) -> impl Iterator<Item = &'a CountryId> {
        let size = self.nation(id).army;
        self.st().relations.iter().filter_map(move |r| {
            let friend = if &r.a == id {
                &r.b
            } else if &r.b == id {
                &r.a
            } else {
                return None;
            };
            let close = r.opinion >= 30 && r.pacts.contains(&Pact::Alliance);
            (close
                && war.side(friend).is_none()
                && !self.in_default(friend)
                && self.st().nations.get(friend)?.army > size)
                .then_some(friend)
        })
    }
    /// A government that both leaders trust, in the quarters when it tries.
    pub fn war_mediator(&self, war: &War) -> Option<&CountryId> {
        let key = format!("{}:mediate:{}:{}", self.seed, war.id, self.day.units() / 90);
        if (crate::stable_hash(key.as_bytes()) >> 33) % 100 >= MEDIATION {
            return None;
        }
        let state = self.st();
        (state.nations.iter())
            .filter(|(id, _)| war.side(id).is_none())
            .filter(|(id, _)| {
                state.opinion(id, &war.attacker) >= 15 && state.opinion(id, &war.defender) >= 15
            })
            .max_by_key(|(id, n)| (n.prestige, std::cmp::Reverse(*id)))
            .map(|(id, _)| id)
    }
    /// A partner that would rather carry on alone than go home with its leader.
    fn heir_to_the_war(
        &self,
        content: &Content,
        war: &War,
        leader: &CountryId,
    ) -> Option<CountryId> {
        let enemy = war.opponent(leader);
        war.partners_of(leader)
            .filter(|p| *p != &self.player && self.nation(p).overlord.as_ref() != Some(leader))
            .filter(|p| {
                self.th().fronts_of(war.id).any(|f| {
                    f.kind == FrontKind::Land && f.sides.contains(p) && f.sides.contains(enemy)
                })
            })
            .map(|p| {
                let will = self.war_will(content, war, p).score() + self.nation(p).exhaustion / 3;
                (will, p)
            })
            .min()
            .filter(|(will, _)| *will <= 0)
            .map(|(_, p)| p.clone())
    }
    /// The leader of a side goes home while a partner fights on in its place. False when
    /// nobody wants to, or when the other side would not let the leader go.
    pub(super) fn leave_the_lead(
        &mut self,
        content: &Content,
        war: u64,
        leader: &CountryId,
    ) -> bool {
        let Some(old) = self.st().war(war).cloned() else {
            return false;
        };
        let enemy = old.opponent(leader).clone();
        if leader == &self.player {
            return false;
        }
        let Some(heir) = self.heir_to_the_war(content, &old, leader) else {
            return false;
        };
        let mut new = old.clone();
        let (first, list) = if &old.attacker == leader {
            (&mut new.attacker, &mut new.attackers)
        } else {
            (&mut new.defender, &mut new.defenders)
        };
        *first = heir.clone();
        list.sort_by_key(|c| c != &heir);
        if enemy != self.player
            && !self
                .separate_acceptance(content, &new, leader, &enemy)
                .accepted()
        {
            return false;
        }
        let live = self.st_mut().wars.iter_mut().find(|w| w.id == war);
        *live.expect("war") = new.clone();
        let theatre = self.th_mut();
        for o in theatre.old_wars.iter_mut().filter(|o| o.war == war) {
            (o.attacker, o.defender) = (new.attacker.clone(), new.defender.clone());
        }
        for f in theatre.fronts.iter_mut().filter(|f| f.war == war) {
            f.primary = f.sides.contains(&heir) && f.sides.contains(&enemy);
        }
        theatre.offers.retain(|o| o.war != war);
        self.event(
            &heir,
            false,
            format!(
                "{} is tired of the war. {} now leads it.",
                name(content, leader),
                name(content, &heir)
            ),
        );
        self.order(
            content,
            leader,
            TheatreOrder::SeparatePeace { war, with: enemy },
        );
        true
    }
    /// Points of exhaustion one week of this war costs a member of a side. It follows the
    /// dead, the money and the distance, not the calendar.
    pub(super) fn weekly_strain(
        &self,
        war: &War,
        side: usize,
        id: &CountryId,
        behind: bool,
    ) -> i32 {
        let from = self.day.units().saturating_sub(7);
        let dead: i64 = (war.battles.iter().rev())
            .take_while(|b| b.day.units() > from)
            .map(|b| [b.attacker_losses, b.defender_losses][side])
            .sum();
        let leader = [&war.attacker, &war.defender][side];
        let share = (dead * 1_000_000 / self.citizens(leader)).isqrt() as i32;
        let mut chance = 8 + (6 * share).min(90);
        if !war.leads(id) {
            chance /= 2;
        }
        if self.countries[id].available_cash().0 <= 0 {
            chance += 10;
        }
        if self.press_free(id) {
            chance += 8;
        }
        if behind {
            chance += 15;
        }
        chance / 100
            + i32::from(self.roll(&format!("strain:{}:{}", war.id, id.0), 100) < chance % 100)
    }
}
