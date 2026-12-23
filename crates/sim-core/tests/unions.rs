//! Peaceful changes of statehood: the ladder, ways out, unions between powers and
//! federations at work.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    fund(&mut world, player);
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn fund(world: &mut World, code: &str) {
    state(world).nations.get_mut(&id(code)).unwrap().influence = INFLUENCE_CAP;
}
fn act(order: UnionOrder) -> Action {
    Action::Strategy {
        action: StrategyAction::Union(order),
    }
}
fn ok(world: &mut World, content: &Content, order: UnionOrder) {
    world
        .issue(content, act(order.clone()))
        .unwrap_or_else(|e| panic!("{order:?}: {e}"));
    world.validate(content).unwrap();
}
fn no(world: &mut World, content: &Content, order: UnionOrder, reason: &str) {
    let before = world.hash();
    let error = world.issue(content, act(order)).unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
    assert_eq!(world.hash(), before, "a rejected order changes nothing");
}
fn days(world: &mut World, content: &Content, n: u32) {
    let mut left = n;
    while left > 0 {
        let step = left.min(3000);
        world.advance(content, DaySpan::new(step)).unwrap();
        left -= step;
    }
}
fn date_after(world: &World, n: u32) -> CampaignDay {
    CampaignDay::new(world.day.units() + n)
}
fn talks(code: &str, route: VoteRoute, manner: UnionManner) -> UnionOrder {
    UnionOrder::OpenTalks {
        state: code.into(),
        route,
        manner,
    }
}
/// A state that wants nothing more than the next step.
fn court(world: &mut World, code: &str, patron: &str, step: Option<StateStep>, years: u32) {
    let day = world.day;
    let minor = state(world).minors.get_mut(code).unwrap();
    minor.influence = [(id(patron), 90)].into();
    minor.sphere = Some(id(patron));
    minor.stability = 60;
    let since = CampaignDay::new(day.units().saturating_sub(years * 365));
    let bond = StateBond {
        patron: id(patron),
        step,
        since,
        first: Some(since),
        trust: 90,
        support: 80,
        goodwill: 0,
        next_programme: None,
        talks: None,
        next_talks: Some(day),
        bitterness: 0,
        decreed: false,
        home_rule: false,
        independence: 0,
        next_demand: None,
        leaving_vote: None,
    };
    state(world).unions.bonds.insert(code.into(), bond);
}
/// Twelve years pass; whatever other governments planned meanwhile is set aside.
fn grow_old(world: &mut World, content: &Content) {
    days(world, content, 4500);
    let u = &mut state(world).unions;
    u.projects.clear();
    u.federations.clear();
    u.rest.clear();
    let today = world.day;
    state(world).unions.last_ai_project = Some(today);
}
/// Two powers that have been allies for a generation.
fn befriend(world: &mut World, a: &str, b: &str) {
    let s = state(world);
    for r in &mut s.relations {
        if (r.a == id(a) && r.b == id(b)) || (r.a == id(b) && r.b == id(a)) {
            r.opinion = 98;
            r.pacts = vec![Pact::Alliance, Pact::Trade];
        }
    }
    for (x, y) in [(a, b), (b, a)] {
        s.statecraft
            .esteem
            .entry(id(x))
            .or_default()
            .entry(id(y))
            .or_default()
            .trust = 98;
    }
    for c in [a, b] {
        state(world)
            .statecraft
            .infamy
            .get_mut(&id(c))
            .unwrap()
            .level = 0;
        world.countries.get_mut(&id(c)).unwrap().approval = 80;
    }
}
fn found(world: &mut World, content: &Content, members: &[&str], seat: &str) -> u64 {
    let ids: Vec<CountryId> = members.iter().map(|m| id(m)).collect();
    world
        .begin_federation(content, &ids, &[], "Test Union", &id(seat))
        .unwrap();
    world.validate(content).unwrap();
    world.federation_of(&id(seat)).unwrap().id
}
fn federation(world: &mut World, fid: u64) -> &mut Federation {
    state(world)
        .unions
        .federations
        .iter_mut()
        .find(|f| f.id == fid)
        .unwrap()
}
/// All shared powers take effect tomorrow.
fn hurry(world: &mut World, fid: u64) {
    let soon = date_after(world, 1);
    for d in federation(world, fid).powers.values_mut() {
        *d = soon;
    }
}

