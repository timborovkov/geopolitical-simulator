//! Builds the opening population from the country tables and any list of provinces.
use super::month::LivingBook;
use super::*;

/// One province as the generator needs it.
struct Ground {
    id: String,
    people: i64,
    /// Output a head against the country's average, in thousandths.
    wealth: i64,
    infrastructure: i32,
    at: [i32; 2],
    farming: bool,
    industry: i64,
}

/// Fill a table so that its rows and columns come close to the wanted sums, starting from
/// how well each pair fits. Columns are met exactly.
pub(super) fn balance(rows: &[i64], columns: &[i64], fit: &[Vec<i64>]) -> Vec<Vec<i64>> {
    let mut w: Vec<Vec<i128>> = fit
        .iter()
        .map(|r| r.iter().map(|v| i128::from(*v) << 20).collect())
        .collect();
    for _ in 0..24 {
        for (row, want) in w.iter_mut().zip(rows) {
            let sum: i128 = row.iter().sum::<i128>().max(1);
            for v in row {
                *v = *v * (i128::from(*want) << 12) / sum;
            }
        }
        for (k, want) in columns.iter().enumerate() {
            let sum: i128 = w.iter().map(|r| r[k]).sum::<i128>().max(1);
            for r in &mut w {
                r[k] = r[k] * (i128::from(*want) << 12) / sum;
            }
        }
    }
    let mut out = vec![vec![0; columns.len()]; rows.len()];
    for (k, want) in columns.iter().enumerate() {
        let weights: Vec<i64> = w.iter().map(|r| r[k] as i64).collect();
        if weights.iter().sum::<i64>() > 0 {
            for (row, v) in out.iter_mut().zip(apportion((*want).max(0), &weights)) {
                row[k] = v;
            }
        } else if let Some(first) = out.first_mut() {
            first[k] = (*want).max(0);
        }
    }
    out
}
/// Thousandths of each age band who work or look for work, before the country's own rate.
const WORKING_AGES: [i64; AGE_BANDS] = [
    0, 0, 0, 300, 660, 800, 830, 840, 840, 820, 760, 620, 420, 180, 80, 30, 10,
];
/// How many of each age band work or look for work, in thousandths, so that the country's
/// published share of people from 15 to 64 comes out.
pub(super) fn activity(facts: &LandFacts) -> [i64; AGE_BANDS] {
    let able: i64 = facts.ages[3..13].iter().sum::<i64>().max(1);
    let plain: i64 = (3..13)
        .map(|i| facts.ages[i] * WORKING_AGES[i])
        .sum::<i64>()
        / able;
    std::array::from_fn(|i| (WORKING_AGES[i] * facts.active / plain.max(1)).min(970))
}
/// Everybody in a country who works or looks for work, of any age.
pub fn land_workforce(facts: &LandFacts) -> i64 {
    let of_ages: i64 = facts
        .ages
        .iter()
        .zip(activity(facts))
        .map(|(n, a)| n * a)
        .sum();
    (i128::from(facts.people) * i128::from(of_ages) / 10_000_000) as i64
}
/// Millionths of all jobs by kind at the start, from the three published sectors.
pub(super) fn job_mix(facts: &LandFacts) -> [i32; 6] {
    let sum: i64 = facts.work.iter().sum::<i64>().max(1);
    let [farm, industry, services] = facts.work.map(|v| v * 1_000_000 / sum);
    let public = (60_000 + services / 8).min(services * 45 / 100);
    let professional = 20_000 + i64::from(facts.school[2]) * 170;
    let owner = 25_000 + facts.own_account.min(300) * 125;
    // Half of the owners and a tenth of the professionals come from industry.
    let professional = professional.min(services / 5);
    let owner = owner.min(services / 5);
    let from_industry = (owner / 2 + professional / 10).min(industry / 4);
    let service = services - public - professional - owner + from_industry;
    [
        farm,
        industry - from_industry,
        service,
        public,
        professional,
        owner,
    ]
    .map(|v| v as i32)
}
/// Which jobs each kind of papers leads to, against citizens.
pub(super) fn openness(papers: PopPapers) -> [i64; POP_JOBS] {
    match papers {
        PopPapers::Citizen => [100, 100, 100, 100, 100, 100, 0, 100],
        PopPapers::Resident => [90, 130, 130, 35, 75, 80, 0, 140],
        PopPapers::Refugee => [100, 70, 90, 5, 25, 30, 0, 320],
        PopPapers::Without => [170, 150, 150, 0, 10, 20, 0, 120],
    }
}
fn urban_shares(facts: &LandFacts, grounds: &[Ground]) -> Vec<i32> {
    let all: i64 = grounds.iter().map(|g| g.people).sum::<i64>().max(1);
    let lean: Vec<i64> = grounds
        .iter()
        .map(|g| {
            (g.wealth - 1000).clamp(-600, 1500) / 4 + i64::from(g.infrastructure) * 5
                - if g.farming { 40 } else { 0 }
        })
        .collect();
    // Whoever lives in a named city lives in a town.
    let least: Vec<i64> = grounds
        .iter()
        .map(|g| {
            let hubs = city_group(&g.id).map_or(&[][..], |c| &c.hubs[..]);
            let named: i64 = hubs.iter().map(|h| i64::from(h.people)).sum();
            (named * 1_000_000 / g.people.max(1) + 30).clamp(40, 990)
        })
        .collect();
    let mut level = 0i64;
    let at = |level: i64, k: usize| (level + lean[k]).clamp(least[k], 990);
    let mut step = 1024;
    // The one level at which the provinces average the published share.
    for _ in 0..12 {
        let mean: i64 = grounds
            .iter()
            .enumerate()
            .map(|(k, g)| g.people * at(level, k))
            .sum::<i64>()
            / all;
        if mean < i64::from(facts.urban) {
            level += step;
        } else {
            level -= step;
        }
        step = (step / 2).max(1);
    }
    (0..lean.len()).map(|k| at(level, k) as i32).collect()
}
/// How well a home of one people fits a province.
fn homeliness(row: &PeopleRow, g: &Ground, towns: i32) -> i64 {
    let mut w = if row.homes.is_empty() { 1000 } else { 0 };
    for [x, y, radius, weight] in &row.homes {
        let away = province_distance([*x as i32, *y as i32], g.at).isqrt() * 111 / 10;
        // A province is a wide place, so its middle can lie well outside a small homeland.
        let reach = (*radius).max(60);
        let near = away * 1000 / reach;
        let near = near * near / 1000;
        let near = (near * near / 1000).min(1_000_000);
        w += *weight * 1_000_000 / (1000 + near);
    }
    let lean = 1000 + i64::from(towns - 500) * row.town / 100;
    (w * lean.max(100) / 1000).max(1)
}
fn faith_mix(row: &PeopleRow) -> Vec<(FaithId, i32)> {
    let mut all: Vec<(FaithId, i64)> = row
        .faiths
        .iter()
        .filter_map(|(id, v)| Some((FaithId::find(id)?, *v)))
        .filter(|(_, v)| *v > 0)
        .collect();
    all.sort_by_key(|(id, v)| (-*v, *id));
    all.truncate(MAX_FAITHS);
    if all.is_empty() {
        return vec![];
    }
    let weights: Vec<i64> = all.iter().map(|(_, v)| *v).collect();
    all.iter()
        .zip(apportion(1000, &weights))
        .map(|((id, _), v)| (*id, v as i32))
        .collect()
}
/// Average living of somebody with the average income of a country, 0 to 100.
pub(super) fn income_living(income: i64) -> i32 {
    // 9.2 points for every doubling above 400 dollars of 2021 a year.
    let mut v = income.max(400) * 1000 / 400;
    let mut points = 0;
    while v >= 2000 {
        v /= 2;
        points += 92;
    }
    ((points + (v - 1000) * 92 / 1000) / 10).clamp(2, 80) as i32
}
/// Opening savings of a community in hundredths of a year's income.
fn opening_savings(living: i32) -> u16 {
    (living * 2).clamp(5, 200) as u16
}

