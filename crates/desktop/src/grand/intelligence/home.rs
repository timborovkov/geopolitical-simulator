//! Threats at home: watchfulness, signs, investigations, sweeps and prisoners.
use super::*;

pub(super) fn show(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
) -> Option<Outcome> {
    let me = &world.player;
    let e = &state.statecraft.espionage;
    let mut outcome = None;
    for d in &e.dilemmas {
        theme::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(icon_text(dilemma_icon(&d.kind), 20.0, WARN));
                ui.add(
                    egui::Label::new(RichText::new(d.title()).font(bold(15.0)).color(PARCHMENT))
                        .wrap(),
                );
            });
            outcome = dilemma_terms(ui, content, world, d).or(outcome.take());
        });
    }
    caption(ui, "Counter-intelligence at home");
    let watch = world.counter_intelligence(me);
    let levels = [
        ("None", "eye"),
        ("Light", "ear"),
        ("Alert", "shield"),
        ("Severe", "fingerprint"),
    ];
    outcome = order_choice(
        ui,
        content,
        world,
        levels
            .into_iter()
            .enumerate()
            .map(|(i, (label, name))| {
                let level = i as i32;
                (
                    craft(StatecraftOrder::SetCounterIntelligence { level }),
                    label,
                    name,
                    level == watch,
                )
            })
            .collect(),
    )
    .or(outcome);

    theme::section(ui, "Signs of foreign work");
    let threats = world.home_threats(me);
    if threats.is_empty() {
        empty(
            ui,
            "eye",
            "No signs of foreign agents. A skilled network could still be hidden.",
        );
    }
    for t in threats {
        let color = [MUTED, WARN, BAD][(t.signs - 1).clamp(0, 2) as usize];
        ui.horizontal(|ui| {
            theme::flag(ui, &t.suspect.0, 18.0);
            ui.label(
                RichText::new(name_of(content, &t.suspect.0))
                    .font(bold(14.0))
                    .color(PARCHMENT),
            );
            ui.label(RichText::new(t.word()).font(body(13.5)).color(color));
        });
    }
    note(
        ui,
        "Signs can mislead. They grow clearer with better spy hunters.",
    );
    let s = world.service(me)?;
    if let Some(day) = s.inquiry {
        bullet(
            ui,
            "search",
            INFO,
            &format!("An investigation reports on {}.", short_date(day)),
        );
    }
    let actions = [
        (
            IntelligenceOrder::Investigate,
            "Look for a traitor",
            "search",
        ),
        (IntelligenceOrder::Sweep, "Sweep the country", "siren"),
    ];
    grid(ui, &actions, action_columns(ui), |ui, (o, label, icon)| {
        outcome =
            order_button(ui, content, world, intel(o.clone()), label, icon).or(outcome.take());
    });

    theme::section(ui, "Put a guard on something");
    for p in world.odd_questions(me) {
        bullet(
            ui,
            "eye",
            WARN,
            &format!(
                "A foreign service may be interested in this: {}.",
                p.label().to_lowercase()
            ),
        );
    }
    let mut guards: Vec<(IntelligenceOrder, &str, &str)> = Programme::ALL
        .iter()
        .filter(|p| s.protected != Some(**p))
        .map(|p| {
            (
                IntelligenceOrder::Protect {
                    programme: Some(*p),
                },
                p.label(),
                match p {
                    Programme::Laboratories => "flask",
                    Programme::Forces => "shield",
                    Programme::Cabinet => "bank",
                    Programme::Politics => "newspaper",
                },
            )
        })
        .collect();
    if let Some(p) = s.protected {
        bullet(
            ui,
            "lock",
            GOOD,
            &format!("{}: {}.", p.label(), p.text().to_lowercase()),
        );
        guards.push((
            IntelligenceOrder::Protect { programme: None },
            "Send the guards home",
            "house",
        ));
    }
    grid(ui, &guards, action_columns(ui), |ui, (o, label, icon)| {
        outcome =
            order_button(ui, content, world, intel(o.clone()), label, icon).or(outcome.take());
    });

    theme::section(ui, "Prisoners");
    let prisoners: Vec<&Officer> = e
        .officers
        .iter()
        .filter(|o| o.held_by.as_ref() == Some(me))
        .collect();
    let ours: Vec<&Officer> = e
        .officers
        .iter()
        .filter(|o| &o.owner == me && o.held_by.is_some())
        .collect();
    if prisoners.is_empty() && ours.is_empty() {
        empty(ui, "lock", "Nobody is held here, and none of ours abroad.");
    }
    for o in ours {
        let Some(holder) = &o.held_by else { continue };
        theme::card(ui, |ui| {
            heading(ui, content, holder);
            note(ui, format!("Holds {}, skill {}.", o.name, o.skill));
            for t in prisoners.iter().filter(|t| &t.owner == holder) {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    intel(IntelligenceOrder::SwapOfficers {
                        ours: o.id,
                        theirs: t.id,
                    }),
                    &format!("Exchange for {}", t.name),
                    "swap",
                )
                .or(outcome.take());
            }
            outcome = order_button(
                ui,
                content,
                world,
                intel(IntelligenceOrder::BuyBack { officer: o.id }),
                "Pay for a release",
                "coins",
            )
            .or(outcome.take());
        });
    }
    for o in prisoners {
        theme::card(ui, |ui| {
            heading(ui, content, &o.owner);
            note(ui, format!("You hold {}, skill {}.", o.name, o.skill));
            for (order, label, icon) in [
                (
                    IntelligenceOrder::TurnOfficer { officer: o.id },
                    "Try to turn the officer",
                    "swap",
                ),
                (
                    IntelligenceOrder::ReleaseOfficer { officer: o.id },
                    "Send the officer home",
                    "dove",
                ),
            ] {
                outcome =
                    order_button(ui, content, world, intel(order), label, icon).or(outcome.take());
            }
        });
    }
    outcome
}
