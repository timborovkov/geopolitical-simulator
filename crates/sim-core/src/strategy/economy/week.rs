//! One week: orders, payments, wages, hiring and prices, in that order.
use super::*;
/// Weeks of revenue that a state may owe before it pays late, thousandths of its bills that go
/// unpaid with every week beyond that, and the least that it still pays. Authored.
const CREDIT_WEEKS: i64 = 4;
const UNPAID: i64 = 40;
const PAID_LEAST: i64 = 250;

/// One counter of a market: everything ordered, offered, paid and claimed for one good.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Stand {
    pub price: i64,
    /// What a buyer pays: the price and the fee of merchants on the part from abroad.
    pub asked: i64,
    pub buys: i64,
    pub sells: i64,
    pub paid: i64,
    pub claims: i64,
    /// Fees on what comes from abroad, in goods.
    pub fees: i64,
    /// Handed out of the pot so far.
    pub given: i64,
}
impl Stand {
    fn at(price: i64) -> Self {
        Self {
            price,
            asked: price,
            ..Self::default()
        }
    }
    /// Part of the orders that can be met, in millionths.
    pub fn cover(&self) -> i64 {
        if self.buys <= self.sells {
            1_000_000
        } else {
            eco_part(self.sells.max(0), 1_000_000, self.buys)
        }
    }
    /// Part of what is offered that finds a buyer, in thousandths.
    fn sold(&self) -> i64 {
        if self.sells <= self.buys {
            1000
        } else {
            eco_part(self.buys, 1000, self.sells)
        }
    }
    /// The same in millionths.
    fn found(&self) -> i64 {
        if self.sells <= self.buys {
            1_000_000
        } else {
            eco_part(self.buys, 1_000_000, self.sells)
        }
    }
    /// The price this counter is heading for.
    pub fn target(&self, good: usize) -> i64 {
        let table = eco_table();
        if table
            .goods
            .get(good)
            .is_some_and(|g| URGENT.contains(&g.id.as_str()))
        {
            eco_price_at(self.buys, self.sells, 4000)
        } else {
            eco_price(self.buys, self.sells)
        }
    }
    /// Take what a claim is worth out of the pot.
    fn share(&mut self, claim: i64) -> i64 {
        let part = eco_part(self.paid, claim, self.claims).min(self.paid - self.given);
        self.given += part;
        part
    }
}
/// Fuels that nobody replaces or goes without in a few weeks: a quarter more orders than offers takes
/// their price to the end of the band. AUTHORED.
const URGENT: [&str; 2] = ["oil", "gas"];
/// The price for these orders, in ten-thousandths of the base price.
pub fn eco_price(buys: i64, sells: i64) -> i64 {
    eco_price_at(buys, sells, 1000)
}
fn eco_price_at(buys: i64, sells: i64, force: i64) -> i64 {
    if buys == 0 && sells == 0 {
        return ECO_ONE;
    }
    let gap = eco_part(buys - sells, force, buys.min(sells).max(1)).clamp(-1000, 1000);
    ECO_ONE + gap * 15 / 2
}
/// Fee of trade centres on each side of a border in 2000, in ten-thousandths of the price. Real
/// output counts their work at this fee.
pub const ECO_FEE: i64 = 400;

struct Floor {
    markets: Vec<[Stand; ECO_PRICED]>,
    places: Vec<[Stand; ECO_LOCALS]>,
    /// The market of the country of each province: building firms sell only at home, also in a
    /// customs union.
    home: Vec<usize>,
}
impl Floor {
    fn stand(&mut self, market: usize, place: usize, good: usize) -> &mut Stand {
        match eco_table().local[good] {
            Some(slot) => &mut self.places[place][slot],
            None if good == ECO_POINTS => &mut self.markets[self.home[place]][good],
            None => &mut self.markets[market][good],
        }
    }
}
/// What one building does this week.
#[derive(Clone, Copy, Default)]
struct Run {
    /// Millionths of a level at work, with skill and scale, before missing inputs.
    work: i64,
    wear: i64,
    bought: i64,
    real_bought: i64,
    /// Thousandths of the inputs that were there when it produced.
    input: i64,
}
fn weekly(rate: i64, work: i64) -> i64 {
    eco_part(rate, work, ECO_WEEKS * 1_000_000)
}
/// Weekly dollars at a yearly rate for one level and millionths of a level at work.
pub(in crate::strategy) fn eco_weekly(rate: i64, work: i64) -> i64 {
    weekly(rate, work)
}
/// Bonus of many levels in one place, in ten-thousandths: 1% for each, up to 20%.
pub fn eco_scale(size: i64) -> i64 {
    ECO_ONE + (size - 100).clamp(0, 2000)
}
/// What owners take as the ordinary yearly return on a building, in ten-thousandths. Authored; it
/// is close to what businesses earn on the first day.
const CAPITAL_DUE: i64 = 700;
/// Weeks of costs a building likes to have in hand.
pub const ECO_RESERVE_WEEKS: i64 = 10;

