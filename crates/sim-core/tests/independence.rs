//! Movements for self-rule: they come from the people, climb slowly and can be answered.
use sim_core::*;
use std::collections::BTreeSet;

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
fn months(content: &Content, world: &mut World, n: u32) {
    for _ in 0..n {
        world.advance(content, DaySpan::new(30)).unwrap();
        world.validate(content).unwrap();
    }
}
fn find(world: &World, country: &str, people: &str) -> SelfRuleMovement {
    st(world)
        .independence
        .movements
        .iter()
        .find(|m| m.country.0 == country && m.people.id() == people)
        .unwrap_or_else(|| panic!("{people} in {country}"))
        .clone()
}
fn change(world: &mut World, movement: u64, f: impl FnOnce(&mut SelfRuleMovement)) {
    let list = &mut state(world).independence.movements;
    f(list.iter_mut().find(|m| m.id == movement).unwrap());
}
fn issue(content: &Content, world: &mut World, order: SelfRuleOrder) -> Result<(), String> {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let action = StrategyAction::SelfRule(order);
    world.issue(content, Action::Strategy { action })
}
/// Put a demand on the desk as the movement itself would.
fn demand(world: &mut World, movement: u64, aim: SelfRuleAim) {
    let made = world.day;
    change(world, movement, |m| {
        m.demand = Some(SelfRuleDemand {
            aim,
            made,
            expires: CampaignDay::new(made.units() + SELF_RULE_ANSWER),
        });
    });
}

#[test]
fn every_opening_movement_has_a_people_a_home_and_the_support_it_was_given() {
    let (_, world) = new("GBR");
    let powers: Vec<_> = movement_rows()
        .iter()
        .filter(|r| st(&world).nations.contains_key(&id(&r.country)))
        .collect();
    assert_eq!(st(&world).independence.movements.len(), powers.len());
    for r in powers {
        let m = find(&world, &r.country, &r.people);
        let claims = world.self_rule_claims(&m);
        let support = world.self_rule_support(&m);
        println!(
            "{} {:<18} support {support:>3} (asked {:>3}) will {:>3} strength {:>3} {:?}",
            r.country,
            r.people,
            r.support,
            m.will,
            world.self_rule_strength(&m),
            claims
                .iter()
                .map(|c| (c.province.as_str(), c.share, c.support / 10))
                .collect::<Vec<_>>()
        );
        assert!(!claims.is_empty(), "{} {}", r.country, r.people);
        for h in &r.homeland {
            assert!(claims.iter().any(|c| &c.province == h), "{h} not claimed");
        }
        assert!(
            (support - r.support).abs() <= 3,
            "{} {}",
            r.country,
            r.people
        );
        // Equilibrium: nothing drifts while nothing changes.
        for c in &claims {
            let sum: i32 = world
                .self_rule_parts(&m, &c.province)
                .iter()
                .map(|(_, v)| v)
                .sum();
            assert_eq!(sum.clamp(0, 100), c.support / 10, "{}", c.province);
        }
    }
}

#[test]
fn movements_claim_several_provinces_and_dispute_mixed_ones() {
    let (_, world) = new("TUR");
    let kurds = world.self_rule_claims(&find(&world, "TUR", "kurdish"));
    assert!(kurds.len() >= 3, "{kurds:?}");
    assert!(kurds.iter().any(|c| c.standing == ClaimStanding::Core));
    let tatars = world.self_rule_claims(&find(&world, "UKR", "crimean_tatar"));
    assert_eq!(tatars.len(), 1);
    assert_eq!(tatars[0].standing, ClaimStanding::Homeland);
}

#[test]
fn autonomy_calms_and_its_end_is_remembered() {
    let (content, mut world) = new("TUR");
    let m = find(&world, "TUR", "kurdish");
    let own = world.self_rule_provinces(&m);
    let sum = |w: &World, m: &SelfRuleMovement| -> i32 {
        w.self_rule_parts(m, &own[0]).iter().map(|(_, v)| v).sum()
    };
    let before = sum(&world, &m);
    let movement = m.id;
    issue(&content, &mut world, SelfRuleOrder::Autonomy { movement }).unwrap();
    let after = find(&world, "TUR", "kurdish");
    assert_eq!(world.self_rule_status(&after), SelfRuleStatus::Real);
    assert!(
        own.iter()
            .all(|p| st(&world).rebels.home_rule.contains_key(p))
    );
    assert_eq!(sum(&world, &after), before - 18);
    assert!(issue(&content, &mut world, SelfRuleOrder::Autonomy { movement }).is_err());
    issue(&content, &mut world, SelfRuleOrder::Revoke { movement }).unwrap();
    let closed = find(&world, "TUR", "kurdish");
    assert_eq!(world.self_rule_status(&closed), SelfRuleStatus::None);
    assert!(sum(&world, &closed) >= before + 4);
    world.validate(&content).unwrap();
}

