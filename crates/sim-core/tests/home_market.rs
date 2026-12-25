//! Home markets: prices, buyers, companies, work, ownership and government tools.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), seed).unwrap();
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn nation<'a>(world: &'a mut World, code: &str) -> &'a mut NationIndustry {
    state(world).industry.nations.get_mut(&id(code)).unwrap()
}
fn see<'a>(world: &'a World, code: &str) -> &'a NationIndustry {
    world.national_industry(&id(code)).unwrap()
}
fn days(content: &Content, world: &mut World, count: u32) {
    for _ in 0..count / 5 {
        world.advance(content, DaySpan::new(5)).unwrap();
        world.validate(content).unwrap();
    }
}
fn home(order: HomeOrder) -> StrategyAction {
    StrategyAction::Industry(IndustryOrder::Home(order))
}
fn give(content: &Content, world: &mut World, action: StrategyAction) -> Result<(), String> {
    world
        .issue(content, Action::Strategy { action })
        .map(|_| ())
        .map_err(|e| e.to_string())
}
/// Enough influence for any order; cash stays what the budget says.
fn rich(_content: &Content, world: &mut World) {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = 20_000;
}

#[test]
fn every_home_market_opens_close_to_the_world_price() {
    let (content, world) = campaign("GBR", 1);
    world.validate(&content).unwrap();
    for code in world.countries.keys() {
        let n = world.national_industry(code).unwrap();
        assert!(n.home.is_open());
        for g in Good::ALL {
            let price = world.home_price(code, *g);
            // Goods that arrive cost about what the world pays; missing ones cost more.
            if n.supply[g.index()] >= 950 {
                assert!((8_500..11_800).contains(&price), "{} {g:?} {price}", code.0);
            } else {
                assert!(
                    (10_000..22_000).contains(&price),
                    "{} {g:?} {price}",
                    code.0
                );
            }
            let parts = world.home_price_parts(code, *g);
            assert_eq!(parts.total(), price, "{} {g:?}", code.0);
            // Demand is the sum of its buyers.
            assert_eq!(
                world.home_flows(code, *g).demand.iter().sum::<i64>(),
                n.need[g.index()]
            );
        }
        assert_eq!(
            world.industry_books(&content, code).income,
            12,
            "{}",
            code.0
        );
    }
}
#[test]
fn the_index_is_the_sum_of_its_parts() {
    let (_, world) = campaign("DEU", 1);
    let me = id("DEU");
    let parts = world.home_price_index_parts(&me);
    let sum: i32 = parts.iter().map(|p| p.adds).sum();
    assert!((world.home_price_index(&me) - 10_000 - sum).abs() <= 5);
    assert!((parts.iter().map(|p| p.weight).sum::<i32>() - 1000).abs() <= 5);
    assert_eq!(world.home_price_change(&me, 12), 0);
    assert_eq!(world.home_wage_growth(&me, 12), 0);
    assert!((900..1200).contains(&world.home_demand_pressure(&me)));
    let trade = world.home_trade_value(&me);
    assert!(trade.exports > 0 && trade.imports > 0);
    assert!(world.home_dependence(&me).energy > 500);
    assert!(world.home_dependence(&id("SAU")).energy < 50);
}
#[test]
fn a_lost_supplier_costs_supply_and_raises_the_price() {
    let (content, world) = campaign("DEU", 1);
    let me = id("DEU");
    let (power, _) = world
        .suppliers(&content, &me, Good::Gas)
        .into_iter()
        .find_map(|s| match s.origin {
            Origin::Power(p) => Some((p, s.share)),
            Origin::Region(_) => None,
        })
        .expect("someone sells gas");
    let loss = world.home_supplier_loss(&content, &me, &power, Good::Gas);
    assert!(loss.share > 0);
    assert!(loss.supply_then < loss.supply_now);
    assert!(loss.price_then > loss.price_now);
    assert!(loss.days > 0);
}
#[test]
fn a_missing_input_travels_down_the_chain() {
    // The same world twice; in one of them nobody sells Japan any coal or metals.
    let (content, mut calm) = campaign("JPN", 5);
    let (_, mut cut) = campaign("JPN", 5);
    for _ in 0..200 {
        calm.advance(&content, DaySpan::new(1)).unwrap();
        cut.advance(&content, DaySpan::new(1)).unwrap();
        let n = nation(&mut cut, "JPN");
        for g in [Good::Coal, Good::Metals] {
            n.supply[g.index()] = n.supply[g.index()].min(300);
        }
    }
    let met = |w: &World, g: Good| see(w, "JPN").made[g.index()];
    assert!(met(&cut, Good::Steel) * 10 < met(&calm, Good::Steel) * 8);
    let price = |w: &World, g: Good| w.home_price(&id("JPN"), g);
    assert!(price(&cut, Good::Metals) > price(&calm, Good::Metals) * 12 / 10);
    let (short, _) = cut
        .industry_bottleneck(&id("JPN"), Good::Steel)
        .expect("a bottleneck");
    assert!(matches!(short, Good::Coal | Good::Metals));
    let found = cut.home_warnings(&content, &id("JPN"));
    let first = &found[0];
    assert_eq!(first.trouble, HomeTrouble::Shortage);
    assert!(!first.advice.is_empty());
}
#[test]
fn a_blockade_raises_prices_of_what_comes_by_sea() {
    let (content, mut world) = campaign("JPN", 3);
    days(&content, &mut world, 60);
    let n = nation(&mut world, "JPN");
    let k = Good::Oil.index();
    n.home.access[k] = 500;
    let parts = world.home_price_parts(&id("JPN"), Good::Oil);
    assert!(parts.detour > 0);
    assert!(
        world
            .home_price_reasons(&id("JPN"), Good::Oil)
            .iter()
            .any(|(label, v)| label.contains("blockades") && *v > 0)
    );
}
#[test]
fn rules_change_the_price_at_once_and_quotes_tell_the_truth() {
    let (content, mut world) = campaign("FRA", 9);
    rich(&content, &mut world);
    let me = id("FRA");
    for (order, up) in [
        (
            HomeOrder::TaxSales {
                good: Good::Consumer,
                percent: 10,
            },
            true,
        ),
        (
            HomeOrder::Subsidise {
                good: Good::Grain,
                percent: 20,
            },
            false,
        ),
        (
            HomeOrder::CapPrice {
                good: Good::Oil,
                percent: 85,
            },
            false,
        ),
    ] {
        let good = order.good().unwrap();
        let before = world.home_price(&me, good);
        let quote = world
            .strategy_quote(&content, &me, &home(order.clone()))
            .unwrap();
        assert!(quote.lines[0].contains("Home price"), "{:?}", quote.lines);
        give(&content, &mut world, home(order.clone())).unwrap();
        let after = world.home_price(&me, good);
        assert_eq!(after > before, up, "{order:?} {before} {after}");
        let told = format!("about {}", (after + 50) / 100);
        assert!(quote.lines[0].ends_with(&told), "{} {told}", quote.lines[0]);
        // The same order twice is refused and changes nothing.
        let hash = world.hash();
        assert!(give(&content, &mut world, home(order)).is_err());
        assert_eq!(world.hash(), hash);
    }
    world.validate(&content).unwrap();
}
#[test]
fn sales_tax_and_subsidy_move_real_money() {
    let (content, mut world) = campaign("GBR", 4);
    rich(&content, &mut world);
    let me = id("GBR");
    let total = |w: &World| {
        let a = &w.countries[&me].accounts;
        a.treasury.0 + a.firms.0 + a.households.0 + a.external.0
    };
    let sum = total(&world);
    for order in [
        HomeOrder::TaxSales {
            good: Good::Consumer,
            percent: 20,
        },
        HomeOrder::Subsidise {
            good: Good::Services,
            percent: 10,
        },
    ] {
        give(&content, &mut world, home(order)).unwrap();
    }
    days(&content, &mut world, 60);
    let paid = |reason: &str| {
        world
            .ledger
            .iter()
            .filter(|e| e.country == me && e.reason == reason)
            .map(|e| e.amount.0)
            .sum::<i64>()
    };
    assert!(paid("Sales taxes on goods") > 0);
    assert!(paid("Industrial subsidies") > 0);
    assert_eq!(total(&world), sum, "nothing appears or disappears");
}
#[test]
fn a_tight_price_cap_empties_shelves() {
    let run = |cap: bool| {
        let (content, mut world) = campaign("FRA", 9);
        rich(&content, &mut world);
        if cap {
            give(
                &content,
                &mut world,
                home(HomeOrder::CapPrice {
                    good: Good::Oil,
                    percent: 85,
                }),
            )
            .unwrap();
        }
        days(&content, &mut world, 240);
        (
            see(&world, "FRA").supply[Good::Oil.index()],
            world.home_price(&id("FRA"), Good::Oil),
        )
    };
    let (open, free_price) = run(false);
    let (capped, held_price) = run(true);
    assert!(held_price <= 8_500 && free_price > held_price);
    assert!(capped + 80 < open, "{capped} against {open}");
}
#[test]
fn rationing_needs_a_shortage_and_frees_goods_for_factories() {
    let (content, mut world) = campaign("DEU", 9);
    rich(&content, &mut world);
    let good = Good::Oil;
    let k = good.index();
    let on = HomeOrder::Ration { good, on: true };
    nation(&mut world, "DEU").supply[k] = 1000;
    assert!(
        world
            .strategy_quote(&content, &id("DEU"), &home(on.clone()))
            .is_err()
    );
    nation(&mut world, "DEU").supply[k] = 600;
    let before = see(&world, "DEU").home.demand[k][HomeBuyer::Homes as usize];
    give(&content, &mut world, home(on)).unwrap();
    days(&content, &mut world, 10);
    let after = see(&world, "DEU").home.demand[k][HomeBuyer::Homes as usize];
    assert!(after * 100 < before * 90, "{after} {before}");
    let books = world.industry_books(&content, &id("DEU"));
    assert!(
        books
            .mood
            .iter()
            .any(|(l, v)| *l == "Queues and strikes" && *v < 0)
    );
}
#[test]
fn emergency_contracts_and_released_stocks_reach_the_shops() {
    let (content, mut world) = campaign("JPN", 9);
    rich(&content, &mut world);
    let good = Good::Oil;
    let k = good.index();
    let sign = home(HomeOrder::EmergencyContract { good });
    give(&content, &mut world, sign.clone()).unwrap();
    let stock = see(&world, "JPN").stock[k];
    assert!(stock * 365 >= see(&world, "JPN").need[k] * 39);
    assert!(give(&content, &mut world, sign).is_err(), "one at a time");
    nation(&mut world, "JPN").supply[k] = 700;
    let price = world.home_price(&id("JPN"), good);
    give(&content, &mut world, home(HomeOrder::ReleaseStock { good })).unwrap();
    assert!(see(&world, "JPN").stock[k] < stock);
    assert!(world.home_price(&id("JPN"), good) < price);
    world.validate(&content).unwrap();
}
#[test]
fn ownership_follows_the_economic_law() {
    let (content, mut world) = campaign("GBR", 9);
    rich(&content, &mut world);
    let take = home(HomeOrder::Nationalise { good: Good::Steel });
    assert!(
        give(&content, &mut world, take).is_err(),
        "a free market protects owners"
    );
    let (content, mut world) = campaign("CHN", 9);
    rich(&content, &mut world);
    let k = Good::Vehicles.index();
    let owned = see(&world, "CHN").home.owned[k];
    let cash = world.player_country().available_cash().0;
    give(
        &content,
        &mut world,
        home(HomeOrder::Nationalise {
            good: Good::Vehicles,
        }),
    )
    .unwrap();
    assert!(see(&world, "CHN").home.owned[k] > owned);
    assert!(world.player_country().available_cash().0 < cash);
    // And not back again next week.
    assert!(
        give(
            &content,
            &mut world,
            home(HomeOrder::Privatise {
                good: Good::Vehicles
            }),
        )
        .is_err()
    );
    let steel = Good::Steel;
    give(
        &content,
        &mut world,
        home(HomeOrder::Privatise { good: steel }),
    )
    .unwrap();
    assert!(see(&world, "CHN").home.owned[steel.index()] <= 10);
    world.validate(&content).unwrap();
}
#[test]
fn private_companies_build_by_themselves_and_planners_follow_the_plan() {
    let (content, mut world) = campaign("USA", 6);
    let (mut private, mut planned) = (0, 0);
    for _ in 0..24 {
        days(&content, &mut world, 30);
        private += see(&world, "GBR")
            .home
            .sites
            .iter()
            .filter(|s| !s.state)
            .count();
        assert!(see(&world, "GBR").home.sites.iter().all(|s| !s.state));
        planned += see(&world, "CUB")
            .home
            .sites
            .iter()
            .filter(|s| s.state)
            .count();
        assert!(see(&world, "CUB").home.sites.iter().all(|s| s.state));
    }
    assert!(private > 0 && planned > 0);
    assert!(
        world
            .ledger
            .iter()
            .any(|e| e.reason == "Builders on company sites" && e.to == Account::Households)
    );
}
#[test]
fn few_licences_keep_new_private_plants_out() {
    let (content, mut world) = campaign("GBR", 6);
    rich(&content, &mut world);
    for g in Good::ALL {
        nation(&mut world, "GBR").home.policy[g.index()].licence = HomeLicence::Few;
    }
    days(&content, &mut world, 360);
    assert!(see(&world, "GBR").home.sites.is_empty());
}
#[test]
fn a_strike_stops_work_until_it_is_settled() {
    let (content, mut world) = campaign("FRA", 2);
    rich(&content, &mut world);
    days(&content, &mut world, 30);
    let k = Good::Vehicles.index();
    let before = see(&world, "FRA").made[k];
    let today = world.day.units();
    nation(&mut world, "FRA").home.strike = Some(HomeStrike {
        good: Good::Vehicles,
        since: CampaignDay::new(today),
        until: CampaignDay::new(today + 60),
    });
    days(&content, &mut world, 5);
    assert!(see(&world, "FRA").made[k] * 100 < before * 80);
    let pay = world.home_wage_index(&id("FRA"));
    give(&content, &mut world, home(HomeOrder::SettleStrike)).unwrap();
    assert!(world.home_wage_index(&id("FRA")) > pay);
    days(&content, &mut world, 5);
    assert!(see(&world, "FRA").made[k] * 100 > before * 90);
}
#[test]
fn lost_jobs_raise_unemployment_and_lower_pay_then_fade() {
    let (content, mut world) = campaign("ZAF", 2);
    days(&content, &mut world, 30);
    let me = id("ZAF");
    let (jobless, pay) = (world.home_jobless(&me), world.home_wage_index(&me));
    for level in &mut nation(&mut world, "ZAF").levels {
        *level = *level * 7 / 10;
    }
    days(&content, &mut world, 60);
    let worst = world.home_jobless(&me);
    assert!(worst > jobless + 40, "{jobless} {worst}");
    days(&content, &mut world, 90);
    assert!(world.home_wage_index(&me) < pay - 100);
    let purse = &see(&world, "ZAF").home.purse;
    assert!(purse[SocialGroup::Precarious as usize] < 1000);
    days(&content, &mut world, 720);
    assert!(world.home_jobless(&me) < worst);
}
#[test]
fn a_poorer_people_drops_luxuries_before_bread() {
    let (content, mut world) = campaign("BRA", 2);
    days(&content, &mut world, 5);
    let want = |w: &World, g: Good| see(w, "BRA").home.demand[g.index()][HomeBuyer::Homes as usize];
    let before = [want(&world, Good::Grain), want(&world, Good::Vehicles)];
    let economy = &mut world.strategy.as_mut().unwrap().economy;
    let budgets = &mut economy.nations.get_mut(&id("BRA")).unwrap().budgets;
    // Companies buy some of the cars, and habits soften the fall within the month.
    *budgets = budgets.map(|v| v * 2 / 5);
    // Families order anew once a month.
    days(&content, &mut world, 30);
    let after = [want(&world, Good::Grain), want(&world, Good::Vehicles)];
    let kept = |i: usize| after[i] * 1000 / before[i];
    assert!(kept(0) > 880, "bread {}", kept(0));
    assert!(kept(1) < 650, "cars {}", kept(1));
}
#[test]
fn snapshots_and_replays_keep_home_markets_exactly() {
    let (content, mut world) = campaign("GBR", 12);
    rich(&content, &mut world);
    days(&content, &mut world, 90);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut copy = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(copy.hash(), world.hash());
    let mut value = serde_json::to_value(&world).unwrap();
    days(&content, &mut world, 120);
    days(&content, &mut copy, 120);
    assert_eq!(copy.hash(), world.hash());
    // A snapshot from before home markets existed opens them on the next day.
    for n in value["strategy"]["industry"]["nations"]
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        n.as_object_mut().unwrap().remove("home");
    }
    let mut old: World = serde_json::from_value(value).unwrap();
    old.validate(&content).unwrap();
    assert!(!see(&old, "GBR").home.is_open());
    days(&content, &mut old, 5);
    assert!(see(&old, "GBR").home.is_open());
}
#[test]
fn damaged_home_markets_are_refused() {
    let (content, world) = campaign("GBR", 12);
    let spoil = |f: &dyn Fn(&mut HomeMarket)| {
        let mut bad = world.clone();
        f(&mut nation(&mut bad, "GBR").home);
        bad.validate(&content).is_err()
    };
    assert!(spoil(&|h| h.prices[3] = 0));
    assert!(spoil(&|h| h.policy[0].tax = 7));
    assert!(spoil(&|h| h.owned[1] = 101));
    assert!(spoil(&|h| h.purse.clear()));
    assert!(spoil(&|h| h.till = -1));
    assert!(spoil(&|h| h.history.clear()));
}
#[test]
fn other_packs_have_no_home_market() {
    let content = Content::bundled().unwrap();
    let world = World::new(&content, content.countries[0].id.clone(), 1).unwrap();
    let me = world.player.clone();
    assert!(world.home_market(&me).is_none());
    assert_eq!(world.home_price(&me, Good::Oil), 10_000);
    assert!(world.home_warnings(&content, &me).is_empty());
}
#[test]
fn five_years_bring_good_and_bad_times_but_no_runaway() {
    let (content, mut world) = campaign("GBR", 77);
    let codes: Vec<CountryId> = world.countries.keys().cloned().collect();
    let mut mood = vec![vec![]; codes.len()];
    let (mut struck, mut tools) = (false, false);
    for _ in 0..60 {
        for _ in 0..6 {
            world.advance(&content, DaySpan::new(5)).unwrap();
        }
        world.validate(&content).unwrap();
        for (row, code) in mood.iter_mut().zip(&codes) {
            let h = world.home_market(code).unwrap();
            row.push(h.confidence);
            struck |= h.strike.is_some();
            tools |= h.policy.iter().any(|p| *p != HomePolicy::default());
            assert!((6_500..16_000).contains(&world.home_price_index(code)));
            assert!((20..450).contains(&world.home_jobless(code)));
            assert!((7_000..15_000).contains(&world.home_wage_index(code)));
        }
    }
    let lively = mood
        .iter()
        .filter(|row| row.iter().max().unwrap() - row.iter().min().unwrap() >= 20)
        .count();
    assert!(lively >= 10, "only {lively} countries saw a cycle");
    assert!(struck, "somebody went on strike");
    assert!(tools, "some government used its tools");
}
