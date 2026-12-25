//! Laws after the vote and the road to it: ties, procedure, enforcement,
//! challenges, clauses, outsiders' bills and national programmes.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), seed).unwrap();
    (content, world)
}
fn polity(world: &mut World) -> &mut Polity {
    let me = world.player.clone();
    let politics = &mut world.strategy.as_mut().unwrap().politics;
    politics.countries.get_mut(&me).unwrap()
}
fn mine(world: &World) -> &Polity {
    world.politics_of(&world.player).unwrap()
}
fn action(order: PoliticsOrder) -> StrategyAction {
    StrategyAction::Politics(order)
}
fn fund(world: &mut World) {
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
/// Give an order, check the charge and return the quote.
fn ok(world: &mut World, content: &Content, order: PoliticsOrder) -> Quote {
    fund(world);
    let me = world.player.clone();
    let quote = world
        .strategy_quote(content, &me, &action(order.clone()))
        .unwrap_or_else(|e| panic!("{order:?}: {e}"));
    assert!(!quote.lines.is_empty(), "{order:?} explains itself");
    let action = action(order.clone());
    world.issue(content, Action::Strategy { action }).unwrap();
    let left = world.strategy.as_ref().unwrap().nations[&me].influence;
    assert_eq!(INFLUENCE_CAP - left, quote.influence * 100, "{order:?}");
    world.validate(content).unwrap();
    quote
}
fn no(world: &mut World, content: &Content, order: PoliticsOrder, reason: &str) {
    fund(world);
    let before = world.hash();
    let action = action(order);
    let error = world
        .issue(content, Action::Strategy { action })
        .unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
    assert_eq!(world.hash(), before, "a refused order changes nothing");
}
fn law(order: LawOrder) -> PoliticsOrder {
    PoliticsOrder::Law(order)
}
fn propose(law: Statute) -> PoliticsOrder {
    PoliticsOrder::Propose { law, decree: false }
}
/// First law in a field that the government could propose today.
fn sponsored(world: &mut World, content: &Content, fields: &[LawCategory]) -> Statute {
    fund(world);
    let me = world.player.clone();
    STATUTES
        .iter()
        .filter(|d| fields.contains(&d.category))
        .map(|d| d.law)
        .find(|l| {
            world
                .strategy_quote(content, &me, &action(propose(*l)))
                .is_ok()
        })
        .unwrap_or_else(|| panic!("{}: nothing to propose in {fields:?}", me.0))
}
const PEOPLE: &[LawCategory] = &[
    LawCategory::Health,
    LawCategory::Pensions,
    LawCategory::Land,
    LawCategory::Resources,
    LawCategory::Welfare,
];
fn days(world: &mut World, content: &Content, n: u32) {
    for _ in 0..n {
        world.advance(content, DaySpan::new(1)).unwrap();
        if world.day.units().is_multiple_of(15) {
            world.validate(content).unwrap();
        }
    }
}
/// Pass a law without leaving its road to luck.
fn pass(world: &mut World, content: &Content, wanted: Statute) {
    ok(world, content, propose(wanted));
    let me = world.player.clone();
    for _ in 0..500 {
        let Some(b) = polity(world).bill.as_mut() else {
            break;
        };
        b.momentum = 80;
        b.delaying = 0;
        b.stalls = 0;
        days(world, content, 1);
    }
    assert_eq!(world.law_in_force(&me, wanted.category()), wanted);
}
fn records(world: &World, words: &str) -> bool {
    mine(world).records.iter().any(|r| r.text.contains(words))
}
fn reload(content: &Content, world: &World) -> World {
    let text = serde_json::to_string(world).unwrap();
    let back: World = serde_json::from_str(&text).unwrap();
    back.validate(content).unwrap();
    assert_eq!(back.hash(), world.hash());
    back
}

#[test]
fn the_statute_book_is_complete_and_every_opening_obeys_the_ties() {
    for (i, d) in STATUTES.iter().enumerate() {
        assert_eq!(d.law as usize, i, "{}", d.law.label());
        assert!(!d.text.is_empty() && d.law.label().len() <= 32);
    }
    for c in LawCategory::ALL {
        assert!((3..=8).contains(&c.laws().count()), "{}", c.label());
    }
    let (content, world) = campaign("GBR", 1);
    for c in &content.countries {
        let p = world.politics_of(&c.id).unwrap();
        for category in LawCategory::ALL {
            let held = p.law(*category);
            assert_eq!(held.category(), *category);
            assert_eq!(held.suits(&p.regime), Ok(()), "{}", c.id.0);
            assert_eq!(
                p.barriers(held).next(),
                None,
                "{}: {}",
                c.id.0,
                held.label()
            );
        }
    }
}
#[test]
fn ties_and_programmes_never_ask_for_the_impossible() {
    for t in TIES {
        assert!(!t.others.is_empty() && !t.why.is_empty());
        for o in t.others {
            assert_ne!(t.law.category(), o.category(), "{}", t.law.label());
        }
    }
    for k in LawProgramme::ALL {
        let d = k.definition();
        assert!((3..=4).contains(&d.laws.len()) && !d.bonus.is_empty());
        for (i, a) in d.laws.iter().enumerate() {
            for b in &d.laws[i + 1..] {
                assert_ne!(a.category(), b.category(), "{}", k.label());
                assert!(!clashes(*a, *b), "{}: {a:?} {b:?}", k.label());
            }
        }
    }
}
#[test]
fn a_reform_path_leads_to_the_law_step_by_step() {
    let mut walked = 0;
    for player in ["CHN", "GBR", "SAU", "USA", "IRN"] {
        let (content, mut world) = campaign(player, 1);
        let me = world.player.clone();
        for d in &STATUTES {
            let p = mine(&world).clone();
            if d.category == LawCategory::Rule || p.has(d.law) || p.law_open(d.law).is_ok() {
                continue;
            }
            no(&mut world, &content, propose(d.law), "");
            let Ok(path) = world.reform_path(&me, d.law) else {
                continue;
            };
            assert_eq!(path.last(), Some(&d.law));
            for step in &path {
                assert_eq!(mine(&world).law_open(*step), Ok(()), "{player} {path:?}");
                polity(&mut world).laws.insert(step.category(), *step);
            }
            walked += 1;
            *polity(&mut world) = p;
        }
    }
    assert!(walked >= 5, "{walked}");
}
#[test]
fn every_system_has_its_own_road_to_a_law() {
    let mut routes = std::collections::BTreeSet::new();
    for (player, body) in [
        ("GBR", "House of Lords"),
        ("USA", "President's desk"),
        ("FRA", "President's desk"),
        ("CHN", "Politburo"),
        ("CUB", "Politburo"),
        ("SAU", "Royal council"),
        ("IRN", "Guardian Council"),
        ("PRK", ""),
        ("MMR", "Junta council"),
    ] {
        let (_, world) = campaign(player, 1);
        let route = world.law_route(&world.player, Statute::NationalPolice, false);
        assert!((3..=6).contains(&route.len()), "{player}");
        assert!(
            body.is_empty() || route.iter().any(|s| s.name == body),
            "{player}: {route:?}"
        );
        routes.insert(route.iter().map(|s| s.name.clone()).collect::<Vec<_>>());
        for d in &STATUTES {
            if mine(&world).law_open(d.law).is_ok() {
                let ahead = world.law_outlook(&world.player, d.law);
                assert!((0..=100).contains(&ahead.chance));
                assert!(ahead.days >= 20);
            }
        }
    }
    assert!(routes.len() >= 7, "{routes:?}");
}
#[test]
fn head_counts_add_up_and_the_constitution_needs_more() {
    for player in ["GBR", "USA", "IND", "CHN", "SAU", "IRN", "MMR"] {
        let (content, mut world) = campaign(player, 2);
        let me = world.player.clone();
        let wanted = sponsored(&mut world, &content, PEOPLE);
        ok(&mut world, &content, propose(wanted));
        let b = mine(&world).bill.clone().unwrap();
        let mut bodies = 0;
        for stage in world.bill_route(&me, &b) {
            let Some(c) = world.head_count(&me, &b, &stage) else {
                continue;
            };
            bodies += 1;
            assert_eq!(c.yes + c.no + c.undecided, c.seats, "{player}");
            assert_eq!(c.benches.iter().map(|x| x.seats).sum::<i32>(), c.seats);
            assert!(c.need > c.seats / 2 && c.need <= c.seats);
            for x in &c.benches {
                assert_eq!(x.yes + x.no + x.undecided, x.seats);
                assert!(!x.reasons.is_empty());
                assert!(!world.bench_name(&content, &me, &x.bench).contains(':'));
            }
        }
        assert!(bodies > 0, "{player}");
    }
    let (content, mut world) = campaign("USA", 2);
    let me = world.player.clone();
    let wanted = sponsored(&mut world, &content, PEOPLE);
    ok(&mut world, &content, propose(wanted));
    let mut b = mine(&world).bill.clone().unwrap();
    let stage = world.bill_route(&me, &b)[2].clone();
    let plain = world.head_count(&me, &b, &stage).unwrap().need;
    b.law = Statute::IndependentCourts;
    assert!(world.head_count(&me, &b, &stage).unwrap().need > plain);
}
#[test]
fn deals_wording_and_whips_move_votes() {
    let (content, mut world) = campaign("GBR", 3);
    let me = world.player.clone();
    let wanted = Statute::PublicHousing;
    if mine(&world).has(wanted) {
        polity(&mut world)
            .laws
            .insert(LawCategory::Land, Statute::LandMarket);
    }
    ok(&mut world, &content, propose(wanted));
    no(
        &mut world,
        &content,
        law(LawOrder::StripAmendment),
        "no hostile amendment",
    );
    no(&mut world, &content, law(LawOrder::Closure), "Nobody");
    no(
        &mut world,
        &content,
        law(LawOrder::Confidence),
        "before the lower house",
    );
    let stage = {
        let b = mine(&world).bill.clone().unwrap();
        world.bill_route(&me, &b)[2].clone()
    };
    let count = |world: &World| {
        let b = mine(world).bill.clone().unwrap();
        world.head_count(&me, &b, &stage).unwrap()
    };
    let bench = count(&world)
        .benches
        .into_iter()
        .filter(|x| !x.governs)
        .max_by_key(|x| x.seats)
        .unwrap();
    let deal = law(LawOrder::Deal {
        bench: bench.bench.clone(),
    });
    let quote = ok(&mut world, &content, deal.clone());
    assert!(quote.cash.0 > 0);
    let after = count(&world);
    let now = after
        .benches
        .iter()
        .find(|x| x.bench == bench.bench)
        .unwrap();
    assert!(now.stance > bench.stance && now.yes >= bench.yes);
    no(&mut world, &content, deal, "named their price");

    // Clauses are limited and each kind of exemption is used once.
    let foe = world
        .law_leanings(&me, wanted)
        .into_iter()
        .find(|l| l.lean < 0)
        .unwrap()
        .group;
    for clause in [
        BillClause::Sunset,
        BillClause::Exempt(foe),
        BillClause::Phased,
    ] {
        ok(&mut world, &content, law(LawOrder::Amend { clause }));
        no(
            &mut world,
            &content,
            law(LawOrder::Amend { clause }),
            "Already",
        );
    }
    let more = law(LawOrder::Amend {
        clause: BillClause::Enforced,
    });
    no(&mut world, &content, more, "at most");

    // Opponents' tricks have answers.
    let b = polity(&mut world).bill.as_mut().unwrap();
    b.clauses.push(BillClause::PoisonPill);
    b.delaying = 2;
    let time = mine(&world).floor_time;
    ok(&mut world, &content, law(LawOrder::StripAmendment));
    ok(&mut world, &content, law(LawOrder::Closure));
    assert_eq!(mine(&world).floor_time, time - 1);
    let b = mine(&world).bill.as_ref().unwrap();
    assert!(b.delaying == 0 && !b.clauses.contains(&BillClause::PoisonPill));
    ok(&mut world, &content, law(LawOrder::Urgent));
    let expected = time - 2;
    assert_eq!(mine(&world).floor_time, expected);
}
#[test]
fn a_lost_confidence_vote_brings_early_elections() {
    let mut outcomes = [false; 2];
    for (seed, winnable) in [(4, true), (5, false)] {
        let (content, mut world) = campaign("GBR", seed);
        let wanted = if winnable {
            Statute::UniversalCare
        } else {
            Statute::Guardianship
        };
        let me = world.player.clone();
        ok(&mut world, &content, propose(Statute::UniversalCare));
        let b = polity(&mut world).bill.as_mut().unwrap();
        b.phase = 2;
        b.law = wanted;
        if !winnable {
            // Nobody but the government wants this, and the government barely.
            for g in &mut polity(&mut world).groups {
                g.mood = 5;
            }
        }
        let before = world
            .head_count(
                &me,
                mine(&world).bill.as_ref().unwrap(),
                &world.law_route(&me, wanted, false)[2],
            )
            .unwrap();
        ok(&mut world, &content, law(LawOrder::Confidence));
        let b = polity(&mut world).bill.as_mut().unwrap();
        b.delaying = 0;
        for _ in 0..60 {
            days(&mut world, &content, 1);
            let voted = mine(&world).divisions.iter().any(|d| d.law == wanted);
            if voted {
                break;
            }
        }
        let vote = mine(&world)
            .divisions
            .iter()
            .find(|d| d.law == wanted)
            .cloned()
            .unwrap_or_else(|| panic!("no vote: {before:?}"));
        outcomes[usize::from(vote.passed)] = true;
        if vote.passed {
            assert!(mine(&world).bill.is_some());
        } else {
            assert!(mine(&world).bill.is_none());
            assert!(records(&world, "and the government with it"));
            let lost = |m: &Memory| m.reason == "Confidence lost" && m.amount == -12;
            assert!(mine(&world).memories.iter().any(lost));
            let soon = world.day.units() + 30;
            let election = world.countries[&me].next_election.unwrap();
            assert!(election.units() <= soon);
        }
    }
    assert_eq!(outcomes, [true, true]);
}
#[test]
fn a_law_takes_hold_slowly_and_the_old_one_fades() {
    for player in ["GBR", "CHN"] {
        let (content, mut world) = campaign(player, 6);
        let wanted = sponsored(&mut world, &content, PEOPLE);
        let field = wanted.category();
        pass(&mut world, &content, wanted);
        let start = mine(&world).enforced(field);
        assert!(start < 60, "{player}: {start}");
        assert!(mine(&world).enforced(LawCategory::Policing) == 100);
        assert!(!world.enforcement_reasons(&world.player, field).is_empty());
        let push = law(LawOrder::Enforce { category: field });
        ok(&mut world, &content, push.clone());
        assert_eq!(mine(&world).enforced(field), start + 15);
        no(&mut world, &content, push, "You can order more from");
        let settled = law(LawOrder::Enforce {
            category: LawCategory::Policing,
        });
        no(
            &mut world,
            &content,
            settled,
            "in force since before you took office",
        );
        polity(&mut world).challenge = None;
        days(&mut world, &content, 400);
        if mine(&world).has(wanted) {
            assert!(mine(&world).enforced(field) > start + 15);
        }
        // A save in the middle of all this goes on exactly as before.
        let mut twin = reload(&content, &world);
        days(&mut world, &content, 60);
        days(&mut twin, &content, 60);
        assert_eq!(world.hash(), twin.hash());
    }
}
#[test]
fn sunset_laws_lapse_unless_they_are_renewed() {
    for renew in [false, true] {
        let (content, mut world) = campaign("GBR", 7);
        let wanted = sponsored(&mut world, &content, PEOPLE);
        let field = wanted.category();
        let old = mine(&world).law(field);
        ok(&mut world, &content, propose(wanted));
        let sunset = law(LawOrder::Amend {
            clause: BillClause::Sunset,
        });
        ok(&mut world, &content, sunset);
        for _ in 0..500 {
            let Some(b) = polity(&mut world).bill.as_mut() else {
                break;
            };
            b.momentum = 80;
            b.delaying = 0;
            b.stalls = 0;
            days(&mut world, &content, 1);
        }
        let order = law(LawOrder::Renew { category: field });
        assert!(mine(&world).has(wanted));
        no(&mut world, &content, order.clone(), "Too early");
        let soon = CampaignDay::new(world.day.units() + 20);
        let p = polity(&mut world);
        p.challenge = None;
        p.floor_time = 1;
        p.rollouts.get_mut(&field).unwrap().until = Some(soon);
        if renew {
            ok(&mut world, &content, order);
        }
        days(&mut world, &content, 25);
        let now = mine(&world).law(field);
        assert_eq!(now, if renew { wanted } else { old });
    }
}
#[test]
fn laws_are_contested_in_courts_and_in_corridors() {
    let mut fates = std::collections::BTreeSet::new();
    for player in ["USA", "CUB"] {
        for seed in 0..6 {
            let (content, mut world) = campaign(player, seed);
            let elected = mine(&world).regime.competitive();
            let wanted = if elected {
                Statute::BulkCollection
            } else {
                Statute::PrivateEnergy
            };
            let category = wanted.category();
            let old = mine(&world).law(category);
            if mine(&world).has(wanted) {
                continue;
            }
            let day = world.day;
            let p = polity(&mut world);
            p.laws.insert(category, wanted);
            p.rollouts.insert(
                category,
                Rollout {
                    law: wanted,
                    old,
                    since: day,
                    level: 30,
                    clauses: vec![],
                    until: None,
                },
            );
            p.challenge = Some(Challenge {
                kind: ChallengeKind::of(&p.regime),
                law: wanted,
                leader: GroupKind::Civic,
                started: day,
                deadline: CampaignDay::new(day.units() + 10),
                defended: false,
            });
            // The government wants the old law back while the judges think.
            p.bill = Some(Bill::new(old, day, CampaignDay::new(day.units() + 40)));
            world.validate(&content).unwrap();
            let me = world.player.clone();
            let odds = world.challenge_odds(&me);
            if seed == 0 {
                let settle = law(LawOrder::AnswerChallenge {
                    answer: ChallengeAnswer::Settle,
                });
                ok(&mut world, &content, settle);
                assert!(mine(&world).challenge.is_none() && mine(&world).has(wanted));
                continue;
            }
            let defend = law(LawOrder::AnswerChallenge {
                answer: ChallengeAnswer::Defend,
            });
            ok(&mut world, &content, defend.clone());
            assert!(world.challenge_odds(&me) > odds);
            no(&mut world, &content, defend, "already on it");
            days(&mut world, &content, 12);
            world.validate(&content).unwrap();
            let p = mine(&world);
            assert!(p.challenge.is_none());
            assert_eq!(p.bill.is_none(), !p.has(wanted));
            fates.insert(match p.rollouts.get(&category) {
                _ if !p.has(wanted) => "fallen",
                Some(r) if r.clauses.contains(&BillClause::Narrowed) => "cut back",
                _ => "stands",
            });
        }
    }
    assert!(fates.len() >= 2, "{fates:?}");
}
#[test]
fn presidents_sign_orders_and_prime_ministers_cannot() {
    let (content, mut world) = campaign("USA", 8);
    let order = |law| PoliticsOrder::Propose { law, decree: true };
    no(
        &mut world,
        &content,
        order(Statute::IndependentCourts),
        "rules of the game",
    );
    let wanted = sponsored(&mut world, &content, PEOPLE);
    let quote = ok(&mut world, &content, order(wanted));
    assert!(quote.lines.iter().any(|l| l.contains("revoke")));
    days(&mut world, &content, 13);
    assert!(mine(&world).has(wanted));
    let r = &mine(&world).rollouts[&wanted.category()];
    assert_eq!(r.clauses, [BillClause::Executive]);
    let next = [
        LawCategory::Taxation,
        LawCategory::Trade,
        LawCategory::Environment,
        LawCategory::Labour,
    ];
    let next = sponsored(&mut world, &content, &next);
    no(&mut world, &content, order(next), "still being argued over");
    // Prime ministers have no such pen.
    let (content, mut world) = campaign("GBR", 8);
    let wanted = sponsored(&mut world, &content, PEOPLE);
    no(&mut world, &content, order(wanted), "state of emergency");
}
#[test]
fn outsiders_bills_can_be_adopted_buried_or_vetoed() {
    let side = |world: &mut World, passed, share| {
        let day = world.day;
        let p = polity(world);
        p.bill = None;
        p.side_bill = Some(SideBill {
            law: Statute::PublicHousing,
            sponsor: GroupKind::Labour,
            started: day,
            next: CampaignDay::new(day.units() + 40),
            passed,
            share,
        });
    };
    let answer = |answer| law(LawOrder::AnswerSideBill { answer });
    for player in ["USA", "CHN"] {
        let (content, mut world) = campaign(player, 9);
        no(
            &mut world,
            &content,
            answer(SideAnswer::Block),
            "No outside bill",
        );
        side(&mut world, false, 0);
        no(&mut world, &content, answer(SideAnswer::Veto), "");
        ok(&mut world, &content, answer(SideAnswer::Block));
        assert!(mine(&world).side_bill.is_none());
        side(&mut world, false, 0);
        ok(&mut world, &content, answer(SideAnswer::GiveTime));
        assert_eq!(
            mine(&world).bill.as_ref().unwrap().law,
            Statute::PublicHousing
        );
        assert_eq!(mine(&world).bill.as_ref().unwrap().phase, 1);
    }
    let (content, mut world) = campaign("USA", 9);
    side(&mut world, true, 55);
    ok(&mut world, &content, answer(SideAnswer::Veto));
    assert!(mine(&world).side_bill.is_none());
    side(&mut world, true, 70);
    ok(&mut world, &content, answer(SideAnswer::Veto));
    days(&mut world, &content, 2);
    assert!(
        mine(&world).has(Statute::PublicHousing),
        "two thirds override"
    );
}
#[test]
fn a_programme_pays_only_while_its_laws_stand() {
    for (player, programme) in [
        ("GBR", LawProgramme::WelfareCompact),
        ("CHN", LawProgramme::IronState),
    ] {
        let (content, mut world) = campaign(player, 10);
        let adopt = law(LawOrder::Programme {
            programme: Some(programme),
        });
        ok(&mut world, &content, adopt.clone());
        no(&mut world, &content, adopt, "One programme");
        let day = world.day;
        let p = polity(&mut world);
        for l in programme.definition().laws {
            let old = p.law(l.category());
            if old == *l {
                continue;
            }
            p.laws.insert(l.category(), *l);
            p.rollouts.insert(
                l.category(),
                Rollout {
                    law: *l,
                    old,
                    since: day,
                    level: 80,
                    clauses: vec![],
                    until: None,
                },
            );
        }
        assert!(!mine(&world).programme_active(programme));
        days(&mut world, &content, 32);
        assert!(
            mine(&world).programme_active(programme),
            "{player}: {:?}",
            mine(&world).records
        );
        assert_eq!(mine(&world).programme, None);
        let category = programme
            .definition()
            .laws
            .iter()
            .map(|l| l.category())
            .find(|c| mine(&world).rollouts.contains_key(c))
            .unwrap();
        let p = polity(&mut world);
        let r = p.rollouts.remove(&category).unwrap();
        p.laws.insert(category, r.old);
        assert!(!mine(&world).programme_active(programme));
    }
    let (content, mut world) = campaign("GBR", 10);
    let closed = law(LawOrder::Programme {
        programme: Some(LawProgramme::IronState),
    });
    no(&mut world, &content, closed, "No elected government");
    let none = law(LawOrder::Programme { programme: None });
    no(&mut world, &content, none, "No programme");
}
#[test]
fn governments_keep_legislating_for_years_and_stay_valid() {
    let (content, mut world) = campaign("ZAF", 11);
    days(&mut world, &content, 365 * 4);
    let politics = &world.strategy.as_ref().unwrap().politics;
    let passed: usize = politics.countries.values().map(|p| p.rollouts.len()).sum();
    // At most 60 for 18 governments: well under one law a year for each.
    let powers = politics.countries.len();
    assert!(passed >= 8 && passed * 18 <= 60 * powers, "{passed}");
    let modern = politics
        .countries
        .values()
        .flat_map(|p| p.rollouts.keys())
        .filter(|c| c.modern())
        .count();
    assert!(modern > 0);
    assert!(
        politics.countries.values().any(|p| !p.divisions.is_empty()),
        "somebody voted"
    );
    reload(&content, &world);
}