impl EcoBuilding {
    /// Millionths of a level at work.
    fn work(&self) -> i64 {
        let staffed = eco_part(
            self.size * 10_000,
            self.staff.min(self.posts()),
            self.posts().max(1),
        );
        let skilled = eco_part(staffed, self.skill, ECO_ONE);
        if self.info().public() {
            staffed
        } else {
            eco_part(skilled, eco_scale(self.size), eco_scale(0))
        }
    }
    /// The part of that whose goods the roads of a province carry.
    pub(in crate::strategy) fn work_with(&self, place: &EcoPlace) -> i64 {
        let ways = if self.info().needs_roads() {
            place.access()
        } else {
            1000
        };
        self.work() * ways / 1000 * (1000 - place.idle) / 1000
    }
    /// Building points that keep its manned levels in order for a week.
    pub(super) fn wear(&self, land: i64) -> i64 {
        let manned = eco_part(self.size, self.staff.min(self.posts()), self.posts().max(1));
        let life = 100 * self.info().life * ECO_WEEKS;
        eco_part(self.level_cost(land), manned, life)
    }
    /// Dollars of goods a week that this trade centre can handle.
    pub fn trade_room(&self) -> i64 {
        let out = self.recipe().out.iter().find(|o| o.0 == ECO_TRADE);
        // Merchants bring most of what they need themselves when the shops at home are empty.
        let served = weekly(out.map_or(0, |o| o.1), self.work()) * self.input.max(800) / 1000;
        served * ECO_ONE / ECO_FEE
    }
    pub fn is_informal(&self) -> bool {
        self.info().category == "subsistence"
    }
}
/// What a government or pool pays for building points this week.
struct Site {
    land: String,
    project: usize,
    points: i64,
}
#[derive(Default)]
struct Trades {
    /// Goods bought at home for buyers abroad, and what arrives from abroad.
    out: Vec<i64>,
    come: Vec<i64>,
    /// Earned by the trade centres of the country this week.
    earned: i64,
}

