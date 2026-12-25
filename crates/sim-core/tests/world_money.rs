//! The money of all 174 countries: opening rates, rates between any two currencies, currencies
//! that follow another one, and the shared ones. On the pack that new campaigns run on.
use sim_core::*;
use std::{collections::BTreeSet, sync::OnceLock};

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn opening() -> &'static (Content, World) {
    static OPENING: OnceLock<(Content, World)> = OnceLock::new();
    OPENING.get_or_init(|| {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, id("ZAF"), 2000).unwrap();
        (content, world)
    })
}
fn a_year_on() -> &'static World {
    static LATER: OnceLock<World> = OnceLock::new();
    LATER.get_or_init(|| {
        let (content, world) = opening();
        let mut world = world.clone();
        world.advance(content, DaySpan::new(366)).unwrap();
        world.validate(content).unwrap();
        world
    })
}
fn coin<'a>(world: &'a World, code: &str) -> &'a CurrencyRecord {
    &world.public_finance(&id(code)).unwrap().money
}
fn rate(world: &World, one: &str, other: &str) -> CrossRate {
    world.exchange_rate(&id(one), &id(other))
}
/// Two rates that agree to a few parts in a million.
fn near(a: CrossRate, b: CrossRate) -> bool {
    (a.then(b.inverse()).millionths() - 1_000_000).abs() <= 3
}

