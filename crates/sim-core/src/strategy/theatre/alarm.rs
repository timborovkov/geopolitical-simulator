//! Alarm: how frightened each government is of each other one, and why.
//!
//! Infamy is a name for breaking rules and the whole world hears of it. Alarm is about
//! who takes what, and only those who live nearby, have interests there or stood by the
//! victim feel it. Where both speak against a power, only the louder one counts.
//! Severity, shares and thresholds are authored game values.
use super::super::views::{name, target_name};
use super::*;

/// Alarm at which a government looks for partners against the power it fears.
pub const ALARM_ACTS: i32 = 35;
/// Below this nobody mentions it.
pub const ALARM_NOTED: i32 = 10;
pub const GUARANTEE_DAYS: u32 = 1825;
pub const MAX_GUARANTEES: usize = 2;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Alarm {
    pub level: i32,
    /// What caused it, newest last.
    pub notes: Vec<InfamyNote>,
}
/// What one act would do, or has done, to one onlooker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlarmShare {
    pub observer: CountryId,
    pub now: i32,
    pub rise: i32,
    /// Shares of the shock, in percent.
    pub reasons: Vec<(String, i32)>,
}
/// A public promise to answer an attack on a regional state, whoever makes it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Guarantee {
    pub guarantor: CountryId,
    pub state: String,
    pub until: CampaignDay,
}

pub(crate) fn invasion_alarm(weight: i32, justified: bool) -> i32 {
    if justified {
        7 + weight * 3 / 2
    } else {
        11 + weight * 2
    }
}
pub(crate) fn annexation_alarm(weight: i32) -> i32 {
    11 + weight * 5 / 2
}
/// Alarm at the attack itself; what is taken in the end counts separately.
pub(crate) fn attack_alarm(weight: i32) -> i32 {
    14 - weight / 5
}

