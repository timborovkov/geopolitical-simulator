//! The power supply at home: what makes the electricity, whether there is enough of
//! it, and who sits in the dark when there is not.
//!
//! The mixes of 2000 are World Bank figures (docs/energy-and-routes.md). Spare
//! capacity, costs and every effect are AUTHORED GAME VALUES.
use super::*;

simple_enum!(PowerSource {
    Coal => "Coal",
    Oil => "Oil",
    Gas => "Gas",
    Nuclear => "Nuclear",
    Hydro => "Hydro",
    Renewable => "Renewables",
});
pub const POWER_SOURCES: usize = 6;
/// Electricity a country used at the start of the campaign, in units of its own.
pub const POWER_UNITS: i32 = 100_000;
impl PowerSource {
    pub fn index(self) -> usize {
        self as usize
    }
    /// The fuel it burns, bought on the market.
    pub fn fuel(self) -> Option<Good> {
        match self {
            Self::Coal => Some(Good::Coal),
            Self::Oil => Some(Good::Oil),
            Self::Gas => Some(Good::Gas),
            _ => None,
        }
    }
}
simple_enum!(
    /// Who keeps the light when there is too little of it.
    PowerPriority {
        Share => "Share the cuts",
        Homes => "Homes first",
        Industry => "Industry first",
    }
);
impl PowerPriority {
    /// Percent of a shortage that falls on factories and on homes.
    fn falls(self) -> (i32, i32) {
        match self {
            Self::Share => (90, 100),
            Self::Homes => (140, 35),
            Self::Industry => (40, 170),
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Share => "Rolling cuts for industry and households alike",
            Self::Homes => "Cuts fall on industry before households",
            Self::Industry => "Cuts fall on households before industry",
        }
    }
}

