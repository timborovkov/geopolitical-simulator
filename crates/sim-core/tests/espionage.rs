//! The secret service: orders, knowledge, operations, home security and the AI.
use IntelligenceOrder as I;
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    rich(&mut world);
    (content, world)
}
fn rich(world: &mut World) {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn esp(world: &World) -> &EspionageState {
    &world.strategy.as_ref().unwrap().statecraft.espionage
}
fn esp_mut(world: &mut World) -> &mut EspionageState {
    &mut state(world).statecraft.espionage
}
fn act(o: I) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::Intelligence(o))
}
fn quote(world: &World, content: &Content, o: I) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, &act(o))
}
/// Issue an order and check that it charges what the quote said.
fn ok(world: &mut World, content: &Content, o: I) -> Quote {
    let me = world.player.clone();
    let q = quote(world, content, o.clone()).unwrap_or_else(|e| panic!("{o:?}: {e}"));
    let before = world.strategy.as_ref().unwrap().nations[&me].influence;
    let cash = world.countries[&me].accounts.treasury.0;
    let action = act(o.clone());
    world.issue(content, Action::Strategy { action }).unwrap();
    let after = world.strategy.as_ref().unwrap().nations[&me].influence;
    assert_eq!(before - after, q.influence * 100, "{o:?}");
    let left = world.countries[&me].accounts.treasury.0;
    assert_eq!(cash - left, q.cash.0, "{o:?}");
    world.validate(content).unwrap();
    q
}
fn no(world: &mut World, content: &Content, o: I, reason: &str) {
    let before = world.hash();
    let error = world
        .issue(content, Action::Strategy { action: act(o) })
        .unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
    assert_eq!(world.hash(), before, "a rejected order changes nothing");
}
fn advance(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}
fn network(world: &mut World, owner: &str, target: &str, strength: i32) {
    let day = world.day;
    let list = &mut state(world).statecraft.networks;
    list.retain(|n| !(n.owner == id(owner) && n.target == id(target)));
    list.push(SpyNetwork {
        owner: id(owner),
        target: id(target),
        strength,
        since: day,
    });
    list.sort_by(|a, b| (&a.owner, &a.target).cmp(&(&b.owner, &b.target)));
}
fn operation(world: &mut World, owner: &str, target: &str, kind: OperationKind, odds: (i32, i32)) {
    let (day, me) = (world.day, id(owner));
    state(world).statecraft.operations.push(SpyOperation {
        owner: me,
        target: id(target),
        kind,
        started: day,
        ready: CampaignDay::new(day.units() + 1),
        chance: odds.0,
        exposure: odds.1,
    });
}
fn asset(world: &mut World, kind: AssetKind, owner: &str, target: &str) {
    let day = world.day;
    let s = state(world);
    let number = s.next_id;
    s.next_id += 1;
    s.statecraft.espionage.assets.push(Asset {
        id: number,
        kind,
        owner: id(owner),
        target: id(target),
        since: day,
        until: CampaignDay::new(day.units() + 700),
    });
}
fn free_officer(world: &World) -> u64 {
    let me = &world.player;
    let mut mine = esp(world).officers.iter();
    mine.find(|o| &o.owner == me && o.free(world.day))
        .unwrap()
        .id
}
fn heard(world: &World, who: &str, text: &str) -> bool {
    let mut events = world.events.iter();
    events.any(|e| e.country == id(who) && e.text.contains(text))
}

#[test]
fn every_power_opens_with_a_service_and_invented_people() {
    let (content, world) = campaign("FRA");
    world.validate(&content).unwrap();
    let e = esp(&world);
    assert_eq!(e.services.len(), world.countries.len());
    for (code, s) in &e.services {
        assert!(!s.chief.name.is_empty(), "{code:?}");
        assert!(s.levels.iter().all(|l| (0..=100).contains(l)));
        assert!(!world.service_title(&content, code).is_empty());
        assert!(!world.service_oversight(&content, code).is_empty());
    }
    let numbers: std::collections::BTreeSet<u64> = e.officers.iter().map(|o| o.id).collect();
    assert_eq!(
        numbers.len(),
        e.officers.len(),
        "officers have their own numbers"
    );
    // Oversight follows the regime.
    let open = world.service_oversight(&content, &id("FRA"));
    let closed = world.service_oversight(&content, &id("CHN"));
    assert_ne!(open, closed);
}

