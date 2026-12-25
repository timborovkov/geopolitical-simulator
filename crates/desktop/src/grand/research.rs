//! Research panel: projects under way, the budget and the technology tree.
use super::industry::{good_icon, ring};
use super::lens::{Lens, Shade};
use super::*;

pub(crate) fn branch_color(branch: TechBranch) -> Color32 {
    let (r, g, b) = match branch {
        TechBranch::Industry => (232, 150, 88),
        TechBranch::Transport => (214, 184, 106),
        TechBranch::Computing => (98, 176, 240),
        TechBranch::Energy => (240, 206, 84),
        TechBranch::Food => (146, 200, 98),
        TechBranch::Medicine => (92, 206, 170),
        TechBranch::Society => (218, 132, 188),
        TechBranch::Space => (164, 148, 240),
        TechBranch::Land => (196, 120, 92),
        TechBranch::AirSea => (120, 160, 190),
        TechBranch::Strategic => (228, 104, 104),
    };
    Color32::from_rgb(r, g, b)
}
pub(super) fn branch_symbol(branch: TechBranch) -> &'static str {
    match branch {
        TechBranch::Industry => "factory",
        TechBranch::Transport => "train",
        TechBranch::Computing => "cpu",
        TechBranch::Energy => "lightning",
        TechBranch::Food => "grains",
        TechBranch::Medicine => "first_aid",
        TechBranch::Society => "student",
        TechBranch::Space => "rocket_launch",
        TechBranch::Land => "jeep",
        TechBranch::AirSea => "airplane",
        TechBranch::Strategic => "fingerprint",
    }
}
pub(super) fn order(order: IndustryOrder) -> StrategyAction {
    StrategyAction::Industry(order)
}
pub(super) fn points(centi: i64) -> String {
    format!("{:.1}", centi as f64 / 100.0)
}
/// Days until a running project finishes at today's pace.
pub(super) fn days_to_go(rate: i64, projects: usize, done: i64, need: i64) -> u32 {
    let each = (rate / projects.max(1) as i64).max(1);
    ((need - done).max(0) / each + 1).min(9999) as u32
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Tree,
    Projects,
    Partners,
    World,
}
pub struct Research {
    pub(super) view: View,
    pub(super) branch: TechBranch,
    pub(super) picked: Option<&'static str>,
    pub(super) partner: Option<CountryId>,
    pub(super) map: techmap::TechMap,
}
impl Default for Research {
    fn default() -> Self {
        Self {
            view: View::Tree,
            branch: TechBranch::Industry,
            picked: None,
            partner: None,
            map: Default::default(),
        }
    }
}
impl Research {
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let Some(mine) = world.national_industry(&world.player) else {
            empty(ui, "flask", "This campaign has no research.");
            return None;
        };
        let outcome = labs::moment(ui, content, world);
        let offers = state(world).map_or(0, |s| s.industry.labs.offers.len());
        let partners = if offers > 0 {
            format!("Partners ({offers})")
        } else {
            "Partners".into()
        };
        tabs(
            ui,
            &mut self.view,
            &[
                (View::Tree, "Laboratories"),
                (View::Projects, "Great projects"),
                (View::Partners, &partners),
                (View::World, "World"),
            ],
        );
        ui.add_space(6.0);
        match self.view {
            View::Tree => self.laboratories(ui, content, world, mine),
            View::Projects => labs::projects(ui, content, world),
            View::Partners => labs::partners(ui, content, world, &mut self.partner),
            View::World => labs::world_table(ui, content, world),
        }
        .or(outcome)
    }
    fn laboratories(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        mine: &NationIndustry,
    ) -> Option<Outcome> {
        let (rate, parts) = world.research_rate(content, &world.player);
        let mut outcome = self.teams(ui, content, world, &mine.research, rate, &parts);
        let before = self.picked;
        outcome = labs::plan(ui, content, world, &mut self.picked).or(outcome);
        if let Some(t) = self.picked.and_then(tech).filter(|_| self.picked != before) {
            self.branch = t.branch;
        }
        theme::section(ui, "State funding");
        outcome = order_choice(
            ui,
            content,
            world,
            ScienceBudget::ALL
                .iter()
                .zip(["minus", "flask", "caret_up", "caret_double_up", "rocket"])
                .map(|(level, icon)| {
                    (
                        order(IndustryOrder::FundResearch { level: *level }),
                        level.label(),
                        icon,
                        mine.research.budget == *level,
                    )
                })
                .collect(),
        )
        .or(outcome);
        outcome = labs::focus(ui, content, world).or(outcome);
        theme::section(ui, "Technology");
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 30.0),
                egui::Button::new(RichText::new("Open the whole tree").font(bold(14.0))),
            )
            .on_hover_text("Every branch on one table. Drag to move, scroll to zoom.")
            .clicked()
        {
            self.map.show_at(self.picked);
        }
        outcome = self
            .map
            .show(ui.ctx(), content, world, &mut self.picked)
            .or(outcome);
        ui.add_space(4.0);
        self.branches(ui, mine);
        self.tree(ui, content, world).or(outcome)
    }
    /// The laboratory teams, each a ring with a project or an invitation.
    fn teams(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        r: &ResearchState,
        rate: i64,
        parts: &[(String, i64)],
    ) -> Option<Outcome> {
        let mut outcome = None;
        theme::card(ui, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
            let p = ui.painter();
            glyph(
                p,
                rect.left_center() + Vec2::new(12.0, 0.0),
                "flask",
                22.0,
                INFO,
            );
            let sum = p.text(
                rect.left_center() + Vec2::new(30.0, 0.0),
                Align2::LEFT_CENTER,
                points(rate),
                display(24.0),
                PARCHMENT,
            );
            line(
                p,
                Pos2::new(sum.right() + 7.0, rect.center().y + 2.0),
                Align2::LEFT_CENTER,
                "research a day",
                body(13.5),
                MUTED,
                110.0,
            );
            line(
                p,
                rect.right_center(),
                Align2::RIGHT_CENTER,
                &format!("{} of {} mastered", r.known.len(), TECHS.len()),
                bold(13.0),
                MUTED,
                (rect.right() - sum.right() - 126.0).max(20.0),
            );
            response.on_hover_ui(|ui| {
                let lines: Vec<_> = parts
                    .iter()
                    .map(|(l, v)| {
                        (
                            l.clone(),
                            format!("{:+.1}", *v as f64 / 100.0),
                            sign_color(*v),
                        )
                    })
                    .collect();
                breakdown(ui, "Research a day", (points(rate), PARCHMENT), &lines);
            });
            for i in 0..r.teams as usize {
                match r.active.get(i) {
                    Some(a) => {
                        let Some(t) = tech(&a.tech) else {
                            continue;
                        };
                        let need = world.research_cost(&world.player, t).0;
                        let left = days_to_go(rate, r.active.len(), a.done, need);
                        let (rect, response) = row(ui, 46.0, t.name, false);
                        let p = ui.painter();
                        let color = branch_color(t.branch);
                        let center = rect.left_center() + Vec2::new(26.0, 0.0);
                        ring(
                            p,
                            center,
                            17.0,
                            3.0,
                            a.done as f32 / need.max(1) as f32,
                            color,
                        );
                        glyph(p, center, t.icon, 17.0, color);
                        let days = p.text(
                            rect.right_center() - Vec2::new(12.0, 0.0),
                            Align2::RIGHT_CENTER,
                            span(left),
                            bold(13.5),
                            INFO,
                        );
                        let width = days.left() - rect.left() - 62.0;
                        line(
                            p,
                            rect.left_top() + Vec2::new(54.0, 15.0),
                            Align2::LEFT_CENTER,
                            t.name,
                            bold(14.5),
                            PARCHMENT,
                            width,
                        );
                        line(
                            p,
                            rect.left_top() + Vec2::new(54.0, 32.0),
                            Align2::LEFT_CENTER,
                            &format!("{}%", a.done * 100 / need.max(1)),
                            body(12.5),
                            MUTED,
                            width,
                        );
                        if response.on_hover_text("Show it in the tree.").clicked() {
                            self.branch = t.branch;
                            self.picked = Some(t.key);
                        }
                    }
                    None => {
                        let Some(best) = suggestion(content, world, r) else {
                            continue;
                        };
                        outcome = prime_order_button(
                            ui,
                            content,
                            world,
                            order(IndustryOrder::Research {
                                tech: best.key.into(),
                            }),
                            &format!("Start {}", best.name),
                            best.icon,
                        )
                        .or(outcome.take());
                        break;
                    }
                }
            }
        });
        outcome
    }
    fn branches(&mut self, ui: &mut Ui, mine: &NationIndustry) {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let per_row = if ui.available_width() < 440.0 { 4 } else { 6 };
            for chunk in TechBranch::ALL.chunks(per_row) {
                ui.columns(per_row, |cells| {
                    for (branch, ui) in chunk.iter().zip(cells) {
                        let all = TECHS.iter().filter(|t| t.branch == *branch);
                        let total = all.clone().count();
                        let known = all.filter(|t| mine.research.known.contains(t.key)).count();
                        let chosen = self.branch == *branch;
                        let (rect, response) = row(ui, 58.0, branch.label(), false);
                        let p = ui.painter();
                        let color = branch_color(*branch);
                        if chosen {
                            p.rect_filled(rect, 1.0, color.gamma_multiply(0.16));
                            p.rect_stroke(
                                rect,
                                1.0,
                                Stroke::new(1.5_f32, color),
                                StrokeKind::Inside,
                            );
                        }
                        let center = Pos2::new(rect.center().x, rect.top() + 23.0);
                        ring(
                            p,
                            center,
                            16.0,
                            2.5,
                            known as f32 / total.max(1) as f32,
                            color,
                        );
                        glyph(p, center, branch_symbol(*branch), 16.0, color);
                        line(
                            p,
                            Pos2::new(rect.center().x, rect.bottom() - 9.0),
                            Align2::CENTER_CENTER,
                            branch.label(),
                            bold(12.0),
                            if chosen { PARCHMENT } else { MUTED },
                            rect.width() - 6.0,
                        );
                        if response
                            .on_hover_text(format!(
                                "{}: {known} of {total} mastered",
                                branch.label()
                            ))
                            .clicked()
                        {
                            self.branch = *branch;
                            self.picked = None;
                        }
                    }
                });
            }
        });
    }
    /// Eras run downwards; lines join each technology to what it needs.
    fn tree(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let known = &world.national_industry(&world.player)?.research.known;
        let path: Vec<&str> = self
            .picked
            .and_then(tech)
            .filter(|t| !known.contains(t.key))
            .map(|t| tech_path(known, t).iter().map(|t| t.key).collect())
            .unwrap_or_default();
        let mut outcome = None;
        let wires = ui.painter().add(Shape::Noop);
        let mut spots: Vec<(&'static Tech, Rect, bool)> = vec![];
        let width = ui.available_width();
        for (era, year) in ERA_YEARS.iter().enumerate() {
            let techs: Vec<&'static Tech> = TECHS
                .iter()
                .filter(|t| t.branch == self.branch && t.era == era)
                .collect();
            if techs.is_empty() {
                continue;
            }
            // A crowded era narrows its own cards and leaves the others alone.
            let lanes = techs.iter().map(|t| t.lane + 1).max().unwrap_or(3).max(3) as f32;
            let gap = if lanes > 3.0 { 5.0 } else { 10.0 };
            let node = Vec2::new((width - (lanes - 1.0) * gap) / lanes, 74.0);
            let (label, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
            let title = if era == 0 {
                "Foundations".to_string()
            } else {
                year.to_string()
            };
            let ahead = world_year(world) < *year;
            ui.painter().text(
                label.left_center() + Vec2::new(2.0, 2.0),
                Align2::LEFT_CENTER,
                title,
                bold(12.0),
                if ahead { FAINT } else { MUTED },
            );
            let (band, _) = ui.allocate_exact_size(Vec2::new(width, node.y), Sense::hover());
            for t in techs {
                let at = Rect::from_min_size(
                    band.min + Vec2::new(t.lane as f32 * (node.x + gap), 0.0),
                    node,
                );
                let status = world.tech_status(&world.player, t);
                spots.push((t, at, status == TechStatus::Known));
                if self.node(ui, content, world, t, at, &status, path.contains(&t.key)) {
                    self.picked = (self.picked != Some(t.key)).then_some(t.key);
                }
            }
            if let Some(t) = self
                .picked
                .and_then(tech)
                .filter(|t| t.era == era && t.branch == self.branch)
            {
                outcome = detail(ui, content, world, t).or(outcome);
            }
            ui.add_space(8.0);
        }
        let mut lines = vec![];
        for (t, at, _) in &spots {
            for key in t.requires {
                let Some((_, from, known)) = spots.iter().find(|(x, _, _)| x.key == *key) else {
                    continue;
                };
                let (a, b) = (from.center_bottom(), at.center_top());
                let bend = ((b.y - a.y) * 0.5).max(14.0);
                let lit = path.contains(&t.key);
                let color = if lit {
                    BRASS_BRIGHT
                } else if *known {
                    branch_color(t.branch).gamma_multiply(0.85)
                } else {
                    LINE
                };
                lines.push(Shape::CubicBezier(
                    egui::epaint::CubicBezierShape::from_points_stroke(
                        [a, a + Vec2::new(0.0, bend), b - Vec2::new(0.0, bend), b],
                        false,
                        Color32::TRANSPARENT,
                        Stroke::new(if *known || lit { 2.4_f32 } else { 1.4_f32 }, color),
                    ),
                ));
            }
        }
        ui.painter().set(wires, Shape::Vec(lines));
        outcome
    }
    #[allow(clippy::too_many_arguments)]
    fn node(
        &self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        t: &'static Tech,
        rect: Rect,
        status: &TechStatus,
        on_path: bool,
    ) -> bool {
        let response = ui.interact(rect, ui.id().with(("tech", t.key)), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t.name));
        let color = branch_color(t.branch);
        let p = ui.painter();
        let picked = self.picked == Some(t.key) || on_path;
        let hot = response.hovered() || response.has_focus();
        let (fill, edge, ink, tint) = match status {
            TechStatus::Known => (
                PANEL.lerp_to_gamma(color, 0.26),
                color.gamma_multiply(0.8),
                PARCHMENT,
                color,
            ),
            TechStatus::Active(..) => (RAISED, INFO, PARCHMENT, color),
            TechStatus::Available => (RAISED, color.gamma_multiply(0.75), PARCHMENT, color),
            TechStatus::Locked(_) | TechStatus::Closed(_) => {
                (PANEL, LINE.gamma_multiply(0.6), FAINT, FAINT)
            }
        };
        p.rect_filled(
            rect,
            1.0,
            if hot {
                fill.lerp_to_gamma(Color32::WHITE, 0.07)
            } else {
                fill
            },
        );
        p.rect_stroke(
            rect,
            1.0,
            Stroke::new(
                if picked { 2.2_f32 } else { 1.2_f32 },
                if picked { BRASS_BRIGHT } else { edge },
            ),
            StrokeKind::Inside,
        );
        let center = rect.center_top() + Vec2::new(0.0, 22.0);
        if let TechStatus::Active(done, need) = status {
            ring(
                p,
                center,
                15.0,
                3.0,
                *done as f32 / (*need).max(1) as f32,
                INFO,
            );
        }
        glyph(p, center, t.icon, 19.0, tint);
        centered(
            p,
            rect.center_top() + Vec2::new(0.0, 39.0),
            t.name,
            bold(12.0),
            ink,
            rect.width() - 6.0,
            2,
        );
        let badge = match status {
            TechStatus::Known => Some(("check_circle", color)),
            TechStatus::Locked(_) => Some(("lock", FAINT)),
            TechStatus::Closed(_) => Some(("prohibit", BAD)),
            _ => None,
        };
        // A mark for what waits on another branch.
        let abroad = t
            .requires
            .iter()
            .filter_map(|k| tech(k))
            .find(|r| r.branch != t.branch && !world.has_tech(&world.player, r.key));
        if let Some(r) = abroad {
            glyph(
                p,
                rect.left_top() + Vec2::new(12.0, 12.0),
                branch_symbol(r.branch),
                12.0,
                branch_color(r.branch).gamma_multiply(0.8),
            );
        }
        if let Some((name, color)) = badge {
            glyph(
                p,
                rect.right_top() + Vec2::new(-12.0, 12.0),
                name,
                13.0,
                color,
            );
        }
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_ui(|ui| {
                ui.set_max_width(280.0);
                ui.label(RichText::new(t.name).font(display(17.0)).color(color));
                for e in t.effects {
                    ui.label(world.tech_effect_text(content, &world.player, e));
                }
                match status {
                    TechStatus::Locked(why) | TechStatus::Closed(why) => note(ui, why.clone()),
                    TechStatus::Known => note(ui, "Mastered."),
                    _ => {}
                }
            })
            .clicked()
    }
}
fn world_year(world: &World) -> u32 {
    date(world.day)[..4].parse().unwrap_or(2000)
}
/// The cheapest open project: a sensible first click for a free team.
fn suggestion(content: &Content, world: &World, _r: &ResearchState) -> Option<&'static Tech> {
    let me = &world.player;
    TECHS
        .iter()
        .filter(|t| {
            world
                .strategy_terms(
                    content,
                    me,
                    &order(IndustryOrder::Research { tech: t.key.into() }),
                )
                .is_ok()
                && t.excludes.is_none()
        })
        .min_by_key(|t| (world.research_cost(me, t).0, t.key))
}
pub(super) fn effect_look(e: &TechEffect) -> (&'static str, Color32) {
    match e {
        TechEffect::Output(g, _) | TechEffect::Unlock(g) => (good_icon(*g), GOOD),
        TechEffect::Deposits(g, _) => (good_icon(*g), GOOD),
        TechEffect::Saves(g, _) => (good_icon(*g), GOOD),
        TechEffect::Method(_) => ("wrench", INFO),
        TechEffect::BuildSpeed(_) | TechEffect::Crew => ("hard_hat", GOOD),
        TechEffect::CleanAir(v) => ("leaf", sign_color(i64::from(*v))),
        TechEffect::Team => ("users_three", GOOD),
        TechEffect::Freight(_) => ("package", GOOD),
        TechEffect::Force(branch, _) => (branch_icon(*branch), GOOD),
        TechEffect::Spying(_) => ("detective", GOOD),
        TechEffect::Secrecy(_) => ("lock", GOOD),
        TechEffect::Learning(_) => ("book", GOOD),
        TechEffect::Prestige(_) => ("star", GOOD),
        TechEffect::Nation(kind, v) => (effect_icon(*kind), sign_color(i64::from(*v))),
    }
}
/// A technology in full: what it gives, what it opens, what it costs and the way there.
pub(super) fn detail(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    t: &'static Tech,
) -> Option<Outcome> {
    let mut outcome = None;
    let me = &world.player;
    let mine = world.national_industry(me)?;
    let rate = world.research_rate(content, me).0;
    ui.add_space(6.0);
    theme::card(ui, |ui| {
        ui.label(
            RichText::new(t.name)
                .font(display(19.0))
                .color(branch_color(t.branch)),
        );
        note(ui, t.text);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for e in t.effects {
                let (icon, color) = effect_look(e);
                chip(ui, icon, &world.tech_effect_text(content, me, e), color);
            }
            if let Some(b) = t.bond {
                let color = if world.climate_holds(me, b.climate) {
                    GOOD
                } else {
                    MUTED
                };
                chip(ui, "scales", &world.bond_text(content, me, &b), color);
            }
        });
        opens(ui, t);
        let status = world.tech_status(me, t);
        let (need, reasons) = world.research_cost(me, t);
        match &status {
            TechStatus::Known => {
                let first = state(world).and_then(|s| s.industry.discovered.get(t.key));
                if let Some(first) = first.filter(|_| t.era > 0) {
                    note(
                        ui,
                        format!("First mastered by {}.", name_of(content, &first.0)),
                    );
                }
            }
            TechStatus::Active(done, need) => {
                let left = days_to_go(rate, mine.research.active.len(), *done, *need);
                theme::meter(
                    ui,
                    *done as f32 / (*need).max(1) as f32,
                    INFO,
                    &format!("{} left", span(left)),
                );
                outcome = order_button(
                    ui,
                    content,
                    world,
                    order(IndustryOrder::ShelveResearch { tech: t.key.into() }),
                    "Set aside",
                    "pause",
                );
            }
            _ => {
                let lines: Vec<_> =
                    std::iter::once(("Base".to_string(), t.cost().to_string(), PARCHMENT))
                        .chain(reasons.iter().map(|(l, v)| {
                            (l.clone(), format!("{v:+}%"), sign_color(-i64::from(*v)))
                        }))
                        .collect();
                ui.horizontal(|ui| {
                    ui.label(icon_text("flask", 15.0, INFO));
                    ui.label(
                        RichText::new(format!("{} research", need / 100))
                            .font(bold(14.0))
                            .color(PARCHMENT),
                    );
                })
                .response
                .on_hover_ui(|ui| {
                    breakdown(
                        ui,
                        "Research needed",
                        ((need / 100).to_string(), PARCHMENT),
                        &lines,
                    );
                });
                let far: Vec<&str> = t
                    .requires
                    .iter()
                    .filter_map(|k| tech(k))
                    .filter(|p| p.branch != t.branch && !mine.research.known.contains(p.key))
                    .map(|p| p.branch.label())
                    .collect();
                if let TechStatus::Locked(why) | TechStatus::Closed(why) = &status {
                    note(ui, why.clone());
                    if let Some(branch) = far.first() {
                        note(ui, format!("Part of it is in the {branch} tree."));
                    }
                }
                let days = (world.research_left(me, t) / rate.max(1)).clamp(1, 9999) as u32;
                note(ui, format!("About {} with every team on it.", span(days)));
                let planned = mine.research.queue.iter().any(|k| k == t.key);
                let free = mine.research.active.len() < mine.research.teams as usize;
                if status == TechStatus::Available && (free || !planned) {
                    outcome = prime_order_button(
                        ui,
                        content,
                        world,
                        order(IndustryOrder::Research { tech: t.key.into() }),
                        "Research this",
                        "flask",
                    );
                }
                let mut plan = |ui: &mut Ui, o: LabOrder, label: &str, icon: &str| {
                    let pressed = order_button(ui, content, world, labs::lab(o), label, icon);
                    outcome = pressed.or(outcome.take());
                };
                let tech = t.key.to_string();
                if planned {
                    plan(
                        ui,
                        LabOrder::PlanFirst { tech: tech.clone() },
                        "Do this first",
                        "caret_up",
                    );
                    plan(
                        ui,
                        LabOrder::Unplan { tech },
                        "Take it out of the plan",
                        "x_circle",
                    );
                } else if matches!(status, TechStatus::Available) {
                    plan(ui, LabOrder::Plan { tech }, "Add to the plan", "plus");
                } else if matches!(status, TechStatus::Locked(_)) {
                    plan(
                        ui,
                        LabOrder::Plan { tech },
                        "Research everything needed for this",
                        "path",
                    );
                }
            }
        }
    });
    outcome
}

