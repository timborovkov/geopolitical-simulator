//! Memory, treaties, crises, the world council, organisations and intelligence.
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
fn sc(world: &World) -> &StatecraftState {
    &world.strategy.as_ref().unwrap().statecraft
}
fn craft(world: &mut World) -> &mut StatecraftState {
    &mut state(world).statecraft
}
fn fund(world: &mut World, code: &str) {
    state(world).nations.get_mut(&id(code)).unwrap().influence = INFLUENCE_CAP;
}
fn act(order: StatecraftOrder) -> Action {
    Action::Strategy {
        action: StrategyAction::Statecraft(order),
    }
}
fn quote(world: &World, content: &Content, order: &StatecraftOrder) -> Result<Quote, String> {
    world.strategy_quote(
        content,
        &world.player,
        &StrategyAction::Statecraft(order.clone()),
    )
}
/// Issue an order and check that it charges exactly what the quote said.
fn ok(world: &mut World, content: &Content, order: StatecraftOrder) -> Quote {
    let me = world.player.clone();
    let quote = quote(world, content, &order).unwrap_or_else(|e| panic!("{order:?}: {e}"));
    let before = world.strategy.as_ref().unwrap().nations[&me].influence;
    world.issue(content, act(order.clone())).unwrap();
    let after = world.strategy.as_ref().unwrap().nations[&me].influence;
    if quote.acceptance.as_ref().is_none_or(Acceptance::accepted) {
        assert_eq!(before - after, quote.influence * 100, "{order:?}");
    }
    world.validate(content).unwrap();
    quote
}
fn no(world: &mut World, content: &Content, order: StatecraftOrder, reason: &str) {
    let before = world.hash();
    let error = world.issue(content, act(order)).unwrap_err();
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
fn opinion(world: &mut World, a: &str, b: &str, value: i32) {
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    for r in &mut state(world).relations {
        if r.a.0 == x && r.b.0 == y {
            r.opinion = value;
        }
    }
}
fn prestige(world: &World, code: &str) -> i32 {
    world.strategy.as_ref().unwrap().nations[&id(code)].prestige
}
fn treaty(target: &str, give: Vec<TreatyArticle>, want: Vec<TreatyArticle>) -> StatecraftOrder {
    StatecraftOrder::ProposeTreaty {
        target: id(target),
        draft: TreatyDraft {
            give,
            want,
            years: 5,
            favour: false,
        },
    }
}
fn mv(crisis: u64, action: CrisisMove) -> StatecraftOrder {
    StatecraftOrder::Crisis { crisis, action }
}
/// Put a government in a crisis without waiting for one to happen.
fn crisis(world: &mut World, content: &Content, target: &str, demand: CrisisDemand) -> u64 {
    ok(
        world,
        content,
        StatecraftOrder::StartCrisis {
            target: id(target),
            demand,
        },
    );
    sc(world).crises.last().unwrap().id
}
fn at_brink(world: &mut World, crisis: u64) {
    let day = world.day.units();
    let c = craft(world)
        .crises
        .iter_mut()
        .find(|c| c.id == crisis)
        .unwrap();
    c.phase = CrisisPhase::Brink;
    c.phase_ends = CampaignDay::new(day + 20);
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}

/// The world opens with one treaty between other powers; this one is ours.
fn own_treaty<'a>(world: &'a World, code: &str) -> &'a Treaty {
    let mut list = sc(world).treaties.iter();
    list.find(|t| t.binds(&id(code))).unwrap()
}

#[test]
fn opinion_is_always_the_sum_of_its_reasons() {
    let (content, mut world) = campaign("GBR");
    advance(&mut world, &content, 40);
    world.add_infamy(&id("RUS"), 20, "A test of patience");
    let codes: Vec<CountryId> = world.countries.keys().cloned().collect();
    for a in &codes {
        for b in codes.iter().filter(|b| *b != a) {
            let parts = world.opinion_parts(&content, a, b);
            let sum: i32 = parts.iter().map(|p| p.1).sum();
            assert_eq!(sum, world.strategy.as_ref().unwrap().opinion(a, b));
            assert!(parts.iter().all(|p| p.1 != 0 && !p.0.is_empty()));
        }
    }
}

