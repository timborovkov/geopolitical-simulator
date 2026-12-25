//! Home markets: what a good costs, who wants it and who makes it inside one country.
//!
//! There is one market. The world price is still formed by everyone's supply and
//! demand in `market.rs`; this module adds what happens behind each border: a home
//! price tied to the world price by freight, tariffs, access and stocks, demand with a
//! buyer behind it, companies that hire, fire, build and close, wages, strikes, and
//! the tools a government can use. Every share, elasticity and threshold in here is an
//! AUTHORED GAME VALUE, not a statistic.
use super::*;

mod ai;
mod market;
mod orders;
mod views;
mod work;
pub(in crate::strategy) use market::industry_price_answer;
pub(super) use market::{Wants, equilibrium_shelf};
pub use views::*;

simple_enum!(
    /// Who wants a good inside a country.
    HomeBuyer {
        Homes => "Households", Industry => "Industry", State => "Public services",
        Builders => "Building sites", Forces => "Armed forces", Stocks => "Refilling stocks",
    }
);
pub const HOME_BUYERS: usize = 6;
simple_enum!(
    /// How easily a private company may open a new plant.
    HomeLicence { Few => "Few licences", Open => "Open to all", Fast => "Fast track" }
);
simple_enum!(
    HomeSkill { Hands => "Unskilled", Craft => "Skilled", Learned => "Graduates" }
);
pub const HOME_SKILLS: usize = 3;
/// Percent of the ordinary world price a cap allows; zero stands for no cap.
pub const HOME_CAPS: [i32; 4] = [0, 120, 100, 85];
pub const HOME_SUBSIDIES: [i32; 4] = [0, 5, 10, 20];
pub const HOME_TAXES: [i32; 4] = [0, 5, 10, 20];
/// Goods a government can champion at once.
pub const HOME_CHAMPIONS: usize = 2;
/// Months of home prices and wages kept.
pub(super) const HOME_HISTORY: usize = 37;
/// Days before ownership of the same industry can change again.
pub(super) const DEED_DAYS: u32 = 730;
/// Days between two emergency contracts for the same good.
pub(super) const CONTRACT_DAYS: u32 = 90;
/// Social groups with a purse of their own, in `SocialGroup` order.
pub(super) const PURSES: usize = 10;

