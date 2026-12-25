//! Embassies: levels, ambassadors, the ladder of quarrels, incidents and the AI.
use EmbassyOrder as E;
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    state(&mut world)
        .nations
        .get_mut(&id(player))
        .unwrap()
        .influence = INFLUENCE_CAP;
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn em(world: &World) -> &EmbassyState {
    &world.strategy.as_ref().unwrap().statecraft.embassies
}
fn order(o: E) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::Embassy(o))
}
fn quote(world: &World, content: &Content, o: E) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, &order(o))
}
/// Issue an order and check that it charges what the quote said.
fn ok(world: &mut World, content: &Content, o: E) -> Quote {
    let me = world.player.clone();
    let q = quote(world, content, o.clone()).unwrap_or_else(|e| panic!("{o:?}: {e}"));
    let before = world.strategy.as_ref().unwrap().nations[&me].influence;
    let cash = world.countries[&me].accounts.treasury.0;
    world
        .issue(
            content,
            Action::Strategy {
                action: order(o.clone()),
            },
        )
        .unwrap();
    if q.acceptance.as_ref().is_none_or(Acceptance::accepted) {
        let after = world.strategy.as_ref().unwrap().nations[&me].influence;
        assert_eq!(before - after, q.influence * 100, "{o:?}");
        assert_eq!(
            cash - world.countries[&me].accounts.treasury.0,
            q.cash.0,
            "{o:?}"
        );
    }
    world.validate(content).unwrap();
    q
}
fn no(world: &mut World, content: &Content, o: E, reason: &str) {
    let before = world.hash();
    let error = world
        .issue(content, Action::Strategy { action: order(o) })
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
/// Set opinion, whether or not the pair has a history.
fn opinion(world: &mut World, a: &str, b: &str, value: i32) {
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    let list = &mut state(world).relations;
    if let Some(r) = list.iter_mut().find(|r| r.a.0 == x && r.b.0 == y) {
        r.opinion = value;
    } else {
        list.push(Relation {
            a: id(x),
            b: id(y),
            opinion: value,
            pacts: vec![],
            sanctioned_by: None,
            truce_until: None,
            cooldown_until: None,
        });
        list.sort_by(|p, q| (&p.a, &p.b).cmp(&(&q.a, &q.b)));
    }
}
fn feeling(world: &World, a: &str, b: &str) -> i32 {
    world.strategy.as_ref().unwrap().opinion(&id(a), &id(b))
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}
fn trouble(world: &mut World, kind: TroubleKind, owner: &str, host: &str) -> u64 {
    let day = world.day;
    let s = state(world);
    let number = s.next_id;
    s.next_id += 1;
    s.statecraft.embassies.troubles.push(Trouble {
        id: number,
        kind,
        owner: id(owner),
        host: id(host),
        since: day,
        expires: CampaignDay::new(day.units() + TROUBLE_DAYS),
    });
    number
}

#[test]
fn the_world_opens_with_the_relations_of_january_2000() {
    let (content, world) = campaign("GBR");
    let powers = content.countries.len();
    assert_eq!(em(&world).links.len(), powers * (powers - 1) / 2);
    for (a, b, level) in [
        ("USA", "IRN", Ties::Interests),
        ("CUB", "USA", Ties::Interests),
        ("USA", "PRK", Ties::Severed),
        ("JPN", "PRK", Ties::Severed),
        ("FRA", "PRK", Ties::Severed),
        ("GBR", "PRK", Ties::Severed),
        ("DEU", "PRK", Ties::Interests),
        ("PRK", "MMR", Ties::Severed),
        ("USA", "MMR", Ties::Charge),
        ("CHN", "ZAF", Ties::Embassy),
        ("GBR", "USA", Ties::Mission),
        ("IND", "RUS", Ties::Embassy),
    ] {
        assert_eq!(world.ties(&id(a), &id(b)), level, "{a}-{b}");
        assert_eq!(
            world.ambassador(&id(a), &id(b)).is_some(),
            level >= Ties::Embassy
        );
    }
    // Every pair that was not ordinary says why.
    for l in &em(&world).links {
        if l.level != Ties::Embassy {
            assert!(opening_ties_note(&l.a, &l.b).is_some());
        }
    }
    // The opening list does not depend on the campaign seed.
    let other = World::new(&content, id("GBR"), 99).unwrap();
    assert_eq!(em(&other), em(&world));
    round_trip(&world, &content);
}

#[test]
fn no_relations_means_no_treaties_until_talks_begin() {
    let (content, mut world) = campaign("GBR");
    let pact = StrategyAction::ProposePact {
        target: id("PRK"),
        pact: Pact::Trade,
    };
    let draft = StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
        target: id("PRK"),
        draft: TreatyDraft {
            give: vec![TreatyArticle::Investment],
            want: vec![],
            years: 5,
            favour: false,
        },
    });
    for action in [&pact, &draft] {
        let e = world
            .strategy_quote(&content, &id("GBR"), action)
            .unwrap_err();
        assert!(e.contains("no diplomatic relations"), "{e}");
    }
    no(
        &mut world,
        &content,
        E::Visit { target: id("PRK") },
        "full embassies",
    );
    opinion(&mut world, "GBR", "PRK", -20);
    let q = ok(&mut world, &content, E::Raise { target: id("PRK") });
    assert!(q.acceptance.unwrap().accepted());
    assert_eq!(world.ties(&id("GBR"), &id("PRK")), Ties::Interests);
    assert!(world.strategy_quote(&content, &id("GBR"), &draft).is_ok());
    no(
        &mut world,
        &content,
        E::Raise { target: id("PRK") },
        "not discuss it again",
    );
    // A refusal is explained and closes the subject for a while.
    opinion(&mut world, "GBR", "MMR", -100);
    no(
        &mut world,
        &content,
        E::Raise { target: id("GBR") },
        "another government",
    );
    opinion(&mut world, "FRA", "GBR", -40);
    let q = ok(&mut world, &content, E::Raise { target: id("FRA") });
    assert!(!q.acceptance.unwrap().accepted());
    assert_eq!(world.ties(&id("GBR"), &id("FRA")), Ties::Embassy);
    round_trip(&world, &content);
}

