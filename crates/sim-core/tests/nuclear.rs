//! Arsenals, programmes, treaties, the ladder, and what follows if it all fails.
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
fn arms<'a>(world: &'a mut World, code: &str) -> &'a mut NuclearNation {
    state(world).nuclear.nations.get_mut(&id(code)).unwrap()
}
fn of<'a>(world: &'a World, code: &str) -> &'a NuclearNation {
    world.nuclear_nation(&id(code))
}
fn nuclear(order: NuclearOrder) -> StrategyAction {
    StrategyAction::Nuclear(order)
}
fn quote(world: &World, content: &Content, order: NuclearOrder) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, &nuclear(order))
}
fn act(world: &mut World, content: &Content, action: StrategyAction) -> Quote {
    let q = world
        .strategy_quote(content, &world.player, &action)
        .unwrap_or_else(|e| panic!("{action:?}: {e}"));
    world.issue(content, Action::Strategy { action }).unwrap();
    world.validate(content).unwrap();
    let me = world.player.0.clone();
    fund(world, &me);
    q
}
fn ok(world: &mut World, content: &Content, order: NuclearOrder) -> Quote {
    act(world, content, nuclear(order))
}
fn no(world: &mut World, content: &Content, order: NuclearOrder, reason: &str) {
    let before = world.hash();
    let error = world
        .issue(
            content,
            Action::Strategy {
                action: nuclear(order),
            },
        )
        .unwrap_err();
    assert!(error.contains(reason), "{error:?} should say {reason:?}");
    assert_eq!(world.hash(), before);
}
fn relation<'a>(world: &'a mut World, a: &str, b: &str) -> &'a mut Relation {
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    let list = &mut state(world).relations;
    if !list.iter().any(|r| r.a.0 == x && r.b.0 == y) {
        list.push(Relation {
            a: id(x),
            b: id(y),
            opinion: 0,
            pacts: vec![],
            sanctioned_by: None,
            truce_until: None,
            cooldown_until: None,
        });
        list.sort_by(|p, q| (&p.a, &p.b).cmp(&(&q.a, &q.b)));
    }
    state(world)
        .relations
        .iter_mut()
        .find(|r| r.a.0 == x && r.b.0 == y)
        .unwrap()
}
fn run(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}
fn war(world: &mut World, a: &str, b: &str, score: i32) {
    let r = relation(world, a, b);
    r.pacts.clear();
    r.sanctioned_by = None;
    let day = world.day;
    let s = state(world);
    for l in &mut s.statecraft.embassies.links {
        if l.a.0 == a.min(b) && l.b.0 == a.max(b) {
            l.level = Ties::Severed;
            l.a_post = Default::default();
            l.b_post = Default::default();
            l.settled_until = None;
            l.next_visit = None;
        }
    }
    let wid = s.next_id;
    s.next_id += 1;
    s.wars.push(War {
        id: wid,
        attacker: id(a),
        defender: id(b),
        attackers: vec![id(a)],
        defenders: vec![id(b)],
        goal: WarGoal::Humiliate,
        started: day,
        score,
        battles: vec![],
        attacker_losses: 0,
        defender_losses: 0,
        offensives: vec![],
    });
}
fn news(world: &World, words: &str) -> bool {
    world.events.iter().any(|e| e.text.contains(words))
}
/// A programme standing at `stage`, unknown to anyone.
fn programme(world: &mut World, code: &str, stage: ProgrammeStage) {
    let day = world.day;
    let n = arms(world, code);
    n.civil = n.civil.max(40);
    n.programme = Some(NuclearProgramme {
        stage,
        progress: 0,
        effort: ProgrammeEffort::Steady,
        open: false,
        cover: true,
        frozen: false,
        help: None,
        started: day,
        known: Default::default(),
        exposed: false,
    });
}
fn expose(world: &mut World, code: &str) {
    let day = world.day;
    let n = arms(world, code);
    let p = n.programme.as_mut().unwrap();
    p.exposed = true;
    p.known.insert(id("USA"), EXPOSE_AT);
    n.offences
        .retain(|o| o.kind != NuclearOffenceKind::Programme);
    n.offences.push(NuclearOffence {
        kind: NuclearOffenceKind::Programme,
        day,
        proof: 9,
        against: None,
    });
}

#[test]
fn the_world_of_2000_opens_with_its_public_record() {
    let (content, world) = campaign("DEU");
    for c in content.strategy.as_ref().unwrap().nations.iter() {
        assert_eq!(
            world.nuclear_power(&content, &c.country),
            c.nuclear,
            "{:?}",
            c.country
        );
    }
    assert_eq!(world.nuclear_powers().len(), 7);
    assert!(of(&world, "RUS").total() > of(&world, "GBR").total());
    assert!(of(&world, "USA").total() > of(&world, "CHN").total());
    // India, Pakistan and Cuba stood outside the non-proliferation treaty on that day.
    for (code, n) in &st(&world).nuclear.nations {
        let outside = ["IND", "PAK", "CUB"].contains(&code.0.as_str());
        assert_eq!(
            !n.member(NuclearAccord::NonProliferation),
            outside,
            "{code:?}"
        );
    }
    assert_eq!(
        of(&world, "USA").standing(NuclearAccord::TestBan).stage,
        AccordStage::Signed
    );
    // North Korea had tested nothing and its status was uncertain.
    let prk = of(&world, "PRK");
    assert!(!prk.armed() && !prk.tested);
    assert!(prk.programme.as_ref().is_some_and(|p| p.frozen));
    // Pakistan tested in 1998 and is a power of its own, no longer a smaller state.
    let pak = of(&world, "PAK");
    assert!(pak.armed() && pak.tested);
    assert!(world.nuclear_smaller_state("PAK").is_none());
    assert!(!world.nuclear_smaller_state("ISR").unwrap().declared);
    // Germany stands under a protector.
    assert_eq!(world.nuclear_protector(&id("DEU")).unwrap().0, id("USA"));
    // The two largest arsenals are bound by a treaty.
    assert!(
        st(&world)
            .statecraft
            .treaties_between(&id("USA"), &id("RUS"))
            .any(|t| t
                .gives(&id("USA"))
                .iter()
                .any(|a| matches!(a, TreatyArticle::Nuclear(NuclearArticle::Limit { .. }))))
    );
    for code in ["USA", "PRK", "ISR", "PAK", "IRN"] {
        assert!(nuclear_record(code).next().is_some(), "{code} has a record");
    }
    round_trip(&world, &content);
}