// ---- The ladder -----------------------------------------------------------------

#[test]
fn opening_ties_are_those_of_january_2000() {
    let (content, world) = campaign("RUS");
    let bond = world.state_bond("BLR").unwrap();
    assert_eq!(bond.patron, id("RUS"));
    assert_eq!(bond.step, Some(StateStep::Associated));
    assert!(world.federations().is_empty());
    assert!(
        world.holder_of("BLR").is_none(),
        "nobody has joined anybody"
    );
    world.validate(&content).unwrap();
}
#[test]
fn a_step_names_the_first_missing_condition() {
    let (content, mut world) = campaign("USA");
    // Canada is close, but no state follows a power without a sphere.
    no(
        &mut world,
        &content,
        talks("CAN", VoteRoute::Referendum, UnionManner::Fair),
        "sphere",
    );
    court(&mut world, "CAN", "USA", Some(StateStep::Associated), 1);
    no(
        &mut world,
        &content,
        talks("CAN", VoteRoute::Referendum, UnionManner::Fair),
        "Years as associated state",
    );
    court(&mut world, "CAN", "USA", Some(StateStep::Associated), 0);
    let conditions = world.state_conditions(&content, &id("USA"), "CAN", StateStep::Protected);
    assert!(conditions.len() >= 7);
    assert!(conditions.iter().any(|c| !c.met()));
    assert!(conditions.iter().all(|c| !c.note.is_empty()));
}
#[test]
fn elected_states_cannot_be_signed_away_by_decree() {
    let (content, mut world) = campaign("USA");
    court(&mut world, "CAN", "USA", None, 0);
    no(
        &mut world,
        &content,
        talks("CAN", VoteRoute::Decree, UnionManner::Fair),
        "decree",
    );
}
#[test]
fn treaties_of_the_time_forbid_two_unions() {
    let (content, mut world) = campaign("DEU");
    court(&mut world, "AUT", "DEU", Some(StateStep::Protected), 0);
    no(
        &mut world,
        &content,
        talks("AUT", VoteRoute::Referendum, UnionManner::Fair),
        "State Treaty",
    );
}
#[test]
fn a_willing_state_climbs_to_union_over_many_years() {
    let (content, mut world) = campaign("IND");
    court(&mut world, "BTN", "IND", None, 0);
    ok(
        &mut world,
        &content,
        talks("BTN", VoteRoute::Referendum, UnionManner::Fair),
    );
    no(
        &mut world,
        &content,
        talks("BTN", VoteRoute::Referendum, UnionManner::Fair),
        "already running",
    );
    let infamy = world.infamy(&id("IND"));
    days(&mut world, &content, 359);
    assert_eq!(
        world.state_bond("BTN").unwrap().step,
        None,
        "not a day early"
    );
    days(&mut world, &content, 2);
    assert_eq!(
        world.state_bond("BTN").unwrap().step,
        Some(StateStep::Associated)
    );
    assert!(
        world.infamy(&id("IND")) <= infamy,
        "nobody fears a customs union"
    );
    // The last leg, straight to the end of the transition.
    court(&mut world, "BTN", "IND", Some(StateStep::Integrating), 0);
    let day = world.day.units();
    let bond = state(&mut world).unions.bonds.get_mut("BTN").unwrap();
    bond.since = CampaignDay::new(day);
    days(&mut world, &content, JOINING_DAYS - 5);
    assert!(world.holder_of("BTN").is_none());
    days(&mut world, &content, 10);
    assert_eq!(world.holder_of("BTN"), Some((id("IND"), true)));
    let holding = &st(&world).theatre.holdings["BTN"];
    assert!(holding.voluntary && holding.garrison_points() == 0);
    world.validate(&content).unwrap();
}
#[test]
fn pressure_and_fraud_cost_more_infamy_but_less_than_conquest() {
    for weight in 1..=10 {
        for step in [StateStep::Protected, StateStep::Integrating] {
            let fair = statehood_infamy(step, weight, UnionManner::Fair, false);
            let hard = statehood_infamy(step, weight, UnionManner::Pressure, false);
            let proven = statehood_infamy(step, weight, UnionManner::Rigged, true);
            assert!(fair > 0 && hard > fair && proven > hard);
            assert!(proven < annexation_infamy(weight));
        }
    }
}
#[test]
fn others_cannot_court_a_protectorate_and_its_patron_defends_it() {
    let (content, mut world) = campaign("CHN");
    court(&mut world, "BLR", "RUS", Some(StateStep::Protected), 0);
    let error = world
        .strategy_quote(
            &content,
            &id("CHN"),
            &StrategyAction::AssignEnvoy {
                target: "BLR".into(),
            },
        )
        .unwrap_err();
    assert!(error.contains("foreign relations"), "{error}");
}
#[test]
fn objections_count_in_the_decision() {
    let (content, mut world) = campaign("USA");
    court(&mut world, "BLR", "RUS", Some(StateStep::Protected), 0);
    let ready = date_after(&world, 700);
    let day = world.day;
    state(&mut world).unions.bonds.get_mut("BLR").unwrap().talks = Some(StateTalks {
        goal: StateStep::Integrating,
        route: VoteRoute::Referendum,
        manner: UnionManner::Fair,
        started: day,
        ready,
        objections: vec![],
    });
    let expected = |w: &World| {
        w.state_vote(
            &content,
            &id("RUS"),
            "BLR",
            VoteRoute::Referendum,
            UnionManner::Fair,
        )
        .expected
    };
    let before = expected(&world);
    let order = UnionOrder::ObjectToTalks {
        state: "BLR".into(),
    };
    let influence = st(&world).nations[&id("USA")].influence;
    ok(&mut world, &content, order.clone());
    assert_eq!(influence - st(&world).nations[&id("USA")].influence, 1500);
    assert_eq!(expected(&world), before - OBJECTION_WEIGHT);
    no(&mut world, &content, order, "already objected");
}