#[test]
fn treaties_are_signed_kept_renewed_and_broken() {
    use TreatyArticle as A;
    let (content, mut world) = campaign("GBR");
    let gift = treaty("FRA", vec![A::Investment], vec![]);
    let q = ok(&mut world, &content, gift);
    assert!(q.acceptance.unwrap().accepted());
    let t = own_treaty(&world, "GBR").clone();
    assert_eq!(
        (t.gives(&id("GBR")), t.gives(&id("FRA")).len()),
        (&[A::Investment][..], 0)
    );
    let source = |w: &World, c: &str| {
        w.strategy.as_ref().unwrap().nations[&id(c)]
            .modifiers
            .iter()
            .filter(|m| m.source == "Treaties in force" && m.kind == EffectKind::Income)
            .map(|m| m.amount)
            .sum::<i32>()
    };
    assert!(source(&world, "GBR") < 0 && source(&world, "FRA") > 0);
    // Another draft must wait, and renewal talks are far away.
    no(
        &mut world,
        &content,
        treaty("FRA", vec![A::Favour], vec![]),
        "will hear nothing new",
    );
    no(
        &mut world,
        &content,
        StatecraftOrder::RenewTreaty { treaty: t.id },
        "Renewal talks open",
    );
    round_trip(&world, &content);
    // Inside the renewal window the habit of keeping it helps.
    let day = world.day.units();
    let list = &mut craft(&mut world).treaties;
    let own = list.iter_mut().find(|t| t.binds(&id("GBR"))).unwrap();
    own.expires = CampaignDay::new(day + 100);
    ok(
        &mut world,
        &content,
        StatecraftOrder::RenewTreaty { treaty: t.id },
    );
    assert_eq!(
        own_treaty(&world, "GBR").expires.units(),
        day + 100 + 365 * 5
    );
    let (trust, infamy, pride) = (
        world.trust(&id("FRA"), &id("GBR")),
        world.infamy(&id("GBR")),
        prestige(&world, "GBR"),
    );
    let bystander = world.trust(&id("USA"), &id("GBR"));
    ok(
        &mut world,
        &content,
        StatecraftOrder::BreakTreaty { treaty: t.id },
    );
    assert!(sc(&world).treaties.iter().all(|t| !t.binds(&id("GBR"))));
    assert_eq!(world.trust(&id("FRA"), &id("GBR")), trust - 35);
    assert_eq!(world.trust(&id("USA"), &id("GBR")), bystander - 6);
    assert_eq!(world.infamy(&id("GBR")), infamy + 7);
    assert_eq!(prestige(&world, "GBR"), pride - 5);
    assert_eq!(source(&world, "GBR"), 0);
    no(
        &mut world,
        &content,
        StatecraftOrder::BreakTreaty { treaty: t.id },
        "no longer in force",
    );
}

#[test]
fn a_kept_treaty_ends_with_more_trust() {
    let (content, mut world) = campaign("GBR");
    ok(
        &mut world,
        &content,
        treaty("USA", vec![TreatyArticle::CouncilSupport], vec![]),
    );
    let day = world.day.units();
    let list = &mut craft(&mut world).treaties;
    let own = list.iter_mut().find(|t| t.binds(&id("GBR"))).unwrap();
    own.expires = CampaignDay::new(day + 2);
    let before = world.trust(&id("USA"), &id("GBR"));
    advance(&mut world, &content, 3);
    assert!(sc(&world).treaties.iter().all(|t| !t.binds(&id("GBR"))));
    assert!(world.trust(&id("USA"), &id("GBR")) >= before + 10);
}

#[test]
fn refusals_come_with_a_deal_that_would_work() {
    use TreatyArticle as A;
    let (content, mut world) = campaign("GBR");
    let draft = TreatyDraft {
        give: vec![],
        want: vec![A::BasingRights],
        years: 5,
        favour: false,
    };
    let (me, them) = (id("GBR"), id("USA"));
    let answer = world.treaty_acceptance(&content, &me, &them, &draft);
    assert!(!answer.accepted());
    assert!(answer.reasons.iter().any(|r| r.0 == "Nothing in return"));
    let better = world
        .treaty_counter(&content, &me, &them, &draft)
        .expect("a friendly power has a price");
    assert!(
        world
            .treaty_acceptance(&content, &me, &them, &better)
            .accepted()
    );
    ok(
        &mut world,
        &content,
        StatecraftOrder::ProposeTreaty {
            target: them,
            draft: better,
        },
    );
    // A refused draft costs a little influence and some patience.
    let spent = |w: &World| w.strategy.as_ref().unwrap().nations[&id("GBR")].influence;
    let before = spent(&world);
    ok(
        &mut world,
        &content,
        treaty("CHN", vec![], vec![A::PoliticalReform, A::BasingRights]),
    );
    assert!((0..=500).contains(&(before - spent(&world))));
    assert_eq!(
        sc(&world)
            .treaties
            .iter()
            .filter(|t| t.binds(&id("CHN")) && t.binds(&me))
            .count(),
        0
    );
    // Empty, oversized and repeated drafts are refused in words.
    for (order, reason) in [
        (treaty("IND", vec![], vec![]), "at least one article"),
        (
            treaty("IND", vec![A::Favour, A::Favour], vec![]),
            "listed twice",
        ),
        (treaty("GBR", vec![A::Favour], vec![]), "another government"),
    ] {
        no(&mut world, &content, order, reason);
    }
}

