//! Fronts, formations, supply, regional campaigns, the nuclear ladder and settlements.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    let player = id(player);
    state(&mut world)
        .nations
        .get_mut(&player)
        .unwrap()
        .influence = INFLUENCE_CAP;
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn mine(world: &World) -> &HighCommand {
    &st(world).theatre.commands[&world.player]
}
fn issue(world: &mut World, content: &Content, action: StrategyAction) -> Quote {
    let quote = world
        .strategy_quote(content, &world.player, &action)
        .unwrap_or_else(|e| panic!("{action:?}: {e}"));
    let player = world.player.clone();
    let before = st(world).nations[&player].influence;
    let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
    let newest = world.events.last().cloned();
    world.issue(content, Action::Strategy { action }).unwrap();
    assert!(
        world.events.last() != newest.as_ref(),
        "orders are reported"
    );
    if !refused {
        let spent = before - st(world).nations[&player].influence;
        assert_eq!(spent, quote.influence * 100);
    }
    assert!(
        !quote.lines.is_empty(),
        "every order states its consequences"
    );
    world.validate(content).unwrap();
    quote
}
fn ok(world: &mut World, content: &Content, order: TheatreOrder) -> Quote {
    issue(world, content, StrategyAction::Theatre(order))
}
fn no(world: &mut World, content: &Content, order: TheatreOrder, reason: &str) {
    let before = world.hash();
    let action = StrategyAction::Theatre(order);
    let error = world
        .issue(content, Action::Strategy { action })
        .unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
    assert_eq!(world.hash(), before, "a rejected order changes nothing");
}
fn advance(world: &mut World, content: &Content, days: u32) {
    for _ in 0..days {
        world.advance(content, DaySpan::new(1)).unwrap();
        world.validate(content).unwrap();
    }
}
fn declare(world: &mut World, content: &Content, target: &str, goal: WarGoal) -> u64 {
    issue(
        world,
        content,
        StrategyAction::DeclareWar {
            target: id(target),
            goal,
        },
    );
    let me = world.player.clone();
    st(world).wars.iter().find(|w| w.attacker == me).unwrap().id
}
fn main_front(world: &World, war: u64) -> &Front {
    st(world).theatre.fronts_of(war).next().unwrap()
}
fn invade(target: &str) -> TheatreOrder {
    TheatreOrder::Invade {
        target: target.into(),
    }
}
fn set_score(world: &mut World, war: u64, score: i32) {
    let war = state(world).wars.iter_mut().find(|w| w.id == war).unwrap();
    war.score = score;
}

#[test]
fn every_power_opens_with_a_high_command_that_adds_up() {
    let (content, world) = campaign("GBR");
    let mut names = std::collections::BTreeSet::new();
    for (country, command) in &st(&world).theatre.commands {
        assert!((3..=8).contains(&command.formations.len()), "{country:?}");
        let strengths = world.formation_strengths(country);
        for branch in Branch::ALL {
            let total: i32 = command
                .formations
                .iter()
                .zip(&strengths)
                .filter(|(f, _)| f.kind.branch() == *branch)
                .map(|(_, s)| s)
                .sum();
            assert_eq!(total, st(&world).nations[country].force(*branch));
        }
        for f in &command.formations {
            assert!(!f.commander.name.is_empty());
            assert!(
                names.insert((country.clone(), f.commander.name.clone())),
                "{} is named twice",
                f.commander.name
            );
        }
    }
    assert_eq!(st(&world).theatre.commands.len(), content.countries.len());
    world.validate(&content).unwrap();
}

