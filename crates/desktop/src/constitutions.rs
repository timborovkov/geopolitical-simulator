use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;

pub struct Panel {
    target: Regime,
    contested: bool,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            target: Regime::Parliamentary,
            contested: false,
        }
    }
}
impl Panel {
    /// Institutions workspace calls this only for the controlled government.
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Action> {
        let rules = content.constitutions.as_ref()?;
        if rules.contested.is_none() {
            self.contested = false;
        }
        let country = world.player_country();
        let state = country.constitution.as_ref()?;
        let mut action = None;
        ui.line(format!(
            "{} since {}. Accounts and debts carry over if you change it.",
            state.regime.label(),
            theme::long_date(state.since)
        ));
        if let Some(request) = &state.pending {
            theme::card(ui, |ui| {
                ui.lead(format!(
                    "{} to {}",
                    request.from.label(),
                    request.target.label()
                ));
                if request.contested {
                    pill(ui, "Contested", theme::BAD);
                }
                entry(
                    ui,
                    "Decision",
                    theme::long_date(request.decision_day),
                    theme::PARCHMENT,
                );
                entry(ui, "Paid", exact(request.upfront.0), theme::WARN);
                entry(
                    ui,
                    "In reserve",
                    exact(request.reserved.0),
                    theme::PARCHMENT,
                );
                ui.fine("Backing is checked again on the day. The fee is gone either way, and you must wait before trying again.");
                if ui.button("Withdraw constitutional request").clicked() {
                    action = Some(Action::CancelConstitution {
                        request: request.id,
                    });
                }
            });
        }
        egui::ComboBox::from_label("New form of government")
            .selected_text(self.target.label())
            .show_ui(ui, |ui| {
                for template in &rules.templates {
                    ui.selectable_value(
                        &mut self.target,
                        template.regime.clone(),
                        format!("{} · {}", template.regime.label(), template.title),
                    );
                }
            });
        if rules.contested.is_some() {
            ui.checkbox(&mut self.contested, "Force it through")
                .on_hover_text(
                    "Skips the lawful route. You still need enough raw power, money and time.",
                );
        }
        if let Ok(route) = rules.route(self.contested) {
            let legislature = !self.contested
                && world.governing_rules(content, &world.player).ok()?.route
                    == DecisionRoute::Legislature;
            ui.lead("You need");
            if legislature {
                requirement(
                    ui,
                    "Support in the legislature",
                    country.legislative_support,
                    route.legislative_threshold,
                );
            } else {
                requirement(
                    ui,
                    "Backing of the elite",
                    country.elite_support,
                    route.elite_threshold,
                );
            }
            requirement(
                ui,
                "Backing of the council",
                country.council_support,
                route.council_threshold,
            );
            requirement(
                ui,
                "Public approval",
                country.approval,
                route.approval_threshold,
            );
            ui.lead("It costs");
            entry(
                ui,
                "Time to decide",
                format!("{} days", route.days),
                theme::PARCHMENT,
            );
            price(
                ui,
                &[
                    ("Public approval", route.approval_cost),
                    ("Support in the legislature", route.legislative_cost),
                    ("Backing of the elite", route.elite_cost),
                    ("Backing of the council", route.council_cost),
                ],
            );
        }
        if self.contested {
            callout(
                ui,
                theme::WARN,
                "This breaks the constitution. If it works, you pay the political costs above.",
            );
        }
        match world.preview_constitution(content, &world.player, &self.target, self.contested) {
            Ok(preview) => {
                entry(ui, "Pay now", exact(preview.upfront.0), theme::WARN);
                entry(
                    ui,
                    "Hold in reserve",
                    exact(preview.reserved.0),
                    theme::PARCHMENT,
                );
                if theme::primary_button(
                    ui,
                    true,
                    if self.contested {
                        "Force the change"
                    } else {
                        "Propose the change"
                    },
                )
                .on_hover_text(format!(
                    "Decided on {}",
                    theme::long_date(preview.decision_day)
                ))
                .clicked()
                {
                    action = Some(Action::Reconstitute {
                        target: self.target.clone(),
                        contested: self.contested,
                    });
                }
            }
            Err(reason) => {
                callout(ui, theme::WARN, format!("Cannot propose: {reason}"));
            }
        }
        if let Some(template) = rules.template(&self.target) {
            ui.fine(format!(
                "Afterwards, decisions pass by: {}. New democracies vote within a year.",
                decision_rule(&template.government)
            ));
        }
        ui.fine("Programmes already funded continue. Unapproved ones face the new government's rules, and any pending loan request is cancelled. These rules are a scenario simplification.");
        Drawer::new("Past changes").icon("clock").show(ui, |ui| {
            if state.history.is_empty() {
                ui.line("No changes in this campaign.");
            }
            for change in state.history.iter().rev() {
                entry(
                    ui,
                    &format!("{} to {}", change.from.label(), change.to.label()),
                    format!(
                        "{}{}",
                        date(change.day),
                        if change.contested {
                            " · contested"
                        } else {
                            ""
                        }
                    ),
                    if change.contested {
                        theme::BAD
                    } else {
                        theme::PARCHMENT
                    },
                );
            }
        });
        action
    }
}
