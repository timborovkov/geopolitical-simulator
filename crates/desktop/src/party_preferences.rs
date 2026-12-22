//! Public authored positions are separate from the owner's operating-policy report.
use crate::{screens::kit::*, theme};
use eframe::egui;
use sim_core::*;

pub fn show_reference(ui: &mut egui::Ui, content: &Content, country: &CountryId) {
    if content.party_preferences.is_none() {
        return;
    }
    Drawer::new("Party positions").show(ui, |ui| reference_body(ui, content, country));
}
fn reference_body(ui: &mut egui::Ui, content: &Content, country: &CountryId) {
    let Some(rules) = &content.party_preferences else {
        return;
    };
    let Some(definition) = content.country(country) else {
        return;
    };
    ui.line("What each party wants for tax, services and welfare. More dots mean it matters more to them.");
    if let Some(rule) = rules.influences.iter().find(|r| &r.country == country) {
        ui.fine(format!("Straying from what your partners want can cost up to {} points of support in the legislature, or {} from a ruling party's leadership.", rule.legislative_max_penalty, rule.party_leadership_max_penalty));
    }
    for profile in rules.profiles.iter().filter(|p| &p.country == country) {
        let Some(party) = definition.party(&profile.party) else {
            continue;
        };
        ui.lead(&party.name).on_hover_text(format!(
            "Positions: {:?} · {} / {} · {}",
            profile.quality, profile.source, profile.source_version, profile.party.0
        ));
        for position in &profile.positions {
            let unit = if position.policy == "income_tax" {
                "%"
            } else {
                "% of GDP"
            };
            let weight = "•".repeat(position.importance.clamp(0, 5) as usize);
            let (wanted, color) = match &position.preferred {
                Some(range) => (
                    format!("{} to {}{unit}", range.min, range.max),
                    theme::PARCHMENT,
                ),
                None => ("Unknown".into(), theme::MUTED),
            };
            entry(
                ui,
                &format!("{} {weight}", policy_name(content, &position.policy)),
                wanted,
                color,
            )
            .on_hover_text(format!("Importance {}", position.importance));
        }
    }
    ui.fine(format!(
        "Scenario estimates ({} / {}), separate from ideology labels. Unknown positions put no pressure on you.",
        rules.source, rules.source_version
    ));
}
pub fn show_owned(ui: &mut egui::Ui, content: &Content, world: &World) {
    if content.party_preferences.is_none() {
        return;
    }
    match world.party_alignment_for(
        content,
        &world.player,
        &FiscalTargets::current(world.player_country()),
    ) {
        Ok(Some(report)) => alignment_body(ui, content, &report),
        Ok(None) => {}
        Err(reason) => {
            ui.line(format!("Party alignment unavailable: {reason}"));
        }
    }
}
fn alignment_body(ui: &mut egui::Ui, content: &Content, report: &PartyAlignmentReport) {
    ui.lead("How your policies sit with your backers");
    if let Some(metric) = report.metric {
        entry(
            ui,
            &format!("Lost {}", metric.label()),
            format!("{} of {} points", report.penalty, report.max_penalty),
            if report.penalty > 0 {
                theme::BAD
            } else {
                theme::GOOD
            },
        )
        .on_hover_text(format!(
            "Counts policies in force, at each monthly review. We know {}.{:02}% of the positions that matter.",
            report.known_positions_bps.units() / 100,
            report.known_positions_bps.units() % 100
        ));
        for row in &report.parties {
            let name = content
                .country(&report.country)
                .and_then(|c| c.party(&row.party))
                .map_or(row.party.0.as_str(), |p| p.name.as_str());
            entry(
                ui,
                name,
                row.distance_bps.map_or_else(
                    || "views unknown".into(),
                    |distance| {
                        format!(
                            "{}.{:02}% from your policies",
                            distance.units() / 100,
                            distance.units() % 100
                        )
                    },
                ),
                if row.weight > 0 {
                    theme::PARCHMENT
                } else {
                    theme::MUTED
                },
            )
            .on_hover_text(format!("Weight in government: {}", row.weight));
        }
    } else {
        ui.line("Parties only advise under your form of government.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_reference_and_owned_alignment_are_read_only_and_keep_unknowns_at_two_scales() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-party-preferences-test.json"
        ))
        .unwrap();
        let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        let before = world.hash();
        for scale in [1.0, 1.4] {
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            for id in ["AUR", "BOR", "COR"] {
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1280.0 / scale, 1000.0 / scale),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            reference_body(ui, &content, &CountryId(id.into()))
                        });
                    },
                );
                let text: String = output
                    .shapes
                    .iter()
                    .filter_map(|s| {
                        if let egui::Shape::Text(t) = &s.shape {
                            Some(t.galley.text())
                        } else {
                            None
                        }
                    })
                    .collect();
                assert!(text.contains("Scenario estimates"));
                assert!(text.contains("•"));
                if id == "BOR" {
                    assert!(text.contains("Unknown"));
                }
                for private in [
                    "Treasury",
                    "Household cash",
                    "AI review",
                    "How your policies sit with your backers",
                ] {
                    assert!(!text.contains(private));
                }
            }
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280.0 / scale, 1000.0 / scale),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| show_owned(ui, &content, &world));
                },
            );
            assert!(output.shapes.iter().any(
                |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().starts_with("0 of "))
            ));
        }
        assert_eq!(world.hash(), before);
    }
}
