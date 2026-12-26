//! The ladder between two governments and the order nobody wants to give.
use super::super::decisions::{banner, body_frame, modal, story};
use super::super::scenes::Scene;
use super::*;

fn open_key() -> egui::Id {
    egui::Id::new("nuclear-launch-screen")
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plan {
    strike: NuclearStrike,
    leg: NuclearLeg,
}
/// True while the launch screen covers everything else.
pub(crate) fn launch_open(ctx: &egui::Context, world: &World) -> bool {
    world.nuclear_nation(&world.player).prepared.is_some()
        && ctx
            .data(|d| d.get_temp::<bool>(open_key()))
            .unwrap_or(false)
}
fn step_color(step: NuclearStep) -> Color32 {
    match step {
        NuclearStep::Show => INFO,
        NuclearStep::Alert => WARN,
        _ => BAD,
    }
}
/// Seven rungs, lit as far as the two sides have climbed.
fn rungs(ui: &mut Ui, reached: Option<NuclearStep>) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
    let p = ui.painter();
    let color = reached.map_or(MUTED, step_color);
    p.rect_filled(rect, 1.0, color.gamma_multiply(0.12));
    glyph(
        p,
        Pos2::new(rect.left() + 18.0, rect.center().y),
        "radioactive",
        22.0,
        color,
    );
    let left = rect.left() + 38.0;
    line(
        p,
        Pos2::new(left, rect.top() + 12.0),
        Align2::LEFT_CENTER,
        &format!(
            "Nuclear standoff: {}",
            reached.map_or("none".to_owned(), |s| s.label().to_lowercase())
        ),
        bold(14.0),
        PARCHMENT,
        rect.width() - 46.0,
    );
    let w = (rect.width() - 46.0) / NuclearStep::ALL.len() as f32;
    for (i, step) in NuclearStep::ALL.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(left + w * i as f32, rect.bottom() - 14.0),
            Vec2::new(w - 3.0, 7.0),
        );
        p.rect_filled(
            cell,
            1.0,
            if reached.is_some_and(|r| r >= *step) {
                step_color(*step)
            } else {
                INK
            },
        );
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        for step in NuclearStep::ALL {
            ui.label(RichText::new(step.label()).font(bold(14.0)).color(
                if reached == Some(*step) {
                    step_color(*step)
                } else {
                    MUTED
                },
            ));
            if reached == Some(*step) {
                note(ui, step.about());
            }
        }
    });
}
/// The standoff with one government, for crisis and war cards. Quiet unless it matters.
pub(crate) fn standoff(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let n = world.nuclear_nation(me);
    let now = world.nuclear_standoff(me, other);
    if !n.armed() && now.is_none() {
        return None;
    }
    rungs(ui, now.map(|s| s.step));
    let next = match now {
        None => Some(NuclearStep::Show),
        Some(s) => NuclearStep::ALL.get(s.step as usize + 1).copied(),
    };
    let mut outcome = None;
    if n.armed()
        && let Some(step) = next.filter(|s| *s <= NuclearStep::Ultimatum)
    {
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(NuclearOrder::Threaten {
                target: other.clone(),
                step,
            }),
            step.label(),
            "radioactive",
            "A threat that is not believed has less effect the next time.",
        )
        .or(outcome);
    }
    if now.is_some() {
        outcome = order_button(
            ui,
            content,
            world,
            act(NuclearOrder::Defuse {
                target: other.clone(),
            }),
            "Stand down together",
            "dove",
        )
        .or(outcome);
    }
    outcome
}
/// Standoffs, bombers in the air and the preparation of a launch.
pub(super) fn danger(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    n: &NuclearNation,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    if let Some(p) = &n.prepared {
        theme::section(ui, "A launch is being prepared");
        note(
            ui,
            format!(
                "{} against {}. {}",
                p.strike.label(),
                name_of(content, &p.target.0),
                if p.ready <= world.day {
                    "Everything waits for your word.".into()
                } else {
                    format!("Ready on {}.", theme::long_date(p.ready))
                }
            ),
        );
        if material::text_button(ui, true, "Open the launch order", 14.0).clicked() {
            ui.data_mut(|d| d.insert_temp(open_key(), true));
        }
        outcome = order_button(
            ui,
            content,
            world,
            act(NuclearOrder::CancelLaunch),
            "Withdraw the order",
            "peace",
        )
        .or(outcome);
    }
    for f in world
        .nuclear_state()
        .into_iter()
        .flat_map(|s| &s.flights)
        .filter(|f| &f.by == me)
    {
        theme::section(ui, "Bombers in the air");
        note(
            ui,
            format!(
                "They reach {} on {}.",
                name_of(content, &f.target.0),
                theme::long_date(f.lands)
            ),
        );
        outcome = prime_order_button(
            ui,
            content,
            world,
            act(NuclearOrder::RecallBombers { flight: f.id }),
            "Call them back",
            "airplane",
        )
        .or(outcome);
    }
    for other in quarrels(world) {
        theme::section(ui, &name_of(content, &other.0));
        ui.push_id(&other.0, |ui| {
            outcome = standoff(ui, content, world, &other).or(outcome.take());
            if n.armed() && n.prepared.is_none() {
                outcome = prepare(ui, content, world, n, &other).or(outcome.take());
            }
        });
    }
    outcome
}
fn prepare(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    n: &NuclearNation,
    other: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let key = ui.id().with("plan");
    let legs: Vec<(NuclearLeg, &str)> = NuclearLeg::ALL
        .iter()
        .copied()
        .filter(|l| n.leg(*l).strength > 0)
        .map(|l| (l, l.label()))
        .collect();
    let first = legs.first()?.0;
    let mut plan = ui.data(|d| d.get_temp::<Plan>(key)).unwrap_or(Plan {
        strike: NuclearStrike::Demonstration,
        leg: first,
    });
    if !legs.iter().any(|(l, _)| *l == plan.leg) {
        plan.leg = first;
    }
    egui::CollapsingHeader::new(
        RichText::new("Use of nuclear weapons")
            .font(bold(13.5))
            .color(MUTED),
    )
    .id_salt("use")
    .show(ui, |ui| {
        tabs(
            ui,
            &mut plan.strike,
            &NuclearStrike::ALL
                .iter()
                .map(|s| (*s, s.label()))
                .collect::<Vec<_>>(),
        );
        tabs(ui, &mut plan.leg, &legs);
        ui.data_mut(|d| d.insert_temp(key, plan));
        let f = world.nuclear_forecast(content, me, other, plan.strike, plan.leg);
        forecast(ui, content, world, other, &f);
        confirm_order_button(
            ui,
            content,
            world,
            act(NuclearOrder::Prepare {
                target: other.clone(),
                strike: plan.strike,
                leg: plan.leg,
            }),
            "Prepare a launch",
            "radioactive",
            "Nothing is fired yet, but every government will see it.",
        )
    })
    .body_returned
    .flatten()
}
/// Both sides next to each other, without comfort.
fn forecast(ui: &mut Ui, content: &Content, world: &World, other: &CountryId, f: &NuclearForecast) {
    let me = &world.player;
    ui.columns(2, |cells| {
        for (ui, (code, ruin, dead, sure)) in cells.iter_mut().zip([
            (other, f.ruin_them, f.dead_them, true),
            (me, f.ruin_us, f.dead_us, false),
        ]) {
            ui.horizontal(|ui| {
                theme::flag(ui, &code.0, 16.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(name_of(content, &code.0))
                            .font(bold(14.5))
                            .color(PARCHMENT),
                    )
                    .truncate(),
                );
            });
            caption(
                ui,
                if sure {
                    "If it lands"
                } else {
                    "If they answer"
                },
            );
            theme::meter(ui, ruin as f32 / 100.0, BAD, &format!("Destroyed: {ruin}%"));
            note(
                ui,
                if dead == 0 {
                    "No dead".to_owned()
                } else {
                    format!("About {} dead", people(dead))
                },
            );
        }
    });
    let who = f.answered_by.as_ref().map(|c| name_of(content, &c.0));
    note(
        ui,
        match who {
            Some(c) => format!("Chance that {c} answers in kind: {}%.", f.answer),
            None => {
                "A nuclear reply is not expected, but every government will respond in other ways."
                    .into()
            }
        },
    );
    let refusal = f.refusal.score().clamp(2, 92);
    ui.label(
        RichText::new(format!("Chance that the order is refused: {refusal}%"))
            .font(body(13.5))
            .color(MUTED),
    )
    .on_hover_ui(|ui| {
        for (reason, v) in &f.refusal.reasons {
            note(ui, format!("{reason}: {}", theme::signed(i64::from(*v))));
        }
    });
    if !f.fallout.is_empty() {
        let names: Vec<String> = f
            .fallout
            .iter()
            .take(8)
            .map(|c| name_of(content, c))
            .collect();
        note(
            ui,
            format!("Radioactivity will drift over {}.", names.join(", ")),
        );
    }
    if f.winter > 0 {
        note(ui, "Harvests will fail far away from the war.");
    }
    if !f.against.is_empty() {
        caption(ui, "Friends who will turn on you");
        ui.horizontal_wrapped(|ui| {
            for c in &f.against {
                theme::flag(ui, &c.0, 16.0).on_hover_text(name_of(content, &c.0));
            }
        });
    }
    note(
        ui,
        if f.recallable {
            "Bombers can be called back until tomorrow."
        } else {
            "Missiles cannot be called back."
        },
    );
}
/// The last screen before the order. It asks twice, and offers the way back first.
pub(crate) fn launch_popup(
    ctx: &egui::Context,
    content: &Content,
    world: &World,
) -> Option<Outcome> {
    if !launch_open(ctx, world) {
        return None;
    }
    let n = world.nuclear_nation(&world.player);
    let p = n.prepared.as_ref()?;
    let close = || ctx.data_mut(|d| d.remove::<bool>(open_key()));
    modal(ctx, "nuclear-launch", |ui| {
        banner(
            ui,
            Scene::Storm,
            &format!(
                "{} against {}",
                p.strike.label(),
                name_of(content, &p.target.0)
            ),
            "The launch order",
        );
        body_frame(ui, |ui| {
            story(
                ui,
                "The people in the room are quiet. Most of those who will die if you say yes have never heard your name.",
            );
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() * 0.42).max(120.0))
                .show(ui, |ui| {
                    forecast(
                        ui,
                        content,
                        world,
                        &p.target,
                        &world.nuclear_forecast(content, &world.player, &p.target, p.strike, p.leg),
                    );
                });
            let mut outcome = prime_order_button(
                ui,
                content,
                world,
                act(NuclearOrder::CancelLaunch),
                "Withdraw the order",
                "peace",
            );
            outcome = confirm_order_button(
                ui,
                content,
                world,
                act(NuclearOrder::Launch),
                "Give the order",
                "radioactive",
                "This cannot be taken back. The world will remember who gave this order.",
            )
            .or(outcome);
            if let Err(reason) =
                world.strategy_quote(content, &world.player, &act(NuclearOrder::Launch))
            {
                note(ui, reason);
            }
            let escape = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            if material::text_button(ui, true, "Leave it for now", 14.0).clicked()
                || escape
                || outcome.is_some()
            {
                close();
            }
            outcome
        })
    })
}
