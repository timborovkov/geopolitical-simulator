//! South Korea and Canada as full powers: the Korean dispute with both parties at the
//! table, war over provinces across the armistice line, and an appointed Senate.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    let me = state(&mut world).nations.get_mut(&id(player)).unwrap();
    me.influence = INFLUENCE_CAP;
    me.readiness = 80;
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn step(action: FlashpointMove) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::Flashpoint {
        flashpoint: FlashpointId::Korea,
        action,
    })
}
fn wait(content: &Content, world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance(content, DaySpan::new(1)).unwrap();
        world.validate(content).unwrap();
    }
}

#[test]
fn seoul_is_a_party_to_the_korean_dispute() {
    let (content, mut world) = campaign("KOR");
    let korea = FlashpointId::Korea.info();
    let seat = |code: &str| korea.stake(&id(code)).map(|s| (s.side, s.weight));
    assert_eq!(seat("KOR"), Some((Some(0), 3)));
    assert_eq!(seat("PRK"), Some((Some(1), 3)));
    assert_eq!(seat("USA").unwrap().0, Some(0));
    assert!(korea.covers("KOR"));
    // Each party appears once, and the heat follows how the two Koreas get on.
    let times = |code: &str| (world.stakes(korea).iter().filter(|s| s.power == code)).count();
    assert!(times("KOR") == 1 && times("PRK") == 1);
    let bad_blood = |w: &World| {
        let s = &w.strategy.as_ref().unwrap().statecraft;
        let f = s.flashpoint(FlashpointId::Korea).unwrap();
        let parts = w.flashpoint_parts(&content, f);
        assert!(parts.iter().all(|(label, _)| !label.contains("KOR")));
        parts.iter().map(|p| p.1).sum::<i32>()
    };
    let before = bad_blood(&world);
    for r in &mut state(&mut world).relations {
        r.opinion = r.opinion.max(20);
    }
    assert!(bad_blood(&world) < before);

    // A party cannot send neutral observers or arm the other side, but has a claim.
    let try_it = |w: &World, m| w.strategy_quote(&content, &id("KOR"), &step(m));
    let refused = try_it(&world, FlashpointMove::SendObservers).unwrap_err();
    assert!(refused.contains("from a party"), "{refused}");
    let refused = try_it(&world, FlashpointMove::Arm { side: 1 }).unwrap_err();
    assert!(refused.contains("other side"), "{refused}");
    try_it(&world, FlashpointMove::Mediate).unwrap();
    let claim = step(FlashpointMove::PressClaim);
    world
        .issue(&content, Action::Strategy { action: claim })
        .unwrap();
    let s = world.strategy.as_ref().unwrap();
    assert!(s.opinion(&id("PRK"), &id("KOR")) < 20);
    wait(&content, &mut world, 40);
}

#[test]
fn arming_or_warning_for_seoul_promises_no_share_in_it() {
    let (content, world) = campaign("USA");
    let quote = world
        .strategy_quote(&content, &id("USA"), &step(FlashpointMove::Arm { side: 0 }))
        .unwrap();
    assert!(
        quote.lines.iter().all(|l| !l.contains("share in")),
        "{:?}",
        quote.lines
    );
    assert!(
        quote
            .lines
            .contains(&"+6 opinion with South Korea".to_string()),
        "{:?}",
        quote.lines
    );
    // Seoul can draw the line in front of its own door.
    let (content, world) = campaign("KOR");
    let deter = step(FlashpointMove::Deter { side: 0 });
    world.strategy_quote(&content, &id("KOR"), &deter).unwrap();
}

#[test]
fn shots_on_the_peninsula_are_fired_by_the_two_koreas() {
    let (content, mut world) = campaign("KOR");
    for r in &mut state(&mut world).relations {
        if r.a == id("KOR") && r.b == id("PRK") {
            r.opinion = -80;
        }
    }
    let risk = world.clash_risk(&content, &id("KOR"), &id("PRK"));
    let named = |what: &str| risk.iter().any(|(label, v)| label == what && *v > 0);
    assert!(
        named("A shared border") && named("Korean Peninsula"),
        "{risk:?}"
    );
}

