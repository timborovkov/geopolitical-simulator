//! Lists the countries that change their system of rule while nobody plays.
//!
//! `cargo run --release -p sim-core --example regime_watch -- YEARS IDLE_COUNTRY SEED [SEED ...]`
use sim_core::*;
use std::collections::BTreeMap;

fn watch(years: u32, idle: &str, seed: u64) -> String {
    let content = Content::grand_strategy_bundled().expect("bundled pack");
    let me = CountryId(idle.into());
    let mut world = World::new(&content, me.clone(), seed).expect("campaign");
    // The system of rule and whether the head of state wears a crown.
    let systems = |world: &World| -> BTreeMap<CountryId, String> {
        let politics = &world.strategy.as_ref().expect("strategy").politics;
        politics
            .countries
            .iter()
            .map(|(id, p)| {
                let crown = world.basic_law(id).is_some_and(BasicLaw::crowned);
                let crown = if crown { " with a crown" } else { "" };
                (id.clone(), format!("{:?}{crown}", p.regime))
            })
            .collect()
    };
    let first = systems(&world);
    let mut now = first.clone();
    let mut lines = vec![];
    let mut plans: BTreeMap<CountryId, Overhaul> = BTreeMap::new();
    let mut causes: BTreeMap<CountryId, TransitionCause> = BTreeMap::new();
    for month in 1..=years * 12 {
        world
            .advance(&content, DaySpan::new(30))
            .expect("a valid month");
        let next = systems(&world);
        let year = 2000 + month * 30 / 365;
        for id in next.keys() {
            if let Some(t) = &world.politics_of(id).expect("politics").transition {
                causes.insert(id.clone(), t.cause);
            }
            let plan = world.basic_law(id).and_then(|b| b.overhaul.as_ref());
            let old = match plan {
                Some(p) => plans.insert(id.clone(), p.aim),
                None => plans.remove(id),
            };
            if old != plan.map(|p| p.aim) {
                let word = if plan.is_some() {
                    "prepares"
                } else {
                    "ends its plan for"
                };
                let aim = plan.map(|p| p.aim).or(old).expect("a plan");
                lines.push(format!("     {year} {} {word} {aim:?}", id.0));
            }
        }
        for (id, system) in &next {
            if now.get(id) != Some(system) {
                let p = world.politics_of(id).expect("politics");
                lines.push(format!(
                    "  {year}.{:02} {} {} -> {system} {:?}; legitimacy {}, unrest {}",
                    month * 30 % 365 / 31 + 1,
                    id.0,
                    now.get(id).map_or("new", String::as_str),
                    causes.get(id),
                    p.legitimacy,
                    p.unrest
                ));
            }
        }
        now = next;
    }
    let moved: Vec<&str> = first
        .iter()
        .filter(|(id, s)| now.get(id) != Some(s))
        .map(|(id, _)| id.0.as_str())
        .collect();
    let elected = |list: &BTreeMap<CountryId, String>| {
        list.values()
            .filter(|s| {
                ["Parliamentary", "Presidential", "SemiPresidential"]
                    .iter()
                    .any(|r| s.starts_with(r))
            })
            .count()
    };
    format!(
        "seed {seed}: {} changes in {} countries' politics; {} differ at the end {moved:?}; elected {} -> {}\n{}",
        lines.iter().filter(|l| l.contains("->")).count(),
        first.len(),
        moved.len(),
        elected(&first),
        elected(&now),
        lines.join("\n")
    )
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [years, idle, seeds @ ..] = args.as_slice() else {
        panic!("YEARS IDLE_COUNTRY SEED...");
    };
    let years = years.parse().expect("years");
    std::thread::scope(|s| {
        let runs: Vec<_> = seeds
            .iter()
            .map(|seed| s.spawn(move || watch(years, idle, seed.parse().expect("seed"))))
            .collect();
        for run in runs {
            println!("{}", run.join().expect("a finished run"));
        }
    });
}