#[test]
fn favours_are_owed_called_in_and_spent() {
    use TreatyArticle as A;
    let (content, mut world) = campaign("GBR");
    opinion(&mut world, "GBR", "IND", 40);
    ok(
        &mut world,
        &content,
        treaty(
            "IND",
            vec![A::Investment, A::TechnologySharing],
            vec![A::Favour],
        ),
    );
    let (me, them) = (id("GBR"), id("IND"));
    assert_eq!(sc(&world).esteem(&me, &them).favours, 1);
    state(&mut world)
        .relations
        .iter_mut()
        .for_each(|r| r.cooldown_until = None);
    let ask = |favour| TreatyDraft {
        give: vec![],
        want: vec![A::CouncilSupport],
        years: 5,
        favour,
    };
    let plain = world.treaty_acceptance(&content, &me, &them, &ask(false));
    let called = world.treaty_acceptance(&content, &me, &them, &ask(true));
    assert!(called.score() > plain.score() + 20);
    ok(
        &mut world,
        &content,
        StatecraftOrder::ProposeTreaty {
            target: them.clone(),
            draft: ask(true),
        },
    );
    assert_eq!(sc(&world).esteem(&me, &them).favours, 0);
    no(
        &mut world,
        &content,
        StatecraftOrder::ProposeTreaty {
            target: id("BRA"),
            draft: ask(true),
        },
        "owes you no favour",
    );
}

#[test]
fn an_offer_waits_for_the_player_and_lapses() {
    let (content, mut world) = campaign("GBR");
    let expires = CampaignDay::new(world.day.units() + 20);
    let offer = |n| StatecraftOffer {
        id: n,
        from: id("JPN"),
        kind: StatecraftOfferKind::Treaty(TreatyDraft {
            give: vec![TreatyArticle::Investment],
            want: vec![TreatyArticle::CouncilSupport],
            years: 5,
            favour: false,
        }),
        expires,
    };
    state(&mut world).next_id += 3;
    let n = world.strategy.as_ref().unwrap().next_id;
    craft(&mut world).offers = vec![offer(n - 1), offer(n - 2)];
    ok(
        &mut world,
        &content,
        StatecraftOrder::AnswerOffer {
            offer: n - 1,
            accept: true,
        },
    );
    assert!(own_treaty(&world, "GBR").receives(&id("GBR")) == [TreatyArticle::Investment]);
    round_trip(&world, &content);
    advance(&mut world, &content, 21);
    assert!(sc(&world).offers.iter().all(|o| o.id != n - 2));
    no(
        &mut world,
        &content,
        StatecraftOrder::AnswerOffer {
            offer: n - 2,
            accept: true,
        },
        "withdrawn",
    );
}

#[test]
fn a_pledge_to_stay_out_binds_until_it_is_broken() {
    let (content, mut world) = campaign("GBR");
    let code = "NOR".to_string();
    {
        let m = state(&mut world).minors.get_mut(&code).unwrap();
        // Only the two rivals, so that their shares leave room whoever else courts Norway.
        m.influence.clear();
        m.influence.insert(id("GBR"), 30);
        m.influence.insert(id("RUS"), 30);
    }
    ok(
        &mut world,
        &content,
        treaty(
            "RUS",
            vec![TreatyArticle::NonInterference {
                state: code.clone(),
            }],
            vec![],
        ),
    );
    assert!(world.pledged_out(&id("GBR"), &code).is_some());
    let post = StrategyAction::AssignEnvoy {
        target: code.clone(),
    };
    let q = world.strategy_quote(&content, &id("GBR"), &post).unwrap();
    assert!(q.lines.iter().any(|l| l.contains("breaks your treaty")));
    let infamy = world.infamy(&id("GBR"));
    world
        .issue(&content, Action::Strategy { action: post })
        .unwrap();
    assert!(world.pledged_out(&id("GBR"), &code).is_none());
    assert_eq!(world.infamy(&id("GBR")), infamy + 7);
}

