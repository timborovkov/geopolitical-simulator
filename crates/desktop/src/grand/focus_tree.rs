//! The national plan on one wide table: drag to move, scroll to zoom.
use super::*;
use std::collections::BTreeMap;

const NODE: Vec2 = Vec2::new(172.0, 58.0);
const STEP: Vec2 = Vec2::new(188.0, 108.0);
const HEAD: f32 = 4.0;
/// Room on screen for the limb names above and the key below, at every zoom.
const CROWN: f32 = 36.0;
const FOOT: f32 = 24.0;
const GAP: f32 = 40.0;
/// Most focuses side by side in one limb.
const ACROSS: usize = 3;
const SIDE: f32 = 30.0;
/// Below this zoom only the icons remain.
const WORDS: f32 = 0.52;

pub(super) fn focus_order(order: FocusOrder) -> StrategyAction {
    StrategyAction::Focus(order)
}
pub(super) fn limb_color(limb: FocusLimb) -> Color32 {
    match limb {
        FocusLimb::Economy => ECONOMY,
        FocusLimb::Society => NATION,
        FocusLimb::State => POLITICS,
        FocusLimb::World => DIPLOMACY,
        FocusLimb::Arms => MILITARY,
    }
}
fn limb_index(limb: FocusLimb) -> usize {
    FocusLimb::ALL.iter().position(|l| *l == limb).unwrap_or(0)
}

