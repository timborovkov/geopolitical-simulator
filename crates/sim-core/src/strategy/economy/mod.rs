//! The economy: people work in buildings, buildings buy and sell goods in a market, prices
//! follow buy and sell orders, profit pays wages and owners, and people spend on their needs.
//!
//! `docs/economy-design.md` explains the model and where it differs from its example.
//! One step is a week. Money is whole dollars of 2000 and is never lost: every payment
//! leaves one purse and enters another, and what a central bank issues is recorded.
//! Quantities are dollars at base prices.
// Several arrays run side by side over the same goods and professions.
#![allow(clippy::needless_range_loop)]
mod balance;
mod book;
mod build;
mod command;
mod growth;
mod handover;
mod nature;
mod opening;
mod owners;
mod people;
mod report;
mod roads;
mod seeds;
mod table;
mod unions;
mod week;
pub use balance::*;
pub use book::*;
pub use build::*;
pub use command::*;
pub use growth::*;
pub use nature::*;
pub use opening::*;
use owners::open_owners;
pub use people::*;
pub use report::*;
pub use roads::*;
pub use seeds::*;
pub use table::*;
pub use unions::*;
pub use week::*;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One is ten thousand in prices, skills and exchange rates.
pub const ECO_ONE: i64 = 10_000;

/// All buildings of one type in one province.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoBuilding {
    /// Position in the list of building types.
    pub kind: u8,
    pub method: [u8; 3],
    /// Hundredths of a level.
    pub size: i64,
    /// Filled posts, spread over professions as the methods say.
    pub staff: i64,
    /// Weekly pay of a labourer in cents; other professions earn their multiple.
    pub wage: i64,
    /// Output per worker against what the methods promise, in ten-thousandths.
    pub skill: i64,
    pub cash: i64,
    /// Thousandths of its inputs that arrive.
    pub input: i64,
    /// Thousandths of its output that finds a buyer.
    pub sold: i64,
    /// Weekly figures, smoothed over about two months.
    pub sales: i64,
    pub profit: i64,
    /// Thousandths owned by the state, and by people abroad.
    pub state: i64,
    pub abroad: i64,
    /// Millionths of better output that research offered and it has taken up.
    #[serde(default, skip_serializing_if = "is_nought")]
    pub taken: i64,
    /// The government chose how it works.
    #[serde(default, skip_serializing_if = "is_not")]
    pub fixed: bool,
}
impl EcoBuilding {
    pub fn info(&self) -> &'static EcoKind {
        &eco_table().kinds[usize::from(self.kind)]
    }
    pub fn recipe(&self) -> &'static EcoRecipe {
        self.info().recipe(self.method)
    }
    /// Posts of all levels.
    pub fn posts(&self) -> i64 {
        eco_part(self.size, self.recipe().all_posts, 100)
    }
    /// Building points that one more level costs, at today's methods and skill. `land` is
    /// the thousandths of the usual cost in this country.
    pub fn level_cost(&self, land: i64) -> i64 {
        eco_part(
            eco_level_cost(self.info(), self.recipe(), self.skill),
            land,
            1000,
        )
        .max(1)
    }
    /// Weekly wage bill in dollars with the present staff.
    pub fn wages(&self) -> i64 {
        let r = self.recipe();
        eco_part(eco_part(self.staff, r.pay, r.all_posts), self.wage, 100)
    }
}
/// Building points for one level.
pub fn eco_level_cost(kind: &EcoKind, recipe: &EcoRecipe, skill: i64) -> i64 {
    // Offices and bases are valued by what they spend on people.
    let added = if kind.public() {
        recipe.pay * 2000
    } else {
        recipe.added
    };
    eco_part(added.max(0) / 10 * kind.capital, skill, ECO_ONE).max(1)
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoPlace {
    /// Province, or the code of a smaller state.
    pub id: String,
    pub land: String,
    pub buildings: Vec<EcoBuilding>,
    /// Prices of the local goods.
    pub local: [i64; ECO_LOCALS],
    /// Orders for them and offers of them last week.
    pub local_buys: [i64; ECO_LOCALS],
    pub local_sells: [i64; ECO_LOCALS],
    /// Infrastructure that is there besides railways and haulage, in hundredths of a level that
    /// it can serve.
    pub roads: i64,
    /// Thousandths of the wanted posts that found somebody last week.
    pub hands: i64,
    /// Whether there are people to spare for new posts.
    pub spare: bool,
    /// Thousandths of adults with upper secondary schooling.
    #[serde(default)]
    pub schooling: i64,
    /// Everybody who lives here, where the campaign keeps the people.
    #[serde(default)]
    pub people: i64,
    /// Hundredths of a level that its farmland, forest, coast, rivers and deposits can carry.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub limits: BTreeMap<String, i64>,
    /// Thousandths of its buildings that stand still behind enemy lines or in rebel hands.
    #[serde(default)]
    pub idle: i64,
}
/// Rates in ten-thousandths.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoTaxes {
    pub wages: i64,
    pub goods: i64,
    pub dividends: i64,
    pub payroll: i64,
    pub land: i64,
}
/// Weekly flows of one country in dollars, smoothed over about a quarter.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoFlows {
    /// Value added at market and at base prices.
    pub gdp: i64,
    pub real: i64,
    /// What homes, the government, building sites and buyers abroad paid, and what was paid abroad.
    pub homes: i64,
    pub public: i64,
    pub building: i64,
    pub exports: i64,
    pub imports: i64,
    pub wages: i64,
    pub dividends: i64,
    pub taxes: i64,
    pub transfers: i64,
    /// Everything the Treasury paid.
    pub outlays: i64,
    /// Dividends that went into the pool.
    #[serde(default)]
    pub pooled: i64,
    /// The parts of `taxes` on wages, on goods, on payrolls and on imports. The rest is on
    /// dividends.
    #[serde(default)]
    pub tax_wages: i64,
    #[serde(default)]
    pub tax_goods: i64,
    #[serde(default)]
    pub tax_payroll: i64,
    #[serde(default)]
    pub duties: i64,
    /// Sold to other countries of the same market less bought there. Not part of the exports and
    /// imports above.
    #[serde(default)]
    pub near: i64,
    /// Paid to businesses that lose money, and received from those that the state owns.
    #[serde(default)]
    pub grants: i64,
    #[serde(default)]
    pub state_gains: i64,
    /// What the outlays were for, besides transfers and grants: offices with police and courts,
    /// forces, health, schools, new sites, upkeep of public buildings and goods put in store.
    #[serde(default)]
    pub offices: i64,
    #[serde(default)]
    pub forces: i64,
    #[serde(default)]
    pub health: i64,
    #[serde(default)]
    pub schools: i64,
    #[serde(default)]
    pub sites: i64,
    #[serde(default)]
    pub upkeep: i64,
    #[serde(default)]
    pub stored: i64,
}
impl EcoFlows {
    /// What reaches the Treasury in a week: taxes and duties, and what state businesses pay in.
    pub fn revenue(&self) -> i64 {
        self.taxes + self.state_gains
    }
    pub fn tax_dividends(&self) -> i64 {
        self.taxes - self.tax_wages - self.tax_goods - self.tax_payroll - self.duties
    }
    /// Which ministry pays for a public building.
    fn office(&mut self, kind: &EcoKind) -> &mut i64 {
        match kind.id.as_str() {
            "administration" => &mut self.offices,
            _ => &mut self.forces,
        }
    }
    fn figures(&mut self) -> [&mut i64; 27] {
        [
            &mut self.gdp,
            &mut self.real,
            &mut self.homes,
            &mut self.public,
            &mut self.building,
            &mut self.exports,
            &mut self.imports,
            &mut self.wages,
            &mut self.dividends,
            &mut self.taxes,
            &mut self.transfers,
            &mut self.outlays,
            &mut self.pooled,
            &mut self.tax_wages,
            &mut self.tax_goods,
            &mut self.tax_payroll,
            &mut self.duties,
            &mut self.near,
            &mut self.grants,
            &mut self.state_gains,
            &mut self.offices,
            &mut self.forces,
            &mut self.health,
            &mut self.schools,
            &mut self.sites,
            &mut self.upkeep,
            &mut self.stored,
        ]
    }
    /// Move an eighth, or any other part, of the way to this week's figures.
    fn blend(&mut self, mut week: Self, part: i64) {
        for (old, new) in self.figures().into_iter().zip(week.figures()) {
            *old += (*new - *old) / part;
        }
    }
}
fn in_full() -> i64 {
    1000
}
fn is_nought(v: &i64) -> bool {
    *v == 0
}
fn is_full(v: &i64) -> bool {
    *v == 1000
}
fn is_not(v: &bool) -> bool {
    !*v
}
fn yes() -> bool {
    true
}
fn usual_fee() -> i64 {
    ECO_FEE
}
/// A country as an economy: its government, its pool and its way of using goods.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoLand {
    /// The market it belongs to: its own code, or that of a customs union.
    pub market: String,
    pub treasury: i64,
    pub pool: i64,
    /// What private investors spend a week; it follows the pool slowly.
    pub invest: i64,
    pub taxes: EcoTaxes,
    /// Tax on goods at the opening, at which real output counts it.
    pub base_tax: i64,
    /// Whether officials keep the budget in balance by moving the tax rates.
    #[serde(default)]
    pub auto_taxes: bool,
    /// Weekly transfers to homes, in ten-thousandths of weekly GDP.
    pub transfers: i64,
    /// Thousandths of its bills that the state pays: less than all once it is weeks behind.
    #[serde(default = "in_full", skip_serializing_if = "is_full")]
    pub pays: i64,
    /// Thousandths of the bills for health care and schooling that the state pays.
    pub free_health: i64,
    pub free_schooling: i64,
    /// Thousandths of the usual amount of each good that its buildings need.
    pub usage: Vec<i64>,
    /// Thousandths of the usual weight of each good when homes choose between goods.
    pub tastes: Vec<i64>,
    /// Thousandths of each need that every class ordered in the first week. The tastes above were
    /// found for that mix.
    #[serde(default)]
    pub classes: Vec<[i64; ECO_CLASSES]>,
    /// Thousandths of the usual cost of building.
    pub cost: i64,
    /// Thousandths of the usual spending on each need.
    pub habits: Vec<i64>,
    /// Ten-thousandths of GDP that the government spends on building.
    pub works: i64,
    /// Ten-thousandths of dividends after tax that owners put into the pool.
    pub reinvest: i64,
    /// The same for private owners, who change their minds. Nothing until a year has passed.
    #[serde(default)]
    pub put_back: Option<i64>,
    /// Savings from abroad that reach the pool, in millionths of GDP; negative when it lends.
    pub lending: i64,
    /// Money that people and donors abroad send to homes each week, and what has arrived.
    #[serde(default)]
    pub sent_home: i64,
    #[serde(default)]
    pub arrived: i64,
    /// All that was received from abroad less all that was paid.
    pub abroad: i64,
    /// Price of foreign money, in ten-thousandths of the start.
    pub rate: i64,
    pub exports: Vec<i64>,
    pub imports: Vec<i64>,
    /// Import duty by good, in ten-thousandths.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub duties: BTreeMap<u8, i64>,
    /// Duty on what leaves; negative where the state pays for it to leave.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub duties_out: BTreeMap<u8, i64>,
    /// What its merchants take on each side of the border, in ten-thousandths of the price.
    #[serde(default = "usual_fee")]
    pub fee: i64,
    /// What the government gets from abroad a week less what it pays there, over a quarter.
    #[serde(default)]
    pub aid: i64,
    /// Weekly interest to lenders abroad in 2000, which the trade of that year already paid for.
    #[serde(default)]
    pub owed: i64,
    /// More goods wait for merchants than they can carry.
    #[serde(default)]
    pub crowded: bool,
    /// What else stands in the way of trade.
    #[serde(default)]
    pub border: EcoBorder,
    /// Thousandths of the sellers and of the buyers abroad who were out of reach at the opening.
    #[serde(default)]
    pub usual: Option<[BTreeMap<u8, i64>; 2]>,
    /// The policy rate of its central bank after inflation, less a neutral one, in hundredths of
    /// a per cent. Above nothing money is tight.
    #[serde(default)]
    pub stance: i32,
    /// Imports less exports that nobody lent or gave the money for, and all trade, last week.
    #[serde(default)]
    pub trade_gap: (i64, i64),
    /// Real output of a week, on average over some two years.
    #[serde(default)]
    pub usual_real: i64,
    /// Sold to other countries of the same market less bought there last week, by good.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub near: Vec<i64>,
    /// Money its central bank has issued less what it withdrew.
    pub issued: i64,
    /// Hundredths of weeks of GDP that its purses hold when prices are as its bank wants them.
    pub money_weeks: i64,
    pub flows: EcoFlows,
    /// The same figures for the last week alone.
    #[serde(default)]
    pub last: EcoFlows,
    /// The price level homes pay, in ten-thousandths of base prices.
    pub price_level: i64,
    pub queue: Vec<EcoProject>,
    /// Everybody with work.
    pub at_work: i64,
    /// Staff of all its trade centres.
    pub centres: i64,
    /// Millionths of all transfers that go to each province.
    pub elders: BTreeMap<String, i64>,
    /// Whether officials choose sites with what the orders of the government leave over.
    #[serde(default = "yes")]
    pub officials: bool,
    /// Kinds of building whose losses the state pays.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub subsidies: std::collections::BTreeSet<u8>,
    /// Better output by kind of building that research and training have worked out since 2000,
    /// in millionths. A building has it once its owners pay for the tools.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub offers: BTreeMap<u8, i64>,
    /// Where its growth came from.
    #[serde(default)]
    pub growth: EcoGrowth,
    /// Lower use by good that research has promised and that has not arrived yet; in millionths.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub thrifts: BTreeMap<u8, i64>,
    #[serde(default)]
    pub weather: EcoWeather,
    /// Reserves of the government by good.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stores: BTreeMap<u8, EcoStore>,
    /// Names of the technologies its buildings can use.
    pub known: std::collections::BTreeSet<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoMarket {
    pub id: String,
    pub prices: Vec<i64>,
    /// Orders of the last week.
    pub buys: Vec<i64>,
    pub sells: Vec<i64>,
    /// Small change left in the pots.
    pub till: i64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoState {
    pub week: u32,
    pub places: Vec<EcoPlace>,
    pub lands: BTreeMap<String, EcoLand>,
    pub markets: Vec<EcoMarket>,
    pub world: Option<EcoMarket>,
    /// Homes, until the population layer keeps them itself.
    #[serde(default)]
    pub people: EcoPeople,
    pub next_project: u64,
    /// All money less what was issued, which never changes in a campaign.
    #[serde(default)]
    pub own_money: i64,
    /// Prices of the world market every four weeks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub world_past: Vec<Vec<i64>>,
    /// Countries whose government the campaign runs.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub books: BTreeMap<String, EcoBook>,
}
impl EcoState {
    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }
    pub fn place(&self, id: &str) -> Option<&EcoPlace> {
        self.places
            .binary_search_by(|p| p.id.as_str().cmp(id))
            .ok()
            .map(|i| &self.places[i])
    }
    pub fn places_of<'a>(&'a self, land: &'a str) -> impl Iterator<Item = &'a EcoPlace> + 'a {
        self.places.iter().filter(move |p| p.land == land)
    }
    pub fn market_of(&self, land: &str) -> Option<&EcoMarket> {
        self.market_at(&self.lands.get(land)?.market)
    }
    pub fn market_at(&self, id: &str) -> Option<&EcoMarket> {
        self.markets
            .binary_search_by(|m| m.id.as_str().cmp(id))
            .ok()
            .map(|i| &self.markets[i])
    }
    /// Every dollar there is. It changes only by what central banks issue.
    pub fn all_money(&self) -> i64 {
        let buildings: i64 = self
            .places
            .iter()
            .flat_map(|p| &p.buildings)
            .map(|b| b.cash)
            .sum();
        let lands: i64 = self
            .lands
            .values()
            .map(|l| l.treasury + l.pool + l.arrived)
            .sum();
        let tills: i64 = self.markets.iter().chain(&self.world).map(|m| m.till).sum();
        buildings + lands + tills + self.people.purse()
    }
    pub fn all_issued(&self) -> i64 {
        self.lands.values().map(|l| l.issued).sum()
    }
}
