//! World goods market, national industries, construction and research.
//!
//! Fourteen goods trade on one world market. The fifteen powers run detailed
//! industries; the smaller states buy and sell together, by region. Every opening
//! level, need, share and technology is an AUTHORED GAME VALUE, not a statistic.
//!
//! The loop: a level of industry turns inputs into a good, the good sells at a price
//! that follows supply and demand, the Treasury keeps a share of the profit, and the
//! proceeds pay for the next level. The accounting model keeps its own output; this
//! layer only reaches the budget through one Income modifier, measured against what
//! ordinary taxes already collected from the opening economy.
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
mod views;
pub use events::{MarketEvent, Shock};
pub use goods::*;
pub(super) use home::industry_price_answer;
pub use home::*;
pub use labs::*;
pub(super) use labs_ai::{Character, character_of, has_character};
pub use market::region_share;
pub(super) use market::{industry_recipe, industry_taste, tie_weight};
pub use moments::*;
pub use orders::{bond_text, tech_effect_text};
pub use projects::*;
pub use research::*;
pub use techs::*;
pub use tree::TECHS;
pub use views::*;

/// Value of one standard level of output, in basis points of opening GDP.
pub const PLANT_BPS: i64 = 40;
/// Share of industrial profit that reaches the Treasury, in percent.
pub const TREASURY_SHARE: i64 = 30;
pub const MAX_CREWS: i32 = 8;
pub const MAX_WORKS: usize = 12;
pub const TARIFFS: [i32; 4] = [0, 10, 20, 35];
pub const RESERVE_DAYS: [i32; 4] = [0, 30, 60, 90];
/// Industry in extra profit before windfalls start to stay with the companies.
const INCOME_FULL: i64 = 120;
/// What an ordinary opening industry adds to the budget, in basis points of GDP.
const OPENING_INCOME: i64 = 12;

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
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorksKind {
    Expand { good: Good },
    Modernise { good: Good, method: PlantMethod },
    Crew,
}
impl WorksKind {
    pub fn title(self) -> String {
        match self {
            Self::Expand { good } => format!("Expand {}", good.info().industry.to_lowercase()),
            Self::Modernise { good, method } => {
                format!("{}: {}", good.info().industry, method.info().label)
            }
            Self::Crew => "Train a construction crew".into(),
        }
    }
}
/// One project in the construction queue. The first few, one per crew, advance.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Works {
    pub id: u64,
    pub kind: WorksKind,
    pub done: u32,
    pub days: u32,
    pub paid: i64,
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
    pub levels: [i32; GOODS],
    pub methods: [PlantMethod; GOODS],
    /// Yearly output at base prices, as of the last trading day.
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
    pub crews: i32,
    pub works: Vec<Works>,
    /// Profit share ordinary taxes already collected at the start, in hundredths of
    /// a basis point.
    pub ordinary: i64,
    /// Industrial jobs the public has grown used to.
    pub usual_jobs: i64,
    /// Smoke, hardship and prices at the start, against which the public judges.
    pub usual_smoke: i64,
    pub usual_hardship: i64,
    pub usual_living: i64,
    /// Share of the other powers' markets covered by trade agreements, in thousandths.
    pub ease: i32,
    /// Percent off freight thanks to better ports, ships and paperwork.
    #[serde(default)]
    pub cheap_freight: i32,
    /// Monthly budget effect in basis points of GDP a year, newest last.
    pub income: Vec<i32>,
    /// Share of smaller states' output made inside this power's sphere, in thousandths.
    pub sphere: [i32; GOODS],
    pub research: ResearchState,
    /// Prices, buyers, companies and pay inside the country.
    #[serde(default)]
    pub home: HomeMarket,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndustryState {
    /// Price index times 100: 10 000 is the ordinary level.
    pub prices: [i32; GOODS],
    /// Where each price is heading.
    pub targets: [i32; GOODS],
    /// Yearly quantities offered and wanted on the whole market.
    pub supply: [i64; GOODS],
    pub demand: [i64; GOODS],
    /// Output of all smaller states at the start, and its growth in thousandths.
    pub rest_base: [i64; GOODS],
    pub rest_capacity: [i32; GOODS],
    /// Thousandths of the smaller states' oil held back by a producers' agreement.
    #[serde(default)]
    pub oil_cut: i32,
    /// Prices every thirty days, oldest first.
    pub history: Vec<[i32; GOODS]>,
    pub events: Vec<MarketEvent>,
    pub last_event: Option<CampaignDay>,
    pub nations: BTreeMap<CountryId, NationIndustry>,
    /// Technology to the first government that finished it.
    pub discovered: BTreeMap<String, CountryId>,
    #[serde(default)]
    pub labs: LabState,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndustryOrder {
    Expand {
        good: Good,
    },
    Modernise {
        good: Good,
        method: PlantMethod,
    },
    TrainCrew,
    Cancel {
        works: u64,
    },
    Prioritise {
        works: u64,
    },
    SetTariff {
        good: Good,
        percent: i32,
    },
    SetExports {
        good: Good,
        control: ExportControl,
    },
    Embargo {
        target: CountryId,
        good: Good,
    },
    LiftEmbargo {
        target: CountryId,
        good: Good,
    },
    SetReserve {
        good: Good,
        days: i32,
    },
    SellReserve {
        good: Good,
    },
    Research {
        tech: String,
    },
    ShelveResearch {
        tech: String,
    },
    FundResearch {
        level: ScienceBudget,
    },
    Lab(LabOrder),
    /// Prices, taxes, ownership and stocks at home.
    Home(HomeOrder),
}

impl NationIndustry {
    fn opening(id: &CountryId) -> Self {
        let p = industry_profile(id);
        Self {
            levels: p.levels,
            methods: [PlantMethod::Standard; GOODS],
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
            crews: p.crews,
            works: vec![],
            ordinary: 0,
            usual_jobs: 0,
            usual_smoke: 0,
            usual_hardship: 0,
            usual_living: 10_000,
            ease: 0,
            cheap_freight: 0,
            income: vec![],
            sphere: [0; GOODS],
            research: ResearchState::opening(p),
            home: HomeMarket::default(),
        }
    }
    /// Levels standing plus those already queued.
    pub fn planned(&self, good: Good) -> i32 {
        self.levels[good.index()]
            + self
                .works
                .iter()
                .filter(|w| w.kind == WorksKind::Expand { good })
                .count() as i32
    }
}
impl IndustryState {
    pub(in crate::strategy) fn opening(content: &Content) -> Self {
        let Some(rules) = &content.strategy else {
            return Self::default();
        };
        let mut state = Self {
            prices: [10_000; GOODS],
            targets: [10_000; GOODS],
            supply: [0; GOODS],
            demand: [0; GOODS],
            rest_base: [0; GOODS],
            rest_capacity: [1000; GOODS],
            oil_cut: 0,
            history: vec![[10_000; GOODS]],
            events: vec![],
            last_event: None,
            nations: rules
                .nations
                .iter()
                .map(|n| (n.country.clone(), NationIndustry::opening(&n.country)))
                .collect(),
            discovered: opening_discoveries(rules),
            labs: LabState::default(),
        };
        state.calibrate(content);
        state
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
        self.step_works(ids);
        self.step_research(content, ids);
        self.labs_daily(content, ids);
        self.step_market(content);
        if ids
            .first()
            .is_some_and(|id| self.st().industry.nations[id].income.is_empty())
        {
            self.open_laboratories(ids);
            self.refresh_spheres(content);
            self.settle_industry_modifiers(content, ids);
        }
    }
    /// Every thirtieth day, after the strategic cash settlement.
    pub(in crate::strategy) fn industry_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.refresh_spheres(content);
        self.grow_rest_of_world();
        self.stock_reserves(content, ids);
        self.trade_friction(content, ids);
        self.home_monthly(content, ids);
        self.settle_industry_modifiers(content, ids);
        self.draw_market_event(content);
        self.labs_monthly(content, ids);
        let prices = self.st().industry.prices;
        let history = &mut self.st_mut().industry.history;
        history.push(prices);
        if history.len() > 60 {
            history.remove(0);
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
            || !state.targets.iter().all(|p| (3000..=35_000).contains(p))
            || !state.supply.iter().chain(&state.demand).all(sane)
            || !state.rest_base.iter().all(sane)
            || !state
                .rest_capacity
                .iter()
                .all(|v| (200..=20_000).contains(v))
            || state.history.is_empty()
            || state.history.len() > 60
            || state.last_event.is_some_and(|d| d > day)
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
                || !(1..=MAX_CREWS).contains(&n.crews)
                || n.works.len() > MAX_WORKS
                || n.works
                    .iter()
                    .any(|w| w.id >= strategy.next_id || w.done >= w.days || w.paid < 0)
                || n.embargoes.iter().any(|e| {
                    &e.target == id || !strategy.nations.contains_key(&e.target) || e.since > day
                })
                || n.income.len() > 36
                || !n.income.iter().all(|v| (-400..=600).contains(v))
            {
                return fail(&format!("industries of {}", id.0));
            }
            if !n.home.valid(day) {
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