#[test]
fn every_country_has_a_currency_a_rate_and_a_source() {
    let (content, world) = opening();
    assert_eq!(world.countries.len(), 174);
    for c in &content.countries {
        let used = currency_use(&c.id.0).unwrap_or_else(|| panic!("{} has no money", c.id.0));
        let money = world_currency(&used.currency).unwrap();
        assert!(money.per_dollar_millionths > 0 && !money.sign.is_empty());
        assert!(!money.name.is_empty() && !money.many.is_empty() && !money.when.is_empty());
        assert!(["published", "estimated"].contains(&money.quality.as_str()));
        assert!(!currency_source(&money.source).is_empty(), "{}", money.code);
        assert!(!currency_source(&used.source).is_empty(), "{}", c.id.0);
        assert_eq!(coin(world, &c.id.0).regime, used.arrangement.regime());
        assert_eq!(world.money_code(&c.id), used.currency);
        assert_eq!(
            world.money_unit(&c.id).per_dollar_millionths,
            money.per_dollar_millionths
        );
    }
}
#[test]
fn the_table_agrees_with_the_country_research() {
    let text = include_str!("../../../data/world-2000.json");
    let research: serde_json::Value = serde_json::from_str(text).unwrap();
    fn codes(v: &serde_json::Value, out: &mut Vec<(String, String)>) {
        match v {
            serde_json::Value::Object(o) => {
                let text = |k: &str| o.get(k).and_then(|v| v.as_str());
                if let (Some(c), Some(m)) = (text("code"), text("currency")) {
                    out.push((c.into(), m.into()));
                }
                o.values().for_each(|v| codes(v, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|v| codes(v, out)),
            _ => {}
        }
    }
    let mut listed = vec![];
    codes(&research, &mut listed);
    let mut compared = 0;
    for (country, money) in listed {
        if let Some(used) = currency_use(&country) {
            assert_eq!(used.currency, money, "{country}");
            compared += 1;
        }
    }
    assert!(compared > 100, "{compared}");
}
#[test]
fn known_rates_of_january_2000_read_as_people_knew_them() {
    let (_, world) = opening();
    let text = |a: &str, b: &str| rate(world, a, b).text();
    assert_eq!(text("KWT", "USA"), "0.3042");
    assert_eq!(text("TUR", "USA"), "545,584");
    assert_eq!(text("DEU", "FRA"), "1.0000");
    assert!(text("JPN", "USA").starts_with("105."));
    assert!(text("USA", "DEU").starts_with("1.01"));
    assert!(text("USA", "GBR").starts_with("1.6"));
    // By law or treaty.
    assert_eq!(text("BGR", "DEU"), "1.9558");
    assert_eq!(text("SEN", "DEU"), "655.96");
    assert_eq!(text("NAM", "ZAF"), "1.0000");
    assert_eq!(text("ARG", "USA"), "1.0000");
}
#[test]
fn rates_agree_both_ways_and_over_every_third_currency() {
    for world in [&opening().1, a_year_on()] {
        let all: Vec<_> = world.countries.keys().cloned().collect();
        for (i, a) in all.iter().enumerate() {
            let b = &all[(i * 37 + 11) % all.len()];
            let c = &all[(i * 91 + 60) % all.len()];
            let there = world.exchange_rate(a, b);
            assert_eq!(world.exchange_rate(b, a), there.inverse());
            assert_eq!(there.then(there.inverse()), CrossRate::ONE);
            assert_eq!(
                there.then(world.exchange_rate(b, c)),
                world.exchange_rate(a, c),
                "{} {} {}",
                a.0,
                b.0,
                c.0
            );
        }
    }
}
#[test]
fn eleven_countries_share_the_euro_and_one_central_bank() {
    let (_, world) = opening();
    let euro = world.currency_union_of(&id("FIN")).unwrap();
    let members: Vec<_> = euro.members.iter().map(|m| m.0.as_str()).collect();
    assert_eq!(
        members,
        [
            "AUT", "BEL", "DEU", "ESP", "FIN", "FRA", "IRL", "ITA", "LUX", "NLD", "PRT"
        ]
    );
    assert_eq!(
        (euro.code.as_str(), &*euro.bank),
        (EURO, "European Central Bank")
    );
    for w in [world, a_year_on()] {
        let first = w.public_finance(&id("AUT")).unwrap();
        for m in &euro.members {
            let p = w.public_finance(m).unwrap();
            assert_eq!(p.bank.rate, first.bank.rate, "{}", m.0);
            assert_eq!(p.money.quote, first.money.quote, "{}", m.0);
            assert_eq!(p.money.quote_history, first.money.quote_history);
        }
    }
    // Greece, Denmark, Sweden and Britain were outside on that day.
    for out in ["GRC", "DNK", "SWE", "GBR"] {
        assert!(world.currency_union_of(&id(out)).is_none(), "{out}");
    }
}
#[test]
fn the_franc_zone_has_two_central_banks_and_moves_with_the_euro() {
    let (_, world) = opening();
    let members = |c: &str| world.currency_union_of(&id(c)).unwrap().members.len();
    assert_eq!((members("SEN"), members("CMR")), (8, 6));
    let later = a_year_on();
    for c in ["SEN", "CIV", "CMR", "GAB"] {
        assert!(near(rate(later, c, "DEU"), rate(world, c, "DEU")), "{c}");
    }
}
#[test]
fn fixed_rates_hold_against_their_anchor_while_it_moves() {
    let (_, world) = opening();
    let later = a_year_on();
    let mut held = 0;
    for (code, anchor) in [
        ("CHN", "USA"),
        ("ARG", "USA"),
        ("SAU", "USA"),
        ("LTU", "USA"),
        ("PAN", "USA"),
        ("EST", "DEU"),
        ("BGR", "DEU"),
        ("DNK", "DEU"),
        ("NAM", "ZAF"),
        ("LSO", "ZAF"),
        ("BTN", "IND"),
        ("BRN", "SGP"),
    ] {
        // A peg that broke in this campaign follows nobody any more.
        if coin(later, code).tie.is_none() {
            continue;
        }
        held += 1;
        assert!(
            near(rate(later, code, anchor), rate(world, code, anchor)),
            "{code}: {} then, {} now",
            rate(world, code, anchor).text(),
            rate(later, code, anchor).text()
        );
    }
    assert!(held >= 9, "{held}");
    let moved = |c: &str| coin(later, c).quote != QUOTE_OPENING;
    assert!(moved("USA") && moved("DEU") && moved("ZAF"));
}
#[test]
fn the_change_over_a_year_matches_the_two_rates() {
    let later = a_year_on();
    let (us, jp) = (id("USA"), id("JPN"));
    let change = later.exchange_rate_change(&jp, &us, 12).unwrap();
    let back = later.exchange_rate_change(&us, &jp, 12).unwrap();
    assert!(change == 0 || (change > 0) != (back > 0), "{change} {back}");
    assert!(later.exchange_rate_change(&jp, &us, 500).is_none());
}
#[test]
fn new_money_changes_the_unit_and_not_its_worth() {
    let (content, _) = opening();
    let mut world = World::new(content, id("TUR"), 7).unwrap();
    let tur = id("TUR");
    let state = world.strategy.as_mut().unwrap();
    state.nations.get_mut(&tur).unwrap().influence = INFLUENCE_CAP;
    let p = state.finance.nations.get_mut(&tur).unwrap();
    (p.inflation, p.expected_inflation) = (6000, 6000);
    world.countries.get_mut(&tur).unwrap().elite_support = 100;
    let (before, unit) = (rate(&world, "TUR", "USA"), world.money_unit(&tur));
    let quote = world.exchange_rate_change(&tur, &id("USA"), 0);
    let order = StrategyAction::Finance(FinanceOrder::Money(MoneyOrder::ReformCurrency));
    world
        .issue(content, Action::Strategy { action: order })
        .unwrap();
    world.validate(content).unwrap();
    let after = rate(&world, "TUR", "USA");
    let ratio = before.then(after.inverse()).millionths();
    assert!((ratio - 1_000_000_000).abs() < 5_000_000, "{ratio}");
    assert_eq!(
        world.money_unit(&tur).per_dollar_millionths,
        unit.per_dollar_millionths / 1000
    );
    // Dropping zeros is no rise of the currency.
    assert_eq!(world.exchange_rate_change(&tur, &id("USA"), 0), quote);
}
#[test]
fn a_member_that_leaves_goes_back_to_its_old_money() {
    let (content, _) = opening();
    let mut world = World::new(content, id("ITA"), 5).unwrap();
    let ita = id("ITA");
    let state = world.strategy.as_mut().unwrap();
    state.nations.get_mut(&ita).unwrap().influence = INFLUENCE_CAP;
    state.politics.countries.get_mut(&ita).unwrap().unrest = 100;
    world.countries.get_mut(&ita).unwrap().legislative_support = 100;
    let order = StrategyAction::Finance(FinanceOrder::Money(MoneyOrder::LeaveUnion));
    world
        .issue(content, Action::Strategy { action: order })
        .unwrap();
    world.validate(content).unwrap();
    if world.currency_union_of(&ita).is_some() {
        return; // Parliament refused.
    }
    assert_eq!(world.money_code(&ita), "ITL");
    let lira = rate(&world, "ITA", "DEU").millionths();
    // 1,936.27 lire at the fixed rate, and dearer by the fall on the way out.
    assert!((1_936_270_000..2_600_000_000).contains(&lira), "{lira}");
    assert_eq!(
        world.currency_union_of(&id("DEU")).unwrap().members.len(),
        10
    );
}
#[test]
fn a_save_with_one_union_or_none_still_loads() {
    let (content, world) = opening();
    let mut value = serde_json::to_value(&world.strategy.as_ref().unwrap().finance).unwrap();
    let unions = value["currency_unions"].take();
    let object = value.as_object_mut().unwrap();
    object.remove("currency_unions");
    let mut euro = unions
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["code"] == EURO)
        .unwrap()
        .clone();
    for later in ["code", "bank", "tie"] {
        euro.as_object_mut().unwrap().remove(later);
    }
    object.insert("currency_union".into(), euro);
    let old: FinanceState = serde_json::from_value(value).unwrap();
    let mut loaded = world.clone();
    loaded.strategy.as_mut().unwrap().finance = old;
    // Those saves knew no other union and no anchors: every franc was a fixed rate alone.
    for p in loaded
        .strategy
        .as_mut()
        .unwrap()
        .finance
        .nations
        .values_mut()
    {
        let m = &mut p.money;
        m.tie = None;
        if m.regime == CurrencyRegime::Union {
            m.regime = CurrencyRegime::Peg;
        }
    }
    for m in &world.currency_union_of(&id("FRA")).unwrap().members {
        let nations = &mut loaded.strategy.as_mut().unwrap().finance.nations;
        nations.get_mut(m).unwrap().money.regime = CurrencyRegime::Union;
    }
    let euro = loaded.currency_union_of(&id("FRA")).unwrap();
    assert_eq!((euro.code.as_str(), euro.members.len()), (EURO, 11));
    loaded.advance(content, DaySpan::new(35)).unwrap();
    loaded.validate(content).unwrap();
    // A fixed rate without an anchor finds the usual one.
    assert_eq!(coin(&loaded, "CHN").tie.as_ref().unwrap().to, "USD");
}
#[test]
fn damaged_ties_and_unions_are_refused() {
    let (content, world) = opening();
    let broken: [fn(&mut FinanceState); 5] = [
        |f| f.nations.get_mut(&id("CHN")).unwrap().money.regime = CurrencyRegime::Float,
        |f| {
            let tie = &mut f.nations.get_mut(&id("CHN")).unwrap().money.tie;
            tie.as_mut().unwrap().parity = 0;
        },
        |f| f.nations.get_mut(&id("CHN")).unwrap().money.old_units = 0,
        |f| {
            let twin = f.currency_unions[0].clone();
            f.currency_unions.push(twin);
        },
        |f| f.currency_unions[0].code.clear(),
    ];
    for (i, damage) in broken.iter().enumerate() {
        let mut w = world.clone();
        damage(&mut w.strategy.as_mut().unwrap().finance);
        assert!(w.validate(content).is_err(), "damage {i} went unnoticed");
    }
}
#[test]
fn currency_codes_are_unique_and_every_union_is_known() {
    let mut seen = BTreeSet::new();
    for c in world_currencies() {
        assert!(seen.insert(&c.code), "{}", c.code);
    }
    for u in &opening().1.finance_state().unwrap().currency_unions {
        assert!(seen.contains(&u.code), "{}", u.code);
    }
}
#[test]
fn savers_doubt_a_held_rate_while_prices_run_away() {
    let (content, start) = opening();
    let mut world = start.clone();
    let tur = id("TUR");
    let doubt = |w: &World| {
        let parts = w.currency_pressure_parts(content, &tur);
        let found = parts.iter().find(|p| p.0.starts_with("Savers doubt"));
        found.map_or(0, |p| p.1)
    };
    let purse = |w: &mut World, change: &dyn Fn(&mut PublicFinance)| {
        let state = w.strategy.as_mut().unwrap();
        change(state.finance.nations.get_mut(&id("TUR")).unwrap());
    };
    purse(&mut world, &|p| {
        p.inflation = 4500;
        p.bank.mandate = BankMandate::Guided;
        p.money.price_history = vec![4500; 13];
    });
    let start = doubt(&world);
    assert!(start >= 15, "{start}");
    purse(&mut world, &|p| p.bank.mandate = BankMandate::Independent);
    let own_bank = doubt(&world);
    assert!(own_bank < start);
    purse(&mut world, &|p| p.inflation = 3300);
    assert!(doubt(&world) * 2 <= own_bank);
    purse(&mut world, &|p| p.money.regime = CurrencyRegime::Float);
    assert_eq!(doubt(&world), 0, "a floating rate is not defended");
    // Calm prices raise no doubt anywhere.
    let den = world.currency_pressure_parts(content, &id("DNK"));
    assert!(
        den.iter().all(|p| !p.0.starts_with("Savers doubt")),
        "{den:?}"
    );
}