#[test]
fn refusals_raise_the_aim_and_a_promise_must_be_kept() {
    let (content, mut world) = new("PAK");
    let m = find(&world, "PAK", "baloch");
    let movement = m.id;
    let refuse = |w: &mut World| {
        demand(w, movement, SelfRuleAim::Autonomy);
        issue(
            &content,
            w,
            SelfRuleOrder::Answer {
                movement,
                answer: SelfRuleAnswer::Refuse,
            },
        )
        .unwrap();
    };
    refuse(&mut world);
    let once = find(&world, "PAK", "baloch");
    assert_eq!((once.aim, once.memory), (m.aim, m.memory + 8));
    refuse(&mut world);
    let twice = find(&world, "PAK", "baloch");
    assert_eq!(twice.aim, SelfRuleAim::Federation);

    let (content, mut world) = new("PAK");
    let promise = SelfRuleOrder::Answer {
        movement,
        answer: SelfRuleAnswer::Promise,
    };
    demand(&mut world, movement, SelfRuleAim::Autonomy);
    issue(&content, &mut world, promise.clone()).unwrap();
    demand(&mut world, movement, SelfRuleAim::Autonomy);
    assert!(issue(&content, &mut world, promise).is_err());
    issue(
        &content,
        &mut world,
        SelfRuleOrder::Answer {
            movement,
            answer: SelfRuleAnswer::Refuse,
        },
    )
    .unwrap();
    assert_eq!(find(&world, "PAK", "baloch").memory, m.memory + 18);
}

#[test]
fn a_demand_left_alone_lapses_as_a_refusal() {
    let (content, mut world) = new("CAN");
    let m = find(&world, "CAN", "inuit");
    demand(&mut world, m.id, SelfRuleAim::Autonomy);
    months(&content, &mut world, 7);
    let after = find(&world, "CAN", "inuit");
    assert_eq!(after.demand, None);
    assert_eq!(after.refusals, 1);
}

#[test]
fn suppression_breaks_an_organisation_and_feeds_its_support() {
    let (content, mut world) = new("PAK");
    let m = find(&world, "PAK", "sindhi");
    let movement = m.id;
    let treat = |policy| SelfRuleOrder::Treat { movement, policy };
    issue(&content, &mut world, treat(SelfRulePolicy::Suppressed)).unwrap();
    let policy = SelfRulePolicy::Lawful;
    assert!(issue(&content, &mut world, treat(policy)).is_err());
    months(&content, &mut world, 24);
    let after = find(&world, "PAK", "sindhi");
    assert!(after.organisation < m.organisation, "{after:?}");
    assert!(after.memory > m.memory);
    assert!(world.self_rule_support(&after) > world.self_rule_support(&m));
    let me = &st(&world).nations[&id("PAK")];
    assert!(me.modifier(EffectKind::Income) < 0);
    // Where the constitution protects parties, nobody can be banned.
    let (content, mut world) = new("GBR");
    let movement = find(&world, "GBR", "scottish").id;
    let order = SelfRuleOrder::Treat {
        movement,
        policy: SelfRulePolicy::Suppressed,
    };
    assert!(issue(&content, &mut world, order).is_err());
}

#[test]
fn nobody_answers_for_another_government() {
    let (content, mut world) = new("GBR");
    let movement = find(&world, "FRA", "corsican").id;
    assert!(issue(&content, &mut world, SelfRuleOrder::Autonomy { movement }).is_err());
    let movement = 999_999;
    assert!(issue(&content, &mut world, SelfRuleOrder::Autonomy { movement }).is_err());
}

#[test]
fn a_people_without_a_movement_founds_one_only_for_reasons() {
    let (content, world) = new("ZAF");
    let peoples = |w: &World| -> BTreeSet<String> {
        let all = &st(w).independence.movements;
        (all.iter().filter(|m| m.country.0 == "ZAF"))
            .map(|m| m.people.id().to_string())
            .collect()
    };
    let opening = peoples(&world);
    let mut calm = world.clone();
    months(&content, &mut calm, 60);
    assert!(peoples(&calm).is_subset(&opening), "{:?}", peoples(&calm));
}

