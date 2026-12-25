//! Prints the people of a country as a campaign runs, with the size and speed of the layer.
//! `cargo run --release -p sim-core --example population_report -- GBR 10 [CODE ...]`
use sim_core::*;
use std::time::Instant;

fn millions(v: i64) -> String {
    format!("{}.{:02}m", v / 1_000_000, v % 1_000_000 / 10_000)
}
fn show(world: &World, code: &str) {
    let s = world.population_of(code);
    let ages = |r: std::ops::Range<usize>| s.ages[r].iter().sum::<i64>() * 1000 / s.people.max(1);
    let work: Vec<String> = PopJob::ALL
        .iter()
        .zip(s.work)
        .map(|(j, n)| format!("{} {}", j.label(), n * 1000 / s.labour().max(1)))
        .collect();
    let yearly = |v: i64| v * 10_000 / s.people.max(1);
    if let Some(c) = world.countries.get(&CountryId(code.into())) {
        print!("[food {} approval {}] ", c.report.food_coverage, c.approval);
    }
    let pension = world.pension_year(code);
    let book = world
        .strategy
        .as_ref()
        .and_then(|s| s.population.countries.get(code));
    if let Some(b) = book {
        print!(
            "[pensions in {} out {} gap {} fund {}; guard {}; papers {:?}] ",
            pension.paid_in,
            pension.paid_out,
            pension.gap,
            b.pension.fund,
            b.borders.quality,
            s.papers
        );
    }
    if let Some(b) = book {
        let top = |list: &std::collections::BTreeMap<String, i64>| {
            let mut rows: Vec<_> = list.iter().map(|(c, n)| (*n, c.clone())).collect();
            rows.sort_by(|a, b| b.cmp(a));
            rows.truncate(6);
            rows
        };
        println!("from {:?} to {:?}", top(&b.came_from), top(&b.went_to));
    }
    println!(
        "{code} {} | under 15 {} older {} | towns {} schooling {} living {} hopes {} radical {} loyal {} | births {} deaths {} abroad {} moved {} per 10,000 | {}",
        millions(s.people),
        ages(0..3),
        ages(13..17),
        s.towns,
        s.schooling,
        s.living,
        s.hopes,
        s.radical,
        s.loyal,
        yearly(s.flows.births),
        yearly(s.flows.deaths),
        yearly(s.flows.arrived - s.flows.departed),
        yearly(s.flows.came),
        work.join(", ")
    );
}
fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let player = args.first().map_or("GBR", String::as_str);
    let years: u32 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(5);
    let codes: Vec<&str> = args.iter().skip(2).map(String::as_str).collect();
    let content = Content::grand_strategy_bundled()?;
    let mut world = World::new(&content, CountryId(player.into()), 7)?;
    let state = world.strategy.as_ref().ok_or("No grand strategy")?;
    let pops: usize = state
        .population
        .provinces
        .values()
        .map(|p| p.communities.len())
        .sum();
    println!(
        "{} provinces, {pops} communities, {} KB saved, whole save {} KB",
        state.population.provinces.len(),
        serde_json::to_vec(&state.population)
            .map_err(|e| e.to_string())?
            .len()
            / 1000,
        serde_json::to_vec(&world).map_err(|e| e.to_string())?.len() / 1000,
    );
    if args.iter().any(|a| a.contains('.')) {
        for id in codes.iter().filter(|c| c.contains('.')) {
            let p = state.province_people(id).ok_or("Unknown province")?;
            println!("{id} {} towns {}", millions(p.count()), p.towns);
            for c in &p.communities {
                println!(
                    "  {} {:?} {} living {} work {:?}",
                    c.people.name(),
                    c.papers,
                    c.count(),
                    c.living,
                    c.work
                );
            }
        }
    }
    let codes: Vec<&str> = codes.into_iter().filter(|c| !c.contains('.')).collect();
    for year in 0..=years {
        println!("Year {}", 2000 + year);
        for c in &codes {
            show(&world, c);
            let id = CountryId((*c).into());
            if year == years && world.countries.contains_key(&id) {
                for kind in [SocialGroup::Farmers, SocialGroup::Workers] {
                    println!(
                        "    {kind:?}: {:?}",
                        world.living_reasons(&content, &id, kind)
                    );
                }
            }
        }
        if year < years {
            let start = Instant::now();
            let mut months = std::time::Duration::ZERO;
            for _ in 0..365 {
                let day = Instant::now();
                world.advance(&content, DaySpan::new(1))?;
                if world.day.units().is_multiple_of(30) {
                    if year == 0 {
                        for c in codes.iter().take(3) {
                            let id = CountryId((*c).into());
                            let Some(country) = world.countries.get(&id) else {
                                continue;
                            };
                            let p = world.population_of(c);
                            let net = p.flows.arrived - p.flows.departed;
                            print!(
                                " {c} food {} living {} came {} left {} net {};",
                                country.report.food_coverage,
                                p.living,
                                p.flows.arrived,
                                p.flows.departed,
                                net * 100_000 / p.people.max(1)
                            );
                        }
                        println!();
                    }
                    months += day.elapsed();
                }
            }
            println!(
                "  {} ms, of which {} ms on the twelve days on which a month ends",
                start.elapsed().as_millis(),
                months.as_millis()
            );
        }
    }
    let total: i64 = world
        .strategy
        .iter()
        .flat_map(|s| s.population.provinces.values())
        .map(ProvincePeople::count)
        .sum();
    for w in world.strategy.iter().flat_map(|s| &s.population.waves) {
        println!(
            "Wave of {} from {} to {}: {}",
            w.people.name(),
            w.from,
            w.to,
            w.moved
        );
    }
    println!("World {}", millions(total));
    Ok(())
}