#[test]
fn leading_the_service_costs_what_it_says() {
    let (content, mut world) = campaign("GBR");
    let me = id("GBR");
    ok(&mut world, &content, I::SetBudget { level: 3 });
    no(&mut world, &content, I::SetBudget { level: 3 }, "already");
    no(&mut world, &content, I::SetBudget { level: 9 }, "");
    ok(
        &mut world,
        &content,
        I::SetFocus {
            branch: ServiceBranch::Signals,
        },
    );
    ok(
        &mut world,
        &content,
        I::SetPowers {
            powers: ServicePowers::Wide,
        },
    );
    ok(
        &mut world,
        &content,
        I::Protect {
            programme: Some(Programme::Laboratories),
        },
    );
    let before = world.branch_level(&me, ServiceBranch::Signals);
    let chief = world.service(&me).unwrap().chief.name.clone();
    let next = world.chief_candidates(&me)[0].clone();
    ok(
        &mut world,
        &content,
        I::ReplaceChief {
            quality: next.quality,
        },
    );
    assert_ne!(world.service(&me).unwrap().chief.name, chief);
    // Money and attention train a branch over the years.
    advance(&mut world, &content, 720);
    assert!(world.branch_level(&me, ServiceBranch::Signals) > before);
    round_trip(&world, &content);
}

/// War forecasts used to print the exact strength of a foreign army.
#[test]
fn a_foreign_army_is_judged_and_never_counted() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 5).unwrap();
    let (me, them) = (id("GBR"), id("IRN"));
    let judge = |w: &World, reader: &CountryId, who: &CountryId, contact| {
        w.judged_strength(reader, who, &[], 1000, contact)
    };
    let own = judge(&world, &me, &me, false);
    assert_eq!((own.low, own.high, own.believed), (1000, 1000, 1000));
    let far = judge(&world, &me, &them, false);
    assert!(far.low < far.believed && far.believed < far.high, "{far:?}");
    assert!(far.text().contains(" to "));
    // Contact at the front narrows the range.
    let near = judge(&world, &me, &them, true);
    assert!(
        near.high - near.low < far.high - far.low,
        "{near:?} {far:?}"
    );
    // Asking again brings no better guess, and services can be badly wrong, both ways.
    assert_eq!(far, judge(&world, &me, &them, false));
    let mut errors = vec![];
    for seed in 0..40 {
        let w = World::new(&content, me.clone(), seed).unwrap();
        errors.push(judge(&w, &them, &me, false).believed - 1000);
    }
    assert!(errors.iter().any(|e| *e > 100), "{errors:?}");
    assert!(errors.iter().any(|e| *e < -100), "{errors:?}");
    // The forecast itself shows the enemy as a range and the own side as it is.
    let f = world.war_forecast(&content, &me, &them).unwrap();
    assert!(f.defender.low < f.defender.high);
}

#[test]
fn estimates_are_ranges_that_narrow_with_coverage() {
    let (content, mut world) = campaign("FRA");
    let (me, them) = (id("FRA"), id("RUS"));
    network(&mut world, "FRA", "RUS", 5);
    state(&mut world).statecraft.networks.clear();
    advance(&mut world, &content, 31);
    let poor = world.estimate(&them, Subject::Army).unwrap();
    let low = world.coverage(&me, &them);
    network(&mut world, "FRA", "RUS", 95);
    asset(&mut world, AssetKind::Tap, "FRA", "RUS");
    asset(&mut world, AssetKind::Insider, "FRA", "RUS");
    assert!(world.coverage(&me, &them) > low + 20);
    advance(&mut world, &content, 31);
    let good = world.estimate(&them, Subject::Army).unwrap();
    assert!(good.confidence > poor.confidence);
    assert!(
        good.high - good.low < poor.high - poor.low,
        "{good:?} {poor:?}"
    );
    // The same question gets the same answer, and asking changes nothing.
    let hash = world.hash();
    assert_eq!(world.estimate(&them, Subject::Army), Some(good));
    assert_eq!(world.hash(), hash);
    // Your own country is no mystery.
    assert!(world.estimate(&me, Subject::Army).unwrap().exact());
    let parts: i32 = world.coverage_parts(&me, &them).iter().map(|p| p.1).sum();
    assert_eq!(parts.clamp(5, 95), world.coverage(&me, &them));
}

