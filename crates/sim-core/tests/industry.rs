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
        assert!(m.rest_exports[k] > 0, "{g:?} has no other sellers");
        // Supply and demand start in balance, so prices do not lurch on day one.
        let gap = (m.supply[k] - m.demand[k]).abs() * 100 / m.demand[k];
        assert!(gap <= 12, "{g:?} opens {gap}% out of balance");
        let made: i64 = m.nations.values().map(|n| n.made[k]).sum();
        assert!(made > 0, "no power makes {g:?}");
    }
    for (id, n) in &m.nations {
        assert!(n.levels.iter().filter(|v| **v > 0).count() >= 8, "{id:?}");
        assert!(world.arms_supply(id) >= 70, "{id:?}");
        assert!(world.fuel_supply(id) >= 50, "{id:?}");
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
            good: Good::Gas,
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
    // The reserve covers part of what is missing.
    let met = |w: &World| mine(w).supply[Good::Oil.index()];
    assert!(
        met(&stocked) >= met(&world),
        "{} {}",
        met(&stocked),
        met(&world)
    );
    act(
        &mut stocked,
        &content,
        IndustryOrder::SellReserve { good: Good::Oil },
    )
    .unwrap();
    assert_eq!(mine(&stocked).reserve_days[Good::Oil.index()], 0);
    let held = mine(&stocked).stock[Good::Oil.index()];
    advance(&mut stocked, &content, 60);
    let left = mine(&stocked).stock[Good::Oil.index()];
    assert!(held > 0 && left < held, "{left} of {held}");
}

#[test]
fn trade_policy_has_a_price() {
    let (content, mut world) = campaign("USA");
    fund(&mut world);
    advance(&mut world, &content, 2);
    let g = Good::Vehicles;
    let me = world.player.clone();
    let mut free = world.clone();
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
    let now = world
        .strategy
        .as_ref()
        .unwrap()
        .opinion(&id("USA"), &id("JPN"));
    assert!(now < jp, "the main seller minds: {jp} -> {now}");
    advance(&mut world, &content, 180);
    advance(&mut free, &content, 180);
    let bought = |w: &World| mine(w).imported[g.index()];
    assert!(bought(&world) < bought(&free), "less comes from abroad");
    let price = |w: &World| w.home_price(&me, g);
    assert!(
        price(&world) > price(&free),
        "{} {}",
        price(&world),
        price(&free)
    );

    let (content, mut world) = campaign("SAU");
    fund(&mut world);
    advance(&mut world, &content, 2);
    let mut free = world.clone();
    act(
        &mut world,
        &content,
        IndustryOrder::SetExports {
            good: Good::Oil,
            control: ExportControl::Ban,
        },
    )
    .unwrap();
    advance(&mut world, &content, 180);
    advance(&mut free, &content, 180);
    let oil = Good::Oil.index();
    assert!(mine(&world).exported[oil] * 10 < mine(&free).exported[oil]);
    assert!(market(&world).prices[oil] > market(&free).prices[oil]);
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
    // The largest buyer that has little gas of its own to sell. A country that exports far more
    // than it buys does not depend on anybody, and its price hardly moves.
    let (target, share) = world
        .customers(&content, &world.player, Good::Gas)
        .into_iter()
        .filter(|(c, _)| {
            let n = &market(&world).nations[c];
            let k = Good::Gas.index();
            n.imported[k] > n.exported[k] * 2
        })
        .max_by_key(|(c, _)| market(&world).nations[c].imported[Good::Gas.index()])
        .expect("a customer for gas");
    assert!(share > 0);
    // A trade agreement would forbid the embargo.
    let player = world.player.clone();
    for r in &mut world.strategy.as_mut().unwrap().relations {
        if [&r.a, &r.b].contains(&&player) && [&r.a, &r.b].contains(&&target) {
            r.pacts.clear();
        }
    }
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
    let bought = |w: &World| market(w).nations[&target].imported[good.index()];
    let price = |w: &World| w.home_price(&target, good);
    let mut free = twin;
    advance(&mut world, &content, 45);
    advance(&mut free, &content, 45);
    assert!(
        bought(&world) < bought(&free),
        "{target:?} {} {}",
        bought(&world),
        bought(&free)
    );
    assert!(price(&world) > price(&free));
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
        advance(&mut world, &content, 28);
        advance(&mut fresh, &content, 28);
        let road = |w: &World| {
            let land = &w.strategy.as_ref().unwrap().economy.lands[&target.0];
            let gas = eco_table().good("gas").unwrap() as u8;
            land.border.no_sellers.get(&gas).copied().unwrap_or(0)
        };
        assert!(
            road(&world) < road(&fresh),
            "the refusal should fade: {} {}",
            road(&world),
            road(&fresh)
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
fn other_governments_build_and_research_and_everything_replays() {
    let (content, mut world) = campaign("GBR");
    let start = market(&world).clone();
    let site = StrategyAction::Economy(EcoOrder::Build {
        place: "GBR.wales".into(),
        kind: "steelworks".into(),
        levels: 1,
    });
    world
        .issue(&content, Action::Strategy { action: site })
        .unwrap();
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
