//! One month in the life of everybody: births, deaths, birthdays, work and living.
use super::ledger::{Postings, add_bands};
use super::*;
use crate::demographics::PeoplePosting;

/// Points by which the food of a country goes up and down in ordinary weeks.
const FOOD_SWING: i32 = 5;
/// Rates of one country for a month, worked out once for all its people.
pub(super) struct HomeRates {
    pub facts: &'static LandFacts,
    pub active: [i64; AGE_BANDS],
    /// Number of children and risk of dying against the published rates, in thousandths.
    pub children: i64,
    pub risk: i64,
    /// Percent of the food that is missing.
    pub hunger: i64,
    /// Thousandths of the people who may choose where in the country they live.
    pub freedom: i64,
}
/// Schooling, living and town life at which the published birth and death rates hold.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PopReference {
    pub schooling: i32,
    pub living: i32,
    pub towns: i32,
}
/// How many children people want, on a scale that only serves for comparison.
fn wish(schooling: i64, living: i64, towns: i64) -> i64 {
    (2000 - schooling * 9 / 10) * (1300 - living * 4) / 1000 * (1150 - towns * 3 / 10) / 1000
}
impl HomeRates {
    pub(super) fn births(&self, c: &Community, towns: i32, first: &PopReference) -> i64 {
        let here = wish(c.schooling.into(), c.living.into(), towns.into());
        let usual = wish(
            first.schooling.into(),
            first.living.into(),
            first.towns.into(),
        );
        self.children * here / usual.max(1)
    }
    pub(super) fn deaths(&self, c: &Community, first: &PopReference) -> i64 {
        let poorer = i64::from(first.living - i32::from(c.living));
        let outside = match c.papers {
            PopPapers::Refugee => 250,
            PopPapers::Without => 150,
            _ => 0,
        };
        self.risk * (1000 + (poorer * 8).clamp(-300, 600) + outside) / 1000
    }
}
/// What a month of births, deaths and birthdays did to one community.
pub(super) struct Lives {
    pub births: i64,
    pub deaths: [i64; 3],
    pub into_working: i64,
    pub into_older: i64,
    /// Part of the deaths that hunger caused.
    pub hungry: i64,
}
pub(super) fn live_month(
    c: &mut Community,
    rates: &HomeRates,
    first: &PopReference,
    towns: i32,
    seed: u64,
) -> Lives {
    let f = rates.facts;
    let mothers: i64 = (0..7).map(|i| i64::from(c.ages[3 + i]) * f.births[i]).sum();
    // Just under half of every age group are women.
    let births = whole(
        mothers,
        (
            49 * rates.births(c, towns, first) * MONTH.0,
            100 * 10_000 * 1000 * MONTH.1,
        ),
        stir(seed, 1),
    );
    let risk = rates.deaths(c, first);
    let before = c.bands();
    let mut hungry = 0;
    for (i, n) in c.ages.iter_mut().enumerate() {
        // Hunger takes the youngest and the oldest first.
        let hunger = rates.hunger * if (1..=12).contains(&i) { 25 } else { 60 };
        let dead = whole(
            i64::from(*n),
            (
                f.deaths[i] * (risk + hunger) * MONTH.0,
                100_000 * 1000 * MONTH.1,
            ),
            stir(seed, 10 + i as u64),
        );
        let dead = (dead as u32).min(*n);
        *n -= dead;
        hungry += i64::from(dead) * hunger / (risk + hunger).max(1);
    }
    let after = c.bands();
    let mut into = [0; AGE_BANDS];
    for i in (0..AGE_BANDS - 1).rev() {
        let grown = whole(i64::from(c.ages[i]), AGEING, stir(seed, 40 + i as u64)) as u32;
        c.ages[i] -= grown;
        c.ages[i + 1] += grown;
        into[i + 1] = i64::from(grown);
    }
    c.ages[0] += births as u32;
    // The young leave school with more or less than their parents had.
    let adults: i64 = c.ages[3..]
        .iter()
        .map(|v| i64::from(*v))
        .sum::<i64>()
        .max(1);
    let taught = i64::from(f.school[1] * 9 / 10).min(950);
    let gap = taught - i64::from(c.schooling);
    let step = whole(gap.abs() * into[4], (1, adults), stir(seed, 60)) * gap.signum();
    c.schooling = (i64::from(c.schooling) + step).clamp(0, 1000) as u16;
    Lives {
        births,
        deaths: std::array::from_fn(|i| before[i] - after[i]),
        into_working: into[3],
        into_older: into[13],
        hungry,
    }
}
/// What decides how well people live, for every province at one moment.
pub(super) struct LivingBook {
    by_job: BTreeMap<String, [i32; POP_JOBS]>,
    /// Who rules a province, and the points its own conditions add or take away.
    local: BTreeMap<String, (String, i32)>,
}
/// Living by job against the average of a country.
const COMFORT: [i32; POP_JOBS] = [-5, -1, 0, 4, 12, 16, -20, -12];

