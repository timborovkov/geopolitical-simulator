//! Read-only projections of industry and trade for clients, orders and the AI.
use super::market::{input_limit, recipe, tie_weight};
use super::*;
use crate::strategy::views::gdp;

/// One nation's industrial accounts at today's prices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndustryBooks {
    /// Effect on the budget, in basis points of GDP a year.
    pub income: i32,
    /// Treasury receipts before ordinary taxes are set aside, in hundredths of a basis point.
    pub taken: i64,
    /// Yearly profit by industry, in millions.
    pub profit: [i64; GOODS],
    pub tariffs: i64,
    /// Yearly value of exports less imports, in millions.
    pub balance: i64,
    pub jobs: i64,
    pub smoke: i64,
    pub hardship: i64,
    /// Household price level, 10 000 at ordinary world prices.
    pub living: i64,
    /// Points of public mood by cause.
    pub mood: [(&'static str, i32); 4],
}
/// Where an imported good comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    Power(CountryId),
    /// A region of smaller states.
    Region(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supplier {
    pub origin: Origin,
    /// Thousandths of this country's imports of the good.
    pub share: i32,
}
/// What one more level would cost and earn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Investment {
    pub cost: i64,
    pub days: u32,
    /// Yearly output of the level at base prices.
    pub output: i64,
    /// Yearly change in Treasury receipts, in millions, at the price it leads to.
    pub gain: i64,
    /// Tenths of a year; absent when it never pays back.
    pub payback: Option<i64>,
    /// Change in the world price index, in hundredths of a point.
    pub price_change: i32,
}
/// Extra profit above a point stays with the companies.
fn windfall(extra: i64) -> i64 {
    let size = extra.abs();
    let kept = if size <= INCOME_FULL {
        size
    } else if size <= 360 {
        INCOME_FULL + (size - INCOME_FULL) / 2
    } else {
        240 + (size - 360) / 4
    };
    extra.signum() * kept
}
impl IndustryState {
    /// Freight and paperwork on foreign trade, in thousandths of value.
    pub fn freight(n: &NationIndustry) -> i64 {
        (45 - 35 * i64::from(n.ease) / 1000) * i64::from(100 - n.cheap_freight) / 100
    }
    /// What a good costs inside one country, on the same scale as the world price.
    pub fn national_price(&self, n: &NationIndustry, good: Good) -> i32 {
        let k = good.index();
        let world = i64::from(self.prices[k]);
        let need = n.need[k].max(1);
        // From 200 (imports a fifth or more) to -200 (exports as much).
        let lean = ((need - n.made[k]) * 1000 / need).clamp(-200, 200);
        let mut price = world * (1000 + Self::freight(n) * lean / 200) / 1000;
        price += price * i64::from(n.tariffs[k]) * lean.max(0) / 20_000;
        price += price * i64::from(1000 - n.supply[k]) * 6 / 10_000;
        let unsold = (n.made[k] - n.need[k] - n.exported[k]).max(0) * 1000 / n.made[k].max(1);
        price -= price * unsold * 3 / 10_000;
        price.clamp(1500, 60_000) as i32
    }
    /// Profit in thousandths of the base value of output.
    pub(super) fn margin(&self, n: &NationIndustry, good: Good) -> i64 {
        let k = good.index();
        let made = n.made[k].max(1);
        let abroad = (n.exported[k] * 1000 / made).clamp(0, 1000);
        let unsold =
            ((n.made[k] - n.need[k] - n.exported[k]).max(0) * 1000 / made).clamp(0, 1000 - abroad);
        let home = i64::from(self.national_price(n, good));
        let away = i64::from(self.prices[k]) * (1000 - Self::freight(n)) / 1000;
        let sales = (home * (1000 - abroad - unsold) + away * abroad) / 10_000;
        let inputs: i64 = recipe(good, n.methods[k])
            .map(|(g, v)| i64::from(self.national_price(n, g)) * v / 10_000)
            .sum();
        let info = good.info();
        sales - inputs - i64::from(info.running + n.methods[k].info().running)
    }
    pub(super) fn books(&self, content: &Content, id: &CountryId) -> IndustryBooks {
        let n = &self.nations[id];
        let gdp = gdp(content, id);
        let mut b = IndustryBooks::default();
        let mut taken = 0i64;
        for g in Good::ALL {
            let k = g.index();
            let info = g.info();
            let method = n.methods[k].info();
            b.profit[k] = n.made[k] * self.margin(n, *g) / 1000;
            taken += b.profit[k] * TREASURY_SHARE;
            // Smugglers and exemptions take a cut of every tariff.
            let duty =
                n.imported[k] * i64::from(self.prices[k]) / 10_000 * i64::from(n.tariffs[k]) * 7
                    / 1000;
            b.tariffs += duty;
            taken += duty * 100;
            b.balance += (n.exported[k] - n.imported[k]) * i64::from(self.prices[k]) / 10_000;
            let levels = i64::from(n.levels[k]) * 100;
            b.jobs += levels * i64::from(info.jobs * method.jobs) / 100;
            b.smoke += levels * i64::from(info.pollution * method.pollution) / 100;
        }
        let clean: i64 = n
            .research
            .effects()
            .map(|e| match e {
                TechEffect::CleanAir(v) => i64::from(*v),
                _ => 0,
            })
            .sum();
        b.smoke = b.smoke * (100 - clean).max(20) / 100;
        for (g, w) in [
            (Good::Grain, 10),
            (Good::Consumer, 5),
            (Good::Oil, 5),
            (Good::Gas, 4),
            (Good::Pharma, 4),
        ] {
            b.hardship += w * i64::from(1000 - n.supply[g.index()]);
            b.living += w * i64::from(self.national_price(n, g)) / 28;
        }
        // Hundredths of a basis point: money times 10 000 / GDP, times 100 for the
        // hundredths, over 100 because receipts were summed in percent.
        b.taken = taken * 10_000 / gdp;
        let crews = i64::from(n.crews - industry_profile(id).crews) * 3;
        b.income = (windfall((b.taken - n.ordinary) / 100) - crews).clamp(-400, 600) as i32;
        let jobs = (b.jobs - n.usual_jobs) * 40 / n.usual_jobs.max(1);
        let smoke = (b.smoke - n.usual_smoke) * 100 / n.usual_smoke.max(1);
        let smoke = if smoke > 15 {
            (15 - smoke) / 15
        } else {
            -smoke.min(0) / 20
        };
        b.mood = [
            ("Factory jobs", jobs.clamp(-4, 3) as i32),
            ("Smoke and dirty water", smoke.clamp(-4, 2) as i32),
            (
                "Shortages",
                ((n.usual_hardship - b.hardship) / 300).clamp(-8, 3) as i32,
            ),
            (
                "Cost of living",
                ((n.usual_living - b.living) / 1100).clamp(-4, 2) as i32,
            ),
        ];
        b
    }
    /// Price now against `months` ago, in percent.
    pub fn price_trend(&self, good: Good, months: usize) -> i32 {
        let k = good.index();
        let then = self
            .history
            .len()
            .checked_sub(months.max(1))
            .and_then(|i| self.history.get(i))
            .or(self.history.first())
            .map_or(10_000, |h| h[k]);
        (self.prices[k] - then) * 100 / then.max(1)
    }
}
impl World {
    pub fn national_industry(&self, id: &CountryId) -> Option<&NationIndustry> {
        self.strategy.as_ref()?.industry.nations.get(id)
    }
    /// Profit, trade, jobs and moods of one power at today's prices.
    pub fn industry_books(&self, content: &Content, id: &CountryId) -> IndustryBooks {
        match &self.strategy {
            Some(s) if s.industry.nations.contains_key(id) => s.industry.books(content, id),
            _ => IndustryBooks::default(),
        }
    }
    /// Profit of one industry in thousandths of the base value of its output.
    pub fn industry_margin(&self, id: &CountryId, good: Good) -> i64 {
        self.strategy.as_ref().map_or(0, |s| {
            s.industry
                .nations
                .get(id)
                .map_or(0, |n| s.industry.margin(n, good))
        })
    }
    /// The good that holds an industry back, and the percent of capacity it can run at.
    pub fn industry_bottleneck(&self, id: &CountryId, good: Good) -> Option<(Good, i32)> {
        let n = self.national_industry(id)?;
        let (limit, input) = input_limit(n, good);
        input.map(|g| (g, (limit / 10) as i32))
    }
    /// Signed parts of an industry's profit, in millions a year.
    pub fn industry_profit_lines(&self, id: &CountryId, good: Good) -> Vec<(String, i64)> {
        let (Some(s), Some(n)) = (&self.strategy, self.national_industry(id)) else {
            return vec![];
        };
        let market = &s.industry;
        let k = good.index();
        let made = n.made[k];
        let method = n.methods[k];
        let costs: Vec<(String, i64)> = recipe(good, method)
            .map(|(g, v)| {
                let price = i64::from(market.national_price(n, g));
                (g.label().to_string(), -(made * v / 1000 * price / 10_000))
            })
            .collect();
        let running = -(made * i64::from(good.info().running + method.info().running) / 1000);
        let profit = made * market.margin(n, good) / 1000;
        let inputs: i64 = costs.iter().map(|(_, v)| v).sum();
        let mut out = vec![("Sales".to_string(), profit - inputs - running)];
        out.extend(costs);
        out.push(("Wages and upkeep".into(), running));
        out
    }
    /// Why a world price stands where it does, in index points from 100.
    pub fn price_reasons(&self, content: &Content, good: Good) -> Vec<(String, i32)> {
        let Some(s) = &self.strategy else {
            return vec![];
        };
        let market = &s.industry;
        let k = good.index();
        let mut out = vec![];
        let mut left = market.prices[k] / 100 - 100;
        for e in &market.events {
            for (g, supply, share) in e.shock.touches() {
                if *g != good {
                    continue;
                }
                let mut change = i64::from(e.strength) * share * e.bite(self.day) / 1000;
                if let (true, Some(region)) = (*supply, &e.region) {
                    change = change * region_share(content, region, *g) / 1_000_000;
                }
                let sign = if *supply { -1 } else { 1 };
                let points = (sign * change * i64::from(good.info().swing) / 1000) as i32;
                // The shock cannot have moved the price further than it has gone.
                let points = if left.signum() == points.signum() {
                    points.signum() * points.abs().min(left.abs())
                } else {
                    0
                };
                if points != 0 {
                    out.push((e.shock.label().to_string(), points));
                    left -= points;
                }
            }
        }
        if left != 0 {
            out.push((
                if left > 0 {
                    "The world wants more than is made".into()
                } else {
                    "More is made than the world wants".into()
                },
                left,
            ));
        }
        out
    }
    /// Foreign sources of a good for one country, largest first.
    pub fn suppliers(&self, content: &Content, id: &CountryId, good: Good) -> Vec<Supplier> {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return vec![];
        };
        let market = &state.industry;
        let k = good.index();
        if market.nations.get(id).is_none_or(|n| n.imported[k] <= 0) {
            return vec![];
        }
        let mut rows: Vec<(i64, Origin)> = vec![];
        for (other, n) in &market.nations {
            if other == id {
                continue;
            }
            let weight = state.relation(id, other).map_or(100, |r| {
                tie_weight(r.opinion, &r.pacts, state.at_war(id, other))
            });
            let refused = n
                .embargoes
                .iter()
                .any(|e| &e.target == id && e.good == good);
            if weight > 0 && !refused && n.exported[k] > 0 {
                let open = 1000 - state.trade.denial(other, id, good);
                if open > 0 {
                    let v = n.exported[k] * weight * open / 1000;
                    rows.push((v, Origin::Power(other.clone())));
                }
            }
        }
        let rest = market.rest_base[k] * i64::from(market.rest_capacity[k]) / 1000 * 45 / 100;
        for region in rules.regions.keys() {
            let share = region_share(content, region, good);
            if share > 0 {
                rows.push((rest * share / 10_000, Origin::Region(region.clone())));
            }
        }
        let total: i64 = rows.iter().map(|r| r.0).sum::<i64>().max(1);
        rows.sort_by(|a, b| b.cmp(a));
        rows.into_iter()
            .map(|(v, origin)| Supplier {
                origin,
                share: (v * 1000 / total) as i32,
            })
            .filter(|s| s.share >= 10)
            .collect()
    }
    /// Share of a country's need, in thousandths, bought from powers it is at odds with.
    pub fn rival_dependence(
        &self,
        content: &Content,
        id: &CountryId,
        good: Good,
    ) -> (i32, Option<CountryId>) {
        let (Some(state), Some(n)) = (&self.strategy, self.national_industry(id)) else {
            return (0, None);
        };
        let k = good.index();
        // Small gaps are nobody's leverage.
        if n.imported[k] * 10 < n.need[k] {
            return (0, None);
        }
        let mut total = 0;
        let mut top = None;
        for s in self.suppliers(content, id, good) {
            if let Origin::Power(other) = s.origin
                && state.opinion(id, &other) <= -20
            {
                total += s.share;
                top.get_or_insert(other);
            }
        }
        let share = i64::from(total) * n.imported[k] / n.need[k].max(1);
        (share as i32, top)
    }
    /// Most levels an industry can have here: deposits for what is dug up.
    pub fn industry_cap(&self, id: &CountryId, good: Good) -> i32 {
        if !good.info().extracted {
            return 99;
        }
        let base = industry_profile(id).deposits[good.index()];
        let more: i32 = self.national_industry(id).map_or(0, |n| {
            n.research
                .effects()
                .map(|e| match e {
                    TechEffect::Deposits(g, v) if *g == good => *v,
                    _ => 0,
                })
                .sum()
        });
        base + (base * more + 50) / 100
    }
    pub(super) fn build_speed(&self, content: &Content, id: &CountryId) -> i32 {
        let techs: i32 = self.national_industry(id).map_or(0, |n| {
            n.research
                .effects()
                .map(|e| match e {
                    TechEffect::BuildSpeed(v) => *v,
                    _ => 0,
                })
                .sum()
        });
        techs
            + if self.overrules_objections(content, id) {
                12
            } else {
                0
            }
    }
    /// Governments without competitive elections build faster and invent less.
    pub(super) fn overrules_objections(&self, content: &Content, id: &CountryId) -> bool {
        self.governing_regime(content, id)
            .is_ok_and(|r| !r.competitive())
    }
    /// Cost, time and return of one more level, at the prices it would lead to.
    pub fn investment(&self, content: &Content, id: &CountryId, good: Good) -> Investment {
        let (Some(s), Some(n)) = (&self.strategy, self.national_industry(id)) else {
            return Investment::default();
        };
        let market = &s.industry;
        let k = good.index();
        let info = good.info();
        let gdp = gdp(content, id);
        let plant = (gdp * PLANT_BPS * i64::from(info.size) / 1_000_000).max(1);
        let percent = i64::from(n.methods[k].info().output)
            * (100
                + i64::from(
                    s.nations[id]
                        .modifier(EffectKind::Production)
                        .clamp(-50, 80),
                ))
            / 100
            + n.research
                .effects()
                .map(|e| match e {
                    TechEffect::Output(g, v) if *g == good => i64::from(*v),
                    _ => 0,
                })
                .sum::<i64>();
        let output = plant * percent / 100;
        let limit = input_limit(n, good).0;
        // Two thirds of the first price slip is undone as other producers adjust.
        let slip = output * 10_000 / market.supply[k].max(1) * i64::from(info.swing) / 30;
        let margin = if n.levels[k] > 0 && n.made[k] > 0 {
            market.margin(n, good)
        } else {
            i64::from(good.base_margin())
                + (i64::from(market.national_price(n, good)) - 10_000) / 10
                - recipe(good, n.methods[k])
                    .map(|(g, v)| (i64::from(market.national_price(n, g)) - 10_000) * v / 10_000)
                    .sum::<i64>()
        };
        let own = output * limit / 1000 * (margin - slip / 10) / 1000;
        let others = n.made[k] * slip / 10_000;
        let mut gain = (own - others) * TREASURY_SHARE / 100;
        let extra = (self.industry_books(content, id).taken - n.ordinary) / 100;
        if extra > INCOME_FULL {
            gain /= if extra > 360 { 4 } else { 2 };
        }
        let opening = industry_profile(id).levels[k];
        let added = (n.planned(good) - opening).max(0);
        // A quarter of the first year's output, more as good sites run out.
        let cost = plant * 25 / 100 * i64::from(100 + 60 * added / (opening + 6)) / 100;
        let days = info.days * 100 / (100 + self.build_speed(content, id)).max(50) as u32;
        Investment {
            cost: cost.max(1),
            days: days.max(30),
            output: output.max(1),
            gain,
            payback: (gain > 0).then(|| (cost.max(1) * 10 / gain).min(999)),
            price_change: -(slip.min(5000) as i32),
        }
    }
    /// Standing industries and openings, best return first.
    pub fn best_investments(&self, content: &Content, id: &CountryId) -> Vec<(Good, Investment)> {
        let mut rows: Vec<(Good, Investment)> = Good::ALL
            .iter()
            .filter(|g| {
                self.strategy_terms(
                    content,
                    id,
                    &StrategyAction::Industry(IndustryOrder::Expand { good: **g }),
                )
                .is_ok()
            })
            .map(|g| (*g, self.investment(content, id, *g)))
            .filter(|(_, i)| i.payback.is_some())
            .collect();
        rows.sort_by_key(|(g, i)| (i.payback, *g));
        rows
    }
}
