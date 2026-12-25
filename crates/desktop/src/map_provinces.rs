//! Province shapes: reference divisions merged into the provinces of the game, with
//! inner lines removed. Everything heavy happens once, off the drawing thread.
use super::{canvas::Frame, field, labels};
use crate::{administrative::AdministrativeAtlas, theme};
use eframe::egui::{self, Color32, Mesh, Pos2, Rect, Shape, Vec2};
use sim_core::{ProvinceProfile, World, added_powers, province_profiles, world_powers};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

type Point = [f32; 2];
type Key = (u32, u32);
type Edges = HashMap<(Key, Key), u8>;
/// Points of tolerance, in degrees, from the closest view to the widest.
const DETAIL: [f32; 3] = [0.006, 0.03, 0.12];

/// One province at one level of detail, in longitude and Miller degrees.
#[derive(Clone, Default)]
struct Shaped {
    /// Closed rings, outer and inner alike.
    rings: Vec<Vec<Point>>,
    points: Vec<Point>,
    triangles: Vec<u32>,
}
pub(super) struct Shapes {
    pub id: &'static str,
    pub country: &'static str,
    pub name: &'static str,
    details: [Shaped; 3],
    /// Longitude and Miller degrees.
    pub bounds: Rect,
    /// Best place for a name, and the free width around it in degrees.
    pub anchor: Point,
    pub width: f32,
}
struct Border {
    country: &'static str,
    /// Between two provinces, or the edge of the country.
    inner: bool,
    sides: [u16; 2],
    lines: [Vec<Point>; 3],
    bounds: Rect,
}
pub(crate) struct ProvinceMap {
    pub(super) shapes: Vec<Shapes>,
    borders: Vec<Border>,
    /// Typical size of a province in degrees, by country.
    sizes: BTreeMap<&'static str, f32>,
}