#[test]
fn each_leg_of_the_triad_has_its_own_character() {
    let (content, mut world) = campaign("USA");
    let usa = id("USA");
    let survive = |w: &World, l| w.nuclear_leg_survival(&id("USA"), l);
    assert!(survive(&world, NuclearLeg::Sea) > survive(&world, NuclearLeg::Land));
    assert!(
        NuclearLeg::Air.recallable()
            && !NuclearLeg::Land.recallable()
            && !NuclearLeg::Sea.recallable()
    );
    let price =
        |w: &World, leg| w.nuclear_work_price(&content, &usa, NuclearWorkKind::Build { leg });
    assert!(price(&world, NuclearLeg::Sea) > price(&world, NuclearLeg::Land));
    assert!(price(&world, NuclearLeg::Land) > price(&world, NuclearLeg::Air));
    let before = of(&world, "USA").leg(NuclearLeg::Air).strength;
    let q = ok(
        &mut world,
        &content,
        NuclearOrder::Work {
            kind: NuclearWorkKind::Build {
                leg: NuclearLeg::Air,
            },
        },
    );
    assert!(
        q.lines.iter().any(|l| l.contains("Breaks your promise")),
        "{:?}",
        q.lines
    );
    no(
        &mut world,
        &content,
        NuclearOrder::Work {
            kind: NuclearWorkKind::Build {
                leg: NuclearLeg::Air,
            },
        },
        "already under way",
    );
    // Without submarines a surprise attack destroys far more.
    let whole = world.nuclear_survival(&usa);
    let mut bare = world.clone();
    arms(&mut bare, "USA").legs[NuclearLeg::Sea as usize].strength = 0;
    assert!(bare.nuclear_survival(&usa) < whole);
    run(&mut world, &content, q.days.unwrap() + 1);
    assert_eq!(
        of(&world, "USA").leg(NuclearLeg::Air).strength,
        before + NUCLEAR_BLOCK
    );
    // An older leg is dearer to keep than none, and can be retired.
    let upkeep = world.nuclear_upkeep(&usa);
    ok(
        &mut world,
        &content,
        NuclearOrder::Retire {
            leg: NuclearLeg::Land,
        },
    );
    assert!(world.nuclear_upkeep(&usa) < upkeep);
    arms(&mut world, "USA").legs[NuclearLeg::Sea as usize].quality = 40;
    let q = ok(
        &mut world,
        &content,
        NuclearOrder::Work {
            kind: NuclearWorkKind::Modernise {
                leg: NuclearLeg::Sea,
            },
        },
    );
    assert!(q.cash.0 > 0);
    let (content, mut world) = campaign("ZAF");
    no(
        &mut world,
        &content,
        NuclearOrder::Work {
            kind: NuclearWorkKind::Build {
                leg: NuclearLeg::Sea,
            },
        },
        "no nuclear weapons",
    );
}

#[test]
fn policy_is_set_by_the_player_and_heard_at_home() {
    let (content, mut world) = campaign("GBR");
    let gbr = id("GBR");
    let (mood, _) = world.nuclear_politics(&content, &gbr);
    ok(
        &mut world,
        &content,
        NuclearOrder::SetPurpose {
            purpose: NuclearPurpose::Abolition,
        },
    );
    ok(
        &mut world,
        &content,
        NuclearOrder::SetBudget {
            budget: NuclearBudget::Generous,
        },
    );
    ok(
        &mut world,
        &content,
        NuclearOrder::SetOpenness {
            openness: NuclearOpenness::Secret,
        },
    );
    ok(
        &mut world,
        &content,
        NuclearOrder::SetExports {
            exports: NuclearExports::Strict,
        },
    );
    assert_ne!(world.nuclear_politics(&content, &gbr).0, mood);
    // A promise to an ally is a promise others can read.
    let q = ok(
        &mut world,
        &content,
        NuclearOrder::Protect {
            ally: id("DEU"),
            covered: true,
        },
    );
    assert!(!q.lines.is_empty());
    assert!(world.umbrella_credibility(&gbr, &id("DEU")).score() != 0);
    no(
        &mut world,
        &content,
        NuclearOrder::Protect {
            ally: id("IRN"),
            covered: true,
        },
        "not your ally",
    );
    no(
        &mut world,
        &content,
        NuclearOrder::Protect {
            ally: id("FRA"),
            covered: true,
        },
        "weapons of its own",
    );
    // Hosting needs the host's word.
    let q = quote(
        &world,
        &content,
        NuclearOrder::Host {
            place: "DEU".into(),
            stationed: true,
        },
    )
    .unwrap();
    assert!(q.acceptance.is_some());
    // The host may send them home.
    let (content, mut world) = campaign("DEU");
    ok(
        &mut world,
        &content,
        NuclearOrder::ExpelWeapons { owner: id("USA") },
    );
    assert!(!of(&world, "USA").policy.hosts.contains(&"DEU".to_string()));
    // Secrecy blurs what others know.
    let (_, mut world) = campaign("USA");
    let width = |w: &World| {
        let e = w.nuclear_estimate(&id("USA"), &id("RUS"));
        e.high - e.low
    };
    arms(&mut world, "RUS").policy.openness = NuclearOpenness::Open;
    let open = width(&world);
    arms(&mut world, "RUS").policy.openness = NuclearOpenness::Secret;
    assert!(width(&world) > open);
    let e = world.nuclear_estimate(&id("USA"), &id("RUS"));
    assert!((e.low..=e.high).contains(&of(&world, "RUS").total()));
}

