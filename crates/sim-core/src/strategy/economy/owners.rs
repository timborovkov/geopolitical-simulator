//! What belongs to the state on 1 January 2000.
//!
//! For countries in transition the European Bank for Reconstruction and Development estimated
//! the private share of GDP. For the others the size of state businesses is AUTHORED. How it is
//! spread over the kinds of buildings is AUTHORED everywhere: networks, mines and heavy works
//! first, shops and farms last.
use super::*;

/// Private share of GDP in the middle of 2000, in percent: European Bank for Reconstruction and
/// Development, *Transition Report 2000*, table 2.1. The bank calls these rough estimates.
const PRIVATE: [(&str, i64); 26] = [
    ("ALB", 75),
    ("ARM", 60),
    ("AZE", 45),
    ("BLR", 20),
    ("BIH", 35),
    ("BGR", 70),
    ("HRV", 60),
    ("CZE", 80),
    ("EST", 75),
    ("MKD", 55),
    ("GEO", 60),
    ("HUN", 80),
    ("KAZ", 60),
    ("KGZ", 60),
    ("LVA", 65),
    ("LTU", 70),
    ("MDA", 50),
    ("POL", 70),
    ("ROU", 60),
    ("RUS", 70),
    ("SVK", 75),
    ("SVN", 55),
    ("TJK", 40),
    ("TKM", 25),
    ("UKR", 60),
    ("UZB", 45),
];
/// Value added by state businesses in percent of GDP, without offices, schools and hospitals.
/// AUTHORED: an order of size, not a statistic.
const BUSINESS: [(i64, &str); 11] = [
    (75, "CUB PRK"),
    (45, "IRQ LBY"),
    (40, "KWT QAT SAU BRN"),
    (35, "CHN DZA IRN SRB AGO"),
    (30, "VNM VEN OMN SYR ARE NGA"),
    (25, "ERI YEM GNQ GAB COG MMR LAO"),
    (18, "EGY ETH TUN SGP NOR TTO BHR"),
    (
        12,
        "IND IDN PAK BGD ZAF MYS TWN TUR ISR LKA MAR JOR ZMB BWA NAM GRC",
    ),
    (8, "FRA ITA BRA MEX KOR AUT FIN SWE PRT COL"),
    (3, "DEU JPN CAN AUS ESP BEL NLD DNK CHE NZL IRL"),
    (1, "USA GBR ARG CHL HKG"),
];
/// In every other country.
const USUAL: i64 = 9;

/// How readily a state owns a kind of business.
fn draw(k: &EcoKind) -> i64 {
    match k.id.as_str() {
        "oil_field" | "gas_field" | "hydro_power" | "nuclear_power" | "coal_power"
        | "gas_power" | "oil_power" => 100,
        "telecom_net" | "airport" | "port" | "refinery" | "uranium_mine" => 80,
        "arms_works" | "munition_works" | "tank_works" | "missile_works" => 70,
        "aircraft_works" | "steelworks" | "shipyard" | "aluminium_works" => 55,
        "haulage" | "fertiliser_works" | "chemical_works" => 40,
        "machine_works" | "engine_works" | "electrical_works" | "cement_works" => 30,
        "offices" | "car_works" | "drinks_works" => 25,
        "housing_estate" | "construction" | "trade_centre" => 15,
        "shops" | "software_house" | "fashion_house" | "luxury_works" => 4,
        _ if k.category == "mine" => 65,
        _ if k.category == "farm" => 5,
        _ => 14,
    }
}
/// Percent of GDP that the businesses of a state make, given what its offices, schools and
/// hospitals make already.
fn goal(code: &str, services: i64) -> i64 {
    if let Some((_, private)) = PRIVATE.iter().find(|r| r.0 == code) {
        return (100 - private - services).max(2);
    }
    let row = BUSINESS.iter().find(|r| r.1.split(' ').any(|c| c == code));
    row.map_or(USUAL, |r| r.0)
}
/// Divide the buildings of a country between the state and private owners.
pub(super) fn open_owners(code: &str, land: &EcoLand, places: &mut [EcoPlace]) {
    let added = |b: &EcoBuilding| {
        let r = b.recipe();
        let made: i64 = r.out.iter().map(|o| o.1).sum();
        let inputs = |u: &(usize, i64)| eco_part(u.1, land.usage[u.0], 1000);
        b.sales - eco_part(b.sales, r.uses.iter().map(inputs).sum(), made.max(1))
    };
    let (mut services, mut kinds) = (0, vec![0; eco_table().kinds.len()]);
    for b in places.iter_mut().flat_map(|p| &mut p.buildings) {
        let k = b.info();
        // Schools and hospitals belong to whoever pays them.
        let paid = match k.id.as_str() {
            "school" => land.free_schooling,
            "hospital" => land.free_health,
            _ => 0,
        };
        if k.public() {
            services += b.wages();
        } else if paid > 0 {
            b.state = paid.clamp(0, 1000);
            services += eco_part(added(b), b.state, 1000);
        } else if !b.is_informal() {
            kinds[usize::from(b.kind)] += added(b).max(0);
        }
    }
    let gdp = land.flows.gdp.max(1);
    let goal = eco_part(gdp, goal(code, eco_part(services, 100, gdp)), 100);
    let part = |kind: usize, x: i64| (x * draw(&eco_table().kinds[kind]) / 100).min(1000);
    let held = |x: i64| -> i64 {
        let of = |(k, v): (usize, &i64)| eco_part(*v, part(k, x), 1000);
        kinds.iter().enumerate().map(of).sum()
    };
    let x = (0..=25_000)
        .step_by(25)
        .find(|x| held(*x) >= goal)
        .unwrap_or(25_000);
    for b in places.iter_mut().flat_map(|p| &mut p.buildings) {
        let kind = usize::from(b.kind);
        if kinds[kind] > 0 && !b.is_informal() {
            b.state = part(kind, x);
        }
    }
}
