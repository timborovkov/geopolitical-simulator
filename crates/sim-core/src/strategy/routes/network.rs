//! Which waters each country trades through, the sea lanes between them, and what a
//! troubled passage does to every cargo that would have used it.
//!
//! Coasts, basins and rough distances follow the map. The shares of trade that use each
//! coast are AUTHORED GAME VALUES in the order of size of published trade patterns.
use super::*;
use std::sync::OnceLock;

simple_enum!(
    /// What the holds are full of.
    RouteCargo { Oil => "Oil", Gas => "Gas", Bulk => "Coal, ore and grain", Goods => "Goods" }
);
pub const CARGOES: usize = 4;
impl RouteCargo {
    pub fn index(self) -> usize {
        self as usize
    }
    /// The cargo a good travels as. Services do not travel by ship.
    pub fn of(good: Good) -> Option<Self> {
        match good {
            Good::Oil => Some(Self::Oil),
            Good::Gas => Some(Self::Gas),
            Good::Coal | Good::Metals | Good::Grain | Good::Steel => Some(Self::Bulk),
            Good::Services => None,
            _ => Some(Self::Goods),
        }
    }
}
simple_enum!(
    /// Waters that meet only in a few places.
    RouteBasin {
        NorthSea => "North Sea and Bay of Biscay",
        Baltic => "Baltic Sea",
        Mediterranean => "Mediterranean",
        BlackSea => "Black Sea",
        RedSea => "Red Sea",
        IndianOcean => "Indian Ocean",
        Gulf => "Persian Gulf",
        SouthAtlantic => "South Atlantic",
        WestAtlantic => "Atlantic coast of the Americas",
        EastPacific => "Pacific coast of the Americas",
        SouthChinaSea => "South China Sea",
        EastAsia => "East China Sea and Sea of Japan",
        Oceania => "South Pacific",
    }
);
pub const BASINS: usize = 13;
use RouteBasin as B;