#[test]
fn launch_authority_follows_the_regime_and_can_be_changed() {
    let (content, mut world) = campaign("CHN");
    assert_eq!(of(&world, "CHN").authority, LaunchAuthority::Party);
    let refusal = |w: &World| {
        w.nuclear_refusal(&content, &id("CHN"), &id("USA"), NuclearStrike::General)
            .score()
    };
    let (slow, before) = (LaunchAuthority::Party.days(), refusal(&world));
    ok(
        &mut world,
        &content,
        NuclearOrder::SetAuthority {
            authority: LaunchAuthority::Leader,
        },
    );
    assert!(LaunchAuthority::Leader.days() < slow);
    assert!(refusal(&world) < before);
    no(
        &mut world,
        &content,
        NuclearOrder::SetAuthority {
            authority: LaunchAuthority::Party,
        },
        "Staffs need time",
    );
    // Delegation makes accidents likelier.
    let risk = world.nuclear_accident_risk(&id("CHN"));
    ok(&mut world, &content, NuclearOrder::Delegate { on: true });
    assert!(world.nuclear_accident_risk(&id("CHN")) > risk);
    round_trip(&world, &content);
    let (content, mut world) = campaign("USA");
    no(
        &mut world,
        &content,
        NuclearOrder::SetAuthority {
            authority: LaunchAuthority::Council,
        },
        "cannot live with this rule",
    );
}

#[test]
fn doctrine_binds_officers_and_a_false_one_can_come_out() {
    let (content, mut world) = campaign("USA");
    war(&mut world, "USA", "IRN", -20);
    ok(
        &mut world,
        &content,
        NuclearOrder::SetDoctrine {
            declared: NuclearDoctrine::NoFirstUse,
            real: NuclearDoctrine::NoFirstUse,
        },
    );
    no(
        &mut world,
        &content,
        NuclearOrder::Prepare {
            target: id("IRN"),
            strike: NuclearStrike::Tactical,
            leg: NuclearLeg::Air,
        },
        "orders forbid it",
    );
    arms(&mut world, "USA").next_reform = world.day;
    ok(
        &mut world,
        &content,
        NuclearOrder::SetDoctrine {
            declared: NuclearDoctrine::NoFirstUse,
            real: NuclearDoctrine::LaunchOnWarning,
        },
    );
    ok_aim(&mut world, &content);
    // The gap between word and order leaks sooner or later.
    let before = world.trust(&id("FRA"), &id("USA"));
    let mut leaked = false;
    for _ in 0..240 {
        state(&mut world).wars.clear();
        run(&mut world, &content, 30);
        if of(&world, "USA").declared != NuclearDoctrine::NoFirstUse
            || news(&world, "doctrine") && world.trust(&id("FRA"), &id("USA")) < before
        {
            leaked = true;
            break;
        }
    }
    assert!(leaked, "a secret doctrine never came out in twenty years");
}
fn ok_aim(world: &mut World, content: &Content) {
    let day = world.day;
    arms(world, "USA").next_reform = day;
    let other = if of(world, "USA").aim == NuclearAim::Minimum {
        NuclearAim::Warfighting
    } else {
        NuclearAim::Minimum
    };
    ok(world, content, NuclearOrder::SetAim { aim: other });
}

#[test]
fn a_programme_climbs_its_stages_and_ends_in_a_test_the_world_feels() {
    let (content, mut world) = campaign("BRA");
    ok(
        &mut world,
        &content,
        NuclearOrder::StartProgramme {
            open: false,
            cover: true,
        },
    );
    no(
        &mut world,
        &content,
        NuclearOrder::CrossThreshold { test: true },
        "not ready",
    );
    ok(
        &mut world,
        &content,
        NuclearOrder::SetEffort {
            effort: ProgrammeEffort::Crash,
        },
    );
    arms(&mut world, "BRA").civil = 40;
    let mut stages = vec![ProgrammeStage::Study];
    for _ in 0..150 {
        run(&mut world, &content, 30);
        let bra = &mut **world.countries.get_mut(&id("BRA")).unwrap();
        bra.approval = 60;
        let Some(p) = &of(&world, "BRA").programme else {
            panic!("the programme vanished");
        };
        if stages.last() != Some(&p.stage) {
            stages.push(p.stage);
        }
        if p.stage == ProgrammeStage::Threshold {
            break;
        }
    }
    assert_eq!(
        stages,
        [
            ProgrammeStage::Study,
            ProgrammeStage::Groundwork,
            ProgrammeStage::BuildUp,
            ProgrammeStage::Threshold
        ]
    );
    assert!(world.day.units() > 365 * 3, "three years is too quick");
    fund(&mut world, "BRA");
    let infamy = world.infamy(&id("BRA"));
    ok(
        &mut world,
        &content,
        NuclearOrder::CrossThreshold { test: true },
    );
    assert!(world.nuclear_power(&content, &id("BRA")));
    assert!(news(&world, NUCLEAR_TEST));
    assert!(world.infamy(&id("BRA")) > infamy + 8);
    assert!(world.offence_proof(&id("BRA"), NuclearOffenceKind::Test) >= 7);
    // The new power is counted wherever the old flag was read.
    let e = world.nuclear_estimate(&id("USA"), &id("BRA"));
    assert_eq!(e.rank, NuclearRank::Armed);
    round_trip(&world, &content);
}