/// Where every focus stands on the table, before pan and zoom.
pub(super) struct Layout {
    pub(super) at: BTreeMap<&'static str, Pos2>,
    /// Left edge and width of the five limbs.
    pub(super) limbs: [(f32, f32); 5],
    pub(super) size: Vec2,
}
impl Layout {
    pub(super) fn of(plan: &FocusPlan) -> Self {
        let mut at = BTreeMap::new();
        let mut limbs = [(0.0, 0.0); 5];
        let (mut left, mut bottom) = (SIDE, 0.0_f32);
        for limb in FocusLimb::ALL {
            let here: Vec<&NationalFocus> =
                plan.focuses.iter().filter(|f| f.limb == *limb).collect();
            let near = |f: &NationalFocus| -> Vec<&'static str> {
                f.all
                    .iter()
                    .chain(f.any)
                    .copied()
                    .filter(|k| here.iter().any(|h| h.id == *k))
                    .collect()
            };
            // A focus without links in its limb fills the space at the foot.
            let lonely = |f: &NationalFocus| {
                near(f).is_empty()
                    && f.all.is_empty()
                    && f.any.is_empty()
                    && !here.iter().any(|h| near(h).contains(&f.id))
                    && !plan
                        .rivals(f.id)
                        .iter()
                        .any(|r| here.iter().any(|h| h.id == *r))
            };
            let mut rows: BTreeMap<usize, Vec<&NationalFocus>> = BTreeMap::new();
            for f in here.iter().filter(|f| !lonely(f)) {
                rows.entry(plan.depth(f.id)).or_default().push(f);
            }
            // Slots across, in half steps, so that children stand under their parents.
            let mut column: BTreeMap<&'static str, f32> = BTreeMap::new();
            let mut widest = 2.0_f32;
            let mut depth = 0.0_f32;
            for row in rows.values_mut() {
                let wish = |f: &NationalFocus| -> f32 {
                    let above: Vec<f32> = near(f)
                        .iter()
                        .filter_map(|k| column.get(k))
                        .copied()
                        .collect();
                    if above.is_empty() {
                        1.0
                    } else {
                        above.iter().sum::<f32>() / above.len() as f32
                    }
                };
                let mut order: Vec<(&NationalFocus, f32)> =
                    row.iter().map(|f| (*f, wish(f))).collect();
                order.sort_by(|a, b| a.1.total_cmp(&b.1));
                // Rivals stand side by side, so that the choice is plain to see.
                let mut groups: Vec<Vec<(&NationalFocus, f32)>> = vec![];
                while !order.is_empty() {
                    let mut group = vec![order.remove(0)];
                    while let Some(i) = order.iter().position(|(o, _)| {
                        group
                            .last()
                            .is_some_and(|(l, _)| plan.rivals(l.id).contains(&o.id))
                    }) {
                        group.push(order.remove(i));
                    }
                    groups.push(group);
                }
                // A crowded row breaks into several, choices staying together.
                let mut lines: Vec<Vec<(&NationalFocus, f32)>> = vec![];
                for group in groups {
                    match lines.last_mut() {
                        Some(l) if l.len() + group.len() <= ACROSS => l.extend(group),
                        _ => lines.push(group),
                    }
                }
                for line in lines {
                    let mean = line.iter().map(|l| l.1).sum::<f32>() / line.len() as f32;
                    let mut x = (mean - (line.len() - 1) as f32 / 2.0)
                        .min((ACROSS - line.len().min(ACROSS)) as f32)
                        .max(0.0);
                    x = (x * 2.0).round() / 2.0;
                    for (f, _) in &line {
                        column.insert(f.id, x);
                        at.insert(f.id, Pos2::new(left + x * STEP.x, HEAD + depth * STEP.y));
                        x += 1.0;
                    }
                    widest = widest.max(x);
                    depth += 1.0;
                }
            }
            let alone: Vec<_> = here.iter().filter(|f| lonely(f)).collect();
            for (i, f) in alone.iter().enumerate() {
                let (across, down) = (i % widest as usize, i / widest as usize);
                at.insert(
                    f.id,
                    Pos2::new(
                        left + across as f32 * STEP.x,
                        HEAD + (depth + down as f32) * STEP.y,
                    ),
                );
            }
            let width = widest * STEP.x - (STEP.x - NODE.x);
            limbs[limb_index(*limb)] = (left, width);
            left += width + GAP;
            bottom = at.values().map(|p| p.y + NODE.y).fold(bottom, f32::max);
        }
        Self {
            at,
            limbs,
            size: Vec2::new(left - GAP + SIDE, bottom + 26.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    All,
    Open,
    Choices,
    Missions,
}
type Moment = (CountryId, CampaignDay, CommandId);
#[derive(Default)]
pub struct FocusTable {
    pub open: bool,
    pan: Vec2,
    zoom: f32,
    search: String,
    filter: Filter,
    pub(super) picked: Option<&'static str>,
    /// Table size and focus to centre on once the screen is known.
    aim: Option<Option<&'static str>>,
    /// What stands where, for one day and order of the campaign.
    known: Option<(Moment, BTreeMap<&'static str, FocusStatus>)>,
}
impl FocusTable {
    pub fn show_at(&mut self, focus: Option<&'static str>) {
        self.open = true;
        self.aim = Some(focus);
        if focus.is_some() {
            self.picked = focus;
        }
    }
    fn statuses(&mut self, content: &Content, world: &World, plan: &'static FocusPlan) {
        let moment = (world.player.clone(), world.day, world.next_command);
        if self.known.as_ref().is_none_or(|(m, _)| *m != moment) {
            let map = plan
                .focuses
                .iter()
                .map(|f| (f.id, world.focus_status(content, &world.player, f.id)))
                .collect();
            self.known = Some((moment, map));
        }
    }
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        if !self.open {
            return None;
        }
        let plan = focus_plan(&world.player)?;
        self.statuses(content, world, plan);
        let screen = ctx.content_rect().shrink(14.0);
        let mut outcome = None;
        let modal = egui::Modal::new(egui::Id::new("focus-tree"))
            .frame(theme::window_frame().inner_margin(0))
            .backdrop_color(Color32::from_black_alpha(190))
            .show(ctx, |ui| {
                let (all, _) = ui.allocate_exact_size(screen.size(), Sense::hover());
                outcome = self.table(ui, all, content, world, plan);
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
        plan: &'static FocusPlan,
    ) -> Option<Outcome> {
        let layout = Layout::of(plan);
        let bars = self.head(ui, all, content, world, plan, &layout);
        let mut view = Rect::from_min_max(Pos2::new(all.left(), bars), all.max);
        let mut outcome = None;
        if let Some(f) = self.picked.and_then(|k| plan.focus(k)) {
            // The card moves below the table on a narrow screen.
            let side = if all.width() > 760.0 {
                let r = Rect::from_min_max(
                    Pos2::new(all.right() - 344.0, view.top()),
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
            material::body(ui.painter(), side);
            ui.scope_builder(egui::UiBuilder::new().max_rect(side.shrink(10.0)), |ui| {
                ui.set_clip_rect(side);
                egui::ScrollArea::vertical()
                    .id_salt(("focus-card", f.id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(side.width() - 32.0);
                        outcome = card(ui, content, world, plan, f, &mut self.picked);
                    });
            });
        }
        self.canvas(ui, view, content, world, plan, &layout);
        outcome
    }
    /// Flag, motto, spirits, search and filters. Returns where the table begins.
    fn head(
        &mut self,
        ui: &mut Ui,
        all: Rect,
        content: &Content,
        world: &World,
        plan: &'static FocusPlan,
        layout: &Layout,
    ) -> f32 {
        let me = &world.player;
        let top = Rect::from_min_size(all.min, Vec2::new(all.width(), 50.0));
        material::header(ui.painter(), top, true);
        let flag = Rect::from_min_size(top.min + Vec2::new(14.0, 10.0), Vec2::new(44.0, 30.0));
        paint_flag(ui.ctx(), ui.painter(), flag, &me.0);
        let close =
            Rect::from_center_size(top.right_center() - Vec2::new(26.0, 0.0), Vec2::splat(30.0));
        let response = ui.interact(close, ui.id().with("close"), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close"));
        let tone = if response.hovered() { PARCHMENT } else { MUTED };
        glyph(ui.painter(), close.center(), "close", 20.0, tone);
        if response.clicked() {
            self.open = false;
        }
        // Spirits stand as seals beside the close button.
        let mut x = close.left() - 24.0;
        for (spirit, state) in world.focus_spirits(me).into_iter().rev() {
            if x < all.left() + all.width() * 0.52 {
                break;
            }
            let seal = Rect::from_center_size(Pos2::new(x, top.center().y), Vec2::splat(34.0));
            let r = ui.interact(seal, ui.id().with(("spirit", spirit.key)), Sense::hover());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, spirit.name));
            spirit_seal(ui.painter(), seal.center(), 16.0, spirit);
            r.on_hover_ui(|ui| spirit_words(ui, content, world, spirit, state));
            x -= 40.0;
        }
        let left = flag.right() + 12.0;
        let room = x - left;
        line(
            ui.painter(),
            Pos2::new(left, top.top() + 5.0),
            Align2::LEFT_TOP,
            &name_of(content, &me.0),
            display(21.0),
            BRASS_BRIGHT,
            room,
        );
        line(
            ui.painter(),
            Pos2::new(left, top.bottom() - 5.0),
            Align2::LEFT_BOTTOM,
            plan.tree.motto,
            body(13.0),
            MUTED,
            room,
        );
        // Second strip: search, filters, limbs.
        let bar = Rect::from_min_size(top.left_bottom(), Vec2::new(all.width(), 36.0));
        ui.painter().rect_filled(bar, 0.0, PANEL);
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(bar.shrink2(Vec2::new(12.0, 5.0)))
                .layout(egui::Layout::left_to_right(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let wide = bar.width() > 1000.0;
                ui.label(icon_text("search", 15.0, MUTED));
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("Find a focus")
                        .desired_width(if wide { 150.0 } else { 96.0 }),
                );
                for (filter, label) in [
                    (Filter::All, "All"),
                    (Filter::Open, "Open now"),
                    (Filter::Choices, "Choices"),
                    (Filter::Missions, "Missions"),
                ] {
                    if toggle(ui, label, self.filter == filter).clicked() {
                        self.filter = filter;
                    }
                }
                ui.add_space(8.0);
                for limb in FocusLimb::ALL {
                    let index = limb_index(*limb);
                    let color = limb_color(*limb);
                    let r = icon_button(ui, limb.icon(), color, plan.tree.limbs[index]);
                    if r.clicked() {
                        self.zoom = self.zoom.max(0.8);
                        self.pan.x = 30.0 - layout.limbs[index].0 * self.zoom;
                        self.pan.y = 0.0;
                    }
                }
                if icon_button(ui, "arrows_out", BRASS, "See the whole tree").clicked() {
                    self.zoom = 0.0;
                }
                let running = state(world)
                    .and_then(|s| s.nations.get(me))
                    .and_then(|n| n.agenda.as_ref());
                if let Some(f) = running.and_then(|a| plan.focus(&a.id))
                    && icon_button(ui, "crosshair", INFO, "Go to the focus under way").clicked()
                {
                    self.show_at(Some(f.id));
                }
                if wide {
                    ui.add_space(6.0);
                    let done = plan
                        .focuses
                        .iter()
                        .filter(|f| matches!(self.status(f.id), Some(FocusStatus::Done(_))))
                        .count();
                    ui.label(
                        RichText::new(format!("{done} of {} finished", plan.focuses.len()))
                            .font(body(13.0))
                            .color(MUTED),
                    );
                }
            },
        );
        bar.bottom()
    }
    fn status(&self, id: &str) -> Option<&FocusStatus> {
        self.known.as_ref()?.1.get(id)
    }
    fn matches(&self, plan: &FocusPlan, f: &NationalFocus) -> bool {
        let find = self.search.trim().to_lowercase();
        let found = find.is_empty()
            || f.name.to_lowercase().contains(&find)
            || f.text.to_lowercase().contains(&find);
        found
            && match self.filter {
                Filter::All => true,
                Filter::Open => matches!(
                    self.status(f.id),
                    Some(FocusStatus::Open | FocusStatus::Paused(..) | FocusStatus::Running(..))
                ),
                Filter::Choices => !plan.rivals(f.id).is_empty(),
                Filter::Missions => f.is_mission(),
            }
    }
    fn canvas(
        &mut self,
        ui: &mut Ui,
        view: Rect,
        content: &Content,
        world: &World,
        plan: &'static FocusPlan,
        layout: &Layout,
    ) {
        let ground = ui.interact(view, ui.id().with("canvas"), Sense::click_and_drag());
        if ground.dragged() {
            self.pan += ground.drag_delta();
        }
        if ground.clicked() {
            self.picked = None;
        }
        let whole = (view.width() / layout.size.x)
            .min((view.height() - CROWN - FOOT) / layout.size.y)
            .clamp(0.2, 1.0);
        if self.zoom <= 0.0 && self.aim.is_none() {
            self.zoom = whole;
            self.pan = Vec2::ZERO;
        }
        if let Some(goal) = self.aim.take() {
            self.zoom = 0.9;
            self.pan = goal.and_then(|k| layout.at.get(k)).map_or(Vec2::ZERO, |p| {
                view.size() / 2.0 - (p.to_vec2() + NODE / 2.0) * self.zoom
            });
        }
        if let Some(at) = ui.ctx().pointer_latest_pos().filter(|p| view.contains(*p)) {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let next = (self.zoom * pinch * (scroll * 0.0022).exp()).clamp(whole.min(0.45), 1.5);
            let from = at - view.min - Vec2::new(0.0, CROWN);
            self.pan = from - (from - self.pan) * (next / self.zoom);
            self.zoom = next;
        }
        let z = self.zoom;
        let room = view.size() - layout.size * z - Vec2::new(0.0, CROWN + FOOT);
        self.pan.x = if room.x > 0.0 {
            room.x / 2.0
        } else {
            self.pan.x.clamp(room.x, 0.0)
        };
        self.pan.y = self.pan.y.clamp(room.y.min(0.0), 0.0);
        let origin = view.min + self.pan + Vec2::new(0.0, CROWN);
        let at = |p: Pos2| origin + p.to_vec2() * z;
        let p = ui.painter().with_clip_rect(view);
        p.rect_filled(view, 0.0, theme::INK);
        for limb in FocusLimb::ALL {
            let (left, width) = layout.limbs[limb_index(*limb)];
            let band = Rect::from_min_max(
                Pos2::new(at(Pos2::new(left - 14.0, 0.0)).x, view.top()),
                Pos2::new(at(Pos2::new(left + width + 14.0, 0.0)).x, view.bottom()),
            );
            wash(
                &p,
                band,
                limb_color(*limb).gamma_multiply(0.10),
                limb_color(*limb).gamma_multiply(0.02),
            );
        }
        let me = &world.player;
        let path: Vec<&str> = self
            .picked
            .map(|k| world.focus_path(content, me, k))
            .unwrap_or_default();
        let spot = |id: &str| {
            layout
                .at
                .get(id)
                .map(|p| Rect::from_min_size(at(*p), NODE * z))
        };
        let done = |id: &str| matches!(self.status(id), Some(FocusStatus::Done(_)));
        for f in &plan.focuses {
            let Some(to) = spot(f.id) else { continue };
            for (key, either) in f
                .all
                .iter()
                .map(|k| (*k, false))
                .chain(f.any.iter().map(|k| (*k, true)))
            {
                let Some(from) = spot(key) else { continue };
                let lit = path.contains(&f.id) && (path.contains(&key) || done(key));
                let near = self.picked.is_some_and(|k| k == f.id || k == key);
                let far = plan.focus(key).is_some_and(|o| o.limb != f.limb);
                let (width, color) = if lit {
                    (2.8, BRASS_BRIGHT)
                } else if near {
                    (2.2, BRASS)
                } else if done(key) {
                    (2.0, limb_color(f.limb).gamma_multiply(0.75))
                } else if far {
                    // Links between limbs stay faint until one end is picked.
                    (1.0, LINE.gamma_multiply(0.45))
                } else {
                    (1.4, Color32::from_rgb(78, 91, 114))
                };
                let (a, b) = (from.center_bottom(), to.center_top());
                let bend = ((b.y - a.y).abs() * 0.5).max(16.0 * z);
                let curve = egui::epaint::CubicBezierShape::from_points_stroke(
                    [a, a + Vec2::new(0.0, bend), b - Vec2::new(0.0, bend), b],
                    false,
                    Color32::TRANSPARENT,
                    Stroke::new((width * z).max(0.8), color),
                );
                if either {
                    // Dashes: any one of these is enough.
                    p.extend(Shape::dashed_line(
                        &curve.flatten(Some(0.6)),
                        curve.stroke.clone().width_and_color(),
                        6.0 * z,
                        4.0 * z,
                    ));
                } else {
                    p.add(curve);
                }
            }
        }
        // Marks between focuses that rule each other out.
        for f in &plan.focuses {
            for other in plan.rivals(f.id).iter().filter(|o| **o > f.id) {
                let (Some(a), Some(b)) = (spot(f.id), spot(other)) else {
                    continue;
                };
                let (a, b) = if a.left() <= b.left() { (a, b) } else { (b, a) };
                let beside =
                    (a.top() - b.top()).abs() < 1.0 && b.left() - a.left() < 1.3 * STEP.x * z;
                let near = self.picked.is_some_and(|k| k == f.id || k == *other);
                if !beside && !near {
                    continue;
                }
                let middle = if beside {
                    Pos2::new((a.right() + b.left()) / 2.0, a.center().y)
                } else {
                    a.center().lerp(b.center(), 0.5)
                };
                if !beside {
                    p.extend(Shape::dashed_line(
                        &[a.center(), b.center()],
                        Stroke::new(1.6_f32, BAD.gamma_multiply(0.8)),
                        5.0,
                        5.0,
                    ));
                }
                p.circle_filled(middle, 10.0 * z.max(0.7), theme::INK);
                glyph(&p, middle, "x_circle", 18.0 * z.max(0.7), BAD);
            }
        }
        let queue: Vec<&str> = world
            .focus_record(me)
            .into_iter()
            .flat_map(|r| r.queue.iter().map(String::as_str))
            .collect();
        let busy = !self.search.trim().is_empty() || self.filter != Filter::All;
        let mut picked = self.picked;
        for f in &plan.focuses {
            let Some(rect) = spot(f.id).filter(|r| view.intersects(*r)) else {
                continue;
            };
            let Some(status) = self.status(f.id).cloned() else {
                continue;
            };
            let response = ui.interact(
                rect.intersect(view),
                ui.id().with(("focus", f.id)),
                Sense::click_and_drag(),
            );
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, f.name));
            if response.dragged() {
                self.pan += response.drag_delta();
            }
            let look = Look {
                chosen: self.picked == Some(f.id),
                on_path: path.contains(&f.id),
                hovered: response.hovered(),
                dim: busy && !self.matches(plan, f),
                place: queue.iter().position(|q| *q == f.id),
                fork: !plan.rivals(f.id).is_empty(),
            };
            paint_focus(&p, rect, z, f, &status, &look);
            let response = response.on_hover_ui(|ui| {
                ui.set_max_width(310.0);
                ui.label(
                    RichText::new(f.name)
                        .font(display(17.0))
                        .color(BRASS_BRIGHT),
                );
                status_words(ui, &status);
                rewards(ui, content, world, f);
            });
            if response.clicked() {
                picked = (self.picked != Some(f.id)).then_some(f.id);
            }
        }
        self.picked = picked;
        // Limb names stay in sight while the table moves.
        for limb in FocusLimb::ALL {
            let index = limb_index(*limb);
            let (left, width) = layout.limbs[index];
            let (a, b) = (
                at(Pos2::new(left, 0.0)).x.max(view.left() + 8.0),
                at(Pos2::new(left + width, 0.0)).x.min(view.right() - 8.0),
            );
            if b - a < 60.0 {
                continue;
            }
            let galley = fit(
                &p,
                plan.tree.limbs[index],
                display(16.0),
                limb_color(*limb),
                (b - a - 44.0).max(20.0),
            );
            let tag = Rect::from_center_size(
                Pos2::new((a + b) / 2.0, view.top() + 17.0),
                Vec2::new(galley.size().x + 42.0, 24.0),
            );
            p.rect_filled(tag, 1.0, theme::INK.gamma_multiply(0.94));
            glyph(
                &p,
                tag.left_center() + Vec2::new(15.0, 0.0),
                limb.icon(),
                16.0,
                limb_color(*limb),
            );
            let start = Pos2::new(tag.left() + 29.0, tag.center().y - galley.size().y / 2.0);
            p.galley(start, galley, limb_color(*limb));
        }
        if view.height() > 300.0 {
            legend(&p, view);
        }
    }
}
trait Plain {
    fn width_and_color(self) -> Stroke;
}
impl Plain for egui::epaint::PathStroke {
    fn width_and_color(self) -> Stroke {
        let color = match self.color {
            egui::epaint::ColorMode::Solid(c) => c,
            egui::epaint::ColorMode::UV(_) => LINE,
        };
        Stroke::new(self.width, color)
    }
}
fn legend(p: &Painter, view: Rect) {
    let entries = [
        ("check", "Completed", BRASS_BRIGHT),
        ("hourglass", "In progress", INFO),
        ("hexagon", "Available", BRASS),
        ("lock", "Locked", FAINT),
        ("prohibit", "Closed", BAD),
        ("x_circle", "Mutually exclusive", BAD),
        ("flag_banner", "Mission", GOOD),
    ];
    let bar = Rect::from_min_max(
        Pos2::new(view.left(), view.bottom() - 22.0),
        view.right_bottom(),
    );
    p.rect_filled(bar, 0.0, theme::INK.gamma_multiply(0.92));
    let mut x = bar.left() + 14.0;
    for (name, label, color) in entries {
        let galley = fit(p, label, body(12.5), MUTED, 140.0);
        if x + 20.0 + galley.size().x > bar.right() {
            break;
        }
        glyph(p, Pos2::new(x + 6.0, bar.center().y), name, 13.0, color);
        let width = galley.size().x;
        p.galley(
            Pos2::new(x + 17.0, bar.center().y - galley.size().y / 2.0),
            galley,
            MUTED,
        );
        x += width + 34.0;
    }
}
struct Look {
    chosen: bool,
    on_path: bool,
    hovered: bool,
    dim: bool,
    place: Option<usize>,
    fork: bool,
}
fn paint_focus(
    p: &Painter,
    rect: Rect,
    z: f32,
    f: &NationalFocus,
    status: &FocusStatus,
    look: &Look,
) {
    let color = limb_color(f.limb);
    let (top, bottom, edge, ink, tint, stripe) = match status {
        FocusStatus::Done(_) => (
            theme::CHOSEN.lerp_to_gamma(BRASS, 0.14),
            Color32::from_rgb(32, 28, 20),
            BRASS,
            BRASS_BRIGHT,
            BRASS_BRIGHT,
            BRASS,
        ),
        FocusStatus::Running(..) => (
            Color32::from_rgb(28, 42, 62),
            Color32::from_rgb(18, 26, 40),
            INFO,
            PARCHMENT,
            INFO,
            INFO,
        ),
        FocusStatus::Paused(..) => (
            Color32::from_rgb(44, 38, 26),
            Color32::from_rgb(26, 22, 18),
            WARN,
            PARCHMENT,
            WARN,
            WARN,
        ),
        FocusStatus::Open => (
            color.lerp_to_gamma(Color32::from_rgb(30, 38, 52), 0.84),
            Color32::from_rgb(20, 25, 36),
            color.gamma_multiply(0.88),
            PARCHMENT,
            color,
            color,
        ),
        FocusStatus::Locked(_) => (
            Color32::from_rgb(20, 24, 34),
            Color32::from_rgb(15, 19, 27),
            LINE.gamma_multiply(0.85),
            MUTED,
            color.gamma_multiply(0.55),
            color.gamma_multiply(0.32),
        ),
        FocusStatus::Closed(_) => (
            Color32::from_rgb(24, 18, 22),
            Color32::from_rgb(18, 14, 17),
            BAD.gamma_multiply(0.35),
            FAINT.gamma_multiply(0.75),
            FAINT.gamma_multiply(0.55),
            BAD.gamma_multiply(0.30),
        ),
    };
    let fade = |c: Color32| if look.dim { c.gamma_multiply(0.26) } else { c };
    let radius = (4.0 * z).clamp(1.5, 6.0);
    if (look.chosen || look.on_path) && !look.dim {
        theme::glow(p, rect, BRASS_BRIGHT, if look.chosen { 0.55 } else { 0.28 });
    }
    p.rect_filled(rect, radius, fade(bottom));
    gradient(p, rect.shrink(0.5), fade(top), fade(bottom));
    // Domain accent bar along the left edge.
    let bar_w = (3.5 * z).max(2.0);
    p.rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(bar_w, rect.height())),
        0.0,
        fade(stripe),
    );
    if matches!(
        status,
        FocusStatus::Open | FocusStatus::Done(_) | FocusStatus::Running(..)
    ) {
        p.hline(
            (rect.left() + bar_w)..=(rect.right() - 1.0),
            rect.top() + 1.0,
            Stroke::new(1.0_f32, fade(Color32::from_white_alpha(28))),
        );
    }
    if let FocusStatus::Running(done, days) | FocusStatus::Paused(done, days) = status {
        let share = (*done as f32 / (*days).max(1) as f32).clamp(0.0, 1.0);
        let mut fill = rect.shrink(1.0);
        fill.set_width(fill.width() * share);
        p.rect_filled(fill, 0.0, fade(tint.gamma_multiply(0.16)));
        let mut bar = rect;
        bar.set_top(rect.bottom() - (4.0 * z).max(2.5));
        p.rect_filled(bar, 0.0, theme::INK);
        bar.set_width(rect.width() * share);
        p.rect_filled(bar, 0.0, fade(tint));
    }
    let (width, line_color) = if look.chosen {
        (2.4_f32, BRASS_BRIGHT)
    } else if look.on_path {
        (1.8, BRASS_BRIGHT)
    } else if look.hovered {
        (1.5, PARCHMENT)
    } else {
        (1.1_f32, edge)
    };
    p.rect_stroke(
        rect,
        radius,
        Stroke::new(width, fade(line_color)),
        StrokeKind::Inside,
    );
    let words = z >= WORDS;
    let center = if words {
        rect.left_center() + Vec2::new(28.0, 0.0) * z
    } else {
        rect.center()
    };
    let size = if words {
        18.5 * z
    } else {
        (rect.height() * 0.42).max(7.0)
    };
    if f.is_mission() {
        // A shield for missions, a medallion for focuses.
        let r = Rect::from_center_size(center, Vec2::splat(size * 1.9));
        p.add(Shape::convex_polygon(
            vec![
                r.left_top(),
                r.right_top(),
                Pos2::new(r.right(), r.center().y + size * 0.3),
                r.center_bottom(),
                Pos2::new(r.left(), r.center().y + size * 0.3),
            ],
            fade(theme::INK),
            Stroke::new(1.2 * z, fade(edge)),
        ));
    } else {
        p.add(Shape::convex_polygon(
            hexagon(center, size * 1.05),
            fade(theme::INK),
            Stroke::new(1.2 * z, fade(edge)),
        ));
    }
    glyph(p, center, f.icon, size, fade(tint));
    if !words {
        return;
    }
    let mark = match status {
        FocusStatus::Done(_) => Some(("check", BRASS_BRIGHT)),
        FocusStatus::Running(..) => Some(("hourglass", INFO)),
        FocusStatus::Paused(..) => Some(("pause", WARN)),
        FocusStatus::Open if f.is_mission() => Some(("flag_banner", GOOD)),
        FocusStatus::Open => None,
        FocusStatus::Locked(_) => Some(("lock", FAINT)),
        FocusStatus::Closed(_) => Some(("prohibit", BAD.gamma_multiply(0.7))),
    };
    let corner = rect.right_top() + Vec2::new(-11.0, 11.0) * z;
    if let Some(place) = look.place {
        line(
            p,
            corner,
            Align2::CENTER_CENTER,
            &(place + 1).to_string(),
            bold(13.0 * z),
            fade(BRASS_BRIGHT),
            20.0 * z,
        );
    } else if let Some((name, c)) = mark {
        glyph(p, corner, name, 12.0 * z, fade(c));
    }
    if look.fork {
        let at = rect.right_bottom() + Vec2::new(-11.0, -11.0) * z;
        glyph(p, at, "git_fork", 11.0 * z, fade(BAD.gamma_multiply(0.8)));
    } else if !f.is_mission() && z >= 0.72 && !matches!(status, FocusStatus::Done(_)) {
        line(
            p,
            rect.right_bottom() + Vec2::new(-7.0, -8.5) * z,
            Align2::RIGHT_CENTER,
            &format!("{}d", f.days),
            body(10.0 * z),
            fade(MUTED.gamma_multiply(0.85)),
            36.0 * z,
        );
    }
    let room = rect.width() - 72.0 * z;
    let font = bold(12.5 * z);
    let long = p.layout_no_wrap(f.name.into(), font.clone(), ink).size().x > room;
    centered(
        p,
        Pos2::new(
            rect.left() + 52.0 * z + room / 2.0,
            rect.top() + if long { 12.0 } else { 20.0 } * z,
        ),
        f.name,
        font,
        fade(ink),
        room,
        2,
    );
}
fn toggle(ui: &mut Ui, label: &str, on: bool) -> Response {
    let color = if on { BRASS_BRIGHT } else { MUTED };
    let galley = fit(ui.painter(), label, bold(13.0), color, 140.0);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 14.0, 24.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, label)
    });
    if on || response.hovered() {
        let fill = if on { theme::CHOSEN } else { RAISED };
        ui.painter().rect_filled(rect, 1.0, fill);
    }
    let pos = rect.center() - galley.size() / 2.0;
    ui.painter().galley(pos, galley, color);
    response
}
fn icon_button(ui: &mut Ui, name: &str, color: Color32, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(25.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.hovered() {
        ui.painter().rect_filled(rect, 1.0, RAISED_HOVER);
    }
    glyph(ui.painter(), rect.center(), name, 17.0, color);
    response.on_hover_text(label)
}

// ---- Words about one focus -------------------------------------------------

fn wrapped(ui: &mut Ui, name: &str, size: f32, color: Color32, text: RichText) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(icon_text(name, size, color));
        ui.add(egui::Label::new(text).wrap());
    });
}
pub(super) fn status_words(ui: &mut Ui, status: &FocusStatus) {
    let strong = |text: String, color| RichText::new(text).font(bold(14.0)).color(color);
    match status {
        FocusStatus::Done(day) => {
            let text = day.map_or("Finished".into(), |d| {
                format!("Finished on {}", long_date(d))
            });
            wrapped(ui, "check", 15.0, GOOD, strong(text, GOOD));
        }
        FocusStatus::Running(done, days) => {
            let left = span(days.saturating_sub(*done));
            wrapped(
                ui,
                "hourglass",
                15.0,
                INFO,
                strong(format!("Under way: {left} left"), INFO),
            );
        }
        FocusStatus::Paused(done, days) => {
            let text = format!("Laid aside after {done} of {days} days");
            wrapped(ui, "pause", 15.0, WARN, strong(text, WARN));
        }
        FocusStatus::Open => {
            wrapped(
                ui,
                "play",
                15.0,
                BRASS_BRIGHT,
                strong("Open".into(), BRASS_BRIGHT),
            );
        }
        FocusStatus::Locked(why) => {
            for text in why {
                wrapped(ui, "lock", 15.0, MUTED, strong(text.clone(), MUTED));
            }
        }
        FocusStatus::Closed(why) => {
            wrapped(ui, "prohibit", 15.0, BAD, strong(why.clone(), BAD));
        }
    }
}
fn reward_row(ui: &mut Ui, content: &Content, world: &World, r: &FocusReward) {
    let color = match r.welcome() {
        Some(true) => GOOD,
        Some(false) => BAD,
        None => PARCHMENT,
    };
    let text = world.focus_reward_text(content, &world.player, r);
    wrapped(
        ui,
        r.icon(),
        15.0,
        color,
        RichText::new(text).font(body(13.5)).color(color),
    );
}
fn rewards(ui: &mut Ui, content: &Content, world: &World, f: &NationalFocus) {
    for r in f.rewards() {
        reward_row(ui, content, world, r);
    }
}
fn small(ui: &mut Ui, title: &str) {
    ui.add_space(7.0);
    ui.label(RichText::new(title).font(bold(13.0)).color(BRASS));
}
/// The side card: what a focus is, brings, needs, closes, and what can be done with it.
fn card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    plan: &'static FocusPlan,
    f: &'static NationalFocus,
    picked: &mut Option<&'static str>,
) -> Option<Outcome> {
    let me = &world.player;
    let status = world.focus_status(content, me, f.id);
    ui.spacing_mut().item_spacing.y = 4.0;
    wrapped(
        ui,
        f.icon,
        25.0,
        limb_color(f.limb),
        RichText::new(f.name).font(display(20.0)).color(PARCHMENT),
    );
    let text = RichText::new(f.text)
        .font(body(14.0))
        .italics()
        .color(MUTED);
    ui.add(egui::Label::new(text).wrap());
    ui.add_space(3.0);
    status_words(ui, &status);
    let outcome = buttons(ui, content, world, f, &status);
    small(ui, "Effects");
    rewards(ui, content, world, f);
    let checks = world.focus_checks(content, me, f);
    if !checks.is_empty() {
        small(
            ui,
            if f.is_mission() {
                "Completion criteria"
            } else {
                "Requirements"
            },
        );
        for c in &checks {
            let (name, color) = if c.met {
                ("check_circle", GOOD)
            } else {
                ("hourglass", WARN)
            };
            wrapped(
                ui,
                name,
                14.0,
                color,
                RichText::new(c.line()).font(body(13.5)).color(PARCHMENT),
            );
        }
    }
    let names = |ids: &[&'static str]| -> Vec<(&'static str, &'static str)> {
        ids.iter()
            .filter_map(|k| plan.focus(k))
            .map(|o| (o.id, o.name))
            .collect()
    };
    let mut go = |ui: &mut Ui, title: &str, ids: &[&'static str], icon_name: &str, color| {
        if ids.is_empty() {
            return;
        }
        small(ui, title);
        for (id, label) in names(ids) {
            let done = matches!(world.focus_status(content, me, id), FocusStatus::Done(_));
            let (mark, tint) = if done {
                ("check", GOOD)
            } else {
                (icon_name, color)
            };
            let r = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(icon_text(mark, 14.0, tint));
                    let text = RichText::new(label).font(bold(13.5)).color(PARCHMENT);
                    ui.add(egui::Label::new(text).truncate().sense(Sense::click()))
                })
                .inner
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if r.clicked() {
                *picked = Some(id);
            }
        }
    };
    go(ui, "Requires all of", f.all, "lock", MUTED);
    go(ui, "Requires any of", f.any, "lock", MUTED);
    go(
        ui,
        "Mutually exclusive with",
        plan.rivals(f.id),
        "x_circle",
        BAD,
    );
    let path = world.focus_path(content, me, f.id);
    if path.len() > 1 {
        let days: u32 = path
            .iter()
            .filter_map(|k| plan.focus(k))
            .map(|f| f.days)
            .sum();
        let title = format!("Path: {} focuses ({})", path.len(), span(days));
        go(ui, &title, &path, "arrow_right", BRASS);
    }
    ui.add_space(8.0);
    outcome
}
fn buttons(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    f: &NationalFocus,
    status: &FocusStatus,
) -> Option<Outcome> {
    let focus = || f.id.to_owned();
    let queued = world
        .focus_record(&world.player)
        .is_some_and(|r| r.queue.iter().any(|q| q == f.id));
    let busy = state(world)
        .and_then(|s| s.nations.get(&world.player))
        .is_some_and(|n| n.agenda.is_some());
    let mut outcome = None;
    ui.add_space(3.0);
    let mut plain = |ui: &mut Ui, order, label: &str, name: &str| {
        let o = order_button(ui, content, world, focus_order(order), label, name);
        outcome = outcome.take().or(o);
    };
    match status {
        FocusStatus::Done(_) | FocusStatus::Closed(_) => {
            if queued {
                plain(
                    ui,
                    FocusOrder::Unqueue { focus: focus() },
                    "Remove from queue",
                    "minus",
                );
            }
        }
        FocusStatus::Running(..) => {
            plain(ui, FocusOrder::Pause, "Pause", "pause");
            let order = focus_order(FocusOrder::Abandon { focus: focus() });
            let o = confirm_order_button(
                ui,
                content,
                world,
                order,
                "Abandon",
                "close",
                "Progress and spent funds will be lost",
            );
            outcome = outcome.or(o);
        }
        _ if f.is_mission() => {
            let order = focus_order(FocusOrder::Claim { focus: focus() });
            outcome = prime_order_button(ui, content, world, order, "Claim", "flag_banner");
        }
        _ => {
            if queued {
                plain(
                    ui,
                    FocusOrder::Unqueue { focus: focus() },
                    "Remove from queue",
                    "minus",
                );
            } else if busy || matches!(status, FocusStatus::Locked(_)) {
                plain(ui, FocusOrder::Queue { focus: focus() }, "Queue", "plus");
            }
            if !busy {
                let label = if matches!(status, FocusStatus::Paused(..)) {
                    "Resume".into()
                } else {
                    format!("Begin ({} days)", f.days)
                };
                let order = focus_order(FocusOrder::Start { focus: focus() });
                let o = prime_order_button(ui, content, world, order.clone(), &label, "play");
                outcome = outcome.or(o);
                // The price stands beside the button, not only in its tooltip.
                if let Err(why) = world.strategy_quote(content, &world.player, &order)
                    && *status == FocusStatus::Open
                {
                    note(ui, why);
                }
            }
            if matches!(status, FocusStatus::Paused(..)) {
                let order = focus_order(FocusOrder::Abandon { focus: focus() });
                let o = confirm_order_button(
                    ui,
                    content,
                    world,
                    order,
                    "Abandon",
                    "close",
                    "Progress and spent funds will be lost",
                );
                outcome = outcome.or(o);
            }
        }
    }
    if !f.is_mission() && !matches!(status, FocusStatus::Done(_)) {
        let (influence, share) = f.price();
        note(
            ui,
            format!(
                "{} days · {influence} influence · {}.{:02}% of GDP",
                f.days,
                share / 100,
                share % 100
            ),
        );
    }
    outcome
}

