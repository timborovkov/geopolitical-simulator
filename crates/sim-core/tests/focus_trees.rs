//! National plans in play: orders, exclusions, changes of rule, letters, computer
//! governments, saving and replay.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    let content = if is_world_power(player) {
        Content::grand_strategy_world().unwrap()
    } else {
        Content::grand_strategy_bundled().unwrap()
    };
    let world = World::new(&content, id(player), seed).unwrap();
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn nation(world: &World) -> &Nation {
    &world.strategy.as_ref().unwrap().nations[&world.player]
}
fn fund(world: &mut World) {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn issue(world: &mut World, content: &Content, order: FocusOrder) -> Result<(), String> {
    world.issue(
        content,
        Action::Strategy {
            action: StrategyAction::Focus(order),
        },
    )?;
    world.validate(content).unwrap();
    Ok(())
}
fn start(f: &str) -> FocusOrder {
    FocusOrder::Start { focus: f.into() }
}
fn queue(f: &str) -> FocusOrder {
    FocusOrder::Queue { focus: f.into() }
}
fn days(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
}
fn status(world: &World, content: &Content, f: &str) -> FocusStatus {
    world.focus_status(content, &world.player, f)
}
/// Marks focuses as finished, as an earlier year would have left them.
fn finished(world: &mut World, list: &[&str]) {
    let me = world.player.clone();
    let n = state(world).nations.get_mut(&me).unwrap();
    n.completed.extend(list.iter().map(|f| f.to_string()));
}

#[test]
fn a_choice_closes_the_other_road_and_says_so() {
    for player in ["GBR", "FRA", "RUS", "CUB", "SAU"] {
        let (content, mut world) = campaign(player, 4);
        fund(&mut world);
        let plan = focus_plan(&world.player).unwrap();
        // The first fork that can be reached once its roots are done.
        let f = plan
            .focuses
            .iter()
            .find(|f| {
                let mut trial = world.clone();
                let mut roots = f.all.to_vec();
                roots.extend(f.any.first());
                finished(&mut trial, &roots);
                !f.is_mission()
                    && plan.rivals(f.id).iter().any(|r| plan.focus(r).is_some())
                    && status(&trial, &content, f.id) == FocusStatus::Open
            })
            .unwrap();
        let mut roots = f.all.to_vec();
        roots.extend(f.any.first());
        finished(&mut world, &roots);
        let order = StrategyAction::Focus(start(f.id));
        let quote = world
            .strategy_quote(&content, &world.player, &order)
            .unwrap();
        // Everything is on the table before the click: price, effects and what it closes.
        assert_eq!(quote.days, Some(f.days));
        assert!(quote.influence > 0 && quote.cash.0 > 0);
        assert!(quote.lines.len() >= f.rewards().count());
        assert!(quote.lines.iter().any(|l| l.starts_with("Closes: ")));
        issue(&mut world, &content, start(f.id)).unwrap();
        for r in plan.rivals(f.id) {
            match status(&world, &content, r) {
                FocusStatus::Closed(why) => assert!(!why.is_empty()),
                other => panic!("{player} {r}: {other:?}"),
            }
            assert!(issue(&mut world, &content, queue(r)).is_err());
            assert!(world.focus_path(&content, &world.player, r).is_empty());
        }
    }
}

#[test]
fn work_can_wait_in_line_rest_and_be_given_up() {
    let (content, mut world) = campaign("GBR", 9);
    fund(&mut world);
    issue(&mut world, &content, start("open_government")).unwrap();
    // The line accepts what follows from work already under way.
    issue(&mut world, &content, queue("civil_service")).unwrap();
    assert!(issue(&mut world, &content, queue("civil_service")).is_err());
    assert!(issue(&mut world, &content, queue("summit_circuit")).is_err());
    issue(&mut world, &content, queue("growth_compact")).unwrap();
    issue(
        &mut world,
        &content,
        FocusOrder::Unqueue {
            focus: "growth_compact".into(),
        },
    )
    .unwrap();
    days(&mut world, &content, 20);
    issue(&mut world, &content, FocusOrder::Pause).unwrap();
    assert_eq!(
        status(&world, &content, "open_government"),
        FocusStatus::Paused(20, 45)
    );
    issue(&mut world, &content, start("growth_compact")).unwrap();
    let prestige = nation(&world).prestige;
    issue(
        &mut world,
        &content,
        FocusOrder::Abandon {
            focus: "growth_compact".into(),
        },
    )
    .unwrap();
    assert_eq!(nation(&world).prestige, prestige - FOCUS_BROKEN_PRICE);
    // Taking work up again is free and keeps the days worked.
    let before = nation(&world).influence;
    issue(&mut world, &content, start("open_government")).unwrap();
    assert_eq!(nation(&world).influence, before);
    assert_eq!(
        status(&world, &content, "open_government"),
        FocusStatus::Running(20, 45)
    );
    days(&mut world, &content, 26);
    assert!(matches!(
        status(&world, &content, "open_government"),
        FocusStatus::Done(Some(_))
    ));
    // The next in line began by itself.
    assert!(matches!(
        status(&world, &content, "civil_service"),
        FocusStatus::Running(..)
    ));
    let me = world.player.clone();
    assert!(world.focus_finished_on(&me, "open_government").is_some());
}

#[test]
fn a_new_system_of_rule_redraws_the_tree() {
    let (content, mut world) = campaign("MMR", 11);
    fund(&mut world);
    let me = world.player.clone();
    let plan = focus_plan(&me).unwrap();
    let closed = |w: &World| -> Vec<&str> {
        plan.focuses
            .iter()
            .filter(|f| {
                w.focus_blocker(&w.player, f.id).is_none()
                    && matches!(status(w, &content, f.id), FocusStatus::Closed(_))
            })
            .map(|f| f.id)
            .collect()
    };
    let before = closed(&world);
    // Work that only exists under the generals is running when they fall.
    let own = plan
        .focuses
        .iter()
        .find(|f| f.open.contains(&FocusCondition::Unelected) && !f.is_mission())
        .unwrap();
    let mut roots = own.all.to_vec();
    roots.extend(own.any.first());
    finished(&mut world, &roots);
    let now = world.day;
    let n = state(&mut world).nations.get_mut(&me).unwrap();
    n.agenda = Some(ActiveAgenda {
        id: own.id.into(),
        started: now,
        ready: CampaignDay::new(now.units() + 300),
    });
    let day = world.day;
    let polity = state(&mut world).politics.countries.get_mut(&me).unwrap();
    polity.transition = Some(Transition {
        target: Regime::Parliamentary,
        cause: TransitionCause::Settlement,
        leader: GroupKind::Civic,
        since: day,
    });
    // The feed is short, so read it every day.
    let mut told = false;
    for _ in 0..110 {
        days(&mut world, &content, 1);
        told |= world
            .events
            .iter()
            .any(|e| format!("{e:?}").contains("redraws the national plan"));
    }
    assert!(told, "the change is news");
    assert_eq!(
        world.governing_regime(&content, &me),
        Ok(&Regime::Parliamentary)
    );
    let after = closed(&world);
    assert!(before.iter().any(|f| !after.contains(f)), "nothing opened");
    assert!(after.iter().any(|f| !before.contains(f)), "nothing closed");
    assert!(matches!(
        status(&world, &content, own.id),
        FocusStatus::Closed(_)
    ));
    assert!(nation(&world).agenda.is_none(), "work was dropped");
    world.validate(&content).unwrap();
}

#[test]
fn missions_are_claimed_only_when_the_world_agrees() {
    let mut claimed = 0;
    for tree in focus_trees() {
        let (content, world) = campaign(tree.country, 5);
        let plan = focus_plan(&world.player).unwrap();
        for f in plan.focuses.iter().filter(|f| f.is_mission()) {
            let mut world = world.clone();
            let mut roots = f.all.to_vec();
            roots.extend(f.any.first());
            finished(&mut world, &roots);
            let claim = FocusOrder::Claim { focus: f.id.into() };
            assert!(issue(&mut world, &content, start(f.id)).is_err());
            match status(&world, &content, f.id) {
                FocusStatus::Open => {
                    issue(&mut world, &content, claim).unwrap();
                    assert!(matches!(
                        status(&world, &content, f.id),
                        FocusStatus::Done(Some(_))
                    ));
                    claimed += 1;
                }
                FocusStatus::Locked(why) => {
                    assert!(why.iter().all(|w| w.len() > 8), "{why:?}");
                    assert!(issue(&mut world, &content, claim).is_err());
                }
                FocusStatus::Closed(_) => {}
                other => panic!("{}: {other:?}", f.id),
            }
        }
    }
    // Hardly any mission is a gift on the first day.
    assert!(claimed <= 8, "{claimed} missions are met at the start");
}

#[test]
fn letters_arrive_wait_and_answer_themselves() {
    let (content, world) = campaign("BRA", 8);
    let me = world.player.clone();
    let plan = focus_plan(&me).unwrap();
    let text = plan.tree.letters[0];
    let mut world = world;
    let (id, day) = (state(&mut world).next_id, world.day);
    state(&mut world).next_id += 1;
    let arrives = CampaignDay::new(day.units() + 5);
    state(&mut world)
        .focuses
        .nations
        .get_mut(&me)
        .unwrap()
        .letters
        .push(PendingLetter {
            id,
            key: text.key.into(),
            arrives,
        });
    let reply = FocusOrder::Answer {
        letter: id,
        answer: 1,
    };
    assert!(world.focus_desk(&me).is_empty());
    assert!(issue(&mut world, &content, reply.clone()).is_err());
    days(&mut world, &content, 6);
    assert_eq!(world.focus_desk(&me).len(), 1);
    let mut silent = world.clone();
    issue(&mut world, &content, reply).unwrap();
    assert!(world.focus_desk(&me).is_empty());
    days(&mut silent, &content, FOCUS_LETTER_DAYS + 2);
    assert!(silent.focus_desk(&me).is_empty());
    silent.validate(&content).unwrap();
}

#[test]
fn a_campaign_with_a_plan_saves_and_replays_exactly() {
    let (content, mut world) = campaign("IND", 21);
    issue(&mut world, &content, start("open_government")).unwrap();
    issue(&mut world, &content, queue("civil_service")).unwrap();
    issue(&mut world, &content, queue("ind_1")).ok();
    days(&mut world, &content, 60);
    issue(&mut world, &content, FocusOrder::Pause).unwrap();
    issue(&mut world, &content, start("growth_compact")).unwrap();
    days(&mut world, &content, 200);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut loaded = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(loaded, world);
    assert_eq!(
        persistence::replay(&world, &content).unwrap().hash(),
        world.hash()
    );
    days(&mut world, &content, 60);
    days(&mut loaded, &content, 60);
    assert_eq!(loaded.hash(), world.hash());
}

#[test]
fn older_orders_and_older_plans_still_work() {
    let (content, mut world) = campaign("DEU", 2);
    fund(&mut world);
    world
        .issue(
            &content,
            Action::Strategy {
                action: StrategyAction::StartAgenda {
                    agenda: "growth_compact".into(),
                },
            },
        )
        .unwrap();
    days(&mut world, &content, 61);
    let me = world.player.clone();
    assert_eq!(
        world.agenda_status(&content, &me, "growth_compact"),
        AgendaStatus::Completed
    );
    // Every id of the shared list still means something to somebody.
    for a in &content.strategy.as_ref().unwrap().agendas {
        let owner = a.country.clone().unwrap_or(me.clone());
        assert!(!focus_title(&content, &owner, &a.id).contains('_'));
        if a.country.is_some() {
            assert!(
                focus_plan(&owner).unwrap().focus(&a.id).is_some(),
                "{}",
                a.id
            );
        }
    }
    // Work from the older list that is no longer in any plan can still finish.
    let gone = content
        .strategy
        .as_ref()
        .unwrap()
        .agendas
        .iter()
        .find(|a| a.country.is_none() && focus_plan(&me).unwrap().focus(&a.id).is_none())
        .unwrap();
    let day = world.day;
    let n = state(&mut world).nations.get_mut(&me).unwrap();
    n.agenda = Some(ActiveAgenda {
        id: gone.id.clone(),
        started: day,
        ready: CampaignDay::new(day.units() + 3),
    });
    world.validate(&content).unwrap();
    days(&mut world, &content, 4);
    assert!(nation(&world).completed.contains(&gone.id));
    world.validate(&content).unwrap();
}

#[test]
fn damaged_plans_are_refused() {
    let (content, world) = campaign("GBR", 2);
    let me = world.player.clone();
    let spoil = |change: &dyn Fn(&mut FocusRecord)| {
        let mut w = world.clone();
        change(state(&mut w).focuses.nations.get_mut(&me).unwrap());
        assert!(w.validate(&content).is_err());
    };
    spoil(&|r| r.queue.push("no_such_focus".into()));
    spoil(&|r| r.queue = vec!["growth_compact".into(), "growth_compact".into()]);
    spoil(&|r| {
        r.paused.push(PausedFocus {
            focus: "growth_compact".into(),
            done: 90,
            days: 60,
        });
    });
    spoil(&|r| {
        r.letters.push(PendingLetter {
            id: u64::MAX,
            key: "none".into(),
            arrives: CampaignDay::new(3),
        });
    });
}

#[test]
fn computer_governments_go_different_ways_at_a_steady_pace() {
    let content = Content::grand_strategy_bundled().unwrap();
    let worlds: Vec<World> = std::thread::scope(|scope| {
        let content = &content;
        let runs: Vec<_> = [41, 42, 43]
            .into_iter()
            .map(|seed| {
                scope.spawn(move || {
                    let mut world = World::new(content, id("CUB"), seed).unwrap();
                    days(&mut world, content, 365 * 8);
                    world.validate(content).unwrap();
                    world
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let done = |w: &World, c: &CountryId| -> std::collections::BTreeSet<String> {
        w.strategy.as_ref().unwrap().nations[c]
            .completed
            .iter()
            .cloned()
            .collect()
    };
    let mut varied = 0;
    let here = |t: &&FocusTree| t.country != "CUB" && !is_world_power(t.country);
    for tree in focus_trees().iter().filter(here) {
        let c = id(tree.country);
        let plan = focus_plan(&c).unwrap();
        for w in &worlds {
            let list = done(w, &c);
            assert!((8..=24).contains(&list.len()), "{c:?}: {}", list.len());
            // Both sides of a choice only after a change of rule.
            let record = w.focus_record(&c).unwrap();
            for f in &list {
                for r in plan.rivals(f).iter().filter(|r| list.contains(**r)) {
                    assert_ne!(record.finished[f].regime, record.finished[*r].regime);
                }
            }
        }
        varied += usize::from(done(&worlds[0], &c) != done(&worlds[1], &c));
    }
    assert!(varied >= 10, "only {varied} governments vary between games");
}
