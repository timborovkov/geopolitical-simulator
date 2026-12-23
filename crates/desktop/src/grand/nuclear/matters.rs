//! Alarms, threats, inspectors, bargains and answers that wait on the player's desk.
use super::super::decisions::{banner, body_frame, later, modal, shelved, story};
use super::super::scenes::Scene;
use super::*;

fn next<'a>(ctx: &egui::Context, world: &'a World) -> Option<&'a NuclearMatter> {
    world
        .nuclear_state()?
        .matters
        .iter()
        .filter(|m| m.to == world.player && !shelved(ctx, world, m.id))
        .min_by_key(|m| (m.expires, m.id))
}
pub(crate) fn matter_waiting(ctx: &egui::Context, world: &World) -> bool {
    next(ctx, world).is_some()
}
pub(super) fn title(content: &Content, m: &NuclearMatter) -> String {
    let from = m
        .kind
        .from()
        .map(|c| name_of(content, &c.0))
        .unwrap_or_default();
    match &m.kind {
        NuclearMatterKind::Alarm { .. } => format!("Missiles reported from {from}"),
        NuclearMatterKind::Threat { step, .. } => {
            format!("{from}: {}", step.label().to_lowercase())
        }
        NuclearMatterKind::Inspectors { .. } => format!("{from} wants inspectors admitted"),
        NuclearMatterKind::Bargain { .. } => format!("{from} offers a nuclear bargain"),
        NuclearMatterKind::Struck { victim, .. } => {
            if *victim == m.to {
                "Your country has been struck".into()
            } else {
                format!("{} has been struck", name_of(content, &victim.0))
            }
        }
        NuclearMatterKind::Epilogue { .. } => "After".into(),
    }
}
fn text(content: &Content, world: &World, m: &NuclearMatter) -> String {
    let from = m
        .kind
        .from()
        .map(|c| name_of(content, &c.0))
        .unwrap_or_default();
    match &m.kind {
        NuclearMatterKind::Alarm { confidence, .. } => format!(
            "Screens show missiles rising from {from}. The duty officer puts it at {confidence}% certain. Machines have been wrong before, and people have been wrong about machines. They want to know what you will do."
        ),
        NuclearMatterKind::Threat { step, .. } => format!(
            "{} {from} waits for your answer, and so does everyone else.",
            step.about()
        ),
        NuclearMatterKind::Inspectors { .. } => {
            format!("{from} says that only somebody with something to hide would refuse.")
        }
        NuclearMatterKind::Bargain { bargain, .. } => {
            let mut give = vec![];
            if bargain.lift {
                give.push("an end to the sanctions");
            }
            if bargain.aid > 0 {
                give.push(
                    ["", "some aid", "much aid", "a great deal of aid"]
                        [bargain.aid.clamp(0, 3) as usize],
                );
            }
            if bargain.guarantee {
                give.push("a promise to protect you");
            }
            if give.is_empty() {
                give.push("goodwill");
            }
            format!(
                "They ask you to {}. In return they offer {}.",
                bargain.ask.label().to_lowercase(),
                give.join(" and ")
            )
        }
        NuclearMatterKind::Struck { victim, strike, .. } => {
            let place = name_of(content, &victim.0);
            match strike {
                NuclearStrike::Demonstration => format!(
                    "{from} has set off a weapon where nobody lives. It was meant for you to see."
                ),
                NuclearStrike::Tactical => format!(
                    "{from} has used nuclear weapons against the armies of {place}. The hospitals that still answer ask for help."
                ),
                _ => format!(
                    "{from} has struck {place}. Whole cities do not answer. Those around you wait for one sentence."
                ),
            }
        }
        NuclearMatterKind::Epilogue { fired } => {
            let dead: u64 = world
                .nuclear_state()
                .map_or(0, |s| s.strikes.iter().map(|r| r.dead).sum());
            format!(
                "The country you led is no longer the country you knew. About {} people are dead across the world, and more will follow them this winter. {}\n\nThere is no victory to declare. There are survivors, and they will need somebody to organise water, bread and burials. You may go on, or leave the story here.",
                people(dead),
                if *fired {
                    "Your own orders are part of it."
                } else {
                    "You did not fire. It will matter to those who write this down."
                }
            )
        }
    }
}
/// The most urgent nuclear decision, ahead of every other card.
pub(crate) fn matter_popup(
    ctx: &egui::Context,
    content: &Content,
    world: &World,
) -> Option<Outcome> {
    let m = next(ctx, world)?;
    let last = matches!(m.kind, NuclearMatterKind::Epilogue { .. });
    modal(ctx, "nuclear-matter", |ui| {
        let scene = match m.kind {
            NuclearMatterKind::Bargain { .. } | NuclearMatterKind::Inspectors { .. } => Scene::Hall,
            NuclearMatterKind::Epilogue { .. } => Scene::Fields,
            _ => Scene::Storm,
        };
        let rect = banner(ui, scene, &title(content, m), &theme::long_date(m.day));
        if let Some(from) = m.kind.from() {
            paint_flag(
                ui.ctx(),
                ui.painter(),
                Rect::from_min_size(rect.min + Vec2::new(22.0, 20.0), Vec2::new(80.0, 60.0)),
                &from.0,
            );
        }
        body_frame(ui, |ui| {
            story(ui, &text(content, world, m));
            let mut outcome = None;
            for (choice, about) in world.nuclear_choices(content, m) {
                let action = act(NuclearOrder::Answer {
                    matter: m.id,
                    choice,
                });
                let grave = matches!(
                    choice,
                    NuclearChoice::FireNow | NuclearChoice::AnswerInKind | NuclearChoice::AnswerAll
                );
                outcome = if grave {
                    confirm_order_button(
                        ui,
                        content,
                        world,
                        action,
                        choice.label(),
                        "radioactive",
                        "This cannot be taken back.",
                    )
                } else {
                    order_button(ui, content, world, action, choice.label(), "caret_right")
                }
                .or(outcome);
                note(ui, about);
            }
            if !last {
                later(ui, world, m.expires, m.id);
            }
            outcome
        })
    })
}
