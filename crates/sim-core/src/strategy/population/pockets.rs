//! What the pops of a place earn, own and buy, and how much their wealth counts in politics.
use super::trades::Shop;
use super::*;
use eco_job::{
    ACADEMIC, CAPITALIST, CIVIL, CLERK, ENGINEER, FARMER, INFORMAL, LABOURER, LANDOWNER, MANAGER,
    OFFICER, OPERATOR, SHOPKEEPER, SOLDIER,
};

/// The people of one profession in a province or a country.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TradeView {
    /// Position in the list of professions.
    pub job: usize,
    /// The class of an average member in the country, and their income against its median.
    pub class: WealthClass,
    pub of_median: i64,
    pub workers: i64,
    /// Workers and the people who live on what they earn.
    pub people: i64,
    /// Hundredths of a wealth level: what they have, and what they think they are owed.
    pub wealth: i64,
    pub hopes: i64,
    /// Dollars of 2000: a year's income after tax of all of them, and what they have saved.
    pub income: i64,
    pub savings: i64,
    /// Dollars a year at today's prices that they want to spend on each need, and the
    /// thousandths of it that the shops can deliver.
    pub wants: [i64; ECO_NEEDS],
    pub met: [i32; ECO_NEEDS],
}
impl TradeView {
    /// Dollars a year for one person.
    pub fn each(&self, sum: i64) -> i64 {
        sum / self.people.max(1)
    }
}
/// Professions behind each interest group, in the order of [`GroupKind::ALL`]. Faith and
/// civic movements draw on all of them alike.
pub(super) const BEHIND: [&[usize]; 8] = [
    &[CAPITALIST, LANDOWNER, MANAGER, SHOPKEEPER],
    &[CLERK, OPERATOR, LABOURER],
    &[FARMER, INFORMAL],
    &[ENGINEER, ACADEMIC],
    &[OFFICER, SOLDIER],
    &[CIVIL],
    &[],
    &[],
];
impl PopulationState {
    /// Wealth of the people behind each interest group, in thousandths of the national mean.
    pub(super) fn voices(&self, code: &str) -> [i32; 8] {
        let mut sums = [(0, 0); ECO_JOBS];
        for p in self.provinces.values().filter(|p| p.counted_for == code) {
            for t in p.communities.iter().flat_map(|c| &c.trades) {
                let s = &mut sums[usize::from(t.job)];
                s.0 += t.heads() * i64::from(t.wealth);
                s.1 += t.heads();
            }
        }
        let mean = |jobs: &mut dyn Iterator<Item = usize>| {
            let (sum, n) = jobs.fold((0, 0), |s, j| (s.0 + sums[j].0, s.1 + sums[j].1));
            (n > 0).then(|| sum / n)
        };
        let all = mean(&mut (0..ECO_JOBS)).unwrap_or(0).max(1);
        BEHIND.map(|jobs| {
            mean(&mut jobs.iter().copied()).map_or(1000, |w| eco_part(w, 1000, all) as i32)
        })
    }
}
impl World {
    /// Percent by which each interest group has gained or lost strength because its people
    /// have become richer or poorer than others since 2000, or because classes have grown.
    pub fn pop_voice(&self, id: &CountryId) -> [i32; 8] {
        let Some(pop) = self.strategy.as_ref().map(|s| &s.population) else {
            return [0; 8];
        };
        let Some(first) = pop.countries.get(&id.0).map(|b| &b.first_voice) else {
            return [0; 8];
        };
        if first.len() != 8 {
            return [0; 8];
        }
        let now = pop.voices(&id.0);
        let mut out: [i32; 8] = std::array::from_fn(|i| (now[i] * 100 / first[i].max(1) - 100) / 2);
        // A larger upper class strengthens business, a larger lower class labour: a percent
        // for each half and each whole percent of the people.
        if let Some(b) = pop.countries.get(&id.0).filter(|b| !b.cells.is_empty()) {
            let (now, then) = (strata::by_class(&b.cells), strata::by_class(&b.first_cells));
            out[GroupKind::Business as usize] += (now[2] - then[2]) / 5;
            out[GroupKind::Labour as usize] += (now[0] - then[0]) / 10;
        }
        out.map(|v| v.clamp(-25, 25))
    }
    /// The professions of a country, or of one province, the best paid first. Empty where
    /// no economy is followed.
    pub fn trades_in(&self, place: &str) -> Vec<TradeView> {
        let Some(s) = &self.strategy else {
            return vec![];
        };
        let homes: Vec<(&str, &ProvincePeople)> = match s.population.provinces.get_key_value(place)
        {
            Some((id, p)) => vec![(id, p)],
            None => s.peopled(place).collect(),
        };
        let mut out: Vec<TradeView> = (0..ECO_JOBS)
            .map(|job| TradeView {
                job,
                class: WealthClass::Lower,
                of_median: 0,
                workers: 0,
                people: 0,
                wealth: 0,
                hopes: 0,
                income: 0,
                savings: 0,
                wants: [0; ECO_NEEDS],
                met: [0; ECO_NEEDS],
            })
            .collect();
        let mut got = [[0_i64; ECO_NEEDS]; ECO_JOBS];
        for (id, p) in homes {
            let Some(at) = s.economy.place(id).filter(|_| p.market.is_some()) else {
                continue;
            };
            let (Some(land), Some(market)) =
                (s.economy.lands.get(&at.land), s.economy.market_of(&at.land))
            else {
                continue;
            };
            let slot = |g: usize| eco_table().local[g];
            let costs = land.need_costs(|g| slot(g).map_or(market.prices[g], |k| at.local[k]));
            // Part of the orders for each need that found something to buy last week.
            let cover: [i64; ECO_NEEDS] = std::array::from_fn(|n| {
                let goods = &eco_table().needs[n].goods;
                let (sum, all) = goods.iter().fold((0, 0), |s, &(g, usual)| {
                    let (buys, sells) = slot(g).map_or((market.buys[g], market.sells[g]), |k| {
                        (at.local_buys[k], at.local_sells[k])
                    });
                    let part = if buys > sells {
                        eco_part(sells.max(0), 1000, buys)
                    } else {
                        1000
                    };
                    (s.0 + usual * part, s.1 + usual)
                });
                sum / all.max(1)
            });
            let book = s.population.countries.get(home_land(id));
            let shop = Shop::new(&costs, book, id, p.towns);
            for c in &p.communities {
                let (people, labour) = (c.count(), c.labour().max(1));
                let basket = shop.basket(c);
                for t in c.trades.iter().filter(|t| t.workers > 0) {
                    let row = &mut out[usize::from(t.job)];
                    let heads = eco_part(people, t.heads(), labour);
                    row.workers += t.heads();
                    row.people += heads;
                    row.wealth += t.heads() * i64::from(t.wealth);
                    row.hopes += t.heads() * i64::from(t.hopes);
                    row.income += t.income * ECO_WEEKS;
                    row.savings += t.savings;
                    let mut orders = EcoClassOrders::default();
                    let (bill, _) = shop.afford(t.means(), heads);
                    basket.order_by_class(bill, t.wealth.into(), &mut orders);
                    for n in 0..ECO_NEEDS {
                        let all: i64 = orders.iter().map(|by| by[n]).sum();
                        let spent = eco_part(all * ECO_WEEKS, costs[n], ECO_ONE);
                        row.wants[n] += spent;
                        got[usize::from(t.job)][n] += eco_part(spent, cover[n], 1000);
                    }
                }
            }
        }
        out.retain(|r| r.workers > 0);
        let country = s.population.provinces.get(place);
        let country = country.map_or(place, |p| p.counted_for.as_str());
        let median = s.population.median_income(country).max(1);
        for r in &mut out {
            r.wealth /= r.workers;
            r.hopes /= r.workers;
            let week = eco_part(r.income, 1000, r.people.max(1)) / ECO_WEEKS;
            r.of_median = eco_part(week, 100, median);
            r.class = WealthClass::at_home(r.job, r.of_median);
            let got = &got[r.job];
            for ((met, want), got) in r.met.iter_mut().zip(r.wants).zip(got) {
                *met = if want == 0 {
                    1000
                } else {
                    eco_part(*got, 1000, want).min(1000) as i32
                };
            }
        }
        out.sort_by_key(|r| (-r.wealth, r.job));
        out
    }
    /// Thousandths of a country's people in the lower, middle and upper class: at the start,
    /// at the end of every year, and now.
    pub fn class_history(&self, country: &str) -> Vec<[i32; WEALTH_CLASSES]> {
        let Some(pop) = self.strategy.as_ref().map(|s| &s.population) else {
            return vec![];
        };
        let Some(book) = pop.countries.get(country).filter(|b| !b.classes.is_empty()) else {
            return vec![];
        };
        let mut out = book.classes.clone();
        out.push(pop.class_shares(country));
        out
    }
}