impl EcoState {
    /// Move the economy on by one week with the plain homes it keeps itself.
    pub fn run_week(&mut self) {
        let mut people = std::mem::take(&mut self.people);
        self.run_week_with(&mut people);
        self.people = people;
    }
    pub fn run_week_with(&mut self, pops: &mut dyn EcoPops) {
        let t = eco_table();
        self.week += 1;
        self.even_rates();
        let market_at = |markets: &[EcoMarket], id: &str| {
            markets
                .binary_search_by(|m| m.id.as_str().cmp(id))
                .expect("every country has a market")
        };
        let where_sold: Vec<usize> = self
            .places
            .iter()
            .map(|p| market_at(&self.markets, &self.lands[&p.land].market))
            .collect();
        let last_cover: Vec<Vec<i64>> = self
            .markets
            .iter()
            .map(|m| {
                (0..ECO_GOODS)
                    .map(|g| {
                        // What the opening shows are plans; the shops are full on the first day.
                        if self.week > 1 && m.buys[g] > m.sells[g] {
                            eco_part(m.sells[g], 1000, m.buys[g]).max(1)
                        } else {
                            1000
                        }
                    })
                    .collect()
            })
            .collect();
        let mut floor = Floor {
            markets: self
                .markets
                .iter()
                .map(|m| std::array::from_fn(|g| Stand::at(m.prices[g])))
                .collect(),
            places: self
                .places
                .iter()
                .map(|p| std::array::from_fn(|s| Stand::at(p.local[s])))
                .collect(),
            home: self
                .places
                .iter()
                .map(|p| market_at(&self.markets, &p.land))
                .collect(),
        };
        let mut week: BTreeMap<String, EcoFlows> = self
            .lands
            .keys()
            .map(|k| (k.clone(), EcoFlows::default()))
            .collect();

        for l in self.lands.values_mut() {
            l.plan_payments();
        }
        // 1. Buildings offer what they make and order what they need.
        let mut runs: Vec<Vec<Run>> = vec![];
        for (p, place) in self.places.iter().enumerate() {
            let (m, land) = (where_sold[p], &self.lands[&place.land]);
            let mut row = vec![];
            for b in &place.buildings {
                let r = b.recipe();
                let work = b.work_with(place);
                for &(g, v) in &r.out {
                    if g < ECO_PRICED {
                        let made = land.yields(g, weekly(v, work) * b.input / 1000);
                        let stand = floor.stand(m, p, g);
                        stand.sells += made;
                        stand.claims += eco_part(made, stand.price, ECO_ONE);
                    }
                }
                let part = if b.info().public() { land.pays } else { 1000 };
                for &(g, v) in &r.uses {
                    floor.stand(m, p, g).buys +=
                        weekly(v, work) * land.usage[g] / 1000 * (1000 + b.input) / 2000 * part
                            / 1000;
                }
                // Levels that stand empty are not kept up; they are given up in time.
                let wear = b.wear(land.cost);
                floor.stand(m, p, ECO_POINTS).buys += wear;
                row.push(Run {
                    work,
                    wear,
                    input: b.input,
                    ..Run::default()
                });
            }
            runs.push(row);
        }
        let mut stores: Vec<(String, usize, i64)> = vec![];
        for (code, l) in self.lands.iter().filter(|(_, l)| !l.stores.is_empty()) {
            let m = market_at(&self.markets, &l.market);
            for (g, plan) in l.store_plans(&self.markets[m]) {
                let stand = &mut floor.markets[m][g];
                stand.buys += plan.max(0);
                stand.sells += (-plan).max(0);
                stand.claims += eco_part((-plan).max(0), stand.price, ECO_ONE);
                stores.push((code.clone(), g, plan));
            }
        }
        // 2. Homes choose goods for their needs by price and by what the shops have.
        let mut wants: Vec<[i64; ECO_GOODS]> = vec![];
        let mut shoppers: BTreeMap<String, Vec<[i64; ECO_CLASSES]>> = BTreeMap::new();
        let weights: Vec<_> = t.goods.iter().map(|g| eco_class_weight(&g.id)).collect();
        let mut first: BTreeMap<&str, [[i64; ECO_CLASSES]; ECO_NEEDS]> = BTreeMap::new();
        for (p, place) in self.places.iter().enumerate() {
            let (m, land) = (where_sold[p], &self.lands[&place.land]);
            let tastes = pops.tastes(&place.id);
            let mut shares: Vec<Vec<(usize, i64)>> = vec![];
            let mut costs = [0; ECO_NEEDS];
            for (n, need) in t.needs.iter().enumerate() {
                let facts: Vec<(usize, i64, i64)> = need
                    .goods
                    .iter()
                    .map(|&(g, usual)| {
                        let price = floor.stand(m, p, g).price * (ECO_ONE + land.taxes.goods)
                            / ECO_ONE
                            * (1000 - land.free(g))
                            / 1000;
                        let price = price.max(100);
                        let there = if t.local[g].is_some() {
                            1000
                        } else {
                            last_cover[m][g]
                        };
                        let taste = land.taste_of(g) * tastes[g] / 1000;
                        (g, usual * there * taste / price, price)
                    })
                    .collect();
                let all: i64 = facts.iter().map(|f| f.1).sum::<i64>().max(1);
                costs[n] = facts.iter().map(|f| f.1 * f.2).sum::<i64>() / all;
                shares.push(facts.iter().map(|f| (f.0, f.1 * 1_000_000 / all)).collect());
            }
            let orders = pops.plan_by_class(&place.id, &costs, &land.habits);
            let sums = first
                .entry(&place.land)
                .or_insert([[0; ECO_CLASSES]; ECO_NEEDS]);
            for (sum, order) in sums.iter_mut().enumerate().flat_map(|(n, row)| {
                row.iter_mut()
                    .enumerate()
                    .map(move |(c, sum)| (sum, (c, n)))
            }) {
                *sum += orders[order.0][order.1];
            }
            let mut want = [[0; ECO_CLASSES]; ECO_GOODS];
            for (n, list) in shares.iter().enumerate() {
                let usual = land.classes.get(n).copied().unwrap_or([0, 1000, 0]);
                for (class, order) in orders.iter().map(|o| o[n]).enumerate().filter(|o| o.1 != 0) {
                    let weigh = |&(g, share): &(usize, i64)| {
                        let w = &weights[g];
                        let then: i64 = usual.iter().zip(w).map(|(u, w)| u * w).sum();
                        (g, share * w[class] / (then / 1000).max(1))
                    };
                    let all: i64 = list.iter().map(|s| weigh(s).1).sum();
                    for (g, share) in list.iter().map(weigh) {
                        want[g][class] += eco_part(order, share, all.max(1));
                    }
                }
            }
            let whole = want.map(|by_class| by_class.iter().sum::<i64>());
            for (g, v) in whole.iter().enumerate() {
                floor.stand(m, p, g).buys += v;
            }
            if self.books.contains_key(&place.land) {
                let sums = shoppers.entry(place.land.clone());
                let sums = sums.or_insert_with(|| vec![[0; ECO_CLASSES]; ECO_GOODS]);
                for (sum, v) in sums.iter_mut().zip(&want) {
                    sum.iter_mut().zip(v).for_each(|(s, v)| *s += v);
                }
            }
            wants.push(whole);
        }
        for (code, book) in &mut self.books {
            book.shoppers = shoppers.remove(code).unwrap_or_default();
            let mut all = vec![0; ECO_GOODS];
            for (_, want) in self
                .places
                .iter()
                .zip(&wants)
                .filter(|(p, _)| p.land == *code)
            {
                all.iter_mut().zip(want).for_each(|(sum, v)| *sum += v);
            }
            book.shopped = all;
        }
        let first: Vec<(String, Vec<[i64; ECO_CLASSES]>)> = first
            .into_iter()
            .filter(|(code, _)| self.lands[*code].classes.is_empty())
            .map(|(code, rows)| {
                let part = |row: &[i64; ECO_CLASSES]| {
                    let all: i64 = row.iter().sum();
                    if all <= 0 {
                        return [0, 1000, 0];
                    }
                    row.map(|v| eco_part(v, 1000, all))
                };
                (code.to_string(), rows.iter().map(part).collect())
            })
            .collect();
        for (code, rows) in first {
            self.lands.get_mut(&code).expect("a country").classes = rows;
        }
        // 3. Trade centres and building sites.
        let mut world = self
            .world
            .take()
            .expect("the world market opens with the campaign");
        let mut abroad: Vec<Stand> = world.prices.iter().map(|p| Stand::at(*p)).collect();
        for l in self.lands.values() {
            for (g, stand) in abroad.iter_mut().enumerate().take(ECO_GOODS) {
                stand.sells += l.ships(g);
                stand.buys += l.imports[g];
            }
        }
        let mut trades: BTreeMap<String, Trades> = BTreeMap::new();
        for (code, l) in &self.lands {
            let m = market_at(&self.markets, &l.market);
            let mut tr = Trades::default();
            for g in 0..ECO_GOODS {
                let come = eco_part(l.imports[g], abroad[g].cover(), 1_000_000);
                tr.come.push(come);
                tr.out.push(l.ships(g));
                if l.ships(g) + come > 0 {
                    let stand = &mut floor.markets[m][g];
                    stand.buys += l.ships(g);
                    stand.sells += come;
                    stand.fees += eco_part(come, l.fee + l.duty(g), ECO_ONE);
                }
            }
            trades.insert(code.clone(), tr);
        }
        let mut sites = vec![];
        for (code, l) in &self.lands {
            let m = market_at(&self.markets, code);
            for (i, q) in l.queue.iter().enumerate() {
                let points = q.weekly();
                floor.markets[m][ECO_POINTS].buys += points;
                sites.push(Site {
                    land: code.clone(),
                    project: i,
                    points,
                });
            }
        }
        for stand in floor.markets.iter_mut().flatten() {
            stand.asked += eco_part(stand.price, stand.fees, stand.sells.max(1));
        }
        // 4. What is there is handed out and paid for.
        // In a shared market every member keeps count of what it sells to the others and buys.
        let mut nears: BTreeMap<String, Vec<i64>> = self
            .lands
            .iter()
            .filter(|(code, l)| l.market != **code)
            .map(|(code, _)| (code.clone(), vec![0; ECO_GOODS]))
            .collect();
        for (p, place) in self.places.iter_mut().enumerate() {
            let m = where_sold[p];
            let land = self.lands.get_mut(&place.land).expect("a country");
            let flows = week.get_mut(&place.land).expect("a country");
            for (b, run) in place.buildings.iter_mut().zip(&mut runs[p]) {
                let r = b.recipe();
                let all_used: i64 = r.uses.iter().map(|u| u.1).sum::<i64>().max(1);
                let part = if b.info().public() { land.pays } else { 1000 };
                let mut short = 0;
                for &(g, v) in &r.uses {
                    let order =
                        weekly(v, run.work) * land.usage[g] / 1000 * (1000 + b.input) / 2000 * part
                            / 1000;
                    let stand = floor.stand(m, p, g);
                    let cover = stand.cover();
                    let got = eco_part(order, cover, 1_000_000);
                    let bill = eco_part(got, stand.asked, ECO_ONE);
                    stand.paid += bill;
                    run.bought += bill;
                    run.real_bought += got;
                    flows.near -= near_trade(&mut nears, &place.land, g, -got, bill);
                    // A small part of the bill can be stretched; a main input cannot.
                    let weight = (4000 * v / all_used).min(1000);
                    short = short.max((1_000_000 - cover) / 1000 * weight / 1000);
                }
                // Stores and thrift cover a small gap; what is more stops machines.
                let short = (short - ECO_STRETCH).max(0) * 1000 / (1000 - ECO_STRETCH);
                b.input += ((1000 - short).min(part).max(50) - b.input) / 2;
                let stand = floor.stand(m, p, ECO_POINTS);
                let got = eco_part(run.wear, stand.cover(), 1_000_000);
                let bill = eco_part(got, stand.asked, ECO_ONE);
                stand.paid += bill;
                flows.building += bill;
                if b.info().public() {
                    land.treasury -= bill + run.bought;
                    flows.outlays += bill + run.bought;
                    flows.public += run.bought;
                    flows.upkeep += bill;
                    *flows.office(b.info()) += run.bought;
                } else {
                    b.cash -= bill + run.bought;
                }
                run.wear = bill;
            }
            let (mut bill, mut free, mut tax) = (0, 0, 0);
            for (g, want) in wants[p].iter().enumerate().filter(|(_, w)| **w > 0) {
                let stand = floor.stand(m, p, g);
                let got = eco_part(*want, stand.cover(), 1_000_000);
                let cost = eco_part(got, stand.asked, ECO_ONE);
                stand.paid += cost;
                flows.near -= near_trade(&mut nears, &place.land, g, -got, cost);
                let gift = cost * land.free(g) / 1000;
                free += gift;
                match t.local[g] {
                    Some(3) => flows.health += gift,
                    _ => flows.schools += gift,
                }
                bill += cost - gift;
                tax += eco_part(cost - gift, land.taxes.goods, ECO_ONE);
                flows.real += eco_part(got * (1000 - land.free(g)) / 1000, land.base_tax, ECO_ONE);
            }
            let paid = pops.charge(&place.id, bill + tax);
            // Whatever homes cannot cover to the last dollar is the Treasury's.
            land.treasury += paid - bill - free;
            flows.outlays += free;
            flows.homes += paid;
            flows.public += free;
            flows.taxes += paid - bill;
            flows.tax_goods += paid - bill;
            flows.gdp += paid - bill;
        }
        for (code, g, plan) in stores.iter().filter(|s| s.2 > 0) {
            let l = self.lands.get_mut(code).expect("a country");
            let flows = week.get_mut(code).expect("a country");
            let stand = &mut floor.markets[market_at(&self.markets, &l.market)][*g];
            let got = eco_part(*plan, stand.cover(), 1_000_000);
            let bill = eco_part(got, stand.asked, ECO_ONE);
            stand.paid += bill;
            l.treasury -= bill;
            l.stores.entry(*g as u8).or_default().held += got;
            flows.outlays += bill;
            flows.public += bill;
            flows.stored += bill;
            flows.near -= near_trade(&mut nears, code, *g, -got, bill);
        }
        for s in &sites {
            let l = self.lands.get_mut(&s.land).expect("a country");
            let m = market_at(&self.markets, &s.land);
            let stand = &mut floor.markets[m][ECO_POINTS];
            let got = eco_part(s.points, stand.cover(), 1_000_000);
            let bill = eco_part(got, stand.asked, ECO_ONE);
            stand.paid += bill;
            week.get_mut(&s.land).expect("a country").building += bill;
            let q = &mut l.queue[s.project];
            q.done += got;
            if q.private {
                l.pool -= bill;
            } else {
                l.treasury -= bill;
                let flows = week.get_mut(&s.land).expect("a country");
                flows.outlays += bill;
                flows.sites += bill;
            }
        }
        // Importers bring no more than the market takes, exporters no more than importers want.
        let mut taken = [0; ECO_GOODS];
        for (code, l) in &mut self.lands {
            let m = market_at(&self.markets, &l.market);
            let (tr, flows) = (
                trades.get_mut(code).expect("a country"),
                week.get_mut(code).expect("a country"),
            );
            for g in 0..ECO_GOODS {
                if tr.come[g] > 0 {
                    let there = &mut abroad[g];
                    tr.come[g] = eco_part(tr.come[g], floor.markets[m][g].found(), 1_000_000);
                    taken[g] += tr.come[g];
                    let cost = eco_part(tr.come[g], there.price, ECO_ONE);
                    let cost = cost + eco_part(cost, l.border.dearer_imports(g), ECO_ONE);
                    there.paid += cost;
                    let dearer = eco_part(cost, l.rate - ECO_ONE, ECO_ONE);
                    let duty = eco_part(cost, l.duty(g), ECO_ONE);
                    tr.earned -= cost + dearer + duty;
                    l.pool += dearer;
                    l.treasury += duty;
                    l.abroad -= cost;
                    flows.imports += cost;
                    flows.taxes += duty;
                    flows.duties += duty;
                    flows.gdp += duty;
                }
            }
        }
        let wanted: Vec<i64> = (0..ECO_GOODS)
            .map(|g| eco_part(taken[g], 1_000_000, abroad[g].sells.max(1)).min(1_000_000))
            .collect();
        for (g, there) in abroad.iter_mut().enumerate().take(ECO_GOODS) {
            if there.buys <= there.sells {
                there.buys = taken[g];
            }
        }
        for (code, l) in &self.lands {
            let m = market_at(&self.markets, &l.market);
            let tr = trades.get_mut(code).expect("a country");
            for g in 0..ECO_GOODS {
                if tr.out[g] > 0 {
                    let (home, there) = (&mut floor.markets[m][g], &mut abroad[g]);
                    tr.out[g] = eco_part(tr.out[g], home.cover().min(wanted[g]), 1_000_000);
                    let cost =
                        eco_part(tr.out[g], home.price * (ECO_ONE - l.fee), ECO_ONE * ECO_ONE);
                    home.paid += cost;
                    tr.earned -= cost;
                    let near = near_trade(&mut nears, code, g, -tr.out[g], cost);
                    week.get_mut(code).expect("a country").near -= near;
                    there.claims += claim_abroad(l, there.price, tr.out[g], g);
                }
            }
        }
        // 5. The pots are shared among the sellers.
        for (code, l) in &mut self.lands {
            let m = market_at(&self.markets, &l.market);
            let (tr, flows) = (
                trades.get_mut(code).expect("a country"),
                week.get_mut(code).expect("a country"),
            );
            for g in 0..ECO_GOODS {
                let (home, there) = (&mut floor.markets[m][g], &mut abroad[g]);
                if tr.come[g] > 0 {
                    // Merchants are paid first: the discount of exporters is the makers' affair.
                    let bill = eco_part(
                        tr.come[g],
                        home.price * (ECO_ONE + l.fee + l.duty(g)),
                        ECO_ONE * ECO_ONE,
                    )
                    .min(home.paid - home.given);
                    home.paid -= bill;
                    tr.earned += bill;
                    flows.near += near_trade(&mut nears, code, g, tr.come[g], bill);
                }
                if tr.out[g] > 0 {
                    let got = there.share(claim_abroad(l, there.price, tr.out[g], g));
                    let dearer = eco_part(got, l.rate - ECO_ONE, ECO_ONE);
                    let duty = eco_part(got + dearer, l.duty_out(g), ECO_ONE);
                    tr.earned += got + dearer - duty;
                    l.treasury += duty;
                    flows.taxes += duty;
                    flows.duties += duty;
                    flows.gdp += duty;
                    l.pool -= dearer;
                    l.abroad += got;
                    flows.exports += got;
                }
            }
        }
        for (code, g, plan) in stores.iter().filter(|s| s.2 < 0) {
            let l = self.lands.get_mut(code).expect("a country");
            let flows = week.get_mut(code).expect("a country");
            let stand = &mut floor.markets[market_at(&self.markets, &l.market)][*g];
            let got = stand.share(eco_part(-plan, stand.price, ECO_ONE));
            let gone = -plan * stand.sold() / 1000;
            l.treasury += got;
            l.stores.entry(*g as u8).or_default().held -= gone;
            flows.state_gains += got;
            flows.near += near_trade(&mut nears, code, *g, gone, got);
        }
        let mut left_abroad: BTreeMap<String, i64> = BTreeMap::new();
        for (p, place) in self.places.iter_mut().enumerate() {
            let m = where_sold[p];
            let land = self.lands.get_mut(&place.land).expect("a country");
            let flows = week.get_mut(&place.land).expect("a country");
            let mut pay = [0; ECO_JOBS];
            let mut gains = [0; ECO_JOBS];
            for (b, run) in place.buildings.iter_mut().zip(&runs[p]) {
                let (k, r) = (b.info(), b.recipe());
                let (mut sales, mut real, mut sold) = (0, 0, 1000);
                for &(g, v) in &r.out {
                    if g < ECO_PRICED {
                        let made = land.yields(g, weekly(v, run.work) * run.input / 1000);
                        let stand = floor.stand(m, p, g);
                        let got = stand.share(eco_part(made, stand.price, ECO_ONE));
                        let gone = made * stand.sold() / 1000;
                        sales += got;
                        real += gone;
                        flows.near += near_trade(&mut nears, &place.land, g, gone, got);
                        sold = sold.min(stand.sold());
                    }
                }
                if k.main == ECO_TRADE {
                    let all = land.centres.max(1);
                    let tr = trades.get(&place.land).expect("a country");
                    let part = eco_part(tr.earned, b.staff, all);
                    left_abroad.insert(place.land.clone(), {
                        let left = left_abroad.get(&place.land).copied();
                        left.unwrap_or(tr.earned) - part
                    });
                    sales += part;
                    real += eco_part(tr.volume(), b.staff * ECO_FEE, all * ECO_ONE);
                }
                b.sold += (sold - b.sold) / 4;
                if b.is_informal() {
                    b.cash += sales;
                    gains[eco_job::INFORMAL] += std::mem::take(&mut b.cash);
                    flows.gdp += sales;
                    flows.real += real;
                    b.sales += (sales - b.sales) / 8;
                    continue;
                }
                let wages = b.wages() * if k.public() { land.pays } else { 1000 } / 1000;
                let payroll = eco_part(wages, land.taxes.payroll, ECO_ONE);
                share_wages(r, wages, &mut pay);
                flows.wages += wages;
                if k.public() {
                    land.treasury -= wages;
                    flows.outlays += wages;
                    flows.public += wages;
                    *flows.office(k) += wages;
                    flows.gdp += wages;
                    flows.real += eco_part(wages, ECO_ONE, land.price_level.max(1));
                    continue;
                }
                let profit = sales - run.bought - run.wear - wages - payroll;
                b.cash += sales - wages - payroll;
                land.treasury += payroll;
                flows.taxes += payroll;
                flows.tax_payroll += payroll;
                flows.gdp += sales - run.bought;
                flows.real += real - run.real_bought;
                b.sales += (sales - b.sales) / 8;
                b.profit += (profit - b.profit) / 8;
                if land.subsidies.contains(&b.kind) && b.cash < 0 {
                    let grant = -b.cash;
                    b.cash += grant;
                    land.treasury -= grant;
                    flows.grants += grant;
                    flows.outlays += grant;
                }
                let costs = run.bought + run.wear + wages + payroll;
                let reserve = costs * ECO_RESERVE_WEEKS;
                let full = eco_part(b.cash.max(0), 1000, reserve.max(1)).min(1000);
                let paid = (b.profit.max(0) * full / 1000 + (b.cash - reserve).max(0) / 8)
                    .clamp(0, b.cash.max(0));
                b.cash -= paid;
                flows.dividends += paid;
                let state = paid * b.state / 1000;
                let tax = eco_part(paid - state, land.taxes.dividends, ECO_ONE);
                land.treasury += tax;
                flows.taxes += tax;
                let private = paid - state - tax;
                let room = if land.pool < land.full_pool() {
                    private + state
                } else {
                    // Nobody adds to a fund that lies idle.
                    0
                };
                // Private owners decide by what they earn; state businesses go on as in 2000.
                let mine = eco_part(private, land.put_back.unwrap_or(land.reinvest), ECO_ONE);
                let own = eco_part(state, land.reinvest, ECO_ONE);
                let pooled = (mine + own).clamp(0, room.max(0));
                flows.pooled += pooled;
                land.pool += pooled;
                let own = eco_part(pooled, own, (mine + own).max(1));
                land.treasury += state - own;
                flows.state_gains += state - own;
                share_gains(k, private - (pooled - own), &mut gains);
            }
            // Transfers follow the number of people out of work and out of age.
            let heads = pops.heads(&place.id);
            let gift = land.weekly_transfers(&place.id);
            land.treasury -= gift;
            flows.outlays += gift;
            flows.transfers += gift;
            let sent = land
                .arrived
                .min(eco_part(land.sent_home, land.share(&place.id), 1_000_000));
            land.arrived -= sent;
            let gift = match pops.help(&place.id, gift) {
                Some(rest) => {
                    land.treasury += rest;
                    sent
                }
                None => gift + sent,
            };
            let weight = |j: usize| heads[j] * if j == eco_job::IDLE { 4 } else { 1 };
            let all: i64 = (0..ECO_JOBS).map(weight).sum::<i64>().max(1);
            let mut left = gift;
            for j in 0..ECO_JOBS {
                let tax = eco_part(pay[j], land.taxes.wages, ECO_ONE);
                land.treasury += tax;
                flows.taxes += tax;
                flows.tax_wages += tax;
                let help = eco_part(gift, weight(j), all);
                left -= help;
                let sum = pay[j] - tax + gains[j] + help;
                if sum != 0 {
                    land.treasury += pops.receive(&place.id, j, sum);
                }
            }
            land.treasury += left;
        }
        // What no trade centre was there to earn goes to the state.
        for (code, l) in &mut self.lands {
            l.treasury += left_abroad
                .get(code)
                .copied()
                .unwrap_or(trades[code].earned);
        }
        for (code, l) in &mut self.lands {
            l.near = nears.remove(code).unwrap_or_default();
            l.abroad += week[code].near;
            l.age_stores();
        }
        // 6. Hiring, wages and prices for the next week.
        for place in &mut self.places {
            let land = &self.lands[&place.land];
            hire(place, pops, &land.subsidies, land.cost);
        }
        self.close_week(&floor, &where_sold, &abroad, &mut world, &week);
        self.world = Some(world);
        self.after_week(pops);
    }
    /// Small change goes to the tills, prices move and the figures of the week are kept.
    fn close_week(
        &mut self,
        floor: &Floor,
        sold_in: &[usize],
        abroad: &[Stand],
        world: &mut EcoMarket,
        week: &BTreeMap<String, EcoFlows>,
    ) {
        let step = |old: i64, target: i64| (old + (target - old) / 5).clamp(ECO_ONE / 4, 17_500);
        // Trade keeps its share of a market that grows or shrinks.
        let grown =
            |now: i64, before: i64| eco_part(now - before, ECO_ONE, before.max(1)).clamp(-100, 100);
        for l in self.lands.values_mut() {
            let i = self.markets.binary_search_by(|m| m.id.cmp(&l.market));
            let i = i.expect("a market");
            let (before, now) = (&self.markets[i], &floor.markets[i]);
            for g in 0..ECO_GOODS {
                let (more, made) = (
                    grown(now[g].buys, before.buys[g]),
                    grown(now[g].sells, before.sells[g]),
                );
                l.imports[g] += eco_part(l.imports[g], more, ECO_ONE);
                l.exports[g] += eco_part(l.exports[g], made, ECO_ONE);
            }
        }
        for (m, stands) in self.markets.iter_mut().zip(&floor.markets) {
            for (g, s) in stands.iter().enumerate() {
                m.till += s.paid - s.given;
                m.buys[g] = s.buys;
                m.sells[g] = s.sells;
                m.prices[g] = step(m.prices[g], s.target(g));
            }
        }
        for (g, s) in abroad.iter().enumerate() {
            world.till += s.paid - s.given;
            world.buys[g] = s.buys;
            world.sells[g] = s.sells;
            world.prices[g] = step(world.prices[g], s.target(g));
        }
        for ((place, stands), m) in self.places.iter_mut().zip(&floor.places).zip(sold_in) {
            self.markets[*m].till += stands.iter().map(|s| s.paid - s.given).sum::<i64>();
            for (slot, s) in stands.iter().enumerate() {
                place.local_buys[slot] = s.buys;
                place.local_sells[slot] = s.sells;
                let price = &mut place.local[slot];
                // Goods sold where they are made are not among the urgent ones.
                *price = step(*price, eco_price(s.buys, s.sells));
            }
        }
        for (code, l) in &mut self.lands {
            // The opening knows only some of the figures, so the averages start with week 1.
            l.flows
                .blend(week[code], if self.week <= 1 { 1 } else { 13 });
            l.last = week[code];
        }
    }
}
/// Note goods and money that pass between a country and its shared market. Local goods and building
/// work stay at home. Returns the money that counts.
fn near_trade(
    nears: &mut BTreeMap<String, Vec<i64>>,
    land: &str,
    good: usize,
    goods: i64,
    money: i64,
) -> i64 {
    match nears.get_mut(land) {
        Some(row) if good < ECO_GOODS && eco_table().local[good].is_none() => {
            row[good] += goods;
            money
        }
        _ => 0,
    }
}
/// What exporters ask abroad for a quantity: less where some buyers are out of reach.
fn claim_abroad(l: &EcoLand, price: i64, quantity: i64, good: usize) -> i64 {
    let all = eco_part(quantity, price, ECO_ONE);
    all - eco_part(all, l.border.cheaper_exports(good), ECO_ONE)
}
impl Trades {
    fn volume(&self) -> i64 {
        self.out.iter().chain(&self.come).sum()
    }
}
impl EcoLand {
    /// Goods that exporters send abroad in a week: all but what lies behind a closed road.
    pub fn ships(&self, good: usize) -> i64 {
        self.exports[good] * (1000 - self.border.stuck(good)) / 1000
    }
    /// Thousandths of the bill for a good that the state pays for homes.
    pub fn free(&self, good: usize) -> i64 {
        match eco_table().local[good] {
            Some(3) => self.free_health * self.pays / 1000,
            Some(4) => self.free_schooling * self.pays / 1000,
            _ => 0,
        }
    }
    pub fn duty(&self, good: usize) -> i64 {
        self.duties.get(&(good as u8)).copied().unwrap_or(0)
    }
    pub fn duty_out(&self, good: usize) -> i64 {
        self.duties_out.get(&(good as u8)).copied().unwrap_or(0)
    }
    /// Millionths of the country's people who live here.
    fn share(&self, place: &str) -> i64 {
        self.elders.get(place).copied().unwrap_or(0)
    }
    fn weekly_transfers(&self, place: &str) -> i64 {
        let share = self.share(place);
        eco_part(
            eco_part(self.flows.gdp, self.transfers, ECO_ONE) * self.pays / 1000,
            share,
            1_000_000,
        )
    }
    /// A state a few weeks behind with its bills still finds credit; after that it pays an ever
    /// smaller part, until that is what comes in.
    pub(super) fn plan_payments(&mut self) {
        let behind = eco_part(-self.treasury.min(0), 1000, self.flows.revenue().max(1));
        self.pays = (1000 - (behind - CREDIT_WEEKS * 1000) * UNPAID / 1000).clamp(PAID_LEAST, 1000);
    }
}
/// Split a wage bill over professions by posts and pay.
pub(super) fn share_wages(r: &EcoRecipe, wages: i64, pay: &mut [i64; ECO_JOBS]) {
    let jobs = &eco_table().jobs;
    let mut left = wages;
    let mut last = eco_job::LABOURER;
    for j in 0..ECO_JOBS {
        if r.posts[j] > 0 {
            let part = eco_part(wages, r.posts[j] * jobs[j].pay, (r.pay * 800).max(1));
            pay[j] += part;
            left -= part;
            last = j;
        }
    }
    pay[last] += left;
}
/// Split profits that are paid out among those who own such buildings.
pub(super) fn share_gains(k: &EcoKind, sum: i64, gains: &mut [i64; ECO_JOBS]) {
    use eco_job::{CAPITALIST, FARMER, LANDOWNER, MANAGER, SHOPKEEPER};
    let owners: [(usize, i64); 3] = match k.category.as_str() {
        "farm" => [(FARMER, 60), (LANDOWNER, 30), (CAPITALIST, 10)],
        "urban" | "transport" | "service" => [(SHOPKEEPER, 50), (CAPITALIST, 35), (MANAGER, 15)],
        _ => [(CAPITALIST, 70), (MANAGER, 20), (SHOPKEEPER, 10)],
    };
    let mut left = sum;
    for (j, part) in &owners[1..] {
        gains[*j] += sum * part / 100;
        left -= sum * part / 100;
    }
    gains[owners[0].0] += left;
}
/// Thousandths of an input that can be missing before output suffers.
const ECO_STRETCH: i64 = 50;