#[test]
fn formations_refit_change_command_and_exercise() {
    let (content, mut world) = campaign("GBR");
    let first = mine(&world).formations[0].clone();
    no(
        &mut world,
        &content,
        TheatreOrder::Reorganise {
            formation: first.id,
            kind: FormationKind::Carrier,
        },
        "cannot change its branch",
    );
    no(
        &mut world,
        &content,
        TheatreOrder::Reorganise {
            formation: 99,
            kind: FormationKind::Infantry,
        },
        "No such formation",
    );
    let reform = TheatreOrder::Reorganise {
        formation: first.id,
        kind: FormationKind::Special,
    };
    let quote = ok(&mut world, &content, reform);
    assert!(quote.cash.0 > 0 && quote.days == Some(REFIT_DAYS));
    no(
        &mut world,
        &content,
        TheatreOrder::Reorganise {
            formation: first.id,
            kind: FormationKind::Infantry,
        },
        "Refitting until",
    );
    let promised = ok(
        &mut world,
        &content,
        TheatreOrder::ReplaceCommander {
            formation: first.id,
        },
    );
    let now = &mine(&world).formations[0].commander;
    assert_ne!(now.name, first.commander.name);
    assert!(
        promised.lines[0].starts_with(&now.name),
        "the quote names the successor"
    );
    let before = mine(&world).formations[1].organisation;
    ok(&mut world, &content, TheatreOrder::Exercise);
    assert!(mine(&world).formations[1].organisation > before);
    no(
        &mut world,
        &content,
        TheatreOrder::Exercise,
        "next exercise",
    );
    no(
        &mut world,
        &content,
        TheatreOrder::AssignFormation {
            formation: first.id,
            post: Some(12),
        },
        "no operation there",
    );
    advance(&mut world, &content, REFIT_DAYS);
    let f = &mine(&world).formations[0];
    assert_eq!((f.kind, f.refit_until), (FormationKind::Special, None));
}

#[test]
fn doctrine_takes_time_and_switching_costs_everything_learned() {
    let (content, mut world) = campaign("GBR");
    let study = |path| TheatreOrder::StudyDoctrine { path };
    let same = ok(&mut world, &content, study(Doctrine::Manoeuvre));
    assert_eq!(same.influence, DOCTRINE_COST[1].0);
    no(&mut world, &content, study(Doctrine::Depth), "busy until");
    advance(&mut world, &content, same.days.unwrap());
    assert_eq!(mine(&world).steps, 2);
    let me = world.player.clone();
    state(&mut world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let other = ok(&mut world, &content, study(Doctrine::Depth));
    assert_eq!(other.influence, DOCTRINE_COST[0].0 + DOCTRINE_SWITCH);
    advance(&mut world, &content, other.days.unwrap());
    let command = mine(&world);
    assert_eq!(
        (command.doctrine, command.steps),
        (Some(Doctrine::Depth), 1)
    );
}

#[test]
fn production_fills_the_stores_at_a_price() {
    let (content, mut world) = campaign("GBR");
    let set = |level| TheatreOrder::SetProduction { level };
    no(&mut world, &content, set(Production::Standard), "already");
    no(&mut world, &content, set(Production::Total), "needs a war");
    let me = world.player.clone();
    let drain = |w: &mut World| {
        let c = state(w).theatre.commands.get_mut(&me).unwrap();
        (c.equipment, c.fuel) = (10, 10);
    };
    drain(&mut world);
    let mut slow = world.clone();
    let before = world.strategy_income(&content, &world.player).0;
    ok(&mut world, &content, set(Production::Priority));
    assert!(world.strategy_income(&content, &world.player).0 < before);
    advance(&mut world, &content, 35);
    advance(&mut slow, &content, 35);
    assert!(mine(&world).equipment > mine(&slow).equipment);
    assert!(mine(&slow).equipment > 10);
}

#[test]
fn fronts_open_where_the_powers_meet() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    let front = main_front(&world, war).clone();
    assert_eq!(
        (front.kind, front.terrain),
        (FrontKind::Land, Terrain::Jungle)
    );
    let posted = |w: &World| mine(w).formations.iter().all(|f| f.post == Some(front.id));
    assert!(posted(&world), "the staff sends everyone to the only front");

    let (content, mut world) = campaign("USA");
    let war = declare(&mut world, &content, "CUB", WarGoal::Humiliate);
    assert_eq!(main_front(&world, war).kind, FrontKind::Landing);
    assert!(st(&world).theatre.fronts_of(war).count() <= MAX_FRONTS);
}

