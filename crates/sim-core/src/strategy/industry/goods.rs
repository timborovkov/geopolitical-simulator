//! The catalogue of goods, the industries that make them and opening positions.
//!
//! Every figure here is an AUTHORED GAME VALUE for a 1 January 2000 start. Levels,
//! recipes, needs and regional shares are shaped to give each power a recognisable
//! economy; they are not statistics. Quantities are held as millions of dollars a
//! year at a price index of 100, so a quantity times a price is money.
use super::*;

simple_enum!(
    /// One traded good. Each is made by exactly one kind of industry.
    Good {
        Oil => "Oil", Gas => "Gas", Coal => "Coal", Metals => "Metals", Grain => "Grain",
        Chemicals => "Chemicals", Steel => "Steel", Machinery => "Machinery",
        Vehicles => "Vehicles", Electronics => "Electronics", Pharma => "Medicines",
        Consumer => "Consumer goods", Services => "Software", Arms => "Arms",
    }
);
pub const GOODS: usize = 14;

/// What one kind of industry consumes and what it takes to build.
#[derive(Clone, Copy, Debug)]
pub struct GoodInfo {
    pub industry: &'static str,
    /// Output of one level against the standard plant, in percent.
    pub size: i32,
    /// Price points moved per percent of scarcity, in tenths.
    pub swing: i32,
    pub pollution: i32,
    /// Found in the ground: limited by national deposits.
    pub extracted: bool,
}
impl Good {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn info(self) -> &'static GoodInfo {
        &INFO[self.index()]
    }
    /// Lower-case name for the middle of a sentence.
    pub fn lower(self) -> String {
        self.label().to_lowercase()
    }
    /// Goods worth keeping in a national stockpile.
    pub fn storable(self) -> bool {
        matches!(
            self,
            Self::Oil | Self::Gas | Self::Grain | Self::Metals | Self::Arms
        )
    }
}
use Good::*;
const fn info(
    industry: &'static str,
    size: i32,
    swing: i32,
    pollution: i32,
    extracted: bool,
) -> GoodInfo {
    GoodInfo {
        industry,
        size,
        swing,
        pollution,
        extracted,
    }
}
#[rustfmt::skip]
static INFO: [GoodInfo; GOODS] = [
    info("Oil fields", 200, 24, 6, true),
    info("Gas fields", 150, 21, 3, true),
    info("Coal mines", 100, 18, 9, true),
    info("Metal mines", 100, 18, 6, true),
    info("Farmland", 100, 21, 2, false),
    info("Chemical plants", 100, 14, 7, false),
    info("Steelworks", 100, 14, 9, false),
    info("Machine works", 100, 11, 3, false),
    info("Vehicle plants", 100, 11, 3, false),
    info("Electronics plants", 100, 13, 2, false),
    info("Medicine labs", 100, 11, 1, false),
    info("Consumer factories", 100, 10, 3, false),
    info("Software houses", 100, 10, 0, false),
    info("Arms works", 100, 10, 3, false),
];

