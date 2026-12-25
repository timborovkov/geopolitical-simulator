//! Read-only questions other systems and the interface ask about people.
use super::*;

/// One people in one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeopleShare {
    pub people: PeopleId,
    /// The province asked about, or the one these people live in.
    pub province: String,
    pub count: i64,
    /// Thousandths of the province.
    pub share: i32,
}
/// A country or a province at a glance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PopulationSummary {
    pub people: i64,
    pub ages: [i64; AGE_BANDS],
    pub work: [i64; POP_JOBS],
    /// Thousandths who live in towns, and of adults with upper secondary schooling.
    pub towns: i32,
    pub schooling: i32,
    pub living: i32,
    pub hopes: i32,
    /// Percent.
    pub radical: i32,
    pub loyal: i32,
    /// Largest first.
    pub peoples: Vec<(PeopleId, i64)>,
    pub faiths: Vec<(FaithId, i64)>,
    /// People by [`PopPapers`].
    pub papers: [i64; 4],
    /// The last twelve months, or for a province the last month.
    pub flows: PopFlows,
    /// What a whole year brings at the pace of these months; before the first month has
    /// passed, by the published rates of 2000.
    pub year: PopFlows,
}
impl PopulationSummary {
    fn gather<'a>(places: impl Iterator<Item = &'a ProvincePeople>) -> Self {
        let mut out = Self::default();
        let mut sums = [0_i64; 6];
        let mut peoples: BTreeMap<PeopleId, i64> = BTreeMap::new();
        let mut faiths: BTreeMap<FaithId, i64> = BTreeMap::new();
        for p in places {
            sums[0] += p.town_people();
            out.flows.add(&p.month);
            for c in &p.communities {
                let n = c.count();
                out.people += n;
                for (a, b) in out.ages.iter_mut().zip(c.ages) {
                    *a += i64::from(b);
                }
                for (a, b) in out.work.iter_mut().zip(c.work) {
                    *a += i64::from(b);
                }
                for (s, v) in sums[1..].iter_mut().zip([
                    i64::from(c.schooling),
                    c.living.into(),
                    c.hopes.into(),
                    c.radical.into(),
                    c.loyal.into(),
                ]) {
                    *s += n * v;
                }
                *peoples.entry(c.people).or_default() += n;
                for (f, v) in &c.faiths {
                    *faiths.entry(*f).or_default() += n * i64::from(*v) / 1000;
                }
                out.papers[c.papers as usize] += n;
            }
        }
        let all = out.people.max(1);
        let mean = |v: i64| ((v + all / 2) / all) as i32;
        out.towns = (sums[0] * 1000 / all) as i32;
        out.schooling = mean(sums[1]);
        out.living = mean(sums[2]);
        out.hopes = mean(sums[3]);
        out.radical = mean(sums[4]);
        out.loyal = mean(sums[5]);
        out.peoples = peoples.into_iter().collect();
        out.peoples.sort_by_key(|(id, n)| (-*n, *id));
        out.faiths = faiths.into_iter().collect();
        out.faiths.sort_by_key(|(id, n)| (-*n, *id));
        out
    }
    /// A year of births, deaths and moves by the published rates of a country.
    fn published_year(&self, country: &str) -> PopFlows {
        let Some(f) = land_facts(country) else {
            return PopFlows::default();
        };
        let of_ages = |rates: &[i64], from: usize| -> i64 {
            self.ages[from..]
                .iter()
                .zip(rates)
                .map(|(n, r)| n * r)
                .sum()
        };
        let moved = eco_part(self.people, f.net, 100_000);
        PopFlows {
            births: of_ages(&f.births, 3) * 49 / 1_000_000,
            deaths: of_ages(&f.deaths, 0) / 100_000,
            arrived: moved.max(0),
            departed: (-moved).max(0),
            ..PopFlows::default()
        }
    }
    pub fn labour(&self) -> i64 {
        self.work.iter().sum()
    }
    /// Thousandths of the labour force without work.
    pub fn idle(&self) -> i32 {
        (self.work[PopJob::Idle as usize] * 1000 / self.labour().max(1)) as i32
    }
}
impl World {
    fn peopled_provinces<'a>(
        &'a self,
        holder: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a ProvincePeople)> {
        self.strategy.iter().flat_map(move |s| s.peopled(holder))
    }
    /// The people of a power or a smaller state, with the last twelve months.
    pub fn population_of(&self, country: &str) -> PopulationSummary {
        let mut out = PopulationSummary::gather(self.peopled_provinces(country).map(|(_, p)| p));
        if let Some(book) = self
            .strategy
            .as_ref()
            .and_then(|s| s.population.countries.get(country))
        {
            out.flows = PopFlows::default();
            for m in &book.months {
                out.flows.add(m);
            }
            let months = book.months.len() as i64;
            out.year = out.flows.over_a_year(months);
            if months == 0 {
                out.year = out.published_year(country);
            }
        }
        out
    }
    pub fn population_in(&self, province: &str) -> Option<PopulationSummary> {
        let p = self.strategy.as_ref()?.province_people(province)?;
        let mut out = PopulationSummary::gather(std::iter::once(p));
        out.year = out.flows.over_a_year(1);
        if out.flows == PopFlows::default() {
            out.year = out.published_year(&p.counted_for);
        }
        Some(out)
    }
    /// Thousandths of the people of a province who live in towns.
    pub fn urban_share(&self, province: &str) -> i32 {
        self.strategy
            .as_ref()
            .and_then(|s| s.province_people(province))
            .map_or(0, |p| p.towns)
    }
    /// People of a province who live in towns.
    pub fn urban_people(&self, province: &str) -> i64 {
        self.strategy
            .as_ref()
            .and_then(|s| s.province_people(province))
            .map_or(0, ProvincePeople::town_people)
    }
    /// The peoples of a province, largest first.
    pub fn peoples_of(&self, province: &str) -> Vec<PeopleShare> {
        self.population_in(province).map_or_else(Vec::new, |s| {
            s.peoples
                .iter()
                .map(|(people, count)| PeopleShare {
                    people: *people,
                    province: province.into(),
                    count: *count,
                    share: (count * 1000 / s.people.max(1)) as i32,
                })
                .collect()
        })
    }
    /// Every province where a people lives, whoever rules it, the largest part first.
    pub fn homelands_of(&self, people: PeopleId) -> Vec<PeopleShare> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let mut out: Vec<PeopleShare> = state
            .population
            .provinces
            .iter()
            .filter_map(|(id, p)| {
                let count: i64 = p
                    .communities
                    .iter()
                    .filter(|c| c.people == people)
                    .map(Community::count)
                    .sum();
                (count > 0).then(|| PeopleShare {
                    people,
                    province: id.clone(),
                    count,
                    share: (count * 1000 / p.count().max(1)) as i32,
                })
            })
            .collect();
        out.sort_by_key(|s| (-s.count, s.province.clone()));
        out
    }
}
