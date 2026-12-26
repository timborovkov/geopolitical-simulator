//! Trade policy, reserves and research of the powers, and their industry by group of goods.
//!
//! Tariffs, sanctions, agreements, wars, stories and cities speak of fourteen groups of goods.
//! The economy of buildings and markets sets the figures by group after every week; nothing
//! here makes, prices or sells anything by itself. The opening shares, needs and technologies
//! are AUTHORED GAME VALUES, not statistics.
use super::*;

mod ai;
mod events;
mod goods;
mod home;
mod labs;
mod labs_ai;
mod market;
mod moments;
mod orders;
mod projects;
mod research;
mod techs;
mod tree;
pub use events::{MarketEvent, Shock};
pub use goods::*;
pub use home::*;
pub use labs::*;
pub(super) use labs_ai::{Character, character_of, has_character};
pub(super) use market::tie_weight;
pub use market::{Origin, SMOKE, Supplier, region_share};
pub use moments::*;
pub use projects::*;
pub use research::*;
pub use techs::*;
pub use tree::TECHS;

/// Value of one level of a group of goods, in basis points of opening output.
pub const PLANT_BPS: i64 = 40;
pub const TARIFFS: [i32; 4] = [0, 10, 20, 35];
pub const RESERVE_DAYS: [i32; 4] = [0, 30, 60, 90];
#[derive(
    Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "snake_case")]
