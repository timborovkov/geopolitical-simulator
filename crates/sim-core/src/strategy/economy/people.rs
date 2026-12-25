//! Homes: who works, what they earn and what they want. This is the plain stand-in for the
//! population layer, one record for each province and profession.
use super::*;

/// Lower, middle and upper class.
pub const ECO_CLASSES: usize = 3;
/// Dollars a week at base prices by class and need.
pub type EcoClassOrders = [[i64; ECO_NEEDS]; ECO_CLASSES];

/// How much more or less the lower and the upper class take of a good than the middle does, where
/// other goods would meet the same need; in thousandths. AUTHORED.
pub fn eco_class_weight(good: &str) -> [i64; ECO_CLASSES] {
    let (lower, upper) = match good {
        "grain" => (1400, 500),
        "coal" | "timber" => (1600, 400),
        "produce" => (1000, 1200),
        "meat" => (700, 1200),
        "fish" => (800, 1400),
        "electricity" | "gas" => (800, 1100),
        "furniture" => (800, 1400),
        "transport" => (1200, 800),
        "tobacco" => (1300, 600),
        "coffee" => (800, 1400),
        "medicines" => (1200, 900),
        "software" => (700, 1300),
        "appliances" => (1200, 800),
        "computers" => (500, 1400),
        "fine_clothes" => (700, 1200),
        _ => (1000, 1000),
    };
    [lower, 1000, upper]
}
/// What the economy asks of whoever keeps the people.
pub trait EcoPops {
    /// Workers of a province by profession.
    fn heads(&self, place: &str) -> [i64; ECO_JOBS];
    /// Fill the posts that are wanted at this weekly pay in cents, and let go whoever is not.
    /// Returns how many of each profession now have a post.
    fn staff(
        &mut self,
        place: &str,
        wanted: &[i64; ECO_JOBS],
        pay: &[i64; ECO_JOBS],
    ) -> [i64; ECO_JOBS];
    /// Pay a profession of a province. Returns the dollars nobody was there to take.
    fn receive(&mut self, place: &str, job: usize, dollars: i64) -> i64;
    /// Hand out what the state pays the people of a province, to whoever needs it. Returns the
    /// dollars nobody was there to take, or nothing where homes do not know who needs what.
    fn help(&mut self, _place: &str, _dollars: i64) -> Option<i64> {
        None
    }
    /// Dollars a week at base prices that each profession wants to spend on each need, within its
    /// means, when a need costs so much in ten-thousandths.
    fn plan(
        &mut self,
        place: &str,
        needs: &[i64; ECO_NEEDS],
        habits: &[i64],
        orders: &mut [i64; ECO_NEEDS],
    );
    /// The same orders for the lower, the middle and the upper class. Homes without classes count
    /// as the middle.
    fn plan_by_class(
        &mut self,
        place: &str,
        needs: &[i64; ECO_NEEDS],
        habits: &[i64],
    ) -> EcoClassOrders {
        let mut orders = [[0; ECO_NEEDS]; ECO_CLASSES];
        self.plan(place, needs, habits, &mut orders[1]);
        orders
    }
    /// Thousandths of the usual weight of each good when people of a province choose.
    fn tastes(&self, _place: &str) -> [i64; ECO_GOODS] {
        [1000; ECO_GOODS]
    }
    /// Take the bill for what arrived. Returns what was paid.
    fn charge(&mut self, place: &str, dollars: i64) -> i64;
    /// Take the part of savings that is more than people like to keep, for investors to use.
    fn lend(&mut self, place: &str) -> i64;
    /// Whether a province has people to spare for new posts.
    fn spare(&self, place: &str) -> bool;
    /// Savings in one province, and all of them.
    fn saved(&self, place: &str) -> i64;
    fn purse(&self) -> i64;
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoFolk {
    pub workers: i64,
    /// Hundredths of a wealth level, 0 to 9900.
    pub wealth: i64,
    pub savings: i64,
    /// Weekly income after tax, smoothed over a quarter.
    pub income: i64,
    /// Received since the last plan.
    pub got: i64,
    /// Planned spending of this week in dollars at the prices they see.
    pub planned: i64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoHome {
    pub folk: [EcoFolk; ECO_JOBS],
    /// Everybody, with children and pensioners.
    pub people: i64,
    /// Thousandths of the workforce who are between two jobs even in good times.
    pub resting: i64,
    /// Thousandths of the adults with secondary schooling.
    pub schooling: i64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoPeople(pub BTreeMap<String, EcoHome>);

/// Who receives the income of a profession: those people, or whoever runs the business where none
/// of them live.
pub(super) fn heir(job: usize, lives: impl Fn(usize) -> bool) -> Option<usize> {
    [
        job,
        eco_job::SHOPKEEPER,
        eco_job::MANAGER,
        eco_job::INFORMAL,
    ]
    .into_iter()
    .find(|j| lives(*j))
    .or_else(|| (0..ECO_JOBS).find(|j| lives(*j)))
}
/// Weeks of income that a home likes to have in hand.
pub const ECO_SAVED_WEEKS: i64 = 8;

impl EcoHome {
    /// The home with what capital and land bring in under their own names again. The opening
    /// books it with whoever runs the business where no owners are counted, see [`heir`].
    /// Income and savings only change hands.
    pub(in crate::strategy) fn with_owners(&self, place: &EcoPlace, land: &EcoLand) -> Self {
        let mut gains = [0; ECO_JOBS];
        for b in &place.buildings {
            if !b.is_informal() && !b.info().public() {
                let own = eco_part(b.profit.max(0), 1000 - b.state, 1000);
                let net = eco_part(own, ECO_ONE - land.taxes.dividends, ECO_ONE);
                let kept = net - eco_part(net, land.reinvest, ECO_ONE);
                share_gains(b.info(), kept, &mut gains);
            }
        }
        let mut home = self.clone();
        for job in [eco_job::CAPITALIST, eco_job::LANDOWNER] {
            let from = heir(job, |j| self.folk[j].workers > 0).unwrap_or(job);
            if from == job {
                continue;
            }
            let income = gains[job].clamp(0, home.folk[from].income.max(0));
            let savings = eco_part(
                home.folk[from].savings,
                income,
                home.folk[from].income.max(1),
            );
            for (j, sign) in [(from, -1), (job, 1)] {
                let f = &mut home.folk[j];
                f.income += sign * income;
                f.got += sign * income;
                f.savings += sign * savings;
            }
        }
        home
    }
    pub fn labour(&self) -> i64 {
        self.folk.iter().map(|f| f.workers).sum()
    }
    /// Move people from one profession to another; they take their savings and habits along.
    fn change(&mut self, from: usize, to: usize, n: i64) {
        let n = n.min(self.folk[from].workers);
        if n <= 0 || from == to {
            return;
        }
        let a = &mut self.folk[from];
        let part = |v: i64| eco_part(v, n, a.workers.max(1));
        let (cash, income, got) = (part(a.savings), part(a.income), part(a.got));
        let wealth = a.wealth;
        a.savings -= cash;
        a.income -= income;
        a.got -= got;
        a.workers -= n;
        let b = &mut self.folk[to];
        b.wealth = (eco_part(b.wealth, b.workers, 1) + wealth * n) / (b.workers + n);
        b.savings += cash;
        b.income += income;
        b.got += got;
        b.workers += n;
    }
}
impl EcoPeople {
    fn home(&mut self, place: &str) -> &mut EcoHome {
        self.0.entry(place.into()).or_default()
    }
}
impl EcoPops for EcoPeople {
    fn heads(&self, place: &str) -> [i64; ECO_JOBS] {
        self.0
            .get(place)
            .map_or([0; ECO_JOBS], |h| h.folk.map(|f| f.workers))
    }
    fn staff(
        &mut self,
        place: &str,
        wanted: &[i64; ECO_JOBS],
        pay: &[i64; ECO_JOBS],
    ) -> [i64; ECO_JOBS] {
        use eco_job::{BOUND, IDLE, INFORMAL};
        let jobs = &eco_table().jobs;
        let home = self.home(place);
        let mut filled = [0; ECO_JOBS];
        for j in 0..INFORMAL {
            home.change(j, IDLE, home.folk[j].workers - wanted[j]);
        }
        let labour = home.labour();
        let resting = labour * home.resting / 1000;
        // The best paid posts are filled first.
        let mut order: Vec<usize> = (0..INFORMAL).filter(|j| wanted[*j] > 0).collect();
        order.sort_by_key(|j| (-pay[*j], *j));
        // Most of those between two jobs are never to be had: others take their place.
        let mut seekers = (home.folk[IDLE].workers - resting).max(0) / 3
            + (home.folk[IDLE].workers.min(resting) - resting * 4 / 5).max(0) / 25;
        let own_pay = home.folk[INFORMAL].income * 100 / home.folk[INFORMAL].workers.max(1);
        let mut leavers = home.folk[INFORMAL].workers / 200;
        for j in order {
            let open = wanted[j] - home.folk[j].workers;
            if open > 0 {
                let fit = if jobs[j].schooling > 0 {
                    (home.schooling * 1500 / jobs[j].schooling).clamp(100, 1000)
                } else {
                    1000
                };
                let n = open.min(seekers * fit / 1000);
                home.change(IDLE, j, n);
                seekers -= n;
                if pay[j] * 10 > own_pay * 11 {
                    let more = (open - n).min(leavers * fit / 1000);
                    home.change(INFORMAL, j, more);
                    leavers -= more;
                }
            }
            filled[j] = home.folk[j].workers.min(wanted[j]);
        }
        // Whoever finds nothing for long makes do on the land or in the street.
        if wanted[INFORMAL] > home.folk[INFORMAL].workers {
            let spare = (home.folk[IDLE].workers - resting).max(0) / 26;
            home.change(
                IDLE,
                INFORMAL,
                spare.min(wanted[INFORMAL] - home.folk[INFORMAL].workers),
            );
        }
        filled[INFORMAL] = home.folk[INFORMAL].workers;
        filled[BOUND] = home.folk[BOUND].workers;
        filled
    }
    fn receive(&mut self, place: &str, job: usize, dollars: i64) -> i64 {
        let Some(home) = self.0.get_mut(place) else {
            return dollars;
        };
        let to = heir(job, |j| home.folk[j].workers > 0);
        let Some(to) = to else {
            return dollars;
        };
        home.folk[to].savings += dollars;
        home.folk[to].got += dollars;
        0
    }
    fn plan(
        &mut self,
        place: &str,
        needs: &[i64; ECO_NEEDS],
        habits: &[i64],
        orders: &mut [i64; ECO_NEEDS],
    ) {
        let table = &eco_table().needs;
        let Some(home) = self.0.get_mut(place) else {
            return;
        };
        let labour = home.labour().max(1);
        for f in &mut home.folk {
            f.income += (f.got - f.income) / 13;
            f.got = 0;
            f.planned = 0;
            if f.workers == 0 {
                continue;
            }
            let people = eco_part(home.people, f.workers, labour).max(1);
            // Savings above or below what they like to hold are worked off over a year.
            let means = f.income + (f.savings - f.income * ECO_SAVED_WEEKS) / 52;
            let price = |wealth: i64| -> i64 {
                (0..ECO_NEEDS)
                    .map(|n| eco_part(table[n].spend_at(wealth), needs[n] * habits[n], 10_000_000))
                    .sum()
            };
            let per_head = eco_part(means.max(0), 1000 * ECO_WEEKS, people);
            // A quarter of a level a week, a level a month.
            let up = (f.wealth + 25).min(9900);
            let down = (f.wealth - 25).max(0);
            if price(up) <= per_head {
                f.wealth = up;
            } else if price(f.wealth) > per_head {
                let (a, b) = (price(down), price(f.wealth));
                f.wealth = if per_head >= a && b > a {
                    down + (f.wealth - down) * (per_head - a) / (b - a)
                } else {
                    down
                };
            } else {
                let (a, b) = (price(f.wealth), price(up));
                f.wealth += (up - f.wealth) * (per_head - a) / (b - a).max(1);
            }
            let bill = eco_part(price(f.wealth), people, 1000 * ECO_WEEKS);
            let cap = f.savings.max(0);
            f.planned = bill.min(cap);
            for n in 0..ECO_NEEDS {
                let want = eco_part(
                    table[n].spend_at(f.wealth) * habits[n] / 1000,
                    people,
                    1000 * ECO_WEEKS,
                );
                orders[n] += eco_part(want, f.planned, bill.max(1));
            }
        }
    }
    fn charge(&mut self, place: &str, dollars: i64) -> i64 {
        let Some(home) = self.0.get_mut(place) else {
            return 0;
        };
        let all: i64 = home.folk.iter().map(|f| f.planned).sum();
        let mut paid = 0;
        for f in &mut home.folk {
            let part = eco_part(dollars, f.planned, all.max(1)).min(f.savings.max(0));
            f.savings -= part;
            paid += part;
        }
        // Rounding falls on whoever has the most.
        let left = dollars - paid;
        if left > 0
            && let Some(f) = home.folk.iter_mut().max_by_key(|f| f.savings)
        {
            let part = left.min(f.savings.max(0));
            f.savings -= part;
            paid += part;
        }
        paid
    }
    fn lend(&mut self, place: &str) -> i64 {
        let Some(home) = self.0.get_mut(place) else {
            return 0;
        };
        let mut lent = 0;
        for f in &mut home.folk {
            let part = ((f.savings - f.income * ECO_SAVED_WEEKS * 5 / 4) / 13).max(0);
            f.savings -= part;
            lent += part;
        }
        lent
    }
    fn spare(&self, place: &str) -> bool {
        use eco_job::{IDLE, INFORMAL};
        self.0.get(place).is_some_and(|h| {
            let labour = h.labour();
            h.folk[IDLE].workers > labour * h.resting / 1000 * 11 / 10
                || h.folk[INFORMAL].workers > labour / 8
        })
    }
    fn saved(&self, place: &str) -> i64 {
        self.0
            .get(place)
            .map_or(0, |h| h.folk.iter().map(|f| f.savings).sum())
    }
    fn purse(&self) -> i64 {
        self.0
            .values()
            .flat_map(|h| &h.folk)
            .map(|f| f.savings)
            .sum()
    }
}