#[test]
fn front_orders_change_the_odds_the_battles_and_the_price() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    let front = main_front(&world, war).id;
    let set = |order| TheatreOrder::SetFrontOrder { front, order };
    let odds = |w: &World| w.front_report(&content, front).unwrap().odds;
    ok(&mut world, &content, set(Some(FrontOrder::Hold)));
    let hold = odds(&world);
    let all_out = ok(&mut world, &content, set(Some(FrontOrder::AllOut)));
    assert_eq!(all_out.influence, 15);
    assert!(odds(&world) >= hold);
    no(
        &mut world,
        &content,
        set(Some(FrontOrder::AllOut)),
        "already the orders",
    );
    ok(&mut world, &content, set(None));

    // The same week fought twice: attacking wins ground and costs more.
    let mut calm = world.clone();
    ok(&mut calm, &content, set(Some(FrontOrder::Hold)));
    ok(&mut world, &content, set(Some(FrontOrder::AllOut)));
    advance(&mut calm, &content, 28);
    advance(&mut world, &content, 28);
    let (a, b) = (st(&world).war(war).unwrap(), st(&calm).war(war).unwrap());
    assert!(a.score > b.score, "{} against {}", a.score, b.score);
    assert!(a.attacker_losses > b.attacker_losses);
    let action = main_front(&world, war).actions.last().unwrap();
    assert!((2..=98).contains(&action.odds) && !action.reasons.is_empty());

    // Falling back always gives ground, and saves lives.
    let mut retreat = calm.clone();
    ok(&mut retreat, &content, set(Some(FrontOrder::FallBack)));
    let before = main_front(&retreat, war).progress;
    advance(&mut retreat, &content, 7);
    assert!(main_front(&retreat, war).progress < before);
}

#[test]
fn supply_and_planning_matter_and_are_explained() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    let front = main_front(&world, war).id;
    let report = |w: &World| w.front_report(&content, front).unwrap();
    let full = report(&world);
    let me = world.player.clone();
    let c = state(&mut world).theatre.commands.get_mut(&me).unwrap();
    (c.equipment, c.fuel) = (0, 0);
    let empty = report(&world);
    assert!(empty.sides[0].supply < full.sides[0].supply);
    assert!(empty.sides[0].power < full.sides[0].power);
    assert!(
        empty.sides[0]
            .supply_reasons
            .iter()
            .any(|(l, v)| l == "Equipment stores" && *v < 0)
    );
    ok(
        &mut world,
        &content,
        TheatreOrder::SetFrontOrder {
            front,
            order: Some(FrontOrder::Hold),
        },
    );
    advance(&mut world, &content, 28);
    assert!(
        main_front(&world, war).planning[0] >= 12,
        "holding builds a plan"
    );
}

#[test]
fn blockades_need_the_sea_and_hurt() {
    let (content, mut world) = campaign("USA");
    let war = declare(&mut world, &content, "CUB", WarGoal::Humiliate);
    let set = |impose| TheatreOrder::Blockade { war, impose };
    no(&mut world, &content, set(false), "no blockade to lift");
    let before = world.strategy_income(&content, &id("CUB")).0;
    state(&mut world)
        .theatre
        .rooms
        .get_mut(&war)
        .unwrap()
        .sea_control = 80;
    ok(&mut world, &content, set(true));
    assert!(world.blockaded(&id("CUB")).is_some());
    assert!(world.strategy_income(&content, &id("CUB")).0 < before);
    // Losing the sea ends it.
    let me = world.player.clone();
    state(&mut world).nations.get_mut(&me).unwrap().navy = 0;
    state(&mut world)
        .theatre
        .rooms
        .get_mut(&war)
        .unwrap()
        .sea_control = 5;
    advance(&mut world, &content, 7);
    assert!(world.blockaded(&id("CUB")).is_none());

    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    state(&mut world)
        .theatre
        .rooms
        .get_mut(&war)
        .unwrap()
        .sea_control = 0;
    let order = TheatreOrder::Blockade { war, impose: true };
    no(&mut world, &content, order, "command of the sea");
}