/// Authored opening position of one power.
#[derive(Clone, Copy, Debug)]
pub struct IndustryProfile {
    pub id: &'static str,
    /// Growth of domestic needs per year, in thousandths of the opening level.
    pub growth: i64,
    pub science: i32,
    pub levels: [i32; GOODS],
    pub techs: &'static [&'static str],
    /// Goods this government likes to build, for its planners.
    pub taste: &'static [Good],
}
macro_rules! foundations {
    ($($more:literal),*) => {
        &[
            "precision_engineering", "microelectronics", "packet_networks", "combined_cycle",
            "modern_pharmacology", "guided_weapons", "trunk_routes", "high_yield_seeds",
            "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks",
            "signals_intelligence" $(, $more)*
        ]
    };
}
#[rustfmt::skip]
pub static PROFILES: [IndustryProfile; 15] = [
    // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
    IndustryProfile { id: "BRA", growth: 25, science: 32,
        levels: [3, 1, 0, 5, 18, 8, 7, 7, 8, 4, 2, 15, 3, 1],
        techs: &["precision_engineering", "microelectronics", "packet_networks", "modern_pharmacology", "trunk_routes", "high_yield_seeds", "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks"],
        taste: &[Grain, Vehicles, Metals, Oil] },
    IndustryProfile { id: "CHN", growth: 70, science: 45,
        levels: [3, 1, 9, 5, 20, 11, 15, 13, 5, 13, 2, 28, 3, 3],
        techs: &["precision_engineering", "microelectronics", "packet_networks", "guided_weapons", "modern_pharmacology", "trunk_routes", "high_yield_seeds", "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Electronics, Steel, Consumer, Machinery] },
    IndustryProfile { id: "CUB", growth: 15, science: 26,
        levels: [2, 1, 0, 9, 14, 3, 1, 1, 0, 0, 8, 12, 3, 2],
        techs: &["modern_pharmacology", "packet_networks", "trunk_routes", "mass_schooling", "combined_arms", "signals_intelligence", "universal_vaccination"],
        taste: &[Pharma, Metals, Grain, Services] },
    IndustryProfile { id: "DEU", growth: 12, science: 75,
        levels: [0, 0, 1, 1, 3, 13, 7, 16, 16, 8, 4, 11, 7, 2],
        techs: foundations!("wind_farms", "high_speed_rail"),
        taste: &[Machinery, Vehicles, Chemicals, Electronics] },
    IndustryProfile { id: "FRA", growth: 14, science: 68,
        levels: [0, 0, 0, 1, 6, 11, 5, 9, 11, 7, 5, 12, 9, 3],
        techs: foundations!("high_speed_rail"),
        taste: &[Vehicles, Pharma, Arms, Services] },
    IndustryProfile { id: "GBR", growth: 16, science: 70,
        levels: [2, 2, 1, 1, 3, 9, 3, 7, 6, 7, 6, 10, 14, 3],
        techs: foundations!("open_universities"),
        taste: &[Services, Pharma, Electronics, Arms] },
    IndustryProfile { id: "IND", growth: 55, science: 38,
        levels: [2, 1, 6, 4, 31, 9, 8, 7, 5, 2, 5, 20, 8, 3],
        techs: &["precision_engineering", "packet_networks", "modern_pharmacology", "guided_weapons", "trunk_routes", "high_yield_seeds", "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Services, Pharma, Steel, Consumer] },
    IndustryProfile { id: "IRN", growth: 35, science: 26,
        levels: [24, 8, 1, 5, 15, 7, 6, 5, 6, 1, 2, 15, 1, 4],
        techs: &["precision_engineering", "combined_cycle", "guided_weapons", "modern_pharmacology", "trunk_routes", "high_yield_seeds", "mass_schooling", "combined_arms", "signals_intelligence"],
        taste: &[Gas, Chemicals, Arms, Vehicles] },
    IndustryProfile { id: "JPN", growth: 8, science: 85,
        levels: [0, 0, 0, 1, 2, 10, 8, 12, 16, 16, 3, 11, 7, 1],
        techs: foundations!("lean_production", "high_speed_rail"),
        taste: &[Electronics, Vehicles, Machinery, Pharma] },
    IndustryProfile { id: "MMR", growth: 45, science: 9,
        levels: [2, 6, 0, 6, 44, 2, 1, 2, 0, 0, 1, 13, 0, 2],
        techs: &["high_yield_seeds", "combined_arms"],
        taste: &[Gas, Grain, Metals, Consumer] },
    IndustryProfile { id: "PRK", growth: 5, science: 17,
        levels: [0, 0, 11, 9, 28, 5, 9, 7, 2, 1, 1, 12, 0, 12],
        techs: &["precision_engineering", "guided_weapons", "trunk_routes", "mass_schooling", "sounding_rockets", "combined_arms", "signals_intelligence"],
        taste: &[Arms, Coal, Metals, Steel] },
    IndustryProfile { id: "RUS", growth: 35, science: 55,
        levels: [26, 27, 7, 14, 13, 9, 13, 9, 7, 3, 1, 12, 4, 9],
        techs: foundations!("satellite_imaging", "composite_armour"),
        taste: &[Gas, Oil, Arms, Metals] },
    IndustryProfile { id: "SAU", growth: 35, science: 24,
        levels: [44, 6, 0, 2, 3, 12, 3, 2, 0, 0, 1, 7, 2, 0],
        techs: &["combined_cycle", "packet_networks", "trunk_routes", "mass_schooling", "combined_arms", "radar_networks"],
        taste: &[Chemicals, Oil, Gas, Services] },
    IndustryProfile { id: "USA", growth: 18, science: 100,
        levels: [1, 1, 1, 1, 4, 10, 3, 8, 8, 9, 4, 11, 14, 4],
        techs: foundations!("satellite_imaging", "communications_satellites", "stealth_aircraft"),
        taste: &[Services, Electronics, Pharma, Arms] },
    IndustryProfile { id: "ZAF", growth: 25, science: 25,
        levels: [0, 0, 9, 19, 11, 8, 8, 5, 7, 2, 1, 13, 4, 2],
        techs: &["precision_engineering", "packet_networks", "modern_pharmacology", "combined_cycle", "trunk_routes", "high_yield_seeds", "mass_schooling", "combined_arms", "radar_networks"],
        taste: &[Metals, Coal, Vehicles, Chemicals] },
];
/// Every opening position, those of later countries last.
pub fn industry_profiles() -> impl Iterator<Item = &'static IndustryProfile> {
    PROFILES
        .iter()
        .chain(power_kits().iter().map(|k| &k.industry))
}
pub fn industry_profile(id: &CountryId) -> &'static IndustryProfile {
    industry_profiles()
        .find(|p| p.id == id.0)
        .unwrap_or(&PROFILES[0])
}

/// Yearly needs of the 159 smaller states together, in billions at base prices.
pub(in crate::strategy) static WORLD_NEEDS: [i64; GOODS] = [
    260, 110, 50, 80, 380, 440, 260, 450, 480, 370, 185, 640, 430, 140,
];
/// Those needs in one world: states that have become powers buy on their own account.
pub(in crate::strategy) fn world_needs(content: &Content) -> [i64; GOODS] {
    let gone: i64 = content
        .strategy
        .iter()
        .flat_map(|r| power_kits().iter().filter(|k| r.is_promoted(k.code)))
        .map(|k| k.former_need)
        .sum();
    // A little demand always remains with states nobody plays.
    WORLD_NEEDS.map(|v| v * (1000 - gone.min(985)) / 1000)
}
/// Leading producers among the smaller states, in thousandths of their joint
/// output. The remainder is spread by size.
#[rustfmt::skip]
static PRODUCERS: [&[(&str, i32)]; GOODS] = [
    &[("MEX", 78), ("NOR", 75), ("VEN", 72), ("CAN", 60), ("IRQ", 55), ("ARE", 55), ("NGA", 48),
      ("KWT", 45), ("LBY", 32), ("DZA", 30), ("IDN", 30), ("OMN", 21), ("QAT", 18), ("ARG", 18),
      ("AGO", 17), ("MYS", 17), ("EGY", 17), ("AUS", 17), ("KAZ", 16), ("COL", 15), ("SYR", 11),
      ("ECU", 9), ("YEM", 9), ("DNK", 8), ("GAB", 7), ("VNM", 7), ("AZE", 6), ("COG", 6),
      ("BRN", 4), ("SDN", 4), ("GNQ", 3), ("TTO", 3)],
    &[("CAN", 180), ("DZA", 90), ("NLD", 75), ("IDN", 75), ("NOR", 60), ("UZB", 60), ("TKM", 50),
      ("MYS", 50), ("ARE", 40), ("MEX", 40), ("ARG", 40), ("AUS", 35), ("QAT", 30), ("VEN", 30),
      ("PAK", 22), ("UKR", 20), ("EGY", 20), ("TTO", 15), ("NGA", 14), ("BRN", 12)],
    &[("AUS", 330), ("POL", 140), ("IDN", 90), ("UKR", 80), ("KAZ", 80), ("CAN", 60), ("COL", 45),
      ("CZE", 40), ("VNM", 15)],
    &[("AUS", 190), ("CHL", 160), ("CAN", 110), ("PER", 50), ("IDN", 45), ("KAZ", 40), ("UKR", 35),
      ("MEX", 30), ("SWE", 20), ("ZMB", 20), ("COD", 15), ("GIN", 15), ("JAM", 12), ("PNG", 12),
      ("BOL", 10), ("MNG", 6), ("BWA", 6), ("NAM", 6)],
    &[("CAN", 80), ("ARG", 70), ("IDN", 70), ("AUS", 60), ("TUR", 50), ("PAK", 50), ("UKR", 50),
      ("MEX", 50), ("THA", 45), ("POL", 40), ("BGD", 40), ("VNM", 40), ("ESP", 40), ("ITA", 40),
      ("EGY", 25), ("KAZ", 20)],
    &[("KOR", 110), ("NLD", 90), ("ITA", 90), ("BEL", 80), ("TWN", 80), ("ESP", 60), ("CAN", 50),
      ("CHE", 40), ("SGP", 40)],
    &[("KOR", 170), ("UKR", 110), ("ITA", 100), ("TWN", 70), ("TUR", 60), ("ESP", 60), ("BEL", 50),
      ("CAN", 50), ("MEX", 50), ("POL", 45), ("AUT", 20), ("SWE", 20), ("LUX", 8)],
    &[("ITA", 180), ("KOR", 100), ("CHE", 90), ("SWE", 70), ("TWN", 70), ("NLD", 60), ("AUT", 50),
      ("ESP", 50), ("FIN", 45), ("CZE", 30)],
    &[("KOR", 190), ("CAN", 160), ("ESP", 150), ("MEX", 110), ("ITA", 100), ("BEL", 60), ("SWE", 40),
      ("POL", 30), ("CZE", 25), ("TUR", 25), ("THA", 20)],
    &[("TWN", 230), ("KOR", 220), ("SGP", 110), ("MYS", 90), ("MEX", 50), ("PHL", 40), ("THA", 40),
      ("FIN", 40), ("IRL", 40), ("NLD", 40), ("HUN", 15), ("ISR", 15)],
    &[("CHE", 220), ("ITA", 120), ("IRL", 90), ("BEL", 80), ("SWE", 60), ("ESP", 60), ("DNK", 50),
      ("NLD", 50), ("CAN", 40), ("ISR", 25)],
    &[("ITA", 130), ("KOR", 70), ("TUR", 60), ("IDN", 60), ("MEX", 60), ("THA", 50), ("TWN", 50),
      ("PAK", 40), ("BGD", 35), ("VNM", 30), ("MYS", 30), ("PRT", 25)],
    &[("IRL", 100), ("CAN", 100), ("NLD", 90), ("ISR", 80), ("ITA", 70), ("SGP", 60), ("SWE", 60),
      ("CHE", 60), ("KOR", 60), ("ESP", 60), ("FIN", 40)],
    &[("ISR", 180), ("UKR", 140), ("ITA", 110), ("KOR", 90), ("SWE", 80), ("ESP", 50), ("BLR", 50),
      ("TUR", 50), ("POL", 40), ("CZE", 30)],
];
/// Thousandths of the smaller states' joint output a leading producer opens with.
pub(in crate::strategy) fn leading_share(code: &str, good: Good) -> i64 {
    let list = PRODUCERS[good.index()].iter();
    list.clone()
        .find(|(c, _)| *c == code)
        .map_or(0, |(_, v)| i64::from(*v))
}
/// Share of all smaller states' output made in one of them, in millionths.
pub fn minor_supply_share(content: &Content, code: &str, good: Good) -> i64 {
    let Some(rules) = &content.strategy else {
        return 0;
    };
    let square = |m: &MinorProfile| i64::from(m.weight) * i64::from(m.weight);
    // Those built from the tables stay on the list, but sell for themselves.
    let small = |m: &&MinorProfile| !rules.is_promoted(&m.code);
    let total: i64 = rules.minors.iter().filter(small).map(square).sum();
    // A state that has become a power sells for itself: its row leaves the list.
    let list = || {
        PRODUCERS[good.index()]
            .iter()
            .filter(|(c, _)| !rules.is_promoted(c))
    };
    let left = 1000
        - PRODUCERS[good.index()]
            .iter()
            .filter(|(c, _)| rules.is_promoted(c))
            .map(|(_, v)| i64::from(*v))
            .sum::<i64>();
    let rest = 1000
        - PRODUCERS[good.index()]
            .iter()
            .map(|(_, v)| i64::from(*v))
            .sum::<i64>();
    let named = list()
        .find(|(c, _)| *c == code)
        .map_or(0, |(_, v)| i64::from(*v) * 1000);
    let all = named
        + rules
            .minor(code)
            .filter(small)
            .map_or(0, |m| rest * 1000 * square(m) / total.max(1));
    all * 1000 / left.max(1)
}
/// [`minor_supply_share`] of every smaller state at once, in one pass.
pub(in crate::strategy) fn minor_supply_row(content: &Content, good: Good) -> BTreeMap<&str, i64> {
    let Some(rules) = &content.strategy else {
        return BTreeMap::new();
    };
    let square = |m: &MinorProfile| i64::from(m.weight) * i64::from(m.weight);
    let small = |m: &&MinorProfile| !rules.is_promoted(&m.code);
    let total: i64 = rules.minors.iter().filter(small).map(square).sum();
    let list = PRODUCERS[good.index()];
    let sum = |gone: bool| -> i64 {
        list.iter()
            .filter(|(c, _)| !gone || rules.is_promoted(c))
            .map(|(_, v)| i64::from(*v))
            .sum()
    };
    let (rest, left) = (1000 - sum(false), 1000 - sum(true));
    rules
        .minors
        .iter()
        .filter(small)
        .map(|m| {
            let named = list
                .iter()
                .find(|(c, _)| *c == m.code)
                .map_or(0, |(_, v)| i64::from(*v) * 1000);
            let all = named + rest * 1000 * square(m) / total.max(1);
            (m.code.as_str(), all * 1000 / left.max(1))
        })
        .collect()
}
/// Share of all smaller states' needs that arises in one of them, in millionths.
pub fn minor_need_share(content: &Content, code: &str) -> i64 {
    let Some(rules) = &content.strategy else {
        return 0;
    };
    let square = |m: &MinorProfile| i64::from(m.weight) * i64::from(m.weight);
    let small = |m: &&MinorProfile| !rules.is_promoted(&m.code);
    let total: i64 = rules.minors.iter().filter(small).map(square).sum();
    rules
        .minor(code)
        .filter(small)
        .map_or(0, |m| 1_000_000 * square(m) / total.max(1))
}
