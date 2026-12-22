use crate::{screens::kit::*, theme};
use eframe::egui::{self, Color32, RichText, Vec2};
use sim_core::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    Highlights,
    Money,
    Power,
    Programmes,
    Everything,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Money,
    Power,
    Programme,
    Supply,
    Abroad,
    Report,
}
/// Events carry prose rather than a category, so read it off the wording.
fn kind(event: &Event) -> (Kind, &'static str) {
    match &event.context {
        Some(EventContext::Commitment { .. }) => return (Kind::Programme, "hourglass"),
        Some(EventContext::Treaty { .. }) => return (Kind::Abroad, "handshake"),
        _ => {}
    }
    let text = event.text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
    if text.contains("review") && !event.important {
        (Kind::Report, "newspaper")
    } else if has(&["election", "poll", "ballot"]) {
        (Kind::Power, "envelope")
    } else if has(&["constitution", "statut", "bill #", "law"]) {
        (Kind::Power, "scroll")
    } else if has(&[
        "appointment",
        "minister",
        "cabinet",
        "leadership",
        "government",
        "confidence",
        "coalition",
    ]) {
        (Kind::Power, "bank")
    } else if has(&[
        "loan",
        "borrow",
        "debt",
        "principal",
        "arrear",
        "budget",
        "cash",
        "reserve",
        "retention",
        "tax",
    ]) {
        (Kind::Money, "coins")
    } else if has(&["food", "harvest"]) {
        (Kind::Supply, "grains")
    } else if has(&["energy", "supply", "shock", "disruption"]) {
        (Kind::Supply, "lightning")
    } else if has(&[
        "programme",
        "program",
        "policy",
        "undertaking",
        "industr",
        "project",
    ]) {
        (Kind::Programme, "factory")
    } else {
        (Kind::Report, "newspaper")
    }
}

#[derive(Default)]
pub struct Panel {
    command_reference: String,
    command_selected: Option<CommandId>,
    command_error: Option<String>,
    reference: String,
    selected: Option<EventId>,
    error: Option<String>,
    filter: Filter,
    shown: usize,
}
impl Panel {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        content: &Content,
        world: Option<&World>,
    ) -> Option<CommitmentId> {
        let mut inspect = None;
        page(
            ui,
            "newspaper",
            "Chronicle & decisions",
            "What happened under your government, newest first",
        );
        let Some(world) = world else {
            ui.line("Your chronicle begins with a mandate.");
            return None;
        };
        ui.horizontal_wrapped(|ui| {
            for (filter, icon, label) in [
                (Filter::Highlights, "star", "Highlights"),
                (Filter::Money, "coins", "Money"),
                (Filter::Power, "bank", "Politics"),
                (Filter::Programmes, "hourglass", "Programmes"),
                (Filter::Everything, "list", "Everything"),
            ] {
                if chip(ui, self.filter == filter, icon, label).clicked() {
                    self.filter = filter;
                    self.shown = 0;
                }
            }
        });
        if self.selected.is_some() || self.error.is_some() {
            ui.push_id("event_reference_result", |ui| {
                if let Some(reason) = &self.error {
                    callout(ui, theme::WARN, reason);
                }
                let Some(id) = &self.selected else { return };
                match world.event_by_reference(
                    content,
                    Viewer::Government(world.player.clone()),
                    id,
                ) {
                    Ok(Some(event)) => {
                        ui.lead("Referenced event");
                        inspect = show_event(ui, event, true).or(inspect.take());
                    }
                    Ok(None) => {
                        ui.line("No retained event with that reference in your government's view.");
                    }
                    Err(reason) => {
                        callout(ui, theme::WARN, reason);
                    }
                }
            });
        }
        let events: Vec<_> = world
            .events
            .iter()
            .rev()
            .filter(|e| e.country == world.player)
            .filter(|e| {
                let (kind, _) = kind(e);
                match self.filter {
                    Filter::Highlights => {
                        e.important || matches!(kind, Kind::Programme | Kind::Abroad)
                    }
                    Filter::Money => kind == Kind::Money,
                    Filter::Power => kind == Kind::Power,
                    Filter::Programmes => matches!(kind, Kind::Programme | Kind::Supply),
                    Filter::Everything => true,
                }
            })
            .collect();
        if events.is_empty() {
            ui.line("Nothing here yet. Advance time, or choose Everything to see routine reports.");
        }
        let limit = self.shown.max(60);
        ui.push_id("event_reference_history", |ui| {
            let mut heading_shown = None;
            for event in events.iter().take(limit) {
                let title = month(event.day.units());
                if heading_shown.as_ref() != Some(&title) {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&title)
                            .font(theme::display(15.0))
                            .color(theme::BRASS),
                    );
                    heading_shown = Some(title);
                }
                inspect = show_event(ui, event, false).or(inspect.take());
            }
        });
        if events.len() > limit && ui.button("Show older entries").clicked() {
            self.shown = limit + 60;
        }
        ui.add_space(6.0);
        if world.event_sequences.is_some() {
            Drawer::new("Find an event by reference")
                .icon("search")
                .default_open(!self.reference.is_empty())
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Event reference");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.reference)
                                .desired_width(160.0)
                                .char_limit(192)
                                .hint_text(format!("{}#12", world.player.0)),
                        );
                        if ui.button("Find event").clicked() {
                            match self.reference.parse::<EventId>() {
                                Ok(id) => {
                                    self.selected = Some(id);
                                    self.error = None;
                                }
                                Err(reason) => {
                                    self.selected = None;
                                    self.error = Some(reason);
                                }
                            }
                        }
                    });
                    ui.fine("References belong to this campaign and only find your own government's entries. The oldest ones expire.");
                });
        }
        if content.governing_institutions.is_some() {
            Drawer::new("Command governing context").icon("bank").show(ui, |ui| {
                ui.line("See which institutions stood behind an order when you gave it. Approval may have come later.");
                ui.horizontal_wrapped(|ui| {
                    ui.label("Order number");
                    ui.add(egui::TextEdit::singleline(&mut self.command_reference).desired_width(100.0).char_limit(20));
                    if ui.button("Find command").clicked() {
                        match self.command_reference.trim().parse::<u64>().ok().filter(|id| *id > 0) {
                            Some(id) => { self.command_selected = Some(CommandId(id)); self.command_error = None; },
                            None => { self.command_selected = None; self.command_error = Some("Enter an order number above zero".into()); },
                        }
                    }
                });
                if let Some(error) = &self.command_error { callout(ui, theme::WARN, error); }
                if let Some(command) = self.command_selected {
                    match world.command_governing_context(content, Viewer::Government(world.player.clone()), command) {
                        Ok(Some(context)) => {
                            ui.line(format!("Command #{} · government #{} · {:?}", command.0, context.government, context.route));
                            if let Some(definition) = &content.governing_institutions {
                                if let Some(primary) = definition.institution(&context.primary) { ui.lead(&primary.name); }
                                if let Some(council) = context.council.and_then(|id| definition.institution(&id)) { ui.line(format!("Also consulted: {}", council.name)); }
                            }
                        },
                        Ok(None) => { ui.line("Nothing recorded for this order."); },
                        Err(reason) => { callout(ui, theme::WARN, reason); },
                    }
                }
                ui.label(RichText::new("Your latest orders").color(theme::MUTED));
                ui.horizontal_wrapped(|ui| {
                    for entry in world.journal.iter().rev().filter(|e| e.command.issuer == world.player && e.governing_context.is_some()).take(8) {
                        if ui.button(format!("#{}", entry.command.id.0)).clicked() { self.command_selected = Some(entry.command.id); self.command_reference = entry.command.id.0.to_string(); self.command_error = None; }
                    }
                });
            });
        }
        if let Some(id) = inspect {
            match world.event_commitment(content, Viewer::Government(world.player.clone()), &id) {
                Ok(Some(record)) => return Some(record.id),
                Ok(None) => {
                    self.error = Some("Programme is unavailable in your government's view.".into())
                }
                Err(reason) => self.error = Some(reason),
            }
        }
        None
    }
}

