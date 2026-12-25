//! The whole technology tree on one large table: drag to move, scroll to zoom.
use super::research::{branch_color, branch_symbol, detail};
use super::*;

const COLUMN: f32 = 244.0;
const ROW_STEP: f32 = 58.0;
const NODE: Vec2 = Vec2::new(196.0, 48.0);
const BAND_GAP: f32 = 24.0;
const HEAD: f32 = 16.0;
/// Fixed strip on screen for the years.
const RULER: f32 = 30.0;
const SIDE: f32 = 26.0;
/// Fixed margin on screen for the branch names.
const GUTTER: f32 = 98.0;

#[derive(Clone, Debug)]
pub struct TechMap {
    pub open: bool,
    pan: Vec2,
    zoom: f32,
}
impl Default for TechMap {
    fn default() -> Self {
        Self {
            open: false,
            pan: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}
/// Where a technology stands on the table, before pan and zoom.
fn place(t: &Tech) -> Pos2 {
    Pos2::new(
        SIDE + t.era as f32 * COLUMN,
        band_top(t.branch) + t.lane as f32 * ROW_STEP,
    )
}
fn lanes(branch: TechBranch) -> usize {
    TECHS
        .iter()
        .filter(|t| t.branch == branch)
        .map(|t| t.lane + 1)
        .max()
        .unwrap_or(1)
}
fn band_top(branch: TechBranch) -> f32 {
    TechBranch::ALL
        .iter()
        .copied()
        .take_while(|b| *b != branch)
        .map(|b| lanes(b) as f32 * ROW_STEP + BAND_GAP)
        .sum::<f32>()
        + HEAD
}
fn size() -> Vec2 {
    let last = TechBranch::ALL[TechBranch::ALL.len() - 1];
    Vec2::new(
        SIDE + ERA_YEARS.len() as f32 * COLUMN,
        band_top(last) + lanes(last) as f32 * ROW_STEP + 20.0,
    )
}
impl TechMap {
    /// Open the table with one technology in view.
    pub fn show_at(&mut self, key: Option<&'static str>) {
        self.open = true;
        self.pan = key
            .and_then(tech)
            .map_or(Vec2::ZERO, |t| Vec2::new(200.0, 220.0) - place(t).to_vec2());
        self.zoom = 1.0;
    }
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        content: &Content,
        world: &World,
        picked: &mut Option<&'static str>,
    ) -> Option<Outcome> {
        if !self.open {
            return None;
        }
        let screen = ctx.content_rect().shrink(18.0);
        let mut outcome = None;
        let modal = egui::Modal::new(egui::Id::new("tech-map"))
            .frame(theme::window_frame().inner_margin(0))
            .backdrop_color(Color32::from_black_alpha(190))
            .show(ctx, |ui| {
                let (all, _) = ui.allocate_exact_size(screen.size(), Sense::hover());
                outcome = self.table(ui, all, content, world, picked);
            });
        if modal.should_close() {
            self.open = false;
        }
        outcome
    }
    fn table(
        &mut self,
        ui: &mut Ui,
        all: Rect,
        content: &Content,
        world: &World,
        picked: &mut Option<&'static str>,
    ) -> Option<Outcome> {
        let mut outcome = None;
        let head = Rect::from_min_size(all.min, Vec2::new(all.width(), 42.0));
        crate::shell::panel_header(ui, head, "flask", theme::SCIENCE);
        line(
            ui.painter(),
            head.left_center() + Vec2::new(16.0, 0.0),
            Align2::LEFT_CENTER,
            "Technology",
            display(22.0),
            BRASS_BRIGHT,
            200.0,
        );
        if head.width() > 880.0 {
            line(
                ui.painter(),
                head.center(),
                Align2::CENTER_CENTER,
                "Drag to pan · Scroll to zoom · Select a technology to inspect its path",
                body(13.0),
                MUTED,
                head.width() - 420.0,
            );
        }
        let close = Rect::from_center_size(
            head.right_center() - Vec2::new(26.0, 0.0),
            Vec2::splat(30.0),
        );
        let response = ui.interact(close, ui.id().with("close"), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close"));
        glyph(
            ui.painter(),
            close.center(),
            "close",
            20.0,
            if response.hovered() { PARCHMENT } else { MUTED },
        );
        if response.clicked() {
            self.open = false;
        }
        let chosen = picked.and_then(tech);
        let mut view = Rect::from_min_max(head.left_bottom(), all.max);
        if chosen.is_some() {
            // The card moves below the table on a narrow screen.
            let card = if all.width() > 760.0 {
                let r = Rect::from_min_max(
                    Pos2::new(all.right() - 340.0, view.top()),
                    all.right_bottom(),
                );
                view.set_right(r.left());
                r
            } else {
                let r =
                    Rect::from_min_max(Pos2::new(all.left(), view.center().y), all.right_bottom());
                view.set_bottom(r.top());
                r
            };
            if let Some(t) = chosen {
                ui.scope_builder(egui::UiBuilder::new().max_rect(card.shrink(10.0)), |ui| {
                    ui.set_clip_rect(card);
                    egui::ScrollArea::vertical()
                        .id_salt("tech-card")
                        .show(ui, |ui| {
                            outcome = detail(ui, content, world, t);
                        });
                });
            }
        }
        self.canvas(ui, view, world, picked);
        outcome
    }
    fn canvas(
        &mut self,
        ui: &mut Ui,
        view: Rect,
        world: &World,
        picked: &mut Option<&'static str>,
    ) {
        let margin = Rect::from_min_max(view.min, Pos2::new(view.left() + GUTTER, view.bottom()));
        let ruler = Rect::from_min_max(
            margin.right_top(),
            Pos2::new(view.right(), view.top() + RULER),
        );
        let view = Rect::from_min_max(ruler.left_bottom(), view.max);
        let ground = ui.interact(view, ui.id().with("canvas"), Sense::click_and_drag());
        if ground.dragged() {
            self.pan += ground.drag_delta();
        }
        if ground.clicked() {
            *picked = None;
        }
        if let Some(at) = ui.ctx().pointer_latest_pos().filter(|p| view.contains(*p)) {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let factor = pinch * (scroll * 0.0022).exp();
            let next = (self.zoom * factor).clamp(0.45, 1.5);
            let from = at - view.min;
            self.pan = from - (from - self.pan) * (next / self.zoom);
            self.zoom = next;
        }
        let z = self.zoom;
        let room = view.size() - size() * z;
        self.pan.x = self.pan.x.clamp(room.x.min(0.0), 0.0);
        self.pan.y = self.pan.y.clamp(room.y.min(0.0), 0.0);
        // A table narrower than the window stands in its middle.
        let origin = view.min + self.pan + Vec2::new(room.x.max(0.0) / 2.0, 0.0);
        let at = |p: Pos2| origin + p.to_vec2() * z;
        let mut p = ui.painter().with_clip_rect(view);
        p.rect_filled(view, 0.0, theme::INK);
        let me = &world.player;
        let Some(r) = world.national_industry(me).map(|n| &n.research) else {
            return;
        };
        let path: Vec<&str> = picked
            .and_then(tech)
            .filter(|t| !r.known.contains(t.key))
            .map(|t| tech_path(&r.known, t).iter().map(|t| t.key).collect())
            .unwrap_or_default();
        let year: u32 = date(world.day)[..4].parse().unwrap_or(2000);
        for (era, starts) in ERA_YEARS.iter().enumerate() {
            let x = at(Pos2::new(SIDE + era as f32 * COLUMN - 20.0, 0.0)).x;
            p.vline(
                x,
                view.y_range(),
                Stroke::new(1.0_f32, LINE.gamma_multiply(0.5)),
            );
            // Reached eras stand on lighter ground.
            if *starts <= year {
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(x, view.top()),
                        Pos2::new(x + COLUMN * z, view.bottom()),
                    ),
                    0.0,
                    Color32::from_white_alpha(5),
                );
            }
        }
        for branch in TechBranch::ALL.iter().copied() {
            let top = band_top(branch);
            let band = Rect::from_min_max(
                at(Pos2::new(0.0, top - 8.0)),
                at(Pos2::new(size().x, top + lanes(branch) as f32 * ROW_STEP)),
            );
            p.rect_filled(band, 0.0, branch_color(branch).gamma_multiply(0.045));
        }
        let spot = |t: &Tech| Rect::from_min_size(at(place(t)), NODE * z);
        for t in &TECHS {
            for key in t.requires {
                let Some(from) = tech(key) else {
                    continue;
                };
                let (known, lit) = (r.known.contains(*key), path.contains(&t.key));
                let near = picked.is_some_and(|k| k == t.key || k == *key);
                // Links between branches would bury the table, so they wait for a pick.
                if from.branch != t.branch && !lit && !near {
                    continue;
                }
                let (a, b) = (spot(from).right_center(), spot(t).left_center());
                let bend = ((b.x - a.x) * 0.5).max(18.0 * z);
                let (width, color) = if lit || near {
                    (2.6, BRASS_BRIGHT)
                } else if known {
                    (2.0, branch_color(t.branch).gamma_multiply(0.8))
                } else {
                    (1.2, LINE)
                };
                p.add(egui::epaint::CubicBezierShape::from_points_stroke(
                    [a, a + Vec2::new(bend, 0.0), b - Vec2::new(bend, 0.0), b],
                    false,
                    Color32::TRANSPARENT,
                    Stroke::new((width * z).max(0.8), color),
                ));
            }
        }
        for t in &TECHS {
            let rect = spot(t);
            if !view.intersects(rect) {
                continue;
            }
            let response = ui.interact(
                rect.intersect(view),
                ui.id().with(("map", t.key)),
                Sense::click_and_drag(),
            );
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t.name));
            if response.dragged() {
                self.pan += response.drag_delta();
            }
            let status = world.tech_status(me, t);
            let color = branch_color(t.branch);
            let (fill, edge, ink, tint, stripe) = match &status {
                TechStatus::Known => (
                    PANEL.lerp_to_gamma(color, 0.24),
                    color.gamma_multiply(0.85),
                    BRASS_BRIGHT,
                    color,
                    color,
                ),
                TechStatus::Active(..) => {
                    (Color32::from_rgb(24, 38, 58), INFO, PARCHMENT, INFO, INFO)
                }
                TechStatus::Available => {
                    (RAISED, color.gamma_multiply(0.75), PARCHMENT, color, color)
                }
                _ => (
                    PANEL,
                    LINE.gamma_multiply(0.7),
                    MUTED,
                    color.gamma_multiply(0.5),
                    color.gamma_multiply(0.28),
                ),
            };
            let radius = (4.0 * z).clamp(1.5, 5.0);
            p.rect_filled(rect, radius, fill);
            // Branch accent bar on the left edge.
            let bar_w = (3.5 * z).max(2.0);
            p.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(bar_w, rect.height())),
                0.0,
                stripe,
            );
            if let TechStatus::Active(done, need) = &status {
                let share = (*done as f32 / (*need).max(1) as f32).clamp(0.0, 1.0);
                let mut bar = rect;
                bar.set_width(rect.width() * share);
                p.rect_filled(bar, radius, INFO.gamma_multiply(0.24));
                let mut strip = rect;
                strip.set_top(rect.bottom() - (3.5 * z).max(2.0));
                p.rect_filled(strip, 0.0, theme::INK);
                strip.set_width(rect.width() * share);
                p.rect_filled(strip, 0.0, INFO);
            }
            let marked = *picked == Some(t.key) || path.contains(&t.key);
            p.rect_stroke(
                rect,
                radius,
                Stroke::new(
                    if marked { 2.2_f32 } else { 1.1_f32 },
                    if marked {
                        BRASS_BRIGHT
                    } else if response.hovered() {
                        PARCHMENT
                    } else {
                        edge
                    },
                ),
                StrokeKind::Inside,
            );
            let icon_at = rect.left_center() + Vec2::new(22.0, 0.0) * z;
            p.circle_filled(icon_at, 13.0 * z, theme::INK.gamma_multiply(0.85));
            p.circle_stroke(
                icon_at,
                13.0 * z,
                Stroke::new(1.0 * z, stripe.gamma_multiply(0.65)),
            );
            glyph(&p, icon_at, t.icon, 16.5 * z, tint);
            let badge = r
                .queue
                .iter()
                .position(|k| k == t.key)
                .map(|i| ((i + 1).to_string(), BRASS_BRIGHT));
            let mut room = rect.width() - 48.0 * z;
            if let Some((text, color)) = badge {
                line(
                    &p,
                    rect.right_center() - Vec2::new(8.0, 0.0) * z,
                    Align2::RIGHT_CENTER,
                    &text,
                    bold(13.0 * z),
                    color,
                    24.0 * z,
                );
                room -= 22.0 * z;
            } else if matches!(status, TechStatus::Known) {
                glyph(
                    &p,
                    rect.right_center() - Vec2::new(12.0, 0.0) * z,
                    "check",
                    13.0 * z,
                    GOOD,
                );
                room -= 20.0 * z;
            } else if matches!(status, TechStatus::Closed(_)) {
                glyph(
                    &p,
                    rect.right_center() - Vec2::new(12.0, 0.0) * z,
                    "prohibit",
                    13.0 * z,
                    BAD,
                );
                room -= 20.0 * z;
            }
            let mut job =
                egui::text::LayoutJob::simple(t.name.to_owned(), bold(13.0 * z), ink, room);
            job.wrap.max_rows = 2;
            job.halign = Align::Center;
            let name = p.layout_job(job);
            // One line or two, the name stands in the middle of its box.
            let top = rect.center().y - name.size().y / 2.0;
            let middle = rect.left() + 41.0 * z + room / 2.0;
            p.galley(Pos2::new(middle, top), name, ink);
            if response.clicked() {
                *picked = (*picked != Some(t.key)).then_some(t.key);
            }
        }
        // Branch names and years stay in sight while the table moves.
        p.set_clip_rect(margin);
        p.rect_filled(margin, 0.0, theme::INK);
        // A small table takes its branch names with it into the middle.
        let beside = (origin.x - GUTTER / 2.0).max(margin.center().x);
        p.set_clip_rect(Rect::from_min_max(
            Pos2::new(margin.left(), view.top()),
            Pos2::new(margin.right().max(origin.x), margin.bottom()),
        ));
        for branch in TechBranch::ALL.iter().copied() {
            let top = at(Pos2::new(0.0, band_top(branch))).y;
            let mid = top + lanes(branch) as f32 * ROW_STEP * z / 2.0 - 5.0 * z;
            let tag = Rect::from_center_size(
                Pos2::new(beside, mid),
                Vec2::new(88.0, 44.0 * z.clamp(0.8, 1.1)),
            );
            glyph(
                &p,
                tag.center_top() + Vec2::new(0.0, 13.0),
                branch_symbol(branch),
                17.0,
                branch_color(branch),
            );
            line(
                &p,
                tag.center_bottom() - Vec2::new(0.0, 9.0),
                Align2::CENTER_CENTER,
                branch.label(),
                bold(11.5),
                branch_color(branch),
                84.0,
            );
        }
        p.set_clip_rect(ruler);
        p.rect_filled(ruler, 0.0, theme::INK);
        p.hline(
            ruler.x_range(),
            ruler.bottom() - 0.5,
            Stroke::new(1.0_f32, LINE),
        );
        const ERA_LABELS: [&str; 6] = [
            "Foundations",
            "2000 · Information",
            "2007 · Connected",
            "2015 · Automation",
            "2024 · Autonomous",
            "2034 · Frontier",
        ];
        for (era, starts) in ERA_YEARS.iter().enumerate() {
            let x = at(Pos2::new(SIDE + era as f32 * COLUMN, 0.0)).x;
            if x < view.left() || x > view.right() - 60.0 {
                continue;
            }
            let text = ERA_LABELS
                .get(era)
                .copied()
                .map_or_else(|| starts.to_string(), str::to_owned);
            line(
                &p,
                Pos2::new(x, ruler.center().y),
                Align2::LEFT_CENTER,
                &text,
                bold(12.5),
                if *starts <= year { BRASS } else { MUTED },
                180.0,
            );
        }
    }
}
