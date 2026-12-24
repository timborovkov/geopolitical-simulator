//! Raster fields derived from the reference polygons: signed coast distance,
//! distance to foreign land borders, masked terrain averages and name centrelines.
//! Everything here is presentation; it is built once on a background thread.
use crate::reference_atlas::{Atlas, Manifest, TileKey, checked_read};
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::Mutex,
};

/// Miller cylindrical ordinate in degree units: x is plain longitude.
pub fn miller(latitude: f32) -> f32 {
    let phi = latitude.clamp(-90.0, 90.0).to_radians();
    (1.25 * (std::f32::consts::FRAC_PI_4 + 0.4 * phi).tan().ln()).to_degrees()
}
pub fn unmiller(y: f32) -> f32 {
    (2.5 * ((0.8 * y.to_radians()).exp().atan() - std::f32::consts::FRAC_PI_4)).to_degrees()
}
/// The field covers this Miller range, so texels are square on screen.
pub const FIELD_TOP: f32 = 114.0;
pub const FIELD_SPAN: f32 = 180.0;
/// Distances saturate here, in texels of a 4096-wide field.
const REACH: f32 = 60.0;
pub const COAST: u16 = u16::MAX;

/// One shared boundary piece. `right` is [`COAST`] where only one country uses it.
#[derive(Clone, Copy)]
pub struct Segment {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub previous: [f32; 2],
    pub next: [f32; 2],
    pub left: u16,
    pub right: u16,
}
/// Shared polygon edges appear once, grouped by the ring that introduced them.
pub struct Borders {
    pub segments: Vec<Segment>,
    pub sections: Vec<(std::ops::Range<u32>, [f32; 4])>,
}
impl Borders {
    /// Endpoints are returned in Miller space.
    pub fn new(atlas: &Atlas, lod: usize) -> Self {
        let mut seen: HashMap<[u32; 4], usize> = HashMap::new();
        let mut segments: Vec<Segment> = Vec::new();
        let mut sections = Vec::new();
        for (index, country) in atlas.countries.iter().enumerate() {
            for mesh in &country.lods[lod] {
                let start = segments.len() as u32;
                for ring in &mesh.rings {
                    let n = ring.len() - 1;
                    let at = |i: usize| [ring[i % n][0], miller(ring[i % n][1])];
                    for i in 0..n {
                        let (p, q) = (ring[i], ring[i + 1]);
                        // The antimeridian cut is a seam in the data, not a coast.
                        if p == q || (p[0].abs() > 179.98 && q[0].abs() > 179.98) {
                            continue;
                        }
                        let (p, q) = (p.map(f32::to_bits), q.map(f32::to_bits));
                        let key = if p < q {
                            [p[0], p[1], q[0], q[1]]
                        } else {
                            [q[0], q[1], p[0], p[1]]
                        };
                        if let Some(&first) = seen.get(&key) {
                            segments[first].right = index as u16;
                            continue;
                        }
                        seen.insert(key, segments.len());
                        segments.push(Segment {
                            a: at(i),
                            b: at(i + 1),
                            previous: at(i + n - 1),
                            next: at(i + 2),
                            left: index as u16,
                            right: COAST,
                        });
                    }
                }
                if segments.len() as u32 > start {
                    sections.push((start..segments.len() as u32, mesh.bounds));
                }
            }
        }
        Self { segments, sections }
    }
    pub fn neighbours(&self) -> Vec<(u16, u16)> {
        self.segments
            .iter()
            .filter(|s| s.right != COAST && s.left != s.right)
            .map(|s| (s.left.min(s.right), s.left.max(s.right)))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

/// Feature index of the government each map feature is shown with.
pub fn owners(atlas: &Atlas, territories: Option<&BTreeMap<String, String>>) -> Vec<u16> {
    let index: BTreeMap<&str, u16> = atlas
        .countries
        .iter()
        .enumerate()
        .map(|(i, c)| (c.code.as_str(), i as u16))
        .collect();
    atlas
        .countries
        .iter()
        .enumerate()
        .map(|(i, c)| {
            territories
                .and_then(|t| t.get(&c.code))
                .and_then(|code| index.get(code.as_str()).copied())
                .unwrap_or(i as u16)
        })
        .collect()
}

pub struct Field {
    pub width: usize,
    pub height: usize,
    /// Feature index + 1 per texel; zero is water.
    pub ids: Vec<u16>,
    /// Border and signed coast distance in degrees, as half floats. Emptied on upload.
    pub distances: Mutex<Vec<[u16; 2]>>,
    /// 1024×512 plate carrée: masked land colour average, ocean brightness in alpha.
    pub ground: Mutex<Vec<u8>>,
    pub labels: Vec<super::labels::Fit>,
}
impl Field {
    pub fn build(atlas: &Atlas, names: &super::labels::Names, width: usize) -> Self {
        let height = width / 2;
        let borders = Borders::new(atlas, 2);
        let ids = rasterise(atlas, width, height);
        let same = |s: &Segment| {
            s.right != COAST && names.owners[s.left as usize] == names.owners[s.right as usize]
        };
        let foreign: Vec<_> = borders
            .segments
            .iter()
            .filter(|s| s.right != COAST && !same(s))
            .map(|s| to_texels(s, width))
            .collect();
        // Specks of land get no waterlines of their own; they would crowd open sea.
        let coast: Vec<_> = borders
            .sections
            .iter()
            .filter(|(_, b)| (b[2] - b[0]).max(b[3] - b[1]) > 0.55)
            .flat_map(|(range, _)| &borders.segments[range.start as usize..range.end as usize])
            .filter(|s| s.right == COAST)
            .map(|s| to_texels(s, width))
            .collect();
        let (foreign, coast) = std::thread::scope(|scope| {
            let a = scope.spawn(|| distance(&foreign, width, height));
            let b = distance(&coast, width, height);
            (a.join().expect("border distance"), b)
        });
        let unit = 360.0 / width as f32;
        let distances = ids
            .iter()
            .zip(foreign.iter().zip(&coast))
            .map(|(id, (f, c))| {
                let sign = if *id == 0 { -unit } else { unit };
                [half(f * unit), half(c * sign)]
            })
            .collect();
        let labels = super::labels::fit_all(atlas, names, &ids, width);
        Self {
            width,
            height,
            ids,
            distances: Mutex::new(distances),
            ground: Mutex::new(Vec::new()),
            labels,
        }
    }
    pub fn id_at(&self, longitude: f32, y: f32) -> u16 {
        let x = ((longitude + 180.0) / 360.0 * self.width as f32).floor() as i64;
        let row = ((FIELD_TOP - y) / FIELD_SPAN * self.height as f32).floor();
        if row < 0.0 || row >= self.height as f32 {
            return 0;
        }
        self.ids[row as usize * self.width + x.rem_euclid(self.width as i64) as usize]
    }
    /// Average terrain on each side of the coast, so relief can be separated from land cover.
    pub fn sample_ground(&self, root: &Path, manifest: &Manifest) -> Result<(), String> {
        let (w, h) = (1024usize, 512usize);
        let mut land = vec![[0.0f32; 4]; w * h];
        let mut sea = vec![[0.0f32; 4]; w * h];
        for tile in 0..2u32 {
            let key = TileKey {
                level: 0,
                x: tile,
                y: 0,
            };
            let image = image::load_from_memory_with_format(
                &checked_read(root, &key.file(), manifest)?,
                image::ImageFormat::Jpeg,
            )
            .map_err(|e| e.to_string())?
            .into_rgb8();
            for y in 0..h {
                for x in 0..512 {
                    let gx = x + tile as usize * 512;
                    let longitude = (gx as f32 + 0.5) / w as f32 * 360.0 - 180.0;
                    let m = miller(90.0 - (y as f32 + 0.5) / h as f32 * 180.0);
                    let p = image.get_pixel(x as u32 + 1, y as u32 + 1).0;
                    let c = p.map(|v| f32::from(v) / 255.0);
                    let near_water = [-0.3, 0.3].iter().any(|d| {
                        self.id_at(longitude + d, m) == 0 || self.id_at(longitude, m + d) == 0
                    });
                    if self.id_at(longitude, m) == 0 {
                        sea[y * w + gx] = [c[0], c[1], c[2], 1.0];
                    } else {
                        // Coarse shoreline texels already contain sea colour.
                        let weight = if near_water { 0.02 } else { 1.0 };
                        land[y * w + gx] = [c[0] * weight, c[1] * weight, c[2] * weight, weight];
                    }
                }
            }
        }
        for _ in 0..2 {
            land = blur(&land, w, h, 5);
            sea = blur(&sea, w, h, 8);
        }
        let mut out = Vec::with_capacity(w * h * 4);
        for (l, s) in land.iter().zip(&sea) {
            for channel in &l[..3] {
                let v = if l[3] > 1e-6 { channel / l[3] } else { 0.45 };
                out.push((v * 255.0) as u8);
            }
            let light = (s[0] * 0.3 + s[1] * 0.59 + s[2] * 0.11) / s[3].max(1e-6);
            out.push(if s[3] > 1e-6 {
                (light * 255.0) as u8
            } else {
                90
            });
        }
        *self.ground.lock().unwrap() = out;
        Ok(())
    }
}
fn blur(source: &[[f32; 4]], w: usize, h: usize, radius: usize) -> Vec<[f32; 4]> {
    let pass = |src: &[[f32; 4]], horizontal: bool| {
        let mut out = vec![[0.0f32; 4]; w * h];
        let r = radius as isize;
        for y in 0..h as isize {
            for x in 0..w as isize {
                let mut sum = [0.0f32; 4];
                for d in -r..=r {
                    let (sx, sy) = if horizontal {
                        ((x + d).rem_euclid(w as isize), y)
                    } else {
                        (x, (y + d).clamp(0, h as isize - 1))
                    };
                    let p = src[(sy * w as isize + sx) as usize];
                    for i in 0..4 {
                        sum[i] += p[i];
                    }
                }
                out[(y * w as isize + x) as usize] = sum.map(|v| v / (2 * r + 1) as f32);
            }
        }
        out
    };
    pass(&pass(source, true), false)
}
fn to_texels(s: &Segment, width: usize) -> [f32; 4] {
    let k = width as f32 / 360.0;
    [
        (s.a[0] + 180.0) * k,
        (FIELD_TOP - s.a[1]) * k,
        (s.b[0] + 180.0) * k,
        (FIELD_TOP - s.b[1]) * k,
    ]
}
/// Even-odd scanline fill at texel centres.
fn rasterise(atlas: &Atlas, width: usize, height: usize) -> Vec<u16> {
    let mut ids = vec![0u16; width * height];
    let k = width as f32 / 360.0;
    let mut crossings: Vec<Vec<f32>> = vec![Vec::new(); height];
    for (index, country) in atlas.countries.iter().enumerate() {
        for mesh in &country.lods[2] {
            let (mut top, mut bottom) = (height, 0usize);
            for ring in &mesh.rings {
                for pair in ring.windows(2) {
                    let [p, q] = [pair[0], pair[1]]
                        .map(|p| [(p[0] + 180.0) * k, (FIELD_TOP - miller(p[1])) * k]);
                    let (lo, hi) = if p[1] < q[1] { (p, q) } else { (q, p) };
                    let first = (lo[1] - 0.5).ceil().max(0.0) as usize;
                    let last = (hi[1] - 0.5).ceil().max(0.0).min(height as f32) as usize;
                    for (row, list) in crossings.iter_mut().enumerate().take(last).skip(first) {
                        let t = (row as f32 + 0.5 - lo[1]) / (hi[1] - lo[1]);
                        list.push(lo[0] + (hi[0] - lo[0]) * t);
                        top = top.min(row);
                        bottom = bottom.max(row + 1);
                    }
                }
            }
            for (row, list) in crossings.iter_mut().enumerate().take(bottom).skip(top) {
                list.sort_by(f32::total_cmp);
                for span in list.as_chunks::<2>().0 {
                    let from = (span[0] - 0.5).ceil().max(0.0) as usize;
                    let to = ((span[1] - 0.5).ceil().max(0.0) as usize).min(width);
                    if from < to {
                        ids[row * width + from..row * width + to].fill(index as u16 + 1);
                    }
                }
                list.clear();
            }
        }
    }
    ids
}
/// Exact distance to the nearest segment, propagated by two raster sweeps.
/// Texels carry the identity of their nearest segment, so subpixel shape survives.
fn distance(segments: &[[f32; 4]], width: usize, height: usize) -> Vec<f32> {
    const NONE: u32 = u32::MAX;
    let reach = REACH * width as f32 / 4096.0;
    let mut near = vec![NONE; width * height];
    let mut best = vec![reach * reach; width * height];
    let w = width as f32;
    let measure = |id: u32, x: usize, y: usize| {
        let [ax, ay, bx, by] = segments[id as usize];
        let (mut px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        if px - ax > w * 0.5 {
            px -= w;
        } else if ax - px > w * 0.5 {
            px += w;
        }
        let (dx, dy) = (bx - ax, by - ay);
        let t =
            (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
        let (ex, ey) = (px - ax - dx * t, py - ay - dy * t);
        ex * ex + ey * ey
    };
    for (id, s) in segments.iter().enumerate() {
        let steps = ((s[2] - s[0]).abs().max((s[3] - s[1]).abs()) * 2.0)
            .ceil()
            .max(1.0);
        for i in 0..=steps as usize {
            let t = i as f32 / steps;
            let x = (s[0] + (s[2] - s[0]) * t).floor() as i64;
            let y = (s[1] + (s[3] - s[1]) * t).floor() as i64;
            for (ox, oy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let yy = y + oy;
                if yy < 0 || yy >= height as i64 {
                    continue;
                }
                let xx = (x + ox).rem_euclid(width as i64) as usize;
                let at = yy as usize * width + xx;
                let d = measure(id as u32, xx, yy as usize);
                if d < best[at] {
                    best[at] = d;
                    near[at] = id as u32;
                }
            }
        }
    }
    let mut relax = |x: usize, y: usize, nx: i64, ny: usize| {
        let other = near[ny * width + nx.rem_euclid(width as i64) as usize];
        let at = y * width + x;
        if other != NONE && other != near[at] {
            let d = measure(other, x, y);
            if d < best[at] {
                best[at] = d;
                near[at] = other;
            }
        }
    };
    for round in 0..2 {
        for step in 0..height {
            let y = if round == 0 { step } else { height - 1 - step };
            let row = if round == 0 {
                y.checked_sub(1)
            } else {
                (y + 1 < height).then_some(y + 1)
            };
            if let Some(row) = row {
                for x in 0..width {
                    for d in -1..=1 {
                        relax(x, y, x as i64 + d, row);
                    }
                }
            }
            // Twice around the wrap, so distances cross the antimeridian.
            for x in 0..width + 64 {
                relax(x % width, y, (x % width) as i64 - 1, y);
            }
            for x in (0..width + 64).rev() {
                relax(x % width, y, (x % width) as i64 + 1, y);
            }
        }
    }
    best.into_iter().map(f32::sqrt).collect()
}
/// IEEE half for the small finite magnitudes used here.
fn half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32 - 112;
    if exponent <= 0 {
        return sign;
    }
    sign | (((exponent as u32) << 10) | ((bits >> 13) & 0x3ff)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    fn unhalf(v: u16) -> f32 {
        let sign = if v & 0x8000 == 0 { 1.0 } else { -1.0 };
        let e = i32::from((v >> 10) & 31);
        if e == 0 {
            return 0.0;
        }
        sign * (1.0 + f32::from(v & 0x3ff) / 1024.0) * 2f32.powi(e - 15)
    }
    #[test]
    fn miller_round_trips_and_half_floats_keep_small_distances() {
        for latitude in [-60.0, -12.5, 0.0, 48.8, 83.0] {
            assert!((unmiller(miller(latitude)) - latitude).abs() < 0.001);
        }
        for v in [0.0, 0.01, -0.37, 4.9, -5.25] {
            assert!((unhalf(half(v)) - v).abs() < 0.005, "{v}");
        }
    }
    #[test]
    fn field_signs_coasts_measures_borders_and_ignores_territory_and_seam_edges() {
        let (atlas, _, _) = Atlas::load().unwrap();
        let content = sim_core::Content::grand_strategy_bundled().unwrap();
        let names = crate::map::labels::Names::new(&atlas, &content);
        let field = Field::build(&atlas, &names, 1024);
        let at = |longitude: f32, latitude: f32| {
            let x = ((longitude + 180.0) / 360.0 * 1024.0) as usize;
            let y = ((FIELD_TOP - miller(latitude)) / FIELD_SPAN * 512.0) as usize;
            let i = y * 1024 + x;
            let d = field.distances.lock().unwrap()[i];
            (field.ids[i], unhalf(d[0]), unhalf(d[1]))
        };
        let code = |id: u16| atlas.countries[id as usize - 1].code.as_str();
        let (id, border, coast) = at(2.35, 47.0);
        assert_eq!(code(id), "FRA");
        assert!(border > 2.0 && coast > 2.0, "{border} {coast}");
        assert_eq!(at(-30.0, 30.0).0, 0);
        assert!(at(-30.0, 30.0).2 < -4.0);
        let (id, border, _) = at(7.0, 48.6);
        assert_eq!(code(id), "FRA");
        assert!(border < 1.3, "{border}");
        // Hong Kong is shown with China: its land boundary is not foreign.
        assert!(at(114.1, 22.6).1 > 3.0);
        // Chukotka continues across the antimeridian without a false shore.
        assert!(at(179.6, 68.3).2 > 0.4, "{:?}", at(179.6, 68.3));
        let shared = Borders::new(&atlas, 0).neighbours();
        let index =
            |code: &str| atlas.countries.iter().position(|c| c.code == code).unwrap() as u16;
        let (a, b) = (index("FRA"), index("DEU"));
        assert!(shared.contains(&(a.min(b), a.max(b))));
        assert!(!shared.contains(&(index("GBR").min(a), index("GBR").max(a))));
    }
}
