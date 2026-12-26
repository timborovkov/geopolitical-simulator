//! What keeps a country in balance with the world and with itself: trade that follows prices,
//! savings that move between countries, the exchange rate and the amount of money.
use super::*;

/// Weeks between two reviews of slow things.
pub const ECO_MONTH: u32 = 4;
/// Weeks between two years of published figures.
pub const ECO_YEAR: u32 = 52;
/// Weeks of spending that a Treasury likes to have in hand.
pub const ECO_TREASURY_WEEKS: i64 = 8;

impl EcoState {
    pub(super) fn after_week(&mut self, pops: &mut dyn EcoPops) {
        for p in &mut self.places {
            let l = self.lands.get_mut(&p.land).expect("a country");
            // Savers lend while builders have a use for it.
            if l.pool < l.invest * ECO_POOL_WEEKS * 3 / 2 {
                l.pool += pops.lend(&p.id);
            }
            p.spare = pops.spare(&p.id);
        }
        self.trade_week();
        self.lend_reserves();
        self.lend_week();
        self.build_week();
        self.count_centres();
        if self.week.is_multiple_of(ECO_MONTH) {
            self.close_month();
            self.price_month();
            self.fee_month();
            self.tax_month();
            self.office_month();
            self.money_month(pops);
            self.keep_figures();
        }
    }
    pub(super) fn count_centres(&mut self) {
        for l in self.lands.values_mut() {
            l.centres = 0;
            l.at_work = 0;
        }
        for p in &self.places {
            let l = self.lands.get_mut(&p.land).expect("a country");
            for b in &p.buildings {
                l.at_work += b.staff;
                if b.info().main == ECO_TRADE {
                    l.centres += b.staff;
                }
            }
        }
    }
    /// Merchants who lose money ask a little more, and those who earn well a little less. Where
    /// they cannot carry all that is wanted they ask more too, which pays for new trade centres.
    fn fee_month(&mut self) {
        let mut books: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
        for p in &self.places {
            for b in p.buildings.iter().filter(|b| b.info().main == ECO_TRADE) {
                let sum = books.entry(&p.land).or_default();
                sum.0 += b.sales;
                sum.1 += b.profit;
            }
        }
        for (code, l) in &mut self.lands {
            let (sales, profit) = books.get(code.as_str()).copied().unwrap_or_default();
            let step = (l.fee / 100).max(1);
            if l.crowded {
                l.fee += step * 3;
            } else if profit < 0 {
                l.fee += step;
            } else if profit * 20 > sales {
                l.fee -= step;
            }
            l.fee = l.fee.clamp(ECO_FEE / 2, ECO_FEE * 3);
        }
    }
    /// Dollars of goods that the merchants of each country can move in a week, in and out.
    pub fn trade_rooms(&self) -> BTreeMap<String, i64> {
        let mut rooms = BTreeMap::new();
        for p in &self.places {
            for b in p.buildings.iter().filter(|b| b.info().main == ECO_TRADE) {
                *rooms.entry(p.land.clone()).or_insert(0) += b.trade_room();
            }
        }
        rooms
    }
    /// Traders move goods towards the better price, a little every week.
    fn trade_week(&mut self) {
        let room = self.trade_rooms();
        let Some(world) = &self.world else { return };
        let goods = &eco_table().goods;
        for (code, l) in &mut self.lands {
            let room = room.get(code).copied().unwrap_or(0) * (1000 - l.border.blocked) / 1000;
            let home = &self.markets[self
                .markets
                .binary_search_by(|m| m.id.cmp(&l.market))
                .expect("a market")];
            // What pays badly gives way first when hands are short.
            let mut pays = vec![[true; 2]; goods.len()];
            for (g, info) in goods.iter().enumerate() {
                if !info.traded {
                    continue;
                }
                let inside = home.prices[g];
                // What the country itself used of it last week.
                let used = (home.buys[g] - l.exports[g]).max(0);
                let outside = eco_part(world.prices[g], l.rate, ECO_ONE);
                let landed = eco_part(
                    outside,
                    ECO_ONE + l.duty(g) + l.border.dearer_imports(g),
                    ECO_ONE,
                );
                let kept = ECO_ONE - l.border.cheaper_exports(g) - l.duty_out(g);
                let fetched = eco_part(outside, kept, ECO_ONE);
                let step = |quantity: &mut i64, gap: i64| {
                    let by = (gap / 8).clamp(-200, 500);
                    *quantity += eco_part(*quantity, by, ECO_ONE);
                    if gap > 1500 && *quantity < home.buys[g] / 2000 {
                        *quantity += home.buys[g] / 20_000 + 1;
                    }
                };
                let buying = eco_part(inside, ECO_ONE, landed.max(1)) - ECO_ONE;
                let selling = eco_part(fetched, ECO_ONE, inside.max(1)) - ECO_ONE;
                step(&mut l.imports[g], buying);
                // Nobody loads more ships while the last ones wait in port.
                let waiting = l.border.stuck(g) > 0;
                step(
                    &mut l.exports[g],
                    if waiting { selling.min(0) } else { selling },
                );
                // What finds no buyer at home is offered abroad where it fetches more: after a strike
                // or a lost customer the goods do not wait for the slow habit of trade.
                let unsold = home.sells[g] - home.buys[g];
                if selling > 500 && !waiting && l.market == *code && l.exports[g] > 0 {
                    l.exports[g] += unsold.max(0) / 4;
                }
                pays[g] = [buying > 1000, selling > 1000];
                // Nobody sells more abroad than the market has. A twentieth stays, unless people at
                // home need less: nearly all the nickel of Cuba and copper of Zambia leaves.
                let spare = (home.sells[g] * 95 / 100).max(home.sells[g] - used);
                l.exports[g] = l.exports[g].min(l.border.may_leave(g, home.sells[g]).min(spare));
            }
            // What the merchants have no hands for stays where it is. They choose what gives way, but
            // a blockade stops ships whatever they carry.
            if l.border.blocked > 0 {
                pays.fill([true; 2]);
            }
            let wish: i64 = l.exports.iter().chain(&l.imports).sum();
            l.crowded = wish * 100 > room * 102;
            for dear in [false, true] {
                let wish: i64 = l.exports.iter().chain(&l.imports).sum();
                let mut chosen: Vec<&mut i64> = l
                    .imports
                    .iter_mut()
                    .zip(&mut l.exports)
                    .zip(&pays)
                    .flat_map(|((i, e), p)| [(i, p[0]), (e, p[1])])
                    .filter(|(_, p)| *p == dear)
                    .map(|(q, _)| q)
                    .collect();
                let all: i64 = chosen.iter().map(|q| **q).sum();
                let over = eco_part(wish - room, ECO_ONE, all.max(1)).clamp(0, 1000);
                for q in &mut chosen {
                    **q -= eco_part(**q, over, ECO_ONE);
                }
            }
        }
    }
    /// Savings of surplus countries reach the pools of others; the exchange rate does the rest.
    fn lend_week(&mut self) {
        let wish = |l: &EcoLand| {
            // A pool that holds more than half a year of building looks for uses abroad.
            let idle = (l.pool - l.full_pool()).max(0);
            eco_part(l.flows.gdp, l.lending, 1_000_000) - idle / 26
        };
        let (mut give, mut take, mut sent) = (0, 0, 0);
        for l in self.lands.values() {
            let w = wish(l);
            if w < 0 {
                give += (-w).min(l.pool.max(0) / 2);
            } else {
                take += w;
            }
            sent += l.sent_home;
        }
        // What migrants send home does not wait for lenders; builders share what is left.
        let sent_all = give.min(sent);
        let sum = (give - sent_all).min(take);
        let (mut in_, mut out) = (0, 0);
        let mut borrowed = BTreeMap::new();
        for (code, l) in &mut self.lands {
            let w = wish(l);
            let moved = if w < 0 {
                let part = eco_part((-w).min(l.pool.max(0) / 2), sum + sent_all, give.max(1));
                out += part;
                -part
            } else {
                let part = eco_part(w, sum, take.max(1));
                in_ += part;
                part
            };
            let home = eco_part(l.sent_home, sent_all, sent.max(1));
            in_ += home;
            l.arrived += home;
            l.pool += moved;
            let moved = moved + home;
            l.abroad += moved;
            borrowed.insert(code.clone(), moved);
        }
        if let Some(w) = &mut self.world {
            w.till += out - in_;
        }
        self.note_gaps(&borrowed);
        self.rate_week();
    }
    /// The price of the basket that an ordinary home buys.
    fn price_month(&mut self) {
        let t = eco_table();
        let weights: Vec<(usize, i64)> = t
            .needs
            .iter()
            .flat_map(|n| {
                n.goods
                    .iter()
                    .map(|(g, w)| (*g, w * n.spend_at(2500) / 100_000))
            })
            .collect();
        let mut sums: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for p in &self.places {
            let l = &self.lands[&p.land];
            let m = &self.markets[self
                .markets
                .binary_search_by(|m| m.id.cmp(&l.market))
                .expect("a market")];
            let (mut cost, mut all) = (0, 0);
            for (g, w) in &weights {
                cost += w * t.local[*g].map_or(m.prices[*g], |s| p.local[s]);
                all += w;
            }
            let size = p.buildings.iter().map(|b| b.staff).sum::<i64>() / 1000 + 1;
            let s = sums.entry(p.land.clone()).or_default();
            s.0 += cost / all.max(1) * size;
            s.1 += size;
        }
        for (code, (cost, size)) in sums {
            self.lands.get_mut(&code).expect("a country").price_level = cost / size.max(1);
        }
    }
    /// Officials move the rates a little so that the Treasury keeps some weeks of spending.
    fn tax_month(&mut self) {
        for l in self.lands.values_mut().filter(|l| l.auto_taxes) {
            let aim = l.flows.outlays * ECO_TREASURY_WEEKS;
            let income = l.flows.revenue();
            let gap = l.flows.outlays - income + (aim - l.treasury) / 104;
            // A state in need moves faster than one with money to give away.
            let by = eco_part(gap, ECO_ONE, l.flows.taxes.max(1)).clamp(-200, 600) / 2;
            for rate in [
                &mut l.taxes.wages,
                &mut l.taxes.goods,
                &mut l.taxes.payroll,
                &mut l.taxes.dividends,
            ] {
                *rate = (*rate + eco_part(*rate, by, ECO_ONE) + by.signum()).clamp(100, 6000);
            }
        }
    }
    /// A government left to itself gives up posts when it is deep in debt, and adds some
    /// when it has far more than it needs.
    fn office_month(&mut self) {
        for p in &mut self.places {
            let l = &self.lands[&p.land];
            let aim = l.flows.outlays * ECO_TREASURY_WEEKS;
            let by = match l.treasury {
                _ if !l.auto_taxes => continue,
                t if t < -aim / 2 => -15,
                t if t > aim * 3 / 2 => 4,
                _ => continue,
            };
            for b in p.buildings.iter_mut().filter(|b| b.info().public()) {
                b.size = (b.size + eco_part(b.size, by, 1000)).max(1);
            }
        }
    }
    /// Money in all purses of each country.
    pub fn money_by_land(&self, pops: &dyn EcoPops) -> BTreeMap<String, i64> {
        let mut sums: BTreeMap<String, i64> = self
            .lands
            .iter()
            .map(|(c, l)| (c.clone(), l.treasury + l.pool + l.arrived))
            .collect();
        for p in &self.places {
            *sums.get_mut(&p.land).expect("a country") +=
                p.buildings.iter().map(|b| b.cash).sum::<i64>() + pops.saved(&p.id);
        }
        sums
    }
    /// The central bank keeps money in step with real output, so prices keep their level.
    fn money_month(&mut self, pops: &mut dyn EcoPops) {
        let money = self.money_by_land(pops);
        for (code, l) in &mut self.lands {
            // Easier when prices are below where the bank wants them, tighter when above.
            // A tight policy rate wants less money about, an easy one more.
            let lean = (ECO_ONE * 2 - l.price_level - i64::from(l.stance))
                .clamp(ECO_ONE / 2, ECO_ONE * 3 / 2);
            // A slump is no reason to take money away, which would only deepen it.
            l.usual_real += (l.flows.real - l.usual_real) / if l.usual_real == 0 { 1 } else { 26 };
            let output = l.flows.real.max(l.usual_real);
            let aim = eco_part(eco_part(output, l.money_weeks, 100), lean, ECO_ONE);
            let most = l.flows.gdp.max(0) * i64::from(ECO_MONTH) * 3 / 100;
            // What a Treasury saves beyond its reserve buys nothing, so it does not count as money
            // that goes round, and nobody takes it away.
            let spare = (l.treasury - l.flows.outlays * ECO_TREASURY_WEEKS).max(0);
            let new = ((aim - (money[code] - spare)) / 13).clamp(-most, most);
            // New money pays for the state where it needs any; otherwise banks lend it to
            // investors. Too much of it is taken back from them.
            let state = if spare > 0 { 0 } else { new.max(0) };
            let pool = (new - state).max(-l.pool.max(0) / 4);
            l.issued += state + pool;
            l.treasury += state;
            l.pool += pool;
            // Lopsided trade does not last for ever, but it lasts long: it shrinks by some 1% a year.
            l.lending -= l.lending / 1000;
        }
    }
}