/// What a technology leads to: studies, industries and great projects.
fn opens(ui: &mut Ui, t: &Tech) {
    let mut names: Vec<&str> = TECHS
        .iter()
        .filter(|x| x.requires.contains(&t.key))
        .map(|x| x.name)
        .collect();
    names.extend(
        PROJECTS
            .iter()
            .filter(|p| p.requires.contains(&t.key))
            .map(|p| p.name),
    );
    if !names.is_empty() {
        note(ui, format!("Leads to {}.", names.join(", ")));
    }
    if let Some(rival) = t.excludes.and_then(tech) {
        note(ui, format!("Rules out {}.", rival.name));
    }
}

/// Icon, colour, title and text of what needs the player in research.
pub fn alerts(content: &Content, world: &World) -> Vec<(&'static str, Color32, String, String)> {
    let Some(mine) = world.national_industry(&world.player) else {
        return vec![];
    };
    let r = &mine.research;
    let mut out = vec![];
    if let Some(m) = &r.moment {
        out.push((
            m.kind.icon(),
            BRASS_BRIGHT,
            m.kind.label().to_string(),
            format!("{} waits for your answer.", World::moment_subject(m)),
        ));
    }
    let letters = state(world).map_or(0, |s| s.industry.labs.offers.len());
    if letters > 0 {
        out.push((
            "envelope",
            BRASS_BRIGHT,
            "A foreign laboratory writes".into(),
            "See Partners in the research panel.".into(),
        ));
    }
    let idle = r.teams - r.active.len() as i32;
    if idle > 0 && suggestion(content, world, r).is_some() {
        out.push((
            "flask",
            BRASS_BRIGHT,
            if idle == 1 {
                "A research team is free".into()
            } else {
                format!("{idle} research teams are free")
            },
            "Give them something to work on.".into(),
        ));
    }
    out
}

