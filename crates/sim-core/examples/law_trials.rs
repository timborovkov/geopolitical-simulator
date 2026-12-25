//! Tries to pass one law, month after month, and reports what became of it.
//!
//! `cargo run --release -p sim-core --example law_trials -- COUNTRY YEARS SEED LAW...`
//! Laws are written as in saved games, for example `free_press`. Every law gets its own
//! campaign, in its own thread. With 0 years it prints what every group thinks on the
//! first day, and with `overhauls` as the law the outlook of every transformation.
use sim_core::*;

fn trial(player: &str, years: u32, seed: u64, law: Statute) -> String {
    let content = Content::grand_strategy_bundled().expect("bundled pack");
    let me = CountryId(player.into());
    let mut world = World::new(&content, me.clone(), seed).expect("campaign");
    let action = StrategyAction::Politics(PoliticsOrder::Propose { law, decree: false });
    let mut refusals: std::collections::BTreeMap<String, u32> = Default::default();
    let mut tries = 0;
    for month in 0..years * 12 {
        if world.law_in_force(&me, law.category()) == law {
            return format!("passed after {month} months and {tries} bills");
        }
        match world.strategy_quote(&content, &me, &action) {
            Ok(_) => {
                let action = action.clone();
                if world.issue(&content, Action::Strategy { action }).is_ok() {
                    tries += 1;
                }
            }
            Err(e) => *refusals.entry(e).or_default() += 1,
        }
        world
            .advance(&content, DaySpan::new(30))
            .expect("a valid month");
    }
    let most = refusals.into_iter().max_by_key(|(_, n)| *n);
    format!(
        "not passed; {tries} bills; {}",
        most.map_or(String::new(), |(e, n)| format!("{n} times: {e}"))
    )
}
fn views(world: &World, me: &CountryId, law: Statute) {
    for l in world.law_leanings(me, law) {
        println!(
            "  {:20} strength {:2} {} lean {:2} {:?}",
            l.group.label(),
            l.clout,
            if l.governs { "governs" } else { "       " },
            l.lean,
            world.law_view(me, l.group, law)
        );
    }
}
fn opening(player: &str, seed: u64, laws: &[String]) {
    let content = Content::grand_strategy_bundled().expect("bundled pack");
    let me = CountryId(player.into());
    let world = World::new(&content, me.clone(), seed).expect("campaign");
    let b = world.basic_law(&me).expect("basic law");
    println!(
        "{player} culture {:?} capacity {:?}",
        b.culture.values, b.capacity
    );
    let sum = |r: &Reasons| r.iter().map(|(_, v)| v).sum::<i32>();
    for name in laws {
        if name == "overhauls" {
            for aim in Overhaul::ALL {
                if let Err(e) = world.overhaul_bar(&me, *aim) {
                    println!("{}: {e}", aim.label());
                    continue;
                }
                let o = world.overhaul_outlook(&content, &me, *aim);
                println!(
                    "{}: backing {} pace {} lawful {} force {}\n   {:?}\n   {:?}\n   {:?}",
                    aim.label(),
                    world.overhaul_backing(&me, *aim),
                    sum(&o.pace),
                    sum(&o.lawful),
                    sum(&o.force),
                    o.groups,
                    o.lawful,
                    o.force
                );
            }
        } else {
            let law = serde_json::from_value(serde_json::Value::String(name.clone()));
            println!("{player} {name}");
            views(&world, &me, law.expect("a law"));
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [player, years, seed, laws @ ..] = args.as_slice() else {
        panic!("COUNTRY YEARS SEED LAW...");
    };
    let (years, seed): (u32, u64) = (years.parse().expect("years"), seed.parse().expect("seed"));
    if years == 0 {
        opening(player, seed, laws);
        return;
    }
    std::thread::scope(|s| {
        let runs: Vec<_> = laws
            .iter()
            .map(|name| {
                let law: Statute =
                    serde_json::from_value(serde_json::Value::String(name.clone())).expect("a law");
                (name, s.spawn(move || trial(player, years, seed, law)))
            })
            .collect();
        for (name, run) in runs {
            println!("{player} {name}: {}", run.join().expect("a finished trial"));
        }
    });
}
