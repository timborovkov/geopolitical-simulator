//! Tests of the whole economy: opening structure, buyers and sellers, and long runs.
use sim_core::*;

fn world(player: &str, seed: u64) -> (SharedContent, World) {
    let count = added_powers().count();
    let content = SharedContent::from(Content::with_added_powers(count).expect("pack"));
    let world = World::new(&content, CountryId(player.into()), seed).expect("campaign");
    (content, world)
}
fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn days(content: &Content, world: &mut World, count: u32) {
    for _ in 0..count / 5 {
        world
            .advance(content, DaySpan::new(5))
            .expect("a valid day");
    }
}
fn economy<'a>(world: &'a World, code: &str) -> &'a EconNation {
    world.econ(&id(code)).expect("economy")
}
fn sum(lines: &[EconLine]) -> i64 {
    lines.iter().map(|l| l.amount).sum()
}
#[test]
fn every_economy_opens_at_its_published_size_and_adds_up_both_ways() {
    let (content, world) = world("GBR", 1);
    world.validate(&content).unwrap();
    assert_eq!(world.countries.len(), 24);
    for id in world.countries.keys() {
        let size = content.country(id).unwrap().gdp.units();
        let books = world.econ_books(id);
        assert_eq!(books.total, size, "{}", id.0);
        assert_eq!(sum(&books.made), size, "{}", id.0);
        assert_eq!(sum(&books.spent), size, "{}", id.0);
        let e = world.econ(id).unwrap();
        assert_eq!((e.now.volume, e.now.value), (size, size), "{}", id.0);
        assert_eq!(world.econ_growth(id), 0);
        // Three countries hold more industry than published; the docs list them.
        if !["RUS", "MMR", "PAK"].contains(&id.0.as_str()) {
            let p = econ_profile(id);
            let whole = p.made[0] + p.made[1] + p.made[3];
            let real = [p.made[0], p.made[1], p.made[3]].map(|v| v * 1000 / whole);
            for (got, real) in world.econ_shares(id).iter().zip(real) {
                assert!((got - real).abs() <= 2, "{}: {got} {real}", id.0);
            }
        }
        // Nobody starts with orders that cannot be met or with idle hands.
        for s in &e.sectors {
            assert!(
                (s.wanted() - s.made).abs() * 100 <= s.made * 3,
                "{} {s:?}",
                id.0
            );
        }
    }
}
#[test]
fn accounts_still_add_up_after_two_years_and_a_save() {
    let (content, mut world) = world("BRA", 4);
    days(&content, &mut world, 400);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut copy = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(copy.hash(), world.hash());
    for w in [&mut world, &mut copy] {
        days(&content, w, 330);
        w.validate(&content).unwrap();
    }
    assert_eq!(copy.hash(), world.hash());
    for id in world.countries.keys() {
        let books = world.econ_books(id);
        assert_eq!(books.total, world.econ(id).unwrap().now.volume);
        assert_eq!(sum(&books.made), books.total);
        assert_eq!(sum(&books.spent), books.total);
        assert_eq!(world.econ(id).unwrap().years.len(), 2);
    }
}
#[test]
fn taxes_lower_what_families_order_and_the_state_orders_what_it_pays_for() {
    let run = |tax: i32, services: i32| {
        let (content, mut world) = world("FRA", 3);
        for _ in 0..24 {
            let c = world.countries.get_mut(&id("DEU")).unwrap();
            c.tax += tax;
            c.services += services;
            let (t, s) = (c.tax, c.services);
            days(&content, &mut world, 5);
            // Another ministry may have moved the level meanwhile; hold the difference.
            let c = world.countries.get_mut(&id("DEU")).unwrap();
            (c.tax, c.services) = (t - tax, s - services);
        }
        let e = economy(&world, "DEU");
        let of = |b: EconBuyer| e.sectors.iter().map(|s| s.orders[b as usize]).sum::<i64>();
        (of(EconBuyer::Homes), of(EconBuyer::State))
    };
    let usual = run(0, 0);
    let taxed = run(10, 0);
    let served = run(0, 4);
    assert!(taxed.0 * 100 < usual.0 * 97, "{taxed:?} {usual:?}");
    assert!(served.1 * 100 > usual.1 * 106, "{served:?} {usual:?}");
}
#[test]
fn dear_oil_makes_its_sellers_richer() {
    let (content, mut world) = world("USA", 2);
    let before = |w: &World, c: &str| economy(w, c).now.value * 1000 / economy(w, c).now.volume;
    let ratio = [before(&world, "SAU"), before(&world, "JPN")];
    world.strategy.as_mut().unwrap().industry.prices[Good::Oil.index()] = 18_000;
    days(&content, &mut world, 5);
    assert!(before(&world, "SAU") > ratio[0] + 80);
    assert!(before(&world, "JPN") < ratio[1] + 5);
}
#[test]
fn a_campaign_without_the_economy_opens_it_on_its_next_day() {
    let (content, mut world) = world("GBR", 6);
    world.strategy.as_mut().unwrap().economy = EconomyState::default();
    world.validate(&content).unwrap();
    days(&content, &mut world, 5);
    world.validate(&content).unwrap();
    assert_eq!(world.strategy.as_ref().unwrap().economy.nations.len(), 24);
}
#[test]
fn powers_are_worked_out_in_whole_numbers() {
    assert_eq!(econ_power_of(1000, 700), 1000);
    for (ratio, power, want) in [
        (1100, 500, 1048),
        (2000, 1000, 2000),
        (4000, 500, 2000),
        (500, 1200, 435),
        (1500, -400, 850),
    ] {
        let got = econ_power_of(ratio, power);
        assert!((got - want).abs() <= 2, "{ratio}^{power}: {got}");
    }
}
#[test]
fn posts_open_at_the_published_workforce_and_leave_nobody_out() {
    let (content, mut world) = world("IND", 5);
    let me = id("IND");
    let p = econ_profile(&me);
    let posts = world.econ_posts(&me);
    let busy = p.hands * (1000 - p.idle);
    assert!(
        (posts.iter().sum::<i64>() - busy).abs() * 200 < busy,
        "{posts:?}"
    );
    let farm = posts[EconJob::Farm as usize] * 1000 / busy;
    assert!((farm - p.jobs[0]).abs() <= 2, "{farm}");
    assert_eq!(world.econ_prices(&me), 1000);
    // The household accounts offer work to a growing people as well, and less in a slump.
    let count = |w: &World| {
        let c = &w.countries[&me];
        let sum = |f: fn(&Household) -> u64| c.households.iter().map(f).sum::<u64>() as i64;
        (sum(|h| h.employed.0), sum(|h| h.working_age.0))
    };
    let (jobs, able) = count(&world);
    // Not within one of the twenty-day supply shocks, when work stops for a while.
    days(&content, &mut world, 1800);
    let (jobs_now, able_now) = count(&world);
    assert!(able_now > able, "{able} {able_now}");
    let e = economy(&world, "IND");
    let plant: i64 = e.sectors.iter().map(|s| s.plant).sum();
    let worked: i64 = e
        .sectors
        .iter()
        .map(|s| s.plant * i64::from(s.hours) / 1000)
        .sum();
    let hours = 600 + 400 * worked / plant;
    let want = jobs / 1000 * able_now / (able / 1000) * hours / 1000;
    println!("jobs {jobs} {jobs_now} able {able} {able_now} hours {hours}");
    assert!(
        (jobs_now - want).abs() * 100 < want * 2,
        "{jobs_now} {want}"
    );
}
/// A table for a person to read: opening balance, then one block a year asked for.
/// `ECON="GBR 2000 10" cargo test ... economy_table -- --ignored --nocapture`
#[test]
#[ignore = "prints a table; run by hand"]
fn economy_table() {
    let args = std::env::var("ECON").unwrap_or("GBR 2000 10".into());
    let args: Vec<&str> = args.split(' ').collect();
    let (content, mut world) = world(args[0], args[1].parse().expect("seed"));
    let years: u32 = args[2].parse().expect("years");
    let print = |world: &World, year: u32| {
        println!("== year {year}");
        for id in world.countries.keys() {
            let e = world.econ(id).expect("economy");
            let b = world.econ_books(id);
            let part = |v: i64| v as f64 * 100.0 / b.total as f64;
            let sectors: Vec<String> = e
                .sectors
                .iter()
                .map(|s| format!("{:>4.1}@{:<3}{:>4}", part(s.made), s.price / 100, s.hours))
                .collect();
            let spent: Vec<String> = b
                .spent
                .iter()
                .map(|l| format!("{:>5.1}", part(l.amount)))
                .collect();
            let goods: i64 = b.made.iter().take(b.made.len() - 5).map(|l| l.amount).sum();
            println!(
                "{} serv {} tax {} arr {} vol {:>6.1} val {:>6.1} | goods {:>4.1} {} | C I G X M S {}",
                id.0,
                world.countries[id].services,
                world.countries[id].tax,
                world.countries[id].arrears.0 * 1000 / e.first.gdp,
                e.now.volume as f64 * 100.0 / e.first.gdp as f64,
                e.now.value as f64 * 100.0 / e.first.gdp as f64,
                part(goods),
                sectors.join(" "),
                spent.join(" ")
            );
        }
        let s = world.strategy.as_ref().expect("strategy");
        println!("prices {:?}", s.industry.prices.map(|p| p / 100));
    };
    print(&world, 0);
    println!("opening shares, tenths of a percent, against the published ones");
    for (id, e) in &world.strategy.as_ref().expect("strategy").economy.nations {
        let p = econ_profile(id);
        let whole: i64 = p.made[0] + p.made[1] + p.made[3];
        let got = world.econ_shares(id);
        let want = [p.made[0], p.made[1], p.made[3]].map(|v| v * 1000 / whole);
        println!(
            "{} {got:?} {want:?} sum {}",
            id.0,
            world.econ_books(id).total - e.first.gdp
        );
    }
    for year in 1..=years {
        for _ in 0..73 {
            world
                .advance(&content, DaySpan::new(5))
                .expect("a valid day");
        }
        if year <= 2 || year % 5 == 0 {
            print(&world, year);
        }
    }
    println!("yearly growth, tenths of a percent");
    for (id, e) in &world.strategy.as_ref().expect("strategy").economy.nations {
        let mut last = e.first.gdp;
        let row: Vec<String> = e
            .years
            .iter()
            .map(|y| {
                let g = (y.volume - last) * 1000 / last;
                last = y.volume;
                format!("{g:>4}")
            })
            .collect();
        println!("{} {}", id.0, row.join(""));
    }
}