#[test]
fn reports_come_from_what_is_really_going_on() {
    let (content, mut world) = campaign("FRA");
    for c in ["RUS", "IRN", "CHN"] {
        network(&mut world, "FRA", c, 90);
        asset(&mut world, AssetKind::Insider, "FRA", c);
    }
    // Officers in Tehran keep meeting all year without ever quite making up their minds.
    for _ in 0..52 {
        let day = world.day;
        let politics = &mut state(&mut world).politics;
        let p = politics.countries.get_mut(&id("IRN")).unwrap();
        p.plot_since = Some(day);
        p.loyalty = 40;
        let guards = p.groups.iter_mut().find(|g| g.kind == GroupKind::Security);
        guards.unwrap().mood = 20;
        advance(&mut world, &content, 7);
    }
    let reports = &esp(&world).reports;
    assert!(!reports.is_empty() && reports.len() <= MAX_REPORTS);
    assert!(
        reports
            .iter()
            .any(|r| r.about == id("IRN") && r.kind == ReportKind::Plot),
        "{reports:?}"
    );
    for r in reports {
        let text = world.report_text(&content, r);
        assert!(text.ends_with('.') && !text.contains("_"), "{text}");
    }
    round_trip(&world, &content);
}

#[test]
fn odds_are_the_sum_of_their_reasons_and_the_approach() {
    let (content, mut world) = campaign("USA");
    network(&mut world, "USA", "IRN", 80);
    let (me, them) = (id("USA"), id("IRN"));
    for kind in OperationKind::ALL {
        let o = world.operation_reasons(&me, &them, *kind);
        assert_eq!(
            (o.chance(), o.caught()),
            world.operation_odds(&me, &them, *kind)
        );
        assert!(o.success.iter().all(|p| !p.0.is_empty()));
    }
    let plan = |approach| I::Plan {
        target: id("IRN"),
        operation: OperationKind::Sabotage,
        approach,
    };
    let days = |a| quote(&world, &content, plan(a)).unwrap().days.unwrap();
    assert!(days(SpyApproach::Quick) < days(SpyApproach::Steady));
    assert!(days(SpyApproach::Steady) < days(SpyApproach::Patient));
    ok(&mut world, &content, plan(SpyApproach::Patient));
    let o = &world.strategy.as_ref().unwrap().statecraft.operations[0];
    assert_eq!(o.stage(world.day), OperationStage::Planning);
    no(&mut world, &content, plan(SpyApproach::Quick), "already");
    ok(&mut world, &content, I::Abort { target: id("IRN") });
    assert!(
        world
            .strategy
            .as_ref()
            .unwrap()
            .statecraft
            .operations
            .is_empty()
    );
    no(
        &mut world,
        &content,
        I::Abort { target: id("IRN") },
        "Nothing",
    );
}

#[test]
fn each_new_operation_leaves_what_it_promises() {
    use OperationKind as K;
    for kind in [
        K::TapCommunications,
        K::RecruitInsider,
        K::Disinformation,
        K::ForgeEvidence,
        K::ExtractDefector,
        K::ArmRebels,
        K::SupportCoup,
        K::DoubleAgent,
    ] {
        let (content, mut world) = campaign("USA");
        let (me, them) = (id("USA"), id("IRN"));
        network(&mut world, "USA", "IRN", 90);
        network(&mut world, "IRN", "USA", 60);
        let infamy = world.infamy(&them);
        operation(&mut world, "USA", "IRN", kind, (100, 0));
        let before = world.clone();
        advance(&mut world, &content, 2);
        let has = |k| {
            let mut list = esp(&world).assets.iter();
            list.any(|a| a.kind == k && a.owner == me && a.target == them)
        };
        let old = &before.strategy.as_ref().unwrap().nations[&them];
        let new = &world.strategy.as_ref().unwrap().nations[&them];
        match kind {
            K::TapCommunications => assert!(has(AssetKind::Tap)),
            K::RecruitInsider => assert!(has(AssetKind::Insider)),
            K::Disinformation => assert!(has(AssetKind::Deception)),
            K::DoubleAgent => {
                assert!(has(AssetKind::Deception));
                assert!(world.network(&them, &me).unwrap().strength < 40);
            }
            K::ForgeEvidence => {
                let case = world.espionage_case(&me, &them).expect("a case");
                assert!(case.forged());
                assert!(world.infamy(&them) > infamy);
            }
            K::ExtractDefector => assert!(new.prestige < old.prestige),
            K::ArmRebels => assert!(new.readiness < old.readiness),
            K::SupportCoup => {
                let p =
                    |w: &World| w.strategy.as_ref().unwrap().politics.countries[&them].legitimacy;
                assert!(p(&world) < p(&before));
            }
            _ => unreachable!(),
        }
        assert!(heard(&world, "USA", "succeeds"), "{kind:?}");
        round_trip(&world, &content);
    }
}