impl LivingBook {
    pub(super) fn opening(state: &StrategyState, pop: &PopulationState) -> Self {
        Self::new(state, pop, |_| 0)
    }
    /// `hardship` gives the points lost in a province to war, occupation or hunger.
    pub(super) fn new(
        state: &StrategyState,
        pop: &PopulationState,
        hardship: impl Fn(&str) -> i32,
    ) -> Self {
        let mut by_job: BTreeMap<String, [i32; POP_JOBS]> = BTreeMap::new();
        let mut local = BTreeMap::new();
        for (id, p) in &pop.provinces {
            by_job.entry(p.counted_for.clone()).or_insert_with(|| {
                state
                    .politics
                    .countries
                    .get(&CountryId(p.counted_for.clone()))
                    .map_or_else(
                        || {
                            let base =
                                land_facts(&p.counted_for).map_or(30, |f| income_living(f.income));
                            let shaken = state
                                .minors
                                .get(&p.counted_for)
                                .map_or(0, |m| (m.stability - 50).min(0) / 6);
                            COMFORT.map(|v| base + shaken + v * (base + 20) / 80)
                        },
                        |polity| {
                            let living = |k: SocialGroup| polity.society.stratum(k).living;
                            [
                                living(SocialGroup::Farmers),
                                living(SocialGroup::Workers),
                                living(SocialGroup::Clerks) - 3,
                                living(SocialGroup::StateEmployees),
                                living(SocialGroup::Professionals),
                                living(SocialGroup::Owners),
                                living(SocialGroup::Precarious) - 15,
                                living(SocialGroup::Precarious),
                            ]
                        },
                    )
            });
            let wealth = ((labour::province_wealth(id) - 1000) / 40).clamp(-12, 12);
            let sent = pop
                .countries
                .get(&p.counted_for)
                .map_or(0, |b| b.remitted_living(&p.counted_for));
            let roads = province_profile(id).map_or(0, |profile| {
                state
                    .province(id)
                    .map_or(0, |p| (p.infrastructure - profile.infrastructure) / 5)
            });
            local.insert(
                id.clone(),
                (p.counted_for.clone(), wealth + roads + sent - hardship(id)),
            );
        }
        Self { by_job, local }
    }
    /// The living a community moves towards, 0 to 100.
    pub(super) fn target(&self, province: &str, c: &Community) -> i32 {
        let Some((holder, local)) = self.local.get(province) else {
            return c.living.into();
        };
        let Some(jobs) = self.by_job.get(holder) else {
            return c.living.into();
        };
        let all = c.labour();
        let mean = if all == 0 {
            jobs[PopJob::Idle as usize]
        } else {
            (c.work
                .iter()
                .zip(jobs)
                .map(|(n, v)| i64::from(*n) * i64::from(*v))
                .sum::<i64>()
                / all) as i32
        };
        let papers = match c.papers {
            PopPapers::Citizen => 0,
            PopPapers::Resident => -2,
            PopPapers::Refugee => -10,
            PopPapers::Without => -7,
        };
        (mean + papers + local).clamp(2, 98)
    }
}

