//! What the people mean for politics: how many there are of each kind, and their temper.
use super::*;

/// Social groups that follow one trade, in the order of `CountryPeople::first_groups`.
const GROUPS: [SocialGroup; 8] = [
    SocialGroup::Farmers,
    SocialGroup::Workers,
    SocialGroup::Clerks,
    SocialGroup::StateEmployees,
    SocialGroup::Professionals,
    SocialGroup::Owners,
    SocialGroup::Precarious,
    SocialGroup::Pensioners,
];
/// Thousandths of every country's people by trade, with everybody past 65 at the end.
pub(super) fn population_groups(pop: &PopulationState) -> BTreeMap<String, [i32; 8]> {
    let mut sums: BTreeMap<&str, ([i64; 8], i64)> = BTreeMap::new();
    for p in pop.provinces.values() {
        let e = sums.entry(p.counted_for.as_str()).or_default();
        e.1 += p.count();
        for c in &p.communities {
            // Bound people have no voice.
            for (slot, job) in [
                PopJob::Farm,
                PopJob::Industry,
                PopJob::Service,
                PopJob::Public,
                PopJob::Professional,
                PopJob::Owner,
                PopJob::Idle,
            ]
            .into_iter()
            .enumerate()
            {
                e.0[slot] += c.doing(job);
            }
            e.0[7] += c.bands()[2];
        }
    }
    sums.into_iter()
        .map(|(code, (n, all))| (code.to_string(), n.map(|v| (v * 1000 / all.max(1)) as i32)))
        .collect()
}
impl World {
    /// How much larger or smaller each social group has become since the start, in
    /// thousandths. `None` where people are not followed.
    pub(in crate::strategy) fn population_shift(
        &self,
        id: &CountryId,
    ) -> Option<[(SocialGroup, i32); 8]> {
        let pop = &self.strategy.as_ref()?.population;
        let first = pop.countries.get(&id.0)?.first_groups;
        let s = self.population_of(&id.0);
        let all = s.people.max(1);
        let old: i64 = s.ages[13..].iter().sum();
        let job = |j: PopJob| s.work[j as usize];
        let now = [
            job(PopJob::Farm),
            job(PopJob::Industry),
            job(PopJob::Service),
            job(PopJob::Public),
            job(PopJob::Professional),
            job(PopJob::Owner),
            job(PopJob::Idle),
            old,
        ];
        Some(std::array::from_fn(|i| {
            let before = i64::from(first[i].max(1));
            let mut change = now[i] * 1_000_000 / all / before;
            if GROUPS[i] == SocialGroup::Precarious {
                // Only about half of those who live from day to day are out of work.
                change = (change + 1000) / 2;
            }
            (GROUPS[i], change.clamp(100, 4000) as i32)
        }))
    }
    /// Points of temper from what has built up among the people themselves: the share of
    /// loyalists over radicals, against an ordinary year.
    pub(in crate::strategy) fn population_temper(&self, id: &CountryId) -> i32 {
        if self
            .strategy
            .as_ref()
            .is_none_or(|s| !s.population.countries.contains_key(&id.0))
        {
            return 0;
        }
        let s = self.population_of(&id.0);
        ((s.loyal - s.radical - 3) / 10).clamp(-5, 4)
    }
}
