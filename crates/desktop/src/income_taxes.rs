use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;
fn ratio(bps: u64) -> String {
    format!("{}.{:02}%", bps / 100, bps % 100)
}
fn percent(bps: u32) -> String {
    ratio(u64::from(bps))
}
fn income_table(
    ui: &mut Ui,
    key: (&str, bool),
    definition: &CountryDefinition,
    rows: &[(&HouseholdGroupId, &IncomeTaxAssessment, Money)],
    last_column: &str,
) {
    egui::ScrollArea::horizontal().id_salt(key).show(ui, |ui| {
        egui::Grid::new((key, "grid")).striped(true).show(ui, |ui| {
            for label in ["Group", "Income", "vs GDP per person", "Due", last_column] {
                ui.lead(label);
            }
            ui.end_row();
            for (group, assessment, paid) in rows {
                ui.line(&definition.household(group).expect("cohort").name);
                ui.line(assessment.gross.0.to_string());
                ui.line(ratio(assessment.annualised_reference_bps));
                ui.line(assessment.potential.0.to_string());
                ui.line(paid.0.to_string());
                ui.end_row();
            }
        });
    });
}
/// Called only inside the host's owner-information guard; rendering issues no command.
pub fn show(ui: &mut Ui, content: &Content, world: &World, draft: Option<i32>) -> bool {
    let Some(rules) = &content.income_taxes else {
        return false;
    };
    let c = world.player_country();
    let d = content.country(&world.player).expect("country");
    let mut review = false;
    Drawer::new("Income tax bands")
        .icon("coins")
        .id_salt(("income-bands", draft.is_some()))
        .show(ui, |ui| {
            let standard = draft.unwrap_or(c.tax);
            ui.line(format!("Standard rate {}% now{}. The state manages to collect {}% of what is due.",c.tax,draft.map_or(String::new(),|v|format!(", {v}% in this plan")),c.administration));
            ui.fine("Each band taxes only the income inside it. Bands are measured against opening GDP per person. Wages from the state and welfare are not taxed.");
            egui::Grid::new(("income-band-schedule", draft.is_some())).striped(true).show(ui, |ui| {
                for label in ["Band", "Income vs GDP per person", "Rate"] { ui.lead(label); }
                ui.end_row();
                for (index, band) in rules.bands.iter().enumerate() {
                    let lower = percent(band.lower_gdp_per_resident_bps.units());
                    let range = rules.bands.get(index + 1).map_or(format!("{lower} and above"), |next| format!("{lower} to {}", percent(next.lower_gdp_per_resident_bps.units())));
                    ui.line(&band.id.0);
                    ui.line(range);
                    ui.line(percent(rules.marginal_rate_bps(band, standard).expect("validated band").units()));
                    ui.end_row();
                }
            });
            ui.lead("Expected at this rate · millions a day");
            match world.preview_income_taxes(content, &world.player, standard) {
                Ok(rows) => {
                    let display: Vec<_> = rows.iter().map(|(group,a)| (group,a,a.collectible)).collect();
                    income_table(ui, ("income-tax-projection", draft.is_some()), d, &display, "Collected");
                    ui.line(format!("About {} a day, if the economy holds steady.", theme::money(rows.iter().map(|(_,a)|a.collectible.0).sum::<i64>())));
                }
                Err(reason) => { ui.line(reason); }
            }
            if let Some(report) = &c.income_tax_report {
                ui.lead(format!("Collected on {} at {}%", theme::long_date(report.day), report.standard_rate));
                ui.line(format!("{} of {} due. Households keep the rest; it is not owed to you later.", theme::money(report.paid().0), theme::money(report.potential().0)));
                let display: Vec<_> = report.groups.iter().map(|line| (&line.group, &line.assessment, line.paid)).collect();
                income_table(ui, ("income-tax-actual", draft.is_some()), d, &display, "Paid");
                Drawer::new("By band").id_salt(("income-slices",draft.is_some())).show(ui,|ui| {
                    for line in &report.groups {
                        let name=&d.household(&line.group).expect("cohort").name;
                        ui.lead(format!("{name}: {} a day before tax",theme::money(line.assessment.gross.0)));
                        for slice in &line.assessment.slices {
                            entry(ui,&slice.band.0,format!("{} a year at {}",exact(slice.annual_base.0),percent(slice.marginal_rate_bps.units())),theme::PARCHMENT);
                        }
                    }
                });
            } else {
                ui.line("Advance one day to see what was collected.");
            }
            if draft.is_none() && ui.button("Change the standard rate").clicked() { review = true; }
            ui.fine("Bands are fixed by the scenario and illustrative, not historical tax law. Your policy changes the standard rate.");
        });
    ui.add_space(4.0);
    review
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marginal_rates_and_dated_withholding_are_read_only_at_two_scales() {
        for scale in [1.0, 1.4] {
            let content = Content::from_json(include_str!(
                "../../../data/synthetic-income-bands-test.json"
            ))
            .unwrap();
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            world.advance(&content, sim_core::DaySpan::new(1)).unwrap();
            let hash = world.hash();
            let ctx = crate::screens::kit::themed_context();
            ctx.set_zoom_factor(scale);
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let draw = |i: egui::RawInput| {
                ctx.run(i, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        assert!(!show(ui, &content, &world, Some(30)));
                    });
                })
            };
            let output = draw(input.clone());
            let header = output
                .shapes
                .iter()
                .find_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape {
                        (t.galley.text() == "Income tax bands")
                            .then(|| t.pos + t.galley.size() / 2.0)
                    } else {
                        None
                    }
                })
                .expect("worksheet header");
            for pressed in [true, false] {
                let mut i = input.clone();
                i.events = vec![
                    egui::Event::PointerMoved(header),
                    egui::Event::PointerButton {
                        pos: header,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                draw(i);
            }
            let output = draw(input);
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
            assert!(labels.contains("60.00%"));
            assert!(labels.contains("Collected on 2 January 2000"));
            assert!(labels.contains("Expected at this rate"));
            assert!(labels.contains("not owed to you later"));
            assert!(labels.contains("vs GDP per person"));
            assert_eq!(world.hash(), hash);
        }
    }
}
