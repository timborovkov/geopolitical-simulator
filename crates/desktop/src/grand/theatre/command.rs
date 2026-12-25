//! Formations with their commanders, stores, production and doctrine.
use super::*;

fn trait_icon(style: CommanderTrait) -> &'static str {
    match style {
        CommanderTrait::Bold => "lightning",
        CommanderTrait::Careful => "shield",
        CommanderTrait::Planner => "strategy",
        CommanderTrait::Quartermaster => "truck",
        CommanderTrait::Inspiring => "megaphone",
        CommanderTrait::Specialist => "mountains",
    }
}
/// Name of the front or campaign a formation is posted to.
fn post_name(content: &Content, state: &StrategyState, post: u64) -> Option<String> {
    state
        .theatre
        .front(post)
        .map(|f| f.name.clone())
        .or_else(|| {
            let c = state.theatre.campaign(post)?;
            Some(format!("Campaign: {}", name_of(content, &c.target)))
        })
}
/// Every formation as a card; pressing one opens its orders.
pub(in super::super) fn formations(
    ui: &mut Ui,
    content: &Content,
    world: &World,
) -> Option<Outcome> {
    let state = state(world)?;
    let command = state.theatre.commands.get(&world.player)?;
    let strengths = world.formation_strengths(&world.player);
    let key = egui::Id::new("open-formation");
    let open: Option<u32> = ui.data(|d| d.get_temp(key));
    let mut outcome = None;
    let garrison = world.garrison_points(&world.player);
    if garrison > 0 {
        note(
            ui,
            format!("{garrison} army strength is away on garrison duty."),
        );
    }
    let largest = strengths.iter().copied().max().unwrap_or(1).max(1);
    for (f, strength) in command.formations.iter().zip(strengths) {
        let chosen = open == Some(f.id);
        let response = card(ui, content, state, f, strength, largest, chosen);
        if response.clicked() {
            let next = (!chosen).then_some(f.id);
            ui.data_mut(|d| match next {
                Some(id) => d.insert_temp(key, id),
                None => d.remove::<u32>(key),
            });
        }
        if chosen {
            ui.push_id(f.id, |ui| {
                egui::Frame::new()
                    .fill(ROW)
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        outcome = orders(ui, content, world, f).or(outcome.take());
                    });
            });
        }
    }
    outcome
}
fn card(
    ui: &mut Ui,
    content: &Content,
    state: &StrategyState,
    f: &Formation,
    strength: i32,
    largest: i32,
    chosen: bool,
) -> Response {
    let (rect, response) = row(ui, 58.0, &f.name, chosen);
    let p = ui.painter();
    // Painted emblem: the arm in a shield, with experience as pips beneath it.
    let badge = Rect::from_center_size(
        Pos2::new(rect.left() + 30.0, rect.center().y),
        Vec2::splat(40.0),
    );
    let tone = match f.kind.branch() {
        Branch::Army => GOOD,
        Branch::Navy => INFO,
        Branch::Air => VIOLET,
    };
    let shield: Vec<Pos2> = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.62), (0.5, 1.0), (0.0, 0.62)]
        .iter()
        .map(|(x, y)| badge.min + Vec2::new(x * badge.width(), y * badge.height()))
        .collect();
    p.add(Shape::convex_polygon(
        shield,
        tone.lerp_to_gamma(INK, 0.72),
        Stroke::new(1.5_f32, tone),
    ));
    glyph(
        p,
        badge.center() - Vec2::new(0.0, 4.0),
        kind_icon(f.kind),
        20.0,
        PARCHMENT,
    );
    let bars = (rect.width() * 0.3).clamp(92.0, 160.0);
    let left = rect.left() + 60.0;
    let room = rect.width() - bars - 84.0;
    line(
        p,
        Pos2::new(left, rect.top() + 12.0),
        Align2::LEFT_CENTER,
        &format!("{} · {}", f.name, f.kind.label()),
        bold(14.5),
        PARCHMENT,
        room,
    );
    // Experience as pips under the emblem.
    for i in 0..(f.commander.experience / 25 + 1).clamp(1, 4) {
        let at = Pos2::new(badge.left() + 8.0 + 8.0 * i as f32, badge.bottom() + 5.0);
        p.circle_filled(at, 2.2, BRASS_BRIGHT);
    }
    glyph(
        p,
        Pos2::new(left + 7.0, rect.top() + 29.0),
        trait_icon(f.commander.style),
        13.0,
        BRASS_BRIGHT,
    );
    line(
        p,
        Pos2::new(left + 18.0, rect.top() + 29.0),
        Align2::LEFT_CENTER,
        &format!(
            "{}, {}",
            f.commander.name,
            f.commander.style.label().to_lowercase()
        ),
        body(13.0),
        MUTED,
        room - 18.0,
    );
    let (where_to, color) = match (f.refit_until, f.post) {
        (Some(day), _) => (format!("Retraining until {}", short_date(day)), WARN),
        (_, Some(post)) => (
            post_name(content, state, post).unwrap_or_else(|| "On its way home".into()),
            OURS,
        ),
        _ => ("In reserve".into(), FAINT),
    };
    line(
        p,
        Pos2::new(left, rect.top() + 46.0),
        Align2::LEFT_CENTER,
        &where_to,
        body(12.5),
        color,
        room,
    );
    let x = rect.right() - bars - 10.0;
    for (y, value, share, color) in [
        (
            19.0,
            strength.to_string(),
            strength as f32 / largest as f32,
            tone,
        ),
        (
            41.0,
            format!("{}%", f.organisation),
            f.organisation as f32 / 100.0,
            grade(f.organisation, 35, 60),
        ),
    ] {
        let number = p.text(
            Pos2::new(rect.right() - 10.0, rect.top() + y),
            Align2::RIGHT_CENTER,
            value,
            bold(13.0),
            PARCHMENT,
        );
        let track = Rect::from_min_max(
            Pos2::new(x, rect.top() + y - 4.0),
            Pos2::new(
                (number.left() - 8.0).min(rect.right() - 46.0),
                rect.top() + y + 4.0,
            ),
        );
        p.rect_filled(track, 1.0, INK);
        let mut fill = track;
        fill.set_width(track.width() * share.clamp(0.0, 1.0));
        p.rect_filled(fill, 1.0, color);
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(
            RichText::new(&f.name)
                .font(display(17.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, format!("Strength {strength}. {}", f.kind.about()));
        note(
            ui,
            format!(
                "Organisation {}%. Tired formations fight at down to 60% of their strength.",
                f.organisation
            ),
        );
        ui.label(
            RichText::new(format!(
                "{}: experience {}",
                f.commander.name, f.commander.experience
            ))
            .font(bold(14.0))
            .color(PARCHMENT),
        );
        note(ui, f.commander.style.about());
    })
}
fn orders(ui: &mut Ui, content: &Content, world: &World, f: &Formation) -> Option<Outcome> {
    let state = state(world)?;
    let me = &world.player;
    let mut outcome = None;
    let mut posts: Vec<(TheatreOrder, String, &str)> = vec![];
    let to = |post| TheatreOrder::AssignFormation {
        formation: f.id,
        post,
    };
    for war in state.wars_of(me) {
        for front in state.theatre.fronts_of(war.id) {
            posts.push((to(Some(front.id)), front.name.clone(), "strategy"));
        }
    }
    for c in state.theatre.campaigns.iter().filter(|c| &c.actor == me) {
        let label = format!("Campaign: {}", name_of(content, &c.target));
        posts.push((to(Some(c.id)), label, "flag"));
    }
    if f.pinned {
        posts.push((to(None), "Leave it to the staff".into(), "users"));
    }
    if !posts.is_empty() {
        note(ui, "Send it to");
        let columns = action_columns(ui);
        grid(ui, &posts, columns, |ui, (order, label, icon)| {
            outcome = order_button(ui, content, world, act(order.clone()), label, icon)
                .or(outcome.take());
        });
    }
    note(ui, "Retrain it as");
    let kinds: Vec<FormationKind> = f
        .kind
        .siblings()
        .iter()
        .copied()
        .filter(|k| *k != f.kind)
        .collect();
    let columns = action_columns(ui);
    grid(ui, &kinds, columns, |ui, kind| {
        let order = TheatreOrder::Reorganise {
            formation: f.id,
            kind: *kind,
        };
        outcome = order_button(
            ui,
            content,
            world,
            act(order),
            kind.label(),
            kind_icon(*kind),
        )
        .or(outcome.take());
    });
    order_button(
        ui,
        content,
        world,
        act(TheatreOrder::ReplaceCommander { formation: f.id }),
        "Appoint a new commander",
        "medal",
    )
    .or(outcome)
}

