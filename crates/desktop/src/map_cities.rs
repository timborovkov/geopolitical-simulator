//! Named cities on the map: which ones are in view, how large each may stand, their
//! models, names and what the pointer means. The models themselves are painted once in
//! the background by [`art`]; a frame only places finished pictures.
use super::{
    canvas::{Frame, wrap_longitude},
    field, *,
};
use crate::{grand, theme};
use art::{Plan, Style, Works, extent};
use eframe::egui::{Mesh, RichText, Shape, TextureHandle, Ui};
use sim_core::{
    CityKind, CityLook, CityRank, CityView, Good, StrategyState, city_groups, province_profile,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, OnceLock},
};

#[path = "map_city_art.rs"]
mod art;

/// Points a house plot takes for every point a degree takes.
const PLOT: f32 = 0.031;
/// Scale, in points per degree, at which the models of each rank begin to rise.
fn threshold(rank: CityRank) -> f32 {
    match rank {
        CityRank::Metropolis => 21.0,
        CityRank::City => 28.0,
        CityRank::Town => 36.0,
        CityRank::Village => 44.0,
    }
}
/// Kilometres within which a city lies on the coast.
const NEAR: i32 = 12;
/// Pictures kept in memory, and painters at work at once.
const KEPT: usize = 110;
const PAINTERS: usize = 2;

