//! Rebellions and civil wars: slow to begin, announced, answerable, and with an ending.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn new(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
/// The same without the wars of the first day, which `independence.rs` covers: here every
/// uprising is placed by hand or grows from nothing.
fn peaceful(player: &str) -> (Content, World) {
    let (content, mut world) = new(player);
    let rebels = &mut state(&mut world).rebels;
    rebels.risings.clear();
    rebels.anger.clear();
    (content, world)
}
fn months(content: &Content, world: &mut World, n: u32) {
    for _ in 0..n {
        world.advance(content, DaySpan::new(30)).unwrap();
        world.validate(content).unwrap();
    }
}
fn issue(content: &Content, world: &mut World, order: RebelOrder) -> Result<(), String> {
    rich(world);
    let action = StrategyAction::Rebellion(order);
    world.issue(content, Action::Strategy { action })
}
fn rich(world: &mut World) {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
/// An uprising placed by hand at any point of its course.
fn rising(
    world: &mut World,
    home: &str,
    cause: RebelCause,
    stage: RebelStage,
    strength: i32,
) -> u64 {
    let day = world.day;
    let country = st(world).province_holder(home).unwrap().to_string();
    let s = state(world);
    let id = s.next_id;
    s.next_id += 1;
    let mut held = std::collections::BTreeMap::new();
    if stage >= RebelStage::Rebellion {
        held.insert(home.to_string(), 100);
    }
    s.rebels.risings.push(RebelRising {
        id,
        country,
        home: home.into(),
        cause,
        movement: None,
        stage,
        began: day,
        stage_since: day,
        strength,
        trend: 0,
        held,
        backers: Default::default(),
        stance: RebelStance::Local,
        talks: None,
        next_talks: None,
        reform: None,
        amnesty: None,
    });
    if province_profile(home).is_some() {
        s.rebels.anger.insert(home.into(), 70);
    }
    id
}
fn get(world: &World, id: u64) -> &RebelRising {
    st(world).rebels.rising(id).unwrap()
}
fn keep(world: &mut World, id: u64, strength: i32) {
    let r = state(world).rebels.risings.iter_mut();
    let r = r.into_iter().find(|r| r.id == id).unwrap();
    r.strength = strength;
}
fn source(world: &World, who: &str, name: &str, kind: EffectKind) -> i32 {
    st(world).nations[&id(who)]
        .modifiers
        .iter()
        .find(|m| m.source == name && m.kind == kind)
        .map_or(0, |m| m.amount)
}

#[test]
fn anger_takes_years_and_warns_before_anyone_shoots() {
    let (content, mut world) = peaceful("RUS");
    let home = "RUS.north_caucasus";
    assert!(!world.province_anger_parts(home).is_empty());
    let mut seen = vec![];
    for _ in 0..90 {
        // A country in deep trouble, held there by hand.
        for (key, p) in &mut state(&mut world).provinces.provinces {
            if key == home {
                p.mood = 5;
            }
        }
        months(&content, &mut world, 1);
        if let Some(r) = st(&world).rebels.rising_in(home)
            && seen.last().is_none_or(|(s, _)| *s != r.stage)
        {
            seen.push((r.stage, world.day.units()));
        }
    }
    assert_eq!(seen[0].0, RebelStage::Discontent, "{seen:?}");
    assert!(seen[0].1 > 365, "it takes more than a year to be heard");
    let protest = seen.iter().find(|s| s.0 == RebelStage::Protest).unwrap();
    assert!(protest.1 >= seen[0].1 + 180);
    if let Some(bands) = seen.iter().find(|s| s.0 == RebelStage::Bands) {
        assert!(bands.1 >= protest.1 + 360);
    }
    let news = |text: &str| world.events.iter().any(|e| e.text.contains(text));
    assert!(news("Discontent in") || seen.len() > 1);
}

#[test]
fn content_countries_never_see_a_rising() {
    // Every country in the list has a government at work; an idle player's would not count.
    let (content, mut world) = new("SAU");
    months(&content, &mut world, 60);
    for quiet in ["JPN", "DEU", "FRA", "USA"] {
        assert!(
            st(&world).rebels.against(quiet).next().is_none(),
            "{quiet} has an uprising"
        );
    }
}

#[test]
fn the_army_beats_rebels_and_talks_end_in_home_rule() {
    let (content, mut world) = peaceful("IND");
    let home = "IND.kashmir";
    let r = rising(
        &mut world,
        home,
        RebelCause::OwnCountry,
        RebelStage::Rebellion,
        40,
    );
    let free = world.garrison_points(&id("IND"));
    issue(
        &content,
        &mut world,
        RebelOrder::Handle {
            rising: r,
            stance: RebelStance::Army,
        },
    )
    .unwrap();
    assert!(
        world.garrison_points(&id("IND")) > free,
        "it ties troops down"
    );
    let army: i32 = world
        .rebel_balance(get(&world, r))
        .iter()
        .map(|x| x.1)
        .sum();
    months(&content, &mut world, 6);
    assert!(st(&world).rebels.rising(r).is_none_or(|x| x.strength < 40));
    assert!(army < 0);
    if st(&world).rebels.rising(r).is_some() {
        assert!(source(&world, "IND", "Armed uprising", EffectKind::Income) < 0);
        keep(&mut world, r, 1);
        months(&content, &mut world, 3);
    }
    let last = st(&world).rebels.records.last().unwrap();
    assert_eq!(last.ending, RebelEnding::Defeated);
    assert_eq!(
        source(&world, "IND", "Armed uprising", EffectKind::Income),
        0
    );

    let (content, mut world) = peaceful("IND");
    let r = rising(
        &mut world,
        home,
        RebelCause::OwnCountry,
        RebelStage::Bands,
        20,
    );
    state(&mut world)
        .politics
        .countries
        .get_mut(&id("IND"))
        .unwrap()
        .legitimacy = 60;
    assert!(world.rebel_talks(get(&world, r)).accepted());
    issue(&content, &mut world, RebelOrder::Talk { rising: r }).unwrap();
    assert!(issue(&content, &mut world, RebelOrder::Talk { rising: r }).is_err());
    months(&content, &mut world, 6);
    let s = &st(&world).rebels;
    assert!(s.rising(r).is_none());
    assert!(s.home_rule.contains_key(home));
    assert_eq!(s.records.last().unwrap().ending, RebelEnding::Settled);
    assert!(
        world
            .province_anger_parts(home)
            .iter()
            .any(|(l, v)| l == "Home rule" && *v < 0)
    );
    months(&content, &mut world, 1);
    assert!(
        source(
            &world,
            "IND",
            "Provinces with home rule",
            EffectKind::Income
        ) < 0
    );
}

#[test]
fn land_in_rebel_hands_earns_nothing_and_neighbours_join_a_civil_war() {
    let (content, mut world) = peaceful("RUS");
    let home = "RUS.volga";
    let home = if province_profile(home).is_some() {
        home.to_string()
    } else {
        st(&world)
            .provinces_of("RUS")
            .map(|(p, _)| p.to_string())
            .find(|p| Some(p.as_str()) != seat_province(&id("RUS")) && p.contains("ural"))
            .unwrap()
    };
    let idle = |w: &World| {
        let mut all = st(w).economy.places.iter();
        all.find(|p| p.id == home).unwrap().idle
    };
    let calm = idle(&world);
    let r = rising(
        &mut world,
        &home,
        RebelCause::Power,
        RebelStage::Rebellion,
        60,
    );
    let mut later = world.clone();
    later.advance(&content, DaySpan::new(7)).unwrap();
    assert!(idle(&later) > calm, "buildings stand still in rebel hands");
    assert!(world.rebel_provinces().contains_key(&home));
    let all: Vec<String> = st(&world)
        .provinces_of("RUS")
        .map(|(p, _)| p.to_string())
        .collect();
    // A long war spreads over years.
    for _ in 0..60 {
        if (st(&world).rebels.rising(r)).is_some_and(|x| x.held.len() >= 3) {
            break;
        }
        for p in &all {
            state(&mut world).rebels.anger.insert(p.clone(), 80);
        }
        if st(&world).rebels.rising(r).is_some() {
            keep(&mut world, r, 65);
        }
        months(&content, &mut world, 1);
    }
    let x = get(&world, r);
    assert_eq!(x.stage, RebelStage::CivilWar);
    assert!(x.held.len() >= 3, "{:?}", x.held);
    assert!(x.held.len() * 2 <= all.len() + 1);
    assert!(!x.held.contains_key(seat_province(&id("RUS")).unwrap()));
    assert!(world.rising_name(&content, x).starts_with("Civil war in"));
}

#[test]
fn rebels_can_take_the_capital_through_the_ordinary_change_of_regime() {
    let (content, mut world) = peaceful("GBR");
    let home = st(&world)
        .provinces_of("MMR")
        .map(|(p, _)| p.to_string())
        .find(|p| Some(p.as_str()) != seat_province(&id("MMR")))
        .unwrap();
    let r = rising(
        &mut world,
        &home,
        RebelCause::Power,
        RebelStage::CivilWar,
        95,
    );
    for _ in 0..80 {
        if st(&world).rebels.rising(r).is_none() {
            break;
        }
        // Only the outcome of the long fight is of interest here.
        let day = world.day.units().saturating_sub(900);
        let x = state(&mut world)
            .rebels
            .risings
            .iter_mut()
            .find(|x| x.id == r);
        let x = x.unwrap();
        (x.strength, x.talks, x.stage) = (95, None, RebelStage::CivilWar);
        x.stage_since = CampaignDay::new(day);
        months(&content, &mut world, 1);
    }
    let last = st(&world).rebels.records.last().unwrap();
    assert_eq!(last.ending, RebelEnding::Takeover);
    let polity = &st(&world).politics.countries[&id("MMR")];
    assert!(polity.transition.is_some() || polity.rest_until > world.day);
    months(&content, &mut world, 24);
}

#[test]
fn a_province_can_break_away_and_the_books_still_balance() {
    let (content, mut world) = peaceful("IND");
    let home = "IND.northeast";
    let r = rising(
        &mut world,
        home,
        RebelCause::OwnCountry,
        RebelStage::Rebellion,
        90,
    );
    for _ in 0..200 {
        if st(&world).rebels.rising(r).is_none() {
            break;
        }
        let day = world.day.units().saturating_sub(1000);
        let x = state(&mut world)
            .rebels
            .risings
            .iter_mut()
            .find(|x| x.id == r);
        let x = x.unwrap();
        x.strength = 90;
        x.stage_since = CampaignDay::new(day);
        months(&content, &mut world, 1);
    }
    assert_eq!(st(&world).province_holder(home), Some(home));
    assert_eq!(
        st(&world).rebels.records.last().unwrap().ending,
        RebelEnding::Breakaway
    );
    assert!(!st(&world).rebels.free[home].recognised);
    // Building in it, and naming it, must work like anywhere else.
    assert!(!world.province_name(&content, home).is_empty());
    let build = StrategyAction::Province(ProvinceOrder::Improve {
        province: home.into(),
        work: ProvinceWork::Rail,
    });
    assert!(world.strategy_quote(&content, &id("IND"), &build).is_err());
    for work in ProvinceWork::ALL {
        for terms in ProvinceTerms::ALL {
            let offer = StrategyAction::Province(ProvinceOrder::Offer {
                province: home.into(),
                work: *work,
                terms: *terms,
            });
            let _ = world.strategy_quote(&content, &id("IND"), &offer);
        }
    }
    let recognise = RebelOrder::Recognise {
        province: home.into(),
    };
    issue(&content, &mut world, recognise.clone()).unwrap();
    assert!(st(&world).rebels.free[home].recognised);
    assert!(issue(&content, &mut world, recognise).is_err());
    months(&content, &mut world, 36);
}

#[test]
fn a_ceded_province_may_go_home() {
    let (content, mut world) = peaceful("GBR");
    let home = "CHN.jilin_heilongjiang";
    world.transfer_province(home, "RUS").unwrap();
    let r = rising(
        &mut world,
        home,
        RebelCause::OldFlag,
        RebelStage::Rebellion,
        90,
    );
    assert!(
        world
            .province_anger_parts(home)
            .iter()
            .any(|(l, _)| l == "Under a new flag")
    );
    for _ in 0..200 {
        if st(&world).rebels.rising(r).is_none() {
            break;
        }
        let day = world.day.units().saturating_sub(1000);
        let x = state(&mut world)
            .rebels
            .risings
            .iter_mut()
            .find(|x| x.id == r);
        let x = x.unwrap();
        (x.strength, x.talks) = (90, None);
        x.stage_since = CampaignDay::new(day);
        months(&content, &mut world, 1);
    }
    assert_eq!(st(&world).province_holder(home), Some("CHN"));
}

#[test]
fn powers_back_a_side_and_pay_when_found_out() {
    let (content, mut world) = peaceful("GBR");
    let r = rising(
        &mut world,
        "IRN.kurdistan",
        RebelCause::OwnCountry,
        RebelStage::Rebellion,
        45,
    );
    let back = |side| RebelOrder::Back { rising: r, side };
    let error = issue(&content, &mut world, back(RebelSide::Rebels)).unwrap_err();
    assert!(error.contains("spy network"), "{error}");
    let day = world.day;
    let nets = &mut state(&mut world).statecraft.networks;
    nets.retain(|n| !(n.owner == id("GBR") && n.target == id("IRN")));
    nets.push(SpyNetwork {
        owner: id("GBR"),
        target: id("IRN"),
        strength: 40,
        since: day,
    });
    let plain: i32 = world
        .rebel_balance(get(&world, r))
        .iter()
        .map(|x| x.1)
        .sum();
    issue(&content, &mut world, back(RebelSide::Rebels)).unwrap();
    assert!(issue(&content, &mut world, back(RebelSide::Government)).is_err());
    let helped: i32 = world
        .rebel_balance(get(&world, r))
        .iter()
        .map(|x| x.1)
        .sum();
    assert_eq!(helped, plain + 2);
    let infamy = world.infamy(&id("GBR"));
    let mut caught = false;
    for _ in 0..90 {
        if st(&world).rebels.rising(r).is_none() {
            break;
        }
        keep(&mut world, r, 45);
        world.advance(&content, DaySpan::new(30)).unwrap();
        let known = |x: &RebelRising| x.backers.get(&id("GBR")).is_some_and(|b| b.known);
        if st(&world).rebels.rising(r).is_some_and(known) {
            caught = true;
            assert!(world.infamy(&id("GBR")) > infamy);
            assert!(
                st(&world)
                    .theatre
                    .grounds
                    .iter()
                    .any(|g| g.holder == id("IRN") && g.against == id("GBR"))
            );
            break;
        }
    }
    assert!(caught, "secret help stayed secret for years");
}

#[test]
fn a_smaller_state_has_two_sides_powers_can_back() {
    let (content, mut world) = peaceful("USA");
    let code = st(&world)
        .minors
        .iter()
        .find(|(_, m)| {
            m.stability < 45
                && m.sphere.is_none()
                && m.influence.get(&id("USA")).is_some_and(|v| *v >= 15)
        })
        .map(|(c, _)| c.clone())
        .unwrap();
    let r = rising(
        &mut world,
        &code,
        RebelCause::Power,
        RebelStage::CivilWar,
        90,
    );
    let order = RebelOrder::Back {
        rising: r,
        side: RebelSide::Rebels,
    };
    issue(&content, &mut world, order).unwrap();
    let share = st(&world).minors[&code].influence[&id("USA")];
    for _ in 0..120 {
        if st(&world).rebels.rising(r).is_none() {
            break;
        }
        let day = world.day.units().saturating_sub(700);
        let x = state(&mut world)
            .rebels
            .risings
            .iter_mut()
            .find(|x| x.id == r);
        let x = x.unwrap();
        x.strength = 95;
        x.stage_since = CampaignDay::new(day);
        months(&content, &mut world, 1);
    }
    assert_eq!(
        st(&world).rebels.records.last().unwrap().ending,
        RebelEnding::Takeover
    );
    assert!(st(&world).minors[&code].influence[&id("USA")] > share);
}

#[test]
fn uprisings_are_saved_and_replayed_exactly() {
    let (content, mut world) = new("GBR");
    rising(
        &mut world,
        "MMR.shan",
        RebelCause::OwnCountry,
        RebelStage::Rebellion,
        50,
    );
    rising(
        &mut world,
        "RUS.north_caucasus",
        RebelCause::OwnCountry,
        RebelStage::Bands,
        25,
    );
    months(&content, &mut world, 3);
    let text = serde_json::to_string(&world).unwrap();
    let mut copy: World = serde_json::from_str(&text).unwrap();
    assert_eq!(copy.hash(), world.hash());
    months(&content, &mut world, 9);
    months(&content, &mut copy, 9);
    assert_eq!(copy.hash(), world.hash());
}

#[test]
fn a_civil_war_lasts_years_unless_the_state_falls_apart() {
    let (content, mut world) = peaceful("GBR");
    let home = st(&world)
        .provinces_of("MMR")
        .map(|(p, _)| p.to_string())
        .find(|p| Some(p.as_str()) != seat_province(&id("MMR")))
        .unwrap();
    let r = rising(
        &mut world,
        &home,
        RebelCause::Power,
        RebelStage::Rebellion,
        45,
    );
    let mut fallen = world.clone();
    let polity = state(&mut fallen).politics.countries.get_mut(&id("MMR"));
    polity.unwrap().legitimacy = 5;
    state(&mut fallen).rebels.anger.insert(home.clone(), 90);
    assert!(world.long_war(get(&world, r)));
    assert!(!fallen.long_war(get(&fallen, r)));
    for _ in 0..3 {
        months(&content, &mut world, 1);
        let now = get(&world, r).strength;
        assert!((42..=48).contains(&now), "{now}");
    }
    months(&content, &mut fallen, 1);
    let now = get(&fallen, r).strength;
    assert!((now - 45).abs() >= 2, "{now}");
}
