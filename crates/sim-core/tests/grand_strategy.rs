use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
/// Set the level of relations between two powers by hand.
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
/// Tests about one rule should not wait years for the diplomatic service to fill up.
fn fund(world: &mut World) {
    let player = world.player.clone();
    state(world).nations.get_mut(&player).unwrap().influence = INFLUENCE_CAP;
}
fn order(world: &mut World, content: &Content, action: StrategyAction) -> Result<(), String> {
    // The feed is capped, so compare the newest entry rather than the length.
    let newest = world.events.last().cloned();
    world.issue(content, Action::Strategy { action })?;
    assert!(
        world.events.last() != newest.as_ref(),
        "orders record an outcome"
    );
    validate(world, content);
    Ok(())
}
fn ok(world: &mut World, content: &Content, action: StrategyAction) -> Quote {
    let quote = world
        .strategy_quote(content, &world.player, &action)
        .unwrap_or_else(|e| panic!("{action:?}: {e}"));
    let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
    let player = world.player.clone();
    let influence = |w: &World| w.strategy.as_ref().unwrap().nations[&player].influence;
    let before = influence(world);
    let cash = world.player_country().accounts.treasury.0;
    let resolves = matches!(action, StrategyAction::ResolveDecision { .. });
    order(world, content, action).unwrap();
    if !refused && !resolves {
        assert_eq!(before - influence(world), quote.influence * 100);
        assert!(world.player_country().accounts.treasury.0 >= cash - quote.cash.0);
    }
    quote
}
fn validate(world: &World, content: &Content) {
    world.validate(content).unwrap();
}
fn no(world: &mut World, content: &Content, action: StrategyAction, reason: &str) {
    let before = world.hash();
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
    world.advance(content, DaySpan::new(days)).unwrap();
}
fn propose(target: &str, pact: Pact) -> StrategyAction {
    StrategyAction::ProposePact {
        target: id(target),
        pact,
    }
}
fn opinion(world: &World, a: &str, b: &str) -> i32 {
    world.strategy.as_ref().unwrap().opinion(&id(a), &id(b))
}

#[test]
fn campaign_opens_with_strategic_state_and_advances() {
    let (content, mut world) = campaign("GBR");
    assert_eq!(
        world.strategy.as_ref().unwrap().nations.len(),
        content.countries.len()
    );
    advance(&mut world, &content, 3);
    validate(&world, &content);
    let bytes = persistence::encode(&world, &content).unwrap();
    assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
}

#[test]
fn focuses_and_envoys_check_slots_and_prerequisites() {
    let (content, mut world) = campaign("GBR");
    let agenda = |a: &str| StrategyAction::StartAgenda { agenda: a.into() };
    let post = |t: &str| StrategyAction::AssignEnvoy { target: t.into() };
    no(
        &mut world,
        &content,
        agenda("civil_service"),
        "Freedom of Information",
    );
    no(&mut world, &content, agenda("usa_1"), "United States");
    let quote = ok(&mut world, &content, agenda("open_government"));
    assert_eq!((quote.days, quote.influence), (Some(45), 10));
    assert!(quote.cash.0 > 0, "programmes cost money");
    assert!(quote.lines.iter().any(|l| l == "+3 approval"));
    no(
        &mut world,
        &content,
        agenda("growth_compact"),
        "One national focus at a time",
    );
    let trend = world.minor_trend(&content, "NOR", &world.player);
    assert_eq!(trend, 0);
    for target in ["NOR", "NGA", "IRL", "IND"] {
        ok(&mut world, &content, post(target));
    }
    no(&mut world, &content, post("IND"), "already posted");
    no(&mut world, &content, post("KEN"), "recall one first");
    no(&mut world, &content, post("GBR"), "another government");
    ok(
        &mut world,
        &content,
        StrategyAction::RecallEnvoy {
            target: "IRL".into(),
        },
    );
    no(
        &mut world,
        &content,
        StrategyAction::RecallEnvoy {
            target: "IRL".into(),
        },
        "No envoy",
    );
    // The forecast is the settlement: advance to just before the monthly review.
    advance(&mut world, &content, 29);
    let share = |w: &World| w.strategy.as_ref().unwrap().minors["NGA"].influence[&w.player];
    let expected = share(&world) + world.minor_trend(&content, "NGA", &world.player);
    let friendship = opinion(&world, "GBR", "IND");
    advance(&mut world, &content, 1);
    assert_eq!(share(&world), expected);
    assert!(opinion(&world, "GBR", "IND") > friendship);
    advance(&mut world, &content, 20);
    assert_eq!(
        world.agenda_status(&content, &world.player, "open_government"),
        AgendaStatus::Completed
    );
    assert_eq!(
        world.agenda_status(&content, &world.player, "civil_service"),
        AgendaStatus::Available
    );
    validate(&world, &content);
}

