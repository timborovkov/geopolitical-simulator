//! Alliances with terms, national interests and flashpoints.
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
fn act(order: StatecraftOrder) -> Action {
    Action::Strategy {
        action: StrategyAction::Statecraft(order),
    }
}
fn quote(world: &World, content: &Content, order: &StatecraftOrder) -> Result<Quote, String> {
    let action = StrategyAction::Statecraft(order.clone());
    world.strategy_quote(content, &world.player, &action)
}
fn ok(world: &mut World, content: &Content, order: StatecraftOrder) -> Quote {
    let quote = quote(world, content, &order).unwrap_or_else(|e| panic!("{order:?}: {e}"));
    world.issue(content, act(order)).unwrap();
    world.validate(content).unwrap();
    let me = world.player.0.clone();
    fund(world, &me);
    quote
}
fn no(world: &mut World, content: &Content, order: StatecraftOrder, reason: &str) {
    let before = world.hash();
    let error = world.issue(content, act(order)).unwrap_err();
    assert!(error.contains(reason), "{error:?} should say {reason:?}");
    assert_eq!(world.hash(), before);
}
fn opinion(world: &mut World, a: &str, b: &str, value: i32) {
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    for r in &mut state(world).relations {
        if r.a.0 == x && r.b.0 == y {
            r.opinion = value;
        }
    }
}
fn ally(target: &str, action: AllianceMove) -> StatecraftOrder {
    StatecraftOrder::Alliance {
        target: id(target),
        action,
    }
}
fn flash(flashpoint: FlashpointId, action: FlashpointMove) -> StatecraftOrder {
    StatecraftOrder::Flashpoint { flashpoint, action }
}
fn answer(world: &World, content: &Content, who: &str, leader: &str, foe: &str) -> CallAnswer {
    world
        .allied_answers(content, &id(leader), &id(foe), true)
        .into_iter()
        .find(|c| c.ally.0 == who)
        .unwrap()
        .answer
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}

