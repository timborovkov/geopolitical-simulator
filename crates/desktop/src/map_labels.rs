//! Country names set along the shape of their territory.
use super::field::{FIELD_SPAN, FIELD_TOP};
use crate::{reference_atlas::Atlas, theme};
use eframe::egui::{self, Color32, Pos2, Rect, Vec2, epaint::Mesh};
use std::collections::BTreeMap;

/// Owner and display name per feature.
pub struct Names {
    pub owners: Vec<u16>,
    pub names: Vec<String>,
}
impl Names {
    pub fn new(atlas: &Atlas, content: &sim_core::Content) -> Self {
        let rules = content.strategy.as_ref();
        Self {
            owners: super::field::owners(atlas, rules.map(|r| &r.territories)),
            names: atlas
                .countries
                .iter()
                .map(|c| {
                    let name = rules
                        .and_then(|r| r.minor(&c.code))
                        .map(|m| m.name.as_str())
                        .or_else(|| {
                            content
                                .country(&sim_core::CountryId(c.code.clone()))
                                .map(|d| d.name.as_str())
                        })
                        .unwrap_or(&c.name);
                    short_name(&c.code, name)
                })
                .collect(),
        }
    }
}
/// Map lettering uses the short forms an atlas would print.
fn short_name(code: &str, name: &str) -> String {
    match code {
        "USA" => "United States",
        "GBR" => "United Kingdom",
        "RUS" => "Russia",
        "CHN" => "China",
        "PRK" => "North Korea",
        "KOR" => "South Korea",
        "COD" => "D. R. Congo",
        "COG" => "Congo",
        "CAF" => "Central Africa",
        "ARE" => "U.A.E.",
        "BIH" => "Bosnia",
        "DOM" => "Dominican Rep.",
        "PNG" => "Papua New Guinea",
        "MKD" => "Macedonia",
        "TLS" => "East Timor (UN)",
        "CZE" => "Czechia",
        "VAT" | "BRI" | "CNM" | "KAS" | "SPI" | "BRT" | "PGA" | "BJN" | "SER" | "SCR" => "",
        _ => name,
    }
    .to_uppercase()
}

/// A gentle parabola through the main landmass, in Miller degrees.
#[derive(Clone, Debug)]
pub struct Fit {
    pub owner: u16,
    pub name: String,
    pub origin: [f32; 2],
    pub angle: f32,
    /// `v = curve[0] + curve[1]·u + curve[2]·u²` in the rotated frame.
    pub curve: [f32; 3],
    pub from: f32,
    pub to: f32,
    /// Font size in degrees; zero when the shape cannot hold lettering.
    pub size: f32,
    /// Largest horizontal extent of the landmass, for the compact fallback.
    pub extent: f32,
}
impl Fit {
    /// The same place under another name, set no wider than before.
    pub fn renamed(&self, name: &str) -> Self {
        let (old, new) = (self.name.chars().count(), name.chars().count());
        Self {
            name: name.to_owned(),
            size: self.size * (old as f32 / new.max(1) as f32).min(1.0),
            ..self.clone()
        }
    }
    pub fn at(&self, u: f32) -> ([f32; 2], f32) {
        let v = self.curve[0] + self.curve[1] * u + self.curve[2] * u * u;
        let (s, c) = self.angle.sin_cos();
        (
            [
                self.origin[0] + u * c - v * s,
                self.origin[1] + u * s + v * c,
            ],
            self.angle + (self.curve[1] + 2.0 * self.curve[2] * u).atan(),
        )
    }
}
/// Mean advance of the display capitals, in ems.
const ADVANCE: f32 = 0.74;

