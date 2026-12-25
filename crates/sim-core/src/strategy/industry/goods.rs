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
    /// Inputs in thousandths of the value of output at base prices.
    pub inputs: &'static [(Good, i32)],
    /// Wages and upkeep in thousandths of the value of output at base prices.
    pub running: i32,
    /// Output of one level against the standard plant, in percent.
    pub size: i32,
    /// Construction time before national modifiers.
    pub days: u32,
    /// Price points moved per percent of scarcity, in tenths.
    pub swing: i32,
    pub jobs: i32,
    pub pollution: i32,
    /// Found in the ground: limited by national deposits.
    pub extracted: bool,
    /// Technology a country without the industry needs before founding it.
    pub needs: Option<&'static str>,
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
    /// Profit in thousandths of output when every price stands at 100.
    pub fn base_margin(self) -> i32 {
        let info = self.info();
        1000 - info.running - info.inputs.iter().map(|(_, v)| v).sum::<i32>()
    }
}
use Good::*;
#[allow(clippy::too_many_arguments)]
const fn info(
    industry: &'static str,
    inputs: &'static [(Good, i32)],
    running: i32,
    size: i32,
    days: u32,
    swing: i32,
    jobs: i32,
    pollution: i32,
    extracted: bool,
    needs: Option<&'static str>,
) -> GoodInfo {
    GoodInfo {
        industry,
        inputs,
        running,
        size,
        days,
        swing,
        jobs,
        pollution,
        extracted,
        needs,
    }
}
#[rustfmt::skip]
static INFO: [GoodInfo; GOODS] = [
    info("Oil fields", &[(Machinery, 60)], 640, 200, 240, 24, 1, 6, true, None),
    info("Gas fields", &[(Machinery, 50)], 670, 150, 220, 21, 1, 3, true, None),
    info("Coal mines", &[(Machinery, 60)], 750, 100, 130, 18, 3, 9, true, None),
    info("Metal mines", &[(Machinery, 60), (Oil, 60)], 670, 100, 150, 18, 2, 6, true, None),
    info("Farmland", &[(Chemicals, 100), (Oil, 50), (Machinery, 40)], 645, 100, 100, 21, 3, 2, false, None),
    info("Chemical plants", &[(Oil, 190), (Gas, 100)], 515, 100, 150, 14, 1, 7, false, None),
    info("Steelworks", &[(Coal, 130), (Metals, 230)], 465, 100, 160, 14, 2, 9, false, None),
    info("Machine works", &[(Steel, 150), (Electronics, 80), (Metals, 60)], 510, 100, 140, 11, 2, 3, false, None),
    info("Vehicle plants", &[(Steel, 130), (Electronics, 90), (Machinery, 60), (Chemicals, 70)], 455, 100, 160, 11, 2, 3, false, Some("precision_engineering")),
    info("Electronics plants", &[(Metals, 90), (Chemicals, 110), (Services, 50)], 530, 100, 170, 13, 2, 2, false, Some("microelectronics")),
    info("Medicine labs", &[(Chemicals, 170), (Services, 60)], 520, 100, 180, 11, 1, 1, false, Some("modern_pharmacology")),
    info("Consumer factories", &[(Chemicals, 110), (Grain, 90), (Metals, 30)], 590, 100, 110, 10, 3, 3, false, None),
    info("Software houses", &[(Electronics, 110)], 670, 100, 120, 10, 2, 0, false, Some("packet_networks")),
    info("Arms works", &[(Steel, 110), (Machinery, 100), (Electronics, 120)], 460, 100, 160, 10, 2, 3, false, None),
];

/// How a national industry is run.
#[derive(
    Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "snake_case")]
pub enum PlantMethod {
    #[default]
    Standard,
    Labour,
    Clean,
    Automated,
    Smart,
}
#[derive(Clone, Copy, Debug)]
pub struct MethodInfo {
    pub label: &'static str,
    pub text: &'static str,
    /// Percent of the standard value.
    pub output: i32,
    pub jobs: i32,
    pub pollution: i32,
    /// Added to running costs, in thousandths of output.
    pub running: i32,
    pub electronics: i32,
    /// Conversion cost per level in tenths of a basis point.
    pub cost: i64,
    pub tech: Option<&'static str>,
}
impl PlantMethod {
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Labour,
        Self::Clean,
        Self::Automated,
        Self::Smart,
    ];
    pub fn info(self) -> MethodInfo {
        let m =
            |label, text, output, jobs, pollution, running, electronics, cost, tech| MethodInfo {
                label,
                text,
                output,
                jobs,
                pollution,
                running,
                electronics,
                cost,
                tech,
            };
        match self {
            Self::Standard => m(
                "Standard",
                "Ordinary practice.",
                100,
                100,
                100,
                0,
                0,
                10,
                None,
            ),
            Self::Labour => m(
                "Full employment",
                "Hire widely. More jobs, thinner profits.",
                94,
                140,
                100,
                15,
                0,
                8,
                None,
            ),
            Self::Clean => m(
                "Clean",
                "Filters and scrubbers. Far less smoke, higher running costs.",
                100,
                105,
                35,
                35,
                0,
                18,
                Some("clean_production"),
            ),
            Self::Automated => m(
                "Automated",
                "Robots on the line. More output, fewer jobs, needs electronics.",
                115,
                60,
                100,
                -40,
                25,
                22,
                Some("industrial_robotics"),
            ),
            Self::Smart => m(
                "Self-running",
                "Plants that manage themselves: high output, few jobs, little smoke.",
                126,
                50,
                50,
                -45,
                35,
                34,
                Some("autonomous_factories"),
            ),
        }
    }
}

