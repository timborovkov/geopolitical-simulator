//! A guide derived from the controlled government's real records. Navigation
//! and time requests return to the normal client; this view cannot issue orders.
use crate::Tab;
use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;

pub enum Navigation {
    Open(Tab),
    Draft { policy: PolicyId, value: i32 },
    Advance(DaySpan),
}
#[derive(Default)]
pub struct Panel {
    selected: Option<CommitmentId>,
    latest_seen: Option<CommitmentId>,
}
/// The monthly average the top bar shows, where the campaign keeps one. It reads
/// zero until the first monthly tax receipts are in.
fn steady_balance(content: &Content, world: &World) -> Option<i64> {
    world.strategy.as_ref()?;
    if crate::guidance::explain::first_month(content, world) {
        return Some(0);
    }
    Some(world.average_daily_balance(content))
}
fn suggestion(content: &Content, world: &World) -> Option<(PolicyId, i32, String)> {
    let c = world.player_country();
    let forecast = world.funding_outlook(content, 0, None).ok()?;
    let balance = steady_balance(content, world).unwrap_or(forecast.daily_balance.0);
    let government = world.governing_rules(content, &world.player).ok()?;
    let backing_blocked = if government.route == DecisionRoute::Legislature {
        c.legislative_support < government.threshold
    } else {
        c.elite_support < government.threshold
    } || c.council_support < government.council_threshold;
    let candidate = if backing_blocked {
        (
            "coalition",
            1,
            "You lack the backing to pass anything. Win support first.".into(),
        )
    } else if c.report.energy_coverage < 90 && c.energy_capacity < 200 {
        (
            "energy",
            1,
            format!(
                "Only {}% of energy needs were met yesterday. New power plants would help.",
                c.report.energy_coverage
            ),
        )
    } else if c.report.food_coverage < 90 && c.food_capacity < 200 {
        (
            "agriculture",
            1,
            format!(
                "Only {}% of food needs were met yesterday. Growing more would help, if people can afford it.",
                c.report.food_coverage
            ),
        )
    } else if balance < 0 && c.tax < 45 {
        (
            "income_tax",
            (c.tax + 3).min(45),
            "You spend more than you raise. See what a higher income tax would do.".into(),
        )
    } else if c.administration < 100 {
        ("administration", 1, "The state misses part of the tax it is owed. A better civil service would collect more.".into())
    } else {
        return None;
    };
    let (policy, value, reason) = candidate;
    let policy = PolicyId::from(policy);
    content.policy(&policy).map(|_| (policy, value, reason))
}
impl Panel {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        own: bool,
    ) -> Option<Navigation> {
        heading(ui, "One policy, start to finish");
        if !own {
            ui.line("This guide follows your own government.");
            return ui
                .button("Return to my government")
                .clicked()
                .then_some(Navigation::Open(Tab::Guide));
        }
        let mut navigation = None;
        let country = world.player_country();
        if world.day == content.start_day().expect("validated bookmark") {
            ui.lead("1 · Get your first report");
            ui.line(
                "Everything so far is an estimate. Advance one day to see real money and supplies.",
            );
            if ui.button("Advance one day").clicked() {
                navigation = Some(Navigation::Advance(DaySpan::new(1)));
            }
            return navigation;
        }
        let records: Vec<_> = country
            .commitments
            .iter()
            .flatten()
            .filter(|record| {
                world
                    .journal_entry(&record.proposal_command)
                    .is_some_and(|entry| {
                        !entry.ai && !entry.developer && entry.command.issuer == world.player
                    })
            })
            .collect();
        ui.lead(format!(
            "1 · Read the situation · {}",
            theme::long_date(world.day)
        ));
        entry(
            ui,
            "Energy needs met",
            format!("{}%", country.report.energy_coverage),
            theme::grade(country.report.energy_coverage, 80, 90),
        );
        entry(
            ui,
            "Food needs met",
            format!("{}%", country.report.food_coverage),
            theme::grade(country.report.food_coverage, 80, 90),
        );
        entry(
            ui,
            "Approval",
            format!("{}%", country.approval),
            theme::grade(country.approval, 40, 50),
        );
        entry(
            ui,
            "Free cash",
            theme::money(country.available_cash().0),
            theme::PARCHMENT,
        );
        if country.arrears.0 > 0 {
            entry(
                ui,
                "Unpaid bills",
                theme::money(country.arrears.0),
                theme::BAD,
            );
        }
        if let Some(balance) = steady_balance(content, world) {
            if !crate::guidance::explain::first_month(content, world) {
                entry(
                    ui,
                    "Daily balance",
                    signed_money(balance),
                    if balance < 0 { theme::BAD } else { theme::GOOD },
                );
            }
        } else if let Ok(outlook) = world.funding_outlook(content, 0, None) {
            let balance = outlook.interest_accrual.as_ref().map_or_else(
                || format!("{:+}", outlook.daily_balance.0),
                |i| {
                    format!(
                        "{:+.1}",
                        i.national_daily_numerator as f64 / f64::from(INTEREST_DENOMINATOR)
                    )
                },
            );
            entry(
                ui,
                "Daily balance, forecast",
                format!("{balance}M"),
                if outlook.daily_balance.0 < 0 {
                    theme::BAD
                } else {
                    theme::GOOD
                },
            );
        }
        if let Some(financing) = &country.financing
            && content
                .finance
                .as_ref()
                .is_some_and(|rules| rules.maturity_days.is_some())
        {
            entry(
                ui,
                "Overdue loans",
                theme::money(financing.principal_due_through(world.day).0),
                theme::PARCHMENT,
            )
            .on_hover_text("The five-year review asks for none.");
        }
        ui.horizontal_wrapped(|ui| {
            for (label, tab) in [
                ("Society", Tab::Society),
                ("Treasury", Tab::Treasury),
                ("Government", Tab::Politics),
            ] {
                if ui.button(label).clicked() {
                    navigation = Some(Navigation::Open(tab));
                }
            }
        });
        ui.add_space(4.0);
        if records.last().is_none_or(|record| {
            matches!(
                record.stage(),
                CommitmentStage::Withdrawn | CommitmentStage::Refused
            )
        }) {
            ui.lead("2 · Pick a policy");
            if let Some((policy, value, reason)) = suggestion(content, world) {
                ui.line(reason);
                match world.preview(content, &world.player, &policy, value) {
                    Ok(preview) => {
                        ui.line(format!(
                            "{} would cost {} and take {} days.",
                            policy_name(content, &policy),
                            theme::money(preview.cost.0),
                            preview.delay.units()
                        ));
                    }
                    Err(reason) => {
                        ui.line(format!("You cannot do this yet: {reason}."));
                        if content.cash_management.is_some() {
                            ui.line("If money is the problem, the treasury can save up for it, at some cost to approval.");
                            if ui.button("Open the treasury").clicked() {
                                navigation = Some(Navigation::Open(Tab::Treasury));
                            }
                        }
                    }
                }
                if ui
                    .button(format!("Look at {}", policy_name(content, &policy)))
                    .clicked()
                {
                    navigation = Some(Navigation::Draft {
                        policy: policy.clone(),
                        value,
                    });
                }
            } else {
                ui.line("Nothing is pressing. Pick any policy you like.");
            }
            if ui.button("Browse policies").clicked() {
                navigation = Some(Navigation::Open(Tab::Policies));
            }
            ui.fine("Only a suggestion. Your priorities may differ.");
        } else {
            ui.lead("2 · You have made a decision");
            if ui.button("Pick another policy").clicked() {
                navigation = Some(Navigation::Open(Tab::Policies));
            }
        }
        if content.legislation.is_some() {
            ui.line("Some policies need a law first.");
            if ui.button("See laws").clicked() {
                navigation = Some(Navigation::Open(Tab::Politics));
            }
        }
        ui.add_space(4.0);
        ui.lead("3 · Follow the work");
        if records.is_empty() {
            ui.line(if country.commitments.is_none() {
                "This older campaign keeps no programme records. Follow it in the chronicle."
            } else {
                "No programme is accepted yet. Looking costs nothing."
            });
            return navigation;
        }
        let latest = records.last().map(|record| record.id);
        if latest != self.latest_seen {
            self.selected = latest;
            self.latest_seen = latest;
        }
        if self
            .selected
            .is_none_or(|id| !records.iter().any(|record| record.id == id))
        {
            self.selected = records.last().map(|record| record.id);
        }
        let selected = self.selected.unwrap();
        egui::ComboBox::from_id_salt("guided-programme")
            .selected_text(format!("Programme #{}", selected.0))
            .show_ui(ui, |ui| {
                for record in records.iter().rev() {
                    let name = content
                        .policy(&record.project.policy)
                        .map_or(record.project.policy.as_str(), |policy| {
                            policy.name.as_str()
                        });
                    ui.selectable_value(
                        &mut self.selected,
                        Some(record.id),
                        format!("#{} · {name} · {:?}", record.id.0, record.stage()),
                    );
                }
            });
        let record = records
            .iter()
            .find(|record| Some(record.id) == self.selected)
            .unwrap();
        let name = content
            .policy(&record.project.policy)
            .map_or(record.project.policy.as_str(), |policy| {
                policy.name.as_str()
            });
        ui.line(format!(
            "{} · {:?} · {} paid",
            name,
            record.stage(),
            theme::money(record.paid.0)
        ));
        let operation = record
            .milestones
            .iter()
            .find(|milestone| milestone.stage == CommitmentStage::Operating);
        if operation.is_none() {
            if matches!(
                record.stage(),
                CommitmentStage::Withdrawn | CommitmentStage::Refused
            ) {
                ui.line("This programme never started. Try another.");
            } else if let Some(project) = country.project(&record.id) {
                let next = if project.stage == PolicyStage::AwaitingConsent {
                    project.consent_day
                } else {
                    project.due_day
                };
                let note = if project.stage == PolicyStage::AwaitingConsent {
                    "It can still be refused, and nothing changes until the work is done."
                } else {
                    "Approved. Nothing changes until the work is done."
                };
                ui.line(format!(
                    "{}. Decision {}, ready {}, {}m in reserve. {note}",
                    project.stage.label(),
                    theme::long_date(project.consent_day),
                    theme::long_date(project.due_day),
                    project.reserved.0
                ));
                if next > world.day
                    && ui
                        .button(format!("Advance to {}", theme::long_date(next)))
                        .clicked()
                {
                    navigation = Some(Navigation::Advance(DaySpan::new(
                        ((next).units() - world.day.units()).min(365),
                    )));
                }
            }
        } else if let Some(operation) = operation {
            ui.line(format!(
                "Running since {}. It changed:",
                theme::long_date(operation.day)
            ));
            for effect in &record.direct_effects {
                entry(
                    ui,
                    super::commitments::effect_label(&effect.field),
                    format!("{} to {}", effect.before, effect.after),
                    theme::GOOD,
                );
            }
            if let Some(evaluation) = &record.evaluation {
                ui.add_space(4.0);
                ui.lead(format!(
                    "4 · Judge the results · {}",
                    theme::long_date(evaluation.day)
                ));
                if let Some(before) = &evaluation.before {
                    egui::ScrollArea::horizontal()
                        .id_salt("guided-review-table-scroll")
                        .show(ui, |ui| {
                            egui::Grid::new("guided-observed-review")
                                .striped(true)
                                .show(ui, |ui| {
                                    for title in ["Measure", "Before", "After"] {
                                        ui.lead(title);
                                    }
                                    ui.end_row();
                                    for (label, first, last) in [
                                        (
                                            "Revenue (M a day)",
                                            before.revenue.0,
                                            evaluation.after.revenue.0,
                                        ),
                                        (
                                            "Spending (M a day)",
                                            before.spending.0 + before.interest.0,
                                            evaluation.after.spending.0
                                                + evaluation.after.interest.0,
                                        ),
                                        (
                                            "Energy needs met (%)",
                                            i64::from(before.energy_coverage),
                                            i64::from(evaluation.after.energy_coverage),
                                        ),
                                        (
                                            "Food needs met (%)",
                                            i64::from(before.food_coverage),
                                            i64::from(evaluation.after.food_coverage),
                                        ),
                                        (
                                            "Supply shock",
                                            i64::from(before.shock),
                                            i64::from(evaluation.after.shock),
                                        ),
                                        (
                                            "Approval (%)",
                                            i64::from(evaluation.approval_before),
                                            i64::from(evaluation.approval_after),
                                        ),
                                    ] {
                                        ui.line(label);
                                        ui.line(first.to_string());
                                        ui.line(last.to_string());
                                        ui.end_row();
                                    }
                                });
                        });
                } else {
                    ui.line("No figures from before this programme.");
                }
                ui.fine(format!("{} other programmes finished in the same period. Prices, shocks and other policies also moved these figures, so do not credit them all to this one.",evaluation.other_deliveries));
                callout(
                    ui,
                    theme::GOOD,
                    "That is the whole cycle. Now pick your next problem.",
                );
            } else if let Some(day) = record.review_due {
                ui.line(format!(
                    "Results are reviewed on {}.",
                    theme::long_date(day)
                ));
                if day > world.day
                    && ui
                        .button(format!(
                            "Advance to the review on {}",
                            theme::long_date(day)
                        ))
                        .clicked()
                {
                    navigation = Some(Navigation::Advance(DaySpan::new(
                        (day).units() - world.day.units(),
                    )));
                }
            }
        }
        if ui.button("See all programmes").clicked() {
            navigation = Some(Navigation::Open(Tab::Policies));
        }
        navigation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn statutory_guidance_is_specific_to_supported_owned_campaigns_without_issuing_orders() {
        for content in [
            Content::bundled().unwrap(),
            Content::statistical_history_bundled().unwrap(),
        ] {
            let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
            world.advance(&content, DaySpan::new(1)).unwrap();
            let before = world.clone();
            for scale in [1., 1.4] {
                let own = render(&mut Panel::default(), &world, &content, true, scale);
                assert_eq!(own.contains("See laws"), content.legislation.is_some());
                let foreign = render(&mut Panel::default(), &world, &content, false, scale);
                assert!(!foreign.contains("See laws"));
                assert_eq!(world, before);
            }
        }
    }
    fn fixture() -> Content {
        Content::from_json(include_str!("../../../data/synthetic-commitment-test.json")).unwrap()
    }
    fn render(
        panel: &mut Panel,
        world: &World,
        content: &Content,
        own: bool,
        scale: f32,
    ) -> String {
        let ctx = crate::screens::kit::test_context();
        ctx.set_zoom_factor(scale);
        let hash = world.hash();
        let mut labels = String::new();
        for offset in [0.0, 10000.0] {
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
                        egui::ScrollArea::vertical()
                            .vertical_scroll_offset(offset)
                            .show(ui, |ui| {
                                assert!(panel.show(ui, content, world, own).is_none());
                            });
                    });
                },
            );
            labels.push_str(
                &output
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
                    .join("\n"),
            );
        }
        assert_eq!(world.hash(), hash);
        labels
    }

    #[test]
    fn walkthrough_follows_real_consent_operation_and_review_at_two_scales() {
        let content = fixture();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        let mut panel = Panel::default();
        for scale in [1.0, 1.4] {
            assert!(render(&mut panel, &world, &content, true, scale).contains("Advance one day"));
        }
        world.advance(&content, sim_core::DaySpan::new(1)).unwrap();
        for scale in [1.0, 1.4] {
            assert!(
                render(&mut panel, &world, &content, true, scale)
                    .contains("No programme is accepted yet")
            );
        }
        world
            .issue(
                &content,
                Action::Enact {
                    policy: "energy".into(),
                    value: 1,
                },
            )
            .unwrap();
        let project = world.player_country().projects[0].clone();
        for scale in [1.0, 1.4] {
            let text = render(&mut panel, &world, &content, true, scale);
            assert!(text.contains(&format!(
                "Advance to {}",
                theme::long_date(project.consent_day)
            )));
            assert!(text.contains("nothing changes until the work is done"));
            assert!(!text.contains("Running since"));
        }
        world
            .advance(
                &content,
                sim_core::DaySpan::new((project.consent_day).units() - world.day.units()),
            )
            .unwrap();
        for scale in [1.0, 1.4] {
            let text = render(&mut panel, &world, &content, true, scale);
            assert!(text.contains("Approved. "));
            assert!(!text.contains("It can still be refused"));
        }
        world
            .advance(
                &content,
                sim_core::DaySpan::new((project.due_day).units() - world.day.units()),
            )
            .unwrap();
        let review = world.player_country().commitments.as_ref().unwrap()[0]
            .review_due
            .unwrap();
        for scale in [1.0, 1.4] {
            let text = render(&mut panel, &world, &content, true, scale);
            assert!(text.contains("80 to 95"));
            assert!(text.contains(&format!(
                "Advance to the review on {}",
                theme::long_date(review)
            )));
            assert!(!text.contains("That is the whole cycle"));
        }
        world
            .advance(
                &content,
                sim_core::DaySpan::new((review).units() - world.day.units()),
            )
            .unwrap();
        for scale in [1.0, 1.4] {
            let text = render(&mut panel, &world, &content, true, scale);
            for expected in [
                "Before",
                "After",
                "Supply shock",
                "do not credit them all",
                "That is the whole cycle",
            ] {
                assert!(text.contains(expected), "{expected} at scale {scale}");
            }
        }
        assert_eq!(persistence::replay(&world, &content).unwrap(), world);
    }
    #[test]
    fn withdrawn_and_foreign_views_never_claim_delivery_or_leak_private_report_data() {
        let content = fixture();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world.advance(&content, sim_core::DaySpan::new(1)).unwrap();
        world
            .issue(
                &content,
                Action::Enact {
                    policy: "energy".into(),
                    value: 1,
                },
            )
            .unwrap();
        let id = world.player_country().projects[0].id;
        world
            .issue(&content, Action::CancelCommitment { request: id })
            .unwrap();
        let mut panel = Panel::default();
        let text = render(&mut panel, &world, &content, true, 1.0);
        assert!(text.contains("never started"));
        assert!(!text.contains("Running since"));
        world
            .issue(
                &content,
                Action::Enact {
                    policy: "energy".into(),
                    value: 1,
                },
            )
            .unwrap();
        let replacement = world.player_country().projects.last().unwrap().id;
        let replacement_text = render(&mut panel, &world, &content, true, 1.0);
        assert_eq!(panel.selected, Some(replacement));
        assert!(!replacement_text.contains("never started"));
        let foreign = render(&mut panel, &world, &content, false, 1.0);
        assert!(foreign.contains("Return to my government"));
        for private in ["Free cash", "m paid", "5000m", "programme #"] {
            assert!(!foreign.contains(private));
        }
        assert_eq!(persistence::replay(&world, &content).unwrap(), world);
    }
}
