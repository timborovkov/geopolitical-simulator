use sim_core::*;
use std::collections::BTreeSet;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
fn rename(province: &str, city: CityKind, name: Option<&str>) -> Action {
    Action::Strategy {
        action: StrategyAction::Province(ProvinceOrder::NameCity {
            province: province.into(),
            city,
            name: name.map(str::to_owned),
        }),
    }
}
fn wait(content: &Content, world: &mut World, days: u32) {
    let mut left = days;
    while left > 0 {
        let step = left.min(30);
        world.advance(content, DaySpan::new(step)).unwrap();
        left -= step;
    }
    world.validate(content).unwrap();
}

#[test]
fn every_province_and_state_has_real_cities_that_fit_into_it() {
    let (content, world) = campaign("FRA");
    let provinces = &world.strategy.as_ref().unwrap().provinces.provinces;
    for province in provinces.keys() {
        let group = city_group(province).unwrap_or_else(|| panic!("{province} has no cities"));
        assert!((1..=3).contains(&group.hubs.len()), "{province}");
        assert_eq!(group.hubs[0].kind, CityKind::Main);
        let kinds: BTreeSet<_> = group.hubs.iter().map(|h| h.kind).collect();
        assert_eq!(kinds.len(), group.hubs.len(), "{province}");
        let there = world.town_figures(&content, province).people;
        let sum: i64 = group
            .hubs
            .iter()
            .map(|h| world.city_people(&content, province, h.kind))
            .sum();
        assert!(
            sum > 0 && sum <= there + 3000,
            "{province}: {sum} of {there}"
        );
        for h in &group.hubs {
            assert_eq!(checked_name(&h.name).as_ref(), Ok(&h.name));
            // The opening day shows the table's own figure.
            let now = world.city_people(&content, province, h.kind);
            let table = i64::from(h.people) * 1000;
            assert!(
                (now - table).abs() <= table / 50 + 1000,
                "{}: {now}",
                h.name
            );
        }
    }
    // Most provinces with a coast have a port.
    let coast = province_profiles().iter().filter(|p| p.port);
    let (all, with) = coast.fold((0, 0), |(a, w), p| {
        let port = city_profile(&p.id, CityKind::Port).is_some();
        (a + 1, w + i32::from(port))
    });
    assert!(with * 100 > all * 88, "{with} of {all}");
}
#[test]
fn names_and_places_are_those_of_the_year_2000() {
    let (content, world) = campaign("UKR");
    let named = |province: &str, kind| world.city_name(province, kind).to_owned();
    assert_eq!(named("UKR.kyiv", CityKind::Main), "Kyiv");
    assert_eq!(named("IND.west_bengal", CityKind::Main), "Calcutta");
    assert_eq!(named("RUS.northwest", CityKind::Main), "Saint Petersburg");
    assert_eq!(named("KAZ", CityKind::Town), "Astana");
    // Crimea and its cities are Ukrainian.
    let crimea = world.city_views(&content, "UKR.crimea");
    let names: Vec<&str> = crimea.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Sevastopol", "Kerch", "Simferopol"]);
    assert!(crimea.iter().all(|c| c.holder == "UKR" && !c.occupied));
    for g in city_groups() {
        for h in &g.hubs {
            assert!(!["Naypyidaw", "Nay Pyi Taw", "Nur-Sultan"].contains(&h.name.as_str()));
            let (x, y) = (h.at[0], h.at[1]);
            let crimean = (32_400..36_600).contains(&x) && (44_300..46_000).contains(&y);
            assert!(!crimean || g.province == "UKR.crimea", "{}", h.name);
        }
    }
    let kyiv = &world.city_views(&content, "UKR.kyiv")[0];
    assert!(kyiv.capital && kyiv.rank == CityRank::Metropolis);
}
#[test]
fn a_government_renames_its_own_cities_and_can_take_it_back() {
    let (content, mut world) = campaign("FRA");
    let normandy = "FRA.normandy";
    let bad = |w: &mut World, p: &str, name: Option<&str>| {
        w.issue(&content, rename(p, CityKind::Port, name))
            .unwrap_err()
    };
    bad(&mut world, normandy, Some("   "));
    bad(&mut world, normandy, Some("Le Havre"));
    bad(&mut world, normandy, Some("Rouen"));
    bad(&mut world, normandy, Some("42"));
    bad(&mut world, normandy, Some("Port\nRoyal"));
    bad(&mut world, normandy, Some("<b>Port</b>"));
    bad(&mut world, normandy, Some(&"x".repeat(33)));
    bad(&mut world, normandy, None);
    bad(&mut world, "DEU.bremen", Some("Port Royal"));
    bad(&mut world, "FRA.ile_de_france", Some("Port Royal"));
    let order = rename(normandy, CityKind::Port, Some("  Port Royal "));
    world.issue(&content, order).unwrap();
    assert_eq!(world.city_name(normandy, CityKind::Port), "Port Royal");
    assert_eq!(world.city_views(&content, normandy)[1].name, "Port Royal");
    world.validate(&content).unwrap();
    // It survives a save.
    let text = serde_json::to_string(&world).unwrap();
    let kept = serde_json::to_string(&world.strategy.as_ref().unwrap().cities).unwrap();
    assert_eq!(
        kept,
        r#"{"changed":{"FRA.normandy":{"port":{"name":"Port Royal"}}}}"#
    );
    let again: World = serde_json::from_str(&text).unwrap();
    assert_eq!(again.city_name(normandy, CityKind::Port), "Port Royal");
    let order = rename(normandy, CityKind::Port, None);
    world.issue(&content, order).unwrap();
    assert_eq!(world.city_name(normandy, CityKind::Port), "Le Havre");
    let state = world.strategy.as_ref().unwrap();
    assert!(state.cities.is_empty(), "nothing left to remember");
}
#[test]
fn industry_ports_and_ruins_move_people() {
    let (_, mut world) = campaign("FRA");
    let place = "FRA.nord_picardy";
    let pull = |w: &World, kind| -> i32 { w.city_pull(place, kind).iter().map(|(_, v)| v).sum() };
    assert_eq!(pull(&world, CityKind::Main), 0);
    let edit = |w: &mut World, f: &dyn Fn(&mut Province)| {
        let state = w.strategy.as_mut().unwrap();
        f(state.provinces.provinces.get_mut(place).unwrap());
    };
    edit(&mut world, &|p| {
        p.levels[Good::Steel.index()] += 4;
        p.stages[ProvinceWork::Port as usize] = 2;
    });
    let (works, port) = (pull(&world, CityKind::Works), pull(&world, CityKind::Port));
    assert!(
        works > pull(&world, CityKind::Main) && port >= 120,
        "{works} {port}"
    );
    edit(&mut world, &|p| p.mood = 10);
    assert!(pull(&world, CityKind::Works) < works);
}
#[test]
fn cities_grow_slowly_and_a_long_game_stays_valid_and_repeats() {
    let run = || {
        let (content, mut world) = campaign("CHN");
        wait(&content, &mut world, 5 * 365);
        (content, world)
    };
    let (content, world) = run();
    let mut grown = 0;
    let views = world.all_cities(&content);
    for c in &views {
        let percent = c.people * 100 / c.opened().max(1);
        assert!((45..=150).contains(&percent), "{} at {percent}%", c.name);
        grown += i32::from(percent > 100);
    }
    assert!(grown * 2 > views.len() as i32, "{grown} of {}", views.len());
    // Villagers move to town quickly where most people are villagers, slowly elsewhere.
    let start = campaign("CHN").1;
    let rise = |p: &str| {
        let share = |w: &World| w.town_figures(&content, p).share;
        share(&world) - share(&start)
    };
    assert!(rise("ETH") >= 10 && rise("ETH") > 2 * rise("FRA.ile_de_france"));
    // Only what cannot be worked out again is kept.
    let kept = serde_json::to_string(&world.strategy.as_ref().unwrap().cities).unwrap();
    assert!(kept.len() < 90_000, "{} bytes", kept.len());
    let (_, second) = run();
    assert_eq!(
        serde_json::to_string(&world).unwrap(),
        serde_json::to_string(&second).unwrap()
    );
    println!("{grown} of {} grew, {} bytes", views.len(), kept.len());
}
#[test]
fn a_nuclear_strike_ruins_cities_and_they_heal_over_years() {
    let (content, mut world) = campaign("FRA");
    let kind = CityKind::Main;
    let place = "DEU.berlin";
    let before = world.city_people(&content, place, kind);
    let scar = NuclearScar {
        ruin: 80,
        fallout: 0,
    };
    let scars = |w: &mut World, s: Option<NuclearScar>| {
        let n = &mut w.strategy.as_mut().unwrap().nuclear;
        match s {
            Some(s) => n.scars.insert("DEU".into(), s),
            None => n.scars.remove("DEU"),
        };
    };
    scars(&mut world, Some(scar));
    wait(&content, &mut world, 180);
    let ruin = world.city_ruin(place, kind);
    assert!(ruin >= 35, "{ruin}");
    assert!(world.city_people(&content, place, kind) < before * 95 / 100);
    scars(&mut world, None);
    wait(&content, &mut world, 180);
    let healed = world.city_ruin(place, kind);
    assert!(healed < ruin && healed > 0, "{healed}");
}
#[test]
fn a_save_without_cities_still_loads() {
    let (content, world) = campaign("BRA");
    let mut value = serde_json::to_value(&world).unwrap();
    value["strategy"].as_object_mut().unwrap().remove("cities");
    let world: World = serde_json::from_value(value).unwrap();
    world.validate(&content).unwrap();
    assert_eq!(world.city_name("BRA.rio", CityKind::Main), "Rio de Janeiro");
}
#[test]
fn a_new_source_of_town_people_moves_no_city_by_itself() {
    let (content, mut world) = campaign("FRA");
    let place = "FRA.normandy";
    let before = world.city_people(&content, place, CityKind::Main);
    // Growth is told against the first count, whatever that was.
    let now = world.town_figures(&content, place).people;
    let state = world.strategy.as_mut().unwrap();
    state.cities.counted.insert(place.into(), now);
    let after = world.city_people(&content, place, CityKind::Main);
    assert!(
        (after - before).abs() <= before / 50 + 1000,
        "{before} {after}"
    );
    world.validate(&content).unwrap();
}
