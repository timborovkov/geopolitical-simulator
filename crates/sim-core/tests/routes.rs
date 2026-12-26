use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    world.advance(&content, DaySpan::new(1)).unwrap();
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn routes(world: &World) -> &RouteState {
    &world.strategy.as_ref().unwrap().routes
}
fn enrich(world: &mut World, who: &str) {
    state(world).nations.get_mut(&id(who)).unwrap().influence = 30_000;
    let c = world.countries.get_mut(&id(who)).unwrap();
    c.accounts.external.0 -= 200_000;
    c.accounts.treasury.0 += 200_000;
    c.budget.opening_cash.0 += 200_000;
}
fn quote(content: &Content, world: &World, who: &str, order: RouteOrder) -> Result<Quote, String> {
    world.strategy_quote(content, &id(who), &StrategyAction::Route(order))
}
fn give(content: &Content, world: &mut World, order: RouteOrder) {
    let action = StrategyAction::Route(order);
    world.issue(content, Action::Strategy { action }).unwrap();
}
fn wait(content: &Content, world: &mut World, days: u32) {
    let mut left = days;
    while left > 0 {
        let step = left.min(30);
        world.advance(content, DaySpan::new(step)).unwrap();
        left -= step;
    }
    world.validate(content).unwrap();
}
fn war(world: &mut World, attacker: &str, defender: &str) {
    let day = world.day;
    let s = state(world);
    let war = s.next_id;
    s.next_id += 1;
    let link = s
        .statecraft
        .embassies
        .links
        .iter_mut()
        .find(|l| {
            (l.a.0 == attacker && l.b.0 == defender) || (l.b.0 == attacker && l.a.0 == defender)
        })
        .unwrap();
    link.level = Ties::Severed;
    link.a_post = Default::default();
    link.b_post = Default::default();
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
}
fn lean(world: &World, who: &str, cargo: RouteCargo, strait: Strait) -> i32 {
    routes(world).ledgers[&id(who)].imports[cargo.index()][strait.index()]
}