impl World {
    /// How frightened `observer` is of `subject`, 0 through 100.
    pub fn alarm(&self, observer: &CountryId, subject: &CountryId) -> i32 {
        self.alarm_record(observer, subject).map_or(0, |a| a.level)
    }
    pub fn alarm_record(&self, observer: &CountryId, subject: &CountryId) -> Option<&Alarm> {
        self.strategy
            .as_ref()?
            .theatre
            .alarm
            .get(observer)?
            .get(subject)
    }
    /// Everybody with something to fear from a power, most frightened first.
    pub fn alarmed_by(&self, subject: &CountryId) -> Vec<(CountryId, i32)> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let mut all: Vec<_> = state
            .theatre
            .alarm
            .iter()
            .filter_map(|(o, by)| Some((o.clone(), by.get(subject)?.level)))
            .filter(|(_, v)| *v >= ALARM_NOTED)
            .collect();
        all.sort_by_key(|(id, v)| (-v, id.clone()));
        all
    }
    /// How an act of `actor` against a power or a regional state is seen, one by one.
    pub fn alarm_spread(
        &self,
        content: &Content,
        actor: &CountryId,
        place: &str,
        severity: i32,
    ) -> Vec<AlarmShare> {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return vec![];
        };
        let victim = CountryId(place.into());
        let major = state.nations.contains_key(&victim);
        let (them, here) = (name(content, actor), target_name(content, place));
        let mut shares = vec![];
        for id in state.nations.keys().filter(|id| *id != actor) {
            let mut reasons: Vec<(String, i32)> = vec![];
            let mut add = |label: String, v: i32| {
                if v != 0 {
                    reasons.push((label, v));
                }
            };
            add("Everybody takes note".into(), 15);
            if id == &victim {
                add("It is happening to them".into(), 85);
            } else if if major {
                rules.adjacent(id, &victim)
            } else {
                by_land(id, place)
            } {
                add(format!("Next door to {here}"), 40);
            } else if major && rules.neighbourhood(id, &victim) {
                add(format!("The same part of the world as {here}"), 20);
            }
            let interest = interest_in(id, place);
            add(format!("Interests in {here}"), 13 * interest);
            if id != &victim && rules.adjacent(id, actor) {
                add(format!("{them} is a neighbour"), 25);
            }
            if major && id != &victim {
                if state.has_pact(id, &victim, Pact::Alliance) {
                    add(format!("Allied to {here}"), 35);
                } else if state.statecraft.share_org(id, &victim) {
                    add(format!("Partner of {here}"), 25);
                } else if state.opinion(id, &victim) >= 25 {
                    add(format!("A friend of {here}"), 15);
                }
            }
            let sphere = state.minors.get(place).and_then(|m| m.sphere.as_ref());
            if sphere == Some(id) {
                add(format!("{here} is in their sphere"), 50);
            }
            let sum: i32 = reasons.iter().map(|r| r.1).sum();
            let calm = if state.nations[id].overlord.as_ref() == Some(actor) {
                80
            } else if state.has_pact(id, actor, Pact::Alliance) {
                65
            } else if state.statecraft.share_org(id, actor) || state.opinion(id, actor) >= 40 {
                40
            } else {
                0
            };
            if calm > 0 {
                reasons.push((format!("On good terms with {them}"), -sum * calm / 100));
            }
            let total: i32 = reasons.iter().map(|r| r.1).sum();
            let now = self.alarm(id, actor);
            let rise = (severity * total / 100).clamp(0, 100 - now);
            if rise > 0 {
                shares.push(AlarmShare {
                    observer: id.clone(),
                    now,
                    rise,
                    reasons,
                });
            }
        }
        shares.sort_by_key(|s| (-s.rise, s.observer.clone()));
        shares
    }
    pub(crate) fn raise_alarm(
        &mut self,
        content: &Content,
        actor: &CountryId,
        place: &str,
        severity: i32,
        reason: &str,
    ) {
        if severity <= 0 {
            return;
        }
        let day = self.day;
        for share in self.alarm_spread(content, actor, place, severity) {
            let a = self
                .th_mut()
                .alarm
                .entry(share.observer)
                .or_default()
                .entry(actor.clone())
                .or_default();
            a.level += share.rise;
            match a.notes.iter_mut().find(|n| n.reason == reason) {
                Some(n) => (n.day, n.amount) = (day, n.amount + share.rise),
                None => a.notes.push(InfamyNote {
                    day,
                    amount: share.rise,
                    reason: reason.into(),
                }),
            }
            if a.notes.len() > 5 {
                a.notes.remove(0);
            }
        }
    }
    /// What declaring war with this case would do to everybody's nerves.
    pub fn attack_alarm_forecast(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        case: &WarCase,
    ) -> Vec<AlarmShare> {
        let severity = self.assault_alarm(content, target, case.weight);
        self.alarm_spread(content, actor, &target.0, severity)
    }
    /// Who would be frightened most, as one line for a quote.
    pub(crate) fn alarm_line(
        &self,
        content: &Content,
        actor: &CountryId,
        place: &str,
        severity: i32,
    ) -> Option<String> {
        let shares = self.alarm_spread(content, actor, place, severity);
        let loud: Vec<String> = shares
            .iter()
            .filter(|s| s.rise >= 5 && s.observer.0 != place)
            .take(3)
            .map(|s| format!("{} +{}", name(content, &s.observer), s.rise))
            .collect();
        if loud.is_empty() {
            return None;
        }
        let near = shares
            .iter()
            .filter(|s| s.now < ALARM_ACTS && s.now + s.rise >= ALARM_ACTS)
            .count();
        let turn = if near > 0 {
            format!("; {near} would start looking for partners against you")
        } else {
            String::new()
        };
        Some(format!("Alarm: {}{turn}", loud.join(", ")))
    }
    /// How alarm colours one relationship. Infamy speaks through its own reason, and
    /// the louder of the two is the only one that counts.
    pub(crate) fn alarm_chill(&self, a: &CountryId, b: &CountryId, dread: i32) -> i32 {
        let fear = (self.alarm(a, b) + self.alarm(b, a)) / 4;
        (fear - dread).clamp(0, 22)
    }
    /// Fear wears off slowly, and more slowly while soldiers stand where they should not.
    pub(super) fn settle_alarm(&mut self, content: &Content, ids: &[CountryId]) {
        let live: std::collections::BTreeSet<CountryId> = self
            .th()
            .holdings
            .values()
            .filter(|h| !h.annexed)
            .map(|h| h.owner.clone())
            .chain(self.st().wars.iter().map(|w| w.attacker.clone()))
            .collect();
        let odd = (self.day.units() / 30) % 2 == 1;
        let day = self.day;
        let theatre = self.th_mut();
        for by in theatre.alarm.values_mut() {
            for (subject, a) in by.iter_mut() {
                if odd || !live.contains(subject) {
                    a.level = (a.level - 1).max(0);
                }
            }
            by.retain(|_, a| a.level > 0);
        }
        theatre.alarm.retain(|_, by| !by.is_empty());
        theatre.guarantees.retain(|g| g.until > day);
        for id in ids {
            if id != &self.player {
                self.ai_guarantee(content, id);
            }
        }
    }
    pub fn guarantor_of(&self, code: &str) -> impl Iterator<Item = &Guarantee> {
        self.strategy
            .iter()
            .flat_map(|s| &s.theatre.guarantees)
            .filter(move |g| g.state == code)
    }
    pub(in crate::strategy) fn guarantee_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) -> Result<(), String> {
        let state = self.st();
        let place = target_name(content, code);
        if !state.minors.contains_key(code) {
            return Err("Only regional states can be guaranteed.".into());
        }
        if state.nations[actor].overlord.is_some() {
            return Err("A client gives no guarantees of its own.".into());
        }
        self.nation_guarantee_refusal(content, actor, code)?;
        if self.holder_of(code).is_some() {
            return Err(format!("{place} is already occupied."));
        }
        if self.th().campaigns.iter().any(|c| c.target == code) {
            return Err(format!("{place} is already being fought over."));
        }
        if self.guarantor_of(code).any(|g| &g.guarantor == actor) {
            return Err(format!("You already guarantee {place}."));
        }
        let mine = &self.th().guarantees;
        if mine.iter().filter(|g| &g.guarantor == actor).count() >= MAX_GUARANTEES {
            return Err(format!(
                "Nobody believes more than {MAX_GUARANTEES} guarantees at once."
            ));
        }
        Ok(())
    }
    /// A frightened government draws a line in front of the next likely victim.
    fn ai_guarantee(&mut self, content: &Content, id: &CountryId) {
        let Some(threat) = self
            .st()
            .nations
            .keys()
            .filter(|c| self.alarm(id, c) >= ALARM_ACTS)
            .max_by_key(|c| (self.alarm(id, c), std::cmp::Reverse((*c).clone())))
            .cloned()
        else {
            return;
        };
        if self.nation(id).influence < 5_000 || !self.ai_chance(id, "guarantee", 18) {
            return;
        }
        let rules = content.strategy.as_ref().expect("strategy rules");
        let next = rules
            .minors
            .iter()
            .filter(|m| by_land(&threat, &m.code) || interest_in(&threat, &m.code) >= 2)
            .filter(|m| self.guarantee_legal(content, id, &m.code).is_ok())
            .filter(|m| self.guarantee_carries(id, &threat, &m.code))
            .map(|m| {
                let mine =
                    10 * interest_in(id, &m.code) + if by_land(id, &m.code) { 12 } else { 0 };
                (mine, m.weight, m.code.clone())
            })
            .filter(|(mine, ..)| *mine > 0)
            .max();
        if let Some((_, _, state)) = next {
            self.ai_order(
                content,
                id,
                StrategyAction::Theatre(TheatreOrder::GuaranteeState { state }),
            );
        }
    }
    /// An invasion runs into everybody who promised this would not happen.
    pub(in crate::strategy) fn guarantees_tested(
        &mut self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) {
        let given: Vec<CountryId> = self
            .guarantor_of(code)
            .map(|g| g.guarantor.clone())
            .chain(self.statehood_protectors(code))
            .filter(|g| g != actor)
            .collect();
        let place = target_name(content, code);
        for g in given {
            self.add_ground(content, &g, actor, GroundKind::AllyAttacked, Some(code), 45);
            self.st_mut().shift_opinion(actor, &g, -20);
            let own = g == self.player;
            let text = format!(
                "{} has attacked {place}, which {} promised to protect.",
                name(content, actor),
                if own { "you".into() } else { name(content, &g) }
            );
            self.event(&g, own, text);
        }
    }
    pub(super) fn alarm_valid(&self, content: &Content) -> bool {
        let state = self.st();
        let known = |id: &CountryId| state.nations.contains_key(id);
        let rules = content.strategy.as_ref().expect("rules");
        state.theatre.alarm.iter().all(|(o, by)| {
            known(o)
                && by
                    .iter()
                    .all(|(s, a)| known(s) && s != o && (1..=100).contains(&a.level))
        }) && state
            .theatre
            .guarantees
            .iter()
            .all(|g| known(&g.guarantor) && rules.minor(&g.state).is_some())
    }
}