fn key(p: Point) -> Key {
    (p[0].to_bits(), p[1].to_bits())
}
fn point(k: Key) -> Point {
    [f32::from_bits(k.0), f32::from_bits(k.1)]
}
fn area(ring: &[Point]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            f64::from(a[0]) * f64::from(b[1]) - f64::from(b[0]) * f64::from(a[1])
        })
        .sum::<f64>()
        * 0.5
}
fn bounds(points: &[Point]) -> Rect {
    let mut out = Rect::NOTHING;
    for p in points {
        out.extend_with(Pos2::new(p[0], p[1]));
    }
    out
}
/// Drop points closer than `tolerance` to the line through their neighbours. The ends
/// stay, and the result is the same from either end.
fn simplify(line: &[Point], tolerance: f32) -> Vec<Point> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let mut keep = vec![false; line.len()];
    keep[0] = true;
    keep[line.len() - 1] = true;
    let mut stack = vec![(0, line.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let mut worst = (tolerance, usize::MAX);
        for i in a + 1..b {
            let at = |i: usize| Pos2::new(line[i][0], line[i][1]);
            let gap = super::disputed::to_segment(at(i), at(a), at(b));
            if gap > worst.0 {
                worst = (gap, i);
            }
        }
        if worst.1 != usize::MAX {
            keep[worst.1] = true;
            stack.push((a, worst.1));
            stack.push((worst.1, b));
        }
    }
    line.iter()
        .zip(keep)
        .filter(|(_, k)| *k)
        .map(|(p, _)| *p)
        .collect()
}
/// Rings from directed edges that no longer meet an opposite.
/// Slivers in the source can use one edge twice, and then it counts twice.
fn chain(edges: &Edges) -> Vec<Vec<Key>> {
    let mut next: BTreeMap<Key, Vec<Key>> = BTreeMap::new();
    for ((a, b), times) in edges {
        for _ in 0..*times {
            next.entry(*a).or_default().push(*b);
        }
    }
    for ends in next.values_mut() {
        ends.sort_unstable();
    }
    let starts: Vec<Key> = next.keys().copied().collect();
    let mut out = vec![];
    for start in starts {
        while next.get(&start).is_some_and(|v| !v.is_empty()) {
            let mut ring = vec![start];
            let mut at = start;
            while let Some(to) = next.get_mut(&at).and_then(Vec::pop) {
                if to == start {
                    at = start;
                    break;
                }
                ring.push(to);
                at = to;
            }
            debug_assert!(at == start, "a province outline does not close");
            if ring.len() >= 3 {
                out.push(ring);
            }
        }
    }
    out
}
impl Shaped {
    fn fill(rings: Vec<Vec<Point>>) -> Self {
        let mut out = Self::default();
        let (outer, inner): (Vec<_>, Vec<_>) = rings.into_iter().partition(|ring| area(ring) > 0.0);
        for ring in &outer {
            let box_ = bounds(ring);
            let mut closed = ring.clone();
            closed.push(ring[0]);
            let holes: Vec<&Vec<Point>> = inner
                .iter()
                .filter(|hole| {
                    box_.contains_rect(bounds(hole))
                        && crate::geometry::inside_ring(&closed, middle(hole))
                })
                .collect();
            let mut points = ring.clone();
            let mut starts = vec![];
            for hole in holes {
                starts.push(points.len());
                points.extend_from_slice(hole);
            }
            let flat: Vec<f64> = points
                .iter()
                .flat_map(|p| [f64::from(p[0]), f64::from(p[1])])
                .collect();
            let base = out.points.len() as u32;
            if let Ok(triangles) = earcutr::earcut(&flat, &starts, 2) {
                out.triangles
                    .extend(triangles.into_iter().map(|i| base + i as u32));
                out.points.extend(points);
            }
        }
        out.rings = outer;
        out.rings.extend(inner);
        out
    }
}
impl Shaped {
    /// Land the fill gains or loses against the outline, and how much of that the view
    /// at this tolerance can show. A simplified outline that crosses itself has more.
    fn mismatch(&self, fine: f32) -> (f64, f64) {
        let rings: f64 = self.rings.iter().map(|r| area(r)).sum();
        let filled: f64 = (self.triangles.as_chunks::<3>().0.iter())
            .map(|t| area(&t.map(|i| self.points[i as usize])).abs())
            .sum();
        // An islet may cross itself by less than its view can show.
        let speck = f64::from(fine).powi(2) * self.rings.len() as f64;
        ((rings - filled).abs(), rings * 0.02 + speck)
    }
}
/// A point just inside the edge of a ring, good enough to tell which land it cuts.
fn middle(ring: &[Point]) -> Point {
    [
        (ring[0][0] + ring[1][0]) * 0.5,
        (ring[0][1] + ring[1][1]) * 0.5,
    ]
}
/// The middle of the widest free row across the largest piece of land.
fn name_place(rings: &[Vec<Point>]) -> (Point, f32) {
    let Some(ring) = rings
        .iter()
        .max_by(|a, b| area(a).total_cmp(&area(b)))
        .filter(|r| r.len() >= 3)
    else {
        return ([0.0; 2], 0.0);
    };
    let box_ = bounds(ring);
    let mut best = ([box_.center().x, box_.center().y], 0.0, f32::MIN);
    for i in 1..24 {
        let y = box_.top() + box_.height() * i as f32 / 24.0;
        let mut cuts: Vec<f32> = rings
            .iter()
            .flat_map(|r| (0..r.len()).map(move |i| (r[i], r[(i + 1) % r.len()])))
            .filter(|(a, b)| (a[1] <= y) != (b[1] <= y))
            .map(|(a, b)| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]))
            .collect();
        cuts.sort_by(f32::total_cmp);
        for pair in cuts.as_chunks::<2>().0 {
            let width = pair[1] - pair[0];
            // Prefer the middle of the land when rows are about as wide.
            let score = width - (y - box_.center().y).abs() * 0.7;
            if score > best.2 {
                best = ([(pair[0] + pair[1]) * 0.5, y], width, score);
            }
        }
    }
    (best.0, best.1)
}

/// One finished map for each number of countries added by hand, and the whole world last.
const WORLD: usize = 63;
static MAPS: [OnceLock<ProvinceMap>; WORLD + 1] = [const { OnceLock::new() }; WORLD + 1];

