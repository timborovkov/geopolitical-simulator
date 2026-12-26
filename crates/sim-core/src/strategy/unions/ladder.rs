//! The ladder for smaller states: what each step needs, what people there think of it,
//! the talks and the decision at their end.
use super::*;
use crate::strategy::views::{name, target_name};

/// Points that one public objection takes from the result of a decision.
pub const OBJECTION_WEIGHT: i32 = 4;
/// Objections beyond these change no more minds.
const LOUDEST: usize = 3;
/// A decision there can turn out this many points better or worse than expected.
pub const VOTE_LUCK: i32 = 8;
/// Days before talks can start again after a lost vote or broken talks.
pub const RETRY_DAYS: u32 = 1825;
/// Days from the vote for union to the day it is complete.
pub const JOINING_DAYS: u32 = 1460;
/// Days between two programmes of schools, clinics and broadcasts in one state.
pub const PROGRAMME_DAYS: u32 = 360;
pub const PROGRAMME_GAIN: i32 = 7;
pub const GOODWILL_CAP: i32 = 24;
/// Chance in a hundred that a rigged count is exposed.
pub const FRAUD_EXPOSED: i32 = 45;

/// Unions that treaties in force on 1 January 2000 rule out: the state, the powers
/// (none means everybody) and the treaty.
const FORBIDDEN: [(&str, &[&str], &str); 2] = [
    (
        "AUT",
        &["DEU"],
        "The State Treaty of 1955 forbids a union with Germany",
    ),
    (
        "CYP",
        &[],
        "The Treaty of Guarantee of 1960 forbids a union with any state",
    ),
];
/// Close ties that existed on 1 January 2000. The step is a game reading of them.
const OPENING_TIES: [(&str, &str); 6] = [
    // Treaty on the Creation of a Union State, signed on 8 December 1999.
    ("BLR", "RUS"),
    // Treaty of Friendship of 1949: Bhutan is guided by India in its external relations.
    ("BTN", "IND"),
    // Southern African Customs Union.
    ("BWA", "ZAF"),
    ("LSO", "ZAF"),
    ("NAM", "ZAF"),
    ("SWZ", "ZAF"),
];