/// One stretch of open sea between two waters, with the passage it needs.
pub struct RouteLane {
    pub from: RouteBasin,
    pub to: RouteBasin,
    pub days: i32,
    pub strait: Option<Strait>,
    /// Longitude and latitude in tenths of a degree, for the map.
    pub path: &'static [[i32; 2]],
}
#[rustfmt::skip]
pub static ROUTE_LANES: [RouteLane; 24] = [
    lane(B::NorthSea, B::Baltic, 3, Some(Strait::Danish), &[[-60, 480], [20, 520], [60, 565], [100, 578], [110, 558], [130, 547], [180, 560], [200, 590], [250, 598]]),
    lane(B::NorthSea, B::Mediterranean, 6, Some(Strait::Gibraltar), &[[-60, 480], [-100, 430], [-100, 375], [-55, 360], [0, 370], [80, 380], [115, 372], [180, 350]]),
    lane(B::Mediterranean, B::BlackSea, 3, Some(Strait::Turkish), &[[180, 350], [235, 358], [250, 385], [262, 400], [285, 408], [300, 420], [340, 430], [375, 442]]),
    lane(B::Mediterranean, B::RedSea, 2, Some(Strait::Suez), &[[180, 350], [260, 335], [322, 316], [324, 305], [327, 290], [350, 260], [385, 200]]),
    lane(B::RedSea, B::IndianOcean, 4, Some(Strait::BabElMandeb), &[[385, 200], [415, 150], [433, 126], [460, 120], [520, 130], [620, 120]]),
    lane(B::IndianOcean, B::Gulf, 3, Some(Strait::Hormuz), &[[620, 120], [625, 200], [598, 245], [570, 258], [564, 265], [550, 260], [520, 270], [500, 290]]),
    lane(B::NorthSea, B::SouthAtlantic, 14, None, &[[-60, 480], [-120, 430], [-180, 300], [-200, 160], [-150, 50], [-60, -100]]),
    lane(B::NorthSea, B::WestAtlantic, 10, None, &[[-60, 480], [-200, 470], [-400, 430], [-600, 400], [-710, 385]]),
    lane(B::Mediterranean, B::WestAtlantic, 13, Some(Strait::Gibraltar), &[[180, 350], [115, 372], [80, 380], [0, 370], [-55, 360], [-200, 370], [-450, 380], [-710, 385]]),
    lane(B::Mediterranean, B::SouthAtlantic, 12, Some(Strait::Gibraltar), &[[180, 350], [115, 372], [80, 380], [0, 370], [-55, 360], [-120, 330], [-190, 220], [-200, 160], [-150, 50], [-60, -100]]),
    lane(B::WestAtlantic, B::SouthAtlantic, 14, None, &[[-710, 385], [-600, 260], [-450, 100], [-330, -30], [-200, -80], [-60, -100]]),
    lane(B::WestAtlantic, B::EastPacific, 6, Some(Strait::Panama), &[[-710, 385], [-735, 270], [-745, 195], [-780, 130], [-797, 91], [-810, 65], [-900, 95], [-1050, 170], [-1180, 310]]),
    lane(B::SouthAtlantic, B::IndianOcean, 16, Some(Strait::GoodHope), &[[-60, -100], [40, -230], [130, -330], [185, -350], [250, -360], [330, -310], [410, -200], [530, -30], [620, 120]]),
    lane(B::SouthAtlantic, B::EastPacific, 24, None, &[[-60, -100], [-250, -250], [-450, -420], [-640, -550], [-760, -520], [-780, -350], [-760, -160], [-850, 10], [-1000, 140], [-1180, 310]]),
    lane(B::IndianOcean, B::SouthChinaSea, 7, Some(Strait::Malacca), &[[620, 120], [720, 85], [800, 55], [930, 60], [975, 55], [1010, 28], [1038, 12], [1060, 40], [1100, 100]]),
    lane(B::IndianOcean, B::SouthChinaSea, 10, None, &[[620, 120], [780, 20], [950, -70], [1040, -80], [1055, -60], [1070, -30], [1080, 30], [1100, 100]]),
    lane(B::SouthChinaSea, B::EastAsia, 5, Some(Strait::Taiwan), &[[1100, 100], [1140, 180], [1175, 228], [1195, 244], [1215, 268], [1240, 300], [1290, 325]]),
    lane(B::SouthChinaSea, B::EastAsia, 6, None, &[[1100, 100], [1160, 175], [1210, 208], [1235, 235], [1260, 275], [1290, 325]]),
    lane(B::EastAsia, B::EastPacific, 14, None, &[[1290, 325], [1400, 345], [1550, 400], [1750, 440], [1950, 445], [2150, 430], [2300, 380], [2420, 310]]),
    lane(B::Oceania, B::SouthChinaSea, 11, None, &[[1530, -300], [1550, -220], [1460, -110], [1410, -104], [1280, -95], [1200, -80], [1160, -60], [1100, 100]]),
    lane(B::Oceania, B::EastAsia, 12, None, &[[1530, -300], [1560, -200], [1550, -60], [1500, 60], [1430, 200], [1290, 325]]),
    lane(B::Oceania, B::IndianOcean, 14, None, &[[1530, -300], [1500, -390], [1400, -390], [1180, -370], [1080, -280], [900, -100], [620, 120]]),
    lane(B::Oceania, B::EastPacific, 18, None, &[[1530, -300], [1750, -300], [2000, -180], [2250, 50], [2420, 310]]),
    lane(B::SouthAtlantic, B::WestAtlantic, 18, None, &[[-60, -100], [-200, -150], [-370, -250], [-370, -80], [-330, -30], [-450, 100], [-600, 260], [-710, 385]]),
];
const fn lane(
    from: RouteBasin,
    to: RouteBasin,
    days: i32,
    strait: Option<Strait>,
    path: &'static [[i32; 2]],
) -> RouteLane {
    RouteLane {
        from,
        to,
        days,
        strait,
        path,
    }
}
/// The quickest way between two waters.
#[derive(Clone, Copy, Debug, Default)]
pub struct RouteWay {
    pub days: i32,
    /// Bits of [`Strait`] and of [`ROUTE_LANES`] along it.
    pub straits: u16,
    pub lanes: u32,
    /// Extra days without each passage; `i32::MAX` when there is no other way.
    pub detour: [i32; STRAITS],
}
impl RouteWay {
    pub fn uses(&self, s: Strait) -> bool {
        self.straits & (1 << s.index()) != 0
    }
}
fn quickest(from: usize, without: Option<Strait>) -> [Option<(i32, u16, u32)>; BASINS] {
    let mut best: [Option<(i32, u16, u32)>; BASINS] = [None; BASINS];
    best[from] = Some((2, 0, 0));
    for _ in 0..BASINS {
        for (i, l) in ROUTE_LANES.iter().enumerate() {
            if l.strait.is_some() && l.strait == without {
                continue;
            }
            for (a, b) in [
                (l.from as usize, l.to as usize),
                (l.to as usize, l.from as usize),
            ] {
                let Some((days, straits, lanes)) = best[a] else {
                    continue;
                };
                let next = days + l.days;
                if best[b].is_none_or(|(d, ..)| next < d) {
                    let bit = l.strait.map_or(0, |s| 1 << s.index());
                    best[b] = Some((next, straits | bit, lanes | 1 << i));
                }
            }
        }
    }
    best
}
/// All ways between waters. They depend on the map alone.
pub fn route_ways() -> &'static [[RouteWay; BASINS]; BASINS] {
    static WAYS: OnceLock<[[RouteWay; BASINS]; BASINS]> = OnceLock::new();
    WAYS.get_or_init(|| {
        let mut out = [[RouteWay::default(); BASINS]; BASINS];
        for (from, row) in out.iter_mut().enumerate() {
            for (to, best) in quickest(from, None).into_iter().enumerate() {
                let (days, straits, lanes) = best.expect("the seas are one");
                row[to] = RouteWay {
                    days,
                    straits,
                    lanes,
                    detour: [0; STRAITS],
                };
            }
            for s in Strait::ALL {
                let without = quickest(from, Some(*s));
                for (to, way) in row.iter_mut().enumerate() {
                    if way.uses(*s) {
                        way.detour[s.index()] =
                            without[to].map_or(i32::MAX, |(d, ..)| d - way.days);
                    }
                }
            }
        }
        out
    })
}

