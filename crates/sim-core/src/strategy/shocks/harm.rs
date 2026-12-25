//! Damage: one small function for each system that suffers it, and how it heals. When a
//! system wants to work out its own losses, only its function here has to change.
use super::super::views::bps;
use super::*;

impl World {
    /// Deaths and lost homes. The population system buries the dead of `toll` at the end
    /// of the month, and moves those who give up (`shock_leavers`).
    pub(super) fn harm_people(&mut self, province: &str, dead: i64, homeless: i64) {
        if dead > 0 {
            // Children and the old die more often than their number.
            let bands =
                (self.st().province_people(province)).map_or([3, 6, 1], ProvincePeople::bands);
            let weight = [bands[0] * 13, bands[1] * 8, bands[2] * 20];
            let all = weight.iter().sum::<i64>().max(1);
            let young = i128::from(dead) * i128::from(weight[0]) / i128::from(all);
            let old = i128::from(dead) * i128::from(weight[2]) / i128::from(all);
            let row = (self.st_mut().shocks.toll)
                .entry(province.into())
                .or_default();
            row[0] += young as i64;
            row[2] += old as i64;
            row[1] += dead - young as i64 - old as i64;
        }
        if homeless > 0 {
            let most = self.shock_people(province) / 3;
            let w = self.st_mut().shocks.wound_mut(province);
            w.homeless = (w.homeless + homeless).min(most.max(w.homeless));
        }
    }
    /// People without a home who give up on their province this month: one in fifty, so
    /// that a slow repair drives more of them away for good.
    pub(in crate::strategy) fn shock_leavers(&self) -> BTreeMap<String, i64> {
        (self.st().shocks.wounds.iter())
            .filter(|(_, w)| w.homeless >= 1000)
            .map(|(id, w)| (id.clone(), w.homeless / 50))
            .collect()
    }
    /// Those who moved away no longer wait for a home where they came from.
    pub(in crate::strategy) fn shock_left<'a>(
        &mut self,
        gone: impl Iterator<Item = (&'a str, i64)>,
    ) {
        for (id, n) in gone {
            if let Some(w) = self.st_mut().shocks.wounds.get_mut(id) {
                w.homeless = (w.homeless - n).max(0);
            }
        }
    }
    /// Industry that stands still until it is repaired, in thousandths.
    pub(super) fn harm_output(&mut self, province: &str, by: i32) {
        if by > 0 {
            let w = self.st_mut().shocks.wound_mut(province);
            w.wreck = (w.wreck + by).min(MOST_WRECK);
        }
    }
    /// Roads, bridges and power lines.
    pub(super) fn harm_roads(&mut self, province: &str, by: i32) {
        let state = self.st_mut();
        let Some(p) = state.provinces.provinces.get_mut(province) else {
            return;
        };
        let lost = by.min(p.infrastructure - 8).clamp(0, 25);
        if lost > 0 {
            p.infrastructure -= lost;
            state.shocks.wound_mut(province).roads += lost;
        }
    }
    /// Buildings of the main city; the harbour and other towns fare a little better.
    pub(super) fn harm_cities(&mut self, province: &str, by: i32) {
        if by > 0 {
            self.st_mut().cities.ruin_by(province, by.min(60));
        }
    }
    /// The harvest of a country: what is missing, and what the stores gave.
    pub(super) fn harm_harvest(&mut self, holder: &str, felt: i32, covered: i32) {
        if !self.is_power(holder) {
            return;
        }
        let id = CountryId(holder.into());
        let before = self.protection(&id);
        if felt == before.harvest && covered == 0 {
            return;
        }
        let p = self.protection_mut(&id);
        p.harvest = felt;
        let stores = &mut p.built[Safeguard::Stores as usize];
        *stores = (*stores - covered / 4).max(0);
    }
    /// Thousandths of the harvest that a country lacks today.
    pub(crate) fn harvest_lost(&self, id: &CountryId) -> i64 {
        (self.strategy.as_ref())
            .and_then(|s| s.shocks.nations.get(id))
            .map_or(0, |p| p.harvest.into())
    }
    /// Thousandths by which reservoirs lie below their usual level.
    pub(in crate::strategy) fn reservoir_loss(&self, id: &CountryId) -> i32 {
        let state = self.st();
        let (mut sum, mut all) = (0, 0);
        for (key, _) in state.provinces_of(&id.0) {
            let weight = province_profile(key).map_or(100, |p| p.people);
            sum += weight * state.shocks.wound(key).dry;
            all += weight;
        }
        sum / all.max(1) / 2
    }
    /// Industry that stands still after disasters, in percent of each good.
    pub fn shock_idle(&self, id: &CountryId) -> [i64; GOODS] {
        let state = self.st();
        let mut lost = [0_i64; GOODS];
        if state.shocks.wounds.is_empty() {
            return lost;
        }
        for (key, w) in state.shocks.wounds.iter().filter(|(_, w)| w.wreck > 0) {
            if let Some(p) = state.province(key).filter(|p| p.holder == id.0) {
                for (sum, v) in lost.iter_mut().zip(p.levels) {
                    *sum += i64::from(v * w.wreck);
                }
            }
        }
        if let Some(n) = state.industry.nations.get(id) {
            for (sum, all) in lost.iter_mut().zip(n.levels) {
                *sum = *sum / 10 / i64::from(all.max(1));
            }
        }
        lost
    }
    /// Repairs, returning people and what the damage costs the state each month.
    pub(super) fn wounds_monthly(&mut self) {
        let ids: Vec<String> = self.st().shocks.wounds.keys().cloned().collect();
        let mut cost: BTreeMap<String, i64> = BTreeMap::new();
        let mut pace: BTreeMap<String, i64> = BTreeMap::new();
        for id in ids {
            let Some(holder) = self.st().province_holder(&id).map(str::to_owned) else {
                continue;
            };
            let speed = *pace
                .entry(holder.clone())
                .or_insert_with(|| self.repair_pace(&holder));
            let mut dice = self.dice(&format!("repair:{id}"));
            let state = self.st_mut();
            let w = state.shocks.wound_mut(&id);
            if w.wreck > 0 {
                w.wreck -= ((i64::from(w.wreck) * speed / 1000) as i32).max(1);
                w.wreck = w.wreck.max(0);
            }
            if w.homeless > 0 {
                w.homeless -= (w.homeless * (speed + 10) / 1000).max(50).min(w.homeless);
            }
            let mended = w.roads > 0 && (dice.next(1000) as i64) < speed * 8;
            if mended {
                w.roads -= 1;
            }
            let (wreck, gone) = (w.wreck, *w == Wound::default());
            if gone {
                state.shocks.wounds.remove(&id);
            }
            if mended && let Some(p) = state.provinces.provinces.get_mut(&id) {
                p.infrastructure = (p.infrastructure + 1).min(100);
            }
            *cost.entry(holder).or_default() += self.shock_share(&id) * i64::from(wreck);
        }
        let powers: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in powers {
            // Lost taxes: about three tenths of the output that stands still.
            let lost = cost.get(&id.0).copied().unwrap_or(0) * 3 / 1000;
            self.nation_mut(&id).set_modifier(
                "Damage from disasters",
                EffectKind::Income,
                -(lost.min(400) as i32),
            );
        }
    }
    /// Thousandths of the damage repaired in a month.
    pub(super) fn repair_pace(&self, holder: &str) -> i64 {
        let rich = 1000 - poverty(income_of(holder));
        let service = i64::from(self.protection_of(holder, Safeguard::Rescue));
        let today = self.day.units();
        let helped = (self.st().shocks.disasters.iter())
            .filter(|d| d.holder == holder && today - d.day.units() < 720)
            .map(|d| {
                d.answer.map_or(0, ReliefAnswer::repair) + (d.helpers.len() as i64 * 4).min(16)
            })
            .max()
            .unwrap_or(0);
        (25 + rich * 35 / 1000 + service * 25 / 1000 + helped).clamp(15, 130)
    }
    /// A sum of money in hundredths of a percent of output, at least one million.
    pub(super) fn shock_sum(&self, content: &Content, id: &CountryId, amount: i64) -> i64 {
        (bps(content, id, 10_000) * amount / 1_000_000).max(1)
    }
}