#[test]
fn caught_agents_leave_proof_and_suspicion_does_not() {
    let (content, mut world) = campaign("USA");
    network(&mut world, "USA", "IRN", 90);
    operation(
        &mut world,
        "USA",
        "IRN",
        OperationKind::Sabotage,
        (100, 100),
    );
    advance(&mut world, &content, 2);
    let case = world.espionage_case(&id("IRN"), &id("USA")).expect("proof");
    assert_eq!(case.kind, CaseKind::CaughtAgents);
    assert!(world.espionage_case(&id("USA"), &id("IRN")).is_none());

    // Not caught, but sometimes suspected: opinion suffers, infamy does not.
    let mut suspected = 0;
    for seed in 0..40 {
        let mut world = World::new(&content, id("USA"), seed).unwrap();
        network(&mut world, "USA", "IRN", 90);
        let infamy = world.infamy(&id("USA"));
        operation(&mut world, "USA", "IRN", OperationKind::Sabotage, (100, 40));
        world.advance(&content, DaySpan::new(2)).unwrap();
        if heard(&world, "USA", "your agents were caught")
            || world.espionage_case(&id("IRN"), &id("USA")).is_some()
        {
            continue;
        }
        suspected += i32::from(heard(&world, "USA", "suspect you but can prove nothing"));
        assert!(world.espionage_case(&id("IRN"), &id("USA")).is_none());
        assert!(world.infamy(&id("USA")) <= infamy);
    }
    assert!((1..25).contains(&suspected), "{suspected}");
}

#[test]
fn officers_are_posted_caught_exchanged_and_bought_back() {
    let (content, mut world) = campaign("GBR");
    let officer = free_officer(&world);
    let post = I::PostOfficer {
        officer,
        target: id("RUS"),
        cover: Cover::Business,
    };
    network(&mut world, "GBR", "RUS", 60);
    let (me, them) = (id("GBR"), id("RUS"));
    let odds = world.operation_odds(&me, &them, OperationKind::Sabotage);
    ok(&mut world, &content, post.clone());
    assert!(world.operation_odds(&me, &them, OperationKind::Sabotage).0 > odds.0);
    no(&mut world, &content, post, "");
    ok(&mut world, &content, I::RecallOfficer { officer });
    ok(&mut world, &content, I::HireOfficer);

    // Both sides hold somebody.
    let day = world.day;
    let mut theirs = esp(&world).officers[0].clone();
    theirs.id = state(&mut world).next_id;
    state(&mut world).next_id += 1;
    theirs.owner = them.clone();
    theirs.posting = None;
    theirs.held_by = Some(me.clone());
    theirs.held_since = Some(day);
    let e = esp_mut(&mut world);
    e.officers.retain(|o| o.owner != them);
    let captive = theirs.id;
    e.officers.push(theirs);
    e.officers.sort_by_key(|o| o.id);
    let ours = e.officers.iter_mut().find(|o| o.id == officer).unwrap();
    ours.posting = None;
    ours.held_by = Some(them.clone());
    ours.held_since = Some(day);
    world.validate(&content).unwrap();
    round_trip(&world, &content);

    let mut other = world.clone();
    let q = ok(&mut other, &content, I::BuyBack { officer });
    assert!(q.cash.0 > 0);
    if q.acceptance.is_none_or(|a| a.accepted()) {
        assert!(esp(&other).officer(officer).unwrap().held_by.is_none());
    }
    let mut other = world.clone();
    ok(&mut other, &content, I::TurnOfficer { officer: captive });
    let mut other = world.clone();
    ok(&mut other, &content, I::ReleaseOfficer { officer: captive });
    assert!(esp(&other).officer(captive).unwrap().held_by.is_none());

    let swap = I::SwapOfficers {
        ours: officer,
        theirs: captive,
    };
    let q = ok(&mut world, &content, swap);
    let done = q.acceptance.is_none_or(|a| a.accepted());
    for o in [officer, captive] {
        assert_eq!(esp(&world).officer(o).unwrap().held_by.is_none(), done);
    }
}

