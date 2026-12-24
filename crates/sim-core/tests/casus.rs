//! Grounds for war, alarm, peace terms that last, ceasefires and clashes.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    refill(&mut world);
    (content, world)
}
fn refill(world: &mut World) {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn issue(world: &mut World, content: &Content, action: StrategyAction) -> Quote {
    let quote = world
        .strategy_quote(content, &world.player, &action)
        .unwrap_or_else(|e| panic!("{action:?}: {e}"));
    assert!(!quote.lines.is_empty(), "{action:?} says what it does");
    world.issue(content, Action::Strategy { action }).unwrap();
    world.validate(content).unwrap();
    quote
}
fn ok(world: &mut World, content: &Content, order: TheatreOrder) -> Quote {
    issue(world, content, StrategyAction::Theatre(order))
}
fn refused(world: &World, content: &Content, action: StrategyAction, reason: &str) {
    let error = world
        .strategy_quote(content, &world.player, &action)
        .unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
}
fn advance(world: &mut World, content: &Content, days: u32) {
    for _ in 0..days {
        world.advance(content, DaySpan::new(1)).unwrap();
        world.validate(content).unwrap();
    }
}
fn attack(target: &str, goal: WarGoal) -> StrategyAction {
    StrategyAction::DeclareWar {
        target: id(target),
        goal,
    }
}
fn declare(world: &mut World, content: &Content, target: &str, goal: WarGoal) -> u64 {
    issue(world, content, attack(target, goal));
    let me = world.player.clone();
    st(world).wars.iter().find(|w| w.attacker == me).unwrap().id
}
fn set_score(world: &mut World, war: u64, score: i32) {
    let war = state(world).wars.iter_mut().find(|w| w.id == war).unwrap();
    war.score = score;
}
fn ground(world: &mut World, holder: &str, against: &str, kind: GroundKind, amount: i32) {
    let since = world.day;
    let s = state(world);
    let next = s.next_id;
    s.next_id += 1;
    s.theatre.grounds.push(Ground {
        id: next,
        holder: id(holder),
        against: id(against),
        kind,
        place: None,
        amount,
        since,
        until: CampaignDay::new(since.units() + 900),
    });
}
fn set_opinion(world: &mut World, a: &str, b: &str, opinion: i32) {
    let (a, b) = (id(a), id(b));
    let r = state(world)
        .relations
        .iter_mut()
        .find(|r| (r.a == a && r.b == b) || (r.a == b && r.b == a))
        .expect("the two know each other");
    r.opinion = opinion;
}
fn hate(world: &mut World, a: &str, b: &str) {
    set_opinion(world, a, b, -80);
}

#[test]
fn grounds_make_a_war_cheaper_and_are_spent_on_it() {
    let (content, mut world) = campaign("IND");
    let me = id("IND");
    let foe = id("MMR");
    let bare = world.war_case(&content, &me, &foe, WarGoal::Reparations);
    let before = world
        .strategy_quote(&content, &me, &attack("MMR", WarGoal::Reparations))
        .unwrap();
    ground(&mut world, "IND", "MMR", GroundKind::BrokenPeace, 45);
    ground(&mut world, "IND", "MMR", GroundKind::BorderIncident, 20);
    let case = world.war_case(&content, &me, &foe, WarGoal::Reparations);
    assert!(case.weight >= SOUND_CASE && case.weight > bare.weight);
    assert!(case.covers && case.infamy < bare.infamy && case.allies > bare.allies);
    let after = world
        .strategy_quote(&content, &me, &attack("MMR", WarGoal::Reparations))
        .unwrap();
    assert!(after.influence <= before.influence);
    let war = declare(&mut world, &content, "MMR", WarGoal::Reparations);
    let theatre = &st(&world).theatre;
    assert_eq!(theatre.causes[&war].weight, case.weight);
    assert!(
        !theatre
            .grounds
            .iter()
            .any(|g| g.holder == me && g.against == foe)
    );
    let told = world
        .events
        .iter()
        .any(|e| e.text.contains("Stated reason"));
    assert!(told, "the declaration names its reason");
}
#[test]
fn war_without_grounds_costs_more_in_a_parliament_than_under_one_ruler() {
    let (content, mut world) = campaign("IND");
    // Nothing between them: no grounds of any kind.
    let bare = |w: &World, a: &str, b: &str| {
        let (a, b) = (id(a), id(b));
        w.war_grounds(&content, &a, &b)
            .is_empty()
            .then(|| w.war_case(&content, &a, &b, WarGoal::Humiliate))
    };
    let assembly = bare(&world, "IND", "BRA").expect("no quarrel");
    let ruler = bare(&world, "PRK", "BRA").expect("no quarrel");
    assert!(assembly.assembly && !ruler.assembly);
    assert!(assembly.approval < ruler.approval && assembly.influence > ruler.influence);
    assert!(ruler.elite < 0, "the inner circle has opinions too");
    // Grounds fade and are forgotten.
    ground(&mut world, "IND", "BRA", GroundKind::BrokenTreaty, 30);
    let fresh = world.war_grounds(&content, &id("IND"), &id("BRA"))[0].strength;
    advance(&mut world, &content, 700);
    let old = world.war_grounds(&content, &id("IND"), &id("BRA"));
    assert!(old.first().is_none_or(|g| g.strength < fresh));
    advance(&mut world, &content, 220);
    let kept = |w: &World| {
        st(w).theatre.grounds.iter().any(|g| {
            g.holder == id("IND") && g.kind == GroundKind::BrokenTreaty && g.against == id("BRA")
        })
    };
    assert!(!kept(&world));
}
#[test]
fn conquest_frightens_neighbours_more_than_the_far_away() {
    let (content, mut world) = campaign("IND");
    let shares = world.alarm_spread(&content, &id("IND"), "NPL", 20);
    let rise = |code: &str| {
        shares
            .iter()
            .find(|s| s.observer == id(code))
            .map_or(0, |s| s.rise)
    };
    assert!(rise("CHN") > rise("BRA"), "{shares:?}");
    let target = "NPL".to_string();
    ok(&mut world, &content, TheatreOrder::Invade { target });
    let near = world.alarm(&id("CHN"), &id("IND"));
    assert!(near > world.alarm(&id("BRA"), &id("IND")));
    let reasons = &world.alarm_record(&id("CHN"), &id("IND")).unwrap().notes;
    assert!(!reasons.is_empty());
}
#[test]
fn the_alarmed_may_unite_even_when_the_world_shrugs() {
    let (content, mut world) = campaign("IND");
    for code in ["MMR", "CHN"] {
        state(&mut world)
            .theatre
            .alarm
            .entry(id(code))
            .or_default()
            .insert(
                id("IND"),
                Alarm {
                    level: 80,
                    notes: vec![],
                },
            );
    }
    assert!(world.infamy(&id("IND")) < CONTAINMENT_AT);
    advance(&mut world, &content, 31);
    let pact = st(&world)
        .statecraft
        .containment(&id("IND"))
        .expect("a pact");
    assert!(pact.members.contains(&id("MMR")) && pact.members.contains(&id("CHN")));
    assert!(!pact.members.contains(&id("BRA")));
    let now = world.alarm(&id("MMR"), &id("IND"));
    assert!(now < 80, "fear fades");
}
#[test]
fn a_ceasefire_freezes_the_front_until_somebody_breaks_it() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    advance(&mut world, &content, 40);
    set_score(&mut world, war, 0);
    let foe = id("MMR");
    state(&mut world).nations.get_mut(&foe).unwrap().exhaustion = 80;
    let quote = ok(&mut world, &content, TheatreOrder::ProposeCeasefire { war });
    assert!(quote.acceptance.unwrap().accepted());
    let fronts: Vec<i32> = st(&world)
        .theatre
        .fronts_of(war)
        .map(|f| f.progress)
        .collect();
    let battles = st(&world).war(war).unwrap().battles.len();
    refused(
        &world,
        &content,
        StrategyAction::LaunchOffensive { war },
        "ceasefire",
    );
    advance(&mut world, &content, 6);
    let w = st(&world).war(war).unwrap();
    assert_eq!(w.battles.len(), battles, "no battles while it holds");
    let now: Vec<i32> = st(&world)
        .theatre
        .fronts_of(war)
        .map(|f| f.progress)
        .collect();
    assert_eq!(now, fronts);
    let infamy = world.infamy(&id("IND"));
    ok(&mut world, &content, TheatreOrder::BreakCeasefire { war });
    assert!(world.ceasefire(war).is_none());
    assert_eq!(world.infamy(&id("IND")), infamy + 6);
    let theirs = world.war_grounds(&content, &foe, &id("IND"));
    assert!(theirs.iter().any(|g| g.kind == GroundKind::BrokenCeasefire));
}
#[test]
fn a_long_ceasefire_hardens_into_an_armistice_and_can_become_a_peace() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    advance(&mut world, &content, 2);
    let since = CampaignDay::new(world.day.units());
    state(&mut world).theatre.ceasefires.insert(
        war,
        Ceasefire {
            since,
            until: CampaignDay::new(since.units() + ARMISTICE_DAYS + 60),
            ordered: false,
            violations: [0, 0],
            last: None,
        },
    );
    for _ in 0..ARMISTICE_DAYS + 5 {
        advance(&mut world, &content, 1);
        if st(&world).war(war).is_none() {
            break;
        }
    }
    // A violation may have ended it early; then the war is simply on again.
    if world.frozen_between(&id("IND"), &id("MMR")).is_none() {
        assert!(st(&world).war(war).is_some());
        return;
    }
    let grounds = world.war_grounds(&content, &id("IND"), &id("MMR"));
    assert!(grounds.iter().any(|g| g.kind == GroundKind::FrozenConflict));
    advance(&mut world, &content, 31);
    refill(&mut world);
    set_opinion(&mut world, "IND", "MMR", 60);
    ok(
        &mut world,
        &content,
        TheatreOrder::SignPeace { with: id("MMR") },
    );
    assert!(world.frozen_between(&id("IND"), &id("MMR")).is_none());
}
#[test]
fn lasting_terms_are_paid_and_breaking_them_gives_grounds() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    advance(&mut world, &content, 2);
    set_score(&mut world, war, 100);
    state(&mut world)
        .nations
        .get_mut(&id("MMR"))
        .unwrap()
        .exhaustion = 100;
    let demands = vec![Demand::Tribute, Demand::DemilitarisedZone];
    let quote = ok(
        &mut world,
        &content,
        TheatreOrder::OfferSettlement {
            war,
            demands,
            concessions: vec![],
        },
    );
    assert!(quote.acceptance.unwrap().accepted());
    assert!(st(&world).war(war).is_none());
    assert_eq!(world.clauses_of(&id("MMR")).count(), 2);
    assert!(world.border_zone(&id("MMR"), &id("IND")).is_some());
    advance(&mut world, &content, 65);
    let tribute = world
        .clauses_of(&id("IND"))
        .find(|c| c.kind == ClauseKind::Tribute)
        .unwrap();
    assert!(tribute.paid > 0 || tribute.missed > 0);
    refused(
        &world,
        &content,
        StrategyAction::Theatre(TheatreOrder::BreakClause { clause: tribute.id }),
        "other side has to keep",
    );
    // Turn the tables: now the player owes, and stops paying.
    let clause = tribute.id;
    let c = state(&mut world)
        .theatre
        .clauses
        .iter_mut()
        .find(|c| c.id == clause)
        .unwrap();
    std::mem::swap(&mut c.holder, &mut c.bound);
    refill(&mut world);
    ok(&mut world, &content, TheatreOrder::BreakClause { clause });
    let theirs = world.war_grounds(&content, &id("MMR"), &id("IND"));
    assert!(theirs.iter().any(|g| g.kind == GroundKind::BrokenPeace));
}
#[test]
fn a_loser_can_buy_peace_and_grounds_move_the_price() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Reparations);
    advance(&mut world, &content, 120);
    set_score(&mut world, war, -35);
    let w = st(&world).war(war).unwrap().clone();
    let terms = world
        .lightest_concessions(&content, &w, &id("IND"))
        .expect("something ends it");
    assert!(!terms.is_empty());
    assert!(
        world
            .settlement_acceptance(&content, &w, &id("IND"), &[], &terms)
            .accepted()
    );
    let goal = Demand::Goal(WarGoal::Reparations);
    let cause = |w: &mut World, weight, covers| {
        let c = state(w).theatre.causes.get_mut(&war).unwrap();
        (c.weight, c.covers) = (weight, covers);
    };
    cause(&mut world, 0, false);
    let dear = world.term_price(&content, &w, &id("IND"), &goal);
    cause(&mut world, 45, true);
    let cheap = world.term_price(&content, &w, &id("IND"), &goal);
    assert!(cheap < dear, "{cheap} < {dear}");
}
#[test]
fn a_junior_partner_can_be_talked_out_of_a_war() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    let w = state(&mut world)
        .wars
        .iter_mut()
        .find(|w| w.id == war)
        .unwrap();
    if !w.defenders.contains(&id("ZAF")) {
        w.defenders.push(id("ZAF"));
    }
    w.score = 90;
    let n = state(&mut world).nations.get_mut(&id("ZAF")).unwrap();
    n.exhaustion = 100;
    let with = id("ZAF");
    let quote = ok(
        &mut world,
        &content,
        TheatreOrder::SeparatePeace {
            war,
            with: with.clone(),
        },
    );
    assert!(quote.acceptance.unwrap().accepted());
    assert!(!st(&world).at_war(&id("IND"), &with));
    assert!(st(&world).at_war(&id("IND"), &id("MMR")));
}
#[test]
fn clashes_come_from_quarrels_and_can_be_answered_three_ways() {
    let (content, mut world) = campaign("IND");
    assert!(
        world
            .clash_risk(&content, &id("IND"), &id("BRA"))
            .is_empty()
    );
    hate(&mut world, "IND", "MMR");
    assert!(
        !world
            .clash_risk(&content, &id("IND"), &id("MMR"))
            .is_empty()
    );
    for answer in ClashAnswer::ALL {
        let mut w = world.clone();
        let since = w.day;
        let s = state(&mut w);
        let clash = s.next_id;
        s.next_id += 1;
        s.theatre.skirmishes.push(Skirmish {
            id: clash,
            kind: ClashKind::Border,
            began: id("MMR"),
            against: id("IND"),
            place: "IND".into(),
            round: 1,
            since,
            expires: CampaignDay::new(since.units() + CLASH_DAYS),
            losses: [1, 4],
        });
        w.validate(&content).unwrap();
        let answer = *answer;
        let quote = ok(
            &mut w,
            &content,
            TheatreOrder::AnswerClash { clash, answer },
        );
        assert!(quote.lines[0].contains('%'), "odds come first");
        // Either it is over, or the other side has struck again.
        assert!(
            st(&w)
                .theatre
                .skirmishes
                .iter()
                .all(|c| c.id != clash || c.round > 1 && answer == ClashAnswer::StrikeBack)
        );
    }
    // Silence means holding the line.
    let since = world.day;
    let s = state(&mut world);
    let clash = s.next_id;
    s.next_id += 1;
    s.theatre.skirmishes.push(Skirmish {
        id: clash,
        kind: ClashKind::Air,
        began: id("MMR"),
        against: id("IND"),
        place: "IND".into(),
        round: 1,
        since,
        expires: CampaignDay::new(since.units() + CLASH_DAYS),
        losses: [1, 4],
    });
    advance(&mut world, &content, CLASH_DAYS + 1);
    assert!(st(&world).theatre.skirmishes.iter().all(|c| c.id != clash));
}
#[test]
fn a_strike_is_short_of_war_but_not_free() {
    let (content, mut world) = campaign("IND");
    hate(&mut world, "IND", "MMR");
    let strike = TheatreOrder::Strike {
        target: id("MMR"),
        kind: ClashKind::Border,
    };
    let infamy = world.infamy(&id("IND"));
    ok(&mut world, &content, strike.clone());
    assert!(!st(&world).at_war(&id("IND"), &id("MMR")));
    assert!(world.infamy(&id("IND")) > infamy);
    let theirs = world.war_grounds(&content, &id("MMR"), &id("IND"));
    assert!(theirs.iter().any(|g| g.kind == GroundKind::BorderIncident));
    refill(&mut world);
    refused(
        &world,
        &content,
        StrategyAction::Theatre(strike),
        "struck only recently",
    );
    refused(
        &world,
        &content,
        StrategyAction::Theatre(TheatreOrder::Strike {
            target: id("BRA"),
            kind: ClashKind::Border,
        }),
        "no border",
    );
}
#[test]
fn a_tense_world_saves_and_replays_exactly() {
    let (content, mut world) = campaign("IND");
    hate(&mut world, "IND", "CHN");
    ground(&mut world, "CHN", "IND", GroundKind::BrokenTreaty, 24);
    ok(
        &mut world,
        &content,
        TheatreOrder::Strike {
            target: id("CHN"),
            kind: ClashKind::Air,
        },
    );
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    state(&mut world)
        .nations
        .get_mut(&id("MMR"))
        .unwrap()
        .exhaustion = 90;
    refill(&mut world);
    advance(&mut world, &content, 95);
    if st(&world).war(war).is_some() {
        set_score(&mut world, war, 0);
        let order = StrategyAction::Theatre(TheatreOrder::ProposeCeasefire { war });
        if world.strategy_quote(&content, &id("IND"), &order).is_ok() {
            issue(&mut world, &content, order);
        }
    }
    advance(&mut world, &content, 10);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut copy = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(copy, world);
    advance(&mut world, &content, 200);
    copy.advance(&content, DaySpan::new(200)).unwrap();
    assert_eq!(copy.hash(), world.hash());
}
fn sanctioned(world: &mut World, by: &str, target: &str, measures: Vec<SanctionMeasure>) {
    let since = world.day;
    let (by, target) = (id(by), id(target));
    let s = state(world);
    let (a, b) = (
        by.clone().min(target.clone()),
        by.clone().max(target.clone()),
    );
    // Governments that never dealt with each other have no entry yet.
    let at = s
        .relations
        .binary_search_by(|r| (&r.a, &r.b).cmp(&(&a, &b)))
        .unwrap_or_else(|at| {
            let mut fresh = s.relations[0].clone();
            (fresh.a, fresh.b, fresh.opinion) = (a, b, 0);
            fresh.pacts.clear();
            fresh.truce_until = None;
            fresh.cooldown_until = None;
            s.relations.insert(at, fresh);
            at
        });
    let r = &mut s.relations[at];
    if !r.pacts.contains(&Pact::Sanctions) {
        r.pacts.push(Pact::Sanctions);
    }
    r.sanctioned_by = Some(by.clone());
    s.trade.sanctions.push(SanctionsCase {
        by,
        target,
        measures,
        reason: SanctionReason::Hostility,
        demand: SanctionDemand::Contain,
        since,
        exempt: true,
        secondary: false,
        bite: 1000,
        adapted: 0,
        fatigue: 0,
        labs: false,
        led_by: None,
        answer: None,
    });
}
#[test]
fn a_peace_can_end_the_sanctions_of_a_partner() {
    let (content, mut world) = campaign("IND");
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    let w = state(&mut world)
        .wars
        .iter_mut()
        .find(|w| w.id == war)
        .unwrap();
    w.defenders.retain(|c| c == &id("MMR"));
    if !w.attackers.contains(&id("ZAF")) {
        w.attackers.push(id("ZAF"));
    }
    w.score = 60;
    let link = state(&mut world)
        .statecraft
        .embassies
        .links
        .iter_mut()
        .find(|l| l.a == id("MMR") && l.b == id("ZAF"))
        .unwrap();
    link.level = Ties::Severed;
    link.a_post = Default::default();
    link.b_post = Default::default();
    let by = id("ZAF");
    if st(&world).trade.case(&by, &id("MMR")).is_none() {
        sanctioned(&mut world, "ZAF", "MMR", vec![SanctionMeasure::Finance]);
    }
    let with = world.sanctioners(&id("MMR"), &id("IND"));
    assert!(with.contains(&by));
    ok(
        &mut world,
        &content,
        TheatreOrder::OfferSettlement {
            war,
            demands: vec![],
            concessions: vec![Demand::LiftSanctions],
        },
    );
    if st(&world).war(war).is_none() {
        assert!(st(&world).trade.case(&by, &id("MMR")).is_none());
        assert!(!st(&world).has_pact(&by, &id("MMR"), Pact::Sanctions));
    } else {
        panic!("the losing side should take a white peace with something on top");
    }
}
#[test]
fn only_sanctions_that_hurt_the_economy_excuse_an_attack() {
    let blow = |measures: Vec<SanctionMeasure>| {
        let (content, mut world) = campaign("IND");
        set_opinion(&mut world, "IND", "BRA", 0);
        if !measures.is_empty() {
            sanctioned(&mut world, "IND", "BRA", measures);
        }
        declare(&mut world, &content, "BRA", WarGoal::Humiliate);
        world.infamy(&id("IND"))
    };
    let plain = blow(vec![]);
    assert_eq!(blow(vec![SanctionMeasure::Travel]), plain);
    assert!(blow(vec![SanctionMeasure::Energy]) < plain);
}
#[test]
fn proof_from_the_secret_service_is_a_ground_and_forged_papers_may_come_out() {
    let (content, mut world) = campaign("IND");
    hate(&mut world, "IND", "MMR");
    let (day, until) = (world.day, CampaignDay::new(world.day.units() + 720));
    for (kind, weight) in [(CaseKind::CaughtAgents, 70), (CaseKind::ForgedPapers, 55)] {
        state(&mut world)
            .statecraft
            .espionage
            .cases
            .push(EspionageCase {
                holder: id("IND"),
                against: id("MMR"),
                kind,
                weight,
                day,
                until,
            });
    }
    let grounds = world.war_grounds(&content, &id("IND"), &id("MMR"));
    let strength = |k| grounds.iter().find(|g| g.kind == k).map(|g| g.strength);
    assert_eq!(strength(GroundKind::ExposedOperation), Some(14));
    assert_eq!(strength(GroundKind::ForgedEvidence), Some(22));
    let quote = world
        .strategy_quote(&content, &world.player, &attack("MMR", WarGoal::Humiliate))
        .unwrap();
    assert!(quote.lines.iter().any(|l| l.contains("papers are forged")));
    let war = declare(&mut world, &content, "MMR", WarGoal::Humiliate);
    assert!(world.espionage_case(&id("IND"), &id("MMR")).is_none());
    assert_eq!(
        st(&world).theatre.causes[&war].kind,
        Some(GroundKind::ForgedEvidence)
    );
    // Sooner or later the truth is out, if the war lasts.
    for _ in 0..60 {
        let Some(w) = state(&mut world).wars.iter_mut().find(|w| w.id == war) else {
            break;
        };
        w.score = 0;
        advance(&mut world, &content, 30);
        world.validate(&content).unwrap();
        let cause = st(&world).theatre.causes.get(&war);
        if cause.is_some_and(|c| c.kind.is_none()) {
            assert!(world.events.iter().any(|e| e.text.contains("forged")));
            return;
        }
    }
}
