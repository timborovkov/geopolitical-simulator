//! Pops: the people of a community by profession, with wealth and money of their own.
//!
//! The economy hires and pays them and sells to them through [`EcoPops`]. It sees the sums
//! of a province; who within it is hired, paid or poor is decided here. Money is whole
//! dollars of 2000, and nothing here makes or loses any. Rates, limits and weights by need
//! are AUTHORED GAME VALUES.
use super::opening::{balance, income_living, openness};
use super::*;
use eco_job::{
    ACADEMIC, BOUND, CAPITALIST, CIVIL, CLERGY, CLERK, ENGINEER, FARMER, IDLE, INFORMAL, LABOURER,
    LANDOWNER, MANAGER, OFFICER, OPERATOR, SHOPKEEPER, SOLDIER,
};
use std::sync::OnceLock;

/// One profession within a community. Children and the old live on what it earns.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(from = "TradeRow", into = "TradeRow")]
pub struct PopTrade {
    /// Position in the list of professions.
    pub job: u8,
    pub workers: u32,
    /// Hundredths of a wealth level, 0 to 9900, and the level they think they are owed.
    pub wealth: u16,
    pub hopes: u16,
    pub savings: i64,
    /// Weekly income after tax, smoothed over a quarter.
    pub income: i64,
    /// Received since the last plan.
    pub got: i64,
    /// Planned spending of this week; nothing outside the step of the economy.
    planned: i64,
}
/// The last two of the wealths and of the sums are kept as differences, which are short.
type TradeRow = (u8, u32, u16, i32, i64, i64, i64);
impl From<TradeRow> for PopTrade {
    fn from((job, workers, wealth, hopes, savings, income, got): TradeRow) -> Self {
        Self {
            job,
            workers,
            wealth,
            hopes: (i32::from(wealth) + hopes).clamp(0, 9900) as u16,
            savings,
            income,
            got: income + got,
            planned: 0,
        }
    }
}
impl From<PopTrade> for TradeRow {
    fn from(t: PopTrade) -> Self {
        (
            t.job,
            t.workers,
            t.wealth,
            i32::from(t.hopes) - i32::from(t.wealth),
            t.savings,
            t.income,
            t.got - t.income,
        )
    }
}
/// What a province knows of the economy it is part of.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlaceMarket {
    /// Thousandths of the workforce between two jobs even in good times.
    pub resting: i32,
    /// Thousandths of the labourers who work on farms, and in mines, plants and building.
    pub field: i32,
    pub works: i32,
    /// Millionths of the workforce on farms when the last month was counted.
    #[serde(default)]
    pub farm: i32,
    /// Millionths of the province in towns beyond the full thousandths of its share, kept so
    /// that a slow move into town adds up month by month.
    #[serde(default)]
    pub near_town: i32,
    /// Millionths of the workforce who lived off a plot of their own at the start, and
    /// thousandths of those outside the economy who now sell and serve in the street.
    #[serde(default)]
    pub plots: i32,
    #[serde(default)]
    pub street: i32,
}
simple_enum!(
    /// What people can buy follows from wealth alone, see [`WealthClass::of`]; the class they
    /// belong to follows from their own country, see [`WealthClass::at_home`].
    WealthClass {
        Lower => "Lower class", Middle => "Middle class", Upper => "Upper class",
    }
);
pub const WEALTH_CLASSES: usize = WealthClass::ALL.len();
impl WealthClass {
    /// Lowest wealth level at which people buy as the middle and as the upper class.
    pub const FROM: [i64; 2] = [25, 55];
    /// How people of this wealth buy, on one scale for the world; hundredths of a level.
    pub fn of(wealth: i64) -> Self {
        if wealth < Self::FROM[0] * 100 {
            Self::Lower
        } else if wealth < Self::FROM[1] * 100 {
            Self::Middle
        } else {
            Self::Upper
        }
    }
}

/// Weeks of income a home likes to keep.
const KEPT_WEEKS: i64 = ECO_SAVED_WEEKS;
/// The most capitalists and landowners there can be, in thousandths of the workforce.
const MOST_OWNERS: [i64; 2] = [25, 10];
/// An owner lives on as much as this many workers earn.
const OWNER_SHARE: i64 = 6;
/// Wealth levels between which spending is interpolated.
const KNOTS: [i64; 9] = [0, 500, 1000, 2000, 3500, 5000, 6500, 9000, 9900];

/// The display group of a profession; labourers are spread over farms, industry and services.
fn group(job: usize) -> PopJob {
    match job {
        CAPITALIST | LANDOWNER | SHOPKEEPER => PopJob::Owner,
        MANAGER | ENGINEER | ACADEMIC | CLERGY => PopJob::Professional,
        CIVIL | OFFICER | SOLDIER => PopJob::Public,
        OPERATOR => PopJob::Industry,
        FARMER | INFORMAL => PopJob::Farm,
        BOUND => PopJob::Bound,
        IDLE => PopJob::Idle,
        CLERK | LABOURER => PopJob::Service,
        _ => PopJob::Service,
    }
}
/// Pay by papers in thousandths of what citizens get for the same work.
pub(super) fn paid(papers: PopPapers) -> i64 {
    match papers {
        PopPapers::Citizen => 1000,
        PopPapers::Resident => 900,
        PopPapers::Refugee => 800,
        PopPapers::Without => 700,
    }
}
/// Thousandths of the applicants of a community who fit a post.
fn fitness(c: &Community, job: usize) -> i64 {
    let asked = eco_table().jobs[job].schooling;
    let taught = if asked > 0 {
        (i64::from(c.schooling) * 1500 / asked).clamp(100, 1000)
    } else {
        1000
    };
    taught * openness(c.papers)[group(job) as usize].min(100) / 100
}
/// Thousandths of a dollar a year that one person spends on each need at each knot.
fn spending() -> &'static [[i64; ECO_NEEDS]; KNOTS.len()] {
    static ROWS: OnceLock<[[i64; ECO_NEEDS]; KNOTS.len()]> = OnceLock::new();
    ROWS.get_or_init(|| KNOTS.map(|w| std::array::from_fn(|n| eco_table().needs[n].spend_at(w))))
}
/// Where a wealth lies between two knots: the upper one, and the way there.
fn knot(wealth: i64) -> (usize, i64, i64) {
    let k = (1..KNOTS.len() - 1)
        .find(|k| wealth < KNOTS[*k])
        .unwrap_or(KNOTS.len() - 1);
    (k, wealth - KNOTS[k - 1], KNOTS[k] - KNOTS[k - 1])
}
fn between(row: &[i64; KNOTS.len()], wealth: i64) -> i64 {
    let (k, at, of) = knot(wealth);
    row[k - 1] + (row[k] - row[k - 1]) * at / of
}
/// The wealth at which a head spends so much.
fn wealth_for(row: &[i64; KNOTS.len()], spent: i64) -> i64 {
    let k = (1..KNOTS.len() - 1)
        .find(|k| spent < row[*k])
        .unwrap_or(KNOTS.len() - 1);
    let step = (row[k] - row[k - 1]).max(1);
    (KNOTS[k - 1] + eco_part((spent - row[k - 1]).max(0), KNOTS[k] - KNOTS[k - 1], step)).min(9900)
}
/// Dollars of 2000 a head and year, in thousandths, that a wealth level stands for.
pub fn wealth_spending(wealth: i64) -> i64 {
    static ROW: OnceLock<[i64; KNOTS.len()]> = OnceLock::new();
    let row = ROW.get_or_init(|| spending().map(|r| r.iter().sum()));
    between(row, wealth.clamp(0, 9900))
}
/// How well somebody lives at a wealth, on the scale of [`Community::living`].
fn living_at(wealth: i64) -> i64 {
    // Two thirds of an income are spent, and a dollar of 2021 buys two thirds of one of 2000.
    income_living(wealth_spending(wealth) * 23 / 10_000).into()
}

