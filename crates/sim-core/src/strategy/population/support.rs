//! Money that reaches people without work of theirs: what the state pays the old, the young
//! and the jobless, and what relatives abroad send home.
use super::pensions::past_age;
use super::*;

/// How much support one person draws on average: beyond the retirement age, without work,
/// and as a child. AUTHORED after the usual weight of pensions in public transfers.
const NEED: [i64; 3] = [8, 4, 1];
/// Months in which the payments of a country move to where the need is.
const SLOW: i64 = 12;

impl ProvincePeople {
    /// Need for support, in people weighted by how much they usually draw.
    fn need(&self, retire: i32) -> i64 {
        let mut ages = [0_i64; AGE_BANDS];
        for c in &self.communities {
            for (sum, n) in ages.iter_mut().zip(c.ages) {
                *sum += i64::from(n);
            }
        }
        past_age(&ages, retire) * NEED[0]
            + self.doing(PopJob::Idle) * NEED[1]
            + ages[..3].iter().sum::<i64>() * NEED[2]
    }
}
impl Community {
    /// Need of the old and the children, who live with everybody of their people, and need of
    /// those without work.
    fn needs(&self, retire: i32) -> [i64; 2] {
        let ages = self.ages.map(i64::from);
        [
            past_age(&ages, retire) * NEED[0] + ages[..3].iter().sum::<i64>() * NEED[2],
            i64::from(self.work[PopJob::Idle as usize]) * NEED[1],
        ]
    }
}
impl ProvincePeople {
    /// Give each group the part of the money that its old, its children and its jobless draw.
    /// Returns the dollars nobody was there to take.
    pub(super) fn support(&mut self, retire: i32, dollars: i64) -> i64 {
        let mut weights = vec![];
        for c in &self.communities {
            // Whoever lives here without papers gets nothing from the state.
            let papers = match c.papers {
                PopPapers::Without => 0,
                papers => trades::paid(papers),
            };
            let [family, idle] = c.needs(retire);
            let heads: i64 = c.trades.iter().map(PopTrade::heads).sum::<i64>().max(1);
            let jobless = c.at_trade(eco_job::IDLE).max(1);
            for t in &c.trades {
                let mut need = eco_part(family * 1000, t.heads(), heads);
                if usize::from(t.job) == eco_job::IDLE {
                    need += eco_part(idle * 1000, t.heads(), jobless);
                }
                weights.push(need * papers);
            }
        }
        if dollars <= 0 || weights.iter().all(|w| *w == 0) {
            return dollars;
        }
        let parts = labour::share_out(dollars, &weights);
        let trades = self.communities.iter_mut().flat_map(|c| &mut c.trades);
        for (t, v) in trades.zip(parts) {
            t.savings += v;
            t.got += v;
        }
        0
    }
}
impl PopulationState {
    /// Tell the economy once a month where support is needed and how much money comes from
    /// people abroad. Both only steer payments; no money is made here.
    pub(in crate::strategy) fn follow_support(&mut self, eco: &mut EcoState) {
        let mut needs: BTreeMap<&str, BTreeMap<&str, i64>> = BTreeMap::new();
        for place in &eco.places {
            let Some(p) = self.provinces.get(&place.id) else {
                continue;
            };
            let retire = self
                .countries
                .get(&place.land)
                .map_or(780, |b| b.pension.age);
            let need = p.need(retire).max(1);
            needs
                .entry(&place.land)
                .or_default()
                .insert(&place.id, need);
        }
        for (code, needs) in needs {
            let Some(land) = eco.lands.get_mut(code) else {
                continue;
            };
            // A country with places nobody follows here keeps its shares.
            if land.elders.len() != needs.len()
                || !needs.keys().all(|id| land.elders.contains_key(*id))
            {
                continue;
            }
            let ids: Vec<&str> = needs.keys().copied().collect();
            let goal = apportion(1_000_000, &needs.into_values().collect::<Vec<_>>());
            let next: Vec<i64> = ids
                .iter()
                .zip(goal)
                .map(|(id, goal)| (land.elders[*id] * (SLOW - 1) + goal).max(1))
                .collect();
            for (id, share) in ids.iter().zip(apportion(1_000_000, &next)) {
                land.elders.insert((*id).to_string(), share);
            }
        }
        for (code, book) in &mut self.countries {
            let before = std::mem::replace(&mut book.sent_told, book.sent);
            if let Some(land) = eco.lands.get_mut(code)
                && before > 0
            {
                // A border that moves changes the numbers at once, the habits of families not.
                let now = book.sent.clamp(before * 9 / 10, before * 11 / 10 + 1);
                land.sent_home = eco_part(land.sent_home, now, before);
            }
        }
    }
}