#[test]
fn treaties_explain_answers_and_respect_cooldowns() {
    let (content, mut world) = campaign("GBR");
    fund(&mut world);
    no(
        &mut world,
        &content,
        propose("PRK", Pact::Trade),
        "no diplomatic relations",
    );
    relations(&mut world, "GBR", "PRK", Ties::Charge);
    // An unpopular offer still has a price and a transparent refusal.
    let quote = ok(&mut world, &content, propose("PRK", Pact::Trade));
    let answer = quote.acceptance.unwrap();
    assert!(
        !answer.accepted()
            && answer
                .reasons
                .iter()
                .any(|(l, v)| l == "Opinion of you" && *v < 0)
    );
    no(
        &mut world,
        &content,
        propose("PRK", Pact::Trade),
        "nothing new until",
    );
    let relation = |w: &World, t: &str| {
        w.strategy
            .as_ref()
            .unwrap()
            .relation(&w.player, &id(t))
            .unwrap()
            .clone()
    };
    state(&mut world).relations.iter_mut().for_each(|r| {
        if r.a.0 == "GBR" && ["IND", "ZAF"].contains(&r.b.0.as_str()) {
            // Every ally Britain already has makes the next one more careful.
            r.opinion = 100;
        }
    });
    let quote = ok(&mut world, &content, propose("ZAF", Pact::Alliance));
    assert!(quote.acceptance.unwrap().accepted());
    assert!(relation(&world, "ZAF").pacts.contains(&Pact::Alliance));
    no(
        &mut world,
        &content,
        propose("ZAF", Pact::Alliance),
        "already in force",
    );
    no(
        &mut world,
        &content,
        StrategyAction::DeclareWar {
            target: id("ZAF"),
            goal: WarGoal::Humiliate,
        },
        "ally",
    );
    let break_pact = |t: &str, pact| StrategyAction::BreakPact {
        target: id(t),
        pact,
    };
    ok(&mut world, &content, break_pact("ZAF", Pact::Alliance));
    ok(&mut world, &content, propose("IND", Pact::Nonaggression));
    ok(&mut world, &content, break_pact("IND", Pact::Nonaggression));
    no(
        &mut world,
        &content,
        StrategyAction::DeclareWar {
            target: id("IND"),
            goal: WarGoal::Humiliate,
        },
        "truce",
    );
    ok(&mut world, &content, propose("CUB", Pact::Sanctions));
    no(
        &mut world,
        &content,
        propose("CUB", Pact::Trade),
        "Sanctions stand",
    );
    assert_eq!(
        ok(&mut world, &content, break_pact("CUB", Pact::Sanctions)).influence,
        0
    );
    // Lifting another government's sanctions is not possible.
    let (content, mut world) = campaign("CUB");
    fund(&mut world);
    no(
        &mut world,
        &content,
        break_pact("USA", Pact::Sanctions),
        "Only United States",
    );
}

#[test]
fn covert_aid_and_military_orders_charge_what_they_quote() {
    let (content, mut world) = campaign("GBR");
    let aid = StrategyAction::SendAid { target: id("IND") };
    state(&mut world)
        .nations
        .get_mut(&id("GBR"))
        .unwrap()
        .influence = 499;
    no(
        &mut world,
        &content,
        aid.clone(),
        "Needs 5 influence; you have 4.",
    );
    fund(&mut world);
    let before = opinion(&world, "GBR", "IND");
    let quote = ok(&mut world, &content, aid.clone());
    assert!(quote.cash.0 > 0 && opinion(&world, "GBR", "IND") > before);
    no(&mut world, &content, aid, "nothing new until");
    ok(
        &mut world,
        &content,
        StrategyAction::Denounce { target: id("PRK") },
    );
    no(
        &mut world,
        &content,
        StrategyAction::Denounce { target: id("USA") },
        "ally",
    );
    let approval = world.countries[&id("IRN")].approval;
    ok(
        &mut world,
        &content,
        StrategyAction::Destabilise { target: id("IRN") },
    );
    assert_eq!(world.countries[&id("IRN")].approval, approval - 6);
    no(
        &mut world,
        &content,
        StrategyAction::Destabilise { target: id("USA") },
        "ally",
    );
    for branch in Branch::ALL {
        ok(
            &mut world,
            &content,
            StrategyAction::Recruit { branch: *branch },
        );
    }
    no(
        &mut world,
        &content,
        StrategyAction::Recruit {
            branch: Branch::Army,
        },
        "training programmes",
    );
    let level = Mobilisation::Heightened;
    ok(&mut world, &content, StrategyAction::Mobilise { level });
    no(
        &mut world,
        &content,
        StrategyAction::Mobilise { level },
        "Already at",
    );
    let stance = Stance::Offensive;
    ok(&mut world, &content, StrategyAction::SetStance { stance });
    no(
        &mut world,
        &content,
        StrategyAction::SetStance { stance },
        "already in force",
    );
    let intervene = |t: &str| StrategyAction::Intervene { target: t.into() };
    no(&mut world, &content, intervene("ISR"), "your ally");
    ok(&mut world, &content, intervene("SLE"));
    no(&mut world, &content, intervene("LBR"), "One intervention");
    let army = world.strategy.as_ref().unwrap().nations[&id("GBR")].army;
    advance(&mut world, &content, 121);
    let s = world.strategy.as_ref().unwrap();
    assert!(s.interventions.is_empty());
    assert!(s.nations[&id("GBR")].army >= army && s.nations[&id("GBR")].readiness > 65);
    validate(&world, &content);
}

