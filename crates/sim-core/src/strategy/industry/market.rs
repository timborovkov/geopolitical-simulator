//! The daily market: output, needs, trade access, prices, shocks and the budget.
use super::home::{Wants, equilibrium_shelf};
use super::*;
use crate::strategy::views::{gdp, name};

/// How two powers trade: a weight in percent, zero when trade is cut.
struct Ties {
    ids: Vec<CountryId>,
    weight: Vec<Vec<i64>>,
    /// Thousandths by which sanctions close the road from seller to buyer.
    shut: BTreeMap<(usize, usize), [i64; GOODS]>,
    /// Deliveries promised to a buyer by contract, a year.
    promised: BTreeMap<usize, [i64; GOODS]>,
    /// Thousandths of the smaller states' output that cannot reach the market.
    stranded: [i64; GOODS],
}
impl Ties {
    /// Ordinary trade between all, changed where two governments have a history.
    fn usual<'a>(
        ids: Vec<CountryId>,
        relations: impl Iterator<Item = (&'a CountryId, &'a CountryId, i32, &'a [Pact])>,
    ) -> Self {
        let mut weight = vec![vec![100; ids.len()]; ids.len()];
        for (i, row) in weight.iter_mut().enumerate() {
            row[i] = 0;
        }
        // The nations come from an ordered map.
        for (a, b, opinion, pacts) in relations {
            if let (Ok(i), Ok(j)) = (ids.binary_search(a), ids.binary_search(b)) {
                let w = tie_weight(opinion, pacts, false);
                weight[i][j] = w;
                weight[j][i] = w;
            }
        }
        Self {
            ids,
            weight,
            shut: BTreeMap::new(),
            promised: BTreeMap::new(),
            stranded: [0; GOODS],
        }
    }
    fn places(&self, wanted: impl Fn(&CountryId) -> bool) -> Vec<usize> {
        (0..self.ids.len())
            .filter(|i| wanted(&self.ids[*i]))
            .collect()
    }
    fn each_pair(&mut self, from: &[usize], to: &[usize], change: impl Fn(&mut i64)) {
        for i in from {
            for j in to.iter().filter(|j| *j != i) {
                change(&mut self.weight[*i][*j]);
            }
        }
    }
    fn sanctioned(mut self, trade: &TradeState) -> Self {
        for c in &trade.sanctions {
            let at = |id: &CountryId| self.ids.iter().position(|x| x == id);
            let (Some(i), Some(j)) = (at(&c.by), at(&c.target)) else {
                continue;
            };
            let row = std::array::from_fn(|k| trade.denial(&c.by, &c.target, Good::ALL[k]));
            self.shut.insert((i, j), row);
            self.shut.insert((j, i), row);
        }
        self
    }
    fn closed(&self, from: usize, to: usize, good: usize) -> i64 {
        if self.weight[from][to] == 0 {
            return 1000;
        }
        self.shut.get(&(from, to)).map_or(0, |row| row[good])
    }
}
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
/// One nation's inputs to the market, gathered from the rest of the world state.
#[derive(Clone, Default)]
struct Conditions {
    gdp: i64,
    /// Percent of output from techs and modifiers, all industries.
    output: i64,
    per_good: [i64; GOODS],
    saves: [i64; GOODS],
    /// Percent of the peacetime needs of the forces.
    arms: i64,
    fuel: i64,
    /// Thousandths of normal output while the grid holds.
    power: i64,
    /// Industries under conversion.
    refit: [bool; GOODS],
    growth: i64,
    /// Percent off freight and paperwork.
    freight: i32,
    /// Thousandths of ordinary building work and public purchases.
    builders: i64,
    state: i64,
    /// Thousandths of sea trade a blockade lets through, inward and outward.
    port: (i64, i64),
    /// Percent of ordinary food needs when the household economy runs short.
    hunger: i64,
    /// Thousandths of deliveries and sales that get past straits and through pipelines.
    lanes: ([i64; GOODS], [i64; GOODS]),
    /// Fuel for power stations above or below the ordinary, in millions a year.
    thirst: [i64; GOODS],
}
impl Conditions {
    fn opening(content: &Content, id: &CountryId, n: &NationIndustry) -> Self {
        let mut c = Self {
            gdp: gdp(content, id),
            arms: 100,
            fuel: 100,
            power: 1000,
            growth: 1000,
            builders: 1000,
            state: 1000,
            port: (1000, 1000),
            hunger: 100,
            lanes: ([1000; GOODS], [1000; GOODS]),
            ..Self::default()
        };
        c.technology(&n.research);
        c
    }
    fn technology(&mut self, research: &ResearchState) {
        for e in research.effects() {
            match e {
                TechEffect::Output(g, v) => self.per_good[g.index()] += i64::from(*v),
                TechEffect::Saves(g, v) => self.saves[g.index()] += i64::from(*v),
                TechEffect::Freight(v) => self.freight += v,
                _ => {}
            }
        }
    }
}
/// Input of `input` per thousand of output of `good` under a method.
pub(super) fn recipe(good: Good, method: PlantMethod) -> impl Iterator<Item = (Good, i64)> {
    let extra = i64::from(method.info().electronics);
    let inputs = good.info().inputs;
    let listed = inputs.iter().any(|(g, _)| *g == Good::Electronics);
    inputs
        .iter()
        .map(move |(g, v)| {
            let more = if *g == Good::Electronics { extra } else { 0 };
            (*g, i64::from(*v) + more)
        })
        .chain((extra > 0 && !listed).then_some((Good::Electronics, extra)))
}
/// Thousandths of capacity left when the scarcest input is short.
pub(super) fn input_limit(n: &NationIndustry, good: Good) -> (i64, Option<Good>) {
    let worst = recipe(good, n.methods[good.index()])
        .map(|(g, _)| (n.supply[g.index()], g))
        .min_by_key(|(s, g)| (*s, *g));
    match worst {
        Some((s, g)) if s < 995 => (1000 - i64::from(1000 - s) * 7 / 10, Some(g)),
        _ => (1000, None),
    }
}
/// Yearly output in millions at base prices.
fn output(n: &NationIndustry, c: &Conditions, good: Good, crew: i32) -> i64 {
    let i = good.index();
    if n.levels[i] == 0 {
        return 0;
    }
    let plant = c.gdp * PLANT_BPS * i64::from(good.info().size) / 100;
    let gross = plant * i64::from(n.levels[i]) / 10_000;
    let percent =
        i64::from(n.methods[i].info().output) * (100 + c.output + c.per_good[i]).max(30) / 100;
    // Strikes, poor harvests and tired deposits come on top of the shifts worked.
    let idle = i64::from(crew) * n.home.yield_of(good) / 1000;
    let limit = input_limit(n, good).0;
    let refit = if c.refit[i] { 850 } else { 1000 };
    let share = limit * c.power / 1000 * idle / 1000 * refit / 1000;
    // Goods that find no buyer stay unmade.
    (gross * percent / 100 * share / 1000).max(1)
}
/// Rest-of-world response to a price, in thousandths.
fn answer(price: i32, per_point: i64) -> i64 {
    (1000 + i64::from(price - 10_000) * per_point / 100).clamp(500, 1600)
}
/// Extra yearly growth in what the world wants of a good, in thousandths so far.
fn taste(good: Good, day: Option<CampaignDay>) -> i64 {
    let yearly = match good {
        Good::Services | Good::Arms => 36,
        Good::Pharma => 32,
        Good::Electronics => 28,
        Good::Chemicals => 12,
        Good::Metals => 0,
        Good::Grain => 4,
        _ => 10,
    };
    day.map_or(0, |d| i64::from(d.units()) * yearly / 365)
}
struct Shocks {
    supply: [i64; GOODS],
    demand: [i64; GOODS],
}
impl IndustryState {
    fn shocks(&self, content: &Content, day: Option<CampaignDay>) -> Shocks {
        let mut out = Shocks {
            supply: [1000; GOODS],
            demand: [1000; GOODS],
        };
        let Some(day) = day else {
            return out;
        };
        out.supply[Good::Oil.index()] -= i64::from(self.oil_cut);
        for e in &self.events {
            let bite = e.bite(day);
            if bite == 0 {
                continue;
            }
            for (g, supply, share) in e.shock.touches() {
                let mut change = i64::from(e.strength) * share * bite / 10_000;
                if *supply {
                    if let Some(region) = &e.region {
                        change = change * region_share(content, region, *g) / 1_000_000;
                    }
                    out.supply[g.index()] += change;
                } else {
                    out.demand[g.index()] += change;
                }
            }
        }
        out
    }
    pub(super) fn price(&self, good: Good) -> i32 {
        self.prices[good.index()]
    }
    /// One trading day: output, needs, deliveries and price targets.
    /// For each nation the others with whom trade is closed, sanctioned or refused.
    fn barriers(&self, ties: &Ties) -> Vec<Vec<usize>> {
        let mut found: Vec<std::collections::BTreeSet<usize>> = (ties.weight.iter().enumerate())
            .map(|(i, row)| {
                (row.iter().enumerate())
                    .filter(|(j, w)| **w == 0 && *j != i)
                    .map(|(j, _)| j)
                    .collect()
            })
            .collect();
        for (i, j) in ties.shut.keys() {
            found[*i].insert(*j);
            found[*j].insert(*i);
        }
        for (i, id) in ties.ids.iter().enumerate() {
            for e in &self.nations[id].embargoes {
                if let Some(j) = ties.ids.iter().position(|x| x == &e.target) {
                    found[i].insert(j);
                    found[j].insert(i);
                }
            }
        }
        (found.into_iter().enumerate())
            .map(|(i, row)| row.into_iter().filter(|j| *j != i).collect())
            .collect()
    }
    fn trade(
        &mut self,
        content: &Content,
        ties: &Ties,
        conditions: &[Conditions],
        day: Option<CampaignDay>,
        pace: i32,
    ) {
        let shocks = self.shocks(content, day);
        let count = ties.ids.len();
        let mut made = vec![[0i64; GOODS]; count];
        let mut need = vec![[0i64; GOODS]; count];
        let mut asked = vec![[[0i64; HOME_BUYERS]; GOODS]; count];
        for (i, id) in ties.ids.iter().enumerate() {
            let n = &self.nations[id];
            let c = &conditions[i];
            let profile = industry_profile(id);
            for g in Good::ALL {
                let k = g.index();
                let crew = if n.home.is_open() {
                    n.home.staff[k]
                } else {
                    self.home_crew(n, *g)
                };
                made[i][k] = output(n, c, *g, crew);
            }
            for g in Good::ALL {
                let k = g.index();
                let wants = Wants {
                    base: c.gdp * i64::from(profile.needs[k]) / 10_000 + c.thirst[k],
                    growth: c.growth,
                    taste: taste(*g, day),
                    forces: if *g == Good::Arms { c.arms } else { c.fuel },
                    builders: c.builders,
                    state: c.state,
                };
                let mut by = self.home_wants(n, *g, &wants);
                if *g == Good::Grain {
                    by[HomeBuyer::Homes as usize] = by[HomeBuyer::Homes as usize] * c.hunger / 100;
                }
                for (slot, v) in asked[i][k].iter_mut().zip(by) {
                    *slot += v;
                }
                for (input, v) in recipe(*g, n.methods[k]) {
                    asked[i][input.index()][HomeBuyer::Industry as usize] += made[i][k] * v / 1000;
                }
            }
            for k in 0..GOODS {
                for v in &mut asked[i][k] {
                    *v = *v * (100 - c.saves[k]).max(30) / 100;
                }
                need[i][k] = asked[i][k].iter().sum();
            }
        }
        // Trade agreements cut freight, paperwork and tolls.
        let world: i64 = conditions.iter().map(|c| c.gdp).sum();
        for (i, id) in ties.ids.iter().enumerate() {
            let partners: i64 = (0..count)
                .filter(|j| ties.weight[i][*j] >= 160)
                .map(|j| conditions[j].gdp)
                .sum();
            let ease = partners * 1000 / (world - conditions[i].gdp).max(1);
            let n = self.nations.get_mut(id).expect("nation");
            n.ease = ease as i32;
            n.cheap_freight = conditions[i].freight.min(60);
        }
        let needs = world_needs(content);
        let barriers = self.barriers(ties);
        for g in Good::ALL {
            let k = g.index();
            let price = self.prices[k];
            let years = day.map_or(0, |d| i64::from(d.units()) * 28 / 365);
            let rest_made = self.rest_base[k] * i64::from(self.rest_capacity[k]) / 1000
                * answer(price, 3)
                / 1000
                * (shocks.supply[k] - ties.stranded[k]).max(100)
                / 1000;
            let rest_need =
                needs[k] * 1000 * (1000 + years + taste(*g, day)) / 1000 * answer(price, -3) / 1000
                    * shocks.demand[k]
                    / 1000;
            // A price held down at home sends part of the home supply abroad.
            let leak = |i: usize, id: &CountryId| {
                let home = &self.nations[id].home;
                made[i][k].min(need[i][k]) * i64::from(home.drain[k]) / 1000
            };
            let spare = |i: usize, id: &CountryId| {
                (made[i][k] - need[i][k]).max(0) * self.nations[id].controls[k].percent() / 100
                    + leak(i, id)
            };
            let gap = |i: usize| (need[i][k] - made[i][k]).max(0);
            let rest_spare = rest_made * 35 / 100 + (rest_made - rest_need).max(0);
            let rest_gap = rest_need * 35 / 100 + (rest_need - rest_made).max(0);
            let spares: Vec<i64> = ties
                .ids
                .iter()
                .enumerate()
                .map(|(i, id)| spare(i, id))
                .collect();
            let gaps: Vec<i64> = (0..count).map(gap).collect();
            let leaks: Vec<i64> = ties
                .ids
                .iter()
                .enumerate()
                .map(|(i, id)| leak(i, id))
                .collect();
            let (all_spares, all_gaps): (i64, i64) = (spares.iter().sum(), gaps.iter().sum());
            let mut offered = rest_made;
            let mut wanted = rest_need;
            let mut rows = vec![];
            for (i, id) in ties.ids.iter().enumerate() {
                let openness = i64::from(industry_profile(id).openness) * 10;
                let (mut cut, mut all) = (0i64, rest_spare + rest_need / 100);
                let (mut lost, mut buyers) = (0i64, rest_gap + rest_made / 100);
                all += all_spares - spares[i];
                buyers += all_gaps - gaps[i];
                // Only a closed or narrowed road takes anything away.
                for j in barriers[i].iter().copied() {
                    let other = &ties.ids[j];
                    let refusal = |from: &CountryId, to: &CountryId| {
                        self.nations[from]
                            .embargoes
                            .iter()
                            .find(|e| &e.target == to && e.good == *g)
                            .map_or(0, |e| embargo_bite(e, day))
                    };
                    // Sanctioned goods find detours, exports more easily than imports.
                    let (bought, sold) = (ties.closed(j, i, k), ties.closed(i, j, k));
                    cut += spares[j] * (450 * bought / 1000).max(refusal(other, id)) / 1000;
                    lost += gaps[j] * (300 * sold / 1000).max(refusal(id, other)) / 1000;
                }
                let port = conditions[i].port;
                let lanes = &conditions[i].lanes;
                let near = (1000 - cut * 1000 / all.max(1)) * port.0 / 1000;
                let reach = near * lanes.0[k] / 1000;
                let sell = (1000 - lost * 1000 / buyers.max(1)) * port.1 / 1000 * lanes.1[k] / 1000;
                let haul = match self.nations[id].home.haul[k] {
                    0 => 1000,
                    v => i64::from(v),
                };
                // Keen importers reach further, never past a closed frontier.
                let keen = (openness * haul / 1000).min(1000);
                let inward = keen * reach / 1000;
                let outward = openness * sell / 1000;
                rows.push((inward, outward, reach));
                let own = made[i][k].min(need[i][k]);
                offered += own - leak(i, id) + spares[i] * outward / 1000;
                // Buyers whose ships are held up bid for what is left elsewhere.
                wanted += own + gaps[i] * (keen * near / 1000) / 1000;
            }
            // Scarcity is shared: half shows in empty shelves, the rest in the price.
            let fill = 1000 - (1000 - (offered * 1000 / wanted.max(1)).min(1000)) / 2;
            for (i, id) in ties.ids.iter().enumerate() {
                let (inward, outward, reach) = rows[i];
                let drained = leaks[i];
                let n = self.nations.get_mut(id).expect("nation");
                // Friends inside the sphere sell first.
                let sphere = rest_made * i64::from(n.sphere[k]) / 1000;
                let promised = ties.promised.get(&i).map_or(0, |row| row[k]);
                let got = (gaps[i] * inward / 1000 * fill / 1000 + sphere / 2)
                    .max(promised)
                    .min(gaps[i]);
                let mut met = made[i][k].min(need[i][k]) - drained + got;
                let whole = need[i][k].max(1);
                let fresh = (met * 1000 / whole).clamp(0, 1000) as i32;
                let unsold =
                    (made[i][k] - need[i][k] - spares[i] * outward / 1000).max(0) * 1000 / whole;
                if n.home.is_open() {
                    met += (need[i][k] - met) * n.home.serve_shelves(*g, fresh, unsold) / 1000;
                } else {
                    n.home.shelves[k] = equilibrium_shelf(fresh, unsold);
                }
                n.home.fresh[k] = fresh;
                n.home.access[k] = reach.clamp(0, 1000) as i32;
                n.home.demand[k] = asked[i][k];
                let missing = need[i][k] - met;
                if missing > 0 && n.stock[k] > 0 && day.is_some() {
                    let today = (missing / 365 + 1).min(n.stock[k]);
                    n.stock[k] -= today;
                    met = (met + today * 365).min(need[i][k]);
                }
                let target = if need[i][k] <= 0 {
                    1000
                } else {
                    (met * 1000 / need[i][k]).clamp(0, 1000) as i32
                };
                let step = (target - n.supply[k]).clamp(-pace, pace);
                n.supply[k] += step;
                n.made[k] = made[i][k];
                n.need[k] = need[i][k];
                n.imported[k] = got;
                n.exported[k] = spares[i] * outward / 1000;
            }
            self.supply[k] = offered;
            self.demand[k] = wanted;
            let scarcity = (wanted - offered) * 10_000 / offered.max(1);
            // Traders hoard what they fear to lose when a passage or a pipeline closes.
            let fear = ties.stranded[k] * 20;
            self.targets[k] = (10_000 + scarcity * i64::from(g.info().swing) / 10 + fear)
                .clamp(4500, 28_000) as i32;
        }
    }
    /// Size the smaller states so the opening market clears at ordinary prices, and
    /// record what the public and the tax office are used to.
    pub(super) fn calibrate(&mut self, content: &Content) {
        let rules = content.strategy.as_ref().expect("strategy rules");
        let ties = Ties::usual(
            self.nations.keys().cloned().collect(),
            rules
                .relations
                .iter()
                .map(|r| (&r.a, &r.b, r.opinion, &r.pacts[..])),
        )
        .sanctioned(&TradeState::opening(content));
        let conditions: Vec<Conditions> = ties
            .ids
            .iter()
            .map(|id| Conditions::opening(content, id, &self.nations[id]))
            .collect();
        let needs = world_needs(content);
        self.rest_base = needs.map(|v| v * 1000);
        for _ in 0..12 {
            self.trade(content, &ties, &conditions, None, 1000);
            for (k, wanted) in needs.iter().enumerate() {
                let floor = wanted * 150;
                self.rest_base[k] =
                    (self.rest_base[k] + self.demand[k] - self.supply[k]).max(floor);
            }
        }
        self.trade(content, &ties, &conditions, None, 1000);
        self.targets = [10_000; GOODS];
        for id in &ties.ids {
            self.open_home(id);
        }
        // What counts as ordinary is measured at the prices people actually pay.
        for id in &ties.ids {
            let books = self.books(content, id);
            let n = self.nations.get_mut(id).expect("nation");
            n.ordinary = books.taken - OPENING_INCOME * 100;
            n.usual_jobs = books.jobs;
            n.usual_smoke = books.smoke;
            n.usual_hardship = books.hardship;
            n.usual_living = books.living;
        }
    }
}
/// Thousandths of a supplier's share a targeted refusal still denies.
fn embargo_bite(e: &Embargo, day: Option<CampaignDay>) -> i64 {
    let age = day.map_or(0, |d| d.units().saturating_sub(e.since.units()));
    // Other sellers step in over a year or so, later when the seller was a large one.
    let days = if e.replace_days == 0 {
        400
    } else {
        e.replace_days
    };
    1000 - i64::from(age.min(days)) * 600 / i64::from(days)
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

impl World {
    fn conditions(&self, content: &Content, id: &CountryId) -> Conditions {
        let state = self.st();
        let nation = &state.nations[id];
        let n = &state.industry.nations[id];
        let fighting = state.wars_of(id).next().is_some();
        let alert = match nation.mobilisation {
            Mobilisation::Peacetime => 0,
            Mobilisation::Heightened => 20,
            Mobilisation::Mobilised => 60,
        };
        let strength =
            i64::from(nation.total_force()) * 100 / i64::from(nation.baseline_force.max(1));
        let effort = strength + alert + if fighting { 80 } else { 0 };
        let covered = self.countries[id].report.energy_coverage;
        let mut c = Conditions {
            gdp: self.gdp(content, id),
            output: i64::from(nation.modifier(EffectKind::Production).clamp(-50, 80)),
            arms: effort + 6 * nation.recruits.len() as i64,
            fuel: effort,
            power: if covered > 0 && covered < 90 {
                i64::from(550 + covered * 5)
            } else {
                1000
            },
            growth: 1000 + industry_profile(id).growth * i64::from(self.day.units()) / 365,
            port: self.blockaded(id).map_or((1000, 1000), |(_, control)| {
                let grip = i64::from(control.clamp(0, 100));
                (1000 - grip * 5, 1000 - grip * 6)
            }),
            hunger: match self.countries[id].report.food_coverage {
                cover @ 1..=94 => i64::from(100 + (95 - cover) / 2),
                _ => 100,
            },
            state: if self.cash_reserve(content, id, 60) < 0 {
                900
            } else {
                1000
            },
            builders: {
                let active = n.works.len().min(n.crews as usize) + n.home.sites.len();
                (430 + 9 * i64::from(n.home.confidence) + 40 * active as i64).clamp(400, 1500)
            },
            ..Conditions::default()
        };
        for w in n.works.iter().take(n.crews as usize) {
            if let WorksKind::Modernise { good, .. } = w.kind {
                c.refit[good.index()] = true;
            }
        }
        c.technology(&n.research);
        c.freight += self.province_freight(id);
        let routes = self.route_effects(content, id);
        c.freight -= routes.freight;
        c.power = c.power * routes.power / 1000;
        c.lanes = (routes.inward, routes.outward);
        c.thirst = routes.fuel;
        for (now, more) in c.per_good.iter_mut().zip(self.province_bonus(id)) {
            *now += more;
        }
        c.per_good[Good::Oil.index()] -= i64::from(self.org_oil_cut(&id.0));
        c
    }
    pub(super) fn step_market(&mut self, content: &Content) {
        let state = self.st();
        let mut ties = Ties::usual(
            state.nations.keys().cloned().collect(),
            state
                .relations
                .iter()
                .map(|r| (&r.a, &r.b, r.opinion, &r.pacts[..])),
        );
        // Members of one free trade area need no agreement of their own.
        for zone in state.statecraft.orgs.free_trade_areas() {
            let inside = ties.places(|id| zone.contains(id.0.as_str()));
            ties.each_pair(&inside, &inside, |w| *w = (*w).max(160));
        }
        for war in &state.wars {
            for side in [true, false] {
                let here = ties.places(|id| war.side(id) == Some(side));
                let there = ties.places(|id| war.side(id) == Some(!side));
                ties.each_pair(&here, &there, |w| *w = 0);
            }
        }
        let mut ties = ties.sanctioned(&state.trade);
        ties.stranded = self.route_shortfall();
        for (buyer, good, volume) in self.contracted_deliveries() {
            if let Some(i) = ties.ids.iter().position(|c| c == &buyer) {
                ties.promised.entry(i).or_insert([0; GOODS])[good.index()] += volume;
            }
        }
        let conditions: Vec<Conditions> = ties
            .ids
            .iter()
            .map(|id| self.conditions(content, id))
            .collect();
        let day = self.day;
        let market = &mut self.st_mut().industry;
        market.trade(content, &ties, &conditions, Some(day), 25);
        for k in 0..GOODS {
            let gap = market.targets[k] - market.prices[k];
            market.prices[k] += gap / 40 + gap.signum() * i32::from(gap.abs() >= 10) * 4;
        }
        for id in &ties.ids {
            if market.nations[id].home.is_open() {
                market.home_day(id, day);
            } else {
                market.open_home(id);
            }
        }
    }
    pub(super) fn refresh_spheres(&mut self, content: &Content) {
        let mut shares: BTreeMap<CountryId, [i64; GOODS]> = BTreeMap::new();
        for (code, m) in &self.st().minors {
            if let Some(owner) = &m.sphere {
                let row = shares.entry(owner.clone()).or_insert([0; GOODS]);
                for g in Good::ALL {
                    row[g.index()] += minor_supply_share(content, code, *g);
                }
            }
        }
        for (id, n) in &mut self.st_mut().industry.nations {
            let row = shares.get(id).copied().unwrap_or([0; GOODS]);
            n.sphere = row.map(|v| (v / 1000) as i32);
        }
    }
    /// Investors abroad follow prices, slowly.
    pub(super) fn grow_rest_of_world(&mut self) {
        let market = &mut self.st_mut().industry;
        for k in 0..GOODS {
            let pull = (market.prices[k] - 10_000) / 400;
            let growth = market.rest_capacity[k] * 13 / 10_000;
            market.rest_capacity[k] =
                (market.rest_capacity[k] + growth + pull.clamp(-15, 15)).clamp(250, 20_000);
        }
    }
    /// Buy towards the reserve each government has ordered.
    pub(super) fn stock_reserves(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            for g in Good::ALL.iter().filter(|g| g.storable()) {
                let k = g.index();
                let market = &self.st().industry;
                let n = &market.nations[id];
                // A little leaks, rusts or is eaten by mice.
                let kept = n.stock[k] - n.stock[k] / 200;
                let goal = n.need[k] * i64::from(n.reserve_days[k]) / 365;
                let buy = (goal - kept).clamp(0, goal / 6 + 1);
                let price = i64::from(market.price(*g));
                self.st_mut()
                    .industry
                    .nations
                    .get_mut(id)
                    .expect("nation")
                    .stock[k] = kept;
                let cost = buy * price / 10_000;
                if buy == 0 || self.cash_reserve(content, id, 60) < cost {
                    continue;
                }
                let paid = self.strategy_spend(
                    id,
                    Account::External,
                    cost,
                    &format!("Strategic reserve: {}", g.lower()),
                    false,
                );
                let bought = if cost > 0 { buy * paid / cost } else { buy };
                self.st_mut()
                    .industry
                    .nations
                    .get_mut(id)
                    .expect("nation")
                    .stock[k] += bought;
            }
        }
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
    /// Turn the year's trading into the few modifiers other systems see.
    pub(super) fn settle_industry_modifiers(&mut self, content: &Content, ids: &[CountryId]) {
        let followed = self.has_economy();
        for id in ids {
            let books = self.st().industry.books(content, id);
            let state = self.st_mut();
            let n = state.industry.nations.get_mut(id).expect("nation");
            n.income.push(books.income);
            if n.income.len() > 36 {
                n.income.remove(0);
            }
            // Within a couple of years people find other work, or stop noticing it.
            n.usual_jobs += (books.jobs - n.usual_jobs) * 3 / 100;
            let funding = n.research.budget;
            let nation = state.nations.get_mut(id).expect("nation");
            // The economy itself pays taxes, duties and builders to and from the Treasury.
            let income = if followed { 0 } else { books.income };
            nation.set_modifier("Industry", EffectKind::Income, income);
            nation.set_modifier("Research budget", EffectKind::Income, -funding.cost());
            for (label, value) in books.mood {
                // Polls already ask about work, pay and prices in the economy itself.
                let asked = ["Factory jobs", "Shortages", "Cost of living", "Pay packets"];
                let felt = !(followed && asked.contains(&label));
                nation.set_modifier(label, EffectKind::PublicMood, if felt { value } else { 0 });
            }
        }
    }

    // ---- Links for the war system ----------------------------------------------

    fn military_supply(&self, id: &CountryId, good: Good, extra: i64) -> i32 {
        let Some(n) = self
            .strategy
            .as_ref()
            .and_then(|s| s.industry.nations.get(id))
        else {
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
    pub(super) fn industry_name(&self, content: &Content, id: &CountryId) -> String {
        name(content, id)
    }
}