impl PopulationState {
    /// Everybody at the start. `people` holds the residents of each country that the
    /// household ledger counts; the others come from the published table.
    pub(crate) fn opening(state: &StrategyState, people: &BTreeMap<String, i64>) -> Self {
        let mut out = Self::default();
        let mut lands: BTreeMap<String, Vec<&ProvinceProfile>> = BTreeMap::new();
        for id in state.provinces.provinces.keys() {
            let rows = lands.entry(home_land(id).into()).or_default();
            rows.extend(province_profile(id));
        }
        for (code, rows) in lands {
            let Some(facts) = land_facts(&code) else {
                continue;
            };
            let total = people.get(&code).copied().unwrap_or(facts.people);
            let grounds: Vec<Ground> = if rows.is_empty() {
                vec![Ground {
                    id: code.clone(),
                    people: total,
                    wealth: 1000,
                    infrastructure: state.province(&code).map_or(40, |p| p.infrastructure),
                    at: facts.at,
                    farming: false,
                    industry: 0,
                }]
            } else {
                let weights: Vec<i64> = rows.iter().map(|p| i64::from(p.people.max(1))).collect();
                rows.iter()
                    .zip(apportion(total, &weights))
                    .map(|(p, people)| Ground {
                        id: p.id.clone(),
                        people,
                        wealth: i64::from(p.economy) * 1000 / i64::from(p.people.max(1)),
                        infrastructure: p.infrastructure,
                        at: p.at,
                        farming: p.special(Good::Grain),
                        industry: state.province(&p.id).map_or(0, |p| i64::from(p.industry())),
                    })
                    .collect()
            };
            out.countries.insert(
                code.clone(),
                CountryPeople {
                    first: PopReference::default(),
                    mix: job_mix(facts),
                    months: vec![],
                    years: vec![total],
                    fallen: 0,
                    power: 0,
                    wants: vec![],
                    customs: vec![],
                    first_voice: vec![],
                    classes: vec![],
                    cells: vec![],
                    first_cells: vec![],
                    fed: 0,
                    drive: 0,
                    guest_drive: 0,
                    draw: 0,
                    danger: 0,
                    borders: BorderService::default(),
                    guard_paid: 0,
                    pension: PensionScheme::default(),
                    bound: 0,
                    first_bound: 0,
                    first_groups: [0; 8],
                    sent: 0,
                    first_sent: 0,
                    hungry: 0,
                    sent_told: 0,
                    came_from: BTreeMap::new(),
                    went_to: BTreeMap::new(),
                    settled: 0,
                },
            );
            for (id, p) in settle_land(&code, facts, &grounds) {
                out.provinces.insert(id, p);
            }
        }
        // Lives are compared across the world, so they are set when everybody is in place.
        let lives = LivingBook::opening(state, &out);
        for (id, p) in &mut out.provinces {
            for c in &mut p.communities {
                let living = lives.target(id, c);
                c.living = living as u8;
                c.hopes = (living + 2) as u8;
                c.savings = opening_savings(living);
            }
        }
        let PopulationState {
            provinces,
            countries,
            ..
        } = &mut out;
        for (code, book) in countries {
            let mut sums = [0_i64; 4];
            for p in provinces.values().filter(|p| &p.counted_for == code) {
                let n = p.count();
                sums[0] += n;
                sums[1] += n * i64::from(p.mean(|c| c.schooling.into()));
                sums[2] += n * i64::from(p.mean(|c| c.living.into()));
                sums[3] += n * i64::from(p.towns);
            }
            let mean = |v: i64| (v / sums[0].max(1)) as i32;
            book.first = PopReference {
                schooling: mean(sums[1]),
                living: mean(sums[2]),
                towns: mean(sums[3]),
            };
        }
        out
    }
}
fn settle_land(code: &str, facts: &LandFacts, grounds: &[Ground]) -> Vec<(String, ProvincePeople)> {
    let towns = urban_shares(facts, grounds);
    let fallback;
    let rows: &[PeopleRow] = match people_rows(code) {
        Some(l) if !l.peoples.is_empty() => &l.peoples,
        _ => {
            fallback = [PeopleRow {
                people: "other_european".into(),
                share: 1000,
                faiths: BTreeMap::new(),
                homes: vec![],
                town: 0,
                abroad: 0,
                without: 0,
                refugee: 0,
            }];
            &fallback
        }
    };
    let mut strays: Vec<PeopleRow> = vec![];
    for e in grounds
        .iter()
        .filter_map(|g| province_exception(&g.id))
        .flatten()
    {
        if rows.iter().chain(&strays).all(|r| r.people != e.people) {
            strays.extend(stray_people(&e.people));
        }
    }
    let joined;
    let rows = if strays.is_empty() {
        rows
    } else {
        joined = [rows, &strays].concat();
        &joined[..]
    };
    let total: i64 = grounds.iter().map(|g| g.people).sum();
    let shares: Vec<i64> = rows.iter().map(|r| r.share.max(1)).collect();
    let mut wanted = apportion(total, &shares);
    // Provinces with a known composition are filled first and the rest share what is left.
    let mut columns: Vec<i64> = grounds.iter().map(|g| g.people).collect();
    let mut fixed = vec![vec![0; grounds.len()]; rows.len()];
    for (k, g) in grounds.iter().enumerate() {
        let Some(known) = province_exception(&g.id) else {
            continue;
        };
        let weights: Vec<i64> = rows
            .iter()
            .map(|r| {
                known
                    .iter()
                    .filter(|e| e.people == r.people)
                    .map(|e| e.share)
                    .sum()
            })
            .collect();
        if weights.iter().sum::<i64>() == 0 {
            continue;
        }
        for (i, v) in apportion(g.people, &weights).into_iter().enumerate() {
            fixed[i][k] = v;
            wanted[i] = (wanted[i] - v).max(0);
        }
        columns[k] = 0;
    }
    let fit: Vec<Vec<i64>> = rows
        .iter()
        .map(|r| {
            grounds
                .iter()
                .zip(&towns)
                .map(|(g, t)| homeliness(r, g, *t))
                .collect()
        })
        .collect();
    let mut settled = balance(&wanted, &columns, &fit);
    for (row, extra) in settled.iter_mut().zip(&fixed) {
        for (v, x) in row.iter_mut().zip(extra) {
            *v += x;
        }
    }
    let active = activity(facts);
    let places: Vec<(&str, i64)> = grounds.iter().map(|g| (g.id.as_str(), g.people)).collect();
    let ages = ages::ages_by_province(&facts.ages, &places);
    let mut out: Vec<(String, ProvincePeople)> = grounds
        .iter()
        .enumerate()
        .map(|(k, g)| {
            let mut communities = vec![];
            for (r, row) in rows.iter().zip(&settled) {
                let Some(people) = PeopleId::find(&r.people) else {
                    continue;
                };
                let citizens = (1000 - r.abroad - r.without - r.refugee).max(0);
                let split = apportion(row[k], &[citizens, r.abroad, r.refugee, r.without]);
                for (papers, n) in PopPapers::ALL.iter().zip(split) {
                    if n > 0 {
                        communities.push(settlers(people, *papers, faith_mix(r), n, &ages[k]));
                    }
                }
            }
            gather(
                &mut communities,
                (g.people / 500).max(MIN_COMMUNITY),
                MAX_COMMUNITIES,
            );
            (
                g.id.clone(),
                ProvincePeople {
                    counted_for: code.into(),
                    communities,
                    towns: towns[k],
                    posts: [0; POP_JOBS],
                    homes: g.people * 102 / 100,
                    month: PopFlows::default(),
                    market: None,
                },
            )
        })
        .collect();
    // Jobs: sectors over provinces first, then over the communities of each province.
    let mix = job_mix(facts).map(i64::from);
    let labour: Vec<i64> = out
        .iter()
        .map(|(_, p)| p.communities.iter().map(|c| could_work(c, &active)).sum())
        .collect();
    let all: i64 = labour.iter().sum();
    let idle = all * facts.idle.clamp(0, 600) / 1000;
    let mut sums: Vec<i64> = apportion(all - idle, &mix);
    sums.push(0);
    sums.push(idle);
    let levels: i64 = grounds.iter().map(|g| g.industry).sum::<i64>().max(1);
    let fit: Vec<Vec<i64>> = PopJob::ALL
        .iter()
        .map(|job| {
            grounds
                .iter()
                .zip(&towns)
                .zip(&labour)
                .map(|((g, towns), n)| {
                    let (town, country) = (i64::from(*towns), 1000 - i64::from(*towns));
                    let rich = g.wealth.clamp(300, 3000);
                    let weight = match job {
                        PopJob::Farm => {
                            (country * country / 1000 + 5) * if g.farming { 3 } else { 2 }
                        }
                        PopJob::Industry => {
                            300 + town / 2 + g.industry * 1000 * all / levels / (*n).max(1) / 2
                        }
                        PopJob::Service | PopJob::Owner => 200 + town * rich / 1000,
                        PopJob::Public => 900 + town / 5,
                        PopJob::Professional => 100 + town * rich / 1000 * rich / 1000,
                        PopJob::Bound => 0,
                        PopJob::Idle => 1_000_000 / rich,
                    };
                    (*n / 1000 + 1) * weight
                })
                .collect()
        })
        .collect();
    let spread = balance(&sums, &labour, &fit);
    for (k, (_, p)) in out.iter_mut().enumerate() {
        let jobs: Vec<i64> = spread.iter().map(|r| r[k]).collect();
        share_jobs(&mut p.communities, &jobs, &active);
        for job in PopJob::PAID {
            p.posts[job as usize] = p.doing(job);
        }
        let local = (grounds[k].wealth - 1000).clamp(-600, 1000) / 5;
        for c in &mut p.communities {
            let papers = match c.papers {
                PopPapers::Refugee | PopPapers::Without => 700,
                _ => 1000,
            };
            c.schooling = ((i64::from(facts.school[0]) * (1000 + local) / 1000 * papers / 1000)
                .clamp(5, 990)) as u16;
        }
    }
    out
}
/// Everybody in a community who would work, given the habits of the country.
pub(super) fn could_work(c: &Community, active: &[i64; AGE_BANDS]) -> i64 {
    c.ages
        .iter()
        .zip(active)
        .map(|(n, a)| i64::from(*n) * a)
        .sum::<i64>()
        / 1000
}
fn share_jobs(communities: &mut [Community], jobs: &[i64], active: &[i64; AGE_BANDS]) {
    let labour: Vec<i64> = communities.iter().map(|c| could_work(c, active)).collect();
    let fit: Vec<Vec<i64>> = (0..POP_JOBS)
        .map(|j| {
            communities
                .iter()
                .zip(&labour)
                .map(|(c, n)| openness(c.papers)[j] * (n / 100 + 1))
                .collect()
        })
        .collect();
    let split = balance(jobs, &labour, &fit);
    for (k, c) in communities.iter_mut().enumerate() {
        c.work = std::array::from_fn(|j| split[j][k] as u32);
    }
}
fn settlers(
    people: PeopleId,
    papers: PopPapers,
    faiths: Vec<(FaithId, i32)>,
    n: i64,
    ages: &[i64],
) -> Community {
    let ages = apportion(n, ages);
    Community {
        people,
        papers,
        faiths,
        ages: std::array::from_fn(|i| ages[i] as u32),
        work: [0; POP_JOBS],
        living: 40,
        hopes: 42,
        radical: 11,
        loyal: 14,
        schooling: 0,
        savings: 0,
        trades: vec![],
    }
}
/// Weighted mean of two figures, rounded down.
fn blend(a: i64, x: i64, b: i64, y: i64) -> i64 {
    // To the nearest, so that many small arrivals do not wear an average down.
    (a * x + b * y + (a + b) / 2) / (a + b)
}
impl Community {
    /// Take in another group of people. Who they are is decided by the larger part.
    pub(super) fn absorb(&mut self, o: &Self) {
        let (a, b) = (self.count(), o.count());
        if b == 0 {
            return;
        }
        if a == 0 {
            let mine = std::mem::take(&mut self.trades);
            *self = o.clone();
            for t in mine {
                self.add_trade(t);
            }
            return;
        }
        let mut mix: BTreeMap<FaithId, i64> = BTreeMap::new();
        let lists = if self.faiths == o.faiths {
            // The common case: the same mix on both sides stays as it is.
            &[][..]
        } else {
            &[(&self.faiths, a), (&o.faiths, b)][..]
        };
        for (list, n) in lists {
            for (f, v) in *list {
                *mix.entry(*f).or_default() += i64::from(*v) * *n;
            }
        }
        let mut mix: Vec<(FaithId, i64)> = mix.into_iter().filter(|(_, v)| *v > 0).collect();
        mix.sort_by_key(|(id, v)| (-*v, *id));
        mix.truncate(MAX_FAITHS);
        if !mix.is_empty() {
            let weights: Vec<i64> = mix.iter().map(|(_, v)| *v).collect();
            self.faiths = mix
                .iter()
                .zip(apportion(1000, &weights))
                .filter(|(_, v)| *v > 0)
                .map(|((id, _), v)| (*id, v as i32))
                .collect();
        }
        let of = |x: u8, y: u8| blend(a, x.into(), b, y.into()) as u8;
        self.living = of(self.living, o.living);
        self.hopes = of(self.hopes, o.hopes);
        self.radical = of(self.radical, o.radical);
        self.loyal = of(self.loyal, o.loyal);
        self.schooling = blend(a, self.schooling.into(), b, o.schooling.into()) as u16;
        self.savings = blend(a, self.savings.into(), b, o.savings.into()) as u16;
        for (x, y) in self.ages.iter_mut().zip(o.ages) {
            *x += y;
        }
        for (x, y) in self.work.iter_mut().zip(o.work) {
            *x += y;
        }
        self.join_trades(o);
    }
}
/// Join the smallest communities to their nearest relatives, so that every province stays
/// within its limits, and put the largest first. Nobody is lost.
pub(super) fn gather(list: &mut Vec<Community>, floor: i64, most: usize) {
    // One entry for each people under each kind of papers.
    list.sort_by_key(|c| (c.people, c.papers));
    let mut merged: Vec<Community> = Vec::with_capacity(list.len());
    for c in list.drain(..) {
        match merged.last_mut() {
            Some(last) if last.people == c.people && last.papers == c.papers => last.absorb(&c),
            _ => merged.push(c),
        }
    }
    // Heads are counted once and kept beside the list; counting is most of the work here.
    let mut merged: Vec<(i64, Community)> = merged.into_iter().map(|c| (c.count(), c)).collect();
    while merged.len() > 1 {
        let least = (0..merged.len())
            .min_by_key(|i| {
                let (n, c) = &merged[*i];
                (*n, std::cmp::Reverse((c.people, c.papers)))
            })
            .expect("not empty");
        if merged.len() <= most && merged[least].0 >= floor {
            break;
        }
        let (n, small) = merged.swap_remove(least);
        let (total, near) = merged
            .iter_mut()
            .max_by_key(|(n, c)| {
                (
                    c.people.closeness(small.people) * 2 + i32::from(c.papers == small.papers),
                    *n,
                    std::cmp::Reverse((c.people, c.papers)),
                )
            })
            .expect("not empty");
        near.absorb(&small);
        *total += n;
    }
    merged.sort_by_key(|(n, c)| (-*n, c.people, c.papers));
    let merged = merged.into_iter().map(|(_, c)| c).collect();
    *list = merged;
}