#[test]
fn a_year_of_orders_keeps_every_account_reconciled() {
    let (content, mut world) = campaign("FRA");
    order(
        &mut world,
        &content,
        StrategyAction::Configure {
            difficulty: Difficulty::Relaxed,
            ambition: Ambition::Concert,
        },
    )
    .unwrap();
    let mut accepted = 0;
    for month in 0..12 {
        fund(&mut world);
        let decisions: Vec<_> = world
            .strategy
            .as_ref()
            .unwrap()
            .decisions
            .iter()
            .map(|d| d.id)
            .collect();
        let mut plan: Vec<StrategyAction> = decisions
            .into_iter()
            .map(|decision| StrategyAction::ResolveDecision {
                decision,
                option: 1,
            })
            .collect();
        for target in ["DZA", "ESP", "ROU", "IND", "SAU"] {
            plan.push(StrategyAction::AssignEnvoy {
                target: target.into(),
            });
        }
        for target in ["IND", "SAU", "BRA", "JPN"] {
            plan.push(propose(target, Pact::Trade));
            plan.push(StrategyAction::SendAid { target: id(target) });
        }
        for a in [
            "growth_compact",
            "energy_security",
            "harvest_guarantee",
            "open_government",
            "civil_service",
            "force_review",
        ] {
            plan.push(StrategyAction::StartAgenda { agenda: a.into() });
        }
        plan.push(StrategyAction::Recruit {
            branch: Branch::ALL[month % 3],
        });
        plan.push(StrategyAction::Mobilise {
            level: Mobilisation::ALL[month % 3],
        });
        for action in plan {
            if world
                .strategy_quote(&content, &world.player, &action)
                .is_ok()
            {
                ok(&mut world, &content, action);
                accepted += 1;
            }
        }
        advance(&mut world, &content, 30);
        validate(&world, &content);
        for c in world.countries.values() {
            assert_eq!(c.budget.expected_cash(), c.accounts.treasury.0);
            assert_eq!(c.accounts.total(), c.opening_money.0);
        }
    }
    assert!(accepted > 40, "only {accepted} orders were legal");
}

