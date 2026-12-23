use crate::{screens::kit::*, theme};
use eframe::egui;
use sim_core::*;

#[derive(Default)]
pub struct Panel {
    focus: Option<LawId>,
}
impl Panel {
    pub fn focus(&mut self, law: LawId) {
        self.focus = Some(law);
    }
    pub fn focused(&self) -> bool {
        self.focus.is_some()
    }
    pub fn show(&mut self, ui: &mut egui::Ui, content: &Content, world: &World) -> Option<Action> {
        show_inner(ui, content, world, self.focus.take().as_ref())
    }
}

/// Shared by owner-only policy, amendment and fiscal-draft workspaces.
/// A click requests inspection; it never returns a simulation command.
pub fn requirements(
    ui: &mut egui::Ui,
    content: &Content,
    world: &World,
    policy: &PolicyId,
    value: i32,
) -> Option<LawId> {
    let plans = match world.policy_law_plan(
        content,
        Viewer::Government(world.player.clone()),
        policy,
        value,
    ) {
        Ok(plans) => plans,
        Err(reason) => {
            ui.line(format!("Statutory prerequisites: {reason}"));
            return None;
        }
    };
    if plans.is_empty() {
        return None;
    }
    let mut inspect = None;
    theme::card(ui, |ui| {
        ui.lead("This needs a law first");
        for plan in plans {
            ui.push_id((&policy.0, value, &plan.law.0), |ui| {
                ui.line(&plan.name);
                match plan.progress {
                    LawPermissionProgress::Enacted { bill, day } => {
                        ui.colored_label(theme::GOOD, format!("In force since {}", theme::long_date(day))).on_hover_text(format!("Bill #{}", bill.0));
                    }
                    LawPermissionProgress::Pending { bill, status, paid, reserved, review_day, enactment_day } => {
                        ui.line(format!("Bill #{} · {} · paid {}m · protected {}m", bill.0, status.label(), paid.0, reserved.0));
                        ui.line(format!("Decided {}, in force from {} at the earliest.", theme::long_date(review_day), theme::long_date(enactment_day)));
                    }
                    LawPermissionProgress::Proposable(preview) => {
                        ui.line(format!("Not passed. It would cost {}, {} of it now, and take force on {} at the earliest.", theme::money(preview.total_cost.0), theme::money(preview.upfront.0), theme::long_date(preview.enactment_day)));
                    }
                    LawPermissionProgress::Blocked(reason) => { ui.line(format!("Not passed. {reason}")); }
                }
                if ui.button("Open the law").clicked() { inspect = Some(plan.law.clone()); }
            });
        }
        ui.fine("A law gives permission. You still have to approve and pay for the policy.");
    });
    inspect
}

#[cfg(test)]
fn show(ui: &mut egui::Ui, content: &Content, world: &World) -> Option<Action> {
    Panel::default().show(ui, content, world)
}

