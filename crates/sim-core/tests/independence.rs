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
        m.temper = SelfRuleTemper::Bargaining;
        m.leads_until = CampaignDay::new(100_000);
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

/// A movement for independence that is refused, at the given support.
fn refused(world: &mut World, country: &str, people: &str, support: i32) -> SelfRuleMovement {
    let m = find(world, country, people);
    change(world, m.id, |m| {
        m.aim = SelfRuleAim::Independence;
        m.organisation = 90;
        m.refusals = 1;
        m.temper = SelfRuleTemper::Bargaining;
        m.leads_until = CampaignDay::new(100_000);
        m.will += 40;
        m.support.values_mut().for_each(|v| *v = support * 10);
    });
    find(world, country, people)
}
fn allow_leaving(world: &mut World, country: &str) {
    let p = state(world).charters.countries.get_mut(&id(country));
    p.unwrap()
        .provisions
        .insert(Article::Secession, Provision::SecessionByVote);
}

#[test]
fn an_agreed_vote_is_held_and_its_result_counts() {
    for (support, leaves) in [(85, true), (20, false)] {
        let (content, mut world) = new("GBR");
        allow_leaving(&mut world, "GBR");
        let m = refused(&mut world, "GBR", "scottish", support);
        let movement = m.id;
        demand(&mut world, movement, SelfRuleAim::Independence);
        let answer = SelfRuleAnswer::Grant;
        issue(
            &content,
            &mut world,
            SelfRuleOrder::Answer { movement, answer },
        )
        .unwrap();
        assert!(find(&world, "GBR", "scottish").vote.unwrap().agreed);
        let soon = CampaignDay::new(world.day.units() + 15);
        change(&mut world, movement, |m| {
            m.vote.as_mut().unwrap().day = soon;
            m.support.values_mut().for_each(|v| *v = support * 10);
        });
        months(&content, &mut world, 1);
        let m = find(&world, "GBR", "scottish");
        let result = m.result.clone().expect("the vote was held");
        assert_eq!(result.won(), leaves, "{result:?}");
        assert_eq!(m.self_rule == SelfRuleStatus::Separate, leaves);
        assert_eq!(
            world.provinces_beyond_control(&id("GBR")).is_empty(),
            !leaves
        );
        if !leaves {
            assert_eq!(m.aim, SelfRuleAim::Autonomy);
        }
    }
}

#[test]
fn a_constitution_that_forbids_leaving_binds_the_government() {
    let (content, mut world) = new("GBR");
    let movement = refused(&mut world, "GBR", "scottish", 60).id;
    let p = state(&mut world).charters.countries.get_mut(&id("GBR"));
    p.unwrap()
        .provisions
        .insert(Article::Secession, Provision::SecessionBarred);
    demand(&mut world, movement, SelfRuleAim::Independence);
    let answer = SelfRuleAnswer::Grant;
    let no = issue(
        &content,
        &mut world,
        SelfRuleOrder::Answer { movement, answer },
    );
    assert!(no.unwrap_err().contains("Leaving the state"));
}

#[test]
fn a_vote_without_agreement_draws_its_own_side_and_counts_for_less() {
    let (_, mut world) = new("GBR");
    let m = refused(&mut world, "GBR", "scottish", 45);
    let (own, agreed) = (
        world.vote_count(&m, false, 0),
        world.vote_count(&m, true, 0),
    );
    assert!(own.all.yes > agreed.all.yes, "{own:?} {agreed:?}");
    assert!(own.all.turnout < agreed.all.turnout);
    let weak = refused(&mut world, "GBR", "scottish", 15);
    let weak = world.vote_count(&weak, false, 0);
    assert!(
        !weak.won() && weak.all.turnout < OWN_VOTE_TURNOUT * 10,
        "{weak:?}"
    );
}