#[test]
fn war_survives_saving_and_replays_exactly_to_a_settlement() {
    let (content, mut world) = campaign("USA");
    let war = StrategyAction::DeclareWar {
        target: id("CUB"),
        goal: WarGoal::Client,
    };
    no(
        &mut world,
        &content,
        StrategyAction::DeclareWar {
            target: id("GBR"),
            goal: WarGoal::Humiliate,
        },
        "ally",
    );
    no(
        &mut world,
        &content,
        StrategyAction::DeclareWar {
            target: id("RUS"),
            goal: WarGoal::Client,
        },
        "nuclear",
    );
    // Hostility halves the price; having no grounds for such a goal adds 20.
    assert_eq!(ok(&mut world, &content, war.clone()).influence, 50);
    no(&mut world, &content, war, "already at war");
    let number = world.strategy.as_ref().unwrap().wars[0].id;
    no(
        &mut world,
        &content,
        StrategyAction::SeekPeace {
            war: number,
            terms: PeaceTerms::Enforce,
        },
        "winning clearly",
    );
    advance(&mut world, &content, 10);
    ok(
        &mut world,
        &content,
        StrategyAction::Mobilise {
            level: Mobilisation::Mobilised,
        },
    );
    advance(&mut world, &content, 20);
    ok(
        &mut world,
        &content,
        StrategyAction::LaunchOffensive { war: number },
    );
    no(
        &mut world,
        &content,
        StrategyAction::LaunchOffensive { war: number },
        "already ordered",
    );
    let fought = &world.strategy.as_ref().unwrap().wars[0];
    assert!(fought.score > 0 && fought.battles.len() == 4);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut loaded = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(loaded, world);
    advance(&mut world, &content, 330);
    advance(&mut loaded, &content, 330);
    assert_eq!(world.hash(), loaded.hash());
    let s = world.strategy.as_ref().unwrap();
    assert!(s.wars.iter().all(|w| w.id != number), "the war has ended");
    let ended = &s.concluded[0];
    assert!((60..400).contains(&(ended.ended.units() - ended.started.units())));
    if ended.winner == Some(id("USA")) {
        assert_eq!(s.nations[&id("CUB")].overlord, Some(id("USA")));
        let (_, parts) = world.strategy_income(&content, &id("USA"));
        assert!(parts.iter().any(|(l, v)| l == "Client tribute" && *v > 0));
    }
    assert!(
        s.relation(&id("CUB"), &id("USA"))
            .unwrap()
            .truce_until
            .is_some()
    );
    assert_eq!(
        persistence::replay(&world, &content).unwrap().hash(),
        world.hash()
    );
}

#[test]
fn nuclear_powers_cannot_be_crushed_and_conceding_ends_a_war() {
    let (content, mut world) = campaign("USA");
    fund(&mut world);
    for n in state(&mut world).nations.values_mut() {
        n.readiness = 50;
    }
    ok(
        &mut world,
        &content,
        StrategyAction::DeclareWar {
            target: id("RUS"),
            goal: WarGoal::Humiliate,
        },
    );
    let war = state(&mut world).wars.last_mut().unwrap();
    war.score = 70;
    advance(&mut world, &content, 7);
    let s = world.strategy.as_ref().unwrap();
    assert!(s.wars.is_empty() && s.concluded[0].winner.is_none());
    assert!(s.concluded[0].outcome.contains("Nuclear standoff"));
    ok(
        &mut world,
        &content,
        StrategyAction::DeclareWar {
            target: id("MMR"),
            goal: WarGoal::Disarm,
        },
    );
    let prestige = world.strategy.as_ref().unwrap().nations[&id("USA")].prestige;
    let number = world.strategy.as_ref().unwrap().wars[0].id;
    ok(
        &mut world,
        &content,
        StrategyAction::SeekPeace {
            war: number,
            terms: PeaceTerms::Concede,
        },
    );
    let s = world.strategy.as_ref().unwrap();
    assert_eq!(s.concluded[1].winner, Some(id("MMR")));
    assert!(s.nations[&id("USA")].prestige < prestige);
    validate(&world, &content);
}

#[test]
fn an_attacked_ally_calls_the_player_and_silence_has_a_price() {
    let (content, mut world) = campaign("USA");
    let defend = |world: &World| -> Vec<Proposal> {
        world
            .strategy
            .as_ref()
            .unwrap()
            .proposals
            .iter()
            .filter(|p| matches!(p.kind, ProposalKind::CallToArms { .. }))
            .cloned()
            .collect()
    };
    // Attack Britain's ally from another seat: Britain joins at once, the player is asked.
    let day = world.day;
    let s = state(&mut world);
    let war = s.next_id;
    s.next_id += 2;
    s.wars.push(War {
        id: war,
        attacker: id("RUS"),
        defender: id("DEU"),
        attackers: vec![id("RUS")],
        defenders: vec![id("DEU")],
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
        from: id("DEU"),
        kind: ProposalKind::CallToArms { war },
        expires: CampaignDay::new(day.units() + 5),
    });
    // A declared war breaks relations; this one is put in place by hand.
    relations(&mut world, "RUS", "DEU", Ties::Severed);
    let mut faithful = world.clone();
    let call = defend(&faithful)[0].id;
    ok(
        &mut faithful,
        &content,
        StrategyAction::Respond {
            proposal: call,
            accept: true,
        },
    );
    assert!(
        faithful
            .strategy
            .as_ref()
            .unwrap()
            .at_war(&id("USA"), &id("RUS"))
    );
    no(
        &mut faithful,
        &content,
        StrategyAction::Respond {
            proposal: call,
            accept: true,
        },
        "lapsed",
    );
    let prestige = world.strategy.as_ref().unwrap().nations[&id("USA")].prestige;
    advance(&mut world, &content, 5);
    let s = world.strategy.as_ref().unwrap();
    assert!(defend(&world).is_empty());
    assert!(!s.has_pact(&id("USA"), &id("DEU"), Pact::Alliance));
    assert!(s.nations[&id("USA")].prestige <= prestige - 12);
}

