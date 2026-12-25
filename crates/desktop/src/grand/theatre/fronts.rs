//! Front cards: progress, odds with reasons, supply, and the orders themselves.
use super::*;

/// Every front of a war, the player's own first.
pub(in super::super) fn war_fronts(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    war: &War,
) -> Option<Outcome> {
    let state = state(world)?;
    let side = usize::from(war.side(&world.player) != Some(true));
    let mut outcome = None;
    let mut fronts: Vec<&Front> = state.theatre.fronts_of(war.id).collect();
    fronts.sort_by_key(|f| (f.sides[side] != world.player, f.id));
    for front in fronts {
        ui.push_id(front.id, |ui| {
            outcome = front_card(ui, content, world, war, front, side).or(outcome.take());
        });
    }
    outcome
}
fn front_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    war: &War,
    front: &Front,
    side: usize,
) -> Option<Outcome> {
    let report = world.front_report(content, front.id)?;
    let (ours, theirs) = (&report.sides[side], &report.sides[1 - side]);
    let own = if side == 0 { 1 } else { -1 };
    let mut outcome = None;
    egui::Frame::new()
        .fill(ROW)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            header(ui, front, &report);
            // Forces, odds and ground in one picture.
            let odds = report.odds_for(side == 0);
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 74.0), Sense::hover());
            let p = ui.painter();
            let radius = 27.0;
            let center = Pos2::new(rect.center().x, rect.top() + 32.0);
            dial(p, center, radius, odds, grade(odds, 35, 55));
            let room = rect.width() / 2.0 - radius - 18.0;
            // Nobody counts the other army; contact at the front narrows the guess.
            let enemy = &front.sides[1 - side];
            let seen = world.judged_strength(&world.player, enemy, &[], theirs.power, true);
            for (report, right, color, code, power) in [
                (
                    ours,
                    false,
                    OURS,
                    &front.sides[side],
                    ours.power.to_string(),
                ),
                (theirs, true, THEIRS, enemy, seen.text()),
            ] {
                let (x, anchor, dir) = if right {
                    (rect.right(), Align2::RIGHT_CENTER, -1.0)
                } else {
                    (rect.left(), Align2::LEFT_CENTER, 1.0)
                };
                let flag = Rect::from_center_size(
                    Pos2::new(x + dir * 14.0, rect.top() + 14.0),
                    Vec2::new(26.0, 19.5),
                );
                paint_flag(ui.ctx(), p, flag, &code.0);
                p.text(
                    Pos2::new(x + dir * 36.0, rect.top() + 14.0),
                    anchor,
                    power,
                    display(if right { 17.0 } else { 21.0 }),
                    color,
                );
                let order = report.order.map_or("", FrontOrder::label);
                line(
                    p,
                    Pos2::new(x, rect.top() + 36.0),
                    anchor,
                    &if right {
                        order.to_owned()
                    } else {
                        format!("{order} · supply {}", report.supply)
                    },
                    body(12.5),
                    MUTED,
                    room,
                );
            }
            let bar = Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - 12.0),
                rect.right_bottom() - Vec2::new(0.0, 3.0),
            );
            ground(p, bar, front.progress * own);
            response.on_hover_ui(|ui| {
                let reasons: Vec<_> = report
                    .reasons()
                    .into_iter()
                    .map(|(l, v)| (l, v * own))
                    .collect();
                breakdown(
                    ui,
                    "Next battle",
                    (format!("{odds}% to gain ground"), grade(odds, 35, 55)),
                    &reason_lines(&reasons, "%"),
                );
                note(
                    ui,
                    format!(
                        "Ground gained so far: {}. A complete breakthrough at 100 holds about six provinces in ten.",
                        theme::signed(i64::from(front.progress * own))
                    ),
                );
            });
            conditions(ui, front, &report, side);
            outcome = axis::advance(ui, content, world, war, front, side);
            if front.sides[side] == world.player || war.leads(&world.player) {
                outcome = orders(ui, content, world, front, ours.order, side).or(outcome.take());
            } else {
                note(
                    ui,
                    format!(
                        "{} commands here. You can post formations to help.",
                        name_of(content, &front.sides[side].0)
                    ),
                );
            }
            if let Some(last) = front.actions.last() {
                latest(ui, last, side);
            } else {
                note(ui, "The armies are moving up. No battle yet.");
            }
        });
    ui.add_space(6.0);
    outcome
}
fn header(ui: &mut Ui, front: &Front, report: &FrontReport) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    let kind = match front.kind {
        FrontKind::Land => "strategy",
        FrontKind::Landing => "anchor",
        FrontKind::Proxy => "detective",
    };
    glyph(p, Pos2::new(rect.left() + 10.0, y), kind, 18.0, BRASS);
    let ground = match report.season {
        Some(season) => format!("{} · {season}", front.terrain.label()),
        None => front.terrain.label().to_owned(),
    };
    let tag = p.text(
        Pos2::new(rect.right(), y),
        Align2::RIGHT_CENTER,
        ground,
        body(12.5),
        if report.season.is_some() { WARN } else { MUTED },
    );
    glyph(
        p,
        Pos2::new(tag.left() - 11.0, y),
        terrain_icon(front.terrain),
        14.0,
        MUTED,
    );
    line(
        p,
        Pos2::new(rect.left() + 26.0, y),
        Align2::LEFT_CENTER,
        &front.name,
        display(17.0),
        PARCHMENT,
        tag.left() - rect.left() - 52.0,
    );
}
/// Ground held by each side, seen from the left.
fn ground(p: &Painter, bar: Rect, progress: i32) {
    p.rect_filled(bar, 1.0, INK);
    let inner = bar.shrink(1.0);
    let x = inner.left() + inner.width() * (0.5 + progress as f32 / 200.0).clamp(0.02, 0.98);
    let y = inner.y_range();
    p.rect_filled(Rect::from_x_y_ranges(inner.left()..=x, y), 1.0, OURS);
    p.rect_filled(Rect::from_x_y_ranges(x..=inner.right(), y), 1.0, THEIRS);
    p.vline(
        bar.center().x,
        bar.y_range(),
        Stroke::new(1.0_f32, Color32::from_black_alpha(130)),
    );
    p.vline(
        x,
        bar.y_range().expand(3.0),
        Stroke::new(3.0_f32, PARCHMENT),
    );
}
fn conditions(ui: &mut Ui, front: &Front, report: &FrontReport, side: usize) {
    let own = if side == 0 { 1 } else { -1 };
    let ours = &report.sides[side];
    let balance = |v: i32| (50 + v * own / 2).clamp(0, 100);
    ui.columns(4, |cells| {
        gauge(
            &mut cells[0],
            "truck",
            "Supply",
            ours.supply,
            grade(ours.supply, 45, 70),
        )
        .on_hover_ui(|ui| {
            breakdown(
                ui,
                "Supply",
                (ours.supply.to_string(), grade(ours.supply, 45, 70)),
                &reason_lines(&ours.supply_reasons, ""),
            );
        });
        gauge(
            &mut cells[1],
            "strategy",
            "Plan",
            front.planning[side] * 100 / PLANNING_CAP,
            INFO,
        )
        .on_hover_text(format!(
            "Preparation adds {}% to your next attack, up to {PLANNING_CAP}%. It grows while you hold or probe and is used up by attacks.",
            front.planning[side]
        ));
        gauge(
            &mut cells[2],
            "airplane",
            "Sky",
            balance(report.air),
            grade(balance(report.air), 35, 50),
        )
        .on_hover_text("Share of the sky you control over this front. Worth up to 15% strength.");
        gauge(
            &mut cells[3],
            "boat",
            "Sea",
            balance(report.sea),
            grade(balance(report.sea), 35, 50),
        )
        .on_hover_text(
            "Share of the sea you control. It carries supplies, landings and blockades.",
        );
    });
}
fn orders(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    front: &Front,
    current: Option<FrontOrder>,
    side: usize,
) -> Option<Outcome> {
    let options = FrontOrder::ALL
        .iter()
        .map(|order| {
            let action = act(TheatreOrder::SetFrontOrder {
                front: front.id,
                order: Some(*order),
            });
            (
                action,
                order.label(),
                order_icon(*order),
                current == Some(*order),
            )
        })
        .collect();
    let mut outcome = order_choice(ui, content, world, options);
    if front.orders[side].is_some() {
        let quote = world.strategy_quote(
            content,
            &world.player,
            &act(TheatreOrder::SetFrontOrder {
                front: front.id,
                order: None,
            }),
        );
        ui.horizontal(|ui| {
            let link = ui
                .add(
                    egui::Label::new(
                        RichText::new("Follow the national stance")
                            .font(body(13.0))
                            .color(INFO),
                    )
                    .sense(Sense::click()),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_ui(|ui| quote_tooltip(ui, "Follow the national stance", &quote));
            if link.clicked() && quote.is_ok() {
                outcome = Some(Outcome::Order(act(TheatreOrder::SetFrontOrder {
                    front: front.id,
                    order: None,
                })));
            }
        });
    }
    outcome
}
fn latest(ui: &mut Ui, battle: &Engagement, side: usize) {
    let own = if side == 0 { 1 } else { -1 };
    let gain = battle.change * own;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    let color = sign_color(i64::from(gain));
    let icon = match gain.signum() {
        1 => "caret_double_up",
        -1 => "caret_down",
        _ => "minus",
    };
    glyph(p, Pos2::new(rect.left() + 9.0, y), icon, 14.0, color);
    let value = p.text(
        Pos2::new(rect.right(), y),
        Align2::RIGHT_CENTER,
        theme::signed(i64::from(gain)),
        bold(14.0),
        color,
    );
    line(
        p,
        Pos2::new(rect.left() + 22.0, y),
        Align2::LEFT_CENTER,
        &format!("{}, {}", battle.name, short_date(battle.day)),
        body(13.0),
        MUTED,
        value.left() - rect.left() - 30.0,
    );
    let chance = if side == 0 {
        battle.odds
    } else {
        100 - battle.odds
    };
    let reasons: Vec<_> = battle
        .reasons
        .iter()
        .map(|(l, v)| (l.clone(), v * own))
        .collect();
    response.on_hover_ui(|ui| {
        breakdown(
            ui,
            &battle.name,
            (theme::signed(i64::from(gain)), color),
            &reason_lines(&reasons, "%"),
        );
        note(ui, format!("We went in with a {chance}% chance."));
    });
}
/// The nuclear ladder, shown for as long as the war can climb it.
pub(in super::super) fn ladder(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    war: &War,
) -> Option<Outcome> {
    let room = state(world)?.theatre.rooms.get(&war.id)?;
    if room.ladder == 0 {
        return None;
    }
    let danger = |step: i32| match step {
        1 => INFO,
        2 => WARN,
        _ => BAD,
    };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, danger(room.ladder).gamma_multiply(0.12));
    glyph(
        p,
        Pos2::new(rect.left() + 20.0, rect.center().y),
        "radioactive",
        24.0,
        danger(room.ladder),
    );
    line(
        p,
        Pos2::new(rect.left() + 42.0, rect.top() + 14.0),
        Align2::LEFT_CENTER,
        &format!("Nuclear ladder: {}", ladder_name(room.ladder)),
        bold(14.5),
        PARCHMENT,
        rect.width() - 52.0,
    );
    let left = rect.left() + 42.0;
    let width = (rect.width() - 52.0) / NUCLEAR_TOP as f32;
    for step in 1..=NUCLEAR_TOP {
        let x = left + width * (step - 1) as f32;
        let cell = Rect::from_min_size(
            Pos2::new(x, rect.bottom() - 16.0),
            Vec2::new(width - 4.0, 7.0),
        );
        let lit = step <= room.ladder;
        let color = if lit { danger(step) } else { INK };
        p.rect_filled(cell, 1.0, color);
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        for step in 1..=NUCLEAR_TOP {
            let here = step == room.ladder;
            ui.label(
                RichText::new(format!("{step}. {}", ladder_name(step)))
                    .font(bold(14.0))
                    .color(if here { danger(step) } else { MUTED }),
            );
            if here {
                note(ui, ladder_text(step));
            }
        }
    });
    if !war.leads(&world.player) {
        return None;
    }
    if room.ladder >= 4 {
        let waited = room
            .ladder_since
            .map_or(0, |d| world.day.units() - d.units());
        chip(
            ui,
            "hourglass",
            &format!(
                "{} until both countries are ruined",
                span(NUCLEAR_BRINK_DAYS.saturating_sub(waited))
            ),
            BAD,
        );
    } else {
        note(ui, ladder_text(room.ladder));
    }
    let side = usize::from(war.side(&world.player) != Some(true));
    if room.defiant[side] {
        prime_order_button(
            ui,
            content,
            world,
            act(TheatreOrder::StandDown { war: war.id }),
            "Step back from the brink",
            "dove",
        )
    } else if room.ladder >= 3 {
        confirm_order_button(
            ui,
            content,
            world,
            act(TheatreOrder::Defy { war: war.id }),
            "Defy the standoff",
            "warning",
            "This can end with both countries ruined and no winner.",
        )
    } else {
        None
    }
}
