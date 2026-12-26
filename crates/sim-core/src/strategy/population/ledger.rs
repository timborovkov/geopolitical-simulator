//! Keeps the household ledger of every power equal to its people.
use super::*;
use crate::demographics::PeoplePosting;

/// What one step of a day did to the people of each power.
#[derive(Default)]
pub(super) struct Postings(pub BTreeMap<CountryId, PeoplePosting>);
impl Postings {
    /// The page of a province, if its holder keeps a household ledger. The people of an
    /// annexed smaller state stay outside: their country never had one.
    pub(super) fn page(
        &mut self,
        world: &World,
        province: &str,
        holder: &str,
    ) -> Option<&mut PeoplePosting> {
        let id = CountryId(holder.into());
        in_ledger(world, province, &id).then(|| self.0.entry(id).or_default())
    }
}
pub(super) fn in_ledger(world: &World, province: &str, holder: &CountryId) -> bool {
    province_profile(province).is_some() && world.countries.contains_key(holder)
}
pub(super) fn add_bands(to: &mut [u64; 3], bands: [i64; 3]) {
    for (a, b) in to.iter_mut().zip(bands) {
        *a += b.max(0) as u64;
    }
}
impl ProvincePeople {
    pub fn bands(&self) -> [i64; 3] {
        self.communities.iter().fold([0; 3], |mut sum, c| {
            for (s, v) in sum.iter_mut().zip(c.bands()) {
                *s += v;
            }
            sum
        })
    }
}
type Steps = Vec<BTreeMap<CountryId, PeoplePosting>>;