#[test]
fn decisions_arrive_and_answer_themselves_when_ignored() {
    let (content, mut world) = campaign("ZAF");
    // The summit comes when it has been prepared; other cards answer themselves meanwhile.
    let summit = |w: &World| {
        let open = &w.strategy.as_ref().unwrap().decisions;
        open.iter()
            .find(|d| d.event == "millennium_summit")
            .cloned()
    };
    while summit(&world).is_none() && world.day.units() < 900 {
        advance(&mut world, &content, 1);
    }
    let pending = summit(&world).expect("a prepared summit takes place");
    assert_eq!(pending.expires.units(), world.day.units() + DECISION_DAYS);
    no(
        &mut world,
        &content,
        StrategyAction::ResolveDecision {
            decision: pending.id,
            option: 9,
        },
        "Unknown option",
    );
    advance(&mut world, &content, DECISION_DAYS);
    let s = world.strategy.as_ref().unwrap();
    assert!(s.decisions.iter().all(|d| d.id != pending.id));
    assert!(s.decisions.len() <= 2);
    assert!(
        world
            .events
            .iter()
            .any(|e| e.text.contains("Commit to development aid")),
        "the first option applies by default"
    );
    validate(&world, &content);
}

#[test]
fn achievements_and_ambitions_are_awarded_once() {
    let (content, mut world) = campaign("CUB");
    for target in ["VEN", "NIC", "AGO"] {
        ok(
            &mut world,
            &content,
            StrategyAction::AssignEnvoy {
                target: target.into(),
            },
        );
    }
    advance(&mut world, &content, 60);
    let s = world.strategy.as_ref().unwrap();
    assert_eq!(s.achievements["frequent_flyer"].units(), 30);
    let day = world.day.units();
    assert_eq!(s.score_history.len(), 1);
    // An ambition is a long-term aim, and a fresh campaign is far from it.
    let goals = world.ambition_goals(&content, Ambition::Prosperity);
    assert!(goals.iter().any(|g| !g.met));
    order(
        &mut world,
        &content,
        StrategyAction::Configure {
            difficulty: Difficulty::Standard,
            ambition: Ambition::Hegemony,
        },
    )
    .unwrap();
    assert_eq!(world.strategy.as_ref().unwrap().ambition_days, 0);
    assert_eq!(world.day.units(), day);
    let ids: std::collections::BTreeSet<_> = achievement_catalogue().iter().map(|a| a.id).collect();
    assert_eq!(ids.len(), achievement_catalogue().len());
    assert!(ids.len() >= 18);
}

#[test]
fn projections_are_ordered_and_effects_read_like_a_briefing() {
    let (content, world) = campaign("GBR");
    let ranking = world.power_ranking(&content);
    assert_eq!(ranking.len(), content.countries.len());
    assert_eq!(ranking[0].country, id("USA"));
    assert!(ranking.windows(2).all(|w| w[0].total() >= w[1].total()));
    let (rate, parts) = world.influence_rate(&content, &world.player);
    assert_eq!(rate, parts.iter().map(|p| p.1).sum::<i32>());
    let (income, parts) = world.strategy_income(&content, &world.player);
    assert_eq!(income, parts.iter().map(|p| p.1).sum::<i64>());
    let effect = |kind, amount, days: Option<u32>| Effect {
        kind,
        amount,
        days,
        target: None,
    };
    let text = |e: &Effect| effect_text(&content, &world.player, e);
    assert_eq!(text(&effect(EffectKind::Cash, -15, None)), "−$2.4B");
    assert_eq!(text(&effect(EffectKind::Approval, 4, None)), "+4 approval");
    assert_eq!(
        text(&effect(EffectKind::EnvoyEffect, 15, Some(1095))),
        "+15% envoy effectiveness for 3 years"
    );
    let forecast = world
        .war_forecast(&content, &id("USA"), &id("CUB"))
        .unwrap();
    assert!(forecast.attacker.believed > forecast.defender.believed * 2);
    assert!(
        world
            .war_forecast(&content, &id("USA"), &id("USA"))
            .is_none()
    );
    // Earlier packs neither carry the layer nor accept its orders.
    let old = Content::recommended_bundled().unwrap();
    let mut world = World::new(&old, id("GBR"), 1).unwrap();
    assert!(world.strategy.is_none() && world.power_ranking(&old).is_empty());
    assert!(
        world
            .issue(
                &old,
                Action::Strategy {
                    action: propose("IND", Pact::Trade)
                }
            )
            .is_err()
    );
}