/// Every building says how many people it wants; the province sends who can come.
fn hire(
    place: &mut EcoPlace,
    pops: &mut dyn EcoPops,
    kept_up: &std::collections::BTreeSet<u8>,
    cost: i64,
) {
    let jobs = &eco_table().jobs;
    let mut wanted = [0; ECO_JOBS];
    let mut kept = [0; ECO_JOBS];
    let mut bill = [0; ECO_JOBS];
    let plans: Vec<i64> = place
        .buildings
        .iter()
        .map(|b| b.wanted_staff(kept_up.contains(&b.kind)))
        .collect();
    let post = |r: &EcoRecipe, j: usize, n: i64| eco_part(n, r.posts[j], r.all_posts);
    for (b, plan) in place.buildings.iter().zip(&plans) {
        if b.is_informal() {
            continue;
        }
        let r = b.recipe();
        for j in 0..ECO_JOBS {
            let n = post(r, j, *plan);
            wanted[j] += n;
            kept[j] += post(r, j, b.staff.min(*plan));
            bill[j] += eco_part(n, b.wage * jobs[j].pay, 800);
        }
    }
    let pay = std::array::from_fn(|j| bill[j] / wanted[j].max(1));
    wanted[eco_job::INFORMAL] = i64::MAX / 4;
    let filled = pops.staff(&place.id, &wanted, &pay);
    wanted[eco_job::INFORMAL] = 0;
    // Thousandths of the old staff that is still there, and of the new posts that are filled.
    let mut new = 1000;
    let mut there = [(1000, 1000); ECO_JOBS];
    for j in 0..ECO_JOBS {
        if wanted[j] == 0 {
            continue;
        }
        there[j] = (
            eco_part(filled[j], 1000, kept[j].max(1)).min(1000),
            eco_part(
                (filled[j] - kept[j]).max(0),
                1000,
                (wanted[j] - kept[j]).max(1),
            )
            .min(1000),
        );
        if wanted[j] > kept[j] {
            new = new.min(there[j].1);
        }
    }
    place.hands = new;
    let own = place
        .buildings
        .iter()
        .find(|b| b.is_informal())
        .map_or(0, |b| b.sales * 100 / b.staff.max(1));
    // What private employers of the province pay on average.
    let (sum, staff) = place
        .buildings
        .iter()
        .filter(|b| !b.is_informal() && !b.info().public())
        .fold((0, 0), |s, b| (s.0 + b.wage * b.staff, s.1 + b.staff));
    let usual = sum / staff.max(1);
    for (b, plan) in place.buildings.iter_mut().zip(&plans) {
        if b.is_informal() {
            b.staff = filled[eco_job::INFORMAL];
            continue;
        }
        let r = b.recipe();
        let (mut stay, mut come) = (1000, 1000);
        for j in 0..ECO_JOBS {
            if r.posts[j] > 0 {
                stay = stay.min(there[j].0);
                come = come.min(there[j].1);
            }
        }
        let keep = b.staff.min(*plan);
        b.staff = keep - keep * (1000 - stay) / 1000 + (plan - keep) * come / 1000;
        let due = b.capital_due(cost);
        b.set_wage(come, *plan > keep, own, usual, place.spare, due);
    }
}
impl EcoBuilding {
    /// Weekly dollars that the money in it should earn before its people get more.
    fn capital_due(&self, cost: i64) -> i64 {
        let worth = eco_part(self.level_cost(cost), self.size, 100);
        eco_part(worth, CAPITAL_DUE, ECO_ONE) / ECO_WEEKS
    }
    pub(super) fn reserve(&self) -> i64 {
        (self.sales - self.profit).max(1) * ECO_RESERVE_WEEKS
    }
    /// How many people it wants next week.
    fn wanted_staff(&self, kept_up: bool) -> i64 {
        let posts = self.posts();
        if self.info().public() {
            return posts;
        }
        let open = (posts - self.staff).max(0);
        let short_of_cash = self.cash < self.reserve() / 4;
        let staff = if kept_up {
            // The state pays the losses, so empty posts are filled again.
            self.staff + open / 5 + i64::from(open > 0)
        } else if self.profit < 0 && short_of_cash {
            // Losses with nothing left to pay them from.
            self.staff - self.staff / 40 - 1
        } else if self.profit >= 0 {
            self.staff + open / 5 + i64::from(open > 0)
        } else {
            self.staff
        };
        staff.clamp(0, posts)
    }
    /// Pay more when nobody comes, less when many wait or the money runs out. `come` is the part of
    /// the new posts that was filled, `own` what people earn on their own account.
    fn set_wage(&mut self, come: i64, hiring: bool, own: i64, usual: i64, spare: bool, due: i64) {
        let bill = self.wages();
        let step = if self.info().public() {
            // Officials are paid like others, or people leave.
            if (come < 300 && hiring) || self.wage < usual {
                2
            } else {
                0
            }
        } else if self.profit < 0 && self.cash < self.reserve() / 4 {
            -10
        } else if hiring && come < 400 && self.profit > due {
            // The more a business earns, the sooner it pays what it takes.
            ((self.profit - due) * 10 / bill.max(1)).clamp(3, 15)
        } else if !spare && self.profit > due * 5 / 4 {
            // Where everybody has work, people get their part of a good year.
            ((self.profit - due) * 5 / bill.max(1)).clamp(1, 3)
        } else if come == 1000 && self.profit < due / 2 {
            -2
        } else {
            0
        };
        // Below what people earn on their own account pay catches up within months, unless there is
        // no money for it.
        let floor = (own * 21 / 20).max(usual / 3);
        let step = if self.wage < floor && (self.profit > 0 || self.info().public()) {
            step.max(20)
        } else {
            step
        };
        // Cents matter where a week pays a few dollars.
        self.wage = (self.wage + self.wage * step / 1000 + step.signum()).max(1);
    }
}
