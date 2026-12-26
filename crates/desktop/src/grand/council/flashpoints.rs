//! Flashpoints: where the world's old disputes stand and what can be done about them.
use super::*;

#[derive(Default)]
pub struct Flashpoints {
    open: Option<FlashpointId>,
}
/// Cold through burning.
pub(super) fn heat_color(heat: i32) -> Color32 {
    let cold = Color32::from_rgb(78, 132, 150);
    let warm = Color32::from_rgb(230, 176, 78);
    let red = Color32::from_rgb(222, 62, 48);
    if heat < 50 {
        cold.lerp_to_gamma(warm, heat.max(0) as f32 / 50.0)
    } else {
        warm.lerp_to_gamma(red, ((heat - 50) as f32 / 30.0).min(1.0))
    }
}
fn heat_word(f: &Flashpoint) -> &'static str {
    if f.is_settled() {
        return "Settled";
    }
    match f.heat {
        ..=29 => "Quiet",
        30..=44 => "Simmering",
        45..=59 => "Tense",
        60..=69 => "Dangerous",
        _ => "On the edge",
    }
}
const SIDES: [Color32; 2] = [DEFENDER, CLAIMANT];

impl Flashpoints {
    #[cfg(test)]
    pub fn opened(id: FlashpointId) -> Self {
        Self { open: Some(id) }
    }
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut list: Vec<&Flashpoint> = state.statecraft.flashpoints.iter().collect();
        list.sort_by_key(|f| (f.is_settled(), std::cmp::Reverse(f.heat), f.id));
        let mut outcome = None;
        for f in list {
            let d = f.id.info();
            let open = self.open == Some(f.id);
            let involved = d.stake(me).is_some_and(|s| s.weight >= 2);
            if heat_row(ui, f, d, open, involved) {
                self.open = (!open).then_some(f.id);
            }
            if open {
                theme::card(ui, |ui| {
                    outcome = dispute(ui, content, world, f, d).or(outcome.take());
                });
            }
        }
        note(
            ui,
            "Above the mark, fighting can begin. Names in gold affect your interests.",
        );
        outcome
    }
}
fn heat_row(
    ui: &mut Ui,
    f: &Flashpoint,
    d: &FlashpointDefinition,
    open: bool,
    involved: bool,
) -> bool {
    let word = heat_word(f);
    let label = format!("{}: {word}, heat {} of 100", d.name, f.heat);
    let (rect, response) = row(ui, 42.0, &label, open);
    let color = if f.is_settled() {
        GOOD
    } else {
        heat_color(f.heat)
    };
    let p = ui.painter();
    glyph(
        p,
        Pos2::new(rect.left() + 22.0, rect.center().y),
        d.icon,
        19.0,
        color,
    );
    let left = rect.left() + 42.0;
    let right = rect.right() - 12.0;
    let top = rect.top() + 14.0;
    let status = p.text(
        Pos2::new(right, top),
        Align2::RIGHT_CENTER,
        if f.is_settled() {
            word.to_string()
        } else {
            format!("{word} {}", f.heat)
        },
        bold(13.0),
        color,
    );
    line(
        p,
        Pos2::new(left, top),
        Align2::LEFT_CENTER,
        d.name,
        bold(14.5),
        if involved { BRASS } else { PARCHMENT },
        status.left() - left - 8.0,
    );
    let bar = Rect::from_min_max(
        Pos2::new(left, rect.bottom() - 13.0),
        Pos2::new(right, rect.bottom() - 7.0),
    );
    p.rect_filled(bar, 1.0, INK);
    let mut filled = bar;
    filled.set_width(bar.width() * f.heat.clamp(2, 100) as f32 / 100.0);
    p.rect_filled(filled, 1.0, color);
    // Where shots begin to be fired.
    let edge = bar.left() + bar.width() * CLASH_AT as f32 / 100.0;
    p.vline(edge, bar.y_range().expand(1.5), Stroke::new(1.5_f32, MUTED));
    response
        .on_hover_text(if involved {
            "You have a stake in this dispute"
        } else {
            "Show what is going on here"
        })
        .clicked()
}
fn dispute(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    f: &Flashpoint,
    d: &'static FlashpointDefinition,
) -> Option<Outcome> {
    let me = &world.player;
    note(ui, d.text);
    ui.add_space(2.0);
    // Everyone in this campaign, the parties themselves first.
    let mut stakes = world.stakes(d);
    stakes.sort_by_key(|s| std::cmp::Reverse(s.weight));
    let on = |side: Option<usize>| -> Vec<&FlashpointStake> {
        stakes.iter().copied().filter(|s| s.side == side).collect()
    };
    let mut outcome = None;
    ui.columns(2, |cells| {
        for (side, ui) in cells.iter_mut().enumerate() {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add(
                egui::Label::new(
                    RichText::new(d.sides[side])
                        .font(bold(14.0))
                        .color(SIDES[side]),
                )
                .wrap(),
            );
            flags(ui, content, me, &on(Some(side))).inspect(|c| {
                outcome = Some(Outcome::OpenDiplomacy(c.clone()));
            });
            if f.arms[side] > 0 {
                chip(
                    ui,
                    "crosshair",
                    &format!("Arms from outside {}", f.arms[side]),
                    WARN,
                )
                .on_hover_text("They wear off by 1 point a month and add a third to heat.");
            }
            for (who, w) in f.warnings.iter().filter(|(_, w)| w.side == side) {
                chip(
                    ui,
                    "shield",
                    &format!("Under {}'s protection", name_of(content, &who.0)),
                    INFO,
                )
                .on_hover_text(format!("Until {}", short_date(w.until)));
            }
        }
    });
    let between = on(None);
    if !between.is_empty() {
        caption(ui, "Between them");
        if let Some(c) = flags(ui, content, me, &between) {
            outcome = Some(Outcome::OpenDiplomacy(c));
        }
    }
    for (who, until) in &f.observers {
        chip(
            ui,
            "binoculars",
            &format!("Observers from {}", name_of(content, &who.0)),
            INFO,
        )
        .on_hover_text(format!("Until {}", short_date(*until)));
    }
    ui.add_space(2.0);
    let parts = world.flashpoint_parts(content, f);
    let goal = parts.iter().map(|p| p.1).sum::<i32>().clamp(0, 100);
    let trend = match goal - f.heat {
        5.. => format!("Heat {}, rising towards {goal}", f.heat),
        ..=-5 => format!("Heat {}, falling towards {goal}", f.heat),
        _ => format!("Heat {}, steady", f.heat),
    };
    theme::meter(ui, f.heat as f32 / 100.0, heat_color(f.heat), &trend).on_hover_ui(|ui| {
        sum_ui(ui, "Where it is heading", goal, &parts);
    });
    if f.is_settled() {
        let brokers: Vec<String> = f
            .brokers
            .iter()
            .filter(|(_, v)| **v >= 25)
            .map(|(c, _)| name_of(content, &c.0))
            .collect();
        note(
            ui,
            match (f.settled, brokers.is_empty()) {
                (Some(day), false) => format!(
                    "Settled on {}, brokered by {}.",
                    short_date(day),
                    brokers.join(" and ")
                ),
                _ => "Settled.".into(),
            },
        );
    } else {
        theme::meter(
            ui,
            f.talks as f32 / 100.0,
            INFO,
            &format!("Talks {} of 100", f.talks),
        )
        .on_hover_text(format!(
            "At 100 both sides sign. The last step needs heat below {SETTLE_BELOW}; left alone, talks lose 1 point every 2 months."
        ));
    }
    let give = |action| {
        craft(StatecraftOrder::Flashpoint {
            flashpoint: f.id,
            action,
        })
    };
    let mine = d.stake(me).and_then(|s| s.side);
    let party = d.stake(me).is_some_and(|s| s.weight == 3);
    let mut actions: Vec<(FlashpointMove, String, &str)> = vec![];
    if !f.is_settled() {
        actions.push((
            FlashpointMove::Mediate,
            format!("Host talks ({}%)", world.mediation_odds(me, f)),
            "handshake",
        ));
        if !party {
            actions.push((
                FlashpointMove::SendObservers,
                "Send observers".into(),
                "binoculars",
            ));
        }
        for side in [0, 1] {
            if mine.is_none_or(|m| m == side) {
                let whom = d.sides[side];
                actions.push((
                    FlashpointMove::Deter { side },
                    format!("Protect {whom}"),
                    "shield",
                ));
                actions.push((
                    FlashpointMove::Arm { side },
                    format!("Arm {whom}"),
                    "crosshair",
                ));
            }
        }
    }
    if party {
        actions.push((
            FlashpointMove::PressClaim,
            "Press your claim".into(),
            "flag_banner",
        ));
    }
    grid(ui, &actions, action_columns(ui), |ui, (m, label, icon)| {
        outcome = order_button(ui, content, world, give(*m), label, icon).or(outcome.take());
    });
    if !f.is_settled() {
        ui.collapsing("Why the odds are what they are", |ui| {
            super::alliances::reasons(ui, &world.mediation_parts(me, f));
        });
    }
    if !f.notes.is_empty() {
        caption(ui, "Lately");
        for n in f.notes.iter().rev().take(3) {
            // The heading already names the dispute.
            let text = n
                .text
                .strip_prefix(d.name)
                .and_then(|t| t.strip_prefix(": "))
                .unwrap_or(&n.text);
            let mut letters = text.chars();
            let first = letters.next().map(|c| c.to_uppercase().to_string());
            note(
                ui,
                format!(
                    "{}: {}{}",
                    short_date(n.day),
                    first.unwrap_or_default(),
                    letters.as_str()
                ),
            );
        }
    }
    outcome
}
/// Signed reasons with their total.
pub(super) fn sum_ui(ui: &mut Ui, title: &str, total: i32, parts: &[(String, i32)]) {
    let lines: Vec<_> = parts
        .iter()
        .map(|(l, v)| {
            let v = i64::from(*v);
            (l.clone(), theme::signed(v), sign_color(v))
        })
        .collect();
    breakdown(ui, title, (total.to_string(), PARCHMENT), &lines);
}
/// Flags sized by stake. Returns the one clicked.
fn flags(
    ui: &mut Ui,
    content: &Content,
    me: &CountryId,
    stakes: &[&FlashpointStake],
) -> Option<CountryId> {
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
        for s in stakes {
            let depth = match s.weight {
                3 => "a party to the dispute",
                2 => "deeply involved",
                _ => "watching",
            };
            let response = theme::flag(ui, s.power, 13.0 + 3.0 * s.weight as f32)
                .on_hover_text(format!("{}: {depth}", name_of(content, s.power)));
            if response.clicked() && s.power != me.0 {
                chosen = Some(id(s.power));
            }
        }
    });
    chosen
}
