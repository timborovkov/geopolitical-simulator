//! National agendas: a focus tree with one column per branch.
use super::*;
use sim_core::LATE_BRANCHES;

const BRANCHES: [(&str, &str, &str); 5] = [
    ("economy", "Economy", "coins"),
    ("state", "State", "bank"),
    ("diplomacy", "Diplomacy", "handshake"),
    ("military", "Military", "shield"),
    ("national", "National", "flag"),
];
const NODE: f32 = 78.0;
const GAP: f32 = 20.0;

#[derive(Default)]
pub struct Agendas {
    selected: Option<String>,
}
struct Slot<'a> {
    agenda: &'a AgendaDefinition,
    line: usize,
}
/// Order a branch so prerequisites always sit above their successors. Side
/// projects that feed only the capstone go first, which keeps every connector
/// either vertical or in a gutter.
fn arrange<'a>(rules: &'a StrategyDefinition, branch: &str, player: &CountryId) -> Vec<Slot<'a>> {
    let mut nodes: Vec<_> = rules
        .all_agendas()
        .filter(|a| a.branch == branch && a.country.as_ref().is_none_or(|c| c == player))
        .collect();
    let feeds_next_tier = |a: &AgendaDefinition| {
        rules
            .all_agendas()
            .any(|n| n.tier == a.tier + 1 && n.requires.contains(&a.id))
    };
    nodes.sort_by_key(|a| (a.tier, feeds_next_tier(a)));
    let lines = nodes.len();
    nodes
        .into_iter()
        .enumerate()
        .map(|(i, agenda)| Slot {
            agenda,
            // Short branches spread out to the same depth as the long ones.
            line: if lines <= 3 { i * 2 } else { i },
        })
        .collect()
}
impl Agendas {
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let (Some(state), Some(rules)) = (state(world), rules(content)) else {
            empty(ui, "scroll", "This campaign has no agendas.");
            return None;
        };
        let nation = state.nations.get(&world.player)?;
        let mut outcome = None;
        current(ui, rules, world, nation, &mut self.selected);
        let status = |a: &AgendaDefinition| world.agenda_status(content, &world.player, &a.id);
        if self
            .selected
            .as_ref()
            .is_none_or(|id| rules.agenda(id).is_none())
        {
            self.selected = nation.agenda.as_ref().map(|a| a.id.clone()).or_else(|| {
                rules
                    .all_agendas()
                    .filter(|a| a.country.as_ref().is_none_or(|c| c == &world.player))
                    .find(|a| status(a) == AgendaStatus::Available)
                    .or(rules.agendas.first())
                    .map(|a| a.id.clone())
            });
        }
        if let Some(agenda) = self.selected.as_ref().and_then(|id| rules.agenda(id)) {
            outcome = detail(ui, content, world, rules, agenda, &status(agenda));
        }
        ui.add_space(4.0);
        // Five columns need room for two-line names; otherwise use two decks.
        let per_deck = if ui.available_width() >= 510.0 { 5 } else { 3 };
        for deck in BRANCHES.chunks(per_deck) {
            self.deck(ui, content, world, rules, deck, per_deck);
            ui.add_space(8.0);
        }
        // What the second and third decade are for.
        self.deck(ui, content, world, rules, &LATE_BRANCHES, 3);
        ui.add_space(8.0);
        key(ui);
        outcome
    }
    fn deck(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        rules: &StrategyDefinition,
        deck: &[(&str, &str, &str)],
        per_deck: usize,
    ) {
        let head = 38.0;
        let layout: Vec<_> = deck
            .iter()
            .map(|(id, ..)| arrange(rules, id, &world.player))
            .collect();
        let depth = layout
            .iter()
            .flatten()
            .map(|s| s.line + 1)
            .max()
            .unwrap_or(1) as f32;
        let height = head + depth * NODE + (depth - 1.0) * GAP + 14.0;
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(rect, 1.0, Color32::from_rgb(21, 19, 17));
        let column = rect.width() / per_deck as f32;
        for (index, ((_, label, name), slots)) in deck.iter().zip(&layout).enumerate() {
            let area = Rect::from_min_size(
                Pos2::new(rect.left() + column * index as f32, rect.top()),
                Vec2::new(column, height),
            )
            .shrink2(Vec2::new(2.0, 0.0));
            if index % 2 == 0 {
                p.rect_filled(area, 0.0, Color32::from_rgb(28, 26, 24));
            }
            let done = slots
                .iter()
                .filter(|s| {
                    world.agenda_status(content, &world.player, &s.agenda.id)
                        == AgendaStatus::Completed
                })
                .count();
            let title_y = area.top() + 16.0;
            let galley = fit(&p, label, display(15.0), BRASS_BRIGHT, column - 32.0);
            let start = area.center().x - (galley.size().x + 19.0) / 2.0;
            if *name == "flag" {
                paint_flag(
                    ui.ctx(),
                    &p,
                    Rect::from_center_size(Pos2::new(start + 6.0, title_y), Vec2::new(16.0, 12.0)),
                    &world.player.0,
                );
            } else {
                glyph(&p, Pos2::new(start + 6.0, title_y), name, 15.0, BRASS);
            }
            p.galley(
                Pos2::new(start + 19.0, title_y - galley.size().y / 2.0),
                galley,
                BRASS_BRIGHT,
            );
            // Progress pips under the branch name.
            let count = slots.len() as f32;
            for i in 0..slots.len() {
                let x = area.center().x + (i as f32 - (count - 1.0) / 2.0) * 9.0;
                p.circle_filled(
                    Pos2::new(x, title_y + 15.0),
                    2.5,
                    if i < done {
                        BRASS_BRIGHT
                    } else {
                        Color32::from_rgb(66, 64, 60)
                    },
                );
            }
            let gutter = 7.0;
            let place = |line: usize| {
                Rect::from_min_size(
                    Pos2::new(
                        area.left() + gutter,
                        area.top() + head + line as f32 * (NODE + GAP),
                    ),
                    Vec2::new(area.width() - gutter * 2.0, NODE),
                )
            };
            let statuses: Vec<_> = slots
                .iter()
                .map(|s| world.agenda_status(content, &world.player, &s.agenda.id))
                .collect();
            for (child, slot) in slots.iter().enumerate() {
                for need in &slot.agenda.requires {
                    let Some(parent) = slots.iter().position(|s| &s.agenda.id == need) else {
                        continue;
                    };
                    let lit = statuses[parent] == AgendaStatus::Completed;
                    let stroke = if lit && statuses[child] != AgendaStatus::Completed {
                        Stroke::new(2.0_f32, BRASS_BRIGHT)
                    } else if lit {
                        Stroke::new(2.0_f32, BRASS)
                    } else {
                        Stroke::new(1.5_f32, Color32::from_rgb(74, 72, 68))
                    };
                    let (from, to) = (place(slots[parent].line), place(slot.line));
                    if child == parent + 1 {
                        p.line_segment([from.center_bottom(), to.center_top()], stroke);
                        arrow(&p, to.center_top(), stroke.color);
                    } else {
                        // Leave by the free gutter: left above the fork, right below it.
                        let left = slots[parent].agenda.tier == 1;
                        let x = if left {
                            area.left() + 2.0
                        } else {
                            area.right() - 2.0
                        };
                        let offset = if left { -16.0 } else { 16.0 };
                        let (a, b) = (
                            Pos2::new(from.center().x + offset, from.bottom()),
                            Pos2::new(to.center().x + offset, to.top()),
                        );
                        p.add(Shape::line(
                            vec![
                                a,
                                a + Vec2::new(0.0, 6.0),
                                Pos2::new(x, a.y + 6.0),
                                Pos2::new(x, b.y - 9.0),
                                Pos2::new(b.x, b.y - 9.0),
                                b,
                            ],
                            stroke,
                        ));
                        arrow(&p, b, stroke.color);
                    }
                }
            }
            for (slot, status) in slots.iter().zip(&statuses) {
                let node = place(slot.line);
                let response = ui
                    .interact(
                        node,
                        ui.id().with(("agenda", &slot.agenda.id)),
                        Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &slot.agenda.name)
                });
                let chosen = self.selected.as_deref() == Some(slot.agenda.id.as_str());
                paint_node(&p, node, slot.agenda, status, chosen, response.hovered());
                let response = response.on_hover_ui(|ui| {
                    ui.set_max_width(280.0);
                    ui.label(
                        RichText::new(&slot.agenda.name)
                            .font(display(16.0))
                            .color(BRASS_BRIGHT),
                    );
                    status_line(ui, status);
                    for effect in &slot.agenda.effects {
                        ui.label(
                            RichText::new(effect_text(content, &world.player, effect))
                                .color(effect_color(effect)),
                        );
                    }
                });
                if response.clicked() {
                    self.selected = Some(slot.agenda.id.clone());
                }
            }
        }
    }
}
fn arrow(p: &Painter, tip: Pos2, color: Color32) {
    p.add(Shape::convex_polygon(
        vec![tip, tip + Vec2::new(-4.0, -6.0), tip + Vec2::new(4.0, -6.0)],
        color,
        Stroke::NONE,
    ));
}
fn paint_node(
    p: &Painter,
    rect: Rect,
    agenda: &AgendaDefinition,
    status: &AgendaStatus,
    chosen: bool,
    hovered: bool,
) {
    let (top, bottom, edge, hex, mark, ink) = match status {
        AgendaStatus::Completed => (
            theme::CHOSEN,
            Color32::from_rgb(44, 34, 34),
            BRASS,
            theme::BRASS,
            Color32::WHITE,
            PARCHMENT,
        ),
        AgendaStatus::Active(..) => (
            Color32::from_rgb(56, 54, 51),
            Color32::from_rgb(34, 32, 30),
            INFO,
            Color32::from_rgb(40, 38, 36),
            Color32::from_rgb(196, 224, 248),
            PARCHMENT,
        ),
        AgendaStatus::Available => (
            Color32::from_rgb(50, 48, 45),
            Color32::from_rgb(35, 33, 31),
            BRASS,
            theme::CHOSEN,
            BRASS_BRIGHT,
            PARCHMENT,
        ),
        AgendaStatus::Locked(_) => (
            Color32::from_rgb(29, 27, 25),
            Color32::from_rgb(25, 23, 21),
            Color32::from_rgb(55, 53, 50),
            Color32::from_rgb(29, 27, 25),
            Color32::from_rgb(162, 160, 150),
            Color32::from_rgb(162, 160, 150),
        ),
    };
    if chosen {
        p.rect_filled(rect.expand(3.0), 1.0, BRASS_BRIGHT.gamma_multiply(0.22));
    }
    gradient(p, rect, top, bottom);
    p.rect_stroke(
        rect,
        1.0,
        Stroke::new(
            if chosen { 2.0_f32 } else { 1.0_f32 },
            if chosen || hovered {
                BRASS_BRIGHT
            } else {
                edge
            },
        ),
        StrokeKind::Inside,
    );
    let center = Pos2::new(rect.center().x, rect.top() + 24.0);
    p.add(Shape::convex_polygon(
        hexagon(center, 18.0),
        hex,
        Stroke::new(1.0_f32, edge),
    ));
    glyph(p, center, &agenda.icon, 18.0, mark);
    match status {
        AgendaStatus::Active(elapsed, days) => {
            let share = *elapsed as f32 / (*days).max(1) as f32;
            ring(p, center, 21.0, share, INFO);
        }
        AgendaStatus::Completed => {
            let badge = Pos2::new(rect.right() - 11.0, rect.top() + 11.0);
            glyph(p, badge, "check", 13.0, BRASS_BRIGHT);
        }
        AgendaStatus::Locked(_) => {
            let badge = Pos2::new(rect.right() - 11.0, rect.top() + 11.0);
            glyph(p, badge, "lock", 11.0, Color32::from_rgb(162, 160, 150));
        }
        AgendaStatus::Available => {}
    }
    centered(
        p,
        Pos2::new(rect.center().x, rect.top() + 46.0),
        &agenda.name,
        bold(12.5),
        ink,
        rect.width() - 6.0,
        2,
    );
}
/// Clockwise progress ring starting at the top.
pub(crate) fn ring(p: &Painter, center: Pos2, radius: f32, share: f32, color: Color32) {
    p.circle_stroke(center, radius, Stroke::new(3.0_f32, INK));
    let steps = (48.0 * share.clamp(0.0, 1.0)).ceil() as usize;
    if steps == 0 {
        return;
    }
    let points = (0..=steps)
        .map(|i| {
            let a = std::f32::consts::TAU * share.clamp(0.0, 1.0) * i as f32 / steps as f32
                - std::f32::consts::FRAC_PI_2;
            center + radius * Vec2::new(a.cos(), a.sin())
        })
        .collect();
    p.add(Shape::line(points, Stroke::new(3.0_f32, color)));
}
fn status_line(ui: &mut Ui, status: &AgendaStatus) {
    let (name, text, color) = match status {
        AgendaStatus::Completed => ("check", "Completed".to_owned(), GOOD),
        AgendaStatus::Active(elapsed, days) => (
            "hourglass",
            format!("Under way: {} left", span(days.saturating_sub(*elapsed))),
            INFO,
        ),
        AgendaStatus::Available => ("play", "Ready to begin".to_owned(), BRASS_BRIGHT),
        AgendaStatus::Locked(reason) => ("lock", reason.clone(), MUTED),
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(icon_text(name, 15.0, color));
        ui.add(egui::Label::new(RichText::new(text).font(bold(14.0)).color(color)).wrap());
    });
}
fn current(
    ui: &mut Ui,
    rules: &StrategyDefinition,
    world: &World,
    nation: &sim_core::Nation,
    selected: &mut Option<String>,
) {
    let active = nation
        .agenda
        .as_ref()
        .and_then(|a| Some((a, rules.agenda(&a.id)?)));
    let Some((run, agenda)) = active else {
        empty(
            ui,
            "scroll",
            "No agenda is under way. Choose one below; your government can pursue one at a time.",
        );
        return;
    };
    let (rect, response) = row(ui, 44.0, &format!("Current agenda: {}", agenda.name), true);
    let total = run.ready.units().saturating_sub(run.started.units()).max(1);
    let left = days_left(world, run.ready);
    let share = 1.0 - left as f32 / total as f32;
    let p = ui.painter();
    let center = Pos2::new(rect.left() + 28.0, rect.center().y);
    ring(p, center, 16.0, share, INFO);
    glyph(p, center, &agenda.icon, 16.0, PARCHMENT);
    let remaining = p.text(
        rect.right_center() - Vec2::new(12.0, 0.0),
        Align2::RIGHT_CENTER,
        format!("{} left", span(left)),
        bold(14.5),
        INFO,
    );
    let room = remaining.left() - rect.left() - 66.0;
    line(
        p,
        Pos2::new(rect.left() + 54.0, rect.top() + 6.0),
        Align2::LEFT_TOP,
        "Current agenda",
        body(12.0),
        MUTED,
        room,
    );
    line(
        p,
        Pos2::new(rect.left() + 54.0, rect.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        &agenda.name,
        bold(15.0),
        PARCHMENT,
        room,
    );
    if response.clicked() {
        *selected = Some(agenda.id.clone());
    }
}
fn detail(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    rules: &StrategyDefinition,
    agenda: &AgendaDefinition,
    status: &AgendaStatus,
) -> Option<Outcome> {
    let mut outcome = None;
    ui.add_space(4.0);
    theme::card(ui, |ui| {
        // A steady height keeps the tree still while nodes are browsed.
        ui.set_min_height(158.0);
        ui.horizontal(|ui| {
            ui.label(icon_text(&agenda.icon, 24.0, BRASS));
            ui.add(
                egui::Label::new(
                    RichText::new(&agenda.name)
                        .font(display(20.0))
                        .color(PARCHMENT),
                )
                .truncate(),
            );
        });
        ui.add(
            egui::Label::new(
                RichText::new(&agenda.text)
                    .font(body(14.5))
                    .italics()
                    .color(MUTED),
            )
            .wrap(),
        );
        effect_chips(ui, content, &world.player, &agenda.effects);
        if !agenda.requires.is_empty() {
            let needs: Vec<_> = agenda
                .requires
                .iter()
                .filter_map(|id| rules.agenda(id))
                .map(|a| a.name.as_str())
                .collect();
            note(ui, format!("Follows {}.", needs.join(" and ")));
        }
        match status {
            AgendaStatus::Completed | AgendaStatus::Active(..) => status_line(ui, status),
            AgendaStatus::Available | AgendaStatus::Locked(_) => {
                outcome = prime_order_button(
                    ui,
                    content,
                    world,
                    StrategyAction::StartAgenda {
                        agenda: agenda.id.clone(),
                    },
                    &format!("Start agenda ({} days)", agenda.days),
                    "play",
                );
                let order = StrategyAction::StartAgenda {
                    agenda: agenda.id.clone(),
                };
                if let Err(reason) = world.strategy_quote(content, &world.player, &order) {
                    note(ui, reason);
                }
            }
        }
    });
    outcome
}
fn key(ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (name, label, color) in [
            ("check", "Completed", BRASS_BRIGHT),
            ("hourglass", "Under way", INFO),
            ("hexagon", "Available", BRASS),
            ("lock", "Locked", FAINT),
        ] {
            ui.label(icon_text(name, 13.0, color));
            ui.label(RichText::new(label).font(body(12.5)).color(MUTED));
            ui.add_space(8.0);
        }
    });
}
