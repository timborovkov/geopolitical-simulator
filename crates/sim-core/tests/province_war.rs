//! War by province: axes of advance, occupation, liberation and land at the peace table.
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
fn theatre(order: TheatreOrder) -> Action {
    Action::Strategy {
        action: StrategyAction::Theatre(order),
    }
}
/// A war between two powers that have fallen out, three days old.
fn war(player: &str, target: &str) -> (Content, World, u64) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    for r in &mut state(&mut world).relations {
        if [&r.a, &r.b].contains(&&id(player)) && [&r.a, &r.b].contains(&&id(target)) {
            r.pacts.clear();
            r.opinion = -70;
        }
    }
    let me = state(&mut world).nations.get_mut(&id(player)).unwrap();
    me.influence = INFLUENCE_CAP;
    me.readiness = 80;
    let action = StrategyAction::DeclareWar {
        target: id(target),
        goal: WarGoal::Humiliate,
    };
    world.issue(&content, Action::Strategy { action }).unwrap();
    wait(&content, &mut world, 3);
    let war = st(&world).wars_of(&id(player)).next().unwrap().id;
    (content, world, war)
}
fn wait(content: &Content, world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance(content, DaySpan::new(1)).unwrap();
        world.validate(content).unwrap();
    }
}
fn main_front(world: &World, war: u64) -> Front {
    let front = st(world).theatre.fronts_of(war).next().unwrap().clone();
    assert_ne!(front.kind, FrontKind::Proxy);
    front
}
/// The line moves this far, as if the battles had gone that way.
fn push(content: &Content, world: &mut World, war: u64, progress: i32) {
    let front = main_front(world, war).id;
    let fronts = &mut state(world).theatre.fronts;
    let f = fronts.iter_mut().find(|f| f.id == front).unwrap();
    f.progress = progress;
    wait(content, world, 1);
}
fn held(world: &World, by: &str) -> Vec<String> {
    world
        .occupied_provinces()
        .into_iter()
        .filter(|(_, h)| h == &id(by))
        .map(|(p, _)| p)
        .collect()
}

#[test]
fn every_province_can_be_reached_and_every_power_has_a_seat() {
    for p in province_profiles() {
        let near = province_neighbours(&p.id);
        // A country that is one group of islands has nowhere to march to.
        let alone = is_world_power(&p.country.0)
            && (province_profiles().iter()).all(|o| o.country != p.country || o.id == p.id);
        assert!(alone || !near.is_empty(), "{} is cut off", p.id);
        for n in near {
            assert!(province_neighbours(n).contains(&p.id.as_str()), "{n}");
        }
    }
    let content = Content::grand_strategy_bundled().unwrap();
    for n in &content.strategy.as_ref().unwrap().nations {
        let seat = seat_province(&n.country).unwrap();
        assert!(seat.starts_with(&n.country.0));
    }
    assert_eq!(seat_province(&id("GBR")), Some("GBR.london"));
    assert_eq!(seat_province(&id("RUS")), Some("RUS.moscow"));
    assert_eq!(seat_province(&id("DEU")), Some("DEU.berlin"));
}