impl ProvinceMap {
    /// The finished map, if it is ready. The first call starts the work.
    /// Campaigns begun before a country became playable draw no provinces for it.
    pub(crate) fn ready(ctx: &egui::Context, world: &World) -> Option<&'static Self> {
        static STARTED: AtomicU64 = AtomicU64::new(0);
        let added = added_powers()
            .filter(|c| {
                let id = sim_core::CountryId((*c).into());
                world.countries.contains_key(&id)
            })
            .count();
        // A campaign has all the countries of the tables or none of them.
        let mut others = world_powers();
        let whole = others.any(|c| {
            let id = sim_core::CountryId(c.into());
            world.countries.contains_key(&id)
        });
        let added = if whole { WORLD } else { added };
        if let Some(map) = MAPS[added].get() {
            return Some(map);
        }
        if STARTED.fetch_or(1 << added, Ordering::Relaxed) & (1 << added) == 0 {
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                Self::with_added(added);
                ctx.request_repaint();
            });
        }
        None
    }
    #[cfg(test)]
    pub(crate) fn bundled() -> &'static Self {
        Self::with_added(WORLD)
    }
    fn with_added(added: usize) -> &'static Self {
        MAPS[added].get_or_init(|| {
            let others = world_powers().filter(|_| added != WORLD);
            let late: Vec<_> = added_powers().skip(added).chain(others).collect();
            let all = province_profiles().iter();
            let known = all.filter(|p| !late.contains(&p.country.0.as_str()));
            Self::build(&known.collect::<Vec<_>>())
        })
    }
    fn build(profiles: &[&'static ProvinceProfile]) -> Self {
        let atlas = AdministrativeAtlas::bundled();
        // Directed edges of each province after its own divisions cancel out.
        let mut edges: Vec<Edges> = Vec::with_capacity(profiles.len());
        for p in profiles {
            let mut own = Edges::new();
            for id in &p.divisions {
                for rings in atlas.rings(id) {
                    for (i, ring) in rings.iter().enumerate() {
                        // Chukotka and the Aleutians cross the date line: keep each
                        // country in one piece by counting on past 180 degrees.
                        let turn = match p.country.0.as_str() {
                            "RUS" => |x: f32| if x < -150.0 { x + 360.0 } else { x },
                            "USA" => |x: f32| if x > 160.0 { x - 360.0 } else { x },
                            _ => |x: f32| x,
                        };
                        let mut ring: Vec<Key> =
                            ring.iter().map(|p| key([turn(p[0]), p[1]])).collect();
                        ring.dedup();
                        let points: Vec<Point> = ring.iter().map(|k| point(*k)).collect();
                        // Land lies to the left of every edge.
                        if (area(&points) > 0.0) != (i == 0) {
                            ring.reverse();
                        }
                        for pair in ring.windows(2) {
                            let (a, b) = (pair[0], pair[1]);
                            match own.get_mut(&(b, a)) {
                                Some(1) => {
                                    own.remove(&(b, a));
                                }
                                Some(times) => *times -= 1,
                                None => *own.entry((a, b)).or_default() += 1,
                            }
                        }
                    }
                }
            }
            edges.push(own);
        }
        let mut owner: HashMap<(Key, Key), u16> = HashMap::new();
        let mut touching: HashMap<Key, Vec<Key>> = HashMap::new();
        for (i, own) in edges.iter().enumerate() {
            for (a, b) in own.keys() {
                owner.insert((*a, *b), i as u16);
                for (x, y) in [(a, b), (b, a)] {
                    let ends = touching.entry(*x).or_default();
                    if !ends.contains(y) {
                        ends.push(*y);
                    }
                }
            }
        }
        let other = |a: Key, b: Key| owner.get(&(b, a)).copied();
        // Two countries traced apart share corners but no edges. A line cut at every such
        // corner can never be simplified, so one in eight holds the two sides together.
        // The choice rests on the place alone: both sides make the same one.
        let seam = |k: Key| {
            let Some(ends) = touching.get(&k).filter(|v| v.len() == 4) else {
                return false;
            };
            let mut who = vec![];
            for end in ends {
                match (owner.get(&(k, *end)), owner.get(&(*end, k))) {
                    (Some(one), None) | (None, Some(one)) => who.push(*one),
                    _ => return false,
                }
            }
            who.sort_unstable();
            who[0] == who[1] && who[1] != who[2] && who[2] == who[3]
        };
        let held = |k: Key| {
            (k.0.wrapping_mul(0x9E37_79B1) ^ k.1.wrapping_mul(0x85EB_CA77)).is_multiple_of(8)
        };
        let joint = |k: Key| touching.get(&k).is_none_or(|v| v.len() != 2) && (held(k) || !seam(k));
        let mut borders = vec![];
        let mut shapes = vec![];
        for (i, own) in edges.iter().enumerate() {
            let profile = &profiles[i];
            let mut details: [Vec<Vec<Point>>; 3] = Default::default();
            for ring in chain(own) {
                let n = ring.len();
                // Start where borders meet, so both sides cut the line the same way.
                let start = (0..n)
                    .find(|j| joint(ring[*j]))
                    .unwrap_or_else(|| (0..n).min_by_key(|j| ring[*j]).unwrap_or(0));
                let mut cuts: Vec<usize> = (0..n)
                    .filter(|j| *j == 0 || joint(ring[(start + j) % n]))
                    .collect();
                cuts.push(n);
                if cuts.len() == 2 {
                    // An island or an enclave needs a second fixed point.
                    let far = |j: &usize| {
                        let (a, b) = (point(ring[start]), point(ring[(start + j) % n]));
                        (
                            (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2),
                            ring[(start + j) % n],
                        )
                    };
                    if let Some(half) = (1..n)
                        .max_by(|a, b| far(a).0.total_cmp(&far(b).0).then(far(a).1.cmp(&far(b).1)))
                    {
                        cuts.insert(1, half);
                    }
                }
                let mut rings: [Vec<Point>; 3] = Default::default();
                let (first, mut alone) = (borders.len(), true);
                for pair in cuts.windows(2) {
                    let keys: Vec<Key> =
                        (pair[0]..=pair[1]).map(|j| ring[(start + j) % n]).collect();
                    let flat = |k: &Key| {
                        let p = point(*k);
                        [p[0], field::miller(p[1])]
                    };
                    let line: Vec<Point> = keys.iter().map(flat).collect();
                    let backwards = keys.last() < keys.first();
                    let beyond = other(keys[0], keys[1]);
                    alone &= beyond.is_none();
                    let mut detail = DETAIL;
                    if beyond.is_none() && !keys.iter().any(|k| seam(*k)) {
                        // Fjords and lagoons fill the widest view with points nobody sees.
                        detail[2] = 0.22;
                    }
                    let lines = detail.map(|tolerance| {
                        if backwards {
                            let mut turned = line.clone();
                            turned.reverse();
                            let mut out = simplify(&turned, tolerance);
                            out.reverse();
                            out
                        } else {
                            simplify(&line, tolerance)
                        }
                    });
                    for (ring, line) in rings.iter_mut().zip(&lines) {
                        ring.extend_from_slice(&line[..line.len() - 1]);
                    }
                    if beyond.is_none_or(|o| o > i as u16) {
                        borders.push(Border {
                            country: &profile.country.0,
                            inner: beyond.is_some(),
                            sides: [i as u16, beyond.unwrap_or(u16::MAX)],
                            bounds: bounds(&line),
                            lines,
                        });
                    }
                }
                let outer = area(&rings[0]) > 0.0;
                for (k, ring) in rings.into_iter().enumerate() {
                    // Specks vanish from the wider views.
                    let least = f64::from(DETAIL[k]).powi(2) * if k == 0 { 0.0 } else { 3.0 };
                    let size = area(&ring).abs();
                    if alone && k > 0 && size <= least * if k == 2 { 8.0 } else { 1.0 } {
                        // The coast of an islet goes with it, and at the widest view a line
                        // round two or three pixels of land would hide them.
                        for b in &mut borders[first..] {
                            b.lines[k].clear();
                        }
                    }
                    if ring.len() >= 3 && area(&ring).abs() > least
                        // Simplifying can turn a sliver inside out.
                        && (area(&ring) > 0.0) == outer
                    {
                        details[k].push(ring);
                    }
                }
            }
            // A city too small for a wide view keeps the outline of the closer one.
            for k in 1..details.len() {
                if details[k].is_empty() {
                    details[k] = details[k - 1].clone();
                }
            }
            let mut details = details.map(Shaped::fill);
            // Narrow spits, as around Lake Manzala, can fold over themselves when drawn
            // coarsely. They keep the outline of the closer view.
            for k in 1..details.len() {
                let (gap, allowed) = details[k].mismatch(DETAIL[k]);
                if gap >= allowed {
                    details[k] = details[k - 1].clone();
                }
            }
            let (anchor, width) = name_place(&details[1].rings);
            let all = bounds(&details[0].points);
            shapes.push(Shapes {
                id: &profile.id,
                country: &profile.country.0,
                name: &profile.name,
                bounds: all,
                anchor,
                width,
                details,
            });
        }
        let mut sizes: BTreeMap<&'static str, Vec<f32>> = BTreeMap::new();
        for s in &shapes {
            let land: f64 = s.details[1].rings.iter().map(|r| area(r)).sum();
            sizes
                .entry(s.country)
                .or_default()
                .push((land.max(0.01) as f32).sqrt());
        }
        let sizes = sizes
            .into_iter()
            .map(|(c, mut v)| {
                v.sort_by(f32::total_cmp);
                (c, v[v.len() / 2])
            })
            .collect();
        Self {
            shapes,
            borders,
            sizes,
        }
    }
    /// The province at a longitude and latitude.
    pub(super) fn at(&self, p: Point) -> Option<&Shapes> {
        let y = field::miller(p[1]);
        let inside = |s: &Shapes, x: f32| {
            s.bounds.contains(Pos2::new(x, y))
                && s.details[0]
                    .rings
                    .iter()
                    .flat_map(|r| (0..r.len()).map(move |i| (r[i], r[(i + 1) % r.len()])))
                    .filter(|(a, b)| {
                        (a[1] > y) != (b[1] > y)
                            && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]
                    })
                    .count()
                    % 2
                    == 1
        };
        self.shapes.iter().find(|s| {
            [0.0, 360.0, -360.0]
                .iter()
                .any(|turn| inside(s, p[0] + turn))
        })
    }
    /// How far the borders of a country have faded in at this scale, 0 to 1.
    pub(super) fn presence(&self, country: &str, scale: f32) -> f32 {
        let size = self.sizes.get(country).copied().unwrap_or(0.0) * scale;
        ((size - 34.0) / 26.0).clamp(0.0, 1.0)
    }
    /// Pieces of every border with one camp on this side and the other beyond it.
    pub(super) fn divide(&self, camp: &dyn Fn(&str) -> Option<bool>) -> Vec<(Point, Point)> {
        let camps: Vec<Option<bool>> = self.shapes.iter().map(|s| camp(s.id)).collect();
        let of = |i: u16| camps.get(usize::from(i)).copied().flatten();
        self.borders
            .iter()
            .filter(|b| match (of(b.sides[0]), of(b.sides[1])) {
                (Some(x), Some(y)) => x != y,
                _ => false,
            })
            .flat_map(|b| b.lines[1].windows(2).map(|w| (w[0], w[1])))
            .collect()
    }
    pub(super) fn shape(&self, id: &str) -> Option<&Shapes> {
        self.shapes.iter().find(|s| s.id == id)
    }
}
/// Province bounds in longitude and latitude, for framing the camera.
pub(super) fn province_bounds(id: &str) -> Option<Rect> {
    let mut maps = MAPS.iter().filter_map(OnceLock::get);
    let b = maps.find_map(|m| m.shape(id))?.bounds;
    Some(Rect::from_min_max(
        Pos2::new(b.left(), field::unmiller(b.top())),
        Pos2::new(b.right(), field::unmiller(b.bottom())),
    ))
}

