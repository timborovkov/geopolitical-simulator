//! Forced labour: how many people the law binds, and what that costs everybody.
//!
//! Nobody gains from it here except landowners and quotas. Bound people produce about
//! half of what they would for pay, they run when they can, provinces rise, and other
//! governments stop signing things.
use super::*;

impl World {
    /// Thousandths of the workforce that the law binds once it is fully enforced.
    pub(super) fn bound_goal(&self, code: &str, farm: i64) -> i64 {
        self.laws_of(code).map_or(0, |p| {
            borders::settling(p, LawCategory::Bondage, |law| match law {
                Statute::PrisonLabour => 4,
                Statute::BondedLabour => 20 + farm / 10,
                Statute::Serfdom => farm * 6 / 10,
                _ => 0,
            })
        })
    }
    /// Bind those who are bound already when the campaign begins.
    pub(super) fn open_bondage(&self, pop: &mut PopulationState) -> BTreeMap<String, i32> {
        let codes: BTreeMap<String, i64> = pop
            .countries
            .keys()
            .map(|c| (c.clone(), self.bound_goal(c, 0)))
            .filter(|(_, v)| *v > 0)
            .collect();
        for p in pop.provinces.values_mut() {
            let Some(share) = codes.get(&p.counted_for) else {
                continue;
            };
            for c in &mut p.communities {
                let n = (c.labour() * share / 1000).min(c.doing(PopJob::Farm));
                c.work[PopJob::Farm as usize] -= n as u32;
                c.work[PopJob::Bound as usize] += n as u32;
            }
        }
        codes.into_iter().map(|(c, v)| (c, v as i32)).collect()
    }
    /// Bind and free people, a little every month. Freedom comes faster than bondage.
    pub(super) fn bondage_month(&self, pop: &mut PopulationState, month: u64) {
        let bound = PopJob::Bound as usize;
        for (id, p) in &mut pop.provinces {
            let labour = p.labour();
            let held = p.doing(PopJob::Bound);
            let farm = (p.doing(PopJob::Farm) + held) * 1000 / labour.max(1);
            let goal = labour * self.bound_goal(&p.counted_for, farm) / 1000;
            if goal == held {
                continue;
            }
            let place = stir(month, crate::stable_hash(id.as_bytes()));
            if goal < held {
                let mut freed = whole(held - goal, (1, 6), stir(place, 400));
                for c in &mut p.communities {
                    let n = freed.min(c.doing(PopJob::Bound));
                    if p.market.is_some() {
                        c.bind_trades(true, n);
                    }
                    c.work[bound] -= n as u32;
                    c.work[PopJob::Idle as usize] += n as u32;
                    freed -= n;
                }
                continue;
            }
            let mut taken = whole(goal - held, (1, 24), stir(place, 400));
            for from in [PopJob::Farm, PopJob::Idle] {
                // Those who are looked down on are taken first: the poorest communities.
                let fit: Vec<i64> = p
                    .communities
                    .iter()
                    .map(|c| c.doing(from) * i64::from(110 - c.living.min(100)))
                    .collect();
                for (c, n) in p.communities.iter_mut().zip(labour::take_from(taken, &fit)) {
                    let mut n = n.min(c.doing(from));
                    if p.market.is_some() {
                        n = c.bind_trades(false, n);
                    }
                    c.work[from as usize] -= n as u32;
                    c.work[bound] += n as u32;
                    taken -= n;
                }
            }
        }
    }
    /// Thousandths of the workforce bound today, and how many more than at the start.
    pub fn bound_share(&self, code: &str) -> (i32, i32) {
        self.strategy
            .as_ref()
            .and_then(|s| s.population.countries.get(code))
            .map_or((0, 0), |b| (b.bound, b.bound - b.first_bound))
    }
    /// What bondage costs a power every month.
    pub(super) fn bondage_costs(&mut self, content: &Content, pop: &mut PopulationState) {
        let mut sums: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for p in pop.provinces.values() {
            let e = sums.entry(p.counted_for.clone()).or_default();
            e.0 += p.doing(PopJob::Bound);
            e.1 += p.labour();
        }
        let mut shamed = vec![];
        for (code, (bound, labour)) in sums {
            let Some(book) = pop.countries.get_mut(&code) else {
                continue;
            };
            book.bound = (bound * 1000 / labour.max(1)) as i32;
            let more = book.bound - book.first_bound;
            let id = CountryId(code);
            if !self.st().nations.contains_key(&id) {
                continue;
            }
            let nation = self.nation_mut(&id);
            nation.set_modifier(
                "Forced labour",
                EffectKind::Income,
                -(more * 3 / 2).clamp(0, 600),
            );
            nation.set_modifier(
                "Fear and flight",
                EffectKind::PublicMood,
                -(more / 15).clamp(0, 15),
            );
            if more >= 10 {
                nation.prestige = (nation.prestige - 1 - more / 100).max(0);
                shamed.push((id, 1 + more / 150));
            }
        }
        for (id, by) in shamed {
            let others: Vec<CountryId> = self
                .countries
                .keys()
                .filter(|c| **c != id)
                .cloned()
                .collect();
            for other in others {
                if self.st().politics.countries[&other].regime.competitive() {
                    self.st_mut().shift_opinion(&other, &id, -by);
                    // Agreements end one by one, without a word from the other side.
                    if self.st().has_pact(&other, &id, Pact::Trade)
                        && other != self.player
                        && self.roll(&format!("bondage:{}:{}", other.0, id.0), 100) < 4
                    {
                        self.ai_order(
                            content,
                            &other,
                            StrategyAction::BreakPact {
                                target: id.clone(),
                                pact: Pact::Trade,
                            },
                        );
                    }
                }
            }
        }
    }
    /// Evidence and anger that forced labour adds elsewhere, in points from 0 to 10.
    pub(in crate::strategy) fn bondage_weight(&self, code: &str) -> i32 {
        (self.bound_share(code).1 / 12).clamp(0, 10)
    }
}
