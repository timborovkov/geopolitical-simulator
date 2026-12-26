//! The budget: what the state takes in and pays in a year, and how both moved.
use super::*;

/// A year at the pace of the last weeks, for the treasury's page.
pub(crate) fn budget(ui: &mut Ui, world: &World) {
    let me = world.player.0.as_str();
    let Some(e) = state(world).map(|s| &s.economy) else {
        return;
    };
    let (Some(l), Some(book)) = (e.lands.get(me), e.books.get(me)) else {
        return;
    };
    let f = &l.flows;
    let year = ECO_WEEKS;
    let interest = world.countries[&world.player].report.interest.0 * ECO_MILLION * 365;
    let income = [
        ("Tax on pay", f.tax_wages * year, "Rate", l.taxes.wages),
        (
            "Tax on goods sold",
            f.tax_goods * year,
            "Rate",
            l.taxes.goods,
        ),
        ("Payroll tax", f.tax_payroll * year, "Rate", l.taxes.payroll),
        (
            "Tax on dividends",
            f.tax_dividends() * year,
            "Rate",
            l.taxes.dividends,
        ),
        ("Duties at the border", f.duties * year, "", 0),
        ("State businesses", f.state_gains * year, "", 0),
    ];
    let mut outlays = [
        ("Pensions and benefits", f.transfers * year),
        ("Health", f.health * year),
        ("Schools and universities", f.schools * year),
        ("Offices, police and courts", f.offices * year),
        ("Defence", f.forces * year),
        ("New building", f.sites * year),
        ("Upkeep of public buildings", f.upkeep * year),
        ("Goods for the reserve", f.stored * year),
        ("Subsidies to businesses", f.grants * year),
        ("Interest", interest),
    ];
    let taken: i64 = income.iter().map(|r| r.1).sum();
    outlays.sort_by_key(|r| -r.1);
    let paid: i64 = outlays.iter().map(|r| r.1).sum();
    ui.columns(2, |cells| {
        let ui = &mut cells[0];
        ui.label(
            RichText::new("Income a year")
                .font(bold(14.0))
                .color(BRASS_BRIGHT),
        );
        for (name, v, word, rate) in income.iter().filter(|r| r.1 != 0) {
            let response = fact(ui, name, &cash(*v), GOOD);
            if !word.is_empty() {
                response.on_hover_text(format!(
                    "{word}: {}. The tax setting moves all rates together.",
                    yearly(*rate)
                ));
            }
        }
        fact(ui, "Together", &cash(taken), PARCHMENT);
        let ui = &mut cells[1];
        ui.label(
            RichText::new("Spending a year")
                .font(bold(14.0))
                .color(BRASS_BRIGHT),
        );
        for (name, v) in outlays.iter().filter(|r| r.1 != 0) {
            let part = v * 100 / paid.max(1);
            fact(ui, name, &cash(*v), BAD).on_hover_text(format!("{part}% of all spending"));
        }
        fact(ui, "Together", &cash(paid), PARCHMENT);
    });
    let gap = taken - paid;
    let output = (f.gdp * ECO_WEEKS).max(1);
    fact(
        ui,
        if gap < 0 { "Deficit" } else { "Surplus" },
        &format!(
            "{} ({} of output)",
            cash(gap.abs()),
            yearly(gap.abs() / (output / ECO_ONE).max(1))
        ),
        sign_color(gap),
    )
    .on_hover_text(
        "At the pace of the last weeks. Programmes, wars and other single decisions come on top.",
    );
    let line = |pick: fn(&EcoPast) -> i64, now: i64| -> Vec<f32> {
        let past = book.past.iter().map(pick);
        past.chain([now / ECO_MILLION])
            .map(|v| (v * ECO_WEEKS) as f32)
            .collect()
    };
    let mut lines = [
        (line(|p| p.taxes, f.taxes), GOOD),
        (line(|p| p.outlays, f.outlays), BAD),
    ];
    let all = lines.iter().flat_map(|l| l.0.iter().copied());
    let (by, unit) = crate::sums::step(f64::from(all.fold(0.0, f32::max)));
    for v in lines.iter_mut().flat_map(|l| l.0.iter_mut()) {
        *v *= by as f32;
    }
    chart(ui, &lines, None, 0.0);
    key(
        ui,
        &[
            (&format!("Taxes, {unit} a year"), GOOD),
            ("Spending without interest", BAD),
        ],
    );
}
