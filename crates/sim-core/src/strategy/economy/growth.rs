//! Where growth comes from. Output per worker rises only when somebody pays for better tools or a
//! better method, and each country keeps an account of what its output grew from.
use super::*;

/// Thousandths of the cost of the same output in new buildings that tools cost which research at
/// home has worked out already. Authored.
const WORKED_OUT: i64 = 700;
/// What investors expect at least, in ten-thousandths a year. Authored.
pub(super) const HURDLE: i64 = 200;
/// Thousandths of a building's worth that a second line or a step of automation costs. Authored.
const REFIT: i64 = 250;
/// Extra return, in ten-thousandths a year, that lenders ask of the poorest countries. Authored.
const DISTRUST: i64 = 200;
/// Thousandths of the wages saved by better tools that owners expect to keep. Authored.
const BEFORE_PAY: i64 = 250;
/// Thousandths by which a new machine beats the worn-out one it replaces, where all that the leaders
/// know can be copied. Authored.
const NEWER: i64 = 150;
const QUARTER: u32 = 12;
/// What owners ask of a building a year after wear, in ten-thousandths of its cost.
const ASKED: i64 = 350;
/// Years that the account goes back.
const KEPT: usize = 40;

/// What output grew from in one year, in hundredths of a percent of the output before it.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoGrowthYear {
    pub all: i32,
    /// More people at work.
    pub people: i32,
    /// More buildings, beyond what the new workers alone would have needed.
    pub capacity: i32,
    /// Better tools and methods that owners paid for.
    pub methods: i32,
    /// The rest: how full buildings are, what they lack, prices of public work, harvests.
    pub usage: i32,
}
/// The account of the running year, in weekly dollars at base prices, and the years before.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoGrowth {
    real: i64,
    workers: i64,
    capacity: i64,
    methods: i64,
    pub years: Vec<EcoGrowthYear>,
}
impl EcoGrowth {
    fn close(&mut self, real: i64, workers: i64) {
        if self.real > 0 {
            let part = |v: i64| eco_part(v, ECO_ONE, self.real) as i32;
            let all = part(real - self.real);
            let people = eco_part(workers - self.workers, ECO_ONE, self.workers.max(1)) as i32;
            let (built, methods) = (part(self.capacity), part(self.methods));
            self.years.push(EcoGrowthYear {
                all,
                people,
                capacity: built - people,
                methods,
                usage: all - built - methods,
            });
            if self.years.len() > KEPT {
                self.years.remove(0);
            }
        }
        (self.real, self.workers) = (real, workers);
        (self.capacity, self.methods) = (0, 0);
    }
}
impl EcoBuilding {
    /// Weekly value added at base prices when every post is filled and everything is sold.
    fn potential(&self) -> i64 {
        let r = self.recipe();
        let full = if self.info().public() {
            eco_part(r.pay * ECO_WEEKS, self.wage, 100) / ECO_WEEKS
        } else {
            eco_part(r.added.max(0), self.skill, ECO_ONE * ECO_WEEKS)
        };
        eco_part(full, self.size, 100)
    }
    /// Weekly dollars that owners expect to keep of a doubling of output per worker: profit
    /// doubles, but pay follows within a few years, so they count only a part of it.
    fn kept(&self) -> i64 {
        (self.profit + self.wages() * BEFORE_PAY / 1000).max(0)
    }
    /// Change something about a building and enter what that adds to the account of the country.
    pub(super) fn grow(
        &mut self,
        account: &mut EcoGrowth,
        tools: bool,
        change: impl FnOnce(&mut Self),
    ) {
        let before = self.potential();
        change(self);
        let more = self.potential() - before;
        if tools {
            account.methods += more;
        } else {
            account.capacity += more;
        }
    }
}
impl EcoLand {
    /// Thousandths of what the leaders know that a business can simply copy. It must lie behind
    /// them, see their goods and machines through trade, and have people who can read a manual.
    pub fn copies(&self, schooling: i64) -> i64 {
        let trade = eco_part(self.flows.imports, 1000, self.flows.gdp.max(1));
        let ways = 400 + trade.clamp(0, 300) + schooling.clamp(0, 1000) * 3 / 10;
        self.behind() * ways / 1000
    }
    /// Thousandths of the cost of new capacity that the same gain in output per worker costs. Who
    /// is far behind copies what others have; who leads has to find out. Whoever makes far more
    /// than the best method promises pays dearly for every further step.
    pub fn tools_cost(&self, place: &EcoPlace, b: &EcoBuilding) -> i64 {
        let lead = 3000 - 2 * self.copies(place.schooling);
        let over = eco_part(b.skill, 1000, ECO_ONE * 3 / 2).clamp(1000, 5000);
        eco_part(lead, over * over, 1_000_000)
    }
    /// Millionths of better output that research has worked out and this building has not taken up.
    pub fn untried(&self, b: &EcoBuilding) -> i64 {
        (self.offers.get(&b.kind).copied().unwrap_or(0) - b.taken).max(0)
    }
    /// The gain in output per worker, in millionths, that `points` buy, and the points it takes.
    pub(super) fn tools_for(&self, place: &EcoPlace, b: &EcoBuilding, points: i64) -> (i64, i64) {
        const MOST: i64 = 60_000;
        let worth = eco_part(b.level_cost(self.cost), b.size, 100).max(1);
        let known = eco_part(worth, WORKED_OUT, 1000).max(1);
        let new = eco_part(worth, self.tools_cost(place, b), 1000).max(1);
        let ready = self.untried(b).min(MOST);
        let first = eco_part(points, 1_000_000, known).min(ready);
        let spent = eco_part(known, first, 1_000_000);
        let more = eco_part((points - spent).max(0), 1_000_000, new).min(MOST - first);
        let gain = (first + more).max(1);
        (gain, (spent + eco_part(new, more, 1_000_000)).max(1))
    }
    /// Yearly return on better tools, in ten-thousandths of their cost: the same people make more.
    pub(super) fn tools_yield(&self, place: &EcoPlace, b: &EcoBuilding) -> i64 {
        let worth = eco_part(b.level_cost(self.cost), b.size, 100).max(1);
        let cost = if self.untried(b) > 5_000 {
            WORKED_OUT
        } else {
            self.tools_cost(place, b)
        };
        eco_part(
            b.kept() * ECO_WEEKS,
            ECO_ONE,
            eco_part(worth, cost, 1000).max(1),
        )
    }
}
impl EcoLand {
    /// Habits of 2000 fade: each month homes move a two-hundred-and-fortieth of the way to what
    /// people of their wealth buy elsewhere.
    fn fade_habits(&mut self) {
        for v in self.habits.iter_mut().chain(&mut self.tastes) {
            *v += (1000 - *v) / 240;
        }
    }
}
impl EcoState {
    /// Once a month: private owners come to put back what lets their buildings grow with the
    /// number of people at work, and more where buildings earn more than they ask. What lenders
    /// abroad bring or take counts as well. It takes them years to change a habit.
    pub(super) fn put_back(&mut self) {
        let mut books: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for p in &self.places {
            let cost = self.lands[&p.land].cost;
            let sums = books.entry(p.land.clone()).or_default();
            for b in &p.buildings {
                if !b.info().public() && !b.is_informal() {
                    sums.0 += b.profit * ECO_WEEKS;
                    sums.1 += eco_part(b.level_cost(cost), b.size, 100);
                }
            }
        }
        for (code, l) in &mut self.lands {
            let (Some((profit, worth)), Some(year)) = (books.get(code), l.growth.years.last())
            else {
                continue;
            };
            let earns = eco_part(*profit, ECO_ONE, (*worth).max(1));
            let grow =
                i64::from(year.people.clamp(0, 400)) + (earns - ASKED).clamp(-1000, 3000) / 3;
            let wish = eco_part(*worth, grow, ECO_ONE) / ECO_WEEKS
                - eco_part(l.flows.gdp, l.lending, 1_000_000);
            let after = l.flows.dividends - l.flows.tax_dividends();
            let aim = eco_part(wish, ECO_ONE, after.max(1)).clamp(200, 8500);
            let now = l.put_back.unwrap_or(l.reinvest);
            l.put_back = Some(now + (aim - now) / 60);
        }
    }
    /// Once a month: savings move towards the countries where businesses that sell to the whole
    /// market earn more. Poor countries must offer more, because lenders trust them less.
    pub(super) fn follow_returns(&mut self) {
        let mut books: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for p in &self.places {
            let cost = self.lands[&p.land].cost;
            let sums = books.entry(p.land.clone()).or_default();
            for b in &p.buildings {
                if b.info().needs_roads() && !b.info().public() && !b.is_informal() {
                    sums.0 += b.profit * ECO_WEEKS;
                    sums.1 += eco_part(b.level_cost(cost), b.size, 100);
                }
            }
        }
        let (profit, worth) = books.values().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        let world = eco_part(profit, ECO_ONE, worth.max(1));
        for (code, l) in &mut self.lands {
            let Some((profit, worth)) = books.get(code) else {
                continue;
            };
            let home = eco_part(*profit, ECO_ONE, (*worth).max(1));
            let better = home - world - l.behind() * DISTRUST / 1000;
            l.lending = (l.lending + better.clamp(-500, 500) * 2).clamp(-300_000, 60_000);
        }
    }
    /// A government left to itself does not hoard: what it has beyond half as much again as its
    /// reserve is lent to investors over half a year.
    pub(super) fn lend_reserves(&mut self) {
        for l in self.lands.values_mut().filter(|l| l.auto_taxes) {
            let aim = l.flows.outlays * ECO_TREASURY_WEEKS * 3 / 2;
            let lent = (l.treasury - aim).max(0) / 26;
            l.treasury -= lent;
            l.pool += lent;
        }
    }
    pub(super) fn fade_habits(&mut self) {
        self.lands.values_mut().for_each(EcoLand::fade_habits);
    }
    /// Every quarter a part of all machines is worn out and replaced, which owners pay for as wear.
    /// The new one is of today's kind: it has what research worked out since, and in a country
    /// behind the leaders a part of what others use already.
    pub(super) fn replace_worn(&mut self) {
        if !self.week.is_multiple_of(QUARTER) {
            return;
        }
        for p in &mut self.places {
            let land = self.lands.get_mut(&p.land).expect("a country");
            let newer = land.copies(p.schooling) * NEWER;
            for b in &mut p.buildings {
                if b.info().public() || b.is_informal() || b.posts() == 0 {
                    continue;
                }
                let years = ECO_WEEKS * b.info().life * b.posts();
                let part = |v: i64| eco_part(v, i64::from(QUARTER) * b.staff.min(b.posts()), years);
                let over = eco_part(b.skill, 1000, ECO_ONE * 3 / 2).clamp(1000, 5000);
                let known = part(land.untried(b));
                let gain = known + eco_part(part(newer), 1_000_000, over * over);
                b.taken += known;
                b.grow(&mut land.growth, true, |b| {
                    b.skill += eco_part(b.skill, gain, 1_000_000);
                });
            }
        }
    }
    /// Once a year the account of growth is closed and the next one opened.
    pub(super) fn close_accounts(&mut self) {
        if self.week % ECO_YEAR != 12 {
            return;
        }
        for l in self.lands.values_mut() {
            let (real, workers) = (l.flows.real, l.at_work);
            l.growth.close(real, workers);
        }
    }
    /// Dollars that another method costs at today's price of building.
    pub fn refit_cost(&self, place: &EcoPlace, b: &EcoBuilding) -> i64 {
        let points = self.refit(place, b, b.method, true).points;
        eco_part(points, self.price_in(place, ECO_POINTS), ECO_ONE)
    }
    /// The site that gives a building another method.
    pub(super) fn refit(
        &self,
        place: &EcoPlace,
        b: &EcoBuilding,
        method: [u8; 3],
        ordered: bool,
    ) -> EcoProject {
        let worth = eco_part(b.level_cost(self.lands[&place.land].cost), b.size, 100);
        EcoProject {
            id: 0,
            place: place.id.clone(),
            kind: b.kind,
            size: 1,
            renews: true,
            method: Some(method),
            points: eco_part(worth, REFIT, 1000).max(1),
            done: 0,
            pace: 0,
            private: !ordered,
            ordered,
        }
    }
    pub(super) fn queue_refits(&mut self, refits: Vec<EcoProject>) {
        for mut q in refits {
            self.next_project += 1;
            q.id = self.next_project;
            let code = self.place(&q.place).expect("a place").land.clone();
            self.lands.get_mut(&code).expect("a country").queue.push(q);
        }
    }
    /// Whether a building waits for another method already.
    pub(super) fn refits(&self, place: &EcoPlace, kind: u8) -> bool {
        let queue = &self.lands[&place.land].queue;
        queue
            .iter()
            .any(|q| q.method.is_some() && q.kind == kind && q.place == place.id)
    }
}