// ---- Stores and doctrine -------------------------------------------------------

pub(in super::super) fn stores(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let state = state(world)?;
    let command = state.theatre.commands.get(&world.player)?;
    theme::section(ui, "Stores");
    ui.columns(2, |cells| {
        gauge(
            &mut cells[0],
            "package",
            "Equipment",
            command.equipment,
            grade(command.equipment, 30, 60),
        )
        .on_hover_text(
            "Weapons, spares and shells. Empty stores cost every front up to 40 supply.",
        );
        gauge(
            &mut cells[1],
            "gas_pump",
            "Fuel",
            command.fuel,
            grade(command.fuel, 30, 60),
        )
        .on_hover_text(
            "Keeps vehicles, ships and aircraft moving. Empty stores cost up to 30 supply.",
        );
    });
    if let Some((_, control)) = world.blockaded(&world.player) {
        chip(
            ui,
            "anchor",
            "Our ports are blockaded: 40% fewer deliveries",
            BAD,
        )
        .on_hover_text(format!(
            "The enemy's command of the sea is {control}. Win it back to lift the blockade."
        ));
    }
    let options = Production::ALL
        .iter()
        .map(|level| {
            let (label, icon) = match level {
                Production::Civilian => ("Peace", "dove"),
                Production::Standard => ("Standard", "factory"),
                Production::Priority => ("Priority", "hard_hat"),
                Production::Total => ("War economy", "siren"),
            };
            (
                act(TheatreOrder::SetProduction { level: *level }),
                label,
                icon,
                command.production == *level,
            )
        })
        .collect();
    let mut outcome = order_choice(ui, content, world, options);
    ui.add_space(2.0);
    outcome = order_button(
        ui,
        content,
        world,
        act(TheatreOrder::Exercise),
        "Hold a great exercise",
        "binoculars",
    )
    .or(outcome);
    theme::section(ui, "Doctrine");
    if let Some(course) = &command.course {
        let total = (course.ready.units() - course.started.units()).max(1);
        let left = days_left(world, course.ready);
        theme::meter(
            ui,
            1.0 - left as f32 / total as f32,
            INFO,
            &format!("Studying {}: {} left", course.path.label(), span(left)),
        );
    }
    for path in Doctrine::ALL {
        outcome = doctrine(ui, content, world, command, *path).or(outcome);
    }
    outcome
}
fn doctrine(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    command: &HighCommand,
    path: Doctrine,
) -> Option<Outcome> {
    let held = command.doctrine == Some(path);
    let steps = if held { command.steps } else { 0 };
    let mut outcome = None;
    egui::Frame::new()
        .fill(ROW)
        .stroke(Stroke::new(1.0_f32, if held { BRASS } else { LINE }))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let icon = match path {
                Doctrine::Firepower => "fire",
                Doctrine::Manoeuvre => "lightning",
                Doctrine::Depth => "castle_turret",
            };
            ui.horizontal(|ui| {
                ui.label(icon_text(
                    icon,
                    20.0,
                    if held { BRASS_BRIGHT } else { MUTED },
                ));
                ui.label(
                    RichText::new(path.label())
                        .font(display(17.0))
                        .color(PARCHMENT),
                );
            });
            note(ui, path.about());
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
            let p = ui.painter();
            let width = rect.width() / 4.0;
            for (i, title) in path.steps().iter().enumerate() {
                let x = rect.left() + width * i as f32;
                let known = (i as i32) < steps;
                let bar = Rect::from_min_size(
                    Pos2::new(x, rect.top() + 4.0),
                    Vec2::new(width - 4.0, 6.0),
                );
                p.rect_filled(bar, 1.0, if known { BRASS } else { INK });
                line(
                    p,
                    Pos2::new(x, rect.top() + 21.0),
                    Align2::LEFT_CENTER,
                    title,
                    body(12.0),
                    if known { PARCHMENT } else { FAINT },
                    width - 6.0,
                );
            }
            response.on_hover_text(format!(
                "Each step: {}.\n{}",
                path.step_text(),
                path.steps().join(" · ")
            ));
            if steps < 4 {
                let label = if held || command.doctrine.is_none() {
                    "Study the next step"
                } else {
                    "Change to this school"
                };
                outcome = order_button(
                    ui,
                    content,
                    world,
                    act(TheatreOrder::StudyDoctrine { path }),
                    label,
                    "graduation",
                );
            } else {
                chip(ui, "check", "Complete", GOOD);
            }
        });
    ui.add_space(4.0);
    outcome
}
