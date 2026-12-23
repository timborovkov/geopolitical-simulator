//! War by province: what each army is fighting for, what it holds, and the choice of the
//! next objective.
use super::*;

/// The province being fought for, as a bar with its share taken, and the way to change it.
pub(super) fn advance(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    war: &War,
    front: &Front,
    side: usize,
) -> Option<Outcome> {
    if front.kind == FrontKind::Proxy {
        return None;
    }
    let mut outcome = None;
    let commands = front.sides[side] == world.player || war.leads(&world.player);
    let ours = world.axis_view(content, front.id, side);
    let theirs = world.axis_view(content, front.id, 1 - side);
    ui.add_space(3.0);
    if let Some(v) = &ours
        && target(ui, content, world, front, side, v, OURS).clicked()
    {
        outcome = Some(Outcome::SelectProvince(v.province.clone()));
    }
    if let Some(v) = &theirs
        && target(ui, content, world, front, 1 - side, v, THEIRS).clicked()
    {
        outcome = Some(Outcome::SelectProvince(v.province.clone()));
    }
    if ours.is_none() && theirs.is_none() {
        return None;
    }
    if commands {
        outcome = choose(ui, content, world, front, side).or(outcome);
    }
    outcome
}
fn target(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    front: &Front,
    side: usize,
    view: &AxisView,
    color: Color32,
) -> Response {
    let place = world.province_name(content, &view.province);
    let ours = color == OURS;
    let label = match (ours, view.freeing) {
        (true, false) => format!("We advance on {place}"),
        (true, true) => format!("We fight to free {place}"),
        (false, false) => format!("They advance on {place}"),
        (false, true) => format!("They fight to win back {place}"),
    };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 31.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    let p = ui.painter();
    if response.hovered() {
        p.rect_filled(rect, 1.0, RAISED_HOVER);
    }
    glyph(
        p,
        Pos2::new(rect.left() + 9.0, rect.top() + 10.0),
        if view.freeing {
            "key"
        } else {
            "caret_double_right"
        },
        15.0,
        color,
    );
    let right = p.text(
        Pos2::new(rect.right(), rect.top() + 10.0),
        Align2::RIGHT_CENTER,
        format!("{}%", view.percent),
        bold(13.5),
        PARCHMENT,
    );
    let mut edge = right.left() - 8.0;
    if view.ordered && ours {
        glyph(
            p,
            Pos2::new(edge - 6.0, rect.top() + 10.0),
            "star",
            13.0,
            BRASS_BRIGHT,
        );
        edge -= 18.0;
    }
    line(
        p,
        Pos2::new(rect.left() + 22.0, rect.top() + 10.0),
        Align2::LEFT_CENTER,
        &label,
        body(13.5),
        PARCHMENT,
        edge - rect.left() - 24.0,
    );
    let track = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - 8.0),
        Pos2::new(rect.right(), rect.bottom() - 3.0),
    );
    p.rect_filled(track, 1.0, INK);
    let mut fill = track;
    fill.set_width(track.width() * (view.percent as f32 / 100.0).clamp(0.0, 1.0));
    p.rect_filled(fill, 1.0, color);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_ui(|ui| {
            let choice = world
                .axis_choices(front, side)
                .into_iter()
                .find(|c| c.province == view.province);
            if let Some(c) = choice {
                pace(ui, &place, &c);
            }
            note(
                ui,
                match view.weeks {
                    Some(w) if w <= 52 => format!("At today's pace it falls in about {w} weeks."),
                    Some(_) => "At today's pace it takes more than a year.".into(),
                    None => "At today's odds the line does not move this way.".into(),
                },
            );
        })
}
/// Why a province takes longer or shorter than most, as a tooltip.
fn pace(ui: &mut Ui, place: &str, choice: &AxisChoice) {
    let lines: Vec<_> = choice
        .reasons
        .iter()
        .map(|(l, v)| {
            (
                l.clone(),
                format!("{}% time", theme::signed(i64::from(*v))),
                sign_color(-i64::from(*v)),
            )
        })
        .collect();
    breakdown(
        ui,
        place,
        (
            format!("{}% of the usual time", choice.time),
            grade(200 - choice.time, 80, 95),
        ),
        &lines,
    );
}
/// The list of provinces within reach. Closed until asked for.
fn choose(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    front: &Front,
    side: usize,
) -> Option<Outcome> {
    let axis = state(world)?.theatre.axes.get(&front.id)?;
    let key = egui::Id::new(("axis-open", front.id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    let label = if open {
        "Close the list"
    } else {
        "Choose where to advance"
    };
    if link(ui, label).clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(key, open));
    }
    if !open {
        return None;
    }
    let mut outcome = None;
    let aim = |province: Option<String>| {
        act(TheatreOrder::SetAxis {
            front: front.id,
            province,
        })
    };
    if let Some(goal) = axis.wish[side].as_deref() {
        let place = world.province_name(content, goal);
        ui.horizontal_wrapped(|ui| {
            chip(ui, "star", &format!("Objective: {place}"), BRASS_BRIGHT)
                .on_hover_text("The army works its way there, province by province.");
            if link(ui, "Leave it to the staff").clicked() {
                outcome = Some(Outcome::Order(aim(None)));
            }
        });
    }
    note(
        ui,
        "Next provinces, with their share of the enemy economy and the time they take:",
    );
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for c in world.axis_choices(front, side).iter().take(8) {
            let place = world.province_name(content, &c.province);
            let now = axis.wish[side].as_deref() == Some(c.province.as_str());
            let (rect, response) = row(ui, 26.0, &place, now);
            let p = ui.painter();
            let y = rect.center().y;
            let terrain = province_terrain(&c.province);
            glyph(
                p,
                Pos2::new(rect.left() + 13.0, y),
                if c.freeing {
                    "key"
                } else {
                    terrain_icon(terrain)
                },
                15.0,
                if c.freeing { GOOD } else { BRASS },
            );
            p.text(
                Pos2::new(rect.right() - 8.0, y),
                Align2::RIGHT_CENTER,
                match c.time {
                    ..85 => "Quick",
                    85..=115 => "Average",
                    116..=145 => "Slow",
                    _ => "Very slow",
                },
                bold(13.0),
                grade(200 - c.time, 80, 95),
            );
            let share = province_profile(&c.province).map_or(0, |p| p.economy);
            let worth = p.text(
                Pos2::new(rect.right() - 84.0, y),
                Align2::RIGHT_CENTER,
                format!("{}.{}%", share / 10, share % 10),
                body(13.0),
                MUTED,
            );
            line(
                p,
                Pos2::new(rect.left() + 26.0, y),
                Align2::LEFT_CENTER,
                &place,
                body(13.5),
                PARCHMENT,
                worth.left() - rect.left() - 32.0,
            );
            let order = aim(Some(c.province.clone()));
            let quote = world.strategy_quote(content, &world.player, &order);
            let response = response.on_hover_ui(|ui| {
                pace(ui, &place, c);
                note(
                    ui,
                    format!(
                        "{}.{}% of their economy. {}",
                        share / 10,
                        share % 10,
                        match &quote {
                            Ok(_) => "Press to make it the objective.",
                            Err(reason) => reason,
                        }
                    ),
                );
            });
            if response.clicked() && quote.is_ok() {
                outcome = Some(Outcome::Order(order));
            }
        }
    });
    note(
        ui,
        "Any other province of theirs can be named in its own panel; click it on the map.",
    );
    outcome
}
fn link(ui: &mut Ui, text: &str) -> Response {
    ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(INFO)).sense(Sense::click()))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}
