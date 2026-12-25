//! Moves inside a country: from village to town and from province to province.
use super::ledger::{Postings, add_bands, in_ledger};
use super::month::AppealBook;
use super::*;
use crate::demographics::PeoplePosting;

/// Moves inside a country are planned in one direction only, towards the better place. They
/// stand for the balance between two streams that nearly cancel out, so few people move.
const NET_MOVES: i64 = 20;
/// How ready each age is to move.
const MOBILITY: [i64; AGE_BANDS] = [
    30, 22, 16, 60, 100, 90, 70, 50, 36, 26, 18, 14, 12, 10, 8, 6, 5,
];
/// One group on the road. All moves of a month are planned from the same picture of the
/// world and carried out together.
#[derive(Clone, Debug)]
pub(super) struct Move {
    pub from: String,
    pub community: usize,
    pub to: String,
    pub count: i64,
    /// Papers they get on arrival.
    pub papers: PopPapers,
    /// Thousandths by which those who leave are better schooled than those who stay.
    pub picked: i64,
}
/// Take people out of a community, the young and the unemployed first.
pub(super) fn set_out(c: &mut Community, count: i64, picked: i64) -> Community {
    let all = c.count();
    let count = count.clamp(0, all);
    let weights: Vec<i64> = c
        .ages
        .iter()
        .zip(MOBILITY)
        .map(|(n, m)| i64::from(*n) * m)
        .collect();
    let mut ages = [0_u32; AGE_BANDS];
    let mut left = count;
    for (i, v) in labour::share_out(count, &weights).into_iter().enumerate() {
        let v = v.min(i64::from(c.ages[i]));
        ages[i] = v as u32;
        left -= v;
    }
    // Large parts of a community use up its young people; the others follow.
    for (n, have) in ages.iter_mut().zip(c.ages) {
        let more = left.min(i64::from(have - *n));
        *n += more as u32;
        left -= more;
    }
    let mut out = c.clone();
    out.ages = ages;
    for (a, b) in c.ages.iter_mut().zip(ages) {
        *a -= b;
    }
    let adults = |ages: &[u32; AGE_BANDS]| ages[3..].iter().map(|v| i64::from(*v)).sum::<i64>();
    let (gone, stay) = (adults(&out.ages), adults(&c.ages));
    let labour = c.labour();
    let gone_labour = (labour * gone / (gone + stay).max(1))
        .max(labour - stay)
        .min(gone);
    let idle = PopJob::Idle as usize;
    let from_idle = i64::from(c.work[idle]).min(gone_labour / 2);
    c.work[idle] -= from_idle as u32;
    let held: Vec<i64> = c.work.iter().map(|v| i64::from(*v)).collect();
    let taken = labour::take_from(gone_labour - from_idle, &held);
    for (v, n) in c.work.iter_mut().zip(&taken) {
        *v -= *n as u32;
    }
    out.work = [0; POP_JOBS];
    out.work[idle] = (from_idle + taken.iter().sum::<i64>()) as u32;
    out.trades = c.leave_trades(gone_labour);
    // The better schooled go first, and those who stay are poorer in schooling for it.
    let stay_all = c.count();
    if stay_all > 0 && count > 0 {
        let s = i64::from(c.schooling);
        let theirs = (s * (1000 + picked) / 1000).min(950).max(s.min(950));
        out.schooling = theirs as u16;
        let lost = whole(
            (theirs - s).max(0) * count,
            (1, stay_all),
            stir(count as u64, s as u64),
        );
        c.schooling = (s - lost).max(0) as u16;
    }
    out
}
impl World {
    /// Carry out a list of moves. The ledger page gets everyone who changes country.
    pub(super) fn carry_out(
        &self,
        pop: &mut PopulationState,
        moves: Vec<Move>,
    ) -> BTreeMap<CountryId, PeoplePosting> {
        let mut step = Postings::default();
        let mut arrivals: Vec<(String, bool, Community)> = vec![];
        // Town dwellers are counted in people here, so that small moves do not round away.
        let mut towns: BTreeMap<String, i64> = BTreeMap::new();
        for m in moves {
            let Some(target) = pop.provinces.get(&m.to).map(|p| p.counted_for.clone()) else {
                continue;
            };
            let Some(p) = pop.provinces.get_mut(&m.from) else {
                continue;
            };
            let holder = p.counted_for.clone();
            let abroad = holder != target;
            // Counting a whole province is slow; once a month is enough.
            let urban = towns
                .get(&m.from)
                .copied()
                .unwrap_or_else(|| p.town_people());
            let Some(c) = p.communities.get_mut(m.community) else {
                continue;
            };
            // Somebody always stays, so that no community ends in the middle of a plan.
            let count = m.count.min(c.count() - 1);
            if count <= 0 {
                continue;
            }
            let mut group = set_out(c, count, m.picked);
            group.papers = m.papers;
            // Villages empty before towns do.
            *towns.entry(m.from.clone()).or_insert(urban) -=
                count * i64::from(p.towns) * 7 / 10_000;
            if abroad {
                p.month.departed += count;
                let hands = count * if m.papers == PopPapers::Without { 1 } else { 3 } / 3;
                if let Some(book) = pop.countries.get_mut(&holder) {
                    book.settled -= count;
                    *book.went_to.entry(target.clone()).or_default() += count;
                }
                if let Some(book) = pop.countries.get_mut(&target) {
                    book.settled += hands;
                    *book.came_from.entry(holder.clone()).or_default() += count;
                }
                if let Some(w) = pop
                    .waves
                    .iter_mut()
                    .find(|w| w.from == holder && w.people == group.people && w.to == m.to)
                {
                    w.moved += count;
                }
            } else {
                p.month.left += count;
            }
            // The land of an annexed smaller state keeps no household ledger, so moving
            // between it and the rest of the country crosses the edge of the ledger as well.
            let edge = |id: &str, code: &str| in_ledger(self, id, &CountryId(code.into()));
            if abroad || edge(&m.from, &holder) != edge(&m.to, &target) {
                if let Some(page) = step.page(self, &m.from, &holder) {
                    add_bands(&mut page.departures, group.bands());
                }
                if let Some(page) = step.page(self, &m.to, &target) {
                    add_bands(&mut page.arrivals, group.bands());
                }
            }
            arrivals.push((m.to, abroad, group));
        }
        for (to, abroad, mut group) in arrivals {
            let p = pop.provinces.get_mut(&to).expect("checked above");
            p.welcome(&mut group);
            let count = group.count();
            // Newcomers settle in towns more often than those already there.
            *towns.entry(to.clone()).or_insert_with(|| p.town_people()) +=
                count * (400 + i64::from(p.towns) * 6 / 10) / 1000;
            if abroad {
                p.month.arrived += count;
            } else {
                p.month.came += count;
            }
            match p
                .communities
                .iter_mut()
                .find(|c| c.people == group.people && c.papers == group.papers)
            {
                Some(own) => own.absorb(&group),
                None => p.communities.push(group),
            }
        }
        for (id, n) in towns {
            let p = pop.provinces.get_mut(&id).expect("moved");
            let all = p.count().max(1);
            p.towns = whole(n.max(0), (1000, all), stir(all as u64, n as u64)).min(1000) as i32;
            gather(&mut p.communities, FOOTHOLD, MAX_COMMUNITIES + NEWCOMERS);
        }
        step.0
    }
    /// Thousandths of the people who may choose freely where in the country they live.
    pub fn residence_freedom(&self, holder: &str) -> i64 {
        let Some(p) = self
            .strategy
            .as_ref()
            .and_then(|s| s.politics.countries.get(&CountryId(holder.into())))
        else {
            return 1000;
        };
        let kept = i64::from(p.enforced(LawCategory::Residence));
        let free = |law: Statute| match law {
            Statute::ResidencePermits => 400,
            Statute::FixedResidence => 60,
            _ => 1000,
        };
        let old = p
            .rollouts
            .get(&LawCategory::Residence)
            .map_or(Statute::FreeResidence, |r| r.old);
        (free(p.law(LawCategory::Residence)) * kept + free(old) * (100 - kept)) / 100
    }
    /// Everybody who leaves one province for another of the same country this month.
    pub(super) fn plan_moves_within(
        &self,
        pop: &PopulationState,
        appeal: &AppealBook,
        month: u64,
    ) -> Vec<Move> {
        let mut lands: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
        for (id, p) in &pop.provinces {
            lands.entry(p.counted_for.as_str()).or_default().push(id);
        }
        let mut moves = vec![];
        for (holder, places) in lands.into_iter().filter(|(_, v)| v.len() > 1) {
            let freedom = self.residence_freedom(holder);
            let counts: Vec<i64> = places.iter().map(|id| pop.provinces[*id].count()).collect();
            let sums: Vec<i32> = places.iter().map(|id| appeal.sum(id)).collect();
            let all: i64 = counts.iter().sum();
            // How much each people would be among its own in each of the provinces.
            let mut kin: BTreeMap<PeopleId, Vec<i32>> = BTreeMap::new();
            for (i, id) in places.iter().enumerate() {
                for c in &pop.provinces[*id].communities {
                    kin.entry(c.people).or_insert_with(|| vec![0; places.len()])[i] =
                        kinship(&pop.provinces[*id], counts[i], c.people);
                }
            }
            for (at, from) in places.iter().enumerate() {
                let here = &pop.provinces[*from];
                let away: Vec<i32> = places
                    .iter()
                    .map(|to| (appeal.distance_km(from, to) / 100 / 2).min(8) as i32)
                    .collect();
                let place = stir(month, crate::stable_hash(from.as_bytes()));
                for (k, c) in here.communities.iter().enumerate() {
                    let kin = &kin[&c.people];
                    let stay = sums[at] + kin[at];
                    let mut goals: Vec<(i64, &String)> = (0..places.len())
                        .filter(|to| *to != at)
                        .filter_map(|to| {
                            let gap = sums[to] + kin[to] - stay - away[to] + 3;
                            (gap > 0)
                                .then(|| (i64::from(gap) * (counts[to] / 1000 + 1), places[to]))
                        })
                        .collect();
                    goals.sort_by_key(|(w, id)| (-*w, *id));
                    goals.truncate(4);
                    let pull: i64 = goals.iter().map(|(w, _)| *w).sum();
                    if pull == 0 {
                        continue;
                    }
                    // Mean advantage of the rest of the country, in tenths of a point.
                    let urge = (pull * 10_000 / all.max(1)).min(160);
                    let papers = if c.papers == PopPapers::Citizen {
                        10
                    } else {
                        14
                    };
                    let bound = c.doing(PopJob::Bound) * 1000 / c.labour().max(1);
                    let free = freedom * (1000 - bound) / 1000;
                    // A small community sends a few families in some months and nobody in others.
                    let size = c.count();
                    let party = (size / 100).clamp(20, 100);
                    let count = whole(
                        size,
                        (urge * papers * free, 100_000 * 1000 * NET_MOVES * party),
                        stir(place, 200 + k as u64),
                    ) * party;
                    if count == 0 {
                        continue;
                    }
                    // Small groups do not scatter.
                    goals.truncate((count / 400 + 1) as usize);
                    let weights: Vec<i64> = goals.iter().map(|(w, _)| *w).collect();
                    for ((_, to), n) in goals.iter().zip(apportion(count, &weights)) {
                        moves.push(Move {
                            from: (*from).clone(),
                            community: k,
                            to: (*to).clone(),
                            count: n,
                            papers: c.papers,
                            picked: 100,
                        });
                    }
                }
            }
        }
        moves
    }
}
/// How much people like to live among their own, up to 12 points.
fn kinship(p: &ProvincePeople, all: i64, people: PeopleId) -> i32 {
    let own: i64 = p
        .communities
        .iter()
        .filter(|c| c.people == people)
        .map(Community::count)
        .sum();
    (own * 1000 / all.max(1) / 40).min(12) as i32
}
