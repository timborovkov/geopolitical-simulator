use crate::{screens::kit::*, theme};
use eframe::egui::{self, Rect, Sense, Vec2};
use sim_core::*;
pub fn show(ui: &mut egui::Ui, content: &Content, world: &World, country: &CountryId) {
    if content.consumption.is_none() {
        return;
    }
    Drawer::new("Household spending & food")
        .icon("house")
        .show(ui, |ui| body(ui, content, world, country));
}
fn body(ui: &mut egui::Ui, content: &Content, world: &World, country: &CountryId) {
    let report = match world.consumption_report(
        content,
        Viewer::Government(world.player.clone()),
        country,
    ) {
        Ok(r) => r,
        Err(e) => {
            callout(ui, theme::WARN, e);
            return;
        }
    };
    let Some(receipt) = report.owned else {
        ui.line("Current household orders and payments are private to this government.");
        return;
    };
    let lines = receipt.groups;
    if lines.is_empty() {
        ui.line("Advance one day to see what households buy.");
        return;
    }
    ui.lead(format!(
        "What households bought on {}",
        theme::long_date(report.day)
    ));
    let (mut need, mut affordable, mut delivered, mut desired, mut planned, mut paid, mut kept) =
        (0_i64, 0_i64, 0_i64, 0_i128, 0_i128, 0_i128, 0_i128);
    egui::ScrollArea::horizontal().id_salt(("consumption_table",country.0.as_str())).show(ui,|ui|{
        egui::Grid::new("consumption_receipts").striped(true).show(ui,|ui|{
            for label in ["Group","Food need","Affordable","Delivered","Desired m","Plan m","Paid m","Kept m"]{ui.lead(label);}ui.end_row();
            for line in &lines{
                let p=&line.receipt;need+=p.food_need.units();affordable+=p.affordable_food.units();delivered+=p.delivered_food.units();desired+=i128::from(p.desired_spending.0);planned+=i128::from(p.planned_cash.0);paid+=i128::from(p.food_paid.0)+i128::from(p.other_paid.0);kept+=i128::from(p.cash_kept.0);
                ui.line(&line.name).on_hover_text(format!("Desired spending {}m; quoted food budget {}m; actual food payment {}m; other basket payment {}m.",p.desired_spending.0,p.food_budget.0,p.food_paid.0,p.other_paid.0));
                for value in [p.food_need.units(),p.affordable_food.units(),p.delivered_food.units(),p.desired_spending.0,p.planned_cash.0,p.food_paid.0+p.other_paid.0,p.cash_kept.0]{ui.line(value.to_string());}ui.end_row();
            }
        });
    });
    let supplied = receipt.food_supply.expect("settled food supply").units();
    entry(ui, "Food available", count(supplied), theme::PARCHMENT);
    entry(ui, "Food needed", count(need), theme::PARCHMENT);
    let poverty = need - affordable;
    let shortage = affordable - delivered;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width().max(1.), 18.), Sense::hover());
    let mut x = rect.left();
    for (quantity, color) in [
        (delivered, theme::GOOD),
        (poverty, theme::WARN),
        (shortage, theme::BAD),
    ] {
        let width = rect.width() * quantity as f32 / need.max(1) as f32;
        ui.painter().rect_filled(
            Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(width, rect.height())),
            0.,
            color,
        );
        x += width;
    }
    response.on_hover_text(format!(
        "Need {need} = delivered {delivered} + affordability gap {poverty} + supply gap {shortage}."
    ));
    entry(ui, "Delivered", count(delivered), theme::GOOD);
    entry(
        ui,
        "Could not afford (affordability gap)",
        count(poverty),
        theme::WARN,
    );
    entry(
        ui,
        "Not in the shops (supply gap)",
        count(shortage),
        theme::BAD,
    );
    entry(ui, "Wanted to spend", exact(desired), theme::MUTED);
    entry(ui, "Could spend", exact(planned), theme::PARCHMENT);
    entry(ui, "Actual payments", exact(paid), theme::PARCHMENT);
    entry(ui, "Cash kept", exact(kept), theme::PARCHMENT);
    if poverty > 0 {
        callout(
            ui,
            theme::WARN,
            "Some households could not afford enough food. Raise welfare, cut their tax or bring prices down.",
        );
    }
    if poverty > 0 && supplied < need {
        ui.line("There is also too little food to go round, so money alone will not fix it.");
    }
    if shortage > 0 {
        callout(
            ui,
            theme::WARN,
            "Households had the money, but the food was not there. Grow more, check import limits or build a reserve.",
        );
    }
    if poverty == 0 && shortage == 0 {
        ui.line("Everyone got the food they needed.");
    }
    ui.fine("Food is counted in game units and money in millions. Households only pay for food they receive, and keep the rest for tomorrow.");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn render(
        ctx: &egui::Context,
        c: &Content,
        w: &World,
        id: &CountryId,
        events: Vec<egui::Event>,
    ) -> String {
        let output = ctx.run(
            egui::RawInput {
                focused: true,
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(1100., 1400.),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| body(ui, c, w, id));
            },
        );
        output
            .shapes
            .iter()
            .filter_map(|s| {
                if let egui::Shape::Text(t) = &s.shape {
                    Some(t.galley.text().to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    #[test]
    fn actual_shortage_receipts_and_private_projection_render_read_only_at_both_scales() {
        let c = Content::consumption_bundled().unwrap();
        let mut w = World::new_scenario(
            &c,
            CountryId("GBR".into()),
            17,
            Scenario::FiscalSupplyCrisis,
        )
        .unwrap();
        w.advance(&c, DaySpan::new(1)).unwrap();
        let before = persistence::encode(&w, &c).unwrap();
        for scale in [1., 1.4] {
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let mut text = String::new();
            for _ in 0..3 {
                text = render(&ctx, &c, &w, &w.player, vec![]);
            }
            for label in [
                "Desired m",
                "Plan m",
                "Paid m",
                "Kept m",
                "supply gap",
                "Actual payments",
                "import limits",
            ] {
                assert!(text.contains(label), "{label}: {text}");
            }
            let foreign = render(&ctx, &c, &w, &CountryId("USA".into()), vec![]);
            assert!(foreign.contains("private to this government"));
            assert!(!foreign.contains("Actual payments"));
            assert!(!foreign.contains("Working households"));
        }
        assert_eq!(persistence::encode(&w, &c).unwrap(), before);
    }
    #[test]
    fn opening_receipts_wait_for_a_settled_day_without_inventing_orders() {
        let c = Content::consumption_bundled().unwrap();
        let w = World::new(&c, CountryId("GBR".into()), 17).unwrap();
        let before = persistence::encode(&w, &c).unwrap();
        let ctx = crate::screens::kit::test_context();
        let text = render(&ctx, &c, &w, &w.player, vec![]);
        assert!(text.contains("Advance one day"));
        assert!(!text.contains("Actual payments"));
        assert_eq!(persistence::encode(&w, &c).unwrap(), before);
    }
}
