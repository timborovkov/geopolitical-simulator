//! The first day against published figures of 2000, and who owns what.
use sim_core::*;
use std::sync::OnceLock;

fn opening() -> &'static EcoState {
    static STATE: OnceLock<EcoState> = OnceLock::new();
    STATE.get_or_init(|| EcoState::opening(&eco_world_seeds()))
}
fn staff_of(land: &str, kind: &str) -> i64 {
    let at = eco_table().kind(kind).unwrap();
    let places = opening().places_of(land);
    places.filter_map(|p| p.building(at)).map(|b| b.staff).sum()
}

#[test]
fn the_first_week_makes_what_the_powers_made_in_2000() {
    let mut e = opening().clone();
    e.run_week();
    let mut far = vec![];
    for (code, l) in &e.lands {
        let published = eco_record(code).and_then(|r| r.macros.get("gdp").copied());
        let Some(published) = published else { continue };
        let made = l.flows.real * ECO_WEEKS / 1_000_000;
        let percent = made * 100 / published;
        if !(80..=125).contains(&percent) {
            far.push((code.clone(), percent));
        }
        // The large economies are held closer. Ukraine's published output of steel and coal is
        // more than its published GDP has room for.
        if published > 200_000 {
            assert!((90..=110).contains(&percent), "{code} {percent}%");
        }
    }
    assert!(far.len() <= 14, "{far:?}");
}

#[test]
fn crops_and_ores_stand_only_where_they_were_grown_and_dug() {
    for land in ["POL", "DEU", "GBR", "FIN", "RUS"] {
        assert_eq!(staff_of(land, "coffee_estate"), 0, "{land}");
        assert_eq!(staff_of(land, "rubber_estate"), 0, "{land}");
    }
    assert!(staff_of("BRA", "coffee_estate") > 10_000);
    assert!(staff_of("THA", "rubber_estate") > 10_000);
    assert_eq!(staff_of("JPN", "bauxite_mine"), 0);
    assert!(staff_of("AUS", "bauxite_mine") > 0);
    // Nor can they be ordered there.
    let coffee = eco_table().kind("coffee_estate").unwrap();
    let room = |land: &str| -> i64 {
        let places = opening().places_of(land);
        let k = &eco_table().kinds[coffee];
        places.map(|p| p.room_for(k, &[]).min(1)).sum()
    };
    assert_eq!(room("POL"), 0);
    assert!(room("BRA") > 0);
}

#[test]
fn works_stand_together_and_not_in_every_province() {
    let at = eco_table().kind("car_works").unwrap();
    for land in ["POL", "USA", "DEU", "CHN"] {
        let all = opening().places_of(land).count();
        let with = opening()
            .places_of(land)
            .filter(|p| p.building(at).is_some())
            .count();
        assert!(
            with > 0 && with * 3 <= all * 2 + 2,
            "{land}: {with} of {all}"
        );
    }
}

#[test]
fn state_businesses_have_the_size_that_was_published() {
    // Value added by the state, in percent of all: offices, bases and its part of the rest.
    let share = |land: &str| -> i64 {
        let e = opening();
        let l = &e.lands[land];
        let (mut state, mut all) = (0, 0);
        for b in e.places_of(land).flat_map(|p| &p.buildings) {
            if b.info().public() {
                state += b.wages();
                all += b.wages();
                continue;
            }
            let r = b.recipe();
            let made: i64 = r.out.iter().map(|o| o.1).sum();
            let inputs: i64 = r.uses.iter().map(|u| u.1 * l.usage[u.0] / 1000).sum();
            let added = b.sales - b.sales / 1000 * (inputs * 1000 / made.max(1));
            state += added / 1000 * b.state;
            all += added;
        }
        state * 100 / all.max(1)
    };
    for (land, private) in [
        ("POL", 70),
        ("RUS", 70),
        ("UKR", 60),
        ("CZE", 80),
        ("BLR", 20),
    ] {
        let state = share(land);
        assert!(
            (100 - private - 9..=100 - private + 9).contains(&state),
            "{land}: the state has {state}%, published {}%",
            100 - private
        );
    }
    assert!(share("PRK") > 70 && share("CHN") > 35);
    assert!(share("USA") < 25);
    for b in opening().places.iter().flat_map(|p| &p.buildings) {
        assert!((0..=1000).contains(&b.state));
    }
}