impl World {
    /// Settle people in every province at the start of a campaign.
    pub(crate) fn seed_population(&mut self, content: &Content) -> Result<(), String> {
        if self.strategy.is_none() || self.demographics.is_none() {
            return Ok(());
        }
        let step = self.open_population(content);
        if let Some(d) = &mut self.demographics {
            d.balances.post(&[step])?;
        }
        self.sync_residents()
    }
    /// Build the communities and report their real ages, which the ledger only estimated.
    fn open_population(&mut self, content: &Content) -> BTreeMap<CountryId, PeoplePosting> {
        if self.st().provinces.provinces.is_empty() {
            let opened = ProvinceState::opening(content, &self.st().industry);
            self.st_mut().provinces = opened;
        }
        let people: BTreeMap<String, i64> = self
            .countries
            .iter()
            .map(|(id, c)| (id.0.clone(), c.population.0 as i64))
            .collect();
        let mut opened = PopulationState::opening(self.st(), &people);
        for (code, book) in &mut opened.countries {
            book.borders = self.opening_service(code);
            book.guard_paid = book.borders.level.cost();
        }
        for (code, bound) in self.open_bondage(&mut opened) {
            let book = opened.countries.get_mut(&code).expect("bound people");
            (book.bound, book.first_bound) = (bound, bound);
        }
        self.open_pensions(&mut opened);
        let groups = population_groups(&opened);
        for (code, book) in &mut opened.countries {
            book.first_groups = groups.get(code).copied().unwrap_or_default();
        }
        self.measure_abroad(&mut opened);
        let mut step = Postings::default();
        for (id, p) in &opened.provinces {
            if let Some(page) = step.page(self, id, &p.counted_for) {
                add_bands(page.recount.get_or_insert([0; 3]), p.bands());
            }
        }
        self.st_mut().population = opened.into();
        self.open_self_rule();
        step.0
    }
    /// Take what people abroad send home, and how strongly countries draw others, as they are
    /// on the first day.
    fn measure_abroad(&self, pop: &mut PopulationState) {
        for (code, sent) in abroad::money_home(pop) {
            if let Some(book) = pop.countries.get_mut(&code) {
                (book.sent, book.first_sent) = (sent, sent);
            }
        }
        self.measure_migration(pop);
    }
    /// Give everybody a place in the economy that opens today.
    pub(in crate::strategy) fn employ_people(&mut self, eco: &EcoState) {
        let mut pop = std::mem::take(&mut self.st_mut().population);
        let hard = self.hardships(&pop);
        pop.adopt_economy(eco, &hard);
        self.measure_abroad(&mut pop);
        self.st_mut().population = pop;
        self.settle_opening_movements();
    }
    /// People have long lived with the wars that were under way before the campaign, and the
    /// published moves of 2000 contain those who fled from them. So living standards and the
    /// usual moves are taken with these wars: only a worse war drives more people out, and
    /// peace lets fewer go.
    pub(crate) fn live_with_old_wars(&mut self) {
        let Some(s) = self.strategy.as_ref() else {
            return;
        };
        let at_war = !s.rebels.risings.is_empty() || !s.theatre.ground.is_empty();
        if s.population.is_empty() || !at_war {
            return;
        }
        let mut pop = std::mem::take(&mut self.st_mut().population);
        let hard = self.hardships(&pop);
        pop.live_by_wealth(&hard);
        self.measure_abroad(&mut pop);
        self.st_mut().population = pop;
    }
    /// Everything that happens to people today, in the order the ledger must enter it.
    /// `None` when the campaign has no communities.
    pub(crate) fn population_day(&mut self, content: &Content) -> Option<Steps> {
        if self.strategy.is_none() || self.demographics.is_none() {
            return None;
        }
        let mut steps = vec![];
        if self.st().population.is_empty() {
            steps.push(self.open_population(content));
        }
        let mut pop = std::mem::take(&mut self.st_mut().population);
        steps.push(self.follow_holders(&mut pop));
        steps.push(self.bury_people(&mut pop));
        if self.day.units().is_multiple_of(30) {
            steps.extend(self.population_month(content, &mut pop));
        }
        self.st_mut().population = pop;
        steps.retain(|s| !s.is_empty());
        Some(steps)
    }
    /// Provinces that changed hands take their people along.
    fn follow_holders(&self, pop: &mut SharedPopulation) -> BTreeMap<CountryId, PeoplePosting> {
        let mut step = Postings::default();
        // Most days nothing changes hands, and the shared copy stays as it is.
        if pop.provinces.iter().all(|(id, p)| {
            self.st()
                .province_holder(id)
                .is_none_or(|h| h == p.counted_for)
        }) {
            return step.0;
        }
        for (id, p) in &mut pop.provinces {
            let Some(holder) = self.st().province_holder(id) else {
                continue;
            };
            if holder == p.counted_for {
                continue;
            }
            let from = std::mem::replace(&mut p.counted_for, holder.into());
            if let Some(page) = step.page(self, id, &from) {
                add_bands(&mut page.departures, p.bands());
            }
            if let Some(page) = step.page(self, id, holder) {
                add_bands(&mut page.arrivals, p.bands());
            }
        }
        step.0
    }
    /// The dead of a nuclear attack, spread over the whole country.
    fn bury_people(&mut self, pop: &mut SharedPopulation) -> BTreeMap<CountryId, PeoplePosting> {
        let mut step = Postings::default();
        if pop.countries.values().any(|b| b.fallen > 0) {
            self.bury_soldiers(pop, &mut step);
        }
        let toll = std::mem::take(&mut self.st_mut().nuclear.toll);
        for (country, permille) in toll {
            for (id, p) in &mut pop.provinces {
                if p.counted_for != country.0 || !in_ledger(self, id, &country) {
                    continue;
                }
                for c in &mut p.communities {
                    let before = c.bands();
                    for n in &mut c.ages {
                        *n -= *n / 1000 * permille;
                    }
                    for n in &mut c.work {
                        *n -= *n / 1000 * permille;
                    }
                    if p.market.is_some() {
                        c.resize_trades(c.labour());
                    }
                    let after = c.bands();
                    let dead: [i64; 3] = std::array::from_fn(|i| before[i] - after[i]);
                    p.month.deaths += dead.iter().sum::<i64>();
                    if let Some(page) = step.page(self, id, &country.0) {
                        add_bands(&mut page.deaths, dead);
                    }
                }
            }
        }
        step.0
    }
    /// Soldiers killed in battle leave the communities they came from: first those who serve,
    /// then other young adults.
    fn bury_soldiers(&self, pop: &mut PopulationState, step: &mut Postings) {
        let fallen: BTreeMap<String, i64> = pop
            .countries
            .iter_mut()
            .filter(|(_, b)| b.fallen > 0)
            .map(|(code, b)| (code.clone(), std::mem::take(&mut b.fallen)))
            .collect();
        for (code, dead) in fallen {
            let mut homes: Vec<(&String, &mut ProvincePeople)> = pop
                .provinces
                .iter_mut()
                .filter(|(_, p)| p.counted_for == code)
                .collect();
            let weights: Vec<i64> = homes
                .iter()
                .flat_map(|(_, p)| &p.communities)
                .map(Community::called_up)
                .collect();
            let mut parts = labour::share_out(dead, &weights).into_iter();
            for (id, p) in &mut homes {
                let followed = p.market.is_some();
                for c in &mut p.communities {
                    let n = c.lose_soldiers(parts.next().unwrap_or(0), followed);
                    p.month.deaths += n;
                    if let Some(page) = step.page(self, id, &code) {
                        add_bands(&mut page.deaths, [0, n, 0]);
                    }
                }
            }
        }
    }
    pub(in crate::strategy) fn population_validate(&self) -> Result<(), String> {
        let pop = &self.st().population;
        if pop.is_empty() {
            return Ok(());
        }
        let fail = |what: &str| Err(format!("Invalid population: {what}"));
        // A save from before provinces gets its provinces on the next day.
        let mapped = !self.st().provinces.provinces.is_empty();
        let mut sums: BTreeMap<CountryId, [i64; 3]> = BTreeMap::new();
        for (id, p) in &pop.provinces {
            if mapped && self.st().province(id).is_none()
                || !(0..=1000).contains(&p.towns)
                || p.market.is_some_and(|m| !(0..1000).contains(&m.near_town))
                || p.communities.len() > MAX_COMMUNITIES + NEWCOMERS
                || p.posts.iter().any(|v| *v < 0)
            {
                return fail(id);
            }
            for c in &p.communities {
                let adults: i64 = c.ages[3..].iter().map(|v| i64::from(*v)).sum();
                if c.labour() > adults
                    || c.living > 100
                    || c.hopes > 110
                    || c.radical > 100
                    || c.loyal > 100
                    || c.schooling > 1000
                    || !c.faiths.is_empty() && c.faiths.iter().map(|(_, v)| *v).sum::<i32>() != 1000
                {
                    return fail(&format!("{} in {id}", c.people.id()));
                }
            }
            let holder = CountryId(p.counted_for.clone());
            if in_ledger(self, id, &holder) {
                for (s, v) in sums.entry(holder).or_default().iter_mut().zip(p.bands()) {
                    *s += v;
                }
            }
        }
        let Some(d) = &self.demographics else {
            return Ok(());
        };
        for (id, groups) in &d.balances.countries {
            let ledger = groups.values().fold([0_i64; 3], |s, g| {
                [
                    s[0] + g.people.young.0 as i64,
                    s[1] + g.people.working_age.0 as i64,
                    s[2] + g.people.older.0 as i64,
                ]
            });
            if sums.get(id).copied().unwrap_or_default() != ledger {
                return fail(&format!("the people of {} do not add up", id.0));
            }
        }
        Ok(())
    }
}
