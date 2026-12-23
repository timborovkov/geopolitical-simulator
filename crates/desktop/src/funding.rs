use crate::charts::{Chart, Series};
use crate::{screens::kit::*, theme};
use eframe::egui::Ui;
use sim_core::*;

/// Warn when backing is too weak to borrow. True once the player asks to fix it.
pub fn blocked(ui: &mut Ui, content: &Content, world: &World) -> bool {
    if !world
        .governing_rules(content, &world.player)
        .is_ok_and(|government| {
            government
                .check(world.player_country(), "borrow", 0)
                .is_err()
        })
        || content.policy(&"coalition".into()).is_none()
    {
        return false;
    }
    callout(
        ui,
        theme::WARN,
        "Your backing is too weak to borrow. Win support first.",
    );
    ui.button("Win more support").clicked()
}

/// Treasury calls this only after its foreign-information guard.
pub fn show(ui: &mut Ui, content: &Content, world: &World, amount: i64, chart: &mut Chart) {
    let country = world.player_country();
    let pending = country
        .financing
        .as_ref()
        .and_then(|state| state.pending.as_ref());
    let loan = pending
        .map(|request| LoanAssumption {
            amount: request.amount,
            decision_day: request.decision_day,
        })
        .or_else(|| {
            world
                .preview_borrowing(content, &world.player, Money(amount))
                .ok()
                .map(|preview| LoanAssumption {
                    amount: preview.amount,
                    decision_day: preview.decision_day,
                })
        });
    let horizon = loan
        .map_or(90, |loan| {
            ((loan.decision_day).units() - world.day.units() + 30).max(90)
        })
        .min(MAX_DAY - world.day.units())
        .min(365);
    let outlook = match world.funding_outlook(content, horizon, loan) {
        Ok(outlook) => outlook,
        Err(error) => {
            ui.line(error);
            return;
        }
    };
    ui.lead(format!("The next {horizon} days, if nothing changes"));
    entry(
        ui,
        "Uncommitted cash",
        exact(outlook.available_cash.0),
        theme::PARCHMENT,
    );
    let mean = |numerator: f64| numerator / f64::from(INTEREST_DENOMINATOR);
    entry(
        ui,
        "Average daily balance",
        outlook.interest_accrual.as_ref().map_or_else(
            || signed_money(outlook.daily_balance.0),
            |i| format!("{:+.4}M", mean(i.national_daily_numerator as f64)),
        ),
        if outlook.daily_balance.0 < 0 {
            theme::BAD
        } else {
            theme::GOOD
        },
    );
    if let Some(interest) = &outlook.interest_accrual {
        entry(
            ui,
            "Interest due",
            exact(interest.without_loan_due.0),
            theme::BAD,
        );
        if outlook.loan.is_some() {
            entry(
                ui,
                "Interest due with the loan",
                exact(interest.if_approved_due.0),
                theme::BAD,
            );
        }
    }
    if content
        .finance
        .as_ref()
        .is_some_and(|rules| rules.maturity_days.is_some())
    {
        entry(
            ui,
            "Loans to repay",
            exact(outlook.principal_due.0),
            theme::WARN,
        );
        if outlook.loan.is_some() {
            entry(
                ui,
                "Loans to repay with the new one",
                exact(outlook.conditional_principal_due.0),
                theme::WARN,
            );
        }
    }
    match outlook.covered_days {
        Some(days) => callout(
            ui,
            if days < 30 { theme::BAD } else { theme::WARN },
            format!("Free cash runs out after {days} days. Pending loans are not counted."),
        ),
        None => callout(
            ui,
            theme::GOOD,
            format!("No funding gap in the next {horizon} days, as long as conditions hold."),
        ),
    };
    if country
        .cash_management
        .as_ref()
        .is_some_and(|s| s.active().is_some())
    {
        callout(
            ui,
            theme::INFO,
            format!(
                "{} is set aside and left out of this forecast.",
                theme::money(country.retained_cash().0)
            ),
        );
    }
    if country.arrears.0 > 0 {
        callout(
            ui,
            theme::WARN,
            format!(
                "{} in unpaid bills comes on top of this forecast.",
                theme::money(country.arrears.0)
            ),
        );
    }
    if let Some(loan) = outlook.loan {
        let rate = outlook.interest_accrual.as_ref().map_or_else(
            || exact(outlook.additional_daily_interest.0),
            |i| format!("{:.4}M", mean(i.additional_daily_numerator as f64)),
        );
        ui.line(format!(
            "{} {} on {}, costing {rate} a day in interest.",
            if pending.is_some() {
                "Pending loan:"
            } else {
                "Loan being compared:"
            },
            theme::money(loan.amount.0),
            theme::long_date(loan.decision_day)
        ));
        if outlook
            .points
            .iter()
            .find(|point| point.day.units() + 1 == loan.decision_day.units())
            .is_some_and(|before| before.without_loan.0 < 0)
        {
            callout(
                ui,
                theme::BAD,
                "Cash runs out before this loan is decided. Cut spending, raise revenue or consider emergency borrowing.",
            );
        }
    } else {
        ui.line("No ordinary loan is available to compare.");
    }
    let line = |label: &str, value: fn(&FundingPoint) -> i64| Series {
        label: label.into(),
        points: outlook
            .points
            .iter()
            .map(|point| (point.day.units(), value(point) as f64))
            .collect(),
    };
    let mut series = vec![line("Without a new loan", |p| p.without_loan.0)];
    if outlook.loan.is_some() {
        series.push(line("With this loan", |p| p.if_approved.0));
    }
    chart.show_funding_forecast(ui, &series);
    ui.fine("A forecast, not a promise. It holds today's policies and receipts steady and leaves out shocks, price changes, unpaid bills and programmes still being built. It counts loans falling due but keeps interest at today's rate, so it slightly overstates later interest. Money below zero is a gap you must fund. Local government money is excluded.");
}
