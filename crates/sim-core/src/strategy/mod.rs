//! Grand-strategy layer (rules 42): influence, envoys, spheres, agendas, decision
//! events, treaties, forces and wars.
//!
//! The layer sits beside the accounting simulation. Every credit it moves goes
//! through the shared ledger and budget book, every order through the shared
//! command journal, and every random draw is an indexed hash of the campaign seed,
//! so campaigns replay exactly. No power is ever deleted: it can lose provinces
//! but never its capital. Smaller states can be occupied, made protectorates or annexed.
mod actions;
mod ai;
mod cheats;
mod cities;
mod constitution;
mod definition;
mod economy;
mod economy_borders;
mod economy_budget;
mod economy_campaign;
mod economy_groups;
mod economy_nature;
mod economy_orders;
mod economy_research;
mod economy_start;
mod explain;
mod finance;
mod focus;
mod handover;
mod independence;
mod industry;
mod lag;
mod nuclear;
mod politics;
mod population;
mod provinces;
mod rebellion;
mod roster;
mod routes;
mod runtime;
mod shocks;
mod statecraft;
mod stories;
mod theatre;
mod trade;
mod unions;
mod views;
mod war;
pub use cheats::*;
pub use cities::*;
pub use constitution::*;
pub use definition::*;
pub use economy::*;
pub use economy_borders::*;
pub use economy_campaign::*;
pub use economy_orders::*;
pub use economy_research::*;
pub use economy_start::*;
pub use explain::*;
pub use finance::*;
pub use focus::*;
pub use handover::*;
pub use independence::*;
pub use industry::*;
pub use lag::*;
pub use nuclear::*;
pub use politics::*;
pub use population::*;
pub use provinces::*;
pub use rebellion::*;
pub use roster::*;
pub use routes::*;
pub use shocks::*;
pub use statecraft::*;
pub use stories::*;
pub use theatre::*;
pub use trade::*;
pub use unions::*;
pub use views::*;

use crate::*;
use economy_borders::coarse;
use provinces::portion;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const STRATEGY_RULES: u32 = 42;
/// One influence point is stored as 100 centi-points.
pub const INFLUENCE_CAP: i32 = 40_000;
/// Influence a government can hold before unused goodwill starts to fade.
pub const INFLUENCE_COMFORT: i32 = 100;
/// Hundredths of influence a day per posted envoy and per alliance.
pub const ENVOY_UPKEEP: i32 = 5;
pub const ALLIANCE_UPKEEP: i32 = 4;
/// Yearly upkeep as a share of what the standing forces would cost to raise.
pub const FORCE_UPKEEP_PERCENT: i64 = 8;
/// Cash above this many basis points of GDP attracts departmental spending.
pub const IDLE_CASH_BPS: i32 = 600;
/// Share of that excess spent per year.
pub const IDLE_CASH_PERCENT: i64 = 120;
/// Ledger reasons for the bills a strategic month settles.
pub(crate) const MONTHLY_COSTS: [&str; 3] = [
    "Force upkeep and mobilisation",
    "Departmental purchases abroad from idle cash",
    "Tribute, sanctions and programme costs",
];
pub const SPHERE_THRESHOLD: i32 = 60;
pub const SPHERE_LOSS: i32 = 45;
pub const RECRUIT_POINTS: i32 = 4;
pub const MAX_RECRUITS: usize = 3;
pub const PROPOSAL_DAYS: u32 = 45;
/// Days before the same power can offer the same state another development deal.
pub const DEAL_DAYS: u32 = 270;
pub const DEAL_STABILITY: i32 = 5;
pub const DECISION_DAYS: u32 = 60;
pub const TRUCE_DAYS: u32 = 1095;
/// Days that must be banked before an ambition counts as secured: about ten years.
pub const AMBITION_DAYS: u32 = 3650;