/// Hopes follow what people have, faster upwards than down, and the gap between the two
/// makes radicals and loyalists.
fn feel_month(c: &mut Community, target: i32, grief: i32, owed: Option<i32>, seed: u64) {
    let now = i32::from(c.living);
    let gap = target - now;
    let living = now + gap.signum() * (gap.abs() / 6 + 1).min(gap.abs());
    let mut hopes = i32::from(c.hopes);
    let roll = stir(seed, 70) % 6;
    let hope = (living + 3).min(99) - hopes;
    if hope > 0 && roll < 2 || hope < 0 && roll == 0 {
        hopes += hope.signum() * (1 + hope.abs() / 12);
    }
    if let Some(owed) = owed {
        hopes = owed;
    }
    let anger = (hopes - living - 2) * 2 + grief;
    let step = |now: u8, target: i32| {
        let gap = target - i32::from(now);
        (i32::from(now) + gap.signum() * (gap.abs() / 6 + 1).min(gap.abs())) as u8
    };
    c.radical = step(c.radical, (11 + anger).clamp(3, 80));
    c.loyal = step(c.loyal, (14 - anger).clamp(2, 60));
    c.living = living as u8;
    c.hopes = hopes.clamp(0, 100) as u8;
    let purse = i32::from(c.savings);
    c.savings = (purse + (living * 2 - purse).signum()).clamp(0, 1000) as u16;
}