#[test]
fn a_programme_can_pause_at_the_threshold_or_be_given_up() {
    let (content, mut world) = campaign("JPN");
    programme(&mut world, "JPN", ProgrammeStage::Threshold);
    ok(
        &mut world,
        &content,
        NuclearOrder::PauseProgramme { paused: true },
    );
    let before = of(&world, "JPN").programme.clone();
    run(&mut world, &content, 90);
    assert_eq!(
        of(&world, "JPN").programme.as_ref().map(|p| p.stage),
        before.map(|p| p.stage)
    );
    no(
        &mut world,
        &content,
        NuclearOrder::CrossThreshold { test: false },
        "paused",
    );
    ok(&mut world, &content, NuclearOrder::EndProgramme);
    assert!(of(&world, "JPN").programme.is_none());
}

#[test]
fn spies_find_programmes_and_can_wreck_them() {
    let (content, mut world) = campaign("USA");
    programme(&mut world, "IRN", ProgrammeStage::BuildUp);
    no(
        &mut world,
        &content,
        NuclearOrder::Accuse { target: id("IRN") },
        "cannot prove",
    );
    no(
        &mut world,
        &content,
        NuclearOrder::Raid { target: id("IRN") },
        "nothing to bomb",
    );
    // Left alone, somebody notices within a few years.
    let mut seen = 0;
    for _ in 0..72 {
        run(&mut world, &content, 30);
        seen = world.programme_suspicion(&id("USA"), &id("IRN"));
        if seen >= SUSPECT_AT {
            break;
        }
        // The government may think better of it; this test needs it to carry on, and
        // what a foreign service has learned is not forgotten.
        if of(&world, "IRN").programme.is_none() {
            programme(&mut world, "IRN", ProgrammeStage::BuildUp);
            let p = arms(&mut world, "IRN").programme.as_mut().unwrap();
            p.known.insert(id("USA"), seen);
        }
        let p = arms(&mut world, "IRN").programme.as_mut().unwrap();
        p.frozen = false;
    }
    assert!(seen >= SUSPECT_AT, "nobody noticed: {seen}");
    let p = arms(&mut world, "IRN").programme.as_mut().unwrap();
    p.known.insert(id("USA"), 90);
    p.exposed = false;
    p.frozen = false;
    arms(&mut world, "IRN").offences.clear();
    fund(&mut world, "USA");
    ok(
        &mut world,
        &content,
        NuclearOrder::Accuse { target: id("IRN") },
    );
    assert!(of(&world, "IRN").programme.as_ref().unwrap().exposed);
    assert!(world.offence_proof(&id("IRN"), NuclearOffenceKind::Programme) >= 5);
    // An exposed programme is a ground for war and for sanctions alike.
    assert!(
        world.sanction_evidence(
            &content,
            &id("USA"),
            &id("IRN"),
            SanctionReason::NuclearProgramme
        ) >= 5
    );
}

#[test]
fn a_raid_sets_the_work_back_and_costs_dearly() {
    let (content, mut world) = campaign("USA");
    programme(&mut world, "IRN", ProgrammeStage::BuildUp);
    arms(&mut world, "IRN")
        .programme
        .as_mut()
        .unwrap()
        .known
        .insert(id("USA"), 95);
    let q = ok(
        &mut world,
        &content,
        NuclearOrder::Raid { target: id("IRN") },
    );
    assert!(q.lines.iter().any(|l| l.contains("chance")));
    assert!(world.infamy(&id("USA")) >= 6);
    assert!(st(&world).opinion(&id("USA"), &id("IRN")) <= -45);
}

#[test]
fn inspectors_find_what_is_there_and_refusal_is_an_offence() {
    let (content, mut world) = campaign("ZAF");
    programme(&mut world, "ZAF", ProgrammeStage::Groundwork);
    let admitted = !of(&world, "ZAF").policy.inspectors;
    ok(
        &mut world,
        &content,
        NuclearOrder::SetInspectors { admitted },
    );
    if !of(&world, "ZAF").policy.inspectors {
        assert!(world.offence_proof(&id("ZAF"), NuclearOffenceKind::RefusedInspection) > 0);
        ok(
            &mut world,
            &content,
            NuclearOrder::SetInspectors { admitted: true },
        );
    }
    assert!(of(&world, "ZAF").programme.as_ref().unwrap().exposed);
    assert_eq!(
        world.offence_proof(&id("ZAF"), NuclearOffenceKind::RefusedInspection),
        0
    );
}

#[test]
fn leaving_the_treaty_takes_notice_and_cheating_is_found_out() {
    let (content, mut world) = campaign("SAU");
    let npt = NuclearAccord::NonProliferation;
    ok(
        &mut world,
        &content,
        NuclearOrder::LeaveAccord { accord: npt },
    );
    assert!(of(&world, "SAU").member(npt));
    no(
        &mut world,
        &content,
        NuclearOrder::LeaveAccord { accord: npt },
        "notice already",
    );
    ok(
        &mut world,
        &content,
        NuclearOrder::StayInAccord { accord: npt },
    );
    assert!(of(&world, "SAU").standing(npt).leaving.is_none());
    ok(
        &mut world,
        &content,
        NuclearOrder::LeaveAccord { accord: npt },
    );
    run(&mut world, &content, ACCORD_NOTICE_DAYS + 1);
    assert!(!of(&world, "SAU").member(npt));
    ok(
        &mut world,
        &content,
        NuclearOrder::JoinAccord { accord: npt },
    );
    assert!(of(&world, "SAU").member(npt));
    // Arms limits are checked. Building past them is found out in time.
    let (content, mut world) = campaign("USA");
    arms(&mut world, "USA").legs[0].strength = 90;
    let before = world.trust(&id("RUS"), &id("USA"));
    let mut caught = false;
    for _ in 0..60 {
        run(&mut world, &content, 30);
        if world.offence_proof(&id("USA"), NuclearOffenceKind::TreatyBreach) > 0 {
            caught = true;
            break;
        }
    }
    assert!(caught, "nobody ever counted");
    assert!(world.trust(&id("RUS"), &id("USA")) < before);
}

