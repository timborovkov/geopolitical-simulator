//! Domestic politics: orders, bills, movements, unrest, upheaval and the AI.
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
fn fund(world: &mut World) {
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn issue(world: &mut World, content: &Content, order: PoliticsOrder) -> Result<(), String> {
    let action = StrategyAction::Politics(order);
    world.issue(content, Action::Strategy { action })
}
/// Give an order and check that it charges what it quoted and leaves a valid world.
fn ok(world: &mut World, content: &Content, order: PoliticsOrder) -> Quote {
    fund(world);
    let me = world.player.clone();
    let action = StrategyAction::Politics(order.clone());
    let quote = world
        .strategy_quote(content, &me, &action)
        .unwrap_or_else(|e| panic!("{order:?}: {e}"));
    assert!(!quote.lines.is_empty(), "{order:?} explains itself");
    let influence = |w: &World| w.strategy.as_ref().unwrap().nations[&me].influence;
    let (before, records) = (influence(world), mine(world).records.last().cloned());
    issue(world, content, order.clone()).unwrap();
    assert_eq!(
        before - influence(world),
        quote.influence * 100,
        "{order:?}"
    );
    assert_ne!(records.as_ref(), mine(world).records.last(), "{order:?}");
    world.validate(content).unwrap();
    quote
}
fn no(world: &mut World, content: &Content, order: PoliticsOrder, reason: &str) {
    fund(world);
    let before = world.hash();
    let error = issue(world, content, order).unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
    assert_eq!(world.hash(), before, "a refused order changes nothing");
}
fn days(world: &mut World, content: &Content, n: u32) {
    for _ in 0..n {
        world.advance(content, DaySpan::new(1)).unwrap();
        if world.day.units().is_multiple_of(10) {
            world.validate(content).unwrap();
        }
    }
}
fn movement(world: &World, law: Statute, defending: bool) -> PopularMovement {
    PopularMovement {
        id: 900_001,
        law,
        defending,
        leader: GroupKind::Civic,
        support: 30,
        radicalism: 50,
        started: world.day,
        talks_until: None,
        next_answer: world.day,
    }
}
fn upheaval(world: &mut World, kind: UpheavalKind, in_days: u32) {
    let day = world.day;
    let p = polity(world);
    p.unrest = 95;
    p.stage = UnrestStage::Uprising;
    p.crisis_since = Some(day);
    p.group_mood(GroupKind::Security, 10);
    p.upheaval = Some(Upheaval {
        kind,
        leader: if kind == UpheavalKind::Coup {
            GroupKind::Security
        } else {
            GroupKind::Labour
        },
        started: day,
        deadline: CampaignDay::new(day.units() + in_days),
        answers: vec![],
    });
}
trait Moody {
    fn group_mood(&mut self, kind: GroupKind, mood: i32);
}
impl Moody for Polity {
    fn group_mood(&mut self, kind: GroupKind, mood: i32) {
        self.groups[kind as usize].mood = mood;
    }
}

#[test]
fn every_power_opens_with_a_coherent_government() {
    let (content, world) = campaign("GBR", 1);
    assert_eq!(
        world.strategy.as_ref().unwrap().politics.countries.len(),
        content.countries.len()
    );
    for (code, p) in &world.strategy.as_ref().unwrap().politics.countries {
        assert_eq!(p.clout().iter().sum::<i32>(), 100, "{code:?}");
        assert!((2..=MAX_COALITION).contains(&p.coalition.len()), "{code:?}");
        assert!(p.stage <= UnrestStage::Protests, "{code:?}");
        for category in LawCategory::ALL {
            p.law(*category).suits(&p.regime).unwrap();
        }
        for g in &p.groups {
            assert!(!g.leader.name.is_empty());
            assert!(!world.group_reasons(code, g.kind).is_empty());
        }
    }
    // Existing laws are the baseline: nothing changes until politics does.
    let nation = &world.strategy.as_ref().unwrap().nations[&id("GBR")];
    assert!(
        nation
            .modifiers
            .iter()
            .all(|m| m.source != "Changes to the law")
    );
    world.validate(&content).unwrap();
}
#[test]
fn coalitions_have_limits_and_consequences() {
    let (content, mut world) = campaign("GBR", 2);
    let join = |group| PoliticsOrder::Include { group };
    let drop = |group| PoliticsOrder::Exclude { group };
    no(&mut world, &content, join(GroupKind::Labour), "Already");
    no(
        &mut world,
        &content,
        drop(GroupKind::Business),
        "Not in government",
    );
    polity(&mut world).group_mood(GroupKind::Business, 5);
    no(
        &mut world,
        &content,
        join(GroupKind::Business),
        "refuse to serve",
    );
    let quote = ok(&mut world, &content, join(GroupKind::CivilService));
    assert!(quote.lines[0].contains("Legitimacy"));
    assert!(mine(&world).governs(GroupKind::CivilService));
    no(
        &mut world,
        &content,
        drop(GroupKind::Labour),
        "reshuffled recently",
    );
    let day = world.day;
    polity(&mut world).next_reshuffle = day;
    let mood = mine(&world).group(GroupKind::Labour).mood;
    ok(&mut world, &content, drop(GroupKind::Labour));
    assert!(mine(&world).group(GroupKind::Labour).mood < mood);

    let (content, mut world) = campaign("CHN", 2);
    no(
        &mut world,
        &content,
        drop(GroupKind::CivilService),
        "is the state here",
    );
}
#[test]
fn a_bill_passes_through_visible_stages_and_changes_the_country() {
    let (content, mut world) = campaign("GBR", 3);
    let law = Statute::UniversalCare;
    let me = world.player.clone();
    assert!(
        world
            .law_leanings(&me, law)
            .iter()
            .any(|l| l.governs && l.lean > 0)
    );
    ok(
        &mut world,
        &content,
        PoliticsOrder::Propose { law, decree: false },
    );
    let other = PoliticsOrder::Propose {
        law: Statute::GreenTransition,
        decree: false,
    };
    no(&mut world, &content, other, "under way");
    let before = world.bill_odds(&me).unwrap().advance;
    ok(&mut world, &content, PoliticsOrder::Push);
    assert!(world.bill_odds(&me).unwrap().advance > before);
    no(&mut world, &content, PoliticsOrder::Push, "every favour");
    ok(&mut world, &content, PoliticsOrder::Compromise);
    no(
        &mut world,
        &content,
        PoliticsOrder::Compromise,
        "already settled",
    );
    no(
        &mut world,
        &content,
        PoliticsOrder::Referendum,
        "past drafting",
    );
    let mut seen = 0;
    for _ in 0..400 {
        days(&mut world, &content, 1);
        let Some(b) = polity(&mut world).bill.as_mut() else {
            break;
        };
        // Keep this test about the route, not about luck.
        b.momentum = 80;
        seen = seen.max(b.phase);
    }
    // Drafting, committee, two houses and assent.
    assert_eq!(seen, 4);
    assert_eq!(world.law_in_force(&me, LawCategory::Welfare), law);
    assert!(mine(&world).phasing.contains_key(&LawCategory::Welfare));
    let nation = &world.strategy.as_ref().unwrap().nations[&me];
    assert!(
        nation
            .modifiers
            .iter()
            .any(|m| m.source == "Changes to the law")
    );
    let again = PoliticsOrder::Propose {
        law: Statute::FamilyCare,
        decree: false,
    };
    no(&mut world, &content, again, "settled for now");
}
#[test]
fn three_stalls_or_a_withdrawal_end_a_bill() {
    let (content, mut world) = campaign("GBR", 4);
    let propose = PoliticsOrder::Propose {
        law: Statute::UniversalCare,
        decree: false,
    };
    ok(&mut world, &content, propose.clone());
    ok(&mut world, &content, PoliticsOrder::Withdraw);
    assert!(mine(&world).bill.is_none());
    no(&mut world, &content, propose, "settled for now");
    no(&mut world, &content, PoliticsOrder::Withdraw, "No bill");

    let green = PoliticsOrder::Propose {
        law: Statute::GreenTransition,
        decree: false,
    };
    ok(&mut world, &content, green);
    for _ in 0..200 {
        days(&mut world, &content, 1);
        match polity(&mut world).bill.as_mut() {
            Some(b) => b.momentum = -60,
            None => break,
        }
    }
    assert!(mine(&world).bill.is_none());
    assert_ne!(
        mine(&world).law(LawCategory::Environment),
        Statute::GreenTransition
    );
}
#[test]
fn referendums_settle_a_bill_either_way() {
    let mut results = [0; 2];
    for seed in 0..3 {
        let (content, mut world) = campaign("GBR", 50 + seed);
        let law = Statute::UniversalCare;
        ok(
            &mut world,
            &content,
            PoliticsOrder::Propose { law, decree: false },
        );
        polity(&mut world).bill.as_mut().unwrap().phase = 1;
        let quote = ok(&mut world, &content, PoliticsOrder::Referendum);
        assert!(quote.lines[0].contains('%'));
        no(
            &mut world,
            &content,
            PoliticsOrder::Referendum,
            "date is already set",
        );
        days(&mut world, &content, 46);
        assert!(mine(&world).bill.is_none());
        results[usize::from(mine(&world).law(LawCategory::Welfare) == law)] += 1;
    }
    assert!(results[1] > 0, "{results:?}");
}
#[test]
fn autocrats_decree_and_democrats_need_an_emergency() {
    let decree = PoliticsOrder::Propose {
        law: Statute::NationalPolice,
        decree: true,
    };
    let (content, mut world) = campaign("CUB", 5);
    let legitimacy = mine(&world).legitimacy;
    if mine(&world).law(LawCategory::Policing) != Statute::NationalPolice {
        ok(&mut world, &content, decree.clone());
        no(
            &mut world,
            &content,
            PoliticsOrder::Withdraw,
            "already signed",
        );
        days(&mut world, &content, 13);
        assert_eq!(
            mine(&world).law(LawCategory::Policing),
            Statute::NationalPolice
        );
        assert!(mine(&world).legitimacy < legitimacy + 5);
    }
    let rule = PoliticsOrder::Propose {
        law: Statute::MilitaryRule,
        decree: true,
    };
    no(&mut world, &content, rule, "No decree can replace");

    let (content, mut world) = campaign("GBR", 5);
    no(&mut world, &content, decree.clone(), "state of emergency");
    let declare = PoliticsOrder::Emergency { declare: true };
    no(&mut world, &content, declare.clone(), "to justify it");
    polity(&mut world).stage = UnrestStage::Strikes;
    polity(&mut world).unrest = 50;
    ok(&mut world, &content, declare);
    ok(&mut world, &content, decree);
    ok(
        &mut world,
        &content,
        PoliticsOrder::Emergency { declare: false },
    );
}
#[test]
fn movements_can_be_met_talked_down_or_broken() {
    let law = Statute::GreenTransition;
    let answers = [
        PoliticsOrder::Concede { movement: 900_001 },
        PoliticsOrder::Negotiate { movement: 900_001 },
        PoliticsOrder::Repress { movement: 900_001 },
    ];
    for order in answers {
        let (content, mut world) = campaign("GBR", 6);
        no(&mut world, &content, order.clone(), "no longer exists");
        let m = movement(&world, law, false);
        world.strategy.as_mut().unwrap().next_id = 1_000_000;
        polity(&mut world).movements.push(m);
        ok(&mut world, &content, order.clone());
        let p = mine(&world);
        match order {
            PoliticsOrder::Concede { .. } => {
                assert_eq!(p.bill.as_ref().unwrap().law, law);
                assert_eq!(p.movements[0].radicalism, 25);
            }
            PoliticsOrder::Negotiate { .. } => {
                assert_eq!(p.movements[0].radicalism, 35);
                no(&mut world, &content, order, "still weighing");
            }
            _ => {
                assert!(p.movements[0].support < 30);
                assert!(p.movements[0].radicalism > 50);
            }
        }
        days(&mut world, &content, 8);
    }
}
#[test]
fn tools_of_both_systems_work_and_rest() {
    let (content, mut world) = campaign("GBR", 7);
    polity(&mut world).unrest = 35;
    let court = PoliticsOrder::Court {
        group: GroupKind::Business,
    };
    for order in [
        court,
        PoliticsOrder::Broadcast,
        PoliticsOrder::Inquiry,
        PoliticsOrder::SackMinisters,
    ] {
        ok(&mut world, &content, order.clone());
        no(&mut world, &content, order, "again from");
    }
    assert!(mine(&world).unrest < 35);
    let purge = PoliticsOrder::Purge {
        group: GroupKind::Business,
    };
    no(&mut world, &content, purge, "cannot purge");
    no(
        &mut world,
        &content,
        PoliticsOrder::Succession,
        "Voters settle",
    );

    let (content, mut world) = campaign("PRK", 7);
    let (loyalty, succession) = (mine(&world).loyalty, mine(&world).succession);
    let leader = mine(&world).group(GroupKind::Business).leader.since;
    let purge = PoliticsOrder::Purge {
        group: GroupKind::Business,
    };
    days(&mut world, &content, 1);
    ok(&mut world, &content, purge);
    assert!(mine(&world).loyalty > loyalty);
    assert_ne!(mine(&world).group(GroupKind::Business).leader.since, leader);
    ok(&mut world, &content, PoliticsOrder::Succession);
    assert_eq!(mine(&world).succession, succession + 25);
    ok(&mut world, &content, PoliticsOrder::Broadcast);
    no(
        &mut world,
        &content,
        PoliticsOrder::Inquiry,
        "Nobody would believe",
    );
    no(
        &mut world,
        &content,
        PoliticsOrder::Referendum,
        "elected system",
    );
}
#[test]
fn an_upheaval_gives_warning_and_never_ends_the_campaign() {
    // Long warning before anything can happen.
    let (content, mut world) = campaign("GBR", 8);
    let me = world.player.clone();
    let day = world.day;
    polity(&mut world).unrest = 80;
    polity(&mut world).stage = UnrestStage::Crisis;
    polity(&mut world).crisis_since = Some(day);
    let (kind, left) = world.breaking_point(&me).unwrap();
    assert_eq!(kind, UpheavalKind::Revolution);
    assert!(left >= 80);

    // An elected government that falls goes to the polls.
    upheaval(&mut world, UpheavalKind::Revolution, 30);
    let negotiate = PoliticsOrder::AnswerUpheaval {
        answer: UpheavalAnswer::Negotiate,
    };
    let odds = world.upheaval_odds(&me);
    ok(&mut world, &content, negotiate.clone());
    assert!(world.upheaval_odds(&me) > odds);
    no(&mut world, &content, negotiate, "already done");
    ok(
        &mut world,
        &content,
        PoliticsOrder::AnswerUpheaval {
            answer: UpheavalAnswer::Yield,
        },
    );
    assert!(mine(&world).upheaval.is_none());
    assert!(mine(&world).unrest < 70);
    days(&mut world, &content, 35);

    // Every kind of system comes through a lost standoff.
    for (player, kind) in [
        ("FRA", UpheavalKind::Coup),
        ("SAU", UpheavalKind::Coup),
        ("IRN", UpheavalKind::Revolution),
        ("MMR", UpheavalKind::Coup),
    ] {
        let (content, mut world) = campaign(player, 9);
        let me = world.player.clone();
        upheaval(&mut world, kind, 40);
        let target = world.upheaval_target(&me);
        let government = world.player_country().government_number;
        ok(
            &mut world,
            &content,
            PoliticsOrder::AnswerUpheaval {
                answer: UpheavalAnswer::Yield,
            },
        );
        days(&mut world, &content, 40);
        let p = mine(&world);
        assert_eq!(Ok(&p.regime), world.governing_regime(&content, &me));
        match target {
            Some(target) => assert_eq!(p.regime, target, "{player}"),
            None => assert_ne!(world.player_country().government_number, government),
        }
        assert!(p.transition.is_none(), "{player}");
        assert!(p.rest_until > world.day);
    }
}
#[test]
fn an_unanswered_upheaval_resolves_itself() {
    for player in ["GBR", "RUS", "SAU"] {
        let (content, mut world) = campaign(player, 10);
        upheaval(&mut world, UpheavalKind::Revolution, 10);
        days(&mut world, &content, 12);
        assert!(mine(&world).upheaval.is_none(), "{player}");
    }
}
#[test]
fn an_agreed_constitution_changes_the_regime_everywhere() {
    let (content, mut world) = campaign("MMR", 11);
    let me = world.player.clone();
    let day = world.day;
    polity(&mut world).transition = Some(Transition {
        target: Regime::Parliamentary,
        cause: TransitionCause::Settlement,
        leader: GroupKind::Civic,
        since: day,
    });
    days(&mut world, &content, 110);
    assert_eq!(
        world.governing_regime(&content, &me),
        Ok(&Regime::Parliamentary)
    );
    let p = mine(&world);
    assert_eq!(p.regime, Regime::Parliamentary);
    assert!(p.transition.is_none());
    for category in LawCategory::ALL {
        p.law(*category).suits(&p.regime).unwrap();
    }
    assert!(world.player_country().next_election.is_some());
}
#[test]
fn a_campaign_saves_replays_and_keeps_the_ai_busy() {
    let (content, mut world) = campaign("USA", 12);
    let day = world.day;
    days(&mut world, &content, 120);
    let me = world.player.clone();
    let law = STATUTES
        .iter()
        .map(|d| d.law)
        .find(|law| {
            let action = StrategyAction::Politics(PoliticsOrder::Propose {
                law: *law,
                decree: false,
            });
            world.strategy_quote(&content, &me, &action).is_ok()
        })
        .expect("a law the government can propose");
    issue(
        &mut world,
        &content,
        PoliticsOrder::Propose { law, decree: false },
    )
    .unwrap();
    days(&mut world, &content, 60);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut loaded = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(loaded.hash(), world.hash());
    days(&mut loaded, &content, 40);
    days(&mut world, &content, 40);
    assert_eq!(
        loaded.hash(),
        world.hash(),
        "a loaded game goes on identically"
    );

    let busy = world
        .strategy
        .as_ref()
        .unwrap()
        .politics
        .countries
        .iter()
        .filter(|(code, p)| **code != me && p.records.iter().any(|r| r.day > day))
        .count();
    assert!(busy >= 10, "only {busy} governments were active");
}
#[test]
fn the_same_seed_and_orders_tell_the_same_story() {
    let run = || {
        let (content, mut world) = campaign("BRA", 13);
        issue(&mut world, &content, PoliticsOrder::Broadcast).unwrap();
        for _ in 0..60 {
            world.advance(&content, DaySpan::new(1)).unwrap();
        }
        assert_eq!(
            persistence::replay(&world, &content).unwrap().hash(),
            world.hash()
        );
        world.hash()
    };
    assert_eq!(run(), run());
}

/// Ten-year balance table: `cargo test --test politics balance -- --ignored --nocapture`.
#[test]
#[ignore]
fn balance() {
    let players = std::env::var("PLAYERS").unwrap_or("GBR,IRN".into());
    let years: u32 = std::env::var("YEARS")
        .ok()
        .map_or(10, |v| v.parse().unwrap());
    for player in players.split(',') {
        let (content, mut world) = campaign(player, 2000);
        let start = std::time::Instant::now();
        for year in 0..=years {
            println!(
                "== {player} year {year} {} {:?}",
                date(world.day),
                start.elapsed()
            );
            for (code, c) in &world.countries {
                let p = world.politics_of(code).unwrap();
                let clout = p.clout();
                let groups: Vec<_> = p
                    .groups
                    .iter()
                    .map(|g| {
                        format!(
                            "{}{:.2}{}:{}",
                            if p.governs(g.kind) { "*" } else { "" },
                            g.kind.label(),
                            clout[g.kind as usize],
                            g.mood
                        )
                    })
                    .collect();
                let sum = |r: Reasons| r.iter().map(|(_, v)| v).sum::<i32>();
                println!(
                    "{} leg {}>{} unr {}>{} {:?} loy {} suc {} | app {} leg {} eli {} | {} | bill {:?} | mov {:?}",
                    code.0,
                    p.legitimacy,
                    sum(world.legitimacy_reasons(code)),
                    p.unrest,
                    sum(world.unrest_reasons(code)),
                    p.stage,
                    p.loyalty,
                    p.succession,
                    c.approval,
                    c.legislative_support,
                    c.elite_support,
                    groups.join(" "),
                    p.bill.as_ref().map(|b| (b.law, b.phase, b.stalls)),
                    p.movements
                        .iter()
                        .map(|m| (m.law, m.support, m.radicalism))
                        .collect::<Vec<_>>()
                );
            }
            if year < years {
                for _ in 0..365 {
                    world.advance(&content, DaySpan::new(1)).unwrap();
                    for (code, p) in &world.strategy.as_ref().unwrap().politics.countries {
                        for r in p.records.iter().filter(|r| r.day == world.day) {
                            println!("   {} {}: {}", date(world.day), code.0, r.text);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_president_leaves_when_the_constitution_allows_no_further_term() {
    let content = Content::grand_strategy_bundled().unwrap();
    let usa = CountryId("USA".into());
    let mut world = World::new(&content, CountryId("BRA".into()), 4).unwrap();
    let opening = world.countries[&usa].executive.clone();
    world.advance(&content, DaySpan::new(365)).unwrap();
    let second = world.countries[&usa].executive.clone();
    assert_ne!(opening, second);
    world.validate(&content).unwrap();
    // The other two-term presidents still have years left.
    let russia = CountryId("RUS".into());
    let opened = World::new(&content, usa, 4).unwrap();
    assert_eq!(
        opened.countries[&russia].executive,
        world.countries[&russia].executive
    );
}