#[test]
fn strength_is_the_sum_of_reasons_shown_to_the_player() {
    let (content, world) = campaign("USA");
    // Eight among the first fifteen, the others brought by countries added later; every pact
    // has one bond with terms.
    let later = |c: &CountryId| added_powers().any(|x| x == c.0);
    let bonds = &st(&world).statecraft.alliances;
    let first = bonds.iter().filter(|b| !later(&b.a) && !later(&b.b));
    assert_eq!(first.count(), 8);
    let pacts = (st(&world).relations.iter()).filter(|r| r.pacts.contains(&Pact::Alliance));
    assert_eq!(bonds.len(), pacts.count());
    for b in &st(&world).statecraft.alliances {
        let sum: i32 = world
            .alliance_parts(&content, &b.a, &b.b)
            .iter()
            .map(|p| p.1)
            .sum();
        let strength = world.alliance_strength(&content, &b.a, &b.b);
        assert_eq!(strength, sum.clamp(0, 100));
        assert!(strength >= 30, "{}-{} opens at {strength}", b.a.0, b.b.0);
    }
    let japan = st(&world).statecraft.bond(&id("USA"), &id("JPN")).unwrap();
    assert_eq!(japan.terms, AllianceTerms::Guarantee { by: id("USA") });
    round_trip(&world, &content);
}
#[test]
fn the_forecast_names_exactly_those_who_then_march() {
    let (content, mut world) = campaign("RUS");
    let calls = world.allied_answers(&content, &id("DEU"), &id("RUS"), true);
    assert!(calls.len() >= 3);
    assert!(calls.iter().all(|c| !c.reasons.reasons.is_empty()));
    // A strained friendship ends in aid or silence, with the reason on record.
    opinion(&mut world, "JPN", "USA", 25);
    let bond = &mut state(&mut world).statecraft.alliances;
    let b = bond
        .iter_mut()
        .find(|b| b.a.0 == "JPN" && b.b.0 == "USA")
        .unwrap();
    b.strain = 90;
    assert_ne!(
        answer(&world, &content, "USA", "JPN", "RUS"),
        CallAnswer::Comes
    );
    let forecast = world
        .war_forecast(&content, &id("RUS"), &id("JPN"))
        .unwrap();
    assert!(!forecast.defender_allies.contains(&id("USA")));
    let order = StrategyAction::DeclareWar {
        target: id("JPN"),
        goal: WarGoal::Humiliate,
    };
    world
        .issue(&content, Action::Strategy { action: order })
        .unwrap();
    let mut came = st(&world).wars[0].defenders.clone();
    came.retain(|c| c.0 != "JPN");
    came.sort();
    let mut expected = forecast.defender_allies;
    expected.sort();
    assert_eq!(came, expected);
    world.validate(&content).unwrap();
}
#[test]
fn distance_and_other_promises_keep_an_ally_at_home() {
    let (content, mut world) = campaign("GBR");
    for (a, b) in [("CUB", "PRK"), ("FRA", "RUS")] {
        opinion(&mut world, a, b, 80);
        let r = state(&mut world)
            .relations
            .iter_mut()
            .find(|r| r.a.0 == a && r.b.0 == b)
            .unwrap();
        r.pacts = vec![Pact::Alliance];
    }
    // Pyongyang has no fleet to reach the Caribbean with.
    assert_eq!(
        answer(&world, &content, "PRK", "CUB", "USA"),
        CallAnswer::Aid
    );
    assert_eq!(
        answer(&world, &content, "FRA", "DEU", "RUS"),
        CallAnswer::StandsAside
    );
}
#[test]
fn one_way_guarantees_and_full_terms_bind_differently() {
    let (content, mut world) = campaign("BRA");
    let calls = |world: &World, leader: &str, foe: &str, defending| -> Vec<String> {
        world
            .allied_answers(&content, &id(leader), &id(foe), defending)
            .into_iter()
            .map(|c| c.ally.0)
            .collect()
    };
    assert!(calls(&world, "JPN", "PRK", true).contains(&"USA".into()));
    assert!(!calls(&world, "USA", "PRK", true).contains(&"JPN".into()));
    assert!(!calls(&world, "USA", "IRN", false).contains(&"GBR".into()));
    let bond = state(&mut world)
        .statecraft
        .alliances
        .iter_mut()
        .find(|b| b.a.0 == "GBR" && b.b.0 == "USA")
        .unwrap();
    bond.terms = AllianceTerms::Full;
    assert!(calls(&world, "USA", "IRN", false).contains(&"GBR".into()));
}
#[test]
fn bases_exercises_and_costs_have_effects_and_pauses() {
    let (content, mut world) = campaign("GBR");
    let reach = world.reach(&id("GBR"));
    let q = ok(
        &mut world,
        &content,
        ally("DEU", AllianceMove::RequestBases),
    );
    assert!(q.acceptance.is_some());
    let bond = |world: &World| {
        st(world)
            .statecraft
            .bond(&id("GBR"), &id("DEU"))
            .unwrap()
            .clone()
    };
    let agreed = q.acceptance.unwrap().accepted();
    assert_eq!(bond(&world).bases.contains(&id("GBR")), agreed);
    if agreed {
        assert_eq!(world.reach(&id("GBR")), reach + BASE_REACH);
    }
    let ready = st(&world).nations[&id("DEU")].readiness;
    ok(&mut world, &content, ally("DEU", AllianceMove::Exercise));
    assert_eq!(st(&world).nations[&id("DEU")].readiness, ready + 8);
    no(
        &mut world,
        &content,
        ally("DEU", AllianceMove::Exercise),
        "next joint exercise",
    );
    let q = ok(&mut world, &content, ally("DEU", AllianceMove::ShareCosts));
    let strain = bond(&world).strain;
    assert_eq!(strain > 0, !q.acceptance.unwrap().accepted());
    no(
        &mut world,
        &content,
        ally("DEU", AllianceMove::ShareCosts),
        "next request",
    );
    no(
        &mut world,
        &content,
        ally("BRA", AllianceMove::Exercise),
        "not your ally",
    );
    round_trip(&world, &content);
}
#[test]
fn leaving_with_notice_keeps_a_good_name() {
    let (content, mut world) = campaign("FRA");
    let infamy = world.infamy(&id("FRA"));
    ok(&mut world, &content, ally("GBR", AllianceMove::GiveNotice));
    no(
        &mut world,
        &content,
        ally("GBR", AllianceMove::GiveNotice),
        "already",
    );
    ok(
        &mut world,
        &content,
        ally("GBR", AllianceMove::WithdrawNotice),
    );
    ok(&mut world, &content, ally("GBR", AllianceMove::GiveNotice));
    world
        .advance(&content, DaySpan::new(NOTICE_DAYS - 1))
        .unwrap();
    assert!(st(&world).has_pact(&id("FRA"), &id("GBR"), Pact::Alliance));
    world.advance(&content, DaySpan::new(2)).unwrap();
    assert!(!st(&world).has_pact(&id("FRA"), &id("GBR"), Pact::Alliance));
    assert!(st(&world).statecraft.bond(&id("FRA"), &id("GBR")).is_none());
    assert!(world.infamy(&id("FRA")) <= infamy);
    world.validate(&content).unwrap();
}
fn relations(world: &mut World, a: &str, b: &str, level: Ties) {
    let link = state(world)
        .statecraft
        .embassies
        .links
        .iter_mut()
        .find(|l| (l.a.0 == a && l.b.0 == b) || (l.a.0 == b && l.b.0 == a))
        .unwrap();
    link.level = level;
    link.a_post = Default::default();
    link.b_post = Default::default();
}
/// A war in which `caller` asks the player for help.
fn called(world: &mut World, attacker: &str, defender: &str, caller: &str) -> u64 {
    let day = world.day;
    let s = state(world);
    let war = s.next_id;
    s.next_id += 2;
    s.wars.push(War {
        id: war,
        attacker: id(attacker),
        defender: id(defender),
        attackers: vec![id(attacker)],
        defenders: vec![id(defender)],
        goal: WarGoal::Humiliate,
        started: day,
        score: 0,
        battles: vec![],
        attacker_losses: 0,
        defender_losses: 0,
        offensives: vec![],
    });
    s.proposals.push(Proposal {
        id: war + 1,
        from: id(caller),
        kind: ProposalKind::CallToArms { war },
        expires: CampaignDay::new(day.units() + 5),
    });
    // A declared war breaks relations; this one is put in place by hand.
    relations(world, attacker, defender, Ties::Severed);
    war
}
#[test]
fn a_call_can_be_answered_with_aid_only() {
    let (content, mut world) = campaign("USA");
    let war = called(&mut world, "RUS", "DEU", "DEU");
    let trust = world.trust(&id("DEU"), &id("USA"));
    let q = ok(
        &mut world,
        &content,
        StatecraftOrder::AnswerCallWithAid { proposal: war + 1 },
    );
    assert!(q.cash.0 > 0);
    let s = st(&world);
    assert!(s.has_pact(&id("USA"), &id("DEU"), Pact::Alliance));
    assert!(!s.at_war(&id("USA"), &id("RUS")));
    assert!(s.proposals.is_empty());
    assert_eq!(
        s.statecraft.bond(&id("USA"), &id("DEU")).unwrap().strain,
        10
    );
    assert_eq!(world.trust(&id("DEU"), &id("USA")), trust - 5);
    round_trip(&world, &content);
}
#[test]
fn joining_an_attack_puts_the_player_on_the_right_side() {
    let (content, mut world) = campaign("GBR");
    let war = called(&mut world, "USA", "IRN", "USA");
    let mut refusing = world.clone();
    let respond = |accept| Action::Strategy {
        action: StrategyAction::Respond {
            proposal: war + 1,
            accept,
        },
    };
    world.issue(&content, respond(true)).unwrap();
    assert_eq!(st(&world).wars[0].side(&id("GBR")), Some(true));
    refusing.issue(&content, respond(false)).unwrap();
    let s = st(&refusing);
    assert!(s.has_pact(&id("USA"), &id("GBR"), Pact::Alliance));
    assert_eq!(
        s.statecraft.bond(&id("USA"), &id("GBR")).unwrap().strain,
        20
    );
}
#[test]
fn new_terms_are_judged_with_reasons() {
    let (content, world) = campaign("USA");
    let score = |target: &str, terms| {
        quote(
            &world,
            &content,
            &ally(target, AllianceMove::Propose { terms }),
        )
        .unwrap()
        .acceptance
        .unwrap()
        .score()
    };
    let plain = score("SAU", AllianceTerms::Defence);
    let given = score("SAU", AllianceTerms::Guarantee { by: id("USA") });
    let asked = score("SAU", AllianceTerms::Guarantee { by: id("SAU") });
    assert!(given > plain && plain > asked, "{given} {plain} {asked}");
}
#[test]
fn an_ally_asks_the_player_and_waits_for_an_answer() {
    let (content, mut world) = campaign("FRA");
    let expires = CampaignDay::new(world.day.units() + 30);
    let s = state(&mut world);
    let offer = s.next_id;
    s.next_id += 1;
    s.statecraft.offers.push(StatecraftOffer {
        id: offer,
        from: id("USA"),
        kind: StatecraftOfferKind::Ally(AllyRequest::Bases),
        expires,
    });
    world.validate(&content).unwrap();
    round_trip(&world, &content);
    let mut silent = world.clone();
    ok(
        &mut world,
        &content,
        StatecraftOrder::AnswerOffer {
            offer,
            accept: true,
        },
    );
    let bond = |w: &World| {
        st(w)
            .statecraft
            .bond(&id("FRA"), &id("USA"))
            .unwrap()
            .clone()
    };
    assert_eq!(bond(&world).bases, vec![id("USA")]);
    silent.advance(&content, DaySpan::new(31)).unwrap();
    assert!(bond(&silent).bases.is_empty());
    assert!(
        bond(&silent)
            .notes
            .iter()
            .any(|n| n.text == "Bases refused")
    );
}
#[test]
fn interests_shape_quarrels() {
    let (content, world) = campaign("BRA");
    let q = |a: &str, b: &str| world.quarrel(&content, &id(a), &id(b));
    assert!(q("USA", "IRN") >= 21);
    assert!(q("IRN", "SAU") >= 21);
    assert!(q("CHN", "JPN") >= 8);
    // Nothing to fight over: cabinets need more than dislike.
    assert!(q("BRA", "RUS") < 8, "{}", q("BRA", "RUS"));
    assert!(q("FRA", "CUB") < 8, "{}", q("FRA", "CUB"));
    assert!(q("GBR", "USA") < 8);
    for n in &content.strategy.as_ref().unwrap().nations {
        for i in interests_of(&n.country) {
            let (_, why) = world.interest_standing(&content, i);
            assert!(!why.is_empty(), "{} {}", i.power, i.title);
        }
    }
}
#[test]
fn a_flashpoint_can_be_calmed_and_settled() {
    let (content, mut world) = campaign("FRA");
    let point = FlashpointId::Balkans;
    ok(
        &mut world,
        &content,
        flash(point, FlashpointMove::SendObservers),
    );
    no(
        &mut world,
        &content,
        flash(point, FlashpointMove::Mediate),
        "still being felt",
    );
    let before = st(&world).nations[&id("FRA")].prestige;
    // The last round succeeds sooner or later; each one costs a season.
    let mut settled = false;
    for _ in 0..40 {
        let f = state(&mut world)
            .statecraft
            .flashpoints
            .iter_mut()
            .find(|f| f.id == point)
            .unwrap();
        f.next_move.clear();
        f.next_talks = None;
        f.heat = 20;
        if f.is_settled() {
            settled = true;
            break;
        }
        f.talks = f.talks.max(80);
        ok(&mut world, &content, flash(point, FlashpointMove::Mediate));
        world.advance(&content, DaySpan::new(1)).unwrap();
    }
    assert!(settled);
    let f = st(&world).statecraft.flashpoint(point).unwrap().clone();
    assert_eq!(f.talks, 100);
    round_trip(&world, &content);
    if f.brokers.get(&id("FRA")).is_some_and(|v| *v >= 25) {
        assert!(st(&world).nations[&id("FRA")].prestige > before);
        assert_eq!(st(&world).statecraft.settlements_by(&id("FRA")), 1);
    }
    no(
        &mut world,
        &content,
        flash(point, FlashpointMove::Arm { side: 0 }),
        "settled",
    );
}
#[test]
fn arming_warning_and_claiming_move_the_heat() {
    let (content, mut world) = campaign("CHN");
    let point = FlashpointId::Taiwan;
    let target = |world: &World| -> i32 {
        let f = st(world).statecraft.flashpoint(point).unwrap();
        world
            .flashpoint_parts(&content, f)
            .iter()
            .map(|p| p.1)
            .sum()
    };
    let calm = target(&world);
    no(
        &mut world,
        &content,
        flash(point, FlashpointMove::Arm { side: 0 }),
        "other side",
    );
    no(
        &mut world,
        &content,
        flash(point, FlashpointMove::SendObservers),
        "from a party",
    );
    ok(
        &mut world,
        &content,
        flash(point, FlashpointMove::PressClaim),
    );
    assert!(target(&world) >= calm + 14);
    let (_, mut outsider) = campaign("CUB");
    no(
        &mut outsider,
        &content,
        flash(point, FlashpointMove::Deter { side: 0 }),
        "Nobody would believe it",
    );
    no(
        &mut outsider,
        &content,
        flash(point, FlashpointMove::PressClaim),
        "no claim",
    );
}
#[test]
fn a_hot_flashpoint_ends_in_shots_and_a_bad_file_is_refused() {
    let (content, mut world) = campaign("ZAF");
    let heat = |world: &mut World, v: i32| {
        let f = state(world)
            .statecraft
            .flashpoints
            .iter_mut()
            .find(|f| f.id == FlashpointId::Kashmir)
            .unwrap();
        f.heat = v;
    };
    let mut shots = false;
    for _ in 0..24 {
        heat(&mut world, 100);
        world.advance(&content, DaySpan::new(30)).unwrap();
        shots |= st(&world)
            .statecraft
            .flashpoint(FlashpointId::Kashmir)
            .unwrap()
            .notes
            .iter()
            .any(|n| n.text.contains("shots are fired"));
    }
    assert!(shots);
    world.validate(&content).unwrap();
    heat(&mut world, 101);
    assert!(world.validate(&content).is_err());
}
#[test]
fn the_world_uses_all_of_it_and_repeats_itself_exactly() {
    let (content, mut world) = campaign("BRA");
    let mut twin = world.clone();
    for w in [&mut world, &mut twin] {
        w.advance(&content, DaySpan::new(1080)).unwrap();
        w.validate(&content).unwrap();
    }
    assert_eq!(world.hash(), twin.hash());
    round_trip(&world, &content);
    let s = &st(&world).statecraft;
    assert!(s.flashpoints.iter().any(|f| !f.notes.is_empty()));
    assert!(s.alliances.len() >= 6);
    assert!(
        s.alliances
            .iter()
            .any(|b| b.exercised.is_some() || !b.notes.is_empty())
    );
}

