//! How governments the player does not run handle industry, trade and research.
use super::*;

impl World {
    /// Once a month for each government the player does not control.
    pub(in crate::strategy) fn industry_ai(&mut self, content: &Content, id: &CountryId) {
        self.ai_laboratories(content, id);
        self.ai_construction(content, id);
        self.ai_trade(content, id);
        self.home_ai(content, id);
    }
    pub(super) fn industry_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: IndustryOrder,
    ) -> bool {
        self.ai_order(content, id, StrategyAction::Industry(order))
    }
    fn ai_construction(&mut self, content: &Content, id: &CountryId) {
        let fighting = self.st().wars_of(id).next().is_some();
        let profile = industry_profile(id);
        for _ in 0..2 {
            let n = &self.st().industry.nations[id];
            if n.works.len() > n.crews as usize || self.cash_reserve(content, id, 200) <= 0 {
                return;
            }
            // Spare cash trains crews before it buys marginal plants.
            if n.crews < profile.crews + 2
                && self.cash_reserve(content, id, 420) > 0
                && !n.works.iter().any(|w| w.kind == WorksKind::Crew)
                && self.ai_chance(id, "crew", 12)
                && self.industry_order(content, id, IndustryOrder::TrainCrew)
            {
                continue;
            }
            if self.ai_chance(id, "convert", 14)
                && let Some(order) = self.ai_conversion(content, id)
                && self.industry_order(content, id, order)
            {
                continue;
            }
            let n = &self.st().industry.nations[id];
            let choice = Good::ALL
                .iter()
                .filter_map(|g| {
                    let i = self.investment(content, id, *g);
                    let k = g.index();
                    let short = 1000 - n.supply[k];
                    let mut wait = i.payback.unwrap_or(400);
                    // Planners forgive a slow return on what they value or lack.
                    if profile.taste.contains(g) {
                        wait = wait * 3 / 4;
                    }
                    if short > 30 {
                        wait = wait * 100 / i64::from(100 + short / 2);
                    }
                    if *g == Good::Arms && fighting {
                        wait /= 2;
                    }
                    // A spike rarely outlasts the building site.
                    let price = i64::from(self.st().industry.price(*g));
                    wait += (price - 11_000).max(0) / 60;
                    let building = n.planned(*g) - n.levels[k];
                    wait += i64::from(building) * 15;
                    let whim = self.roll(&format!("plant:{}:{}", id.0, g.index()), 12);
                    (wait <= 110).then_some((wait + i64::from(whim), *g))
                })
                .min();
            let Some((_, good)) = choice else {
                return;
            };
            if !self.industry_order(content, id, IndustryOrder::Expand { good }) {
                // Closed to them: try the next idea next month.
                return;
            }
        }
    }
    fn ai_conversion(&self, content: &Content, id: &CountryId) -> Option<IndustryOrder> {
        let n = &self.st().industry.nations[id];
        let smoky = self
            .industry_books(content, id)
            .mood
            .iter()
            .any(|(label, v)| label.starts_with("Smoke") && *v <= -2);
        let method = if n.research.known.contains("autonomous_factories") {
            PlantMethod::Smart
        } else if smoky && n.research.known.contains("clean_production") {
            PlantMethod::Clean
        } else if n.research.known.contains("industrial_robotics") {
            PlantMethod::Automated
        } else {
            return None;
        };
        let good = Good::ALL
            .iter()
            .filter(|g| {
                n.levels[g.index()] >= 3
                    && n.methods[g.index()] < method
                    && (method != PlantMethod::Clean || g.info().pollution >= 6)
            })
            .max_by_key(|g| {
                let i = g.index();
                n.levels[i]
                    * if method == PlantMethod::Clean {
                        g.info().pollution
                    } else {
                        10 - g.info().jobs
                    }
            })?;
        Some(IndustryOrder::Modernise {
            good: *good,
            method,
        })
    }
    fn ai_trade(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        // Fill reserves when a squeeze is announced, and sell when it has done its work.
        let events = self.st().industry.events.clone();
        for g in Good::ALL.iter().filter(|g| g.storable()) {
            let k = g.index();
            let market = &self.st().industry;
            let n = &market.nations[id];
            let coming = events.iter().any(|e| {
                e.starts > day
                    && e.shock
                        .touches()
                        .iter()
                        .any(|(x, supply, share)| x == g && *supply && *share < 0)
            });
            let importer = n.imported[k] * 5 > n.need[k];
            let idle = events.is_empty() && market.prices[k] > 12_500 && n.supply[k] >= 990;
            if coming && importer && n.reserve_days[k] == 0 {
                if self.cash_reserve(content, id, 200) > 0 {
                    self.industry_order(
                        content,
                        id,
                        IndustryOrder::SetReserve { good: *g, days: 30 },
                    );
                }
            } else if idle && n.stock[k] > 0 {
                self.industry_order(content, id, IndustryOrder::SellReserve { good: *g });
            }
        }
        // Reconciled governments drop old refusals.
        let old: Vec<Embargo> = self.st().industry.nations[id]
            .embargoes
            .iter()
            .filter(|e| self.st().opinion(id, &e.target) > -25)
            .cloned()
            .collect();
        for e in old {
            self.industry_order(
                content,
                id,
                IndustryOrder::LiftEmbargo {
                    target: e.target,
                    good: e.good,
                },
            );
        }
        let hawk = self.assertiveness(content, id);
        // Energy and arms are the usual weapons.
        if hawk >= 25
            && self.st().industry.nations[id].embargoes.len() < 2
            && self.ai_chance(id, "embargo", hawk / 6)
        {
            let foes: Vec<CountryId> = self
                .st()
                .nations
                .keys()
                .filter(|c| *c != id && self.st().opinion(id, c) <= -50)
                .cloned()
                .collect();
            let mut best: Option<(i32, CountryId, Good)> = None;
            for foe in foes {
                for good in [
                    Good::Oil,
                    Good::Gas,
                    Good::Grain,
                    Good::Electronics,
                    Good::Metals,
                ] {
                    if self.st().industry.nations[id].exported[good.index()] == 0 {
                        continue;
                    }
                    let share = self.supplier_share(content, &foe, id, good);
                    if share >= 60 && best.as_ref().is_none_or(|b| share > b.0) {
                        best = Some((share, foe.clone(), good));
                    }
                }
            }
            if let Some((_, target, good)) = best {
                self.industry_order(content, id, IndustryOrder::Embargo { target, good });
            }
        }
        // Loss-making home industries ask for shelter, and get it now and then.
        if self.ai_chance(id, "tariff", 4) {
            let n = &self.st().industry.nations[id];
            let weak = Good::ALL.iter().copied().find(|g| {
                let k = g.index();
                n.levels[k] >= 3
                    && n.tariffs[k] == 0
                    && n.imported[k] * 8 > n.need[k]
                    && self.st().industry.margin(n, *g) < 60
            });
            if let Some(good) = weak {
                self.industry_order(content, id, IndustryOrder::SetTariff { good, percent: 10 });
            } else if let Some(k) = (0..GOODS)
                .find(|k| n.tariffs[*k] > 0 && self.st().industry.margin(n, Good::ALL[*k]) > 180)
            {
                self.industry_order(
                    content,
                    id,
                    IndustryOrder::SetTariff {
                        good: Good::ALL[k],
                        percent: 0,
                    },
                );
            }
        }
    }
}