/// Needs of one step.
#[derive(Clone, Copy, Debug)]
pub struct StepNeeds {
    pub share: i32,
    pub trust: i32,
    pub support: i32,
    pub stability: i32,
    /// Days the step before must have lasted.
    pub held: u32,
    /// Days of talks before the decision.
    pub talks: u32,
}
impl StateStep {
    /// The step that talks can aim for next; `United` follows by itself.
    pub fn after(step: Option<Self>) -> Option<Self> {
        match step {
            None => Some(Self::Associated),
            Some(Self::Associated) => Some(Self::Protected),
            Some(Self::Protected) => Some(Self::Integrating),
            _ => None,
        }
    }
    pub fn needs(self) -> StepNeeds {
        match self {
            Self::Associated => StepNeeds {
                share: 60,
                trust: 40,
                support: 20,
                stability: 25,
                held: 0,
                talks: 360,
            },
            Self::Protected => StepNeeds {
                share: 68,
                trust: 52,
                support: 35,
                stability: 30,
                held: 1095,
                talks: 540,
            },
            _ => StepNeeds {
                share: 78,
                trust: 64,
                support: 48,
                stability: 40,
                held: 1460,
                talks: 720,
            },
        }
    }
    /// What the step means, for tooltips.
    pub fn about(self) -> &'static str {
        match self {
            Self::Associated => {
                "Shared customs and a promise of defence. It keeps its own foreign policy and can leave."
            }
            Self::Protected => {
                "You conduct its foreign relations and defend it. Other powers can no longer court it."
            }
            Self::Integrating => "Its laws, money and offices are joined to yours over four years.",
            Self::United => {
                "Its land and economy are part of your country. Home rule and a way out remain possible."
            }
        }
    }
    /// The name of the talks that lead there.
    pub fn treaty(self) -> &'static str {
        match self {
            Self::Associated => "Association agreement",
            Self::Protected => "Protectorate agreement",
            _ => "Integration treaty",
        }
    }
}
impl UnionManner {
    pub fn about(self) -> &'static str {
        match self {
            Self::Fair => {
                "Open talks and an honest count. This takes longer and does not damage your reputation."
            }
            Self::Pressure => {
                "Credit, gas and visas are used as arguments. +10 to the result, but people remember it."
            }
            Self::Rigged => {
                "+20 to the result. If observers prove it, nobody recognises the outcome."
            }
        }
    }
    pub(in crate::strategy) fn bonus(self) -> i32 {
        match self {
            Self::Fair => 0,
            Self::Pressure => 10,
            Self::Rigged => 20,
        }
    }
}
/// The expected result of a decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateVote {
    /// Percent in favour when nothing unusual happens.
    pub expected: i32,
    pub need: i32,
    /// Percent chance that it passes.
    pub chance: i32,
    pub parts: Reasons,
}
impl StateVote {
    pub(in crate::strategy) fn new(parts: Reasons, need: i32) -> Self {
        let expected = parts.iter().map(|p| p.1).sum::<i32>().clamp(0, 100);
        let ways = (-VOTE_LUCK..=VOTE_LUCK)
            .filter(|luck| expected + luck >= need)
            .count() as i32;
        Self {
            expected,
            need,
            chance: ways * 100 / (2 * VOTE_LUCK + 1),
            parts,
        }
    }
}
/// Infamy of one completed step; a conquest of the same state costs far more.
pub fn statehood_infamy(step: StateStep, weight: i32, manner: UnionManner, exposed: bool) -> i32 {
    let base = match step {
        StateStep::Associated => 0,
        StateStep::Protected => 1 + weight / 3,
        _ => 3 + weight / 2,
    };
    base + match manner {
        UnionManner::Fair => 0,
        UnionManner::Pressure => 4 + weight / 2,
        UnionManner::Rigged => 2,
    } + if exposed { 8 + weight * 2 } else { 0 }
}
/// Alarm of one completed step among those who live nearby.
fn statehood_alarm(step: StateStep, weight: i32, manner: UnionManner, exposed: bool) -> i32 {
    let base = match step {
        StateStep::Associated => 0,
        StateStep::Protected => 3 + weight / 2,
        _ => 5 + weight,
    };
    let base = match manner {
        UnionManner::Fair => base,
        _ => base * 3 / 2 + 1,
    };
    if exposed { base * 2 } else { base }
}
impl World {
    /// Output per head in thousands, from the opening record.
    fn wealth(&self, content: &Content, id: &CountryId) -> i64 {
        content.country(id).map_or(0, |c| {
            self.gdp(content, id) * 1000 / ((c.population.0 as i64) / 1000).max(1) / 1000
        })
    }
}

impl UnionsState {
    pub(crate) fn opening(content: &Content) -> Self {
        let mut state = Self::default();
        let start = content.start_day().unwrap_or(CampaignDay::new(0));
        for (code, patron) in OPENING_TIES {
            let patron = CountryId(patron.into());
            if content
                .strategy
                .as_ref()
                .is_some_and(|s| s.minor(code).is_some())
                && content.country(&patron).is_some()
            {
                state.bonds.insert(
                    code.into(),
                    StateBond {
                        step: Some(StateStep::Associated),
                        since: start,
                        first: Some(start),
                        trust: 48,
                        support: 28,
                        ..StateBond::fresh(patron, start)
                    },
                );
            }
        }
        state
    }
}
impl StateBond {
    pub(in crate::strategy) fn fresh(patron: CountryId, day: CampaignDay) -> Self {
        Self {
            patron,
            step: None,
            since: day,
            first: None,
            trust: 0,
            support: 0,
            goodwill: 0,
            next_programme: None,
            talks: None,
            next_talks: None,
            bitterness: 0,
            decreed: false,
            home_rule: false,
            independence: 0,
            next_demand: None,
            leaving_vote: None,
        }
    }
    /// Whole years since the first agreement.
    pub fn years(&self, today: CampaignDay) -> i32 {
        self.first
            .map_or(0, |d| (today.units() - d.units()) as i32 / 365)
    }
}
struct Parts(Reasons);
impl Parts {
    fn add(&mut self, label: impl Into<String>, v: i32) {
        if v != 0 {
            self.0.push((label.into(), v));
        }
    }
    fn total(&self) -> i32 {
        self.0.iter().map(|p| p.1).sum::<i32>().clamp(0, 100)
    }
}

