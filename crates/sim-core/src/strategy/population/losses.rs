//! What other systems do to people: the dead of a disaster and those it drives away.
//!
//! Two entry points, both called once a month from `population_month`, so that the monthly
//! flows, the yearly count and the household ledger all see the same people:
//!
//! - [`World::bury_by_band`] takes deaths by province in the three age bands of the ledger;
//! - [`World::plan_flight`] turns people who give up their homes into ordinary moves, which
//!   `carry_out` books like any other.
//!
//! A new source of deaths or flight only has to fill the same two tables.
use super::ledger::{Postings, add_bands};
use super::moves::Move;
use super::*;
use crate::demographics::PeoplePosting;

/// Ages of the three bands of the ledger: children, working age, the old.
const BANDS: [std::ops::Range<usize>; 3] = [0..3, 3..13, 13..AGE_BANDS];
/// Places that people from one province flee to at most.
const REFUGES: usize = 4;
/// Fewer than this do not set out together.
const PARTY: i64 = 20;
/// A province takes in one for every so many of its own people in a month. The others wait
/// where they are, without a home, and may still see it rebuilt.
const ROOM: i64 = 400;

impl World {
    /// Bury the dead: `[children, working age, old]` by province. They are spread over the
    /// communities by number. At most half of a band dies at once.
    pub(super) fn bury_by_band(
        &self,
        pop: &mut PopulationState,
        dead: &BTreeMap<String, [i64; 3]>,
    ) -> BTreeMap<CountryId, PeoplePosting> {
        let mut step = Postings::default();
        for (id, bands) in dead {
            let Some(p) = pop.provinces.get_mut(id) else {
                continue;
            };
            let before: Vec<i64> = (p.communities.iter())
                .map(|c| c.count() - c.bands()[0])
                .collect();
            let mut buried = [0; 3];
            for ((ages, wanted), sum) in BANDS.into_iter().zip(*bands).zip(&mut buried) {
                let held: Vec<i64> = (p.communities.iter())
                    .flat_map(|c| c.ages[ages.clone()].iter().map(|n| i64::from(*n)))
                    .collect();
                let all: i64 = held.iter().sum();
                let gone = labour::take_from(wanted.clamp(0, all / 2), &held);
                *sum = gone.iter().sum();
                let cells = (p.communities.iter_mut()).flat_map(|c| &mut c.ages[ages.clone()]);
                for (n, dead) in cells.zip(gone) {
                    *n -= dead as u32;
                }
            }
            for (c, adults) in p.communities.iter_mut().zip(before) {
                // Workers die in proportion to the adults of their community.
                let lost = adults - (c.count() - c.bands()[0]);
                let held: Vec<i64> = c.work.iter().map(|n| i64::from(*n)).collect();
                let fewer = c.labour() * lost / adults.max(1);
                for (n, gone) in c.work.iter_mut().zip(labour::take_from(fewer, &held)) {
                    *n -= gone as u32;
                }
            }
            p.month.deaths += buried.iter().sum::<i64>();
            let holder = p.counted_for.clone();
            if let Some(page) = step.page(self, id, &holder) {
                add_bands(&mut page.deaths, buried);
            }
        }
        step.0
    }
    /// Where people go who give up their homes: to provinces of the same country that are
    /// large, close and unharmed, first of all to their towns, and no more than a province has
    /// room for. Nobody can leave a country of one province this way;
    /// there the loss of homes counts among the reasons to go abroad.
    pub(super) fn plan_flight(
        &self,
        pop: &PopulationState,
        leaving: &BTreeMap<String, i64>,
    ) -> Vec<Move> {
        let mut moves = vec![];
        let mut taken: BTreeMap<&String, i64> = BTreeMap::new();
        for (from, count) in leaving {
            let Some(here) = pop.provinces.get(from).filter(|_| *count >= PARTY) else {
                continue;
            };
            let at = province_place(from);
            let mut goals: Vec<(i64, &String)> = (pop.provinces.iter())
                .filter(|(id, p)| {
                    *id != from && p.counted_for == here.counted_for && !leaving.contains_key(*id)
                })
                .map(|(id, p)| {
                    let km = province_distance(at, province_place(id)).isqrt() * 111 / 10;
                    ((p.count() + p.town_people() * 3) / (km + 200) + 1, id)
                })
                .collect();
            goals.sort_by_key(|(w, id)| (-*w, *id));
            goals.truncate(REFUGES.min((count / PARTY) as usize));
            let weights: Vec<i64> = goals.iter().map(|(w, _)| *w).collect();
            let sizes: Vec<i64> = here.communities.iter().map(Community::count).collect();
            for ((_, to), n) in goals.iter().zip(labour::share_out(*count, &weights)) {
                let full = taken.entry(to).or_default();
                let n = n.min(pop.provinces[*to].count() / ROOM - *full).max(0);
                *full += n;
                let parts = labour::share_out(n, &sizes);
                for (community, count) in parts.into_iter().enumerate().filter(|(_, n)| *n > 0) {
                    moves.push(Move {
                        from: from.clone(),
                        community,
                        to: (*to).clone(),
                        count,
                        papers: here.communities[community].papers,
                        picked: 0,
                        settled: true,
                    });
                }
            }
        }
        moves
    }
}
#[cfg(test)]
mod tests;
