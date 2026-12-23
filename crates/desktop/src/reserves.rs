use crate::{screens::kit::*, theme};
use eframe::egui;
use sim_core::*;

pub fn show(ui: &mut egui::Ui, content: &Content, world: &World) -> Option<Action> {
    let rules = content.reserves.as_ref()?;
    let state = world.player_country().reserves.as_ref()?;
    let mut action = None;
    Drawer::new("National food & energy reserves")
        .icon("package")
        .show(ui, |ui| {
            ui.line("Buy food and energy abroad now, and store it for a bad day. Stocks cover shortages by themselves.");
            for good in [GoodKind::Energy, GoodKind::Food] {
                let (icon, name) = match good {
                    GoodKind::Energy => ("lightning", "Energy reserve"),
                    GoodKind::Food => ("grains", "Food reserve"),
                };
                heading(ui, name);
                let need = match world.reserve_supply(content, &world.player, good) {
                    Ok(Some(s)) => {
                        entry(ui, "Supply yesterday", count(s.civilian_supply), theme::PARCHMENT);
                        entry(ui, "Needed", count(s.physical_need), theme::PARCHMENT);
                        entry(
                            ui,
                            "Spare import capacity",
                            count(s.spare_import_capacity),
                            if s.spare_import_capacity > 0 {
                                theme::GOOD
                            } else {
                                theme::BAD
                            },
                        )
                        .on_hover_text(s.explanation());
                        s.physical_need
                    }
                    Ok(None) => {
                        ui.line("Advance one day to see supply and import capacity.");
                        0
                    }
                    Err(reason) => {
                        ui.line(reason);
                        0
                    }
                };
                let stored = state.stored(good);
                let full = need * i64::from(rules.capacity_days.units());
                theme::meter(
                    ui,
                    if full > 0 { stored as f32 / full as f32 } else { 0.0 },
                    theme::INFO,
                    &format!("National inventory {} units", count(stored)),
                )
                .on_hover_text(match good {
                    GoodKind::Energy => state.energy.last.as_ref().map(|f| {
                        flows(f.day, [f.opening, f.purchased, f.released, f.loss, f.closing].map(|v| v.units()))
                    }),
                    GoodKind::Food => state.food.last.as_ref().map(|f| {
                        flows(f.day, [f.opening, f.purchased, f.released, f.loss, f.closing].map(|v| v.units()))
                    }),
                }
                .unwrap_or_else(|| "Nothing has moved yet.".into()));
                for days in 1..=rules.capacity_days.units() {
                    let days = NeedDays::new(days);
                    let label = format!(
                        "Buy {} day{}",
                        days.units(),
                        if days.units() == 1 { "" } else { "s" }
                    );
                    match world.preview_reserve(content, &world.player, good, days) {
                        Ok(p) => {
                            ui.horizontal(|ui| {
                                if ui
                                    .button(&label)
                                    .on_hover_text(format!(
                                        "{} units at a price index of {:.2}. Decided {}, delivered from {}, ends {}. {}",
                                        count(p.quantity),
                                        f64::from(p.price_bps.units()) / 10000.0,
                                        theme::long_date(p.review_day),
                                        theme::long_date(p.earliest_delivery_day),
                                        theme::long_date(p.expiry_day),
                                        plain_rules(&p.route)
                                    ))
                                    .clicked()
                                {
                                    action = Some(Action::ProcureReserve { good, days });
                                }
                                ui.label(theme::icon_text(icon, 15.0, theme::BRASS));
                                ui.line(format!(
                                    "{} fee now, {} held for the purchase",
                                    theme::money(p.fee.0),
                                    theme::money(p.cost.0)
                                ));
                            });
                        }
                        Err(reason) => {
                            ui.line(format!("{label}: {reason}"));
                        }
                    }
                }
            }
            let open_count = state.orders.iter().filter(|o| o.status.open()).count();
            if open_count > 0 {
                heading(ui, format!("Open contracts ({open_count})"));
            }
            for order in state.orders.iter().rev().filter(|o| o.status.open()) {
                if let Some(next) = show_order(ui, content, world, order) {
                    action = Some(next);
                }
            }
            let closed_count = state.orders.len() - open_count;
            if closed_count > 0 {
                Drawer::new(format!("Closed contracts ({closed_count})")).show(ui, |ui| {
                    for order in state.orders.iter().rev().filter(|o| !o.status.open()) {
                        let _ = show_order(ui, content, world, order);
                    }
                });
            }
            ui.fine(format!(
                "Everyday needs come first; reserves fill only from spare import capacity. Room for {} days of need, and each contract runs {} days after approval. Stored food slowly spoils, and households still have to afford it. Prices and quantities are scenario rules ({} / {}).",
                rules.capacity_days,
                rules.order_days.units(),
                rules.source,
                rules.source_version
            ));
        });
    action
}
fn flows(day: CampaignDay, [opening, bought, released, lost, closing]: [i64; 5]) -> String {
    format!(
        "{}: started with {}, bought {}, released {}, lost {}, ended with {}.",
        theme::long_date(day),
        count(opening),
        count(bought),
        count(released),
        count(lost),
        count(closing)
    )
}