/// The prices of a place and what they mean for homes.
pub(super) struct Shop<'a> {
    costs: &'a [i64; ECO_NEEDS],
    /// Cost of living at each knot of wealth.
    level: [i64; KNOTS.len()],
    wants: &'a [i32],
    /// Hundredths of a dollar's worth that a dollar buys here.
    power: i64,
    /// Thousandths of the usual need for heating, and of the people who live in towns.
    cold: i64,
    towns: i64,
}
/// The basket of one community at each knot of wealth.
pub(super) struct Basket {
    wanted: [[i64; ECO_NEEDS]; KNOTS.len()],
    cost: [i64; KNOTS.len()],
}
impl<'a> Shop<'a> {
    pub(super) fn new(
        costs: &'a [i64; ECO_NEEDS],
        book: Option<&'a CountryPeople>,
        id: &str,
        towns: i32,
    ) -> Self {
        let north = i64::from(province_place(id)[1].abs());
        Self {
            costs,
            level: spending()
                .map(|r| r.iter().zip(costs).map(|(v, c)| v * c).sum::<i64>() / ECO_ONE),
            wants: book.map_or(&[], |b| &b.wants),
            power: book.map_or(100, |b| i64::from(b.power.max(10))),
            cold: 500 + north.min(650) * 5 / 4,
            towns: towns.into(),
        }
    }
    /// Thousandths of the usual spending on each need. Need numbers are those of the table.
    fn leaning(&self, c: &Community) -> [i64; ECO_NEEDS] {
        let all = c.count().max(1);
        let bands = c.bands();
        let (young, old) = (bands[0] * 1000 / all, bands[2] * 1000 / all);
        let t = self.towns;
        std::array::from_fn(|n| {
            let by = match n {
                // Farms feed themselves in part, and wood is gathered.
                0 => 1100 - t / 5,
                1 => self.cold * (1000 + old) / 1000,
                3 => 700 + t / 2,
                5 | 14 => 750 + t * 2 / 5,
                6 => (900 + t / 5) * (1000 - old / 2) / 1000,
                8 => 600 + old * 5,
                9 => 300 + young * 5 / 2,
                _ => 1000,
            };
            by * self.wants.get(n).map_or(1000, |w| i64::from(*w)) / 1000
        })
    }
    pub(super) fn basket(&self, c: &Community) -> Basket {
        let lean = self.leaning(c);
        let wanted = spending().map(|r| std::array::from_fn(|n| r[n] * lean[n] / 1000));
        let cost = wanted.map(|r: [i64; ECO_NEEDS]| {
            r.iter().zip(self.costs).map(|(v, c)| v * c).sum::<i64>() / ECO_ONE
        });
        Basket { wanted, cost }
    }
    /// What a pop of so many heads would spend with these means a week, and the wealth it
    /// lives at.
    pub(super) fn afford(&self, means: i64, heads: i64) -> (i64, i64) {
        let each = eco_part(means.max(0), 1000 * ECO_WEEKS, heads.max(1));
        let real = eco_part(each, self.power, 100);
        // The very rich cannot spend all they have.
        let most = eco_part(self.level[KNOTS.len() - 1], 100, self.power);
        let bill = eco_part(each.min(most), heads, 1000 * ECO_WEEKS);
        (bill, wealth_for(&self.level, real))
    }
}
impl Basket {
    /// Cost of living at a wealth.
    fn cost_at(&self, wealth: i64) -> i64 {
        let (k, at, of) = knot(wealth.max(50));
        (self.cost[k - 1] + (self.cost[k] - self.cost[k - 1]) * at / of).max(1)
    }
    /// Orders by buying class. The best paid of a profession buy as the upper class although
    /// the others do not; together they spend the same bill.
    pub(super) fn order_by_class(&self, bill: i64, wealth: i64, orders: &mut EcoClassOrders) {
        let from = WealthClass::FROM[1] * 100;
        let line = eco_part(self.cost_at(from), 100, self.cost_at(wealth));
        let rich = eco_part(bill, strata::above(line).1, 10_000);
        if rich > 0 {
            let upper = &mut orders[WealthClass::Upper as usize];
            self.order(rich, wealth.max(from), upper);
        }
        let rest = wealth.min(from - 1);
        self.order(
            bill - rich,
            rest,
            &mut orders[WealthClass::of(rest) as usize],
        );
    }
    /// Add what a bill buys at a wealth to a list of orders at base prices.
    pub(super) fn order(&self, bill: i64, wealth: i64, orders: &mut [i64; ECO_NEEDS]) {
        let (k, at, of) = knot(wealth.max(50));
        let mix = |a: i64, b: i64| a + (b - a) * at / of;
        let cost = mix(self.cost[k - 1], self.cost[k]).max(1);
        for (n, o) in orders.iter_mut().enumerate() {
            let v = mix(self.wanted[k - 1][n], self.wanted[k][n]);
            *o += eco_part(bill, v, cost);
        }
    }
}