// ---- Ways out -------------------------------------------------------------------

fn unite(world: &mut World, content: &Content, code: &str, patron: &str) {
    court(world, code, patron, Some(StateStep::Integrating), 0);
    let day = world.day.units();
    state(world).unions.bonds.get_mut(code).unwrap().since =
        CampaignDay::new(day.saturating_sub(JOINING_DAYS));
    days(world, content, 1);
}
#[test]
fn independence_can_be_granted_voted_or_softened() {
    let (content, mut world) = campaign("ZAF");
    days(&mut world, &content, 1500);
    unite(&mut world, &content, "LSO", "ZAF");
    assert_eq!(world.holder_of("LSO"), Some((id("ZAF"), true)));
    let wish = world.independence_target(&content, "LSO").0;
    fund(&mut world, "ZAF");
    ok(
        &mut world,
        &content,
        UnionOrder::HomeRule {
            state: "LSO".into(),
        },
    );
    assert!(world.independence_target(&content, "LSO").0 <= (wish - 22).max(0));
    // A people that has had enough votes to leave.
    {
        let b = state(&mut world).unions.bonds.get_mut("LSO").unwrap();
        b.support = 5;
        b.independence = 90;
    }
    ok(
        &mut world,
        &content,
        UnionOrder::LeavingVote {
            state: "LSO".into(),
        },
    );
    days(&mut world, &content, LEAVING_VOTE_DAYS + 1);
    assert!(world.holder_of("LSO").is_none());
    assert!(world.state_bond("LSO").is_none());
    let minor = &st(&world).minors["LSO"];
    assert!(minor.influence[&id("ZAF")] >= 40, "it stays a friend");
}
#[test]
fn a_strong_movement_asks_and_refusal_makes_it_stronger() {
    let (content, mut world) = campaign("ZAF");
    days(&mut world, &content, 1500);
    unite(&mut world, &content, "SWZ", "ZAF");
    {
        let b = state(&mut world).unions.bonds.get_mut("SWZ").unwrap();
        b.support = 5;
        b.independence = 80;
        b.bitterness = 50;
    }
    days(&mut world, &content, 31);
    let matter = st(&world)
        .unions
        .matters
        .iter()
        .find(|m| matches!(&m.kind, UnionMatterKind::Independence { state } if state == "SWZ"))
        .expect("a demand")
        .clone();
    assert!(world.union_choices(&content, &matter).len() >= 4);
    let before = world.state_bond("SWZ").unwrap().independence;
    ok(
        &mut world,
        &content,
        UnionOrder::AnswerUnionMatter {
            matter: matter.id,
            choice: UnionChoice::Refuse,
        },
    );
    assert_eq!(
        world.state_bond("SWZ").unwrap().independence,
        (before + 10).min(100)
    );
    assert!(st(&world).unions.matters.iter().all(|m| m.id != matter.id));
}
#[test]
fn conquered_land_can_be_given_home_rule_or_freedom() {
    let (content, mut world) = campaign("CHN");
    let day = world.day;
    state(&mut world).theatre.holdings.insert(
        "MNG".into(),
        Holding {
            owner: id("CHN"),
            since: day,
            annexed: true,
            garrison: Garrison::Light,
            weight: 2,
            resistance: 40,
            bitterness: 10,
            integrating: false,
            integration: 100,
            recognised: false,
            voluntary: false,
        },
    );
    days(&mut world, &content, 1);
    let hard = world.resistance_target(&content, "MNG").0;
    ok(
        &mut world,
        &content,
        UnionOrder::HomeRule {
            state: "MNG".into(),
        },
    );
    assert!(world.resistance_target(&content, "MNG").0 < hard);
    ok(
        &mut world,
        &content,
        UnionOrder::GrantIndependence {
            state: "MNG".into(),
        },
    );
    assert!(world.holder_of("MNG").is_none());
}

