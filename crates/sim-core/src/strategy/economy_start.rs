//! What the economy needs to know about every country on 1 January 2000, gathered from the
//! bundled tables of people, provinces, output and trade.
use super::*;

/// People and workforce of each province, as a campaign counts them.
pub(super) type Census = BTreeMap<String, (i64, i64)>;

/// Smaller places have no economy of their own, unless they are full nations with provinces.
const FEWEST: i64 = 200_000;

/// The opening of every country with published figures of people that has provinces of its own or
/// more than 200,000 people.
pub fn eco_world_seeds() -> Vec<EcoLandSeed> {
    eco_seeds_for(&Census::new())
}
/// The same with the people a campaign has counted, where it has.
pub(super) fn eco_seeds_for(census: &Census) -> Vec<EcoLandSeed> {
    let mut provinces: BTreeMap<&str, Vec<&ProvinceProfile>> = BTreeMap::new();
    for p in province_profiles() {
        provinces.entry(p.country.0.as_str()).or_default().push(p);
    }
    land_codes()
        .filter_map(|code| {
            let facts = land_facts(code)?;
            // A campaign that holds a country as one whole counts its people that way too.
            let rows = provinces
                .get(code)
                .filter(|r| census.is_empty() || r.iter().any(|p| census.contains_key(&p.id)))
                .map_or(&[][..], Vec::as_slice);
            ((facts.people >= FEWEST || !rows.is_empty()) && eco_known_land(code))
                .then(|| seed(code, facts, rows, census))
        })
        .collect()
}
fn seed(code: &str, facts: &LandFacts, rows: &[&ProvinceProfile], census: &Census) -> EcoLandSeed {
    let labour = land_workforce(facts);
    let idle = eco_part(labour, facts.idle, 1000);
    let schooling = i64::from(facts.school[0]);
    let place =
        |id: &str, people: i64, economy: i64, infrastructure: i64, goods: &[Good]| EcoPlaceSeed {
            id: id.into(),
            people: eco_part(facts.people, people, 1000),
            labour: eco_part(labour, people, 1000),
            idle: eco_part(idle, people, 1000),
            schooling,
            economy: economy * 1000 / people.max(1),
            known_for: goods
                .iter()
                .filter_map(|g| serde_json::to_value(g).ok())
                .flat_map(|g| eco_known_for(g.as_str().unwrap_or_default()))
                .collect(),
            coast: province_has_coast(id),
            infrastructure,
        };
    let places = if rows.is_empty() {
        vec![place(code, 1000, 1000, 50, &[])]
    } else {
        rows.iter()
            .map(|p| {
                let (people, economy) = (i64::from(p.people), i64::from(p.economy));
                place(
                    &p.id,
                    people,
                    economy,
                    p.infrastructure.into(),
                    &p.specialities,
                )
            })
            .collect()
    };
    let mut places = places;
    for p in &mut places {
        if let Some((people, labour)) = census.get(&p.id) {
            (p.people, p.labour) = (*people, *labour);
            p.idle = eco_part(*labour, facts.idle, 1000);
        }
    }
    let labour: i64 = places.iter().map(|p| p.labour).sum();
    let idle: i64 = places.iter().map(|p| p.idle).sum();
    let mut s = eco_land_seed(code, None, places);
    for (w, share) in s.workers.iter_mut().zip(facts.work) {
        *w = eco_part(labour - idle, share, 1000);
    }
    s
}