// ---- Map modes ---------------------------------------------------------------

/// Smaller states with laboratories of their own, and those with modern industry.
const LEADING: &[&str] = &[
    "AUS", "AUT", "BEL", "CAN", "CHE", "DNK", "ESP", "FIN", "IRL", "ISL", "ISR", "ITA", "KOR",
    "LUX", "NLD", "NOR", "NZL", "SGP", "SWE", "TWN",
];
const MODERN: &[&str] = &[
    "ARE", "ARG", "BGR", "BHR", "BLR", "BRN", "CHL", "COL", "CRI", "CYP", "CZE", "EGY", "EST",
    "GRC", "HRV", "HUN", "KAZ", "KWT", "LTU", "LVA", "MEX", "MLT", "MYS", "POL", "PRT", "QAT",
    "ROU", "SRB", "SVK", "SVN", "THA", "TTO", "TUN", "TUR", "UKR", "URY", "VEN",
];
fn ramp(t: f32) -> Color32 {
    let dark = Color32::from_rgb(54, 52, 88);
    let mid = Color32::from_rgb(72, 120, 206);
    let bright = Color32::from_rgb(134, 236, 232);
    let t = t.clamp(0.0, 1.0);
    if t < 0.55 {
        dark.lerp_to_gamma(mid, t / 0.55)
    } else {
        mid.lerp_to_gamma(bright, (t - 0.55) / 0.45)
    }
}
/// Points for what a country knows; later eras count for more.
fn standing(n: &NationIndustry) -> i32 {
    n.research.known().map(|t| 2 + t.era as i32).sum()
}
fn leader(world: &World) -> i32 {
    state(world).map_or(1, |s| {
        s.industry
            .nations
            .values()
            .map(standing)
            .max()
            .unwrap_or(1)
            .max(1)
    })
}
/// Technology against the leading power, from 0 to 1.
fn level(content: &Content, world: &World, code: &str) -> Option<f32> {
    if let Some(n) = world.national_industry(&id(code)) {
        return Some(standing(n) as f32 / leader(world) as f32);
    }
    rules(content)?.minor(code)?;
    Some(if LEADING.contains(&code) {
        0.75
    } else if MODERN.contains(&code) {
        0.4
    } else {
        0.08
    })
}
pub(super) fn shade(_lens: Lens, content: &Content, world: &World, code: &str) -> Option<Shade> {
    level(content, world, code).map(|t| Shade::plain(ramp(t)))
}
pub(super) fn legend(_lens: Lens, _content: &Content, _world: &World) -> Vec<(Color32, String)> {
    [
        (1.0, "At the frontier"),
        (0.7, "Close behind"),
        (0.4, "Catching up"),
        (0.08, "Far behind"),
    ]
    .into_iter()
    .map(|(t, label)| (ramp(t), label.to_string()))
    .collect()
}
pub(super) fn hint(_lens: Lens, content: &Content, world: &World, code: &str) -> Option<String> {
    match world.national_industry(&id(code)) {
        Some(n) => {
            let (rate, _) = world.research_rate(content, &id(code));
            Some(format!(
                "{} of {} technologies, {} research a day",
                n.research.known.len(),
                TECHS.len(),
                points(rate)
            ))
        }
        None => level(content, world, code).map(|t| {
            match t {
                0.7.. => "Laboratories of its own",
                0.3.. => "Modern industry, borrowed ideas",
                _ => "Few laboratories",
            }
            .to_string()
        }),
    }
}
