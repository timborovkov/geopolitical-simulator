//! Shocks nobody chose: natural disasters, droughts, epidemics and a warming climate.
//!
//! Where something can happen follows from the hazard grid, the season and the state of
//! a country; whether it does is an indexed draw. How bad it gets depends on wealth and
//! on protection built up over years. Nothing here has a date and nothing retells
//! history. Rates, chances and effects are AUTHORED GAME VALUES; `docs/shocks.md` and
//! `data/README.md` name what is observed.
//!
//! For other systems: [`World::harvest_lost`], [`World::shock_idle`],
//! [`World::reservoir_loss`] and [`ShockState::toll`]. Damage goes the other way through
//! one function per system in `harm`.
use super::*;

mod cards;
mod climate;
mod fever;
mod fever_run;
mod harm;
mod ready;
mod relief;
mod risk;
mod strike;
mod views;
pub(in crate::strategy) use cards::is_shock_card;
pub use climate::*;
pub use fever::*;
pub use ready::*;
pub use relief::*;
pub use risk::*;
pub use strike::*;
pub use views::*;

simple_enum!(Hazard {
    Quake => "Earthquake",
    Wave => "Tsunami",
    Storm => "Storm",
    Flood => "Flood",
    Drought => "Drought",
    Heat => "Heatwave",
    Fire => "Wildfire",
    Volcano => "Volcanic eruption",
});

/// Damage in one province that has not healed yet. Shares are thousandths.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Wound {
    /// People who have lost their homes and not returned.
    #[serde(default, skip_serializing_if = "none")]
    pub homeless: i64,
    /// Part of the province's industry that stands still.
    #[serde(default, skip_serializing_if = "still")]
    pub wreck: i32,
    /// Points of infrastructure waiting to be rebuilt.
    #[serde(default, skip_serializing_if = "still")]
    pub roads: i32,
    /// Part of a normal harvest missing this month.
    #[serde(default, skip_serializing_if = "still")]
    pub dry: i32,
}
fn none(v: &i64) -> bool {
    *v == 0
}
fn still(v: &i32) -> bool {
    *v == 0
}
/// Most of a province's industry that disasters can stop together.
pub const MOST_WRECK: i32 = 400;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShockState {
    /// Protection and standing rules, only for governments that have changed anything
    /// from the opening table.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub nations: BTreeMap<CountryId, Protection>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub wounds: BTreeMap<String, Wound>,
    /// Droughts still running, and what happened lately; oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disasters: Vec<Disaster>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outbreaks: Vec<Outbreak>,
    /// Warming since 1 January 2000 in millionths of a degree.
    #[serde(default, skip_serializing_if = "none")]
    pub warming: i64,
    /// Emissions of all governments in the first month, to measure later ones against.
    #[serde(default, skip_serializing_if = "none")]
    pub first_smoke: i64,
    /// The dead by province, in the three age bands of the household ledger: children,
    /// people of working age, the old. The population system buries them once a month.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub toll: BTreeMap<String, [i64; 3]>,
}
impl ShockState {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
    pub fn wound(&self, province: &str) -> Wound {
        self.wounds.get(province).copied().unwrap_or_default()
    }
    pub fn disaster(&self, id: u64) -> Option<&Disaster> {
        self.disasters.iter().find(|d| d.id == id)
    }
    pub fn outbreak(&self, id: u64) -> Option<&Outbreak> {
        self.outbreaks.iter().find(|o| o.id == id)
    }
    fn wound_mut(&mut self, province: &str) -> &mut Wound {
        self.wounds.entry(province.into()).or_default()
    }
}
/// Several independent numbers from one draw.
#[derive(Clone, Copy)]
struct Dice(u64);
impl Dice {
    /// The next number in 0..n.
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut h = self.0;
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((h ^ (h >> 31)) >> 16) % n.max(1)
    }
    fn chance(&mut self, millionths: i64) -> bool {
        (self.next(1_000_000) as i64) < millionths
    }
    /// `v` times a factor between the two percentages.
    fn about(&mut self, v: i64, from: i64, to: i64) -> i64 {
        v * (from + self.next((to - from + 1) as u64) as i64) / 100
    }
}
impl World {
    fn dice(&self, key: &str) -> Dice {
        let text = format!("{}:{}:shock:{key}", self.seed, self.day.units());
        Dice(crate::stable_hash(text.as_bytes()))
    }
    /// Month of the calendar, 1 to 12.
    fn shock_month(&self) -> i32 {
        let iso = date(self.day);
        iso.split('-')
            .nth(1)
            .and_then(|m| m.parse().ok())
            .unwrap_or(1)
    }
    pub(super) fn shocks_daily(&mut self, content: &Content) {
        self.strikes_daily(content);
        self.relief_daily(content);
        if self.day.units() % 7 == 3 {
            self.fevers_weekly(content);
        }
    }
    pub(super) fn shocks_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.climate_monthly();
        self.droughts_monthly(content);
        self.wounds_monthly();
        for id in ids {
            self.protection_monthly(id);
            self.shock_bills(id);
        }
        self.secrets_monthly(content);
        self.fevers_monthly(content);
        self.forget_disasters();
    }
    pub(super) fn shocks_ai(&mut self, content: &Content, id: &CountryId) {
        self.protection_ai(content, id);
        self.carbon_ai(content, id);
        self.curbs_ai(content, id);
    }
    pub(super) fn shocks_validate(&self) -> Result<(), String> {
        let state = self.st();
        let s = &state.shocks;
        let fail = |what: &str| Err(format!("Invalid shocks: {what}"));
        let share = |v: i32| (0..=1000).contains(&v);
        // A save from before provinces existed has them drawn on the next day.
        let map = &state.provinces.provinces;
        let place = |id: &String| map.is_empty() || map.contains_key(id);
        for (id, p) in &s.nations {
            if !state.nations.contains_key(id) || !p.sound() {
                return fail(&format!("protection of {}", id.0));
            }
        }
        for (id, w) in &s.wounds {
            if !place(id)
                || w.homeless < 0
                || !(0..=MOST_WRECK).contains(&w.wreck)
                || !(0..=100).contains(&w.roads)
                || !share(w.dry)
            {
                return fail(&format!("damage in {id}"));
            }
        }
        if s.disasters.iter().any(|d| {
            d.id >= state.next_id
                || d.day > self.day
                || d.dead < 0
                || d.homeless < 0
                || d.loss < 0
                || !(1..=5).contains(&d.size)
                || !place(&d.province)
        }) {
            return fail("disasters");
        }
        if s.outbreaks.iter().any(|o| {
            o.id >= state.next_id
                || o.sick
                    .values()
                    .any(|x| x.now < 0 || x.had < 0 || x.had > EVERYBODY)
                || o.lands.values().any(|l| l.dead < 0 || !share(l.jabs))
                || !share(o.vaccine)
        }) {
            return fail("outbreaks");
        }
        if s.warming < 0 || s.toll.values().flatten().any(|v| *v < 0) {
            return fail("totals");
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests;