#[test]
fn campaigns_with_movements_replay_and_survive_saving() {
    let (content, mut world) = new("CAN");
    months(&content, &mut world, 14);
    let text = serde_json::to_string(&world).unwrap();
    let back: World = serde_json::from_str(&text).unwrap();
    assert_eq!(back, world);
}

#[test]
fn hard_rulers_do_not_open_up_within_years_and_met_aims_are_kept() {
    let (content, mut world) = new("FIN");
    months(&content, &mut world, 60);
    for (country, people) in [("CHN", "tibetan"), ("IRN", "kurdish"), ("MMR", "karen")] {
        let m = find(&world, country, people);
        assert_ne!(m.policy, SelfRulePolicy::Lawful, "{country} {people}");
    }
    for (country, people) in [("GBR", "welsh"), ("ITA", "german"), ("ZAF", "zulu")] {
        let m = find(&world, country, people);
        assert_eq!(m.aim, movement_row(&m.country, m.people).unwrap().aim);
    }
}

#[test]
fn the_whole_world_opens_with_its_movements() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id("SRB"), 2000).unwrap();
    assert_eq!(
        st(&world).independence.movements.len(),
        movement_rows().len(),
        "every row belongs to a country of the full world"
    );
    for r in movement_rows() {
        let m = find(&world, &r.country, &r.people);
        let claims = world.self_rule_claims(&m);
        let support = world.self_rule_support(&m);
        println!(
            "{} {:<28} support {support:>3} (asked {:>3}) will {:>3} strength {:>3} {:?}",
            r.country,
            m.group(),
            r.support,
            m.will,
            world.self_rule_strength(&m),
            claims
                .iter()
                .map(|c| (c.province.as_str(), c.share))
                .collect::<Vec<_>>()
        );
        for h in &r.homeland {
            assert!(claims.iter().any(|c| &c.province == h), "{h} not claimed");
        }
        assert!(
            (support - r.support).abs() <= 3,
            "{} {}",
            r.country,
            r.people
        );
        if r.region {
            assert_eq!(claims.len(), r.homeland.len(), "{}", m.group());
        }
    }
    // Several peoples can share a movement: nearly everybody in southern Sudan.
    let south = find(&world, "SDN", "dinka");
    assert_eq!(south.group(), "Southern Sudanese");
    assert!(world.self_rule_claims(&south).iter().all(|c| c.share > 800));
    // What a government does not control it cannot ban, close or reform.
    let kosovo = find(&world, "SRB", "albanian");
    let movement = kosovo.id;
    assert_eq!(world.self_rule_status(&kosovo), SelfRuleStatus::Separate);
    for order in [
        SelfRuleOrder::Revoke { movement },
        SelfRuleOrder::Autonomy { movement },
        SelfRuleOrder::Language { movement },
        SelfRuleOrder::Treat {
            movement,
            policy: SelfRulePolicy::Suppressed,
        },
    ] {
        let said = issue(&content, &mut world, order).unwrap_err();
        assert!(said.contains("does not control"), "{said}");
    }
    demand(&mut world, movement, SelfRuleAim::Independence);
    let answer = SelfRuleAnswer::Refuse;
    issue(
        &content,
        &mut world,
        SelfRuleOrder::Answer { movement, answer },
    )
    .unwrap();
    // The rest of a table is no people and founds nothing.
    months(&content, &mut world, 6);
    let all = &st(&world).independence.movements;
    assert!(all.iter().all(|m| !m.people.id().starts_with("other")));
}

#[test]
fn nobody_rises_against_a_government_that_is_not_there() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id("SRB"), 2000).unwrap();
    let beyond = world.provinces_beyond_control(&id("SRB"));
    assert_eq!(beyond.len(), 3, "{beyond:?}");
    let all: Vec<String> = st(&world)
        .provinces_of("SRB")
        .map(|(p, _)| p.to_string())
        .collect();
    for p in all {
        state(&mut world).rebels.anger.insert(p, 90);
    }
    months(&content, &mut world, 3);
    let risings: Vec<_> = st(&world).rebels.against("SRB").collect();
    assert!(!risings.is_empty(), "the rest of the country does rise");
    for r in risings {
        assert!(beyond.iter().all(|p| !r.covers(p)), "{}", r.home);
    }
}
