//! War on the map: front lines along the real shared borders or landing coasts,
//! forces on either side, attacks, blockades and regional campaigns.
//! Presentation only; every position follows from the simulation's front progress.
use super::{canvas::Frame, field, *};
use crate::material;
use crate::{
    grand::{
        nation_color,
        theatre::{OURS, THEIRS, kind_icon},
    },
    reference_atlas::Atlas,
    theme,
};
use eframe::egui::{Align2, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use sim_core::{Content, CountryId, Front, FrontKind, FrontOrder, StrategyState, War, World};
use std::{collections::BTreeMap, collections::HashMap, sync::Arc};

/// Degrees between points of a drawn line.
const STEP: f32 = 0.45;
/// How deep a front can bend into a large country, in degrees.
const DEPTH: f32 = 3.4;

/// One stretch of border or coast, with unit normals pointing at the defender.
struct Stretch {
    points: Vec<[f32; 2]>,
    normals: Vec<[f32; 2]>,
    depth: f32,
}
/// Lines already traced from the atlas; they only depend on who meets whom.
#[derive(Clone, Default)]
pub(super) struct Cache {
    borders: Option<Arc<field::Borders>>,
    lines: BTreeMap<String, Arc<Vec<Stretch>>>,
}
/// Which camp of a front controls a province of its two principals: false for the
/// attackers, true for the defenders.
fn camp(state: &StrategyState, front: &Front, province: &str) -> Option<bool> {
    let held = state.theatre.ground.get(province).map(|h| h.by.0.as_str());
    let by = held.or_else(|| state.province_holder(province))?;
    front.sides.iter().position(|s| s.0 == by).map(|i| i == 1)
}
/// What the war layer needs to know about the rest of the map.
pub(super) struct Scene<'a> {
    pub frame: Frame,
    pub atlas: &'a Atlas,
    pub owners: &'a [u16],
    pub content: &'a Content,
    pub world: &'a World,
    pub state: &'a StrategyState,
    /// Capital of a government, as longitude and latitude.
    pub seats: &'a dyn Fn(&str) -> Option<[f32; 2]>,
    /// Shapes of the provinces, once they are ready.
    pub provinces: Option<&'static super::provinces::ProvinceMap>,
    /// Reduced motion: nothing marches or pulses.
    pub still: bool,
}
/// Boxes for the war-score badges and everything else that labels should avoid.
#[derive(Default)]
pub(super) struct Drawn {
    pub badges: BTreeMap<u64, Pos2>,
    pub taken: Vec<Rect>,
}