// ---- National spirits ------------------------------------------------------

fn spirit_seal(p: &Painter, center: Pos2, radius: f32, spirit: &FocusSpirit) {
    let color = spirit_color(spirit);
    p.circle_filled(center, radius, theme::INK);
    p.circle_stroke(center, radius, Stroke::new(1.8_f32, color));
    glyph(p, center, spirit.icon, radius * 1.15, color);
}
/// Green, red or brass, by what a spirit does to the country on balance.
fn spirit_color(spirit: &FocusSpirit) -> Color32 {
    let good = spirit.effects.iter().any(|(_, v)| *v > 0);
    let bad = spirit.effects.iter().any(|(_, v)| *v < 0);
    match (good, bad) {
        (true, false) => GOOD,
        (false, true) => BAD,
        _ => BRASS,
    }
}
fn spirit_words(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    spirit: &FocusSpirit,
    state: &NationalSpirit,
) {
    ui.set_max_width(310.0);
    ui.label(
        RichText::new(spirit.name)
            .font(display(17.0))
            .color(BRASS_BRIGHT),
    );
    let text = RichText::new(spirit.text)
        .font(body(13.5))
        .italics()
        .color(MUTED);
    ui.add(egui::Label::new(text).wrap());
    for effect in world.focus_spirit_text(content, &world.player, spirit) {
        ui.label(RichText::new(effect).font(bold(13.5)).color(PARCHMENT));
    }
    let end = match state.until {
        Some(day) => format!("Fades on {}.", long_date(day)),
        None => format!(
            "Lasts {}.",
            world.focus_spirit_end(content, &world.player, spirit)
        ),
    };
    note(ui, end);
}
/// A row per spirit, for the panels.
pub(crate) fn spirits(ui: &mut Ui, content: &Content, world: &World, id: &CountryId) {
    let list = world.focus_spirits(id);
    if list.is_empty() {
        empty(ui, "wind", "No lasting mood grips the country at present.");
    }
    for (spirit, state) in list {
        let (rect, response) = row(ui, 40.0, spirit.name, false);
        let p = ui.painter();
        let seal = Pos2::new(rect.left() + 24.0, rect.center().y);
        spirit_seal(p, seal, 15.0, spirit);
        let left = rect.left() + 50.0;
        let room = rect.right() - left - 8.0;
        line(
            p,
            Pos2::new(left, rect.top() + 4.0),
            Align2::LEFT_TOP,
            spirit.name,
            bold(14.0),
            PARCHMENT,
            room,
        );
        line(
            p,
            Pos2::new(left, rect.bottom() - 4.0),
            Align2::LEFT_BOTTOM,
            &world.focus_spirit_text(content, id, spirit).join(", "),
            body(12.5),
            spirit_color(spirit),
            room,
        );
        response.on_hover_ui(|ui| spirit_words(ui, content, world, spirit, state));
    }
}
/// A letter on the desk with its answers and what each would do.
pub(super) fn letter(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    text: &FocusLetter,
    pending: &PendingLetter,
) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        wrapped(
            ui,
            "envelope",
            20.0,
            WARN,
            RichText::new(text.title)
                .font(display(18.0))
                .color(PARCHMENT),
        );
        ui.add(egui::Label::new(RichText::new(text.text).font(body(14.0)).color(MUTED)).wrap());
        let until = pending.arrives.units() + FOCUS_LETTER_DAYS;
        note(
            ui,
            format!(
                "Without an answer in {}, ministers choose the first.",
                span(until.saturating_sub(world.day.units()))
            ),
        );
        for (answer, (label, list)) in text.answers.iter().enumerate() {
            ui.add_space(4.0);
            let order = focus_order(FocusOrder::Answer {
                letter: pending.id,
                answer,
            });
            let o = order_button(ui, content, world, order, label, "pen_nib");
            outcome = outcome.take().or(o);
            for r in *list {
                reward_row(ui, content, world, r);
            }
            if list.is_empty() {
                note(ui, "Nothing changes.");
            }
        }
    });
    outcome
}