#[test]
fn a_client_that_hates_its_overlord_stays_out_of_wars_of_choice() {
    let (content, mut world) = campaign("GBR");
    state(&mut world)
        .nations
        .get_mut(&id("IRN"))
        .unwrap()
        .overlord = Some(id("USA"));
    let iran = |w: &World, defending| {
        w.allied_answers(&content, &id("USA"), &id("CUB"), defending)
            .into_iter()
            .find(|c| c.ally.0 == "IRN")
            .unwrap()
            .answer
    };
    opinion(&mut world, "IRN", "USA", -90);
    assert_eq!(iran(&world, false), CallAnswer::StandsAside);
    assert_eq!(iran(&world, true), CallAnswer::Comes);
    opinion(&mut world, "IRN", "USA", 20);
    assert_eq!(iran(&world, false), CallAnswer::Comes);
}

#[test]
fn a_crisis_does_not_drag_the_whole_world_to_war() {
    let (content, mut world) = campaign("USA");
    opinion(&mut world, "CUB", "USA", -60);
    ok(
        &mut world,
        &content,
        StatecraftOrder::StartCrisis {
            target: id("CUB"),
            demand: CrisisDemand::RegimeConcession,
        },
    );
    let day = world.day.units();
    let c = state(&mut world).statecraft.crises.last_mut().unwrap();
    c.claimant_backers = ["DEU", "FRA", "GBR", "JPN"].map(id).to_vec();
    c.phase = CrisisPhase::Brink;
    c.phase_ends = CampaignDay::new(day + 20);
    let crisis = c.id;
    world.validate(&content).unwrap();
    let war = StatecraftOrder::Crisis {
        crisis,
        action: CrisisMove::GoToWar,
    };
    ok(&mut world, &content, war);
    let war = &st(&world).wars[0];
    assert_eq!(war.attackers.len(), 3, "{:?}", war.attackers);
    round_trip(&world, &content);
}