#[test]
fn a_declaration_can_be_accepted_put_down_or_outlasted() {
    let start = || {
        let (content, mut world) = new("GBR");
        let movement = refused(&mut world, "GBR", "scottish", 80).id;
        let day = world.day;
        change(&mut world, movement, |m| m.declared = Some(day));
        (content, world, movement)
    };
    let (content, mut world, movement) = start();
    issue(&content, &mut world, SelfRuleOrder::LetGo { movement }).unwrap();
    let m = find(&world, "GBR", "scottish");
    assert!(m.parted.unwrap().agreed);

    let (content, mut world, movement) = start();
    issue(&content, &mut world, SelfRuleOrder::Suspend { movement }).unwrap();
    let m = find(&world, "GBR", "scottish");
    assert_eq!(world.self_rule_status(&m), SelfRuleStatus::None);
    assert!(m.memory >= 25 && m.declared.is_none());
    assert!(world.lawful_way_closed(&m));
    world.validate(&content).unwrap();

    let (content, mut world, movement) = start();
    months(&content, &mut world, DECLARED_WAIT / 30 + 1);
    let m = st(&world).independence.movement(movement).unwrap();
    assert!(!m.parted.as_ref().unwrap().agreed);
}

#[test]
fn help_from_abroad_costs_opinion_and_helps_the_movement() {
    let (content, mut world) = new("FRA");
    let movement = find(&world, "RUS", "tatar").id;
    let before = st(&world).opinion(&id("FRA"), &id("RUS"));
    let voice = SelfRuleHelp::Voice;
    let order = SelfRuleOrder::Befriend {
        movement,
        help: voice,
    };
    issue(&content, &mut world, order.clone()).unwrap();
    assert!(issue(&content, &mut world, order).is_err(), "only once");
    assert!(st(&world).opinion(&id("FRA"), &id("RUS")) < before);
    let m = find(&world, "RUS", "tatar");
    let place = m.homeland()[0].clone();
    let voices = |w: &World| {
        w.self_rule_parts(&find(w, "RUS", "tatar"), &place)
            .iter()
            .any(|(l, v)| l.contains("speak up") && *v > 0)
    };
    assert!(voices(&world));
    issue(&content, &mut world, SelfRuleOrder::Unfriend { movement }).unwrap();
    assert!(!voices(&world));
    // Money needs people on the ground.
    let help = SelfRuleHelp::Money;
    let no = issue(
        &content,
        &mut world,
        SelfRuleOrder::Befriend { movement, help },
    );
    assert!(no.unwrap_err().contains("spy network"));
}

#[test]
fn wars_of_the_first_day_belong_to_movements_and_the_ceasefires_hold() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, id("SRB"), 2000).unwrap();
    let rebels = &st(&world).rebels;
    let wars = movement_rows().iter().filter(|r| r.war.is_some()).count();
    // The others are fought for the government of a whole country.
    let (peoples, rest): (Vec<_>, Vec<_>) =
        (rebels.risings.iter()).partition(|r| r.movement.is_some());
    assert_eq!(peoples.len(), wars);
    assert!(rest.iter().all(|r| r.cause == RebelCause::Power));
    for r in peoples {
        let m = st(&world).independence.movement(r.movement.unwrap());
        assert_eq!(m.unwrap().country.0, r.country);
        assert!(r.armed());
    }
    for quiet in ["ESP", "GBR", "FRA", "SEN", "PNG", "MAR", "SRB"] {
        assert_eq!(rebels.against(quiet).count(), 0, "{quiet}");
    }
    world.validate(&content).unwrap();
}