/// What the government has decided about one good.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HomePolicy {
    /// Percent of sales paid to the makers.
    pub subsidy: i32,
    /// Percent of the ordinary price; zero when prices are free.
    pub cap: i32,
    /// Percent added to every sale.
    pub tax: i32,
    pub ration: bool,
    pub licence: HomeLicence,
    pub champion: bool,
}
impl Default for HomePolicy {
    fn default() -> Self {
        Self {
            subsidy: 0,
            cap: 0,
            tax: 0,
            ration: false,
            licence: HomeLicence::Open,
            champion: false,
        }
    }
}
/// A plant going up without an order from the government.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HomeSite {
    pub good: Good,
    pub done: u32,
    pub days: u32,
    /// Ordered by planners and state companies rather than private owners.
    pub state: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HomeStrike {
    pub good: Good,
    pub since: CampaignDay,
    pub until: CampaignDay,
}
/// One country's side of the goods market. Unopened while its prices are zero.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct HomeMarket {
    /// On the same scale as the world price: 10 000 is ordinary.
    pub prices: [i32; GOODS],
    /// Prices every thirty days, oldest first.
    pub history: Vec<[i32; GOODS]>,
    /// Yearly demand at base prices by buyer, in `HomeBuyer` order.
    pub demand: [[i64; HOME_BUYERS]; GOODS],
    /// Stocks of traders and factories, 1000 is the usual amount.
    pub shelves: [i32; GOODS],
    /// Needs met before stocks were touched, in thousandths.
    pub fresh: [i32; GOODS],
    /// Workforce of each industry against a full normal shift, in thousandths.
    pub staff: [i32; GOODS],
    /// How keenly importers ship each good here, in thousandths.
    pub haul: [i32; GOODS],
    /// Thousandths of foreign supply that can reach the country at all.
    pub access: [i32; GOODS],
    /// Thousandths of home sales drained abroad by a price kept low.
    pub drain: [i32; GOODS],
    /// Percent of each industry the state owns.
    pub owned: [i32; GOODS],
    /// The same when the campaign began, which ordinary taxes already reflect.
    pub founded: [i32; GOODS],
    /// Months in a row each industry has lost money.
    pub losses: [i32; GOODS],
    pub policy: [HomePolicy; GOODS],
    /// When ownership last changed hands and when goods were last bought in a hurry.
    pub deeds: BTreeMap<Good, CampaignDay>,
    pub contracts: BTreeMap<Good, CampaignDay>,
    pub sites: Vec<HomeSite>,
    /// Profits companies have set aside for building, and what they still owe builders,
    /// in millions. The goods market settles through the external account, as the
    /// Treasury's industrial income does; builders' pay reaches households from there.
    pub till: i64,
    pub dues: i64,
    /// How bold investors feel, 0 to 100, and how they felt a month ago.
    pub confidence: i32,
    pub mood_before: i32,
    /// Return on output investors have grown used to, in thousandths.
    pub usual_return: i32,
    /// Pay by skill, 10 000 is ordinary for the country's productivity.
    pub wages: [i32; HOME_SKILLS],
    pub wage_history: Vec<i32>,
    /// Industrial jobs a month ago and by skill as people are used to.
    pub jobs_before: i64,
    pub usual_skills: [i64; HOME_SKILLS],
    /// Thousandths of the workforce idle beyond the ordinary, negative when hands are short.
    pub slack: i32,
    pub strike: Option<HomeStrike>,
    /// This year's crop against an ordinary one, in thousandths.
    pub harvest: i32,
    /// Seasonal pull on food and fuel prices, in basis points.
    pub season: [i32; 2],
    /// Output lost as the best oil, gas, coal and metal runs out, in hundredths of a percent.
    pub wear: [i32; 4],
    /// Real income of each social group, 1000 is ordinary.
    pub purse: Vec<i32>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HomeOrder {
    Subsidise {
        good: Good,
        percent: i32,
    },
    CapPrice {
        good: Good,
        percent: i32,
    },
    TaxSales {
        good: Good,
        percent: i32,
    },
    Ration {
        good: Good,
        on: bool,
    },
    Licence {
        good: Good,
        rule: HomeLicence,
    },
    Champion {
        good: Good,
        on: bool,
    },
    Nationalise {
        good: Good,
    },
    Privatise {
        good: Good,
    },
    /// Buy abroad at any price, for delivery now.
    EmergencyContract {
        good: Good,
    },
    /// Put part of the national reserve on the home market.
    ReleaseStock {
        good: Good,
    },
    SettleStrike,
}
impl HomeOrder {
    pub fn good(&self) -> Option<Good> {
        match self {
            Self::Subsidise { good, .. }
            | Self::CapPrice { good, .. }
            | Self::TaxSales { good, .. }
            | Self::Ration { good, .. }
            | Self::Licence { good, .. }
            | Self::Champion { good, .. }
            | Self::Nationalise { good }
            | Self::Privatise { good }
            | Self::EmergencyContract { good }
            | Self::ReleaseStock { good } => Some(*good),
            Self::SettleStrike => None,
        }
    }
}
impl HomeMarket {
    pub fn is_open(&self) -> bool {
        self.prices[0] > 0
    }
    pub fn policy(&self, good: Good) -> &HomePolicy {
        &self.policy[good.index()]
    }
    /// Average pay across skills, weighted by how many people hold them.
    pub fn pay(&self) -> i32 {
        (self.wages[0] * 4 + self.wages[1] * 4 + self.wages[2] * 2) / 10
    }
    /// Private and state sites under way in one industry.
    pub fn building(&self, good: Good) -> i32 {
        self.sites.iter().filter(|s| s.good == good).count() as i32
    }
    pub(super) fn valid(&self, day: CampaignDay) -> bool {
        if !self.is_open() {
            return *self == Self::default();
        }
        let per_mille = |v: &i32| (0..=1000).contains(v);
        self.prices.iter().all(|p| (1500..=60_000).contains(p))
            && !self.history.is_empty()
            && self.history.len() <= HOME_HISTORY
            && self
                .demand
                .iter()
                .flatten()
                .all(|v| (0..=1_000_000_000_000).contains(v))
            && self.shelves.iter().all(|v| (0..=2000).contains(v))
            && self.fresh.iter().all(per_mille)
            && self.staff.iter().all(|v| (400..=1100).contains(v))
            && self.haul.iter().all(|v| (200..=1400).contains(v))
            && self.access.iter().all(per_mille)
            && self.drain.iter().all(per_mille)
            && self.owned.iter().all(|v| (0..=100).contains(v))
            && self.founded.iter().all(|v| (0..=100).contains(v))
            && self.losses.iter().all(|v| (0..=120).contains(v))
            && self.policy.iter().all(|p| {
                HOME_SUBSIDIES.contains(&p.subsidy)
                    && HOME_CAPS.contains(&p.cap)
                    && HOME_TAXES.contains(&p.tax)
            })
            && self.policy.iter().filter(|p| p.champion).count() <= HOME_CHAMPIONS
            && self
                .deeds
                .values()
                .chain(self.contracts.values())
                .all(|d| *d <= day)
            && self.sites.len() <= 6
            && (0..=1_000_000_000_000).contains(&self.dues)
            && (0..=1_000_000_000_000).contains(&self.till)
            && self.sites.iter().all(|s| s.done < s.days)
            && (0..=100).contains(&self.confidence)
            && (0..=100).contains(&self.mood_before)
            && (-2000..=2000).contains(&self.usual_return)
            && self.wages.iter().all(|w| (5000..=20_000).contains(w))
            && !self.wage_history.is_empty()
            && self.wage_history.len() <= HOME_HISTORY
            && (0..=1_000_000_000).contains(&self.jobs_before)
            && self
                .usual_skills
                .iter()
                .all(|v| (0..=1_000_000_000).contains(v))
            && (-200..=500).contains(&self.slack)
            && self
                .strike
                .as_ref()
                .is_none_or(|s| s.since <= day && s.until > s.since)
            && (500..=1500).contains(&self.harvest)
            && self.season.iter().all(|v| (-2000..=2000).contains(v))
            && self.wear.iter().all(|v| (0..=2500).contains(v))
            && self.purse.len() == PURSES
            && self.purse.iter().all(|v| (300..=2500).contains(v))
    }
}
/// Percent of an industry the state holds when the campaign begins, and the range its
/// economic law keeps it in.
pub(super) fn state_share(law: Statute) -> (i32, i32, i32) {
    match law {
        Statute::FreeMarket => (5, 0, 30),
        Statute::SocialMarket => (15, 0, 60),
        Statute::CommandEconomy => (95, 75, 100),
        _ => (40, 10, 90),
    }
}
