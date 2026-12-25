//! How governments the player does not run handle industry, trade and research.
use super::*;

impl World {
    /// Once a month for each government the player does not control.
    pub(in crate::strategy) fn industry_ai(&mut self, content: &Content, id: &CountryId) {
        self.ai_laboratories(content, id);
        self.ai_trade(content, id);
    }
    pub(super) fn industry_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: IndustryOrder,
    ) -> bool {
        self.ai_order(content, id, StrategyAction::Industry(order))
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
                    && n.margins[k] < 0
            });
            if let Some(good) = weak {
                self.industry_order(content, id, IndustryOrder::SetTariff { good, percent: 10 });
            } else if let Some(k) = (0..GOODS).find(|k| n.tariffs[*k] > 0 && n.margins[*k] > 120) {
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
