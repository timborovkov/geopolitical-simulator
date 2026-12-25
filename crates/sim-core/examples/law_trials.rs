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
/// Several aims joined by `+` are taken one after the other. Laws and articles in the same
/// list are reforms: the government tries them every month, and prepares the first aim
/// once all are in force or after eight years. With `crisis` the government also courts the
/// officers all along, and once the plan is 70 percent prepared trust collapses, after which
/// the country recovers by the ordinary rules. Patience runs out: after eight years a chance
/// of 30 percent is enough, after twelve one of 20, or of 10 for the hard government.
fn transform(player: &str, years: u32, seed: u64, aims: &[Step]) -> String {
    let content = Content::grand_strategy_bundled().expect("bundled pack");
    let me = CountryId(player.into());
    let mut world = World::new(&content, me.clone(), seed).expect("campaign");
    let mut log = vec![];
    let mut reforms: Vec<Step> = aims.to_vec();
    reforms.retain(|s| !matches!(s, Step::Aim(_)));
    let mut aims = aims.iter().filter_map(|s| match s {
        Step::Aim(aim) => Some(*aim),
        _ => None,
    });
    let mut aim = aims.next().expect("an aim");
    let mut regime = world.politics_of(&me).expect("politics").regime.clone();
    let order = |world: &mut World, o: CharterOrder| {
        let action = StrategyAction::Charter(o);
        world.issue(&content, Action::Strategy { action }).is_ok()
    };
    let hard = reforms.iter().any(|s| matches!(s, Step::Crisis));
    for month in 0..years * 12 {
        if hard {
            let group = GroupKind::Security;
            for o in [
                PoliticsOrder::Include { group },
                PoliticsOrder::Court { group },
            ] {
                let action = StrategyAction::Politics(o);
                let _ = world.issue(&content, Action::Strategy { action });
            }
        }
        let p = world.politics_of(&me).expect("politics");
        if p.regime != regime {
            regime = p.regime.clone();
            log.push(format!("{month}: now {regime:?}"));
        }
        reforms.retain(|step| {
            let action = match step {
                Step::Law(law) if world.law_in_force(&me, law.category()) == *law => {
                    log.push(format!("{month}: {}", law.label()));
                    return false;
                }
                Step::Article(to) if world.provision(&me, to.article()) == *to => {
                    log.push(format!("{month}: {}", to.label()));
                    return false;
                }
                Step::Law(law) => vec![StrategyAction::Politics(PoliticsOrder::Propose {
                    law: *law,
                    decree: false,
                })],
                Step::Article(to) => [AmendRoute::Regular, AmendRoute::Decree]
                    .iter()
                    .map(|route| {
                        StrategyAction::Charter(CharterOrder::Amend {
                            to: *to,
                            route: *route,
                        })
                    })
                    .collect(),
                Step::Crisis
                    if world
                        .basic_law(&me)
                        .and_then(|b| b.overhaul.as_ref())
                        .is_some_and(|o| o.groundwork >= 700) =>
                {
                    crisis(&mut world, &me);
                    let why = world.overhaul_odds(&me, aim, OverhaulRoad::Force);
                    log.push(format!("{month}: crisis, by force {why:?}"));
                    return false;
                }
                Step::Crisis | Step::Aim(_) => vec![],
            };
            for action in action {
                let _ = world.issue(&content, Action::Strategy { action });
            }
            true
        });
        let b = world.basic_law(&me).expect("basic law").clone();
        if month > 0 && b.overhaul.is_none() && world.overhaul_bar(&me, aim).is_err() {
            log.push(format!("{month}: done, freedom {}", b.freedom()));
            match aims.next() {
                Some(next) => aim = next,
                None => break,
            }
        }
        match &b.overhaul {
            None => {
                if (reforms.iter().all(|s| matches!(s, Step::Crisis)) || month >= 96)
                    && order(&mut world, CharterOrder::Prepare { aim })
                {
                    log.push(format!("{month}: prepares"));
                }
            }
            Some(plan) if plan.launched.is_none() => {
                for step in OverhaulStep::ALL {
                    if order(&mut world, CharterOrder::TakeStep { step: *step }) {
                        log.push(format!("{month}: {}", step.label()));
                    }
                }
                let enough = match month {
                    0..96 => 45,
                    96..144 => 30,
                    _ if hard => 10,
                    _ => 20,
                };
                for road in OverhaulRoad::ALL {
                    let odds = world.overhaul_chance(&me, aim, *road);
                    if odds >= enough && order(&mut world, CharterOrder::Launch { road: *road }) {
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
    for road in OverhaulRoad::ALL {
        let why = world.overhaul_odds(&me, aim, *road);
        log.push(format!("\n   {}: {why:?}", road.label()));
    }
    log.push(format!(
        "\n   courts {}, approval {}, backing {}, pace {:?}",
        b.capacity.courts,
        world.countries[&me].approval,
        world.overhaul_backing(&me, aim),
        world.overhaul_pace(&me, aim),
    ));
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
/// One entry of a path: a transformation, a law or an article.
#[derive(Clone, Copy)]
enum Step {
    Aim(Overhaul),
    Law(Statute),
    Article(Provision),
    Crisis,
}
fn crisis(world: &mut World, me: &CountryId) {
    world.countries.get_mut(me).expect("country").approval = 20;
    let politics = &mut world.strategy.as_mut().expect("strategy").politics;
    let p = politics.countries.get_mut(me).expect("politics");
    (p.legitimacy, p.unrest) = (15, 70);
    for g in &mut p.groups {
        if g.kind != GroupKind::Security {
            g.mood = 25;
        }
    }
}
fn step(name: &str) -> Option<Step> {
    if name == "crisis" {
        return Some(Step::Crisis);
    }
    let value = serde_json::Value::String(name.into());
    serde_json::from_value(value.clone())
        .map(Step::Aim)
        .or_else(|_| serde_json::from_value(value.clone()).map(Step::Law))
        .or_else(|_| serde_json::from_value(value).map(Step::Article))
        .ok()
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
        crisis(&mut world, &me);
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
                let steps: Vec<Step> = name
                    .split('+')
                    .map(|n| step(n).unwrap_or_else(|| panic!("unknown: {n}")))
                    .collect();
                let law = match steps[..] {
                    [Step::Law(law)] => law,
                    _ => {
                        return (
                            name,
                            s.spawn(move || transform(player, years, seed, &steps)),
                        );
                    }
                };
                (name, s.spawn(move || trial(player, years, seed, law)))
            })
            .collect();
        for (name, run) in runs {
            println!("{player} {name}: {}", run.join().expect("a finished trial"));
        }
    });
}
