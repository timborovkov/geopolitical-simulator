//! What two economies are worth to each other, and what cutting them apart costs.
//!
//! The world market pools all sellers, so trade between two powers is estimated the
//! way suppliers are listed elsewhere: a seller's share of everything on offer, times
//! what the buyer imports. The estimate ignores any quarrel between the pair, so a
//! package keeps a stable price after the trade itself has stopped.
use super::super::industry::tie_weight;
use super::super::views::name;
use super::sanctions::closes;
use super::*;

/// Share of blocked trade that is truly lost, in percent, for each side.
const TARGET_LOSS: i64 = 15;
const OWN_LOSS: i64 = 10;
/// Most one package, and all of them together, can take from a budget in a year, in
/// hundredths of a percent of GDP.
const CASE_CAP: i64 = 60;
const TOTAL_CAP: i32 = 90;
const OWN_CAP: i64 = 30;

/// The yearly price of a package at full strength, before leaks and adaptation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SanctionsPrice {
    /// Hundredths of a percent of GDP a year.
    pub target_bps: i32,
    pub own_bps: i32,
    /// Millions a year.
    pub target: i64,
    pub own: i64,
    /// Trade that stops, in millions a year, largest first.
    pub goods: Vec<(Good, i64)>,
}
/// One buyer's reliance on one seller for one good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependence {
    pub buyer: CountryId,
    pub seller: CountryId,
    pub good: Good,
    /// Thousandths of the buyer's imports, and of everything it uses.
    pub of_imports: i32,
    pub of_need: i32,
    /// Months before other sellers would fill the gap.
    pub months: u32,
}

