//! The whole economy of a country: what it makes, who orders it and what that adds up to.
//!
//! There is one economy. The fourteen traded goods are made and priced in `industry`; this
//! module adds the five sectors that sell at home (farms, workshops, builders, services and
//! the state), gives every good and sector its buyers, and adds everything up. Gross domestic
//! product is never set or grown: it is the value of all that is made less what is used up
//! in making it, counted at opening prices and at today's.
//!
//! Who orders what: households spend the income they keep after tax; companies order
//! what their production uses up; investors order buildings and machines; the state orders
//! for its services and forces; the world market takes exports. Orders move first, then prices
//! and working hours.
//!
//! Which layer owns which flow is written down in docs/economic-growth.md. Opening shares are
//! sourced (`opening.rs`); every weight and response in this file and in `orders.rs` is an
//! AUTHORED GAME VALUE.
use super::*;
use crate::strategy::views::gdp;

mod books;
mod opening;
mod orders;
mod people;
pub use books::*;
pub use opening::*;
pub use orders::*;
pub use people::*;

simple_enum!(
    /// Work whose product is sold where it is made.
    EconSector {
        Farms => "Farms for the home market", Workshops => "Workshops and utilities",
        Building => "Construction", Services => "Private services", State => "Public services",
    }
);
pub const ECON_SECTORS: usize = 5;
simple_enum!(
    EconBuyer {
        Homes => "Households", Firms => "Companies", Investors => "Investors",
        State => "Government", Abroad => "Buyers abroad",
    }
);
pub const ECON_BUYERS: usize = 5;
/// Household groups, in the order of the country's accounts.
pub const ECON_GROUPS: usize = 4;
/// Months in a year of the game's books.
const YEAR: usize = 12;
/// Yearly figures kept.
const YEARS_KEPT: usize = 60;
/// Thousandths of an industry's running costs that it pays to other companies for repairs,
/// transport, offices and advice. The rest is pay.
const UPKEEP: i64 = 300;
/// Thousandths of a fall in earnings from idle hands that savings and credit make up for.
const HABIT: i64 = 600;