#[test]
fn a_crisis_can_be_settled_dropped_or_conceded() {
    let (content, mut world) = campaign("USA");
    opinion(&mut world, "CUB", "USA", -60);
    let start = StatecraftOrder::StartCrisis {
        target: id("CUB"),
        demand: CrisisDemand::RegimeConcession,
    };
    no(
        &mut world,
        &content,
        StatecraftOrder::StartCrisis {
            target: id("GBR"),
            demand: CrisisDemand::OpenMarket,
        },
        "",
    );
    let infamy = world.infamy(&id("USA"));
    let c = crisis(&mut world, &content, "CUB", CrisisDemand::RegimeConcession);
    assert!(world.infamy(&id("USA")) > infamy);
    round_trip(&world, &content);
    no(&mut world, &content, start.clone(), "already in a crisis");
    no(&mut world, &content, mv(c, CrisisMove::GoToWar), "brink");
    // One move, then a pause.
    let before = sc(&world).crisis(c).unwrap().escalation;
    ok(&mut world, &content, mv(c, CrisisMove::Mobilise));
    assert_eq!(sc(&world).crisis(c).unwrap().escalation, before + 14);
    no(
        &mut world,
        &content,
        mv(c, CrisisMove::BackChannel),
        "still sinking in",
    );
    let pride = prestige(&world, "USA");
    ok(&mut world, &content, mv(c, CrisisMove::GiveWay));
    assert_eq!(prestige(&world, "USA"), pride - 10);
    let last = sc(&world).settled_crises.last().unwrap();
    assert_eq!(last.end, CrisisEnd::StoodDown);
    no(&mut world, &content, start, "confronted Cuba recently");

    // The same demand met in full from the other chair.
    let (content, mut world) = campaign("CUB");
    opinion(&mut world, "CUB", "USA", -60);
    let elites = world.countries[&id("CUB")].elite_support;
    let mut draft = world.draft_crisis(
        &content,
        &id("USA"),
        &id("CUB"),
        &CrisisDemand::RegimeConcession,
    );
    state(&mut world).next_id += 1;
    draft.id = world.strategy.as_ref().unwrap().next_id - 1;
    let c = draft.id;
    craft(&mut world).crises.push(draft);
    let q = ok(&mut world, &content, mv(c, CrisisMove::GiveWay));
    assert!(q.lines[0].contains("You give in"));
    assert_eq!(world.countries[&id("CUB")].elite_support, elites - 18);
    assert!(
        sc(&world)
            .treaties
            .iter()
            .any(|t| { t.imposed && t.gives(&id("CUB")) == [TreatyArticle::PoliticalReform] })
    );
    assert_eq!(
        sc(&world).settled_crises.last().unwrap().end,
        CrisisEnd::Conceded
    );
}

#[test]
fn others_take_sides_for_reasons_and_promises_are_paid() {
    let (content, mut world) = campaign("USA");
    opinion(&mut world, "CUB", "USA", -60);
    let c = crisis(&mut world, &content, "CUB", CrisisDemand::RegimeConcession);
    let power = id("GBR");
    let lean = world.crisis_leaning(&content, sc(&world).crisis(c).unwrap(), &power);
    assert!(lean.score() > 0 && lean.reasons.iter().any(|r| r.0.contains("Allied")));
    let sway = CrisisMove::Sway {
        power: power.clone(),
        promise: TreatyArticle::Investment,
        favour: false,
    };
    let q = ok(&mut world, &content, mv(c, sway));
    assert!(q.acceptance.unwrap().accepted());
    assert_eq!(
        sc(&world).crisis(c).unwrap().claimant_backers,
        std::slice::from_ref(&power)
    );
    let strength = |w: &World, side| w.crisis_strength(&content, sc(w).crisis(c).unwrap(), side);
    assert!(strength(&world, true) > strength(&world, false));
    ok(&mut world, &content, mv(c, CrisisMove::GiveWay));
    assert!(
        sc(&world)
            .treaties
            .iter()
            .any(|t| { t.gives(&id("USA")) == [TreatyArticle::Investment] && t.binds(&power) })
    );
}