#[test]
fn an_ambassador_is_chosen_from_three_and_changes_the_numbers() {
    let (content, mut world) = campaign("GBR");
    let (me, host) = (id("GBR"), id("FRA"));
    let list = world.ambassador_candidates(&content, &me, &host);
    assert_eq!(list.len(), 3);
    assert!(list.iter().all(|c| (720..=1440).contains(&c.days)));
    let mut kinds: Vec<_> = list.iter().map(|c| c.calling).collect();
    kinds.sort();
    kinds.dedup();
    assert_eq!(kinds.len(), 3, "three different people");
    let absent = Calling::ALL.iter().find(|c| !kinds.contains(c)).unwrap();
    no(
        &mut world,
        &content,
        E::Appoint {
            target: host.clone(),
            calling: *absent,
        },
        "no longer available",
    );
    for c in &list {
        let mut w = world.clone();
        ok(
            &mut w,
            &content,
            E::Appoint {
                target: host.clone(),
                calling: c.calling,
            },
        );
        assert_eq!(w.ambassador(&me, &host).unwrap().name, c.name);
        assert!(!w.embassy_work(&me, &host).is_empty());
    }
    // Each calling moves the number it promises.
    let mut set = |calling| {
        let l = state(&mut world)
            .statecraft
            .embassies
            .links
            .iter_mut()
            .find(|l| l.a.0 == "FRA" && l.b.0 == "GBR")
            .unwrap();
        l.b_post.ambassador.as_mut().unwrap().calling = calling;
        let draft = TreatyDraft {
            give: vec![TreatyArticle::Investment],
            want: vec![],
            years: 5,
            favour: false,
        };
        let growth: i32 = world.network_growth(&me, &host).iter().map(|p| p.1).sum();
        (
            world
                .treaty_acceptance(&content, &me, &host, &draft)
                .score(),
            world.trade_value(&content, &me, &host),
            growth,
            world.warning_chance(&me, &host),
        )
    };
    let career = set(Calling::Career);
    let trader = set(Calling::Trader);
    let friend = set(Calling::Confidant);
    let spy = set(Calling::Spymaster);
    assert!(trader.1 > career.1);
    assert_eq!(friend.0 - spy.0, 10);
    assert_eq!(spy.2 - career.2, 4);
    assert!(spy.3 > trader.3);
    // Every calling helps in one way and hurts in another.
    for c in Calling::ALL {
        assert!(!c.strength().is_empty() && !c.weakness().is_empty());
    }
}