impl World {
    /// Yearly value in millions of what `seller` would sell `buyer` if nothing stood
    /// between the two.
    pub fn trade_flow(&self, seller: &CountryId, buyer: &CountryId, good: Good) -> i64 {
        let Some(state) = &self.strategy else {
            return 0;
        };
        let market = &state.industry;
        let k = good.index();
        let (Some(s), Some(b)) = (market.nations.get(seller), market.nations.get(buyer)) else {
            return 0;
        };
        if seller == buyer {
            return 0;
        }
        // What sanctions already hold back is still part of the potential.
        let gap = (b.need[k] - b.made[k]).max(0);
        let spare = (s.made[k] - s.need[k]).max(0);
        let imports = b.imported[k].max(gap / 2);
        let exports = s.exported[k].max(spare / 2);
        if imports == 0 || exports == 0 {
            return 0;
        }
        let weigh = |other: &CountryId| {
            state.relation(buyer, other).map_or(100, |r| {
                tie_weight(r.opinion, &r.pacts, state.at_war(buyer, other))
                    .max(if other == seller { 60 } else { 0 })
            })
        };
        let own = exports * weigh(seller);
        let others: i64 = market
            .nations
            .iter()
            .filter(|(c, _)| *c != buyer && *c != seller)
            .map(|(c, n)| n.exported[k] * weigh(c))
            .sum();
        // The smaller states together sell at an ordinary weight.
        let rest = market.rest_exports[k] * 100;
        let flow = i128::from(imports) * i128::from(own) / i128::from((own + others + rest).max(1));
        flow as i64 * i64::from(market.prices[k]) / 10_000
    }
    /// Price of a package to both sides, from what they trade.
    pub fn sanctions_price(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        measures: &[SanctionMeasure],
        exempt: bool,
    ) -> SanctionsPrice {
        let mut goods: Vec<(Good, i64)> = Good::ALL
            .iter()
            .filter(|g| closes(measures, exempt, **g))
            .map(|g| {
                (
                    *g,
                    self.trade_flow(by, target, *g) + self.trade_flow(target, by, *g),
                )
            })
            .filter(|(_, v)| *v > 0)
            .collect();
        goods.sort_by_key(|(g, v)| (std::cmp::Reverse(*v), *g));
        let total: i64 = goods.iter().map(|g| g.1).sum();
        let (mine, theirs) = (self.gdp(content, by), self.gdp(content, target));
        let mut hurt = total * TARGET_LOSS / 100;
        let mut cost = total * OWN_LOSS / 100;
        if measures.contains(&SanctionMeasure::Finance) {
            // The larger the lender, the harder it is to borrow elsewhere.
            let weight = 20 * mine / (mine + 4 * theirs).max(1);
            hurt += theirs * weight / 10_000;
            cost += (theirs * 3 / 10_000).min(mine / 10_000);
        }
        let share = |v: i64, whole: i64, cap: i64| (v * 10_000 / whole).clamp(0, cap) as i32;
        SanctionsPrice {
            target_bps: share(hurt, theirs, CASE_CAP),
            own_bps: share(cost, mine, OWN_CAP),
            target: hurt.min(theirs * CASE_CAP / 10_000),
            own: cost.min(mine * OWN_CAP / 10_000),
            goods,
        }
    }
    /// Yearly loss in millions one package causes its target today, and its own side.
    pub fn sanctions_cost_now(&self, content: &Content, case: &SanctionsCase) -> (i64, i64) {
        let p = self.sanctions_price(content, &case.by, &case.target, &case.measures, case.exempt);
        let felt = i64::from(self.sanction_strength(content, case));
        // Those who enforce it also find other customers in time.
        let own = i64::from(case.bite) * (1000 - i64::from(case.adapted) / 2) / 1000;
        (p.target * felt / 1000, p.own * own / 1000)
    }
    /// What all packages against a government take from it today, in hundredths of a
    /// percent of GDP a year.
    pub fn sanction_pain(&self, content: &Content, id: &CountryId) -> i32 {
        let Some(state) = &self.strategy else {
            return 0;
        };
        let whole = self.gdp(content, id);
        let lost: i64 = state
            .trade
            .against(id)
            .map(|c| self.sanctions_cost_now(content, c).0)
            .sum();
        ((lost * 10_000 / whole) as i32).min(TOTAL_CAP)
    }
    /// Budget lines in millions a year: what is lost to foreign sanctions, and what the
    /// government's own sanctions cost it.
    pub(in crate::strategy) fn sanction_bills(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> (i64, i64) {
        let whole = self.gdp(content, id);
        let lost: i64 = self
            .tr()
            .against(id)
            .map(|c| self.sanctions_cost_now(content, c).0)
            .sum();
        let paid: i64 = self
            .tr()
            .imposed_by(id)
            .map(|c| self.sanctions_cost_now(content, c).1)
            .sum();
        (
            lost.min(whole * i64::from(TOTAL_CAP) / 10_000),
            paid.min(whole * OWN_CAP * 2 / 10_000),
        )
    }
    /// Thousandths of everything a country uses of a good that one seller provides.
    pub(super) fn import_dependence(
        &self,
        content: &Content,
        buyer: &CountryId,
        seller: &CountryId,
        good: Good,
    ) -> i32 {
        let Some(n) = self.national_industry(buyer) else {
            return 0;
        };
        let k = good.index();
        let share = i64::from(self.supplier_share(content, buyer, seller, good));
        (share * n.imported[k] / n.need[k].max(1)) as i32
    }
    /// Days other sellers need to replace one: longer for a dominant seller and for gas,
    /// which moves through pipes.
    pub(in crate::strategy) fn replacement_days(&self, seller: &CountryId, good: Good) -> u32 {
        let Some(state) = &self.strategy else {
            return 400;
        };
        let market = &state.industry;
        let k = good.index();
        let sold = market.nations.get(seller).map_or(0, |n| n.exported[k]);
        let share = sold * 1000 / market.supply[k].max(1);
        let pipes = if good == Good::Gas { 120 } else { 0 };
        (240 + share * 3 + pipes).clamp(240, 720) as u32
    }
    /// Goods for which one side relies on the other, heaviest first.
    pub fn dependencies(&self, content: &Content, a: &CountryId, b: &CountryId) -> Vec<Dependence> {
        let mut out = vec![];
        for (buyer, seller) in [(a, b), (b, a)] {
            let Some(n) = self.national_industry(buyer) else {
                continue;
            };
            for g in Good::ALL {
                let k = g.index();
                let of_imports = self.supplier_share(content, buyer, seller, *g);
                // Part of the imports may leave again.
                let need = n.need[k].max(1);
                let of_need = (i64::from(of_imports) * n.imported[k].min(need) / need) as i32;
                if of_need >= 15 {
                    out.push(Dependence {
                        buyer: buyer.clone(),
                        seller: seller.clone(),
                        good: *g,
                        of_imports,
                        of_need,
                        months: self.replacement_days(seller, *g).div_ceil(30),
                    });
                }
            }
        }
        out.sort_by_key(|d| (std::cmp::Reverse(d.of_need), d.good, d.buyer.clone()));
        out
    }
    /// The heaviest reliance of one government on any other, one row per seller and good.
    pub fn reliance(&self, content: &Content, id: &CountryId) -> Vec<Dependence> {
        let Some(n) = self.national_industry(id) else {
            return vec![];
        };
        let mut out = vec![];
        for g in Good::ALL {
            let k = g.index();
            for s in self.suppliers(content, id, *g) {
                let Origin::Power(seller) = s.origin else {
                    continue;
                };
                let need = n.need[k].max(1);
                let of_need = (i64::from(s.share) * n.imported[k].min(need) / need) as i32;
                if of_need >= 15 {
                    out.push(Dependence {
                        buyer: id.clone(),
                        months: self.replacement_days(&seller, *g).div_ceil(30),
                        seller,
                        good: *g,
                        of_imports: s.share,
                        of_need,
                    });
                }
            }
        }
        out.sort_by_key(|d| (std::cmp::Reverse(d.of_need), d.good, d.seller.clone()));
        out
    }
    /// Producers who could close a fuel tap together, and how each would answer.
    pub fn coalition_partners(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        good: Good,
    ) -> Vec<(CountryId, Acceptance)> {
        let state = self.st();
        let mut list: Vec<(CountryId, Acceptance)> = state
            .nations
            .keys()
            .filter(|c| *c != by && *c != target)
            .filter(|c| {
                self.industry_terms(
                    content,
                    c,
                    &IndustryOrder::Embargo {
                        target: target.clone(),
                        good,
                    },
                )
                .is_ok()
            })
            .map(|c| {
                (
                    c.clone(),
                    self.coalition_answer(content, by, c, target, good),
                )
            })
            .collect();
        list.sort_by(|a, b| b.1.score().cmp(&a.1.score()).then_with(|| a.0.cmp(&b.0)));
        list
    }
    pub(super) fn coalition_answer(
        &self,
        content: &Content,
        by: &CountryId,
        partner: &CountryId,
        target: &CountryId,
        good: Good,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        a.add("Customers are hard to win back", -14);
        let sales = self.trade_flow(partner, target, good) * 10_000 / self.gdp(content, partner);
        a.add("Sales they would lose", -(sales / 8).min(18) as i32);
        let them = name(content, target);
        a.add(
            format!("Their opinion of {them}"),
            -state.opinion(partner, target) / 3,
        );
        a.add("Opinion of you", state.opinion(by, partner) / 5);
        a.add("Trust in your word", self.trust(partner, by) / 8);
        if state.has_pact(by, partner, Pact::Alliance) {
            a.add("Your alliance", 8);
        }
        if state.wars.iter().any(|w| &w.attacker == target) {
            a.add(format!("{them} started a war"), 12);
        }
        let price = state.industry.prices[good.index()];
        a.add("Fuel is dear, and scarcity pays", (price - 10_000) / 600);
        a
    }
}
