//! Nation overview: standing, headline figures, ranking, ambition and honours.
use super::*;

/// Fixed order and colour for the five parts of a power score.
pub(crate) const PARTS: [(&str, &str, Color32); 5] = [
    ("Economy", "coins", Color32::from_rgb(220, 176, 84)),
    ("Military", "sword", Color32::from_rgb(208, 92, 80)),
    ("Reach", "globe", Color32::from_rgb(92, 154, 214)),
    ("Prestige", "star", Color32::from_rgb(170, 140, 222)),
    ("Society", "users", Color32::from_rgb(104, 182, 134)),
];
pub(crate) fn part_values(score: &PowerScore) -> [i32; 5] {
    [
        score.economy,
        score.military,
        score.reach,
        score.prestige,
        score.society,
    ]
}
/// One-based position and the score itself.
pub(crate) fn rank_of(ranking: &[PowerScore], id: &CountryId) -> Option<(usize, PowerScore)> {
    ranking
        .iter()
        .position(|s| &s.country == id)
        .map(|i| (i + 1, ranking[i].clone()))
}
pub(crate) fn ambition_icon(ambition: Ambition) -> (&'static str, &'static str) {
    match ambition {
        Ambition::Prosperity => (
            "coins",
            "Show that a prosperous, content and solvent country can lead the world.",
        ),
        Ambition::Concert => (
            "handshake",
            "Build a network of treaties that makes war between the powers too costly.",
        ),
        Ambition::Hegemony => (
            "crown",
            "Become the leading power in wealth, influence and military strength.",
        ),
    }
}