/// Provinces that belong to another government than the one they began with.
pub(super) fn ceded(world: &World) -> impl Iterator<Item = (&'static str, sim_core::CountryId)> {
    province_profiles().iter().filter_map(|p| {
        let holder = world.strategy.as_ref()?.province_holder(&p.id)?;
        (holder != p.country.0).then(|| (p.id.as_str(), sim_core::CountryId(holder.into())))
    })
}

/// What the picture on screen was made from; the same key means nothing to do.
#[derive(Clone, PartialEq)]
struct Stamp {
    frame: [f32; 7],
    fills: u64,
    marked: [Option<&'static str>; 2],
    lens: bool,
}
#[derive(Clone, Default)]
pub(super) struct Cache {
    stamp: Option<Stamp>,
    meshes: Vec<Arc<Mesh>>,
    pub hovered: Option<&'static str>,
    pub selected: Option<String>,
    occupied: Option<(u32, Arc<BTreeMap<String, sim_core::CountryId>>)>,
}
fn level(scale: f32) -> usize {
    if scale > 45.0 {
        0
    } else if scale > 13.0 {
        1
    } else {
        2
    }
}
/// A soft-edged line as triangles, so it can be kept between frames.
fn stroke(mesh: &mut Mesh, line: &[Pos2], width: f32, color: Color32) {
    let half = width * 0.5;
    let rows = [half + 0.8, (half - 0.2).max(0.1)];
    let clear = Color32::TRANSPARENT;
    let mut last = None;
    for (i, p) in line.iter().enumerate() {
        let before = line[i.saturating_sub(1)];
        let after = line[(i + 1).min(line.len() - 1)];
        let (u, v) = ((*p - before).normalized(), (after - *p).normalized());
        let along = if i == 0 {
            v
        } else if i + 1 == line.len() {
            u
        } else {
            (u + v).normalized()
        };
        let along = if along == Vec2::ZERO { v } else { along };
        // Wider at a bend, within reason.
        let bend = along
            .dot(if v == Vec2::ZERO { u } else { v })
            .abs()
            .max(0.6);
        let normal = Vec2::new(-along.y, along.x) / bend;
        let first = mesh.vertices.len() as u32;
        for (offset, color) in [
            (-rows[0], clear),
            (-rows[1], color),
            (rows[1], color),
            (rows[0], clear),
        ] {
            mesh.colored_vertex(*p + normal * offset, color);
        }
        if let Some(prev) = last {
            for k in 0..3 {
                mesh.add_triangle(prev + k, prev + k + 1, first + k);
                mesh.add_triangle(prev + k + 1, first + k + 1, first + k);
            }
        }
        last = Some(first);
    }
}
/// Diagonal stripes over one province.
fn stripes(
    painter: &egui::Painter,
    map: &ProvinceMap,
    frame: &Frame,
    id: &str,
    color: Color32,
    gap: f32,
) {
    let Some(s) = map.shape(id) else { return };
    for ring in &s.details[level(frame.scale).max(1)].rings {
        if area(ring) <= 0.0 {
            continue;
        }
        let b = bounds(ring);
        let beside = b.center().x;
        let on_screen = Rect::from_two_pos(
            frame.place([b.left(), b.top()], beside),
            frame.place([b.right(), b.bottom()], beside),
        );
        if !on_screen.intersects(frame.rect) || on_screen.width() < 6.0 {
            continue;
        }
        super::disputed::hatch(
            painter,
            frame,
            std::slice::from_ref(ring),
            gap,
            egui::Stroke::new(2.4_f32, color.gamma_multiply(0.82)),
        );
    }
}
impl Cache {
    /// Provinces an enemy holds today.
    pub fn occupied(&mut self, world: &World) -> Arc<BTreeMap<String, sim_core::CountryId>> {
        let day = world.day.units();
        match &self.occupied {
            Some((known, held)) if *known == day => held.clone(),
            _ => {
                let held = Arc::new(world.occupied_provinces());
                self.occupied = Some((day, held.clone()));
                held
            }
        }
    }
    /// Fills, borders, and the outlines under the pointer and around the choice. A `lens`
    /// is a province map mode: it fills every province and draws all their borders.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        painter: &egui::Painter,
        map: &'static ProvinceMap,
        frame: &Frame,
        fills: &BTreeMap<&'static str, Color32>,
        lens: bool,
    ) {
        let selected = self
            .selected
            .as_deref()
            .and_then(|id| map.shape(id))
            .map(|s| s.id);
        let stamp = Stamp {
            frame: [
                frame.center[0],
                frame.center[1],
                frame.scale,
                frame.rect.left(),
                frame.rect.top(),
                frame.rect.right(),
                frame.rect.bottom(),
            ],
            fills: fills.iter().fold(7u64, |h, (id, c)| {
                (id.bytes().map(u64::from))
                    .chain([u64::from(u32::from_le_bytes(c.to_array()))])
                    .fold(h, |h, part| h.wrapping_mul(1_000_003) ^ part)
            }),
            marked: [self.hovered, selected],
            lens,
        };
        if self.stamp.as_ref() != Some(&stamp) {
            self.meshes = Self::meshes(map, frame, fills, lens, [self.hovered, selected]);
            self.stamp = Some(stamp);
        }
        for mesh in &self.meshes {
            painter.add(Shape::Mesh(mesh.clone()));
        }
    }
    fn meshes(
        map: &ProvinceMap,
        frame: &Frame,
        fills: &BTreeMap<&'static str, Color32>,
        lens: bool,
        [hovered, selected]: [Option<&'static str>; 2],
    ) -> Vec<Arc<Mesh>> {
        let detail = level(frame.scale);
        let seen = |b: &Rect| {
            let beside = b.center().x;
            Rect::from_two_pos(
                frame.place([b.left(), b.top()], beside),
                frame.place([b.right(), b.bottom()], beside),
            )
            .expand(4.0)
            .intersects(frame.rect)
        };
        let mut land = Mesh::default();
        for s in map.shapes.iter().filter(|s| seen(&s.bounds)) {
            let Some(color) = fills.get(s.id) else {
                continue;
            };
            let base = land.vertices.len() as u32;
            let shape = &s.details[detail];
            // Parts across the date line follow their own side.
            for p in &shape.points {
                land.colored_vertex(frame.place(*p, s.anchor[0]), *color);
            }
            land.indices
                .extend(shape.triangles.iter().map(|i| base + i));
        }
        let mut lines = Mesh::default();
        let mut marks = Mesh::default();
        let index = |id: Option<&'static str>| {
            id.and_then(|id| map.shapes.iter().position(|s| s.id == id))
                .map(|i| i as u16)
        };
        let (hovered, selected) = (index(hovered), index(selected));
        for b in &map.borders {
            if !seen(&b.bounds) {
                continue;
            }
            let presence = map.presence(b.country, frame.scale);
            let place = |line: &[Point]| -> Vec<Pos2> {
                let beside = b.bounds.center().x;
                line.iter().map(|p| frame.place(*p, beside)).collect()
            };
            let line = &b.lines[detail];
            if lens && !b.inner && frame.scale > 4.0 {
                stroke(
                    &mut lines,
                    &place(line),
                    1.5,
                    Color32::from_black_alpha(190),
                );
            }
            let strength = if lens { presence.max(0.45) } else { presence };
            if b.inner && strength > 0.02 {
                let points = place(line);
                let color = Color32::from_rgb(8, 12, 20).gamma_multiply(0.62 * strength);
                stroke(&mut lines, &points, 1.0 + 0.5 * presence, color);
                stroke(
                    &mut lines,
                    &points,
                    0.35,
                    Color32::from_rgb(236, 226, 200).gamma_multiply(0.26 * strength),
                );
            }
            for (who, width, color) in [
                (
                    hovered,
                    1.6,
                    Color32::from_rgb(250, 240, 214).gamma_multiply(0.75),
                ),
                (selected, 2.6, theme::BRASS_BRIGHT),
            ] {
                if who.is_some_and(|w| b.sides.contains(&w)) {
                    stroke(&mut marks, &place(line), width, color);
                }
            }
        }
        [land, lines, marks]
            .into_iter()
            .filter(|m| !m.is_empty())
            .map(Arc::new)
            .collect()
    }
    /// Stripes in the occupier's colour over every province an enemy holds.
    pub fn paint_occupation(
        &mut self,
        painter: &egui::Painter,
        map: &ProvinceMap,
        frame: &Frame,
        world: &World,
        tint: &dyn Fn(&sim_core::CountryId) -> Color32,
    ) {
        for (id, by) in self.occupied(world).iter() {
            stripes(painter, map, frame, id, tint(by), 6.0);
        }
    }
    /// Wider stripes over land that rebels hold.
    pub fn paint_rebels(
        &self,
        painter: &egui::Painter,
        map: &ProvinceMap,
        frame: &Frame,
        world: &World,
    ) {
        for id in world.rebel_provinces().keys() {
            let color = crate::grand::rebellion::REBEL;
            stripes(painter, map, frame, id, color, 9.0);
        }
    }
    /// Names where the land is wide enough and nothing more important is written.
    pub fn paint_names(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        map: &ProvinceMap,
        frame: &Frame,
        occupied: &mut Vec<Rect>,
    ) {
        let mut lettering = labels::Lettering::new(ui.ctx());
        let mut rows: Vec<&Shapes> = map
            .shapes
            .iter()
            .filter(|s| map.presence(s.country, frame.scale) >= 1.0)
            .collect();
        rows.sort_by(|a, b| b.width.total_cmp(&a.width));
        for s in rows {
            let center = frame.place(s.anchor, s.anchor[0]);
            let room = s.width * frame.scale;
            let chosen = self.selected.as_deref() == Some(s.id) || self.hovered == Some(s.id);
            if !frame.rect.contains(center) || (room < 46.0 && !chosen) {
                continue;
            }
            let size = (room / (s.name.chars().count() as f32 * 0.72)).clamp(10.5, 15.0);
            let color = if chosen {
                theme::BRASS_BRIGHT
            } else {
                Color32::from_rgb(232, 228, 214)
            };
            for dy in [0.0, 15.0, -15.0, 28.0] {
                let boxes = lettering.compact(
                    painter,
                    s.name,
                    center + Vec2::new(0.0, dy),
                    size,
                    color,
                    0.86,
                    |r| {
                        (chosen || r.width() < room * 1.25 + 10.0)
                            && !occupied.iter().any(|o| o.intersects(r.expand(1.0)))
                    },
                );
                if !boxes.is_empty() {
                    occupied.extend(boxes);
                    break;
                }
            }
        }
        lettering.finish(painter);
    }
}
/// The province a click or the pointer means, once borders are plain to see.
pub(super) fn province_under(
    map: &'static ProvinceMap,
    at: Point,
    scale: f32,
    lens: bool,
) -> Option<&'static str> {
    let s = map.at(at)?;
    (lens || map.presence(s.country, scale) >= 0.5).then_some(s.id)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_provinces_cover_the_same_land_without_inner_lines() {
        let map = ProvinceMap::bundled();
        assert_eq!(map.shapes.len(), province_profiles().len());
        for s in &map.shapes {
            for (shape, fine) in s.details.iter().zip(DETAIL) {
                assert!(!shape.triangles.is_empty(), "{}", s.id);
                let (gap, allowed) = shape.mismatch(fine);
                assert!(gap < allowed, "{}: {gap} against {allowed}", s.id);
            }
        }
        for (at, id) in [
            ([-0.12, 51.5], "GBR.london"),
            ([-4.25, 55.86], "GBR.scotland"),
            ([-5.93, 54.6], "GBR.northern_ireland"),
            ([2.35, 48.86], "FRA.ile_de_france"),
            ([9.1, 42.3], "FRA.corsica"),
            ([11.58, 48.14], "DEU.bavaria"),
            ([13.4, 52.52], "DEU.berlin"),
            ([-97.7, 30.3], "USA.texas"),
            ([-150.0, 64.0], "USA.alaska"),
            ([37.6, 55.75], "RUS.moscow"),
            ([-175.0, 66.5], "RUS.far_east"),
            ([20.5, 54.7], "RUS.kaliningrad"),
            ([21.0, 52.2], "POL.masovia"),
            ([30.5, 50.45], "UKR.kyiv"),
            // Crimea and Sevastopol are Ukrainian land like any other.
            ([34.1, 45.1], "UKR.crimea"),
            ([33.6, 44.6], "UKR.crimea"),
            ([91.1, 29.7], "CHN.tibet"),
            ([139.7, 35.7], "JPN.tokyo"),
            ([77.2, 28.6], "IND.delhi"),
        ] {
            assert_eq!(map.at(at).map(|s| s.id), Some(id), "{at:?}");
        }
        // Taiwan, Lesotho and the open sea belong to no province of a power written by
        // hand; the first two have provinces of their own on the full map.
        let by_hand = ProvinceMap::with_added(added_powers().count());
        for (at, own) in [
            ([121.0, 24.0], Some("TWN")),
            ([28.2, -29.5], Some("LSO")),
            ([-30.0, 40.0], None),
        ] {
            assert!(by_hand.at(at).is_none(), "{at:?}");
            assert_eq!(map.at(at).map(|s| s.country), own, "{at:?}");
        }
        // Yorkshire is one shape: a point where two of its councils meet has no line.
        let inner = map.borders.iter().filter(|b| b.inner).count();
        assert!(inner > 200, "{inner}");
        for b in map.borders.iter().filter(|b| b.inner) {
            assert_ne!(b.sides[0], b.sides[1]);
        }
    }
    #[test]
    fn wide_views_stay_light() {
        let map = ProvinceMap::bundled();
        let points = |k: usize| -> usize { map.borders.iter().map(|b| b.lines[k].len()).sum() };
        assert!(points(2) < points(1) && points(1) < points(0));
        assert!(points(2) < 40_000, "{}", points(2));
        // One picture of the busiest views, with every province filled.
        let fills = map.shapes.iter().map(|s| (s.id, Color32::RED)).collect();
        for (center, scale) in [
            ([20.0, 40.0], 5.8),
            ([10.0, 55.0], 25.0),
            ([2.0, 60.0], 90.0),
        ] {
            let frame = Frame {
                rect: Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0)),
                center,
                scale,
            };
            let start = std::time::Instant::now();
            let meshes = Cache::meshes(map, &frame, &fills, true, [None, Some("GBR.scotland")]);
            let vertices: usize = meshes.iter().map(|m| m.vertices.len()).sum();
            println!(
                "scale {scale}: {vertices} vertices in {:?}",
                start.elapsed()
            );
            assert!(vertices < 450_000, "{vertices} at {scale}");
        }
    }
    #[test]
    fn annexed_land_takes_its_new_owners_colour() {
        let content = sim_core::Content::grand_strategy_bundled().unwrap();
        let player = sim_core::CountryId("GBR".into());
        let mut world = World::new(&content, player.clone(), 1).unwrap();
        assert_eq!(ceded(&world).count(), 0);
        let sim_core::CheatInput::Order(action) =
            world.read_cheat(&content, "annex Normandy").unwrap()
        else {
            panic!("annex is an order");
        };
        (world.issue(&content, sim_core::Action::Strategy { action })).unwrap();
        let taken: Vec<_> = ceded(&world).collect();
        assert_eq!(taken, [("FRA.normandy", player)]);
    }
    #[test]
    fn names_sit_on_their_own_land() {
        let map = ProvinceMap::bundled();
        for s in &map.shapes {
            let at = [s.anchor[0], field::unmiller(s.anchor[1])];
            assert_eq!(map.at(at).map(|x| x.id), Some(s.id), "{}", s.id);
        }
    }
}
