use crate::{screens::kit::*, theme};
use eframe::egui::Ui;
use sim_core::*;
/// Owner-only workspace; published dates/results use the public report instead.
pub fn show(ui: &mut Ui, content: &Content, world: &World) -> Option<Action> {
    let rules = content.elections.as_ref()?;
    let country = world.player_country();
    let state = country.electoral_authority.as_ref()?;
    let mandate = rules.mandate(&world.player)?;
    let mut action = None;
    entry(
        ui,
        "Next election",
        country
            .next_election
            .filter(|day| *day <= CampaignDay::new(MAX_DAY))
            .map_or_else(|| "none scheduled".into(), theme::long_date),
        theme::PARCHMENT,
    )
    .on_hover_text(&mandate.title);
    entry(
        ui,
        "Regular term",
        format!("{} years", rules.regular_term_years),
        theme::PARCHMENT,
    );
    if let Some(case) = state.pending() {
        theme::card(ui, |ui| {
            ui.lead("Early election requested");
            entry(
                ui,
                "Decision",
                theme::long_date(case.decision_day),
                theme::PARCHMENT,
            );
            entry(
                ui,
                "Proposed election day",
                theme::long_date(case.vote_day),
                theme::PARCHMENT,
            );
            entry(ui, "Fee paid", exact(case.paid.0), theme::WARN);
            if ui
                .button("Withdraw request")
                .on_hover_text("You do not get the fee back.")
                .clicked()
            {
                action = Some(Action::WithdrawElectionRequest { request: case.id });
            }
        });
    }
    if let Some(case) = state.announced() {
        callout(
            ui,
            theme::INFO,
            format!(
                "Election called for {}. It cannot be withdrawn.",
                theme::long_date(case.vote_day)
            ),
        );
    }
    ui.lead("Call an early election");
    match world.preview_election(content, &world.player) {
        Ok(preview) => {
            entry(ui, "Fee, paid now", exact(preview.fee.0), theme::WARN);
            entry(
                ui,
                "Decision",
                theme::long_date(preview.decision_day),
                theme::PARCHMENT,
            );
            entry(
                ui,
                "Election day if approved",
                theme::long_date(preview.vote_day),
                theme::PARCHMENT,
            );
            if theme::primary_button(ui, true, "Request early election").clicked() {
                action = Some(Action::RequestElection);
            }
            ui.fine("The electoral authority checks your powers and backing again before it decides. A refusal keeps the fee.");
        }
        Err(reason) => {
            ui.line(format!("Not possible: {reason}"));
        }
    }
    Drawer::new("Past elections & requests")
        .icon("clock")
        .show(ui, |ui| {
            if state.cases.is_empty() && state.polls.is_empty() {
                ui.line("None in this campaign.");
            }
            for case in state.cases.iter().rev() {
                entry(
                    ui,
                    &format!("Request #{} · {:?}", case.id.0, case.status),
                    format!("for {}", theme::long_date(case.vote_day)),
                    theme::PARCHMENT,
                )
                .on_hover_text(format!(
                    "Proposed {}, decided {}, fee {}.",
                    theme::long_date(case.proposed_day),
                    theme::long_date(case.decision_day),
                    exact(case.paid.0)
                ));
            }
            let parties = &content.country(&world.player).expect("country").parties;
            let name = |id: &PartyId| {
                parties.iter().find(|p| &p.id == id).map_or_else(
                    || world.party_name(content, &world.player, id),
                    |p| p.name.clone(),
                )
            };
            for poll in state.polls.iter().rev() {
                ui.lead(format!(
                    "{} · {} governs",
                    theme::long_date(poll.day),
                    name(&poll.governing_party)
                ));
                if !poll.contested {
                    ui.line("Only one party stood.");
                }
                for (party, seats) in &poll.seats {
                    entry(ui, &name(party), format!("{seats} seats"), theme::PARCHMENT);
                }
            }
        });
    ui.fine(format!(
        "Requests take {} days to decide, then {} days of campaigning, at least {} days apart. These powers apply in: {}. Results use a 100-seat model without turnout or districts.",
        rules.decision_days.units(),
        rules.campaign_days.units(),
        rules.minimum_interval_days.units(),
        mandate.snap_forms.iter().map(Regime::label).collect::<Vec<_>>().join(", ")
    ));
    action
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    #[test]
    fn costed_election_preview_requires_an_explicit_order_and_announced_polls_have_no_withdrawal_control()
     {
        for scale in [1.0, 1.4] {
            let content =
                Content::from_json(include_str!("../../../data/synthetic-election-test.json"))
                    .unwrap();
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            world
                .advance(&content, sim_core::DaySpan::new(365))
                .unwrap();
            let expected = world.hash();
            let ctx = crate::screens::kit::test_context();
            ctx.set_zoom_factor(scale);
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let mut action = None;
            let output = ctx.run(input.clone(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    action = show(ui, &content, &world);
                });
            });
            assert!(action.is_none());
            assert_eq!(world.hash(), expected);
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text() == "50M"))
            );
            let position = output
                .shapes
                .iter()
                .find_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape
                        && t.galley.text() == "Request early election"
                    {
                        let center = t.pos + t.galley.size() / 2.0;
                        assert!(s.clip_rect.contains(center));
                        Some(center)
                    } else {
                        None
                    }
                })
                .unwrap();
            for pressed in [true, false] {
                let click = egui::RawInput {
                    events: vec![
                        egui::Event::PointerMoved(position),
                        egui::Event::PointerButton {
                            pos: position,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..input.clone()
                };
                let _ = ctx.run(click, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        action = show(ui, &content, &world);
                    });
                });
            }
            assert_eq!(action, Some(Action::RequestElection));
            assert_eq!(world.hash(), expected);
            world.issue(&content, action.take().unwrap()).unwrap();
            world.advance(&content, sim_core::DaySpan::new(7)).unwrap();
            let expected = world.hash();
            let output = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    action = show(ui, &content, &world);
                });
            });
            assert!(action.is_none());
            assert_eq!(world.hash(), expected);
            assert!(!output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains("Withdraw request"))));
        }
    }
}