#[test]
fn five_unattended_years_stay_lively_and_stable() {
    // The average power, so that worlds with more of them compare fairly.
    let output = |world: &World, content: &Content| -> i64 {
        let all: i64 = world
            .countries
            .iter()
            .map(|(id, c)| {
                c.report.output.0 * 100_000 * 365 / content.country(id).unwrap().gdp.units()
            })
            .sum();
        all / world.countries.len() as i64
    };
    let mut reference = 0;
    std::thread::scope(|scope| {
        let old = scope.spawn(|| {
            let content = Content::recommended_bundled().unwrap();
            let mut world = World::new(&content, id("GBR"), 2000).unwrap();
            advance(&mut world, &content, 1800);
            output(&world, &content)
        });
        let runs: Vec<_> = [("GBR", 2000), ("CUB", 7), ("SAU", 11)]
            .into_iter()
            .map(|(player, seed)| {
                scope.spawn(move || {
                    let content = Content::grand_strategy_bundled().unwrap();
                    let mut world = World::new(&content, id(player), seed).unwrap();
                    let opening = world.strategy.clone().unwrap();
                    for _ in 0..20 {
                        advance(&mut world, &content, 90);
                        validate(&world, &content);
                        let s = world.strategy.as_ref().unwrap();
                        assert!(s.decisions.len() <= 2);
                        for w in &s.wars {
                            assert!(world.day.units() - w.started.units() <= 1100);
                        }
                    }
                    let s = world.strategy.as_ref().unwrap();
                    let moved = s
                        .minors
                        .iter()
                        .filter(|(code, m)| m.sphere != opening.minors[*code].sphere)
                        .count();
                    assert!(
                        (10..150).contains(&moved),
                        "{player}: {moved} spheres moved"
                    );
                    assert!(s.concluded.len() + s.wars.len() <= 8);
                    assert!((8..85).contains(&s.tension));
                    for (id, c) in &world.countries {
                        let gdp = content.country(id).unwrap().gdp.units();
                        // Nobody sinks into debt; Italy began above a year's output.
                        let opening = credit_opening(id).debt;
                        assert!(c.debt.0 <= gdp * (opening + 20).max(100) / 100, "{id:?}");
                        // Nobody hoards: money, goodwill and popularity all have a pull.
                        assert!(c.available_cash().0 < gdp / 4, "{id:?} hoards cash");
                        assert!((35..=75).contains(&c.approval), "{id:?} {}", c.approval);
                        let n = &s.nations[id];
                        assert!(n.influence < 360 * 100, "{id:?} hoards influence");
                        if id != &world.player {
                            assert!((6..=14).contains(&n.completed.len()), "{id:?} agendas");
                        }
                    }
                    // The European Union keeps to Europe unless a player forces the door.
                    if let Some(union) = s.statecraft.orgs.find("eu") {
                        assert!(union.members.iter().all(|m| {
                            let code = m.code.as_str();
                            content.strategy.as_ref().unwrap().minor(code).map_or(
                                ["DEU", "FIN", "FRA", "GBR", "ITA", "POL", "TUR"].contains(&code),
                                |m| m.region == "europe" || code == "CYP" || code == "TUR",
                            ) || code == world.player.0
                        }));
                    }
                    let readiness: std::collections::BTreeSet<_> =
                        s.nations.values().map(|n| n.readiness).collect();
                    assert!(
                        readiness.len() >= 5,
                        "peacetime readiness differs by country"
                    );
                    // An idle government is not on the verge of winning.
                    let goals = world.ambition_goals(&content, Ambition::Prosperity);
                    let unmet = goals.iter().filter(|g| !g.met).count();
                    assert!(
                        unmet >= 2,
                        "{player}: only {unmet} goals left for an idle player"
                    );
                    (output(&world, &content), world)
                })
            })
            .collect();
        reference = old.join().unwrap();
        // Open war between powers is rare and five years without one are normal. The
        // quarrels behind it must show in every world all the same.
        for run in runs {
            let (value, world) = run.join().unwrap();
            let s = world.strategy.as_ref().unwrap();
            let (clashes, crises) = (s.theatre.clashes.len(), s.statecraft.settled_crises.len());
            assert!(clashes >= 6, "only {clashes} clashes in five years");
            assert!(crises >= 3, "only {crises} crises in five years");
            assert!(
                value * 100 >= reference * 97,
                "output {value} against {reference}"
            );
        }
    });
}

