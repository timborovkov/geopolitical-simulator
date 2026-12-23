use crate::{screens::kit::*, theme};
use eframe::egui;
use sim_core::*;

pub fn show(ui: &mut egui::Ui, content: &Content, world: &World, id: &CountryId, viewer: Viewer) {
    let Ok(Some(report)) = world.demographic_report(content, viewer, id) else {
        return;
    };
    if let Some(latest) = report.published.last() {
        entry(
            ui,
            "Published population",
            people_exact(latest.population.0),
            theme::PARCHMENT,
        )
        .on_hover_text(format!(
            "Rounded to the nearest {} with statistical capacity at {}%.",
            people_exact(latest.resolution.0),
            latest.statistical_capacity
        ));
        entry(
            ui,
            "Census date",
            theme::long_date(latest.day),
            theme::PARCHMENT,
        );
        entry(
            ui,
            "Rounding range",
            format!(
                "{} to {}",
                people_exact(latest.lower.0),
                people_exact(latest.upper.0)
            ),
            theme::MUTED,
        )
        .on_hover_text("A measurement limit, not statistical confidence.");
    } else {
        ui.line("No census has been published yet.");
    }
    if let Some(groups) = report.owned_groups {
        let total = |stock: fn(&OwnedDemographicGroup) -> u64| {
            groups.iter().map(|g| u128::from(stock(g))).sum::<u128>() as u64
        };
        ui.lead(format!(
            "Your own count, {}",
            theme::long_date(report.as_of)
        ));
        for (label, value) in [
            ("Young, 0 to 14", total(|g| g.ages.young.0)),
            ("Working age, 15 to 64", total(|g| g.ages.working_age.0)),
            ("Older, 65 and over", total(|g| g.ages.older.0)),
            ("Households", total(|g| g.households.0)),
        ] {
            entry(ui, label, people_exact(value), theme::PARCHMENT);
        }
        if let Some(next) = report.next_attempt {
            entry(ui, "Next census", theme::long_date(next), theme::PARCHMENT)
                .on_hover_text("A better civil service gives a more precise census. With no capacity, nothing is published.");
        }
        for group in groups {
            let name = content
                .country(id)
                .and_then(|country| country.household(&group.group))
                .map_or(group.group.0.as_str(), |group| group.name.as_str());
            let flows = &group.flows;
            Drawer::new(format!("{name}: ages & changes"))
                .icon(group_icon(&group.group.0))
                .id_salt(("demographic-group", &group.group.0))
                .show(ui, |ui| {
                    for (label, value) in [
                        ("Young", group.ages.young.0),
                        ("Working age", group.ages.working_age.0),
                        ("Older", group.ages.older.0),
                        ("Households", group.households.0),
                    ] {
                        entry(ui, label, people_exact(value), theme::PARCHMENT);
                    }
                    ui.lead("Since the campaign began");
                    for (label, value) in [
                        ("Births", flows.births.0),
                        ("Deaths, young", flows.deaths.young.0),
                        ("Deaths, working age", flows.deaths.working_age.0),
                        ("Deaths, older", flows.deaths.older.0),
                        ("Reached working age", flows.into_working_age.0),
                        ("Reached 65", flows.into_older_age.0),
                        (
                            "People arriving",
                            flows.arrivals.total().expect("validated ages").0,
                        ),
                        (
                            "People leaving",
                            flows.departures.total().expect("validated ages").0,
                        ),
                        ("Households formed", flows.households_formed.0),
                        ("Households dissolved", flows.households_dissolved.0),
                        ("Households arriving", flows.arriving_households.0),
                        ("Households leaving", flows.departing_households.0),
                    ] {
                        entry(
                            ui,
                            label,
                            people_exact(value),
                            if value == 0 {
                                theme::MUTED
                            } else {
                                theme::PARCHMENT
                            },
                        );
                    }
                });
        }
        ui.fine(
            "Working age does not mean employed, and more people do not create jobs by themselves.",
        );
    }
    ui.fine(format!("Birth, death and ageing rates are scenario estimates, not national vital statistics ({} / {}).", report.source, report.source_version));
}
fn people_exact(value: u64) -> String {
    count(value as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn labels(output: egui::FullOutput) -> String {
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(t) => Some(t.galley.text()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    #[test]
    fn owned_population_balances_and_dated_public_estimates_stay_separate_at_two_scales() {
        let content = Content::demographic_bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world.advance(&content, DaySpan::new(20)).unwrap();
        let before = world.clone();
        for scale in [1., 1.4] {
            for viewer in [
                Viewer::Government(world.player.clone()),
                Viewer::Observer,
                Viewer::Government(CountryId("USA".into())),
            ] {
                let owner = viewer == Viewer::Government(world.player.clone());
                let ctx = crate::screens::kit::test_context();
                ctx.set_zoom_factor(scale);
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440. / scale, 1000. / scale),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            show(ui, &content, &world, &world.player, viewer.clone())
                        });
                    },
                );
                let text = labels(output);
                assert!(text.contains("Census date\n1 January 2000"));
                assert!(text.contains("Rounding range"));
                assert_eq!(text.contains("Your own count, 21 January 2000"), owner);
                assert_eq!(text.contains("Next census"), owner);
                assert_eq!(text.contains("ages & changes"), owner);
            }
        }
        assert_eq!(world, before);
    }
    #[test]
    fn population_chart_uses_published_dates_and_values_without_filling_unknown_history() {
        let content = Content::demographic_bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world.advance(&content, DaySpan::new(20)).unwrap();
        for id in [world.player.clone(), CountryId("USA".into())] {
            let series = super::super::charts::series(
                &world,
                &content,
                &id,
                super::super::charts::Metric::Population,
                365,
            )
            .unwrap();
            let reports = world
                .demographic_report(&content, Viewer::Observer, &id)
                .unwrap()
                .unwrap();
            assert_eq!(
                series.points,
                reports
                    .published
                    .iter()
                    .map(|p| (p.day.units(), p.population.0 as f64))
                    .collect::<Vec<_>>()
            );
            assert_eq!(series.points.len(), 1);
            let bounds = super::super::charts::population_intervals(&world, &content, &id, 365);
            assert_eq!(bounds.len(), 2);
            for (bound, upper) in bounds.iter().zip([false, true]) {
                assert_eq!(
                    bound.points,
                    reports
                        .published
                        .iter()
                        .map(|p| (
                            p.day.units(),
                            if upper { p.upper.0 } else { p.lower.0 } as f64
                        ))
                        .collect::<Vec<_>>()
                );
            }
            assert_ne!(series.points[0].1, world.countries[&id].population.0 as f64);
            assert!(
                super::super::charts::archived_series(
                    &world,
                    &content,
                    &id,
                    super::super::charts::Metric::Population,
                    365
                )
                .is_none()
            );
        }
        let old = Content::bundled().unwrap();
        let old_world = World::new(&old, world.player.clone(), 17).unwrap();
        assert!(
            super::super::charts::series(
                &old_world,
                &old,
                &world.player,
                super::super::charts::Metric::Population,
                365
            )
            .is_none()
        );
    }
}
