use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Panel {
    levels: BTreeMap<CommitmentId, i32>,
    focused: Option<CommitmentId>,
    scroll_to_focus: bool,
    inspect_law: Option<LawId>,
}
impl Panel {
    pub fn take_law_request(&mut self) -> Option<LawId> {
        self.inspect_law.take()
    }
    pub fn focus(&mut self, request: CommitmentId) {
        self.focused = Some(request);
        self.scroll_to_focus = true;
    }
    /// Owner workspace only; read-only rendering returns an explicit command.
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Action> {
        let records = world.player_country().commitments.as_ref()?;
        let mut action = None;
        let heading = heading(ui, "Programme records");
        let reveal_history = self.scroll_to_focus;
        if self.scroll_to_focus {
            ui.scroll_to_rect_animation(
                heading,
                Some(egui::Align::TOP),
                egui::style::ScrollAnimation::none(),
            );
            self.scroll_to_focus = false;
        }
        if let Some(request) = self.focused {
            ui.horizontal_wrapped(|ui| {
                ui.lead(format!("Inspecting programme #{request}"));
                if ui.button("Show all programmes").clicked() {
                    self.focused = None;
                }
            });
            if world.player_country().commitment(&request).is_none() {
                ui.line("Programme is unavailable in your government's view.");
                return None;
            }
        }
        for p in world
            .player_country()
            .projects
            .iter()
            .filter(|p| self.focused.is_none_or(|id| p.id == id))
        {
            ui.push_id(p.id,|ui| {theme::card(ui, |ui| {
                ui.lead(format!("#{} · {} · level {}",p.id,policy_name(content, &p.policy),p.value));
                super::production::pending_progress(ui, content, world, p);
                if p.stage==PolicyStage::AwaitingConsent && matches!(p.policy.as_str(),"income_tax"|"services"|"welfare") {
                    let value=self.levels.entry(p.id).or_insert(p.value);
                    let definition=content.policy(&p.policy).expect("policy");
                    ui.add(egui::Slider::new(value,definition.min..=definition.max).text("New level").suffix("%"));
                    self.inspect_law = super::legislation::requirements(ui, content, world, &p.policy, *value).or(self.inspect_law.take());
                    match world.preview_amendment(content,&world.player,p.id,*value) {
                        Ok(preview)=>{
                            entry(ui,"Fee, paid now",exact(preview.fee.0),theme::WARN);
                            entry(ui,"New decision date",theme::long_date(preview.consent_day),theme::PARCHMENT).on_hover_text(plain_rules(&preview.route));
                            entry(ui,"New delivery date",theme::long_date(preview.due_day),theme::PARCHMENT);
                            if preview.preparation_days.units() > 0 { entry(ui,"Ministry preparation, included",format!("{} days",preview.preparation_days.units()),theme::MUTED); }
                            entry(ui,"Yearly cost to the budget",signed_money(preview.annual_budget_change.0),if preview.annual_budget_change.0>0 {theme::WARN} else {theme::GOOD});
                            for impact in &preview.household_impacts {entry(ui,&format!("{}, per day",impact.group),signed_money(impact.daily_disposable_change.0),if impact.daily_disposable_change.0<0 {theme::BAD} else {theme::GOOD});}
                            ui.fine("A forecast that holds the economy steady. Shocks, prices and other programmes can change the result.");
                            if ui.button("Change programme").clicked() {action=Some(Action::AmendCommitment{request:p.id,value:*value});}
                        }
                        Err(reason)=>{ui.fine(format!("Cannot change: {reason}"));}
                    }
                }
                match world.preview_cancellation(content,&world.player,p.id) {
                    Ok(preview)=>{
                        entry(ui,"Lost if you withdraw",exact(preview.sunk.0),theme::BAD).on_hover_text("Money already paid does not come back.");
                        if ui.button("Withdraw programme").on_hover_text(format!("Frees {} still in reserve. Nothing gets built.",exact(preview.released.0))).clicked() {action=Some(Action::CancelCommitment{request:p.id});}
                    }
                    Err(reason)=>{ui.fine(format!("Cannot withdraw: {reason}"));}
                }
            });});
        }
        if world
            .player_country()
            .projects
            .iter()
            .all(|p| self.focused.is_some_and(|id| p.id != id))
        {
            ui.line(if self.focused.is_some() {
                "No pending work for this programme."
            } else {
                "Nothing under way. Pick a policy above."
            });
        }
        let count = if self.focused.is_some() {
            1
        } else {
            records.len()
        };
        Drawer::new(format!("Programme history · {count} record{}",if count == 1 { "" } else { "s" })).default_open(true).open(reveal_history.then_some(true)).show(ui,|ui| {
            for r in records.iter().rev().filter(|r| self.focused.is_none_or(|id| r.id == id)) {
                Drawer::new(format!("#{} · {} · {:?}",r.id.0,policy_name(content, &r.project.policy),r.stage())).aside(format!("{} paid",theme::money(r.paid.0)),theme::MUTED).id_salt(r.id.0).open(self.focused.map(|id| id == r.id)).show(ui,|ui| {
                    for m in &r.milestones {entry(ui,&format!("{:?}",m.stage),theme::long_date(m.day),theme::PARCHMENT);}
                    for e in &r.direct_effects {entry(ui,effect_label(&e.field),format!("{} to {}",e.before,e.after),theme::GOOD);}
                    if let Some(day)=r.review_due {entry(ui,"Results reviewed",theme::long_date(day),theme::MUTED);}
                    if let Some(e)=&r.evaluation {
                        ui.lead(format!("Observed review · {}",theme::long_date(e.day)));
                        let after=&e.after;
                        for (label,before,now) in [
                            ("Revenue per day",e.before.as_ref().map(|b|exact(b.revenue.0)),exact(after.revenue.0)),
                            ("Spending per day",e.before.as_ref().map(|b|exact(b.spending.0)),exact(after.spending.0)),
                            ("Food needs met",e.before.as_ref().map(|b|format!("{}%",b.food_coverage)),format!("{}%",after.food_coverage)),
                            ("Energy needs met",e.before.as_ref().map(|b|format!("{}%",b.energy_coverage)),format!("{}%",after.energy_coverage)),
                            ("Supply shock",e.before.as_ref().map(|b|b.shock.to_string()),after.shock.to_string()),
                            ("Approval",Some(format!("{}%",e.approval_before)),format!("{}%",e.approval_after)),
                        ] {
                            entry(ui,label,before.map_or_else(||now.clone(),|b|format!("{b} to {now}")),theme::PARCHMENT);
                        }
                        if e.before.is_none() {ui.line("No figures from before this programme.");}
                        entry(ui,"Other programmes delivered",e.other_deliveries.to_string(),theme::MUTED);
                        ui.fine("Prices, shocks and other policies also moved these figures, so do not credit them all to this programme.");
                    }
                });
            }
        });
        action
    }
}

