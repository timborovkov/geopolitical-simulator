use crate::{screens::kit::*, theme};
use eframe::egui::{self, RichText, Ui};
use sim_core::*;
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Panel {
    candidates: BTreeMap<OfficeId, PersonId>,
}
impl Panel {
    /// Only the controlled government may open its appointment workspace.
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Action> {
        let rules = content.cabinet.as_ref()?;
        let state = world.player_country().cabinet.as_ref()?;
        let mut action = None;
        heading(ui, "Cabinet");
        for office in rules
            .portfolios
            .iter()
            .filter(|p| p.country == world.player)
        {
            let holder = state
                .minister(&office.id)
                .and_then(|t| rules.candidate(&t.person));
            let pending = state.pending.iter().find(|p| p.office == office.id);
            let preparation = world
                .policy_preparation_days(content, &world.player, &office.policies[0])
                .units();
            let icon = office
                .policies
                .first()
                .map_or("briefcase", |policy| policy_icon(policy.as_str()));
            let mut drawer = Drawer::new(format!(
                "{} · {}",
                office.title,
                holder.map_or_else(
                    || "Permanent civil service".into(),
                    |p| candidate_name(&p.name)
                )
            ))
            .id_salt(&office.id.0)
            .icon(icon);
            drawer = if pending.is_some() {
                drawer.aside("Appointment pending", theme::WARN)
            } else if let Some(person) = holder {
                drawer.aside(
                    format!("Skill {}", person.skill),
                    theme::grade(person.skill, 45, 60),
                )
            } else {
                drawer.aside("Vacant", theme::MUTED)
            };
            drawer.show(ui, |ui| {
                fact(
                    ui,
                    "Runs",
                    office
                        .policies
                        .iter()
                        .filter(|p| {
                            !p.as_str().starts_with("industry_")
                                && !p.as_str().starts_with("retire_")
                        })
                        .map(|p| policy_name(content, p))
                        .chain(
                            office
                                .policies
                                .iter()
                                .any(|p| p.as_str().starts_with("industry_"))
                                .then(|| "State industry".into()),
                        )
                        .collect::<Vec<_>>()
                        .join(", "),
                );
                entry(
                    ui,
                    "Time to prepare a policy",
                    format!("{preparation} days"),
                    theme::PARCHMENT,
                );
                if let Some(person) = holder {
                    gauge(
                        ui,
                        "Skill",
                        person.skill,
                        Some(office.minimum_skill),
                        theme::grade(person.skill, 45, 60),
                    );
                    gauge(
                        ui,
                        "Standing with your backers",
                        person.acceptability,
                        None,
                        theme::INFO,
                    );
                }
                if let Some(pending) = pending {
                    callout(
                        ui,
                        theme::INFO,
                        format!(
                            "{} awaits approval on {}. {} paid.",
                            rules
                                .candidate(&pending.person)
                                .map_or_else(|| "Your nominee".into(), |p| candidate_name(&p.name)),
                            theme::long_date(pending.decision_day),
                            theme::money(pending.paid.0)
                        ),
                    );
                    if ui
                        .button("Withdraw nomination")
                        .on_hover_text("You do not get the fee back.")
                        .clicked()
                    {
                        action = Some(Action::CancelAppointment {
                            request: pending.id,
                        });
                    }
                }
                let candidates: Vec<_> = rules
                    .candidates
                    .iter()
                    .filter(|p| p.office == office.id)
                    .collect();
                let selected = self
                    .candidates
                    .entry(office.id.clone())
                    .or_insert_with(|| candidates[0].person.clone());
                if !candidates.iter().any(|p| p.person == *selected) {
                    *selected = candidates[0].person.clone();
                }
                ui.lead("Nominate");
                for person in &candidates {
                    let row = ui.horizontal(|ui| {
                        let response = ui.radio_value(
                            selected,
                            person.person.clone(),
                            RichText::new(candidate_name(&person.name)).color(theme::PARCHMENT),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            pill(
                                ui,
                                &format!("Standing {}", person.acceptability),
                                theme::INFO,
                            );
                            pill(
                                ui,
                                &format!("Skill {}", person.skill),
                                theme::grade(person.skill, 45, 60),
                            );
                        });
                        response
                    });
                    row.inner.on_hover_text(
                        "A generated candidate, not a historical minister.",
                    );
                }
                match world.preview_appointment(content, &world.player, &office.id, selected) {
                    Ok(preview) => {
                        entry(
                            ui,
                            "Pay now",
                            exact(preview.fee.0),
                            theme::WARN,
                        );
                        entry(
                            ui,
                            "Decision",
                            theme::long_date(preview.decision_day),
                            theme::PARCHMENT,
                        )
                        .on_hover_text(plain_rules(&preview.route));
                        entry(
                            ui,
                            "Policies would take",
                            format!("{} days to prepare", preview.preparation_days.units()),
                            if preview.preparation_days.units() < preparation {
                                theme::GOOD
                            } else {
                                theme::PARCHMENT
                            },
                        );
                        entry(
                            ui,
                            "Elite backing",
                            format!("-{}", preview.elite_cost),
                            theme::BAD,
                        );
                        entry(
                            ui,
                            "Council backing",
                            format!("-{}", preview.council_cost),
                            theme::BAD,
                        );
                        if theme::primary_button(ui, true, "Nominate minister").clicked() {
                            action = Some(Action::Appoint {
                                office: office.id.clone(),
                                person: selected.clone(),
                            });
                        }
                        ui.fine(format!("Your authority is checked again on the day. The fee is gone even if they are refused, and you must wait {} days before changing this office again.", rules.cooldown_days.units()));
                    }
                    Err(reason) => {
                        ui.line(format!("Cannot appoint: {reason}"));
                    }
                }
                if holder.is_some() {
                    match world.preview_dismissal(content, &world.player, &office.id) {
                        Ok(fee) => {
                            if ui
                                .button(format!("Dismiss minister for {}", exact(fee.0)))
                                .on_hover_text(format!("The civil service takes over: {} days to prepare a policy. You must wait {} days before naming a successor.", rules.vacancy_preparation_days.units(), rules.cooldown_days.units()))
                                .clicked()
                            {
                                action = Some(Action::DismissMinister {
                                    office: office.id.clone(),
                                });
                            }
                        }
                        Err(reason) => {
                            ui.line(format!("Cannot dismiss: {reason}"));
                        }
                    }
                }
            });
        }
        Drawer::new("Past ministers").icon("clock").show(ui, |ui| {
            for term in state.terms.iter().rev() {
                entry(
                    ui,
                    &format!(
                        "{} · {}",
                        candidate_name(&rules.candidate(&term.person).expect("candidate").name),
                        rules.office(&term.office).expect("office").title
                    ),
                    format!(
                        "{} to {}",
                        theme::long_date(term.since),
                        term.until.map_or_else(|| "present".into(), date)
                    ),
                    theme::PARCHMENT,
                );
            }
            if state.terms.is_empty() {
                ui.line("You have not appointed anyone yet.");
            }
        });
        ui.fine("A skilled minister prepares new policies faster. Work already under way keeps its date. Without a minister, the civil service prepares policy.");
        action
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appointment_requires_a_costed_explicit_order_and_inspection_does_not_mutate_the_world() {
        for scale in [1.0, 1.4] {
            let content =
                Content::from_json(include_str!("../../../data/synthetic-cabinet-test.json"))
                    .unwrap();
            let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            let expected = world.hash();
            let ctx = crate::screens::kit::themed_context();
            ctx.set_zoom_factor(scale);
            ctx.style_mut(|style| style.animation_time = 0.0);
            let mut panel = Panel::default();
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let mut action = None;
            let mut render = |input| {
                ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        action = panel.show(ui, &content, &world);
                    });
                })
            };
            let position = |output: &egui::FullOutput, label: &str| {
                output
                    .shapes
                    .iter()
                    .find_map(|s| {
                        if let egui::Shape::Text(t) = &s.shape
                            && t.galley.text() == label
                        {
                            let center = t.pos + t.galley.size() / 2.0;
                            assert!(s.clip_rect.contains(center));
                            Some(center)
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "Missing {label}: {:?}",
                            output
                                .shapes
                                .iter()
                                .filter_map(|s| if let egui::Shape::Text(t) = &s.shape {
                                    Some(t.galley.text().to_string())
                                } else {
                                    None
                                })
                                .collect::<Vec<_>>()
                        )
                    })
            };
            let click = |pos: egui::Pos2, pressed| egui::RawInput {
                events: vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..input.clone()
            };
            let output = render(input.clone());
            let pos = position(&output, "Finance ministry · Permanent civil service");
            render(click(pos, true));
            render(click(pos, false));
            let output = render(input.clone());
            let shown = |label: &str| {
                output
                    .shapes
                    .iter()
                    .filter(
                        |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label),
                    )
                    .count()
            };
            for label in ["Pay now", "20M", "Elite backing", "Council backing"] {
                assert_eq!(shown(label), 1, "{label} at scale {scale}");
            }
            assert_eq!(shown("-6"), 2, "both backing costs at scale {scale}");
            let pos = position(&output, "Nominate minister");
            render(click(pos, true));
            render(click(pos, false));
            assert_eq!(
                action,
                Some(Action::Appoint {
                    office: OfficeId("portfolio:AUR:finance".into()),
                    person: PersonId("generated:AUR:finance:professional".into())
                })
            );
            assert_eq!(world.hash(), expected);
        }
    }
}
