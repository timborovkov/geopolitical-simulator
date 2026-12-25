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

/// Will to act at which a government begins to consider it.
const CARBON_WILL: i32 = 8;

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

    // ---- Why governments act ---------------------------------------------------------

    /// How hard storms, floods, droughts, heat and fires of the last three years hit a
    /// country, 0 to 24.
    pub(in crate::strategy) fn weather_harm(&self, id: &CountryId) -> i32 {
        let today = self.day.units();
        (self.st().shocks.disasters.iter())
            .filter(|d| d.holder == id.0 && d.size >= 3 && today - d.day.units() < 1100)
            .filter(|d| !matches!(d.hazard, Hazard::Quake | Hazard::Wave | Hazard::Volcano))
            .map(|d| (i32::from(d.size) - 2) * 4)
            .sum::<i32>()
            .min(24)
    }
    /// Why a government would limit emissions one step further, or give a step up.
    pub fn carbon_will(&self, id: &CountryId) -> Vec<(&'static str, i32)> {
        let state = self.st();
        let polity = self.polity(id);
        let income = match income_of(&id.0) {
            ..3000 => -14,
            3000..9000 => -4,
            9000..20_000 => 4,
            _ => 10,
        };
        let answers = |s| Cause::Nature.laws().contains(s);
        let marches: i32 = (polity.movements.iter())
            .filter(|m| answers(&m.law))
            .map(|m| m.support / 2)
            .sum();
        let talk: i32 = (polity.society.currents.iter())
            .filter(|c| c.cause == Cause::Nature)
            .map(|c| c.strength(self.day) * 2)
            .sum();
        // Trading partners and members of the same close organisations set an example.
        let mut near = 0;
        let mut act = 0;
        for other in state.nations.keys().filter(|o| *o != id) {
            if state.has_pact(id, other, Pact::Trade)
                || state.statecraft.orgs.close_pair(&id.0, &other.0)
            {
                near += 1;
                act += i32::from(self.carbon_level(other) > 0);
            }
        }
        let fuel: i64 = (state.industry.nations.get(id)).map_or(0, |n| {
            let of = |g: Good| i64::from(n.levels[g.index()]);
            let all: i64 = n.levels.iter().map(|v| i64::from(*v)).sum();
            (of(Good::Coal) + of(Good::Oil) + of(Good::Gas)) * 100 / all.max(1)
        });
        vec![
            ("Harm done by the weather at home", self.weather_harm(id)),
            (
                "A warmer world",
                (self.warming_permille() / 60).min(12) as i32,
            ),
            ("Income", income),
            ("People who march for clean air", (marches + talk).min(20)),
            ("Example of partners", act * 16 / near.max(4)),
            ("Coal, oil and gas at home", -(fuel / 3).min(14) as i32),
            (
                "Already done",
                -14 * i32::from(self.protection(id).carbon.max(self.carbon_floor(id))),
            ),
        ]
    }
    pub(in crate::strategy) fn carbon_score(&self, id: &CountryId) -> i32 {
        self.carbon_will(id).iter().map(|(_, v)| v).sum()
    }
    /// Governments run by the computer follow the will of the day, slowly.
    pub(super) fn carbon_ai(&mut self, content: &Content, id: &CountryId) {
        let luck = self.roll(&format!("carbon:{}", id.0), 1000);
        // Nobody can want it more than this, so most months end here.
        if luck >= 60 {
            return;
        }
        let will = self.carbon_score(id) - CARBON_WILL;
        let now = self.protection(id).carbon;
        // Those who need not win votes hear marches and neighbours less.
        let open = self.polity(id).regime.competitive();
        let level = if will > 0 {
            if now >= 3
                || luck >= if open { will } else { will / 2 }
                || self.cash_reserve(content, id, 150) <= 0
            {
                return;
            }
            now.max(self.carbon_floor(id)) + 1
        } else if now > self.carbon_floor(id) && luck < (-will - 12) / 2 {
            now - 1
        } else {
            return;
        };
        if level <= 3 {
            let order = ShockOrder::Carbon { level };
            self.ai_order(content, id, StrategyAction::Shock(order));
        }
    }
}