#[test]
fn a_won_war_parts_the_whole_area_and_a_lost_one_leaves_wrongs() {
    let (content, mut world) = new("TUR");
    let m = find(&world, "TUR", "kurdish");
    let day = world.day;
    let places: Vec<String> = m.homeland().to_vec();
    let s = state(&mut world);
    let rising = s.next_id;
    s.next_id += 1;
    s.rebels.risings.push(RebelRising {
        id: rising,
        country: "TUR".into(),
        home: places[0].clone(),
        cause: RebelCause::OwnCountry,
        movement: Some(m.id),
        stage: RebelStage::CivilWar,
        began: day,
        stage_since: day,
        strength: 90,
        trend: 0,
        held: places.iter().map(|p| (p.clone(), 100)).collect(),
        backers: Default::default(),
        stance: RebelStance::Local,
        talks: None,
        next_talks: None,
        reform: None,
        amnesty: None,
    });
    let mut lost = world.clone();
    let press = |w: &mut World, strength| {
        let r = state(w).rebels.risings.iter_mut();
        if let Some(r) = r.into_iter().find(|r| r.id == rising) {
            r.strength = strength;
        }
    };
    for _ in 0..90 {
        press(&mut world, 95);
        months(&content, &mut world, 1);
        if find(&world, "TUR", "kurdish").parted.is_some() {
            break;
        }
    }
    let won = find(&world, "TUR", "kurdish");
    assert_eq!(won.self_rule, SelfRuleStatus::Separate);
    let area: BTreeSet<&String> = won.area.iter().collect();
    assert_eq!(
        area,
        places.iter().collect(),
        "one area, not three small states"
    );
    assert!(st(&world).rebels.free.is_empty());
    assert_eq!(st(&world).rebels.against("TUR").count(), 0);

    change(&mut lost, m.id, |m| {
        m.support.values_mut().for_each(|v| *v = 0)
    });
    // Without support the last fighters give up, though not from one month to the next.
    for _ in 0..24 {
        press(&mut lost, 1);
        months(&content, &mut lost, 1);
        if st(&lost).rebels.against("TUR").count() == 0 {
            break;
        }
    }
    let after = find(&lost, "TUR", "kurdish");
    assert!(after.memory > m.memory && after.organisation < m.organisation);
    assert_eq!(st(&lost).rebels.against("TUR").count(), 0);
}

#[test]
fn leaders_and_governments_differ_between_seeds_but_a_clear_policy_weighs_more() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut tempers = BTreeSet::new();
    let mut views = BTreeSet::new();
    for seed in 0..12 {
        let world = World::new(&content, id("FRA"), seed).unwrap();
        let again = World::new(&content, id("FRA"), seed).unwrap();
        let m = find(&world, "GBR", "scottish");
        assert_eq!(
            m,
            find(&again, "GBR", "scottish"),
            "the same seed, the same leaders"
        );
        tempers.insert(m.temper);
        let line = world.self_rule_line(&content, &id("GBR"));
        assert!(line.iter().all(|(_, v)| *v != 0));
        views.insert(line.iter().map(|(_, v)| v).sum::<i32>());
        // The figures of the first day are facts and judgements, not dice.
        let row = movement_row(&m.country, m.people).unwrap();
        assert_eq!(
            (m.aim, m.organisation, m.tide),
            (row.aim, row.organisation, 0)
        );
    }
    assert!(
        tempers.len() >= 2 && views.len() >= 6,
        "{tempers:?} {views:?}"
    );
    // Rights and a parliament are worth more than the best tide of opinion.
    let world = World::new(&content, id("TUR"), 2000).unwrap();
    let mut m = find(&world, "TUR", "kurdish");
    let place = m.homeland()[0].clone();
    let sum = |m: &SelfRuleMovement| -> i32 {
        world
            .self_rule_parts(m, &place)
            .iter()
            .map(|(_, v)| v)
            .sum()
    };
    let before = sum(&m);
    m.language = LanguageStatus::Official;
    m.self_rule = SelfRuleStatus::Real;
    m.policy = SelfRulePolicy::Lawful;
    m.tide = SELF_RULE_TIDE;
    assert!(sum(&m) < before - 10, "{} {before}", sum(&m));
}