impl World {
    pub(in crate::strategy) fn minor_share(&self, id: &CountryId, code: &str) -> i32 {
        self.st()
            .minors
            .get(code)
            .and_then(|m| m.influence.get(id).copied())
            .unwrap_or(0)
    }
    /// The treaty that forbids a union, if there is one.
    pub fn forbidden_union(patron: &CountryId, code: &str) -> Option<&'static str> {
        FORBIDDEN
            .iter()
            .find(|(c, powers, _)| {
                *c == code && (powers.is_empty() || powers.contains(&patron.0.as_str()))
            })
            .map(|f| f.2)
    }
    /// How far the government of a smaller state trusts a power, and where that is heading.
    pub fn state_trust(&self, content: &Content, id: &CountryId, code: &str) -> (i32, Reasons) {
        let mut p = Parts(vec![("A careful neighbour".into(), 22)]);
        let (Some(state), Some(d)) = (
            &self.strategy,
            content.strategy.as_ref().and_then(|s| s.minor(code)),
        ) else {
            return (0, p.0);
        };
        let n = &state.nations[id];
        let share = self.minor_share(id, code);
        p.add("Your share of alignment", share / 4);
        p.add("Your standing in the world", (n.prestige - 40) / 4);
        if n.envoys.iter().any(|e| e.target == code) {
            p.add("Your envoy there", 8);
        }
        if state.minors[code]
            .next_deal
            .get(id)
            .is_some_and(|d| *d > self.day)
        {
            p.add("A development deal being built", 6);
        }
        p.add("What it would give up", -d.weight * 2);
        p.add("Your infamy", -self.infamy(id) / 2);
        p.add("Relations between you", self.nation_warmth(id, code));
        let rival = state.minors[code]
            .influence
            .iter()
            .filter(|(c, _)| *c != id)
            .map(|(_, v)| *v)
            .max()
            .unwrap_or(0);
        p.add("Other friends it could turn to", -rival / 3);
        if state.wars_of(id).next().is_some() {
            p.add("You are at war", -8);
        }
        if let Some(b) = self.state_bond(code).filter(|b| &b.patron == id) {
            p.add("Years of kept agreements", (b.years(self.day) * 3).min(18));
            p.add("Programmes you paid for", b.goodwill / 3);
            p.add("Memory of pressure", -b.bitterness);
        }
        (p.total(), p.0)
    }
    /// How many people there would like to belong to a power, and where that is heading.
    pub fn state_support(&self, content: &Content, id: &CountryId, code: &str) -> (i32, Reasons) {
        let mut p = Parts(vec![("Most people are undecided".into(), 50)]);
        let (Some(state), Some(d)) = (
            &self.strategy,
            content.strategy.as_ref().and_then(|s| s.minor(code)),
        ) else {
            return (0, p.0);
        };
        let them = name(content, id);
        p.add(
            "They want to run their own country",
            -(16 + 5 * d.weight + state.minors[code].stability * 2 / 5),
        );
        p.add("Your share of alignment", self.minor_share(id, code) / 3);
        p.add("Old ties", d.leanings.get(id).copied().unwrap_or(0) / 4);
        p.add(
            format!("Life in {them}"),
            match self.wealth(content, id) {
                20.. => 12,
                8..=19 => 8,
                2..=7 => 4,
                _ => 0,
            } + ((self.countries[id].approval - 50) / 5).clamp(-8, 8),
        );
        if let (Some(theirs), Ok(ours)) =
            (self.regime_abroad(code), self.governing_regime(content, id))
            && theirs.competitive()
            && !ours.competitive()
        {
            p.add("They would lose their vote", -18);
        }
        p.add("Your infamy", -self.infamy(id) / 3);
        if state.wars_of(id).next().is_some() {
            p.add("You are at war", -8);
        }
        if let Some(b) = self.state_bond(code).filter(|b| &b.patron == id) {
            p.add("Years together", (b.years(self.day) * 2).min(18));
            p.add("Programmes you paid for", b.goodwill);
            p.add("Memory of pressure", -b.bitterness);
            if b.home_rule {
                p.add("Home rule", 8);
            }
        }
        (p.total(), p.0)
    }
    /// Trust and support today: stored once an agreement or talks exist.
    pub(in crate::strategy) fn state_feeling(
        &self,
        content: &Content,
        id: &CountryId,
        code: &str,
    ) -> (i32, i32) {
        match self.state_bond(code).filter(|b| &b.patron == id) {
            Some(b) => (b.trust, b.support),
            None => (
                self.state_trust(content, id, code).0,
                self.state_support(content, id, code).0,
            ),
        }
    }
    /// Where talks with a state could lead next, or why there is nothing to talk about.
    pub fn next_state_step(
        &self,
        content: &Content,
        id: &CountryId,
        code: &str,
    ) -> Result<StateStep, String> {
        let place = target_name(content, code);
        if let Some(f) = self.federation_of_small(code) {
            return Err(format!("{place} belongs to the {}.", f.title));
        }
        let bond = self.state_bond(code);
        if let Some(b) = bond.filter(|b| &b.patron != id && b.step.is_some()) {
            return Err(format!(
                "{place} is tied to {}: {}.",
                name(content, &b.patron),
                b.step.map_or("talks", StateStep::label).to_lowercase()
            ));
        }
        StateStep::after(bond.filter(|b| &b.patron == id).and_then(|b| b.step)).ok_or_else(|| {
            match bond.and_then(|b| b.step) {
                Some(StateStep::United) => format!("{place} is already part of your country."),
                _ => format!("{place} is already joining your country."),
            }
        })
    }
    /// Everything a step needs, with today's numbers.
    pub fn state_conditions(
        &self,
        content: &Content,
        id: &CountryId,
        code: &str,
        goal: StateStep,
    ) -> Vec<UnionCondition> {
        let needs = goal.needs();
        let state = self.st();
        let (trust, support) = self.state_feeling(content, id, code);
        let Some(minor) = state.minors.get(code) else {
            return vec![];
        };
        let mut list = vec![];
        if needs.held > 0 {
            let held = self
                .state_bond(code)
                .filter(|b| &b.patron == id)
                .map_or(0, |b| self.day.units() - b.since.units());
            list.push(UnionCondition::least(
                format!(
                    "Years as {}",
                    if goal == StateStep::Protected {
                        "associated state"
                    } else {
                        "protectorate"
                    }
                ),
                (held / 365) as i32,
                (needs.held / 365) as i32,
                "Trust between states is built by time. Nothing makes it faster.",
            ));
        }
        list.push(UnionCondition::least(
            "Your share of alignment",
            self.minor_share(id, code),
            needs.share,
            "An envoy, development deals and an embassy raise it.",
        ));
        list.push(UnionCondition::least(
            "Trust of its government",
            trust,
            needs.trust,
            "Moves every month towards the level explained under Trust.",
        ));
        list.push(UnionCondition::least(
            "Support of its people",
            support,
            needs.support,
            "Moves every month towards the level explained under Support. Programmes there help.",
        ));
        list.push(UnionCondition::least(
            "Its stability",
            minor.stability,
            needs.stability,
            "A state that is falling apart cannot sign for its people. Development deals steady it.",
        ));
        list.push(UnionCondition::most(
            "Your infamy",
            self.infamy(id),
            40,
            "Nobody ties itself to a government the world fears.",
        ));
        list.push(UnionCondition::yes(
            "You are at peace",
            state.wars_of(id).next().is_none(),
            "No state joins a country at war.",
        ));
        self.nation_conditions(id, code, goal, &mut list);
        list
    }
    /// Who can decide there. Elected governments do not sign away a country by decree,
    /// and rulers who allow no parliament cannot ask one.
    pub fn state_routes(&self, code: &str) -> Vec<VoteRoute> {
        match self.regime_abroad(code) {
            Some(r) if r.competitive() => vec![VoteRoute::Referendum, VoteRoute::Parliament],
            Some(_) => vec![VoteRoute::Referendum, VoteRoute::Decree],
            None => vec![VoteRoute::Referendum],
        }
    }
    /// The decision at the end of talks, as it would go today.
    pub fn state_vote(
        &self,
        content: &Content,
        id: &CountryId,
        code: &str,
        route: VoteRoute,
        manner: UnionManner,
    ) -> StateVote {
        let (trust, support) = self.state_feeling(content, id, code);
        let share = self.minor_share(id, code);
        let mut p = Parts(vec![]);
        match route {
            VoteRoute::Referendum => p.add("Support of its people", support),
            VoteRoute::Parliament => {
                p.add("Support of its people", support / 2);
                p.add("Trust of its government", trust / 2);
            }
            VoteRoute::Decree => p.add("Trust of its ruler", trust),
        }
        p.add("Your share of alignment", ((share - 60) / 4).max(-10));
        p.add(manner.label(), manner.bonus());
        if let Some(t) = self.state_bond(code).and_then(|b| b.talks.as_ref()) {
            p.add(
                "Objections of other powers",
                -OBJECTION_WEIGHT * t.objections.len().min(LOUDEST) as i32,
            );
        }
        StateVote::new(p.0, 50)
    }
    /// Powers that would protest against a step beyond association, with their reason.
    pub fn state_objectors(&self, id: &CountryId, code: &str) -> Vec<(CountryId, String)> {
        let state = self.st();
        let mut list = vec![];
        for other in state.nations.keys().filter(|c| *c != id) {
            if state.has_pact(id, other, Pact::Alliance)
                || state.opinion(id, other) >= 40
                || self
                    .federation_of(id)
                    .is_some_and(|f| f.members.contains_key(other))
                || state.nations[other].overlord.as_ref() == Some(id)
            {
                continue;
            }
            let reason = if self.minor_share(other, code) >= 10 {
                "has influence there"
            } else if interest_in(other, code) > 0 {
                "has interests there"
            } else if by_land(other, code) {
                "lives next door"
            } else if self.alarm(other, id) >= ALARM_ACTS {
                "fears what you may take next"
            } else {
                continue;
            };
            list.push((other.clone(), reason.to_string()));
        }
        list
    }
    pub(in crate::strategy) fn state_cost(
        &self,
        content: &Content,
        id: &CountryId,
        code: &str,
        goal: StateStep,
    ) -> (i32, i64) {
        let weight = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code))
            .map_or(1, |m| m.weight);
        let (points, bps) = match goal {
            StateStep::Associated => (30 + 3 * weight, 2 + weight),
            StateStep::Protected => (50 + 5 * weight, 4 + 2 * weight),
            _ => (80 + 8 * weight, 8 + 4 * weight),
        };
        (points, self.bps(content, id, bps).max(1))
    }

    // ---- Changes ----------------------------------------------------------------

    pub(in crate::strategy) fn begin_state_talks(
        &mut self,
        content: &Content,
        id: &CountryId,
        code: &str,
        route: VoteRoute,
        manner: UnionManner,
    ) {
        let Ok(goal) = self.next_state_step(content, id, code) else {
            return;
        };
        let (trust, support) = self.state_feeling(content, id, code);
        let day = self.day;
        let ready = CampaignDay::new(day.units() + goal.needs().talks);
        let mut objections = vec![];
        if goal > StateStep::Associated {
            for (other, _) in self.state_objectors(id, code) {
                if other == self.player {
                    continue;
                }
                let heat = 30 + 12 * interest_in(&other, code) - self.st().opinion(id, &other) / 2
                    + self.alarm(&other, id) / 2;
                if self.roll(&format!("object:{code}:{}", other.0), 100) < heat {
                    objections.push(other);
                }
            }
        }
        let bond = self
            .un_mut()
            .bonds
            .entry(code.into())
            .or_insert_with(|| StateBond::fresh(id.clone(), day));
        if bond.step.is_none() {
            // An old attempt by somebody else has lapsed.
            *bond = StateBond {
                trust,
                support,
                ..StateBond::fresh(id.clone(), day)
            };
        }
        bond.talks = Some(StateTalks {
            goal,
            route,
            manner,
            started: day,
            ready,
            objections: objections.clone(),
        });
        bond.next_talks = None;
        let (me, place) = (name(content, id), target_name(content, code));
        self.world_news(
            &[id],
            &format!(
                "{me} and {place} open talks on {}. A decision is due by {}.",
                match goal {
                    StateStep::Associated => "an association agreement",
                    StateStep::Protected => "a protectorate agreement",
                    _ => "an integration treaty",
                },
                spelled(ready)
            ),
        );
        for other in &objections {
            self.incident(other, id, &format!("Protest over {place}"), -6);
        }
        if !objections.is_empty() {
            let names: Vec<String> = objections.iter().map(|c| name(content, c)).collect();
            let text = format!(
                "{} object to the talks between {me} and {place}.",
                and_list(&names)
            );
            self.world_news(
                &[id],
                &text.replace(
                    "object ",
                    if names.len() == 1 {
                        "objects "
                    } else {
                        "object "
                    },
                ),
            );
        }
        let me = self.player.clone();
        let stake =
            self.minor_share(&me, code) >= 10 || interest_in(&me, code) >= 2 || by_land(&me, code);
        if id != &me
            && goal > StateStep::Associated
            && stake
            && self.state_objectors(id, code).iter().any(|(c, _)| c == &me)
        {
            let them = name(content, id);
            self.union_matter(
                60,
                UnionMatterKind::Approach {
                    state: code.into(),
                    patron: id.clone(),
                },
                &format!("{them} wants to bind {place} more closely. You could object."),
            );
        }
    }
    pub(in crate::strategy) fn object_to_talks(
        &mut self,
        content: &Content,
        by: &CountryId,
        code: &str,
    ) {
        let Some(b) = self.un_mut().bonds.get_mut(code) else {
            return;
        };
        let patron = b.patron.clone();
        let Some(t) = b.talks.as_mut().filter(|t| !t.objections.contains(by)) else {
            return;
        };
        t.objections.push(by.clone());
        let place = target_name(content, code);
        self.nation_mut(by).influence = (self.nation(by).influence - 1500).max(0);
        self.incident(by, &patron, &format!("Protest over {place}"), -8);
        let text = format!(
            "{} objects to the talks between {} and {place}.",
            name(content, by),
            name(content, &patron)
        );
        self.world_news(&[by, &patron], &text);
    }
    /// Decide every set of talks that is due.
    pub(in crate::strategy) fn finish_state_talks(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<(String, StateBond)> = self
            .un()
            .bonds
            .iter()
            .filter(|(_, b)| {
                b.talks.as_ref().is_some_and(|t| t.ready <= day)
                    || b.step == Some(StateStep::Integrating)
                        && b.since.units() + JOINING_DAYS <= day.units()
            })
            .map(|(c, b)| (c.clone(), b.clone()))
            .collect();
        for (code, b) in due {
            match &b.talks {
                Some(t) => self.decide_state_talks(content, &code, &b, t),
                None => self.complete_state_union(content, &code, &b.patron),
            }
        }
    }
    fn decide_state_talks(&mut self, content: &Content, code: &str, b: &StateBond, t: &StateTalks) {
        let day = self.day;
        let id = &b.patron;
        let (me, place) = (name(content, id), target_name(content, code));
        let vote = self.state_vote(content, id, code, t.route, t.manner);
        let luck = self.roll(&format!("statehood:{code}"), 2 * VOTE_LUCK + 1) - VOTE_LUCK;
        let result = (vote.expected + luck).clamp(1, 99);
        let exposed = t.manner == UnionManner::Rigged
            && self.roll(&format!("fraud:{code}"), 100) < FRAUD_EXPOSED;
        let passed = result >= vote.need
            && !exposed
            && self.holder_of(code).is_none()
            && self.st().minors[code].sphere.as_ref() == Some(id);
        let weight = self.minor_weight(content, code);
        let title = format!("{} with {place}", t.goal.treaty());
        let how = match t.route {
            VoteRoute::Referendum => format!("{result}% vote yes"),
            VoteRoute::Parliament => format!("{result}% of parliament votes yes"),
            VoteRoute::Decree => "its ruler signs".into(),
        };
        let infamy = statehood_infamy(t.goal, weight, t.manner, exposed);
        if infamy > 0 && (passed || exposed) {
            self.add_infamy(id, infamy, &title);
            let alarm = statehood_alarm(t.goal, weight, t.manner, exposed);
            self.raise_alarm(content, id, code, alarm, &title);
        }
        let bond = self.un_mut().bonds.get_mut(code).expect("tie");
        bond.talks = None;
        if t.manner != UnionManner::Fair {
            bond.bitterness = (bond.bitterness + if exposed { 25 } else { 10 }).min(60);
        }
        if passed {
            bond.step = Some(t.goal);
            bond.since = day;
            bond.first.get_or_insert(day);
            bond.decreed = t.route == VoteRoute::Decree;
            self.nation_mut(id).gain_prestige(match t.goal {
                StateStep::Associated => 1,
                StateStep::Protected => 3,
                _ => 5,
            });
            let text = format!(
                "{place}: {how}. {}",
                match t.goal {
                    StateStep::Associated => format!("It becomes an associated state of {me}."),
                    StateStep::Protected =>
                        format!("It becomes a protectorate of {me} by agreement."),
                    _ => format!("It will join {me} within four years."),
                }
            );
            self.world_news(&[id], &text);
            self.record_statehood(&[code, &id.0], &text);
            self.nation_draws_closer(id, code, t.goal);
            self.statehood_accounts(content, id);
            return;
        }
        bond.next_talks = Some(CampaignDay::new(day.units() + RETRY_DAYS));
        bond.trust = (bond.trust - 6).max(0);
        self.nation_mut(id)
            .gain_prestige(if exposed { -10 } else { -4 });
        let text = if exposed {
            format!(
                "Observers prove that the vote in {place} was rigged for {me}. Nobody recognises it."
            )
        } else if result < vote.need {
            match t.route {
                VoteRoute::Decree => format!(
                    "The ruler of {place} will not sign the {} with {me}.",
                    t.goal.treaty().to_lowercase()
                ),
                _ => format!("{place} says no to {me}. {how}, 50% were needed."),
            }
        } else {
            format!("Events have overtaken the talks between {me} and {place}.")
        };
        if exposed {
            // Every government learns what its word is worth.
            let us = id.clone();
            self.shift_world_trust(&us, &us, -5);
        }
        self.world_news(&[id], &text);
        self.record_statehood(&[code, &id.0], &text);
    }
    pub(in crate::strategy) fn minor_weight(&self, content: &Content, code: &str) -> i32 {
        content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code))
            .map_or(1, |m| m.weight)
    }
    /// The end of the transition: the state becomes part of the country.
    fn complete_state_union(&mut self, content: &Content, code: &str, id: &CountryId) {
        let day = self.day;
        if self.is_dual(code) {
            self.nation_joins(content, id, code);
            return;
        }
        let weight = self.minor_weight(content, code);
        if self.holder_of(code).is_none() {
            self.th_mut().holdings.insert(
                code.into(),
                Holding {
                    owner: id.clone(),
                    since: day,
                    annexed: true,
                    garrison: Garrison::Light,
                    weight,
                    resistance: 0,
                    bitterness: 0,
                    integrating: false,
                    integration: 100,
                    recognised: true,
                    voluntary: true,
                },
            );
            self.keep_holdings();
        }
        let bond = self.un_mut().bonds.get_mut(code).expect("tie");
        bond.step = Some(StateStep::United);
        bond.since = day;
        let decreed = bond.decreed;
        bond.independence = if decreed { 30 } else { 10 };
        self.territory_accounts(content, id);
        self.statehood_accounts(content, id);
        self.nation_mut(id).gain_prestige(6);
        let text = format!(
            "The union is complete: {} is part of {}.",
            target_name(content, code),
            name(content, id)
        );
        self.world_news(&[id], &text);
        self.record_statehood(&[code, &id.0], &text);
    }
    /// A month of living together.
    pub(in crate::strategy) fn settle_state_bonds(&mut self, content: &Content) {
        let day = self.day;
        // An invasion or a stronger patron ends an agreement; so does a peaceful end elsewhere.
        let codes: Vec<String> = self.un().bonds.keys().cloned().collect();
        for code in codes {
            let b = self.un().bonds[&code].clone();
            let id = &b.patron;
            let held = self.holder_of(&code);
            let lost = match b.step {
                Some(StateStep::United) => held.as_ref().is_none_or(|(o, a)| o != id || !a),
                // A bad year does not end a treaty; another patron does.
                Some(_) => {
                    held.is_some()
                        || self.st().minors[&code]
                            .sphere
                            .as_ref()
                            .is_some_and(|o| o != id)
                }
                None => {
                    held.is_some() || b.talks.is_none() && b.next_talks.is_none_or(|d| d <= day)
                }
            };
            if lost || self.nation_has_left(&b, &code) {
                self.un_mut().bonds.remove(&code);
                if b.step >= Some(StateStep::Protected) {
                    self.leaves_patron(&CountryId(code.clone()), id);
                }
                if b.step.is_some() {
                    let text = format!(
                        "The ties between {} and {} are over.",
                        target_name(content, &code),
                        name(content, id)
                    );
                    self.world_news(&[id], &text);
                    self.record_statehood(&[&code, &id.0], &text);
                }
                self.statehood_accounts(content, id);
                continue;
            }
            let (trust, _) = self.state_trust(content, id, &code);
            let (support, _) = self.state_support(content, id, &code);
            let wish = self.independence_target(content, &code).0;
            let bond = self.un_mut().bonds.get_mut(&code).expect("tie");
            approach(&mut bond.trust, trust, 1);
            approach(&mut bond.support, support, 1);
            approach(&mut bond.independence, wish, 1);
            if day.units() % 120 < 30 {
                bond.goodwill = (bond.goodwill - 1).max(0);
            }
            if day.units() % 180 < 30 {
                bond.bitterness = (bond.bitterness - 1).max(0);
            }
            let (step, trust) = (b.step, bond.trust);
            // Agreements hold a state in place while its government believes in them.
            let floor = match step {
                Some(StateStep::Associated) if trust >= 30 => 64,
                Some(StateStep::Protected | StateStep::Integrating) => 80,
                _ => 0,
            };
            let own = self.minor_share(id, &code);
            if own < floor {
                let m = self.st_mut().minors.get_mut(&code).expect("regional state");
                m.gain(id, (floor - own).min(4));
            }
            if step == Some(StateStep::Associated) && trust < 25 && b.talks.is_none() {
                self.un_mut().bonds.remove(&code);
                let text = format!(
                    "{} ends its association with {}. Trust is gone.",
                    target_name(content, &code),
                    name(content, id)
                );
                self.world_news(&[id], &text);
                self.record_statehood(&[&code, &id.0], &text);
                self.statehood_accounts(content, id);
                continue;
            }
            self.review_independence(content, &code);
        }
    }
    /// Yearly gain and cost of agreements, as one named effect each.
    pub(in crate::strategy) fn statehood_accounts(&mut self, content: &Content, id: &CountryId) {
        let size = self.scale(content, id).max(1) as i32;
        let (mut gain, mut service) = (0, 0);
        for (code, b) in self.un().bonds.iter().filter(|(_, b)| &b.patron == id) {
            let worth = (self.minor_weight(content, code) * 10_000 / size).clamp(1, 60);
            match b.step {
                Some(StateStep::Associated) => gain += (worth / 5).max(1),
                Some(StateStep::Protected) => {
                    gain += (worth / 3).max(1);
                    service += 1;
                }
                // Offices, pensions and money are brought to one level.
                Some(StateStep::Integrating) => {
                    gain -= worth / 3;
                    service += 2;
                }
                Some(StateStep::United) if b.home_rule => gain -= worth / 2,
                _ => {}
            }
        }
        let n = self.nation_mut(id);
        n.set_modifier(ASSOCIATES_SOURCE, EffectKind::Income, gain.clamp(-60, 60));
        n.set_modifier(ASSOCIATES_SOURCE, EffectKind::InfluenceGain, -2 * service);
    }
    /// Everybody bound by treaty to defend a smaller state, for the day it is attacked.
    pub(in crate::strategy) fn statehood_protectors(&self, code: &str) -> Vec<CountryId> {
        let mut list: Vec<CountryId> = self
            .state_bond(code)
            .filter(|b| b.step.is_some())
            .map(|b| b.patron.clone())
            .into_iter()
            .collect();
        if let Some(f) = self.federation_of_small(code) {
            list.extend(f.members.keys().cloned());
        }
        list.retain(|g| !self.guarantor_of(code).any(|x| &x.guarantor == g));
        list
    }
}
