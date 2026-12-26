//! Work: who can do it, who offers it, and how the two meet.
//!
//! [`LabourMarket`] is the seam to the economy. Whatever decides about production answers
//! three questions; the population answers with [`World::labour_supply`] and
//! [`World::consumer_groups`]. Until a production model answers, [`PlainLabourMarket`]
//! offers as many jobs as the country has people to fill, minus its usual unemployment.
use super::month::HomeRates;
use super::*;

/// What a production model must answer.
pub trait LabourMarket {
    /// Jobs on offer by [`PopJob`]. Forced labour and unemployment are not offers.
    fn posts(&self, province: &str) -> [i64; POP_JOBS];
    /// Pay by [`PopJob`] in thousandths of the national average.
    fn pay(&self, province: &str) -> [i32; POP_JOBS];
    /// What everyday goods cost against the start, in thousandths.
    fn prices(&self, country: &str) -> i32;
}
/// People a production model can count on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LabourSupply {
    /// People of each [`PopJob`], the unemployed last.
    pub people: [i64; POP_JOBS],
    /// Thousandths of the adults with upper secondary schooling.
    pub schooling: i32,
}
/// Households that live on the same kind of work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumerGroup {
    pub job: PopJob,
    /// Workers and the people who depend on them.
    pub people: i64,
    /// Pay of one worker in thousandths of the national average.
    pub pay: i32,
    pub living: i32,
}
/// Pay by job against the average, before the wealth of the province.
const PAY: [i32; POP_JOBS] = [550, 950, 800, 1100, 2000, 2600, 150, 150];

/// Jobs without a production model: they follow the people, the budget and the industry.
#[derive(Clone, Debug, Default)]
pub struct PlainLabourMarket {
    offers: BTreeMap<String, [i64; POP_JOBS]>,
}
impl LabourMarket for PlainLabourMarket {
    fn posts(&self, province: &str) -> [i64; POP_JOBS] {
        self.offers.get(province).copied().unwrap_or_default()
    }
    fn pay(&self, province: &str) -> [i32; POP_JOBS] {
        let wealth = province_wealth(province).clamp(400, 2500);
        PAY.map(|v| v * (1000 + wealth) / 2000)
    }
    fn prices(&self, _country: &str) -> i32 {
        1000
    }
}
/// Output a head of a province against its country, in thousandths.
pub(super) fn province_wealth(province: &str) -> i32 {
    province_profile(province).map_or(1000, |p| p.economy * 1000 / p.people.max(1))
}
/// Move the jobs of a country from the land to the towns, a little every month.
fn shift_mix(mix: &mut [i32; 6], rich: bool) {
    // About two percent of the farm jobs a year.
    let off_land = mix[0] * 18 / 10_000;
    let out_of_works = if rich { mix[1] * 8 / 10_000 } else { 0 };
    let gone = off_land + out_of_works;
    mix[0] -= off_land;
    mix[1] -= out_of_works;
    let gains = [
        0,
        if rich { 0 } else { off_land * 35 / 100 },
        0,
        gone * 6 / 100,
        gone * 14 / 100,
        gone * 4 / 100,
    ];
    for (m, g) in mix.iter_mut().zip(gains) {
        *m += g;
    }
    mix[2] = 1_000_000 - mix[0] - mix[1] - mix[3] - mix[4] - mix[5];
}

