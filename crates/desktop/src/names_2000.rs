//! Names and capitals on 1 January 2000.
//!
//! The atlas, the finer divisions and the disputed lines come from a modern reference.
//! They are put right once, while they are read, so labels, search, tooltips, the
//! inspector and lists of towns all say the same. A later name still finds its place in
//! a search. Sources are listed in `docs/start-of-2000.md`.
use crate::reference_atlas::{Atlas, City};

/// Atlas code, name in 2000. Lands that became states later say where they belonged.
const COUNTRIES: &[(&str, &str)] = &[
    ("BLM", "Saint-Barthélemy (Guadeloupe)"),
    ("CPV", "Cape Verde"),
    ("CUW", "Curaçao (Netherlands Antilles)"),
    ("KOS", "Kosovo (Yugoslavia, run by the UN)"),
    ("MAF", "Saint-Martin (Guadeloupe)"),
    ("MKD", "Macedonia"),
    ("MNE", "Montenegro (Yugoslavia)"),
    ("SDS", "Southern Sudan (Sudan)"),
    ("SOL", "Somaliland (Somalia)"),
    ("SRB", "Yugoslavia"),
    ("SWZ", "Swaziland"),
    ("SXM", "Sint Maarten (Netherlands Antilles)"),
    ("TLS", "East Timor (run by the UN)"),
];
/// Atlas code, name in the atlas, name in 2000.
const CITIES: &[(&str, &str, &str)] = &[
    ("AZE", "Şirvan", "Ali Bayramli"),
    ("BGD", "Barishal", "Barisal"),
    ("BGD", "Chattogram", "Chittagong"),
    ("BGD", "Jashore", "Jessore"),
    ("CAN", "Naujaat", "Repulse Bay"),
    ("CHN", "Xiangyang", "Xiangfan"),
    ("IND", "Ballari", "Bellary"),
    ("IND", "Belagavi", "Belgaum"),
    ("IND", "Bengaluru", "Bangalore"),
    ("IND", "Hosapete", "Hospet"),
    ("IND", "Hubballi", "Hubli"),
    ("IND", "Kalaburagi", "Gulbarga"),
    ("IND", "Kolkata", "Calcutta"),
    ("IND", "Mangaluru", "Mangalore"),
    ("IND", "Mysuru", "Mysore"),
    ("IND", "Puducherry", "Pondicherry"),
    ("IND", "Shivamogga", "Shimoga"),
    ("IND", "Tumakuru", "Tumkur"),
    ("IND", "Vijayapura", "Bijapur"),
    ("KAZ", "Nur-Sultan", "Astana"),
    ("KAZ", "Ridder", "Leninogorsk"),
    ("KAZ", "Semey", "Semipalatinsk"),
    ("NZL", "Whanganui", "Wanganui"),
    ("TWN", "New Taipei", "Banqiao"),
    ("UKR", "Dnipro", "Dnipropetrovsk"),
    ("USA", "Washington,  D.C.", "Washington"),
    ("ZAF", "Bhisho", "Bisho"),
    ("ZAF", "Mbombela", "Nelspruit"),
    ("ZAF", "Musina", "Messina"),
    ("ZAF", "Polokwane", "Pietersburg"),
];
/// Capitals founded or planned after the start.
const NOT_YET: &[(&str, &str)] = &[("MMR", "Naypyidaw"), ("IND", "Amaravati")];
/// Seats of government that moved, or whose land was not yet a state.
const NOT_CAPITAL: &[(&str, &str)] = &[
    ("KOS", "Pristina"),
    ("MNE", "Podgorica"),
    ("PLW", "Melekeok"),
    ("SOL", "Hargeisa"),
    ("TLS", "Dili"),
];
const CAPITAL: &[(&str, &str)] = &[("MMR", "Yangon"), ("PLW", "Koror")];