pub(crate) fn effect_label(field: &str) -> &str {
    match field {
        "industry_level:agriculture" => "Industrial biomass investment level",
        "industry_level:extraction" => "Feedstock extraction investment level",
        "industry_level:manufacturing" => "Tools and materials investment level",
        "industry_level:construction" => "Package construction investment level",
        "industry_level:services" => "Contracted service investment level",
        "income_tax" => "Income-tax policy setting (%)",
        "services" => "Services (% of GDP)",
        "welfare" => "Welfare (% of GDP)",
        "energy_capacity" => "Domestic energy capacity (%)",
        "food_capacity" => "Domestic food capacity (%)",
        "administration" => "Administration (%)",
        "legislative_support" => "Legislative support",
        "elite_support" => "Elite backing",
        "council_support" => "Council backing",
        _ => field,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocked_amendment_requests_permission_inspection_and_keeps_its_pending_draft_and_cash() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-legislation-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world
            .issue(
                &content,
                Action::Enact {
                    policy: "services".into(),
                    value: 12,
                },
            )
            .unwrap();
        let request = world.player_country().projects[0].id;
        let before = world.clone();
        for scale in [1., 1.4] {
            let mut panel = Panel::default();
            panel.levels.insert(request, 14);
            let mut action = None;
            super::super::legislation::click_required_law(scale, |ui| {
                action = panel.show(ui, &content, &world).or(action.take());
            });
            assert!(action.is_none());
            assert_eq!(
                panel.take_law_request(),
                Some(LawId("high_service_authority".into()))
            );
            assert!(panel.take_law_request().is_none());
            assert_eq!(panel.levels[&request], 14);
            assert_eq!(world, before);
        }
    }
    #[test]
    fn withdrawal_shows_sunk_cost_and_returns_an_explicit_order_without_mutating_the_world() {
        for scale in [1.0, 1.4] {
            let content =
                Content::from_json(include_str!("../../../data/synthetic-commitment-test.json"))
                    .unwrap();
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            world
                .issue(
                    &content,
                    Action::Enact {
                        policy: "income_tax".into(),
                        value: 30,
                    },
                )
                .unwrap();
            let expected = world.hash();
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let mut panel = Panel::default();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                focused: true,
                ..Default::default()
            };
            let mut action = None;
            let output = ctx.run(input.clone(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    action = panel.show(ui, &content, &world);
                });
            });
            assert!(action.is_none());
            assert_eq!(world.hash(), expected);
            assert!(output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Lost if you withdraw")));
            let position = output
                .shapes
                .iter()
                .find_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape
                        && t.galley.text() == "Withdraw programme"
                    {
                        let center = t.pos + t.galley.size() / 2.0;
                        assert!(s.clip_rect.contains(center));
                        Some(center)
                    } else {
                        None
                    }
                })
                .unwrap();
            for pressed in [true, false] {
                let mut click = input.clone();
                click.events = vec![
                    egui::Event::PointerMoved(position),
                    egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                let _ = ctx.run(click, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        action = panel.show(ui, &content, &world);
                    });
                });
            }
            assert_eq!(
                action,
                Some(Action::CancelCommitment {
                    request: CommitmentId(1)
                })
            );
            assert_eq!(world.hash(), expected);
        }
    }
}
