//! The settlement table: terms, prices, acceptance and counter-offers.
//! A power can be made to sign away a province the winner holds or once lost, but never
//! its capital or more than a third of its own provinces; see [`super::axis`].

use super::super::views::{bps, goal_text, money_text, name, target_name};
use super::*;

pub const MAX_TERMS: usize = 5;
/// Provinces of a power that one treaty can move.
pub const MAX_CEDED: usize = 2;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Demand {
    Goal(WarGoal),
    /// Give up a sphere, or any strong position, in a regional state.
    Withdraw {
        state: String,
    },
    /// Lift sanctions and drop hostile policy.
    Realign,
    ReleaseClient {
        country: CountryId,
    },
    RecogniseOccupation {
        state: String,
    },
    /// Hand over an occupied state, or a state in the loser's sphere.
    Cede {
        state: String,
    },
    /// A province of a power that the winner occupies or claims.
    CedeProvince {
        province: String,
    },
    /// A share of their income every year, for as long as they keep to it.
    Tribute,
    /// Their soldiers stay away from the common border.
    DemilitarisedZone,
    /// They swear to leave a regional state alone.
    HandsOff {
        state: String,
    },
    /// Both sides send their prisoners home.
    Prisoners,
    /// They accept in writing what the other side did.
    Recognition,
    /// A partner who fought alongside is paid as well.
    Spoils {
        country: CountryId,
    },
    /// Everyone who follows them lifts sanctions; see [`World::sanctioners`].
    LiftSanctions,
    /// End a weapons programme, or give up the whole arsenal.
    NuclearDisarmament,
}
simple_enum!(
    /// What a letter from an enemy proposes.
    SettlementKind {
        Peace => "Peace terms",
        Separate => "Separate peace",
        Ceasefire => "Ceasefire",
    }
);
impl SettlementKind {
    fn is_peace(&self) -> bool {
        *self == Self::Peace
    }
}
#[allow(clippy::derivable_impls)]
impl Default for SettlementKind {
    fn default() -> Self {
        Self::Peace
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settlement {
    pub id: u64,
    pub war: u64,
    pub from: CountryId,
    /// What `from` asks for.
    pub demands: Vec<Demand>,
    /// What `from` gives.
    pub concessions: Vec<Demand>,
    pub expires: CampaignDay,
    #[serde(default, skip_serializing_if = "SettlementKind::is_peace")]
    pub kind: SettlementKind,
}
/// How a war ends: who came out ahead and what changes hands.
#[derive(Clone, Debug, Default)]
pub(crate) struct Verdict {
    pub winner: Option<CountryId>,
    /// Taker, giver and term.
    pub terms: Vec<(CountryId, CountryId, Demand)>,
}

impl World {
    /// War score a term is worth.
    pub fn demand_price(&self, content: &Content, demand: &Demand) -> i32 {
        let weight = |code: &str| {
            content
                .strategy
                .as_ref()
                .and_then(|s| s.minor(code))
                .map_or(1, |m| m.weight)
        };
        match demand {
            Demand::Goal(WarGoal::Humiliate) => 40,
            Demand::Goal(WarGoal::Reparations) => 48,
            Demand::Goal(WarGoal::Disarm) => 54,
            Demand::Goal(WarGoal::Client) => 66,
            Demand::Withdraw { state } => 10 + weight(state) * 2,
            Demand::Realign => 15,
            Demand::ReleaseClient { .. } => 20,
            Demand::RecogniseOccupation { state } => 8 + weight(state),
            Demand::Cede { state } => 15 + weight(state) * 4,
            Demand::CedeProvince { province } => Self::province_price(province),
            Demand::Tribute => 40,
            Demand::DemilitarisedZone => 12,
            Demand::HandsOff { state } => 5 + weight(state),
            Demand::Prisoners => 2,
            Demand::Recognition => 8,
            Demand::Spoils { .. } => 14,
            Demand::LiftSanctions => 10,
            Demand::NuclearDisarmament => 40,
        }
    }
    /// The same term at this table: grounds and ground held move the price.
    pub fn term_price(
        &self,
        content: &Content,
        war: &War,
        taker: &CountryId,
        demand: &Demand,
    ) -> i32 {
        let percent: i32 = self
            .term_reasons(war, taker, demand)
            .iter()
            .map(|r| r.1)
            .sum();
        (self.demand_price(content, demand) * (100 + percent) / 100).max(1)
    }
    /// Why a term is dearer or cheaper than usual, in percent.
    pub fn term_reasons(
        &self,
        war: &War,
        taker: &CountryId,
        demand: &Demand,
    ) -> Vec<(String, i32)> {
        let mut reasons = vec![];
        let attacking = war.side(taker) == Some(true);
        let harsh = matches!(
            demand,
            Demand::Goal(WarGoal::Reparations | WarGoal::Disarm | WarGoal::Client)
                | Demand::NuclearDisarmament
                | Demand::Tribute
                | Demand::Cede { .. }
                | Demand::CedeProvince { .. }
        );
        if let Some(c) = self.th().causes.get(&war.id) {
            let thin = c.weight < THIN_CASE;
            if attacking && c.covers && !thin && *demand == Demand::Goal(war.goal) {
                reasons.push(("The war was declared over it".into(), -15));
            } else if attacking && harsh && thin {
                reasons.push(("The war had no real grounds".into(), 20));
            } else if !attacking && thin && *demand == Demand::Goal(WarGoal::Reparations) {
                reasons.push(("They attacked without grounds".into(), -20));
            }
        }
        if *demand == Demand::NuclearDisarmament && self.nuclear_nation(war.opponent(taker)).armed()
        {
            reasons.push(("They already have the weapons".into(), 75));
        }
        let place = match demand {
            Demand::Withdraw { state } | Demand::Cede { state } | Demand::HandsOff { state } => {
                Some(state)
            }
            _ => None,
        };
        let share = place
            .and_then(|code| self.st().minors.get(code)?.influence.get(taker))
            .copied()
            .unwrap_or(0);
        if let Demand::CedeProvince { province } = demand {
            if self.province_claimed(province, taker) {
                reasons.push(("It used to be yours".into(), -30));
            }
            if self.th().ground.contains_key(province) {
                reasons.push(("Your troops are already there".into(), -15));
            }
            let sore = province_profile(province).map_or(0, |p| p.restive.min(20));
            if sore >= 8 {
                reasons.push(("It never loved their capital".into(), -sore));
            }
        }
        if share >= 30 {
            reasons.push(("Your own position there".into(), -15));
        }
        if place.is_some() || *demand == Demand::DemilitarisedZone {
            let side = if attacking { 1 } else { -1 };
            if self
                .th()
                .fronts_of(war.id)
                .any(|f| f.primary && f.progress * side >= 40)
            {
                reasons.push(("Your army stands on their ground".into(), -15));
            }
        }
        reasons
    }
    /// Governments that would lift sanctions on `taker` if `giver` told them to: itself,
    /// its clients and those who fight beside it.
    pub fn sanctioners(&self, taker: &CountryId, giver: &CountryId) -> Vec<CountryId> {
        let state = self.st();
        state
            .nations
            .iter()
            .filter(|(id, n)| {
                *id != taker
                    && self.sanctions_from(id, taker)
                    && (*id == giver
                        || n.overlord.as_ref() == Some(giver)
                        || state
                            .wars_of(giver)
                            .any(|w| w.side(id).is_some() && w.side(id) == w.side(giver)))
            })
            .map(|(id, _)| id.clone())
            .collect()
    }
    fn sanctions_from(&self, by: &CountryId, target: &CountryId) -> bool {
        let state = self.st();
        state.trade.case(by, target).is_some()
            || state.has_pact(by, target, Pact::Sanctions)
                && state
                    .relation(by, target)
                    .is_some_and(|r| r.sanctioned_by.as_ref() == Some(by))
    }
    pub fn demand_name(&self, content: &Content, demand: &Demand) -> String {
        match demand {
            Demand::Goal(goal) => goal.label().into(),
            Demand::Withdraw { state } => format!("Withdraw from {}", target_name(content, state)),
            Demand::Realign => "Change of policy".into(),
            Demand::ReleaseClient { country } => format!("Release {}", name(content, country)),
            Demand::RecogniseOccupation { state } => {
                format!("Recognise our hold on {}", target_name(content, state))
            }
            Demand::Cede { state } => format!("Hand over {}", target_name(content, state)),
            Demand::CedeProvince { province } => {
                format!("Give up {}", self.province_name(content, province))
            }
            Demand::Tribute => format!("Reparations for {CLAUSE_YEARS} years"),
            Demand::DemilitarisedZone => "Demilitarised border zone".into(),
            Demand::HandsOff { state } => {
                format!("Guarantee for {}", target_name(content, state))
            }
            Demand::Prisoners => "Exchange of prisoners".into(),
            Demand::Recognition => "Recognition".into(),
            Demand::Spoils { country } => format!("Pay {} as well", name(content, country)),
            Demand::LiftSanctions => "Lift sanctions".into(),
            Demand::NuclearDisarmament => "Give up nuclear weapons".into(),
        }
    }
    pub fn demand_text(&self, content: &Content, demand: &Demand) -> String {
        match demand {
            Demand::Goal(goal) => goal_text(*goal).into(),
            Demand::Withdraw { state } => format!(
                "they give up their position in {}",
                target_name(content, state)
            ),
            Demand::Realign => {
                "they lift sanctions, end hostile alliances and sign a non-aggression pact".into()
            }
            Demand::ReleaseClient { country } => {
                format!("{} answers to nobody", name(content, country))
            }
            Demand::RecogniseOccupation { .. } => {
                "less resistance there, and integration runs faster".into()
            }
            Demand::Cede { state } => {
                if self.holder_of(state).is_some() {
                    "their occupation becomes yours".into()
                } else {
                    "it moves from their sphere to yours".into()
                }
            }
            Demand::CedeProvince { province } if self.last_province_of_all(province) => {
                "the whole country becomes part of yours, against its will: heavy infamy, and it will try to leave"
                    .into()
            }
            Demand::CedeProvince { .. } => {
                "it becomes yours with its industry; people there stay angry for years and they keep a claim to it"
                    .into()
            }
            Demand::Tribute => format!(
                "{}.{}% of their GDP every year; if they stop, you have grounds for war",
                TRIBUTE_BPS / 100,
                TRIBUTE_BPS / 10 % 10
            ),
            Demand::DemilitarisedZone => format!(
                "their troops keep away from the border for {CLAUSE_YEARS} years: half the clashes, and a head start if war returns"
            ),
            Demand::HandsOff { state } => format!(
                "they leave {} alone for {CLAUSE_YEARS} years",
                target_name(content, state)
            ),
            Demand::Prisoners => {
                "both countries bring their people home: +2 approval, +6 opinion".into()
            }
            Demand::Recognition => {
                "they accept in writing what you did: −5 infamy, +3 prestige".into()
            }
            Demand::Spoils { country } => format!(
                "1% of their GDP goes to {}, who expects a share",
                name(content, country)
            ),
            Demand::LiftSanctions => {
                "they, their clients and their partners in this war lift sanctions on you".into()
            }
            Demand::NuclearDisarmament => {
                "their weapons programme ends, and an arsenal is taken apart over three years"
                    .into()
            }
        }
    }
    pub(crate) fn peace_demand_legal(
        &self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        demand: &Demand,
    ) -> Result<(), String> {
        let state = self.st();
        let them = name(content, giver);
        let minor = |code: &String| {
            state
                .minors
                .get(code)
                .ok_or_else(|| "Unknown regional state.".to_string())
        };
        match demand {
            Demand::Goal(WarGoal::Client) => self.client_legal(content, taker, giver),
            Demand::Goal(_) => Ok(()),
            Demand::Withdraw { state: code } => {
                let m = minor(code)?;
                let place = target_name(content, code);
                match self.holder_of(code) {
                    Some((owner, true)) if &owner == giver => {
                        Err(format!("{place} is annexed; ask for a handover."))
                    }
                    Some((owner, _)) if &owner == giver => Ok(()),
                    _ if m.influence.get(giver).is_some_and(|v| *v >= 20) => Ok(()),
                    _ => Err(format!("{them} has no real position in {place}.")),
                }
            }
            Demand::Realign => Ok(()),
            Demand::ReleaseClient { country } => {
                if country != taker
                    && state
                        .nations
                        .get(country)
                        .is_some_and(|n| n.overlord.as_ref() == Some(giver))
                {
                    Ok(())
                } else {
                    Err(format!("{them} has no such client."))
                }
            }
            Demand::RecogniseOccupation { state: code } => {
                if state
                    .theatre
                    .holdings
                    .get(code)
                    .is_some_and(|h| &h.owner == taker && !h.recognised)
                {
                    Ok(())
                } else {
                    Err("There is no unrecognised occupation there.".into())
                }
            }
            Demand::Cede { state: code } => {
                let m = minor(code)?;
                self.full_nation_refusal(
                    content,
                    code,
                    "Its land changes hands province by province.",
                )?;
                let place = target_name(content, code);
                if state.theatre.campaigns.iter().any(|c| &c.target == code) {
                    return Err(format!("{place} is still being fought over."));
                }
                match self.holder_of(code) {
                    Some((owner, _)) if &owner == giver => Ok(()),
                    None if m.sphere.as_ref() == Some(giver) => Ok(()),
                    _ => Err(format!("{place} is not theirs to give.")),
                }
            }
            Demand::CedeProvince { province } => {
                self.cede_province_legal(content, taker, giver, province)
            }
            Demand::Tribute => {
                let paying = state.theatre.clauses.iter().any(|c| {
                    c.kind == ClauseKind::Tribute && &c.holder == taker && &c.bound == giver
                });
                if paying {
                    Err(format!("{them} already pays every year."))
                } else {
                    Ok(())
                }
            }
            Demand::DemilitarisedZone => {
                let near = content
                    .strategy
                    .as_ref()
                    .is_some_and(|r| r.adjacent(taker, giver));
                if near && self.border_zone(taker, giver).is_none() {
                    Ok(())
                } else {
                    Err("There is no common border to clear.".into())
                }
            }
            Demand::HandsOff { state: code } => {
                let m = minor(code)?;
                let share = |c: &CountryId| m.influence.get(c).copied().unwrap_or(0);
                if self.holder_of(code).is_none() && share(giver) >= 15 && share(taker) >= 15 {
                    Ok(())
                } else {
                    Err(format!(
                        "You do not both compete over {}.",
                        target_name(content, code)
                    ))
                }
            }
            Demand::Prisoners => Ok(()),
            Demand::Recognition => {
                if self.infamy(taker) >= 10 {
                    Ok(())
                } else {
                    Err("Nobody doubts your conduct enough for that to matter.".into())
                }
            }
            Demand::Spoils { country } => {
                let beside = state.wars.iter().any(|w| {
                    w.leads(taker)
                        && w.leads(giver)
                        && w.side(country).is_some()
                        && w.side(country) == w.side(taker)
                        && country != taker
                });
                if beside {
                    Ok(())
                } else {
                    Err(format!(
                        "{} did not fight in this war.",
                        name(content, country)
                    ))
                }
            }
            Demand::NuclearDisarmament => {
                // What nobody has shown stays unsaid: asking would tell the asker.
                let known = self.nuclear_estimate(taker, giver).rank >= NuclearRank::Suspected;
                if known && self.nuclear_nation(giver).disarming.is_none() {
                    Ok(())
                } else {
                    Err(format!("{them} has no known nuclear weapons to give up."))
                }
            }
            Demand::LiftSanctions => {
                if self.sanctioners(taker, giver).is_empty() {
                    Err("Nobody on their side has sanctions on you.".into())
                } else {
                    Ok(())
                }
            }
        }
    }
    /// Every term one side could ask of the other today, cheapest first.
    pub fn possible_peace_demands(
        &self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
    ) -> Vec<Demand> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let mut all: Vec<Demand> = WarGoal::ALL.iter().map(|g| Demand::Goal(*g)).collect();
        all.extend([
            Demand::Realign,
            Demand::Tribute,
            Demand::DemilitarisedZone,
            Demand::Prisoners,
            Demand::Recognition,
            Demand::LiftSanctions,
            Demand::NuclearDisarmament,
        ]);
        for country in state.nations.keys().cloned() {
            all.push(Demand::Spoils {
                country: country.clone(),
            });
            all.push(Demand::ReleaseClient { country });
        }
        for code in state.minors.keys() {
            all.push(Demand::Withdraw {
                state: code.clone(),
            });
            all.push(Demand::RecogniseOccupation {
                state: code.clone(),
            });
            all.push(Demand::Cede {
                state: code.clone(),
            });
            all.push(Demand::HandsOff {
                state: code.clone(),
            });
        }
        all.extend(
            self.contested_provinces(taker, giver)
                .into_iter()
                .map(|province| Demand::CedeProvince { province }),
        );
        all.retain(|d| self.peace_demand_legal(content, taker, giver, d).is_ok());
        all.sort_by_key(|d| (self.demand_price(content, d), d.clone()));
        all
    }
    /// Terms on both sides of the table must be legal and must not contradict each other.
    pub(crate) fn settlement_legal(
        &self,
        content: &Content,
        from: &CountryId,
        other: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Result<(), String> {
        for (taker, giver, list) in [(from, other, demands), (other, from, concessions)] {
            if list.len() > MAX_TERMS {
                return Err(format!("At most {MAX_TERMS} terms on each side."));
            }
            let mut places = std::collections::BTreeSet::new();
            let mut seen = std::collections::BTreeSet::new();
            for d in list {
                self.peace_demand_legal(content, taker, giver, d)?;
                let place = match d {
                    Demand::Withdraw { state } | Demand::Cede { state } => Some(state),
                    Demand::CedeProvince { province } => Some(province),
                    _ => None,
                };
                if !seen.insert(d) || place.is_some_and(|p| !places.insert(p)) {
                    return Err("The same thing is asked for twice.".into());
                }
            }
            let lands = |d: &&Demand| matches!(d, Demand::CedeProvince { .. });
            if list.iter().filter(lands).count() > MAX_CEDED {
                return Err(format!("At most {MAX_CEDED} provinces in one peace."));
            }
        }
        let goals = |list: &[Demand]| list.iter().any(|d| matches!(d, Demand::Goal(_)));
        if goals(demands) && goals(concessions) {
            return Err("Both sides cannot win the war.".into());
        }
        let swap = |list: &[Demand]| list.contains(&Demand::Prisoners);
        if swap(demands) && swap(concessions) {
            return Err("One exchange of prisoners brings everybody home.".into());
        }
        Ok(())
    }
    /// How the other side sees a settlement, with every reason.
    pub fn settlement_acceptance(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let (other, theirs) = if &war.attacker == from {
            (&war.defender, war.score_for(&war.defender))
        } else {
            (&war.attacker, war.score_for(&war.attacker))
        };
        let months = (self.day.units().saturating_sub(war.started.units()) / 30) as i32;
        a.add("Their military position", -theirs);
        a.add("Their war exhaustion", self.nation(other).exhaustion / 2);
        a.add("Length of the war", months.min(24));
        a.add("Hope of a better outcome", -30);
        a.add("Opinions in their cabinet", self.cabinet_mood(war, other));
        let room = self.th().rooms.get(&war.id);
        if room.is_some_and(|r| r.ladder >= 3) {
            a.add("Fear of a nuclear war", 25);
        }
        if room.is_some_and(|r| r.blockade[usize::from(&war.attacker != from)]) {
            a.add("The blockade", 6);
        }
        if self.ceasefire(war.id).is_some() {
            a.add("The guns are silent", 10);
        }
        let price = |taker: &CountryId, d: &Demand| self.term_price(content, war, taker, d);
        // Bringing prisoners home is a term, not a defeat.
        let asked: i32 = demands
            .iter()
            .filter(|d| **d != Demand::Prisoners)
            .map(|d| price(from, d))
            .sum();
        let given: i32 = concessions.iter().map(|d| price(other, d)).sum();
        for d in demands {
            a.add(self.demand_name(content, d), -price(from, d));
        }
        for d in concessions {
            a.add(
                format!("Offered: {}", self.demand_name(content, d)),
                price(other, d),
            );
        }
        if asked > given {
            a.add("Accepting defeat", -15);
            if self.nuclear_power(content, other) {
                a.add("Nuclear deterrent", -25);
            }
        }
        a
    }
    /// What the war so far buys at the table, in points of term prices. Losing, tired
    /// and frightened enemies give more.
    pub fn peace_budget(&self, content: &Content, war: &War, from: &CountryId) -> i32 {
        let other = war.opponent(from);
        let defeat = 15
            + if self.nuclear_power(content, other) {
                25
            } else {
                0
            };
        (self
            .settlement_acceptance(content, war, from, &[], &[])
            .score()
            - defeat)
            .max(0)
    }
    /// The cheapest set of concessions that would end the war today, if any would.
    pub fn lightest_concessions(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
    ) -> Option<Vec<Demand>> {
        let other = war.opponent(from);
        let enough = |list: &[Demand]| {
            self.settlement_legal(content, from, other, &[], list)
                .is_ok()
                && self
                    .settlement_acceptance(content, war, from, &[], list)
                    .accepted()
        };
        if enough(&[]) {
            return Some(vec![]);
        }
        let offers: Vec<Demand> = self
            .possible_peace_demands(content, other, from)
            .into_iter()
            .filter(|d| *d != Demand::Goal(WarGoal::Client))
            // Nobody offers land that the enemy never lost.
            .filter(|d| {
                !matches!(d, Demand::CedeProvince { province }
                    if !self.province_claimed(province, other))
            })
            .collect();
        if let Some(one) = offers.iter().find(|d| enough(std::slice::from_ref(d))) {
            return Some(vec![one.clone()]);
        }
        let mut list: Vec<Demand> = vec![];
        for d in offers.iter().rev() {
            // One humiliation is enough for any treaty.
            if matches!(d, Demand::Goal(_)) && list.iter().any(|x| matches!(x, Demand::Goal(_))) {
                continue;
            }
            list.push(d.clone());
            if self
                .settlement_legal(content, from, other, &[], &list)
                .is_err()
            {
                list.pop();
            } else if enough(&list) {
                return Some(list);
            }
            if list.len() >= MAX_TERMS {
                break;
            }
        }
        None
    }
    /// The most the other side would sign: your own terms with the hardest ones struck out.
    pub fn counter_offer(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Option<Vec<Demand>> {
        let mut left = demands.to_vec();
        while !left.is_empty() {
            let worst = (0..left.len())
                .max_by_key(|i| self.term_price(content, war, from, &left[*i]))
                .expect("term");
            left.remove(worst);
            if self
                .settlement_acceptance(content, war, from, &left, concessions)
                .accepted()
            {
                return Some(left);
            }
        }
        None
    }
    /// Terms a victorious government asks for, up to what its position buys.
    pub fn fitting_demands(&self, content: &Content, war: &War, from: &CountryId) -> Vec<Demand> {
        let other = if &war.attacker == from {
            &war.defender
        } else {
            &war.attacker
        };
        let goal = if &war.attacker == from {
            war.goal
        } else {
            WarGoal::Humiliate
        };
        let mut wishes = vec![Demand::Goal(goal)];
        if !self.nuclear_nation(other).armed() {
            wishes.push(Demand::NuclearDisarmament);
        }
        wishes.extend(self.wanted_provinces(content, war, from));
        let mut places: Vec<Demand> = self
            .possible_peace_demands(content, from, other)
            .into_iter()
            .filter(|d| {
                matches!(
                    d,
                    Demand::RecogniseOccupation { .. }
                        | Demand::Cede { .. }
                        | Demand::ReleaseClient { .. }
                        | Demand::Withdraw { .. }
                )
            })
            .collect();
        places.sort_by_key(|d| {
            let kind = match d {
                Demand::RecogniseOccupation { .. } => 0,
                Demand::Cede { .. } => 1,
                Demand::ReleaseClient { .. } => 2,
                _ => 3,
            };
            (kind, -self.demand_price(content, d), d.clone())
        });
        wishes.extend(places);
        // Neighbours want a quiet border; partners who fought want to be paid.
        wishes.push(Demand::DemilitarisedZone);
        wishes.extend(
            war.partners_of(from)
                .take(1)
                .map(|c| Demand::Spoils { country: c.clone() }),
        );
        wishes.extend([Demand::LiftSanctions, Demand::Realign, Demand::Prisoners]);
        if !wishes.contains(&Demand::Goal(WarGoal::Reparations)) {
            wishes.push(Demand::Tribute);
        }
        let mut chosen: Vec<Demand> = vec![];
        for wish in wishes {
            if chosen.len() >= 4 {
                break;
            }
            let mut next = chosen.clone();
            next.push(wish);
            if self
                .settlement_legal(content, from, other, &next, &[])
                .is_ok()
                && self
                    .settlement_acceptance(content, war, from, &next, &[])
                    .accepted()
            {
                chosen = next;
            }
        }
        chosen
    }
    pub(crate) fn verdict(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Verdict {
        let other = if &war.attacker == from {
            &war.defender
        } else {
            &war.attacker
        };
        // An exchange of prisoners alone makes nobody a victor.
        let worth = |list: &[Demand]| -> i32 {
            list.iter()
                .filter(|d| **d != Demand::Prisoners)
                .map(|d| self.demand_price(content, d))
                .sum()
        };
        let terms = demands
            .iter()
            .map(|d| (from.clone(), other.clone(), d.clone()))
            .chain(
                concessions
                    .iter()
                    .map(|d| (other.clone(), from.clone(), d.clone())),
            )
            .collect();
        Verdict {
            winner: match worth(demands).cmp(&worth(concessions)) {
                std::cmp::Ordering::Greater => Some(from.clone()),
                std::cmp::Ordering::Less => Some(other.clone()),
                std::cmp::Ordering::Equal => None,
            },
            terms,
        }
    }
    /// Carry out one term other than a classic war goal, and say what happened.
    pub(crate) fn fulfil(
        &mut self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        demand: &Demand,
    ) -> String {
        // Terms about the war itself were checked while it was still going on.
        let settled = matches!(
            demand,
            Demand::Spoils { .. }
                | Demand::Prisoners
                | Demand::Recognition
                | Demand::LiftSanctions
                | Demand::CedeProvince { .. }
        );
        if !settled
            && self
                .peace_demand_legal(content, taker, giver, demand)
                .is_err()
        {
            return String::new();
        }
        let them = name(content, giver);
        let us = name(content, taker);
        match demand {
            Demand::Goal(goal) => self.enforce(content, taker, giver, *goal),
            Demand::Withdraw { state } => {
                self.free_state(content, state);
                if let Some(m) = self.st_mut().minors.get_mut(state) {
                    m.influence.remove(giver);
                    if m.sphere.as_ref() == Some(giver) {
                        m.sphere = None;
                    }
                }
                format!("{them} withdraws from {}.", target_name(content, state))
            }
            Demand::Realign => {
                self.lift_sanctions(content, giver, taker);
                self.lift_sanctions(content, taker, giver);
                let state = self.st_mut();
                for r in &mut state.relations {
                    let other = if &r.a == giver {
                        &r.b
                    } else if &r.b == giver {
                        &r.a
                    } else {
                        continue;
                    };
                    if other == taker {
                        r.opinion = (r.opinion + 25).min(100);
                    }
                }
                let hostile: Vec<CountryId> = state
                    .nations
                    .keys()
                    .filter(|c| {
                        *c != taker
                            && *c != giver
                            && state.has_pact(c, giver, Pact::Alliance)
                            && state.opinion(c, taker) <= -20
                    })
                    .cloned()
                    .collect();
                for c in hostile {
                    state
                        .relation_mut(&c, giver)
                        .pacts
                        .retain(|p| *p != Pact::Alliance);
                }
                self.sign_pact(taker, giver, Pact::Nonaggression);
                format!("{them} abandons its hostile policy.")
            }
            Demand::ReleaseClient { country } => {
                let n = self.nation_mut(country);
                n.overlord = None;
                n.overlord_since = None;
                self.leaves_patron(country, giver);
                self.st_mut().shift_opinion(country, taker, 25);
                format!("{} regains its independence.", name(content, country))
            }
            Demand::RecogniseOccupation { state } => {
                if let Some(h) = self.th_mut().holdings.get_mut(state) {
                    h.recognised = true;
                }
                format!(
                    "{them} recognises the occupation of {}.",
                    target_name(content, state)
                )
            }
            Demand::Cede { state } => {
                let place = target_name(content, state);
                if let Some(old) = self.th_mut().holdings.remove(state) {
                    self.occupy(content, taker, state, old.bitterness);
                    if let Some(h) = self.th_mut().holdings.get_mut(state) {
                        h.recognised = true;
                    }
                    self.territory_accounts(content, giver);
                    format!("{place} passes to {}.", name(content, taker))
                } else {
                    if let Some(m) = self.st_mut().minors.get_mut(state) {
                        m.influence.remove(giver);
                        m.influence.values_mut().for_each(|v| *v = (*v).min(20));
                        m.influence.insert(taker.clone(), 70);
                        // Two rivals at 20 leave no room for 70: trim them to fit.
                        m.gain(taker, 0);
                        m.sphere = Some(taker.clone());
                    }
                    format!("{place} enters the sphere of {}.", name(content, taker))
                }
            }
            Demand::CedeProvince { province } => {
                self.cede_province(content, taker, giver, province)
            }
            Demand::Tribute => {
                self.write_clause(taker, giver, ClauseKind::Tribute);
                format!(
                    "{them} pays about {} a year for {CLAUSE_YEARS} years.",
                    money_text(bps(content, giver, TRIBUTE_BPS))
                )
            }
            Demand::DemilitarisedZone => {
                self.write_clause(taker, giver, ClauseKind::DemilitarisedZone);
                format!("{them} pulls its troops back from the border.")
            }
            Demand::HandsOff { state } => {
                if let Some(v) = self
                    .st_mut()
                    .minors
                    .get_mut(state)
                    .and_then(|m| m.influence.get_mut(giver))
                {
                    *v = (*v).min(15);
                }
                self.write_clause(
                    taker,
                    giver,
                    ClauseKind::HandsOff {
                        state: state.clone(),
                    },
                );
                format!(
                    "{them} swears to leave {} alone.",
                    target_name(content, state)
                )
            }
            Demand::Prisoners => {
                for id in [taker, giver] {
                    self.shift_approval(id, 2);
                }
                self.st_mut().shift_opinion(taker, giver, 6);
                "Both sides send their prisoners home.".into()
            }
            Demand::Recognition => {
                self.add_infamy(taker, -5, &format!("Recognised by {them}"));
                self.nation_mut(taker).gain_prestige(3);
                format!("{them} recognises what {us} did.")
            }
            Demand::Spoils { country } => {
                let paid = self.strategy_spend(
                    giver,
                    Account::External,
                    bps(content, giver, 100),
                    "War reparations paid",
                    false,
                );
                let got = self.strategy_receive(country, paid, "War reparations received");
                format!(
                    "{} receives {} as its share.",
                    name(content, country),
                    money_text(got)
                )
            }
            Demand::NuclearDisarmament => {
                self.end_nuclear_programme(content, giver, true);
                self.begin_disarmament(content, giver);
                format!("{them} gives up nuclear weapons.")
            }
            Demand::LiftSanctions => {
                // Lifted as the war closed; see `settle_war`.
                format!("Sanctions on {us} are lifted.")
            }
        }
    }
    /// Put terms in front of the player, or let another government answer them.
    pub(crate) fn offer_settlement(
        &mut self,
        content: &Content,
        from: &CountryId,
        war_id: u64,
        demands: &[Demand],
        concessions: &[Demand],
        answer: Option<&Acceptance>,
    ) {
        let Some(war) = self.st().war(war_id).cloned() else {
            return;
        };
        let other = if &war.attacker == from {
            war.defender.clone()
        } else {
            war.attacker.clone()
        };
        let them = name(content, &other);
        let day = self.day;
        let expires = CampaignDay::new(day.units() + PROPOSAL_DAYS);
        if other == self.player {
            let id = self.st_mut().allocate();
            self.th_mut().offers.push(Settlement {
                id,
                war: war_id,
                from: from.clone(),
                demands: demands.to_vec(),
                concessions: concessions.to_vec(),
                expires,
                kind: SettlementKind::Peace,
            });
            let me = name(content, from);
            self.event(from, false, format!("Peace terms sent to {them}."));
            self.event(
                &other,
                true,
                format!("{me} sends peace terms. Answer by {}.", spelled(expires)),
            );
        } else if answer.is_some_and(Acceptance::accepted) {
            self.event(from, false, format!("{them} signs your terms."));
            let verdict = self.verdict(content, &war, from, demands, concessions);
            self.settle_war(content, war_id, &verdict, "Peace treaty");
        } else {
            self.set_cooldown(from, &other, 30);
            let counter = (from == &self.player)
                .then(|| self.counter_offer(content, &war, from, demands, concessions))
                .flatten();
            if let Some(terms) = counter {
                let id = self.st_mut().allocate();
                let offers = &mut self.th_mut().offers;
                offers.retain(|o| o.war != war_id || o.kind != SettlementKind::Peace);
                // Seen from their side of the table.
                offers.push(Settlement {
                    id,
                    war: war_id,
                    from: other.clone(),
                    demands: concessions.to_vec(),
                    concessions: terms,
                    expires,
                    kind: SettlementKind::Peace,
                });
                self.event(
                    from,
                    false,
                    format!("{them} refuses your terms and makes a counter-offer."),
                );
            } else {
                self.event(from, false, format!("{them} rejects your terms."));
            }
        }
    }
    pub(crate) fn answer_settlement(&mut self, content: &Content, offer: u64, accept: bool) {
        let offers = &mut self.th_mut().offers;
        let Some(index) = offers.iter().position(|o| o.id == offer) else {
            return;
        };
        let offer = offers.remove(index);
        let them = name(content, &offer.from);
        let player = self.player.clone();
        if !accept {
            self.set_cooldown(&player, &offer.from, 30);
            self.event(
                &player,
                false,
                format!("You turn down the terms from {them}; the war goes on."),
            );
            return;
        }
        match offer.kind {
            SettlementKind::Peace => {}
            SettlementKind::Ceasefire => return self.silence_guns(content, offer.war, false),
            SettlementKind::Separate => {
                let leaves = self
                    .st()
                    .war(offer.war)
                    .is_some_and(|w| w.leads(&offer.from));
                let who = if leaves { player } else { offer.from };
                return self.leave_war(content, offer.war, &who);
            }
        }
        if let Some(war) = self.st().war(offer.war).cloned() {
            let verdict = self.verdict(
                content,
                &war,
                &offer.from,
                &offer.demands,
                &offer.concessions,
            );
            self.settle_war(content, offer.war, &verdict, "Peace treaty");
        }
    }

    // ---- Separate peace -----------------------------------------------------------

    /// How `to` sees a peace that takes one junior partner out of a war.
    pub fn separate_acceptance(&self, war: &War, from: &CountryId, to: &CountryId) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Opinion of you", self.st().opinion(from, to) / 5);
        a.add("Their war exhaustion", self.nation(to).exhaustion / 2);
        if war.leads(to) {
            a.add("One enemy fewer", 24);
            a.add("They would rather finish the job", -war.score_for(to) / 4);
        } else {
            let friend = war.leader_of(to);
            a.add("Their side's position", -war.score_for(to) / 2);
            a.add("Leaving a partner in the field", -22);
            a.add(
                "Regard for their partner",
                -self.st().opinion(to, friend).max(0) / 3,
            );
            let months = self.day.units().saturating_sub(war.started.units()) / 30;
            a.add("Length of the war", (months as i32 / 2).min(12));
            if self.nation(to).overlord.as_ref() == Some(friend) {
                a.add("Their patron decides", -100);
            }
        }
        a
    }
    pub(super) fn separate_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        war: u64,
        with: &CountryId,
        q: &mut Quote,
    ) -> Result<(), String> {
        let (w, _) = self.war_side(actor, war)?;
        let them = name(content, with);
        if w.side(with).is_none() || w.side(with) == w.side(actor) {
            return Err(format!("{them} is not your enemy in this war."));
        }
        if w.leads(actor) == w.leads(with) {
            return Err(if w.leads(actor) {
                "The two leaders make peace for everybody at the peace table.".into()
            } else {
                "Talk to the government that leads the other side.".into()
            });
        }
        if let Some(until) = self
            .st()
            .relation(actor, with)
            .and_then(|r| r.cooldown_until)
            .filter(|d| *d > self.day)
        {
            return Err(format!("{them} is not talking until {}.", spelled(until)));
        }
        if let Some(patron) = self
            .nation(actor)
            .overlord
            .as_ref()
            .filter(|p| *p == w.leader_of(actor))
        {
            return Err(format!(
                "{} decides when your war ends.",
                name(content, patron)
            ));
        }
        if with == &self.player
            && self
                .th()
                .offers
                .iter()
                .any(|o| o.war == war && &o.from == actor)
        {
            return Err("Terms are already on the table.".into());
        }
        q.lines = if w.leads(actor) {
            vec![
                format!(
                    "{them} leaves the war; a {}-year truce follows",
                    TRUCE_DAYS / 365
                ),
                format!(
                    "{} loses a partner and will not forget it",
                    name(content, w.opponent(actor))
                ),
            ]
        } else {
            let friend = name(content, w.leader_of(actor));
            vec![
                format!(
                    "You leave the war; a {}-year truce follows",
                    TRUCE_DAYS / 365
                ),
                format!("{friend} fights on without you: −20 opinion, −20 trust"),
            ]
        };
        if with != &self.player {
            let answer = self.separate_acceptance(w, actor, with);
            q.lines.push(if answer.accepted() {
                format!("{them} would agree")
            } else {
                format!("{them} would refuse and close talks for 30 days")
            });
            q.acceptance = Some(answer);
        }
        Ok(())
    }
    pub(super) fn offer_separate(
        &mut self,
        content: &Content,
        id: &CountryId,
        war: u64,
        with: &CountryId,
        answer: Option<&Acceptance>,
    ) {
        let Some(w) = self.st().war(war).cloned() else {
            return;
        };
        let (me, them) = (name(content, id), name(content, with));
        if with == &self.player {
            let expires = CampaignDay::new(self.day.units() + PROPOSAL_DAYS);
            let offer = self.st_mut().allocate();
            self.th_mut().offers.push(Settlement {
                id: offer,
                war,
                from: id.clone(),
                demands: vec![],
                concessions: vec![],
                expires,
                kind: SettlementKind::Separate,
            });
            self.event(id, false, format!("A separate peace is offered to {them}."));
            self.event(
                with,
                true,
                format!(
                    "{me} offers a separate peace. Answer by {}.",
                    spelled(expires)
                ),
            );
        } else if answer.is_some_and(Acceptance::accepted) {
            let junior = if w.leads(id) { with } else { id };
            self.leave_war(content, war, &junior.clone());
        } else {
            self.set_cooldown(id, with, 30);
            self.event(
                id,
                false,
                format!("{them} will not hear of a separate peace."),
            );
        }
    }
    /// One junior partner goes home; the others fight on.
    pub(crate) fn leave_war(&mut self, content: &Content, war: u64, id: &CountryId) {
        let Some(w) = self.st().war(war).cloned() else {
            return;
        };
        let Some(side) = w.side(id).filter(|_| !w.leads(id)) else {
            return;
        };
        let live = self
            .st_mut()
            .wars
            .iter_mut()
            .find(|x| x.id == war)
            .expect("war");
        live.attackers.retain(|c| c != id);
        live.defenders.retain(|c| c != id);
        live.offensives.retain(|c| c != id);
        let truce = CampaignDay::new(self.day.units() + TRUCE_DAYS);
        let enemies = if side { &w.defenders } else { &w.attackers };
        for enemy in enemies {
            self.st_mut().relation_mut(id, enemy).truce_until = Some(truce);
        }
        let player = self.player.clone();
        let theatre = self.th_mut();
        theatre
            .fronts
            .retain(|f| f.war != war || f.primary || !f.sides.contains(id));
        theatre.offers.retain(|o| {
            o.war != war || o.kind != SettlementKind::Separate || &o.from != id && id != &player
        });
        self.post_formations();
        self.blockade_accounts();
        let friend = w.leader_of(id).clone();
        self.incident(id, &friend, "Made a separate peace", -20);
        self.shift_trust(&friend, id, -20);
        self.nation_mut(id).gain_prestige(-3);
        let involved: Vec<&CountryId> = w.attackers.iter().chain(&w.defenders).collect();
        self.world_news(
            &involved,
            &format!(
                "{} makes a separate peace and leaves {} to fight on.",
                name(content, id),
                name(content, &friend)
            ),
        );
    }
    /// Partners who bled for a victory and saw nothing of it remember that.
    pub(crate) fn divide_the_spoils(&mut self, content: &Content, war: &War, verdict: &Verdict) {
        let Some(winner) = &verdict.winner else {
            return;
        };
        let taken: i32 = verdict
            .terms
            .iter()
            .filter(|(taker, ..)| taker == winner)
            .map(|(_, _, d)| self.demand_price(content, d))
            .sum();
        let fought = self.day.units().saturating_sub(war.started.units()) >= 90;
        let partners: Vec<CountryId> = war.partners_of(winner).cloned().collect();
        for p in partners {
            let paid = verdict
                .terms
                .iter()
                .any(|(.., d)| matches!(d, Demand::Spoils { country } if country == &p));
            if paid {
                self.incident(winner, &p, "Shared the spoils of victory", 8);
            } else if fought && taken >= 45 {
                self.incident(winner, &p, "Kept the spoils of victory", -8);
                self.shift_trust(&p, winner, -5);
                self.event(
                    &p,
                    p == self.player,
                    format!(
                        "{} keeps everything the war has won. Your soldiers come home with nothing.",
                        name(content, winner)
                    ),
                );
            }
        }
    }
}
