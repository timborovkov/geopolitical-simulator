//! Read-only projections of home markets for screens, other systems and the AI.
pub use super::market::HomePriceParts;
use super::*;

/// What a household basket holds, by weight.
pub const HOME_BASKET: [(Good, i64); 5] = [
    (Good::Grain, 10),
    (Good::Consumer, 5),
    (Good::Oil, 5),
    (Good::Gas, 4),
    (Good::Pharma, 4),
];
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
/// What would follow if one supplier stopped selling tomorrow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeSupplierLoss {
    /// Thousandths of the national need that come from this supplier.
    pub share: i32,
    /// Needs met today and in the worst month, in thousandths.
    pub supply_now: i32,
    pub supply_then: i32,
    pub price_now: i32,
    pub price_then: i32,
    /// Days that commercial stocks and the national reserve would bridge.
    pub days: i32,
}
/// Where a good on the home market comes from and where it goes, at base prices a year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeFlows {
    pub made: i64,
    pub imported: i64,
    /// Drawn from commercial stocks and the national reserve.
    pub stocks: i64,
    pub missing: i64,
    pub demand: [i64; HOME_BUYERS],
    pub exported: i64,
    pub unsold: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HomeTrouble {
    Shortage,
    Strike,
    Dear,
    ThinStocks,
    Glut,
    Losses,
}
/// Something wrong at home, why, and what would help.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeWarning {
    pub good: Good,
    pub trouble: HomeTrouble,
    /// 0 to 100, most pressing highest.
    pub weight: i32,
    pub text: String,
    pub advice: String,
    /// An order that would help and is possible today.
    pub remedy: Option<IndustryOrder>,
}