#[test]
fn a_campaign_ends_in_occupation_and_every_way_out_works() {
    let (content, mut world) = campaign("USA");
    no(
        &mut world,
        &content,
        invade("ATLANTIS"),
        "Unknown regional state",
    );
    let forecast = world
        .campaign_forecast(&content, &world.player, "HTI")
        .unwrap();
    assert!(forecast.odds > 80 && forecast.weeks.is_some());
    let prestige = st(&world).nations[&id("USA")].prestige;
    ok(&mut world, &content, invade("HTI"));
    assert!(st(&world).nations[&id("USA")].prestige < prestige);
    no(
        &mut world,
        &content,
        invade("GTM"),
        "One campaign at a time",
    );
    assert!(
        world
            .strategy_quote(
                &content,
                &id("FRA"),
                &StrategyAction::Intervene {
                    target: "HTI".into()
                }
            )
            .unwrap_err()
            .contains("fighting in")
    );
    let campaign = st(&world).theatre.campaigns[0].id;
    ok(
        &mut world,
        &content,
        TheatreOrder::SetCampaignPace {
            campaign,
            pace: CampaignPace::Storm,
        },
    );
    advance(&mut world, &content, 120);
    assert_eq!(world.holder_of("HTI"), Some((id("USA"), false)));
    assert!(world.garrison_points(&id("USA")) > 0);
    assert!(st(&world).minors["HTI"].influence[&id("USA")] == 100);

    let here = || "HTI".to_string();
    no(
        &mut world,
        &content,
        TheatreOrder::Annex { state: here() },
        "Integration must reach 100",
    );
    no(
        &mut world,
        &content,
        TheatreOrder::MakeProtectorate {
            state: "PAN".into(),
        },
        "You do not hold",
    );
    let heavy = TheatreOrder::SetGarrison {
        state: here(),
        level: Garrison::Heavy,
    };
    ok(&mut world, &content, heavy);

    let calm = |w: &mut World, resistance, integration| {
        let h = state(w).theatre.holdings.get_mut("HTI").unwrap();
        (h.resistance, h.integration) = (resistance, integration);
    };
    let mut fresh = world.clone();
    ok(
        &mut fresh,
        &content,
        TheatreOrder::Release { state: here() },
    );
    assert_eq!(fresh.holder_of("HTI"), None);
    assert_eq!(fresh.garrison_points(&id("USA")), 0);

    let mut client = world.clone();
    calm(&mut client, 10, 0);
    no(
        &mut client,
        &content,
        TheatreOrder::MakeProtectorate { state: here() },
        "needs time",
    );
    advance(&mut client, &content, PROTECTORATE_DAYS);
    calm(&mut client, 10, 0);
    ok(
        &mut client,
        &content,
        TheatreOrder::MakeProtectorate { state: here() },
    );
    assert_eq!(st(&client).minors["HTI"].sphere, Some(id("USA")));
    assert_eq!(client.holder_of("HTI"), None);

    calm(&mut world, 60, 0);
    let join = |on| TheatreOrder::Integrate { state: here(), on };
    no(&mut world, &content, join(true), "Resistance must fall");
    calm(&mut world, 10, 0);
    ok(&mut world, &content, join(true));
    advance(&mut world, &content, 60);
    assert!(st(&world).theatre.holdings["HTI"].integration > 0);
    calm(&mut world, 10, 100);
    let me = world.player.clone();
    state(&mut world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let income = |w: &World| w.strategy_income(&content, &id("USA")).1;
    ok(&mut world, &content, TheatreOrder::Annex { state: here() });
    assert_eq!(world.holder_of("HTI"), Some((id("USA"), true)));
    assert!(
        income(&world)
            .iter()
            .any(|(l, v)| l == "Annexed territories" && *v > 0)
    );
    no(
        &mut world,
        &content,
        TheatreOrder::Annex { state: here() },
        "already annexed",
    );
    advance(&mut world, &content, 35);
}

#[test]
fn weak_armies_fail_and_can_leave() {
    let (content, mut world) = campaign("CUB");
    let hard = world
        .campaign_forecast(&content, &world.player, "MEX")
        .unwrap();
    assert!(hard.weeks.is_none() && hard.odds < 30, "{hard:?}");
    ok(&mut world, &content, invade("MEX"));
    let mut left = world.clone();
    let campaign = st(&left).theatre.campaigns[0].id;
    ok(&mut left, &content, TheatreOrder::Withdraw { campaign });
    assert!(st(&left).theatre.campaigns.is_empty());
    assert!(mine(&left).formations.iter().all(|f| f.post.is_none()));
    advance(&mut world, &content, 200);
    assert!(st(&world).theatre.campaigns.is_empty(), "it collapses");
    assert_eq!(world.holder_of("MEX"), None);
}

#[test]
fn harsh_occupations_can_be_thrown_out() {
    let (content, mut world) = campaign("USA");
    ok(&mut world, &content, invade("HTI"));
    advance(&mut world, &content, 150);
    let mut freed = false;
    for _ in 0..60 {
        let Some(h) = state(&mut world).theatre.holdings.get_mut("HTI") else {
            freed = true;
            break;
        };
        (h.resistance, h.garrison, h.bitterness) = (95, Garrison::Light, 60);
        advance(&mut world, &content, 30);
    }
    assert!(freed, "a rising succeeds sooner or later");
}

#[test]
fn a_prepared_case_makes_force_cheaper() {
    let (content, mut world) = campaign("GBR");
    let quote = |w: &World| {
        let target = id("MMR");
        let goal = WarGoal::Humiliate;
        w.strategy_quote(
            &content,
            &w.player,
            &StrategyAction::DeclareWar { target, goal },
        )
        .unwrap()
        .influence
    };
    let case = || TheatreOrder::BuildCase {
        target: "MMR".into(),
    };
    let before = world.pretext_total(&content, &world.player, "MMR");
    ok(&mut world, &content, case());
    no(&mut world, &content, case(), "will be ready");
    no(
        &mut world,
        &content,
        TheatreOrder::BuildCase {
            target: "GBR".into(),
        },
        "another government",
    );
    let pending = world.pretext_total(&content, &world.player, "MMR");
    assert!(pending < before + CASE_VALUE, "the case is not ready yet");
    advance(&mut world, &content, CASE_DAYS);
    let now = world.pretext(&content, &world.player, "MMR");
    assert!(
        now.iter()
            .any(|(l, v)| l == "Prepared case" && *v == CASE_VALUE)
    );
    assert_eq!(quote(&world), 30);
    no(&mut world, &content, case(), "holds until");
}

#[test]
fn nuclear_wars_climb_a_ladder_that_warns_at_every_step() {
    let (content, mut world) = campaign("USA");
    let war = declare(&mut world, &content, "RUS", WarGoal::Humiliate);
    let defy = TheatreOrder::Defy { war };
    let step = |w: &World| st(w).theatre.rooms[&war].ladder;
    no(&mut world, &content, defy.clone(), "below Alert");
    advance(&mut world, &content, 7);
    assert_eq!(step(&world), 1);
    for (score, rung) in [(35, 2), (52, 3)] {
        set_score(&mut world, war, score);
        advance(&mut world, &content, 7);
        assert_eq!(step(&world), rung);
        let warned = world.events.iter().rev().take(20);
        assert!(
            warned
                .clone()
                .any(|e| e.important && e.text.contains(ladder_name(rung)))
        );
    }
    // Left alone, the war stops at the standoff.
    let mut calm = world.clone();
    set_score(&mut calm, war, 75);
    advance(&mut calm, &content, 7);
    assert!(st(&calm).wars.is_empty());
    assert!(st(&calm).concluded[0].outcome.contains("standoff"));

    ok(&mut world, &content, defy);
    set_score(&mut world, war, 75);
    advance(&mut world, &content, 7);
    assert_eq!(step(&world), 4);
    let begged = st(&world).proposals.iter().any(|p| {
        p.from == id("RUS")
            && matches!(
                p.kind,
                ProposalKind::Peace {
                    terms: PeaceTerms::White,
                    ..
                }
            )
    });
    assert!(begged, "the losing side asks for peace");

    let mut wise = world.clone();
    ok(&mut wise, &content, TheatreOrder::StandDown { war });
    set_score(&mut wise, war, 75);
    advance(&mut wise, &content, 7);
    assert!(st(&wise).concluded[0].outcome.contains("standoff"));

    for _ in 0..NUCLEAR_BRINK_DAYS / 7 {
        if st(&world).war(war).is_some() {
            set_score(&mut world, war, 80);
            advance(&mut world, &content, 7);
        }
    }
    let end = &st(&world).concluded[0];
    assert!(end.outcome.contains("Nobody won") && end.winner.is_none());
    assert!(st(&world).tension >= 90);
    for side in ["USA", "RUS"] {
        let n = &st(&world).nations[&id(side)];
        assert!(n.exhaustion > 95 && world.strategy_income(&content, &id(side)).0 < 0);
    }
    advance(&mut world, &content, 60);
}

#[test]
fn settlements_price_terms_explain_answers_and_counter() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Reparations);
    let offer = |demands: Vec<Demand>, concessions: Vec<Demand>| TheatreOrder::OfferSettlement {
        war,
        demands,
        concessions,
    };
    let greedy = vec![Demand::Goal(WarGoal::Client), Demand::Realign];
    let release = Demand::ReleaseClient { country: id("USA") };
    no(
        &mut world,
        &content,
        offer(vec![release], vec![]),
        "no such client",
    );
    no(
        &mut world,
        &content,
        offer(vec![Demand::Realign, Demand::Realign], vec![]),
        "asked for twice",
    );
    no(
        &mut world,
        &content,
        offer(
            vec![Demand::Goal(WarGoal::Humiliate)],
            vec![Demand::Goal(WarGoal::Reparations)],
        ),
        "Both sides cannot win",
    );
    set_score(&mut world, war, 72);
    let sees = |w: &World, d: &[Demand]| {
        let war = st(w).war(war).unwrap();
        w.settlement_acceptance(&content, war, &id("IND"), d, &[])
    };
    assert!(sees(&world, &[Demand::Realign]).score() > sees(&world, &greedy).score());
    let quote = ok(&mut world, &content, offer(greedy.clone(), vec![]));
    assert!(!quote.acceptance.unwrap().accepted());
    let counter = st(&world).theatre.offers[0].clone();
    assert_eq!(counter.concessions, vec![Demand::Realign]);
    no(
        &mut world,
        &content,
        offer(vec![], vec![]),
        "not talking until",
    );

    let mut signed = world.clone();
    let answer = |accept| TheatreOrder::AnswerSettlement {
        offer: counter.id,
        accept,
    };
    ok(&mut signed, &content, answer(true));
    assert!(st(&signed).wars.is_empty());
    assert_eq!(st(&signed).concluded[0].winner, Some(id("IND")));
    assert!(st(&signed).has_pact(&id("IND"), &id("MMR"), Pact::Nonaggression));
    assert!(st(&signed).theatre.fronts.is_empty() && st(&signed).theatre.rooms.is_empty());
    let sore = st(&signed).theatre.grievances.iter();
    assert!(
        sore.clone()
            .any(|g| g.holder == id("MMR") && g.against == id("IND"))
    );

    ok(&mut world, &content, answer(false));
    assert!(st(&world).theatre.offers.is_empty() && st(&world).war(war).is_some());
}

