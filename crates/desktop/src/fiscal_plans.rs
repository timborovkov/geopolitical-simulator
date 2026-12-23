use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;
#[derive(Default)]
pub struct Panel {
    targets: Option<FiscalTargets>,
    annual: bool,
    inspect_law: Option<LawId>,
}
impl Panel {
    pub fn take_law_request(&mut self) -> Option<LawId> {
        self.inspect_law.take()
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Action> {
        content.fiscal_plans.as_ref()?;
        let c = world.player_country();
        let state = c.fiscal_plans.as_ref()?;
        let mut action = None;
        ui.line("Change tax, services and welfare together in one vote. Recurring services and transfers still need daily cash.");
        if let Some(b) = state.bills.last() {
            ui.line(format!(
                "Latest budget #{} for {}: {} · decided {} · starts {}",
                b.id.0,
                b.year,
                b.status.label(),
                theme::long_date(b.review_day),
                theme::long_date(b.effective_day)
            ));
        }
        if !state.pending() {
            let targets = self
                .targets
                .get_or_insert_with(|| FiscalTargets::current(c));
            ui.horizontal_wrapped(|ui| {
                ui.label("Income tax");
                ui.add(
                    egui::DragValue::new(&mut targets.income_tax)
                        .range(10..=45)
                        .suffix("%"),
                );
                ui.label("Services");
                ui.add(
                    egui::DragValue::new(&mut targets.services)
                        .range(4..=18)
                        .suffix("% GDP"),
                );
                ui.label("Welfare");
                ui.add(
                    egui::DragValue::new(&mut targets.welfare)
                        .range(0..=12)
                        .suffix("% GDP"),
                );
                if ui.button("Reset").clicked() {
                    *targets = FiscalTargets::current(c);
                }
            });
            ui.checkbox(
                &mut self.annual,
                "For next year (otherwise changes this year)",
            );
            let year = sim_core::date(world.day)[..4].parse::<u32>().expect("year")
                + u32::from(self.annual);
            // Only changed settings are dispatched as programmes by a fiscal plan.
            for (policy, value, current) in [
                ("income_tax", targets.income_tax, c.tax),
                ("services", targets.services, c.services),
                ("welfare", targets.welfare, c.welfare),
            ] {
                if value != current {
                    self.inspect_law =
                        super::legislation::requirements(ui, content, world, &policy.into(), value)
                            .or(self.inspect_law.take());
                }
            }
            match world.preview_budget(content, &world.player, year, targets) {
                Ok(p) => {
                    entry(ui, "Fee, paid now", exact(p.fee.0), theme::WARN);
                    entry(
                        ui,
                        "Hold in reserve",
                        exact(p.implementation_cost.0),
                        theme::PARCHMENT,
                    );
                    entry(
                        ui,
                        "Decision",
                        theme::long_date(p.review_day),
                        theme::PARCHMENT,
                    )
                    .on_hover_text(plain_rules(&p.route));
                    entry(
                        ui,
                        "Starts",
                        theme::long_date(p.effective_day),
                        theme::PARCHMENT,
                    );
                    if let Some(interest) = &p.planned_forecast.interest_accrual {
                        ui.fine(format!(
                            "Interest averages {:.4}m a day.",
                            interest.average_per_day()
                        ));
                    }
                    ui.lead("Daily forecast, now and after");
                    let change = |a: i64, b: i64| format!("{} to {}", exact(a), exact(b));
                    entry(
                        ui,
                        "Revenue",
                        change(
                            p.baseline_forecast.daily_revenue.0,
                            p.planned_forecast.daily_revenue.0,
                        ),
                        theme::GOOD,
                    );
                    entry(
                        ui,
                        "Spending",
                        change(
                            p.baseline_forecast.daily_spending.0,
                            p.planned_forecast.daily_spending.0,
                        ),
                        theme::BAD,
                    );
                    entry(
                        ui,
                        "Interest",
                        exact(p.planned_forecast.daily_interest.0),
                        theme::BAD,
                    );
                    entry(
                        ui,
                        "National balance",
                        change(p.baseline_national_balance.0, p.planned_national_balance.0),
                        if p.planned_national_balance.0 < 0 {
                            theme::BAD
                        } else {
                            theme::GOOD
                        },
                    )
                    .on_hover_text(
                        "After local government takes its share. Leaves out new loans and shocks.",
                    );
                    if !p.party_preference_feedback.is_empty() {
                        ui.line(&p.party_preference_feedback);
                    }
                    if p.planned_national_balance.0 < 0 {
                        callout(ui, theme::WARN, "This budget would run a daily deficit.");
                    }
                    for (policy, value, due) in &p.programmes {
                        entry(
                            ui,
                            &format!("{} to {value}%", policy_name(content, policy)),
                            format!("ready {}", theme::long_date(*due)),
                            theme::PARCHMENT,
                        );
                    }
                    if ui.button("Propose budget").clicked() {
                        action = Some(Action::ProposeBudget {
                            year,
                            targets: targets.clone(),
                        });
                    }
                }
                Err(reason) => {
                    ui.line(format!("Cannot propose: {reason}"));
                }
            }
        }
        Drawer::new("Past budgets").icon("clock").default_open(!state.bills.is_empty()).show(ui,|ui|{
            if state.bills.is_empty(){ui.line("No budgets yet.");}
            for b in state.bills.iter().rev(){ui.push_id(b.id.0,|ui|{
                ui.lead(format!("Budget #{} · {} · {}",b.id.0,b.year,b.status.label()));
                ui.line(format!("Income tax {}%, services {}% of GDP, welfare {}% of GDP. Decided {}, starts {}. Fee {}m, programmes {}m.",b.targets.income_tax,b.targets.services,b.targets.welfare,theme::long_date(b.review_day),theme::long_date(b.effective_day),b.fee.0,b.implementation_cost.0));
                for p in &b.programmes {if let Some(r)=c.commitments.as_ref().and_then(|r|r.iter().find(|r|r.id==p.project)){entry(ui,&format!("{} · {:?}",policy_name(content,&p.policy),r.stage()),format!("due {}",theme::long_date(r.project.due_day)),theme::PARCHMENT);}}
                if b.status==BudgetBillStatus::Pending && ui.button(format!("Withdraw budget #{}",b.id.0)).clicked(){action=Some(Action::WithdrawBudget{request:b.id});}
            });}
        });
        ui.add_space(4.0);
        action
    }
}
fn published_value(policy: &PolicyId, value: i32) -> String {
    match policy.as_str() {
        "income_tax" => format!("{value}%"),
        "services" | "welfare" => format!("{value}% GDP"),
        _ => value.to_string(),
    }
}
/// Public setting history only; this component has no world or command entry point.
pub fn published_delivery(
    ui: &mut Ui,
    content: &Content,
    country: &CountryId,
    plan: &PublishedFiscalPlan,
    open: bool,
) {
    Drawer::new("What has happened since")
        .id_salt(("public-fiscal-delivery",country.0.as_str(),plan.year,plan.enacted_day.units()))
        .default_open(open).show(ui, |ui| {
            if plan.delivery.is_empty() {
                ui.line("No setting-operation details are published.");
                return;
            }
            egui::ScrollArea::horizontal().id_salt(("public-fiscal-table",country.0.as_str(),plan.year,plan.enacted_day.units())).show(ui, |ui| {
                egui::Grid::new(("public-fiscal-grid",country.0.as_str(),plan.year,plan.enacted_day.units())).striped(true).show(ui, |ui| {
                    for title in ["Policy", "Target", "Planned", "Happened"] {ui.lead(title);}
                    ui.end_row();
                    for row in &plan.delivery {
                        ui.line(policy_name(content,&row.policy));
                        ui.line(published_value(&row.policy,row.target));
                        ui.line(theme::long_date(row.scheduled_day));
                        ui.line(row.operation.as_ref().map_or_else(||"Not yet".into(),|operation|format!("{} · {}",published_value(&row.policy,operation.value),theme::long_date(operation.day))));
                        ui.end_row();
                    }
                });
            });
            ui.fine("These are historical policy-setting changes; money spent and results are separate.");
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn published_setting_history_shows_partial_operation_and_dates_at_two_scales() {
        for scale in [1.0, 1.4] {
            let content = Content::bundled().unwrap();
            let mut world = World::new(&content, CountryId("FRA".into()), 17).unwrap();
            world
                .advance(&content, sim_core::DaySpan::new(108))
                .unwrap();
            let hash = world.hash();
            let foreign = CountryId("GBR".into());
            let report = world.public_report(&content, &foreign).unwrap();
            let plan = &report.fiscal_plans.as_ref().unwrap()[0];
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let output = ctx.run(
                egui::RawInput {
                    focused: true,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0 / scale, 940.0 / scale),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        published_delivery(ui, &content, &foreign, plan, true)
                    });
                },
            );
            let labels = output
                .shapes
                .iter()
                .filter_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape {
                        Some(text.galley.text())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            for expected in [
                "30% · 18 April 2000",
                "Not yet",
                "8% GDP",
                "18 May 2000",
                "historical policy-setting changes",
            ] {
                assert!(
                    labels.contains(expected),
                    "{expected} missing at scale {scale}"
                );
            }
            assert_eq!(world.hash(), hash);
        }
    }

    #[test]
    fn blocked_fiscal_target_requests_law_inspection_without_submitting_or_replacing_the_draft() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-legislation-test.json"
        ))
        .unwrap();
        let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        let before = world.clone();
        for scale in [1., 1.4] {
            let targets = FiscalTargets {
                services: 14,
                ..FiscalTargets::current(world.player_country())
            };
            let mut panel = Panel {
                targets: Some(targets.clone()),
                ..Default::default()
            };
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
            assert_eq!(panel.targets, Some(targets));
            assert_eq!(world, before);
        }
    }

    #[test]
    fn fiscal_preview_is_read_only_and_submission_is_explicit_at_two_scales() {
        for scale in [1.0, 1.4] {
            let c = Content::from_json(include_str!(
                "../../../data/synthetic-fiscal-plans-test.json"
            ))
            .unwrap();
            let w = World::new(&c, CountryId("AUR".into()), 17).unwrap();
            let hash = w.hash();
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let mut panel = Panel {
                targets: Some(FiscalTargets {
                    income_tax: 28,
                    services: 10,
                    welfare: 3,
                }),
                annual: false,
                ..Default::default()
            };
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let draw = |p: &mut Panel, input: egui::RawInput| {
                let mut action = None;
                let output = ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        action = p.show(ui, &c, &w);
                    });
                });
                (output, action)
            };
            let (o, a) = draw(&mut panel, input.clone());
            assert!(a.is_none());
            assert_eq!(w.hash(), hash);
            let labels = o
                .shapes
                .iter()
                .filter_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape {
                        Some(t.galley.text())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(labels.contains("reserve"));
            assert!(labels.contains("Daily forecast, now and after"));
            assert!(labels.contains("Recurring services and transfers still need daily cash"));
            let button = o
                .shapes
                .iter()
                .find_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape {
                        if t.galley.text() == "Propose budget" {
                            let p = t.pos + t.galley.size() / 2.0;
                            assert!(s.clip_rect.contains(p));
                            Some(p)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
                .expect("visible submit");
            let mut action = None;
            for pressed in [true, false] {
                let mut i = input.clone();
                i.events = vec![
                    egui::Event::PointerMoved(button),
                    egui::Event::PointerButton {
                        pos: button,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                let (_, a) = draw(&mut panel, i);
                action = action.or(a);
            }
            assert!(matches!(
                action,
                Some(Action::ProposeBudget { year: 2000, .. })
            ));
            assert_eq!(w.hash(), hash);
        }
    }
}