type Coasts = &'static [(RouteBasin, i64)];
/// Waters a country ships through, in percent. A landlocked country uses its neighbour's.
#[rustfmt::skip]
static COASTS: &[(&str, Coasts)] = &[
    ("USA", &[(B::WestAtlantic, 65), (B::EastPacific, 35)]),
    ("CAN", &[(B::WestAtlantic, 60), (B::EastPacific, 40)]),
    ("MEX", &[(B::WestAtlantic, 70), (B::EastPacific, 30)]),
    ("COL", &[(B::WestAtlantic, 80), (B::EastPacific, 20)]),
    ("CHL", &[(B::EastPacific, 100)]), ("PER", &[(B::EastPacific, 100)]),
    ("ECU", &[(B::EastPacific, 100)]), ("BOL", &[(B::EastPacific, 100)]),
    ("VEN", &[(B::WestAtlantic, 100)]), ("GUY", &[(B::WestAtlantic, 100)]), ("SUR", &[(B::WestAtlantic, 100)]),
    ("RUS", &[(B::BlackSea, 42), (B::Baltic, 34), (B::EastAsia, 14), (B::NorthSea, 10)]),
    ("CHN", &[(B::EastAsia, 70), (B::SouthChinaSea, 30)]),
    ("SAU", &[(B::Gulf, 85), (B::RedSea, 15)]),
    ("IRN", &[(B::Gulf, 95), (B::IndianOcean, 5)]),
    ("ARE", &[(B::Gulf, 92), (B::IndianOcean, 8)]),
    ("OMN", &[(B::IndianOcean, 100)]), ("AFG", &[(B::IndianOcean, 100)]),
    ("YEM", &[(B::IndianOcean, 70), (B::RedSea, 30)]), ("JOR", &[(B::RedSea, 100)]),
    ("ISR", &[(B::Mediterranean, 90), (B::RedSea, 10)]),
    ("LBN", &[(B::Mediterranean, 100)]), ("SYR", &[(B::Mediterranean, 100)]),
    ("TUR", &[(B::Mediterranean, 85), (B::BlackSea, 15)]),
    ("EGY", &[(B::Mediterranean, 70), (B::RedSea, 30)]),
    ("MAR", &[(B::NorthSea, 55), (B::Mediterranean, 45)]), ("SDN", &[(B::RedSea, 100)]),
    ("MRT", &[(B::SouthAtlantic, 100)]), ("ERI", &[(B::RedSea, 100)]),
    ("FRA", &[(B::NorthSea, 55), (B::Mediterranean, 45)]),
    ("DEU", &[(B::NorthSea, 75), (B::Mediterranean, 13), (B::Baltic, 12)]),
    ("ESP", &[(B::Mediterranean, 55), (B::NorthSea, 45)]),
    ("ITA", &[(B::Mediterranean, 100)]), ("GRC", &[(B::Mediterranean, 100)]),
    ("MLT", &[(B::Mediterranean, 100)]), ("CYP", &[(B::Mediterranean, 100)]),
    ("ALB", &[(B::Mediterranean, 100)]), ("HRV", &[(B::Mediterranean, 100)]),
    ("SVN", &[(B::Mediterranean, 100)]), ("BIH", &[(B::Mediterranean, 100)]),
    ("SRB", &[(B::Mediterranean, 100)]), ("MKD", &[(B::Mediterranean, 100)]),
    ("AUT", &[(B::Mediterranean, 60), (B::NorthSea, 40)]), ("HUN", &[(B::Mediterranean, 100)]),
    ("CHE", &[(B::NorthSea, 60), (B::Mediterranean, 40)]),
    ("BGR", &[(B::BlackSea, 100)]), ("ROU", &[(B::BlackSea, 100)]),
    ("DNK", &[(B::NorthSea, 55), (B::Baltic, 45)]), ("SWE", &[(B::Baltic, 55), (B::NorthSea, 45)]),
    ("FIN", &[(B::Baltic, 100)]), ("EST", &[(B::Baltic, 100)]), ("LVA", &[(B::Baltic, 100)]),
    ("LTU", &[(B::Baltic, 100)]), ("POL", &[(B::Baltic, 100)]), ("BLR", &[(B::Baltic, 100)]),
    ("MNG", &[(B::EastAsia, 100)]), ("KOR", &[(B::EastAsia, 100)]), ("PRK", &[(B::EastAsia, 100)]),
    ("JPN", &[(B::EastAsia, 100)]), ("TWN", &[(B::EastAsia, 50), (B::SouthChinaSea, 50)]),
    ("IDN", &[(B::SouthChinaSea, 80), (B::IndianOcean, 20)]),
    ("MYS", &[(B::SouthChinaSea, 70), (B::IndianOcean, 30)]),
    ("MMR", &[(B::IndianOcean, 100)]), ("IND", &[(B::IndianOcean, 100)]), ("PAK", &[(B::IndianOcean, 100)]),
    ("ZAF", &[(B::SouthAtlantic, 50), (B::IndianOcean, 50)]),
    ("BRA", &[(B::SouthAtlantic, 100)]),
];
/// African states whose trade reaches the Indian Ocean rather than the Atlantic.
#[rustfmt::skip]
const EAST_AFRICA: [&str; 17] = ["BDI", "COM", "DJI", "ETH", "KEN", "MDG", "MOZ", "MUS", "MWI", "RWA", "SOM", "SWZ", "SYC", "TZA", "UGA", "ZMB", "ZWE"];
/// Waters of any country, known or not: by code first, then by the region it lies in.
pub fn route_coasts(content: &Content, code: &str) -> Coasts {
    if let Some((_, row)) = COASTS.iter().find(|(c, _)| *c == code) {
        return row;
    }
    let region = content
        .strategy
        .as_ref()
        .and_then(|s| s.minor(code))
        .map_or_else(|| home_region(code), |m| m.region.as_str());
    match region {
        "middle_east" => &[(B::Gulf, 100)],
        "africa" if EAST_AFRICA.contains(&code) => &[(B::IndianOcean, 100)],
        "africa" | "latin_america" => &[(B::SouthAtlantic, 100)],
        "eurasia" => &[(B::BlackSea, 100)],
        "south_asia" => &[(B::IndianOcean, 100)],
        "oceania" => &[(B::Oceania, 100)],
        "caribbean" => &[(B::WestAtlantic, 100)],
        "north_america" => &[(B::WestAtlantic, 60), (B::EastPacific, 40)],
        "southeast_asia" => &[(B::SouthChinaSea, 100)],
        "north_africa" => &[(B::Mediterranean, 100)],
        "east_asia" => &[(B::EastAsia, 100)],
        _ => &[(B::NorthSea, 100)],
    }
}
/// Percent of trade in coal, ore, grain and goods that crosses a land border.
fn land_trade(content: &Content, code: &str) -> i64 {
    match code {
        "JPN" | "KOR" | "TWN" | "AUS" | "NZL" | "ISR" | "CUB" | "GBR" | "IRL" => 0,
        "CAN" => 72,
        "MEX" => 70,
        "USA" => 30,
        "DEU" => 58,
        "FRA" => 55,
        "ITA" | "ESP" => 50,
        "POL" => 70,
        "FIN" => 25,
        "UKR" => 50,
        "RUS" => 45,
        "TUR" => 22,
        "PRK" => 60,
        "MMR" => 35,
        "BRA" | "ZAF" | "IRN" => 14,
        "CHN" | "SAU" | "EGY" | "PAK" => 7,
        "IND" => 3,
        _ => {
            let region = content.strategy.as_ref().and_then(|s| s.minor(code));
            match region.map_or_else(|| home_region(code), |m| m.region.as_str()) {
                "europe" | "eurasia" => 50,
                _ => 10,
            }
        }
    }
}
/// Countries that ship liquefied gas, with an authored weight in the order of their
/// sales around 2000. Everyone else sells through pipelines.
#[rustfmt::skip]
const LNG: [(&str, i64); 11] = [("IDN", 26), ("DZA", 20), ("MYS", 15), ("QAT", 10), ("AUS", 8),
    ("BRN", 7), ("ARE", 5), ("NGA", 4), ("OMN", 3), ("TTO", 3), ("USA", 1)];