#[derive(Default)]
pub struct Nation {
    /// Extra country drawn on the score chart.
    compare: Option<CountryId>,
}
impl Nation {
    /// The player's own standing.
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let Some(state) = state(world) else {
            empty(ui, "globe", "This campaign has no grand-strategy layer.");
            return None;
        };
        let player = &world.player;
        let nation = state.nations.get(player)?;
        let ranking = world.power_ranking(content);
        let mut outcome = None;
        hero(ui, content, world, player, rank_of(&ranking, player));
        ui.add_space(8.0);
        headline(ui, content, world, nation);
        self.ambition(ui, content, world, state);
        theme::section(ui, "National spirits");
        focus_tree::spirits(ui, content, world, player);
        theme::section(ui, "The powers");
        outcome = self.ladder(ui, content, world, &ranking).or(outcome);
        theme::section(ui, "Power over time");
        self.history(ui, content, world, state, &ranking);
        theme::section(ui, "Honours");
        achievements(ui, state);
        outcome
    }
    fn ambition(&self, ui: &mut Ui, content: &Content, world: &World, state: &StrategyState) {
        theme::section(ui, "Ambition");
        let goals = world.ambition_goals(content, state.ambition);
        let (name, creed) = ambition_icon(state.ambition);
        theme::card(ui, |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 46.0), Sense::hover());
            let p = ui.painter();
            let seal = Pos2::new(rect.left() + 23.0, rect.center().y);
            p.add(Shape::convex_polygon(
                hexagon(seal, 22.0),
                theme::CHOSEN,
                Stroke::new(1.5_f32, BRASS),
            ));
            glyph(p, seal, name, 22.0, BRASS_BRIGHT);
            let left = rect.left() + 56.0;
            line(
                p,
                Pos2::new(left, rect.top() + 2.0),
                Align2::LEFT_TOP,
                state.ambition.label(),
                display(20.0),
                PARCHMENT,
                rect.right() - left,
            );
            line(
                p,
                Pos2::new(left, rect.bottom() - 2.0),
                Align2::LEFT_BOTTOM,
                creed,
                body(13.5),
                MUTED,
                rect.right() - left,
            );
            ui.add_space(4.0);
            for goal in &goals {
                goal_row(ui, goal);
            }
            if let Some(day) = state.ambition_won {
                ui.add_space(4.0);
                chip(
                    ui,
                    "trophy",
                    &format!("Achieved on {}", theme::long_date(day)),
                    GOOD,
                );
            } else {
                ui.add_space(4.0);
                let held = state.ambition_days;
                let met = goals.iter().filter(|g| g.met).count();
                theme::meter(
                    ui,
                    if held > 0 {
                        held as f32 / HOLD_DAYS as f32
                    } else {
                        met as f32 / goals.len().max(1) as f32
                    },
                    BRASS,
                    &if held > 0 {
                        format!(
                            "{:.1} of {} years secured",
                            held as f32 / 365.0,
                            HOLD_DAYS / 365
                        )
                    } else {
                        format!("{met} of {} goals met", goals.len())
                    },
                )
                .on_hover_text(format!(
                    "This aim takes many years. Every day with all goals met counts towards {} years; days without them count back. The campaign goes on either way.",
                    HOLD_DAYS / 365
                ));
            }
        });
    }
    fn ladder(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        ranking: &[PowerScore],
    ) -> Option<Outcome> {
        if ranking.is_empty() {
            empty(ui, "bars", "Power scores appear once the campaign begins.");
            return None;
        }
        legend(ui);
        let best = ranking
            .iter()
            .map(PowerScore::total)
            .max()
            .unwrap_or(1)
            .max(1);
        let mut outcome = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (index, score) in ranking.iter().enumerate() {
                let own = score.country == world.player;
                let name = name_of(content, &score.country.0);
                let (rect, response) = row(ui, 27.0, &name, own);
                let p = ui.painter();
                let y = rect.center().y;
                medal(p, Pos2::new(rect.left() + 18.0, y), index + 1);
                paint_flag(
                    ui.ctx(),
                    p,
                    Rect::from_center_size(Pos2::new(rect.left() + 48.0, y), Vec2::new(24.0, 18.0)),
                    &score.country.0,
                );
                let name_width = (rect.width() * 0.25).clamp(84.0, 132.0);
                line(
                    p,
                    Pos2::new(rect.left() + 68.0, y),
                    Align2::LEFT_CENTER,
                    &name,
                    bold(14.0),
                    if own { BRASS_BRIGHT } else { PARCHMENT },
                    name_width,
                );
                let bar = Rect::from_x_y_ranges(
                    rect.left() + 74.0 + name_width..=rect.right() - 46.0,
                    y - 6.0..=y + 6.0,
                );
                let parts: Vec<_> = part_values(score)
                    .iter()
                    .zip(PARTS)
                    .map(|(v, (_, _, color))| ((*v).max(0) as f32, color))
                    .collect();
                segments(p, bar, &parts, best as f32);
                p.text(
                    Pos2::new(rect.right() - 8.0, y),
                    Align2::RIGHT_CENTER,
                    score.total(),
                    bold(15.0),
                    if own { BRASS_BRIGHT } else { PARCHMENT },
                );
                let response = response.on_hover_ui(|ui| {
                    score_tooltip(ui, &name, score);
                    if !own {
                        note(ui, "Click to open diplomacy.");
                    }
                });
                if response.hovered() {
                    self.compare = (!own).then(|| score.country.clone());
                }
                if response.clicked() && !own {
                    outcome = Some(Outcome::OpenDiplomacy(score.country.clone()));
                }
            }
        });
        outcome
    }
    fn history(
        &self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        ranking: &[PowerScore],
    ) {
        let records = &state.score_history;
        if records.len() < 2 {
            empty(
                ui,
                "chart",
                "The first line is drawn after two quarterly reviews.",
            );
            return;
        }
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 190.0), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);
        p.rect_filled(rect, 1.0, INK);
        let plot = Rect::from_min_max(
            rect.min + Vec2::new(34.0, 12.0),
            rect.max - Vec2::new(112.0, 24.0),
        );
        let (first, last) = (
            records[0].day.units() as f32,
            records[records.len() - 1].day.units() as f32,
        );
        let top = records
            .iter()
            .flat_map(|r| r.scores.values())
            .max()
            .copied()
            .unwrap_or(1)
            .max(1);
        let step = nice_step(top);
        let ceiling = (top + step - 1) / step * step;
        let at = |day: f32, value: f32| {
            Pos2::new(
                plot.left() + plot.width() * (day - first) / (last - first).max(1.0),
                plot.bottom() - plot.height() * value / ceiling as f32,
            )
        };
        let mut tick = 0;
        while tick <= ceiling {
            let y = at(first, tick as f32).y;
            p.hline(
                plot.x_range(),
                y,
                Stroke::new(1.0_f32, Color32::from_rgb(30, 38, 54)),
            );
            p.text(
                Pos2::new(plot.left() - 7.0, y),
                Align2::RIGHT_CENTER,
                tick,
                body(12.0),
                FAINT,
            );
            tick += step;
        }
        for (record, anchor, x) in [
            (&records[0], Align2::LEFT_CENTER, plot.left()),
            (
                &records[records.len() - 1],
                Align2::RIGHT_CENTER,
                plot.right(),
            ),
        ] {
            p.text(
                Pos2::new(x, rect.bottom() - 11.0),
                anchor,
                short_date(record.day),
                body(12.0),
                FAINT,
            );
        }
        // Emphasise the player, the two strongest rivals and any hovered power.
        let mut focus: Vec<CountryId> = ranking
            .iter()
            .map(|s| s.country.clone())
            .filter(|c| c != &world.player)
            .take(2)
            .collect();
        if let Some(extra) = &self.compare
            && !focus.contains(extra)
        {
            focus.push(extra.clone());
        }
        focus.push(world.player.clone());
        let points = |id: &CountryId| -> Vec<Pos2> {
            records
                .iter()
                .filter_map(|r| Some(at(r.day.units() as f32, *r.scores.get(id)? as f32)))
                .collect()
        };
        for id in state.nations.keys().filter(|id| !focus.contains(id)) {
            p.add(Shape::line(
                points(id),
                Stroke::new(1.0_f32, Color32::from_rgb(52, 63, 84)),
            ));
        }
        let mut labels = vec![];
        for id in &focus {
            let own = id == &world.player;
            let color = if own {
                BRASS_BRIGHT
            } else {
                nation_color(content, id)
            };
            let path = points(id);
            let Some(end) = path.last().copied() else {
                continue;
            };
            if own {
                p.add(Shape::line(
                    path.clone(),
                    Stroke::new(6.0_f32, BRASS.gamma_multiply(0.18)),
                ));
            }
            p.add(Shape::line(
                path,
                Stroke::new(if own { 2.5_f32 } else { 1.8_f32 }, color),
            ));
            p.circle_filled(end, if own { 3.5 } else { 2.5 }, color);
            labels.push((end.y, name_of(content, &id.0), color));
        }
        labels.sort_by(|a, b| a.0.total_cmp(&b.0));
        for i in 1..labels.len() {
            labels[i].0 = labels[i].0.max(labels[i - 1].0 + 15.0);
        }
        let spill = labels
            .last()
            .map_or(0.0, |l| (l.0 - plot.bottom()).max(0.0));
        for (y, name, color) in labels {
            line(
                &p,
                Pos2::new(plot.right() + 9.0, y - spill),
                Align2::LEFT_CENTER,
                &name,
                bold(12.5),
                color,
                100.0,
            );
        }
        if let Some(pointer) = response
            .hover_pos()
            .filter(|q| plot.expand(6.0).contains(*q))
        {
            let day = first + (pointer.x - plot.left()) / plot.width() * (last - first);
            let nearest = records.iter().min_by(|a, b| {
                (a.day.units() as f32 - day)
                    .abs()
                    .total_cmp(&(b.day.units() as f32 - day).abs())
            });
            if let Some(record) = nearest {
                let x = at(record.day.units() as f32, 0.0).x;
                p.vline(x, plot.y_range(), Stroke::new(1.0_f32, BRASS_DIM));
                for id in &focus {
                    if let Some(v) = record.scores.get(id) {
                        p.circle_filled(at(record.day.units() as f32, *v as f32), 3.5, PARCHMENT);
                    }
                }
                let mut scores: Vec<_> = record.scores.iter().collect();
                scores.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                response.on_hover_ui_at_pointer(|ui| {
                    ui.set_max_width(210.0);
                    ui.label(
                        RichText::new(theme::long_date(record.day))
                            .font(display(16.0))
                            .color(BRASS_BRIGHT),
                    );
                    for (rank, (id, value)) in scores.iter().enumerate() {
                        let own = *id == &world.player;
                        if rank >= 6 && !own {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            theme::flag(ui, &id.0, 13.0);
                            ui.label(
                                RichText::new(format!("{}. {}", rank + 1, name_of(content, &id.0)))
                                    .font(body(13.5))
                                    .color(if own { BRASS_BRIGHT } else { PARCHMENT }),
                            );
                            ui.label(RichText::new(value.to_string()).font(bold(14.0)));
                        });
                    }
                });
            }
        }
        note(
            ui,
            "Your government and the strongest rivals are named. Hover a power above to add its line.",
        );
    }
}
/// Days that must be banked before an ambition counts as secured.
pub(crate) use sim_core::AMBITION_DAYS as HOLD_DAYS;