#[test]
fn staged_cuts_and_a_test_ban_are_ordinary_treaty_articles() {
    let (content, mut world) = campaign("USA");
    relation(&mut world, "USA", "RUS").opinion = 100;
    state(&mut world).tension = 10;
    let both = vec![
        TreatyArticle::Nuclear(NuclearArticle::Cut),
        TreatyArticle::Nuclear(NuclearArticle::NoTests),
    ];
    let options = world.nuclear_options(&content, &id("USA"), &id("RUS"));
    assert!(options.contains(&both[0]), "{options:?}");
    let action = StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
        target: id("RUS"),
        draft: TreatyDraft {
            give: both.clone(),
            want: both,
            years: 5,
            favour: false,
        },
    });
    let q = act(&mut world, &content, action);
    let a = q.acceptance.unwrap();
    assert!(a.accepted(), "{a:?}");
    let before = (of(&world, "USA").total(), of(&world, "RUS").total());
    run(&mut world, &content, 720);
    assert!(of(&world, "USA").total() < before.0);
    assert!(of(&world, "RUS").total() < before.1);
}

#[test]
fn giving_up_a_whole_arsenal_takes_years_and_earns_goodwill() {
    let (content, mut world) = campaign("GBR");
    let before = st(&world).opinion(&id("GBR"), &id("BRA"));
    ok(&mut world, &content, NuclearOrder::Renounce);
    assert!(world.nuclear_power(&content, &id("GBR")));
    assert!(st(&world).opinion(&id("GBR"), &id("BRA")) > before);
    no(
        &mut world,
        &content,
        NuclearOrder::Work {
            kind: NuclearWorkKind::Build {
                leg: NuclearLeg::Sea,
            },
        },
        "taken apart",
    );
    run(&mut world, &content, DISARMAMENT_DAYS + 60);
    assert!(!world.nuclear_power(&content, &id("GBR")));
    assert!(of(&world, "GBR").renounced);
}

#[test]
fn a_frozen_programme_can_be_bought() {
    let (content, mut world) = campaign("USA");
    programme(&mut world, "IRN", ProgrammeStage::Groundwork);
    expose(&mut world, "IRN");
    arms(&mut world, "IRN")
        .programme
        .as_mut()
        .unwrap()
        .known
        .insert(id("USA"), 100);
    relation(&mut world, "USA", "IRN").opinion = 60;
    let bargain = |aid| NuclearBargain {
        ask: NuclearAsk::Freeze,
        lift: true,
        aid,
        guarantee: false,
    };
    let score = |w: &World, aid| {
        w.bargain_acceptance(&content, &id("USA"), &id("IRN"), &bargain(aid))
            .score()
    };
    assert!(score(&world, 3) > score(&world, 0));
    let q = ok(
        &mut world,
        &content,
        NuclearOrder::Bargain {
            target: id("IRN"),
            bargain: bargain(3),
        },
    );
    assert!(q.acceptance.unwrap().accepted());
    assert!(
        of(&world, "IRN")
            .programme
            .as_ref()
            .is_none_or(|p| p.frozen)
    );
    assert!(st(&world).trade.case(&id("USA"), &id("IRN")).is_none());
    assert!(
        st(&world)
            .statecraft
            .treaties_between(&id("USA"), &id("IRN"))
            .count()
            > 0
    );
}

#[test]
fn nuclear_offences_are_reasons_for_sanctions_and_meeting_the_demand_ends_them() {
    let (content, mut world) = campaign("USA");
    for r in [
        SanctionReason::NuclearProgramme,
        SanctionReason::NuclearTest,
        SanctionReason::InspectionRefused,
        SanctionReason::NuclearBreach,
        SanctionReason::NuclearHelp,
        SanctionReason::NuclearUse,
    ] {
        assert!(NuclearOffenceKind::of(r).is_some_and(|k| k.reason() == r));
        assert_eq!(
            world.sanction_evidence(&content, &id("USA"), &id("BRA"), r),
            0
        );
    }
    programme(&mut world, "BRA", ProgrammeStage::BuildUp);
    expose(&mut world, "BRA");
    let demands = world.sanction_demands(
        &content,
        &id("USA"),
        &id("BRA"),
        SanctionReason::NuclearProgramme,
    );
    assert!(
        demands.contains(&SanctionDemand::FreezeProgramme),
        "{demands:?}"
    );
    act(
        &mut world,
        &content,
        StrategyAction::Trade(TradeOrder::Sanction {
            target: id("BRA"),
            plan: SanctionsPlan {
                measures: vec![SanctionMeasure::Finance, SanctionMeasure::Technology],
                reason: SanctionReason::NuclearProgramme,
                demand: SanctionDemand::FreezeProgramme,
                with: vec![id("FRA")],
                exempt: true,
                secondary: false,
            },
        }),
    );
    // The council may take up a proven case even against a government of good name.
    assert!(world.infamy(&id("BRA")) < 25);
    let motion = Motion::Sanctions { target: id("BRA") };
    assert!(
        world
            .strategy_quote(
                &content,
                &id("USA"),
                &StrategyAction::Statecraft(StatecraftOrder::TableMotion { motion })
            )
            .is_ok()
    );
    // Grave and proven cases find more support.
    let ask = |w: &World, reason| {
        w.joining_answer(
            &content,
            &id("USA"),
            &id("FRA"),
            &id("BRA"),
            &SanctionsPlan {
                measures: vec![SanctionMeasure::Finance],
                reason,
                demand: SanctionDemand::FreezeProgramme,
                with: vec![],
                exempt: true,
                secondary: false,
            },
            false,
        )
        .score()
    };
    assert!(ask(&world, SanctionReason::NuclearProgramme) > ask(&world, SanctionReason::Hostility));
    arms(&mut world, "BRA").programme.as_mut().unwrap().frozen = true;
    run(&mut world, &content, 65);
    assert!(
        st(&world)
            .trade
            .case(&id("USA"), &id("BRA"))
            .is_none_or(|c| world.demand_met(&content, &c.by, &c.target, &c.demand))
    );
}

