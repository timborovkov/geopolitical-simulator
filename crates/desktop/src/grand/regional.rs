//! Regional states: influence shares, envoys, spheres and interventions.
use super::*;

#[derive(Default)]
pub struct Regional {
    region: Option<String>,
}
struct Prospect<'a> {
    profile: &'a MinorProfile,
    share: i32,
    months: Option<u32>,
    value: i32,
}
impl Regional {
    /// The chosen state, when there is one, followed by the envoy board.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        selected: Option<&str>,
    ) -> Option<Outcome> {
        let (Some(state), Some(rules)) = (state(world), rules(content)) else {
            empty(ui, "globe", "This campaign has no regional states.");
            return None;
        };
        let nation = state.nations.get(&world.player)?;
        let mut outcome = None;
        if let Some((profile, minor)) =
            selected.and_then(|code| Some((rules.minor(code)?, state.minors.get(code)?)))
        {
            outcome = view(ui, content, world, state, rules, profile, minor);
        }
        outcome = envoys(ui, content, world, state, nation).or(outcome);
        self.board(ui, content, world, state, rules, nation)
            .or(outcome)
    }
    fn board(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        rules: &StrategyDefinition,
        nation: &sim_core::Nation,
    ) -> Option<Outcome> {
        let me = &world.player;
        theme::section(ui, "Best openings");
        egui::ComboBox::from_id_salt("regional-filter")
            .width(210.0)
            .selected_text(
                self.region
                    .as_ref()
                    .and_then(|r| rules.regions.get(r))
                    .map_or("Every region", String::as_str),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.region, None, "Every region");
                for (key, name) in &rules.regions {
                    ui.selectable_value(&mut self.region, Some(key.clone()), name);
                }
            });
        let mut prospects: Vec<_> = rules
            .minors
            .iter()
            .filter(|m| m.code != me.0)
            .filter(|m| self.region.as_ref().is_none_or(|r| r == &m.region))
            .filter_map(|profile| {
                let minor = state.minors.get(&profile.code)?;
                if minor.sphere.as_ref() == Some(me)
                    || nation.envoys.iter().any(|e| e.target == profile.code)
                {
                    return None;
                }
                let share = minor.influence.get(me).copied().unwrap_or(0);
                // Weight pays; every month an envoy is tied up costs.
                let months = world.months_to_sphere(content, me, &profile.code);
                let value = months.map_or(share - 100, |m| {
                    let m = m as i32;
                    profile.weight * 1000 / (4 + m + m * m / 12)
                });
                Some(Prospect {
                    profile,
                    share,
                    months,
                    value,
                })
            })
            .collect();
        prospects.sort_by(|a, b| {
            b.value
                .cmp(&a.value)
                .then(a.profile.code.cmp(&b.profile.code))
        });
        if prospects.is_empty() {
            empty(ui, "globe", "Every state here already has your attention.");
        }
        let mut outcome = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            for prospect in prospects.iter().take(10) {
                let minor = &state.minors[&prospect.profile.code];
                if minor_row(
                    ui,
                    content,
                    prospect.profile,
                    minor,
                    me,
                    prospect.share,
                    prospect.months,
                )
                .clicked()
                {
                    outcome = Some(Outcome::SelectMinor(prospect.profile.code.clone()));
                }
            }
        });
        note(
            ui,
            "Ranked by weight and by how long one envoy would need to win the state, if rivals keep their current postings.",
        );
        outcome
    }
}
/// Weight shown as filled dots out of ten.
fn weight_dots(p: &Painter, left: Pos2, weight: i32, size: f32) -> f32 {
    for i in 0..10 {
        p.circle_filled(
            left + Vec2::new(size + i as f32 * size * 2.9, 0.0),
            size,
            if i < weight {
                BRASS_BRIGHT
            } else {
                theme::LINE
            },
        );
    }
    size * 2.9 * 10.0
}
fn share_parts(content: &Content, minor: &Minor) -> Vec<(CountryId, i32, Color32)> {
    let mut parts: Vec<_> = minor
        .influence
        .iter()
        .map(|(id, v)| (id.clone(), *v, nation_color(content, id)))
        .collect();
    parts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    parts
}
fn share_bar(p: &Painter, rect: Rect, content: &Content, minor: &Minor, marker: bool) {
    let parts: Vec<_> = share_parts(content, minor)
        .into_iter()
        .map(|(_, v, c)| (v as f32, c))
        .collect();
    segments(p, rect, &parts, 100.0);
    if marker {
        let x = rect.left() + rect.width() * SPHERE_THRESHOLD as f32 / 100.0;
        p.vline(
            x,
            rect.y_range().expand(3.0),
            Stroke::new(3.0_f32, Color32::BLACK),
        );
        p.vline(
            x,
            rect.y_range().expand(3.0),
            Stroke::new(1.5_f32, BRASS_BRIGHT),
        );
    }
}
fn minor_row(
    ui: &mut Ui,
    content: &Content,
    profile: &MinorProfile,
    minor: &Minor,
    me: &CountryId,
    share: i32,
    months: Option<u32>,
) -> Response {
    let (rect, response) = row(ui, 38.0, &profile.name, false);
    let p = ui.painter();
    let y = rect.center().y;
    paint_flag(
        ui.ctx(),
        p,
        Rect::from_center_size(Pos2::new(rect.left() + 26.0, y), Vec2::new(32.0, 24.0)),
        &profile.code,
    );
    let name_width = (rect.width() * 0.32).clamp(104.0, 170.0);
    let left = rect.left() + 52.0;
    line(
        p,
        Pos2::new(left, rect.top() + 4.0),
        Align2::LEFT_TOP,
        &profile.name,
        bold(14.5),
        PARCHMENT,
        name_width,
    );
    weight_dots(
        p,
        Pos2::new(left, rect.bottom() - 10.0),
        profile.weight,
        2.4,
    );
    let numbers = 94.0;
    share_bar(
        p,
        Rect::from_x_y_ranges(
            left + name_width + 8.0..=rect.right() - numbers,
            y - 5.0..=y + 5.0,
        ),
        content,
        minor,
        true,
    );
    p.text(
        Pos2::new(rect.right() - 54.0, y),
        Align2::RIGHT_CENTER,
        format!("{share}%"),
        bold(14.5),
        PARCHMENT,
    );
    p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        months.map_or("–".into(), |m| format!("{m} mo")),
        bold(13.0),
        match months {
            Some(..=18) => GOOD,
            Some(_) => WARN,
            None => MUTED,
        },
    );
    response.on_hover_ui(|ui| {
        shares_tooltip(ui, content, profile, minor, me);
    })
}
fn shares_tooltip(
    ui: &mut Ui,
    content: &Content,
    profile: &MinorProfile,
    minor: &Minor,
    me: &CountryId,
) {
    ui.set_max_width(260.0);
    ui.label(
        RichText::new(&profile.name)
            .font(display(16.0))
            .color(BRASS_BRIGHT),
    );
    note(
        ui,
        format!("Weight {} · Stability {}", profile.weight, minor.stability),
    );
    for (id, share, _) in share_parts(content, minor) {
        ui.horizontal(|ui| {
            theme::flag(ui, &id.0, 13.0);
            ui.label(
                RichText::new(format!("{} {share}%", name_of(content, &id.0)))
                    .color(if &id == me { BRASS_BRIGHT } else { PARCHMENT }),
            );
        });
    }
}
fn stability_word(value: i32) -> &'static str {
    match value {
        ..=24 => "Collapsing",
        25..=44 => "Fragile",
        45..=64 => "Uneasy",
        65..=84 => "Stable",
        _ => "Rock solid",
    }
}
fn view(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    rules: &StrategyDefinition,
    profile: &MinorProfile,
    minor: &Minor,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 96.0), Sense::hover());
    let p = ui.painter();
    theme::plate(p, rect);
    let flag = Rect::from_min_size(rect.min + Vec2::new(15.0, 16.0), Vec2::new(85.0, 64.0));
    paint_flag(ui.ctx(), p, flag, &profile.code);
    let left = flag.right() + 17.0;
    let room = rect.right() - left - 14.0;
    line(
        p,
        Pos2::new(left, rect.top() + 42.0),
        Align2::LEFT_BOTTOM,
        &profile.name,
        shrink(p, &profile.name, 26.0, room),
        PARCHMENT,
        room,
    );
    let region = rules
        .regions
        .get(&profile.region)
        .map_or("", String::as_str);
    line(
        p,
        Pos2::new(left, rect.top() + 43.0),
        Align2::LEFT_TOP,
        &match &minor.sphere {
            Some(id) if id == me => format!("{region} · In your sphere"),
            Some(id) => format!("{region} · In the sphere of {}", name_of(content, &id.0)),
            None => format!("{region} · Unaligned"),
        },
        bold(14.0),
        match &minor.sphere {
            Some(id) if id == me => GOOD,
            Some(_) => WARN,
            None => BRASS_BRIGHT,
        },
        room,
    );
    let y = rect.top() + 74.0;
    p.text(
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        "Weight",
        body(13.0),
        MUTED,
    );
    weight_dots(p, Pos2::new(left + 50.0, y), profile.weight, 4.2);
    ui.interact(
        Rect::from_min_size(Pos2::new(left, y - 9.0), Vec2::new(176.0, 18.0)),
        ui.id().with("weight"),
        Sense::hover(),
    )
    .on_hover_text(format!(
        "{} of 10. Heavier states are worth more to whoever leads them.",
        profile.weight
    ));

    ui.add_space(4.0);
    theme::meter(
        ui,
        minor.stability as f32 / 100.0,
        grade(minor.stability, 35, 60),
        &format!(
            "Stability {}: {}",
            minor.stability,
            stability_word(minor.stability)
        ),
    )
    .on_hover_text("Unstable states are easier to overturn by intervention.");

    theme::section(ui, "Influence");
    let (bar, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
    let p = ui.painter();
    let track = Rect::from_min_max(
        bar.min + Vec2::new(0.0, 16.0),
        bar.max - Vec2::new(0.0, 4.0),
    );
    share_bar(p, track, content, minor, true);
    let x = track.left() + track.width() * SPHERE_THRESHOLD as f32 / 100.0;
    p.text(
        Pos2::new(x, bar.top() - 1.0),
        Align2::CENTER_TOP,
        format!("Sphere at {SPHERE_THRESHOLD}%"),
        body(12.0),
        BRASS_BRIGHT,
    );
    let mut parts = share_parts(content, minor);
    if !parts.iter().any(|(id, ..)| id == me) {
        parts.push((me.clone(), 0, nation_color(content, me)));
    }
    let free = 100 - minor.influence.values().sum::<i32>();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (id, share, color) in &parts {
            let trend = world.minor_trend(content, &profile.code, id);
            let own = id == me;
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::hover());
            let p = ui.painter();
            let y = rect.center().y;
            if own {
                p.rect_filled(rect, 1.0, theme::CHOSEN);
            }
            p.rect_filled(
                Rect::from_center_size(Pos2::new(rect.left() + 9.0, y), Vec2::splat(9.0)),
                7.0,
                *color,
            );
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(Pos2::new(rect.left() + 34.0, y), Vec2::new(24.0, 18.0)),
                &id.0,
            );
            line(
                p,
                Pos2::new(rect.left() + 56.0, y),
                Align2::LEFT_CENTER,
                &name_of(content, &id.0),
                bold(14.5),
                if own { BRASS_BRIGHT } else { PARCHMENT },
                rect.width() - 210.0,
            );
            p.text(
                Pos2::new(rect.right() - 96.0, y),
                Align2::RIGHT_CENTER,
                format!("{share}%"),
                bold(15.0),
                PARCHMENT,
            );
            p.text(
                Pos2::new(rect.right() - 8.0, y),
                Align2::RIGHT_CENTER,
                if trend == 0 {
                    "Steady".into()
                } else {
                    format!("{} a month", theme::signed(i64::from(trend)))
                },
                body(13.0),
                sign_color(i64::from(trend)),
            );
        }
    });
    if free > 0 {
        note(ui, format!("{free}% uncommitted."));
    }

    theme::section(ui, "What it is worth");
    note(
        ui,
        format!(
            "Hold {SPHERE_THRESHOLD}% and a clear lead to bring {} into your sphere. Members add reach and strategic income in proportion to weight. The bond breaks if your share falls below {SPHERE_LOSS}%.",
            profile.name
        ),
    );
    ui.add_space(4.0);
    let columns = action_columns(ui);
    let posted = state
        .nations
        .get(me)
        .is_some_and(|n| n.envoys.iter().any(|e| e.target == profile.code));
    let running = state
        .interventions
        .iter()
        .find(|i| i.target == profile.code && &i.actor == me);
    grid(ui, &[0, 2, 1], columns, |ui, cell| {
        let pressed = if *cell == 0 {
            let target = profile.code.clone();
            if posted {
                order_button(
                    ui,
                    content,
                    world,
                    StrategyAction::RecallEnvoy { target },
                    "Recall envoy",
                    "briefcase",
                )
            } else {
                order_button(
                    ui,
                    content,
                    world,
                    StrategyAction::AssignEnvoy { target },
                    "Post an envoy",
                    "briefcase",
                )
            }
        } else if *cell == 2 {
            order_button(
                ui,
                content,
                world,
                StrategyAction::Develop {
                    target: profile.code.clone(),
                },
                "Development deal",
                "handshake",
            )
        } else if let Some(run) = running {
            intervention_row(ui, content, world, run);
            None
        } else {
            confirm_order_button(
                ui,
                content,
                world,
                StrategyAction::Intervene {
                    target: profile.code.clone(),
                },
                "Intervene",
                "fist",
                &format!(
                    "Send forces to change the government of {}? Failure is public.",
                    profile.name
                ),
            )
        };
        outcome = pressed.or(outcome.take());
    });
    outcome = embassies::regional(ui, content, world, &profile.code).or(outcome);
    if world.holder_of(&profile.code).is_none() {
        theme::section(ui, "Build roads and ports");
        let key = egui::Id::new("regional-work");
        let mut work = ui.data(|d| d.get_temp(key)).unwrap_or(ProvinceWork::Port);
        outcome = provinces::abroad(ui, content, world, &profile.code, &mut work).or(outcome);
        ui.data_mut(|d| d.insert_temp(key, work));
    }
    outcome = rebellion::regional(ui, content, world, &profile.code).or(outcome);
    outcome = shocks::regional(ui, content, world, &profile.code).or(outcome);
    outcome = unions::regional(ui, content, world, &profile.code).or(outcome);
    if order_response(ui, "Show on map", "map", &Ok(Quote::default()), Tone::Plain).clicked() {
        outcome = Some(Outcome::FocusMap(profile.code.clone()));
    }
    if world.state_bond(&profile.code).and_then(|b| b.step) == Some(StateStep::United) {
        // Joined by treaty; the section above says so.
    } else if let Some((owner, annexed)) = world.holder_of(&profile.code) {
        theme::section(ui, "Under occupation");
        let who = name_of(content, &owner.0);
        note(
            ui,
            if annexed {
                format!("{who} has annexed this land.")
            } else {
                format!("The army of {who} governs here. Sovereignty has not changed.")
            },
        );
    } else if world
        .campaign_forecast(content, &world.player, &profile.code)
        .is_some()
    {
        theme::section(ui, "By force");
        outcome = theatre::campaign_card(ui, content, world, &profile.code).or(outcome);
    }
    outcome
}
fn intervention_row(ui: &mut Ui, content: &Content, world: &World, run: &Intervention) {
    let total = run.ready.units().saturating_sub(run.started.units()).max(1);
    let left = days_left(world, run.ready);
    theme::meter(
        ui,
        1.0 - left as f32 / total as f32,
        BAD,
        &format!("Intervention: {left} days · {}% odds", run.chance),
    )
    .on_hover_text(format!(
        "Operation in {}. Result on {}.",
        name_of(content, &run.target),
        theme::long_date(run.ready)
    ));
}
fn envoys(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    nation: &sim_core::Nation,
) -> Option<Outcome> {
    let me = &world.player;
    let slots = world
        .envoy_slots(content, me)
        .max(nation.envoys.len() as i32)
        .max(0) as usize;
    theme::section(ui, "Envoys");
    if slots == 0 {
        empty(ui, "briefcase", "You have no envoys to post.");
        return None;
    }
    let mut outcome = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for index in 0..slots {
            let Some(envoy) = nation.envoys.get(index) else {
                empty(
                    ui,
                    "briefcase",
                    "Idle envoy. Pick a state below or on the map.",
                );
                continue;
            };
            let name = name_of(content, &envoy.target);
            let minor = state.minors.get(&envoy.target);
            let (rect, response) = row(ui, 38.0, &format!("Envoy to {name}"), false);
            let p = ui.painter();
            let y = rect.center().y;
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(Pos2::new(rect.left() + 26.0, y), Vec2::new(32.0, 24.0)),
                &envoy.target,
            );
            let served = world.day.units().saturating_sub(envoy.since.units());
            let (figure, caption, color) = if let Some(minor) = minor {
                let share = minor.influence.get(me).copied().unwrap_or(0);
                let trend = world.minor_trend(content, &envoy.target, me);
                (
                    format!("{share}%"),
                    format!("{} a month", theme::signed(i64::from(trend))),
                    sign_color(i64::from(trend)),
                )
            } else {
                let opinion = state.opinion(me, &id(&envoy.target));
                (
                    theme::signed(i64::from(opinion)),
                    opinion_word(opinion).to_owned(),
                    opinion_color(opinion),
                )
            };
            p.text(
                Pos2::new(rect.right() - 10.0, rect.top() + 4.0),
                Align2::RIGHT_TOP,
                figure,
                bold(15.0),
                PARCHMENT,
            );
            p.text(
                Pos2::new(rect.right() - 10.0, rect.bottom() - 4.0),
                Align2::RIGHT_BOTTOM,
                caption,
                body(12.5),
                color,
            );
            let room = rect.width() - 170.0;
            line(
                p,
                Pos2::new(rect.left() + 52.0, rect.top() + 4.0),
                Align2::LEFT_TOP,
                &name,
                bold(14.5),
                PARCHMENT,
                room,
            );
            line(
                p,
                Pos2::new(rect.left() + 52.0, rect.bottom() - 4.0),
                Align2::LEFT_BOTTOM,
                &format!("In post {}", span(served)),
                body(12.5),
                MUTED,
                room,
            );
            if response.clicked() {
                outcome = Some(if minor.is_some() {
                    Outcome::SelectMinor(envoy.target.clone())
                } else {
                    Outcome::OpenDiplomacy(id(&envoy.target))
                });
            }
        }
    });
    outcome
}