/// Puts an atlas back to the start of the campaign.
pub fn restore(atlas: &mut Atlas) {
    let code = |city: &City| {
        let home = atlas.countries.iter().find(|c| c.id == city.country);
        home.map_or(String::new(), |c| c.code.clone())
    };
    let codes: Vec<String> = atlas.cities.iter().map(code).collect();
    let listed = |list: &[(&str, &str)], code: &str, name: &str| list.contains(&(code, name));
    for (city, code) in atlas.cities.iter_mut().zip(&codes) {
        if listed(NOT_CAPITAL, code, &city.name) {
            city.capital = false;
        } else if listed(CAPITAL, code, &city.name) {
            city.capital = true;
        }
        if let Some((.., name)) = (CITIES.iter()).find(|(c, n, _)| c == code && *n == city.name) {
            city.later = std::mem::replace(&mut city.name, (*name).into());
        }
    }
    let mut code = codes.iter();
    atlas
        .cities
        .retain(|city| code.next().is_none_or(|c| !listed(NOT_YET, c, &city.name)));
    for country in &mut atlas.countries {
        if let Some((_, name)) = COUNTRIES.iter().find(|(c, _)| *c == country.code) {
            country.later = std::mem::replace(&mut country.name, (*name).into());
        }
    }
}
/// Whether a place is meant by what somebody typed, by its name now or a later one.
pub fn answers_to(name: &str, later: &str, query: &str) -> bool {
    use crate::hydrology::search_key;
    let query = search_key(query.trim());
    search_key(name).contains(&query) || !later.is_empty() && search_key(later).contains(&query)
}

