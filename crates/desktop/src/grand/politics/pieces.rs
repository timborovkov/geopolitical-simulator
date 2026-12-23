//! Cards, rows and gauges of the politics panel.
use super::*;

pub(super) fn banner(
    ui: &mut Ui,
    name: &str,
    color: Color32,
    title: &str,
    body: impl FnOnce(&mut Ui),
) {
    theme::card(ui, |ui| {
        let edge = Rect::from_min_size(
            ui.min_rect().left_top() - Vec2::new(6.0, 2.0),
            Vec2::new(3.0, 26.0),
        );
        ui.painter().rect_filled(edge, 1.5, color);
        ui.horizontal(|ui| {
            ui.label(icon_text(name, 20.0, color));
            ui.label(RichText::new(title).font(display(19.0)).color(color));
        });
        body(ui);
    });
}
pub(super) fn gauge(ui: &mut Ui, name: &str, label: &str, value: i32, color: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let p = ui.painter();
    p.rect_filled(
        rect,
        1.0,
        if response.hovered() {
            RAISED_HOVER
        } else {
            ROW
        },
    );
    let left = if rect.width() > 130.0 {
        let at = Pos2::new(rect.left() + 18.0, rect.top() + 17.0);
        glyph(p, at, name, 17.0, color);
        33.0
    } else {
        9.0
    };
    let number = p.text(
        Pos2::new(rect.right() - 9.0, rect.top() + 17.0),
        Align2::RIGHT_CENTER,
        value,
        bold(16.0),
        color,
    );
    line(
        p,
        Pos2::new(rect.left() + left, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        label,
        bold(13.0),
        PARCHMENT,
        number.left() - rect.left() - left - 4.0,
    );
    bar(
        p,
        Rect::from_min_max(
            Pos2::new(rect.left() + 9.0, rect.bottom() - 10.0),
            Pos2::new(rect.right() - 9.0, rect.bottom() - 5.0),
        ),
        value as f32 / 100.0,
        color,
    );
    response
}
pub(super) fn bar(p: &Painter, rect: Rect, share: f32, color: Color32) {
    let round = rect.height() / 2.0;
    p.rect_filled(rect, round, INK);
    let mut fill = rect;
    fill.set_width(rect.width() * share.clamp(0.0, 1.0));
    if fill.width() >= 1.0 {
        p.rect_filled(fill, round.min(fill.width() / 2.0), color);
    }
}
pub(super) fn stage_note(ui: &mut Ui, _world: &World, stage: UnrestStage) {
    let effects = unrest_effects(stage);
    if effects.is_empty() {
        return;
    }
    for (kind, amount) in effects {
        let text = match kind {
            EffectKind::Income => format!("{:.2}% of GDP a year lost", -*amount as f32 / 100.0),
            EffectKind::InfluenceGain => format!("{} influence a day", centi(*amount)),
            _ => format!("{amount}% combat strength"),
        };
        ui.label(RichText::new(text).font(bold(13.5)).color(BAD));
    }
}
pub(super) fn group_tip(ui: &mut Ui, world: &World, p: &Polity, kind: GroupKind) {
    let me = &world.player;
    let g = p.group(kind);
    why(
        ui,
        world.group_name(me, kind),
        g.mood,
        &world.group_reasons(me, kind),
        true,
    );
    let clout = p.clout()[kind as usize];
    let weight = group_weight(clout, g.mood);
    let (effect, each) = group_effect(kind);
    let worth = match effect {
        EffectKind::Income => format!("{:+.2}% of GDP a year", (weight * each) as f32 / 100.0),
        EffectKind::PublicMood => format!("{:+} lasting approval", weight * each),
        EffectKind::Combat => format!("{:+}% combat strength", weight * each),
        _ => format!("{} influence a day", centi(weight * each)),
    };
    ui.label(
        RichText::new(if weight == 0 {
            format!("{clout}% of clout. No bonus or penalty now.")
        } else {
            format!("{clout}% of clout: {worth}.")
        })
        .font(bold(13.5))
        .color(sign_color(i64::from(weight))),
    );
}
pub(super) fn group_row(
    ui: &mut Ui,
    world: &World,
    g: &InterestGroup,
    clout: i32,
    chosen: bool,
) -> Response {
    let name = world.group_name(&world.player, g.kind);
    let (rect, response) = row(ui, 52.0, name, chosen);
    let p = ui.painter();
    let color = mood_color(g.mood);
    let face = Rect::from_center_size(rect.left_center() + Vec2::new(28.0, 0.0), Vec2::splat(38.0));
    portrait(p, face, &g.leader.name, color);
    let badge = face.right_bottom() - Vec2::new(5.0, 5.0);
    p.circle_filled(badge, 9.0, INK);
    glyph(p, badge, group_icon(g.kind), 11.0, BRASS_BRIGHT);
    let wide = rect.width() > 430.0;
    let gauge = if wide { 150.0 } else { 116.0 };
    let left = rect.left() + 58.0;
    let room = rect.width() - 58.0 - gauge - 22.0;
    line(
        p,
        Pos2::new(left, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        name,
        bold(14.0),
        PARCHMENT,
        room,
    );
    glyph(
        p,
        Pos2::new(left + 6.0, rect.top() + 36.0),
        trait_icon(g.leader.quality),
        12.0,
        MUTED,
    );
    line(
        p,
        Pos2::new(left + 17.0, rect.top() + 36.0),
        Align2::LEFT_CENTER,
        &g.leader.name,
        body(13.0),
        MUTED,
        room - 17.0,
    );
    let right = rect.right() - 10.0;
    let track = Rect::from_min_max(
        Pos2::new(right - gauge, rect.top() + 31.0),
        Pos2::new(right, rect.top() + 37.0),
    );
    line(
        p,
        Pos2::new(track.left(), rect.top() + 17.0),
        Align2::LEFT_CENTER,
        mood_word(g.mood),
        bold(13.0),
        color,
        gauge - 34.0,
    );
    p.text(
        Pos2::new(right, rect.top() + 17.0),
        Align2::RIGHT_CENTER,
        format!("{clout}%"),
        bold(14.0),
        PARCHMENT,
    );
    bar(p, track, g.mood as f32 / 100.0, color);
    response
}
pub(super) fn group_actions(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    kind: GroupKind,
) -> Option<Outcome> {
    let mut outcome = None;
    let g = p.group(kind);
    let elected = p.regime.competitive();
    theme::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            chip(
                ui,
                trait_icon(g.leader.quality),
                g.leader.quality.label(),
                INFO,
            )
            .on_hover_text(g.leader.quality.text());
            let (likes, hates): (Vec<_>, Vec<_>) = p
                .statutes()
                .filter(|s| s.stance(kind).abs() == 2)
                .partition(|s| s.stance(kind) > 0);
            for (list, name, color) in [(likes, "thumbs_up", GOOD), (hates, "thumbs_down", BAD)] {
                for s in list.into_iter().take(3) {
                    chip(ui, name, s.label(), color).on_hover_text(s.definition().text);
                }
            }
        });
        let mut actions = vec![
            if p.governs(kind) {
                (
                    PoliticsOrder::Exclude { group: kind },
                    "Drop from government",
                    "minus",
                )
            } else {
                (
                    PoliticsOrder::Include { group: kind },
                    "Bring into government",
                    "plus",
                )
            },
            (
                PoliticsOrder::Court { group: kind },
                if elected {
                    "Offer a party deal"
                } else {
                    "Grant patronage"
                },
                "hand_coins",
            ),
        ];
        if !elected {
            actions.push((PoliticsOrder::Purge { group: kind }, "Purge", "prohibit"));
        }
        let columns = action_columns(ui);
        grid(ui, &actions, columns, |ui, (order, label, icon)| {
            let action = act(order.clone());
            outcome = if matches!(order, PoliticsOrder::Purge { .. }) {
                confirm_order_button(
                    ui,
                    content,
                    world,
                    action,
                    label,
                    icon,
                    "Arrests make enemies, and the frightened rarely tell you so.",
                )
            } else {
                order_button(ui, content, world, action, label, icon)
            }
            .or(outcome.take());
        });
        outcome = society::group_card(ui, content, world, p, kind).or(outcome.take());
    });
    outcome
}
/// Advance, debate and stall as one bar.
pub(super) fn odds_bar(ui: &mut Ui, odds: &BillOdds) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    let p = ui.painter();
    segments(
        p,
        rect,
        &[
            (odds.advance as f32, GOOD),
            (odds.debate as f32, INFO),
            (odds.stall as f32, BAD),
        ],
        100.0,
    );
    let mut x = rect.left();
    for (v, word) in [
        (odds.advance, "moves on"),
        (odds.debate, "debate"),
        (odds.stall, "stall"),
    ] {
        let width = rect.width() * v as f32 / 100.0;
        let text = if width > 100.0 {
            format!("{v}% {word}")
        } else {
            format!("{v}%")
        };
        if width > 30.0 {
            p.text(
                Pos2::new(x + width / 2.0, rect.center().y),
                Align2::CENTER_CENTER,
                text,
                bold(12.5),
                INK,
            );
        }
        x += width;
    }
    response.on_hover_ui(|ui| {
        let lines: Vec<_> = odds
            .reasons
            .iter()
            .map(|(label, v)| {
                (
                    label.clone(),
                    theme::signed(i64::from(*v)),
                    sign_color(i64::from(*v)),
                )
            })
            .collect();
        breakdown(
            ui,
            "Chance to move on",
            (format!("{}%", odds.advance), GOOD),
            &lines,
        );
        note(ui, "A debate adds momentum. Three stalls kill the bill.");
    })
}
pub(super) fn bill_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    b: &Bill,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(icon_text(
                category_icon(b.law.category()),
                20.0,
                BRASS_BRIGHT,
            ));
            ui.add(
                egui::Label::new(
                    RichText::new(b.law.label())
                        .font(display(19.0))
                        .color(PARCHMENT),
                )
                .truncate(),
            );
        });
        phase_track(ui, world, b);
        if let Some(day) = b.referendum {
            let reasons = world.referendum_reasons(me, b.law);
            let chance = sum(&reasons).clamp(10, 90);
            theme::meter(
                ui,
                chance as f32 / 100.0,
                grade(chance, 40, 55),
                &format!("{chance}% yes · vote in {}", span(days_left(world, day))),
            )
            .on_hover_ui(|ui| why(ui, "Referendum", chance, &reasons, true));
        } else if b.decree {
            note(
                ui,
                format!("In force in {}.", span(days_left(world, b.next_review))),
            );
        } else if let Some(odds) = world.bill_odds(me) {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Next review in {}",
                        span(days_left(world, b.next_review))
                    ))
                    .font(bold(13.5))
                    .color(MUTED),
                );
                for i in 0..MAX_STALLS {
                    let color = if i < b.stalls { BAD } else { FAINT };
                    ui.label(icon_text("x_circle", 14.0, color))
                        .on_hover_text(format!("{} of {MAX_STALLS} stalls", b.stalls));
                }
            });
            odds_bar(ui, &odds);
        }
        supporters(ui, world, b.law);
        if !b.decree {
            let actions = [
                (PoliticsOrder::Push, "Call in favours", "caret_double_up"),
                (PoliticsOrder::Compromise, "Compromise", "handshake"),
                (PoliticsOrder::Referendum, "Referendum", "check_circle"),
                (PoliticsOrder::Withdraw, "Withdraw", "close"),
            ];
            let elected = world
                .politics_of(me)
                .is_some_and(|p| p.regime.competitive());
            let actions: Vec<_> = actions
                .into_iter()
                .filter(|(o, _, _)| elected || *o != PoliticsOrder::Referendum)
                .collect();
            let columns = action_columns(ui);
            grid(ui, &actions, columns, |ui, (order, label, icon)| {
                outcome = order_button(ui, content, world, act(order.clone()), label, icon)
                    .or(outcome.take());
            });
        }
    });
    outcome
}
pub(super) fn phase_track(ui: &mut Ui, world: &World, b: &Bill) {
    let phases = world.bill_phases(&world.player, b);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
    let p = ui.painter();
    let n = phases.len();
    let step = rect.width() / n as f32;
    let y = rect.top() + 13.0;
    let at = |i: usize| rect.left() + step * (i as f32 + 0.5);
    for i in 1..n {
        let color = if i <= usize::from(b.phase) {
            BRASS_BRIGHT
        } else {
            LINE
        };
        p.hline(at(i - 1)..=at(i), y, Stroke::new(3.0_f32, color));
    }
    for (i, name) in phases.iter().enumerate() {
        let c = Pos2::new(at(i), y);
        let done = i < usize::from(b.phase);
        let now = i == usize::from(b.phase);
        let color = if done || now { BRASS_BRIGHT } else { LINE };
        p.circle_filled(c, 9.0, if done { color } else { INK });
        p.circle_stroke(c, 9.0, Stroke::new(2.0_f32, color));
        if done {
            let tick = [
                Vec2::new(-4.0, 0.0),
                Vec2::new(-1.0, 3.0),
                Vec2::new(4.0, -3.0),
            ];
            let tick = tick.map(|d| c + d).to_vec();
            p.add(Shape::line(tick, Stroke::new(2.0_f32, INK)));
        } else if now {
            p.circle_filled(c, 4.0, color);
        }
        line(
            p,
            Pos2::new(c.x, rect.top() + 33.0),
            Align2::CENTER_CENTER,
            name,
            bold(12.5),
            if now { PARCHMENT } else { MUTED },
            step - 4.0,
        );
    }
}
/// Friends to the left, foes to the right, sized by clout.
pub(super) fn supporters(ui: &mut Ui, world: &World, law: Statute) {
    let me = &world.player;
    let leanings = world.law_leanings(me, law);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, INK);
    let mut left = rect.left() + 2.0;
    let mut right = rect.right() - 2.0;
    let room = rect.width() - 4.0;
    for l in &leanings {
        let width = room * l.clout as f32 / 100.0;
        if l.lean == 0 || width < 1.0 {
            continue;
        }
        let strong = l.lean.abs() >= 2;
        let color = if l.lean > 0 { GOOD } else { BAD };
        let color = if strong {
            color
        } else {
            color.lerp_to_gamma(INK, 0.42)
        };
        let x = if l.lean > 0 { left } else { right - width };
        let part = Rect::from_min_size(
            Pos2::new(x, rect.top() + 2.0),
            Vec2::new((width - 1.5).max(1.0), rect.height() - 4.0),
        );
        p.rect_filled(part, 1.0, color);
        if l.governs {
            p.hline(
                part.x_range(),
                part.bottom() - 1.0,
                Stroke::new(2.0_f32, BRASS_BRIGHT),
            );
        }
        if width > 20.0 {
            glyph(p, part.center(), group_icon(l.group), 13.0, INK);
        }
        if l.lean > 0 {
            left += width;
        } else {
            right -= width;
        }
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        for (title, sign, color) in [("In favour", 1, GOOD), ("Against", -1, BAD)] {
            ui.label(RichText::new(title).font(display(16.0)).color(color));
            let mut any = false;
            for l in leanings.iter().filter(|l| l.lean.signum() == sign) {
                any = true;
                ui.label(
                    RichText::new(format!(
                        "{} {}%{}",
                        world.group_name(me, l.group),
                        l.clout,
                        if l.governs { ", in government" } else { "" }
                    ))
                    .font(body(14.0))
                    .color(PARCHMENT),
                );
            }
            if !any {
                note(ui, "Nobody.");
            }
        }
    });
}
pub(super) fn law_row(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    d: &StatuteDefinition,
    current: bool,
    chosen: bool,
) -> bool {
    let (rect, response) = row(ui, 44.0, d.law.label(), chosen || current);
    let p = ui.painter();
    let mut right = rect.right() - 10.0;
    if current {
        right = p
            .text(
                Pos2::new(right, rect.center().y),
                Align2::RIGHT_CENTER,
                "In force",
                bold(13.0),
                BRASS_BRIGHT,
            )
            .left();
    } else {
        let odds = world.law_odds(&world.player, d.law);
        right = p
            .text(
                Pos2::new(right, rect.center().y),
                Align2::RIGHT_CENTER,
                format!("{}%", odds.advance),
                bold(15.0),
                grade(odds.advance, 35, 55),
            )
            .left();
    }
    let room = right - rect.left() - 24.0;
    line(
        p,
        Pos2::new(rect.left() + 12.0, rect.top() + 14.0),
        Align2::LEFT_CENTER,
        d.law.label(),
        bold(14.0),
        PARCHMENT,
        room,
    );
    line(
        p,
        Pos2::new(rect.left() + 12.0, rect.top() + 31.0),
        Align2::LEFT_CENTER,
        d.text,
        body(12.5),
        MUTED,
        room,
    );
    response
        .on_hover_ui(|ui| {
            ui.set_max_width(300.0);
            ui.label(
                RichText::new(d.law.label())
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
            );
            note(ui, d.text);
            for (kind, amount) in d.effects {
                let effect = Effect {
                    kind: *kind,
                    amount: *amount,
                    days: None,
                    target: None,
                };
                ui.label(
                    RichText::new(effect_text(content, &world.player, &effect))
                        .font(bold(13.5))
                        .color(effect_color(&effect)),
                );
            }
        })
        .clicked()
}
pub(super) fn law_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    me: &CountryId,
    d: &StatuteDefinition,
) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        supporters(ui, world, d.law);
        odds_bar(ui, &world.law_odds(me, d.law));
        let change = world.law_change(me, d.law);
        let old = world.law_in_force(me, d.category).definition();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            for e in &change {
                chip(
                    ui,
                    effect_icon(e.kind),
                    &effect_text(content, me, e),
                    effect_color(e),
                );
            }
            for (value, name, label) in [
                (d.legitimacy - old.legitimacy, "scales", "legitimacy"),
                (d.order - old.order, "eye", "control"),
            ] {
                if value != 0 {
                    chip(
                        ui,
                        name,
                        &format!("{} {label}", theme::signed(i64::from(value))),
                        sign_color(i64::from(value)),
                    );
                }
            }
        });
        let propose = act(PoliticsOrder::Propose {
            law: d.law,
            decree: false,
        });
        outcome = prime_order_button(ui, content, world, propose, "Propose this law", "gavel")
            .or(outcome.take());
        let p = world.politics_of(me);
        if d.category != LawCategory::Rule
            && p.is_some_and(|p| !p.regime.competitive() || p.emergency())
        {
            let decree = act(PoliticsOrder::Propose {
                law: d.law,
                decree: true,
            });
            outcome = order_button(ui, content, world, decree, "Rule by decree", "signature")
                .or(outcome.take());
        }
    });
    outcome
}
/// Five steps from calm to breaking point, with the marker where the country stands.
pub(super) fn ladder(ui: &mut Ui, world: &World, p: &Polity) {
    let me = &world.player;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), Sense::hover());
    let painter = ui.painter();
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 6.0, rect.top() + 34.0),
        Pos2::new(rect.right() - 6.0, rect.top() + 42.0),
    );
    let x = |v: i32| track.left() + track.width() * v as f32 / 100.0;
    for (stage, from, to) in [
        (UnrestStage::Calm, 0, 20),
        (UnrestStage::Protests, 20, 40),
        (UnrestStage::Strikes, 40, 60),
        (UnrestStage::Crisis, 60, 100),
    ] {
        let here = p.stage.min(UnrestStage::Crisis) == stage;
        let color = stage_color(stage);
        let part = Rect::from_x_y_ranges(x(from) + 1.0..=x(to) - 1.0, track.y_range());
        painter.rect_filled(
            part,
            1.0,
            if here {
                color
            } else {
                color.lerp_to_gamma(INK, 0.62)
            },
        );
        line(
            painter,
            Pos2::new(part.center().x, rect.top() + 54.0),
            Align2::CENTER_CENTER,
            stage.label(),
            bold(12.5),
            if here { PARCHMENT } else { MUTED },
            part.width() - 4.0,
        );
    }
    let color = stage_color(p.stage);
    let marker = Pos2::new(
        x(p.unrest).clamp(track.left() + 14.0, track.right() - 14.0),
        rect.top() + 14.0,
    );
    painter.circle_filled(marker, 13.0, color);
    glyph(painter, marker, stage_icon(p.stage), 15.0, INK);
    painter.vline(
        x(p.unrest),
        rect.top() + 27.0..=track.bottom(),
        Stroke::new(2.0_f32, PARCHMENT),
    );
    let reasons = world.unrest_reasons(me);
    let target = sum(&reasons).clamp(0, 100);
    if (target - p.unrest).abs() > 2 {
        let c = Pos2::new(x(target), track.center().y);
        painter.circle_stroke(c, 6.0, Stroke::new(2.0_f32, PARCHMENT));
    }
    response.on_hover_ui(|ui| {
        why(ui, "Unrest", p.unrest, &reasons, false);
        stage_note(ui, world, p.stage);
        note(ui, "The hollow ring marks where unrest is heading.");
    });
}
pub(super) fn movement_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    m: &PopularMovement,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            let heat = grade(100 - m.radicalism, 35, 65);
            let (ring, response) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
            let p = ui.painter();
            let c = ring.center();
            arc(p, c, 19.0, 0.0, 2.0 * PI, Stroke::new(5.0_f32, INK));
            arc(
                p,
                c,
                19.0,
                PI / 2.0,
                PI / 2.0 + 2.0 * PI * m.radicalism as f32 / 100.0,
                Stroke::new(5.0_f32, heat),
            );
            glyph(p, c, group_icon(m.leader), 17.0, PARCHMENT);
            response.on_hover_text(format!(
                "{}% radical. The hotter it runs, the more unrest it adds.",
                m.radicalism
            ));
            ui.vertical(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(movement_title(m))
                            .font(bold(15.5))
                            .color(PARCHMENT),
                    )
                    .truncate(),
                );
                note(
                    ui,
                    format!(
                        "{} · {}% support{}",
                        world.group_name(me, m.leader),
                        m.support,
                        if m.talks_until.is_some() {
                            " · in talks"
                        } else {
                            ""
                        }
                    ),
                );
            });
        });
        let columns = if ui.available_width() >= 440.0 { 3 } else { 1 };
        let options = [
            (
                PoliticsOrder::Concede { movement: m.id },
                if m.defending {
                    "Withdraw the bill"
                } else {
                    "Take it up"
                },
                "check",
            ),
            (
                PoliticsOrder::Negotiate { movement: m.id },
                "Open talks",
                "chats",
            ),
            (
                PoliticsOrder::Repress { movement: m.id },
                "Crush it",
                "hand_fist",
            ),
        ];
        grid(ui, &options, columns, |ui, (order, label, icon)| {
            outcome = order_button(ui, content, world, act(order.clone()), label, icon)
                .or(outcome.take());
        });
        outcome = society::movement_people(ui, content, world, m).or(outcome.take());
    });
    outcome
}
pub(super) fn history(ui: &mut Ui, p: &Polity) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 88.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, ROW);
    // Two lines need two names.
    let first = painter.text(
        rect.left_top() + Vec2::new(10.0, 10.0),
        Align2::LEFT_CENTER,
        "Legitimacy",
        bold(12.0),
        BRASS_BRIGHT,
    );
    painter.text(
        first.right_center() + Vec2::new(14.0, 0.0),
        Align2::LEFT_CENTER,
        "Unrest",
        bold(12.0),
        BAD,
    );
    let plot = Rect::from_min_max(
        rect.left_top() + Vec2::new(10.0, 22.0),
        rect.right_bottom() - Vec2::new(10.0, 9.0),
    );
    painter.hline(plot.x_range(), plot.center().y, Stroke::new(1.0_f32, LINE));
    let n = p.unrest_history.len().max(2);
    for (list, color) in [
        (&p.legitimacy_history, BRASS_BRIGHT),
        (&p.unrest_history, BAD),
    ] {
        let points: Vec<Pos2> = list
            .iter()
            .enumerate()
            .map(|(i, v)| {
                Pos2::new(
                    plot.left() + plot.width() * i as f32 / (n - 1) as f32,
                    plot.bottom() - plot.height() * *v as f32 / 100.0,
                )
            })
            .collect();
        if let Some(last) = points.last() {
            painter.circle_filled(*last, 3.0, color);
        }
        painter.add(Shape::line(points, Stroke::new(2.0_f32, color)));
    }
    response.on_hover_ui(|ui| {
        ui.label(
            RichText::new("Legitimacy")
                .font(bold(14.0))
                .color(BRASS_BRIGHT),
        );
        ui.label(RichText::new("Unrest").font(bold(14.0)).color(BAD));
        note(
            ui,
            format!("Month by month, last {} months.", p.unrest_history.len()),
        );
    });
}