#[test]
fn a_rising_against_the_government_is_not_led_by_those_who_want_to_leave() {
    let (content, mut world) = new("GBR");
    let scots = find(&world, "GBR", "scottish");
    change(&mut world, scots.id, |m| m.aim = SelfRuleAim::Independence);
    let anger = &mut state(&mut world).rebels.anger;
    for p in ["GBR.north_east", "GBR.london", "GBR.yorkshire"] {
        anger.insert(p.into(), 60);
    }
    anger.insert("GBR.scotland".into(), 90);
    let home = (0..2).find_map(|_| {
        months(&content, &mut world, 1);
        (st(&world).rebels.against("GBR"))
            .find(|r| r.cause == RebelCause::Power)
            .map(|r| r.home.clone())
    });
    assert!(home.is_some_and(|p| p != "GBR.scotland"));
}

#[test]
fn wars_of_the_first_day_move_over_years_and_divide_nobody_at_once() {
    let content = Content::grand_strategy_world().unwrap();
    for seed in [2000, 7] {
        let mut world = World::new(&content, id("CHE"), seed).unwrap();
        // Struggles for a government of a whole country follow their own pace.
        let peoples = |w: &World| -> Vec<_> {
            let all = st(w).rebels.risings.iter();
            all.filter(|r| r.movement.is_some()).cloned().collect()
        };
        let mut last = peoples(&world);
        assert!(last.len() >= 10);
        for r in &last {
            assert!(world.rising_since(r).is_some_and(|y| y < 2000));
        }
        for month in 1..=6 {
            months(&content, &mut world, 1);
            for now in &peoples(&world) {
                let Some(old) = last.iter().find(|r| r.id == now.id) else {
                    continue;
                };
                // A month of fighting, and at most an amnesty beside it.
                assert!((now.strength - old.strength).abs() <= 3, "{}", now.home);
                for (place, share) in &now.held {
                    let was = old.held.get(place).copied().unwrap_or(0);
                    assert!((share - was).abs() <= 5, "{place} in month {month}");
                }
                if old.stage == RebelStage::Rebellion {
                    assert_ne!(now.stage, RebelStage::CivilWar, "{}", now.home);
                }
            }
            last = peoples(&world);
        }
        assert!(st(&world).rebels.free.is_empty());
        for code in ["LKA", "SDN"] {
            assert!(st(&world).rebels.against(code).any(|r| r.armed()), "{code}");
        }
    }
}

#[test]
fn a_peace_with_strong_fighters_promises_a_vote_and_talks_can_fail() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, id("CHE"), 2000).unwrap();
    let rising = |w: &World| {
        st(w)
            .rebels
            .against("SDN")
            .find(|r| r.strength >= 45)
            .cloned()
    };
    let south = rising(&world).unwrap();
    assert!(world.peace_with_vote(&south));
    let chance = world.talks_chance(&south);
    assert!((10..=85).contains(&chance), "{chance}");
    let wrongs = find(&world, "SDN", "dinka").memory;
    let (mut signed, mut failed) = (0, 0);
    for seed in 0..12 {
        let mut w = World::new(&content, id("CHE"), seed).unwrap();
        let soon = CampaignDay::new(29);
        let r = state(&mut w).rebels.risings.iter_mut();
        r.into_iter().find(|r| r.id == south.id).unwrap().talks = Some(soon);
        months(&content, &mut w, 1);
        let m = find(&w, "SDN", "dinka");
        match rising(&w) {
            Some(r) => {
                failed += 1;
                assert!(r.talks.is_none() && r.next_talks.is_some());
                assert!(m.vote.is_none());
                assert!(m.memory > wrongs, "{} after {wrongs}", m.memory);
            }
            None => {
                signed += 1;
                assert!(m.vote.is_some_and(|v| v.agreed));
                assert_eq!(m.aim, SelfRuleAim::Independence);
            }
        }
    }
    assert!(signed > 0 && failed > 0, "{signed} signed, {failed} failed");
}