#[test]
fn an_investigation_can_point_at_the_innocent() {
    let (content, _) = campaign("FRA");
    let (mut guilty, mut innocent, mut nobody) = (0, 0, 0);
    for seed in 0..40 {
        let mut world = World::new(&content, id("FRA"), seed).unwrap();
        rich(&mut world);
        let real = seed % 2 == 0;
        if real {
            asset(&mut world, AssetKind::Insider, "RUS", "FRA");
        }
        ok(&mut world, &content, I::Investigate);
        no(&mut world, &content, I::Investigate, "already");
        world.advance(&content, DaySpan::new(INQUIRY_DAYS)).unwrap();
        let mut list = esp(&world).dilemmas.iter();
        match list.find_map(|d| match &d.kind {
            DilemmaKind::Suspect { guilty, .. } => Some(*guilty),
            _ => None,
        }) {
            Some(true) => {
                assert!(real);
                guilty += 1;
            }
            Some(false) => innocent += 1,
            None => nobody += 1,
        }
    }
    assert!(
        guilty >= 3 && innocent >= 3 && nobody >= 3,
        "{guilty} {innocent} {nobody}"
    );
}

fn put_on_desk(world: &mut World, kind: DilemmaKind) -> u64 {
    let day = world.day;
    let s = state(world);
    let number = s.next_id;
    s.next_id += 1;
    s.statecraft.espionage.dilemmas.push(Dilemma {
        id: number,
        kind,
        since: day,
        expires: CampaignDay::new(day.units() + DILEMMA_DAYS),
    });
    number
}
#[test]
fn every_answer_to_every_matter_can_be_given() {
    let (content, mut base) = campaign("FRA");
    network(&mut base, "FRA", "RUS", 60);
    asset(&mut base, AssetKind::Insider, "RUS", "FRA");
    let mut kinds: Vec<DilemmaKind> = Complication::ALL
        .iter()
        .map(|t| DilemmaKind::Complication {
            target: id("RUS"),
            turn: *t,
        })
        .collect();
    for flag in [true, false] {
        kinds.push(DilemmaKind::Suspect {
            name: "Jean Moreau".into(),
            guilty: flag,
            evidence: 60,
        });
        kinds.push(DilemmaKind::WalkIn {
            target: id("RUS"),
            genuine: flag,
        });
    }
    kinds.extend([DilemmaKind::Scandal, DilemmaKind::ProudChief]);
    for kind in kinds {
        let mut world = base.clone();
        if matches!(kind, DilemmaKind::Complication { .. }) {
            operation(
                &mut world,
                "FRA",
                "RUS",
                OperationKind::StealTechnology,
                (50, 30),
            );
            state(&mut world).statecraft.operations[0].ready = CampaignDay::new(60);
        }
        let dilemma = put_on_desk(&mut world, kind.clone());
        let d = esp(&world).dilemmas[0].clone();
        let text = d.story(&content, &world);
        assert!(text.ends_with('.') && !text.contains("RUS"), "{text}");
        if let DilemmaKind::Suspect { .. } | DilemmaKind::WalkIn { .. } = &kind {
            assert!(!text.contains("guilty") && !text.contains("genuine"));
        }
        let answers = d.answers();
        assert!(answers.len() >= 3);
        let last = answers.last().unwrap();
        assert_eq!((last.influence, last.cash), (0, 0), "the default is free");
        for option in 0..answers.len() {
            let mut trial = world.clone();
            ok(&mut trial, &content, I::Settle { dilemma, option });
            assert!(esp(&trial).dilemmas.is_empty());
            round_trip(&trial, &content);
            advance(&mut trial, &content, 3);
        }
        no(
            &mut world,
            &content,
            I::Settle { dilemma, option: 9 },
            "answer",
        );
        round_trip(&world, &content);
        advance(&mut world, &content, DILEMMA_DAYS + 1);
        assert!(
            esp(&world).dilemmas.iter().all(|d| d.id != dilemma),
            "it settles itself"
        );
    }
}

