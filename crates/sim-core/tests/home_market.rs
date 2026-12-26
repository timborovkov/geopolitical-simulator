//! Prices, pay and trade at home by group of goods: what the rest of the campaign reads from the
//! markets of the economy.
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
fn economy(world: &World) -> EcoState {
    (*world.strategy.as_ref().unwrap().economy).clone()
}
fn days(content: &Content, world: &mut World, count: u32) {
    for _ in 0..count / 5 {
        world.advance(content, DaySpan::new(5)).unwrap();
        world.validate(content).unwrap();
    }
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
            assert!((7_000..14_000).contains(&price), "{} {g:?} {price}", code.0);
        }
    }
}
#[test]
fn the_index_is_the_sum_of_its_parts() {
    let (_, world) = campaign("DEU", 1);
    let me = id("DEU");
    let parts = world.home_price_index_parts(&me);
    let weight: i64 = HOME_BASKET.iter().map(|(_, w)| w).sum();
    let worth = HOME_BASKET
        .iter()
        .map(|(g, w)| w * i64::from(world.home_price(&me, *g)));
    let index = (worth.sum::<i64>() / weight) as i32;
    let sum: i32 = parts.iter().map(|p| p.adds).sum();
    assert!((index - 10_000 - sum).abs() <= 5);
    assert!((parts.iter().map(|p| p.weight).sum::<i32>() - 1000).abs() <= 5);
    assert_eq!(world.home_price_trend(&me, Good::Oil, 12), 0);
    assert_eq!(world.home_wage_growth(&me, 12), 0);
    assert!((800..1200).contains(&world.home_demand_pressure(&me)));
    let trade = world.home_trade_value(&me);
    assert!(trade.exports > 0 && trade.imports > 0);
    assert!(world.home_dependence(&me).energy > 300);
    assert!(world.home_dependence(&id("SAU")).energy < 50);
}
#[test]
fn a_missing_input_travels_down_the_chain() {
    // The same world twice; in one of them no mine digs ore or coal.
    let (_, world) = campaign("JPN", 5);
    let run = |shut: bool| {
        let mut world = world.clone();
        for _ in 0..26 {
            if shut {
                for p in &mut world.strategy.as_mut().unwrap().economy.places {
                    for b in &mut p.buildings {
                        if ["coal_mine", "iron_mine"].contains(&b.info().id.as_str()) {
                            b.size /= 2;
                            b.staff /= 2;
                        }
                    }
                }
            }
            world.run_economy_week();
        }
        let e = economy(&world);
        assert_eq!(world.economy_money(), e.own_money);
        let good = |name: &str| eco_table().good(name).unwrap();
        let steel = e.good_report("JPN", good("steel"));
        let ore = e.market_of("JPN").unwrap().prices[good("iron_ore")];
        (
            steel.made(),
            ore,
            e.market_of("JPN").unwrap().prices[good("steel")],
        )
    };
    let (calm, cut) = (run(false), run(true));
    assert!(cut.1 > calm.1 * 12 / 10, "ore {} {}", calm.1, cut.1);
    assert!(cut.0 * 10 < calm.0 * 8, "steel made {} {}", calm.0, cut.0);
    assert!(cut.2 > calm.2, "steel price {} {}", calm.2, cut.2);
}
#[test]
fn a_blockade_raises_prices_of_what_comes_by_sea() {
    let (_, world) = campaign("JPN", 3);
    let oil = eco_table().good("oil").unwrap();
    let run = |blocked: i64| {
        let mut world = world.clone();
        for _ in 0..13 {
            let lands = &mut world.strategy.as_mut().unwrap().economy.lands;
            lands.get_mut("JPN").unwrap().border.blocked = blocked;
            world.run_economy_week();
        }
        let e = economy(&world);
        (
            e.lands["JPN"].imports[oil],
            e.market_of("JPN").unwrap().prices[oil],
        )
    };
    let (open, shut) = (run(0), run(500));
    assert!(shut.0 * 10 < open.0 * 8, "arrives {} {}", open.0, shut.0);
    assert!(shut.1 > open.1 * 11 / 10, "price {} {}", open.1, shut.1);
}
#[test]
fn a_supply_contract_arrives_when_the_rest_does_not() {
    let (content, mut world) = campaign("IRN", 2000);
    state(&mut world)
        .nations
        .get_mut(&id("IRN"))
        .unwrap()
        .influence = INFLUENCE_CAP;
    let (seller, me) = (id("SAU"), id("JPN"));
    days(&content, &mut world, 30);
    assert!(world.contract_volume(&seller, &me, Good::Oil) > 0);
    let mut signed = world.clone();
    let today = signed.day;
    let s = state(&mut signed);
    let number = s.next_id;
    s.next_id += 1;
    s.statecraft.treaties.push(Treaty {
        id: number,
        a: seller,
        b: me,
        a_gives: vec![TreatyArticle::Trade(TradeArticle::SupplyContract {
            good: Good::Oil,
            price: 100,
        })],
        b_gives: vec![],
        signed: today,
        expires: CampaignDay::new(today.units() + 3650),
        years: 10,
        imposed: false,
    });
    // The strait that most of the oil passes is closed.
    let oil = eco_table().good("oil").unwrap() as u8;
    let missing = |mut world: World| {
        let close = RouteOrder::Obstruct {
            strait: Strait::Hormuz,
            measure: StraitMeasure::Close,
        };
        let action = StrategyAction::Route(close);
        world.issue(&content, Action::Strategy { action }).unwrap();
        days(&content, &mut world, 60);
        let land = &world.strategy.as_ref().unwrap().economy.lands["JPN"];
        land.border.no_sellers.get(&oil).copied().unwrap_or(0)
    };
    let (without, with) = (missing(world), missing(signed));
    assert!(without > 0 && with < without, "{without} {with}");
}
#[test]
fn a_strike_stops_its_industry_and_a_wage_pact_ends_it() {
    let (content, mut world) = campaign("FRA", 2);
    days(&content, &mut world, 30);
    let mut calm = world.clone();
    let today = world.day.units();
    nation(&mut world, "FRA").home.strike = Some(HomeStrike {
        good: Good::Vehicles,
        since: CampaignDay::new(today),
        until: CampaignDay::new(today + 60),
    });
    days(&content, &mut world, 15);
    days(&content, &mut calm, 15);
    let made = |w: &World| see(w, "FRA").made[Good::Vehicles.index()];
    assert!(
        made(&world) * 100 < made(&calm) * 60,
        "{} {}",
        made(&world),
        made(&calm)
    );
    let until = CampaignDay::new(today + 700);
    let purse = state(&mut world)
        .finance
        .nations
        .get_mut(&id("FRA"))
        .unwrap();
    purse.money.wage_pact = Some(until);
    days(&content, &mut world, 30);
    assert!(see(&world, "FRA").home.strike.is_none());
}
#[test]
fn snapshots_and_replays_keep_home_markets_exactly() {
    let (content, mut world) = campaign("GBR", 12);
    days(&content, &mut world, 90);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut copy = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(copy.hash(), world.hash());
    days(&content, &mut world, 120);
    days(&content, &mut copy, 120);
    assert_eq!(copy.hash(), world.hash());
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
    assert!(spoil(&|h| h.staff[1] = -1));
    assert!(spoil(&|h| h.pay = 0));
    assert!(spoil(&|h| h.pay_history.clear()));
    assert!(spoil(&|h| h.history.clear()));
}
#[test]
fn other_packs_have_no_home_market() {
    let content = Content::bundled().unwrap();
    let world = World::new(&content, content.countries[0].id.clone(), 1).unwrap();
    let me = world.player.clone();
    assert!(world.national_industry(&me).is_none());
    assert_eq!(world.home_price(&me, Good::Oil), 10_000);
    assert_eq!(world.home_demand_pressure(&me), 1000);
}
#[test]
fn five_years_bring_good_and_bad_times_but_no_runaway() {
    let (content, mut world) = campaign("GBR", 77);
    let codes: Vec<CountryId> = world.countries.keys().cloned().collect();
    let mut output = vec![vec![]; codes.len()];
    for _ in 0..60 {
        for _ in 0..6 {
            world.advance(&content, DaySpan::new(5)).unwrap();
        }
        world.validate(&content).unwrap();
        for (row, code) in output.iter_mut().zip(&codes) {
            let land = &world.strategy.as_ref().unwrap().economy.lands[&code.0];
            row.push(land.flows.real);
            let parts = world.home_price_index_parts(code);
            let index = 10_000 + parts.iter().map(|p| p.adds).sum::<i32>();
            assert!((6_500..16_000).contains(&index), "{} {index}", code.0);
            let pay = see(&world, &code.0).home.pay;
            assert!((6_000..17_000).contains(&pay), "{} pay {pay}", code.0);
        }
    }
    // Growth differs from country to country, and nobody collapses unattended.
    let growth: Vec<i64> = output.iter().map(|r| r[59] * 100 / r[0].max(1)).collect();
    assert!(growth.iter().all(|g| (85..220).contains(g)), "{growth:?}");
    assert!(growth.iter().max().unwrap() - growth.iter().min().unwrap() >= 15);
}
