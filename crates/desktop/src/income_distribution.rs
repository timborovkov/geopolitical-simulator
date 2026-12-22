use crate::{screens::kit::*, theme};
use eframe::egui::{self, Align2, Color32, Pos2, Stroke, Vec2};
use sim_core::*;

const CURVE: Color32 = theme::BRASS_BRIGHT;
const GRID: Color32 = theme::MUTED;

pub fn show(ui: &mut egui::Ui, content: &Content, world: &World, country: &CountryId) {
    if country != &world.player {
        return;
    }
    Drawer::new("Income distribution")
        .icon("chart")
        .id_salt(("income_distribution", &country.0))
        .show(ui, |ui| {
            if world.content_hash != content.hash() {
                ui.line("Income distribution requires the campaign's exact content.");
                return;
            }
            match group_income_distribution(&world.player_country().households) {
                Ok(Some(distribution)) => body(ui, content, country, world.day, &distribution),
                Ok(None) => { ui.line("Income shares are undefined when total disposable income is zero, a group has negative disposable income or income belongs to an empty group."); }
                Err(error) => { callout(ui, theme::WARN, error); }
            }
        });
}

fn name<'a>(content: &'a Content, country: &CountryId, group: &'a HouseholdGroupId) -> &'a str {
    content
        .country(country)
        .and_then(|c| c.households.iter().find(|h| &h.id == group))
        .map_or(group.0.as_str(), |definition| definition.name.as_str())
}

fn body(
    ui: &mut egui::Ui,
    content: &Content,
    country: &CountryId,
    day: CampaignDay,
    distribution: &GroupIncomeDistribution,
) {
    ui.lead(format!(
        "Gini {:.3} on {}",
        f64::from(distribution.group_mean_gini_bps.units()) / 10000.0,
        theme::long_date(day)
    ));
    ui.line("Across: share of people, poorest first. Up: their share of income after tax. The further the gold line sags below the grey one, the less equal the country.");
    let (outer, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().min(720.0), 250.0),
        egui::Sense::hover(),
    );
    let rect = outer.shrink2(Vec2::new(35.0, 25.0));
    let position = |population: u32, income: u32| {
        Pos2::new(
            rect.left() + rect.width() * population as f32 / 10000.0,
            rect.bottom() - rect.height() * income as f32 / 10000.0,
        )
    };
    for tick in [0, 5000, 10000] {
        let vertical = position(tick, 0);
        let horizontal = position(0, tick);
        ui.painter().line_segment(
            [vertical, position(tick, 10000)],
            Stroke::new(1.0_f32, theme::LINE),
        );
        ui.painter().line_segment(
            [horizontal, position(10000, tick)],
            Stroke::new(1.0_f32, theme::LINE),
        );
        ui.painter().text(
            vertical + Vec2::new(0.0, 5.0),
            Align2::CENTER_TOP,
            format!("{}%", tick / 100),
            theme::body(11.5),
            GRID,
        );
        ui.painter().text(
            horizontal - Vec2::new(5.0, 0.0),
            Align2::RIGHT_CENTER,
            format!("{}%", tick / 100),
            theme::body(11.5),
            GRID,
        );
    }
    ui.painter().line_segment(
        [position(0, 0), position(10000, 10000)],
        Stroke::new(1.0_f32, theme::MUTED),
    );
    let mut points = vec![position(0, 0)];
    points.extend(
        distribution
            .boundaries
            .iter()
            .map(|point| position(point.population_share.units(), point.income_share.units())),
    );
    ui.painter().add(egui::Shape::line(
        points.clone(),
        Stroke::new(2.5_f32, CURVE),
    ));
    for point in &points {
        ui.painter().circle_filled(*point, 3.5, CURVE);
    }
    if let Some(pointer) = response.hover_pos()
        && let Some(boundary) = distribution.boundaries.iter().min_by(|a, b| {
            position(a.population_share.units(), a.income_share.units())
                .distance_sq(pointer)
                .total_cmp(
                    &position(b.population_share.units(), b.income_share.units())
                        .distance_sq(pointer),
                )
        })
    {
        let marker = position(
            boundary.population_share.units(),
            boundary.income_share.units(),
        );
        ui.painter()
            .circle_stroke(marker, 6.0, Stroke::new(1.5_f32, theme::PARCHMENT));
        response.on_hover_ui(|ui| {
            ui.lead(format!("Up to {}", name(content, country, &boundary.group)));
            ui.line(format!(
                "{} people ({:.2}%) share {}m a day ({:.2}%)",
                boundary.cumulative_population.0,
                f64::from(boundary.population_share.units()) / 100.0,
                boundary.cumulative_income.0,
                f64::from(boundary.income_share.units()) / 100.0
            ));
            ui.line(format!(
                "This group averages {:.2} per person per day",
                boundary.disposable_income.0 as f64 * 1_000_000.0 / boundary.population.0 as f64
            ));
        });
    }
    ui.fine("Simulated from group averages, not a household survey; inequality within each group is unobserved.");
    for point in &distribution.boundaries {
        entry(
            ui,
            name(content, country, &point.group),
            format!(
                "{:.2} each per day",
                point.disposable_income.0 as f64 * 1_000_000.0 / point.population.0 as f64
            ),
            theme::PARCHMENT,
        )
        .on_hover_text(format!(
            "Up to and including this group: {} people ({:.2}%) and {} a day ({:.2}%).",
            count(point.cumulative_population.0),
            f64::from(point.population_share.units()) / 100.0,
            exact(point.cumulative_income.0),
            f64::from(point.income_share.units()) / 100.0
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chart_opens_with_real_pointer_input_at_both_scales_and_foreign_data_stays_hidden() {
        let content = Content::business_finance_bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world.advance(&content, DaySpan::new(1)).unwrap();
        let before = persistence::encode(&world, &content).unwrap();
        for scale in [1.0, 1.4] {
            let ctx = crate::screens::kit::themed_context();
            ctx.set_zoom_factor(scale);
            ctx.style_mut(|style| style.animation_time = 0.0);
            let render = |events| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        events,
                        screen_rect: Some(egui::Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(1280.0 / scale, 800.0 / scale),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default()
                            .show(ctx, |ui| show(ui, &content, &world, &world.player));
                    },
                )
            };
            let _ = render(vec![]);
            let closed = render(vec![]);
            let header = closed
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text)
                        if text.galley.text().contains("Income distribution") =>
                    {
                        Some(text.pos + Vec2::new(10.0, 6.0))
                    }
                    _ => None,
                })
                .expect("visible chart header");
            for pressed in [true, false] {
                let _ = render(vec![
                    egui::Event::PointerMoved(header),
                    egui::Event::PointerButton {
                        pos: header,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
            }
            let opened = render(vec![]);
            let labels = opened
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some(text.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n");
            for label in [
                "share of income after tax",
                "50%",
                "each per day",
                "inequality within each group is unobserved",
            ] {
                assert!(labels.contains(label), "{scale}: {label}: {labels}");
            }
            let foreign = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    show(ui, &content, &world, &CountryId("USA".into()))
                });
            });
            assert!(!foreign.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text) if text.galley.text().contains("Income distribution"))));
        }
        assert_eq!(persistence::encode(&world, &content).unwrap(), before);
    }
}