#[test]
fn an_empty_desk_is_reported_and_then_filled() {
    let (content, mut world) = campaign("GBR");
    let day = world.day;
    let l = state(&mut world)
        .statecraft
        .embassies
        .links
        .iter_mut()
        .find(|l| l.a.0 == "GBR" && l.b.0 == "JPN")
        .unwrap();
    l.a_post.ambassador.as_mut().unwrap().until = CampaignDay::new(day.units() + 10);
    advance(&mut world, &content, 31);
    assert!(world.ambassador(&id("GBR"), &id("JPN")).is_none());
    assert!(
        world
            .events
            .iter()
            .any(|e| e.text.contains("A posting ends"))
    );
    advance(&mut world, &content, 90);
    assert!(world.ambassador(&id("GBR"), &id("JPN")).is_some());
}

#[test]
fn quarrels_climb_a_ladder_that_ends_in_silence() {
    let (content, mut world) = campaign("GBR");
    let them = id("RUS");
    let target = || id("RUS");
    let before = feeling(&world, "GBR", "RUS");
    ok(&mut world, &content, E::Recall { target: target() });
    assert!(world.ambassador(&id("GBR"), &them).is_none());
    assert_eq!(world.warning_chance(&id("GBR"), &them), 0);
    no(
        &mut world,
        &content,
        E::Recall { target: target() },
        "no ambassador at work",
    );
    ok(&mut world, &content, E::SendBack { target: target() });
    ok(&mut world, &content, E::Summon { target: target() });
    assert!(world.events.iter().any(|e| e.text.contains("is called in")));
    no(
        &mut world,
        &content,
        E::Summon { target: target() },
        "so soon",
    );
    ok(&mut world, &content, E::Expel { target: target() });
    let link = em(&world).link(&id("GBR"), &them).unwrap();
    assert_eq!(link.post(&them).staff_lost, 1);
    assert_eq!(link.post(&id("GBR")).staff_lost, 0);
    no(
        &mut world,
        &content,
        E::Expel { target: target() },
        "only recently",
    );
    assert!(feeling(&world, "GBR", "RUS") <= before - 12);
    round_trip(&world, &content);
    // Three rounds empty the house, and the level falls by itself.
    for _ in 0..2 {
        state(&mut world)
            .statecraft
            .embassies
            .links
            .iter_mut()
            .for_each(|l| {
                l.a_post.expel_after = None;
                l.b_post.expel_after = None;
            });
        ok(&mut world, &content, E::Expel { target: target() });
    }
    assert_eq!(world.ties(&id("GBR"), &them), Ties::Charge);
    ok(&mut world, &content, E::Lower { target: target() });
    no(
        &mut world,
        &content,
        E::Lower { target: target() },
        "break off",
    );
    ok(&mut world, &content, E::Sever { target: target() });
    assert_eq!(world.ties(&id("GBR"), &them), Ties::Severed);
    no(
        &mut world,
        &content,
        E::Raise { target: target() },
        "not discuss it again",
    );
    no(
        &mut world,
        &content,
        E::Sever { target: id("USA") },
        "your partner",
    );
    round_trip(&world, &content);
}

#[test]
fn an_expulsion_is_answered_and_an_answer_ends_the_round() {
    let content = Content::grand_strategy_bundled().unwrap();
    let (mut answered, mut again) = (0, 0);
    for seed in 0..12 {
        let mut world = World::new(&content, id("GBR"), seed).unwrap();
        ok(&mut world, &content, E::Expel { target: id("RUS") });
        advance(&mut world, &content, 15);
        let lost = em(&world)
            .link(&id("GBR"), &id("RUS"))
            .unwrap()
            .post(&id("GBR"))
            .staff_lost;
        if lost == 0 {
            continue;
        }
        answered += 1;
        assert!(world.is_answer(&id("GBR"), &id("RUS")));
        // Our own rest has not run out, so only their next step could go on.
        advance(&mut world, &content, 46);
        let link = em(&world).link(&id("GBR"), &id("RUS")).unwrap();
        again += i32::from(link.post(&id("GBR")).staff_lost > 1);
    }
    assert!(answered >= 8, "{answered} of 12 answered");
    assert!(again <= 3, "{again} went on");
}