#[test]
fn compromise_costs_each_side_something() {
    let (content, mut world) = campaign("USA");
    opinion(&mut world, "CUB", "USA", -60);
    let c = crisis(&mut world, &content, "CUB", CrisisDemand::RegimeConcession);
    no(
        &mut world,
        &content,
        mv(c, CrisisMove::AcceptCompromise),
        "has not tabled",
    );
    {
        let x = craft(&mut world).crises.last_mut().unwrap();
        x.goodwill = 80;
        x.escalation = 60;
    }
    let (a, b) = (prestige(&world, "USA"), prestige(&world, "CUB"));
    let q = ok(&mut world, &content, mv(c, CrisisMove::OfferCompromise));
    assert!(q.acceptance.unwrap().accepted());
    assert_eq!(
        (prestige(&world, "USA"), prestige(&world, "CUB")),
        // A concession won at home counts for a little more abroad.
        (a + 6, b + 3)
    );
    assert_eq!(
        sc(&world).settled_crises.last().unwrap().end,
        CrisisEnd::Compromise
    );
}

#[test]
fn war_out_of_a_crisis_is_cheaper_than_war_out_of_the_blue() {
    let (content, mut world) = campaign("USA");
    opinion(&mut world, "CUB", "USA", -50);
    let mut blue = world.clone();
    let before = world.infamy(&id("USA"));
    let c = crisis(&mut world, &content, "CUB", CrisisDemand::RegimeConcession);
    ok(
        &mut world,
        &content,
        mv(
            c,
            CrisisMove::Sway {
                power: id("GBR"),
                promise: TreatyArticle::Investment,
                favour: false,
            },
        ),
    );
    at_brink(&mut world, c);
    ok(&mut world, &content, mv(c, CrisisMove::GoToWar));
    let war = world.strategy.as_ref().unwrap().wars[0].clone();
    assert!(war.attackers.contains(&id("GBR")), "backers fight");
    assert!(sc(&world).crises.is_empty());
    assert_eq!(sc(&world).stakes.len(), 1);
    round_trip(&world, &content);
    let through = world.infamy(&id("USA")) - before;

    blue.issue(
        &content,
        Action::Strategy {
            action: StrategyAction::DeclareWar {
                target: id("CUB"),
                goal: WarGoal::Humiliate,
            },
        },
    )
    .unwrap();
    // Standing sanctions already told the world about the quarrel; otherwise it is 28.
    assert_eq!(blue.infamy(&id("USA")), before + 22);
    assert!(through < 16, "a crisis is the legitimate road: {through}");

    // Victory also settles the demand that started it.
    state(&mut world).wars[0].score = 100;
    advance(&mut world, &content, 3);
    if world.strategy.as_ref().unwrap().wars.is_empty() {
        assert!(sc(&world).stakes.is_empty());
        assert!(sc(&world).treaties.iter().any(|t| t.imposed));
    }
}

#[test]
fn the_player_always_hears_the_clock() {
    let (content, mut world) = campaign("IRN");
    opinion(&mut world, "IRN", "SAU", -80);
    let mut draft = world.draft_crisis(
        &content,
        &id("SAU"),
        &id("IRN"),
        &CrisisDemand::StopProgramme,
    );
    state(&mut world).next_id += 1;
    draft.id = world.strategy.as_ref().unwrap().next_id - 1;
    let c = draft.id;
    draft.phase = CrisisPhase::Posturing;
    draft.phase_ends = CampaignDay::new(world.day.units() + 3);
    draft.claimant_nerve = 60;
    craft(&mut world).crises.push(draft);
    let important = |w: &World, text: &str| {
        w.events
            .iter()
            .any(|e| e.important && e.country == w.player && e.text.contains(text))
    };
    advance(&mut world, &content, 4);
    if sc(&world).crisis(c).is_some() {
        assert!(important(&world, "on the brink of war"));
        advance(&mut world, &content, 22);
    }
    if sc(&world).crisis(c).is_some() {
        assert!(important(&world, "One week left"));
    }
}

