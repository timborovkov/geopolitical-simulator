//! How governments the player does not run look after their home markets.
use super::*;

impl World {
    /// One step a month at most, taken because something is wrong and undone when it is not.
    pub(in crate::strategy::industry) fn home_ai(&mut self, content: &Content, id: &CountryId) {
        if !self.st().industry.nations[id].home.is_open() {
            return;
        }
        let orders = self.home_ai_ideas(content, id);
        for order in orders {
            if self.industry_order(content, id, IndustryOrder::Home(order)) {
                return;
            }
        }
    }
    /// What a prudent minister would try next, most pressing first.
    fn home_ai_ideas(&self, content: &Content, id: &CountryId) -> Vec<HomeOrder> {
        let market = &self.st().industry;
        let n = &market.nations[id];
        let law = self.polity(id).law(LawCategory::Economy);
        let directs = matches!(law, Statute::GuidedMarket | Statute::CommandEconomy);
        let rich = self.cash_reserve(content, id, 700) > 0;
        let poor = self.cash_reserve(content, id, 350) < 0;
        let mut out = vec![];
        if n.home.strike.is_some() && !poor && self.ai_chance(id, "home:strike", 45) {
            out.push(HomeOrder::SettleStrike);
        }
        // Tools that have done their work go back in the drawer.
        for g in Good::ALL {
            let k = g.index();
            let p = n.home.policy(*g);
            let free = market.home_parts(n, *g).free();
            if p.ration && n.supply[k] >= 880 {
                out.push(HomeOrder::Ration {
                    good: *g,
                    on: false,
                });
            }
            if p.cap > 0 && (free < i64::from(p.cap) * 100 || n.home.fresh[k] < 800) {
                out.push(HomeOrder::CapPrice {
                    good: *g,
                    percent: 0,
                });
            }
            if p.subsidy > 0 && (poor || market.margin(n, *g) > 160) {
                out.push(HomeOrder::Subsidise {
                    good: *g,
                    percent: 0,
                });
            }
            if p.tax > 0 && self.cash_reserve(content, id, 1300) > 0 {
                out.push(HomeOrder::TaxSales {
                    good: *g,
                    percent: 0,
                });
            }
        }
        for g in [
            Good::Grain,
            Good::Pharma,
            Good::Oil,
            Good::Gas,
            Good::Consumer,
        ] {
            let k = g.index();
            let p = n.home.policy(g);
            let dear = n.home.prices[k];
            if n.supply[k] < 780 && rich && n.stock[k] * 20 < n.need[k] {
                out.push(HomeOrder::EmergencyContract { good: g });
            }
            if n.supply[k] < 600 && !p.ration {
                out.push(HomeOrder::Ration { good: g, on: true });
            }
            if directs && dear > 14_000 && p.cap == 0 && n.supply[k] > 900 {
                out.push(HomeOrder::CapPrice {
                    good: g,
                    percent: 120,
                });
            }
        }
        // A large employer in trouble finds a friend while there is money.
        if rich && self.ai_chance(id, "home:rescue", 25) {
            let weak = Good::ALL.iter().find(|g| {
                let k = g.index();
                n.levels[k] * g.info().jobs >= 12
                    && n.home.policy(**g).subsidy == 0
                    && market.margin(n, **g) < -30
            });
            if let Some(g) = weak {
                out.push(HomeOrder::Subsidise {
                    good: *g,
                    percent: 5,
                });
            }
        }
        if poor && n.home.policy(Good::Consumer).tax == 0 && self.ai_chance(id, "home:tax", 20) {
            out.push(HomeOrder::TaxSales {
                good: Good::Consumer,
                percent: 5,
            });
        }
        if directs && rich && self.ai_chance(id, "home:champion", 6) {
            let pick = industry_profile(id)
                .taste
                .iter()
                .find(|g| n.levels[g.index()] >= 3 && !n.home.policy(**g).champion);
            if let Some(g) = pick
                && !n.home.policy.iter().any(|p| p.champion)
            {
                out.push(HomeOrder::Champion { good: *g, on: true });
            }
        }
        if law == Statute::FreeMarket && poor && self.ai_chance(id, "home:sale", 10) {
            let pick = Good::ALL
                .iter()
                .filter(|g| n.home.owned[g.index()] > 10 && n.levels[g.index()] > 0)
                .max_by_key(|g| (n.levels[g.index()], **g));
            if let Some(g) = pick {
                out.push(HomeOrder::Privatise { good: *g });
            }
        }
        out
    }
}