#[test]
fn war_breaks_relations_and_peace_does_not_restore_them() {
    let (content, mut world) = campaign("USA");
    opinion(&mut world, "MMR", "USA", -80);
    let me = id("USA");
    assert_eq!(world.ties(&me, &id("MMR")), Ties::Charge);
    let war = StrategyAction::DeclareWar {
        target: id("MMR"),
        goal: WarGoal::Humiliate,
    };
    world
        .issue(&content, Action::Strategy { action: war })
        .unwrap();
    assert_eq!(world.ties(&me, &id("MMR")), Ties::Severed);
    no(
        &mut world,
        &content,
        E::Raise { target: id("MMR") },
        "at war",
    );
    world.validate(&content).unwrap();
    let mut broken = world.clone();
    state(&mut broken)
        .statecraft
        .embassies
        .links
        .iter_mut()
        .find(|l| l.a.0 == "MMR" && l.b.0 == "USA")
        .unwrap()
        .level = Ties::Embassy;
    assert!(broken.validate(&content).is_err());
}

#[test]
fn a_state_visit_mends_more_between_cold_governments() {
    let (content, mut world) = campaign("GBR");
    let warm = quote(&world, &content, E::Visit { target: id("FRA") }).unwrap();
    assert!(warm.lines.iter().any(|l| l.contains("+7 opinion")));
    opinion(&mut world, "CHN", "GBR", -4);
    let q = ok(&mut world, &content, E::Visit { target: id("CHN") });
    assert!(q.acceptance.unwrap().accepted());
    assert_eq!(feeling(&world, "GBR", "CHN"), 8);
    assert_eq!(em(&world).visits.len(), 1);
    no(
        &mut world,
        &content,
        E::Visit { target: id("CHN") },
        "too recent",
    );
    no(
        &mut world,
        &content,
        E::Visit { target: id("FRA") },
        "only just travelled",
    );
    advance(&mut world, &content, 120);
    assert!(quote(&world, &content, E::Visit { target: id("FRA") }).is_ok());
}

#[test]
fn every_incident_has_priced_answers_and_a_free_way_out() {
    let (content, world) = campaign("GBR");
    for kind in TroubleKind::ALL {
        for (owner, host) in [("GBR", "RUS"), ("RUS", "GBR")] {
            let mut open = world.clone();
            let number = trouble(&mut open, *kind, owner, host);
            open.validate(&content).unwrap();
            let t = em(&open).troubles[0].clone();
            assert!(t.story(&content, &id("GBR")).contains("Russia"));
            let answers = t.answers(&id("GBR"));
            let last = answers.last().unwrap();
            assert_eq!((last.influence, last.cash), (0, 0), "{kind:?}");
            for option in 0..answers.len() {
                let mut w = open.clone();
                let q = ok(
                    &mut w,
                    &content,
                    E::Settle {
                        trouble: number,
                        option,
                    },
                );
                assert!(!q.lines.is_empty());
                let odds = w.trouble_odds(&t, &id("GBR"), option);
                assert_eq!(
                    odds.is_some(),
                    q.lines.iter().any(|l| l.contains("% chance"))
                );
                assert!(em(&w).troubles.is_empty());
            }
            no(
                &mut open,
                &content,
                E::Settle {
                    trouble: number,
                    option: 9,
                },
                "Unknown answer",
            );
            // Nobody decides: the free answer applies on the last day.
            advance(&mut open, &content, TROUBLE_DAYS);
            assert!(em(&open).troubles.iter().all(|t| t.id != number));
        }
    }
}