#[test]
fn regional_states_change_hands_at_the_table_but_powers_keep_land_nobody_took() {
    let (content, mut world) = campaign("CHN");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    let m = state(&mut world).minors.get_mut("LAO").unwrap();
    // Two outsiders hold a share as well: the new patron must not push the total past 100.
    m.influence = [(id("MMR"), 50), (id("RUS"), 25), (id("USA"), 25)].into();
    m.sphere = Some(id("MMR"));
    set_score(&mut world, war, 95);
    let cede = Demand::Cede {
        state: "LAO".into(),
    };
    let choices = world.possible_peace_demands(&content, &id("CHN"), &id("MMR"));
    assert!(choices.contains(&cede));
    assert!(choices.iter().all(|d| match d {
        Demand::Cede { state } | Demand::Withdraw { state } =>
            !st(&world).nations.contains_key(&CountryId(state.clone())),
        Demand::CedeProvince { .. } => false,
        _ => true,
    }));
    let quote = ok(
        &mut world,
        &content,
        TheatreOrder::OfferSettlement {
            war,
            demands: vec![cede],
            concessions: vec![],
        },
    );
    assert!(quote.acceptance.unwrap().accepted());
    assert_eq!(st(&world).minors["LAO"].sphere, Some(id("CHN")));
    let shares = &st(&world).minors["LAO"].influence;
    assert_eq!(shares[&id("CHN")], 70);
    assert!(shares.values().sum::<i32>() <= 100, "{shares:?}");
}

