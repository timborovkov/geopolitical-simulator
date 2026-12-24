use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Panel {
    projects: BTreeMap<String, Option<CommitmentId>>,
}
pub fn goal_label(content: &Content, goal: &PolicyDeliveryGoal) -> String {
    goal.description(content)
}

fn effect_label(effect: &PoliticalEffect) -> String {
    let parts: Vec<_> = [
        ("approval", effect.approval),
        ("legislature", effect.legislative),
        ("elite", effect.elite),
        ("council", effect.council),
    ]
    .into_iter()
    .filter(|(_, value)| *value != 0)
    .map(|(name, value)| format!("{name} {value:+}"))
    .collect();
    if parts.is_empty() {
        "no change".into()
    } else {
        parts.join(", ")
    }
}
impl Panel {
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Action> {
        let rules = content.undertakings.as_ref()?;
        let state = world.player_country().undertakings.as_ref()?;
        let mut action = None;
        gauge(
            ui,
            "Credibility",
            state.credibility,
            None,
            theme::grade(state.credibility, 35, 50),
        )
        .on_hover_text(
            "Keep a promise: +5. Break one: -10. Withdraw one: -8. Change of government: -3.",
        );
        ui.line(format!("Promise a result by a date to win support now. Miss it and you pay. You still have to order and fund the work yourself. {} of {} promises open.",state.records.iter().filter(|r|matches!(r.status,UndertakingStatus::Pending|UndertakingStatus::Active)).count(),rules.maximum_open));
        for template in &rules.templates {
            Drawer::new(&template.name).id_salt(("undertaking",&template.id)).show(ui,|ui| {
                let c=world.player_country();
                requirement(ui,"Credibility",state.credibility,template.minimum_credibility);
                requirement(ui,"Backing of the elite",c.elite_support,template.elite_threshold);
                requirement(ui,"Backing of the council",c.council_support,template.council_threshold);
                entry(ui,"When accepted",effect_label(&template.acceptance),theme::GOOD);
                entry(ui,"If you break it",effect_label(&template.breach),theme::BAD);
                ui.fine(format!("Accepted after {} days, then {} days to deliver. Wait {} days between promises of this kind.",template.review_days.units(),template.deadline_days.units(),rules.cooldown_days.units()));
                let project=self.projects.entry(template.id.clone()).or_default();
                if template.kind==UndertakingKind::ProjectDeadline {
                    egui::ComboBox::from_id_salt(("deadline-project",&template.id)).selected_text(project.map_or("Choose a programme".into(),|id|format!("Programme #{}",id.0))).show_ui(ui,|ui| {
                        ui.selectable_value(project,None,"Choose a programme");
                        for p in &world.player_country().projects {if p.policy!="coalition" {ui.selectable_value(project,Some(p.id),format!("#{} · {} · ready {}",p.id,content.policy(&p.policy).expect("policy").name,theme::long_date(p.due_day)));}}
                    });
                }
                match world.preview_undertaking(content,&world.player,&template.id,*project) {
                    Ok(p)=>{
                        fact(ui,"You promise",format!("{} by {}",goal_label(content,&p.goal),theme::long_date(p.deadline_day)));
                        entry(ui,"Fee, paid now",exact(p.fee.0),theme::WARN).on_hover_text("The work itself is paid for separately.");
                        entry(ui,"Answer",theme::long_date(p.review_day),theme::PARCHMENT);
                        if let Some(due)=p.expected_delivery {entry(ui,"Work should finish",theme::long_date(due),if due>p.deadline_day {theme::BAD} else {theme::GOOD});if due>p.deadline_day {callout(ui, theme::WARN,"The work finishes after your deadline. You would break this promise.");}}
                        if let Some(reason)=&p.bottleneck {ui.fine(reason);}
                        if ui.button("Make this promise").clicked(){action=Some(Action::DeclareUndertaking{template:template.id.clone(),project:*project});}
                    }
                    Err(reason)=>{ui.line(format!("Cannot promise: {reason}"));}
                }
            });
        }
        Drawer::new("Your promises")
            .icon("list")
            .default_open(!state.records.is_empty())
            .show(ui, |ui| {
                if state.records.is_empty() {
                    ui.line("You have made no promises.");
                }
                for record in state.records.iter().rev() {
                    ui.push_id(record.id.0, |ui| {
                        ui.lead(format!(
                            "#{} · {} · {}",
                            record.id.0,
                            goal_label(content, &record.goal),
                            record.status.label()
                        ));
                        entry(
                            ui,
                            "Deadline",
                            theme::long_date(record.deadline_day),
                            theme::PARCHMENT,
                        )
                        .on_hover_text(format!(
                            "Answered {}. Fee {}. Programme {}.",
                            theme::long_date(record.review_day),
                            exact(record.fee.0),
                            record
                                .linked_project
                                .map_or("none".into(), |id| format!("#{}", id.0))
                        ));
                        if matches!(
                            record.status,
                            UndertakingStatus::Pending | UndertakingStatus::Active
                        ) && ui
                            .button(format!("Withdraw promise #{}", record.id.0))
                            .clicked()
                        {
                            action = Some(Action::WithdrawUndertaking { request: record.id });
                        }
                    });
                }
            });
        ui.add_space(4.0);
        action
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previews_show_separate_policy_delivery_and_require_explicit_submission_at_two_scales() {
        for scale in [1.0, 1.4] {
            let content = Content::from_json(include_str!(
                "../../../data/synthetic-undertakings-test.json"
            ))
            .unwrap();
            let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            let hash = world.hash();
            let mut panel = Panel::default();
            let ctx = crate::screens::kit::themed_context();
            ctx.set_zoom_factor(scale);
            ctx.style_mut(|s| s.animation_time = 0.0);
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let mut action = None;
            let draw = |panel: &mut Panel, action: &mut Option<Action>, input: egui::RawInput| {
                ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        *action = panel.show(ui, &content, &world);
                    });
                })
            };
            let position = |o: &egui::FullOutput, label: &str| {
                o.shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => {
                            let point = t.pos + t.galley.size() / 2.0;
                            assert!(s.clip_rect.contains(point));
                            Some(point)
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("Missing {label}"))
            };
            let output = draw(&mut panel, &mut action, input.clone());
            let header = position(&output, "Public energy delivery pledge");
            for pressed in [true, false] {
                let mut click = input.clone();
                click.events = vec![
                    egui::Event::PointerMoved(header),
                    egui::Event::PointerButton {
                        pos: header,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                draw(&mut panel, &mut action, click);
            }
            let output = draw(&mut panel, &mut action, input.clone());
            assert!(action.is_none());
            assert_eq!(world.hash(), hash);
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="20M"))
            );
            let button = position(&output, "Make this promise");
            for pressed in [true, false] {
                let mut click = input.clone();
                click.events = vec![
                    egui::Event::PointerMoved(button),
                    egui::Event::PointerButton {
                        pos: button,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                draw(&mut panel, &mut action, click);
            }
            assert_eq!(
                action,
                Some(Action::DeclareUndertaking {
                    template: "energy-pledge".into(),
                    project: None
                })
            );
            assert_eq!(world.hash(), hash);
        }
    }
}