/// "25 March 2000", for text that players read.
pub(crate) fn spelled(day: CampaignDay) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let iso = date(day);
    let mut parts = iso.split('-').map(|n| n.parse::<usize>().unwrap_or(1));
    let (year, month, day) = (
        parts.next().unwrap_or(2000),
        parts.next().unwrap_or(1),
        parts.next().unwrap_or(1),
    );
    format!("{day} {} {year}", MONTHS[(month - 1).min(11)])
}
macro_rules! simple_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident => $label:expr),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($v),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$v),+];
            pub fn label(self) -> &'static str { match self { $(Self::$v => $label),+ } }
        }
    };
}
/// Lets the system modules below declare their own labelled enumerations.
pub(crate) use simple_enum;
simple_enum!(Difficulty { Relaxed => "Relaxed", Standard => "Standard", Ruthless => "Ruthless" });
simple_enum!(
    /// A freely chosen long-term victory path.
    Ambition { Prosperity => "Golden Age", Concert => "Concert of Nations", Hegemony => "First Among Powers" }
);
simple_enum!(Pact { Alliance => "Alliance", Trade => "Trade agreement", Nonaggression => "Non-aggression pact", Sanctions => "Sanctions" });
simple_enum!(Branch { Army => "Army", Navy => "Navy", Air => "Air force" });
simple_enum!(Mobilisation { Peacetime => "Peacetime", Heightened => "Heightened alert", Mobilised => "Full mobilisation" });
simple_enum!(Stance { Defensive => "Hold the line", Balanced => "Balanced", Offensive => "All-out offensive" });
simple_enum!(WarGoal { Humiliate => "Humiliate", Reparations => "Reparations", Disarm => "Disarmament", Client => "Client state" });
simple_enum!(PeaceTerms { Enforce => "Enforce war goal", White => "White peace", Concede => "Concede defeat" });

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StrategyState {
    pub difficulty: Difficulty,
    pub ambition: Ambition,
    /// Days banked towards the ambition: one gained while every goal is met, one lost
    /// while any is not.
    pub ambition_days: u32,
    pub ambition_won: Option<CampaignDay>,
    pub tension: i32,
    pub next_id: u64,
    pub nations: BTreeMap<CountryId, Nation>,
    /// Sorted by (a, b) with a < b; absent pairs start neutral.
    pub relations: Vec<Relation>,
    pub minors: BTreeMap<String, Minor>,
    pub wars: Vec<War>,
    pub concluded: Vec<ConcludedWar>,
    pub interventions: Vec<Intervention>,
    /// Decisions awaiting the player's government.
    pub decisions: Vec<PendingDecision>,
    pub proposals: Vec<Proposal>,
    /// Event ID to the last day it appeared for the player.
    pub event_history: BTreeMap<String, CampaignDay>,
    pub achievements: BTreeMap<String, CampaignDay>,
    /// Quarterly score history of every nation, for the ledger graph.
    pub score_history: Vec<ScoreRecord>,
    pub politics: PoliticsState,
    pub industry: IndustryState,
    pub statecraft: StatecraftState,
    pub theatre: TheatreState,
    #[serde(default)]
    pub trade: TradeState,
    #[serde(default)]
    pub stories: StoryState,
    pub finance: FinanceState,
    pub focuses: FocusState,
    pub nuclear: NuclearState,
    #[serde(default)]
    pub provinces: ProvinceState,
    #[serde(default)]
    pub unions: UnionsState,
    /// Who lives where, how old they are and what they do.
    #[serde(default, skip_serializing_if = "PopulationState::is_empty")]
    pub population: SharedPopulation,
    /// Goods, buildings, markets and purses of every country.
    #[serde(default, skip_serializing_if = "EcoState::is_empty")]
    pub economy: SharedEconomy,
    /// Anger in the provinces, uprisings and civil wars.
    #[serde(default, skip_serializing_if = "RebelState::is_empty")]
    pub rebels: RebelState,
    /// Movements for self-rule and independence.
    #[serde(default, skip_serializing_if = "IndependenceState::is_empty")]
    pub independence: IndependenceState,
    /// Constitutions, political culture and state capacity.
    #[serde(default)]
    pub charters: CharterState,
    /// Names, growth and ruins of cities, where they differ from the table.
    #[serde(default, skip_serializing_if = "CityState::is_empty")]
    pub cities: CityState,
    /// Every time the player left one government for another, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub handovers: Vec<Handover>,
    /// Cheats the player left switched on.
    #[serde(default, skip_serializing_if = "CheatState::is_empty")]
    pub cheats: CheatState,
    /// Sea routes, pipelines and power stations.
    #[serde(default)]
    pub routes: RouteState,
    /// Disasters, epidemics, protection against them and the climate.
    #[serde(default, skip_serializing_if = "ShockState::is_empty")]
    pub shocks: ShockState,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScoreRecord {
    pub day: CampaignDay,
    pub scores: BTreeMap<CountryId, i32>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Nation {
    /// Hundredths of a point.
    pub influence: i32,
    pub prestige: i32,
    pub army: i32,
    pub navy: i32,
    pub air: i32,
    /// Sum of force points the ordinary budget already sustains.
    pub baseline_force: i32,
    pub readiness: i32,
    pub mobilisation: Mobilisation,
    pub stance: Stance,
    pub exhaustion: i32,
    pub recruits: Vec<Recruit>,
    pub agenda: Option<ActiveAgenda>,
    pub completed: Vec<String>,
    pub modifiers: Vec<Modifier>,
    pub envoys: Vec<Envoy>,
    pub overlord: Option<CountryId>,
    pub overlord_since: Option<CampaignDay>,
    pub disarmed_until: Option<CampaignDay>,
    /// State capacity changed by agendas and decisions rather than policy delivery.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capacity_changes: Vec<CapacityChange>,
    /// Approval points households now take for granted after a run of good delivery.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub expectations: i32,
    /// Slow results of taxes and spending; set at the first monthly review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_run: Option<LongRun>,
}
fn is_zero(v: &i32) -> bool {
    *v == 0
}
/// Audit record that lets settled reports reconcile with historical policy levels.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapacityChange {
    pub day: CampaignDay,
    /// The next command identity when the change took effect.
    pub before: CommandId,
    /// `energy_capacity`, `food_capacity` or `administration`.
    pub field: String,
    pub after: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Recruit {
    pub branch: Branch,
    pub points: i32,
    pub started: CampaignDay,
    pub ready: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveAgenda {
    pub id: String,
    pub started: CampaignDay,
    pub ready: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Modifier {
    pub kind: EffectKind,
    pub amount: i32,
    pub until: Option<CampaignDay>,
    pub source: String,
    /// The full amount while the change is still settling in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub growing_to: Option<i32>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Envoy {
    /// A major power ID or a regional state code.
    pub target: String,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Relation {
    pub a: CountryId,
    pub b: CountryId,
    pub opinion: i32,
    pub pacts: Vec<Pact>,
    /// The government that imposed sanctions, when present.
    pub sanctioned_by: Option<CountryId>,
    pub truce_until: Option<CampaignDay>,
    /// Limits repeated denunciations, aid and refused offers.
    pub cooldown_until: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Minor {
    /// Share of alignment held by each interested power; totals at most 100.
    pub influence: BTreeMap<CountryId, i32>,
    pub sphere: Option<CountryId>,
    pub stability: i32,
    /// When each power may offer another development deal here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub next_deal: BTreeMap<CountryId, CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct War {
    pub id: u64,
    pub attacker: CountryId,
    pub defender: CountryId,
    pub attackers: Vec<CountryId>,
    pub defenders: Vec<CountryId>,
    pub goal: WarGoal,
    pub started: CampaignDay,
    /// Attacker's position, -100 (repelled) through 100 (capitulation).
    pub score: i32,
    pub battles: Vec<Battle>,
    pub attacker_losses: i64,
    pub defender_losses: i64,
    /// Belligerents that ordered an offensive for the next weekly engagement.
    pub offensives: Vec<CountryId>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Battle {
    pub day: CampaignDay,
    pub change: i32,
    pub name: String,
    pub attacker_losses: i64,
    pub defender_losses: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConcludedWar {
    pub attacker: CountryId,
    pub defender: CountryId,
    pub started: CampaignDay,
    pub ended: CampaignDay,
    pub outcome: String,
    /// Absent after a negotiated or imposed white peace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winner: Option<CountryId>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Intervention {
    pub actor: CountryId,
    pub target: String,
    pub started: CampaignDay,
    pub ready: CampaignDay,
    pub chance: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingDecision {
    pub id: u64,
    pub event: String,
    pub day: CampaignDay,
    pub expires: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Pact(Pact),
    CallToArms { war: u64 },
    Peace { war: u64, terms: PeaceTerms },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Proposal {
    pub id: u64,
    pub from: CountryId,
    pub kind: ProposalKind,
    pub expires: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StrategyAction {
    Configure {
        difficulty: Difficulty,
        ambition: Ambition,
    },
    /// Leave this government to the computer and lead another from today.
    TakeOver {
        country: CountryId,
    },
    /// The older name for starting a national focus.
    StartAgenda {
        agenda: String,
    },
    /// Everything else about the national plan.
    Focus(FocusOrder),
    ResolveDecision {
        decision: u64,
        option: usize,
    },
    AssignEnvoy {
        target: String,
    },
    RecallEnvoy {
        target: String,
    },
    ProposePact {
        target: CountryId,
        pact: Pact,
    },
    BreakPact {
        target: CountryId,
        pact: Pact,
    },
    Respond {
        proposal: u64,
        accept: bool,
    },
    Denounce {
        target: CountryId,
    },
    SendAid {
        target: CountryId,
    },
    Destabilise {
        target: CountryId,
    },
    Recruit {
        branch: Branch,
    },
    Mobilise {
        level: Mobilisation,
    },
    SetStance {
        stance: Stance,
    },
    DeclareWar {
        target: CountryId,
        goal: WarGoal,
    },
    LaunchOffensive {
        war: u64,
    },
    SeekPeace {
        war: u64,
        terms: PeaceTerms,
    },
    Intervene {
        target: String,
    },
    /// Roads, clinics and loans for a regional state, in exchange for its ear.
    Develop {
        target: String,
    },
    Politics(PoliticsOrder),
    Industry(IndustryOrder),
    Statecraft(StatecraftOrder),
    Theatre(TheatreOrder),
    Trade(TradeOrder),
    Finance(FinanceOrder),
    /// Weapons, programmes, treaties about them, and the order nobody wants to give.
    Nuclear(NuclearOrder),
    /// Where to build, what to connect, and building in the provinces of others.
    Province(ProvinceOrder),
    /// Passages, pipelines and power stations.
    Route(RouteOrder),
    /// Disasters, epidemics, protection against them and the climate.
    Shock(ShockOrder),
    Population(PopulationOrder),
    /// Buildings, methods, owners, subsidies and duties.
    Economy(EcoOrder),
    /// Ladders, unions and federations, and ways out of them.
    Union(UnionOrder),
    /// Uprisings at home, and other people's civil wars.
    Rebellion(RebelOrder),
    Charter(CharterOrder),
    /// Answers to movements for self-rule and independence.
    SelfRule(SelfRuleOrder),
    /// Typed into the console by the player.
    Cheat(CheatOrder),
}

impl Nation {
    pub fn modifier(&self, kind: EffectKind) -> i32 {
        self.modifiers
            .iter()
            .filter(|m| m.kind == kind)
            .map(|m| m.amount)
            .sum()
    }
    /// Keep exactly one lasting modifier per source and kind; zero removes it.
    pub(crate) fn set_modifier(&mut self, source: &str, kind: EffectKind, amount: i32) {
        self.modifiers
            .retain(|m| m.source != source || m.kind != kind);
        if amount != 0 {
            self.modifiers.push(Modifier {
                kind,
                amount,
                until: None,
                source: source.into(),
                growing_to: None,
            });
        }
    }
    /// As [`Self::set_modifier`], for changes that need half a year to settle in.
    pub(crate) fn grow_modifier(&mut self, source: &str, kind: EffectKind, amount: i32) {
        self.set_modifier(source, kind, amount);
        if let Some(m) = self.modifiers.last_mut()
            && amount != 0
        {
            m.settle_in();
        }
    }
    pub fn force(&self, branch: Branch) -> i32 {
        match branch {
            Branch::Army => self.army,
            Branch::Navy => self.navy,
            Branch::Air => self.air,
        }
    }
    pub(crate) fn force_mut(&mut self, branch: Branch) -> &mut i32 {
        match branch {
            Branch::Army => &mut self.army,
            Branch::Navy => &mut self.navy,
            Branch::Air => &mut self.air,
        }
    }
    pub fn total_force(&self) -> i32 {
        self.army + self.navy + self.air
    }
    pub(crate) fn gain_influence(&mut self, centi: i32) {
        self.influence = self.influence.saturating_add(centi).clamp(0, INFLUENCE_CAP);
    }
    pub(crate) fn gain_prestige(&mut self, points: i32) {
        self.prestige = (self.prestige + points).clamp(0, 100);
    }
}
impl StrategyState {
    pub fn opening(content: &Content) -> Option<Self> {
        let rules = content.strategy.as_ref()?;
        let start = content.start_day().ok()?;
        let mut nations = rules
            .nations
            .iter()
            .map(|p| {
                (
                    p.country.clone(),
                    Nation {
                        influence: 6000,
                        prestige: p.prestige,
                        army: p.army,
                        navy: p.navy,
                        air: p.air,
                        baseline_force: p.army + p.navy + p.air,
                        readiness: 50,
                        mobilisation: Mobilisation::Peacetime,
                        stance: Stance::Balanced,
                        exhaustion: 0,
                        recruits: vec![],
                        agenda: None,
                        completed: vec![],
                        modifiers: p
                            .trait_effects
                            .iter()
                            .map(|e| Modifier {
                                kind: e.kind,
                                amount: e.amount,
                                until: None,
                                source: p.trait_name.clone(),
                                growing_to: None,
                            })
                            .collect(),
                        envoys: vec![],
                        overlord: None,
                        overlord_since: None,
                        disarmed_until: None,
                        capacity_changes: vec![],
                        expectations: 0,
                        long_run: None,
                    },
                )
            })
            .collect();
        let focuses = FocusState::opening(&mut nations, start);
        let relations = rules
            .relations
            .iter()
            .map(|r| Relation {
                a: r.a.clone(),
                b: r.b.clone(),
                opinion: r.opinion,
                pacts: r.pacts.clone(),
                // Opening sanctions are authored as Western measures.
                sanctioned_by: r
                    .pacts
                    .contains(&Pact::Sanctions)
                    .then(|| Self::opening_imposer(&r.a, &r.b)),
                truce_until: None,
                cooldown_until: None,
            })
            .collect();
        let minors = rules
            .minors
            .iter()
            .map(|m| {
                let mut state = Minor {
                    influence: m.leanings.clone(),
                    sphere: None,
                    stability: m.stability,
                    next_deal: BTreeMap::new(),
                };
                state.sphere = state
                    .leader()
                    .filter(|(_, v)| *v >= SPHERE_THRESHOLD)
                    .map(|(id, _)| id);
                (m.code.clone(), state)
            })
            .collect();
        let mut state = Self {
            difficulty: Difficulty::Standard,
            ambition: Ambition::Prosperity,
            ambition_days: 0,
            ambition_won: None,
            tension: 12,
            next_id: 1,
            nations,
            relations,
            minors,
            wars: vec![],
            concluded: vec![],
            interventions: vec![],
            decisions: vec![],
            proposals: vec![],
            event_history: BTreeMap::new(),
            achievements: BTreeMap::new(),
            score_history: vec![],
            politics: PoliticsState::opening(content),
            industry: IndustryState::opening(content),
            statecraft: StatecraftState::opening(content),
            theatre: TheatreState::opening(content),
            trade: TradeState::opening(content),
            stories: StoryState::default(),
            finance: FinanceState::opening(content),
            focuses,
            nuclear: NuclearState::opening(content),
            provinces: ProvinceState::default(),
            population: SharedPopulation::default(),
            economy: SharedEconomy::default(),
            unions: UnionsState::opening(content),
            rebels: RebelState::default(),
            independence: IndependenceState::default(),
            charters: CharterState::opening(content),
            cities: CityState::default(),
            handovers: vec![],
            cheats: CheatState::default(),
            routes: RouteState::default(),
            shocks: ShockState::default(),
        };
        state.provinces = ProvinceState::opening(content, &state.industry);
        if let Some(t) = state.nuclear.opening_treaty(state.next_id, start) {
            state.next_id += 1;
            state.statecraft.treaties.push(t);
        }
        state
            .relations
            .sort_by(|x, y| (&x.a, &x.b).cmp(&(&y.a, &y.b)));
        state.trade.open_with(&mut state.industry.labs, start);
        debug_assert!(start <= CampaignDay::new(MAX_DAY));
        Some(state)
    }
    fn opening_imposer(a: &CountryId, b: &CountryId) -> CountryId {
        if b.0 == "USA" || (b.0 == "GBR" && a.0 != "USA") {
            b.clone()
        } else {
            a.clone()
        }
    }
    pub(crate) fn allocate(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn key<'a>(x: &'a CountryId, y: &'a CountryId) -> (&'a CountryId, &'a CountryId) {
        if x < y { (x, y) } else { (y, x) }
    }
    pub fn relation(&self, x: &CountryId, y: &CountryId) -> Option<&Relation> {
        let (a, b) = Self::key(x, y);
        self.relations
            .binary_search_by(|r| (&r.a, &r.b).cmp(&(a, b)))
            .ok()
            .map(|i| &self.relations[i])
    }
    pub(crate) fn relation_mut(&mut self, x: &CountryId, y: &CountryId) -> &mut Relation {
        debug_assert_ne!(x, y, "a government has no relations with itself");
        let (a, b) = Self::key(x, y);
        let index = match self
            .relations
            .binary_search_by(|r| (&r.a, &r.b).cmp(&(a, b)))
        {
            Ok(i) => i,
            Err(i) => {
                self.relations.insert(
                    i,
                    Relation {
                        a: a.clone(),
                        b: b.clone(),
                        opinion: 0,
                        pacts: vec![],
                        sanctioned_by: None,
                        truce_until: None,
                        cooldown_until: None,
                    },
                );
                i
            }
        };
        &mut self.relations[index]
    }
    pub fn opinion(&self, x: &CountryId, y: &CountryId) -> i32 {
        self.relation(x, y).map_or(0, |r| r.opinion)
    }
    pub(crate) fn shift_opinion(&mut self, x: &CountryId, y: &CountryId, by: i32) {
        // The yes votes for a condemnation can include its own target.
        if x == y {
            return;
        }
        let r = self.relation_mut(x, y);
        r.opinion = (r.opinion + by).clamp(-100, 100);
    }
    pub fn has_pact(&self, x: &CountryId, y: &CountryId, pact: Pact) -> bool {
        self.relation(x, y).is_some_and(|r| r.pacts.contains(&pact))
    }
    pub fn partners(&self, id: &CountryId, pact: Pact) -> Vec<CountryId> {
        self.relations
            .iter()
            .filter(|r| r.pacts.contains(&pact) && (&r.a == id || &r.b == id))
            .map(|r| if &r.a == id { r.b.clone() } else { r.a.clone() })
            .collect()
    }
    pub fn war(&self, id: u64) -> Option<&War> {
        self.wars.iter().find(|w| w.id == id)
    }
    pub fn at_war(&self, x: &CountryId, y: &CountryId) -> bool {
        self.wars.iter().any(|w| w.opposes(x, y))
    }
    pub fn wars_of(&self, id: &CountryId) -> impl Iterator<Item = &War> {
        let id = id.clone();
        self.wars.iter().filter(move |w| w.side(&id).is_some())
    }
    pub fn sphere_members<'a>(&'a self, id: &'a CountryId) -> impl Iterator<Item = &'a String> {
        self.minors
            .iter()
            .filter(move |(_, m)| m.sphere.as_ref() == Some(id))
            .map(|(code, _)| code)
    }
    pub fn clients<'a>(&'a self, id: &'a CountryId) -> impl Iterator<Item = &'a CountryId> {
        self.nations
            .iter()
            .filter(move |(_, n)| n.overlord.as_ref() == Some(id))
            .map(|(c, _)| c)
    }
}
impl War {
    /// The leader on the other side of the table from one leader.
    pub fn opponent(&self, id: &CountryId) -> &CountryId {
        if &self.attacker == id {
            &self.defender
        } else {
            &self.attacker
        }
    }
    /// The leader of the side a belligerent fights on.
    pub fn leader_of(&self, id: &CountryId) -> &CountryId {
        if self.attackers.contains(id) {
            &self.attacker
        } else {
            &self.defender
        }
    }
    /// Everyone who fights beside one leader.
    pub fn partners_of<'a>(&'a self, id: &'a CountryId) -> impl Iterator<Item = &'a CountryId> {
        let side = if self.attackers.contains(id) {
            &self.attackers
        } else {
            &self.defenders
        };
        side.iter().filter(move |c| *c != id)
    }
    /// `Some(true)` for the attacking side.
    pub fn side(&self, id: &CountryId) -> Option<bool> {
        if self.attackers.contains(id) {
            Some(true)
        } else if self.defenders.contains(id) {
            Some(false)
        } else {
            None
        }
    }
    pub fn opposes(&self, x: &CountryId, y: &CountryId) -> bool {
        matches!((self.side(x), self.side(y)), (Some(a), Some(b)) if a != b)
    }
    /// War score from one belligerent's point of view.
    pub fn score_for(&self, id: &CountryId) -> i32 {
        if self.side(id) == Some(false) {
            -self.score
        } else {
            self.score
        }
    }
    pub fn leads(&self, id: &CountryId) -> bool {
        &self.attacker == id || &self.defender == id
    }
}
impl Minor {
    pub fn leader(&self) -> Option<(CountryId, i32)> {
        let mut best: Option<(&CountryId, i32)> = None;
        for (id, v) in &self.influence {
            if best.is_none_or(|(_, top)| *v > top) {
                best = Some((id, *v));
            }
        }
        best.map(|(id, v)| (id.clone(), v))
    }
    /// Raise one power's share; once the total passes 100 the strongest rival yields.
    pub(crate) fn gain(&mut self, id: &CountryId, points: i32) {
        let own = self.influence.entry(id.clone()).or_insert(0);
        *own = (*own + points).clamp(0, 100);
        loop {
            let total: i32 = self.influence.values().sum();
            if total <= 100 {
                break;
            }
            let rival = self
                .influence
                .iter()
                .filter(|(c, v)| *c != id && **v > 0)
                .max_by_key(|(_, v)| **v)
                .map(|(c, _)| c.clone());
            let Some(rival) = rival else {
                break;
            };
            let v = self.influence.get_mut(&rival).expect("rival share");
            *v -= (total - 100).min(*v);
        }
        self.influence.retain(|_, v| *v > 0);
    }
}