#[test]
fn the_council_counts_lobbies_vetoes_and_enforces() {
    let (content, mut world) = campaign("GBR");
    no(
        &mut world,
        &content,
        StatecraftOrder::TableMotion {
            motion: Motion::Sanctions { target: id("ZAF") },
        },
        "less than 25 infamy",
    );
    let table = |motion| StatecraftOrder::TableMotion { motion };
    ok(&mut world, &content, table(Motion::TradeRound));
    no(
        &mut world,
        &content,
        table(Motion::ArmsLimits),
        "One motion of your own",
    );
    let m = sc(&world).docket.last().unwrap().clone();
    let p = world.council_projection(&content, &m);
    let total: i32 = world
        .council_voters(&content)
        .iter()
        .map(|(_, votes)| votes)
        .sum();
    assert_eq!(p.yes + p.no + p.abstain, total);
    let score = |w: &World, voter: &str| {
        let m = sc(w).docket.iter().find(|x| x.id == m.id).unwrap().clone();
        w.council_projection(&content, &m)
            .delegations
            .iter()
            .find(|d| d.voter == voter)
            .unwrap()
            .reasons
            .score()
    };
    let before = score(&world, "africa");
    let lobby = StatecraftOrder::Lobby {
        motion: m.id,
        voter: "africa".into(),
        support: true,
        favour: false,
    };
    ok(&mut world, &content, lobby.clone());
    assert_eq!(score(&world, "africa"), before + 12);
    no(&mut world, &content, lobby, "already made your case");
    no(
        &mut world,
        &content,
        StatecraftOrder::CastVote {
            motion: m.id,
            ballot: Ballot::No,
        },
        "your own motion",
    );
    round_trip(&world, &content);

    // A permanent member's "no" stops a binding text, whatever the count.
    let vote_on = CampaignDay::new(world.day.units() + 2);
    state(&mut world).next_id += 1;
    let n = world.strategy.as_ref().unwrap().next_id - 1;
    craft(&mut world).docket = vec![CouncilMotion {
        id: n,
        motion: Motion::Condemn { target: id("PRK") },
        sponsor: Some(id("JPN")),
        tabled: world.day,
        vote_on,
        pressure: Default::default(),
        lobbied: vec![],
        ballots: [(id("CHN"), Ballot::Abstain), (id("RUS"), Ballot::Abstain)].into(),
    }];
    let q = ok(
        &mut world,
        &content,
        StatecraftOrder::CastVote {
            motion: n,
            ballot: Ballot::No,
        },
    );
    assert!(q.lines.iter().any(|l| l.contains("veto")));
    let m = sc(&world).docket[0].clone();
    let p = world.council_projection(&content, &m);
    assert_eq!(p.vetoes, [id("GBR")]);
    assert!(!p.passes);
    ok(
        &mut world,
        &content,
        StatecraftOrder::CastVote {
            motion: n,
            ballot: Ballot::Yes,
        },
    );
    let m = sc(&world).docket[0].clone();
    let passes = world.council_projection(&content, &m).passes;
    let (pride, infamy) = (prestige(&world, "PRK"), world.infamy(&id("PRK")));
    advance(&mut world, &content, 2);
    let v = sc(&world).votes.last().unwrap();
    assert_eq!(v.passed, passes);
    if passes {
        assert!(prestige(&world, "PRK") < pride && world.infamy(&id("PRK")) >= infamy + 5);
        assert!(
            sc(&world)
                .resolutions
                .iter()
                .any(|r| r.motion.target() == Some(&id("PRK")))
        );
    }
}

/// Voting to condemn yourself is odd but legal; it used to leave a government with an
/// opinion of itself, and a campaign that could no longer be saved.
#[test]
fn a_government_may_vote_to_condemn_itself() {
    let (content, mut world) = campaign("GBR");
    state(&mut world).next_id += 1;
    let motion = st(&world).next_id - 1;
    let ballots = st(&world).nations.keys();
    let ballots = ballots.map(|c| (c.clone(), Ballot::Yes)).collect();
    craft(&mut world).docket = vec![CouncilMotion {
        id: motion,
        motion: Motion::Condemn { target: id("GBR") },
        sponsor: Some(id("JPN")),
        tabled: world.day,
        vote_on: CampaignDay::new(world.day.units() + 2),
        pressure: Default::default(),
        lobbied: vec![],
        ballots,
    }];
    advance(&mut world, &content, 2);
    assert!(sc(&world).votes.last().unwrap().passed);
    assert!(st(&world).relations.iter().all(|r| r.a != r.b));
    round_trip(&world, &content);
}