/// What one country can bring in and send out, passage by passage.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteLedger {
    /// Thousandths of imports that pass each strait, by cargo.
    pub imports: [[i32; STRAITS]; CARGOES],
    pub exports: [[i32; STRAITS]; CARGOES],
    /// Thousandths of ordinary deliveries that arrive, and of ordinary sales that leave.
    pub arrives: [i32; CARGOES],
    pub leaves: [i32; CARGOES],
    /// Of what is missing, the part that closed pipelines explain.
    pub piped: [i32; CARGOES],
    /// Percent added to freight by detours and insurance.
    pub freight: i32,
}
impl RouteLedger {
    pub(super) fn usual() -> Self {
        Self {
            arrives: [1000; CARGOES],
            leaves: [1000; CARGOES],
            ..Self::default()
        }
    }
    /// How much a country leans on a passage: the worst cargo counts most.
    pub fn reliance(&self, strait: Strait) -> i32 {
        let i = strait.index();
        // Oil stops a country; missing shirts annoy it.
        let weights = [(0, 100), (1, 70), (2, 45), (3, 45)];
        weights
            .iter()
            .map(|(c, w)| self.imports[*c][i].max(self.exports[*c][i] * 7 / 10) * w / 100)
            .max()
            .unwrap_or(0)
    }
}
/// Cargo by sea of one kind: how much leaves and arrives in each water.
struct Tide {
    from: [i64; BASINS],
    to: [i64; BASINS],
}
/// The whole world's sea trade on one day, ready to answer for each country.
pub(super) struct RouteNet {
    tides: [Tide; CARGOES],
    /// Exports and imports by power and cargo, spread over its waters.
    own: BTreeMap<CountryId, [[(i64, i64); BASINS]; CARGOES]>,
}
/// How strongly two waters trade a cargo: more to sell, a shorter way and old habits.
/// The habits are AUTHORED: around 2000 the oil of the Gulf went mostly to Asia, while
/// the Americas sold and bought theirs close to home.
fn pull(amount: i64, way: &RouteWay, cargo: RouteCargo, seller: usize, buyer: usize) -> i64 {
    let d = i64::from(way.days) + 8;
    let is = |i: usize, set: &[RouteBasin]| set.iter().any(|b| *b as usize == i);
    let asia = is(buyer, &[B::EastAsia, B::SouthChinaSea, B::IndianOcean]);
    let habit = match cargo {
        RouteCargo::Oil if is(seller, &[B::Gulf]) => {
            if asia {
                300
            } else if is(buyer, &[B::WestAtlantic]) {
                250
            } else {
                130
            }
        }
        RouteCargo::Oil if asia && is(seller, &[B::RedSea]) => 60,
        RouteCargo::Oil if asia && is(seller, &[B::WestAtlantic, B::EastPacific]) => 15,
        RouteCargo::Oil
            if asia
                && is(
                    seller,
                    &[B::NorthSea, B::Baltic, B::BlackSea, B::Mediterranean],
                ) =>
        {
            30
        }
        _ => 100,
    };
    amount * 10 * habit / (d * d)
}
/// Rough yearly tonnage of one cargo in one country, as value.
fn volume(row: &[i64; GOODS], cargo: RouteCargo) -> i64 {
    Good::ALL
        .iter()
        .filter(|g| RouteCargo::of(**g) == Some(cargo))
        .map(|g| row[g.index()])
        .sum()
}
impl World {
    /// Where oil leaves a country: its coasts, and the ports its pipelines reach.
    fn oil_outlets(&self, content: &Content, code: &str) -> Vec<(RouteBasin, i64)> {
        let coasts = route_coasts(content, code);
        let mut out: Vec<(RouteBasin, i64)> = coasts.iter().map(|(b, w)| (*b, w * 10)).collect();
        for (line, state) in self.st().routes.lines() {
            let Some(port) = line.port else { continue };
            if line.from != code || state.flow == 0 {
                continue;
            }
            // More goes by pipe when the usual way out is dangerous.
            let danger = coasts
                .iter()
                .filter_map(|(b, _)| match b {
                    B::Gulf => Some(Strait::Hormuz),
                    B::BlackSea => Some(Strait::Turkish),
                    _ => None,
                })
                .map(|s| self.st().routes.straits[s.index()].grip)
                .max()
                .unwrap_or(0);
            let share = i64::from(line.normal + (line.most - line.normal) * danger / 1000)
                * i64::from(state.flow)
                / 1000;
            for (_, w) in &mut out {
                *w = *w * (1000 - share) / 1000;
            }
            out.push((port, share));
        }
        out
    }
    pub(super) fn route_net(&self, content: &Content) -> RouteNet {
        let state = self.st();
        let mut net = RouteNet {
            tides: std::array::from_fn(|_| Tide {
                from: [0; BASINS],
                to: [0; BASINS],
            }),
            own: BTreeMap::new(),
        };
        let needs = world_needs(content);
        let mut minors: Vec<(&String, [i64; CARGOES], i64)> = state
            .minors
            .keys()
            // A full nation sells and buys for itself, below.
            .filter(|code| !self.is_dual(code))
            .map(|code| (code, [0; CARGOES], minor_need_share(content, code)))
            .collect();
        for g in Good::ALL {
            let Some(cargo) = RouteCargo::of(*g) else {
                continue;
            };
            let shares = minor_supply_row(content, *g);
            for (code, made, _) in &mut minors {
                let share = shares.get(code.as_str()).copied().unwrap_or(0);
                made[cargo.index()] += needs[g.index()] * 1000 * share / 1_000_000;
            }
        }
        for (code, made, wants) in minors {
            let coasts = route_coasts(content, code);
            for cargo in RouteCargo::ALL {
                let k = cargo.index();
                let wanted: i64 = Good::ALL
                    .iter()
                    .filter(|g| RouteCargo::of(**g) == Some(*cargo))
                    .map(|g| needs[g.index()] * 1000)
                    .sum::<i64>()
                    * wants
                    / 1_000_000;
                let tide = &mut net.tides[k];
                match cargo {
                    RouteCargo::Oil => {
                        for (b, w) in self.oil_outlets(content, code) {
                            tide.from[b as usize] += made[k] * w / 1000;
                        }
                    }
                    RouteCargo::Gas => {
                        let sells = LNG.iter().find(|(c, _)| c == code).map_or(0, |(_, w)| *w);
                        for (b, w) in coasts {
                            tide.from[*b as usize] += sells * 10_000 * w / 100;
                        }
                    }
                    _ => {
                        for (b, w) in coasts {
                            tide.from[*b as usize] += made[k] * w / 100;
                        }
                    }
                }
                for (b, w) in coasts {
                    tide.to[*b as usize] += wanted * w / 100;
                }
            }
        }
        for (id, n) in &state.industry.nations {
            let coasts = route_coasts(content, &id.0);
            let mut mine = [[(0, 0); BASINS]; CARGOES];
            for cargo in RouteCargo::ALL {
                let k = cargo.index();
                let sold = match cargo {
                    // Almost all gas of the powers leaves by pipeline.
                    RouteCargo::Gas => LNG
                        .iter()
                        .find(|(c, _)| *c == id.0)
                        .map_or(0, |(_, w)| w * 10_000),
                    _ => volume(&n.exported, *cargo),
                };
                let bought = volume(&n.imported, *cargo);
                let outlets = if *cargo == RouteCargo::Oil {
                    self.oil_outlets(content, &id.0)
                } else {
                    coasts.iter().map(|(b, w)| (*b, w * 10)).collect()
                };
                for (b, w) in outlets {
                    mine[k][b as usize].0 += sold * w / 1000;
                    net.tides[k].from[b as usize] += sold * w / 1000;
                }
                for (b, w) in coasts {
                    mine[k][*b as usize].1 += bought * w / 100;
                    net.tides[k].to[*b as usize] += bought * w / 100;
                }
            }
            net.own.insert(id.clone(), mine);
        }
        net
    }
    /// Read the passages for one country: what leans on them and what gets through.
    pub(super) fn route_ledger(
        &self,
        content: &Content,
        net: &RouteNet,
        id: &CountryId,
    ) -> RouteLedger {
        let ways = route_ways();
        let routes = &self.st().routes;
        let mut out = RouteLedger::usual();
        let grips: [i32; STRAITS] =
            std::array::from_fn(|i| self.strait_grip_for(Strait::ALL[i], id));
        let sumed = routes.sumed_flow();
        let mut dearer = 0i64;
        for cargo in RouteCargo::ALL {
            let k = cargo.index();
            let (fed, sent) = routes.pipe_shares(id, *cargo);
            let land = match cargo {
                RouteCargo::Bulk | RouteCargo::Goods => land_trade(content, &id.0) * 10,
                _ => 0,
            };
            for inward in [true, false] {
                let tide = &net.tides[k];
                let piped = if inward { fed } else { sent };
                let by_sea = (1000 - land - i64::from(piped.usual)).max(0);
                let mut lean = [0i64; STRAITS];
                let (mut lost, mut weight, mut days) = (0i64, 0i64, 0i64);
                for (home, from_home) in ways.iter().enumerate() {
                    let (sold, bought) = net.own[id][k][home];
                    let mine = if inward { bought } else { sold };
                    if mine == 0 {
                        continue;
                    }
                    // Nearer partners trade more.
                    let pulls: [i64; BASINS] = std::array::from_fn(|far| {
                        let own = net.own[id][k][far];
                        let there = if inward {
                            tide.from[far] - own.0
                        } else {
                            tide.to[far] - own.1
                        };
                        let (seller, buyer) = if inward { (far, home) } else { (home, far) };
                        pull(there.max(0), &from_home[far], *cargo, seller, buyer)
                    });
                    let all: i64 = pulls.iter().sum::<i64>().max(1);
                    for (far, pull) in pulls.iter().enumerate() {
                        let flow = mine * pull / all;
                        let way = &from_home[far];
                        weight += flow;
                        let (mut kept, mut extra) = (1000i64, 0i64);
                        for s in Strait::ALL {
                            let i = s.index();
                            if !way.uses(*s) {
                                continue;
                            }
                            lean[i] += flow;
                            let mut grip = i64::from(grips[i]);
                            if *s == Strait::Suez && *cargo == RouteCargo::Oil {
                                grip = grip * (1000 - i64::from(sumed) * 6 / 10) / 1000;
                            }
                            let shut = (grip - 100).max(0) * 1000 / 900;
                            let detour = way.detour[i];
                            let harm = if detour == i32::MAX {
                                1000
                            } else {
                                (i64::from(detour) * 9).min(260)
                            };
                            kept = kept * (1000 - shut * harm / 1000) / 1000;
                            if detour != i32::MAX {
                                extra = extra.max(i64::from(detour) * shut / 1000);
                            }
                            // Insurers charge for danger long before ships stay away.
                            days += flow * grip / 250;
                        }
                        lost += flow * (1000 - kept) / 1000;
                        days += flow * extra;
                    }
                }
                let weight = weight.max(1);
                let ports = |s: &Strait| {
                    s.info()
                        .ports
                        .iter()
                        .find(|(c, _)| *c == id.0)
                        .map_or(0, |(_, v)| *v)
                };
                let mut stuck = lost * 1000 / weight;
                for s in Strait::ALL {
                    let i = s.index();
                    let inside = ports(s);
                    let share = (lean[i] * 1000 / weight).max(inside);
                    let share = (share * by_sea / 1000) as i32;
                    if inward {
                        out.imports[k][i] = share;
                    } else {
                        out.exports[k][i] = share;
                    }
                    let shut = (i64::from(grips[i]) - 100).max(0) * 1000 / 900;
                    stuck = stuck.max(shut * inside / 1000);
                }
                let at_sea = stuck * by_sea / 1000;
                if inward {
                    // Half of what a buyer misses comes from sellers on other routes.
                    let missing = at_sea * 55 / 100 + i64::from(piped.missing);
                    out.arrives[k] = (1000 - missing).clamp(0, 1000) as i32;
                    out.piped[k] = piped.missing;
                    let share = [22, 8, 25, 45][k];
                    dearer += days * by_sea / 1000 / weight * share;
                } else {
                    let missing = at_sea * 90 / 100 + i64::from(piped.missing);
                    out.leaves[k] = (1000 - missing).clamp(0, 1000) as i32;
                }
            }
        }
        out.freight = (dearer * 14 / 1000).clamp(0, 45) as i32;
        out
    }
    /// Thousandths of the smaller states' sales of a cargo that cannot leave port.
    pub(super) fn route_stranded(&self, net: &RouteNet) -> [i32; CARGOES] {
        let ways = route_ways();
        let sumed = i64::from(self.st().routes.sumed_flow());
        std::array::from_fn(|k| {
            let tide = &net.tides[k];
            // Local buyers and overland trade never see a strait.
            let abroad = [90, 30, 45, 40][k];
            let (mut lost, mut all) = (0i64, 0i64);
            let mut from = tide.from;
            for own in net.own.values() {
                for (v, (sold, _)) in from.iter_mut().zip(own[k]) {
                    *v -= sold;
                }
            }
            for (home, sold) in from.iter().enumerate().filter(|(_, v)| **v > 0) {
                let pulls: [i64; BASINS] = std::array::from_fn(|far| {
                    pull(
                        tide.to[far],
                        &ways[home][far],
                        RouteCargo::ALL[k],
                        home,
                        far,
                    )
                });
                let whole = pulls.iter().sum::<i64>().max(1);
                for (far, pull) in pulls.iter().enumerate() {
                    let mut kept = 1000i64;
                    for s in Strait::ALL.iter().filter(|s| ways[home][far].uses(**s)) {
                        let i = s.index();
                        let mut grip = i64::from(self.st().routes.straits[i].grip);
                        if *s == Strait::Suez && k == 0 {
                            grip = grip * (1000 - sumed * 6 / 10) / 1000;
                        }
                        let shut = (grip - 100).max(0) * 1000 / 900;
                        let harm = match ways[home][far].detour[i] {
                            i32::MAX => 1000,
                            d => (i64::from(d) * 9).min(260),
                        };
                        kept = kept * (1000 - shut * harm / 1000) / 1000;
                    }
                    let flow = sold * pull / whole;
                    all += flow;
                    lost += flow * (1000 - kept) / 1000;
                }
            }
            (lost * abroad * 10 / all.max(1)).clamp(0, 900) as i32
        })
    }
    /// How busy each sea lane is today, in thousandths of the busiest one.
    pub fn route_traffic(&self, content: &Content) -> Vec<i32> {
        let ways = route_ways();
        let net = self.route_net(content);
        let mut load = vec![0i64; ROUTE_LANES.len()];
        for (k, tide) in net.tides.iter().enumerate() {
            for (home, from_home) in ways.iter().enumerate() {
                let pulls: [i64; BASINS] = std::array::from_fn(|far| {
                    pull(tide.to[far], &from_home[far], RouteCargo::ALL[k], home, far)
                });
                let whole = pulls.iter().sum::<i64>().max(1);
                for (far, pull) in pulls.iter().enumerate() {
                    let flow = tide.from[home] * pull / whole;
                    for (i, v) in load.iter_mut().enumerate() {
                        if from_home[far].lanes & (1 << i) != 0 {
                            *v += flow;
                        }
                    }
                }
            }
        }
        let most = load.iter().max().copied().unwrap_or(1).max(1);
        load.iter().map(|v| (v * 1000 / most) as i32).collect()
    }
}
