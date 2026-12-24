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
    let opening: i64 = content.countries.iter().map(|c| c.gdp.units()).sum();
    let market = |w: &World| w.strategy.as_ref().expect("strategy").industry.clone();
    let (mut low, mut high) = ([i32::MAX; GOODS], [0; GOODS]);
    println!(
        "# home: basket (min..max) jobless% (min..max) pay (min..max) confidence (min..max) levels sites strikes tools staff"
    );
    println!(
        "# {player} seed {seed}: gdp% trade% profit% short% (worst) jobless% cash% (min..max) approval (min..max) wars prices"
    );
    let mut months: Vec<Vec<(i32, i64)>> = vec![vec![]; content.countries.len()];
    let clock = std::time::Instant::now();
    for year in 1..=years {
        for step in 0..73 {
            world
                .advance(&content, DaySpan::new(5))
                .expect("a valid day");
            if step % 6 == 0 {
                for (row, id) in months.iter_mut().zip(world.countries.keys()) {
                    let made = world
                        .national_industry(id)
                        .expect("industry")
                        .made
                        .iter()
                        .sum();
                    row.push((world.home_market(id).expect("home").confidence, made));
                }
            }
            let s = world.strategy.as_ref().expect("strategy");
            for k in 0..GOODS {
                low[k] = low[k].min(s.industry.prices[k] / 100);
                high[k] = high[k].max(s.industry.prices[k] / 100);
            }
        }
        let m = market(&world);
        let s = world.strategy.as_ref().expect("strategy");
        let output: i64 = world
            .countries
            .values()
            .map(|c| c.report.output.0 * 365)
            .sum();
        let mut profit = 0;
        let mut trade = 0;
        let (mut short, mut worst, mut wanted) = (0, 1000, 0);
        for (id, n) in &m.nations {
            profit += world
                .industry_books(&content, id)
                .profit
                .iter()
                .sum::<i64>();
            for k in 0..GOODS {
                trade += n.imported[k] * i64::from(m.prices[k]) / 10_000;
                if n.need[k] > 0 {
                    wanted += 1;
                    short += i32::from(n.supply[k] < 940);
                    worst = worst.min(n.supply[k]);
                }
            }
        }
        let (mut work, mut idle) = (0u64, 0u64);
        for c in world.countries.values() {
            for h in &c.households {
                work += h.working_age.0;
                idle += h.working_age.0 - h.employed.0;
            }
        }
        let cash: Vec<i64> = world
            .countries
            .iter()
            .filter(|(id, _)| **id != world.player)
            .map(|(id, c)| {
                c.available_cash().0 * 1000 / content.country(id).expect("country").gdp.units()
            })
            .collect();
        let mood: Vec<i32> = world.countries.values().map(|c| c.approval).collect();
        homes(&world, year);
        println!(
            "{year:>2}: {:>6.1} {:>5.1} {:>5.1} {:>4.1} ({:>3}) {:>4.1} {:>5.1} ({:.1}..{:.1}) {:>2} ({}..{}) {:>2} {:?}",
            output as f64 * 100.0 / opening as f64,
            trade as f64 * 100.0 / opening as f64,
            profit as f64 * 100.0 / opening as f64,
            f64::from(short) * 100.0 / f64::from(wanted),
            worst / 10,
            idle as f64 * 100.0 / work.max(1) as f64,
            cash.iter().sum::<i64>() as f64 / 10.0 / cash.len() as f64,
            *cash.iter().min().expect("powers") as f64 / 10.0,
            *cash.iter().max().expect("powers") as f64 / 10.0,
            mood.iter().sum::<i32>() / mood.len() as i32,
            mood.iter().min().expect("powers"),
            mood.iter().max().expect("powers"),
            s.wars.len() + s.concluded.len(),
            m.prices.map(|p| p / 100),
        );
    }
    println!(
        "low {low:?} high {high:?}; {:.2} ms a day",
        clock.elapsed().as_secs_f64() * 1000.0 / f64::from(years * 365)
    );
    cycles(&world, &months);
}
/// Booms and slumps of each power: turns of investor mood, and the worst and best twelve
/// months of industrial output.
fn cycles(world: &World, months: &[Vec<(i32, i64)>]) {
    for (row, id) in months.iter().zip(world.countries.keys()) {
        let (mut turns, mut high) = (0, true);
        for (mood, _) in row {
            if (high && *mood <= 42) || (!high && *mood >= 54) {
                high = !high;
                turns += 1;
            }
        }
        let growth: Vec<i64> = row
            .windows(13)
            .map(|w| (w[12].1 - w[0].1) * 1000 / w[0].1.max(1))
            .collect();
        let falling = growth.iter().filter(|g| **g < 0).count();
        println!(
            "    {} turns {turns}, year on year {}..{} per mille, falling {}% of months",
            id.0,
            growth.iter().min().unwrap_or(&0),
            growth.iter().max().unwrap_or(&0),
            falling * 100 / growth.len().max(1),
        );
    }
}
/// The home markets of the same world, one more line a year.
fn homes(world: &World, year: u32) {
    let ids: Vec<CountryId> = world.countries.keys().cloned().collect();
    let spread = |f: &dyn Fn(&CountryId) -> i32| {
        let rows: Vec<i32> = ids.iter().map(f).collect();
        let mean = rows.iter().sum::<i32>() / rows.len() as i32;
        let (least, most) = (
            rows.iter().min().expect("one"),
            rows.iter().max().expect("one"),
        );
        format!("{mean} ({least}..{most})")
    };
    let home = |id: &CountryId| world.home_market(id).expect("home market");
    let levels: i32 = ids
        .iter()
        .map(|id| {
            world
                .national_industry(id)
                .expect("industry")
                .levels
                .iter()
                .sum::<i32>()
        })
        .sum();
    let sites: usize = ids.iter().map(|id| home(id).sites.len()).sum();
    let strikes = ids.iter().filter(|id| home(id).strike.is_some()).count();
    let plain = HomePolicy::default();
    let tools: usize = ids
        .iter()
        .map(|id| home(id).policy.iter().filter(|p| **p != plain).count())
        .sum();
    let staff: i32 = ids
        .iter()
        .map(|id| home(id).staff.iter().sum::<i32>() / 14)
        .sum();
    println!(
        "    {year:>2} home: {} | {} | {} | {} | {levels} {sites} {strikes} {tools} {}",
        spread(&|id| world.home_price_index(id) / 100),
        spread(&|id| world.home_jobless(id) / 10),
        spread(&|id| world.home_wage_index(id) / 100),
        spread(&|id| home(id).confidence),
        staff / ids.len() as i32,
    );
}
