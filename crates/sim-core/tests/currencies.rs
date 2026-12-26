//! Exchange rates, reserves, currency regimes, the shared currency, inflation and wages.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    refill(&mut world);
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn refill(world: &mut World) {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn purse<'a>(world: &'a mut World, code: &str) -> &'a mut PublicFinance {
    state(world).finance.nations.get_mut(&id(code)).unwrap()
}
fn mine(world: &World) -> &PublicFinance {
    world.public_finance(&world.player).unwrap()
}
fn action(order: FinanceOrder) -> StrategyAction {
    StrategyAction::Finance(order)
}
fn quote(world: &World, content: &Content, order: &FinanceOrder) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, &action(order.clone()))
}
fn ok(world: &mut World, content: &Content, order: FinanceOrder) -> Quote {
    let q = quote(world, content, &order).unwrap_or_else(|e| panic!("{order:?}: {e}"));
    let action = action(order);
    world.issue(content, Action::Strategy { action }).unwrap();
    world.validate(content).unwrap();
    refill(world);
    q
}
fn no(world: &mut World, content: &Content, order: FinanceOrder, reason: &str) {
    let before = world.hash();
    let action = action(order);
    let error = world
        .issue(content, Action::Strategy { action })
        .unwrap_err();
    assert!(error.contains(reason), "{error:?} should say {reason:?}");
    assert_eq!(world.hash(), before);
}
fn run(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}
fn gdp(content: &Content, code: &str) -> i64 {
    content.country(&id(code)).unwrap().gdp.units()
}
fn total(world: &World, code: &str) -> i64 {
    let a = &world.countries[&id(code)].accounts;
    a.treasury.0 + a.households.0 + a.firms.0 + a.external.0
}
fn cash(world: &World, code: &str) -> i64 {
    world.countries[&id(code)].accounts.treasury.0
}
fn coin(order: MoneyOrder) -> FinanceOrder {
    FinanceOrder::Money(order)
}
fn of<'a>(world: &'a World, code: &str) -> &'a PublicFinance {
    world.public_finance(&id(code)).unwrap()
}