impl World {
    fn home_nation(&self, id: &CountryId) -> Option<(&IndustryState, &NationIndustry)> {
        let market = &self.strategy.as_ref()?.industry;
        Some((market, market.nations.get(id)?))
    }
    pub fn home_market(&self, id: &CountryId) -> Option<&HomeMarket> {
        self.home_nation(id).map(|(_, n)| &n.home)
    }
    /// What a good costs in a country, 10 000 at the ordinary world price.
    pub fn home_price(&self, id: &CountryId, good: Good) -> i32 {
        self.home_nation(id)
            .map_or(10_000, |(m, n)| m.national_price(n, good))
    }
    /// Price level of the household basket, 10 000 at ordinary world prices.
    pub fn home_price_index(&self, id: &CountryId) -> i32 {
        self.home_nation(id)
            .map_or(10_000, |(m, n)| m.home_living(n) as i32)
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
    /// Change of the home price index over some months, in basis points.
    pub fn home_price_change(&self, id: &CountryId, months: usize) -> i32 {
        let Some((_, n)) = self.home_nation(id) else {
            return 0;
        };
        let history = &n.home.history;
        let Some(then) = history
            .len()
            .checked_sub(months.max(1))
            .and_then(|i| history.get(i))
            .or(history.first())
        else {
            return 0;
        };
        let total: i64 = HOME_BASKET.iter().map(|(_, w)| w).sum();
        let old: i64 = HOME_BASKET
            .iter()
            .map(|(g, w)| w * i64::from(then[g.index()]))
            .sum::<i64>()
            / total;
        ((i64::from(self.home_price_index(id)) - old) * 10_000 / old.max(1)) as i32
    }
    /// Average pay against productivity, 10 000 is ordinary.
    pub fn home_wage_index(&self, id: &CountryId) -> i32 {
        self.home_market(id)
            .filter(|h| h.is_open())
            .map_or(10_000, HomeMarket::pay)
    }
    /// Change of average pay over some months, in basis points, on top of productivity.
    pub fn home_wage_growth(&self, id: &CountryId, months: usize) -> i32 {
        let Some(home) = self.home_market(id).filter(|h| h.is_open()) else {
            return 0;
        };
        let old = home
            .wage_history
            .len()
            .checked_sub(months.max(1))
            .and_then(|i| home.wage_history.get(i))
            .or(home.wage_history.first())
            .copied()
            .unwrap_or(10_000);
        ((i64::from(home.pay()) - i64::from(old)) * 10_000 / i64::from(old.max(1))) as i32
    }
    /// Demand against what industry could make at full shifts plus what it can import, in
    /// thousandths: above 1000 the economy runs hot.
    pub fn home_demand_pressure(&self, id: &CountryId) -> i32 {
        let Some((_, n)) = self.home_nation(id) else {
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
        let Some((m, n)) = self.home_nation(id) else {
            return HomeTradeValue::default();
        };
        let worth = |q: &[i64; GOODS]| {
            q.iter()
                .zip(&m.prices)
                .map(|(q, p)| q * i64::from(*p) / 10_000)
                .sum()
        };
        HomeTradeValue {
            exports: worth(&n.exported),
            imports: worth(&n.imported),
        }
    }
    pub fn home_dependence(&self, id: &CountryId) -> HomeDependence {
        let Some((_, n)) = self.home_nation(id) else {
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
    /// What losing one power as a supplier would do in the first months.
    pub fn home_supplier_loss(
        &self,
        content: &Content,
        id: &CountryId,
        supplier: &CountryId,
        good: Good,
    ) -> HomeSupplierLoss {
        let Some((m, n)) = self.home_nation(id) else {
            return HomeSupplierLoss::default();
        };
        let k = good.index();
        let of_imports = i64::from(self.supplier_share(content, id, supplier, good));
        let need = n.need[k].max(1);
        let share = (of_imports * n.imported[k] / need).clamp(0, 1000) as i32;
        // Rival sellers make up a good third at once.
        let lost = share * 65 / 100;
        let mut then = n.clone();
        then.supply[k] = (n.supply[k] - lost).max(0);
        let now = m.home_parts(n, good).total();
        let after = m.home_parts(&then, good).total();
        let price = m.national_price(n, good);
        let bridge = i64::from(n.home.shelves[k]) * 45 / 1000 + n.stock[k] * 365 / need;
        HomeSupplierLoss {
            share,
            supply_now: n.supply[k],
            supply_then: then.supply[k],
            price_now: price,
            price_then: price + after - now,
            days: if lost > 0 {
                (bridge * 1000 / i64::from(lost)).min(999) as i32
            } else {
                999
            },
        }
    }
    pub fn home_flows(&self, id: &CountryId, good: Good) -> HomeFlows {
        let Some((_, n)) = self.home_nation(id) else {
            return HomeFlows::default();
        };
        let k = good.index();
        let served = n.need[k] * i64::from(n.supply[k]) / 1000;
        let made = n.made[k];
        let kept = made.min(n.need[k]);
        let drained = kept * i64::from(n.home.drain[k]) / 1000;
        HomeFlows {
            made,
            imported: n.imported[k],
            stocks: (served - (kept - drained) - n.imported[k]).max(0),
            missing: (n.need[k] - served).max(0),
            demand: n.home.demand[k],
            exported: n.exported[k],
            unsold: (made - n.need[k] - n.exported[k]).max(0),
        }
    }
    /// The price a home market is heading for, part by part.
    pub fn home_price_parts(&self, id: &CountryId, good: Good) -> HomePriceParts {
        self.home_nation(id)
            .map_or_else(HomePriceParts::default, |(m, n)| m.home_parts(n, good))
    }
    /// Why a good costs what it does here, in index points on top of the world price.
    pub fn home_price_reasons(&self, id: &CountryId, good: Good) -> Vec<(String, i32)> {
        let Some((m, n)) = self.home_nation(id) else {
            return vec![];
        };
        let p = m.home_parts(n, good);
        let mut out: Vec<(String, i32)> = [
            (
                if p.freight >= 0 {
                    "Freight from abroad"
                } else {
                    "Freight saved: made here and sold abroad"
                },
                p.freight,
            ),
            ("Tariff", p.tariff),
            ("Sanctions and blockades force detours", p.detour),
            ("Licences", p.licence),
            ("Time of year", p.season),
            ("Subsidy to makers", p.subsidy),
            ("Sales tax", p.tax),
            ("Not enough to go round", p.shortage),
            ("Unsold goods", p.glut),
            ("Price cap", p.cap),
        ]
        .into_iter()
        .map(|(label, v)| (label.to_string(), ((v + v.signum() * 50) / 100) as i32))
        .filter(|(_, v)| *v != 0)
        .collect();
        let on_way = (i64::from(m.national_price(n, good)) - i64::from(p.total())) / 100;
        if on_way.abs() >= 1 {
            out.push((
                if on_way > 0 {
                    "Still falling towards this".into()
                } else {
                    "Still climbing towards this".into()
                },
                on_way as i32,
            ));
        }
        out
    }
    /// Home price now against `months` ago, in percent.
    pub fn home_price_trend(&self, id: &CountryId, good: Good, months: usize) -> i32 {
        let Some(home) = self.home_market(id).filter(|h| h.is_open()) else {
            return 0;
        };
        let k = good.index();
        let then = home
            .history
            .len()
            .checked_sub(months.max(1))
            .and_then(|i| home.history.get(i))
            .or(home.history.first())
            .map_or(10_000, |h| h[k]);
        (home.prices[k] - then) * 100 / then.max(1)
    }
    /// Percent of an industry's normal shifts at work, and the change in jobs that private
    /// sites under way will bring.
    pub fn home_shift(&self, id: &CountryId, good: Good) -> i32 {
        self.home_market(id)
            .map_or(100, |h| (h.shift(good) / 10) as i32)
    }
    /// Points a group's standard of living owes to what its pay can buy.
    pub(in crate::strategy) fn home_purse_mood(&self, id: &CountryId, kind: SocialGroup) -> i32 {
        self.home_market(id)
            .and_then(|h| h.purse.get(kind as usize))
            .map_or(0, |v| ((v - 1000) / 40).clamp(-6, 6))
    }
    /// How far home prices move the cost of food and energy in the household economy, in
    /// basis points: energy first, then food.
    ///
    /// The older daily quotes measure whether today's physical supply meets the national
    /// ration; this is what the wider market does to the same bill. Half of it reaches
    /// households, the rest is absorbed by shops and utilities.
    pub(crate) fn home_bill_factors(&self, id: &CountryId) -> (i64, i64) {
        let Some((m, n)) = self.home_nation(id).filter(|(_, n)| n.home.is_open()) else {
            return (10_000, 10_000);
        };
        let price = |g: Good| i64::from(m.national_price(n, g));
        let half = |v: i64| (10_000 + (v - 10_000) / 2).clamp(7000, 16_000);
        (
            half((price(Good::Oil) * 5 + price(Good::Gas) * 3 + price(Good::Coal) * 2) / 10),
            half(price(Good::Grain)),
        )
    }
    /// Why a good is short here, in a few words.
    fn home_cause(&self, id: &CountryId, good: Good) -> String {
        let Some((_, n)) = self.home_nation(id) else {
            return String::new();
        };
        let k = good.index();
        let home = &n.home;
        if home.strike.is_some_and(|s| s.good == good) {
            return "a strike has stopped the plants".into();
        }
        if self.blockaded(id).is_some() && n.imported[k] < n.need[k] {
            return "your ports are blockaded".into();
        }
        if home.drain[k] > 40 {
            return "the price cap sends it abroad".into();
        }
        if home.policy[k].cap > 0 && home.haul[k] < 900 {
            return "importers earn too little under the price cap".into();
        }
        if home.access[k] < 850 {
            return "sanctions and refusals close the usual routes".into();
        }
        if n.levels[k] > 0
            && let Some((input, at)) = self.industry_bottleneck(id, good)
            && at < 90
        {
            return format!("your plants lack {}", input.lower());
        }
        if good == Good::Grain && home.harvest < 950 {
            return "the harvest was poor".into();
        }
        let world = &self.st().industry;
        if world.demand[k] * 100 > world.supply[k] * 104 {
            return "the whole world is short of it".into();
        }
        "you make too little and importers cannot keep up".into()
    }
    /// What is wrong on the home market and what to do about it, most pressing first.
    pub fn home_warnings(&self, content: &Content, id: &CountryId) -> Vec<HomeWarning> {
        let Some((m, n)) = self.home_nation(id).filter(|(_, n)| n.home.is_open()) else {
            return vec![];
        };
        let can = |order: IndustryOrder| {
            self.strategy_terms(content, id, &StrategyAction::Industry(order.clone()))
                .is_ok()
                .then_some(order)
        };
        let first = |orders: Vec<IndustryOrder>| orders.into_iter().find_map(&can);
        let mut out = vec![];
        for g in Good::ALL {
            let k = g.index();
            if n.need[k] == 0 && n.levels[k] == 0 {
                continue;
            }
            let good = *g;
            let home = &n.home;
            let policy = home.policy(good);
            let met = n.supply[k];
            let vital = matches!(good, Good::Grain | Good::Oil | Good::Gas | Good::Pharma);
            if home.strike.is_some_and(|s| s.good == good) {
                out.push(HomeWarning {
                    good,
                    trouble: HomeTrouble::Strike,
                    weight: 70,
                    text: format!("Strike in {}", good.info().industry.to_lowercase()),
                    advice: "Settle it for a small rise in pay, or wait it out".into(),
                    remedy: can(IndustryOrder::Home(HomeOrder::SettleStrike)),
                });
            }
            if met < 930 {
                let cause = self.home_cause(id, good);
                let capped = policy.cap > 0 && (home.drain[k] > 40 || home.haul[k] < 900);
                let remedy = if capped {
                    can(IndustryOrder::Home(HomeOrder::CapPrice {
                        good,
                        percent: 0,
                    }))
                } else {
                    let mut ideas = vec![];
                    if met < 850 {
                        if n.stock[k] > 0 {
                            ideas.push(IndustryOrder::Home(HomeOrder::ReleaseStock { good }));
                        }
                        ideas.push(IndustryOrder::Home(HomeOrder::EmergencyContract { good }));
                    }
                    if n.tariffs[k] > 0 {
                        ideas.push(IndustryOrder::SetTariff { good, percent: 0 });
                    }
                    // Plants that stand idle for want of coal need coal, not more plants.
                    let starved = self
                        .industry_bottleneck(id, good)
                        .filter(|(_, at)| n.levels[k] > 0 && *at < 90);
                    ideas.push(IndustryOrder::Expand {
                        good: starved.map_or(good, |(input, _)| input),
                    });
                    first(ideas)
                };
                let hungry: Vec<String> = Good::ALL
                    .iter()
                    .filter(|o| {
                        n.levels[o.index()] > 0
                            && self
                                .industry_bottleneck(id, **o)
                                .is_some_and(|(input, _)| input == good)
                    })
                    .map(|o| o.info().industry.to_lowercase())
                    .take(2)
                    .collect();
                let spread = if hungry.is_empty() {
                    String::new()
                } else {
                    format!(". It slows {}", hungry.join(" and "))
                };
                out.push(HomeWarning {
                    good,
                    trouble: HomeTrouble::Shortage,
                    weight: ((1000 - met) / if vital { 5 } else { 8 }).min(100),
                    text: format!("{}: {}% of needs met", good.label(), met / 10),
                    advice: format!("Because {cause}{spread}"),
                    remedy,
                });
            } else if home.prices[k] > 13_000 {
                let stock = (n.stock[k] > 0)
                    .then_some(IndustryOrder::Home(HomeOrder::ReleaseStock { good }));
                let duty =
                    (n.tariffs[k] > 0).then_some(IndustryOrder::SetTariff { good, percent: 0 });
                let ideas = stock
                    .into_iter()
                    .chain(duty)
                    .chain([IndustryOrder::Expand { good }])
                    .collect();
                out.push(HomeWarning {
                    good,
                    trouble: HomeTrouble::Dear,
                    weight: ((home.prices[k] - 10_000) / 200).min(if vital { 60 } else { 40 }),
                    text: format!("{}: price at {}", good.label(), home.prices[k] / 100),
                    advice: "More plants, lower tariffs or released stocks bring it down".into(),
                    remedy: first(ideas),
                });
            } else if vital
                && home.shelves[k] < 500
                && n.imported[k] * 3 > n.need[k]
                && n.stock[k] * 20 < n.need[k]
            {
                out.push(HomeWarning {
                    good,
                    trouble: HomeTrouble::ThinStocks,
                    weight: 25,
                    text: format!("{}: stocks are thin", good.label()),
                    advice: "One lost shipment would empty shelves. Build a reserve".into(),
                    remedy: (good.storable())
                        .then_some(IndustryOrder::SetReserve { good, days: 60 })
                        .and_then(can),
                });
            }
            let margin = m.margin(n, good);
            if n.levels[k] >= 3 && margin < -40 {
                let unsold = (n.made[k] - n.need[k] - n.exported[k]) * 10 > n.made[k];
                out.push(HomeWarning {
                    good,
                    trouble: if unsold {
                        HomeTrouble::Glut
                    } else {
                        HomeTrouble::Losses
                    },
                    weight: ((-margin) / 8).clamp(8, 45) as i32,
                    text: if unsold {
                        format!("{}: more made than sold", good.label())
                    } else {
                        format!("{} lose money", good.info().industry)
                    },
                    advice: if home.losses[k] >= 6 {
                        "Plants will close. Support them, or let the workers move on".into()
                    } else {
                        "Shifts are cut first. Stop building here, or support the makers".into()
                    },
                    remedy: (policy.subsidy == 0)
                        .then_some(IndustryOrder::Home(HomeOrder::Subsidise {
                            good,
                            percent: 5,
                        }))
                        .and_then(can),
                });
            }
        }
        out.sort_by(|a, b| {
            b.weight
                .cmp(&a.weight)
                .then(a.good.cmp(&b.good))
                .then(a.trouble.cmp(&b.trouble))
        });
        out
    }
}
