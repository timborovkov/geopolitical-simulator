//! Building: one queue for the government and for private investors, paid by either purse.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoProject {
    pub id: u64,
    pub place: String,
    pub kind: u8,
    /// Hundredths of a level that it adds, or millionths of output per worker when it renews what
    /// is there.
    pub size: i64,
    #[serde(default)]
    pub renews: bool,
    /// Building points it takes in all, that it has, and that it orders each week.
    pub points: i64,
    pub done: i64,
    pub pace: i64,
    pub private: bool,
    /// Chosen by the government itself rather than by its officials.
    #[serde(default)]
    pub ordered: bool,
}
impl EcoProject {
    pub fn weekly(&self) -> i64 {
        self.pace.min(self.points - self.done).max(0)
    }
}
/// Sites that investors, and a government left to itself, keep open in one country.
const ECO_SITES: usize = 24;
/// Weeks in which the pool spends what it has.
pub const ECO_POOL_WEEKS: i64 = 8;

/// A fixed draw from a campaign's own numbers.
fn draw(week: u32, key: &str, n: u64) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64 ^ (u64::from(week) << 20) ^ n;
    for b in key.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h = (h ^ (h >> 31)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^ (h >> 29)
}
/// Yearly real output of a worker in the leading countries of 2000, in dollars.
const LEADER: i64 = 72_000;
impl EcoLand {
    /// Thousandths of the cost of new capacity that the same gain in output per worker costs. Who is
    /// far behind copies what others have; who leads has to find out.
    pub fn lead(&self) -> i64 {
        1000 + eco_part(self.output_each(), 2000, LEADER)
    }
    /// Thousandths that a worker makes less than one in the leading countries.
    pub fn behind(&self) -> i64 {
        (1000 - eco_part(self.output_each(), 1000, LEADER)).clamp(0, 1000)
    }
    /// The same for one business: whoever makes far more than the best method promises pays dearly
    /// for every further step.
    fn lead_of(&self, b: &EcoBuilding) -> i64 {
        let over = eco_part(b.skill, 1000, ECO_ONE * 3 / 2).clamp(1000, 5000);
        eco_part(self.lead(), over * over, 1_000_000)
    }
    /// Yearly gain in output per worker without new tools, in ten-thousandths: people learn from
    /// those ahead of them, the faster the better they are schooled.
    pub fn learning(&self, schooling: i64) -> i64 {
        let behind = self.behind();
        50 + eco_part(behind * behind / 1000 * 350, 600 + schooling / 2, 1_000_000)
    }
    /// Yearly real output of one worker in dollars.
    pub fn output_each(&self) -> i64 {
        eco_part(self.flows.real, ECO_WEEKS, self.at_work.max(1))
    }
    /// Half a year of building: a pool that holds more looks for uses abroad.
    pub(super) fn full_pool(&self) -> i64 {
        eco_part(self.flows.gdp, self.thrift, ECO_ONE) * 26
    }
    /// Dollars a week for building from the pool, or from the Treasury.
    pub fn weekly_budget(&self, private: bool) -> i64 {
        if private {
            self.invest.clamp(0, self.pool.max(0) / 2)
        } else {
            // An empty Treasury builds a third of what it planned.
            let part = if self.treasury < 0 { 3 } else { 1 };
            eco_part(self.flows.gdp, self.works, ECO_ONE * part)
        }
    }
}
impl EcoPlace {
    /// Whether hands are missing for more posts of a business.
    fn wants_tools(&self, b: &EcoBuilding) -> bool {
        !self.spare || self.hands < 500 || b.staff * 100 < b.posts() * 95
    }
}
impl EcoState {
    /// Yearly return on what a building cost, in ten-thousandths.
    pub fn yield_of(&self, b: &EcoBuilding, land: &EcoLand) -> i64 {
        let worth = eco_part(b.level_cost(land.cost), b.size, 100).max(1);
        eco_part(b.profit * ECO_WEEKS, ECO_ONE, worth)
    }
    /// Finished sites open.
    pub fn open_ready(&mut self) {
        let mut done = vec![];
        for l in self.lands.values_mut() {
            l.queue.retain(|q| {
                let ready = q.done >= q.points;
                if ready {
                    done.push(q.clone());
                }
                !ready
            });
        }
        for q in done {
            self.open_site(&q);
        }
    }
    /// Finished sites open, and investors pick new ones where buildings earn well.
    pub(super) fn build_week(&mut self) {
        for l in self.lands.values_mut() {
            let most = eco_part(l.flows.gdp, l.thrift * 2, ECO_ONE).max(0);
            let wish = l.pool.max(0) / ECO_POOL_WEEKS * (1000 + l.weather.invest).max(0) / 1000;
            l.invest += (wish.min(most) - l.invest) / 13;
        }
        self.open_ready();
        let mut next = self.next_project;
        let mut plans: Vec<(String, Vec<EcoProject>)> = vec![];
        for (code, l) in &self.lands {
            let mut plan = vec![];
            // Big countries build in more places at once.
            let sites = ECO_SITES + self.places_of(code).count() * 2;
            for private in [true, false] {
                if !private && !l.officials {
                    continue;
                }
                let budget = l.weekly_budget(private);
                let open = l
                    .queue
                    .iter()
                    .filter(|q| q.private == private && !q.ordered)
                    .count();
                let most = sites - open.min(sites);
                if budget <= 0 || most == 0 {
                    continue;
                }
                let choices = if private {
                    self.private_choices(code, l)
                } else {
                    self.public_choices(code, l)
                };
                let all: i64 = choices.iter().map(|c| c.0).sum();
                if all <= 0 {
                    continue;
                }
                // The first week finds an empty queue and fills it with work at every stage.
                let first = self.week <= 1;
                let count = if first { most } else { most.min(sites / 2) };
                // Otherwise new sites open while the open ones hold less than a quarter's work.
                let mut work: i64 = l
                    .queue
                    .iter()
                    .filter(|q| q.private == private)
                    .map(|q| q.points - q.done)
                    .sum();
                for n in 0..count {
                    if !first && n >= 2 && work > budget * 13 {
                        break;
                    }
                    let mut at = (draw(self.week, code, n as u64 * 2 + u64::from(private))
                        % all as u64) as i64;
                    let Some((_, p, b)) = choices.iter().find(|c| {
                        at -= c.0;
                        at < 0
                    }) else {
                        continue;
                    };
                    // A site takes about half a year; all together spend the weekly budget.
                    let points = (budget * 26 / sites as i64).max(1);
                    // One site in eight is something new, where that would pay.
                    let luck = draw(self.week, code, 1000 + n as u64);
                    if private
                        && !first
                        && luck.is_multiple_of(8)
                        && let Some((i, kind, one)) = self.founding(code, luck / 8)
                    {
                        let size = eco_part(points, 100, one).clamp(5, 100);
                        next += 1;
                        let points = eco_part(size, one, 100).max(1);
                        work += points;
                        plan.push(EcoProject {
                            id: next,
                            place: self.places[i].id.clone(),
                            kind: kind as u8,
                            size,
                            renews: false,
                            points,
                            done: 0,
                            pace: 0,
                            private,
                            ordered: false,
                        });
                        continue;
                    }
                    let one = b.level_cost(l.cost);
                    // Without hands for new posts, land or ore, those that are there are given
                    // better tools.
                    let room = p.room_for(b.info(), &l.queue);
                    if !private && room == 0 {
                        continue;
                    }
                    let renews = private && (p.wants_tools(b) || room == 0);
                    let (size, points) = if renews {
                        let all = eco_part(eco_part(one, b.size, 100), l.lead_of(b), 1000).max(1);
                        let gain = eco_part(points, 1_000_000, all).clamp(1, 60_000);
                        (gain, eco_part(all, gain, 1_000_000).max(1))
                    } else {
                        let size =
                            eco_part(points, 100, one).clamp(1, (b.size / 5).max(1).min(room));
                        (size, eco_part(size, one, 100).max(1))
                    };
                    next += 1;
                    work += points;
                    plan.push(EcoProject {
                        id: next,
                        place: p.id.clone(),
                        kind: b.kind,
                        size,
                        renews,
                        points,
                        done: if first {
                            points * 9 * n as i64 / (10 * count as i64)
                        } else {
                            0
                        },
                        pace: 0,
                        private,
                        ordered: false,
                    });
                }
            }
            plans.push((code.clone(), plan));
        }
        self.next_project = next;
        for (code, plan) in plans {
            self.lands
                .get_mut(&code)
                .expect("a country")
                .queue
                .extend(plan);
        }
        for (code, l) in &mut self.lands {
            let market = &self.markets[self
                .markets
                .binary_search_by(|m| m.id.cmp(code))
                .expect("a market")];
            for private in [true, false] {
                let mut budget =
                    eco_part(l.weekly_budget(private), ECO_ONE, market.prices[ECO_POINTS]);
                // What the government ordered comes first, in the order of its list.
                for q in l.queue.iter_mut().filter(|q| q.ordered && !private) {
                    q.pace = (q.points / ECO_FASTEST + 1)
                        .min(budget)
                        .min(q.points - q.done);
                    budget -= q.pace;
                }
                let left: i64 = l
                    .queue
                    .iter()
                    .filter(|q| q.private == private && !q.ordered)
                    .map(|q| q.points - q.done)
                    .sum();
                let officials = private || l.officials;
                for q in l
                    .queue
                    .iter_mut()
                    .filter(|q| q.private == private && !q.ordered)
                {
                    if !officials {
                        q.pace = 0;
                        continue;
                    }
                    q.pace = eco_part(budget, q.points - q.done, left.max(1)) + 1;
                }
            }
        }
    }
    /// Investors go where money earns most, and big industries draw more of them.
    fn private_choices(&self, code: &str, l: &EcoLand) -> Vec<(i64, &EcoPlace, &EcoBuilding)> {
        let mut choices = vec![];
        for p in self.places.iter().filter(|p| p.land == code) {
            let access = p.access_after(20);
            for b in &p.buildings {
                let k = b.info();
                if k.public() || b.is_informal() || b.size == 0 {
                    continue;
                }
                // Nobody builds a factory where the roads are full.
                if k.needs_roads() && access < 1000 {
                    continue;
                }
                let full = eco_part(b.staff, 1000, b.posts().max(1));
                let gain = self.yield_of(b, l);
                if full < 850 || b.sold < 880 || gain <= 0 {
                    continue;
                }
                let gain = if p.wants_tools(b) {
                    eco_part(gain, l.lead(), l.lead_of(b))
                } else {
                    gain
                };
                // Empty posts and unsold goods put investors off by degrees.
                let ease = (full - 850).min(150) * (b.sold - 880).min(100) / 150 + 1;
                let worth = eco_part(b.level_cost(l.cost), b.size, 100) / 1000;
                let score = eco_part(worth.max(1), gain.min(6000) * gain.min(6000), 1_000_000);
                choices.push(((score * ease / 100).max(1), p, b));
            }
        }
        choices
    }
    /// A government left to itself adds to what it runs or pays for, in step with its size.
    fn public_choices(&self, code: &str, l: &EcoLand) -> Vec<(i64, &EcoPlace, &EcoBuilding)> {
        let mut choices = vec![];
        for p in self.places.iter().filter(|p| p.land == code) {
            let crowded = p.access_after(50) < 1000;
            for b in &p.buildings {
                let k = b.info();
                let served = [ECO_LOCAL[1], ECO_LOCAL[3], ECO_LOCAL[4], "electricity"];
                let serves =
                    k.main < ECO_GOODS && served.contains(&eco_table().goods[k.main].id.as_str());
                if serves && b.size > 0 && b.staff * 100 > b.posts() * 90 {
                    let worth = eco_part(b.level_cost(l.cost), b.size, 100) / 1000;
                    // Where roads fill up, railways and haulage come first.
                    let first = if crowded && k.is_road() { 5 } else { 1 };
                    choices.push((worth.max(1) * first, p, b));
                }
            }
        }
        choices
    }
    /// Once a month: what stands empty for long is given up.
    pub(super) fn close_month(&mut self) {
        self.choose_methods();
        self.apply_gains();
        for p in &mut self.places {
            let land = self.lands.get_mut(&p.land).expect("a country");
            let learned = land.learning(p.schooling) * 100 / 13;
            for b in &mut p.buildings {
                if b.info().public() || b.is_informal() {
                    continue;
                }
                b.skill += eco_part(b.skill, learned, 1_000_000);
                if !b.fixed {
                    b.renew_method(&land.known);
                }
                let empty = b.posts() - b.staff;
                if b.profit < 0 && empty * 20 > b.posts() {
                    let levels = eco_part(empty, 100, b.recipe().all_posts);
                    b.size = (b.size - levels / 25 - 1).max(1);
                }
                if b.size == 1 && b.cash < 0 && b.staff < 20 {
                    // The lenders of a bankrupt business lose their money.
                    land.pool += std::mem::take(&mut b.cash);
                }
            }
        }
    }
}
impl EcoBuilding {
    /// Change to the next main method once people produce nearly what it promises. Output stays
    /// the same on that day; what it uses and whom it employs change.
    fn renew_method(&mut self, known: &std::collections::BTreeSet<String>) {
        let k = self.info();
        let next = [self.method[0] + 1, self.method[1], self.method[2]];
        let Some(m) = k.methods[0].get(usize::from(next[0])) else {
            return;
        };
        if !m.needs.is_empty() && !known.contains(&m.needs) {
            return;
        }
        let made = |r: &EcoRecipe| r.out.iter().map(|o| o.1).sum::<i64>() / r.all_posts.max(1);
        let (now, then) = (made(self.recipe()), made(k.recipe(next)).max(1));
        let skill = eco_part(self.skill, now, then);
        if skill >= ECO_ONE * 6 / 10 {
            self.skill = skill;
            self.method = next;
        }
    }
}
