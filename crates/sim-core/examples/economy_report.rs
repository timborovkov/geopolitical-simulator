//! Balance figures of an unattended world, one line a year.
//!
//! `cargo run --release -p sim-core --example economy_report -- PLAYER SEED YEARS`
use sim_core::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = |i: usize, other: &str| args.get(i).cloned().unwrap_or(other.into());
    let player = text(0, "GBR");
    let seed: u64 = text(1, "2000").parse().expect("seed");
    let years: u32 = text(2, "10").parse().expect("years");
    let content = Content::grand_strategy_bundled().expect("bundled pack");
    let mut world = World::new(&content, CountryId(player.clone()), seed).expect("campaign");
    let economy = |w: &World| w.strategy.as_ref().expect("strategy").economy.clone();
    let real = |e: &EcoState| -> i64 { e.lands.values().map(|l| l.flows.real).sum() };
    world.advance(&content, DaySpan::new(7)).expect("a week");
    let first = economy(&world);
    println!(
        "# {player} seed {seed}: real output of the world and of each power in % of January 2000,"
    );
    println!("# foreign trade in % of output, wars, world prices by group");
    let clock = std::time::Instant::now();
    for year in 1..=years {
        for _ in 0..73 {
            world
                .advance(&content, DaySpan::new(5))
                .expect("a valid day");
        }
        let e = economy(&world);
        let s = world.strategy.as_ref().expect("strategy");
        let trade: i64 = e
            .lands
            .values()
            .map(|l| l.exports.iter().sum::<i64>())
            .sum();
        println!(
            "{year:>2}: {:>6.1} trade {:>4.1} wars {:>2} prices {:?}",
            real(&e) as f64 * 100.0 / real(&first) as f64,
            trade as f64 * 100.0 / real(&e) as f64,
            s.wars.len() + s.concluded.len(),
            s.industry.prices.map(|p| p / 100),
        );
        let powers: Vec<String> = (world.countries.keys())
            .map(|id| {
                let share = |e: &EcoState| e.lands[&id.0].flows.real;
                format!("{} {}", id.0, share(&e) * 100 / share(&first).max(1))
            })
            .collect();
        println!("    {}", powers.join(", "));
    }
    println!(
        "{:.2} ms a day",
        clock.elapsed().as_secs_f64() * 1000.0 / f64::from(years * 365)
    );
}
