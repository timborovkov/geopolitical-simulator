//! Prints how movements for self-rule fare in an unattended campaign.
//! `cargo run --release -p sim-core --example movement_report -- GBR 2000 30`
use sim_core::*;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let player = CountryId(args.first().map_or("GBR", String::as_str).into());
    let number = |i: usize, or: u64| args.get(i).and_then(|v| v.parse().ok()).unwrap_or(or);
    let (seed, years) = (number(1, 2000), number(2, 30));
    let content = Content::grand_strategy_world()?;
    let mut world = World::new(&content, player, seed)?;
    let show = |world: &World| {
        let state = world.strategy.as_ref().expect("grand strategy");
        for m in &state.independence.movements {
            println!(
                "  {} {:<18} {:<14} support {:>3} organised {:>3} strength {:>3} wrongs {:>3} {} | {} | {}",
                m.country.0,
                m.people.id(),
                m.aim.label(),
                world.self_rule_support(m),
                m.organisation,
                world.self_rule_strength(m),
                m.memory,
                m.language.label(),
                world.self_rule_status(m).label(),
                m.policy.label(),
            );
        }
    };
    println!("Opening");
    show(&world);
    for year in 1..=years {
        for _ in 0..73 {
            world.advance(&content, DaySpan::new(5))?;
        }
        let list = &world.strategy.as_ref().expect("grand strategy");
        eprintln!(
            "year {year}: {} movements, {} records",
            list.independence.movements.len(),
            list.independence.records.len()
        );
    }
    println!("After {years} years");
    show(&world);
    let rebels = &world.strategy.as_ref().expect("grand strategy").rebels;
    println!("Uprisings that are over");
    for r in &rebels.records {
        println!(
            "  {}-{} {} {} {}: {}",
            r.began.units() / 360,
            r.ended.units() / 360,
            r.country,
            r.home,
            r.cause.label(),
            r.ending.label()
        );
    }
    println!("Uprisings under way");
    for r in &rebels.risings {
        println!(
            "  {} {} {} {}: strength {}",
            r.country,
            r.home,
            r.cause.label(),
            r.stage.label(),
            r.strength
        );
    }
    println!("Votes and partings");
    let list = &world
        .strategy
        .as_ref()
        .expect("grand strategy")
        .independence;
    for m in &list.movements {
        if let Some(v) = &m.result {
            println!(
                "  {} {} vote in year {}: {}% yes, {}% turnout, agreed {}",
                m.country.0,
                m.people.id(),
                v.day.units() / 360,
                v.all.yes / 10,
                v.all.turnout / 10,
                v.agreed
            );
        }
        if let Some(p) = &m.parted {
            let year = p.day.units() / 360;
            println!(
                "  {} {} left in year {year}, agreed {}",
                m.country.0,
                m.people.id(),
                p.agreed
            );
        }
        if m.declared.is_some() || !m.friends.is_empty() {
            println!(
                "  {} {} declared {:?}, friends {:?}",
                m.country.0,
                m.people.id(),
                m.declared,
                m.friends.keys()
            );
        }
    }
    println!("Provinces on their own");
    for (id, f) in &rebels.free {
        println!("  {id} from {} in year {}", f.from.0, f.since.units() / 360);
    }
    println!("Records");
    for r in &world
        .strategy
        .as_ref()
        .expect("grand strategy")
        .independence
        .records
    {
        println!("  {} {} {}", r.day.units() / 365, r.country.0, r.text);
    }
    Ok(())
}