#[test]
fn a_player_who_tests_a_weapon_feels_it() {
    let (content, mut world) = campaign("BRA");
    let before = st(&world).trade.against(&id("BRA")).count();
    programme(&mut world, "BRA", ProgrammeStage::Threshold);
    ok(
        &mut world,
        &content,
        NuclearOrder::CrossThreshold { test: true },
    );
    run(&mut world, &content, 720);
    let cases = st(&world).trade.against(&id("BRA")).count();
    assert!(cases > before, "two years after the test nobody has acted");
}

#[test]
fn the_ladder_works_in_a_crisis_against_a_country_without_weapons() {
    let (content, mut world) = campaign("USA");
    let show = |step| NuclearOrder::Threaten {
        target: id("IRN"),
        step,
    };
    no(
        &mut world,
        &content,
        show(NuclearStep::Show),
        "no crisis and no war",
    );
    war(&mut world, "USA", "IRN", 0);
    no(
        &mut world,
        &content,
        show(NuclearStep::Ultimatum),
        "First comes",
    );
    let infamy = world.infamy(&id("USA"));
    ok(&mut world, &content, show(NuclearStep::Show));
    assert!(
        world.infamy(&id("USA")) >= infamy + 4,
        "threatening the weak is shameful"
    );
    assert!(of(&world, "USA").alert >= NuclearAlert::Watch);
    if world.nuclear_standoff(&id("USA"), &id("IRN")).is_some() {
        no(
            &mut world,
            &content,
            show(NuclearStep::Alert),
            "Give them time",
        );
    }
    round_trip(&world, &content);
}

#[test]
fn two_powers_can_climb_down_without_losing_face() {
    let (content, mut world) = campaign("USA");
    war(&mut world, "USA", "RUS", 0);
    let since = world.day;
    state(&mut world).nuclear.standoffs.push(NuclearStandoff {
        id: 999_999,
        a: id("RUS"),
        b: id("USA"),
        step: NuclearStep::Alert,
        by: id("RUS"),
        since,
    });
    state(&mut world).next_id = 1_000_000;
    state(&mut world).tension = 90;
    relation(&mut world, "USA", "RUS").opinion = 60;
    let prestige = st(&world).nations[&id("USA")].prestige;
    let q = ok(
        &mut world,
        &content,
        NuclearOrder::Defuse { target: id("RUS") },
    );
    assert!(q.acceptance.unwrap().accepted());
    assert!(world.nuclear_standoff(&id("USA"), &id("RUS")).is_none());
    assert!(st(&world).nations[&id("USA")].prestige >= prestige);
}

#[test]
fn a_false_alarm_asks_for_a_decision_under_pressure() {
    let (content, mut world) = campaign("RUS");
    world.raise_nuclear_alarm(&content, &id("RUS"), &id("USA"), 60, None);
    world.validate(&content).unwrap();
    let m = st(&world).nuclear.matters[0].clone();
    let NuclearMatterKind::Alarm { confidence, .. } = m.kind else {
        panic!("{m:?}")
    };
    assert_eq!(confidence, 60);
    assert!(m.expires.units() - m.day.units() <= 3);
    let choices: Vec<_> = world
        .nuclear_choices(&content, &m)
        .into_iter()
        .map(|c| c.0)
        .collect();
    assert!(choices.contains(&NuclearChoice::Wait));
    assert!(
        choices.contains(&NuclearChoice::CallThem),
        "a direct line exists"
    );
    let mut other = world.clone();
    round_trip(&world, &content);
    ok(
        &mut world,
        &content,
        NuclearOrder::Answer {
            matter: m.id,
            choice: NuclearChoice::CallThem,
        },
    );
    assert!(st(&world).nuclear.matters.is_empty());
    assert!(st(&world).nuclear.strikes.is_empty());
    no(
        &mut world,
        &content,
        NuclearOrder::Answer {
            matter: m.id,
            choice: NuclearChoice::Wait,
        },
        "settled already",
    );
    // Nobody answers: nothing is fired.
    run(&mut other, &content, 5);
    assert!(st(&other).nuclear.matters.iter().all(|x| x.id != m.id));
    assert!(st(&other).nuclear.strikes.is_empty());
}

fn strike(
    world: &mut World,
    content: &Content,
    target: &str,
    strike: NuclearStrike,
    leg: NuclearLeg,
) {
    ok(
        world,
        content,
        NuclearOrder::Prepare {
            target: id(target),
            strike,
            leg,
        },
    );
    let me = world.player.clone();
    if !world
        .nuclear_nation(&me)
        .prepared
        .as_ref()
        .unwrap()
        .ready
        .le(&world.day)
    {
        let before = world.hash();
        let early = world.issue(
            content,
            Action::Strategy {
                action: nuclear(NuclearOrder::Launch),
            },
        );
        assert!(early.unwrap_err().contains("cannot be carried out before"));
        assert_eq!(world.hash(), before);
    }
    let day = world.day;
    let me = me.0;
    arms(world, &me).prepared.as_mut().unwrap().ready = day;
}

