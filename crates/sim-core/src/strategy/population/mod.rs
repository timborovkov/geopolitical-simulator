//! The people: who they are, how old, what they do, how they live and where they go.
//!
//! Every province holds a few communities, each one people under one kind of papers. Nobody
//! is ever created or lost outside births, deaths and moves, and all counts are whole
//! people. For powers the household ledger ([`DemographyState`]) receives every flow from
//! here, so both always agree. Opening figures come from published tables; how they are
//! spread over provinces, peoples and jobs is estimated. `docs/population-design.md`
//! explains the model, `data/README.md` the sources.
use super::*;
use std::sync::Arc;

mod abroad;
mod ages;
mod bondage;
mod borders;
mod labour;
mod ledger;
mod losses;
mod month;
mod moves;
mod opening;
mod orders;
mod pensions;
mod pockets;
mod politics;
mod strata;
mod support;
mod tables;
mod trades;
mod views;
mod votes;
pub use abroad::*;
pub use ages::has_own_ages;
pub use borders::*;
use labour::work_month;
pub use labour::*;
pub use month::{PopReference, ProvinceAppeal};
pub use opening::land_workforce;
use opening::*;
pub use orders::*;
pub use pensions::*;
pub use pockets::*;
use politics::population_groups;
pub use tables::*;
pub use trades::*;
pub use views::*;
pub use votes::*;

/// Five-year age bands; the last holds everybody of 80 and older.
pub const AGE_BANDS: usize = 17;
pub const POP_JOBS: usize = 8;
/// Communities a province can hold; the smallest join their nearest relatives.
pub const MAX_COMMUNITIES: usize = 12;
/// Countries each country's book of arrivals and departures lists.
const TRAILS: usize = 10;
/// Newcomers get this many places on top until the yearly count.
const NEWCOMERS: usize = 4;
/// Nobody is tracked as a community of their own below this many people, or below one in
/// five hundred of the province.
pub const MIN_COMMUNITY: i64 = 200;
/// The start of a new community; the yearly count sorts out what stayed small.
const FOOTHOLD: i64 = 25;
const MAX_FAITHS: usize = 4;
/// Part of a five-year band that has a birthday into the next one within thirty days.
const AGEING: (i64, i64) = (6, 365);
/// Days in a population month and in a year, for yearly rates.
const MONTH: (i64, i64) = (30, 365);

simple_enum!(
    /// What people of working age do. Everybody else is a dependant.
    PopJob {
        Farm => "Farm workers", Industry => "Industrial workers", Service => "Service workers",
        Public => "Public employees", Professional => "Professionals", Owner => "Business owners",
        Bound => "Forced labourers", Idle => "Unemployed",
    }
);
simple_enum!(
    /// By what right people live where they live.
    PopPapers {
        Citizen => "Citizens", Resident => "Foreign residents", Refugee => "Refugees",
        Without => "Without papers",
    }
);
impl PopJob {
    /// Jobs that a labour market offers, without forced labour and unemployment.
    pub const PAID: [Self; 6] = [
        Self::Farm,
        Self::Industry,
        Self::Service,
        Self::Public,
        Self::Professional,
        Self::Owner,
    ];
}