impl PopTrade {
    fn new(job: usize, workers: i64) -> Self {
        Self {
            job: job as u8,
            workers: workers as u32,
            ..Self::default()
        }
    }
    pub(super) fn heads(&self) -> i64 {
        i64::from(self.workers)
    }
    /// Take workers out with their part of the money.
    fn part(&mut self, n: i64) -> Self {
        let all = self.heads();
        let of = |v: &mut i64| {
            let moved = if n >= all { *v } else { eco_part(*v, n, all) };
            *v -= moved;
            moved
        };
        let out = Self {
            workers: n as u32,
            savings: of(&mut self.savings),
            income: of(&mut self.income),
            got: of(&mut self.got),
            planned: of(&mut self.planned),
            ..*self
        };
        self.workers -= n as u32;
        out
    }
    fn join(&mut self, o: Self) {
        let (a, b) = (self.heads(), o.heads());
        if a + b > 0 {
            let mean = |x: u16, y: u16| {
                ((i64::from(x) * a + i64::from(y) * b + (a + b) / 2) / (a + b)) as u16
            };
            self.wealth = mean(self.wealth, o.wealth);
            self.hopes = mean(self.hopes, o.hopes);
        }
        self.workers += o.workers;
        self.savings += o.savings;
        self.income += o.income;
        self.got += o.got;
        self.planned += o.planned;
    }
    /// What the pop can spend this week. Savings above or below what it likes to hold are
    /// worked off over a year.
    pub(super) fn means(&self) -> i64 {
        self.income + (self.savings - self.income * KEPT_WEEKS) / 52
    }
    fn empty(&self) -> bool {
        self.workers == 0 && self.savings == 0 && self.got == 0 && self.planned == 0
    }
}
impl Community {
    pub fn trade(&self, job: usize) -> Option<&PopTrade> {
        self.trades.iter().find(|t| usize::from(t.job) == job)
    }
    pub(super) fn at_trade(&self, job: usize) -> i64 {
        self.trade(job).map_or(0, PopTrade::heads)
    }
    pub(super) fn add_trade(&mut self, t: PopTrade) {
        match self.trades.binary_search_by_key(&t.job, |x| x.job) {
            Ok(i) => self.trades[i].join(t),
            Err(i) => self.trades.insert(i, t),
        }
    }
    /// People change their profession; they take their savings and habits along.
    fn change_trade(&mut self, from: usize, to: usize, n: i64) -> i64 {
        let Ok(i) = self
            .trades
            .binary_search_by_key(&from, |t| usize::from(t.job))
        else {
            return 0;
        };
        let n = n.min(self.trades[i].heads());
        if n <= 0 || from == to {
            return 0;
        }
        let mut moved = self.trades[i].part(n);
        if self.trades[i].empty() {
            self.trades.remove(i);
        }
        moved.job = to as u8;
        self.add_trade(moved);
        n
    }
    /// The pops of another community join those of the same profession.
    pub(super) fn join_trades(&mut self, o: &Self) {
        for t in &o.trades {
            self.add_trade(*t);
        }
    }
    /// Take people of working age out, those without work first, with their part of the
    /// money. They have to look for work wherever they go.
    pub(super) fn leave_trades(&mut self, n: i64) -> Vec<PopTrade> {
        let mut out = PopTrade::new(IDLE, 0);
        let first = self.at_trade(IDLE).min(n / 2);
        let mut held: Vec<i64> = self.trades.iter().map(PopTrade::heads).collect();
        for (t, v) in self.trades.iter().zip(&mut held) {
            if usize::from(t.job) == IDLE {
                *v -= first;
            }
        }
        let taken = labour::take_from(n - first, &held);
        for (t, mut v) in self.trades.iter_mut().zip(taken) {
            if usize::from(t.job) == IDLE {
                v += first;
            }
            if v > 0 {
                out.join(t.part(v));
            }
        }
        self.trades.retain(|t| !t.empty());
        if out.empty() { vec![] } else { vec![out] }
    }
    /// Fit the pops to the number of people who can work. Whoever is new looks for work;
    /// whoever dies or grows old leaves the savings to the same pop.
    pub(super) fn resize_trades(&mut self, able: i64) {
        let now: i64 = self.trades.iter().map(PopTrade::heads).sum();
        if able >= now {
            if able > now {
                let mut t = PopTrade::new(IDLE, able - now);
                // The young know the wealth of the home they come from.
                (t.wealth, t.hopes) = self.mean_wealth();
                self.add_trade(t);
            }
            return;
        }
        let held: Vec<i64> = self.trades.iter().map(PopTrade::heads).collect();
        let mut orphan = PopTrade::default();
        for (t, n) in self
            .trades
            .iter_mut()
            .zip(labour::take_from(now - able, &held))
        {
            t.workers -= n as u32;
            if t.workers == 0 {
                orphan.join(*t);
            }
        }
        self.trades.retain(|t| t.workers > 0);
        self.inherit(orphan);
    }
    fn inherit(&mut self, mut orphan: PopTrade) {
        // The last of a pop leaves its money to the largest one that is left.
        if let Some(t) = self.trades.iter_mut().max_by_key(|t| t.workers) {
            t.join(orphan);
        } else if !orphan.empty() {
            orphan.job = IDLE as u8;
            self.trades.push(orphan);
        }
    }
    /// Weight of a community among those who fall in a war.
    pub(super) fn called_up(&self) -> i64 {
        let young: i64 = self.ages[4..8].iter().map(|v| i64::from(*v)).sum();
        young / 50 + self.at_trade(SOLDIER) + self.at_trade(OFFICER)
    }
    /// Take out so many killed soldiers. Returns how many there were to take.
    pub(super) fn lose_soldiers(&mut self, dead: i64, followed: bool) -> i64 {
        let young: Vec<i64> = self.ages[4..8].iter().map(|v| i64::from(*v)).collect();
        let taken = labour::take_from(dead, &young);
        for (a, n) in self.ages[4..8].iter_mut().zip(&taken) {
            *a -= *n as u32;
        }
        let dead: i64 = taken.iter().sum();
        let labour = self.labour();
        let left = labour - dead.min(labour);
        if followed {
            let mut open = dead;
            let mut orphan = PopTrade::default();
            for job in [SOLDIER, OFFICER] {
                if let Some(t) = self.trades.iter_mut().find(|t| usize::from(t.job) == job) {
                    let n = open.min(t.heads());
                    t.workers -= n as u32;
                    open -= n;
                    if t.workers == 0 {
                        orphan.join(std::mem::replace(t, PopTrade::new(job, 0)));
                    }
                }
            }
            self.trades.retain(|t| !t.empty());
            self.inherit(orphan);
            self.resize_trades(left);
        }
        let public = PopJob::Public as usize;
        let serving = (self.work[public] as i64).min(labour - left);
        self.work[public] -= serving as u32;
        let held: Vec<i64> = self.work.iter().map(|v| i64::from(*v)).collect();
        let rest = labour::take_from(labour - left - serving, &held);
        for (v, n) in self.work.iter_mut().zip(rest) {
            *v -= n as u32;
        }
        dead
    }
    fn mean_wealth(&self) -> (u16, u16) {
        let all: i64 = self.trades.iter().map(PopTrade::heads).sum::<i64>().max(1);
        let mean = |of: fn(&PopTrade) -> u16| {
            let sum: i64 = self
                .trades
                .iter()
                .map(|t| t.heads() * i64::from(of(t)))
                .sum();
            (sum / all) as u16
        };
        (mean(|t| t.wealth), mean(|t| t.hopes))
    }
    /// How well the pops of a community live, on the scale of [`Self::living`].
    pub(super) fn wealth_living(&self) -> i32 {
        let all: i64 = self.trades.iter().map(PopTrade::heads).sum();
        let sum: i64 = self
            .trades
            .iter()
            .map(|t| t.heads() * living_at(t.wealth.into()))
            .sum();
        (sum / all.max(1)) as i32
    }
    /// Expected wealth follows the real one, faster upwards than down. Returns the living
    /// people think they are owed.
    pub(super) fn trades_month(&mut self) -> i32 {
        let (mut sum, mut all) = (0, 0);
        for t in &mut self.trades {
            let (now, owed) = (i64::from(t.wealth), i64::from(t.hopes));
            let step = (now - owed) / if now > owed { 12 } else { 36 };
            t.hopes = (owed + step) as u16;
            sum += living_at(owed + step) * t.heads();
            all += t.heads();
        }
        (sum / all.max(1)) as i32
    }
    /// Bring the display groups in line with the professions.
    fn show_trades(&mut self, market: PlaceMarket) {
        let mut work = [0; POP_JOBS];
        for t in &self.trades {
            let job = usize::from(t.job);
            if job == LABOURER {
                let field = eco_part(t.heads(), market.field.into(), 1000);
                let works = eco_part(t.heads(), market.works.into(), 1000);
                work[PopJob::Farm as usize] += field;
                work[PopJob::Industry as usize] += works;
                work[PopJob::Service as usize] += t.heads() - field - works;
            } else if job == INFORMAL {
                let street = t.heads() * i64::from(market.street) / 1000;
                work[PopJob::Service as usize] += street;
                work[PopJob::Farm as usize] += t.heads() - street;
            } else {
                work[group(job) as usize] += t.heads();
            }
        }
        self.work = work.map(|v| v as u32);
    }
    /// Move people between bondage and other work. Returns how many there were to move.
    pub(super) fn bind_trades(&mut self, free: bool, n: i64) -> i64 {
        if free {
            return self.change_trade(BOUND, IDLE, n);
        }
        let mut left = n;
        for from in [INFORMAL, FARMER, IDLE] {
            left -= self.change_trade(from, BOUND, left);
        }
        n - left
    }
}
/// Thousandths of what serfs earn that they may keep; the landowner takes the rest. AUTHORED.
const SERF_KEEP: i64 = 500;
/// Bound people do the work of four free farmers for every five.
fn serf_work(bound: i64) -> i64 {
    bound * 4 / 5
}
impl ProvincePeople {
    /// Pay a profession. Returns the dollars nobody was there to take.
    fn take_in(&mut self, job: usize, dollars: i64) -> i64 {
        if dollars == 0 {
            return 0;
        }
        // Owners who are not there leave their income to whoever runs the business.
        let known = [job, SHOPKEEPER, MANAGER, INFORMAL];
        for to in known.into_iter().chain((0..ECO_JOBS).rev()) {
            let weights: Vec<i64> = self
                .communities
                .iter()
                .map(|c| c.at_trade(to) * paid(c.papers))
                .collect();
            if weights.iter().all(|w| *w == 0) {
                continue;
            }
            let parts = labour::share_out(dollars.abs(), &weights);
            for (c, v) in self.communities.iter_mut().zip(parts) {
                if let Some(t) = c.trades.iter_mut().find(|t| usize::from(t.job) == to) {
                    t.savings += v * dollars.signum();
                    t.got += v * dollars.signum();
                }
            }
            return 0;
        }
        dollars
    }
    /// Workers by profession.
    pub fn trade_heads(&self) -> [i64; ECO_JOBS] {
        let mut out = [0; ECO_JOBS];
        for t in self.communities.iter().flat_map(|c| &c.trades) {
            out[usize::from(t.job)] += t.heads();
        }
        out
    }
    pub(super) fn show_all(&mut self) {
        if let Some(mut market) = self.market {
            // More people without a paid job than there were plots: in town they go into
            // the street, in the village they share the land.
            let informal = self.trade_heads()[INFORMAL];
            let plots = eco_part(self.labour(), market.plots.into(), 1_000_000);
            let more = (informal - plots).max(0) * i64::from(self.towns);
            market.street = (more / informal.max(1)) as i32;
            self.market = Some(market);
            for c in &mut self.communities {
                c.show_trades(market);
            }
        }
    }
    /// Millionths of the workforce that farms: for a market, for a master or on its own plot.
    pub(super) fn on_the_land(&self, market: PlaceMarket) -> i64 {
        let have = self.trade_heads();
        let land = have[FARMER]
            + have[BOUND]
            + have[LABOURER] * i64::from(market.field) / 1000
            + have[INFORMAL].min(eco_part(self.labour(), market.plots.into(), 1_000_000));
        eco_part(land, 1_000_000, self.labour().max(1))
    }
    /// A group that has arrived finds its place: in the economy, or outside of it with
    /// nothing but its purse.
    pub(super) fn welcome(&self, c: &mut Community) {
        let labour = c.labour();
        if let Some(market) = self.market {
            let now: i64 = c.trades.iter().map(PopTrade::heads).sum();
            if now < labour {
                c.add_trade(PopTrade::new(IDLE, labour - now));
            }
            c.show_trades(market);
        } else if !c.trades.is_empty() {
            let mut purse = PopTrade::new(IDLE, 0);
            for t in c.trades.drain(..) {
                purse.join(t);
            }
            purse.workers = 0;
            if !purse.empty() {
                c.trades.push(purse);
            }
        }
    }
    /// Move so many of one profession to another, from every community alike.
    fn shift(&mut self, from: usize, to: usize, n: i64) {
        let held: Vec<i64> = self.communities.iter().map(|c| c.at_trade(from)).collect();
        for (c, n) in self.communities.iter_mut().zip(labour::take_from(n, &held)) {
            c.change_trade(from, to, n);
        }
    }
    fn trade_income(&self, job: usize) -> i64 {
        self.communities
            .iter()
            .filter_map(|c| c.trade(job))
            .map(|t| t.income)
            .sum()
    }
    /// Weekly income of an ordinary worker in cents.
    pub fn usual_income(&self) -> i64 {
        let (mut sum, mut all) = (0, 0);
        for t in self.communities.iter().flat_map(|c| &c.trades) {
            if !matches!(usize::from(t.job), CAPITALIST | LANDOWNER | IDLE | BOUND) {
                sum += t.income;
                all += t.heads();
            }
        }
        eco_part(sum, 100, all.max(1))
    }
    /// As many people live on capital and land as these can feed. `slowly` for the change of
    /// a month.
    pub(super) fn owners_month(&mut self, slowly: bool) {
        let labour = self.labour();
        let usual = self.usual_income().max(1);
        for (job, most) in [CAPITALIST, LANDOWNER].into_iter().zip(MOST_OWNERS) {
            let now: i64 = self.communities.iter().map(|c| c.at_trade(job)).sum();
            let goal = eco_part(self.trade_income(job), 100, usual * OWNER_SHARE)
                .clamp(0, labour * most / 1000);
            let step = (goal - now) / if slowly { 24 } else { 1 };
            if step < 0 {
                self.shift(job, MANAGER, -step);
            }
            for from in [SHOPKEEPER, MANAGER] {
                self.shift(from, job, step / 2);
            }
        }
    }
    /// Fill posts of one profession from another, by how well people fit.
    fn recruit(&mut self, (from, to): (usize, usize), open: i64, seekers: &mut [i64]) -> i64 {
        let fit: Vec<i64> = self
            .communities
            .iter()
            .zip(&*seekers)
            .map(|(c, n)| n * fitness(c, to) / 1000)
            .collect();
        let mut hired = 0;
        for ((c, n), s) in self
            .communities
            .iter_mut()
            .zip(labour::take_from(open, &fit))
            .zip(seekers)
        {
            let n = c.change_trade(from, to, n);
            *s -= n;
            hired += n;
        }
        hired
    }
}

