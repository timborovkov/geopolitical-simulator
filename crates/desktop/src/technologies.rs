use crate::{screens::kit::*, theme};
use eframe::egui::{RichText, Ui};
use sim_core::*;

/// The policy workspace has already enforced its controlled-government view.
pub fn show(ui: &mut Ui, content: &Content, world: &World, policy: &PolicyId) {
    if content.technologies.is_none() {
        return;
    }
    match world.policy_technology_eligibility(content, &world.player, policy) {
        Ok(requirements) => {
            for requirement in requirements {
                let (color, status) = if !requirement.country_eligible {
                    (theme::BAD, "not open to your country".into())
                } else if !requirement.date_eligible {
                    (
                        theme::WARN,
                        format!("available from {}", requirement.available_from),
                    )
                } else {
                    (theme::GOOD, "available".into())
                };
                ui.horizontal(|ui| {
                    ui.label(theme::icon_text("cpu", 15.0, color));
                    ui.label(RichText::new(format!("{}: {status}", requirement.name)).color(color));
                })
                .response
                .on_hover_text("Technology this programme needs. Dates are set by the scenario.");
            }
        }
        Err(error) => {
            callout(ui, theme::WARN, error);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    #[test]
    fn policy_prerequisites_distinguish_date_availability_and_create_no_orders_at_two_scales() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-technology-eligibility-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        for day in [0, 30] {
            if day > world.day.units() {
                world
                    .advance(&content, sim_core::DaySpan::new(day - world.day.units()))
                    .unwrap();
            }
            let hash = world.hash();
            for scale in [1.0, 1.4] {
                let ctx = crate::screens::kit::test_context();
                ctx.set_zoom_factor(scale);
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1200.0 / scale, 900.0 / scale),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default()
                            .show(ctx, |ui| show(ui, &content, &world, &"energy".into()));
                    },
                );
                let labels = output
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
                assert!(labels.contains("Grid planning"));
                assert!(labels.contains("Grid planning: available"));
                if day == 0 {
                    assert!(labels.contains("from 2000-01-31"));
                } else {
                    assert!(!labels.contains("from 2000-01-31"));
                    assert!(labels.ends_with("Grid planning: available"));
                }
            }
            assert_eq!(world.hash(), hash);
        }
    }
}