fn show_order(
    ui: &mut egui::Ui,
    content: &Content,
    world: &World,
    order: &ReserveOrder,
) -> Option<Action> {
    let status = match &order.status {
        ReserveStatus::Pending => "Pending".into(),
        ReserveStatus::Active => "Active".into(),
        ReserveStatus::Completed => "Completed".into(),
        ReserveStatus::Cancelled => "Cancelled".into(),
        ReserveStatus::Expired => "Expired".into(),
        ReserveStatus::Refused { reason } => format!("Refused: {reason}"),
    };
    let mut action = None;
    theme::card(ui, |ui| {
        ui.lead(format!("#{} {:?}: {status}", order.id.0, order.good));
        theme::meter(
            ui,
            order.filled as f32 / order.quantity.max(1) as f32,
            theme::INFO,
            &format!(
                "{} of {} units delivered",
                count(order.filled),
                count(order.quantity)
            ),
        );
        entry(
            ui,
            "Paid",
            format!("{} of {}", exact(order.paid.0), exact(order.quoted_cost.0)),
            theme::PARCHMENT,
        )
        .on_hover_text(format!(
            "Plus {} in fees. Fixed price index {:.2}.",
            exact(order.fee.0),
            f64::from(order.price_bps.units()) / 10000.0
        ));
        if let Some(day) = order.last_fill_day {
            entry(
                ui,
                "Last delivery",
                format!(
                    "{} units on {}",
                    count(order.last_fill_quantity),
                    theme::long_date(day)
                ),
                theme::PARCHMENT,
            );
        }
        if let Some(day) = order.resolved_day {
            entry(ui, "Closed", theme::long_date(day), theme::MUTED);
        }
        if !order.status.open() {
            return;
        }
        let earliest = order
            .review_day
            .max(CampaignDay::new(order.proposed_day.units() + 1));
        let next = earliest.max(CampaignDay::new(world.day.units() + 1));
        let remaining = if next <= order.expiry_day {
            order.expiry_day.units() - next.units() + 1
        } else {
            0
        };
        entry(
            ui,
            "Held for this purchase",
            exact(order.reserved.0),
            theme::PARCHMENT,
        );
        entry(
            ui,
            "Decision",
            theme::long_date(order.review_day),
            theme::PARCHMENT,
        )
        .on_hover_text(format!(
            "Proposed {}. Deliveries start {} at the earliest.",
            theme::long_date(order.proposed_day),
            theme::long_date(earliest)
        ));
        entry(
            ui,
            "Last delivery day",
            theme::long_date(order.expiry_day),
            theme::PARCHMENT,
        );
        entry(
            ui,
            "Delivery days left",
            remaining.to_string(),
            theme::PARCHMENT,
        );
        match world.preview_cancel_reserve(content, &world.player, order.id) {
            Ok(unspent) => {
                if ui
                    .button(format!("Cancel contract #{}", order.id.0))
                    .on_hover_text(format!(
                        "Frees {}. Goods already bought and the fee are not refunded.",
                        exact(unspent.0)
                    ))
                    .clicked()
                {
                    action = Some(Action::CancelReserve { request: order.id });
                }
            }
            Err(reason) => {
                ui.line(format!("Cannot cancel: {reason}"));
            }
        }
    });
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_older_open_contract_stays_visible_and_all_closed_records_can_be_inspected_read_only() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-national-reserves-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world
            .issue(
                &content,
                Action::ProcureReserve {
                    good: GoodKind::Energy,
                    days: sim_core::NeedDays::new(1),
                },
            )
            .unwrap();
        let mut closed = Vec::new();
        for _ in 0..9 {
            let request = ReserveOrderId(world.next_command.0);
            world
                .issue(
                    &content,
                    Action::ProcureReserve {
                        good: GoodKind::Food,
                        days: sim_core::NeedDays::new(1),
                    },
                )
                .unwrap();
            world
                .issue(&content, Action::CancelReserve { request })
                .unwrap();
            closed.push(request);
        }
        world.validate(&content).unwrap();
        let before = world.hash();
        let ctx = crate::screens::kit::themed_context();
        ctx.style_mut(|s| s.animation_time = 0.0);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 8000.0),
            )),
            ..Default::default()
        };
        let frame = |input: egui::RawInput| {
            ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert!(show(ui, &content, &world).is_none());
                });
            })
        };
        let text = |output: &egui::FullOutput| {
            output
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
                .join("\n")
        };
        let click = |output: &egui::FullOutput, label: &str| {
            let pos = output
                .shapes
                .iter()
                .find_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape {
                        t.galley
                            .text()
                            .contains(label)
                            .then_some(t.pos + egui::vec2(5.0, 5.0))
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| panic!("Missing clickable label {label}"));
            let mut clicked = input.clone();
            clicked.events = vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                },
            ];
            let _ = frame(clicked);
            frame(input.clone())
        };
        let closed_panel = frame(input.clone());
        let open_panel = click(&closed_panel, "National food & energy reserves");
        let visible = text(&open_panel);
        assert!(
            visible.contains("#1 Energy: Pending"),
            "An open contract must not disappear behind eight newer closed records"
        );
        assert!(visible.contains("Delivery days left\n90"));
        assert!(visible.contains("Decision\n15 January 2000"));
        assert!(visible.contains("Last delivery day\n13 April 2000"));
        let history = click(&open_panel, "Closed contracts (9)");
        let visible = text(&history);
        assert!(visible.contains(&format!("#{} Food: Cancelled", closed.first().unwrap().0)));
        assert!(visible.contains(&format!("#{} Food: Cancelled", closed.last().unwrap().0)));
        assert_eq!(world.hash(), before);
    }
    #[test]
    fn reserve_previews_open_at_two_scales_without_issuing_orders() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-national-reserves-test.json"
        ))
        .unwrap();
        let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        let before = world.hash();
        for scale in [1.0, 1.4] {
            let ctx = crate::screens::kit::themed_context();
            ctx.set_pixels_per_point(scale);
            ctx.style_mut(|s| s.animation_time = 0.0);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0 / scale, 2500.0 / scale),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input.clone(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert!(show(ui, &content, &world).is_none());
                });
            });
            let pos = egui::pos2(50.0, 15.0);
            let mut click = input.clone();
            click.events = vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                },
            ];
            let _ = ctx.run(click, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert!(show(ui, &content, &world).is_none());
                });
            });
            let output = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    assert!(show(ui, &content, &world).is_none());
                });
            });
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
            assert!(text.contains("National inventory 0 units"));
            assert!(text.contains("fee now,"));
            assert!(text.contains("held for the purchase"));
            assert!(text.contains("Advance one day to see supply"));
        }
        assert_eq!(world.hash(), before);
        assert!(
            world
                .player_country()
                .reserves
                .as_ref()
                .unwrap()
                .orders
                .is_empty()
        );
    }
}