pub enum ExportControl {
    #[default]
    Open,
    Quota,
    Ban,
}
impl ExportControl {
    pub const ALL: [Self; 3] = [Self::Open, Self::Quota, Self::Ban];
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Free to export",
            Self::Quota => "Export quota",
            Self::Ban => "Export ban",
        }
    }
    /// Percent of a surplus that may leave the country.
    pub fn percent(self) -> i64 {
        match self {
            Self::Open => 100,
            Self::Quota => 50,
            Self::Ban => 0,
        }
    }
}
/// A targeted refusal to sell one good to one power.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Embargo {
    pub target: CountryId,
    pub good: Good,
    pub since: CampaignDay,
    /// Days other sellers need to step in; zero stands for the ordinary 400.
    #[serde(default, skip_serializing_if = "is_zero_days")]
    pub replace_days: u32,
}
fn is_zero_days(v: &u32) -> bool {
    *v == 0
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NationIndustry {
    /// Plants by group on the scale of 2000, with what was built and lost since.
    pub levels: [i32; GOODS],
    /// Yearly output at base prices.
    pub made: [i64; GOODS],
    /// Yearly needs of industry, households, the state and the forces.
    pub need: [i64; GOODS],
    /// What foreign suppliers actually deliver, a year.
    pub imported: [i64; GOODS],
    /// What foreign buyers actually take, a year.
    pub exported: [i64; GOODS],
    /// Needs met, in thousandths.
    pub supply: [i32; GOODS],
    pub stock: [i64; GOODS],
    pub reserve_days: [i32; GOODS],
    pub tariffs: [i32; GOODS],
    pub controls: [ExportControl; GOODS],
    pub embargoes: Vec<Embargo>,
    /// Smoke on the first day, against which the public judges.
    pub usual_smoke: i64,
    pub research: ResearchState,
    /// Profit in thousandths of sales, by group of goods.
    #[serde(default)]
    pub margins: [i32; GOODS],
    /// Prices and pay inside the country.
    #[serde(default)]
    pub home: HomeMarket,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndustryState {
    /// Price index times 100: 10 000 is the ordinary level.
    pub prices: [i32; GOODS],
    /// Yearly quantities made and wanted in the whole world.
    pub supply: [i64; GOODS],
    pub demand: [i64; GOODS],
    /// What the smaller states together sell abroad in a year.
    pub rest_exports: [i64; GOODS],
    /// Thousandths of the smaller states' oil held back by a producers' agreement.
    #[serde(default)]
    pub oil_cut: i32,
    /// Prices every thirty days, oldest first.
    pub history: Vec<[i32; GOODS]>,
    pub events: Vec<MarketEvent>,
    pub nations: BTreeMap<CountryId, NationIndustry>,
    /// Technology to the first government that finished it.
    pub discovered: BTreeMap<String, CountryId>,
    #[serde(default)]
    pub labs: LabState,
    /// Whether the laboratories have opened.
    #[serde(default)]
    pub opened: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndustryOrder {
    SetTariff { good: Good, percent: i32 },
    SetExports { good: Good, control: ExportControl },
    Embargo { target: CountryId, good: Good },
    LiftEmbargo { target: CountryId, good: Good },
    SetReserve { good: Good, days: i32 },
    SellReserve { good: Good },
    Research { tech: String },
    ShelveResearch { tech: String },
    FundResearch { level: ScienceBudget },
    Lab(LabOrder),
}

impl NationIndustry {
    fn opening(id: &CountryId) -> Self {
        let p = industry_profile(id);
        Self {
            margins: [0; GOODS],
            levels: p.levels,
            made: [0; GOODS],
            need: [0; GOODS],
            imported: [0; GOODS],
            exported: [0; GOODS],
            supply: [1000; GOODS],
            stock: [0; GOODS],
            reserve_days: [0; GOODS],
            tariffs: [0; GOODS],
            controls: [ExportControl::Open; GOODS],
            embargoes: vec![],
            usual_smoke: 0,
            research: ResearchState::opening(p),
            home: HomeMarket::default(),
        }
    }
}
impl IndustryState {
    pub(in crate::strategy) fn opening(content: &Content) -> Self {
        let Some(rules) = &content.strategy else {
            return Self::default();
        };
        Self {
            prices: [10_000; GOODS],
            supply: [0; GOODS],
            demand: [0; GOODS],
            rest_exports: [0; GOODS],
            oil_cut: 0,
            history: vec![[10_000; GOODS]],
            events: vec![],
            nations: rules
                .nations
                .iter()
                .map(|n| (n.country.clone(), NationIndustry::opening(&n.country)))
                .collect(),
            discovered: opening_discoveries(rules),
            labs: LabState::default(),
            opened: false,
        }
    }
}
/// Who had each technology first when the campaign began.
fn opening_discoveries(rules: &StrategyDefinition) -> BTreeMap<String, CountryId> {
    let mut found: BTreeMap<String, CountryId> = TECHS
        .iter()
        .filter(|t| t.era == 0)
        .map(|t| (t.key.to_string(), CountryId("USA".into())))
        .collect();
    // An older campaign has no place for countries that were added later.
    let plays = |id: &str| rules.nation(&CountryId(id.into())).is_some();
    for p in industry_profiles().filter(|p| plays(p.id)) {
        for key in p.techs {
            found
                .entry(key.to_string())
                .or_insert_with(|| CountryId(p.id.into()));
        }
    }
    found
}
impl World {
    /// Every day, after agendas, recruits and wars have moved.
    pub(in crate::strategy) fn industry_daily(&mut self, content: &Content, ids: &[CountryId]) {
        self.step_market_events();
        self.step_research(content, ids);
        self.labs_daily(content, ids);
        if !self.st().industry.opened {
            self.st_mut().industry.opened = true;
            self.open_laboratories(ids);
            self.settle_industry_modifiers(ids);
        }
    }
    /// Every thirtieth day, after the strategic cash settlement.
    pub(in crate::strategy) fn industry_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.trade_friction(content, ids);
        self.settle_industry_modifiers(ids);
        self.labs_monthly(content, ids);
        for id in ids {
            self.home_strikes(id);
        }
        let industry = &mut self.st_mut().industry;
        for n in industry.nations.values_mut() {
            n.home.keep_month();
        }
        industry.history.push(industry.prices);
        if industry.history.len() > 60 {
            industry.history.remove(0);
        }
    }
    pub(in crate::strategy) fn industry_validate(&self, _content: &Content) -> Result<(), String> {
        let fail = |what: &str| Err(format!("Invalid industry state: {what}"));
        let strategy = self.st();
        let state = &strategy.industry;
        let day = self.day;
        let sane = |v: &i64| (0..=1_000_000_000_000).contains(v);
        if state.nations.len() != strategy.nations.len()
            || !state.nations.keys().eq(strategy.nations.keys())
            || !state.prices.iter().all(|p| (3000..=35_000).contains(p))
            || !state.supply.iter().chain(&state.demand).all(sane)
            || !state.rest_exports.iter().all(sane)
            || state.history.is_empty()
            || state.history.len() > 60
        {
            return fail("market");
        }
        if state.events.len() > 2
            || state
                .events
                .iter()
                .any(|e| e.warned > day || e.starts >= e.ends || e.ends <= day)
        {
            return fail("market events");
        }
        if state
            .discovered
            .iter()
            .any(|(t, c)| tech(t).is_none() || !strategy.nations.contains_key(c))
        {
            return fail("discoveries");
        }
        for (id, n) in &state.nations {
            if !n.levels.iter().all(|v| (0..=200).contains(v))
                || !n
                    .made
                    .iter()
                    .chain(&n.need)
                    .chain(&n.imported)
                    .chain(&n.exported)
                    .chain(&n.stock)
                    .all(sane)
                || !n.supply.iter().all(|v| (0..=1000).contains(v))
                || !n.reserve_days.iter().all(|v| RESERVE_DAYS.contains(v))
                || !n.tariffs.iter().all(|v| TARIFFS.contains(v))
                || n.embargoes.iter().any(|e| {
                    &e.target == id || !strategy.nations.contains_key(&e.target) || e.since > day
                })
            {
                return fail(&format!("industries of {}", id.0));
            }
            if !n.home.valid() {
                return fail(&format!("home market of {}", id.0));
            }
            if !n.research.valid() {
                return fail(&format!("research of {}", id.0));
            }
        }
        if !self.labs_valid() {
            return fail("laboratories");
        }
        Ok(())
    }
}