#[test]
fn a_war_with_every_part_in_motion_saves_and_replays_exactly() {
    let (content, mut world) = campaign("USA");
    ok(&mut world, &content, invade("HTI"));
    let war = declare(&mut world, &content, "CUB", WarGoal::Humiliate);
    no(
        &mut world,
        &content,
        invade("GTM"),
        "One campaign at a time",
    );
    let campaign = st(&world).theatre.campaigns[0].id;
    let away = mine(&world)
        .formations
        .iter()
        .any(|f| f.post == Some(campaign) && f.kind.branch() == Branch::Army);
    assert!(away, "a new war does not empty the campaign");
    let front = main_front(&world, war).id;
    let formation = mine(&world).formations[0].id;
    for order in [
        TheatreOrder::SetFrontOrder {
            front,
            order: Some(FrontOrder::Push),
        },
        TheatreOrder::AssignFormation {
            formation,
            post: Some(front),
        },
        TheatreOrder::SetProduction {
            level: Production::Priority,
        },
        TheatreOrder::StudyDoctrine {
            path: Doctrine::Manoeuvre,
        },
        TheatreOrder::BuildCase {
            target: "GTM".into(),
        },
    ] {
        ok(&mut world, &content, order);
    }
    assert!(mine(&world).formations[0].pinned);
    advance(&mut world, &content, 25);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut copy = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(copy, world);
    advance(&mut world, &content, 60);
    copy.advance(&content, DaySpan::new(60)).unwrap();
    assert_eq!(copy.hash(), world.hash());
}

