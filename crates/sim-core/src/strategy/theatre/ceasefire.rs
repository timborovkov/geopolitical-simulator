//! Ceasefires: the guns stop until a date, the fronts freeze, and both sides decide
//! whether to talk, renew or shoot. A long one hardens into an armistice: no war, no
//! peace, and a border where things happen.
use super::super::views::name;
use super::*;

pub const CEASEFIRE_DAYS: u32 = 120;
/// Silence this long turns the front line into a border.
pub const ARMISTICE_DAYS: u32 = 360;
/// Points a demand of the world council adds to the reasons for a halt.
const COUNCIL_WORD: i32 = 8;
/// An armistice protects less than a peace.
const ARMISTICE_TRUCE: u32 = 365;
/// Days before the end when somebody has to decide.
pub const RENEWAL_NOTICE: u32 = 20;
/// Years after which even a frozen conflict is forgotten.
const FROZEN_YEARS: u32 = 20;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ceasefire {
    pub since: CampaignDay,
    pub until: CampaignDay,
    /// Demanded by the world council rather than agreed.
    #[serde(default)]
    pub ordered: bool,
    /// Attacker's side, then defender's.
    pub violations: [i32; 2],
    /// The last thing that went wrong, for the war screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<(CampaignDay, String)>,
}
/// A war that stopped without a peace.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrozenConflict {
    pub a: CountryId,
    pub b: CountryId,
    pub since: CampaignDay,
    /// War score of `a` when the line froze.
    pub score: i32,
}
impl FrozenConflict {
    pub fn other(&self, id: &CountryId) -> &CountryId {
        if &self.a == id { &self.b } else { &self.a }
    }
}