/// The border is held by both sides' own provinces, so the line can move either way.
#[test]
fn war_crosses_the_armistice_line_by_province() {
    for (attacker, defender, first, onward) in [
        ("PRK", "KOR", ["KOR.gangwon", "KOR.gyeonggi"], "KOR.seoul"),
        (
            "KOR",
            "PRK",
            ["PRK.kangwon", "PRK.north_hwanghae"],
            "PRK.pyongyang",
        ),
    ] {
        let (content, mut world) = campaign(attacker);
        // Without allies the two armies meet alone.
        for r in &mut state(&mut world).relations {
            if [&r.a, &r.b].contains(&&id("KOR")) || [&r.a, &r.b].contains(&&id("PRK")) {
                r.pacts.retain(|p| *p == Pact::Sanctions);
                if r.a == id("KOR") && r.b == id("PRK") {
                    r.opinion = -80;
                }
            }
        }
        let action = StrategyAction::DeclareWar {
            target: id(defender),
            goal: WarGoal::Humiliate,
        };
        world.issue(&content, Action::Strategy { action }).unwrap();
        wait(&content, &mut world, 3);
        let s = world.strategy.as_ref().unwrap();
        let war = s.wars_of(&id(attacker)).next().unwrap().id;
        let front = s.theatre.fronts_of(war).next().unwrap().clone();
        assert_eq!(front.name, "The armistice line");
        let choices: Vec<String> = world
            .axis_choices(&front, 0)
            .into_iter()
            .map(|c| c.province)
            .collect();
        for p in first {
            assert!(choices.contains(&p.to_string()), "{attacker}: {choices:?}");
        }
        assert!(!choices.contains(&onward.to_string()), "{choices:?}");
        // The line moves as if the battles had gone the attacker's way.
        let fronts = &mut state(&mut world).theatre.fronts;
        fronts
            .iter_mut()
            .find(|f| f.id == front.id)
            .unwrap()
            .progress = 45;
        wait(&content, &mut world, 1);
        let held = world.occupied_provinces();
        assert!(!held.is_empty(), "{attacker} holds nothing");
        for (province, by) in &held {
            assert!(
                by == &id(attacker) && province.starts_with(defender),
                "{held:?}"
            );
        }
        assert!(held.keys().any(|p| first.contains(&p.as_str())), "{held:?}");
        wait(&content, &mut world, 20);
    }
}

#[test]
fn canada_votes_for_the_commons_and_appoints_the_senate() {
    let (content, world) = campaign("CAN");
    let p = world.politics_of(&id("CAN")).unwrap();
    assert_eq!(p.regime, Regime::Parliamentary);
    let house = |kind| p.chambers.iter().find(|c| c.kind == kind).unwrap();
    assert_eq!(house(ChamberKind::Lower).seats, 301);
    let senate = house(ChamberKind::Upper);
    assert_eq!((senate.seats, senate.power), (105, ChamberPower::Delay));
    let calendar = &world.elections_of(&id("CAN")).unwrap().calendar;
    assert!(calendar.iter().any(|c| c.office == ElectedOffice::Lower));
    assert!(calendar.iter().all(|c| c.office != ElectedOffice::Upper));
    // The Bloc wins seats in Quebec and nowhere else.
    let regions = world.vote_regions(&id("CAN"));
    for (i, r) in regions.iter().enumerate() {
        let votes = world.regional_vote(&id("CAN"), i);
        let all: i64 = votes.iter().map(|v| v.1).sum();
        let bloc = votes.iter().find(|v| v.0.0 == "CAN:bq").unwrap().1;
        if r.name == "Quebec" {
            assert!(bloc * 100 / all >= 30, "{votes:?}");
            assert!(votes.iter().all(|v| v.1 <= bloc), "{votes:?}");
        } else {
            assert!(bloc * 100 / all <= 3, "{}: {votes:?}", r.name);
        }
    }
    let seats = world.projected_seats(&id("CAN"));
    assert!(seats.iter().any(|b| b.party.0 == "CAN:bq" && b.seats >= 20));
    assert_eq!(seats[0].party.0, "CAN:liberal");
    world.validate(&content).unwrap();
}

#[test]
fn seoul_opens_under_the_names_of_the_first_of_january() {
    let (content, world) = campaign("KOR");
    let me = content.country(&id("KOR")).unwrap();
    let party = me.parties.iter().find(|p| p.id.0 == "KOR:ncnp").unwrap();
    assert_eq!(party.name, "National Congress for New Politics");
    let p = world.politics_of(&id("KOR")).unwrap();
    assert_eq!(p.regime, Regime::Presidential);
    assert_eq!(p.chambers.len(), 1);
    // The North has no embassy in Seoul, and the alliance stands.
    assert_eq!(world.ties(&id("KOR"), &id("PRK")), Ties::Severed);
    let s = world.strategy.as_ref().unwrap();
    assert!(s.has_pact(&id("KOR"), &id("USA"), Pact::Alliance));
}
