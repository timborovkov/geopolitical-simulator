use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;

pub struct Panel {
    target: i64,
    days: u32,
    plan: Option<Draft>,
    reveal: bool,
}
struct Draft {
    country: CountryId,
    content_hash: u64,
    policy: PolicyId,
    value: i32,
}
pub enum Choice {
    Command(Action),
    Compare { policy: PolicyId, value: i32 },
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            target: 100,
            days: 90,
            plan: None,
            reveal: false,
        }
    }
}
impl Panel {
    pub fn prepare(
        &mut self,
        content: &Content,
        world: &World,
        policy: &PolicyId,
        value: i32,
    ) -> Result<(), String> {
        let rules = content
            .cash_management
            .as_ref()
            .ok_or("This campaign has no temporary cash retention")?;
        let plan = world.policy_funding_plan(content, policy, value)?;
        let max = (content
            .country(&world.player)
            .ok_or("Missing country definition")?
            .gdp
            .units()
            * rules.max_target_bps.units_i64()
            / 10000)
            .max(1);
        if plan.preview.cost.0 > max {
            return Err("This decision costs more than the temporary retention limit; review other financing".into());
        }
        self.target = plan.preview.cost.0;
        self.days = rules.max_days.units();
        self.reveal = true;
        self.plan = Some(Draft {
            country: world.player.clone(),
            content_hash: world.content_hash,
            policy: policy.clone(),
            value,
        });
        Ok(())
    }
    /// A planned decision is waiting to be shown.
    pub fn revealing(&self) -> bool {
        self.reveal
    }
    /// Called only inside the controlled government's Treasury workspace.
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Choice> {
        let rules = content.cash_management.as_ref()?;
        let c = world.player_country();
        let state = c.cash_management.as_ref()?;
        let mut action = None;
        ui.add_space(4.0);
        let heading = ui.lead("Save up for a decision");
        if self.reveal {
            heading.scroll_to_me(Some(egui::Align::Min));
            self.reveal = false;
        }
        if self
            .plan
            .as_ref()
            .is_some_and(|p| p.country != world.player || p.content_hash != world.content_hash)
        {
            self.plan = None;
        }
        if let Some(draft) = &self.plan {
            let definition = content.policy(&draft.policy);
            let name = definition.map_or_else(
                || draft.policy.as_str().to_owned(),
                |p| policy_name(content, &p.id),
            );
            let target = if matches!(draft.policy.as_str(), "income_tax" | "services" | "welfare") {
                format!(" to {}%", draft.value)
            } else {
                String::new()
            };
            ui.lead(format!("Planned decision: {name}{target}"));
            match world.policy_funding_plan(content, &draft.policy, draft.value) {
                Ok(plan) => {
                    entry(ui, "Cost", exact(plan.preview.cost.0), theme::PARCHMENT);
                    entry(ui, "Free cash", exact(plan.available_cash.0), theme::GOOD);
                    entry(ui, "Set aside", exact(plan.retained_cash.0), theme::INFO);
                    entry(
                        ui,
                        "Still short by",
                        exact(plan.shortfall.0),
                        if plan.shortfall.0 > 0 {
                            theme::BAD
                        } else {
                            theme::GOOD
                        },
                    );
                }
                Err(reason) => {
                    callout(
                        ui,
                        theme::WARN,
                        format!("This decision now needs review: {reason}"),
                    );
                }
            }
            ui.fine(
                "Once you have enough, release the money and approve the policy on its own page.",
            );
            if ui.button("Back to the decision").clicked() {
                action = Some(Choice::Compare {
                    policy: draft.policy.clone(),
                    value: draft.value,
                });
            }
        }
        ui.line("Lock national cash away so daily bills cannot eat it. While it is locked, wages, welfare, interest and loans may go unpaid. Local government money and funds reserved for projects are left alone.");
        if let Some(active) = state.active() {
            theme::meter(
                ui,
                c.retained_cash().0 as f32 / active.target.0.max(1) as f32,
                theme::INFO,
                &format!(
                    "{} of {} set aside",
                    exact(c.retained_cash().0),
                    exact(active.target.0)
                ),
            );
            ui.line(format!(
                "Unlocks by itself on {}, or when the government changes. Release it before you approve a decision.",
                theme::long_date(active.expiry_day)
            ));
            if ui
                .button(format!("Release {}", exact(c.retained_cash().0)))
                .clicked()
            {
                action = Some(Choice::Command(Action::ReleaseCash { request: active.id }));
            }
        } else {
            let max = (content.country(&world.player)?.gdp.units()
                * rules.max_target_bps.units_i64()
                / 10000)
                .max(1);
            self.target = self.target.clamp(1, max);
            self.days = self.days.clamp(1, rules.max_days.units());
            ui.horizontal_wrapped(|ui| {
                ui.label("Set aside");
                ui.add(
                    egui::DragValue::new(&mut self.target)
                        .range(1..=max)
                        .suffix("M"),
                );
                ui.label("for days");
                ui.add(egui::DragValue::new(&mut self.days).range(1..=rules.max_days.units()));
            });
            match world.preview_cash_hold(
                content,
                &world.player,
                Money(self.target),
                DaySpan::new(self.days),
            ) {
                Ok(preview) => {
                    entry(ui, "Locked now", exact(preview.retained_now.0), theme::INFO);
                    entry(
                        ui,
                        "Filled from future income",
                        exact(self.target - preview.retained_now.0),
                        theme::PARCHMENT,
                    );
                    entry(
                        ui,
                        "Public approval",
                        format!("-{}", preview.approval_cost),
                        theme::BAD,
                    );
                    entry(
                        ui,
                        "Unlocks",
                        theme::long_date(preview.expiry_day),
                        theme::PARCHMENT,
                    )
                    .on_hover_text(format!(
                        "You can do this again from {}.",
                        theme::long_date(preview.next_allowed_day)
                    ));
                    if ui.button("Set cash aside").clicked() {
                        action = Some(Choice::Command(Action::HoldCash {
                            target: Money(self.target),
                            days: sim_core::DaySpan::new(self.days),
                        }));
                    }
                }
                Err(reason) => {
                    ui.line(reason);
                }
            }
        }
        if !state.records.is_empty() {
            Drawer::new("Earlier savings").icon("clock").show(ui, |ui| {
                for record in state.records.iter().rev() {
                    ui.line(format!(
                        "#{} · {}m · {} to {} · {}",
                        record.id.0,
                        record.target.0,
                        theme::long_date(record.start_day),
                        theme::long_date(record.expiry_day),
                        record.ended.as_ref().map_or_else(
                            || "active".into(),
                            |(day, reason)| format!(
                                "{} on {}",
                                reason.label(),
                                theme::long_date(*day)
                            )
                        )
                    ));
                }
            });
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preparing_a_different_decision_keeps_an_existing_retention_and_filters_campaign_context() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-cash-management-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world
            .issue(
                &content,
                Action::HoldCash {
                    target: Money(100),
                    days: sim_core::DaySpan::new(90),
                },
            )
            .unwrap();
        let before = world.clone();
        let mut panel = Panel::default();
        panel
            .prepare(&content, &world, &"income_tax".into(), 30)
            .unwrap();
        assert_eq!(panel.target, 20);
        let ctx = crate::screens::kit::test_context();
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                assert!(panel.show(ui, &content, &world).is_none());
            });
        });
        let text = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.text()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Cost") && text.contains("20M"));
        assert!(text.contains("100M of 100M set aside"));
        assert_eq!(world, before);
        let other = World::new(&content, CountryId("BOR".into()), 17).unwrap();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                assert!(panel.show(ui, &content, &other).is_none());
            });
        });
        assert!(panel.plan.is_none());
        let old = Content::debt_bundled().unwrap();
        let old_world = World::new(&old, CountryId("GBR".into()), 17).unwrap();
        assert!(
            panel
                .prepare(&old, &old_world, &"income_tax".into(), 31)
                .is_err()
        );
    }
    #[test]
    fn treasury_shows_actual_cash_tradeoffs_and_release_at_both_scales() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-cash-management-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        for active in [false, true] {
            if active {
                world
                    .issue(
                        &content,
                        Action::HoldCash {
                            target: Money(100),
                            days: sim_core::DaySpan::new(90),
                        },
                    )
                    .unwrap();
            }
            let before = world.clone();
            for scale in [1.0, 1.4] {
                let ctx = crate::screens::kit::test_context();
                ctx.set_zoom_factor(scale);
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1100.0 / scale, 940.0 / scale),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            assert!(Panel::default().show(ui, &content, &world).is_none());
                        });
                    },
                );
                let text = output
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        egui::Shape::Text(t) => Some(t.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(text.contains("Save up for a decision"));
                assert!(text.contains("may go unpaid"));
                assert!(text.contains("funds reserved for projects"));
                assert!(text.contains(if active {
                    "Release 100M"
                } else {
                    "Public approval\n-3"
                }));
                for shape in &output.shapes {
                    if let egui::Shape::Text(t) = &shape.shape
                        && t.galley.text().contains(if active {
                            "Release 100M"
                        } else {
                            "Set cash aside"
                        })
                    {
                        assert!(
                            t.pos.y + t.galley.size().y <= 940.0 / scale,
                            "decision clipped at {scale}"
                        );
                    }
                }
            }
            assert_eq!(world, before);
        }
    }
}