// ---- Unions between powers --------------------------------------------------------

#[test]
fn a_union_of_powers_is_out_of_reach_at_the_start() {
    let (content, mut world) = campaign("FRA");
    for form in UnionForm::ALL {
        let terms = UnionTerms::draft(*form, &id("FRA"), "Rhine Union");
        let before = world.hash();
        assert!(
            world
                .issue(
                    &content,
                    act(UnionOrder::ProposeUnion {
                        partners: vec![id("DEU")],
                        terms,
                    }),
                )
                .is_err(),
            "{form:?}"
        );
        assert_eq!(world.hash(), before);
    }
}
#[test]
fn a_ratified_treaty_founds_a_union_and_takes_years() {
    let (content, mut world) = campaign("FRA");
    grow_old(&mut world, &content);
    befriend(&mut world, "DEU", "FRA");
    fund(&mut world, "FRA");
    let terms = UnionTerms::draft(UnionForm::Federation, &id("FRA"), "Rhine Union");
    let order = UnionOrder::ProposeUnion {
        partners: vec![id("DEU")],
        terms,
    };
    ok(&mut world, &content, order.clone());
    no(&mut world, &content, order, "still being negotiated");
    let project = st(&world).unions.projects[0].clone();
    assert_eq!(project.stage, ProjectStage::Talks);
    fund(&mut world, "FRA");
    ok(
        &mut world,
        &content,
        UnionOrder::CampaignForUnion {
            project: project.id,
        },
    );
    ok(
        &mut world,
        &content,
        UnionOrder::ChooseRoute {
            project: project.id,
            route: VoteRoute::Referendum,
        },
    );
    no(
        &mut world,
        &content,
        UnionOrder::ChooseRoute {
            project: project.id,
            route: VoteRoute::Decree,
        },
        "decree",
    );
    for _ in 0..24 {
        befriend(&mut world, "DEU", "FRA");
        days(&mut world, &content, 30);
    }
    assert_eq!(st(&world).unions.projects[0].stage, ProjectStage::Ratifying);
    for m in state(&mut world).unions.projects[0].members.values_mut() {
        m.support = 95;
        m.campaign = CAMPAIGN_CAP;
        m.route = VoteRoute::Referendum;
    }
    for _ in 0..6 {
        befriend(&mut world, "DEU", "FRA");
        days(&mut world, &content, 30);
    }
    days(&mut world, &content, 2);
    let f = world.federation_of(&id("DEU")).expect("a union");
    assert_eq!(f.title, "Rhine Union");
    assert!(!f.speaks_as_one(world.day), "powers move step by step");
    world.validate(&content).unwrap();
}
#[test]
fn a_failed_vote_ends_the_plan_for_years() {
    let (content, mut world) = campaign("FRA");
    grow_old(&mut world, &content);
    befriend(&mut world, "DEU", "FRA");
    fund(&mut world, "FRA");
    let order = UnionOrder::ProposeUnion {
        partners: vec![id("DEU")],
        terms: UnionTerms::draft(UnionForm::Political, &id("FRA"), "Rhine Union"),
    };
    ok(&mut world, &content, order.clone());
    let end = date_after(&world, 1);
    let p = &mut state(&mut world).unions.projects[0];
    p.stage = ProjectStage::Ratifying;
    p.ends = end;
    for m in p.members.values_mut() {
        m.support = 2;
        m.route = VoteRoute::Referendum;
    }
    days(&mut world, &content, 2);
    assert!(world.federation_of(&id("FRA")).is_none());
    befriend(&mut world, "DEU", "FRA");
    fund(&mut world, "FRA");
    no(&mut world, &content, order, "closed");
}
#[test]
fn begin_federation_checks_its_members() {
    let (content, mut world) = campaign("FRA");
    let eu = [id("DEU"), id("FRA"), id("GBR")];
    let err = |w: &mut World, m: &[CountryId], s: &[&str], seat: &str| {
        let small: Vec<String> = s.iter().map(ToString::to_string).collect();
        let before = w.hash();
        let e = w
            .begin_federation(&content, m, &small, "European Federation", &id(seat))
            .unwrap_err();
        assert_eq!(w.hash(), before);
        e
    };
    err(&mut world, &eu, &[], "USA");
    err(&mut world, &[id("FRA")], &[], "FRA");
    err(&mut world, &[id("FRA"), id("XXX")], &[], "FRA");
    err(&mut world, &eu, &["XXX"], "FRA");
    err(&mut world, &eu, &["BEL", "BEL"], "FRA");
    world
        .begin_federation(
            &content,
            &eu,
            &["BEL".into(), "NLD".into()],
            "European Federation",
            &id("DEU"),
        )
        .unwrap();
    world.validate(&content).unwrap();
    assert_eq!(world.federation_of(&id("GBR")).unwrap().size(), 5);
    assert_eq!(world.federation_of_small("BEL").unwrap().leader, id("DEU"));
    err(&mut world, &eu, &[], "FRA");
}
#[test]
fn members_share_wars_votes_and_pacts() {
    let (content, mut world) = campaign("FRA");
    let fid = found(&mut world, &content, &["DEU", "FRA"], "DEU");
    hurry(&mut world, fid);
    days(&mut world, &content, 2);
    assert_eq!(world.speaks_for(&id("FRA")), id("DEU"));
    // France no longer runs a foreign policy of its own.
    let error = world
        .strategy_quote(
            &content,
            &id("FRA"),
            &StrategyAction::ProposePact {
                target: id("BRA"),
                pact: Pact::Alliance,
            },
        )
        .unwrap_err();
    assert!(error.contains("Foreign policy belongs"), "{error}");
    let error = world
        .strategy_quote(
            &content,
            &id("DEU"),
            &StrategyAction::Denounce { target: id("FRA") },
        )
        .unwrap_err();
    assert!(error.contains("Leave it first"), "{error}");
    let motion = Motion::Condemn { target: id("IRN") };
    let own = world.council_stance(&content, &motion, None, "DEU").score();
    let theirs = world.council_stance(&content, &motion, None, "FRA").score();
    assert_eq!(own, theirs);
    // An attack on one brings in the other.
    let war = 9_000;
    let day = world.day;
    let s = state(&mut world);
    s.next_id = s.next_id.max(war + 1);
    s.wars.push(War {
        id: war,
        attacker: id("IRN"),
        defender: id("DEU"),
        attackers: vec![id("IRN")],
        defenders: vec![id("DEU")],
        goal: WarGoal::Humiliate,
        started: day,
        score: 0,
        battles: vec![],
        attacker_losses: 0,
        defender_losses: 0,
        offensives: vec![],
    });
    days(&mut world, &content, 1);
    assert!(st(&world).war(war).unwrap().defenders.contains(&id("FRA")));
}
#[test]
fn the_council_votes_and_leaders_change() {
    let (content, mut world) = campaign("FRA");
    let fid = found(&mut world, &content, &["DEU", "FRA", "GBR"], "DEU");
    days(&mut world, &content, MOTION_REST + 1);
    fund(&mut world, "FRA");
    ok(
        &mut world,
        &content,
        UnionOrder::FederalMotion {
            motion: FederalMotion::Budget(100),
        },
    );
    no(
        &mut world,
        &content,
        UnionOrder::FederalMotion {
            motion: FederalMotion::Dissolve,
        },
        "already debates",
    );
    let f = world.federation(fid).unwrap();
    let weights: i32 = world.federal_weights(&content, f).values().sum();
    assert!((990..=1000).contains(&weights));
    days(&mut world, &content, MOTION_DAYS + 1);
    assert!(world.federation(fid).unwrap().vote.is_none());
    // The seat leads first; then the governments choose.
    let soon = date_after(&world, 30);
    federation(&mut world, fid).term_until = Some(soon);
    federation(&mut world, fid)
        .members
        .get_mut(&id("FRA"))
        .unwrap()
        .campaign = LEADERSHIP_CAP;
    world.countries.get_mut(&id("FRA")).unwrap().approval = 100;
    days(&mut world, &content, 31);
    let f = world.federation(fid).unwrap();
    assert_eq!(f.elections.len(), 1);
    assert_eq!(f.leader, f.elections[0].winner);
    assert_eq!(f.members[&id("FRA")].campaign, 0, "a campaign is spent");
}
#[test]
fn a_member_leaves_in_peace_when_the_treaty_allows_it() {
    let (content, mut world) = campaign("FRA");
    let fid = found(&mut world, &content, &["DEU", "FRA", "GBR"], "DEU");
    fund(&mut world, "FRA");
    ok(&mut world, &content, UnionOrder::LeaveUnion);
    no(&mut world, &content, UnionOrder::LeaveUnion, "You leave on");
    days(&mut world, &content, EXIT_DAYS + 1);
    assert!(world.federation_of(&id("FRA")).is_none());
    assert_eq!(world.federation(fid).unwrap().members.len(), 2);
    assert!(
        st(&world).nations[&id("FRA")]
            .modifiers
            .iter()
            .all(|m| m.source != "Union of states"),
        "its share of the union ends"
    );
}
#[test]
fn leaving_against_the_treaty_means_war() {
    let (content, mut world) = campaign("DEU");
    let fid = found(&mut world, &content, &["DEU", "FRA", "GBR"], "DEU");
    federation(&mut world, fid).exit_right = false;
    federation(&mut world, fid)
        .members
        .get_mut(&id("FRA"))
        .unwrap()
        .discontent = 100;
    // Months pass until the government in Paris has had enough.
    let mut asked = None;
    for _ in 0..60 {
        federation(&mut world, fid)
            .members
            .get_mut(&id("FRA"))
            .unwrap()
            .discontent = 100;
        days(&mut world, &content, 30);
        asked = st(&world)
            .unions
            .matters
            .iter()
            .find(|m| matches!(m.kind, UnionMatterKind::Secession { .. }))
            .cloned();
        if asked.is_some() {
            break;
        }
    }
    let matter = asked.expect("a demand to leave");
    federation(&mut world, fid).cohesion = 0;
    let f = world.federation(fid).unwrap();
    assert!(world.breakaway_chance(&content, f, &id("FRA")) > 50);
    ok(
        &mut world,
        &content,
        UnionOrder::AnswerUnionMatter {
            matter: matter.id,
            choice: UnionChoice::Refuse,
        },
    );
    if world.federation_of(&id("FRA")).is_none() {
        assert!(st(&world).at_war(&id("DEU"), &id("FRA")));
        assert_eq!(st(&world).unions.breakaways.len(), 1);
    }
    days(&mut world, &content, 400);
    world.validate(&content).unwrap();
}
#[test]
fn a_merger_joins_armies_and_keeps_every_country_on_record() {
    let (content, mut world) = campaign("FRA");
    let fid = found(&mut world, &content, &["DEU", "FRA"], "DEU");
    let total = |w: &World| {
        [id("DEU"), id("FRA")]
            .iter()
            .map(|c| st(w).nations[c].total_force())
            .sum::<i32>()
    };
    let soon = date_after(&world, 1);
    federation(&mut world, fid).merges = Some(soon);
    let before = total(&world);
    days(&mut world, &content, 2);
    assert!(world.constituent_state(&id("FRA")));
    assert_eq!(st(&world).nations[&id("FRA")].total_force(), 0);
    assert!((total(&world) - before).abs() <= 4);
    assert_eq!(world.countries.len(), content.countries.len());
    let ranking = world.power_ranking(&content);
    assert_eq!(ranking.len(), content.countries.len());
    let error = world
        .strategy_quote(
            &content,
            &id("FRA"),
            &StrategyAction::Recruit {
                branch: Branch::Army,
            },
        )
        .unwrap_err();
    assert!(error.contains("one army"), "{error}");
    days(&mut world, &content, 1200);
    world.validate(&content).unwrap();
    // Play goes on: the junior state can still leave with what it brought.
    federation(&mut world, fid).exit_right = true;
    fund(&mut world, "FRA");
    if st(&world).wars.is_empty() && world.federation_of(&id("FRA")).is_some() {
        ok(&mut world, &content, UnionOrder::LeaveUnion);
        days(&mut world, &content, EXIT_DAYS + 1);
        assert!(st(&world).nations[&id("FRA")].total_force() > 0);
    }
}