impl EcoPops for PopulationState {
    fn heads(&self, place: &str) -> [i64; ECO_JOBS] {
        self.provinces
            .get(place)
            .map_or([0; ECO_JOBS], ProvincePeople::trade_heads)
    }
    fn staff(
        &mut self,
        place: &str,
        wanted: &[i64; ECO_JOBS],
        pay: &[i64; ECO_JOBS],
    ) -> [i64; ECO_JOBS] {
        let Some(p) = self.provinces.get_mut(place) else {
            return [0; ECO_JOBS];
        };
        let Some(market) = p.market else {
            return [0; ECO_JOBS];
        };
        let mut have = p.trade_heads();
        let serfs = serf_work(have[BOUND]).min(wanted[FARMER]);
        let mut wanted = *wanted;
        wanted[FARMER] -= serfs;
        for j in (0..INFORMAL).filter(|j| !matches!(*j, CAPITALIST | LANDOWNER)) {
            if have[j] > wanted[j] {
                p.shift(j, IDLE, have[j] - wanted[j]);
                have[IDLE] += have[j] - wanted[j];
                have[j] = wanted[j];
            }
        }
        let resting = p.labour() * i64::from(market.resting) / 1000;
        let part = |sum: i64, all: i64, p: &ProvincePeople, job: usize| -> Vec<i64> {
            p.communities
                .iter()
                .map(|c| eco_part(c.at_trade(job), sum, all.max(1)))
                .collect()
        };
        let idle = have[IDLE];
        let looking = (idle - resting).max(0) / 3 + idle.min(resting) / 25;
        let mut seekers = part(looking, idle, p, IDLE);
        let mut leavers = part(have[INFORMAL] / 200, have[INFORMAL], p, INFORMAL);
        let own_pay = p.trade_income(INFORMAL) * 100 / have[INFORMAL].max(1);
        // The best paid posts are filled first.
        let mut order: Vec<usize> = (0..INFORMAL).filter(|j| wanted[*j] > have[*j]).collect();
        order.sort_by_key(|j| (-pay[*j], *j));
        for &j in &order {
            let mut open = wanted[j] - have[j];
            let n = p.recruit((IDLE, j), open, &mut seekers);
            (open, have[j], have[IDLE]) = (open - n, have[j] + n, have[IDLE] - n);
            if open > 0 && pay[j] * 10 > own_pay * 11 {
                let n = p.recruit((INFORMAL, j), open, &mut leavers);
                (open, have[j], have[INFORMAL]) = (open - n, have[j] + n, have[INFORMAL] - n);
            }
            // Some move up from work that pays at least a tenth less.
            for k in (MANAGER..INFORMAL).rev() {
                if open <= 0 {
                    break;
                }
                if k == j || have[k] < 2000 || pay[k] * 11 > pay[j] * 10 {
                    continue;
                }
                let mut movers = part(have[k] / 2000, have[k], p, k);
                let n = p.recruit((k, j), open, &mut movers);
                (open, have[j], have[k]) = (open - n, have[j] + n, have[k] - n);
            }
        }
        // Whoever finds nothing for long makes do on the land or in the street.
        let spare = (have[IDLE] - resting).max(0) / 26;
        let own = spare.min(wanted[INFORMAL] - have[INFORMAL]).max(0);
        p.shift(IDLE, INFORMAL, own);
        have[INFORMAL] += own;
        let mut filled: [i64; ECO_JOBS] = std::array::from_fn(|j| have[j].min(wanted[j]));
        filled[FARMER] += serfs;
        filled[INFORMAL] = have[INFORMAL];
        filled[BOUND] = have[BOUND];
        p.posts = [0; POP_JOBS];
        for j in 0..INFORMAL {
            let open = wanted[j].max(filled[j]);
            if j == LABOURER {
                let field = eco_part(open, market.field.into(), 1000);
                let works = eco_part(open, market.works.into(), 1000);
                p.posts[PopJob::Farm as usize] += field;
                p.posts[PopJob::Industry as usize] += works;
                p.posts[PopJob::Service as usize] += open - field - works;
            } else {
                p.posts[group(j) as usize] += open;
            }
        }
        let street = have[INFORMAL] * i64::from(p.towns) / 1000;
        p.posts[PopJob::Service as usize] += street;
        p.posts[PopJob::Farm as usize] += have[INFORMAL] - street;
        p.show_all();
        filled
    }
    fn receive(&mut self, place: &str, job: usize, dollars: i64) -> i64 {
        let Some(p) = self.provinces.get_mut(place) else {
            return dollars;
        };
        if job != FARMER || dollars <= 0 {
            return p.take_in(job, dollars);
        }
        // What serfs earn on the farm goes to them only in part.
        let have = p.trade_heads();
        let work = serf_work(have[BOUND]);
        let theirs = eco_part(dollars, work, (have[FARMER] + work).max(1));
        let kept = theirs * SERF_KEEP / 1000;
        p.take_in(FARMER, dollars - theirs)
            + p.take_in(BOUND, kept)
            + p.take_in(LANDOWNER, theirs - kept)
    }
    fn help(&mut self, place: &str, dollars: i64) -> Option<i64> {
        let p = self.provinces.get_mut(place)?;
        let retire = (self.countries.get(&p.counted_for)).map_or(780, |b| b.pension.age);
        Some(p.support(retire, dollars))
    }
    fn plan(
        &mut self,
        place: &str,
        needs: &[i64; ECO_NEEDS],
        _habits: &[i64],
        orders: &mut [i64; ECO_NEEDS],
    ) {
        for class in self.class_orders(place, needs) {
            for (o, v) in orders.iter_mut().zip(class) {
                *o += v;
            }
        }
    }
    fn plan_by_class(
        &mut self,
        place: &str,
        needs: &[i64; ECO_NEEDS],
        _habits: &[i64],
    ) -> EcoClassOrders {
        self.class_orders(place, needs)
    }
    fn tastes(&self, place: &str) -> [i64; ECO_GOODS] {
        self.customs_of(place)
    }
    fn charge(&mut self, place: &str, dollars: i64) -> i64 {
        let Some(p) = self.provinces.get_mut(place) else {
            return 0;
        };
        let trades = || p.communities.iter().flat_map(|c| &c.trades);
        let all: i64 = trades().map(|t| t.planned).sum();
        let mut paid = 0;
        for t in p.communities.iter_mut().flat_map(|c| &mut c.trades) {
            let part = eco_part(dollars, t.planned, all.max(1)).min(t.savings.max(0));
            t.savings -= part;
            t.planned = 0;
            paid += part;
        }
        // Rounding falls on whoever has the most.
        let left = dollars - paid;
        if left > 0
            && let Some(t) = p
                .communities
                .iter_mut()
                .flat_map(|c| &mut c.trades)
                .max_by_key(|t| t.savings)
        {
            let part = left.min(t.savings.max(0));
            t.savings -= part;
            paid += part;
        }
        paid
    }
    fn lend(&mut self, place: &str) -> i64 {
        let Some(p) = self.provinces.get_mut(place) else {
            return 0;
        };
        let mut lent = 0;
        for t in p.communities.iter_mut().flat_map(|c| &mut c.trades) {
            let part = ((t.savings - t.income * KEPT_WEEKS * 5 / 4) / 13).max(0);
            t.savings -= part;
            lent += part;
        }
        lent
    }
    fn spare(&self, place: &str) -> bool {
        self.provinces.get(place).is_some_and(|p| {
            let (heads, labour) = (p.trade_heads(), p.labour());
            let resting = p.market.map_or(0, |m| i64::from(m.resting));
            heads[IDLE] > labour * resting / 1000 * 11 / 10 || heads[INFORMAL] > labour / 8
        })
    }
    fn saved(&self, place: &str) -> i64 {
        self.provinces.get(place).map_or(0, |p| {
            let trades = p.communities.iter().flat_map(|c| &c.trades);
            trades.map(|t| t.savings).sum()
        })
    }
    fn purse(&self) -> i64 {
        self.provinces.keys().map(|id| self.saved(id)).sum()
    }
}
impl PopulationState {
    /// What each class of a province wants to spend on each need this week.
    pub fn class_orders(&mut self, place: &str, needs: &[i64; ECO_NEEDS]) -> EcoClassOrders {
        let mut orders = EcoClassOrders::default();
        let Some(p) = self.provinces.get_mut(place) else {
            return orders;
        };
        if p.market.is_none() {
            return orders;
        }
        let shop = Shop::new(needs, self.countries.get(home_land(place)), place, p.towns);
        for c in &mut p.communities {
            let (people, labour) = (c.count(), c.labour().max(1));
            let basket = shop.basket(c);
            for t in &mut c.trades {
                t.income += (t.got - t.income) / 13;
                t.got = 0;
                if t.workers == 0 {
                    continue;
                }
                let heads = eco_part(people, t.heads(), labour).max(1);
                let means = t.means();
                let (bill, goal) = shop.afford(means, heads);
                // A quarter of a level a week, a level a month.
                let now = i64::from(t.wealth);
                let now = now + (goal - now).clamp(-25, 25);
                t.wealth = now as u16;
                t.planned = bill.min(t.savings.max(0));
                basket.order_by_class(t.planned, now, &mut orders);
            }
        }
        orders
    }
    /// Settle the people of 2000 in the professions, incomes and savings with which the
    /// economy opens.
    pub(in crate::strategy) fn adopt_economy(
        &mut self,
        eco: &EcoState,
        hard: &BTreeMap<String, i32>,
    ) {
        for place in &eco.places {
            let (Some(home), Some(p)) = (
                eco.people.0.get(&place.id),
                self.provinces.get_mut(&place.id),
            ) else {
                continue;
            };
            p.market = Some(PlaceMarket {
                resting: home.resting as i32,
                ..place.labourers()
            });
            settle_trades(p, &home.with_owners(place, &eco.lands[&place.land]));
            let plots = eco_part(p.trade_heads()[INFORMAL], 1_000_000, p.labour().max(1));
            if let Some(market) = &mut p.market {
                market.plots = plots as i32;
            }
            p.owners_month(false);
            p.show_all();
            if let Some(mut market) = p.market {
                p.posts = std::array::from_fn(|j| p.doing(PopJob::ALL[j]));
                market.farm = p.on_the_land(market) as i32;
                p.market = Some(market);
            }
        }
        for (code, land) in &eco.lands {
            self.fit_wants(eco, code, land);
        }
        self.note_customs();
        self.live_by_wealth(hard);
        let groups = population_groups(self);
        for (code, groups) in groups {
            let mix = self.mix(&code);
            let voice = self.voices(&code).to_vec();
            if let Some(b) = self
                .countries
                .get_mut(&code)
                .filter(|b| !b.wants.is_empty())
            {
                b.first_groups = groups;
                b.classes = vec![strata::by_class(&mix)];
                (b.cells, b.first_cells) = (mix.clone(), mix);
                b.first_voice = voice;
            }
        }
    }
    /// Where the labourers of each province work this month.
    pub(in crate::strategy) fn follow_labourers(&mut self, eco: &EcoState) {
        for place in &eco.places {
            if let Some(p) = self.provinces.get_mut(&place.id)
                && let Some(m) = &mut p.market
            {
                let now = place.labourers();
                (m.field, m.works) = (now.field, now.works);
            }
        }
    }
    /// Purchasing power and weights by need, so that homes begin with the purchases the
    /// economy has worked out for them.
    fn fit_wants(&mut self, eco: &EcoState, code: &str, land: &EcoLand) {
        let Some(facts) = land_facts(code) else {
            return;
        };
        let costs = land.opening_costs();
        let homes: Vec<(&String, &EcoHome)> = eco
            .places_of(code)
            .filter(|p| self.provinces.contains_key(&p.id))
            .filter_map(|p| Some((&p.id, eco.people.0.get(&p.id)?)))
            .collect();
        let mut goal = [0; ECO_NEEDS];
        for (_, home) in &homes {
            let labour = home.labour().max(1);
            for f in home.folk.iter().filter(|f| f.workers > 0) {
                let heads = eco_part(home.people, f.workers, labour);
                for (n, g) in goal.iter_mut().enumerate() {
                    let each = eco_table().needs[n].spend_at(f.wealth) * land.habits[n] / 1000;
                    *g += eco_part(each, heads, 1000 * ECO_WEEKS);
                }
            }
        }
        let people: i64 = homes.iter().map(|h| h.1.people).sum();
        let each = eco_part(land.flows.gdp, ECO_WEEKS * 3, people.max(1) * 2).max(1);
        let Some(book) = self.countries.get_mut(code) else {
            return;
        };
        book.power = (facts.income * 100 / each).clamp(60, 1200) as i32;
        book.wants = vec![1000; ECO_NEEDS];
        for round in 0..10 {
            let mut orders = EcoClassOrders::default();
            for (id, _) in &homes {
                let Some(p) = self.provinces.get_mut(*id) else {
                    continue;
                };
                let shop = Shop::new(&costs, self.countries.get(code), id, p.towns);
                for c in &mut p.communities {
                    let (people, labour) = (c.count(), c.labour().max(1));
                    let basket = shop.basket(c);
                    for t in &mut c.trades {
                        let heads = eco_part(people, t.heads(), labour).max(1);
                        let (bill, wealth) = shop.afford(t.income, heads);
                        if round == 0 {
                            (t.wealth, t.hopes) = (wealth as u16, wealth as u16);
                        }
                        basket.order_by_class(bill, wealth, &mut orders);
                    }
                }
            }
            let now: [i64; ECO_NEEDS] =
                std::array::from_fn(|n| orders.iter().map(|by| by[n]).sum());
            if let Some(book) = self.countries.get_mut(code) {
                for ((w, goal), now) in book.wants.iter_mut().zip(goal).zip(now) {
                    let next = eco_part(i64::from(*w), goal, now.max(1));
                    *w = next.clamp(1, 1_000_000) as i32;
                }
            }
        }
    }
    /// Living standards begin where the wealth of the pops puts them.
    pub(super) fn live_by_wealth(&mut self, hard: &BTreeMap<String, i32>) {
        let mut sums: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
        for (id, p) in &mut self.provinces {
            for c in &mut p.communities {
                if p.market.is_some() && !c.trades.is_empty() {
                    let now = c.wealth_living() - hard.get(id).copied().unwrap_or(0);
                    let shift = now - i32::from(c.living);
                    c.living = now.clamp(0, 98) as u8;
                    c.hopes = (i32::from(c.hopes) + shift).clamp(0, 100) as u8;
                }
            }
        }
        for p in self.provinces.values() {
            let s = sums.entry(p.counted_for.as_str()).or_default();
            for c in &p.communities {
                s.0 += c.count() * i64::from(c.living);
                s.1 += c.count();
            }
        }
        for (code, (living, people)) in sums {
            if let Some(b) = self.countries.get_mut(code) {
                b.first.living = (living / people.max(1)) as i32;
            }
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TasteTable {
    #[serde(rename = "note")]
    _note: String,
    /// By family of faiths, by single faith where it differs, and by family of peoples.
    faiths: BTreeMap<String, BTreeMap<String, i64>>,
    single_faiths: BTreeMap<String, BTreeMap<String, i64>>,
    kin: BTreeMap<String, BTreeMap<String, i64>>,
}
/// Goods for which customs differ, and how much of each a faith or a people buys.
struct Customs {
    goods: Vec<usize>,
    faiths: Vec<Vec<i64>>,
    peoples: Vec<Vec<i64>>,
}
fn customs() -> &'static Customs {
    static CUSTOMS: OnceLock<Customs> = OnceLock::new();
    CUSTOMS.get_or_init(|| {
        let text = include_str!("../../../../../data/pop-tastes.json");
        let t: TasteTable = serde_json::from_str(text).expect("the table of tastes is valid");
        let rows = t.faiths.values().chain(t.single_faiths.values());
        let ids: std::collections::BTreeSet<&String> =
            rows.chain(t.kin.values()).flat_map(|r| r.keys()).collect();
        let row = |r: Option<&BTreeMap<String, i64>>| -> Vec<i64> {
            ids.iter()
                .map(|id| r.and_then(|r| r.get(*id)).copied().unwrap_or(1000))
                .collect()
        };
        Customs {
            goods: ids
                .iter()
                .map(|id| eco_table().good(id).expect("a known good"))
                .collect(),
            faiths: faith_profiles()
                .iter()
                .map(|f| {
                    row(t
                        .single_faiths
                        .get(&f.id)
                        .or_else(|| t.faiths.get(&f.family)))
                })
                .collect(),
            peoples: people_profiles()
                .iter()
                .map(|p| row(t.kin.get(&p.kin)))
                .collect(),
        }
    })
}
impl ProvincePeople {
    /// Weight of every good with a custom, summed over people, and the number of people.
    fn customs(&self) -> (Vec<i64>, i64) {
        let t = customs();
        let mut sums = vec![0; t.goods.len()];
        let mut all = 0;
        for c in &self.communities {
            let n = c.count();
            all += n;
            let people = &t.peoples[c.people.place()];
            for (k, sum) in sums.iter_mut().enumerate() {
                let faith: i64 = if c.faiths.is_empty() {
                    1000
                } else {
                    let of = |(f, v): &(FaithId, i32)| t.faiths[f.place()][k] * i64::from(*v);
                    c.faiths.iter().map(of).sum::<i64>() / 1000
                };
                *sum += n * faith / 1000 * people[k] / 1000;
            }
        }
        (sums, all)
    }
}
impl PopulationState {
    /// Thousandths of the usual weight of each good among those that meet the same need, by
    /// the customs of the peoples and faiths of a province. The purchases of a whole country
    /// in 2000 count as usual.
    pub fn customs_of(&self, place: &str) -> [i64; ECO_GOODS] {
        let mut out = [1000; ECO_GOODS];
        let Some(p) = self.provinces.get(place) else {
            return out;
        };
        let usual = self.countries.get(home_land(place)).map(|b| &b.customs);
        let (sums, all) = p.customs();
        for (k, (g, sum)) in customs().goods.iter().zip(sums).enumerate() {
            let usual = usual.and_then(|u| u.get(k)).map_or(1000, |v| i64::from(*v));
            let now = eco_part(sum, 1000, all.max(1));
            out[*g] = eco_part(now, 1000, usual.max(1)).clamp(20, 10_000);
        }
        out
    }
    /// Remember what is usual in each country.
    fn note_customs(&mut self) {
        let mut lands: BTreeMap<String, (Vec<i64>, i64)> = BTreeMap::new();
        for p in self.provinces.values() {
            let (sums, all) = p.customs();
            let e = lands.entry(p.counted_for.clone()).or_default();
            e.0.resize(sums.len(), 0);
            for (a, b) in e.0.iter_mut().zip(sums) {
                *a += b;
            }
            e.1 += all;
        }
        for (code, (sums, all)) in lands {
            if let Some(b) = self
                .countries
                .get_mut(&code)
                .filter(|b| !b.wants.is_empty())
            {
                let mean = |v: &i64| eco_part(*v, 1000, all.max(1)) as i32;
                b.customs = sums.iter().map(mean).collect();
            }
        }
    }
}
/// Spread the workers and the money of an opening home over the communities.
fn settle_trades(p: &mut ProvincePeople, home: &EcoHome) {
    let labour: Vec<i64> = p.communities.iter().map(Community::labour).collect();
    let all: i64 = labour.iter().sum();
    let bound: Vec<i64> = p
        .communities
        .iter()
        .map(|c| c.doing(PopJob::Bound))
        .collect();
    let free: Vec<i64> = labour.iter().zip(&bound).map(|(a, b)| a - b).collect();
    let busy: i64 = home.folk[..IDLE].iter().map(|f| f.workers).sum();
    let hands = all - bound.iter().sum::<i64>();
    let least = eco_part(hands, home.resting.max(10), 1000);
    let idle = (hands - busy).max(least).min(hands);
    let mut rows = home.folk.map(|f| f.workers);
    rows[IDLE] = 0;
    let taken = labour::share_out(hands - idle, &rows);
    rows.copy_from_slice(&taken);
    rows[IDLE] = idle;
    let fit: Vec<Vec<i64>> = (0..ECO_JOBS)
        .map(|j| {
            p.communities
                .iter()
                .map(|c| {
                    let share = c.doing(group(j)) * 1000 / c.labour().max(1);
                    (share + 20) * fitness(c, j).max(1)
                })
                .collect()
        })
        .collect();
    let table = balance(&rows, &free, &fit);
    for (k, c) in p.communities.iter_mut().enumerate() {
        c.trades = (0..ECO_JOBS)
            .map(|j| PopTrade::new(j, if j == BOUND { bound[k] } else { table[j][k] }))
            .filter(|t| t.workers > 0)
            .collect();
    }
    // Owners are nobody yet; those who run a business hold their money until some rise.
    for (j, f) in home.folk.iter().enumerate() {
        let to = [j, SHOPKEEPER, MANAGER, INFORMAL, IDLE]
            .into_iter()
            .find(|j| p.communities.iter().any(|c| c.at_trade(*j) > 0));
        if let (CAPITALIST | LANDOWNER, 0) = (j, f.workers) {
            let usual = home.folk[..IDLE].iter().map(|f| f.income).sum::<i64>() - f.income;
            let need = eco_part(f.income, busy.max(1), (usual * OWNER_SHARE).max(1));
            let most = MOST_OWNERS[usize::from(j == LANDOWNER)];
            let need = need.clamp(i64::from(f.income > 0), hands * most / 1000);
            p.shift(SHOPKEEPER, j, need / 2);
            p.shift(MANAGER, j, need - need / 2);
        }
        let to = if p.communities.iter().any(|c| c.at_trade(j) > 0) {
            Some(j)
        } else {
            to
        };
        let Some(to) = to else {
            continue;
        };
        let weights: Vec<i64> = p
            .communities
            .iter()
            .map(|c| c.at_trade(to) * paid(c.papers))
            .collect();
        for (of, part) in [
            (0, labour::share_out(f.savings, &weights)),
            (1, labour::share_out(f.income, &weights)),
            (2, labour::share_out(f.got, &weights)),
        ] {
            for (c, v) in p.communities.iter_mut().zip(part) {
                if let Some(t) = c.trades.iter_mut().find(|t| usize::from(t.job) == to) {
                    match of {
                        0 => t.savings += v,
                        1 => t.income += v,
                        _ => t.got += v,
                    }
                }
            }
        }
    }
}
impl EcoPlace {
    /// Where the labourers of a place work.
    pub(in crate::strategy) fn labourers(&self) -> PlaceMarket {
        let mut sums = [0; 3];
        for b in &self.buildings {
            let r = b.recipe();
            sums[b.info().sector()] += eco_part(b.staff, r.posts[LABOURER], r.all_posts);
        }
        let all = sums.iter().sum::<i64>().max(1);
        PlaceMarket {
            resting: 0,
            field: (sums[0] * 1000 / all) as i32,
            works: (sums[1] * 1000 / all) as i32,
            farm: 0,
            near_town: 0,
            plots: 0,
            street: 0,
        }
    }
}
impl EcoLand {
    /// What each need costs homes on the first day, in ten-thousandths of base prices.
    fn opening_costs(&self) -> [i64; ECO_NEEDS] {
        self.need_costs(|_| ECO_ONE)
    }
    /// The same at other prices.
    pub(super) fn need_costs(&self, price: impl Fn(usize) -> i64) -> [i64; ECO_NEEDS] {
        std::array::from_fn(|n| {
            let (mut sum, mut all) = (0, 0);
            for &(g, usual) in &eco_table().needs[n].goods {
                let price = price(g) * (ECO_ONE + self.taxes.goods) / ECO_ONE;
                let price = price * (1000 - self.free(g)) / 1000;
                let price = price.max(100);
                let weight = usual * 1_000_000 * self.tastes[g] / price;
                sum += weight * price;
                all += weight;
            }
            sum / all.max(1)
        })
    }
}