fn nice_step(top: i32) -> i32 {
    [5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2500, 5000]
        .into_iter()
        .find(|s| top / s < 5)
        .unwrap_or(10_000)
}
pub(crate) fn legend(ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (label, _, color) in PARTS {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 14.0), Sense::hover());
            ui.painter().rect_filled(
                Rect::from_center_size(rect.center(), Vec2::splat(10.0)),
                1.0,
                color,
            );
            ui.label(RichText::new(label).font(body(12.5)).color(MUTED));
            ui.add_space(6.0);
        }
    });
}
pub(crate) fn score_tooltip(ui: &mut Ui, name: &str, score: &PowerScore) {
    let lines: Vec<_> = part_values(score)
        .iter()
        .zip(PARTS)
        .map(|(v, (label, _, color))| (label.to_owned(), v.to_string(), color))
        .collect();
    breakdown(
        ui,
        &format!("{name}: power"),
        (score.total().to_string(), BRASS_BRIGHT),
        &lines,
    );
}
fn medal(painter: &Painter, center: Pos2, rank: usize) {
    let color = match rank {
        1 => Color32::from_rgb(232, 190, 92),
        2 => Color32::from_rgb(188, 198, 208),
        3 => Color32::from_rgb(198, 132, 84),
        _ => {
            painter.text(center, Align2::CENTER_CENTER, rank, bold(13.5), MUTED);
            return;
        }
    };
    painter.circle_filled(center, 10.0, color.lerp_to_gamma(INK, 0.45));
    painter.circle_filled(center, 8.0, color);
    painter.text(center, Align2::CENTER_CENTER, rank, bold(13.0), INK);
}
/// Flag, name, government and trait for one major power.
pub(crate) fn hero(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    id: &CountryId,
    rank: Option<(usize, PowerScore)>,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 118.0), Sense::hover());
    let p = ui.painter().with_clip_rect(rect.expand(1.0));
    theme::plate(&p, rect);
    let color = nation_color(content, id);
    // A wash of the national colour behind the flag.
    let mut wash = egui::epaint::Mesh::default();
    let area = rect.shrink(3.0);
    let half = Rect::from_min_max(
        area.min,
        Pos2::new(area.left() + area.width() * 0.7, area.bottom()),
    );
    wash.colored_vertex(half.left_top(), color.gamma_multiply(0.34));
    wash.colored_vertex(half.right_top(), Color32::TRANSPARENT);
    wash.colored_vertex(half.right_bottom(), Color32::TRANSPARENT);
    wash.colored_vertex(half.left_bottom(), color.gamma_multiply(0.12));
    wash.add_triangle(0, 1, 2);
    wash.add_triangle(0, 2, 3);
    p.add(Shape::mesh(wash));
    let flag_size = if width >= 480.0 {
        Vec2::new(112.0, 84.0)
    } else {
        Vec2::new(88.0, 66.0)
    };
    let flag = Rect::from_min_size(
        Pos2::new(rect.left() + 16.0, rect.center().y - flag_size.y / 2.0),
        flag_size,
    );
    paint_flag(ui.ctx(), &p, flag, &id.0);
    let left = flag.right() + 18.0;
    let badge = 64.0;
    let room = rect.right() - left - badge - 26.0;
    let (regime, leader) = government(content, world, id);
    let name = name_of(content, &id.0);
    line(
        &p,
        Pos2::new(left, rect.top() + 47.0),
        Align2::LEFT_BOTTOM,
        &name,
        shrink(&p, &name, 28.0, room),
        PARCHMENT,
        room,
    );
    line(
        &p,
        Pos2::new(left, rect.top() + 49.0),
        Align2::LEFT_TOP,
        &leader,
        bold(15.0),
        BRASS_BRIGHT,
        room,
    );
    line(
        &p,
        Pos2::new(left, rect.top() + 69.0),
        Align2::LEFT_TOP,
        &regime,
        body(13.5),
        MUTED,
        room,
    );
    if let Some(profile) = rules(content).and_then(|r| r.nation(id)) {
        let tag = line(
            &p,
            Pos2::new(left + 19.0, rect.top() + 89.0),
            Align2::LEFT_TOP,
            &profile.trait_name,
            bold(13.5),
            PARCHMENT,
            rect.right() - left - 34.0,
        );
        glyph(
            &p,
            Pos2::new(left + 7.0, tag.center().y),
            "seal",
            15.0,
            BRASS,
        );
        ui.interact(
            tag.expand2(Vec2::new(20.0, 3.0)),
            ui.id().with(("trait", &id.0)),
            Sense::hover(),
        )
        .on_hover_ui(|ui| {
            ui.set_max_width(280.0);
            ui.label(
                RichText::new(&profile.trait_name)
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
            );
            note(ui, &profile.trait_text);
            for effect in &profile.trait_effects {
                ui.label(
                    RichText::new(world.effect_text(content, id, effect))
                        .color(effect_color(effect)),
                );
            }
        });
    }
    if let Some((rank, score)) = rank {
        let center = Pos2::new(rect.right() - 16.0 - badge / 2.0, rect.top() + 46.0);
        p.add(Shape::convex_polygon(
            hexagon(center, 32.0),
            theme::CHOSEN,
            Stroke::new(1.5_f32, BRASS),
        ));
        p.text(
            center - Vec2::new(0.0, 2.0),
            Align2::CENTER_CENTER,
            ordinal(rank),
            display(21.0),
            BRASS_BRIGHT,
        );
        p.text(
            center + Vec2::new(0.0, 15.0),
            Align2::CENTER_CENTER,
            score.total(),
            bold(12.5),
            MUTED,
        );
        let name = name_of(content, &id.0);
        ui.interact(
            Rect::from_center_size(center, Vec2::splat(badge)),
            ui.id().with(("rank", &id.0)),
            Sense::hover(),
        )
        .on_hover_ui(|ui| score_tooltip(ui, &name, &score));
    }
}
/// Icon, figure and caption, with an optional bar along the lower edge.
pub(crate) fn tile(
    ui: &mut Ui,
    name: &str,
    value: &str,
    caption: &str,
    color: Color32,
    fraction: Option<f32>,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, if response.hovered() { RAISED } else { ROW });
    p.rect_stroke(rect, 1.0, Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
    glyph(
        p,
        Pos2::new(rect.left() + 22.0, rect.top() + 25.0),
        name,
        22.0,
        BRASS,
    );
    let left = rect.left() + 42.0;
    line(
        p,
        Pos2::new(left, rect.top() + 7.0),
        Align2::LEFT_TOP,
        value,
        bold(18.0),
        color,
        rect.right() - left - 6.0,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 28.0),
        Align2::LEFT_TOP,
        caption,
        body(12.5),
        MUTED,
        rect.right() - left - 6.0,
    );
    if let Some(fraction) = fraction {
        let track = Rect::from_min_max(
            Pos2::new(rect.left() + 1.0, rect.bottom() - 4.0),
            rect.max - Vec2::splat(1.0),
        );
        p.rect_filled(track, 0.0, INK);
        let mut fill = track;
        fill.set_width(track.width() * fraction.clamp(0.0, 1.0));
        p.rect_filled(fill, 0.0, color);
    }
    theme::with_dollars(response, value)
}
fn headline(ui: &mut Ui, content: &Content, world: &World, nation: &sim_core::Nation) {
    let c = world.player_country();
    let settled = c.report.energy_coverage > 0 || c.report.food_coverage > 0;
    let needs = c.report.energy_coverage.min(c.report.food_coverage);
    let (rate, rate_lines) = world.influence_rate(content, &world.player);
    let (income, income_lines) = world.strategy_income(content, &world.player);
    let cash = c.available_cash().0;
    let columns = if ui.available_width() >= 480.0 { 3 } else { 2 };
    let cells = [0, 1, 2, 3, 4, 5];
    grid(ui, &cells, columns, |ui, cell| match cell {
        0 => {
            tile(
                ui,
                "smiley",
                &format!("{}%", c.approval),
                "Approval",
                grade(c.approval, 40, 55),
                Some(c.approval as f32 / 100.0),
            )
            .on_hover_text("Share of the public that backs your government.");
        }
        1 => {
            let response = if settled {
                tile(
                    ui,
                    "house",
                    &format!("{needs}%"),
                    "Needs met",
                    grade(needs, 75, 90),
                    Some(needs as f32 / 100.0),
                )
            } else {
                tile(ui, "house", "Pending", "Needs met", MUTED, None)
            };
            response.on_hover_text(if settled {
                format!(
                    "The weaker of the two essentials.\nEnergy {}% · Food {}%",
                    c.report.energy_coverage, c.report.food_coverage
                )
            } else {
                "Reported after the first day of the mandate.".into()
            });
        }
        2 => {
            tile(
                ui,
                "vault",
                &money(cash),
                "Treasury",
                if cash < 0 { BAD } else { PARCHMENT },
                None,
            )
            .on_hover_text(format!(
                "Cash free to spend.\nDebt {} · Arrears {}",
                money(c.debt.0),
                money(c.arrears.0)
            ));
        }
        3 => {
            tile(
                ui,
                INFLUENCE_ICON,
                &(nation.influence / 100).to_string(),
                &format!("Influence {} a day", centi(rate)),
                INFLUENCE_COLOR,
                Some(nation.influence as f32 / INFLUENCE_CAP as f32),
            )
            .on_hover_ui(|ui| {
                let lines: Vec<_> = rate_lines
                    .iter()
                    .map(|(l, v)| (l.clone(), centi(*v), sign_color(i64::from(*v))))
                    .collect();
                breakdown(
                    ui,
                    "Influence each day",
                    (centi(rate), sign_color(i64::from(rate))),
                    &lines,
                );
                note(ui, format!("Stores up to {} points.", INFLUENCE_CAP / 100));
            });
        }
        4 => {
            tile(
                ui,
                "star",
                &nation.prestige.to_string(),
                "Prestige",
                PARCHMENT,
                Some(nation.prestige as f32 / 100.0),
            )
            .on_hover_text("How seriously other governments take you. Out of 100.");
        }
        _ => {
            tile(
                ui,
                "coins",
                &signed_money(income),
                "Strategic income a year",
                sign_color(income),
                None,
            )
            .on_hover_ui(|ui| {
                let lines: Vec<_> = income_lines
                    .iter()
                    .map(|(l, v)| (l.clone(), signed_money(*v), sign_color(*v)))
                    .collect();
                breakdown(
                    ui,
                    "Strategic income a year",
                    (signed_money(income), sign_color(income)),
                    &lines,
                );
                note(
                    ui,
                    "Already counted in your daily balance, next to taxes and public spending.",
                );
            });
        }
    });
}
fn figure(value: i64) -> String {
    let digits = value.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if value < 0 { format!("-{out}") } else { out }
}
fn goal_row(ui: &mut Ui, goal: &AmbitionGoal) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    let tick = Pos2::new(rect.left() + 10.0, y);
    if goal.met {
        glyph(p, tick, "check", 17.0, GOOD);
    } else {
        p.circle_stroke(tick, 6.0, Stroke::new(1.5_f32, FAINT));
    }
    let value = p.text(
        Pos2::new(rect.right(), y),
        Align2::RIGHT_CENTER,
        format!("{} · goal {}", figure(goal.current), figure(goal.target)),
        bold(14.0),
        if goal.met { GOOD } else { WARN },
    );
    line(
        p,
        Pos2::new(rect.left() + 26.0, y),
        Align2::LEFT_CENTER,
        &goal.label,
        body(14.5),
        PARCHMENT,
        value.left() - rect.left() - 36.0,
    );
}
fn achievements(ui: &mut Ui, state: &StrategyState) {
    let all = achievement_catalogue();
    if all.is_empty() {
        empty(ui, "trophy", "No honours are defined for this campaign.");
        return;
    }
    let earned = all
        .iter()
        .filter(|a| state.achievements.contains_key(a.id))
        .count();
    note(ui, format!("{earned} of {} earned", all.len()));
    let columns = (ui.available_width() / 112.0).floor().max(3.0) as usize;
    grid(ui, all, columns, |ui, item| {
        let won = state.achievements.get(item.id);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 108.0), Sense::hover());
        let p = ui.painter();
        let center = Pos2::new(rect.center().x, rect.top() + 32.0);
        p.rect_filled(rect, 1.0, ROW);
        if won.is_some() {
            for (radius, alpha) in [(34.0, 0.07), (29.0, 0.12), (25.0, 0.18)] {
                p.circle_filled(center, radius, BRASS_BRIGHT.gamma_multiply(alpha));
            }
            p.add(Shape::convex_polygon(
                hexagon(center, 22.0),
                theme::CHOSEN,
                Stroke::new(1.5_f32, BRASS_BRIGHT),
            ));
            glyph(p, center, item.icon, 22.0, Color32::WHITE);
        } else {
            p.add(Shape::convex_polygon(
                hexagon(center, 22.0),
                Color32::from_rgb(20, 26, 38),
                Stroke::new(1.0_f32, LINE),
            ));
            glyph(p, center, item.icon, 20.0, MUTED);
        }
        centered(
            p,
            Pos2::new(rect.center().x, rect.top() + 59.0),
            item.name,
            bold(12.5),
            if won.is_some() { PARCHMENT } else { FAINT },
            rect.width() - 8.0,
            3,
        );
        response.on_hover_ui(|ui| {
            ui.set_max_width(240.0);
            ui.label(
                RichText::new(item.name)
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
            );
            ui.add(egui::Label::new(item.text).wrap());
            match won {
                Some(day) => {
                    ui.label(
                        RichText::new(format!("Earned {}", theme::long_date(*day))).color(GOOD),
                    );
                }
                None => note(ui, "Not yet earned."),
            }
        });
    });
}