/// One timeline entry: day in the gutter, icon on the rail, text beside it.
fn show_event(ui: &mut egui::Ui, event: &Event, details: bool) -> Option<EventId> {
    let row = |ui: &mut egui::Ui| {
        let mut inspect = None;
        let (_, icon) = kind(event);
        let color = if event.important {
            theme::BRASS_BRIGHT
        } else {
            theme::MUTED
        };
        let shown = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (gutter, _) = ui.allocate_exact_size(Vec2::new(66.0, 26.0), egui::Sense::hover());
            let day = theme::long_date(event.day);
            ui.painter().text(
                egui::pos2(gutter.left() + 30.0, gutter.center().y),
                egui::Align2::RIGHT_CENTER,
                day.split(' ').next().unwrap_or(&day),
                theme::bold(15.0),
                color,
            );
            let node = egui::pos2(gutter.right() - 12.0, gutter.center().y);
            ui.painter().circle(
                node,
                12.0,
                if event.important {
                    Color32::from_rgb(58, 49, 32)
                } else {
                    theme::RAISED
                },
                egui::Stroke::new(
                    1.0_f32,
                    if event.important {
                        theme::BRASS
                    } else {
                        theme::LINE
                    },
                ),
            );
            ui.painter().text(
                node,
                egui::Align2::CENTER_CENTER,
                theme::icon(icon),
                theme::icon_font(14.0),
                color,
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.add_space(3.0);
                let text = RichText::new(event_text(&event.text));
                ui.add(
                    egui::Label::new(if event.important {
                        text.font(theme::body(15.0)).color(theme::PARCHMENT)
                    } else {
                        text.font(theme::body(13.5)).color(theme::MUTED)
                    })
                    .wrap(),
                )
                .on_hover_text(day);
                let commitment = match event.context {
                    Some(EventContext::Commitment { request, stage }) => Some((request, stage)),
                    _ => None,
                };
                if commitment.is_some() || details {
                    ui.horizontal_wrapped(|ui| {
                        if let Some((request, stage)) = commitment {
                            pill(ui, &format!("{stage:?}"), theme::INFO);
                            if ui.button(format!("Inspect programme #{request}")).clicked() {
                                inspect = event.id.clone();
                            }
                        }
                        if details && let Some(id) = &event.id {
                            ui.line(format!("Reference {id}"));
                            if ui.button("Copy reference").clicked() {
                                ui.ctx().copy_text(id.to_string());
                            }
                        }
                    });
                }
                ui.add_space(4.0);
            });
        });
        if let Some(id) = &event.id {
            shown.response.context_menu(|ui| {
                if ui.button("Copy reference").clicked() {
                    ui.ctx().copy_text(id.to_string());
                    ui.close();
                }
            });
        }
        let rect = shown.response.rect;
        ui.painter().vline(
            rect.left() + 54.0,
            egui::Rangef::new(
                rect.top() + 26.0,
                rect.bottom() + ui.spacing().item_spacing.y,
            ),
            egui::Stroke::new(1.0_f32, theme::LINE),
        );
        inspect
    };
    if let Some(id) = &event.id {
        ui.push_id(id.to_string(), row).inner
    } else {
        row(ui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_and_copy_at_two_scales_preserve_the_world_and_hide_foreign_entries() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-event-references-test.json"
        ))
        .unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world.advance(&content, sim_core::DaySpan::new(30)).unwrap();
        let foreign = world
            .events
            .iter()
            .find(|e| e.country.0 == "BOR")
            .unwrap()
            .id
            .as_ref()
            .unwrap()
            .to_string();
        let before = world.hash();
        for scale in [1.0, 1.4] {
            let ctx = crate::screens::kit::test_context();
            ctx.set_pixels_per_point(scale);
            let mut panel = Panel {
                reference: "AUR#1".into(),
                ..Default::default()
            };
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1400.0 / scale, 3500.0 / scale),
                )),
                ..Default::default()
            };
            let frame = |panel: &mut Panel, input: egui::RawInput| {
                ctx.run(input, |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| panel.show(ui, &content, Some(&world)));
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
                    .collect::<String>()
            };
            let click = |panel: &mut Panel, output: &egui::FullOutput, label: &str| {
                let pos = output
                    .shapes
                    .iter()
                    .find_map(|s| {
                        if let egui::Shape::Text(t) = &s.shape {
                            (t.galley.text() == label).then_some(t.pos + egui::vec2(4.0, 4.0))
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| panic!("Missing button {label}"));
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
                frame(panel, clicked)
            };
            let initial = frame(&mut panel, input.clone());
            let _ = click(&mut panel, &initial, "Find event");
            let found = frame(&mut panel, input.clone());
            assert!(text(&found).contains("Referenced event"));
            let copied = click(&mut panel, &found, "Copy reference");
            assert!(
                copied
                    .platform_output
                    .commands
                    .iter()
                    .any(|c| matches!(c,egui::OutputCommand::CopyText(value) if value=="AUR#1"))
            );
            panel.reference = foreign.clone();
            let current = frame(&mut panel, input.clone());
            let _ = click(&mut panel, &current, "Find event");
            let missing = frame(&mut panel, input.clone());
            let visible = text(&missing);
            assert!(
                visible.contains("No retained event with that reference in your government's view")
            );
            assert!(!visible.contains("Referenced event"));
            assert!(!visible.contains(&format!("Reference {foreign}")));
            assert_eq!(world.hash(), before);
        }
    }
}