impl World {
    /// Thousandths of the workforce of a country without work when nothing special happens.
    fn usual_idle(&self, code: &str) -> i64 {
        let base = land_facts(code).map_or(80, |f| f.idle);
        let id = CountryId(code.into());
        let more = if self.countries.contains_key(&id) {
            i64::from(self.tax_drag(&id))
        } else {
            self.st()
                .minors
                .get(code)
                .map_or(0, |m| i64::from(30 - m.stability).max(0))
        };
        (base + more).clamp(10, 600)
    }
    /// Jobs of every province for the coming month.
    pub(super) fn plain_labour_market(
        &self,
        content: &Content,
        pop: &mut PopulationState,
    ) -> PlainLabourMarket {
        let state = self.st();
        let mut lands: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
        for (id, p) in pop.provinces.iter().filter(|(_, p)| p.market.is_none()) {
            lands.entry(p.counted_for.as_str()).or_default().push(id);
        }
        let mut offers = BTreeMap::new();
        for (code, provinces) in lands {
            let Some(book) = pop.countries.get_mut(code) else {
                continue;
            };
            let rich = land_facts(code).is_some_and(|f| f.income > 20_000);
            shift_mix(&mut book.mix, rich);
            let labour: Vec<i64> = provinces
                .iter()
                .map(|id| pop.provinces[*id].labour())
                .collect();
            let all: i64 = labour.iter().sum();
            let busy = all * (1000 - self.usual_idle(code)) / 1000;
            let mut wanted = book.mix.map(i64::from);
            let id = CountryId(code.into());
            if let (Some(c), Some(d)) = (self.countries.get(&id), content.country(&id)) {
                // Public service follows the budget, and industry its own size.
                let before = i64::from(d.services.units().max(1) as i32);
                wanted[3] = wanted[3] * (before + i64::from(c.services)) / (2 * before);
                let (now, first) = provinces
                    .iter()
                    .filter_map(|p| state.province(p))
                    .fold((0, 0), |(a, b), p| (a + p.industry(), b + p.founded));
                if first > 0 {
                    let change = i64::from((now - first) * 1000 / first).clamp(-500, 1000);
                    wanted[1] += wanted[1] * change / 3000;
                }
            }
            let sums = apportion(busy.max(0), &wanted);
            let idle_share = |p: &ProvincePeople, n: i64| p.doing(PopJob::Idle) * 1000 / n.max(1);
            let mean_idle = provinces
                .iter()
                .map(|p| pop.provinces[*p].doing(PopJob::Idle))
                .sum::<i64>()
                * 1000
                / all.max(1);
            let roads = |p: &str| {
                state
                    .province(p)
                    .map_or(40, |p| i64::from(p.infrastructure))
            };
            let mean_roads = provinces
                .iter()
                .zip(&labour)
                .map(|(p, n)| roads(p) * n)
                .sum::<i64>()
                / all.max(1);
            // New jobs open where jobs already are, a little more where roads are good and
            // where people look for work.
            let pulls: Vec<i64> = provinces
                .iter()
                .zip(&labour)
                .map(|(id, n)| {
                    let p = &pop.provinces[*id];
                    let slack = (idle_share(p, *n) - mean_idle) * 20;
                    100_000 + (roads(id) - mean_roads) * 2 + slack.clamp(-400, 400)
                })
                .collect();
            let mut table = vec![[0; POP_JOBS]; provinces.len()];
            for (j, sum) in sums.iter().enumerate() {
                let weights: Vec<i64> = provinces
                    .iter()
                    .zip(&pulls)
                    .map(|(id, pull)| (pop.provinces[*id].posts[j] + 1) * pull / 100)
                    .collect();
                for (row, v) in table.iter_mut().zip(apportion(*sum, &weights)) {
                    row[j] = v;
                }
            }
            for (id, row) in provinces.iter().zip(table) {
                offers.insert((*id).clone(), row);
            }
        }
        PlainLabourMarket { offers }
    }
    /// People of a province by what they do or could do.
    pub fn labour_supply(&self, province: &str) -> LabourSupply {
        self.strategy
            .as_ref()
            .and_then(|s| s.province_people(province))
            .map_or_else(LabourSupply::default, |p| LabourSupply {
                people: std::array::from_fn(|j| p.doing(PopJob::ALL[j])),
                schooling: p.mean(|c| c.schooling.into()),
            })
    }
    /// The households of a country by the work they live on.
    pub fn consumer_groups(&self, country: &str) -> Vec<ConsumerGroup> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let mut people = [0; POP_JOBS];
        let mut living = [0; POP_JOBS];
        let mut pay = [0; POP_JOBS];
        let market = PlainLabourMarket::default();
        for (id, p) in state.peopled(country) {
            let wages = market.pay(id);
            for c in &p.communities {
                let (all, labour) = (c.count(), c.labour().max(1));
                for (j, n) in c.work.iter().enumerate() {
                    let with_family = all * i64::from(*n) / labour;
                    people[j] += with_family;
                    living[j] += with_family * i64::from(c.living);
                    pay[j] += with_family * i64::from(wages[j]);
                }
            }
        }
        PopJob::ALL
            .iter()
            .enumerate()
            .filter(|(j, _)| people[*j] > 0)
            .map(|(j, job)| ConsumerGroup {
                job: *job,
                people: people[j],
                pay: (pay[j] / people[j]) as i32,
                living: (living[j] / people[j]) as i32,
            })
            .collect()
    }
}
/// Take `total` people out of `held`, in proportion; nobody gives more than they have.
pub(super) fn take_from(total: i64, held: &[i64]) -> Vec<i64> {
    let sum: i64 = held.iter().sum();
    share_out(total.min(sum), held)
}
/// Split `total` in proportion to `weights` by rounding the running sum. The parts add up
/// exactly, and none is a whole person or more away from its share. It needs no sorting,
/// which matters where thousands of small groups are split over ages and jobs.
pub(super) fn share_out(total: i64, weights: &[i64]) -> Vec<i64> {
    let sum: i128 = weights.iter().map(|w| i128::from(*w)).sum();
    if sum <= 0 || total <= 0 {
        return vec![0; weights.len()];
    }
    let (mut run, mut before) = (0_i128, 0_i64);
    weights
        .iter()
        .map(|w| {
            run += i128::from(*w);
            let upto = i128::from(total) * run + sum / 2;
            // Nearly every split fits into the fast division.
            let upto = match (i64::try_from(upto), i64::try_from(sum)) {
                (Ok(a), Ok(b)) => a / b,
                _ => (upto / sum) as i64,
            };
            upto - std::mem::replace(&mut before, upto)
        })
        .collect()
}
/// Which of the months round a small rate up: evenly spread, so that a province whose
/// towns hold a few thousandths of its people grows them at the same pace in every
/// campaign and does not drift by luck.
pub(super) fn even_draw(month: u64, place: u64) -> u64 {
    (month * 618_034 + place % 1_000_000) % 1_000_000
}
/// Fill and empty the jobs of one province for a month.
pub(super) fn work_month(
    p: &mut ProvincePeople,
    offers: [i64; POP_JOBS],
    rates: &HomeRates,
    draw: u64,
) {
    if let Some(market) = p.market {
        // The economy fills the posts every week; here people come of age and retire.
        for c in &mut p.communities {
            c.resize_trades(could_work(c, &rates.active));
        }
        p.owners_month(true);
        p.show_all();
        settle_towns(p, market.farm.into(), rates, draw);
        return;
    }
    p.posts = offers;
    let farm_before = p.doing(PopJob::Farm) * 1_000_000 / p.labour().max(1);
    for c in &mut p.communities {
        let able = could_work(c, &rates.active);
        let over = c.labour() - able;
        if over < 0 {
            c.work[PopJob::Idle as usize] += (-over) as u32;
            continue;
        }
        let held: Vec<i64> = c.work.iter().map(|v| i64::from(*v)).collect();
        for (v, n) in c.work.iter_mut().zip(take_from(over, &held)) {
            *v -= n as u32;
        }
    }
    let idle = PopJob::Idle as usize;
    let filled: [i64; POP_JOBS] = std::array::from_fn(|j| p.doing(PopJob::ALL[j]));
    for job in PopJob::PAID {
        let j = job as usize;
        let excess = filled[j] - offers[j];
        if excess <= 0 {
            continue;
        }
        let sacked = excess.min(filled[j] * 8 / 100 + 1);
        let held: Vec<i64> = p.communities.iter().map(|c| c.doing(job)).collect();
        for (c, n) in p.communities.iter_mut().zip(take_from(sacked, &held)) {
            c.work[j] -= n as u32;
            c.work[idle] += n as u32;
        }
    }
    // The best jobs are filled first; farms take whoever is left.
    for job in [
        PopJob::Professional,
        PopJob::Public,
        PopJob::Owner,
        PopJob::Industry,
        PopJob::Service,
        PopJob::Farm,
    ] {
        let j = job as usize;
        let mut open = offers[j] - filled[j];
        if open <= 0 {
            continue;
        }
        open = open.min(open * 30 / 100 + 1);
        for from in [PopJob::Idle, PopJob::Farm] {
            if from == job || open <= 0 {
                continue;
            }
            let k = from as usize;
            // Some people are always between two jobs, and few leave the land at once.
            let (most, of) = if from == PopJob::Idle {
                (50, 100)
            } else {
                (1, 100)
            };
            let fit: Vec<i64> = p
                .communities
                .iter()
                .map(|c| {
                    let skill = match job {
                        PopJob::Professional => i64::from(c.schooling) + 20,
                        PopJob::Public => i64::from(c.schooling) / 2 + 300,
                        _ => 1000,
                    };
                    (c.doing(from) * most / of) * openness(c.papers)[j] * skill / 130_000
                })
                .collect();
            for (c, n) in p.communities.iter_mut().zip(take_from(open, &fit)) {
                let n = n.min(c.doing(from));
                c.work[k] -= n as u32;
                c.work[j] += n as u32;
                open -= n;
            }
        }
    }
    settle_towns(p, farm_before, rates, draw);
}
/// Millionths of a province that can move between village and town in a month, at most and
/// for every ten thousandths that live in towns.
const TOWN_PACE: [i64; 2] = [1000, 25];
/// Of a thousand villagers, how many a year follow school, family and shops into town
/// although the farm still needs them.
const TOWN_PULL: i64 = 4;
impl ProvincePeople {
    /// Change the share in towns by some millionths of the province; what is less than a
    /// thousandth waits for the next change.
    pub(super) fn move_to_town(&mut self, millionths: i64) {
        let Some(m) = &mut self.market else {
            return;
        };
        let share = i64::from(self.towns) * 1000 + i64::from(m.near_town) + millionths;
        let share = share.clamp(0, 995_000);
        self.towns = (share / 1000) as i32;
        m.near_town = (share % 1000) as i32;
    }
}
/// Most families that leave the land move into town. Where there is hardly a town to go to,
/// they take up other work in the village.
fn settle_towns(p: &mut ProvincePeople, farm_before: i64, rates: &HomeRates, draw: u64) {
    let farm = p.market.map_or_else(
        || p.doing(PopJob::Farm) * 1_000_000 / p.labour().max(1),
        |m| p.on_the_land(m),
    );
    let mut shift = (farm_before - farm) * (3 + (rates.facts.income / 1500).min(5)) / 10;
    if p.market.is_some() {
        shift += i64::from(1000 - p.towns) * TOWN_PULL * rates.freedom / 1000 / 12;
    }
    let near = (150 + i64::from(p.towns) * 3).min(1000);
    // Homes and streets take time: a town cannot grow by much more than one in thirty a year.
    // Who cannot move yet does so later.
    let wanted = shift * near / 1000;
    let pace = if p.market.is_some() {
        (i64::from(p.towns.max(50)) * TOWN_PACE[1] / 10).min(TOWN_PACE[0])
    } else {
        i64::MAX
    };
    let part = wanted.clamp(-pace, pace);
    if p.market.is_some() {
        p.move_to_town(part);
    } else {
        let step = whole(part.abs(), (1, 1000), draw) * part.signum();
        p.towns = (i64::from(p.towns) + step).clamp(0, 995) as i32;
    }
    if let Some(m) = &mut p.market {
        let done = if part == wanted {
            farm - farm_before
        } else {
            (farm - farm_before) * part / wanted
        };
        m.farm = (farm_before + done) as i32;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shares_add_up_and_nobody_gives_more_than_they_have() {
        let held = [7, 0, 1, 900_000_000, 13, 2, 450_000_000];
        for total in [0, 1, 2, 5, 23, 999, 1_350_000_022, 1_350_000_023] {
            let parts = take_from(total, &held);
            assert_eq!(parts.iter().sum::<i64>(), total);
            assert!(parts.iter().zip(held).all(|(n, h)| *n >= 0 && *n <= h));
        }
        assert_eq!(take_from(100, &[3, 4]), [3, 4], "no more than there are");
        assert_eq!(take_from(100, &[0, 0]), [0, 0]);
        assert_eq!(share_out(10, &[1, 1, 2]), [3, 2, 5]);
    }

    /// Five years of a small rate end at the same place wherever the campaign started.
    #[test]
    fn small_rates_do_not_drift_by_luck() {
        for place in [0, 7, 123_456_789, u64::MAX / 3] {
            for rate in [40_000, 230_000, 610_000] {
                let steps: i64 = (400..460)
                    .map(|m| whole(rate, (1, 1_000_000), even_draw(m, place)))
                    .sum();
                let fair = rate * 60 / 1_000_000;
                assert!(
                    (steps - fair).abs() <= 1,
                    "{place} {rate}: {steps} for {fair}"
                );
            }
        }
    }
}