#[test]
fn halfway_through_an_operation_something_may_change() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut seen = 0;
    for seed in 0..16 {
        let mut world = World::new(&content, id("USA"), seed).unwrap();
        rich(&mut world);
        network(&mut world, "USA", "IRN", 90);
        ok(
            &mut world,
            &content,
            I::Plan {
                target: id("IRN"),
                operation: OperationKind::Sabotage,
                approach: SpyApproach::Steady,
            },
        );
        world.advance(&content, DaySpan::new(32)).unwrap();
        seen += i32::from(esp(&world).dilemmas.iter().any(
            |d| matches!(&d.kind, DilemmaKind::Complication { target, .. } if target == &id("IRN")),
        ));
    }
    assert!((3..=14).contains(&seen), "{seen} of 16");
}

#[test]
fn sweeps_weaken_networks_and_need_a_rest() {
    let (content, mut world) = campaign("FRA");
    network(&mut world, "RUS", "FRA", 60);
    let approval = world.countries[&id("FRA")].approval;
    ok(&mut world, &content, I::Sweep);
    assert!(world.network(&id("RUS"), &id("FRA")).unwrap().strength <= 47);
    assert!(world.countries[&id("FRA")].approval < approval);
    no(&mut world, &content, I::Sweep, "too recent");
    let threats = world.home_threats(&id("FRA"));
    assert!(threats.iter().all(|t| t.suspect != id("FRA")));
}

#[test]
fn friends_share_what_they_know() {
    let (content, mut world) = campaign("FRA");
    let (me, friend, them) = (id("FRA"), id("DEU"), id("RUS"));
    network(&mut world, "DEU", "RUS", 90);
    let before = world.coverage(&me, &them);
    let day = world.day;
    let s = state(&mut world);
    let number = s.next_id;
    s.next_id += 1;
    s.statecraft.treaties.push(Treaty {
        id: number,
        a: friend.clone(),
        b: me.clone(),
        a_gives: vec![TreatyArticle::IntelligenceSharing],
        b_gives: vec![],
        signed: day,
        expires: CampaignDay::new(day.units() + 720),
        years: 2,
        imposed: false,
    });
    assert!(world.intelligence_partners(&me).contains(&friend));
    assert!(world.coverage(&me, &them) > before);
    world.validate(&content).unwrap();
    round_trip(&world, &content);
}

#[test]
fn an_idle_world_spies_at_a_sensible_rate_and_replays() {
    let (content, _) = campaign("BRA");
    let run = || {
        let mut world = World::new(&content, id("BRA"), 42).unwrap();
        for _ in 0..12 {
            advance(&mut world, &content, 30);
        }
        world
    };
    let world = run();
    assert_eq!(world.hash(), run().hash(), "the same campaign twice");
    let e = esp(&world);
    assert!(e.dilemmas.len() <= MAX_DILEMMAS && e.reports.len() <= MAX_REPORTS);
    for c in world.countries.keys() {
        assert!(e.officers.iter().filter(|o| &o.owner == c).count() <= MAX_OFFICERS);
    }
    // Loading a save in the middle changes nothing that follows.
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut loaded = persistence::decode(&bytes, &content).unwrap();
    let mut world = world;
    advance(&mut world, &content, 90);
    advance(&mut loaded, &content, 90);
    assert_eq!(world.hash(), loaded.hash());
}

#[test]
fn orders_replay_to_the_same_world() {
    let play = || {
        let (content, mut world) = campaign("USA");
        network(&mut world, "USA", "IRN", 90);
        ok(&mut world, &content, I::SetBudget { level: 3 });
        ok(
            &mut world,
            &content,
            I::Plan {
                target: id("IRN"),
                operation: OperationKind::TapCommunications,
                approach: SpyApproach::Quick,
            },
        );
        ok(&mut world, &content, I::Investigate);
        advance(&mut world, &content, 100);
        world.hash()
    };
    assert_eq!(play(), play());
}