/// One sector that sells at home. Quantities are millions a year at opening prices, net of
/// the goods it uses up.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EconPlace {
    /// What everyone at work for normal hours would make.
    pub plant: i64,
    pub made: i64,
    /// Thousandths of normal working hours.
    pub hours: i32,
    /// 10 000 is the opening price.
    pub price: i32,
    pub orders: [i64; ECON_BUYERS],
}
impl EconPlace {
    pub fn wanted(&self) -> i64 {
        self.orders.iter().sum()
    }
}
/// What the country bought in 2000, against which demand is measured.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EconOpening {
    pub gdp: i64,
    /// Household purchases of each good, and of each sector.
    pub homes: [i64; GOODS],
    pub homes_sectors: [i64; ECON_SECTORS],
    /// Purchases by investors and by the state from each sector.
    pub invest: [i64; ECON_SECTORS],
    pub state: [i64; ECON_SECTORS],
    /// What companies bought from services.
    pub upkeep: i64,
    /// Home price of each good.
    pub prices: [i32; GOODS],
    /// Disposable income by household group.
    pub income: [i64; ECON_GROUPS],
    pub people: [i64; ECON_GROUPS],
    /// Services share of the budget, in percent of GDP.
    pub services: i32,
    pub made: [i64; ECON_SECTORS],
    /// Value added by grain, by other goods and by software.
    pub goods: [i64; 3],
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EconYear {
    /// Value added at opening prices, and at the prices of its day.
    pub volume: i64,
    pub value: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EconNation {
    pub first: EconOpening,
    pub sectors: [EconPlace; ECON_SECTORS],
    /// What each household group keeps after tax, a year, and how fast it follows income.
    pub budgets: [i64; ECON_GROUPS],
    /// Household orders of each good against the opening, in thousandths, before the
    /// price of the day.
    pub homes_pull: [i32; GOODS],
    /// The same for what companies outside the fourteen industries use up.
    pub firms_pull: [i32; GOODS],
    pub invest_pull: i32,
    pub state_pull: i32,
    /// Yearly rate of the last day.
    pub now: EconYear,
    /// The last twelve months, oldest first.
    pub months: Vec<EconYear>,
    /// Finished years, oldest first.
    pub years: Vec<EconYear>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EconomyState {
    pub nations: BTreeMap<CountryId, EconNation>,
}

impl EconNation {
    pub fn sector(&self, s: EconSector) -> &EconPlace {
        &self.sectors[s as usize]
    }
    /// The last twelve months. Months before the campaign count as the year 2000.
    pub fn year(&self) -> EconYear {
        let missing = (YEAR - self.months.len().min(YEAR)) as i64;
        let sum = |f: fn(&EconYear) -> i64| {
            (self.months.iter().map(f).sum::<i64>() + missing * self.first.gdp) / YEAR as i64
        };
        EconYear {
            volume: sum(|y| y.volume).max(1),
            value: sum(|y| y.value).max(1),
        }
    }
    fn valid(&self) -> bool {
        const MOST: i64 = 1_000_000_000_000;
        let sane = |v: &i64| (0..=MOST).contains(v);
        sane(&self.first.gdp)
            && self.first.gdp > 0
            && self.first.prices.iter().all(|p| *p > 0)
            && self.budgets.iter().all(sane)
            && self.sectors.iter().all(|s| {
                sane(&s.plant)
                    && sane(&s.made)
                    && s.orders.iter().all(sane)
                    && (300..=1200).contains(&s.hours)
                    && (3000..=30_000).contains(&s.price)
            })
            && self
                .homes_pull
                .iter()
                .chain(&self.firms_pull)
                .chain([&self.invest_pull, &self.state_pull])
                .all(|v| (0..=PULL_MOST).contains(v))
            && self.months.len() <= YEAR
            && self.years.len() <= YEARS_KEPT
            && self
                .months
                .iter()
                .chain(&self.years)
                .chain([&self.now])
                .all(|y| (1..=MOST).contains(&y.volume) && (1..=MOST).contains(&y.value))
    }
}
/// Goods used up by one unit of each good, in thousandths, after what research saves.
pub(super) fn econ_inputs(n: &NationIndustry, good: Good) -> Vec<(Good, i64)> {
    let mut saves = [0i64; GOODS];
    for e in n.research.effects() {
        if let TechEffect::Saves(g, v) = e {
            saves[g.index()] += i64::from(*v);
        }
    }
    industry_recipe(good, n.methods[good.index()])
        .map(|(g, v)| (g, v * (100 - saves[g.index()]).max(30) / 100))
        .collect()
}
/// What an industry pays other companies for upkeep, at opening prices.
fn upkeep_of(n: &NationIndustry, good: Good) -> i64 {
    let k = good.index();
    let running = i64::from(good.info().running + n.methods[k].info().running);
    n.made[k] * running / 1000 * UPKEEP / 1000
}
/// Value added of one traded good at opening prices.
pub(super) fn econ_added(n: &NationIndustry, good: Good) -> i64 {
    let made = n.made[good.index()];
    let used: i64 = econ_inputs(n, good)
        .iter()
        .map(|(_, v)| made * v / 1000)
        .sum();
    made - used - upkeep_of(n, good)
}
impl EconomyState {
    pub(super) fn opening(content: &Content, industry: &IndustryState) -> Self {
        Self {
            nations: industry
                .nations
                .iter()
                .map(|(id, n)| (id.clone(), EconNation::opening(content, id, n)))
                .collect(),
        }
    }
}
impl EconNation {
    fn opening(content: &Content, id: &CountryId, n: &NationIndustry) -> Self {
        let p = econ_profile(id);
        let size = gdp(content, id);
        let part = |v: i64| size * v / 1000;
        let added = |goods: &[Good]| goods.iter().map(|g| econ_added(n, *g)).sum::<i64>();
        // Published shares leave out taxes on products; spread those in proportion.
        let whole = p.made[0] + p.made[1] + p.made[3];
        let share = |v: i64| size * v / whole;
        let bought = |g: Good, by: HomeBuyer| {
            n.home.demand[g.index()][by as usize] * i64::from(n.supply[g.index()]) / 1000
        };
        let total = |by: HomeBuyer| Good::ALL.iter().map(|g| bought(*g, by)).sum::<i64>();

        let farms = (share(p.made[0]) - added(&[Good::Grain])).max(size / 500);
        let invest = part(p.spent[1]);
        let building = invest * BUILDING_IN_INVESTMENT / 1000;
        let factories = added(&[
            Good::Oil,
            Good::Gas,
            Good::Coal,
            Good::Metals,
            Good::Chemicals,
            Good::Steel,
            Good::Machinery,
            Good::Vehicles,
            Good::Electronics,
            Good::Pharma,
            Good::Consumer,
            Good::Arms,
        ]);
        let workshops = (share(p.made[1]) - factories - building).max(size / 50);
        let spent = part(p.spent[0]);
        let state_goods = total(HomeBuyer::State) + total(HomeBuyer::Forces);
        let public = (spent * STATE_PAY / 1000).min((spent - state_goods).max(spent * 2 / 5));
        // Whatever is left is private services, so the parts always sum to the published total.
        let goods = Good::ALL.iter().map(|g| econ_added(n, *g)).sum::<i64>();
        let services = (size - goods - farms - workshops - building - public).max(size / 20);

        let mut first = EconOpening {
            gdp: size,
            made: [farms, workshops, building, services, public],
            upkeep: Good::ALL.iter().map(|g| upkeep_of(n, *g)).sum(),
            services: content.country(id).map_or(9, |d| d.services.units() as i32),
            prices: n.home.prices,
            goods: [added(&[Good::Grain]), factories, added(&[Good::Services])],
            ..EconOpening::default()
        };
        for g in Good::ALL {
            first.homes[g.index()] = bought(*g, HomeBuyer::Homes);
        }
        // Investors buy buildings and machines first, then fitting, planning and advice.
        let rest = (invest - building - total(HomeBuyer::Builders)).max(0);
        let fitting = (rest * 55 / 100).min(workshops * 7 / 10);
        first.invest = [0, fitting, building, (rest - fitting).min(services / 4), 0];
        first.state = [
            0,
            0,
            0,
            (spent - public - state_goods).clamp(0, services / 4),
            public,
        ];
        first.homes_sectors = std::array::from_fn(|s| {
            let firms = if s == EconSector::Services as usize {
                first.upkeep
            } else {
                0
            };
            (first.made[s] - first.invest[s] - first.state[s] - firms).max(0)
        });
        let sectors = std::array::from_fn(|s| EconPlace {
            plant: first.made[s],
            made: first.made[s],
            hours: 1000,
            price: 10_000,
            orders: first.orders(s),
        });
        if let Some(d) = content.country(id) {
            let groups = crate::households::initial_households(d, Money(0));
            first.people =
                std::array::from_fn(|i| groups.get(i).map_or(1, |h| h.population.0 as i64).max(1));
            first.income = econ_kept_income(
                content,
                d,
                &first.people,
                &first.people,
                size,
                EconPolicy {
                    tax: d.tax.units() as i32,
                    services: d.services.units() as i32,
                    welfare: d.welfare.units() as i32,
                    administration: d.capacity.units() as i32,
                },
            );
        }
        let mut out = Self {
            budgets: first.income,
            first,
            sectors,
            homes_pull: [1000; GOODS],
            firms_pull: [1000; GOODS],
            invest_pull: 1000,
            state_pull: 1000,
            now: EconYear::default(),
            months: vec![],
            years: vec![],
        };
        out.now = EconYear {
            volume: out.volume(n),
            value: out.volume(n),
        };
        out
    }
    /// Value added at opening prices, a year.
    fn volume(&self, n: &NationIndustry) -> i64 {
        Good::ALL.iter().map(|g| econ_added(n, *g)).sum::<i64>()
            + self.sectors.iter().map(|s| s.made).sum::<i64>()
    }
    /// The price of a good at home against its opening price, 10 000 when unchanged.
    fn price_at_home(&self, n: &NationIndustry, good: Good) -> i64 {
        let k = good.index();
        i64::from(n.home.prices[k]) * 10_000 / i64::from(self.first.prices[k].max(1))
    }
    /// Value added at today's prices. Exports earn the world price.
    fn value(&self, market: &IndustryState, n: &NationIndustry) -> i64 {
        let upkeep = i64::from(self.sector(EconSector::Services).price);
        let goods: i64 = Good::ALL
            .iter()
            .map(|g| self.added_value(market, n, *g, upkeep))
            .sum();
        goods
            + self
                .sectors
                .iter()
                .map(|s| s.made * i64::from(s.price) / 10_000)
                .sum::<i64>()
    }
    /// What the country would earn with everyone at work for normal hours. Families, companies
    /// and ministries plan partly by this: they draw on savings in a slump and put money
    /// aside in a boom, so one bad month does not feed the next without end.
    pub(super) fn steady(&self) -> i64 {
        let idle: i64 = self
            .sectors
            .iter()
            .map(|s| (s.plant - s.made) * i64::from(s.price) / 10_000)
            .sum();
        (self.now.value + idle * HABIT / 1000).max(1)
    }
    fn added_value(
        &self,
        market: &IndustryState,
        n: &NationIndustry,
        good: Good,
        upkeep: i64,
    ) -> i64 {
        let k = good.index();
        let away = n.exported[k].min(n.made[k]);
        let sold =
            (n.made[k] - away) * self.price_at_home(n, good) + away * i64::from(market.prices[k]);
        let used: i64 = econ_inputs(n, good)
            .iter()
            .map(|(g, v)| n.made[k] * v / 1000 * self.price_at_home(n, *g))
            .sum();
        (sold - used - upkeep_of(n, good) * upkeep) / 10_000
    }
}
impl World {
    pub fn econ(&self, id: &CountryId) -> Option<&EconNation> {
        self.strategy.as_ref()?.economy.nations.get(id)
    }
    /// Every day, after the goods market: add up what was made.
    pub(super) fn econ_daily(&mut self, content: &Content) {
        if self.st().economy.nations.is_empty() {
            let opened = EconomyState::opening(content, &self.st().industry);
            self.st_mut().economy = opened;
        }
        let covered: BTreeMap<CountryId, i64> = self
            .countries
            .iter()
            .map(|(id, c)| (id.clone(), econ_power(c.report.energy_coverage)))
            .collect();
        let state = self.st_mut();
        for (id, e) in &mut state.economy.nations {
            let n = &state.industry.nations[id];
            let power = covered.get(id).copied().unwrap_or(1000);
            for s in &mut e.sectors {
                s.made = s.plant * i64::from(s.hours) / 1000 * power / 1000;
            }
            e.now = EconYear {
                volume: e.volume(n).max(1),
                value: e.value(&state.industry, n).max(1),
            };
        }
    }
    /// Every thirtieth day: incomes, orders, prices and hours, in that order.
    pub(super) fn econ_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let Some(next) = self.econ_next(content, id) else {
                continue;
            };
            self.st_mut().economy.nations.insert(id.clone(), next);
        }
    }
    pub(super) fn econ_validate(&self) -> Result<(), String> {
        let state = self.st();
        // Empty until the first day of a campaign saved before this module existed.
        if state.economy.nations.is_empty() {
            return Ok(());
        }
        if !state.economy.nations.keys().eq(state.nations.keys()) {
            return Err("Invalid economy: countries".into());
        }
        for (id, e) in &state.economy.nations {
            if !e.valid() {
                return Err(format!("Invalid economy of {}", id.0));
            }
        }
        Ok(())
    }
}
/// Thousandths of normal work while power runs short.
fn econ_power(covered: i32) -> i64 {
    if covered > 0 && covered < 90 {
        i64::from(550 + covered * 5)
    } else {
        1000
    }
}