#[cfg(test)]
mod context_tests {
    use super::*;
    #[test]
    fn owner_can_open_and_inspect_recent_command_context_without_issuing_orders() {
        let content = Content::governing_institutions_bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world
            .issue(&content, Action::Repay { amount: Money(1) })
            .unwrap();
        let before = world.clone();
        for scale in [1.0, 1.4] {
            let ctx = crate::screens::kit::themed_context();
            ctx.set_zoom_factor(scale);
            ctx.style_mut(|style| style.animation_time = 0.0);
            let mut panel = Panel::default();
            let mut frame = |events| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0 / scale, 940.0 / scale),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            panel.show(ui, &content, Some(&world));
                        });
                    },
                )
            };
            let locate = |output: &egui::FullOutput, label: &str| {
                output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == label => {
                            let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                            shape.clip_rect.contains_rect(rect).then_some(rect.center())
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("Visible control missing: {label}"))
            };
            frame(vec![]);
            for label in ["Command governing context", "#1"] {
                let point = locate(&frame(vec![]), label);
                for pressed in [true, false] {
                    frame(vec![
                        egui::Event::PointerMoved(point),
                        egui::Event::PointerButton {
                            pos: point,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ]);
                }
            }
            let output = frame(vec![]);
            let labels = output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                labels.contains("Command #1 · government #1 · Legislature"),
                "{labels}"
            );
            assert!(labels.contains("Modeled national legislature"), "{labels}");
            assert_eq!(world, before);
        }
    }
}