#[test]
fn use_is_a_two_step_order_with_terrible_consequences() {
    let (content, mut world) = campaign("USA");
    no(
        &mut world,
        &content,
        NuclearOrder::Launch,
        "No launch has been prepared",
    );
    no(
        &mut world,
        &content,
        NuclearOrder::Prepare {
            target: id("IRN"),
            strike: NuclearStrike::Limited,
            leg: NuclearLeg::Land,
        },
        "not at war",
    );
    war(&mut world, "USA", "IRN", 0);
    let people = world.countries[&id("IRN")].population.0;
    let forecast = world.nuclear_forecast(
        &content,
        &id("USA"),
        &id("IRN"),
        NuclearStrike::Limited,
        NuclearLeg::Land,
    );
    assert!(forecast.dead_them > 0 && forecast.ruin_them > 0);
    assert!(!forecast.against.is_empty() && !forecast.fallout.is_empty());
    strike(
        &mut world,
        &content,
        "IRN",
        NuclearStrike::Limited,
        NuclearLeg::Land,
    );
    // Try days until the order is obeyed; a refusal is its own story.
    let mut tries = 0;
    while st(&world).nuclear.strikes.is_empty() {
        tries += 1;
        assert!(tries < 40);
        if of(&world, "USA").prepared.is_none() {
            assert!(news(&world, "refuse"));
            arms(&mut world, "USA").refused_until = None;
            strike(
                &mut world,
                &content,
                "IRN",
                NuclearStrike::Limited,
                NuclearLeg::Land,
            );
        }
        ok(&mut world, &content, NuclearOrder::Launch);
        if st(&world).nuclear.strikes.is_empty() {
            run(&mut world, &content, 1);
        }
    }
    run(&mut world, &content, 1);
    assert!(world.countries[&id("IRN")].population.0 < people);
    assert!(news(&world, NUCLEAR_USE));
    assert!(world.nuclear_outcast(&id("USA")));
    assert!(world.infamy(&id("USA")) >= 95);
    let scar = &st(&world).nuclear.scars["IRN"];
    assert!(scar.ruin > 0 && scar.fallout > 0);
    assert!(
        st(&world).nuclear.scars.len() > 1,
        "fallout crosses borders"
    );
    assert!(st(&world).partners(&id("USA"), Pact::Alliance).is_empty());
    assert!(st(&world).trade.against(&id("USA")).count() >= 3);
    assert!(
        !st(&world)
            .statecraft
            .treaties
            .iter()
            .any(|t| t.binds(&id("USA")))
    );
    round_trip(&world, &content);
    // Years later it still lies on the land and on the name.
    run(&mut world, &content, 1100);
    assert!(st(&world).nuclear.scars["IRN"].fallout > 0);
    assert!(world.infamy(&id("USA")) >= 50);
}

#[test]
fn bombers_can_be_called_back_and_missiles_cannot() {
    let (content, mut world) = campaign("USA");
    war(&mut world, "USA", "IRN", 0);
    let mut sent = false;
    for _ in 0..40 {
        arms(&mut world, "USA").refused_until = None;
        strike(
            &mut world,
            &content,
            "IRN",
            NuclearStrike::Tactical,
            NuclearLeg::Air,
        );
        ok(&mut world, &content, NuclearOrder::Launch);
        if let Some(f) = st(&world).nuclear.flights.first().map(|f| f.id) {
            round_trip(&world, &content);
            ok(
                &mut world,
                &content,
                NuclearOrder::RecallBombers { flight: f },
            );
            sent = true;
            break;
        }
        run(&mut world, &content, 1);
    }
    assert!(sent);
    run(&mut world, &content, 3);
    assert!(st(&world).nuclear.strikes.is_empty());
}

#[test]
fn a_general_exchange_ends_in_an_epilogue_not_a_victory() {
    let (content, mut world) = campaign("USA");
    war(&mut world, "USA", "RUS", 0);
    // A country already hurt: any answer now breaks the state.
    let scar = state(&mut world).nuclear.scars.entry("USA".into());
    scar.or_default().ruin = 45;
    let n = arms(&mut world, "RUS");
    n.doctrine = NuclearDoctrine::LaunchOnWarning;
    let mut tries = 0;
    while st(&world).nuclear.strikes.is_empty() {
        tries += 1;
        assert!(tries < 60);
        arms(&mut world, "USA").refused_until = None;
        if of(&world, "USA").prepared.is_none() {
            strike(
                &mut world,
                &content,
                "RUS",
                NuclearStrike::General,
                NuclearLeg::Land,
            );
        }
        ok(&mut world, &content, NuclearOrder::Launch);
        if st(&world).nuclear.strikes.is_empty() {
            run(&mut world, &content, 1);
        }
    }
    for _ in 0..12 {
        let struck = st(&world)
            .nuclear
            .matters
            .iter()
            .find(|m| matches!(m.kind, NuclearMatterKind::Struck { .. }))
            .map(|m| m.id);
        if let Some(matter) = struck {
            ok(
                &mut world,
                &content,
                NuclearOrder::Answer {
                    matter,
                    choice: NuclearChoice::HoldFire,
                },
            );
        }
        run(&mut world, &content, 1);
    }
    assert!(
        !st(&world)
            .wars
            .iter()
            .any(|w| w.opposes(&id("USA"), &id("RUS")))
    );
    let end = st(&world)
        .concluded
        .iter()
        .rev()
        .find(|w| w.attacker == id("USA"))
        .unwrap();
    assert!(end.winner.is_none(), "nobody wins");
    assert!(st(&world).nuclear.winter > 20);
    assert!(
        st(&world)
            .nuclear
            .strikes
            .iter()
            .any(|r| r.target == id("USA"))
    );
    let m = st(&world)
        .nuclear
        .matters
        .iter()
        .find(|m| matches!(m.kind, NuclearMatterKind::Epilogue { .. }))
        .cloned()
        .expect("an epilogue");
    ok(
        &mut world,
        &content,
        NuclearOrder::Answer {
            matter: m.id,
            choice: NuclearChoice::GoOn,
        },
    );
    run(&mut world, &content, 400);
    round_trip(&world, &content);
}