/// Thousandths of the electricity made from each source in 2000, in the order of
/// [`PowerSource`]. World Bank, rounded so that every row sums to a thousand.
#[rustfmt::skip]
static MIXES: &[(&str, [i32; POWER_SOURCES])] = &[
    ("AUS", [829, 8, 77, 0, 80, 6]), ("BRA", [32, 43, 12, 17, 873, 23]),
    ("CAN", [194, 24, 55, 120, 592, 15]), ("CHN", [783, 35, 4, 12, 164, 2]),
    ("CUB", [0, 844, 87, 0, 6, 63]), ("DEU", [533, 8, 92, 297, 45, 25]),
    ("EGY", [0, 97, 723, 0, 175, 5]), ("ESP", [361, 101, 90, 278, 142, 28]),
    ("FIN", [188, 8, 145, 322, 211, 126]), ("FRA", [57, 13, 21, 771, 132, 6]),
    ("GBR", [324, 22, 394, 226, 21, 13]), ("IDN", [346, 187, 266, 0, 102, 99]),
    ("IND", [686, 45, 99, 30, 132, 8]), ("IRN", [4, 209, 757, 0, 30, 0]),
    ("ISR", [688, 311, 0, 0, 1, 0]), ("ITA", [111, 312, 368, 0, 185, 24]),
    ("JPN", [218, 127, 243, 307, 93, 12]), ("KOR", [382, 120, 102, 377, 19, 0]),
    ("MEX", [92, 455, 215, 40, 161, 37]), ("MMR", [0, 132, 484, 0, 361, 23]),
    ("NGA", [0, 0, 590, 0, 351, 59]), ("PAK", [4, 380, 310, 28, 247, 31]),
    ("POL", [951, 13, 6, 0, 28, 2]), ("PRK", [433, 41, 0, 0, 526, 0]),
    ("RUS", [201, 38, 423, 149, 188, 1]), ("SAU", [0, 540, 460, 0, 0, 0]),
    ("TUR", [306, 75, 370, 0, 247, 2]), ("UKR", [300, 7, 175, 451, 67, 0]),
    ("USA", [527, 29, 158, 198, 69, 19]), ("ZAF", [918, 0, 0, 62, 19, 1]),
];
/// The world average, for a country without its own row.
const WORLD_MIX: [i32; POWER_SOURCES] = [388, 76, 179, 168, 174, 15];
pub fn power_mix(code: &str) -> [i32; POWER_SOURCES] {
    MIXES
        .iter()
        .find(|(c, _)| *c == code)
        .map_or(WORLD_MIX, |(_, m)| *m)
}
/// What the stations could make at the start, in thousandths of what people wanted.
fn opening_strength(code: &str) -> i32 {
    match code {
        "PRK" => 680,
        "MMR" => 840,
        "CUB" => 880,
        "IND" => 910,
        "PAK" => 920,
        "NGA" => 700,
        "CHN" | "UKR" | "IDN" => 1030,
        _ => 1070,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnergyGrid {
    /// What the stations of each source can make, in units of [`POWER_UNITS`].
    pub built: [i32; POWER_SOURCES],
    pub opening: [i32; POWER_SOURCES],
    /// What people and factories want today.
    pub demand: i32,
    /// Thousandths of the demand that go unmet. It follows the true gap slowly.
    pub shortage: i32,
    /// The shortage people were used to when the campaign began.
    pub usual: i32,
    /// Water behind the dams, in thousandths of an ordinary year.
    pub rain: i32,
    /// Industrial levels at the start.
    pub factories: i32,
    pub priority: PowerPriority,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plants: Vec<EnergyPlant>,
    /// Thousandths of demand by which outages were last reported to the player.
    #[serde(default)]
    pub told: i32,
}
impl EnergyGrid {
    /// Shortage beyond what the country knew at the start; below zero it is better off.
    pub fn excess(&self) -> i32 {
        self.shortage - self.usual
    }
    /// Thousandths of normal industrial output the supply allows.
    pub fn industry_power(&self) -> i64 {
        let excess = self.excess();
        if excess <= 0 {
            return i64::from(1000 - (excess * 3 / 10).max(-60));
        }
        i64::from((1000 - excess * self.priority.falls().0 / 100).max(400))
    }
    /// Points of public mood lost to power cuts. A steady supply is taken for granted.
    pub fn mood(&self) -> i32 {
        let felt = self.excess() * self.priority.falls().1 / 100;
        (-felt / 22).clamp(-12, 0)
    }
    pub fn total(&self) -> i32 {
        self.built.iter().sum()
    }
}
/// One reason the supply is above or below what the stations could make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerReport {
    /// Units each source can deliver today, after fuel and rain.
    pub ready: [i32; POWER_SOURCES],
    pub demand: i32,
    /// Units lost by source and reason.
    pub losses: Vec<(String, i32)>,
}
impl PowerReport {
    pub fn supply(&self) -> i32 {
        self.ready.iter().sum()
    }
    /// Thousandths of demand that cannot be met.
    pub fn gap(&self) -> i32 {
        ((self.demand - self.supply()).max(0) as i64 * 1000 / i64::from(self.demand.max(1))) as i32
    }
}
impl World {
    /// Units the country will want this many days from now.
    pub fn power_demand(&self, id: &CountryId, ahead: u32) -> i32 {
        let state = self.st();
        let Some(n) = state.industry.nations.get(id) else {
            return POWER_UNITS;
        };
        let days = i64::from(self.day.units() + ahead);
        let growth = industry_profile(id).growth * 85 / 100 * days / 365;
        let before = state.routes.grids.get(id).map_or(0, |g| g.factories);
        let factories = n.levels.iter().sum::<i32>() - before;
        let saves = if n.research.known.contains("smart_grids") {
            40
        } else {
            0
        };
        let share = 1000 + growth + i64::from(factories) * 3 - saves;
        (i64::from(POWER_UNITS) * share.max(500) / 1000) as i32
    }
    pub fn power_report(&self, id: &CountryId) -> Option<PowerReport> {
        let state = self.st();
        let grid = state.routes.grids.get(id)?;
        let n = state.industry.nations.get(id)?;
        let mut out = PowerReport {
            ready: grid.built,
            demand: grid.demand,
            losses: vec![],
        };
        for s in PowerSource::ALL {
            let i = s.index();
            let share = match s.fuel() {
                // Power stations are served first; below nine tenths they feel it.
                Some(g) => (n.supply[g.index()] * 10 / 9).min(1000),
                None if *s == PowerSource::Hydro => grid.rain,
                None => 1000,
            };
            let kept = (i64::from(grid.built[i]) * i64::from(share) / 1000) as i32;
            if kept < grid.built[i] {
                let why = s.fuel().map_or_else(
                    || "Low river levels".to_string(),
                    |g| format!("Too little {}", g.lower()),
                );
                out.losses.push((why, grid.built[i] - kept));
            }
            out.ready[i] = kept;
        }
        // Stations behind enemy lines light somebody else's streets.
        let gone: i32 = self
            .occupied_provinces()
            .keys()
            .chain(self.rebel_provinces().keys())
            .filter_map(|p| province_profile(p))
            .filter(|p| &p.country == id)
            .map(|p| p.economy)
            .sum::<i32>()
            .min(900);
        if gone > 0 {
            let before = out.supply();
            for v in &mut out.ready {
                *v = (i64::from(*v) * i64::from(1000 - gone) / 1000) as i32;
            }
            out.losses.push((
                "Stations in provinces you do not control".into(),
                before - out.supply(),
            ));
        }
        Some(out)
    }
    /// Yearly fuel bought for power above or below the ordinary, in millions.
    pub(super) fn grid_fuel(&self, content: &Content, id: &CountryId) -> [i64; GOODS] {
        let mut out = [0; GOODS];
        let Some(grid) = self.st().routes.grids.get(id) else {
            return out;
        };
        let needs = &industry_profile(id).needs;
        let k = |g: Good| i64::from(needs[g.index()]);
        let bill = crate::strategy::views::gdp(content, id)
            * (k(Good::Oil) + k(Good::Gas) + k(Good::Coal))
            / 10_000;
        let run = |built: &[i32; POWER_SOURCES], demand: i32, i: usize| {
            let total = i64::from(built.iter().sum::<i32>().max(1));
            // Stations run only as much as they are needed.
            i64::from(built[i]) * i64::from(POWER_UNITS) / total.max(i64::from(demand))
        };
        for (s, share) in [
            (PowerSource::Coal, 170),
            (PowerSource::Oil, 550),
            (PowerSource::Gas, 400),
        ] {
            let i = s.index();
            let more = run(&grid.built, grid.demand, i) - run(&grid.opening, POWER_UNITS, i);
            let g = s.fuel().expect("fuel").index();
            let ordinary = crate::strategy::views::gdp(content, id) * i64::from(needs[g]) / 10_000;
            out[g] = (bill * share / 1000 * more / i64::from(POWER_UNITS)).max(-ordinary * 6 / 10);
        }
        out
    }
    pub(super) fn open_grids(&mut self, ids: &[CountryId]) {
        // A later start has the same mix and more of it.
        for id in ids {
            let mix = power_mix(&id.0);
            let strength = opening_strength(&id.0);
            let factories = self.st().industry.nations[id].levels.iter().sum();
            let demand = i64::from(self.power_demand(id, 0)) - i64::from(factories) * 300;
            let built = mix.map(|v| (i64::from(v * strength / 10) * demand / 100_000) as i32);
            let grid = EnergyGrid {
                built,
                opening: mix.map(|v| v * strength / 10),
                demand: demand as i32,
                shortage: 0,
                usual: 0,
                rain: 1000,
                factories,
                priority: PowerPriority::Share,
                plants: vec![],
                told: 0,
            };
            self.st_mut().routes.grids.insert(id.clone(), grid);
            let gap = self.power_report(id).map_or(0, |r| r.gap());
            let g = self.st_mut().routes.grids.get_mut(id).expect("grid");
            g.shortage = gap;
            g.usual = gap;
        }
    }
    pub(super) fn grids_daily(&mut self, content: &Content) {
        self.step_plants(content);
        if !self.day.units().is_multiple_of(5) {
            return;
        }
        let ids: Vec<CountryId> = self.st().routes.grids.keys().cloned().collect();
        for id in ids {
            let demand = self.power_demand(&id, 0);
            self.st_mut()
                .routes
                .grids
                .get_mut(&id)
                .expect("grid")
                .demand = demand;
            let gap = self.power_report(&id).map_or(0, |r| r.gap());
            let g = self.st_mut().routes.grids.get_mut(&id).expect("grid");
            // Cuts spread over a season and end a little sooner.
            let step = gap - g.shortage;
            g.shortage += if step > 0 {
                step / 14 + 1
            } else {
                (step / 10 - 1).max(step)
            };
            let excess = g.excess();
            let news = if excess >= 40 && g.told == 0 {
                g.told = 1;
                Some("Power cuts begin. Demand has outgrown what the stations can deliver.")
            } else if excess < 15 && g.told == 1 {
                g.told = 0;
                Some("The power cuts are over.")
            } else {
                None
            };
            if let Some(text) = news {
                let urgent = id == self.player && excess >= 40;
                self.event(&id, urgent, text);
            }
        }
    }
    pub(super) fn grids_monthly(&mut self) {
        let ids: Vec<CountryId> = self.st().routes.grids.keys().cloned().collect();
        for id in ids {
            let gust = self.roll(&format!("rain:{}", id.0), 61) - 30;
            let known = &self.st().industry.nations[&id].research.known;
            let wind = i64::from(known.contains("wind_farms")) * 60
                + i64::from(known.contains("cheap_solar")) * 160;
            let growth = industry_profile(&id).growth * 85 / 100;
            let usual = 1000 - self.reservoir_loss(&id);
            let g = self.st_mut().routes.grids.get_mut(&id).expect("grid");
            g.rain = (g.rain + (usual - g.rain) / 8 + gust).clamp(650, 1150);
            // Private utilities follow demand, but never quite keep up with it. Power cuts
            // draw them in.
            let pace = 68 + i64::from(g.excess() / 4).clamp(0, 30);
            let new = i64::from(POWER_UNITS) * growth * pace / 100 / 12;
            let weight: [i64; POWER_SOURCES] = std::array::from_fn(|i| {
                let mix = i64::from(g.opening[i]) * 1000 / i64::from(POWER_UNITS);
                match PowerSource::ALL[i] {
                    PowerSource::Nuclear => mix / 5,
                    PowerSource::Hydro => mix / 3,
                    PowerSource::Oil => mix / 2,
                    PowerSource::Gas => mix + if mix > 0 { 250 } else { 0 },
                    PowerSource::Renewable => mix + wind,
                    PowerSource::Coal => mix,
                }
            });
            let whole = weight.iter().sum::<i64>().max(1);
            for (v, w) in g.built.iter_mut().zip(weight) {
                *v = (i64::from(*v) + new * w / whole / 1000).min(3_000_000) as i32;
            }
            let mood = g.mood();
            self.nation_mut(&id)
                .set_modifier("Power cuts", EffectKind::PublicMood, mood);
        }
    }
    pub(super) fn grids_validate(&self) -> Result<(), String> {
        let state = self.st();
        for (id, g) in &state.routes.grids {
            if !state.nations.contains_key(id)
                || g.built
                    .iter()
                    .chain(&g.opening)
                    .any(|v| !(0..=3_000_000).contains(v))
                || !(0..=1000).contains(&g.shortage)
                || !(0..=1000).contains(&g.usual)
                || !(500..=1500).contains(&g.rain)
                || g.demand <= 0
                || g.plants.len() > POWER_PLANTS
                || g.plants.iter().any(|p| {
                    p.id >= state.next_id
                        || p.done >= p.days
                        || p.paid < 0
                        || province_profile(&p.province).is_none()
                })
            {
                return Err(format!("Invalid power supply: {}", id.0));
            }
        }
        Ok(())
    }
}
