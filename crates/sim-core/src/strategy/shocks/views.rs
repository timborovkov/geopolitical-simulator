//! What pages and maps read about shocks.
use super::*;

impl Hazard {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Quake => "warning",
            Self::Wave | Self::Flood => "waves",
            Self::Storm => "wind",
            Self::Drought => "grains",
            Self::Heat => "fire",
            Self::Fire => "tree",
            Self::Volcano => "mountains",
        }
    }
}
/// The two largest risks of a province with their grade, 0 none to 4 very high.
pub fn worst_hazards(province: &str) -> Vec<(Hazard, i32)> {
    let e = exposure_of(province);
    let mut out: Vec<(Hazard, i32)> = (Hazard::ALL.iter())
        .map(|h| (*h, e.grade(*h)))
        .filter(|(_, g)| *g > 0)
        .collect();
    out.sort_by_key(|(h, g)| (-g, *h));
    out.truncate(2);
    out
}
pub const RISK_WORDS: [&str; 5] = ["None", "Low", "Medium", "High", "Very high"];
impl World {
    /// The highest grade of one hazard, or of any, in a country.
    pub fn land_risk(&self, holder: &str, hazard: Hazard) -> i32 {
        (self.st().provinces_of(holder))
            .map(|(id, _)| exposure_of(id).grade(hazard))
            .max()
            .unwrap_or(0)
    }
    /// Outbreaks a government knows about: its own and what others have reported.
    pub fn known_outbreaks(&self, id: &CountryId) -> Vec<&Outbreak> {
        (self.st().shocks.outbreaks.iter())
            .filter(|o| o.told.is_some() || o.lands.get(&id.0).is_some_and(|l| l.known))
            .collect()
    }
    /// Disasters a government can read about: its own, and abroad all that are not hidden.
    pub fn known_disasters(&self, id: &CountryId) -> Vec<&Disaster> {
        (self.st().shocks.disasters.iter().rev())
            .filter(|d| d.holder == id.0 || !d.hidden)
            .collect()
    }
    /// A disease of the last years that crossed many borders, or killed many.
    pub(in crate::strategy) fn fever_scare(&self) -> bool {
        (self.st().shocks.outbreaks.iter()).any(|o| o.known_in() >= 5 || o.dead() >= 5000)
    }
    /// People without a home in the provinces a government holds.
    pub fn homeless_in(&self, id: &CountryId) -> i64 {
        let state = self.st();
        (state.provinces_of(&id.0))
            .map(|(key, _)| state.shocks.wound(key).homeless)
            .sum()
    }
}
