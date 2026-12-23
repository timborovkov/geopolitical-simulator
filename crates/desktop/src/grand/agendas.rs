//! The desk of the national plan: what runs, what waits, what has arrived. The tree
//! itself opens on a wide table over the map.
use super::focus_tree::{FocusTable, focus_order, letter, spirits};
use super::*;

pub struct Agendas {
    table: FocusTable,
    /// Entering the tab opens the tree; the pass in which it was last drawn tells.
    pub(super) greet: bool,
    drawn: Option<u64>,
    /// Opened on a chosen focus, so the page must not turn to another.
    led: bool,
}
impl Default for Agendas {
    fn default() -> Self {
        Self {
            table: FocusTable::default(),
            greet: true,
            drawn: None,
            led: false,
        }
    }
}
impl Agendas {
    /// Opens the tree on one focus.
    pub fn open(&mut self, focus: &'static str) {
        self.table.show_at(Some(focus));
        self.led = true;
    }
    /// Puts the tree away and leaves the desk.
    pub fn close(&mut self) {
        self.table.open = false;
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let me = &world.player;
        let (Some(nation), Some(plan)) =
            (state(world).and_then(|s| s.nations.get(me)), focus_plan(me))
        else {
            empty(ui, "scroll", "This campaign has no national plan.");
            return None;
        };
        let pass = ui.ctx().cumulative_pass_nr();
        let entered = self.drawn.is_none_or(|p| pass > p + 2);
        self.drawn = Some(pass);
        let running = nation.agenda.as_ref().and_then(|a| plan.focus(&a.id));
        let desk = world.focus_desk(me);
        let led = std::mem::take(&mut self.led);
        if entered && !led && self.greet && desk.is_empty() {
            let start = running.map(|f| f.id);
            self.table.show_at(start);
            self.table.picked = None;
        }
        let mut outcome = self.table.show(ui.ctx(), content, world);
        let mut keep = |o: Option<Outcome>| {
            if o.is_some() {
                outcome = o;
            }
        };
        self.title(ui, content, world, plan);
        for (text, pending) in desk {
            keep(letter(ui, content, world, text, pending));
            ui.add_space(4.0);
        }
        theme::section(ui, "Under way");
        match &nation.agenda {
            None => empty(
                ui,
                "scroll",
                "No focus is under way. Open the tree and choose where the country goes next.",
            ),
            Some(run) => {
                if current(ui, content, world, run)
                    && let Some(f) = running
                {
                    self.table.show_at(Some(f.id));
                }
                if running.is_some() {
                    let pause = focus_order(FocusOrder::Pause);
                    keep(order_button(
                        ui,
                        content,
                        world,
                        pause,
                        "Lay aside",
                        "pause",
                    ));
                }
            }
        }
        let record = world.focus_record(me);
        for p in record.into_iter().flat_map(|r| &r.paused) {
            let Some(f) = plan.focus(&p.focus) else {
                continue;
            };
            let order = focus_order(FocusOrder::Start {
                focus: p.focus.clone(),
            });
            let label = format!("Take up {} again ({} of {} days)", f.name, p.done, p.days);
            keep(order_button(ui, content, world, order, &label, "play"));
        }
        let queue = record.map_or(&[][..], |r| &r.queue);
        if !queue.is_empty() {
            theme::section(ui, "Next in line");
            for (i, key) in queue.iter().enumerate() {
                let Some(f) = plan.focus(key) else { continue };
                if entry(ui, f, &format!("{}.", i + 1), &format!("{} days", f.days)) {
                    self.table.show_at(Some(f.id));
                }
            }
        }
        let stand = |f: &&NationalFocus| world.focus_status(content, me, f.id);
        let (missions, open): (Vec<&NationalFocus>, Vec<&NationalFocus>) = plan
            .focuses
            .iter()
            .filter(|f| stand(f) == FocusStatus::Open)
            .partition(|f| f.is_mission());
        if !missions.is_empty() {
            theme::section(ui, "Missions to claim");
            for f in missions {
                let order = focus_order(FocusOrder::Claim { focus: f.id.into() });
                keep(prime_order_button(
                    ui,
                    content,
                    world,
                    order,
                    f.name,
                    "flag_banner",
                ));
            }
        }
        theme::section(ui, "Open to you");
        if open.is_empty() {
            empty(
                ui,
                "lock",
                "Nothing is open today. The tree shows what each focus waits for.",
            );
        }
        for f in open
            .into_iter()
            .filter(|f| !queue.iter().any(|q| q == f.id))
        {
            if entry(ui, f, "", &format!("{} days", f.days)) {
                self.table.show_at(Some(f.id));
            }
        }
        theme::section(ui, "National spirits");
        spirits(ui, content, world, me);
        outcome
    }
    fn title(&mut self, ui: &mut Ui, content: &Content, world: &World, plan: &FocusPlan) {
        ui.horizontal(|ui| {
            theme::flag(ui, &world.player.0, 34.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let name = name_of(content, &world.player.0);
                ui.label(RichText::new(name).font(display(20.0)).color(BRASS_BRIGHT));
                let motto = RichText::new(plan.tree.motto).font(body(13.5)).color(MUTED);
                ui.add(egui::Label::new(motto).wrap());
            });
        });
        ui.add_space(4.0);
        let least = ui.available_width().min(260.0);
        if theme::primary_button_sized(ui, true, "Open the focus tree", least).clicked() {
            self.table.show_at(None);
        }
        ui.add_space(4.0);
    }
}
fn entry(ui: &mut Ui, f: &NationalFocus, before: &str, after: &str) -> bool {
    let (rect, response) = row(ui, 30.0, f.name, false);
    let p = ui.painter();
    let color = focus_tree::limb_color(f.limb);
    glyph(
        p,
        rect.left_center() + Vec2::new(18.0, 0.0),
        f.icon,
        17.0,
        color,
    );
    let end = line(
        p,
        rect.right_center() - Vec2::new(10.0, 0.0),
        Align2::RIGHT_CENTER,
        after,
        body(13.0),
        MUTED,
        90.0,
    );
    let text = if before.is_empty() {
        f.name.to_owned()
    } else {
        format!("{before} {}", f.name)
    };
    let left = rect.left() + 36.0;
    line(
        p,
        Pos2::new(left, rect.center().y),
        Align2::LEFT_CENTER,
        &text,
        bold(14.0),
        PARCHMENT,
        end.left() - left - 8.0,
    );
    response.clicked()
}
/// Clockwise progress ring starting at the top.
pub(crate) fn ring(p: &Painter, center: Pos2, radius: f32, share: f32, color: Color32) {
    p.circle_stroke(center, radius, Stroke::new(3.0_f32, INK));
    let steps = (48.0 * share.clamp(0.0, 1.0)).ceil() as usize;
    if steps == 0 {
        return;
    }
    let points = (0..=steps)
        .map(|i| {
            let a = std::f32::consts::TAU * share.clamp(0.0, 1.0) * i as f32 / steps as f32
                - std::f32::consts::FRAC_PI_2;
            center + radius * Vec2::new(a.cos(), a.sin())
        })
        .collect();
    p.add(Shape::line(points, Stroke::new(3.0_f32, color)));
}
/// Name and icon of a focus, or of work from an older plan.
pub(crate) fn focus_label(
    content: &Content,
    id: &CountryId,
    focus: &str,
) -> (String, &'static str) {
    let symbol = focus_plan(id)
        .and_then(|p| p.focus(focus))
        .map_or("scroll", |f| f.icon);
    (focus_title(content, id, focus), symbol)
}
fn current(ui: &mut Ui, content: &Content, world: &World, run: &ActiveAgenda) -> bool {
    let (name, symbol) = focus_label(content, &world.player, &run.id);
    let (rect, response) = row(ui, 44.0, &format!("Under way: {name}"), true);
    let total = run.ready.units().saturating_sub(run.started.units()).max(1);
    let left = days_left(world, run.ready);
    let p = ui.painter();
    let center = Pos2::new(rect.left() + 28.0, rect.center().y);
    ring(p, center, 16.0, 1.0 - left as f32 / total as f32, INFO);
    glyph(p, center, symbol, 16.0, PARCHMENT);
    let remaining = line(
        p,
        rect.right_center() - Vec2::new(12.0, 0.0),
        Align2::RIGHT_CENTER,
        &format!("{} left", span(left)),
        bold(14.5),
        INFO,
        140.0,
    );
    let room = remaining.left() - rect.left() - 66.0;
    line(
        p,
        Pos2::new(rect.left() + 54.0, rect.top() + 6.0),
        Align2::LEFT_TOP,
        "Current focus",
        body(12.0),
        MUTED,
        room,
    );
    line(
        p,
        Pos2::new(rect.left() + 54.0, rect.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        &name,
        bold(15.0),
        PARCHMENT,
        room,
    );
    response.clicked()
}