pub fn fit_all(atlas: &Atlas, names: &Names, ids: &[u16], width: usize) -> Vec<Fit> {
    let height = ids.len() / width;
    let owner = |i: usize| {
        let id = ids[i];
        if id == 0 {
            u16::MAX
        } else {
            names.owners[id as usize - 1]
        }
    };
    // Largest connected landmass of every owner.
    let mut seen = vec![false; ids.len()];
    // Overseas territory never outweighs the home country, however large.
    let mut main: BTreeMap<u16, (usize, Vec<u32>)> = BTreeMap::new();
    let mut stack = Vec::new();
    for start in 0..ids.len() {
        let own = owner(start);
        if own == u16::MAX || seen[start] {
            continue;
        }
        let mut cells = Vec::new();
        seen[start] = true;
        stack.push(start);
        while let Some(at) = stack.pop() {
            cells.push(at as u32);
            let (x, y) = (at % width, at / width);
            for next in [
                (x > 0).then(|| at - 1),
                (x + 1 < width).then_some(at + 1),
                (y > 0).then(|| at - width),
                (y + 1 < height).then_some(at + width),
            ]
            .into_iter()
            .flatten()
            {
                if !seen[next] && owner(next) == own {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        let home = cells
            .iter()
            .filter(|i| ids[**i as usize] == own + 1)
            .count();
        let best = main.entry(own).or_default();
        if home > best.0 {
            *best = (home, cells);
        }
    }
    let unit = 360.0 / width as f32;
    let mut fits: Vec<_> = main
        .into_iter()
        .filter(|(own, _)| {
            !names.names[*own as usize].is_empty() && atlas.countries[*own as usize].code != "ATA"
        })
        .map(|(own, (_, cells))| {
            let name = names.names[own as usize].clone();
            let inside = |p: [f32; 2]| {
                let x = ((p[0] + 180.0) / unit).floor();
                let y = ((FIELD_TOP - p[1]) / FIELD_SPAN * height as f32).floor();
                x >= 0.0
                    && y >= 0.0
                    && (x as usize) < width
                    && (y as usize) < height
                    && owner(y as usize * width + x as usize) == own
            };
            let step = (cells.len() / 3000).max(1);
            let points: Vec<[f32; 2]> = cells
                .iter()
                .step_by(step)
                .map(|&i| {
                    let (x, y) = (i as usize % width, i as usize / width);
                    [
                        (x as f32 + 0.5) * unit - 180.0,
                        FIELD_TOP - (y as f32 + 0.5) / height as f32 * FIELD_SPAN,
                    ]
                })
                .collect();
            let mut fit = fit_shape(&points, &inside, name.chars().count(), unit);
            fit.owner = own;
            fit.name = name;
            fit
        })
        .collect();
    fits.sort_by(|a, b| b.size.total_cmp(&a.size));
    fits
}
/// Try a fan of baselines; keep the one that carries the largest, calmest lettering.
fn fit_shape(
    points: &[[f32; 2]],
    inside: &dyn Fn([f32; 2]) -> bool,
    letters: usize,
    unit: f32,
) -> Fit {
    const BINS: usize = 72;
    let n = points.len().max(1) as f32;
    let origin = [
        points.iter().map(|p| p[0]).sum::<f32>() / n,
        points.iter().map(|p| p[1]).sum::<f32>() / n,
    ];
    let (min, max) = points
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    let mut best = Fit {
        owner: 0,
        name: String::new(),
        origin,
        angle: 0.0,
        curve: [0.0; 3],
        from: 0.0,
        to: 0.0,
        size: 0.0,
        extent: max - min,
    };
    let mut best_score = 0.0;
    let ems = letters.max(3) as f32 * ADVANCE;
    for step in -8..=8 {
        let angle = (step as f32 * 10.0).to_radians();
        let (s, c) = angle.sin_cos();
        let local: Vec<(f32, f32)> = points
            .iter()
            .map(|p| {
                let (x, y) = (p[0] - origin[0], p[1] - origin[1]);
                (x * c + y * s, -x * s + y * c)
            })
            .collect();
        let (lo, hi) = local
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
        let length = (hi - lo).max(unit);
        for bend in [true, false] {
            let curve = if bend {
                let fitted = parabola(&local);
                // Lettering must never rise more than a fifth of its run.
                let limit = 0.45 / length;
                [fitted[0], 0.0, fitted[2].clamp(-limit, limit)]
            } else {
                [0.0; 3]
            };
            for lift in [-0.24f32, -0.12, 0.0, 0.12, 0.24] {
                let candidate = Fit {
                    angle,
                    curve: [curve[0] + lift * length.min(20.0) * 0.6, curve[1], curve[2]],
                    ..best.clone()
                };
                let width = length / BINS as f32;
                // Headroom beyond the tallest usable letters is never needed.
                let enough = length * 0.55 / ems + unit;
                let stride = unit.max(enough / 40.0);
                let clearance: Vec<f32> = (0..BINS)
                    .map(|bin| {
                        let (p, tilt) = candidate.at(lo + (bin as f32 + 0.5) * width);
                        let normal = [-tilt.sin(), tilt.cos()];
                        let march = |direction: f32| {
                            let mut d = 0.0;
                            while d < enough
                                && inside([
                                    p[0] + normal[0] * d * direction,
                                    p[1] + normal[1] * d * direction,
                                ])
                            {
                                d += stride;
                            }
                            d
                        };
                        march(1.0).min(march(-1.0))
                    })
                    .collect();
                for from in 0..BINS {
                    let mut room = f32::MAX;
                    for (to, free) in clearance.iter().enumerate().skip(from) {
                        room = room.min(*free);
                        if room <= 0.0 {
                            break;
                        }
                        let run = (to + 1 - from) as f32 * width;
                        // Capitals are 0.7 em tall; keep them clear of the borders.
                        let size = (room * 1.75).min(run * 0.86 / ems);
                        // Reward long, level lines a little over raw size.
                        let spread = (run / (size * ems)).min(2.2);
                        let level = 1.0 - 0.50 * (angle.abs() / 1.4).powf(1.15);
                        let score = size * (0.8 + 0.2 * spread) * level;
                        if score > best_score {
                            best_score = score;
                            best = Fit {
                                from: lo + from as f32 * width,
                                to: lo + (to + 1) as f32 * width,
                                size: size * 0.96,
                                ..candidate.clone()
                            };
                        }
                    }
                }
            }
        }
    }
    best
}
fn parabola(points: &[(f32, f32)]) -> [f32; 3] {
    let mut m = [[0.0f64; 4]; 3];
    for &(u, v) in points {
        let row = [1.0, f64::from(u), f64::from(u) * f64::from(u)];
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += row[i] * row[j];
            }
            m[i][3] += row[i] * f64::from(v);
        }
    }
    for i in 0..3 {
        if m[i][i].abs() < 1e-9 {
            return [0.0; 3];
        }
        for j in 0..3 {
            if i != j {
                let k = m[j][i] / m[i][i];
                let pivot = m[i];
                for (value, p) in m[j].iter_mut().zip(pivot) {
                    *value -= k * p;
                }
            }
        }
    }
    [0, 1, 2].map(|i| (m[i][3] / m[i][i]) as f32)
}

/// Batches glyph quads: names scale smoothly and may rotate per letter.
pub struct Lettering {
    mesh: Mesh,
    atlas: [f32; 2],
}
impl Lettering {
    pub fn new(ctx: &egui::Context) -> Self {
        let [w, h] = ctx.fonts(|f| f.font_image_size());
        Self {
            mesh: Mesh::default(),
            atlas: [1.0 / w as f32, 1.0 / h as f32],
        }
    }
    pub fn finish(self, painter: &egui::Painter) {
        if !self.mesh.is_empty() {
            painter.add(egui::Shape::mesh(self.mesh));
        }
    }
    fn quad(
        &mut self,
        glyph: &egui::epaint::text::Glyph,
        center: Pos2,
        angle: f32,
        scale: f32,
        color: Color32,
    ) {
        let uv = glyph.uv_rect;
        if uv.is_nothing() {
            return;
        }
        // Cap middle sits on the baseline curve.
        let left = -glyph.advance_width * 0.5 + uv.offset.x;
        let cap = glyph.font_ascent * 0.355;
        let top = uv.offset.y + cap;
        let rotation = egui::emath::Rot2::from_angle(angle);
        let base = self.mesh.vertices.len() as u32;
        for (dx, dy, u, v) in [
            (0.0, 0.0, uv.min[0], uv.min[1]),
            (1.0, 0.0, uv.max[0], uv.min[1]),
            (1.0, 1.0, uv.max[0], uv.max[1]),
            (0.0, 1.0, uv.min[0], uv.max[1]),
        ] {
            let p = Vec2::new(left + dx * uv.size.x, top + dy * uv.size.y) * scale;
            self.mesh.vertices.push(egui::epaint::Vertex {
                pos: center + rotation * p,
                uv: Pos2::new(f32::from(u) * self.atlas[0], f32::from(v) * self.atlas[1]),
                color,
            });
        }
        self.mesh.add_triangle(base, base + 1, base + 2);
        self.mesh.add_triangle(base, base + 2, base + 3);
    }
    /// Draw a name along its fit. Returns the letter boxes for collision tests.
    pub fn name(
        &mut self,
        painter: &egui::Painter,
        fit: &Fit,
        project: &dyn Fn([f32; 2]) -> Pos2,
        scale: f32,
        color: Color32,
        alpha: f32,
    ) -> Vec<Rect> {
        let size = fit.size * scale;
        let raster = [12.0, 22.0, 40.0, 76.0]
            .into_iter()
            .find(|s| *s >= size * 0.85)
            .unwrap_or(76.0);
        let galley = painter.layout_no_wrap(fit.name.clone(), theme::atlas(raster), color);
        let Some(row) = galley.rows.first() else {
            return vec![];
        };
        let k = size / raster;
        let glyphs = &row.row.glyphs;
        let text: f32 = glyphs.iter().map(|g| g.advance_width).sum::<f32>() * k;
        let run = (fit.to - fit.from) * scale;
        let gaps = glyphs.len().saturating_sub(1).max(1) as f32;
        let spacing = ((run * 0.84 - text) / gaps).clamp(-0.02 * size, size * 0.85);
        let mut cursor = (fit.from + fit.to) * 0.5 * scale - (text + spacing * gaps) * 0.5;
        let mut placed = Vec::with_capacity(glyphs.len());
        for glyph in glyphs {
            let advance = glyph.advance_width * k;
            let (p, angle) = fit.at((cursor + advance * 0.5) / scale);
            if glyph.chr != ' ' {
                placed.push((glyph, project(p), -angle));
            }
            cursor += advance + spacing;
        }
        self.letters(&placed, size, k, color, alpha)
    }
    /// Plain horizontal lettering centred on a point, for shapes too small to follow.
    #[allow(clippy::too_many_arguments)]
    pub fn compact(
        &mut self,
        painter: &egui::Painter,
        name: &str,
        center: Pos2,
        size: f32,
        color: Color32,
        alpha: f32,
        accept: impl Fn(Rect) -> bool,
    ) -> Vec<Rect> {
        let galley = painter.layout_no_wrap(name.to_owned(), theme::atlas(size), color);
        let Some(row) = galley.rows.first() else {
            return vec![];
        };
        let spacing = size * 0.08;
        let width = galley.size().x + spacing * name.chars().count() as f32;
        if !accept(Rect::from_center_size(center, Vec2::new(width, size))) {
            return vec![];
        }
        let mut x = center.x - width * 0.5;
        let mut placed = Vec::new();
        for glyph in &row.row.glyphs {
            if glyph.chr != ' ' {
                placed.push((
                    glyph,
                    Pos2::new(x + glyph.advance_width * 0.5, center.y),
                    0.0,
                ));
            }
            x += glyph.advance_width + spacing;
        }
        self.letters(&placed, size, 1.0, color, alpha)
    }
    fn letters(
        &mut self,
        placed: &[(&egui::epaint::text::Glyph, Pos2, f32)],
        size: f32,
        k: f32,
        color: Color32,
        alpha: f32,
    ) -> Vec<Rect> {
        // Two soft rings under the ink read as a blurred dark halo.
        for (radius, strength) in [(0.11, 0.05), (0.05, 0.13)] {
            let radius = (size * radius).clamp(0.7, 4.5);
            let halo = Color32::from_rgb(6, 10, 18).gamma_multiply(strength * alpha * alpha);
            for (glyph, p, angle) in placed {
                for i in 0..8 {
                    let offset = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4) * radius;
                    self.quad(glyph, *p + offset, *angle, k, halo);
                }
            }
        }
        // Small type needs a second pass to hold its weight against relief.
        for _ in 0..if size < 17.0 { 2 } else { 1 } {
            for (glyph, p, angle) in placed {
                self.quad(glyph, *p, *angle, k, color.gamma_multiply(alpha));
            }
        }
        placed
            .iter()
            .map(|(g, p, _)| {
                Rect::from_center_size(*p, Vec2::new((g.advance_width * k).max(size * 0.5), size))
            })
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lettering_follows_long_shapes_and_stays_inside_them() {
        // A shallow arc, tilted: |v - 0.01u²| < 2 for |u| < 20.
        let tilt = 0.35f32;
        let (s, c) = tilt.sin_cos();
        let inside = |p: [f32; 2]| {
            let (u, v) = (p[0] * c + p[1] * s, -p[0] * s + p[1] * c);
            u.abs() < 20.0 && (v - 0.01 * u * u).abs() < 2.0
        };
        let mut points = Vec::new();
        for x in -120..120 {
            for y in -120..120 {
                let p = [x as f32 * 0.2, y as f32 * 0.2];
                if inside(p) {
                    points.push(p);
                }
            }
        }
        let fit = fit_shape(&points, &inside, 9, 0.2);
        assert!((fit.angle - tilt).abs() < 0.2, "{fit:?}");
        assert!(fit.size > 1.6 && fit.size < 4.0, "{fit:?}");
        for i in 0..=20 {
            let (p, _) = fit.at(fit.from + (fit.to - fit.from) * i as f32 / 20.0);
            assert!(inside(p), "{p:?} outside");
        }
    }
    #[test]
    fn country_names_land_on_their_main_territory() {
        let (atlas, _, _) = Atlas::load().unwrap();
        let content = sim_core::Content::grand_strategy_bundled().unwrap();
        let names = Names::new(&atlas, &content);
        let field = super::super::field::Field::build(&atlas, &names, 1024);
        let find = |code: &str| {
            field
                .labels
                .iter()
                .find(|f| atlas.countries[f.owner as usize].code == code)
                .unwrap_or_else(|| panic!("no label for {code}"))
        };
        // Alaska, Guiana and Greenland do not pull names off the mainland.
        for (code, west, east) in [
            ("USA", -125.0, -66.0),
            ("FRA", -5.0, 9.0),
            ("DNK", 7.0, 13.5),
            ("RUS", 27.0, 180.0),
        ] {
            let fit = find(code);
            let ([x, _], _) = fit.at((fit.from + fit.to) * 0.5);
            assert!((west..east).contains(&x), "{code} at {x}");
        }
        assert!(find("RUS").size > find("FRA").size);
        assert!(find("CHL").angle.abs() > 0.8, "{:?}", find("CHL"));
        assert_eq!(find("USA").name, "UNITED STATES");
        assert!(!field.labels.iter().any(|f| f.name.contains("GREENLAND")));
    }
}
