//! Prices, pay and trade of a country by group of goods, for prices at large, currencies and
//! foreign policy. The economy of buildings and markets sets them after every week.
use super::*;

/// Months of prices and pay kept.
const HOME_HISTORY: usize = 37;
/// What a household basket holds, by weight.
pub const HOME_BASKET: [(Good, i64); 5] = [
    (Good::Grain, 10),
    (Good::Consumer, 5),
    (Good::Oil, 5),
    (Good::Gas, 4),
    (Good::Pharma, 4),
];

/// Work has stopped at the makers of one group of goods.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HomeStrike {
    pub good: Good,
    pub since: CampaignDay,
    pub until: CampaignDay,
}

/// One country's side of the market. Unopened while its prices are zero.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct HomeMarket {
    /// On the same scale as the world price: 10 000 is ordinary.
    pub prices: [i32; GOODS],
    /// Prices every thirty days, oldest first.
    pub history: Vec<[i32; GOODS]>,
    /// Staff of the makers of each group against their posts, in thousandths.
    pub staff: [i32; GOODS],
    /// Pay against productivity, 10 000 on the first day.
    pub pay: i32,
    pub pay_history: Vec<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strike: Option<HomeStrike>,
}
impl HomeMarket {
    pub fn is_open(&self) -> bool {
        self.prices[0] > 0
    }
    /// A month is over.
    pub(super) fn keep_month(&mut self) {
        self.history.push(self.prices);
        self.pay_history.push(self.pay);
        if self.history.len() > HOME_HISTORY {
            self.history.remove(0);
        }
        if self.pay_history.len() > HOME_HISTORY {
            self.pay_history.remove(0);
        }
    }
    pub(super) fn valid(&self) -> bool {
        if !self.is_open() {
            return *self == Self::default();
        }
        self.prices.iter().all(|p| (1500..=60_000).contains(p))
            && (1..=HOME_HISTORY).contains(&self.history.len())
            && (1..=HOME_HISTORY).contains(&self.pay_history.len())
            && self.staff.iter().all(|v| (0..=1100).contains(v))
            && (5000..=20_000).contains(&self.pay)
            && self.strike.is_none_or(|s| s.since < s.until)
    }
}
/// The value a list had some months ago, or its oldest.
fn before<T>(history: &[T], months: usize) -> Option<&T> {
    let at = history.len().checked_sub(months.max(1));
    at.and_then(|i| history.get(i)).or(history.first())
}
/// One good's part in the home price index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HomeIndexPart {
    pub good: Good,
    /// Thousandths of the basket.
    pub weight: i32,
    /// Home price, 10 000 is ordinary.
    pub price: i32,
    /// What the good adds to the index, in hundredths of a point from 100.
    pub adds: i32,
}
/// Yearly foreign trade in goods at world prices, in millions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeTradeValue {
    pub exports: i64,
    pub imports: i64,
}
/// Thousandths of a need covered from abroad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeDependence {
    pub energy: i32,
    pub food: i32,
}
impl World {
    fn open_home(&self, id: &CountryId) -> Option<&HomeMarket> {
        let home = &self.national_industry(id)?.home;
        home.is_open().then_some(home)
    }
    /// What a good costs in a country, 10 000 at the ordinary world price.
    pub fn home_price(&self, id: &CountryId, good: Good) -> i32 {
        self.open_home(id)
            .map_or(10_000, |h| h.prices[good.index()])
    }
    pub fn home_price_index_parts(&self, id: &CountryId) -> Vec<HomeIndexPart> {
        let total: i64 = HOME_BASKET.iter().map(|(_, w)| w).sum();
        HOME_BASKET
            .iter()
            .map(|(good, w)| {
                let price = self.home_price(id, *good);
                HomeIndexPart {
                    good: *good,
                    weight: (w * 1000 / total) as i32,
                    price,
                    adds: (i64::from(price - 10_000) * w / total) as i32,
                }
            })
            .collect()
    }
    /// Change of pay over some months, in basis points, on top of productivity.
    pub fn home_wage_growth(&self, id: &CountryId, months: usize) -> i32 {
        let Some(home) = self.open_home(id) else {
            return 0;
        };
        let old = before(&home.pay_history, months).copied();
        let old = i64::from(old.unwrap_or(10_000).max(1));
        ((i64::from(home.pay) - old) * 10_000 / old) as i32
    }
    /// Demand against what industry could make at full shifts plus what it can import, in
    /// thousandths: above 1000 the economy runs hot.
    pub fn home_demand_pressure(&self, id: &CountryId) -> i32 {
        let Some(n) = self.national_industry(id).filter(|n| n.home.is_open()) else {
            return 1000;
        };
        let (mut want, mut can) = (0i64, 0i64);
        for k in 0..GOODS {
            let shift = i64::from(n.home.staff[k].max(400));
            want += n.need[k] + n.exported[k];
            can += n.made[k] * 1000 / shift + n.imported[k];
        }
        (want * 1000 / can.max(1)).clamp(0, 5000) as i32
    }
    pub fn home_trade_value(&self, id: &CountryId) -> HomeTradeValue {
        let (Some(s), Some(n)) = (&self.strategy, self.national_industry(id)) else {
            return HomeTradeValue::default();
        };
        let worth = |q: &[i64; GOODS]| {
            let rows = q.iter().zip(&s.industry.prices);
            rows.map(|(q, p)| q * i64::from(*p) / 10_000).sum()
        };
        HomeTradeValue {
            exports: worth(&n.exported),
            imports: worth(&n.imported),
        }
    }
    pub fn home_dependence(&self, id: &CountryId) -> HomeDependence {
        let Some(n) = self.national_industry(id) else {
            return HomeDependence::default();
        };
        let share = |goods: &[Good]| {
            let need: i64 = goods.iter().map(|g| n.need[g.index()]).sum();
            let bought: i64 = goods.iter().map(|g| n.imported[g.index()]).sum();
            (bought * 1000 / need.max(1)).clamp(0, 1000) as i32
        };
        HomeDependence {
            energy: share(&[Good::Oil, Good::Gas, Good::Coal]),
            food: share(&[Good::Grain]),
        }
    }
    /// Home price now against `months` ago, in percent.
    pub fn home_price_trend(&self, id: &CountryId, good: Good, months: usize) -> i32 {
        let Some(home) = self.open_home(id) else {
            return 0;
        };
        let k = good.index();
        let then = before(&home.history, months).map_or(10_000, |h| h[k]);
        (home.prices[k] - then) * 100 / then.max(1)
    }
    /// How far home prices move the cost of energy and food in the household accounts, in basis
    /// points: energy first, then food. Half of it reaches households.
    pub(crate) fn home_bill_factors(&self, id: &CountryId) -> (i64, i64) {
        if self.open_home(id).is_none() {
            return (10_000, 10_000);
        }
        let price = |g: Good| i64::from(self.home_price(id, g));
        let half = |v: i64| (10_000 + (v - 10_000) / 2).clamp(7000, 16_000);
        (
            half((price(Good::Oil) * 5 + price(Good::Gas) * 3 + price(Good::Coal) * 2) / 10),
            half(price(Good::Grain)),
        )
    }
}
impl World {
    /// Once a month: workers whose pay fell behind prices may stop work in one industry. A wage
    /// pact keeps the peace. Odds, lengths and weights are AUTHORED.
    pub(super) fn home_strikes(&mut self, id: &CountryId) {
        let day = self.day;
        let coin = self.coin(id);
        let pay = i64::from(coin.real_pay);
        let pact = coin.wage_pact.is_some();
        let n = &self.st().industry.nations[id];
        if let Some(strike) = n.home.strike {
            if pact || strike.until <= day {
                self.st_mut()
                    .industry
                    .nations
                    .get_mut(id)
                    .expect("nation")
                    .home
                    .strike = None;
                if id == &self.player {
                    let name = strike.good.info().industry.to_lowercase();
                    self.event(id, false, format!("The strike in {name} is over."));
                }
            }
            return;
        }
        if pact || !n.home.is_open() {
            return;
        }
        let anger = ((9900 - pay) / 25).clamp(0, 60);
        let voice = match self.polity(id).law(LawCategory::Labour) {
            Statute::UnionsBanned => 25,
            Statute::OfficialUnions => 40,
            _ => 100,
        };
        let chance = (8 + anger * 4) * voice / 100;
        if i64::from(self.roll(&format!("home:strike:{}", id.0), 1000)) >= chance {
            return;
        }
        let good = (Good::ALL.iter())
            .filter(|g| n.levels[g.index()] >= 3 && **g != Good::Services)
            .max_by_key(|g| {
                let luck = self.roll(&format!("home:union:{}:{}", id.0, g.index()), 40);
                (n.levels[g.index()].min(30) + luck as i32, **g)
            })
            .copied();
        let Some(good) = good else {
            return;
        };
        let length = 25 + self.roll(&format!("home:strike:{}:days", id.0), 40) as u32;
        let strike = HomeStrike {
            good,
            since: day,
            until: CampaignDay::new(day.units() + length),
        };
        self.st_mut()
            .industry
            .nations
            .get_mut(id)
            .expect("nation")
            .home
            .strike = Some(strike);
        if id == &self.player {
            let name = good.info().industry.to_lowercase();
            let text = format!(
                "Strike: work stops across your {name}. It ends by itself, or with a wage pact."
            );
            self.event(id, true, text);
        }
    }
}