#[test]
fn a_national_plan_lasts_a_generation() {
    let content = Content::grand_strategy_bundled().unwrap();
    for nation in &content.strategy.as_ref().unwrap().nations {
        let plan = focus_plan(&nation.country).unwrap();
        // Of every choice only one side can be worked on.
        let days: u32 = plan
            .focuses
            .iter()
            .filter(|f| plan.rivals(f.id).iter().all(|r| *r > f.id))
            .map(|f| f.days)
            .sum();
        assert!(days >= 4700, "{:?}: {days}", nation.country);
        let late = plan.focuses.iter().filter(|f| {
            f.needs
                .iter()
                .any(|c| matches!(c, FocusCondition::Finished(n) if *n >= 19))
        });
        assert!(late.count() >= 4, "{:?}", nation.country);
        let first = plan.focuses.iter().filter(|f| f.shared && f.all.is_empty());
        assert!(first.filter(|f| f.days <= 60).count() >= 3);
    }
}

#[test]
fn standing_commitments_and_idle_stockpiles_have_a_price() {
    let (content, mut world) = campaign("USA");
    let part = |w: &World, label: &str| -> i32 {
        let (_, parts) = w.influence_rate(&content, &id("USA"));
        parts.iter().filter(|p| p.0 == label).map(|p| p.1).sum()
    };
    // Japan and the allies in Europe, then those who became playable later.
    let allies = world
        .strategy
        .as_ref()
        .unwrap()
        .relations
        .iter()
        .filter(|r| [&r.a, &r.b].contains(&&id("USA")) && r.pacts.contains(&Pact::Alliance));
    let allies = allies.count() as i32;
    assert!(allies >= 6, "{allies}");
    assert_eq!(
        part(&world, "Alliance obligations"),
        -allies * ALLIANCE_UPKEEP
    );
    assert!(part(&world, "Sphere commitments") < 0);
    assert_eq!(part(&world, "Unused goodwill fades"), 0);
    fund(&mut world);
    assert!(part(&world, "Unused goodwill fades") <= -150);
    ok(
        &mut world,
        &content,
        StrategyAction::AssignEnvoy {
            target: "NOR".into(),
        },
    );
    assert_eq!(part(&world, "Envoys"), -ENVOY_UPKEEP);
    let (_, income) = world.strategy_income(&content, &id("USA"));
    assert!(income.iter().any(|(l, v)| l == "Force upkeep" && *v < 0));
    // Exceptional approval becomes the expected standard and stops lifting the mood.
    // They follow the mood down again, so the peak of the two years counts, not its last day.
    let expected: Vec<i32> = (0..24)
        .map(|_| {
            advance(&mut world, &content, 30);
            world.strategy.as_ref().unwrap().nations[&id("USA")].expectations
        })
        .collect();
    assert!(expected.iter().any(|e| *e > 5), "{expected:?}");
    assert!(world.player_country().approval < 75);
}

#[test]
fn a_wide_unattended_sphere_erodes() {
    let (content, mut world) = campaign("GBR");
    let codes: Vec<String> = content
        .strategy
        .as_ref()
        .unwrap()
        .minors
        .iter()
        .filter(|m| m.leanings.get(&id("USA")).copied().unwrap_or(0) < 30)
        .map(|m| m.code.clone())
        .take(30)
        .collect();
    for code in &codes {
        let m = state(&mut world).minors.get_mut(code).unwrap();
        m.influence = [(id("USA"), 74)].into();
        m.sphere = Some(id("USA"));
    }
    advance(&mut world, &content, 330);
    let s = world.strategy.as_ref().unwrap();
    let share: i32 = codes
        .iter()
        .map(|c| s.minors[c].influence.get(&id("USA")).copied().unwrap_or(0))
        .sum::<i32>()
        / codes.len() as i32;
    assert!(share < 70, "overextension should show: {share}");
}