#[test]
fn an_unattended_world_uses_its_armies_without_burning_down() {
    let content = Content::grand_strategy_bundled().unwrap();
    // Six quiet years happen in one world in seven; three such worlds at once should not.
    let wars: Vec<usize> = std::thread::scope(|scope| {
        let runs: Vec<_> = [("BRA", 2000), ("BRA", 2001), ("BRA", 2002)]
            .into_iter()
            .map(|(player, seed)| {
                let content = &content;
                scope.spawn(move || {
                    let mut world = World::new(content, id(player), seed).unwrap();
                    for _ in 0..72 {
                        world.advance(content, DaySpan::new(30)).unwrap();
                        world.validate(content).unwrap();
                    }
                    let s = st(&world);
                    let wars = s.wars.len() + s.concluded.len();
                    assert!(wars <= 10, "{seed}: {wars} wars in six years");
                    let steps = |s: &StrategyState| -> i32 {
                        s.theatre.commands.values().map(|c| c.steps).sum()
                    };
                    let opening = steps(st(&World::new(content, id(player), seed).unwrap()));
                    assert!(steps(s) > opening, "{seed}: governments study doctrine");
                    let us = s
                        .concluded
                        .iter()
                        .filter(|w| w.attacker == id("USA"))
                        .count();
                    assert!(us <= 3, "{seed}: {us} American wars");
                    assert!(s.theatre.commands.values().any(|c| c.exercised.is_some()));
                    wars
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    assert!(wars.iter().sum::<usize>() >= 1, "nobody fights anywhere");
}