#[cfg(test)]
pub(super) fn click_required_law(scale: f32, mut render: impl FnMut(&mut egui::Ui)) {
    let ctx = crate::screens::kit::test_context();
    ctx.set_zoom_factor(scale);
    let mut frame = |events| {
        ctx.run(
            egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440. / scale, 1000. / scale),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| render(ui));
            },
        )
    };
    for _ in 0..3 {
        let _ = frame(vec![]);
    }
    let output = frame(vec![]);
    let pos = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "Open the law" => {
                let center = text.pos + text.galley.size() / 2.;
                shape.clip_rect.contains(center).then_some(center)
            }
            _ => None,
        })
        .expect("visible required-law inspection");
    for pressed in [true, false] {
        let _ = frame(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
}

fn show_inner(
    ui: &mut egui::Ui,
    content: &Content,
    world: &World,
    focus: Option<&LawId>,
) -> Option<Action> {
    let rules = content.legislation.as_ref()?;
    let state = world.player_country().legislation.as_ref()?;
    let mut action = None;
    ui.line("Some policies need a law first. Passing one gives permission; you still pay for the policy itself.");
    for law in &rules.definitions {
        let response = Drawer::new(&law.name).icon("gavel").aside(if state.enacted.contains_key(&law.id) {"In force"} else {"Not passed"},if state.enacted.contains_key(&law.id) {theme::GOOD} else {theme::MUTED}).id_salt((&law.id.0,"statute")).default_open(true).open((focus == Some(&law.id)).then_some(true)).show(ui, |ui| {
            ui.line(&law.description);
                        for requirement in rules.policy_requirements.iter().filter(|r|r.laws.contains(&law.id)) {
                entry(ui,"Needed for",format!("{} from {}%",policy_name(content,&requirement.policy),requirement.minimum_value),theme::PARCHMENT);
            }
            if let Some(enacted) = state.enacted.get(&law.id) {
                callout(ui,theme::GOOD,format!("In force since {}. You can now propose the policy.",theme::long_date(enacted.day)));
            } else {
                match world.preview_law(content,&world.player,&law.id) {
                    Ok(p) => {
                        entry(ui,"Pay now",exact(p.upfront.0),theme::WARN);
                        entry(ui,"Hold in reserve",exact(p.reserved.0),theme::PARCHMENT);
                        entry(ui,"Decision",theme::long_date(p.review_day),theme::PARCHMENT).on_hover_text(p.authority.label());
                        entry(ui,"In force from",theme::long_date(p.enactment_day),theme::PARCHMENT);
                        if theme::primary_button(ui,true,"Propose bill").on_hover_text("Backing is checked again on the day. If it fails, you get the reserve back but not what you paid.").clicked() { action=Some(Action::ProposeLaw{law:law.id.clone()}); }
                    }
                    Err(reason) => { callout(ui,theme::WARN,format!("Cannot propose: {reason}")); }
                }
            }
        });
        if focus == Some(&law.id) {
            ui.scroll_to_rect_animation(
                response.header_response.rect,
                Some(egui::Align::TOP),
                egui::style::ScrollAnimation::none(),
            );
        }
    }
    for bill in state.bills.iter().filter(|bill| bill.status.pending()) {
        theme::card(ui, |ui| {
            ui.lead(format!(
                "Bill #{} · {} · {}",
                bill.id.0,
                rules.law(&bill.law).expect("law").name,
                bill.status.label()
            ));
            entry(ui, "Paid", exact(bill.paid.0), theme::WARN);
            entry(ui, "In reserve", exact(bill.reserved.0), theme::PARCHMENT);
            entry(
                ui,
                "Decision",
                theme::long_date(bill.review_day),
                theme::PARCHMENT,
            );
            entry(
                ui,
                "In force from",
                theme::long_date(bill.enactment_day),
                theme::PARCHMENT,
            );
            ui.line(&bill.explanation);
            if ui
                .add_enabled(
                    bill.sponsor == world.player_country().government_number,
                    egui::Button::new("Withdraw bill"),
                )
                .clicked()
            {
                action = Some(Action::WithdrawLaw { request: bill.id });
            }
        });
    }
    let closed: Vec<_> = state
        .bills
        .iter()
        .rev()
        .filter(|bill| !bill.status.pending())
        .collect();
    if !closed.is_empty() {
        Drawer::new(format!("Past bills ({})", closed.len()))
            .icon("clock")
            .show(ui, |ui| {
                for bill in closed {
                    ui.line(format!(
                        "#{} · {} · {} · paid {}m · reserved {}m · closed {}",
                        bill.id.0,
                        rules.law(&bill.law).expect("law").name,
                        bill.status.label(),
                        bill.paid.0,
                        bill.reserved.0,
                        bill.closed_day
                            .map(date)
                            .unwrap_or_else(|| "Unknown".into())
                    ));
                    ui.line(&bill.explanation);
                }
            });
    }
    ui.add_space(4.0);
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn funded_bill_controls_and_enacted_permission_render_at_two_scales_without_mutating_world() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-legislation-test.json"
        ))
        .unwrap();
        for scale in [1.0, 1.4] {
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let render = |world: &World, input: egui::RawInput| {
                let mut action = None;
                let output = ctx.run(input, |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| action = show(ui, &content, world));
                });
                (output, action)
            };
            let labels = |output: &egui::FullOutput| {
                output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(t) => Some(t.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let click = |world: &World, label: &str| {
                let (output, action) = render(world, input.clone());
                assert!(action.is_none());
                let pos = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => {
                            Some(t.pos + t.galley.size() / 2.0)
                        }
                        _ => None,
                    })
                    .expect("visible bill control");
                let mut result = None;
                for pressed in [true, false] {
                    let mut next = input.clone();
                    next.events = vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ];
                    result = render(world, next).1.or(result);
                }
                result.expect("bill control returns a normal command")
            };
            let hash = world.hash();
            let (output, _) = render(&world, input.clone());
            assert!(labels(&output).contains("Pay now\n5M\nHold in reserve\n15M"));
            let propose = click(&world, "Propose bill");
            assert!(matches!(propose, Action::ProposeLaw { .. }));
            assert_eq!(world.hash(), hash);
            world.issue(&content, propose).unwrap();
            let pending_hash = world.hash();
            let (output, _) = render(&world, input.clone());
            assert!(labels(&output).contains("Paid\n5M\nIn reserve\n15M"));
            let withdraw = click(&world, "Withdraw bill");
            assert!(matches!(
                withdraw,
                Action::WithdrawLaw {
                    request: LawBillId(1)
                }
            ));
            assert_eq!(world.hash(), pending_hash);
            let mut withdrawn = world.clone();
            withdrawn.issue(&content, withdraw).unwrap();
            assert_eq!(withdrawn.player_country().committed_cash, Money(0));
            world.advance(&content, DaySpan::new(21)).unwrap();
            let enacted_hash = world.hash();
            let (output, action) = render(&world, input.clone());
            assert!(action.is_none());
            assert!(labels(&output).contains("You can now propose the policy"));
            assert!(!labels(&output).contains("Propose bill"));
            assert_eq!(world.hash(), enacted_hash);
        }
    }
}
