use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
fn market(world: &World) -> &IndustryState {
    &world.strategy.as_ref().unwrap().industry
}

/// Balance report: `cargo test --release --test industry -- --ignored --nocapture`.
#[test]
#[ignore = "prints balance figures; no assertions beyond validity"]
fn balance_report() {
    let content = Content::grand_strategy_bundled().unwrap();
    let players = std::env::var("PLAYERS").unwrap_or("GBR".into());
    let years: usize = std::env::var("YEARS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    for player in players.split(',') {
        let mut world = World::new(&content, id(player), 2000).unwrap();
        let opening = market(&world).clone();
        println!("== {player}: rest-of-world output in billions, supply, demand");
        for g in Good::ALL {
            let k = g.index();
            println!(
                "{:<14} rest {:>5} supply {:>5} demand {:>5}",
                g.label(),
                opening.rest_base[k] / 1000,
                opening.supply[k] / 1000,
                opening.demand[k] / 1000
            );
        }
        print_nations(&content, &world);
        let mut low = [i32::MAX; GOODS];
        let mut high = [0; GOODS];
        let start = std::time::Instant::now();
        let play = std::env::var("PLAY").is_ok();
        let mut feed = std::collections::BTreeMap::<String, usize>::new();
        let mut seen = world.day;
        for year in 1..=years {
            for step in 0..73 {
                for e in world.events.iter().filter(|e| e.day > seen) {
                    let key = e
                        .text
                        .split([' ', ':'])
                        .take(2)
                        .collect::<Vec<_>>()
                        .join(" ");
                    *feed.entry(key).or_default() += 1;
                }
                seen = world.day;
                if play && step % 6 == 0 {
                    play_month(&content, &mut world);
                }
                world.advance(&content, DaySpan::new(5)).unwrap();
                world.validate(&content).unwrap();
                for k in 0..GOODS {
                    low[k] = low[k].min(market(&world).prices[k] / 100);
                    high[k] = high[k].max(market(&world).prices[k] / 100);
                }
            }
            println!(
                "year {year}: prices {:?}",
                market(&world).prices.map(|p| p / 100)
            );
        }
        println!(
            "price range low {low:?} high {high:?}; {:.1} ms a day",
            start.elapsed().as_secs_f64() * 1000.0 / (years * 365) as f64
        );
        let mut feed: Vec<_> = feed.into_iter().map(|(k, v)| (v, k)).collect();
        feed.sort();
        println!(
            "feed {} in {years} years: {:?}",
            feed.iter().map(|f| f.0).sum::<usize>(),
            feed.iter().rev().take(24).collect::<Vec<_>>()
        );
        print_nations(&content, &world);
        for e in world
            .events
            .iter()
            .filter(|e| e.country == world.player)
            .rev()
            .take(12)
        {
            println!("  {} {}", date(e.day), e.text);
        }
    }
}
/// A sensible player: keep crews busy with the best project, keep teams busy.
fn play_month(content: &Content, world: &mut World) {
    let issue = |world: &mut World, order| {
        world
            .issue(
                content,
                Action::Strategy {
                    action: StrategyAction::Industry(order),
                },
            )
            .is_ok()
    };
    let me = world.player.clone();
    let gdp = content.country(&me).unwrap().gdp.units();
    for _ in 0..3 {
        if mine(world).works.len() > mine(world).crews as usize || cash(world) < gdp * 2 / 100 {
            break;
        }
        let Some((good, i)) = world.best_investments(content, &me).into_iter().next() else {
            break;
        };
        if i.payback.is_none_or(|p| p > 100) || !issue(world, IndustryOrder::Expand { good }) {
            break;
        }
    }
    let mut open: Vec<_> = TECHS
        .iter()
        .filter(|t| world.tech_status(&me, t) == TechStatus::Available)
        .map(|t| (world.research_cost(&me, t).0, t.key))
        .collect();
    open.sort();
    for (_, key) in open {
        if !issue(world, IndustryOrder::Research { tech: key.into() }) {
            break;
        }
    }
}
fn print_nations(content: &Content, world: &World) {
    let s = world.strategy.as_ref().unwrap();
    println!(
        "levels: {:?}",
        Good::ALL
            .iter()
            .map(|g| &g.label()[..3])
            .collect::<Vec<_>>()
    );
    for (id, n) in &market(world).nations {
        let b = world.industry_books(content, id);
        let c = &world.countries[id];
        let gdp = content.country(id).unwrap().gdp.units();
        println!(
            "{} inc {:>4} (avg {:>4}) crews {} works {} cash {:>4}bps appr {} mood {:?} arms {} fuel {} sci {:.1}/d techs {} active {:?} budget {:?}\n    levels {:?}\n    supply {:?}\n    margin {:?}\n    methods {:?} tariffs {:?} emb {} bal {}bps",
            id.0,
            b.income,
            n.income.iter().sum::<i32>() / n.income.len().max(1) as i32,
            n.crews,
            n.works.len(),
            c.available_cash().0 * 10_000 / gdp,
            c.approval,
            b.mood.map(|m| m.1),
            world.arms_supply(id),
            world.fuel_supply(id),
            world.research_rate(content, id).0 as f64 / 100.0,
            n.research.known.len(),
            n.research
                .active
                .iter()
                .map(|a| a.tech.as_str())
                .collect::<Vec<_>>(),
            n.research.budget,
            n.levels,
            n.supply,
            Good::ALL
                .iter()
                .map(|g| world.industry_margin(id, *g))
                .collect::<Vec<_>>(),
            n.methods
                .iter()
                .filter(|m| **m != PlantMethod::Standard)
                .count(),
            n.tariffs.iter().filter(|t| **t > 0).count(),
            n.embargoes.len(),
            b.balance * 10_000 / gdp
        );
    }
    println!(
        "tension {} wars {} minor events {:?}",
        s.tension,
        s.wars.len() + s.concluded.len(),
        market(world)
            .events
            .iter()
            .map(|e| e.shock)
            .collect::<Vec<_>>()
    );
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn mine(world: &World) -> &NationIndustry {
    &market(world).nations[&world.player]
}
fn my(world: &mut World) -> &mut NationIndustry {
    let player = world.player.clone();
    state(world).industry.nations.get_mut(&player).unwrap()
}
fn fund(world: &mut World) {
    let player = world.player.clone();
    state(world).nations.get_mut(&player).unwrap().influence = INFLUENCE_CAP;
}
fn act(world: &mut World, content: &Content, order: IndustryOrder) -> Result<Quote, String> {
    let action = StrategyAction::Industry(order);
    let quote = world.strategy_quote(content, &world.player, &action);
    let before = world.hash();
    match (quote, world.issue(content, Action::Strategy { action })) {
        (Ok(quote), Ok(())) => {
            world.validate(content).unwrap();
            Ok(quote)
        }
        (Err(reason), Err(_)) => {
            assert_eq!(world.hash(), before, "a refused order changes nothing");
            Err(reason)
        }
        (quote, done) => panic!("quote {quote:?} disagrees with {done:?}"),
    }
}
fn cash(world: &World) -> i64 {
    world.player_country().accounts.treasury.0
}
fn advance(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
}

#[test]
fn every_power_opens_with_a_working_economy() {
    let (content, world) = campaign("GBR");
    let m = market(&world);
    assert_eq!(m.nations.len(), content.countries.len());
    for g in Good::ALL {
        let k = g.index();
        assert!(m.rest_base[k] > 0, "{g:?} has no other producers");
        // Supply and demand start in balance, so prices do not lurch on day one.
        let gap = (m.supply[k] - m.demand[k]).abs() * 100 / m.demand[k];
        assert!(gap <= 12, "{g:?} opens {gap}% out of balance");
        let made: i64 = m.nations.values().map(|n| n.made[k]).sum();
        assert!(made > 0, "no power makes {g:?}");
    }
    for (id, n) in &m.nations {
        assert!(n.levels.iter().filter(|v| **v > 0).count() >= 8, "{id:?}");
        let books = world.industry_books(&content, id);
        assert_eq!(books.income, 12, "{id:?} opens with the ordinary income");
        assert!(world.arms_supply(id) >= 70, "{id:?}");
        assert!(world.fuel_supply(id) >= 50, "{id:?}");
        assert!(!world.best_investments(&content, id).is_empty(), "{id:?}");
    }
    let shares: i64 = content
        .strategy
        .as_ref()
        .unwrap()
        .minors
        .iter()
        .map(|m| minor_supply_share(&content, &m.code, Good::Oil))
        .sum();
    assert!((990_000..=1_000_100).contains(&shares), "{shares}");
}

#[test]
fn building_costs_cash_uses_crews_and_raises_output() {
    let (content, mut world) = campaign("GBR");
    advance(&mut world, &content, 1);
    let (good, expected) = world.best_investments(&content, &world.player)[0];
    let level = mine(&world).levels[good.index()];
    let before = cash(&world);
    let quote = act(&mut world, &content, IndustryOrder::Expand { good }).unwrap();
    assert_eq!(quote.cash.0, expected.cost);
    assert_eq!(cash(&world), before - expected.cost);
    assert!(
        expected.payback.is_some_and(|p| (10..120).contains(&p)),
        "{expected:?}"
    );
    // The next level of the same industry costs more.
    let next = world.investment(&content, &world.player, good);
    assert!(next.cost > expected.cost);
    // Only as many projects as crews move.
    let crews = mine(&world).crews as usize;
    for g in [
        Good::Machinery,
        Good::Electronics,
        Good::Consumer,
        Good::Services,
    ] {
        act(&mut world, &content, IndustryOrder::Expand { good: g }).unwrap();
    }
    advance(&mut world, &content, 10);
    let done: Vec<u32> = mine(&world).works.iter().map(|w| w.done).collect();
    assert!(done[..crews].iter().all(|d| *d > 0), "{done:?}");
    assert!(done[crews..].iter().all(|d| *d == 0), "{done:?}");
    // The last in the queue can jump it, and cancelling returns most of the money.
    let last = *mine(&world).works.last().unwrap();
    act(
        &mut world,
        &content,
        IndustryOrder::Prioritise { works: last.id },
    )
    .unwrap();
    assert_eq!(mine(&world).works[0].id, last.id);
    let before = cash(&world);
    act(
        &mut world,
        &content,
        IndustryOrder::Cancel { works: last.id },
    )
    .unwrap();
    let back = cash(&world) - before;
    assert!(
        back > last.paid / 2 && back < last.paid,
        "{back} of {}",
        last.paid
    );
    let made = mine(&world).made[good.index()];
    advance(&mut world, &content, expected.days + 30);
    assert_eq!(mine(&world).levels[good.index()], level + 1);
    assert!(mine(&world).made[good.index()] > made);
}

#[test]
fn refusals_explain_themselves() {
    let (content, mut world) = campaign("CUB");
    fund(&mut world);
    let mut no = |order: IndustryOrder, reason: &str| {
        let error = act(&mut world, &content, order).unwrap_err();
        assert!(
            error.contains(reason),
            "{error:?} should mention {reason:?}"
        );
    };
    no(
        IndustryOrder::Cancel { works: 999 },
        "no longer in the queue",
    );
    no(
        IndustryOrder::Prioritise { works: 999 },
        "no longer in the queue",
    );
    no(IndustryOrder::Expand { good: Good::Coal }, "no coal");
    no(
        IndustryOrder::Modernise {
            good: Good::Grain,
            method: PlantMethod::Automated,
        },
        "Research Industrial Robotics",
    );
    no(
        IndustryOrder::Modernise {
            good: Good::Grain,
            method: PlantMethod::Standard,
        },
        "how they work today",
    );
    no(
        IndustryOrder::SetTariff {
            good: Good::Oil,
            percent: 12,
        },
        "Choose",
    );
    no(
        IndustryOrder::SetTariff {
            good: Good::Oil,
            percent: 0,
        },
        "rate today",
    );
    no(
        IndustryOrder::SetReserve {
            good: Good::Services,
            days: 30,
        },
        "cannot be stored",
    );
    no(
        IndustryOrder::SetReserve {
            good: Good::Oil,
            days: 45,
        },
        "Choose",
    );
    no(IndustryOrder::SellReserve { good: Good::Oil }, "empty");
    no(
        IndustryOrder::Research {
            tech: "nonsense".into(),
        },
        "Unknown",
    );
    no(
        IndustryOrder::Research {
            tech: "autonomous_factories".into(),
        },
        "",
    );
    no(
        IndustryOrder::ShelveResearch {
            tech: "green_revolution".into(),
        },
        "not running",
    );
    no(
        IndustryOrder::FundResearch {
            level: ScienceBudget::Ordinary,
        },
        "budget today",
    );
    no(
        IndustryOrder::Embargo {
            target: id("CUB"),
            good: Good::Oil,
        },
        "another power",
    );
    no(
        IndustryOrder::LiftEmbargo {
            target: id("USA"),
            good: Good::Oil,
        },
        "nothing to lift",
    );
    no(
        IndustryOrder::SetExports {
            good: Good::Oil,
            control: ExportControl::Ban,
        },
        "export no",
    );
}

#[test]
fn a_supply_shock_raises_prices_and_a_reserve_softens_it() {
    let (content, mut world) = campaign("JPN");
    advance(&mut world, &content, 5);
    let mut stocked = world.clone();
    act(
        &mut stocked,
        &content,
        IndustryOrder::SetReserve {
            good: Good::Oil,
            days: 90,
        },
    )
    .unwrap();
    advance(&mut world, &content, 60);
    advance(&mut stocked, &content, 60);
    assert!(mine(&stocked).stock[Good::Oil.index()] > 0);
    assert_eq!(mine(&world).stock[Good::Oil.index()], 0);
    let day = world.day.units();
    for w in [&mut world, &mut stocked] {
        state(w).industry.events = vec![MarketEvent {
            shock: Shock::OilSqueeze,
            region: None,
            strength: 40,
            warned: w.day,
            starts: CampaignDay::new(day + 1),
            ends: CampaignDay::new(day + 241),
        }];
    }
    let price = market(&world).prices[Good::Oil.index()];
    advance(&mut world, &content, 90);
    assert!(
        market(&world).prices[Good::Oil.index()] > price * 110 / 100,
        "{price} -> {}",
        market(&world).prices[Good::Oil.index()]
    );
    let held = mine(&stocked).stock[Good::Oil.index()];
    act(
        &mut stocked,
        &content,
        IndustryOrder::SetReserve {
            good: Good::Oil,
            days: 0,
        },
    )
    .unwrap();
    let before = cash(&stocked);
    act(
        &mut stocked,
        &content,
        IndustryOrder::SellReserve { good: Good::Oil },
    )
    .unwrap();
    assert!(held > 0 && cash(&stocked) > before);
}

#[test]
fn trade_policy_has_a_price() {
    let (content, mut world) = campaign("USA");
    fund(&mut world);
    advance(&mut world, &content, 2);
    let g = Good::Vehicles;
    let price = market(&world).national_price(mine(&world), g);
    let jp = world
        .strategy
        .as_ref()
        .unwrap()
        .opinion(&id("USA"), &id("JPN"));
    act(
        &mut world,
        &content,
        IndustryOrder::SetTariff {
            good: g,
            percent: 35,
        },
    )
    .unwrap();
    assert!(market(&world).national_price(mine(&world), g) > price);
    assert!(world.industry_books(&content, &world.player).tariffs > 0);
    let now = world
        .strategy
        .as_ref()
        .unwrap()
        .opinion(&id("USA"), &id("JPN"));
    assert!(now < jp, "the main seller minds: {jp} -> {now}");

    let (content, mut world) = campaign("SAU");
    fund(&mut world);
    advance(&mut world, &content, 2);
    let supply = market(&world).supply[Good::Oil.index()];
    act(
        &mut world,
        &content,
        IndustryOrder::SetExports {
            good: Good::Oil,
            control: ExportControl::Ban,
        },
    )
    .unwrap();
    advance(&mut world, &content, 60);
    assert_eq!(mine(&world).exported[Good::Oil.index()], 0);
    assert!(market(&world).supply[Good::Oil.index()] < supply);
    assert!(market(&world).prices[Good::Oil.index()] > 10_300);
    act(
        &mut world,
        &content,
        IndustryOrder::SetExports {
            good: Good::Oil,
            control: ExportControl::Open,
        },
    )
    .unwrap();
}

#[test]
fn an_embargo_hurts_a_dependent_buyer_and_costs_friendship() {
    let (content, mut world) = campaign("RUS");
    fund(&mut world);
    advance(&mut world, &content, 2);
    let (target, share) = world
        .customers(&content, &world.player, Good::Gas)
        .into_iter()
        .filter(|(c, _)| {
            let s = world.strategy.as_ref().unwrap();
            !s.has_pact(&world.player, c, Pact::Trade)
                && !s.has_pact(&world.player, c, Pact::Alliance)
        })
        // The largest buyer: rounding hides small changes in small economies.
        .max_by_key(|(c, _)| market(&world).nations[c].imported[Good::Gas.index()])
        .expect("a customer for gas");
    assert!(share > 0);
    let twin = world.clone();
    let good = Good::Gas;
    act(
        &mut world,
        &content,
        IndustryOrder::Embargo {
            target: target.clone(),
            good,
        },
    )
    .unwrap();
    let supply = |w: &World| market(w).nations[&target].supply[good.index()];
    let mut free = twin;
    advance(&mut world, &content, 45);
    advance(&mut free, &content, 45);
    assert!(
        supply(&world) < supply(&free),
        "{} {}",
        supply(&world),
        supply(&free)
    );
    advance(&mut world, &content, 120);
    let at = |w: &World| {
        market(w).nations[&w.player]
            .embargoes
            .iter()
            .position(|e| e.target == target)
    };
    if let Some(i) = at(&world) {
        // The same refusal bites harder when it is new.
        let mut fresh = world.clone();
        let today = fresh.day;
        my(&mut fresh).embargoes[i].since = today;
        advance(&mut world, &content, 1);
        advance(&mut fresh, &content, 1);
        // The seller's lost sales show it even when the buyer's own sphere fills the gap.
        let sold = |w: &World| mine(w).exported[good.index()];
        assert!(
            sold(&world) > sold(&fresh),
            "the refusal should fade: {} {}",
            sold(&world),
            sold(&fresh)
        );
        act(
            &mut world,
            &content,
            IndustryOrder::LiftEmbargo { target, good },
        )
        .unwrap();
    }
}

#[test]
fn research_runs_can_be_shelved_and_spreads() {
    let (content, mut world) = campaign("GBR");
    let teams = mine(&world).research.teams as usize;
    let open: Vec<&Tech> = TECHS
        .iter()
        .filter(|t| world.tech_status(&world.player, t) == TechStatus::Available)
        .collect();
    assert!(open.len() > teams + 1);
    for t in &open[..teams] {
        act(
            &mut world,
            &content,
            IndustryOrder::Research { tech: t.key.into() },
        )
        .unwrap();
    }
    let error = act(
        &mut world,
        &content,
        IndustryOrder::Research {
            tech: open[teams].key.into(),
        },
    )
    .unwrap_err();
    assert!(error.contains("busy"), "{error}");
    advance(&mut world, &content, 40);
    let first = open[0];
    let done = mine(&world).research.active[0].done;
    assert!(done > 0);
    act(
        &mut world,
        &content,
        IndustryOrder::ShelveResearch {
            tech: first.key.into(),
        },
    )
    .unwrap();
    assert_eq!(mine(&world).research.shelved[first.key], done);
    act(
        &mut world,
        &content,
        IndustryOrder::Research {
            tech: first.key.into(),
        },
    )
    .unwrap();
    assert_eq!(mine(&world).research.active.last().unwrap().done, done);
    act(
        &mut world,
        &content,
        IndustryOrder::FundResearch {
            level: ScienceBudget::Moonshot,
        },
    )
    .unwrap();
    let (cost, _) = world.research_cost(&world.player, first);
    let prestige = world.strategy.as_ref().unwrap().nations[&world.player].prestige;
    let me = world.player.clone();
    world.grant_research(&me, (cost / 100 * teams as i64 + 100) as i32);
    advance(&mut world, &content, 1);
    assert!(
        world.has_tech(&me, first.key),
        "{:?}",
        mine(&world).research
    );
    assert!(world.strategy.as_ref().unwrap().nations[&me].prestige >= prestige);
    world.validate(&content).unwrap();
    // Known elsewhere, cheaper here.
    let mut other = world.clone();
    let keys = first.key;
    for (code, n) in &mut state(&mut other).industry.nations {
        if *code != id("BRA") {
            n.research.known.insert(keys.to_string());
        }
    }
    let t = tech(keys).unwrap();
    assert!(other.research_cost(&id("BRA"), t).0 < world.research_cost(&id("BRA"), t).0);
}

#[test]
fn the_technology_tree_is_sound() {
    assert!((110..=135).contains(&TECHS.len()));
    for (i, t) in TECHS.iter().enumerate() {
        assert!(TECHS[..i].iter().all(|o| o.key != t.key), "{} twice", t.key);
        assert!(!t.effects.is_empty() && !t.text.is_empty());
        assert!(
            TECHS[..i]
                .iter()
                .all(|o| (o.branch, o.era, o.lane) != (t.branch, t.era, t.lane)),
            "{} overlaps",
            t.key
        );
        for r in t.requires {
            let r = tech(r).unwrap_or_else(|| panic!("{} needs unknown {r}", t.key));
            assert!(r.era < t.era, "{} needs {}", t.key, r.key);
        }
        if let Some(other) = t.excludes {
            assert_eq!(tech(other).unwrap().excludes, Some(t.key));
        }
    }
}

#[test]
fn a_method_changes_jobs_and_output() {
    let (content, mut world) = campaign("DEU");
    my(&mut world)
        .research
        .known
        .insert("industrial_robotics".into());
    let good = Good::Vehicles;
    let made = mine(&world).made[good.index()];
    let quote = act(
        &mut world,
        &content,
        IndustryOrder::Modernise {
            good,
            method: PlantMethod::Automated,
        },
    )
    .unwrap();
    let error = act(
        &mut world,
        &content,
        IndustryOrder::Modernise {
            good,
            method: PlantMethod::Automated,
        },
    )
    .unwrap_err();
    assert!(error.contains("already queued"), "{error}");
    advance(&mut world, &content, quote.days.unwrap() + 60);
    assert_eq!(mine(&world).methods[good.index()], PlantMethod::Automated);
    assert!(mine(&world).made[good.index()] > made);
}

#[test]
fn crews_train_and_have_a_ceiling() {
    let (content, mut world) = campaign("USA");
    let crews = mine(&world).crews;
    let quote = act(&mut world, &content, IndustryOrder::TrainCrew).unwrap();
    advance(&mut world, &content, quote.days.unwrap() + 1);
    assert_eq!(mine(&world).crews, crews + 1);
    my(&mut world).crews = MAX_CREWS;
    let error = act(&mut world, &content, IndustryOrder::TrainCrew).unwrap_err();
    assert!(error.contains("as many as you can manage"), "{error}");
}

#[test]
fn other_governments_build_and_research_and_everything_replays() {
    let (content, mut world) = campaign("GBR");
    let start = market(&world).clone();
    let good = world.best_investments(&content, &world.player)[0].0;
    act(&mut world, &content, IndustryOrder::Expand { good }).unwrap();
    advance(&mut world, &content, 300);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut loaded = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(loaded, world);
    advance(&mut world, &content, 30);
    advance(&mut loaded, &content, 30);
    assert_eq!(loaded.hash(), world.hash());
    assert_eq!(
        persistence::replay(&world, &content).unwrap().hash(),
        world.hash()
    );
    let (mut built, mut learned) = (0, 0);
    for (id, n) in market(&world)
        .nations
        .iter()
        .filter(|(id, _)| **id != world.player)
    {
        built += i32::from(n.levels != start.nations[id].levels);
        learned += i32::from(n.research.known.len() > start.nations[id].research.known.len());
    }
    assert!(built >= 10, "only {built} governments built");
    assert!(learned >= 7, "only {learned} governments learned anything");
}