/// Fixed facts about one hub: where it stands and which atlas dot it replaces.
struct Site {
    province: &'static str,
    kind: CityKind,
    /// Longitude and Miller latitude.
    at: [f32; 2],
    /// Points per kilometre for every point per degree.
    stretch: f32,
    atlas: Option<&'static str>,
    people: i32,
    /// This hub is a district of a larger one and is drawn as part of it.
    part: bool,
}
fn sites() -> &'static [Site] {
    static SITES: OnceLock<Vec<Site>> = OnceLock::new();
    SITES.get_or_init(|| {
        let mut out = vec![];
        for g in city_groups() {
            for h in &g.hubs {
                let [x, y] = h.at.map(|v| v as f32 / 1000.0);
                let near = |o: &sim_core::CityProfile| {
                    let d = (o.at[0] - h.at[0]).abs().max((o.at[1] - h.at[1]).abs());
                    o.kind != h.kind && d < 130 && (o.people, h.kind) > (h.people, o.kind)
                };
                out.push(Site {
                    province: &g.province,
                    kind: h.kind,
                    at: [x, field::miller(y)],
                    stretch: 1.0 / (111.2 * y.to_radians().cos().max(0.2)),
                    atlas: h.source.strip_prefix("ne:"),
                    people: h.people,
                    part: g.hubs.iter().any(near),
                });
            }
        }
        // Large cities get their room first.
        out.sort_by_key(|s| (-s.people, s.province, s.kind));
        out
    })
}
type Key = (&'static str, CityKind);

#[derive(Clone)]
struct Slot {
    plan: Plan,
    levels: Vec<TextureHandle>,
    half: f32,
    up: f32,
    down: f32,
    /// Second at which it first appeared.
    born: f64,
    used: u64,
}
#[derive(Default)]
struct Desk {
    done: Vec<(Key, Plan, art::Picture)>,
    busy: BTreeSet<Key>,
}
#[derive(Clone, Default)]
pub struct Cache {
    /// Day and number of orders the views were made for.
    stamp: (u32, usize),
    views: BTreeMap<&'static str, Arc<Vec<CityView>>>,
    slots: BTreeMap<Key, Slot>,
    desk: Arc<Mutex<Desk>>,
    frame: u64,
}
/// One city on screen this frame.
pub struct Shown {
    pub view: CityView,
    /// Ground the model covers, for the pointer and for other labels.
    pub body: Rect,
    middle: Pos2,
    /// How far it has faded in.
    alpha: f32,
    model: bool,
    pub label: Rect,
}
impl Shown {
    pub fn hit(&self, p: Pos2) -> bool {
        let d = (p - self.body.center()) / (self.body.size() * 0.5).max(Vec2::splat(7.0));
        d.length_sq() < 1.0 || self.label.contains(p)
    }
}

fn style(look: CityLook) -> Style {
    match look {
        CityLook::Europe => Style::Europe,
        CityLook::NorthAmerica => Style::NorthAmerica,
        CityLook::LatinAmerica => Style::LatinAmerica,
        CityLook::Africa => Style::Africa,
        CityLook::MiddleEast => Style::MiddleEast,
        CityLook::SouthAsia => Style::SouthAsia,
        CityLook::SoutheastAsia => Style::SoutheastAsia,
        CityLook::EastAsia => Style::EastAsia,
        CityLook::Eurasia => Style::Eurasia,
        CityLook::Oceania => Style::Oceania,
    }
}
fn seed(key: Key) -> u64 {
    let text = key.0.bytes().chain(key.1.key().bytes());
    text.fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}
/// The picture a city deserves today. Small changes give the same plan.
fn plan(v: &CityView, harbour: Option<&CityView>) -> Plan {
    let kind = v.kind();
    let level = |goods: &[Good]| {
        let these = v.industry.iter().filter(|(g, _)| goods.contains(g));
        let sum: i32 = these.map(|(_, n)| n).sum();
        match sum {
            0 => 0,
            1..=2 => 1,
            3..=5 => 2,
            _ => 3,
        }
    };
    let works = Works {
        halls: level(&[
            Good::Machinery,
            Good::Vehicles,
            Good::Electronics,
            Good::Consumer,
            Good::Arms,
            Good::Pharma,
        ])
        .min(if kind == CityKind::Works { 3 } else { 2 })
        .max(i32::from(kind == CityKind::Works)),
        tanks: level(&[Good::Oil, Good::Gas, Good::Chemicals]),
        mines: level(&[Good::Coal, Good::Metals]),
        silos: level(&[Good::Grain]),
        furnaces: level(&[Good::Steel]),
        power: if kind == CityKind::Works {
            (v.infrastructure / 30).min(3)
        } else {
            0
        },
    };
    let port = harbour.unwrap_or(v);
    let docks = if port.kind() == CityKind::Port {
        (2 + port.port).min(4)
    } else {
        i32::from(kind == CityKind::Main && v.profile.shore <= NEAR && v.profile.sea.is_some())
    };
    let seed = seed((v.province, kind));
    let harbour = port.kind() == CityKind::Port;
    let coast = port
        .profile
        .sea
        .filter(|_| harbour || port.profile.shore <= NEAR);
    Plan {
        seed,
        style: style(v.look),
        size: (extent(v.people) * 2.0).round() as i32 * 5,
        ruin: (v.ruin + 5) / 10,
        capital: v.capital,
        // A river port has its basin on a side of its own.
        water: coast.or(harbour.then_some((seed % 360) as i32)),
        docks,
        works,
        sites: v.building.len().min(3) as i32,
    }
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Cache {
    fn views(
        &mut self,
        content: &Content,
        world: &World,
        province: &'static str,
    ) -> Arc<Vec<CityView>> {
        let stamp = (world.day.units(), world.journal.len());
        if self.stamp != stamp {
            self.stamp = stamp;
            self.views.clear();
        }
        self.views
            .entry(province)
            .or_insert_with(|| Arc::new(world.city_views(content, province)))
            .clone()
    }
    /// Takes finished pictures from the painters.
    fn collect(&mut self, ctx: &egui::Context, now: f64) {
        let done = {
            let Ok(mut desk) = self.desk.lock() else {
                return;
            };
            // Two uploads a frame at most.
            let n = desk.done.len().min(2);
            let rest = desk.done.split_off(n);
            let done = std::mem::replace(&mut desk.done, rest);
            for (key, ..) in &done {
                desk.busy.remove(key);
            }
            if !desk.done.is_empty() {
                ctx.request_repaint();
            }
            done
        };
        for (key, plan, picture) in done {
            let levels = picture
                .levels
                .iter()
                .map(|(w, h, bytes)| {
                    ctx.load_texture(
                        format!("city-{}-{}-{w}", key.0, key.1.key()),
                        egui::ColorImage::from_rgba_premultiplied([*w, *h], bytes),
                        egui::TextureOptions::LINEAR,
                    )
                })
                .collect();
            let born = self.slots.get(&key).map_or(now, |s| s.born);
            self.slots.insert(
                key,
                Slot {
                    plan,
                    levels,
                    half: picture.half,
                    up: picture.up,
                    down: picture.down,
                    born,
                    used: self.frame,
                },
            );
        }
        if self.slots.len() > KEPT {
            let mut ages: Vec<(u64, Key)> = self.slots.iter().map(|(k, s)| (s.used, *k)).collect();
            ages.sort();
            for (used, key) in ages.into_iter().take(self.slots.len() - KEPT) {
                if used + 2 < self.frame {
                    self.slots.remove(&key);
                }
            }
        }
    }
    fn order(&self, ctx: &egui::Context, key: Key, plan: Plan) {
        let Ok(mut desk) = self.desk.lock() else {
            return;
        };
        if desk.busy.len() >= PAINTERS || !desk.busy.insert(key) {
            return;
        }
        let (desk, ctx) = (self.desk.clone(), ctx.clone());
        std::thread::spawn(move || {
            let picture = art::paint(&plan);
            if let Ok(mut desk) = desk.lock() {
                desk.done.push((key, plan, picture));
            }
            ctx.request_repaint();
        });
    }
    /// Places every city in view and paints the models. Names follow in [`labels`].
    pub(super) fn paint(
        &mut self,
        ui: &Ui,
        painter: &egui::Painter,
        frame: &Frame,
        content: &Content,
        world: &World,
        still: bool,
    ) -> Vec<Shown> {
        let mut out: Vec<Shown> = vec![];
        if frame.scale < threshold(CityRank::Metropolis) {
            return out;
        }
        let ctx = ui.ctx();
        let now = ui.input(|i| i.time);
        self.frame += 1;
        self.collect(ctx, now);
        let mut placed: Vec<(Pos2, f32)> = vec![];
        let mut meshes: Vec<(f32, Mesh)> = vec![];
        let half = frame.rect.size() * 0.5 / frame.scale + Vec2::splat(1.6);
        for site in sites().iter().filter(|s| !s.part) {
            let dx = wrap_longitude(site.at[0] - frame.center[0]).abs();
            if dx > half.x || (site.at[1] - frame.center[1]).abs() > half.y {
                continue;
            }
            let views = self.views(content, world, site.province);
            let Some(view) = views.iter().find(|v| v.kind() == site.kind) else {
                continue;
            };
            let grown = (frame.scale - threshold(view.rank)) / 9.0;
            if grown <= 0.0 {
                continue;
            }
            let p = frame.place(site.at, site.at[0]);
            let harbour = (view.kind() != CityKind::Port)
                .then(|| {
                    let port = views.iter().find(|v| v.kind() == CityKind::Port)?;
                    let mut all = sites().iter();
                    all.any(|s| s.part && s.province == site.province && s.kind == CityKind::Port)
                        .then_some(port)
                })
                .flatten();
            let plan = plan(view, harbour);
            let size = plan.size as f32 / 10.0;
            let mut unit = (frame.scale * PLOT).min(4.2);
            // Neighbours share the ground: the smaller one gives way.
            for (q, r) in &placed {
                let d = Vec2::new(p.x - q.x, (p.y - q.y) / 0.66).length();
                unit = unit.min((d - r * 0.86) / (size * 0.95));
            }
            let fits = unit >= frame.scale * PLOT * 0.42 && unit > 0.5;
            let key = (site.province, site.kind);
            let mut shown = Shown {
                view: view.clone(),
                body: Rect::from_center_size(p, Vec2::splat(6.0)),
                middle: p,
                alpha: smooth(grown),
                model: false,
                label: Rect::NOTHING,
            };
            if !fits {
                out.push(shown);
                continue;
            }
            // Models rise a little as they appear.
            let unit = unit * (0.82 + 0.18 * smooth(grown));
            let radius = size * unit;
            placed.push((p, radius));
            // The quay belongs at the water, not in the middle of the bay.
            let mut middle = p;
            if let Some(bearing) = plan.water {
                let port = harbour.unwrap_or(view);
                let km = if port.profile.sea.is_some() && port.profile.shore <= 2 * NEAR {
                    port.profile.shore as f32
                } else {
                    0.0
                };
                let a = (bearing as f32).to_radians();
                let back = (km * site.stretch * frame.scale - radius * 0.56)
                    .clamp(-radius * 0.56, radius * 0.35);
                middle += Vec2::new(a.sin(), -a.cos() * 0.64) * back;
            }
            shown.middle = middle;
            shown.body = Rect::from_center_size(
                middle - Vec2::new(0.0, radius * 0.06),
                Vec2::new(radius * 1.9, radius * 1.3),
            );
            let wrong = self.slots.get(&key).is_none_or(|s| s.plan != plan);
            if wrong && frame.rect.expand(40.0).intersects(shown.body) {
                self.order(ctx, key, plan);
            }
            if let Some(slot) = self.slots.get_mut(&key) {
                slot.used = self.frame;
                let age = ((now - slot.born) / 0.35) as f32;
                let fresh = if still { 1.0 } else { smooth(age) };
                if fresh < 1.0 {
                    ctx.request_repaint();
                }
                shown.alpha = smooth(grown) * fresh;
                shown.model = shown.alpha > 0.0;
                let place = Rect::from_min_max(
                    middle - Vec2::new(slot.half, slot.up) * unit,
                    middle + Vec2::new(slot.half, slot.down) * unit,
                );
                let need = place.width() * ctx.pixels_per_point() * 0.9;
                let texture = slot
                    .levels
                    .iter()
                    .rev()
                    .find(|t| t.size()[0] as f32 >= need)
                    .unwrap_or(&slot.levels[0]);
                let mut mesh = Mesh::with_texture(texture.id());
                mesh.add_rect_with_uv(
                    place,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_white_alpha((shown.alpha * 255.0) as u8),
                );
                meshes.push((middle.y, mesh));
            }
            out.push(shown);
        }
        // What lies further south stands in front.
        meshes.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, mesh) in meshes {
            painter.add(Shape::mesh(mesh));
        }
        out
    }
}
/// Atlas dots these cities replace.
pub fn replaced(shown: &[Shown]) -> BTreeSet<&'static str> {
    let mut out = BTreeSet::new();
    for s in shown.iter().filter(|s| s.model && s.alpha >= 0.5) {
        for site in sites().iter().filter(|x| x.province == s.view.province) {
            if site.kind == s.view.kind() || site.part {
                out.extend(site.atlas);
            }
        }
    }
    out
}
/// Atlas dots whose city now has another name.
pub fn renamed(state: &StrategyState) -> BTreeMap<&'static str, &str> {
    let mut out = BTreeMap::new();
    for (province, row) in &state.cities.changed {
        for (kind, change) in row {
            let profile = sim_core::city_profile(province, *kind);
            if let (Some(name), Some(p)) = (&change.name, profile)
                && let Some(id) = p.source.strip_prefix("ne:")
            {
                out.insert(id, name.as_str());
            }
        }
    }
    out
}
/// Names under the models, largest city first, and small marks where no model fits.
pub fn labels(painter: &egui::Painter, clip: Rect, shown: &mut [Shown], occupied: &mut Vec<Rect>) {
    // Names keep off the houses of every city, not only of their own.
    occupied.extend(
        shown
            .iter()
            .filter(|s| s.model && s.alpha >= 0.5)
            .map(|s| s.body.shrink2(s.body.size() * 0.14)),
    );
    for s in shown.iter_mut() {
        let atlas = s.view.profile.source.starts_with("ne:");
        if s.alpha < 0.5 || (!s.model && atlas) || !clip.contains(s.middle) {
            continue;
        }
        let great = s.view.rank >= CityRank::Metropolis || s.view.capital;
        let color = if s.view.capital {
            theme::BRASS_BRIGHT
        } else {
            theme::PARCHMENT
        }
        .gamma_multiply(s.alpha);
        let size = if great { 13.5 } else { 12.0 };
        let galley = painter.layout_no_wrap(s.view.name.clone(), theme::place(size, great), color);
        let size = galley.size();
        let (body, gap) = (s.body, 1.0);
        let at = [
            Pos2::new(body.center().x - size.x * 0.5, body.bottom() + gap - 3.0),
            Pos2::new(
                body.center().x - size.x * 0.5,
                body.top() - size.y - gap - 4.0,
            ),
            Pos2::new(body.right() + 3.0, body.center().y - size.y * 0.5),
            Pos2::new(body.left() - size.x - 3.0, body.center().y - size.y * 0.5),
        ];
        let room = at
            .map(|p| Rect::from_min_size(p, size))
            .into_iter()
            .find(|r| {
                clip.contains_rect(*r) && !occupied.iter().any(|o| o.intersects(r.shrink(1.0)))
            });
        let dark = theme::INK;
        if !s.model {
            if room.is_none() {
                continue;
            }
            painter.circle_filled(s.middle, 3.0, dark.gamma_multiply(0.8 * s.alpha));
            painter.circle_filled(s.middle, 1.9, color);
        }
        let Some(r) = room else { continue };
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.8, 1.2)] {
            painter.galley_with_override_text_color(
                r.min + Vec2::new(dx, dy),
                galley.clone(),
                dark.gamma_multiply(0.5 * s.alpha),
            );
        }
        painter.galley(r.min, galley, color);
        occupied.push(r);
        s.label = r;
    }
}
/// The city under the pointer, if any.
pub fn under(shown: &[Shown], p: Pos2) -> Option<&Shown> {
    shown
        .iter()
        .filter(|s| (s.model && s.alpha >= 0.5 || s.label.is_positive()) && s.hit(p))
        .min_by(|a, b| {
            let d = |s: &Shown| s.middle.distance_sq(p);
            d(a).total_cmp(&d(b))
        })
}
/// What a city is and does, for the tooltip on the map.
pub fn explain(ui: &mut Ui, v: &CityView) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(theme::icon_text(grand::cities::icon(v), 15.0, theme::BRASS));
        ui.label(
            RichText::new(&v.name)
                .font(theme::bold(15.0))
                .color(theme::PARCHMENT),
        );
    });
    for (name, text, color) in grand::cities::facts(v) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(theme::icon_text(name, 14.0, theme::BRASS));
            ui.label(RichText::new(text).font(theme::body(13.5)).color(color));
        });
    }
    if province_profile(v.province).is_some() {
        ui.label(
            RichText::new("Click to open the province")
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
    }
}

#[cfg(test)]
#[path = "map_cities_tests.rs"]
mod tests;