#[test]
fn the_world_opens_with_the_dependences_of_2000() {
    let (content, world) = campaign("GBR");
    let first = World::new(&content, id("GBR"), 2000).unwrap();
    assert!(!routes(&first).is_empty() && first.power_report(&id("GBR")).is_some());
    for who in ["JPN", "CHN", "USA", "DEU", "FRA", "ITA", "TUR", "GBR"] {
        let row: Vec<String> = Strait::ALL
            .iter()
            .map(|s| format!("{}", lean(&world, who, RouteCargo::Oil, *s)))
            .collect();
        println!("{who} oil by strait {}", row.join(" "));
    }
    // Japan lived on Gulf oil carried past Malacca; America bought closer to home.
    let japan = lean(&world, "JPN", RouteCargo::Oil, Strait::Hormuz);
    let america = lean(&world, "USA", RouteCargo::Oil, Strait::Hormuz);
    assert!((550..=900).contains(&japan), "{japan}");
    assert!((60..=380).contains(&america), "{america}");
    assert!(lean(&world, "JPN", RouteCargo::Oil, Strait::Malacca) > 500);
    assert_eq!(lean(&world, "USA", RouteCargo::Oil, Strait::Malacca), 0);
    // Russian gas crossed Ukraine on its way to Germany and Italy.
    let gas = |who: &str| {
        let (fed, _) = routes(&world).pipe_shares(&id(who), RouteCargo::Gas);
        fed
    };
    assert!(gas("DEU").usual > 700 && gas("DEU").missing == 0);
    assert_eq!(gas("JPN").usual, 0);
    for s in Strait::ALL {
        assert_eq!(world.strait(*s).unwrap().level(), StraitLevel::Open);
    }
    // Nobody starts in the dark, and nothing is lost before anything happens.
    for (who, g) in &routes(&world).grids {
        assert_eq!(g.excess(), 0, "{}", who.0);
        assert_eq!(g.industry_power(), 1000, "{}", who.0);
    }
    for (who, l) in &routes(&world).ledgers {
        assert!(
            l.arrives.iter().all(|v| *v >= 985),
            "{} {:?}",
            who.0,
            l.arrives
        );
        assert!(l.freight <= 2, "{} {}", who.0, l.freight);
    }
    assert!(world.route_alerts(&content, &id("GBR")).is_empty());
}
#[test]
fn every_country_code_has_waters_and_a_power_mix() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let codes = rules
        .nations
        .iter()
        .map(|n| n.country.0.as_str())
        .chain(rules.minors.iter().map(|m| m.code.as_str()))
        .chain(["POL", "UKR", "FIN", "KOR", "CAN", "EGY", "XXX"]);
    for code in codes {
        let coasts = route_coasts(&content, code);
        assert_eq!(coasts.iter().map(|(_, v)| v).sum::<i64>(), 100, "{code}");
        let mix = power_mix(code);
        assert_eq!(mix.iter().sum::<i32>(), 1000, "{code} {mix:?}");
    }
    let known = |code: &str| {
        code == "GRL"
            || rules.nations.iter().any(|n| n.country.0 == code)
            || rules.minor(code).is_some()
    };
    for line in PIPELINES {
        for code in line.hands() {
            assert!(known(code), "{} names {code}", line.id);
        }
        assert!(line.path.len() >= 2 && line.days > 0, "{}", line.id);
    }
    for s in Strait::ALL {
        for code in s.info().shores {
            assert!(known(code), "{} names {code}", s.label());
        }
    }
}
#[test]
fn closing_hormuz_hurts_slowly_and_costs_the_closer_dearly() {
    let (content, mut world) = campaign("IRN");
    enrich(&mut world, "IRN");
    wait(&content, &mut world, 29);
    let calm = world.clone();
    let strait = Strait::Hormuz;
    assert!(
        quote(
            &content,
            &world,
            "GBR",
            RouteOrder::Obstruct {
                strait,
                measure: StraitMeasure::Close
            }
        )
        .unwrap_err()
        .contains("Only governments on its shores")
    );
    let close = RouteOrder::Obstruct {
        strait,
        measure: StraitMeasure::Close,
    };
    let q = quote(&content, &world, "IRN", close.clone()).unwrap();
    assert!(
        q.lines.iter().any(|l| l.contains("infamy")),
        "{:?}",
        q.lines
    );
    let (infamy, opinion) = (
        world.infamy(&id("IRN")),
        world
            .strategy
            .as_ref()
            .unwrap()
            .opinion(&id("IRN"), &id("JPN")),
    );
    give(&content, &mut world, close);
    assert!(world.infamy(&id("IRN")) >= infamy + 14);
    assert!(
        world
            .strategy
            .as_ref()
            .unwrap()
            .opinion(&id("IRN"), &id("JPN"))
            < opinion - 10
    );
    let grounds = world.war_grounds(&content, &id("JPN"), &id("IRN"));
    assert!(grounds.iter().any(|g| g.kind == GroundKind::ClosedStrait));
    let arrives = |w: &World| routes(w).ledgers[&id("JPN")].arrives[RouteCargo::Oil.index()];
    world.advance(&content, DaySpan::new(7)).unwrap();
    let early = arrives(&world);
    assert!(early > 700, "too sudden: {early}");
    wait(&content, &mut world, 53);
    let mut still = calm;
    wait(&content, &mut still, 60);
    println!("JPN oil arriving {} then {}", early, arrives(&world));
    assert!(arrives(&world) < 820, "{}", arrives(&world));
    // Foreign tankers avoid the ports of the one who closed it, too.
    let leaves = routes(&world).ledgers[&id("IRN")].leaves[RouteCargo::Oil.index()];
    assert!(leaves < 800, "{leaves}");
    let oil = Good::Oil.index();
    let price = |w: &World| w.strategy.as_ref().unwrap().industry.prices[oil];
    println!("oil price {} against {}", price(&world), price(&still));
    println!("stranded {:?}", routes(&world).stranded);
    assert!(price(&world) > price(&still) * 115 / 100);
    let supply = |w: &World| w.strategy.as_ref().unwrap().industry.nations[&id("JPN")].supply[oil];
    assert!(supply(&world) < supply(&still));
    assert_eq!(world.strait(strait).unwrap().level(), StraitLevel::Closed);
    assert!(!world.route_alerts(&content, &id("JPN")).is_empty());
    // Opening it again heals over months.
    if world.strait(strait).unwrap().closure.is_some() {
        give(&content, &mut world, RouteOrder::Reopen { strait });
    }
    wait(&content, &mut world, 120);
    assert!(arrives(&world) > 900, "{}", arrives(&world));
}
#[test]
fn ships_take_the_long_way_when_suez_is_shut() {
    let ways = route_ways();
    let way = &ways[RouteBasin::NorthSea as usize][RouteBasin::IndianOcean as usize];
    assert!(way.uses(Strait::Suez) && way.uses(Strait::Gibraltar));
    let more = way.detour[Strait::Suez.index()];
    assert!((8..=20).contains(&more), "{more}");
    // The Gulf and the Black Sea have one way out.
    let gulf = &ways[RouteBasin::Gulf as usize][RouteBasin::EastAsia as usize];
    assert_eq!(gulf.detour[Strait::Hormuz.index()], i32::MAX);
    let black = &ways[RouteBasin::BlackSea as usize][RouteBasin::Mediterranean as usize];
    assert_eq!(black.detour[Strait::Turkish.index()], i32::MAX);
    let (content, mut world) = campaign("GBR");
    let freight = |w: &World| routes(w).ledgers[&id("GBR")].freight;
    let before = freight(&world);
    let until = CampaignDay::new(world.day.units() + 60);
    state(&mut world).routes.straits[Strait::Suez.index()].wreck = Some(until);
    wait(&content, &mut world, 49);
    let l = &routes(&world).ledgers[&id("GBR")];
    println!(
        "Suez blocked: freight {before} to {}, arrives {:?}",
        l.freight, l.arrives
    );
    assert!(l.freight > before, "detours cost money");
    assert!(l.arrives.iter().all(|v| *v > 850), "the Cape stays open");
    wait(&content, &mut world, 150);
    assert!(freight(&world) <= before + 1);
}
#[test]
fn turkey_may_refuse_an_enemy_but_not_a_neutral() {
    let (content, mut world) = campaign("TUR");
    enrich(&mut world, "TUR");
    let bar = |target: &str| RouteOrder::Bar {
        strait: Strait::Turkish,
        target: id(target),
        on: true,
    };
    let peace = quote(&content, &world, "TUR", bar("RUS")).unwrap();
    assert!(
        peace
            .lines
            .iter()
            .any(|l| l.contains("infamy") && l.starts_with('+'))
    );
    war(&mut world, "TUR", "RUS");
    let q = quote(&content, &world, "TUR", bar("RUS")).unwrap();
    assert!(
        q.lines.iter().any(|l| l.contains("no infamy")),
        "{:?}",
        q.lines
    );
    let infamy = world.infamy(&id("TUR"));
    give(&content, &mut world, bar("RUS"));
    assert_eq!(world.infamy(&id("TUR")), infamy);
    assert!(world.strait_grip_for(Strait::Turkish, &id("RUS")) >= 900);
    assert!(world.strait_grip_for(Strait::Turkish, &id("GBR")) < STRAIT_THREATENED);
    world.advance(&content, DaySpan::new(8)).unwrap();
    let l = &routes(&world).ledgers[&id("RUS")];
    assert!(l.leaves[RouteCargo::Oil.index()] < 900, "{:?}", l.leaves);
    world.validate(&content).unwrap();
}
#[test]
fn escorts_and_minesweepers_help_and_cost_money() {
    let (content, mut world) = campaign("USA");
    enrich(&mut world, "USA");
    let strait = Strait::Hormuz;
    let on = true;
    assert!(quote(&content, &world, "USA", RouteOrder::Escort { strait, on }).is_err());
    assert!(quote(&content, &world, "USA", RouteOrder::Sweep { strait, on }).is_err());
    {
        let s = &mut state(&mut world).routes.straits[strait.index()];
        (s.mines, s.grip) = (900, 500);
    }
    give(&content, &mut world, RouteOrder::Escort { strait, on });
    assert!(world.strait_grip_for(strait, &id("USA")) < 300);
    assert_eq!(world.strait_grip_for(strait, &id("GBR")), 500);
    let mut idle = world.clone();
    give(&content, &mut world, RouteOrder::Sweep { strait, on });
    wait(&content, &mut world, 14);
    wait(&content, &mut idle, 14);
    let mines = |w: &World| w.strait(strait).unwrap().mines;
    assert!(
        mines(&world) < mines(&idle) - 60,
        "{} {}",
        mines(&world),
        mines(&idle)
    );
}
#[test]
fn a_shut_valve_empties_pipes_angers_customers_and_teaches_them() {
    let (content, mut world) = campaign("RUS");
    enrich(&mut world, "RUS");
    let line = "brotherhood".to_string();
    let shut = RouteOrder::Valve {
        line: line.clone(),
        setting: PipelineValve::Shut,
    };
    assert!(quote(&content, &world, "USA", shut.clone()).is_err());
    let before = world
        .strategy
        .as_ref()
        .unwrap()
        .opinion(&id("RUS"), &id("DEU"));
    assert!(world.energy_leverage(&id("RUS"), &id("DEU")) >= 300);
    give(&content, &mut world, shut);
    assert!(
        world
            .strategy
            .as_ref()
            .unwrap()
            .opinion(&id("RUS"), &id("DEU"))
            < before - 8
    );
    let gas = RouteCargo::Gas.index();
    wait(&content, &mut world, 42);
    let p = &routes(&world).pipelines[&line];
    assert!(p.flow < 50, "{}", p.flow);
    let first = routes(&world).ledgers[&id("DEU")].arrives[gas];
    assert!(first < 800, "{first}");
    assert!(world.fuel_held_back(&id("DEU"), &id("RUS")) >= 300);
    // Pressing for a year teaches the customers to live without it.
    wait(&content, &mut world, 330);
    let p = &routes(&world).pipelines[&line];
    if p.valves.contains_key("RUS") {
        assert!(p.adapted >= 200, "{}", p.adapted);
        let later = routes(&world).ledgers[&id("DEU")].arrives[gas];
        println!("DEU gas {first} then {later}");
        assert!(later > first);
    }
}
#[test]
fn a_new_pipeline_needs_everyone_on_its_way_and_years_of_work() {
    let (content, mut world) = campaign("TUR");
    enrich(&mut world, "TUR");
    let line = PIPELINES
        .iter()
        .find(|l| l.opening == PipelineOpening::Idea && l.through.contains(&"TUR"))
        .expect("Turkey is a bridge");
    let lay = RouteOrder::LayPipeline {
        line: line.id.into(),
    };
    assert!(quote(&content, &world, "JPN", lay.clone()).is_err());
    let q = quote(&content, &world, "TUR", lay.clone()).unwrap();
    assert!(q.days.unwrap() >= 500 && q.cash.0 > 0);
    println!("{}: {:?}", line.name, q.acceptance);
    // Good neighbours sign.
    for m in state(&mut world).minors.values_mut() {
        m.influence = [(id("TUR"), 75)].into();
        m.sphere = None;
    }
    let q = quote(&content, &world, "TUR", lay.clone()).unwrap();
    assert!(q.acceptance.as_ref().is_none_or(|a| a.accepted()), "{q:?}");
    give(&content, &mut world, lay.clone());
    let p = &routes(&world).pipelines[line.id];
    assert_eq!(p.stage, PipelineStage::Building);
    assert!(quote(&content, &world, "TUR", lay).is_err());
    wait(&content, &mut world, 60);
    let p = &routes(&world).pipelines[line.id];
    assert!((60..=61).contains(&p.done), "{}", p.done);
    let days = line.days;
    state(&mut world)
        .routes
        .pipelines
        .get_mut(line.id)
        .unwrap()
        .done = days - 1;
    wait(&content, &mut world, 60);
    let p = &routes(&world).pipelines[line.id];
    assert!(
        p.stage == PipelineStage::Open && p.fresh && p.flow > 500,
        "{p:?}"
    );
    give(
        &content,
        &mut world,
        RouteOrder::Valve {
            line: line.id.into(),
            setting: PipelineValve::Half,
        },
    );
}
#[test]
fn stations_take_years_and_power_cuts_build_up_slowly() {
    let (content, mut world) = campaign("FRA");
    enrich(&mut world, "FRA");
    let sites = world.plant_sites(&content, &id("FRA"), PowerSource::Nuclear);
    assert!(!sites.is_empty());
    let build = RouteOrder::BuildPlant {
        source: PowerSource::Nuclear,
        province: sites[0].0.clone(),
    };
    let q = quote(&content, &world, "FRA", build.clone()).unwrap();
    assert!(q.days.unwrap() > 1000 && q.cash.0 > 1000, "{q:?}");
    let before = routes(&world).grids[&id("FRA")].built[PowerSource::Nuclear.index()];
    give(&content, &mut world, build.clone());
    // Nobody can build abroad, or a third station at once.
    let foreign = RouteOrder::BuildPlant {
        source: PowerSource::Gas,
        province: world.plant_sites(&content, &id("DEU"), PowerSource::Gas)[0]
            .0
            .clone(),
    };
    assert!(quote(&content, &world, "FRA", foreign).is_err());
    let days = q.days.unwrap();
    {
        let g = state(&mut world).routes.grids.get_mut(&id("FRA")).unwrap();
        g.plants[0].done = days - 1;
    }
    wait(&content, &mut world, 2);
    let after = routes(&world).grids[&id("FRA")].built[PowerSource::Nuclear.index()];
    assert_eq!(after - before, PowerSource::Nuclear.size());

    // Lose a third of the stations: first a flicker, then a crisis.
    for v in &mut state(&mut world)
        .routes
        .grids
        .get_mut(&id("FRA"))
        .unwrap()
        .built
    {
        *v = *v * 2 / 3;
    }
    wait(&content, &mut world, 10);
    let early = routes(&world).grids[&id("FRA")].clone();
    wait(&content, &mut world, 170);
    let late = routes(&world).grids[&id("FRA")].clone();
    println!(
        "cuts {} then {}; industry {}",
        early.shortage,
        late.shortage,
        late.industry_power()
    );
    assert!(early.shortage < late.shortage / 2);
    assert!(late.industry_power() < 900 && late.mood() < 0);
    let mut kind = late.clone();
    kind.priority = PowerPriority::Homes;
    assert!(kind.mood() > late.mood() && kind.industry_power() < late.industry_power());
    kind.priority = PowerPriority::Industry;
    assert!(kind.mood() < late.mood() && kind.industry_power() > late.industry_power());
    assert!(
        world
            .route_alerts(&content, &id("FRA"))
            .iter()
            .any(|a| a.kind == RouteAlertKind::Power)
    );
}
#[test]
fn a_campaign_saved_before_routes_existed_carries_on() {
    let (content, mut world) = campaign("GBR");
    wait(&content, &mut world, 90);
    let mut save = serde_json::to_value(&world).unwrap();
    save["strategy"].as_object_mut().unwrap().remove("routes");
    let mut old: World = serde_json::from_value(save).unwrap();
    old.validate(&content).unwrap();
    assert!(routes(&old).is_empty());
    wait(&content, &mut old, 60);
    assert_eq!(routes(&old).straits.len(), STRAITS);
    for (who, g) in &routes(&old).grids {
        // Works that opened since ask for power too, three thousandths for each level.
        let nation = &old.strategy.as_ref().unwrap().industry.nations[who];
        let new = nation.levels.iter().sum::<i32>() - g.factories;
        let most = 12 + 3 * new.max(0);
        assert!(g.excess() <= most, "{} {}", who.0, g.excess());
    }
    // A new save keeps everything, and two runs agree to the last number.
    let text = serde_json::to_string(&world).unwrap();
    let mut again: World = serde_json::from_str(&text).unwrap();
    assert_eq!(routes(&again), routes(&world));
    wait(&content, &mut world, 90);
    wait(&content, &mut again, 90);
    assert_eq!(
        serde_json::to_string(&again).unwrap(),
        serde_json::to_string(&world).unwrap()
    );
}
#[test]
fn a_dozen_years_pass_with_new_stations_and_few_closures() {
    let (content, mut world) = campaign("GBR");
    let (mut closed, mut cut, mut worst, mut built) = (0, 0, 0, 0);
    let mut seen = std::collections::BTreeSet::new();
    let mut escorts = 0;
    for month in 0..144 {
        wait(&content, &mut world, 30);
        let r = routes(&world);
        for s in Strait::ALL {
            let s = &r.straits[s.index()];
            closed += i32::from(s.level() == StraitLevel::Closed);
            escorts = escorts.max(s.escorts.len());
        }
        cut += r.lines().filter(|(_, p)| !p.valves.is_empty()).count();
        for (who, g) in &r.grids {
            if g.excess() > worst {
                worst = g.excess();
                println!("month {month} {} excess {worst}", who.0);
            }
            for p in &g.plants {
                built += i32::from(seen.insert(p.id));
            }
            if month % 36 == 35 {
                println!(
                    "{} {} demand {} supply {} excess {}",
                    1 + month / 12,
                    who.0,
                    g.demand,
                    world.power_report(who).unwrap().supply(),
                    g.excess()
                );
            }
        }
    }
    let r = routes(&world);
    let new: Vec<&str> = r
        .lines()
        .filter(|(_, p)| p.builder.is_some())
        .map(|(l, _)| l.name)
        .collect();
    println!(
        "strait-months closed {closed}, line-months cut {cut}, worst shortage {worst}, stations {built}, new lines {new:?}, escorts {escorts}"
    );
    assert!(built >= 8, "governments build ahead: {built}");
    assert!(closed <= 60, "{closed}");
    assert!(cut <= 200, "{cut}");
}