fn org(world: &World, key: &str) -> Organisation {
    sc(world).orgs.find(key).unwrap().clone()
}
fn members(order: OrgOrder) -> StatecraftOrder {
    StatecraftOrder::Organisation(order)
}
#[test]
fn organisations_open_grow_and_expel() {
    let (content, mut world) = campaign("USA");
    assert_eq!(sc(&world).orgs.list.len(), 23);
    // A founded club: summit, a new article, a new member, and out again.
    opinion(&mut world, "JPN", "USA", 90);
    let draft = OrgDraft {
        name: "Lantern League".into(),
        purpose: "Elected governments of the Pacific.".into(),
        field: OrgField::Political,
        emblem: OrgEmblem::Lantern,
        scope: OrgScope::Pacific,
        charter: vec![OrgArticle::Consultation, OrgArticle::HumanRights],
        rule: OrgRule::Majority,
        dues: 0,
        founders: vec!["JPN".into(), "AUS".into()],
    };
    let q = ok(&mut world, &content, members(OrgOrder::Found { draft }));
    assert!(q.acceptance.unwrap().accepted());
    let league = sc(&world).orgs.list.last().unwrap().id;
    let get = |w: &World| sc(w).orgs.get(league).unwrap().clone();
    assert!(get(&world).has_member("JPN"));
    advance(&mut world, &content, ORG_HOME_DAYS + 1);
    fund(&mut world, "USA");
    let before = get(&world).cohesion;
    ok(
        &mut world,
        &content,
        members(OrgOrder::Summit { org: league }),
    );
    assert!(get(&world).cohesion > before);
    no(
        &mut world,
        &content,
        members(OrgOrder::Summit { org: league }),
        "next summit",
    );
    // Elected governments only.
    no(
        &mut world,
        &content,
        members(OrgOrder::Invite {
            org: league,
            code: "CHN".into(),
        }),
        "elected governments only",
    );
    let expel = |code: &str| {
        members(OrgOrder::Propose {
            org: league,
            motion: OrgMotionKind::Suspend { code: code.into() },
        })
    };
    no(&mut world, &content, expel("JPN"), "No grounds");
    world.add_infamy(&id("JPN"), 60, "A change of character");
    opinion(&mut world, "JPN", "USA", -60);
    ok(&mut world, &content, expel("JPN"));
    let motion = get(&world).motions[0].id;
    fund(&mut world, "USA");
    ok(
        &mut world,
        &content,
        members(OrgOrder::Lobby {
            org: league,
            motion,
            voter: "AUS".into(),
            support: true,
        }),
    );
    round_trip(&world, &content);
    advance(&mut world, &content, ORG_VOTE_DAYS + 1);
    assert!(!get(&world).active("JPN"), "{:?}", get(&world).log);
    ok(
        &mut world,
        &content,
        members(OrgOrder::Leave {
            org: league,
            route: OrgRoute::Parliament,
        }),
    );
    advance(&mut world, &content, 361);
    assert!(
        sc(&world)
            .orgs
            .get(league)
            .is_none_or(|o| !o.has_member("USA"))
    );
    assert_eq!(org(&world, "nato").members.len(), 19);
}

#[test]
fn networks_grow_operate_and_get_caught() {
    let (content, mut world) = campaign("CHN");
    let build = StatecraftOrder::BuildNetwork { target: id("USA") };
    let steal = StatecraftOrder::RunOperation {
        target: id("USA"),
        operation: OperationKind::StealTechnology,
    };
    no(&mut world, &content, steal.clone(), "need a network");
    ok(&mut world, &content, build.clone());
    no(&mut world, &content, build, "already run");
    no(&mut world, &content, steal.clone(), "this needs 40");
    craft(&mut world).networks[0].strength = 90;
    ok(&mut world, &content, steal);
    assert!(world.has_insight(&id("CHN"), &id("USA")));
    let ready = CampaignDay::new(world.day.units() + 2);
    let o = &mut craft(&mut world).operations[0];
    (o.chance, o.exposure) = (100, 100);
    o.ready = ready;
    round_trip(&world, &content);
    let (trust, infamy) = (
        world.trust(&id("USA"), &id("CHN")),
        world.infamy(&id("CHN")),
    );
    advance(&mut world, &content, 2);
    assert!(sc(&world).operations.iter().all(|o| o.owner != id("CHN")));
    assert!(
        world.strategy.as_ref().unwrap().nations[&id("CHN")]
            .modifiers
            .iter()
            .any(|m| m.source == "Stolen designs")
    );
    assert_eq!(world.trust(&id("USA"), &id("CHN")), trust - 20);
    assert_eq!(world.infamy(&id("CHN")), infamy + 5);
    assert!(world.network(&id("CHN"), &id("USA")).unwrap().strength < 50);
    ok(
        &mut world,
        &content,
        StatecraftOrder::SetCounterIntelligence { level: 3 },
    );
    no(
        &mut world,
        &content,
        StatecraftOrder::SetCounterIntelligence { level: 4 },
        "level from 0 to 3",
    );
    ok(
        &mut world,
        &content,
        StatecraftOrder::CloseNetwork { target: id("USA") },
    );
}