#[test]
fn a_development_deal_buys_share_and_stability_once_in_a_while() {
    let (content, mut world) = campaign("GBR");
    fund(&mut world);
    let deal = |t: &str| StrategyAction::Develop { target: t.into() };
    let minor = |w: &World| w.strategy.as_ref().unwrap().minors["NGA"].clone();
    let before = minor(&world);
    let quote = ok(&mut world, &content, deal("NGA"));
    assert!(quote.influence == 30 && quote.cash.0 > 0);
    let after = minor(&world);
    let share = |m: &Minor| m.influence.get(&id("GBR")).copied().unwrap_or(0);
    assert!(share(&after) > share(&before));
    assert_eq!(after.stability, before.stability + DEAL_STABILITY);
    assert!(after.influence.values().sum::<i32>() <= 100);
    no(&mut world, &content, deal("NGA"), "still being built");
    // The waiting time is part of the save.
    let bytes = persistence::encode(&world, &content).unwrap();
    assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
    // Other states can be courted meanwhile, and the same one again later.
    fund(&mut world);
    ok(&mut world, &content, deal("KEN"));
    advance(&mut world, &content, DEAL_DAYS);
    fund(&mut world);
    ok(&mut world, &content, deal("NGA"));
}

#[test]
fn enemies_do_not_line_up_beside_each_other() {
    let (content, mut world) = campaign("CUB");
    let set = |w: &mut World, a: &str, b: &str, opinion: i32, pact: Option<Pact>| {
        let r = state(w)
            .relations
            .iter_mut()
            .find(|r| (r.a.0 == a && r.b.0 == b) || (r.a.0 == b && r.b.0 == a))
            .unwrap();
        r.opinion = opinion;
        r.pacts = pact.into_iter().collect();
    };
    let allies = |w: &World| {
        w.war_forecast(&content, &id("RUS"), &id("FRA"))
            .unwrap()
            .defender_allies
    };
    set(&mut world, "FRA", "RUS", -50, None);
    for (who, warmth) in [("USA", 60), ("PRK", 55)] {
        set(&mut world, "FRA", who, warmth, Some(Pact::Alliance));
        set(&mut world, "RUS", who, -40, None);
    }
    // Both are bound to France, but they will not stand beside each other.
    set(&mut world, "USA", "PRK", -60, None);
    assert!(allies(&world).contains(&id("USA")) && !allies(&world).contains(&id("PRK")));
    for r in &mut state(&mut world).relations {
        if r.a.0 == "PRK" || r.b.0 == "PRK" {
            r.opinion = r.opinion.max(0);
        }
    }
    set(&mut world, "FRA", "PRK", 55, Some(Pact::Alliance));
    set(&mut world, "RUS", "PRK", -40, None);
    assert!(allies(&world).contains(&id("PRK")));
    // A friend of the attacker stays neutral.
    set(&mut world, "RUS", "PRK", 55, None);
    assert!(!allies(&world).contains(&id("PRK")));
}

#[test]
fn names_take_their_article_inside_a_sentence() {
    for (raw, said) in [
        (
            "World news: United States declares war on Cuba.",
            "World news: The United States declares war on Cuba.",
        ),
        (
            "Relations between France and United Kingdom plunge.",
            "Relations between France and the United Kingdom plunge.",
        ),
        ("In the United States.", "In the United States."),
        ("United States: a trial.", "United States: a trial."),
        ("Nothing to add.", "Nothing to add."),
    ] {
        assert_eq!(with_articles(raw), said);
    }
}

#[test]
fn habitual_aggressors_pay_more_and_harsh_peace_is_remembered() {
    let (content, mut world) = campaign("RUS");
    let war = |goal| StrategyAction::DeclareWar {
        target: id("DEU"),
        goal,
    };
    let line = |w: &World| {
        w.strategy_terms(&content, &id("RUS"), &war(WarGoal::Client))
            .unwrap()
            .lines
            .join("\n")
    };
    assert!(line(&world).contains("+14 infamy") && !line(&world).contains("other recent wars"));
    let day = world.day;
    state(&mut world).concluded.push(ConcludedWar {
        attacker: id("RUS"),
        defender: id("SAU"),
        started: day,
        ended: day,
        outcome: "Peace treaty".into(),
        winner: Some(id("RUS")),
    });
    assert!(line(&world).contains("(6 of it for your other recent wars)"));
}

/// The news of 170 other governments used to push the player's own out within weeks.
#[test]
fn the_chronicle_keeps_the_news_of_the_player() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id("FIN"), 5).unwrap();
    let first = world.events[..]
        .iter()
        .find(|e| e.country == world.player)
        .unwrap()
        .clone();
    world.advance(&content, DaySpan::new(150)).unwrap();
    assert!(world.events.contains(&first));
    let others = |w: &World| w.events.iter().filter(|e| e.country != w.player).count();
    assert!(others(&world) > 0);
    assert_eq!(world.events.len(), 1000);
    let json = persistence::encode(&world, &content).unwrap();
    assert_eq!(persistence::decode(&json, &content).unwrap(), world);
}
