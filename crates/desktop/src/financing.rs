use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;

/// Called only by the owner-only treasury workspace.
pub fn show(ui: &mut Ui, content: &Content, world: &World, money: &mut i64) -> Option<Action> {
    let country = world.player_country();
    let state = country.financing.as_ref()?;
    let definition = content.country(&world.player)?;
    let term = content
        .finance
        .as_ref()
        .and_then(|rules| rules.maturity_days);
    let mut action = None;
    heading(ui, "Borrowing authority & debt");
    if term.is_some() {
        let due = state.principal_due_through(world.day).0;
        let upcoming = state
            .principal_due_through(CampaignDay::new(world.day.units().saturating_add(30)))
            .0
            - due;
        if due > 0 {
            entry(ui, "Loans overdue", exact(due), theme::BAD);
        }
        entry(
            ui,
            "Loans due in 30 days",
            exact(upcoming),
            if upcoming > 0 {
                theme::WARN
            } else {
                theme::MUTED
            },
        );
    }
    if let Some(request) = &state.pending {
        theme::card(ui, |ui| {
            ui.lead(format!("Loan #{} awaits a decision", request.id.0));
            entry(ui, "Amount", exact(request.amount.0), theme::PARCHMENT);
            entry(
                ui,
                "Decision",
                theme::long_date(request.decision_day),
                theme::PARCHMENT,
            );
            ui.fine(format!(
                "Approved by {}. The money cannot be spent until then, and your backing, the debt limit and the lender's cash are checked again on the day.",
                request.authority.0
            ));
            if ui.button("Cancel pending loan").clicked() {
                action = Some(Action::CancelBorrow {
                    request: request.id,
                });
            }
        });
    }
    let largest = (definition.gdp.units() / 10).max(1);
    ui.horizontal_wrapped(|ui| {
        ui.label("Amount");
        ui.add(
            egui::DragValue::new(money)
                .range(1..=largest)
                .speed((definition.gdp.units() / 10000).max(1) as f64)
                .custom_formatter(|value, _| exact(value as i64)),
        )
        .on_hover_text("Drag, or click to type a figure in millions");
        for (label, share) in [("0.5% GDP", 200), ("1%", 100), ("5%", 20), ("10%", 10)] {
            if ui.small_button(label).clicked() {
                *money = (definition.gdp.units() / share).clamp(1, largest);
            }
        }
    });
    cells(ui, 2, 230.0, |ui, side| {
        theme::card(ui, |ui| {
            if side == 0 {
                ui.lead("Borrow");
                match world.preview_borrowing(content, &world.player, Money(*money)) {
                    Ok(preview) => {
                        entry(ui, "Interest", "4% a year", theme::PARCHMENT);
                        entry(
                            ui,
                            "Decision",
                            if preview.consent_days.units() == 0 {
                                "at once".into()
                            } else {
                                format!("in {} days", preview.consent_days.units())
                            },
                            theme::PARCHMENT,
                        )
                        .on_hover_text(format!(
                            "{} · {}",
                            plain_rules(&preview.route),
                            theme::long_date(preview.decision_day)
                        ));
                        entry(
                            ui,
                            "Repay by",
                            term.map_or_else(
                                || "no fixed date".into(),
                                |term| {
                                    theme::long_date(CampaignDay::new(
                                        preview.decision_day.units() + term.units(),
                                    ))
                                },
                            ),
                            theme::PARCHMENT,
                        );
                        if theme::primary_button(
                            ui,
                            true,
                            if preview.consent_days.units() == 0 {
                                "Issue loan"
                            } else {
                                "Request loan"
                            },
                        )
                        .clicked()
                        {
                            action = Some(Action::Borrow {
                                amount: Money(*money),
                            });
                        }
                    }
                    Err(reason) => {
                        ui.line(format!("Unavailable: {reason}"));
                    }
                }
            } else {
                ui.lead("Repay");
                entry(ui, "Debt", theme::money(country.debt.0), theme::WARN)
                    .on_hover_text(exact(country.debt.0));
                entry(
                    ui,
                    "Free cash",
                    theme::money(country.available_cash().0),
                    theme::PARCHMENT,
                )
                .on_hover_text(exact(country.available_cash().0));
                entry(
                    ui,
                    "Interest saved per year",
                    theme::money((*money).min(country.debt.0) / 25),
                    theme::GOOD,
                );
                if ui
                    .button("Repay debt")
                    .on_hover_text("Oldest loans are repaid first.")
                    .clicked()
                {
                    action = Some(Action::Repay {
                        amount: Money(*money),
                    });
                }
            }
        });
    });
    Drawer::new("Emergency borrowing")
        .icon("warning")
        .aside("costs support", theme::BAD)
        .show(ui, |ui| {
            callout(
                ui,
                theme::WARN,
                "Take the money without asking. The council and the lender's limits still apply, and everyone will be angry.",
            );
            match world.preview_emergency_borrowing(content, &world.player, Money(*money)) {
                Ok(rule) => {
                    entry(ui, "You receive now", exact(*money), theme::GOOD);
                    for (label, cost) in [
                        ("Public approval", rule.approval_cost),
                        ("Support in the legislature", rule.legislative_cost),
                        ("Backing of the elite", rule.elite_cost),
                        ("Backing of the council", rule.council_cost),
                    ] {
                        entry(ui, label, format!("-{cost}"), theme::BAD);
                    }
                    entry(
                        ui,
                        "Before you can do it again",
                        format!("{} days", rule.cooldown_days.units()),
                        theme::PARCHMENT,
                    );
                    if ui.button("Take contested loan with these costs").clicked() {
                        action = Some(Action::EmergencyBorrow {
                            amount: Money(*money),
                        });
                    }
                }
                Err(reason) => {
                    ui.line(reason);
                }
            }
        });
    Drawer::new("Loans outstanding")
        .icon("list")
        .aside(state.instruments.len().to_string(), theme::MUTED)
        .show(ui, |ui| {
            for loan in &state.instruments {
                let origin = match &loan.origin {
                    DebtOrigin::OpeningCalibration => "Debt you inherited",
                    DebtOrigin::AcceptedRequest { contested: false } => "Approved loan",
                    DebtOrigin::AcceptedRequest { contested: true } => "Emergency loan",
                    DebtOrigin::Bond { .. } => "Bond",
                };
                let overdue = loan
                    .maturity_day
                    .is_some_and(|day| day <= world.day && loan.outstanding.0 > 0);
                entry(
                    ui,
                    &format!(
                        "#{} · {origin} · {}",
                        loan.id.0,
                        loan.maturity_day.map_or_else(
                            || "no fixed date".into(),
                            |day| format!(
                                "{} {}",
                                if overdue { "overdue since" } else { "due" },
                                theme::long_date(day)
                            )
                        )
                    ),
                    exact(loan.outstanding.0),
                    if overdue {
                        theme::BAD
                    } else {
                        theme::PARCHMENT
                    },
                )
                .on_hover_text(format!(
                    "Borrowed {} on {} from {}. Repaid at maturity so far: {}.",
                    exact(loan.original_principal.0),
                    theme::long_date(loan.issued_day),
                    loan.creditor.0,
                    exact(loan.maturity_repaid.unwrap_or(Money(0)).0)
                ));
            }
            ui.fine("All loans charge a fixed 4% a year. Opening debt is a scenario estimate, not a record of real bond issues.");
        });
    Drawer::new("Interest & repayment rules")
        .icon("book")
        .show(ui, |ui| {
            if let Some(interest) = &state.interest_accrual {
                ui.line("Interest is 4% a year, counted daily (actual/365). Fractions carry over without compounding.");
                entry(
                    ui,
                    "Interest charged so far",
                    exact(interest.whole_assessed().0),
                    theme::PARCHMENT,
                );
                entry(
                    ui,
                    "Interest paid",
                    exact(interest.paid.0),
                    theme::PARCHMENT,
                );
                entry(
                    ui,
                    "Interest unpaid",
                    exact(country.arrears_external.0),
                    if country.arrears_external.0 > 0 {
                        theme::BAD
                    } else {
                        theme::MUTED
                    },
                );
                if let Some(last) = &interest.last {
                    entry(
                        ui,
                        &format!("Due on {}", theme::long_date(last.day)),
                        exact(last.amount_due.0),
                        theme::PARCHMENT,
                    )
                    .on_hover_text(format!(
                        "Charged on {} of debt.",
                        exact(last.principal.0)
                    ));
                }
                ui.fine(format!(
                    "Unsettled fraction {}/{} of 1m credits. It becomes payable once it reaches a whole million.",
                    interest.remainder, INTEREST_DENOMINATOR
                ));
            }
            if let Some(term) = term {
                ui.line(format!("New loans fall due {term} days after the money arrives. Repayment comes out of free national cash, before interest and purchases. Refinancing means asking for another loan."));
            }
            ui.line("What you cannot repay stays on as overdue debt.");
        });
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carried_interest_screen_reports_actual_payments_and_fraction_at_two_scales() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-interest-accrual-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("COR".into()), 17).unwrap();
        world.advance(&content, sim_core::DaySpan::new(3)).unwrap();
        let before = world.hash();
        for scale in [1.0, 1.4] {
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0 / scale, 940.0 / scale),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        assert!(show(ui, &content, &world, &mut 1000).is_none());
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
            for text in [
                "actual/365",
                "Interest charged so far\n10M",
                "Interest paid\n10M",
                "Unsettled fraction 3,499,600/3,650,000",
                "4 January 2000",
                "Due on 4 January 2000\n3M",
            ] {
                assert!(labels.contains(text), "{text} at {scale}");
            }
        }
        assert_eq!(world.hash(), before);
    }
    #[test]
    fn dated_debt_screen_exposes_maturity_and_refinancing_limits_without_issuing_commands() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-debt-maturities-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("COR".into()), 17).unwrap();
        world
            .issue(
                &content,
                Action::Borrow {
                    amount: Money(1000),
                },
            )
            .unwrap();
        let hash = world.hash();
        for scale in [1.0, 1.4] {
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0 / scale, 940.0 / scale),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        assert!(show(ui, &content, &world, &mut 1000).is_none());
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
                "180 days after the money arrives",
                "Loans due in 30 days\n0M",
                "asking for another loan",
                "29 June 2000",
            ] {
                assert!(labels.contains(expected), "{expected} at scale {scale}");
            }
        }
        assert_eq!(world.hash(), hash);
    }
}