#[test]
fn high_infamy_unites_the_others() {
    let (content, mut world) = campaign("RUS");
    let me = id("RUS");
    for code in ["USA", "GBR", "JPN", "DEU", "SAU"] {
        opinion(&mut world, code, "RUS", -40);
    }
    world.add_infamy(&me, 60, "A test of patience");
    advance(&mut world, &content, 31);
    let members = sc(&world)
        .containment(&me)
        .expect("a coalition")
        .members
        .len();
    assert!(members >= 2);
    assert!(
        world.strategy.as_ref().unwrap().nations[&me]
            .modifiers
            .iter()
            .any(|m| m.source == "Containment" && m.amount < 0)
    );
    round_trip(&world, &content);
    craft(&mut world).infamy.get_mut(&me).unwrap().level = 12;
    advance(&mut world, &content, 30);
    assert!(sc(&world).containment(&me).is_none());
}

#[test]
fn rivalries_have_rules() {
    let (content, mut world) = campaign("GBR");
    let name = |t: &str| StatecraftOrder::DeclareRivalry { target: id(t) };
    no(&mut world, &content, name("USA"), "your partner");
    opinion(&mut world, "GBR", "IRN", -40);
    ok(&mut world, &content, name("IRN"));
    assert!(sc(&world).is_rival(&id("GBR"), &id("IRN")));
    no(
        &mut world,
        &content,
        StatecraftOrder::EndRivalry { target: id("IRN") },
        "cannot be dropped before",
    );
    craft(&mut world)
        .esteem
        .get_mut(&id("GBR"))
        .unwrap()
        .get_mut(&id("IRN"))
        .unwrap()
        .rival_since = None;
}

/// Governments left alone still bargain, quarrel, vote and spy, and exactly the
/// same way every time.
#[test]
fn unattended_years_are_lively_and_repeatable() {
    let run = |player: &str, seed: u64, days: u32| {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, id(player), seed).unwrap();
        fund(&mut world, player);
        let (mut crises, mut treaties) = (0, 0);
        let mut last = 0;
        for _ in 0..days / 30 {
            advance(&mut world, &content, 30);
            let s = sc(&world);
            crises = crises.max(s.crises.len() + s.settled_crises.len());
            treaties = treaties.max(s.treaties.len());
            last = s.votes.len();
        }
        (world, crises, treaties, last)
    };
    // Now and then a world stays free of ultimatums, so the floor is an average of one
    // each over six of them. Every other bound holds in every world.
    let worlds = 2000..2006_u64;
    let quarrels: usize = std::thread::scope(|scope| {
        let runs: Vec<_> = (worlds.clone())
            .map(|seed| (seed, scope.spawn(move || run("ZAF", seed, 540))))
            .collect();
        let check = |(seed, run): (u64, std::thread::ScopedJoinHandle<_>)| {
            let (world, crises, treaties, votes): (World, usize, usize, usize) =
                run.join().unwrap();
            assert!(crises <= 9, "{seed}: {crises} crises");
            assert!((6..=60).contains(&treaties), "{seed}: {treaties} treaties");
            assert!((3..=16).contains(&votes), "{seed}: {votes} votes");
            let s = sc(&world);
            assert!(!s.networks.is_empty());
            assert!(s.votes.iter().any(|v| v.passed));
            crises
        };
        runs.into_iter().map(check).sum()
    });
    assert!(quarrels >= worlds.count(), "{quarrels} crises");
    assert_eq!(
        run("IRN", 2000, 120).0.hash(),
        run("IRN", 2000, 120).0.hash()
    );
}