/// One people under one kind of papers in one province.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Community {
    pub people: PeopleId,
    pub papers: PopPapers,
    /// Thousandths of the community, largest first; they add up to 1000.
    pub faiths: Vec<(FaithId, i32)>,
    pub ages: [u32; AGE_BANDS],
    /// People of each [`PopJob`].
    pub work: [u32; POP_JOBS],
    /// Standard of living from 0 to 100, and the one they think they are owed.
    pub living: u8,
    pub hopes: u8,
    /// Percent ready to act against the government, and percent who stand behind it.
    pub radical: u8,
    pub loyal: u8,
    /// Thousandths of the adults with upper secondary schooling.
    pub schooling: u16,
    /// Savings in hundredths of a year's income.
    pub savings: u16,
    /// Its pops: one for each profession, by position in the list of professions. Empty
    /// where no economy of goods and buildings is followed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trades: Vec<PopTrade>,
}
impl Community {
    pub fn count(&self) -> i64 {
        self.ages.iter().map(|v| i64::from(*v)).sum()
    }
    /// Everybody working or looking for work.
    pub fn labour(&self) -> i64 {
        self.work.iter().map(|v| i64::from(*v)).sum()
    }
    /// Children under 15, people from 15 to 64, and older people.
    pub fn bands(&self) -> [i64; 3] {
        let sum = |a: &[u32]| a.iter().map(|v| i64::from(*v)).sum();
        [
            sum(&self.ages[..3]),
            sum(&self.ages[3..13]),
            sum(&self.ages[13..]),
        ]
    }
    pub fn doing(&self, job: PopJob) -> i64 {
        i64::from(self.work[job as usize])
    }
}
/// What happened to the people of a place within one month.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PopFlows {
    pub births: i64,
    pub deaths: i64,
    /// Moves within the country.
    pub came: i64,
    pub left: i64,
    /// Moves across a border.
    pub arrived: i64,
    pub departed: i64,
}
impl PopFlows {
    pub fn add(&mut self, o: &Self) {
        self.births += o.births;
        self.deaths += o.deaths;
        self.came += o.came;
        self.left += o.left;
        self.arrived += o.arrived;
        self.departed += o.departed;
    }
    /// The same pace kept up for twelve months.
    fn over_a_year(&self, months: i64) -> Self {
        let year = |n: i64| n * 12 / months.max(1);
        Self {
            births: year(self.births),
            deaths: year(self.deaths),
            came: year(self.came),
            left: year(self.left),
            arrived: year(self.arrived),
            departed: year(self.departed),
        }
    }
    /// Change in the number of people.
    pub fn net(&self) -> i64 {
        self.births - self.deaths + self.came - self.left + self.arrived - self.departed
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvincePeople {
    /// Whose books these people were last counted in.
    pub counted_for: String,
    /// Largest first.
    pub communities: Vec<Community>,
    /// Thousandths who live in towns.
    pub towns: i32,
    /// Jobs on offer, by [`PopJob`]; the last two are always zero.
    pub posts: [i64; POP_JOBS],
    /// People who can be housed without crowding. Building follows need, slowly.
    #[serde(default)]
    pub homes: i64,
    /// The last full month.
    #[serde(default)]
    pub month: PopFlows,
    /// Set where people work and buy in the economy of goods and buildings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market: Option<PlaceMarket>,
}
impl ProvincePeople {
    pub fn count(&self) -> i64 {
        self.communities.iter().map(Community::count).sum()
    }
    pub fn labour(&self) -> i64 {
        self.communities.iter().map(Community::labour).sum()
    }
    pub fn doing(&self, job: PopJob) -> i64 {
        self.communities.iter().map(|c| c.doing(job)).sum()
    }
    pub fn town_people(&self) -> i64 {
        self.count() * i64::from(self.towns) / 1000
    }
    /// Average over the people of one figure of their communities.
    pub(super) fn mean(&self, of: impl Fn(&Community) -> i64) -> i32 {
        let all = self.count().max(1);
        (self
            .communities
            .iter()
            .map(|c| c.count() * of(c))
            .sum::<i64>()
            / all) as i32
    }
}
/// What the population layer remembers about a whole country.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountryPeople {
    /// The state of things in which the published birth and death rates were measured.
    #[serde(default)]
    pub first: PopReference,
    /// Millionths of all jobs in farming, industry, services, public service, professions
    /// and business ownership.
    pub mix: [i32; 6],
    /// How readily people leave, and how strongly the country draws others, as measured
    /// when the campaign began; 2^20 is one.
    #[serde(default)]
    pub drive: i64,
    /// The same for guests, who mostly go back to their own country.
    #[serde(default)]
    pub guest_drive: i64,
    #[serde(default)]
    pub draw: i64,
    /// Points of danger when the campaign began.
    #[serde(default)]
    pub danger: i32,
    #[serde(default)]
    pub borders: BorderService,
    /// What the border guard cost at the start, already part of the budget.
    #[serde(default)]
    pub guard_paid: i32,
    /// Hands gained or lost across borders since the start; one without papers counts
    /// a third.
    #[serde(default)]
    pub settled: i64,
    #[serde(default)]
    pub pension: PensionScheme,
    /// Thousandths of the workforce who are bound, now and at the start.
    #[serde(default)]
    pub bound: i32,
    #[serde(default)]
    pub first_bound: i32,
    /// Thousandths of the people at the start: farm workers, industrial workers, service
    /// workers, public employees, professionals, owners, unemployed and pensioners.
    #[serde(default)]
    pub first_groups: [i32; 8],
    /// What people abroad could send home, now and at the start: heads times the living
    /// standard where they are. Only the change between the two means anything.
    #[serde(default)]
    pub sent: i64,
    #[serde(default)]
    pub first_sent: i64,
    /// People who died of hunger last month, among the month's deaths.
    #[serde(default, skip_serializing_if = "nobody")]
    pub hungry: i64,
    /// The same as the economy last heard of it.
    #[serde(default)]
    pub sent_told: i64,
    /// Percent of the food it wants that the country is used to getting. Nothing until the
    /// first month has been measured.
    #[serde(default)]
    pub fed: i32,
    /// Where most newcomers of about the last year came from, and where most of those who
    /// left went.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub came_from: BTreeMap<String, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub went_to: BTreeMap<String, i64>,
    /// The last twelve months, oldest first.
    #[serde(default)]
    pub months: Vec<PopFlows>,
    /// People at the end of each year, oldest first.
    #[serde(default)]
    pub years: Vec<i64>,
    /// Soldiers killed since the last count, still to be taken out of their communities.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fallen: i64,
    /// Hundredths of a dollar's worth that a dollar buys at home, as measured in 2000.
    #[serde(default)]
    pub power: i32,
    /// Thousandths of the usual spending on each need, as measured in 2000.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wants: Vec<i32>,
    /// Wealth of each interest group's people against the whole country at the start.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub first_voice: Vec<i32>,
    /// What was usual in 2000 for each good with a custom, in thousandths.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub customs: Vec<i32>,
    /// Thousandths of the people in each class at the start and at the end of each year.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<[i32; WEALTH_CLASSES]>,
    /// Ten-thousandths of the people by profession and class, last month and at the start.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub first_cells: Vec<i32>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PopulationState {
    /// By province; a smaller state is one province under its own code.
    pub provinces: BTreeMap<String, ProvincePeople>,
    pub countries: BTreeMap<String, CountryPeople>,
    /// Many on the way to one place at once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waves: Vec<MigrationWave>,
}
/// The people of the world, shared between copies of the campaign. Every order works on a copy
/// of the world so that it can fail without a trace; the people, half of all that is stored,
/// are only copied when somebody changes them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedPopulation(Arc<PopulationState>);
impl From<PopulationState> for SharedPopulation {
    fn from(state: PopulationState) -> Self {
        Self(Arc::new(state))
    }
}
impl std::ops::Deref for SharedPopulation {
    type Target = PopulationState;
    fn deref(&self) -> &PopulationState {
        &self.0
    }
}
impl std::ops::DerefMut for SharedPopulation {
    fn deref_mut(&mut self) -> &mut PopulationState {
        Arc::make_mut(&mut self.0)
    }
}
impl Serialize for SharedPopulation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for SharedPopulation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        PopulationState::deserialize(deserializer).map(Self::from)
    }
}
fn nobody(v: &i64) -> bool {
    *v == 0
}
impl CountryPeople {
    /// Money sent home by people abroad, in hundredths of a percent of the economy.
    pub fn remittances(&self, code: &str) -> i32 {
        let first = land_facts(code).map_or(0, |f| i64::from(f.remitted));
        (first * self.sent / self.first_sent.max(1)).clamp(0, 6000) as i32
    }
    /// Points of living that money from abroad has added or taken since the start.
    pub(crate) fn remitted_living(&self, code: &str) -> i32 {
        let first = land_facts(code).map_or(0, |f| f.remitted);
        // One percent more income is an eighth of a point.
        ((self.remittances(code) - first) / 800).clamp(-6, 6)
    }
    /// Basis points of the economy a year that work by people from abroad brings the
    /// Treasury: one percent more hands make two thirds of a percent more output, and
    /// the state takes some thirty percent of that.
    pub fn settled_income(&self, people: i64) -> i32 {
        (self.settled * 2000 / people.max(1)).clamp(-150, 150) as i32 / 10
    }
}
impl PopulationState {
    pub fn is_empty(&self) -> bool {
        self.provinces.is_empty()
    }
}
impl StrategyState {
    pub fn province_people(&self, province: &str) -> Option<&ProvincePeople> {
        self.population.provinces.get(province)
    }
    /// Provinces with people under one government, with their identity.
    pub fn peopled<'a>(
        &'a self,
        holder: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a ProvincePeople)> + 'a {
        self.provinces_of(holder)
            .filter_map(|(id, _)| Some((id, self.population.provinces.get(id)?)))
    }
}
fn is_zero(n: &i64) -> bool {
    *n == 0
}
/// The country whose published rates and incomes describe a province.
pub(super) fn home_land(province: &str) -> &str {
    province_profile(province).map_or(province, |p| p.country.0.as_str())
}
/// Middle of a province in tenths of a degree.
pub(super) fn province_place(province: &str) -> [i32; 2] {
    province_profile(province)
        .map_or_else(|| land_facts(province).map_or([0, 0], |l| l.at), |p| p.at)
}
/// `n * num / den` in whole people. The rest is rounded up or down by a fixed draw, so that
/// small places keep their rates without carrying fractions about.
pub(super) fn whole(n: i64, (num, den): (i64, i64), draw: u64) -> i64 {
    if n <= 0 || num <= 0 {
        return 0;
    }
    let exact = i128::from(n) * i128::from(num);
    let den = i128::from(den.max(1));
    ((exact + i128::from(draw) % den) / den) as i64
}
/// Mix a key into a draw.
pub(super) fn stir(h: u64, k: u64) -> u64 {
    let h = (h ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^ (h >> 31)
}