#[test]
fn the_world_opens_with_known_regimes_reserves_and_prices() {
    let (content, world) = campaign("GBR");
    world.validate(&content).unwrap();
    assert_eq!(CURRENCY_OPENINGS.len(), 15);
    let here = |c: &str| world.countries.contains_key(&id(c));
    let openings: Vec<_> = currency_openings().filter(|o| here(o.country)).collect();
    assert_eq!(openings.len(), world.countries.len());
    for o in openings {
        let p = of(&world, o.country);
        assert_eq!(
            p.money.regime,
            currency_use(o.country).unwrap().arrangement.regime()
        );
        let share = p.money.reserves * 10_000 / gdp(&content, o.country);
        assert!((share - i64::from(o.reserves)).abs() <= 1, "{}", o.country);
        assert_eq!((p.currency, p.money.quote), (10_000, QUOTE_OPENING));
        assert_eq!(p.inflation, credit_opening(&id(o.country)).inflation);
    }
    let shared = world.currency_union_of(&id("DEU")).unwrap();
    assert_eq!(
        shared.members,
        vec![id("DEU"), id("FIN"), id("FRA"), id("ITA")]
    );
    assert!(world.currency_union_of(&id("GBR")).is_none());
}
#[test]
fn every_figure_is_the_sum_of_its_reasons() {
    let (content, mut world) = campaign("BRA");
    run(&mut world, &content, 200);
    for who in world.countries.keys() {
        let sum: i32 = world
            .inflation_parts(&content, who)
            .iter()
            .map(|p| p.1)
            .sum();
        assert_eq!(world.inflation_heading(&content, who), sum);
        let value: i32 = world
            .currency_value_parts(&content, who)
            .iter()
            .map(|p| p.1)
            .sum();
        assert_eq!(world.currency_fair_value(&content, who), 10_000 + value);
    }
}
#[test]
fn reserves_are_bought_with_cash_and_nothing_is_lost() {
    let (content, mut world) = campaign("CHN");
    let amount = Money(gdp(&content, "CHN") / 100);
    let (sum, held, had) = (
        total(&world, "CHN"),
        mine(&world).money.reserves,
        cash(&world, "CHN"),
    );
    ok(
        &mut world,
        &content,
        coin(MoneyOrder::BuyReserves { amount }),
    );
    assert_eq!(cash(&world, "CHN"), had - amount.0);
    assert_eq!(mine(&world).money.reserves, held + amount.0);
    ok(
        &mut world,
        &content,
        coin(MoneyOrder::SellReserves { amount }),
    );
    assert_eq!(cash(&world, "CHN"), had);
    assert_eq!(mine(&world).money.reserves, held);
    assert_eq!(total(&world, "CHN"), sum);
    let (content, mut world) = campaign("GBR");
    let amount = Money(gdp(&content, "GBR") / 100);
    no(
        &mut world,
        &content,
        coin(MoneyOrder::SellReserves { amount }),
        "does not hand over",
    );
}
#[test]
fn a_devaluation_moves_the_rate_the_debt_and_later_prices() {
    let (content, mut world) = campaign("CHN");
    let abroad = world.foreign_money_debt(&id("CHN"));
    let before = mine(&world).currency;
    let mut quiet = world.clone();
    ok(
        &mut world,
        &content,
        coin(MoneyOrder::MoveRate { percent: -20 }),
    );
    assert_eq!(mine(&world).currency, before * 80 / 100);
    assert_eq!(mine(&world).money.quote, QUOTE_OPENING * 80 / 100);
    no(
        &mut world,
        &content,
        coin(MoneyOrder::MoveRate { percent: -5 }),
        "Too soon",
    );
    let sum = total(&world, "CHN");
    run(&mut world, &content, 35);
    run(&mut quiet, &content, 35);
    assert!(world.foreign_money_debt(&id("CHN")) > abroad * 115 / 100);
    assert_eq!(
        total(&world, "CHN"),
        sum,
        "only what is owed changes, not cash"
    );
    run(&mut world, &content, 150);
    run(&mut quiet, &content, 150);
    assert!(mine(&world).inflation > mine(&quiet).inflation + 50);
    let made = |w: &World| {
        w.strategy.as_ref().unwrap().nations[&id("CHN")].modifier(EffectKind::Production)
    };
    assert!(
        made(&world) > made(&quiet),
        "cheap money helps the factories"
    );
}
#[test]
fn printing_under_a_fixed_rate_drains_the_reserves() {
    let (content, mut world) = campaign("CHN");
    let mut quiet = world.clone();
    let amount = Money(gdp(&content, "CHN") / 50);
    ok(&mut world, &content, FinanceOrder::PrintMoney { amount });
    run(&mut world, &content, 150);
    run(&mut quiet, &content, 150);
    let (a, b) = (&mine(&world).money, &mine(&quiet).money);
    let (held, open) = (
        world.exchange_rate(&id("CHN"), &id("USA")).millionths(),
        world_currency("CNY").unwrap().per_dollar_millionths,
    );
    assert!((held - open).abs() <= 1, "{held} against {open}");
    assert!(a.reserves < b.reserves && a.pressure > b.pressure);
}
#[test]
fn a_float_has_no_rate_to_move_and_a_peg_needs_reserves() {
    let (content, mut world) = campaign("GBR");
    no(
        &mut world,
        &content,
        coin(MoneyOrder::MoveRate { percent: -10 }),
        "The market sets the rate",
    );
    let regime = CurrencyRegime::Peg;
    purse(&mut world, "GBR").money.reserves = 0;
    no(
        &mut world,
        &content,
        coin(MoneyOrder::SetRegime { regime }),
        "cannot hold a rate",
    );
    purse(&mut world, "GBR").money.reserves = gdp(&content, "GBR") / 20;
    ok(&mut world, &content, coin(MoneyOrder::SetRegime { regime }));
    let fixed = world.exchange_rate(&id("GBR"), &id("DEU")).millionths();
    run(&mut world, &content, 90);
    let tie = mine(&world).money.tie.clone().unwrap();
    assert_eq!(tie.to, EURO);
    let after = world.exchange_rate(&id("GBR"), &id("DEU")).millionths();
    assert!((after - fixed).abs() <= 1, "a fixed rate stays fixed");
    no(
        &mut world,
        &content,
        coin(MoneyOrder::SetRegime {
            regime: CurrencyRegime::Float,
        }),
        "Too soon",
    );
}
#[test]
fn an_empty_vault_ends_in_a_currency_crisis() {
    let (content, mut world) = campaign("CUB");
    let m = &mut purse(&mut world, "CUB").money;
    (m.reserves, m.pressure) = (0, 90);
    let sum = total(&world, "CUB");
    let before = mine(&world).currency;
    run(&mut world, &content, 32);
    let p = mine(&world);
    assert_eq!(p.money.regime, CurrencyRegime::Float);
    assert_eq!(p.money.crises.len(), 1);
    assert!(p.currency < before * 90 / 100, "{}", p.currency);
    // The player reads one card about it, not a line of world news.
    let news = |t: &str| world.events.iter().filter(|e| e.text.contains(t)).count();
    assert_eq!(news("The currency breaks."), 1);
    assert_eq!(news("currency crisis in"), 0);
    assert_eq!(total(&world, "CUB"), sum);
    round_trip(&world, &content);
}
#[test]
fn a_friend_can_stand_behind_the_currency_and_is_owed_for_it() {
    let (content, mut world) = campaign("CUB");
    let friend = id("CHN");
    let me = id("CUB");
    for r in &mut state(&mut world).relations {
        r.opinion = 100;
    }
    ok(
        &mut world,
        &content,
        coin(MoneyOrder::AskSwapLine {
            friend: friend.clone(),
        }),
    );
    let line = mine(&world).money.swap.clone().unwrap();
    assert_eq!(line.from, friend);
    let owed = world.owed_between(&friend, &me);
    purse(&mut world, "CUB").money.reserves = 0;
    run(&mut world, &content, 32);
    assert!(mine(&world).money.swap.is_none() && mine(&world).money.crises.is_empty());
    assert!(world.owed_between(&friend, &me) >= owed + line.amount * 9 / 10);
}
#[test]
fn members_of_a_shared_currency_have_one_rate_and_one_quote() {
    let (content, mut world) = campaign("FRA");
    for (order, reason) in [
        (FinanceOrder::LeanOnBank, "European Central Bank decides"),
        (
            FinanceOrder::PrintMoney { amount: Money(1) },
            "European Central Bank decides",
        ),
        (
            coin(MoneyOrder::MoveRate { percent: -10 }),
            "European Central Bank decides",
        ),
        (
            coin(MoneyOrder::SetPriceAim { target: 400 }),
            "European Central Bank decides",
        ),
        (coin(MoneyOrder::JoinUnion), "already in"),
    ] {
        no(&mut world, &content, order, reason);
    }
    run(&mut world, &content, 400);
    let (a, b) = (of(&world, "FRA"), of(&world, "DEU"));
    assert_eq!(a.bank.rate, b.bank.rate);
    assert!((a.money.quote - b.money.quote).abs() < QUOTE_OPENING / 1000);
}
#[test]
fn leaving_the_shared_currency_is_possible_and_dear() {
    // Among the first fifteen powers only two share the euro, so it ends when one goes.
    // With Italy there are three, and the other two keep it.
    leave_the_union(Content::with_added_powers(0).unwrap(), false);
    leave_the_union(Content::grand_strategy_bundled().unwrap(), true);
}
fn leave_the_union(content: Content, others_stay: bool) {
    let mut world = World::new(&content, id("FRA"), 2000).unwrap();
    refill(&mut world);
    let c = &mut **world.countries.get_mut(&id("FRA")).unwrap();
    c.legislative_support = 100;
    let politics = &mut state(&mut world).politics;
    politics.countries.get_mut(&id("FRA")).unwrap().unrest = 100;
    let order = coin(MoneyOrder::LeaveUnion);
    if !quote(&world, &content, &order)
        .unwrap()
        .acceptance
        .unwrap()
        .accepted()
    {
        // Parliament says no: nothing changes but trust.
        ok(&mut world, &content, order);
        assert!(world.currency_union_of(&id("FRA")).is_some());
        return;
    }
    ok(&mut world, &content, order);
    assert!(world.currency_union_of(&id("FRA")).is_none());
    assert_eq!(world.currency_union_of(&id("DEU")).is_some(), others_stay);
    assert!(mine(&world).currency < 9000);
    assert!(world.foreign_money_debt(&id("FRA")) > 0);
    run(&mut world, &content, 60);
}
#[test]
fn entry_has_conditions_and_takes_time() {
    let (content, mut world) = campaign("USA");
    assert!(world.union_entry_bars(&content, &id("USA")).len() >= 2);
    no(
        &mut world,
        &content,
        coin(MoneyOrder::JoinUnion),
        "trade bloc",
    );
    let (content, mut world) = campaign("GBR");
    // Only the treaty right to stay out stands in the way.
    let bars = world.union_entry_bars(&content, &id("GBR"));
    assert!(bars.len() == 1 && bars[0].contains("opt-out"), "{bars:?}");
    purse(&mut world, "GBR").money.opt_out_ended = true;
    assert!(world.union_entry_bars(&content, &id("GBR")).is_empty());
    let today = world.day;
    purse(&mut world, "GBR").money.joining = Some(CampaignDay::new(today.units() + 20));
    run(&mut world, &content, 60);
    assert_eq!(mine(&world).money.regime, CurrencyRegime::Union);
    assert_eq!(
        world.currency_union_of(&id("GBR")).unwrap().members.len(),
        5
    );
    assert_eq!(mine(&world).bank.rate, of(&world, "DEU").bank.rate);
}
#[test]
fn price_controls_only_put_the_rise_off() {
    let (content, mut world) = campaign("RUS");
    let mut free = world.clone();
    ok(
        &mut world,
        &content,
        coin(MoneyOrder::PriceControls { on: true }),
    );
    run(&mut world, &content, 240);
    run(&mut free, &content, 240);
    assert!(mine(&world).inflation < mine(&free).inflation);
    let held = mine(&world).money.held_back;
    assert!(held > 100);
    ok(
        &mut world,
        &content,
        coin(MoneyOrder::PriceControls { on: false }),
    );
    let parts = world.inflation_parts(&content, &id("RUS"));
    assert!(
        parts
            .iter()
            .any(|p| p.0 == "Prices held back before" && p.1 > 0)
    );
    run(&mut world, &content, 200);
    assert!(mine(&world).money.held_back < held);
}
#[test]
fn subsidies_move_cash_from_the_treasury_to_households() {
    let (content, mut world) = campaign("SAU");
    let sum = total(&world, "SAU");
    let mut without = world.clone();
    ok(
        &mut world,
        &content,
        coin(MoneyOrder::Subsidies { on: true }),
    );
    run(&mut world, &content, 95);
    run(&mut without, &content, 95);
    let month = gdp(&content, "SAU") * i64::from(SUBSIDY_BPS) / 10_000 / 12;
    let spent = cash(&without, "SAU") - cash(&world, "SAU");
    assert!(spent > month * 2, "{spent} against {month} a month");
    assert_eq!(total(&world, "SAU"), sum);
}
#[test]
fn lost_pay_brings_strikes_and_a_wage_pact_prevents_them() {
    let (content, world) = campaign("BRA");
    let strikes = |pay: i32, pact: bool| {
        let mut world = world.clone();
        let mut months = 0;
        for _ in 0..24 {
            let until = CampaignDay::new(world.day.units() + 400);
            let p = purse(&mut world, "BRA");
            p.money.real_pay = pay;
            p.money.wage_pact = pact.then_some(until);
            run(&mut world, &content, 30);
            months += u32::from(
                world
                    .national_industry(&id("BRA"))
                    .unwrap()
                    .home
                    .strike
                    .is_some(),
            );
        }
        months
    };
    let (calm, angry) = (strikes(10_000, false), strikes(8000, false));
    assert!(angry > calm, "{angry} months of strikes against {calm}");
    assert_eq!(strikes(8000, true), 0);
}
#[test]
fn inflation_reads_the_home_market() {
    let (content, mut world) = campaign("DEU");
    run(&mut world, &content, 360);
    let part = |w: &World, label: &str| {
        w.inflation_parts(&content, &id("DEU"))
            .iter()
            .find(|p| p.0 == label)
            .map_or(0, |p| p.1)
    };
    let before = part(&world, "Food and energy");
    let home = &mut world
        .strategy
        .as_mut()
        .unwrap()
        .industry
        .nations
        .get_mut(&id("DEU"))
        .unwrap()
        .home;
    for good in [Good::Grain, Good::Oil, Good::Gas] {
        home.prices[good.index()] = home.prices[good.index()] * 13 / 10;
    }
    assert!(part(&world, "Food and energy") > before);
}
#[test]
fn hyperinflation_takes_a_chain_of_bad_choices() {
    let (content, world) = campaign("CHN");
    let print = |world: &mut World, years: u32| {
        for _ in 0..years * 12 {
            let printed = gdp(&content, "CHN") * 7 / 100;
            let p = purse(world, "CHN");
            p.printed = printed;
            p.bank.ordered = 0;
            run(world, &content, 30);
        }
    };
    let mut short = world.clone();
    print(&mut short, 1);
    purse(&mut short, "CHN").bank.ordered = 1500;
    run(&mut short, &content, 1500);
    assert!(
        mine(&short).inflation < 1500,
        "one bad year can be mended: {}",
        mine(&short).inflation
    );
    let mut long = world;
    print(&mut long, 9);
    let top = mine(&long).inflation;
    assert!(top > 5000, "{top}");
    // Once the presses stand still, new money ends it.
    purse(&mut long, "CHN").printed = 0;
    long.countries.get_mut(&id("CHN")).unwrap().elite_support = 100;
    ok(&mut long, &content, coin(MoneyOrder::ReformCurrency));
    assert_eq!(mine(&long).money.reforms, 1);
    run(&mut long, &content, 900);
    assert!(mine(&long).inflation < top / 3, "{}", mine(&long).inflation);
    round_trip(&long, &content);
}
#[test]
fn prices_can_fall_and_old_worlds_are_brought_up_to_date() {
    let (content, mut world) = campaign("JPN");
    assert!(mine(&world).inflation < 0);
    run(&mut world, &content, 40);
    round_trip(&world, &content);
    // A campaign saved before currencies existed holds none of these fields.
    let f = &mut state(&mut world).finance;
    f.currency_unions.clear();
    for p in f.nations.values_mut() {
        p.money = CurrencyRecord::default();
    }
    world.validate(&content).unwrap();
    run(&mut world, &content, 40);
    assert!(world.currency_union_of(&id("DEU")).is_some());
    assert!(of(&world, "CHN").money.reserves > 0);
}
#[test]
fn damaged_currency_records_are_refused() {
    let (content, world) = campaign("GBR");
    let broken: [fn(&mut World); 7] = [
        |w| purse(w, "GBR").money.quote = 0,
        |w| purse(w, "GBR").money.reserves = -1,
        |w| purse(w, "GBR").money.pressure = 101,
        |w| purse(w, "GBR").money.regime = CurrencyRegime::Union,
        |w| purse(w, "GBR").money.target = 1001,
        |w| state(w).finance.currency_unions[0].members.clear(),
        |w| {
            purse(w, "GBR").money.swap = Some(SwapLine {
                from: id("GBR"),
                amount: 5,
                until: CampaignDay::new(9_999),
            })
        },
    ];
    for (i, damage) in broken.iter().enumerate() {
        let mut w = world.clone();
        damage(&mut w);
        assert!(w.validate(&content).is_err(), "damage {i} went unnoticed");
    }
}
#[test]
fn currency_orders_replay_to_the_same_world() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("CHN"), 9).unwrap();
    for order in [
        MoneyOrder::MoveRate { percent: -10 },
        MoneyOrder::Subsidies { on: true },
    ] {
        let action = action(coin(order));
        world.issue(&content, Action::Strategy { action }).unwrap();
    }
    world.advance(&content, DaySpan::new(120)).unwrap();
    assert_eq!(
        persistence::replay(&world, &content).unwrap().hash(),
        world.hash()
    );
}
#[test]
fn earlier_packs_have_no_currencies() {
    let content = Content::bundled().unwrap();
    let world = World::new(&content, content.countries[0].id.clone(), 1).unwrap();
    assert!(world.finance_state().is_none());
}