// ---- Saves and long runs -------------------------------------------------------------

#[test]
fn unions_survive_a_save_and_replay_exactly() {
    let run = || {
        let (content, mut world) = campaign("FRA");
        let fid = found(&mut world, &content, &["DEU", "FRA", "GBR"], "FRA");
        hurry(&mut world, fid);
        days(&mut world, &content, 400);
        (content, world)
    };
    let (content, mut a) = run();
    let (_, b) = run();
    assert_eq!(a.hash(), b.hash());
    let text = serde_json::to_string(&a).unwrap();
    let mut c: World = serde_json::from_str(&text).unwrap();
    assert_eq!(a.hash(), c.hash());
    days(&mut a, &content, 200);
    days(&mut c, &content, 200);
    assert_eq!(a.hash(), c.hash());
    a.validate(&content).unwrap();
}
#[test]
fn governments_court_old_friends_with_the_same_orders() {
    let (content, mut world) = campaign("GBR");
    let friends = [
        ("BTN", "IND"),
        ("NPL", "IND"),
        ("BLR", "RUS"),
        ("ARM", "RUS"),
        ("KAZ", "RUS"),
        ("LSO", "ZAF"),
        ("SWZ", "ZAF"),
        ("NAM", "ZAF"),
        ("SEN", "FRA"),
        ("GAB", "FRA"),
        ("CIV", "FRA"),
    ];
    let asked = |w: &World| {
        friends
            .iter()
            .find(|(c, _)| {
                st(w)
                    .unions
                    .bonds
                    .get(*c)
                    .is_some_and(|b| b.talks.is_some())
            })
            .copied()
    };
    let mut months = 0;
    while asked(&world).is_none() {
        months += 1;
        assert!(months <= 120, "nobody ever asks");
        for (code, patron) in friends {
            court(&mut world, code, patron, Some(StateStep::Associated), 6);
            fund(&mut world, patron);
        }
        days(&mut world, &content, 30);
    }
    let (code, patron) = asked(&world).unwrap();
    let bond = &st(&world).unions.bonds[code];
    assert_eq!(bond.patron, id(patron));
    assert_eq!(bond.talks.as_ref().unwrap().goal, StateStep::Protected);
    world.validate(&content).unwrap();
}
#[test]
fn twelve_unattended_years_stay_calm_and_valid() {
    let (content, mut world) = campaign("CUB");
    for _ in 0..12 {
        days(&mut world, &content, 360);
        world.validate(&content).unwrap();
    }
    let u = &st(&world).unions;
    assert!(u.federations.len() <= 1, "no wave of unions");
    let joined = u
        .bonds
        .values()
        .filter(|b| b.step >= Some(StateStep::Integrating))
        .count();
    assert!(joined <= 1, "no wave of annexation by treaty");
    assert!(
        u.records.len() <= 14,
        "statehood changes too often: {:?}",
        u.records
    );
}
