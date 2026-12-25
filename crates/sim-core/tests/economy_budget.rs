//! The Treasury of a campaign and the economy are one purse.
use sim_core::*;
use std::sync::OnceLock;

fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| Content::grand_strategy_bundled().unwrap())
}
fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(days: u32, change: impl Fn(&mut World)) -> World {
    let mut world = World::new(content(), id("POL"), 2000).unwrap();
    change(&mut world);
    world.advance(content(), DaySpan::new(days)).unwrap();
    world
}
fn economy(world: &World) -> &EcoState {
    &world.strategy.as_ref().unwrap().economy
}
fn half_year() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| campaign(182, |_| ()))
}
#[test]
fn governments_pay_their_bills_from_what_the_economy_earns() {
    for (code, c) in &half_year().countries {
        let output = c.report.output.0.max(1);
        let taken = c.report.revenue.0 * 100 / output;
        assert!((8..=55).contains(&taken), "{} takes {taken}%", code.0);
        assert_eq!(c.arrears.0, 0, "{}", code.0);
        assert!(c.accounts.treasury.0 > 0, "{}", code.0);
    }
}
#[test]
fn payments_of_the_campaign_neither_make_nor_lose_money() {
    let owned = |w: &World| economy(w).all_money() - economy(w).all_issued();
    let start = World::new(content(), id("POL"), 2000).unwrap();
    assert_eq!(owned(&start), owned(half_year()));
}
#[test]
fn the_treasury_of_both_sides_is_the_same() {
    let world = campaign(7, |_| ());
    for (code, c) in &world.countries {
        let known = economy(&world).lands[&code.0].treasury / ECO_MILLION;
        let paid: i64 = world
            .ledger
            .iter()
            .filter(|e| e.day == world.day && e.country == *code)
            .map(|e| match (&e.from, &e.to) {
                (Account::Treasury, _) => -e.amount.0,
                (_, Account::Treasury) => e.amount.0,
                _ => 0,
            })
            .sum();
        assert!(
            (c.accounts.treasury.0 - known).abs() <= paid.abs(),
            "{}",
            code.0
        );
    }
}
#[test]
fn a_higher_tax_brings_what_the_forecast_said() {
    let normal = campaign(63, |_| ());
    let dear = campaign(63, |w| w.countries.get_mut(&id("POL")).unwrap().tax += 4);
    // The last week alone; the report is an average over a quarter.
    let taken = |w: &World| economy(w).lands["POL"].last.taxes / 7 / ECO_MILLION;
    let (low, high) = (taken(&normal), taken(&dear));
    // The same week on both sides: the forecast from what the normal rate brought in it.
    let mut forecast = normal.countries[&id("POL")].public_day.unwrap();
    forecast.revenue = Money(low);
    let said = forecast
        .revenue_at(forecast.tax + 4, forecast.administration)
        .0;
    assert!(high > low, "{low} {high}");
    // Homes buy less when they keep less, so the forecast is a little too high.
    assert!(
        (said - low) * 7 / 10 < high - low && high <= said * 102 / 100,
        "{low} {high} {said}"
    );
}
#[test]
fn a_campaign_with_an_economy_can_be_saved_and_goes_on_as_before() {
    let world = campaign(30, |_| ());
    let text = serde_json::to_string(&world).unwrap();
    let mut loaded: World = serde_json::from_str(&text).unwrap();
    loaded.validate(content()).unwrap();
    let mut world = world;
    for w in [&mut world, &mut loaded] {
        w.advance(content(), DaySpan::new(15)).unwrap();
    }
    assert!(world == loaded);
}
#[test]
fn both_layers_count_the_same_workforce() {
    let world = World::new(content(), id("POL"), 2000).unwrap();
    let s = world.strategy.as_ref().unwrap();
    for code in economy(&world).books.keys() {
        let counted: i64 = (s.population.provinces.values())
            .filter(|p| &p.counted_for == code)
            .map(|p| p.labour())
            .sum();
        let hired_from: i64 = (economy(&world).places_of(code))
            .map(|p| economy(&world).people.heads(&p.id).iter().sum::<i64>())
            .sum();
        assert!(
            (hired_from - counted).abs() * 100 < counted * 3,
            "{code}: {hired_from} against {counted}"
        );
    }
}
#[test]
fn half_a_year_without_orders_closes_no_schools() {
    let e = economy(half_year());
    let kept = e.books.values().filter(|b| b.staffing >= 980).count();
    assert!(
        kept * 10 >= e.books.len() * 8,
        "{kept} of {}",
        e.books.len()
    );
}
/// A government that lowers taxes to nearly nothing and never looks at its budget again.
#[test]
fn a_state_without_money_pays_what_comes_in_and_the_country_lives_on() {
    let spender = |w: &mut World| {
        let c = w.countries.get_mut(&id("POL")).unwrap();
        c.tax = 10;
    };
    let mut world = campaign(0, spender);
    let owned = economy(&world).all_money() - economy(&world).all_issued();
    let real = |w: &World| economy(w).lands["POL"].flows.real;
    let first = real(&world);
    world.advance(content(), DaySpan::new(2 * 365)).unwrap();
    let weeks_behind = |w: &World| {
        let l = &economy(w).lands["POL"];
        -l.treasury / l.flows.revenue().max(1)
    };
    let early = weeks_behind(&world);
    let l = &economy(&world).lands["POL"];
    assert!((250..1000).contains(&l.pays), "pays {}", l.pays);
    assert!(world.countries[&id("POL")].arrears.0 > 0);
    world.advance(content(), DaySpan::new(365)).unwrap();
    let late = weeks_behind(&world);
    assert!(
        late <= early.max(20) + 4,
        "{early} then {late} weeks behind"
    );
    assert!(real(&world) * 100 > first * 70, "{first} {}", real(&world));
    assert_eq!(
        owned,
        economy(&world).all_money() - economy(&world).all_issued()
    );
}