/// Authored opening position of one power.
#[derive(Clone, Copy, Debug)]
pub struct IndustryProfile {
    pub id: &'static str,
    /// Construction crews at the start.
    pub crews: i32,
    /// How freely the country trades, in percent.
    pub openness: i32,
    /// Growth of domestic needs per year, in thousandths of the opening level.
    pub growth: i64,
    pub science: i32,
    pub levels: [i32; GOODS],
    /// Most levels the known deposits support: oil, gas, coal, metals.
    pub deposits: [i32; 4],
    /// Needs outside industry, in basis points of GDP.
    pub needs: [i32; GOODS],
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
    IndustryProfile { id: "BRA", crews: 2, openness: 95, growth: 25, science: 32,
        levels: [3, 1, 0, 5, 18, 8, 7, 7, 8, 4, 2, 15, 3, 1], deposits: [5, 3, 2, 14],
        needs: [240, 50, 30, 50, 430, 130, 130, 250, 240, 200, 90, 540, 130, 40],
        techs: &["precision_engineering", "microelectronics", "packet_networks", "modern_pharmacology", "trunk_routes", "high_yield_seeds", "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks"],
        taste: &[Grain, Vehicles, Metals, Oil] },
    IndustryProfile { id: "CHN", crews: 4, openness: 92, growth: 70, science: 45,
        levels: [3, 1, 9, 5, 20, 11, 15, 13, 5, 13, 2, 28, 3, 3], deposits: [5, 3, 18, 12],
        needs: [200, 40, 210, 50, 620, 150, 260, 330, 190, 260, 90, 620, 130, 90],
        techs: &["precision_engineering", "microelectronics", "packet_networks", "guided_weapons", "modern_pharmacology", "trunk_routes", "high_yield_seeds", "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Electronics, Steel, Consumer, Machinery] },
    IndustryProfile { id: "CUB", crews: 1, openness: 84, growth: 15, science: 26,
        levels: [2, 1, 0, 9, 14, 3, 1, 1, 0, 0, 8, 12, 3, 2], deposits: [3, 2, 0, 14],
        needs: [320, 50, 0, 30, 560, 90, 60, 130, 80, 80, 140, 520, 80, 90],
        techs: &["modern_pharmacology", "packet_networks", "trunk_routes", "mass_schooling", "combined_arms", "signals_intelligence", "universal_vaccination"],
        taste: &[Pharma, Metals, Grain, Services] },
    IndustryProfile { id: "DEU", crews: 3, openness: 100, growth: 12, science: 75,
        levels: [0, 0, 1, 1, 3, 13, 7, 16, 16, 8, 4, 11, 7, 2], deposits: [0, 1, 3, 2],
        needs: [150, 80, 40, 20, 110, 110, 70, 250, 330, 250, 110, 470, 300, 50],
        techs: foundations!("wind_farms", "high_speed_rail"),
        taste: &[Machinery, Vehicles, Chemicals, Electronics] },
    IndustryProfile { id: "FRA", crews: 3, openness: 100, growth: 14, science: 68,
        levels: [0, 0, 0, 1, 6, 11, 5, 9, 11, 7, 5, 12, 9, 3], deposits: [0, 0, 1, 2],
        needs: [150, 50, 15, 20, 120, 110, 60, 240, 330, 250, 120, 480, 320, 85],
        techs: foundations!("high_speed_rail"),
        taste: &[Vehicles, Pharma, Arms, Services] },
    IndustryProfile { id: "GBR", crews: 3, openness: 100, growth: 16, science: 70,
        levels: [2, 2, 1, 1, 3, 9, 3, 7, 6, 7, 6, 10, 14, 3], deposits: [3, 3, 3, 1],
        needs: [140, 80, 30, 20, 110, 100, 50, 230, 330, 270, 110, 490, 380, 95],
        techs: foundations!("open_universities"),
        taste: &[Services, Pharma, Electronics, Arms] },
    IndustryProfile { id: "IND", crews: 3, openness: 92, growth: 55, science: 38,
        levels: [2, 1, 6, 4, 31, 9, 8, 7, 5, 2, 5, 20, 8, 3], deposits: [3, 3, 14, 9],
        needs: [280, 50, 160, 40, 1010, 160, 160, 230, 170, 130, 90, 620, 110, 110],
        techs: &["precision_engineering", "packet_networks", "modern_pharmacology", "guided_weapons", "trunk_routes", "high_yield_seeds", "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Services, Pharma, Steel, Consumer] },
    IndustryProfile { id: "IRN", crews: 2, openness: 90, growth: 35, science: 26,
        levels: [24, 8, 1, 5, 15, 7, 6, 5, 6, 1, 2, 15, 1, 4], deposits: [34, 26, 3, 9],
        needs: [320, 330, 10, 50, 600, 130, 120, 200, 210, 110, 90, 560, 60, 140],
        techs: &["precision_engineering", "combined_cycle", "guided_weapons", "modern_pharmacology", "trunk_routes", "high_yield_seeds", "mass_schooling", "combined_arms", "signals_intelligence"],
        taste: &[Gas, Chemicals, Arms, Vehicles] },
    IndustryProfile { id: "JPN", crews: 3, openness: 100, growth: 8, science: 85,
        levels: [0, 0, 0, 1, 2, 10, 8, 12, 16, 16, 3, 11, 7, 1], deposits: [0, 0, 1, 1],
        needs: [130, 50, 25, 20, 120, 100, 90, 250, 300, 300, 120, 500, 300, 40],
        techs: foundations!("lean_production", "high_speed_rail"),
        taste: &[Electronics, Vehicles, Machinery, Pharma] },
    IndustryProfile { id: "MMR", crews: 1, openness: 88, growth: 45, science: 9,
        levels: [2, 6, 0, 6, 44, 2, 1, 2, 0, 0, 1, 13, 0, 2], deposits: [4, 12, 1, 12],
        needs: [170, 30, 10, 20, 1500, 50, 50, 100, 70, 50, 60, 500, 20, 100],
        techs: &["high_yield_seeds", "combined_arms"],
        taste: &[Gas, Grain, Metals, Consumer] },
    IndustryProfile { id: "PRK", crews: 2, openness: 72, growth: 5, science: 17,
        levels: [0, 0, 11, 9, 28, 5, 9, 7, 2, 1, 1, 12, 0, 12], deposits: [0, 0, 18, 15],
        needs: [100, 0, 250, 40, 1130, 60, 110, 140, 50, 40, 50, 450, 10, 420],
        techs: &["precision_engineering", "guided_weapons", "trunk_routes", "mass_schooling", "sounding_rockets", "combined_arms", "signals_intelligence"],
        taste: &[Arms, Coal, Metals, Steel] },
    IndustryProfile { id: "RUS", crews: 2, openness: 94, growth: 35, science: 55,
        levels: [26, 27, 7, 14, 13, 9, 13, 9, 7, 3, 1, 12, 4, 9], deposits: [36, 40, 14, 24],
        needs: [280, 750, 120, 60, 430, 140, 150, 280, 270, 220, 100, 570, 150, 190],
        techs: foundations!("satellite_imaging", "composite_armour"),
        taste: &[Gas, Oil, Arms, Metals] },
    IndustryProfile { id: "SAU", crews: 3, openness: 100, growth: 35, science: 24,
        levels: [44, 6, 0, 2, 3, 12, 3, 2, 0, 0, 1, 7, 2, 0], deposits: [58, 16, 0, 5],
        needs: [280, 220, 0, 40, 330, 120, 150, 330, 330, 210, 100, 620, 170, 260],
        techs: &["combined_cycle", "packet_networks", "trunk_routes", "mass_schooling", "combined_arms", "radar_networks"],
        taste: &[Chemicals, Oil, Gas, Services] },
    IndustryProfile { id: "USA", crews: 4, openness: 100, growth: 18, science: 100,
        levels: [1, 1, 1, 1, 4, 10, 3, 8, 8, 9, 4, 11, 14, 4], deposits: [2, 2, 4, 2],
        needs: [170, 70, 30, 20, 100, 110, 60, 250, 350, 270, 125, 500, 370, 110],
        techs: foundations!("satellite_imaging", "communications_satellites", "stealth_aircraft"),
        taste: &[Services, Electronics, Pharma, Arms] },
    IndustryProfile { id: "ZAF", crews: 2, openness: 97, growth: 25, science: 25,
        levels: [0, 0, 9, 19, 11, 8, 8, 5, 7, 2, 1, 13, 4, 2], deposits: [0, 1, 17, 28],
        needs: [210, 20, 110, 60, 380, 120, 110, 240, 230, 190, 100, 540, 150, 60],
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