#[test]
fn an_army_takes_border_provinces_first_and_follows_its_axis() {
    let (content, mut world, war) = war("RUS", "CHN");
    let front = main_front(&world, war);
    let choices = world.axis_choices(&front, 0);
    assert!(choices.len() >= 3, "{choices:?}");
    let border = |id: &str| {
        province_neighbours(id)
            .iter()
            .any(|n| n.starts_with("RUS."))
    };
    assert!(choices.iter().all(|c| border(&c.province) && !c.freeing));
    assert!(choices.iter().any(|c| !c.reasons.is_empty()));
    let order = |p: &str| TheatreOrder::SetAxis {
        front: front.id,
        province: Some(p.into()),
    };
    // The far west: a desert nobody's staff would choose first.
    let quote = world
        .strategy_quote(
            &content,
            &id("RUS"),
            &StrategyAction::Theatre(order("CHN.xinjiang")),
        )
        .unwrap();
    assert!(
        quote.lines.iter().any(|l| l.contains("Desert")),
        "{quote:?}"
    );
    world
        .issue(&content, theatre(order("CHN.xinjiang")))
        .unwrap();
    let view = world.axis_view(&content, front.id, 0).unwrap();
    assert_eq!(view.province, "CHN.xinjiang");
    assert!(view.ordered);
    push(&content, &mut world, war, 25);
    assert!(held(&world, "RUS").contains(&"CHN.xinjiang".into()));
    let axis = &st(&world).theatre.axes[&front.id];
    assert_eq!(axis.wish[0], None, "an objective taken is done with");
    // An objective behind the lines is worked towards, not jumped to.
    world.issue(&content, theatre(order("CHN.tibet"))).unwrap();
    let next = world.axis_view(&content, front.id, 0).unwrap().province;
    assert!(
        province_neighbours("CHN.tibet").contains(&next.as_str()) || next == "CHN.tibet",
        "{next}"
    );
    for (p, why) in [
        ("RUS.moscow", "already in your hands"),
        ("IND.delhi", "does not belong"),
        ("CHN.xinjiang", "already occupied"),
        ("CHN.nowhere", "Unknown"),
    ] {
        let error = world.issue(&content, theatre(order(p))).unwrap_err();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn hard_country_takes_longer_than_good_roads() {
    let (content, world, war) = war("IND", "CHN");
    let front = main_front(&world, war);
    assert_eq!(front.kind, FrontKind::Land);
    let choices = world.axis_choices(&front, 0);
    let tibet = choices.iter().find(|c| c.province == "CHN.tibet").unwrap();
    assert!(
        tibet
            .reasons
            .iter()
            .any(|(l, v)| l == "Mountains" && *v > 0)
    );
    assert!(
        tibet
            .reasons
            .iter()
            .any(|(l, v)| l == "Bad roads" && *v > 0)
    );
    assert!(tibet.time > 100, "{tibet:?}");
    let back = world.axis_choices(&front, 1);
    assert!(back.iter().all(|c| c.province.starts_with("IND.")));
    assert!(!back.is_empty() && content.strategy.is_some());
}

#[test]
fn occupation_costs_both_sides_and_ends_with_the_war() {
    let (content, mut world, war) = war("RUS", "CHN");
    let idle = |w: &World| {
        let places = st(w).economy.places.iter();
        places.filter(|p| p.land == "CHN" && p.idle > 0).count()
    };
    assert_eq!(idle(&world), 0);
    let free = world.garrison_points(&id("RUS"));
    push(&content, &mut world, war, 60);
    let taken = held(&world, "RUS");
    assert!((3..=9).contains(&taken.len()), "{taken:?}");
    // The economy moves once a week.
    let mut later = world.clone();
    later.advance(&content, DaySpan::new(7)).unwrap();
    let front = held(&later, "RUS").len();
    assert!(front > 0);
    assert_eq!(idle(&later), front, "industry behind the line stands idle");
    assert!(world.garrison_points(&id("RUS")) >= free + taken.len() as i32);
    let source = |w: &World, who: &str, s: &str| {
        st(w).nations[&id(who)]
            .modifiers
            .iter()
            .find(|m| m.source == s)
            .map_or(0, |m| m.amount)
    };
    assert!(source(&world, "CHN", "Provinces under enemy occupation") < 0);
    let calm = st(&world).theatre.ground[&taken[0]].resistance;
    let mood = st(&world).province(&taken[0]).unwrap().mood;
    for h in state(&mut world).theatre.ground.values_mut() {
        h.resistance = h.resistance.min(20);
    }
    push(&content, &mut world, war, 60);
    wait(&content, &mut world, 30);
    if let Some(h) = st(&world).theatre.ground.get(&taken[0]) {
        assert!(h.resistance > 20 || calm < 20);
        assert!(st(&world).province(&taken[0]).unwrap().mood < mood);
    }
    let action = StrategyAction::SeekPeace {
        war,
        terms: PeaceTerms::Concede,
    };
    world.issue(&content, Action::Strategy { action }).unwrap();
    assert!(st(&world).war(war).is_none());
    wait(&content, &mut world, 1);
    assert!(world.occupied_provinces().is_empty(), "everybody goes home");
    assert_eq!(source(&world, "CHN", "Provinces under enemy occupation"), 0);
    assert_eq!(st(&world).province_holder(&taken[0]), Some("CHN"));
}

#[test]
fn a_counter_attack_frees_the_land_before_it_takes_any() {
    let (content, mut world, war) = war("RUS", "CHN");
    push(&content, &mut world, war, 40);
    let taken = held(&world, "RUS");
    assert!(taken.len() >= 2);
    let front = main_front(&world, war).id;
    let view = world.axis_view(&content, front, 1).unwrap();
    assert!(view.freeing && taken.contains(&view.province));
    push(&content, &mut world, war, 5);
    assert!(held(&world, "RUS").len() < taken.len());
    push(&content, &mut world, war, -60);
    assert!(held(&world, "RUS").is_empty());
    let lost = held(&world, "CHN");
    assert!(!lost.is_empty() && lost.iter().all(|p| p.starts_with("RUS.")));
}

#[test]
fn a_landing_begins_on_the_coast_and_the_defender_only_frees() {
    let (content, mut world, war) = war("USA", "IRN");
    let front = main_front(&world, war);
    assert_eq!(front.kind, FrontKind::Landing);
    assert!(
        world
            .axis_choices(&front, 0)
            .iter()
            .all(|c| province_has_coast(&c.province))
    );
    assert!(world.axis_choices(&front, 1).is_empty());
    push(&content, &mut world, war, -70);
    assert!(
        world.occupied_provinces().is_empty(),
        "nobody swims to Ohio"
    );
    push(&content, &mut world, war, 0);
    assert!(!held(&world, "USA").is_empty());
    assert!(!world.axis_choices(&main_front(&world, war), 1).is_empty());
}

/// Win a war far enough to name two provinces at the table.
fn at_the_table() -> (Content, World, u64, String) {
    let (content, mut world, war) = war("RUS", "CHN");
    push(&content, &mut world, war, 45);
    let w = state(&mut world).wars.iter_mut().find(|w| w.id == war);
    w.unwrap().score = 97;
    state(&mut world)
        .nations
        .get_mut(&id("CHN"))
        .unwrap()
        .exhaustion = 95;
    let taken = held(&world, "RUS");
    let province = taken
        .iter()
        .find(|p| {
            world
                .possible_peace_demands(&content, &id("RUS"), &id("CHN"))
                .contains(&Demand::CedeProvince {
                    province: (*p).clone(),
                })
        })
        .unwrap()
        .clone();
    (content, world, war, province)
}

#[test]
fn only_land_that_is_held_can_be_asked_for_and_never_the_capital() {
    let (content, mut world, war, _) = at_the_table();
    let ask = |list: &[&str]| {
        theatre(TheatreOrder::OfferSettlement {
            war,
            demands: list
                .iter()
                .map(|p| Demand::CedeProvince {
                    province: (*p).into(),
                })
                .collect(),
            concessions: vec![],
        })
    };
    let error = world.issue(&content, ask(&["CHN.guangdong"])).unwrap_err();
    assert!(error.contains("do not hold"), "{error}");
    let since = world.day;
    let ground = |by: &str| HeldGround {
        by: id(by),
        war,
        since,
        resistance: 10,
    };
    for p in ["CHN.beijing_hebei", "CHN.shanxi", "CHN.henan", "CHN.anhui"] {
        state(&mut world)
            .theatre
            .ground
            .insert(p.into(), ground("RUS"));
    }
    let error = world
        .issue(&content, ask(&["CHN.beijing_hebei"]))
        .unwrap_err();
    assert!(error.contains("capital"), "{error}");
    let error = world
        .issue(&content, ask(&["CHN.shanxi", "CHN.henan", "CHN.anhui"]))
        .unwrap_err();
    assert!(error.contains("At most 2"), "{error}");
}

#[test]
fn a_ceded_province_brings_industry_anger_infamy_and_a_claim() {
    let (content, mut world, war, province) = at_the_table();
    let levels = st(&world).province(&province).unwrap().levels;
    let before = st(&world).industry.nations[&id("RUS")].levels;
    let infamy = world.infamy(&id("RUS"));
    let demand = Demand::CedeProvince {
        province: province.clone(),
    };
    world
        .issue(
            &content,
            theatre(TheatreOrder::OfferSettlement {
                war,
                demands: vec![demand],
                concessions: vec![],
            }),
        )
        .unwrap();
    world.validate(&content).unwrap();
    assert!(st(&world).war(war).is_none(), "the terms were accepted");
    let s = st(&world);
    assert_eq!(s.province_holder(&province), Some("RUS"));
    let after = s.industry.nations[&id("RUS")].levels;
    for k in 0..GOODS {
        assert_eq!(after[k], (before[k] + levels[k]).min(200));
    }
    assert!(s.province(&province).unwrap().mood <= 40);
    assert!(world.infamy(&id("RUS")) > infamy);
    assert_eq!(s.theatre.claims[&province].by, id("CHN"));
    assert!(
        s.theatre
            .grounds
            .iter()
            .any(|g| g.kind == GroundKind::LostProvince && g.holder == id("CHN"))
    );
    wait(&content, &mut world, 31);
    let sum = |who: &str, s: &str| {
        st(&world).nations[&id(who)]
            .modifiers
            .iter()
            .find(|m| m.source == s)
            .map_or(0, |m| m.amount)
    };
    assert!(sum("CHN", "Lost provinces") <= 0 && sum("RUS", "Provinces won") >= 0);
    // The loser can ask for it back without holding a village of it.
    assert!(
        world
            .possible_peace_demands(&content, &id("CHN"), &id("RUS"))
            .contains(&Demand::CedeProvince {
                province: province.clone()
            })
    );
}

#[test]
fn an_armistice_leaves_the_armies_where_they_stand() {
    let (content, mut world, war) = war("RUS", "CHN");
    push(&content, &mut world, war, 45);
    let taken = held(&world, "RUS");
    let started = world.day.units().saturating_sub(1094);
    let w = state(&mut world).wars.iter_mut().find(|w| w.id == war);
    let w = w.unwrap();
    w.started = CampaignDay::new(started.max(1));
    w.score = 10;
    state(&mut world).wars.retain(|w| w.id == war);
    // The war itself cannot be three years old on day four, so freeze it by hand.
    let day = world.day;
    let s = state(&mut world);
    s.wars.clear();
    s.theatre.fronts.clear();
    s.theatre.rooms.clear();
    s.theatre.causes.clear();
    s.theatre.axes.clear();
    s.theatre.frozen.push(FrozenConflict {
        a: id("RUS"),
        b: id("CHN"),
        since: day,
        score: 10,
    });
    wait(&content, &mut world, 2);
    assert_eq!(held(&world, "RUS"), taken);
    let reasons = world.final_peace_acceptance(&id("RUS"), &id("CHN")).reasons;
    assert!(
        reasons
            .iter()
            .any(|(l, v)| l.starts_with("Giving up") && *v < 0)
    );
}

#[test]
fn partisans_wear_an_occupier_down() {
    let (content, mut world, war) = war("RUS", "CHN");
    push(&content, &mut world, war, 45);
    let front = main_front(&world, war).id;
    let supply = |w: &World| {
        w.front_report(&content, front).unwrap().sides[0]
            .supply_reasons
            .iter()
            .find(|(l, _)| l.starts_with("Partisans"))
            .map_or(0, |(_, v)| *v)
    };
    for h in state(&mut world).theatre.ground.values_mut() {
        h.resistance = 90;
    }
    assert!(supply(&world) <= -8);
    let place = held(&world, "RUS")[0].clone();
    assert!(world.ground_garrison(&place) >= 3);
    assert!(!world.ground_anger_parts(&place).is_empty());
}

#[test]
fn the_computer_names_objectives_and_the_war_replays_exactly() {
    let (content, mut world, war) = war("RUS", "CHN");
    push(&content, &mut world, war, -30);
    let mut named = false;
    for _ in 0..80 {
        world.advance(&content, DaySpan::new(1)).unwrap();
        named |= st(&world)
            .theatre
            .axes
            .values()
            .any(|a| a.wish[1].is_some());
    }
    assert!(named, "the defender picks a prize");
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut copy = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(copy, world);
    world.advance(&content, DaySpan::new(90)).unwrap();
    copy.advance(&content, DaySpan::new(90)).unwrap();
    assert_eq!(copy.hash(), world.hash());
    world.validate(&content).unwrap();
}