/// Why people would rather live in one province than in another, in points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProvinceAppeal {
    pub jobs: i32,
    pub wages: i32,
    pub living: i32,
    pub safety: i32,
    pub housing: i32,
}
impl ProvinceAppeal {
    pub fn sum(&self) -> i32 {
        self.jobs + self.wages + self.living + self.safety + self.housing
    }
    /// Each reason by name.
    pub fn reasons(&self) -> [(&'static str, i32); 5] {
        [
            ("Work to be found", self.jobs),
            ("Wages", self.wages),
            ("Standard of living", self.living),
            ("War and disorder", self.safety),
            ("Crowded homes", self.housing),
        ]
    }
}
/// The appeal of every province at one moment, against the average of its country.
#[derive(Default)]
pub(super) struct AppealBook {
    pub places: BTreeMap<String, (ProvinceAppeal, [i32; 2])>,
}
impl AppealBook {
    pub(super) fn sum(&self, province: &str) -> i32 {
        self.places.get(province).map_or(0, |(a, _)| a.sum())
    }
    pub(super) fn distance_km(&self, a: &str, b: &str) -> i64 {
        match (self.places.get(a), self.places.get(b)) {
            (Some((_, a)), Some((_, b))) => province_distance(*a, *b).isqrt() * 111 / 10,
            _ => 20_000,
        }
    }
}
fn appeal_of(p: &ProvincePeople, wealth: i32, hardship: i32, mean: (i64, i32)) -> ProvinceAppeal {
    let idle = p.doing(PopJob::Idle) * 1000 / p.labour().max(1);
    let open: i64 = PopJob::PAID
        .iter()
        .map(|j| (p.posts[*j as usize] - p.doing(*j)).max(0))
        .sum::<i64>()
        * 1000
        / p.labour().max(1);
    let crowd = (p.count() - p.homes).max(0) * 1000 / p.homes.max(1);
    ProvinceAppeal {
        jobs: ((mean.0 - idle + open) / 6).clamp(-15, 15) as i32,
        wages: ((wealth - 1000) / 60).clamp(-10, 12),
        living: (p.mean(|c| c.living.into()) - mean.1).clamp(-10, 10),
        safety: -hardship * 2,
        housing: -(crowd / 5).min(30) as i32,
    }
}

/// Who works at what age, after what the pension law has changed since the start.
fn working_ages(s: Option<&PensionScheme>, facts: &LandFacts) -> [i64; AGE_BANDS] {
    let mut active = activity(facts);
    let Some(s) = s else {
        return active;
    };
    for (i, v) in active.iter_mut().enumerate().take(15).skip(11) {
        // A band works in step with the part of it that is below the age.
        let start = i as i32 * 60;
        let below = |age: i32| i64::from((age - start).clamp(0, 60));
        let shift = (below(s.age) - below(s.first_age)) * i64::from(s.cover) / 200;
        *v = (*v + shift).clamp((*v).min(20), 850);
    }
    active
}
impl World {
    /// What makes births and deaths of a country differ from the published rates of its
    /// people, in percent: first births, then deaths.
    pub fn vital_reasons(&self, code: &str) -> Option<[MoveReasons; 2]> {
        let state = self.strategy.as_ref()?;
        let book = state.population.countries.get(code)?;
        let rates = self.home_rates(code, code, &self.strategy.as_ref()?.population)?;
        let now = self.population_of(code);
        let first = &book.first;
        let change = |schooling: i32, living: i32, towns: i32| {
            let of = |s: i32, l: i32, t: i32| wish(s.into(), l.into(), t.into());
            let usual = of(first.schooling, first.living, first.towns).max(1);
            ((of(schooling, living, towns) - usual) * 100 / usual) as i32
        };
        let births = vec![
            (
                "Schooling",
                change(now.schooling, first.living, first.towns),
            ),
            (
                "Standard of living",
                change(first.schooling, now.living, first.towns),
            ),
            (
                "Life in towns",
                change(first.schooling, first.living, now.towns),
            ),
            ("Health care", ((rates.children - 1000) / 10) as i32),
        ];
        let deaths = vec![
            (
                "Standard of living",
                ((first.living - now.living) * 4 / 5).clamp(-30, 60),
            ),
            ("Health care", ((rates.risk - 1000) / 10) as i32),
            ("Hunger", rates.hunger as i32),
        ];
        Some([births, deaths])
    }
    pub(super) fn appeal_book(
        &self,
        pop: &PopulationState,
        hard: &BTreeMap<String, i32>,
    ) -> AppealBook {
        let mut sums: BTreeMap<&str, [i64; 4]> = BTreeMap::new();
        let mut pay: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
        for p in pop.provinces.values() {
            let s = sums.entry(p.counted_for.as_str()).or_default();
            let n = p.count();
            if p.market.is_some() {
                let e = pay.entry(p.counted_for.as_str()).or_default();
                e.0 += p.usual_income() * (n / 1000 + 1);
                e.1 += n / 1000 + 1;
            }
            s[0] += p.doing(PopJob::Idle);
            s[1] += p.labour();
            s[2] += n * i64::from(p.mean(|c| c.living.into()));
            s[3] += n;
        }
        AppealBook {
            places: pop
                .provinces
                .iter()
                .map(|(id, p)| {
                    let s = sums[p.counted_for.as_str()];
                    let mean = (s[0] * 1000 / s[1].max(1), (s[2] / s[3].max(1)) as i32);
                    let hardship = hard.get(id).copied().unwrap_or(0);
                    // What people earn there, or before there is an economy what the
                    // province makes a head, against the country.
                    let wealth = match pay.get(p.counted_for.as_str()) {
                        Some((sum, n)) if p.market.is_some() => {
                            (p.usual_income() * 1000 / (sum / n).max(1)).min(5000) as i32
                        }
                        _ => labour::province_wealth(id),
                    };
                    let appeal = appeal_of(p, wealth, hardship, mean);
                    (id.clone(), (appeal, province_place(id)))
                })
                .collect(),
        }
    }
    /// Why people move to a province or leave it.
    pub fn province_appeal(&self, province: &str) -> ProvinceAppeal {
        let Some(state) = &self.strategy else {
            return ProvinceAppeal::default();
        };
        let hard = self.hardships(&state.population);
        self.appeal_book(&state.population, &hard)
            .places
            .get(province)
            .map_or_else(ProvinceAppeal::default, |(a, _)| *a)
    }
    /// Percent of the food it wants that a country gets, up to the point where nobody goes
    /// hungry. Richer countries waste more and store more, so that they can lose more.
    fn food_level(&self, holder: &str) -> Option<i32> {
        let spare = land_facts(holder).map_or(0, |f| f.income / 2000).min(20) as i32;
        let c = self.countries.get(&CountryId(holder.into()))?;
        (c.report.food_coverage > 0).then(|| c.report.food_coverage.min(92 - spare))
    }
    /// Points of food a country has lost against what it is used to. The births, deaths and
    /// moves of 2000 were counted among people who were fed as they were in 2000, so only a
    /// loss makes them worse.
    pub(in crate::strategy) fn food_gap(&self, pop: &PopulationState, holder: &str) -> i64 {
        let usual = pop.countries.get(holder).map_or(0, |b| b.fed);
        let now = self.food_level(holder).unwrap_or(usual);
        i64::from((usual - now - FOOD_SWING).max(0))
    }
    /// People get used to better food within months, and never to hunger.
    fn follow_food(&self, pop: &mut PopulationState) {
        for (code, book) in &mut pop.countries {
            if let Some(now) = self.food_level(code) {
                book.fed = if book.fed == 0 {
                    now
                } else {
                    now.min(book.fed + 1).max(book.fed)
                };
            }
        }
    }
    pub(super) fn home_rates(
        &self,
        holder: &str,
        land: &str,
        pop: &PopulationState,
    ) -> Option<HomeRates> {
        let pension = pop.countries.get(holder).map(|b| &b.pension);
        let facts = land_facts(land)?;
        let id = CountryId(holder.into());
        // Health follows the budget and medicine in a power, and order in a smaller state.
        let health = i64::from(self.st().nations.get(&id).map_or_else(
            || {
                self.st()
                    .minors
                    .get(holder)
                    .map_or(1000, |m| 1000 + (m.stability - 40).clamp(-40, 0) * 2)
            },
            |n| n.long_run.as_ref().map_or(1000, |l| l.health),
        ));
        Some(HomeRates {
            freedom: self.residence_freedom(holder),
            facts,
            active: working_ages(pension, facts),
            // Care for mothers and small children counts for more than comfort does.
            children: health,
            risk: 2000 - health,
            hunger: self.food_gap(pop, holder),
        })
    }
    /// Points of anger from laws that lock people in, by country.
    fn lawful_grief(&self, pop: &PopulationState) -> BTreeMap<String, i32> {
        pop.countries
            .keys()
            .map(|code| {
                let shut = (1000 - self.exit_freedom(code)) / 125;
                let tied = (1000 - self.residence_freedom(code)) / 250;
                (code.clone(), (shut + tied) as i32)
            })
            .filter(|(_, v)| *v > 0)
            .collect()
    }
    /// Points of living lost where war or occupation has come.
    pub(in crate::strategy) fn hardships(&self, pop: &PopulationState) -> BTreeMap<String, i32> {
        let occupied = self.occupied_provinces();
        let rebels = self.rebel_provinces();
        pop.provinces
            .iter()
            .filter_map(|(id, p)| {
                let hunger = self.food_gap(pop, &p.counted_for).min(40) as i32 / 2;
                // Tents and relatives' floors: one in ten without a home costs six points.
                let lost = self.st().shocks.wound(id).homeless;
                let shelter = (lost * 60 / p.count().max(1)).min(20) as i32;
                let v = hunger
                    + shelter
                    + if occupied.contains_key(id) { 15 } else { 0 }
                    + if rebels.contains_key(id) { 8 } else { 0 };
                (v > 0).then(|| (id.clone(), v))
            })
            .collect()
    }
    /// One month for everybody. Returns what the household ledger must enter, in order.
    pub(super) fn population_month(
        &mut self,
        content: &Content,
        pop: &mut PopulationState,
    ) -> Vec<BTreeMap<CountryId, PeoplePosting>> {
        let mut steps = vec![];
        for p in pop.provinces.values_mut() {
            p.month = PopFlows::default();
        }
        self.follow_food(pop);
        let mut rates: BTreeMap<(String, String), HomeRates> = BTreeMap::new();
        for (id, p) in &pop.provinces {
            let key = (p.counted_for.clone(), home_land(id).to_string());
            if !rates.contains_key(&key)
                && let Some(r) = self.home_rates(&key.0, &key.1, pop)
            {
                rates.insert(key, r);
            }
        }
        let month = stir(self.seed, u64::from(self.day.units()));
        // The dead of disasters and epidemics since the last month.
        let toll = std::mem::take(&mut self.st_mut().shocks.toll);
        steps.push(self.bury_by_band(pop, &toll));
        let mut hungry: BTreeMap<String, i64> = BTreeMap::new();
        let mut step = Postings::default();
        for (id, p) in &mut pop.provinces {
            let land = home_land(id);
            let (Some(rates), Some(book)) = (
                rates.get(&(p.counted_for.clone(), land.to_string())),
                pop.countries.get(land),
            ) else {
                continue;
            };
            let place = stir(month, crate::stable_hash(id.as_bytes()));
            let holder = p.counted_for.clone();
            for (k, c) in p.communities.iter_mut().enumerate() {
                let lives = live_month(c, rates, &book.first, p.towns, stir(place, k as u64));
                p.month.births += lives.births;
                if lives.hungry > 0 {
                    *hungry.entry(holder.clone()).or_default() += lives.hungry;
                }
                p.month.deaths += lives.deaths.iter().sum::<i64>();
                if let Some(page) = step.page(self, id, &holder) {
                    page.births += lives.births as u64;
                    add_bands(&mut page.deaths, lives.deaths);
                    page.into_working += lives.into_working as u64;
                    page.into_older += lives.into_older as u64;
                }
            }
        }
        steps.push(step.0);
        for (code, book) in &mut pop.countries {
            book.hungry = hungry.remove(code).unwrap_or(0);
        }
        let market = self.plain_labour_market(content, pop);
        for (id, p) in &mut pop.provinces {
            if let Some(r) = rates.get(&(p.counted_for.clone(), home_land(id).to_string())) {
                let draw = labour::even_draw(
                    u64::from(self.day.units() / 30),
                    crate::stable_hash(id.as_bytes()),
                );
                work_month(p, market.posts(id), r, draw);
            }
        }
        self.bondage_month(pop, month);
        self.bondage_costs(content, pop);
        self.pension_month(pop);
        for (code, sent) in abroad::money_home(pop) {
            if let Some(book) = pop.countries.get_mut(&code) {
                book.sent = sent;
            }
        }
        let grief = self.lawful_grief(pop);
        let hard = self.hardships(pop);
        let lives = LivingBook::new(self.st(), pop, |id| hard.get(id).copied().unwrap_or(0));
        for (id, p) in &mut pop.provinces {
            let place = stir(month, crate::stable_hash(id.as_bytes()));
            for (k, c) in p.communities.iter_mut().enumerate() {
                let target = lives.target(id, c);
                let bound = (c.doing(PopJob::Bound) * 60 / c.labour().max(1)) as i32;
                let grief = grief.get(&p.counted_for).copied().unwrap_or(0) + bound;
                let seed = stir(place, 100 + k as u64);
                if p.market.is_none() {
                    feel_month(c, target, grief, None, seed);
                    continue;
                }
                let hard = hard.get(id).copied().unwrap_or(0);
                // What people are owed by their own reckoning; in a war they ask for less.
                let owed = c.trades_month() + 2 - hard / 2;
                let target = (c.wealth_living() - hard).clamp(2, 98);
                feel_month(c, target, grief, Some(owed), seed);
            }
        }
        for (id, p) in &mut pop.provinces {
            // Homes follow need: at most four percent more a year, faster with good roads.
            let short = (p.count() - p.homes).max(0);
            let roads = i64::from(self.st().province(id).map_or(40, |p| p.infrastructure));
            p.homes += (short / 24 + 1).min(p.homes * (100 + roads * 4) / 100_000 + 1);
        }
        let appeal = self.appeal_book(pop, &hard);
        self.border_month(content, pop, &mut steps);
        self.turn_waves(content, pop, &appeal, &hard, month);
        // All plans look at the same picture; people without a home leave first, then those
        // who go abroad.
        let mut moves = self.plan_flight(pop, &self.shock_leavers());
        self.shock_left(moves.iter().map(|m| (m.from.as_str(), m.count)));
        moves.extend(self.plan_moves_abroad(pop, &appeal, &hard, month));
        moves.extend(self.plan_moves_within(pop, &appeal, month));
        moves.extend(self.plan_moves_out_of_town(pop, &appeal, month));
        steps.push(self.carry_out(pop, moves));
        if self.day.units().is_multiple_of(360) {
            for p in pop.provinces.values_mut() {
                let floor = (p.count() / 1000).max(MIN_COMMUNITY);
                gather(&mut p.communities, floor, MAX_COMMUNITIES);
            }
        }
        self.lives_against_2000(pop);
        self.close_people_month(content, pop);
        steps
    }
    /// Governments answer for what became of people's lives since the campaign began.
    fn lives_against_2000(&mut self, pop: &PopulationState) {
        let mut sums: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
        for p in pop.provinces.values() {
            let s = sums.entry(p.counted_for.as_str()).or_default();
            for c in &p.communities {
                s.0 += c.count() * i64::from(c.living);
                s.1 += c.count();
            }
        }
        for (code, (living, people)) in sums {
            let id = CountryId(code.into());
            if !self.st().nations.contains_key(&id) {
                continue;
            }
            let first = pop.countries.get(code).map_or(0, |b| b.first.living);
            let change = (living / people.max(1)) as i32 - first;
            self.nation_mut(&id).set_modifier(
                "Lives against 2000",
                EffectKind::PublicMood,
                (change / 3).clamp(-6, 4),
            );
        }
    }
    /// Keep the last twelve months and the size of every year.
    fn close_people_month(&self, content: &Content, pop: &mut PopulationState) {
        let start = content.start_day().map_or(0, CampaignDay::units);
        let new_year = |days: u32| days >= 365 && days % 365 < 30;
        let mut mixes: BTreeMap<String, Vec<i32>> = BTreeMap::new();
        for (code, book) in &pop.countries {
            if !book.first_cells.is_empty() {
                mixes.insert(code.clone(), pop.mix(code));
            }
        }
        let mut sums: BTreeMap<&str, (PopFlows, i64)> = BTreeMap::new();
        for p in pop.provinces.values() {
            let s = sums.entry(p.counted_for.as_str()).or_default();
            s.0.add(&p.month);
            s.1 += p.count();
        }
        // The turn of a year falls in the month that passes a multiple of 365 days.
        let days = self.day.units() - start;
        for book in pop.countries.values_mut() {
            for list in [&mut book.came_from, &mut book.went_to] {
                // Each month fades by a twelfth, so that the sum stands for about a year.
                for n in list.values_mut() {
                    *n -= (*n + 11) / 12;
                }
                list.retain(|_, n| *n > 0);
                while list.len() > TRAILS {
                    let least = list
                        .iter()
                        .min_by_key(|(code, n)| (**n, *code))
                        .map(|(code, _)| code.clone())
                        .expect("not empty");
                    list.remove(&least);
                }
            }
        }
        let new_year = new_year(days);
        for (code, (flows, people)) in sums {
            let Some(book) = pop.countries.get_mut(code) else {
                continue;
            };
            if book.months.len() >= 12 {
                book.months.remove(0);
            }
            book.months.push(flows);
            if new_year {
                book.years.push(people);
                if let Some(mix) = mixes.get(code) {
                    book.classes.push(strata::by_class(mix));
                }
            }
            if let Some(mix) = mixes.remove(code) {
                book.cells = mix;
            }
        }
    }
}
