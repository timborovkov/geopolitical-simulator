//! The reading pile, and what is known of one country.
use super::*;

/// "40–55", or one number when it is certain.
pub(in crate::grand) fn range(e: &Estimate, subject: Subject) -> String {
    let show = |v: i64| match subject {
        Subject::Treasury => theme::dollars(v),
        Subject::Readiness => format!("{v}%"),
        _ => v.to_string(),
    };
    if e.exact() {
        show(e.low)
    } else {
        format!("{} to {}", show(e.low), show(e.high))
    }
}
fn subject_icon(subject: Subject) -> &'static str {
    match subject {
        Subject::Army => "jeep",
        Subject::Navy => "boat",
        Subject::Air => "airplane",
        Subject::Readiness => "shield",
        Subject::Treasury => "coins",
    }
}
/// Estimates with their margin, confidence and age.
pub(super) fn figures(ui: &mut Ui, world: &World, target: &CountryId) {
    let Some(first) = world.estimate(target, Subject::Army) else {
        return;
    };
    ui.add_space(4.0);
    caption(ui, "Estimates");
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for subject in Subject::ALL {
            let Some(e) = world.estimate(target, *subject) else {
                continue;
            };
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 19.0), Sense::hover());
            let p = ui.painter();
            let y = rect.center().y;
            glyph(
                p,
                Pos2::new(rect.left() + 8.0, y),
                subject_icon(*subject),
                14.0,
                MUTED,
            );
            let at = p.text(
                Pos2::new(rect.right(), y),
                Align2::RIGHT_CENTER,
                range(&e, *subject),
                bold(13.5),
                PARCHMENT,
            );
            line(
                p,
                Pos2::new(rect.left() + 22.0, y),
                Align2::LEFT_CENTER,
                subject.label(),
                body(13.5),
                MUTED,
                at.left() - rect.left() - 28.0,
            );
        }
    });
    let age = world.day.units().saturating_sub(first.day.units());
    note(
        ui,
        format!(
            "Confidence: {} ({}%). {}",
            confidence_word(first.confidence),
            first.confidence,
            if age < 31 {
                "Fresh.".to_owned()
            } else {
                format!("{} old.", span(age))
            }
        ),
    );
}
fn report_row(ui: &mut Ui, content: &Content, world: &World, r: &IntelReport) {
    ui.horizontal(|ui| {
        theme::flag(ui, &r.about.0, 18.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(
                egui::Label::new(
                    RichText::new(r.kind.title())
                        .font(bold(14.5))
                        .color(if r.kind.urgent() { WARN } else { PARCHMENT }),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(world.report_text(content, r))
                        .font(body(13.5))
                        .color(PARCHMENT),
                )
                .wrap(),
            );
            note(
                ui,
                format!(
                    "{}. The evidence is {}.",
                    short_date(r.day),
                    confidence_word(r.confidence)
                ),
            );
        });
    });
}
impl Office {
    pub(super) fn reports(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let e = &state.statecraft.espionage;
        theme::section(ui, "Reports");
        note(
            ui,
            format!(
                "Written about countries where you see at least {REPORT_COVERAGE}%. A report can be wrong. Better analysts are wrong less often."
            ),
        );
        if e.reports.is_empty() {
            empty(ui, "binoculars", "Nothing on the desk yet.");
        }
        let mut outcome = None;
        for r in e.reports.iter().rev() {
            theme::card(ui, |ui| report_row(ui, content, world, r));
        }
        let me = &world.player;
        let cases: Vec<&EspionageCase> = e.cases.iter().filter(|c| &c.holder == me).collect();
        theme::section(ui, "Evidence you hold");
        if cases.is_empty() {
            empty(ui, "scales", "No proof against anybody.");
        }
        for c in cases {
            let (_, response) = row(ui, 6.0, &c.against.0, false);
            if response.clicked() {
                outcome = Some(Outcome::OpenDiplomacy(c.against.clone()));
            }
            ui.horizontal(|ui| {
                theme::flag(ui, &c.against.0, 18.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(
                        egui::Label::new(
                            RichText::new(c.kind.label())
                                .font(bold(14.0))
                                .color(PARCHMENT),
                        )
                        .wrap(),
                    );
                    note(
                        ui,
                        format!(
                            "Weight {} of 100, worth showing until {}.{}",
                            c.weight,
                            short_date(c.until),
                            if c.forged() {
                                " Forged by your service."
                            } else {
                                ""
                            }
                        ),
                    );
                });
            });
        }
        outcome
    }
}
/// The part of another power's page that is about what you know of it.
pub fn section(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
) -> Option<Outcome> {
    let state = state(world)?;
    let me = &world.player;
    theme::section(ui, "Intelligence");
    let coverage = world.coverage(me, other);
    theme::meter(
        ui,
        coverage as f32 / 100.0,
        coverage_color(coverage),
        &format!("You see {coverage}%"),
    )
    .on_hover_ui(|ui| {
        ui.set_max_width(290.0);
        reasons(
            ui,
            "What you see of this country",
            &format!("{coverage}%"),
            coverage_color(coverage),
            &world.coverage_parts(me, other),
        );
    });
    figures(ui, world, other);
    if let Some(r) = state
        .statecraft
        .espionage
        .reports
        .iter()
        .rev()
        .find(|r| &r.about == other)
    {
        report_row(ui, content, world, r);
    }
    if let Some(c) = world.espionage_case(me, other) {
        bullet(
            ui,
            "scales",
            INFO,
            &format!("You hold evidence: {}.", c.kind.label().to_lowercase()),
        );
    }
    let label = if world.network(me, other).is_some() {
        "Open the file on this country"
    } else {
        "Send agents or plan an operation"
    };
    order_response(ui, label, "detective", &Ok(Quote::default()), Tone::Plain)
        .clicked()
        .then(|| Outcome::OpenIntelligence(Some(other.clone())))
}