/// Names of finer divisions: reference id, name in 2000, kind if that is wrong as well.
const DIVISIONS: &[(&str, &str, &str)] = &[
    ("CAN-686", "Newfoundland", ""),
    ("CUB-1429", "La Habana", ""),
    ("GBR-5698", "Bedfordshire", ""),
    ("GBR-5706", "Cheshire", ""),
    ("IND-3262", "Pondicherry", ""),
    ("IRN-3245", "Khorasan", ""),
    ("PAK-1123", "N.W.F.P.", ""),
    ("RUS-2615", "Magadan", ""),
    ("RUS-5482", "Sevastopol", "City with special status"),
    ("ZAF-1206", "Free State", ""),
    ("ZAF-1210", "Northern Province", ""),
];
/// Divisions made after the start, and the one they were (mostly) cut from.
const PARTS: &[(&str, &str)] = &[
    ("CUB-5489", "CUB-1429"),
    ("EGY-5494", "EGY-1551"),
    ("GBR-5697", "GBR-5698"),
    ("GBR-5707", "GBR-5706"),
    ("IND-3254", "IND-3253"),
    ("IND-3256", "IND-3258"),
    ("IND-3260", "IND-3261"),
    ("IRN-3244", "IRN-3245"),
    ("IRN-3246", "IRN-3245"),
    ("IRN-5490", "IRN-3216"),
    ("ITA-5371", "ITA-5378"),
    ("ITA-5372", "ITA-5378"),
    ("ITA-5375", "ITA-5374"),
    ("ITA-5377", "ITA-5376"),
    ("ITA-5405", "ITA-5403"),
    ("ITA-5430", "ITA-5431"),
    ("ITA-5454", "ITA-5450"),
    ("KOR-5129", "KOR-2502"),
];
/// Name and kind of a division at the start, if the reference has later ones.
pub fn division(id: &str) -> Option<(&'static str, &'static str)> {
    let found = DIVISIONS.iter().find(|(d, ..)| *d == id)?;
    Some((found.1, found.2))
}
/// The division this one was still part of.
pub fn division_whole(id: &str) -> Option<&'static str> {
    PARTS
        .iter()
        .find(|(d, _)| *d == id)
        .map(|(_, whole)| *whole)
}
/// Side of a disputed line as it was called.
pub fn side(name: &str) -> &str {
    match name {
        "Republic of Serbia" => "Yugoslavia",
        "United Republic of Tanzania" => "Tanzania",
        "Cyprus No Mans Area" => "the UN buffer zone",
        name => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{administrative::AdministrativeAtlas, map::labels::Names};

    /// Names nobody could have read on a map on 1 January 2000.
    const LATER: &[&str] = &[
        "South Sudan",
        "North Macedonia",
        "eSwatini",
        "Eswatini",
        "Cabo Verde",
        "Timor-Leste",
        "Naypyidaw",
        "Nur-Sultan",
        "Dnipro",
        "Bengaluru",
        "Mysuru",
        "Kolkata",
        "Puducherry",
        "Mbombela",
        "Polokwane",
        "Musina",
        "Chattogram",
        "New Taipei",
        "Semey",
        "Jharkhand",
        "Chhattisgarh",
        "Uttaranchal",
        "Uttarakhand",
        "Telangana",
        "Limpopo",
        "Newfoundland and Labrador",
        "K.P.",
        "Khyber Pakhtunkhwa",
        "Sejong",
        "Mayabeque",
        "Alborz",
        "Razavi Khorasan",
        "Federal City",
        "Republic of Serbia",
        "Iqaluktuuttiaq",
        "Gqeberha",
        "Prayagraj",
        "Gurugram",
        "Kropyvnytskyi",
    ];
    fn is_later(name: &str) -> bool {
        LATER.iter().any(|l| name.eq_ignore_ascii_case(l))
    }

    #[test]
    fn nothing_on_the_map_has_a_later_name() {
        let (atlas, ..) = Atlas::load().unwrap();
        let content = sim_core::Content::grand_strategy_bundled().unwrap();
        let rules = content.strategy.as_ref().unwrap();
        let cities = atlas.cities.iter().map(|c| c.name.clone());
        let countries = atlas.countries.iter().map(|c| c.name.clone());
        let minors = rules.minors.iter().map(|m| m.name.clone());
        let labels = Names::new(&atlas, &content).names;
        for name in cities.chain(countries).chain(minors).chain(labels) {
            assert!(!is_later(&name), "{name}");
        }
        let divisions = AdministrativeAtlas::bundled();
        for d in divisions.matches(&content, "") {
            assert!(!is_later(d.display_name()), "{}", d.display_name());
            assert!(!is_later(&d.kind), "{}", d.kind);
            // Old as a town, but a province only later.
            assert_ne!(d.display_name(), "Artemisa");
        }
    }
    #[test]
    fn every_correction_finds_its_place() {
        let (atlas, ..) = Atlas::load().unwrap();
        let find = |code: &str, name: &str| {
            let home = atlas.countries.iter().find(|c| c.code == code)?;
            (atlas.cities.iter()).find(|c| c.country == home.id && c.name == name)
        };
        for (code, later, name) in CITIES {
            let city = find(code, name).unwrap_or_else(|| panic!("{name} is not in the atlas"));
            assert_eq!(city.later, *later);
            for query in [*later, *name] {
                assert!(answers_to(&city.name, &city.later, query), "{query}");
            }
        }
        for (code, name) in CAPITAL {
            assert!(find(code, name).unwrap().capital, "{name}");
        }
        for (code, name) in NOT_CAPITAL {
            assert!(!find(code, name).unwrap().capital, "{name}");
        }
        for (code, name) in COUNTRIES {
            let c = atlas.countries.iter().find(|c| c.code == *code).unwrap();
            assert_eq!(c.name, *name);
            assert!(!c.later.is_empty());
        }
        let content = sim_core::Content::grand_strategy_bundled().unwrap();
        let divisions = AdministrativeAtlas::bundled();
        for (later, then) in [("Jharkhand", "Bihar"), ("Limpopo", "Northern Province")] {
            let found = divisions.matches(&content, later);
            assert_eq!(found.len(), 1, "{later}");
            assert_eq!(found[0].display_name(), then);
        }
        let known = |id: &str| {
            let id = crate::administrative::ReferenceDivisionId(id.into());
            divisions.division(&id).is_some()
        };
        for id in DIVISIONS.iter().map(|d| d.0) {
            assert!(known(id), "{id}");
        }
        for (part, whole) in PARTS {
            assert!(known(part) && known(whole), "{part}");
            assert!(division_whole(whole).is_none(), "{whole}");
        }
    }
}