impl Cache {
    fn line(&mut self, scene: &Scene, kind: FrontKind, from: &str, to: &str) -> Arc<Vec<Stretch>> {
        let land = kind == FrontKind::Land;
        let key = format!("{land}:{from}:{to}");
        if let Some(line) = self.lines.get(&key) {
            return line.clone();
        }
        let borders = self
            .borders
            .get_or_insert_with(|| Arc::new(field::Borders::new(scene.atlas, 1)))
            .clone();
        let index = |code: &str| {
            scene
                .atlas
                .countries
                .iter()
                .position(|c| c.code == code)
                .map(|i| i as u16)
        };
        let traced = match (index(from), index(to)) {
            (Some(a), Some(b)) => trace(scene, &borders, a, b, land, (scene.seats)(from)),
            _ => vec![],
        };
        let line = Arc::new(traced);
        self.lines.insert(key, line.clone());
        line
    }
    /// The line along the provinces each side holds today. `None` while nothing is held
    /// that shows where it runs.
    fn held_line(&mut self, scene: &Scene, front: &Front) -> Option<Arc<Vec<Stretch>>> {
        let map = scene.provinces?;
        let theatre = &scene.state.theatre;
        let ground = theatre.ground.keys().fold(String::new(), |mut s, id| {
            s.push_str(id);
            s
        });
        let mark = format!("ground:{}:", front.id);
        let key = format!("{mark}{ground}");
        if !self.lines.contains_key(&key) {
            let pieces = map.divide(&|id| camp(scene.state, front, id));
            self.lines.retain(|k, _| !k.starts_with(&mark));
            self.lines
                .insert(key.clone(), Arc::new(along(scene, map, front, &pieces)));
        }
        self.lines.get(&key).filter(|l| !l.is_empty()).cloned()
    }
}
/// Stretches of front along province borders, longest first, facing the defenders.
fn along(
    scene: &Scene,
    map: &super::provinces::ProvinceMap,
    front: &Front,
    pieces: &[([f32; 2], [f32; 2])],
) -> Vec<Stretch> {
    let mut runs = chains(pieces);
    let least = (runs.first().map_or(0.0, |r| length(r)) * 0.08).max(0.5);
    runs.retain(|r| length(r) >= least);
    runs.truncate(8);
    let theirs = |p: [f32; 2]| {
        map.at([p[0], field::unmiller(p[1])])
            .and_then(|s| camp(scene.state, front, s.id))
    };
    runs.iter()
        .map(|run| {
            let points = resample(run);
            let mut normals = normals_of(&points);
            let n = points.len();
            let votes: i32 = (0..n)
                .step_by((n / 14).max(1))
                .map(|i| {
                    let probe =
                        |s: f32| match theirs([0, 1].map(|k| points[i][k] + normals[i][k] * s)) {
                            Some(true) => 1,
                            Some(false) => -1,
                            None => 0,
                        };
                    probe(0.4) - probe(-0.4)
                })
                .sum();
            if votes < 0 {
                normals.iter_mut().for_each(|v| *v = v.map(|x| -x));
            }
            Stretch {
                points,
                normals,
                depth: 0.0,
            }
        })
        .collect()
}
fn normals_of(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let n = points.len();
    (0..n)
        .map(|i| {
            let (p, q) = (points[i.saturating_sub(4)], points[(i + 4).min(n - 1)]);
            let size = gap(p, q).max(1e-4);
            [-(q[1] - p[1]) / size, (q[0] - p[0]) / size]
        })
        .collect()
}
/// Join loose border pieces into runs, longest first.
fn chains(pieces: &[([f32; 2], [f32; 2])]) -> Vec<Vec<[f32; 2]>> {
    let key = |p: [f32; 2]| p.map(f32::to_bits);
    let mut at: HashMap<[u32; 2], Vec<usize>> = HashMap::new();
    for (i, (a, b)) in pieces.iter().enumerate() {
        at.entry(key(*a)).or_default().push(i);
        at.entry(key(*b)).or_default().push(i);
    }
    let mut used = vec![false; pieces.len()];
    let mut runs = vec![];
    for start in 0..pieces.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut run = std::collections::VecDeque::from([pieces[start].0, pieces[start].1]);
        for forward in [true, false] {
            loop {
                let end = if forward {
                    *run.back().expect("run")
                } else {
                    *run.front().expect("run")
                };
                let Some(next) = at[&key(end)].iter().copied().find(|i| !used[*i]) else {
                    break;
                };
                used[next] = true;
                let (a, b) = pieces[next];
                let p = if key(a) == key(end) { b } else { a };
                if forward {
                    run.push_back(p);
                } else {
                    run.push_front(p);
                }
            }
        }
        runs.push(Vec::from(run));
    }
    runs.sort_by(|a, b| length(b).total_cmp(&length(a)));
    runs
}
fn length(run: &[[f32; 2]]) -> f32 {
    run.windows(2).map(|w| gap(w[0], w[1])).sum()
}
fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// Even spacing, then a light smoothing so the front reads as a line, not a coastline.
fn resample(run: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let count = ((length(run) / STEP) as usize).clamp(8, 160);
    let step = length(run) / count as f32;
    let mut out = vec![run[0]];
    let mut need = step;
    for w in run.windows(2) {
        let size = gap(w[0], w[1]);
        let mut along = need;
        while along <= size && size > 0.0 {
            let t = along / size;
            out.push([0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * t));
            along += step;
        }
        need = along - size;
    }
    for _ in 0..4 {
        let old = out.clone();
        for i in 1..out.len().saturating_sub(1) {
            for axis in 0..2 {
                out[i][axis] = (old[i - 1][axis] + old[i][axis] * 2.0 + old[i + 1][axis]) * 0.25;
            }
        }
    }
    out
}
fn trace(
    scene: &Scene,
    borders: &field::Borders,
    a: u16,
    d: u16,
    land: bool,
    seat: Option<[f32; 2]>,
) -> Vec<Stretch> {
    let owner = |i: u16| {
        if i == field::COAST {
            field::COAST
        } else {
            scene.owners[i as usize]
        }
    };
    let other = if land { a } else { field::COAST };
    let pieces: Vec<_> = borders
        .segments
        .iter()
        .filter(|s| {
            let pair = (owner(s.left), owner(s.right));
            pair == (d, other) || pair == (other, d)
        })
        .map(|s| (s.a, s.b))
        .collect();
    let mut runs = chains(&pieces);
    if land {
        let longest = runs.first().map_or(0.0, |r| length(r));
        runs.retain(|r| length(r) >= (longest * 0.25).max(0.8));
        runs.truncate(3);
    } else {
        runs = landing(runs, seat);
    }
    let country = &scene.atlas.countries[d as usize];
    let mesh = |m: &crate::reference_atlas::Mesh| {
        (m.bounds[2] - m.bounds[0]).min(m.bounds[3] - m.bounds[1])
    };
    let size = country.lods[0].iter().map(mesh).fold(0.0_f32, f32::max);
    let inside = |p: [f32; 2]| {
        let p = [p[0], field::unmiller(p[1])];
        scene.owners.iter().enumerate().any(|(i, o)| {
            *o == d
                && scene.atlas.countries[i].lods[0]
                    .iter()
                    .any(|m| m.contains(p))
        })
    };
    runs.iter()
        .filter(|r| r.len() >= 2)
        .map(|run| {
            let points = resample(run);
            let n = points.len();
            let mut normals = normals_of(&points);
            // Vote on which side the defender lies.
            let votes: i32 = (0..n)
                .step_by((n / 12).max(1))
                .map(|i| {
                    let probe = |s: f32| inside([0, 1].map(|k| points[i][k] + normals[i][k] * s));
                    i32::from(probe(0.5)) - i32::from(probe(-0.5))
                })
                .sum();
            if votes < 0 {
                normals.iter_mut().for_each(|v| *v = v.map(|x| -x));
            }
            Stretch {
                points,
                normals,
                depth: (size * 0.30).clamp(0.3, DEPTH),
            }
        })
        .collect()
}
/// The shore of the Caspian, which no ocean fleet can reach.
fn inland_sea(p: [f32; 2]) -> bool {
    (46.4..55.3).contains(&p[0]) && (36.2..47.4).contains(&field::unmiller(p[1]))
}
/// The piece of ocean coast nearest to where the attacker comes from.
fn landing(mut runs: Vec<Vec<[f32; 2]>>, seat: Option<[f32; 2]>) -> Vec<Vec<[f32; 2]>> {
    if !runs.iter().flatten().all(|p| inland_sea(*p)) {
        runs.retain(|r| !r.iter().any(|p| inland_sea(*p)));
    }
    let from = seat.map_or([0.0, 0.0], |s| [s[0], field::miller(s[1])]);
    let away = |p: [f32; 2]| {
        let dx = canvas::wrap_longitude(p[0] - from[0]);
        dx.hypot(p[1] - from[1])
    };
    let best = runs
        .iter()
        .take(6)
        .filter(|r| length(r) >= 1.0 || runs.len() == 1)
        .flat_map(|r| r.iter().enumerate().map(move |(i, p)| (away(*p), r, i)))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, run, near)) = best else {
        return vec![];
    };
    // A few degrees of shore on either side of the nearest point.
    let reach = (length(run) * 0.16).clamp(0.7, 4.5);
    let (mut lo, mut hi) = (near, near);
    let mut walked = 0.0;
    while lo > 0 && walked < reach {
        walked += gap(run[lo], run[lo - 1]);
        lo -= 1;
    }
    walked = 0.0;
    while hi + 1 < run.len() && walked < reach {
        walked += gap(run[hi], run[hi + 1]);
        hi += 1;
    }
    vec![run[lo..=hi].to_vec()]
}
/// Stable wobble so a front bulges unevenly, without any clock or generator.
fn wobble(front: u64, i: usize) -> f32 {
    let x = i as f32 * 0.31 + (front % 97) as f32;
    0.78 + 0.22 * (x.sin() * 0.6 + (x * 2.3).sin() * 0.4)
}
struct Ink<'a> {
    painter: &'a egui::Painter,
    time: f32,
}
impl Ink<'_> {
    fn line(&self, points: Vec<Pos2>, width: f32, color: Color32) {
        self.painter
            .add(Shape::line(points, Stroke::new(width, color)));
    }
    /// Dashes that travel towards the end of the line.
    fn marching(&self, points: &[Pos2], width: f32, color: Color32) {
        let offset = 16.0 - (self.time * 14.0) % 16.0;
        self.painter.extend(Shape::dashed_line_with_offset(
            points,
            Stroke::new(width, color),
            &[9.0],
            &[7.0],
            offset - 16.0,
        ));
    }
    fn arrow(&self, from: Pos2, to: Pos2, width: f32, color: Color32) {
        let along = (to - from).normalized();
        let side = Vec2::new(-along.y, along.x);
        let neck = to - along * width * 2.6;
        let body = |t: f32, w: f32| [from.lerp(neck, t) + side * w, from.lerp(neck, t) - side * w];
        let (tail, waist) = (body(0.0, width * 0.55), body(1.0, width * 0.62));
        let dark = Color32::from_black_alpha(130);
        for (shift, color) in [(Vec2::new(0.0, 2.0), dark), (Vec2::ZERO, color)] {
            self.painter.add(Shape::convex_polygon(
                [tail[0], waist[0], waist[1], tail[1]]
                    .map(|p| p + shift)
                    .to_vec(),
                color,
                Stroke::NONE,
            ));
            self.painter.add(Shape::convex_polygon(
                [to, neck + side * width * 1.9, neck - side * width * 1.9]
                    .map(|p| p + shift)
                    .to_vec(),
                color,
                Stroke::NONE,
            ));
        }
    }
    fn pulse(&self, at: Pos2, reach: f32, color: Color32) {
        for phase in [0.0, 0.5] {
            let t = (self.time * 0.55 + phase).fract();
            self.painter.circle_stroke(
                at,
                4.0 + reach * t,
                Stroke::new(2.0_f32, color.gamma_multiply(1.0 - t)),
            );
        }
    }
    fn icon(&self, at: Pos2, name: &str, size: f32, color: Color32) {
        self.painter.text(
            at,
            Align2::CENTER_CENTER,
            theme::icon(name),
            theme::icon_font(size),
            color,
        );
    }
    /// Counter for one formation, or for a whole side when zoomed out.
    fn counter(
        &self,
        ctx: &egui::Context,
        at: Pos2,
        code: &str,
        icon: Option<&str>,
        (strength, share): (i32, f32),
        color: Color32,
    ) -> Rect {
        let rect = Rect::from_center_size(at, Vec2::new(56.0, 26.0));
        let p = self.painter;
        p.rect_filled(
            rect.translate(Vec2::new(0.0, 3.0)),
            0.0,
            Color32::from_black_alpha(120),
        );
        // A struck plate: steel face, the side's colour on its left edge.
        material::slab(p, rect, material::PLATE.0, material::BODY.1);
        p.rect_filled(
            Rect::from_min_size(rect.min + Vec2::splat(1.0), Vec2::new(3.0, 24.0)),
            0.0,
            color,
        );
        let left = rect.left_center() + Vec2::new(16.0, -2.5);
        match icon {
            Some(name) => self.icon(left, name, 14.0, theme::PARCHMENT),
            None => theme::paint_flag(
                ctx,
                p,
                Rect::from_center_size(left, Vec2::new(17.0, 12.75)),
                code,
            ),
        }
        p.text(
            rect.right_center() - Vec2::new(6.0, 2.5),
            Align2::RIGHT_CENTER,
            strength,
            theme::bold(13.0),
            theme::PARCHMENT,
        );
        let track = Rect::from_min_max(
            Pos2::new(rect.left() + 6.0, rect.bottom() - 5.5),
            Pos2::new(rect.right() - 4.0, rect.bottom() - 2.5),
        );
        p.rect_filled(track, 0.0, theme::INK);
        let mut fill = track;
        fill.set_width(track.width() * share.clamp(0.0, 1.0));
        p.rect_filled(fill, 0.0, color);
        rect
    }
}