impl World {
    pub fn ceasefire(&self, war: u64) -> Option<&Ceasefire> {
        self.strategy.as_ref()?.theatre.ceasefires.get(&war)
    }
    pub fn frozen_between(&self, a: &CountryId, b: &CountryId) -> Option<&FrozenConflict> {
        self.strategy
            .as_ref()?
            .theatre
            .frozen
            .iter()
            .find(|f| (&f.a == a && &f.b == b) || (&f.a == b && &f.b == a))
    }
    /// Orders that make no sense while the guns are silent.
    pub(crate) fn guns_silent(&self, war: u64) -> Result<(), String> {
        self.ceasefire(war).map_or(Ok(()), |c| {
            Err(format!("A ceasefire holds until {}.", spelled(c.until)))
        })
    }
    /// How far a cabinet leans towards peace or towards fighting on: partly its character
    /// in this war, partly who has its ear this quarter. Differs from campaign to campaign.
    pub(super) fn cabinet_mood(&self, war: &War, id: &CountryId) -> i32 {
        let lean = |key: String| {
            let h =
                crate::stable_hash(format!("{}:{}:{}:{key}", self.seed, war.id, id.0).as_bytes());
            ((h >> 33) % 21) as i32 - 10
        };
        lean("peace".into()) / 2 + lean(format!("quarter:{}", self.day.units() / 90)) / 3
    }
    /// How the other leader sees a halt, or a longer one.
    pub fn ceasefire_acceptance(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
    ) -> Acceptance {
        let other = war.opponent(from);
        let mut a = Acceptance::default();
        let theirs = war.score_for(other);
        a.add("Ground they could still win", -14);
        a.add("Their military position", -theirs / 2);
        a.add("Their war exhaustion", self.nation(other).exhaustion / 2);
        a.reasons.extend(self.war_will(content, war, other).reasons);
        let room = self.th().rooms.get(&war.id);
        if room.is_some_and(|r| r.ladder >= 3) {
            a.add("Fear of a nuclear war", 25);
        }
        if let Some(c) = self.ceasefire(war.id) {
            a.add("The guns are already silent", 12);
            let side = usize::from(&war.attacker != from);
            a.add("Your violations", -7 * c.violations[side]);
        }
        a
    }
    /// Does a belligerent stop because the world council asks?
    pub(in crate::strategy) fn heeds_the_council(
        &self,
        content: &Content,
        war: &War,
        id: &CountryId,
    ) -> bool {
        let answer = self.ceasefire_acceptance(content, war, war.opponent(id));
        answer.score() + COUNCIL_WORD >= 0
    }
    pub(super) fn ceasefire_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        war: u64,
        q: &mut Quote,
    ) -> Result<(), String> {
        let (w, _) = self.war_side(actor, war)?;
        if !w.leads(actor) {
            return Err("Only the leading belligerents can negotiate.".into());
        }
        let other = w.opponent(actor);
        let them = name(content, other);
        let standing = self.ceasefire(war);
        if let Some(c) = standing
            && c.until.units() > self.day.units() + RENEWAL_NOTICE + 10
        {
            return Err(format!(
                "The ceasefire holds until {}. Renewal is discussed in its last month.",
                spelled(c.until)
            ));
        }
        if standing.is_none()
            && let Some(until) = self
                .st()
                .relation(actor, other)
                .and_then(|r| r.cooldown_until)
                .filter(|d| *d > self.day)
        {
            return Err(format!("{them} is not talking until {}.", spelled(until)));
        }
        if other == &self.player && self.th().offers.iter().any(|o| o.war == war) {
            return Err("Terms are already on the table.".into());
        }
        q.lines = vec![
            if standing.is_some() {
                format!("The guns stay silent for another {CEASEFIRE_DAYS} days")
            } else {
                format!("The guns fall silent for {CEASEFIRE_DAYS} days and every front freezes")
            },
            "Talks are easier meanwhile, and both armies recover".into(),
            format!("After {ARMISTICE_DAYS} days it hardens into an armistice without a peace"),
        ];
        if other != &self.player {
            let answer = self.ceasefire_acceptance(content, w, actor);
            q.lines.push(if answer.accepted() {
                format!("{them} would agree")
            } else {
                format!("{them} would refuse and close talks for 30 days")
            });
            q.acceptance = Some(answer);
        }
        Ok(())
    }
    pub(super) fn propose_ceasefire(
        &mut self,
        content: &Content,
        id: &CountryId,
        war: u64,
        answer: Option<&Acceptance>,
    ) {
        let Some(w) = self.st().war(war).cloned() else {
            return;
        };
        let other = w.opponent(id).clone();
        let (me, them) = (name(content, id), name(content, &other));
        if other == self.player {
            let expires = self
                .ceasefire(war)
                .map_or(CampaignDay::new(self.day.units() + PROPOSAL_DAYS), |c| {
                    c.until
                });
            let offer = self.st_mut().allocate();
            self.th_mut().offers.push(Settlement {
                id: offer,
                war,
                from: id.clone(),
                demands: vec![],
                concessions: vec![],
                expires,
                kind: SettlementKind::Ceasefire,
            });
            self.event(id, false, format!("A ceasefire is offered to {them}."));
            self.event(
                &other,
                true,
                format!("{me} proposes a ceasefire. Answer by {}.", spelled(expires)),
            );
        } else if answer.is_some_and(Acceptance::accepted) {
            self.silence_guns(content, war, false);
        } else {
            self.set_cooldown(id, &other, 30);
            self.event(id, false, format!("{them} refuses to stop the fighting."));
        }
    }
    /// Begin a ceasefire, or add another term to one.
    pub(crate) fn silence_guns(&mut self, content: &Content, war: u64, ordered: bool) {
        let Some(w) = self.st().war(war).cloned() else {
            return;
        };
        let day = self.day;
        let mut renewed = false;
        let entry = self
            .th_mut()
            .ceasefires
            .entry(war)
            .and_modify(|c| {
                c.until = CampaignDay::new(c.until.units() + CEASEFIRE_DAYS);
                renewed = true;
            })
            .or_insert(Ceasefire {
                since: day,
                until: CampaignDay::new(day.units() + CEASEFIRE_DAYS),
                ordered,
                violations: [0, 0],
                last: None,
            });
        let until = entry.until;
        let offers = &mut self.th_mut().offers;
        offers.retain(|o| o.war != war || o.kind != SettlementKind::Ceasefire);
        self.st_mut()
            .relation_mut(&w.attacker, &w.defender)
            .cooldown_until = None;
        if !renewed {
            self.shift_tension(-3);
        }
        let (a, b) = (name(content, &w.attacker), name(content, &w.defender));
        let text = match (renewed, ordered) {
            (true, _) => format!(
                "{a} and {b} extend their ceasefire until {}.",
                spelled(until)
            ),
            (_, true) => format!(
                "The world council stops the war between {a} and {b}: a ceasefire holds until {}.",
                spelled(until)
            ),
            _ => format!(
                "The guns fall silent between {a} and {b}. The ceasefire holds until {}.",
                spelled(until)
            ),
        };
        let involved: Vec<&CountryId> = w.attackers.iter().chain(&w.defenders).collect();
        self.world_news(&involved, &text);
    }
    /// Open fire on purpose, or let a violation grow into war again.
    pub(super) fn end_ceasefire(&mut self, content: &Content, war: u64, blame: Option<usize>) {
        if self.th_mut().ceasefires.remove(&war).is_none() {
            return;
        }
        let Some(w) = self.st().war(war).cloned() else {
            return;
        };
        self.th_mut()
            .offers
            .retain(|o| o.war != war || o.kind != SettlementKind::Ceasefire);
        self.shift_tension(3);
        let sides = [&w.attacker, &w.defender];
        let text = match blame {
            Some(side) => {
                let (guilty, victim) = (sides[side], sides[1 - side]);
                let them = name(content, victim);
                self.add_infamy(guilty, 6, &format!("Broke a ceasefire with {them}"));
                self.shift_world_trust(guilty, victim, -5);
                self.shift_trust(victim, guilty, -15);
                self.add_ground(
                    content,
                    victim,
                    guilty,
                    GroundKind::BrokenCeasefire,
                    None,
                    40,
                );
                format!(
                    "{} breaks the ceasefire. The war with {them} goes on.",
                    name(content, guilty)
                )
            }
            None => format!(
                "The ceasefire between {} and {} runs out, and the war goes on.",
                name(content, sides[0]),
                name(content, sides[1])
            ),
        };
        let involved: Vec<&CountryId> = w.attackers.iter().chain(&w.defenders).collect();
        self.world_news(&involved, &text);
    }
    /// A day without battles. True while the ceasefire holds.
    pub(crate) fn step_ceasefire(&mut self, content: &Content, war: u64) -> bool {
        let Some(c) = self.ceasefire(war).cloned() else {
            return false;
        };
        let Some(w) = self.st().war(war).cloned() else {
            self.th_mut().ceasefires.remove(&war);
            return false;
        };
        let age = self.day.units().saturating_sub(c.since.units());
        if age >= ARMISTICE_DAYS {
            self.freeze_war(content, war, "Armistice");
            return true;
        }
        if c.until <= self.day {
            let willing = |w: &War, from: &CountryId| {
                w.opponent(from) != &self.player
                    && self.ceasefire_acceptance(content, w, from).accepted()
            };
            if willing(&w, &w.attacker) && willing(&w, &w.defender) {
                self.silence_guns(content, war, false);
                return true;
            }
            self.end_ceasefire(content, war, None);
            return false;
        }
        if age > 0 && age.is_multiple_of(30) {
            for id in w.attackers.iter().chain(&w.defenders) {
                let n = self.nation_mut(id);
                n.exhaustion = (n.exhaustion - 2).max(0);
            }
        }
        if age > 0 && age.is_multiple_of(7) && !self.violation(content, &w) {
            return false;
        }
        true
    }
    /// One uneasy week on the line. False when it ends the ceasefire.
    fn violation(&mut self, content: &Content, w: &War) -> bool {
        let will = |id: &CountryId| self.assertiveness(content, id) + 10;
        let (x, y) = (will(&w.attacker), will(&w.defender));
        let past = self
            .ceasefire(w.id)
            .map_or(0, |c| c.violations.iter().sum::<i32>());
        if self.roll(&format!("truce:{}", w.id), 1000) >= 20 + (x + y) / 4 {
            return true;
        }
        let side = usize::from(self.roll(&format!("truce:{}:who", w.id), x + y) >= x);
        let killed = 5 + i64::from(self.roll(&format!("truce:{}:lost", w.id), 90));
        let sides = [&w.attacker, &w.defender];
        let (guilty, victim) = (sides[side], sides[1 - side]);
        let text = format!(
            "{} fires across the ceasefire line at {}: {killed} dead.",
            name(content, guilty),
            name(content, victim)
        );
        let day = self.day;
        if let Some(c) = self.th_mut().ceasefires.get_mut(&w.id) {
            c.violations[side] += 1;
            c.last = Some((day, text.clone()));
        }
        if let Some(x) = self.st_mut().wars.iter_mut().find(|x| x.id == w.id) {
            if side == 0 {
                x.defender_losses += killed;
            } else {
                x.attacker_losses += killed;
            }
        }
        self.add_ground(
            content,
            victim,
            guilty,
            GroundKind::BrokenCeasefire,
            None,
            12,
        );
        self.world_news(&[guilty, victim], &text);
        if self.roll(&format!("truce:{}:holds", w.id), 100) < 6 + 9 * past {
            self.end_ceasefire(content, w.id, Some(side));
            return false;
        }
        true
    }
    /// The war stops where it stands, without a peace.
    pub(crate) fn freeze_war(&mut self, content: &Content, war: u64, manner: &str) {
        let Some(w) = self.st().war(war).cloned() else {
            return;
        };
        self.settle_war(content, war, &Verdict::default(), manner);
        let day = self.day;
        let until = CampaignDay::new(day.units() + ARMISTICE_TRUCE);
        self.st_mut()
            .relation_mut(&w.attacker, &w.defender)
            .truce_until = Some(until);
        self.th_mut().frozen.push(FrozenConflict {
            a: w.attacker.clone(),
            b: w.defender.clone(),
            since: day,
            score: w.score,
        });
    }
    /// How the other government sees a formal peace after an armistice.
    pub fn final_peace_acceptance(&self, from: &CountryId, to: &CountryId) -> Acceptance {
        let mut a = Acceptance::default();
        let Some(f) = self.frozen_between(from, to) else {
            return a;
        };
        let years = (self.day.units().saturating_sub(f.since.units()) / 365) as i32;
        a.add("Admitting that the line is final", -20);
        a.add("Opinion of you", self.st().opinion(from, to) / 2);
        a.add("Years of quiet", (4 * years).min(40));
        a.add("Their trust in your word", self.trust(to, from) / 6);
        for (province, loser) in self.frozen_ground(from, to) {
            let name = province_profile(&province).map_or("", |p| p.name.as_str());
            let price = Self::province_price(&province) / 2;
            let (label, v) = if &loser == to {
                (format!("Giving up {name}"), -price)
            } else {
                (format!("Keeping {name}"), price)
            };
            a.add(label, v);
        }
        a
    }
    pub(super) fn final_peace_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        with: &CountryId,
        q: &mut Quote,
    ) -> Result<(), String> {
        let them = name(content, with);
        self.frozen_between(actor, with)
            .ok_or_else(|| format!("There is no unfinished war with {them}."))?;
        if let Some(until) = self
            .st()
            .relation(actor, with)
            .and_then(|r| r.cooldown_until)
            .filter(|d| *d > self.day)
        {
            return Err(format!("{them} is not talking until {}.", spelled(until)));
        }
        q.influence = 15;
        q.lines = vec![
            format!("The war with {them} ends for good, on today's lines"),
            "+15 opinion, +4 prestige each, and no more clashes over it".into(),
        ];
        for (province, loser) in self.frozen_ground(actor, with) {
            let place = self.province_name(content, &province);
            q.lines.push(if &loser == actor {
                format!("You give up {place} for good")
            } else {
                format!("{place} becomes yours")
            });
        }
        q.acceptance = Some(self.final_peace_acceptance(actor, with));
        Ok(())
    }
    pub(super) fn sign_final_peace(&mut self, content: &Content, a: &CountryId, b: &CountryId) {
        for (province, loser) in self.frozen_ground(a, b) {
            let taker = if &loser == a { b } else { a };
            self.cede_province(content, taker, &loser, &province);
        }
        self.th_mut()
            .frozen
            .retain(|f| !((&f.a == a && &f.b == b) || (&f.a == b && &f.b == a)));
        self.incident(a, b, "A peace treaty at last", 15);
        for id in [a, b] {
            self.nation_mut(id).gain_prestige(4);
        }
        self.shift_tension(-3);
        self.world_news(
            &[a, b],
            &format!(
                "{} and {} sign a peace treaty years after the guns fell silent.",
                name(content, a),
                name(content, b)
            ),
        );
    }
    pub(super) fn settle_frozen(&mut self, content: &Content) {
        let day = self.day.units();
        self.th_mut()
            .frozen
            .retain(|f| day - f.since.units() < FROZEN_YEARS * 365);
        let pairs: Vec<FrozenConflict> = self.th().frozen.clone();
        for f in pairs {
            for (x, y) in [(&f.a, &f.b), (&f.b, &f.a)] {
                if x != &self.player
                    && self.frozen_between(x, y).is_some()
                    && self.st().opinion(x, y) > -15
                    && y != &self.player
                    && self.final_peace_acceptance(x, y).accepted()
                    && self.ai_chance(x, "final peace", 12)
                {
                    self.ai_order(
                        content,
                        x,
                        StrategyAction::Theatre(TheatreOrder::SignPeace { with: y.clone() }),
                    );
                }
            }
        }
    }
    pub(super) fn ceasefires_valid(&self) -> bool {
        let state = self.st();
        let known = |id: &CountryId| state.nations.contains_key(id);
        state.theatre.ceasefires.iter().all(|(war, c)| {
            state.war(*war).is_some()
                && c.since < c.until
                && c.violations.iter().all(|v| (0..=60).contains(v))
        }) && state
            .theatre
            .frozen
            .iter()
            .all(|f| known(&f.a) && known(&f.b) && f.a != f.b && f.score.abs() <= 100)
    }
}
