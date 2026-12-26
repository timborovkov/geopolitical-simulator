//! Provinces: where people live, where industry stands and what connects them.
//!
//! What stands in a province is in the economy of buildings; the levels here show it by group
//! of goods, and [`World::settle_provinces`] keeps their sum equal to the national figures. Shares, infrastructure, moods and
//! every effect are AUTHORED GAME VALUES, not statistics.
//!
//! For other systems: [`StrategyState::provinces_of`], [`StrategyState::province_holder`]
//! and [`World::transfer_province`]. A smaller state is one province under its own code.
use super::*;

mod ai;
mod deals;
mod orders;
mod table;
mod views;
mod works;
pub use deals::*;
pub use orders::*;
pub use table::*;
pub(in crate::strategy) use views::province_distance;
pub use works::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Province {
    /// The power or smaller state that rules here.
    pub holder: String,
    pub levels: [i32; GOODS],
    pub infrastructure: i32,
    /// Finished stages of each [`ProvinceWork`].
    pub stages: [i32; 3],
    pub mood: i32,
    /// Industry standing here when the campaign began.
    pub founded: i32,
}
impl Province {
    pub fn industry(&self) -> i32 {
        self.levels.iter().sum()
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvinceState {
    pub provinces: BTreeMap<String, Province>,
    pub projects: Vec<ProvinceProject>,
    /// Foreign offers waiting for the player.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<ProvinceOffer>,
    /// Payments owed for roads and ports that foreigners built.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leases: Vec<ProvinceLease>,
    /// Smaller states whose holder follows an occupation.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub held: std::collections::BTreeSet<String>,
}

/// Split `total` by weight; the largest remainders take what is left over.
pub(in crate::strategy) fn portion(total: i32, weights: &[i64]) -> Vec<i32> {
    let sum: i64 = weights.iter().sum::<i64>().max(1);
    let exact: Vec<i64> = weights.iter().map(|w| i64::from(total) * w).collect();
    let mut out: Vec<i32> = exact.iter().map(|v| (v / sum) as i32).collect();
    let mut order: Vec<usize> = (0..weights.len()).filter(|i| weights[*i] > 0).collect();
    order.sort_by_key(|i| (-(exact[*i] % sum), *i));
    let left = total - out.iter().sum::<i32>();
    for i in order.iter().cycle().take(left.max(0) as usize) {
        out[*i] += 1;
    }
    out
}
impl ProvinceState {
    pub(super) fn opening(content: &Content, industry: &IndustryState) -> Self {
        let mut state = Self::default();
        let Some(rules) = &content.strategy else {
            return state;
        };
        for (id, n) in &industry.nations {
            let rows: Vec<&ProvinceProfile> = province_profiles()
                .iter()
                .filter(|p| &p.country == id)
                .collect();
            let approval = content
                .country(id)
                .map_or(50, |c| c.approval.units() as i32);
            let mut levels = vec![[0; GOODS]; rows.len()];
            for good in Good::ALL {
                let k = good.index();
                let known = rows.iter().any(|p| p.special(*good));
                let weights: Vec<i64> = rows
                    .iter()
                    .map(|p| {
                        let share = i64::from(p.economy);
                        match (p.special(*good), good.info().extracted && known) {
                            (true, _) => share * 4,
                            (false, true) => 0,
                            (false, false) => share,
                        }
                    })
                    .collect();
                for (row, v) in levels.iter_mut().zip(portion(n.levels[k], &weights)) {
                    row[k] = v;
                }
            }
            for (p, levels) in rows.iter().zip(levels) {
                state.provinces.insert(
                    p.id.clone(),
                    Province {
                        holder: id.0.clone(),
                        founded: levels.iter().sum(),
                        levels,
                        infrastructure: p.infrastructure,
                        stages: [0; 3],
                        mood: opening_mood(approval, p.restive, p.infrastructure),
                    },
                );
            }
        }
        for m in rules.minors.iter().filter(|m| !rules.is_promoted(&m.code)) {
            state.provinces.insert(
                m.code.clone(),
                Province {
                    holder: m.code.clone(),
                    levels: [0; GOODS],
                    infrastructure: minor_infrastructure(&m.region, m.stability),
                    stages: [0; 3],
                    mood: m.stability.clamp(0, 100),
                    founded: 0,
                },
            );
        }
        state
    }
}
fn opening_mood(approval: i32, restive: i32, infrastructure: i32) -> i32 {
    (approval - restive + (infrastructure - 50) / 8).clamp(5, 95)
}
impl StrategyState {
    /// Provinces ruled by a power or a smaller state, in order of their identity.
    pub fn provinces_of<'a>(
        &'a self,
        holder: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a Province)> + 'a {
        self.provinces
            .provinces
            .iter()
            .filter(move |(_, p)| p.holder == holder)
            .map(|(id, p)| (id.as_str(), p))
    }
    /// The power or smaller state that rules a province.
    pub fn province_holder(&self, province: &str) -> Option<&str> {
        self.provinces
            .provinces
            .get(province)
            .map(|p| p.holder.as_str())
    }
    pub fn province(&self, id: &str) -> Option<&Province> {
        self.provinces.provinces.get(id)
    }
}
impl World {
    /// Hand a province to another power or state, or to itself. Its industries change hands with it;
    /// people, taxes and the national accounts are the caller's business.
    pub fn transfer_province(&mut self, province: &str, to: &str) -> Result<(), String> {
        let state: &mut StrategyState = self.strategy.as_mut().ok_or("No provinces here.")?;
        let p = state
            .provinces
            .provinces
            .get_mut(province)
            .ok_or("Unknown province.")?;
        if !state.nations.contains_key(&CountryId(to.into()))
            && !state.minors.contains_key(to)
            && to != province
        {
            return Err("Unknown government.".into());
        }
        let from = std::mem::replace(&mut p.holder, to.into());
        if from == to {
            return Ok(());
        }
        let levels = p.levels;
        if let Some(n) = state.industry.nations.get_mut(&CountryId(from)) {
            for (have, v) in n.levels.iter_mut().zip(levels) {
                *have = (*have - v).max(0);
            }
        }
        if let Some(n) = state.industry.nations.get_mut(&CountryId(to.into())) {
            for (have, v) in n.levels.iter_mut().zip(levels) {
                *have = (*have + v).min(200);
            }
        }
        state
            .provinces
            .projects
            .retain(|w| w.province != province || w.host == to);
        self.settle_provinces();
        Ok(())
    }
    /// Follow occupations of smaller states, and keep the levels of the provinces of each power
    /// equal to its national industry. Between two weeks other systems change only the sum; the
    /// buildings say after every week what stands where.
    pub(in crate::strategy) fn settle_provinces(&mut self) {
        let mut provinces = std::mem::take(&mut self.st_mut().provinces);
        let state = self.st();
        for code in state.minors.keys() {
            let Some(p) = provinces.provinces.get_mut(code) else {
                continue;
            };
            if let Some(h) = state.theatre.holdings.get(code) {
                p.holder.clone_from(&h.owner.0);
                provinces.held.insert(code.clone());
            } else if provinces.held.remove(code) {
                p.holder.clone_from(code);
            }
        }
        let mut owned: BTreeMap<String, Vec<(i32, &mut Province)>> = BTreeMap::new();
        for (key, p) in &mut provinces.provinces {
            if let Some(profile) = province_profile(key) {
                let own = owned.entry(p.holder.clone()).or_default();
                own.push((profile.economy, p));
            }
        }
        for (id, n) in &state.industry.nations {
            let mut own = owned.remove(&id.0).unwrap_or_default();
            for k in 0..GOODS {
                let placed: i32 = own.iter().map(|(_, p)| p.levels[k]).sum();
                let mut more = n.levels[k] - placed;
                while more != 0 {
                    let site = own
                        .iter_mut()
                        .filter(|(_, p)| more > 0 || p.levels[k] > 0)
                        .max_by_key(|(size, p)| (p.levels[k], *size));
                    let Some((_, p)) = site else { break };
                    let step = if more > 0 {
                        more.min(200 - p.levels[k])
                    } else {
                        more.max(-p.levels[k])
                    };
                    if step == 0 {
                        break;
                    }
                    p.levels[k] += step;
                    more -= step;
                }
            }
        }
        self.st_mut().provinces = provinces;
    }
    pub(super) fn provinces_daily(&mut self, content: &Content) {
        if self.st().provinces.provinces.is_empty() {
            // A campaign saved before provinces existed takes the opening table.
            let opened = ProvinceState::opening(content, &self.st().industry);
            self.st_mut().provinces = opened;
        }
        self.step_province_projects(content);
        self.expire_province_offers(content);
        self.settle_provinces();
    }
    pub(super) fn provinces_monthly(&mut self, content: &Content) {
        self.settle_province_leases(content);
        let occupied = self.occupied_provinces();
        let ids: Vec<String> = self.st().provinces.provinces.keys().cloned().collect();
        for id in ids {
            let target = if province_profile(&id).is_some() {
                self.province_mood_parts(&id, occupied.contains_key(&id))
                    .iter()
                    .map(|(_, v)| v)
                    .sum::<i32>()
            } else {
                self.st().minors.get(&id).map_or(50, |m| m.stability)
            };
            let p = self
                .st_mut()
                .provinces
                .provinces
                .get_mut(&id)
                .expect("province");
            p.mood = (p.mood + (target - p.mood).clamp(-3, 2)).clamp(0, 100);
        }
    }
    pub(super) fn provinces_validate(&self) -> Result<(), String> {
        let state = self.st();
        let s = &state.provinces;
        if s.provinces.is_empty() {
            return Ok(());
        }
        let fail = |what: &str| Err(format!("Invalid provinces: {what}"));
        let known = |code: &str| {
            state.minors.contains_key(code) || state.nations.contains_key(&CountryId(code.into()))
        };
        for (id, p) in &s.provinces {
            if (province_profile(id).is_none() && !state.minors.contains_key(id))
                || !(known(&p.holder) || &p.holder == id)
                || !p.levels.iter().all(|v| (0..=200).contains(v))
                || !(0..=100).contains(&p.infrastructure)
                || !(0..=100).contains(&p.mood)
                || !p.stages.iter().all(|v| (0..=PROVINCE_STAGES).contains(v))
            {
                return fail(id);
            }
        }
        for (id, n) in &state.industry.nations {
            let mut placed = [0; GOODS];
            let mut any = false;
            for (key, p) in state.provinces_of(&id.0) {
                if province_profile(key).is_some() {
                    any = true;
                    for (sum, v) in placed.iter_mut().zip(p.levels) {
                        *sum += v;
                    }
                }
            }
            if any && placed != n.levels {
                return fail(&format!("the industries of {} do not add up", id.0));
            }
        }
        if s.projects.iter().any(|w| {
            !s.provinces.contains_key(&w.province)
                || w.id >= state.next_id
                || w.done >= w.days
                || w.paid < 0
                || !known(&w.host)
                || !known(&w.payer.0)
        }) {
            return fail("projects");
        }
        if s.offers.iter().any(|o| {
            o.id >= state.next_id || !s.provinces.contains_key(&o.province) || !known(&o.from.0)
        }) || s.leases.iter().any(|l| {
            l.yearly < 0 || !s.provinces.contains_key(&l.province) || !known(&l.investor.0)
        }) {
            return fail("foreign deals");
        }
        Ok(())
    }
}
