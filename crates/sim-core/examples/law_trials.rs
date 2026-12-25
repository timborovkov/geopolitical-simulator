//! Tries to pass one law, month after month, and reports what became of it.
//!
//! `cargo run --release -p sim-core --example law_trials -- COUNTRY YEARS SEED LAW...`
//! Laws are written as in saved games, for example `free_press`. Every law gets its own
//! campaign, in its own thread. With 0 years it prints what every group thinks on the
//! first day (in a deep crisis if the first law is `crisis`), and with `overhauls` as the law the outlook of every transformation. The
//! name of a transformation instead of a law, for example `crown_rule`, prepares it.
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
/// Prepare one transformation, take every step on offer and decide when it looks possible.
fn transform(player: &str, years: u32, seed: u64, aim: Overhaul) -> String {
    let content = Content::grand_strategy_bundled().expect("bundled pack");
    let me = CountryId(player.into());
    let mut world = World::new(&content, me.clone(), seed).expect("campaign");
    let mut log = vec![];
    let mut regime = world.politics_of(&me).expect("politics").regime.clone();
    let order = |world: &mut World, o: CharterOrder| {
        let action = StrategyAction::Charter(o);
        world.issue(&content, Action::Strategy { action }).is_ok()
    };
    for month in 0..years * 12 {
        let p = world.politics_of(&me).expect("politics");
        if p.regime != regime {
            regime = p.regime.clone();
            log.push(format!("{month}: now {regime:?}"));
        }
        let b = world.basic_law(&me).expect("basic law").clone();
        if month > 0 && b.overhaul.is_none() && world.overhaul_bar(&me, aim).is_err() {
            log.push(format!("{month}: done, freedom {}", b.freedom()));
            break;
        }
        match &b.overhaul {
            None => {
                if order(&mut world, CharterOrder::Prepare { aim }) {
                    log.push(format!("{month}: prepares"));
                }
            }
            Some(plan) if plan.launched.is_none() => {
                for step in OverhaulStep::ALL {
                    if order(&mut world, CharterOrder::TakeStep { step: *step }) {
                        log.push(format!("{month}: {}", step.label()));
                    }
                }
                for road in OverhaulRoad::ALL {
                    let odds = world.overhaul_chance(&me, aim, *road);
                    if odds >= 45 && order(&mut world, CharterOrder::Launch { road: *road }) {
                        log.push(format!("{month}: {} at {odds}%", road.label()));
                        break;
                    }
                }
            }
            Some(_) => {}
        }
        world
            .advance(&content, DaySpan::new(30))
            .expect("a valid month");
    }
    let b = world.basic_law(&me).expect("basic law");
    let p = world.politics_of(&me).expect("politics");
    log.push(format!(
        "end: {:?}, legitimacy {}, unrest {}, plan {:?}, chances {}/{}",
        p.regime,
        p.legitimacy,
        p.unrest,
        b.overhaul.as_ref().map(|o| o.groundwork),
        world.overhaul_chance(&me, aim, OverhaulRoad::Lawful),
        world.overhaul_chance(&me, aim, OverhaulRoad::Force),
    ));
    log.join("; ")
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
    let mut world = World::new(&content, me.clone(), seed).expect("campaign");
    if laws.first().is_some_and(|l| l == "crisis") {
        // The same questions in a country that has lost faith in its government.
        world.countries.get_mut(&me).expect("country").approval = 20;
        let politics = &mut world.strategy.as_mut().expect("strategy").politics;
        let p = politics.countries.get_mut(&me).expect("politics");
        (p.legitimacy, p.unrest) = (15, 70);
        p.groups.iter_mut().for_each(|g| g.mood = 25);
    }
    let b = world.basic_law(&me).expect("basic law");
    println!(
        "{player} culture {:?} capacity {:?}",
        b.culture.values, b.capacity
    );
    let sum = |r: &Reasons| r.iter().map(|(_, v)| v).sum::<i32>();
    for name in laws.iter().filter(|l| *l != "crisis") {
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
                // A transformation goes by its name in a saved game, for example `crown_rule`.
                let value = serde_json::Value::String(name.clone());
                if let Ok(aim) = serde_json::from_value::<Overhaul>(value.clone()) {
                    return (name, s.spawn(move || transform(player, years, seed, aim)));
                }
                let law: Statute = serde_json::from_value(value).expect("a law");
                (name, s.spawn(move || trial(player, years, seed, law)))
            })
            .collect();
        for (name, run) in runs {
            println!("{player} {name}: {}", run.join().expect("a finished trial"));
        }
    });
}
