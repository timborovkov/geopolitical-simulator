//! Text views and orders for the grand-strategy layer.
use sim_core::*;

/// Handle a grand-strategy console command; `None` leaves the word to other handlers.
pub fn command(world: &mut World, content: &Content, line: &str) -> Option<Result<(), String>> {
    let line = line.trim();
    let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    Some(match word {
        "strategy" => overview(world, content),
        "rank" => rank(world, content),
        "quote" => parse(rest).and_then(|action| {
            let quote = world.strategy_quote(content, &world.player, &action)?;
            println!(
                "Influence {} · cash {}{}",
                quote.influence,
                money_text(quote.cash.0),
                quote.days.map_or(String::new(), |d| format!(" · {d} days"))
            );
            for line in &quote.lines {
                println!("  {line}");
            }
            if let Some(answer) = &quote.acceptance {
                for (label, value) in &answer.reasons {
                    println!("  {value:+} {label}");
                }
                println!(
                    "  = {:+}: {}",
                    answer.score(),
                    if answer.accepted() {
                        "accepted"
                    } else {
                        "refused"
                    }
                );
            }
            Ok(())
        }),
        "order" => {
            parse(rest).and_then(|action| super::issue(world, content, Action::Strategy { action }))
        }
        "cheat" => cheat(world, content, rest),
        _ => return None,
    })
}
/// The same lines the desktop's cheat console reads.
fn cheat(world: &mut World, content: &Content, line: &str) -> Result<(), String> {
    match world.read_cheat(content, line)? {
        CheatInput::Say(lines) => {
            for line in lines {
                println!("{line}");
            }
            Ok(())
        }
        CheatInput::Order(action) => super::issue(world, content, Action::Strategy { action }),
    }
}
fn parse(text: &str) -> Result<StrategyAction, String> {
    serde_json::from_str(text).map_err(|e| {
        format!(
            "Expected a strategy order such as {{\"assign_envoy\":{{\"target\":\"NOR\"}}}}: {e}"
        )
    })
}
fn rank(world: &World, content: &Content) -> Result<(), String> {
    if world.strategy.is_none() {
        return Err("This campaign has no grand-strategy layer".into());
    }
    for (place, s) in world.power_ranking(content).iter().enumerate() {
        println!(
            "{:>2}. {} {:>4} · economy {} · military {} · reach {} · prestige {} · society {}",
            place + 1,
            s.country.0,
            s.total(),
            s.economy,
            s.military,
            s.reach,
            s.prestige,
            s.society
        );
    }
    Ok(())
}
fn overview(world: &World, content: &Content) -> Result<(), String> {
    let (Some(state), Some(rules)) = (&world.strategy, &content.strategy) else {
        return Err("This campaign has no grand-strategy layer".into());
    };
    println!(
        "{} · tension {} · ambition {} ({} days held) · {}",
        date(world.day),
        state.tension,
        state.ambition.label(),
        state.ambition_days,
        state.difficulty.label()
    );
    for goal in world.ambition_goals(content, state.ambition) {
        println!(
            "  [{}] {}: {} / {}",
            if goal.met { "x" } else { " " },
            goal.label,
            goal.current,
            goal.target
        );
    }
    for (id, n) in &state.nations {
        let c = &world.countries[id];
        let gdp = content.country(id).map_or(1, |d| d.gdp.units().max(1));
        let spheres: Vec<_> = state.sphere_members(id).cloned().collect();
        let weight: i32 = spheres
            .iter()
            .filter_map(|m| rules.minor(m))
            .map(|m| m.weight)
            .sum();
        println!(
            "{} influence {} ({:+}/100 a day) · cash {}% GDP ({}% free) · arrears {}% · debt {}% · approval {} · force {}/{}/{} ready {} · prestige {} · income {} · focuses {} · allies {} trade {} · spheres {weight}: {}{}",
            id.0,
            n.influence / 100,
            world.influence_rate(content, id).0,
            c.accounts.treasury.0 * 100 / gdp,
            c.available_cash().0.max(0) * 100 / gdp,
            c.arrears.0 * 100 / gdp,
            c.debt.0 * 100 / gdp,
            c.approval,
            n.army,
            n.navy,
            n.air,
            n.readiness,
            n.prestige,
            money_text(world.strategy_income(content, id).0),
            n.completed.len(),
            state.partners(id, Pact::Alliance).len(),
            state.partners(id, Pact::Trade).len(),
            spheres.join(" "),
            n.overlord
                .as_ref()
                .map_or(String::new(), |o| format!(" · client of {}", o.0))
        );
    }
    if let (Some(plan), Some(n)) = (focus_plan(&world.player), state.nations.get(&world.player)) {
        println!("National plan: {}", plan.tree.motto);
        if let Some(a) = &n.agenda {
            println!(
                "  Under way: {} until {}",
                focus_title(content, &world.player, &a.id),
                date(a.ready)
            );
        }
        for (spirit, _) in world.focus_spirits(&world.player) {
            println!(
                "  Spirit: {} ({})",
                spirit.name,
                world
                    .focus_spirit_text(content, &world.player, spirit)
                    .join(", ")
            );
        }
        for (letter, pending) in world.focus_desk(&world.player) {
            println!("  Letter {}: {}. {}", pending.id, letter.title, letter.text);
            for (i, (answer, _)) in letter.answers.iter().enumerate() {
                println!("    {i}: {answer}");
            }
        }
        for f in &plan.focuses {
            if world.focus_status(content, &world.player, f.id) == FocusStatus::Open {
                let kind = if f.is_mission() { "Claim" } else { "Open" };
                println!("  {kind}: {} [{}]", f.name, f.id);
            }
        }
    }
    for w in &state.wars {
        println!(
            "War #{}: {} against {} since {} · score {} · goal {}",
            w.id,
            w.attacker.0,
            w.defender.0,
            date(w.started),
            w.score,
            w.goal.label()
        );
    }
    for w in &state.concluded {
        println!(
            "Past war: {} against {} · {} to {} · {}",
            w.attacker.0,
            w.defender.0,
            date(w.started),
            date(w.ended),
            w.outcome
        );
    }
    for d in &state.decisions {
        println!("Decision #{} · {} · by {}", d.id, d.event, date(d.expires));
        if let Some(card) = world.decision_card(content, d) {
            println!("  {}: {}", card.title, card.text);
            for o in &card.options {
                println!("  {}. {}: {}", o.index, o.label, o.summary());
            }
        }
    }
    for p in &state.proposals {
        println!(
            "Proposal #{} from {} · {:?} · by {}",
            p.id,
            p.from.0,
            p.kind,
            date(p.expires)
        );
    }
    println!(
        "Achievements: {}",
        state
            .achievements
            .iter()
            .map(|(a, d)| format!("{a} ({})", date(*d)))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}