#[test]
fn a_regional_embassy_holds_a_share_the_envoy_has_left() {
    let (content, mut world) = campaign("GBR");
    let me = id("GBR");
    let slots = world.regional_embassy_slots(&content, &me);
    let leaning = |code: &str| {
        content
            .strategy
            .as_ref()
            .unwrap()
            .minor(code)
            .unwrap()
            .leanings
            .get(&id("GBR"))
            .copied()
            .unwrap_or(0)
    };
    let codes: Vec<String> = state(&mut world)
        .minors
        .iter()
        .filter(|(_, m)| m.sphere.is_none())
        .map(|(c, _)| c.clone())
        .filter(|c| leaning(c) >= 5)
        .collect();
    let code = codes[0].clone();
    let share = leaning(&code) + 4;
    state(&mut world)
        .minors
        .get_mut(&code)
        .unwrap()
        .influence
        .insert(me.clone(), share.max(12));
    let before = world.minor_trend(&content, &code, &me);
    ok(
        &mut world,
        &content,
        E::OpenRegional {
            state: code.clone(),
        },
    );
    assert!(before < 0 && world.minor_trend(&content, &code, &me) == 0);
    no(
        &mut world,
        &content,
        E::OpenRegional {
            state: code.clone(),
        },
        "already run",
    );
    for c in codes.iter().skip(1).take(slots - 1) {
        let m = state(&mut world).minors.get_mut(c).unwrap();
        m.influence.insert(me.clone(), 15);
        state(&mut world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
        ok(&mut world, &content, E::OpenRegional { state: c.clone() });
    }
    let more = codes[slots].clone();
    let m = state(&mut world).minors.get_mut(&more).unwrap();
    m.influence.insert(me.clone(), 15);
    no(
        &mut world,
        &content,
        E::OpenRegional { state: more },
        "Close one first",
    );
    round_trip(&world, &content);
    ok(
        &mut world,
        &content,
        E::CloseRegional {
            state: code.clone(),
        },
    );
    assert!(!world.regional_embassy(&me, &code));
}

#[test]
fn letters_about_embassies_can_be_accepted_or_refused() {
    let (content, mut world) = campaign("GBR");
    let expires = CampaignDay::new(world.day.units() + 40);
    let post = |world: &mut World, from: &str, offer| {
        let s = state(world);
        let number = s.next_id;
        s.next_id += 1;
        s.statecraft.offers.push(StatecraftOffer {
            id: number,
            from: id(from),
            kind: StatecraftOfferKind::Embassy(offer),
            expires,
        });
        number
    };
    let a = post(&mut world, "PRK", EmbassyOffer::Raise(Ties::Interests));
    let b = post(&mut world, "IND", EmbassyOffer::Visit);
    let c = post(&mut world, "BRA", EmbassyOffer::Raise(Ties::Mission));
    world.validate(&content).unwrap();
    let answer = |offer, accept| Action::Strategy {
        action: StrategyAction::Statecraft(StatecraftOrder::AnswerOffer { offer, accept }),
    };
    world.issue(&content, answer(a, true)).unwrap();
    assert_eq!(world.ties(&id("GBR"), &id("PRK")), Ties::Interests);
    let before = feeling(&world, "GBR", "IND");
    world.issue(&content, answer(b, true)).unwrap();
    assert_eq!(feeling(&world, "GBR", "IND"), (before + 7).min(100));
    world.issue(&content, answer(c, false)).unwrap();
    assert_eq!(world.ties(&id("GBR"), &id("BRA")), Ties::Embassy);
    world.validate(&content).unwrap();
    round_trip(&world, &content);
}

/// Leaders travel once their government has goodwill to spend and hosts who would have them.
#[test]
fn leaders_with_goodwill_to_spend_visit_willing_hosts() {
    let (content, mut world) = campaign("GBR");
    let me = world.player.clone();
    for _ in 0..12 {
        for (id, n) in &mut state(&mut world).nations {
            if *id != me {
                n.influence = INFLUENCE_CAP;
            }
        }
        advance(&mut world, &content, 30);
    }
    let visits = &em(&world).visits;
    let abroad = visits.iter().filter(|v| v.guest != me).count();
    let powers = world.countries.len();
    assert!(
        (3..=powers * 2).contains(&abroad),
        "{abroad} visits by {powers} powers"
    );
}

/// Governments left to themselves use every part of it, at a bearable rate, and the
/// same campaign always runs the same way.
#[test]
fn other_governments_use_their_embassies() {
    let run = || {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, id("GBR"), 5).unwrap();
        advance(&mut world, &content, 720);
        round_trip(&world, &content);
        world
    };
    let world = run();
    let e = em(&world);
    assert!(
        !e.visits.is_empty() && e.visits.len() <= 24,
        "{}",
        e.visits.len()
    );
    assert!(!e.regional.is_empty());
    let moved = e
        .links
        .iter()
        .filter(|l| l.level != opening_ties(&l.a, &l.b))
        .count();
    assert!((1..=30).contains(&moved), "{moved} relations changed level");
    let busy = |id: &CountryId| {
        e.links.iter().any(|l| {
            l.level >= Ties::Embassy
                && (&l.a == id || &l.b == id)
                && l.post(id).ambassador.is_none()
                && l.post(id)
                    .vacant_since
                    .is_some_and(|d| d.units() + 31 < world.day.units())
        })
    };
    assert!(
        world
            .countries
            .keys()
            .filter(|c| **c != world.player)
            .all(|c| !busy(c))
    );
    assert_eq!(run().hash(), world.hash());
}