#[test]
fn a_strike_on_a_protected_ally_calls_the_protector() {
    let (content, mut world) = campaign("USA");
    let f = world.nuclear_forecast(
        &content,
        &id("CHN"),
        &id("DEU"),
        NuclearStrike::General,
        NuclearLeg::Land,
    );
    assert_eq!(f.answered_by, Some(id("USA")));
    assert!(f.answer > 0);
    // Without the promise nobody answers for them.
    arms(&mut world, "USA").policy.umbrella.clear();
    arms(&mut world, "GBR").policy.umbrella.clear();
    arms(&mut world, "FRA").policy.umbrella.clear();
    let bare = world.nuclear_forecast(
        &content,
        &id("CHN"),
        &id("DEU"),
        NuclearStrike::General,
        NuclearLeg::Land,
    );
    assert!(bare.answer < f.answer);
}

#[test]
fn the_council_can_send_inspectors_and_call_a_conference() {
    let (content, mut world) = campaign("USA");
    programme(&mut world, "BRA", ProgrammeStage::BuildUp);
    arms(&mut world, "BRA").policy.inspectors = false;
    expose(&mut world, "BRA");
    let table = |motion| StrategyAction::Statecraft(StatecraftOrder::TableMotion { motion });
    for motion in [
        Motion::NuclearInspection { target: id("BRA") },
        Motion::TestBanAppeal,
        Motion::DisarmamentConference,
    ] {
        world
            .strategy_quote(&content, &id("USA"), &table(motion.clone()))
            .unwrap_or_else(|e| panic!("{motion:?}: {e}"));
        assert!(!motion_text(&content, &motion).is_empty());
        for voter in ["RUS", "BRA", "FRA"] {
            world.council_stance(&content, &motion, Some(&id("USA")), voter);
        }
    }
    act(&mut world, &content, table(Motion::DisarmamentConference));
    run(&mut world, &content, 60);
}

#[test]
fn governments_left_alone_keep_their_fingers_off() {
    for seed in [2000, 7] {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, id("ZAF"), seed).unwrap();
        run(&mut world, &content, 365 * 4);
        assert!(st(&world).nuclear.strikes.is_empty());
        assert!(world.nuclear_powers().len() <= 7);
    }
}

#[test]
fn replays_and_invalid_records_are_handled() {
    let (content, mut world) = campaign("FRA");
    let content2 = Content::grand_strategy_bundled().unwrap();
    let mut fresh = World::new(&content2, id("FRA"), 11).unwrap();
    fresh
        .issue(
            &content,
            Action::Strategy {
                action: nuclear(NuclearOrder::SetBudget {
                    budget: NuclearBudget::Lean,
                }),
            },
        )
        .unwrap();
    fresh.advance(&content, DaySpan::new(120)).unwrap();
    let again = persistence::replay(&fresh, &content).unwrap();
    assert_eq!(again.hash(), fresh.hash());
    // Saves from before this module fill themselves in on the next day.
    let mut old = world.clone();
    state(&mut old).nuclear = NuclearState::default();
    assert!(old.nuclear_power(&content, &id("FRA")));
    run(&mut old, &content, 1);
    assert_eq!(old.nuclear_powers().len(), 7);
    type Break = fn(&mut World);
    let cases: [Break; 7] = [
        |w| arms(w, "FRA").legs[0].quality = 200,
        |w| arms(w, "FRA").legs[1].strength = -1,
        |w| arms(w, "FRA").warning = 400,
        |w| arms(w, "FRA").policy.umbrella = vec![id("XXX")],
        |w| state(w).nuclear.winter = 900,
        |w| {
            state(w).nuclear.scars.insert(
                "DEU".into(),
                NuclearScar {
                    ruin: -4,
                    fallout: 0,
                },
            );
        },
        |w| {
            state(w).nuclear.smaller.insert(
                "ZZZ".into(),
                SmallerArsenal {
                    strength: 1,
                    declared: true,
                },
            );
        },
    ];
    for (i, broken) in cases.iter().enumerate() {
        let mut w = world.clone();
        broken(&mut w);
        assert!(w.validate(&content).is_err(), "case {i} passed");
    }
    run(&mut world, &content, 1);
}

#[test]
fn a_proven_programme_is_grounds_for_war_and_can_be_traded_away_at_the_table() {
    let (content, mut world) = campaign("USA");
    let (usa, irn) = (id("USA"), id("IRN"));
    programme(&mut world, "IRN", ProgrammeStage::Groundwork);
    let holds = |world: &World| {
        world
            .war_grounds(&content, &usa, &irn)
            .iter()
            .any(|g| g.kind == GroundKind::WeaponsProgramme)
    };
    let term = Demand::NuclearDisarmament;
    // What nobody has found out is neither a reason nor a term.
    assert!(!holds(&world));
    assert!(
        !world
            .possible_peace_demands(&content, &usa, &irn)
            .contains(&term)
    );
    expose(&mut world, "IRN");
    assert!(holds(&world));
    assert!(
        GroundKind::WeaponsProgramme
            .permits()
            .contains(&WarGoal::Disarm)
    );
    war(&mut world, "USA", "IRN", 95);
    let fight = st(&world).wars.last().unwrap().id;
    assert!(
        world
            .possible_peace_demands(&content, &usa, &irn)
            .contains(&term)
    );
    act(
        &mut world,
        &content,
        StrategyAction::Theatre(TheatreOrder::OfferSettlement {
            war: fight,
            demands: vec![term],
            concessions: vec![],
        }),
    );
    assert!(st(&world).war(fight).is_none(), "beaten, they sign");
    assert!(of(&world, "IRN").programme.is_none());
    assert!(news(&world, "gives up its nuclear weapons programme"));
}
