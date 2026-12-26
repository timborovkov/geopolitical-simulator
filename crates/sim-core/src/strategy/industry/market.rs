//! What a country buys from whom, what the public notices of its industry, and what the forces
//! can count on. The figures come from the economy of buildings and markets.
use super::*;

/// Weight of one power in the trade of another, in percent, by how they stand to each other.
/// Sanctions are counted apart, good by good.
pub(in crate::strategy) fn tie_weight(opinion: i32, pacts: &[Pact], war: bool) -> i64 {
    if war {
        return 0;
    }
    let mut weight = 100;
    if pacts.contains(&Pact::Trade) {
        weight += 60;
    }
    if pacts.contains(&Pact::Alliance) {
        weight += 20;
    }
    if opinion <= -30 {
        weight -= 40;
    }
    weight
}
/// Share of all smaller states' output of a good made in one region, in millionths.
pub fn region_share(content: &Content, region: &str, good: Good) -> i64 {
    content.strategy.as_ref().map_or(0, |rules| {
        rules
            .minors
            .iter()
            .filter(|m| m.region == region)
            .map(|m| minor_supply_share(content, &m.code, good))
            .sum()
    })
}
impl IndustryState {
    /// Dirt of the plants standing now, less what technology keeps out of the air.
    fn smoke(n: &NationIndustry) -> i64 {
        let all: i64 = Good::ALL
            .iter()
            .map(|g| i64::from(n.levels[g.index()] * g.info().pollution) * 100)
            .sum();
        let clean: i64 = n
            .research
            .effects()
            .map(|e| match e {
                TechEffect::CleanAir(v) => i64::from(*v),
                _ => 0,
            })
            .sum();
        all * (100 - clean).max(20) / 100
    }
    /// What the public is used to on the first day.
    pub(in crate::strategy) fn accept(&mut self) {
        self.history = vec![self.prices];
        for n in self.nations.values_mut() {
            n.usual_smoke = Self::smoke(n);
            n.home.history = vec![n.home.prices];
            n.home.pay_history = vec![n.home.pay];
        }
    }
    /// Points of public mood that the smoke of industry costs or a cleaner air brings.
    pub fn smoke_mood(&self, id: &CountryId) -> i32 {
        let Some(n) = self.nations.get(id) else {
            return 0;
        };
        let change = (Self::smoke(n) - n.usual_smoke) * 100 / n.usual_smoke.max(1);
        let points = if change > 15 {
            (15 - change) / 15
        } else {
            -change.min(0) / 20
        };
        points.clamp(-4, 2) as i32
    }
}
impl World {
    pub fn national_industry(&self, id: &CountryId) -> Option<&NationIndustry> {
        self.strategy.as_ref()?.industry.nations.get(id)
    }
    /// Profit in thousandths of the sales of those who make a group of goods.
    pub fn industry_margin(&self, id: &CountryId, good: Good) -> i64 {
        self.national_industry(id)
            .map_or(0, |n| n.margins[good.index()].into())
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
        for region in rules.regions.keys() {
            let share = region_share(content, region, good);
            if share > 0 {
                let sold = market.rest_exports[k] * share / 10_000;
                rows.push((sold, Origin::Region(region.clone())));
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
    /// Percent by which technology and strong governments speed up public works.
    pub(in crate::strategy) fn build_speed(&self, content: &Content, id: &CountryId) -> i32 {
        let techs: i32 = self.national_industry(id).map_or(0, |n| {
            n.research
                .effects()
                .map(|e| match e {
                    TechEffect::BuildSpeed(v) => *v,
                    _ => 0,
                })
                .sum()
        });
        let strong = if self.overrules_objections(content, id) {
            12
        } else {
            0
        };
        techs + strong
    }
    /// Governments without competitive elections build faster and invent less.
    pub(super) fn overrules_objections(&self, content: &Content, id: &CountryId) -> bool {
        self.governing_regime(content, id)
            .is_ok_and(|r| !r.competitive())
    }
    /// Standing barriers wear on the governments they hurt.
    pub(super) fn trade_friction(&mut self, content: &Content, ids: &[CountryId]) {
        let mut sore = std::collections::BTreeSet::new();
        for id in ids {
            let n = &self.st().industry.nations[id];
            for g in Good::ALL {
                let k = g.index();
                if n.tariffs[k] >= 20
                    && let Some(s) = self.suppliers(content, id, *g).first()
                    && let Origin::Power(other) = &s.origin
                    && s.share >= 150
                {
                    sore.insert((id.clone(), other.clone()));
                }
            }
            for e in &n.embargoes {
                sore.insert((id.clone(), e.target.clone()));
            }
        }
        for (a, b) in sore {
            self.st_mut().shift_opinion(&a, &b, -1);
        }
    }
    /// Turn the year's work into the few modifiers other systems see.
    pub(super) fn settle_industry_modifiers(&mut self, ids: &[CountryId]) {
        for id in ids {
            let state = self.st_mut();
            let smoke = state.industry.smoke_mood(id);
            let funding = state.industry.nations[id].research.budget;
            let nation = state.nations.get_mut(id).expect("nation");
            nation.set_modifier("Research budget", EffectKind::Income, -funding.cost());
            nation.set_modifier(SMOKE, EffectKind::PublicMood, smoke);
        }
    }

    // ---- Links for the war system ----------------------------------------------

    fn military_supply(&self, id: &CountryId, good: Good, extra: i64) -> i32 {
        let Some(n) = self.national_industry(id) else {
            return 100;
        };
        let k = good.index();
        // Everything at hand, against what a peacetime year would need.
        let at_hand = n.made[k] - n.exported[k] + n.imported[k] + n.stock[k];
        let peace = (n.need[k] - extra).max(1);
        ((at_hand.max(0) * 100 / peace) as i32).clamp(0, 200)
    }
    /// Percent of the peacetime need for arms this country can meet; 100 is normal.
    pub fn arms_supply(&self, id: &CountryId) -> i32 {
        self.military_supply(id, Good::Arms, self.war_need(id, Good::Arms))
    }
    /// Percent of the peacetime need for fuel this country can meet; 100 is normal.
    pub fn fuel_supply(&self, id: &CountryId) -> i32 {
        self.military_supply(id, Good::Oil, self.war_need(id, Good::Oil))
    }
    /// The part of today's need that mobilisation and war have added.
    fn war_need(&self, id: &CountryId, good: Good) -> i64 {
        let Some(state) = &self.strategy else {
            return 0;
        };
        let (Some(nation), Some(n)) = (state.nations.get(id), state.industry.nations.get(id))
        else {
            return 0;
        };
        let alert = match nation.mobilisation {
            Mobilisation::Peacetime => 0,
            Mobilisation::Heightened => 20,
            Mobilisation::Mobilised => 60,
        } + if state.wars_of(id).next().is_some() {
            80
        } else {
            0
        };
        let need = n.need[good.index()];
        match good {
            Good::Arms => need * alert / (100 + alert),
            _ => need * alert / (1000 + alert),
        }
    }
    pub(in crate::strategy) fn money_of(
        &self,
        content: &Content,
        id: &CountryId,
        tenths: i64,
    ) -> i64 {
        (self.bps(content, id, 1) * tenths / 10)
            .max(self.gdp(content, id) * tenths / 100_000)
            .max(1)
    }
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
/// The mood that smoke brings, by name.
pub const SMOKE: &str = "Smoke and dirty water";
