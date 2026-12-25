//! Provinces: where people live, where industry stands and what connects them.
//!
//! National industry stays the authority. Each province holds a part of the national
//! levels, and [`World::settle_provinces`] places whatever other systems added or
//! closed, so the parts always sum to the whole. Shares, infrastructure, moods and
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
pub use views::*;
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
/// Where one construction project of the national queue stands.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvinceSite {
    pub province: String,
    pub good: Good,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvinceState {
    pub provinces: BTreeMap<String, Province>,
    /// Sites by the identity of the works.
    pub sites: BTreeMap<u64, ProvinceSite>,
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
    /// How well placed each industry was at the start, in hundredths of a percent.
    pub usual: BTreeMap<CountryId, [i32; GOODS]>,
}

/// Split `total` by weight; the largest remainders take what is left over.
fn portion(total: i32, weights: &[i64]) -> Vec<i32> {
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
            state.usual.insert(id.clone(), state.placement(id));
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
    /// How well the industries of a power are placed, in hundredths of a percent.
    fn placement(&self, id: &CountryId) -> [i32; GOODS] {
        let mut sum = [0i64; GOODS];
        let mut levels = [0i64; GOODS];
        for (key, p) in self.provinces.iter().filter(|(_, p)| p.holder == id.0) {
            let Some(profile) = province_profile(key) else {
                continue;
            };
            let dug_up = self.projects.iter().any(|w| &w.province == key);
            let ground = i64::from(ground_yield(p)) - if dug_up { 200 } else { 0 };
            for g in Good::ALL {
                let k = g.index();
                let special = if profile.special(*g) { 800 } else { 0 };
                sum[k] += i64::from(p.levels[k]) * (special + ground);
                levels[k] += i64::from(p.levels[k]);
            }
        }
        std::array::from_fn(|k| (sum[k] / levels[k].max(1)) as i32)
    }
}
fn opening_mood(approval: i32, restive: i32, infrastructure: i32) -> i32 {
    (approval - restive + (infrastructure - 50) / 8).clamp(5, 95)
}
/// What roads, power and public order do for any industry, in hundredths of a percent.
fn ground_yield(p: &Province) -> i32 {
    (p.infrastructure - 50) * 25 + (p.mood - 40).min(0) * 25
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
        state.provinces.sites.retain(|_, s| s.province != province);
        self.settle_provinces();
        Ok(())
    }
    /// Percent of extra output from better roads and better sites than at the start, less
    /// what stands idle behind enemy lines, in rebel hands and after disasters.
    pub fn province_bonus(&self, id: &CountryId) -> [i64; GOODS] {
        let state = &self.st().provinces;
        let Some(usual) = state.usual.get(id) else {
            return [0; GOODS];
        };
        let now = state.placement(id);
        let (idle, rebels) = (self.ground_idle(id), self.rebel_idle(id));
        let wreck = self.shock_idle(id);
        let levels = &self.st().industry.nations[id].levels;
        std::array::from_fn(|k| {
            if levels[k] == 0 {
                0
            } else {
                i64::from((now[k] - usual[k]) / 100).clamp(-10, 12) - idle[k] - rebels[k] - wreck[k]
            }
        })
    }
    /// Percent off freight from new ports.
    pub fn province_freight(&self, id: &CountryId) -> i32 {
        let stages: i32 = self
            .st()
            .provinces_of(&id.0)
            .map(|(_, p)| p.stages[ProvinceWork::Port as usize])
            .sum();
        stages.min(8)
    }
    /// Give every project a site, follow occupations, and place or remove levels until
    /// the provinces of each power sum to its national industry.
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
        let gone: Vec<ProvinceSite> = {
            let standing: std::collections::BTreeSet<u64> = state
                .industry
                .nations
                .values()
                .flat_map(|n| n.works.iter().map(|w| w.id))
                .collect();
            let gone = provinces
                .sites
                .iter()
                .filter(|(id, _)| !standing.contains(id))
                .map(|(_, s)| s.clone())
                .collect();
            provinces.sites.retain(|id, _| standing.contains(id));
            gone
        };
        // What each power has in its provinces; a power only ever changes its own below.
        let mut counted: BTreeMap<String, [i32; GOODS]> = BTreeMap::new();
        for (key, p) in &provinces.provinces {
            if province_profile(key).is_some() {
                let row = counted.entry(p.holder.clone()).or_insert([0; GOODS]);
                for (sum, v) in row.iter_mut().zip(p.levels) {
                    *sum += v;
                }
            }
        }
        for (id, n) in &state.industry.nations {
            for w in &n.works {
                if let WorksKind::Expand { good } = w.kind
                    && !provinces.sites.contains_key(&w.id)
                    && let Some(province) = provinces.best_site(id, good)
                {
                    provinces
                        .sites
                        .insert(w.id, ProvinceSite { province, good });
                }
            }
            let mut placed = counted.get(&id.0).copied().unwrap_or([0; GOODS]);
            if placed == n.levels {
                continue;
            }
            for g in Good::ALL {
                let k = g.index();
                let mut finished = gone.iter().filter(|s| {
                    s.good == *g
                        && provinces
                            .provinces
                            .get(&s.province)
                            .is_some_and(|p| p.holder == id.0)
                });
                let mut chosen: Vec<String> =
                    finished.by_ref().map(|s| s.province.clone()).collect();
                while placed[k] < n.levels[k] {
                    let site = chosen.pop().or_else(|| provinces.best_site(id, *g));
                    let Some(p) = site.and_then(|s| provinces.provinces.get_mut(&s)) else {
                        break;
                    };
                    p.levels[k] += 1;
                    placed[k] += 1;
                }
                while placed[k] > n.levels[k] {
                    let Some(p) = provinces
                        .worst_site(id, *g)
                        .and_then(|s| provinces.provinces.get_mut(&s))
                    else {
                        break;
                    };
                    p.levels[k] -= 1;
                    placed[k] -= 1;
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
        if s.sites
            .values()
            .any(|x| !s.provinces.contains_key(&x.province))
            || s.projects.iter().any(|w| {
                !s.provinces.contains_key(&w.province)
                    || w.id >= state.next_id
                    || w.done >= w.days
                    || w.paid < 0
                    || !known(&w.host)
                    || !known(&w.payer.0)
            })
        {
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