/// Draw every war, campaign and blockade. Returns where score badges belong.
pub(super) fn paint(
    painter: &egui::Painter,
    ctx: &egui::Context,
    cache: &mut Cache,
    scene: &Scene,
) -> Drawn {
    let ink = Ink {
        painter,
        time: if scene.still {
            0.0
        } else {
            (ctx.input(|i| i.time) % 3600.0) as f32
        },
    };
    let mut drawn = Drawn::default();
    for war in &scene.state.wars {
        for front in scene.state.theatre.fronts_of(war.id) {
            paint_front(&ink, ctx, cache, scene, war, front, &mut drawn);
        }
        paint_blockades(&ink, cache, scene, war);
    }
    paint_campaigns(&ink, ctx, scene, &mut drawn);
    let busy = !scene.state.theatre.fronts.is_empty() || !scene.state.theatre.campaigns.is_empty();
    if busy && !scene.still {
        ctx.request_repaint_after(std::time::Duration::from_millis(60));
    }
    drawn
}
/// Colours of attackers and defenders as the player should read them.
fn sides(scene: &Scene, war: &War) -> [Color32; 2] {
    match war.side(&scene.world.player) {
        Some(true) => [OURS, THEIRS],
        Some(false) => [THEIRS, OURS],
        None => [
            nation_color(scene.content, &war.attacker),
            nation_color(scene.content, &war.defender),
        ],
    }
}
fn anchor(scene: &Scene, code: &str) -> Option<Pos2> {
    let country = scene.atlas.countries.iter().find(|c| c.code == code)?;
    Some(scene.frame.project(country.anchor))
}
fn paint_front(
    ink: &Ink,
    ctx: &egui::Context,
    cache: &mut Cache,
    scene: &Scene,
    war: &War,
    front: &Front,
    drawn: &mut Drawn,
) {
    let colors = sides(scene, war);
    let orders = [0, 1].map(|side| scene.world.front_order(war, front, side));
    let recent = front
        .actions
        .last()
        .filter(|a| scene.world.day.units().saturating_sub(a.day.units()) <= 3);
    let mine = war.side(&scene.world.player).is_some();
    let clip = ink.painter.clip_rect().expand(80.0);
    if front.kind == FrontKind::Proxy {
        let Some(at) = anchor(scene, &front.place).filter(|p| clip.contains(*p)) else {
            return;
        };
        ink.pulse(at, 20.0, theme::WARN);
        progress_ring(ink, at, 15.0, (front.progress + 100) as f32 / 200.0, colors);
        ink.icon(at, "detective", 15.0, theme::PARCHMENT);
        drawn
            .taken
            .push(Rect::from_center_size(at, Vec2::splat(34.0)));
        return;
    }
    let [a, d] = &front.sides;
    let line = cache
        .held_line(scene, front)
        .unwrap_or_else(|| cache.line(scene, front.kind, &a.0, &d.0));
    let advance = front.progress as f32 / 100.0;
    let sea = front.kind == FrontKind::Landing;
    let mut badge = None;
    for (part, stretch) in line.iter().enumerate() {
        let n = stretch.points.len();
        let beside = stretch.points[n / 2][0];
        let bend = |i: usize| {
            // Ends stay pinned to the border; the middle gives way first.
            let t = i as f32 / (n - 1) as f32;
            let belly = (std::f32::consts::PI * t).sin().max(0.0).powf(0.55);
            let depth = if sea { advance.max(-0.25) } else { advance };
            depth * stretch.depth * belly * wobble(front.id, i)
        };
        let points: Vec<Pos2> = (0..n)
            .map(|i| {
                let shift = bend(i);
                scene.frame.place(
                    [0, 1].map(|k| stretch.points[i][k] + stretch.normals[i][k] * shift),
                    beside,
                )
            })
            .collect();
        if !points.iter().any(|p| clip.contains(*p)) {
            continue;
        }
        // Screen space points down, the map up.
        let toward = |i: usize| Vec2::new(stretch.normals[i][0], -stretch.normals[i][1]);
        let scale = scene.frame.scale;
        let weight = if mine { 1.0 } else { 0.7 };
        let base: Vec<Pos2> = stretch
            .points
            .iter()
            .map(|p| scene.frame.place(*p, beside))
            .collect();
        shade_gains(
            ink,
            &base,
            &points,
            if advance > 0.0 { colors[0] } else { colors[1] },
        );
        ink.line(points.clone(), 8.0 * weight, Color32::from_black_alpha(105));
        for (offset, color) in [(-1.9, colors[0]), (1.9, colors[1])] {
            let shifted = points
                .iter()
                .enumerate()
                .map(|(i, p)| *p + toward(i) * offset * weight)
                .collect();
            ink.line(shifted, 3.0 * weight, color);
        }
        // Teeth on the side that is pressing.
        for (side, dir) in [(0, 1.0), (1, -1.0)] {
            if !orders[side].pressing() {
                continue;
            }
            let every = ((24.0 / (STEP * scale)).ceil() as usize).max(1);
            for i in (every / 2..n).step_by(every) {
                let normal = toward(i) * dir;
                let along = Vec2::new(-normal.y, normal.x);
                let at = points[i] + normal * 2.6;
                ink.painter.add(Shape::convex_polygon(
                    vec![at + along * 4.6, at + normal * 7.0, at - along * 4.6],
                    colors[side],
                    Stroke::NONE,
                ));
            }
        }
        let long = points.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        for (side, dir) in [(0, 1.0), (1, -1.0)] {
            if orders[side] < FrontOrder::Push || long < 46.0 {
                continue;
            }
            let surge = 3.5 * (ink.time * 2.4 + part as f32).sin();
            let reach = (long * 0.11).clamp(15.0, 30.0);
            let spots: &[f32] = if long > 210.0 { &[0.3, 0.7] } else { &[0.38] };
            for spot in spots {
                let i = (n as f32 * spot) as usize;
                let normal = toward(i) * dir;
                let width = if orders[side] == FrontOrder::AllOut {
                    8.0
                } else {
                    5.6
                };
                ink.arrow(
                    points[i] - normal * (reach - surge),
                    points[i] + normal * (reach * 0.75 + surge),
                    width,
                    colors[side].gamma_multiply(0.92),
                );
            }
        }
        if part > 0 {
            continue;
        }
        if let Some(battle) = recent {
            let i = (battle.day.units() as usize * 7 + front.id as usize) % n;
            let won = usize::from(battle.change < 0);
            ink.pulse(points[i], 18.0, colors[won]);
            ink.icon(points[i], "fire", 14.0, theme::WARN);
        }
        let middle = n / 2;
        if sea && let Some(home) = (scene.seats)(&a.0) {
            lane(ink, scene, home, points[middle], beside, colors[0]);
        }
        counters(
            ink, ctx, scene, front, &points, &toward, long, colors, drawn,
        );
        badge = Some(points[middle]);
    }
    paint_axes(ink, scene, front, &line, orders, colors, mine, drawn);
    if front.primary
        && let Some(at) = badge
    {
        drawn.badges.insert(war.id, at);
    }
}
/// Where each army is trying to go: a broad arrow to the province it fights for, how much
/// of it is taken, and the objective beyond it.
#[allow(clippy::too_many_arguments)]
fn paint_axes(
    ink: &Ink,
    scene: &Scene,
    front: &Front,
    line: &[Stretch],
    orders: [FrontOrder; 2],
    colors: [Color32; 2],
    mine: bool,
    drawn: &mut Drawn,
) {
    let (Some(map), Some(axis)) = (scene.provinces, scene.state.theatre.axes.get(&front.id)) else {
        return;
    };
    let scale = scene.frame.scale;
    if scale < 6.0 {
        return;
    }
    let clip = ink.painter.clip_rect().expand(40.0);
    for side in [0, 1] {
        let Some(shape) = axis.target[side].as_deref().and_then(|id| map.shape(id)) else {
            continue;
        };
        // A side that only holds its ground has no arrow, unless it has begun to move.
        if !orders[side].pressing() && axis.ground[side] == 0 {
            continue;
        }
        let at = scene.frame.place(shape.anchor, shape.anchor[0]);
        let from = line
            .iter()
            .flat_map(|s| {
                let beside = s.points[s.points.len() / 2][0];
                s.points.iter().map(move |p| scene.frame.place(*p, beside))
            })
            .min_by(|a, b| a.distance_sq(at).total_cmp(&b.distance_sq(at)));
        if !clip.contains(at) {
            continue;
        }
        let color = colors[side];
        let ring = if mine { 13.0 } else { 10.0 };
        if let Some(from) = from {
            let way = at - from;
            let along = way.normalized();
            // Start behind our own line, stop short of the counter over the province.
            let tail = from - along * 26.0;
            let tip = at - along * (ring + 5.0);
            if way.length() > ring + 12.0 {
                ink.arrow(
                    tail,
                    tip,
                    if mine { 9.0 } else { 6.0 },
                    color.gamma_multiply(0.62),
                );
            }
        }
        progress_ring(
            ink,
            at,
            ring,
            axis.ground[side] as f32 / 1000.0,
            [color, theme::MUTED],
        );
        ink.painter.text(
            at,
            Align2::CENTER_CENTER,
            axis.ground[side] / 10,
            theme::bold(ring * 0.95),
            theme::PARCHMENT,
        );
        drawn
            .taken
            .push(Rect::from_center_size(at, Vec2::splat(ring * 2.0 + 4.0)));
        let beyond = axis.wish[side]
            .as_deref()
            .filter(|w| axis.target[side].as_deref() != Some(*w) && mine)
            .and_then(|id| map.shape(id));
        if let Some(goal) = beyond {
            let end = scene.frame.place(goal.anchor, goal.anchor[0]);
            ink.marching(&[at, end], 2.2, color);
            ink.painter.circle_filled(end, 10.0, theme::INK);
            ink.painter
                .circle_stroke(end, 10.0, Stroke::new(1.5_f32, color));
            ink.icon(end, "star", 12.0, theme::BRASS_BRIGHT);
        }
    }
}
/// Ground taken since the war began, between the old border and the new front.
fn shade_gains(ink: &Ink, base: &[Pos2], front: &[Pos2], color: Color32) {
    let mut mesh = egui::Mesh::default();
    let (near, far) = (color.gamma_multiply(0.18), color.gamma_multiply(0.46));
    for (b, f) in base.iter().zip(front) {
        mesh.colored_vertex(*b, near);
        mesh.colored_vertex(*f, far);
    }
    for i in 0..base.len().saturating_sub(1) as u32 {
        let k = i * 2;
        mesh.add_triangle(k, k + 1, k + 2);
        mesh.add_triangle(k + 1, k + 3, k + 2);
    }
    ink.painter.add(Shape::mesh(mesh));
}
#[allow(clippy::too_many_arguments)]
fn counters(
    ink: &Ink,
    ctx: &egui::Context,
    scene: &Scene,
    front: &Front,
    points: &[Pos2],
    toward: &dyn Fn(usize) -> Vec2,
    long: f32,
    colors: [Color32; 2],
    drawn: &mut Drawn,
) {
    if long < 34.0 {
        return;
    }
    let n = points.len();
    for (side, dir) in [(0, -1.0), (1, 1.0)] {
        let id = &front.sides[side];
        let Some(command) = scene.state.theatre.commands.get(id) else {
            continue;
        };
        let strengths = scene.world.formation_strengths(id);
        let posted: Vec<_> = command
            .formations
            .iter()
            .zip(strengths)
            .filter(|(f, s)| f.post == Some(front.id) && *s > 0)
            // Ships support a land front from afar; their marker belongs on a coast.
            .filter(|(f, _)| {
                front.kind == FrontKind::Landing || f.kind.branch() != sim_core::Branch::Navy
            })
            .collect();
        if posted.is_empty() {
            continue;
        }
        let detailed = long > 190.0;
        let mut place = |t: f32, icon: Option<&str>, strength: i32, share: f32| {
            let i = ((n - 1) as f32 * t) as usize;
            let normal = toward(i) * dir;
            // Clear the box whatever way the line runs.
            let clear = 20.0 + 14.0 * normal.x.abs();
            let rect = ink.counter(
                ctx,
                points[i] + normal * clear,
                &id.0,
                icon,
                (strength, share),
                colors[side],
            );
            drawn.taken.push(rect);
        };
        let organised = |f: &sim_core::Formation| f.organisation as f32 / 100.0;
        if detailed {
            let shown = posted.len().min((long / 95.0) as usize).clamp(1, 4);
            for (k, (f, strength)) in posted.iter().take(shown).enumerate() {
                let t = (k as f32 + 0.5) / shown as f32;
                place(t, Some(kind_icon(f.kind)), *strength, organised(f));
            }
        } else {
            let total: i32 = posted.iter().map(|(_, s)| s).sum();
            let sum: f32 = posted.iter().map(|(f, s)| organised(f) * *s as f32).sum();
            place(0.5, None, total, sum / total.max(1) as f32);
        }
    }
}
/// Convoys from the attacker's capital to the beachhead.
fn lane(ink: &Ink, scene: &Scene, home: [f32; 2], beach: Pos2, beside: f32, color: Color32) {
    let start = scene
        .frame
        .place([home[0], field::miller(home[1])], home[0]);
    // Take the short way round the globe, ending at the beach that is on screen.
    let dx = canvas::wrap_longitude(home[0] - beside) * scene.frame.scale;
    let anchor = scene.frame.place([beside, 0.0], beside).x;
    let start = Pos2::new(anchor + dx, start.y);
    let lift = (start.distance(beach) * 0.18).clamp(10.0, 130.0);
    let top = start.lerp(beach, 0.5) - Vec2::new(0.0, lift * 2.0);
    let points: Vec<Pos2> = (0..=48)
        .map(|i| {
            let t = i as f32 / 48.0;
            start.lerp(top, t).lerp(top.lerp(beach, t), t)
        })
        .collect();
    ink.line(points.clone(), 4.2, Color32::from_black_alpha(95));
    ink.marching(&points, 2.0, color);
    let ship = points[((ink.time * 0.05).fract() * 48.0) as usize];
    ink.painter.circle_filled(ship, 8.5, theme::INK);
    ink.icon(ship, "boat", 11.0, color);
}
fn paint_blockades(ink: &Ink, cache: &mut Cache, scene: &Scene, war: &War) {
    let Some(room) = scene.state.theatre.rooms.get(&war.id) else {
        return;
    };
    let colors = sides(scene, war);
    for (side, from, to) in [
        (0, &war.attacker, &war.defender),
        (1, &war.defender, &war.attacker),
    ] {
        if !room.blockade[side] {
            continue;
        }
        for stretch in cache.line(scene, FrontKind::Landing, &from.0, &to.0).iter() {
            let n = stretch.points.len();
            let beside = stretch.points[n / 2][0];
            let cordon: Vec<Pos2> = (0..n)
                .map(|i| {
                    scene.frame.place(
                        [0, 1].map(|k| stretch.points[i][k] - stretch.normals[i][k] * 1.3),
                        beside,
                    )
                })
                .collect();
            ink.marching(&cordon, 2.4, colors[side]);
            let size = cordon[0].distance(cordon[n - 1]);
            if size < 40.0 {
                continue;
            }
            for t in [0.2, 0.8] {
                let at = cordon[((n - 1) as f32 * t) as usize];
                ink.painter.circle_filled(at, 9.0, theme::INK);
                ink.painter
                    .circle_stroke(at, 9.0, Stroke::new(1.3_f32, colors[side]));
                ink.icon(at, "anchor", 11.0, colors[side]);
            }
        }
    }
}
fn progress_ring(ink: &Ink, at: Pos2, radius: f32, share: f32, colors: [Color32; 2]) {
    ink.painter
        .circle_filled(at, radius, theme::INK.gamma_multiply(0.92));
    let arc = |from: f32, to: f32, color: Color32| {
        let points = (0..=24)
            .map(|i| {
                let t = from + (to - from) * i as f32 / 24.0;
                let a = std::f32::consts::TAU * (t - 0.25);
                at + radius * Vec2::new(a.cos(), a.sin())
            })
            .collect();
        ink.line(points, 3.0, color);
    };
    let share = share.clamp(0.0, 1.0);
    arc(share, 1.0, colors[1]);
    arc(0.0, share, colors[0]);
}
fn paint_campaigns(ink: &Ink, ctx: &egui::Context, scene: &Scene, drawn: &mut Drawn) {
    for c in &scene.state.theatre.campaigns {
        let Some(at) = anchor(scene, &c.target) else {
            continue;
        };
        let own = c.actor == scene.world.player;
        let color = if own {
            OURS
        } else {
            nation_color(scene.content, &c.actor)
        };
        if let Some(home) = (scene.seats)(&c.actor.0) {
            let country = scene.atlas.countries.iter().find(|x| x.code == c.target);
            let beside = country.map_or(0.0, |x| x.anchor[0]);
            lane(ink, scene, home, at, beside, color);
        }
        ink.pulse(at, 22.0, color);
        progress_ring(
            ink,
            at,
            17.0,
            c.progress as f32 / 100.0,
            [color, theme::MUTED],
        );
        theme::paint_flag(
            ctx,
            ink.painter,
            Rect::from_center_size(at, Vec2::new(19.0, 14.25)),
            &c.actor.0,
        );
        drawn
            .taken
            .push(Rect::from_center_size(at, Vec2::splat(38.0)));
    }
    // Trouble in occupied states is worth seeing before it becomes a rising.
    for (code, h) in &scene.state.theatre.holdings {
        if h.resistance >= 55
            && let Some(at) = anchor(scene, code)
        {
            ink.painter.circle_filled(at, 9.5, theme::INK);
            ink.icon(at, "fist", 12.0, theme::BAD);
            drawn
                .taken
                .push(Rect::from_center_size(at, Vec2::splat(20.0)));
        }
    }
}
/// Fill and stripe for a held state: full colour once annexed, stripes until then.
pub(super) fn holder(state: &StrategyState, code: &str) -> Option<(CountryId, bool)> {
    let h = state.theatre.holdings.get(code)?;
    Some((h.owner.clone(), h.annexed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landings_happen_on_an_ocean_coast() {
        let (atlas, _, _) = Atlas::load().unwrap();
        let borders = field::Borders::new(&atlas, 1);
        let owners = field::owners(&atlas, None);
        let iran = atlas
            .countries
            .iter()
            .position(|c| c.code == "IRN")
            .unwrap() as u16;
        let pieces: Vec<_> = borders
            .segments
            .iter()
            .filter(|s| s.right == field::COAST && owners[s.left as usize] == iran)
            .map(|s| (s.a, s.b))
            .collect();
        // The Caspian is nearer to London than the Gulf, but no fleet can sail there.
        for from in [[-0.1, 51.5], [77.2, 28.6], [116.4, 39.9]] {
            let runs = landing(chains(&pieces), Some(from));
            assert!(!runs[0].is_empty());
            assert!(runs[0].iter().all(|p| field::unmiller(p[1]) < 31.0));
        }
    }
}