/// Provinces that have changed hands in this war, theirs and ours.
pub(in super::super) fn held(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    war: &War,
) -> Option<Outcome> {
    let state = state(world)?;
    let mine = war.side(&world.player)?;
    let mut outcome = None;
    for (own, title, color) in [
        (true, "Provinces we hold", OURS),
        (false, "Provinces they hold", THEIRS),
    ] {
        let list: Vec<_> = state
            .theatre
            .ground
            .iter()
            .filter(|(_, h)| h.war == war.id && (war.side(&h.by) == Some(mine)) == own)
            .collect();
        if list.is_empty() {
            continue;
        }
        let points: i32 = list.iter().map(|(id, _)| world.ground_garrison(id)).sum();
        theme::section(ui, title);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for (id, h) in &list {
                let color = if own && h.resistance >= PARTISAN_LEVEL {
                    BAD
                } else {
                    color
                };
                let label = world.province_name(content, id);
                let response = chip(ui, if own { "flag" } else { "fire" }, &label, color)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_ui(|ui| resistance_tip(ui, content, world, id, h));
                if response.clicked() {
                    outcome = Some(Outcome::SelectProvince((*id).clone()));
                }
            }
        });
        if own {
            note(
                ui,
                format!(
                    "Garrisons tie down {points} army strength. Everything goes home at the peace unless a treaty says otherwise."
                ),
            );
        } else {
            note(ui, "Industry there stands idle and its taxes are lost.");
        }
    }
    outcome
}
/// Resistance in one occupied province: where it stands, where it goes and why.
pub(crate) fn resistance_tip(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    id: &str,
    h: &HeldGround,
) {
    let parts = world.ground_anger_parts(id);
    let goal = parts.iter().map(|(_, v)| v).sum::<i32>().clamp(0, 100);
    breakdown(
        ui,
        &world.province_name(content, id),
        (
            format!("Resistance {}%, heading for {goal}%", h.resistance),
            grade(100 - h.resistance, 30, 55),
        ),
        &reason_lines(&parts, "%"),
    );
    note(
        ui,
        format!(
            "Held by {} since {}. The garrison ties down {} army strength. From {PARTISAN_LEVEL}% partisans may drive it out.",
            name_of(content, &h.by.0),
            short_date(h.since),
            world.ground_garrison(id)
        ),
    );
}
/// In the panel of a province: make it the goal of the front it lies on.
pub(crate) fn objective(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    province: &str,
) -> Option<Outcome> {
    let state = state(world)?;
    let holder = id(state.province_holder(province)?);
    let mut outcome = None;
    for war in state.wars_of(&world.player) {
        let Some(mine) = war.side(&world.player).map(|s| usize::from(!s)) else {
            continue;
        };
        for front in state.theatre.fronts_of(war.id).filter(|f| {
            f.kind != FrontKind::Proxy
                && f.sides.contains(&holder)
                && (f.sides[mine] == world.player || war.leads(&world.player))
        }) {
            let label = if holder == front.sides[mine] {
                "Free it first"
            } else {
                "Make it our objective"
            };
            let order = act(TheatreOrder::SetAxis {
                front: front.id,
                province: Some(province.into()),
            });
            // Nothing to say about a province behind our own lines.
            let ground = state.theatre.ground.get(province);
            let ours = ground.is_some_and(|h| war.side(&h.by) == war.side(&world.player));
            if ours || holder == front.sides[mine] && ground.is_none() {
                continue;
            }
            outcome = order_button(ui, content, world, order, label, "target").or(outcome);
        }
    }
    outcome
}
