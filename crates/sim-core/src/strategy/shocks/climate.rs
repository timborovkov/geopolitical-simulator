//! The slow part: emissions, warming and carbon policy.
use super::*;

/// Yearly cost of carbon policy in hundredths of a percent of output, by level.
pub const CARBON_COST: [i32; 4] = [0, 4, 12, 26];
/// Emissions avoided in the long run, in thousandths.
pub const CARBON_CUT: [i32; 4] = [0, 120, 280, 480];
pub const CARBON_WORDS: [&str; 4] = [
    "No limits",
    "Standards for new plants and cars",
    "A price on carbon",
    "Strict limits on every sector",
];
/// Warming a month at the emissions of 2000, in millionths of a degree: two tenths of a
/// degree in ten years.
const WARMING_MONTH: i64 = 1667;

impl World {
    /// Warming since the start in thousandths of a degree.
    pub fn warming_permille(&self) -> i64 {
        self.st().shocks.warming / 1000
    }
    /// The least carbon policy that treaties allow.
    pub fn carbon_floor(&self, id: &CountryId) -> u8 {
        u8::from(
            (self.st().statecraft.orgs.of(&id.0))
                .any(|o| o.in_force() && o.binds(&id.0, OrgArticle::ClimateTreaty)),
        )
    }
    pub fn carbon_level(&self, id: &CountryId) -> u8 {
        let own = self.st().shocks.nations.get(id).map_or(0, |p| p.carbon);
        own.max(self.carbon_floor(id))
    }
    /// Emissions of one government on a common scale: size of the economy at the start,
    /// demand for power since then, fuel burnt for it, and carbon policy.
    pub fn emissions(&self, id: &CountryId) -> i64 {
        let state = self.st();
        let size = land_facts(&id.0).map_or(100, |f| f.people / 1000 * f.income / 1_000_000);
        let Some(g) = state.routes.grids.get(id) else {
            return size;
        };
        let of = |s: PowerSource| i64::from(g.built[s.index()]);
        let total = i64::from(g.total().max(1));
        let dirty =
            (of(PowerSource::Coal) * 10 + of(PowerSource::Oil) * 8 + of(PowerSource::Gas) * 5)
                * 100
                / total;
        // Four tenths of emissions come from power stations.
        let mix = 600 + dirty * 4 / 7;
        let avoided = i64::from(state.shocks.nations.get(id).map_or(0, |p| p.abated));
        size * i64::from(g.demand) / 1000 * mix / 1000 * (1000 - avoided) / 1000
    }
    /// Emissions of all governments against the first month, in thousandths.
    pub fn world_smoke(&self) -> i64 {
        let first = self.st().shocks.first_smoke;
        if first == 0 {
            return 1000;
        }
        let now: i64 = self.st().nations.keys().map(|id| self.emissions(id)).sum();
        now * 1000 / first
    }
    pub(super) fn climate_monthly(&mut self) {
        if self.st().shocks.first_smoke == 0 {
            let first = self
                .st()
                .nations
                .keys()
                .map(|id| self.emissions(id))
                .sum::<i64>();
            self.st_mut().shocks.first_smoke = first.max(1);
        }
        let smoke = self.world_smoke();
        self.st_mut().shocks.warming += WARMING_MONTH * smoke / 1000;
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in ids {
            let law = match self.polity(&id).law(LawCategory::Environment) {
                Statute::GreenTransition => 150,
                Statute::CleanAir => 60,
                _ => 0,
            };
            let goal = (CARBON_CUT[usize::from(self.carbon_level(&id))] + law).min(700);
            let now = self.st().shocks.nations.get(&id).map_or(0, |p| p.abated);
            if goal != now {
                // Power stations and cars last long; it takes about fifteen years.
                self.protection_mut(&id).abated += (goal - now).clamp(-2, 3);
            }
        }
    }
}
