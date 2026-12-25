//! Small models of cities, painted once each into a picture: real boxes, roofs and
//! cylinders seen from the south at a slant, with a fixed sun, cast shadows and
//! softened corners. No engine types here: a plan goes in, pixels come out.
//!
//! Buildings are types of their region, never copies of real landmarks.

/// How streets and houses look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Europe,
    NorthAmerica,
    LatinAmerica,
    Africa,
    MiddleEast,
    SouthAsia,
    SoutheastAsia,
    EastAsia,
    Eurasia,
    Oceania,
}
/// What decides the picture. Equal plans give equal pictures.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Plan {
    pub seed: u64,
    pub style: Style,
    /// Size of the built-up area in tenths of a house plot; see [`extent`].
    pub size: i32,
    /// Share of buildings in ruins, 0 through 10.
    pub ruin: i32,
    pub capital: bool,
    /// Compass bearing of the water's edge, when the city lies on one.
    pub water: Option<i32>,
    /// Cranes and ships, 0 through 4.
    pub docks: i32,
    pub works: Works,
    /// Building sites, 0 through 3.
    pub sites: i32,
}
/// Industry around the city, each 0 through 3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Works {
    pub halls: i32,
    pub tanks: i32,
    pub mines: i32,
    pub silos: i32,
    pub furnaces: i32,
    pub power: i32,
}
/// A finished picture at three sizes, largest first: width, height and premultiplied RGBA.
pub struct Picture {
    pub levels: Vec<(usize, usize, Vec<u8>)>,
    /// Half width and height above and below the middle of the city, in plots.
    pub half: f32,
    pub up: f32,
    pub down: f32,
}

/// Radius of the built-up area in plots, by people.
pub fn extent(people: i64) -> f32 {
    let thousands = (people as f32 / 1000.0).max(1.0);
    (2.4 + 2.15 * thousands.powf(0.28)).clamp(4.0, 28.0)
}

const RES: f32 = 5.0;
const SAMPLES: usize = 3;
/// Slant of the view: sine and cosine of its height above the ground.
const SIN: f32 = 0.64;
const COS: f32 = 0.768;
const SUN: V = V(-0.70, 0.30, 0.65);

#[derive(Clone, Copy, Debug)]
struct V(f32, f32, f32);
impl V {
    fn dot(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    fn minus(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    fn cross(self, o: V) -> V {
        V(
            self.1 * o.2 - self.2 * o.1,
            self.2 * o.0 - self.0 * o.2,
            self.0 * o.1 - self.1 * o.0,
        )
    }
    fn unit(self) -> V {
        let n = self.dot(self).sqrt().max(1e-6);
        V(self.0 / n, self.1 / n, self.2 / n)
    }
}
type Rgb = [f32; 3];
#[derive(Clone, Copy, PartialEq)]
enum Skin {
    Plain,
    /// Rows of windows.
    Rooms,
    Glass,
    Glow,
}
struct Face {
    at: V,
    normal: V,
    color: Rgb,
    skin: Skin,
}
struct Dice(u64);
impl Dice {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    /// 0 up to 1.
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / 16_777_216.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[((self.roll() * all.len() as f32) as usize).min(all.len() - 1)]
    }
}
fn cell(seed: u64, i: i32, j: i32) -> Dice {
    Dice::new(
        seed ^ (i as u32 as u64).wrapping_mul(0x1000_0000_01b3)
            ^ (j as u32 as u64).wrapping_mul(0x00c2_b2ae_3d27_d4eb),
    )
}
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn times(a: Rgb, k: f32) -> Rgb {
    a.map(|v| v * k)
}
const fn hex(v: u32) -> Rgb {
    [
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    ]
}

/// Triangles waiting to be painted.
#[derive(Default)]
struct Scene {
    points: Vec<[V; 3]>,
    faces: Vec<Face>,
    owner: Vec<u32>,
}
impl Scene {
    fn polygon(&mut self, points: &[V], color: Rgb, skin: Skin) {
        let normal = points[1]
            .minus(points[0])
            .cross(points[2].minus(points[0]))
            .unit();
        let id = self.faces.len() as u32;
        self.faces.push(Face {
            at: points[0],
            normal,
            color,
            skin,
        });
        for i in 1..points.len() - 1 {
            self.points.push([points[0], points[i], points[i + 1]]);
            self.owner.push(id);
        }
    }
    /// Walls over any footprint, drawn so that normals point outwards.
    fn walls(&mut self, foot: &[(f32, f32)], z0: f32, z1: f32, color: Rgb, skin: Skin) {
        for i in 0..foot.len() {
            let (a, b) = (foot[i], foot[(i + 1) % foot.len()]);
            self.polygon(
                &[
                    V(a.0, a.1, z0),
                    V(a.0, a.1, z1),
                    V(b.0, b.1, z1),
                    V(b.0, b.1, z0),
                ],
                color,
                skin,
            );
        }
    }
    fn lid(&mut self, foot: &[(f32, f32)], z: f32, color: Rgb) {
        let p: Vec<V> = foot.iter().rev().map(|p| V(p.0, p.1, z)).collect();
        self.polygon(&p, color, Skin::Plain);
    }
    #[allow(clippy::too_many_arguments)]
    fn block(&mut self, b: Spot, z0: f32, h: f32, wall: Rgb, roof: Rgb, skin: Skin) {
        let foot = b.corners();
        self.walls(&foot, z0, z0 + h, wall, skin);
        self.lid(&foot, z0 + h, roof);
    }
    /// A house under a ridge along its longer side.
    fn gable(&mut self, b: Spot, h: f32, rise: f32, wall: Rgb, roof: Rgb) {
        let b = if b.w >= b.d { b } else { b.turned() };
        let foot = b.corners();
        self.walls(&foot, 0.0, h, wall, Skin::Rooms);
        let [p, q, r, s] = foot.map(|p| V(p.0, p.1, h));
        let mid = |a: V, b: V| V((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, h + rise);
        // Corners run round the footprint; the ridge joins the two short sides.
        let (u, v) = (mid(q, r), mid(s, p));
        self.polygon(&[p, v, u, q], roof, Skin::Plain);
        self.polygon(&[r, u, v, s], roof, Skin::Plain);
        self.polygon(&[q, u, r], wall, Skin::Plain);
        self.polygon(&[s, v, p], wall, Skin::Plain);
    }
    /// A pyramid, spire or tent roof.
    fn peak(&mut self, b: Spot, z: f32, rise: f32, color: Rgb) {
        let foot = b.corners();
        let top = V(b.x, b.y, z + rise);
        for i in 0..4 {
            let (a, c) = (foot[i], foot[(i + 1) % 4]);
            self.polygon(&[V(a.0, a.1, z), top, V(c.0, c.1, z)], color, Skin::Plain);
        }
    }
    /// A round body with the given radius at each height.
    fn round(&mut self, x: f32, y: f32, rings: &[(f32, f32)], color: Rgb) {
        const N: usize = 16;
        let at = |k: usize, r: f32| {
            let a = -(k as f32) / N as f32 * std::f32::consts::TAU;
            (x + a.cos() * r, y + a.sin() * r)
        };
        for w in rings.windows(2) {
            let ((r0, z0), (r1, z1)) = (w[0], w[1]);
            for k in 0..N {
                let (a, b) = (at(k, r0), at(k + 1, r0));
                let (c, d) = (at(k + 1, r1), at(k, r1));
                self.polygon(
                    &[
                        V(a.0, a.1, z0),
                        V(d.0, d.1, z1),
                        V(c.0, c.1, z1),
                        V(b.0, b.1, z0),
                    ],
                    color,
                    Skin::Plain,
                );
            }
        }
        if let Some((r, z)) = rings.last().filter(|(r, _)| *r > 0.05) {
            let foot: Vec<_> = (0..N).map(|k| at(k, *r)).collect();
            self.lid(&foot, *z, times(color, 0.95));
        }
    }
    fn dome(&mut self, x: f32, y: f32, z: f32, r: f32, tall: f32, color: Rgb) {
        let rings: Vec<_> = (0..=5)
            .map(|i| {
                let a = i as f32 / 5.0 * std::f32::consts::FRAC_PI_2;
                (r * a.cos(), z + r * tall * a.sin())
            })
            .collect();
        self.round(x, y, &rings, color);
    }
    /// A thin beam between two points, thick enough to be seen from every side.
    fn beam(&mut self, a: V, b: V, t: f32, color: Rgb) {
        for (dx, dz) in [(t, 0.0), (0.0, t)] {
            let o = V(dx, 0.0, dz);
            let p = [
                a,
                b,
                V(b.0 + o.0, b.1 + o.1, b.2 + o.2),
                V(a.0 + o.0, a.1 + o.1, a.2 + o.2),
            ];
            self.polygon(&p, color, Skin::Plain);
        }
    }
}
/// A rectangle on the ground.
#[derive(Clone, Copy)]
struct Spot {
    x: f32,
    y: f32,
    w: f32,
    d: f32,
    /// Direction of its width.
    dir: (f32, f32),
}
impl Spot {
    fn corners(self) -> [(f32, f32); 4] {
        let (c, s) = self.dir;
        let (w, d) = (self.w / 2.0, self.d / 2.0);
        [(-w, -d), (-w, d), (w, d), (w, -d)]
            .map(|(u, v)| (self.x + u * c - v * s, self.y + u * s + v * c))
    }
    fn turned(self) -> Self {
        Self {
            w: self.d,
            d: self.w,
            dir: (-self.dir.1, self.dir.0),
            ..self
        }
    }
    /// A smaller rectangle inside: middle and size as shares of this one.
    fn part(self, u: f32, v: f32, w: f32, d: f32) -> Self {
        let (c, s) = self.dir;
        let (u, v) = (u * self.w, v * self.d);
        Self {
            x: self.x + u * c - v * s,
            y: self.y + u * s + v * c,
            w: self.w * w,
            d: self.d * d,
            dir: self.dir,
        }
    }
}

const PITCH: f32 = 3.9;
const STREET: f32 = 0.85;
struct Town<'a> {
    plan: &'a Plan,
    size: f32,
    dir: (f32, f32),
    /// Unit vector towards the water and how far the quay is.
    water: Option<((f32, f32), f32)>,
    /// Direction of the industrial quarter.
    yard: (f32, f32),
    scene: Scene,
    /// Land taken by large plants: middle and radius.
    taken: Vec<(f32, f32, f32)>,
}
const CONCRETE: Rgb = hex(0xa9a69e);
const STEEL: Rgb = hex(0x8d979f);
const CHAR: Rgb = hex(0x3a3532);

impl Town<'_> {
    fn dry(&self, x: f32, y: f32, margin: f32) -> bool {
        self.water
            .is_none_or(|((u, v), q)| x * u + y * v < q - margin)
    }
    fn free(&self, x: f32, y: f32, r: f32) -> bool {
        self.dry(x, y, r + 0.3)
            && self
                .taken
                .iter()
                .all(|(a, b, s)| (a - x).hypot(b - y) > r + s)
    }
    fn edge(&self, x: f32, y: f32) -> f32 {
        let a = y.atan2(x);
        let s = (self.plan.seed % 628) as f32 / 100.0;
        let wave = 0.10 * (3.0 * a + s).sin() + 0.07 * (5.0 * a - 2.0 * s).sin();
        self.size * (0.93 + wave)
    }
    fn wall(&self, dice: &mut Dice) -> Rgb {
        let all: &[u32] = match self.plan.style {
            Style::Europe => &[0xd8cbb2, 0xcfc0a4, 0xc9b79c, 0xdcd3c3, 0xb9a48c, 0xc4a98c],
            Style::NorthAmerica => &[0xb8a493, 0x9c6b55, 0xc7c0b4, 0xa89f94, 0xcbbfa9, 0x8d7466],
            Style::LatinAmerica => &[0xe0d6c4, 0xd9b48f, 0xc98768, 0xe3dccd, 0xbfa58b, 0xd7c08e],
            Style::Africa => &[0xc9ab84, 0xd3bd99, 0xb98f69, 0xd9cdb6, 0xa98363],
            Style::MiddleEast => &[0xdac8a4, 0xe2d4b6, 0xcfb88f, 0xe6dcc4, 0xc7ae84],
            Style::SouthAsia => &[0xd9c5a0, 0xc79a78, 0xe0d8c6, 0xb9a287, 0xcdaf87, 0xa8b0a4],
            Style::SoutheastAsia => &[0xdfd8c9, 0xcdbda2, 0xd8c6a6, 0xbfb5a5, 0xc9a98b],
            Style::EastAsia => &[0xcfcac0, 0xd9d4ca, 0xbdb9b2, 0xc9bfae, 0xb3aca2],
            Style::Eurasia => &[0xcac5b8, 0xbab5a9, 0xd2cab7, 0xb0aba2, 0xc6b9a0],
            Style::Oceania => &[0xd9d3c6, 0xc9bca6, 0xb79d88, 0xe0dacd],
        };
        let k = dice.range(0.88, 1.06);
        times(hex(dice.pick(all)), k)
    }
    fn tiles(&self, dice: &mut Dice) -> Rgb {
        let all: &[u32] = match self.plan.style {
            Style::Europe => &[
                0xa05c45, 0xa9634c, 0x8f5444, 0x86604f, 0x5d6169, 0x6d6a68, 0x99705a,
            ],
            Style::NorthAmerica => &[0x5e5a58, 0x6e625a, 0x77716b, 0x5b6067, 0x7d5a4a],
            Style::LatinAmerica => &[0xb5694a, 0xa45c42, 0xb98263, 0x9d8d7f],
            Style::Africa => &[0x9a7058, 0x8b8f92, 0xa2664a, 0xa9a59d, 0x7c8890],
            Style::MiddleEast => &[0xd6c6a6, 0xcbb994, 0xdfd2b6],
            Style::SouthAsia => &[0xb7a58c, 0xa58a72, 0xc2b7a4, 0x9c6e58],
            Style::SoutheastAsia => &[0xb06045, 0xa3563f, 0x8f6a55, 0x6c7a86],
            Style::EastAsia => &[0x6d7278, 0x7d8085, 0x8d8a84, 0x5f6a74],
            Style::Eurasia => &[0x74706a, 0x7f7a74, 0x68706c, 0x8a5a48],
            Style::Oceania => &[0xa65f49, 0x7a7e82, 0x8c6a58, 0x9aa0a3],
        };
        times(hex(dice.pick(all)), dice.range(0.9, 1.08))
    }
    fn glass(&self, dice: &mut Dice) -> Rgb {
        times(
            hex(dice.pick(&[0x6f8ea3, 0x7f9aa9, 0x5f7f98, 0x8ea3ab, 0x6a8590, 0x9c9a90])),
            dice.range(0.85, 1.1),
        )
    }
    /// An office or block of flats, with a set-back top when it is tall.
    fn tower(&mut self, b: Spot, h: f32, dice: &mut Dice, modern: bool) {
        let (wall, skin) = if modern {
            (self.glass(dice), Skin::Glass)
        } else {
            (self.wall(dice), Skin::Rooms)
        };
        let roof = mix(wall, hex(0x6b6a68), 0.6);
        if h > 4.5 && dice.roll() < 0.6 {
            let low = h * dice.range(0.55, 0.8);
            self.scene.block(b, 0.0, low, wall, roof, skin);
            let top = b.part(0.0, 0.0, 0.66, 0.66);
            self.scene.block(top, low, h - low, wall, roof, skin);
            if h > 8.0 && dice.roll() < 0.6 {
                let mast = b.part(0.0, 0.0, 0.1, 0.1);
                self.scene.peak(mast, h, h * 0.22, STEEL);
            }
        } else {
            self.scene.block(b, 0.0, h, wall, roof, skin);
            // Lift housing on the roof.
            let up = b.part(0.15, -0.1, 0.35, 0.3);
            self.scene
                .block(up, h, 0.28, times(roof, 0.9), times(roof, 1.1), Skin::Plain);
        }
    }
    /// What is left of a building.
    fn rubble(&mut self, b: Spot, h: f32, dice: &mut Dice) {
        let wall = mix(CHAR, self.wall(dice), 0.25);
        for (u, v) in [(-0.25, -0.25), (0.25, -0.2), (-0.2, 0.25), (0.28, 0.24)] {
            if dice.roll() < 0.75 {
                let part = b.part(u, v, 0.42, 0.42);
                let left = (h * dice.range(0.05, 0.55)).clamp(0.12, 3.0);
                self.scene.block(part, 0.0, left, wall, CHAR, Skin::Plain);
            }
        }
    }
    fn trees(&mut self, b: Spot, n: usize, dice: &mut Dice) {
        for _ in 0..n {
            let (u, v) = (dice.range(-0.45, 0.45), dice.range(-0.45, 0.45));
            let p = b.part(u, v, 1.0, 1.0);
            let r = dice.range(0.26, 0.46);
            let green = match self.plan.style {
                Style::MiddleEast => hex(0x5f7046),
                Style::Africa => hex(0x5a7440),
                _ => hex(0x46653f),
            };
            let green = times(green, dice.range(0.8, 1.15));
            self.scene.round(
                p.x,
                p.y,
                &[(r * 0.7, 0.1), (r, 0.45), (r * 0.65, 0.85), (0.0, 1.05)],
                green,
            );
        }
    }
    /// One city block. `mid` is 1 in the centre and falls to 0 at the edge.
    fn quarter(&mut self, b: Spot, mid: f32, dice: &mut Dice) {
        use Style::*;
        let style = self.plan.style;
        let grand = ((self.size - 8.0) / 16.0).clamp(0.0, 1.3);
        let ruined = dice.roll() < self.plan.ruin as f32 / 10.0;
        if ruined {
            for (u, v) in [(-0.25, -0.25), (0.25, 0.25), (0.25, -0.25), (-0.25, 0.25)] {
                let h = 1.0 + 5.0 * mid * grand;
                self.rubble(b.part(u, v, 0.42, 0.42), h, dice);
            }
            return;
        }
        if dice.roll() < 0.085 {
            self.trees(b, 9, dice);
            return;
        }
        // How far up the centre goes, and how much of it is glass.
        let (peak, modern) = match style {
            Europe => (3.6, 0.30),
            NorthAmerica => (12.5, 0.75),
            LatinAmerica => (7.5, 0.35),
            Africa => (5.0, 0.35),
            MiddleEast => (7.0, 0.55),
            SouthAsia => (5.5, 0.30),
            SoutheastAsia => (9.0, 0.55),
            EastAsia => (11.0, 0.55),
            Eurasia => (5.5, 0.30),
            Oceania => (8.0, 0.65),
        };
        let core = (mid * 1.5 - 0.35).clamp(0.0, 1.0) * grand;
        if dice.roll() < core * if style == Europe { 0.34 } else { 0.95 } {
            let h = 2.2 + peak * core * dice.range(0.35, 1.0).powf(1.3);
            let glass = dice.roll() < modern;
            if dice.roll() < 0.5 {
                self.tower(b.part(0.0, 0.0, 0.72, 0.72), h, dice, glass);
            } else {
                self.tower(b.part(-0.24, 0.0, 0.42, 0.8), h, dice, glass);
                let other = h * dice.range(0.4, 0.8);
                self.tower(b.part(0.26, 0.05, 0.4, 0.62), other, dice, false);
            }
            return;
        }
        let dense = 0.4 + 0.6 * mid;
        match style {
            // Long slabs in rows.
            EastAsia | Eurasia if dice.roll() < 0.45 + 0.35 * grand.min(1.0) => {
                let tall = if style == EastAsia { 3.2 } else { 1.9 };
                let h = tall * dice.range(0.7, 1.1) * (0.55 + 0.45 * dense) * (0.7 + 0.3 * grand);
                let (wall, roof) = (self.wall(dice), self.tiles(dice));
                for v in [-0.34, 0.0, 0.34] {
                    let row = b.part(0.0, v, 0.92, 0.17);
                    self.scene.block(row, 0.0, h, wall, roof, Skin::Rooms);
                }
            }
            // Closed blocks round a yard.
            Europe if dice.roll() < 0.35 + 0.5 * mid => {
                let h = 1.15 + 0.8 * mid + dice.range(0.0, 0.25);
                let roof = self.tiles(dice);
                for (u, v, w, d) in [
                    (0.0, -0.36, 0.98, 0.27),
                    (0.0, 0.36, 0.98, 0.27),
                    (-0.36, 0.0, 0.27, 0.48),
                    (0.36, 0.0, 0.27, 0.48),
                ] {
                    let wall = self.wall(dice);
                    let roof = times(roof, dice.range(0.92, 1.08));
                    self.scene.gable(b.part(u, v, w, d), h, 0.42, wall, roof);
                }
            }
            // Flat houses round a courtyard.
            MiddleEast if dice.roll() < 0.6 => {
                let wall = self.wall(dice);
                let h = dice.range(0.8, 1.2) + mid * 0.7;
                for (u, v, w, d) in [
                    (0.0, -0.34, 0.96, 0.3),
                    (0.0, 0.34, 0.96, 0.3),
                    (-0.34, 0.0, 0.3, 0.5),
                    (0.34, 0.0, 0.3, 0.5),
                ] {
                    let h = h * dice.range(0.8, 1.15);
                    let part = b.part(u, v, w, d);
                    self.scene
                        .block(part, 0.0, h, wall, times(wall, 1.04), Skin::Rooms);
                }
            }
            _ => {
                // Separate houses, close together or in gardens.
                let (n, pitched, height) = match style {
                    NorthAmerica | Oceania => (2, 0.85, 0.75),
                    Europe => (2, 1.0, 0.85),
                    Eurasia => (2, 0.7, 0.8),
                    LatinAmerica => (3, 0.35, 0.8),
                    SoutheastAsia => (3, 0.65, 0.8),
                    Africa => (3, 0.45, 0.6),
                    SouthAsia => (3, 0.1, 1.0),
                    EastAsia => (3, 0.6, 0.8),
                    MiddleEast => (3, 0.0, 0.85),
                };
                let step = 1.0 / n as f32;
                for i in 0..n {
                    for j in 0..n {
                        if dice.roll() > dense + 0.28 {
                            if dice.roll() < 0.4 {
                                let at = |k: i32| (k as f32 + 0.5) * step - 0.5;
                                self.trees(b.part(at(i), at(j), step, step), 1, dice);
                            }
                            continue;
                        }
                        let at = |k: i32, d: &mut Dice| {
                            (k as f32 + 0.5 + d.range(-0.08, 0.08)) * step - 0.5
                        };
                        let (u, v) = (at(i, dice), at(j, dice));
                        let fill = step * dice.range(0.62, 0.84);
                        let part = b.part(u, v, fill, fill * dice.range(0.72, 1.0));
                        let h = height * dice.range(0.8, 1.35) * (0.85 + 0.7 * mid);
                        let (wall, roof) = (self.wall(dice), self.tiles(dice));
                        if dice.roll() < pitched {
                            self.scene.gable(part, h, 0.34, wall, roof);
                        } else {
                            self.scene
                                .block(part, 0.0, h, wall, mix(wall, roof, 0.7), Skin::Rooms);
                        }
                    }
                }
            }
        }
    }
    /// The building a town is known by: a type of its region.
    fn sight(&mut self, b: Spot, dice: &mut Dice) {
        use Style::*;
        let stone = hex(0xd9cfbb);
        let s = &mut self.scene;
        match self.plan.style {
            Europe | LatinAmerica => {
                let nave = b.part(0.12, 0.0, 0.78, 0.36);
                s.gable(nave, 1.7, 0.8, stone, hex(0x6f5f55));
                for v in [-0.13, 0.13] {
                    let t = b.part(-0.34, v, 0.2, 0.2);
                    s.block(t, 0.0, 3.0, stone, stone, Skin::Rooms);
                    s.peak(t, 3.0, 1.5, hex(0x566067));
                }
            }
            MiddleEast | Africa | SouthAsia if self.plan.style != Africa || dice.roll() < 0.5 => {
                let hall = b.part(0.0, 0.0, 0.62, 0.62);
                let pale = hex(0xe6dfcf);
                s.block(hall, 0.0, 1.3, pale, times(pale, 0.95), Skin::Rooms);
                s.round(b.x, b.y, &[(0.95, 1.3), (0.95, 1.7)], pale);
                let gold = dice.pick(&[hex(0x5f8f92), hex(0xc4a45a), hex(0x7f9aa0)]);
                s.dome(b.x, b.y, 1.7, 0.95, 1.15, gold);
                for (u, v) in [(-0.42, -0.42), (0.42, 0.42), (0.42, -0.42), (-0.42, 0.42)] {
                    let p = b.part(u, v, 1.0, 1.0);
                    let ring = [
                        (0.17, 0.0),
                        (0.14, 3.6),
                        (0.22, 3.7),
                        (0.12, 4.0),
                        (0.0, 4.8),
                    ];
                    s.round(p.x, p.y, &ring, pale);
                }
            }
            Eurasia => {
                let hall = b.part(0.0, 0.0, 0.5, 0.5);
                s.block(hall, 0.0, 1.6, hex(0xe4ded0), hex(0x7c8a80), Skin::Plain);
                for (u, v, r, h) in [
                    (-0.16, -0.16, 0.3, 2.3),
                    (0.16, -0.16, 0.3, 2.3),
                    (0.0, 0.0, 0.46, 2.9),
                    (-0.16, 0.16, 0.3, 2.3),
                    (0.16, 0.16, 0.3, 2.3),
                ] {
                    let p = b.part(u, v, 1.0, 1.0);
                    s.round(p.x, p.y, &[(r * 0.7, 1.6), (r * 0.7, h)], hex(0xe4ded0));
                    let onion = [
                        (r * 0.7, h),
                        (r * 1.1, h + r * 0.7),
                        (r * 0.7, h + r * 1.5),
                        (0.0, h + r * 2.6),
                    ];
                    s.round(p.x, p.y, &onion, hex(0xc9a24a));
                }
            }
            EastAsia | SoutheastAsia => {
                // Stacked roofs.
                let red = hex(0x9a4a38);
                let mut z = 0.0;
                for k in [0.62, 0.48, 0.35, 0.24] {
                    let body = b.part(0.0, 0.0, k * 0.72, k * 0.72);
                    s.block(body, z, 0.75, red, red, Skin::Plain);
                    let eave = b.part(0.0, 0.0, k * 1.15, k * 1.15);
                    s.peak(eave, z + 0.7, 0.55, hex(0x59605f));
                    z += 1.0;
                }
                s.peak(b.part(0.0, 0.0, 0.06, 0.06), z, 1.3, hex(0xc4a45a));
            }
            NorthAmerica | Oceania | Africa => {
                let hall = b.part(0.0, 0.0, 0.84, 0.4);
                s.block(hall, 0.0, 1.5, stone, times(stone, 0.92), Skin::Rooms);
                let t = b.part(0.0, 0.0, 0.2, 0.2);
                s.block(t, 1.5, 2.0, stone, stone, Skin::Rooms);
                s.peak(t, 3.5, 1.4, hex(0x66808a));
            }
            _ => {}
        }
    }
    /// Parliament or palace on a square.
    fn seat(&mut self, b: Spot) {
        let stone = hex(0xe3dccc);
        let s = &mut self.scene;
        s.block(
            b.part(0.0, 0.0, 1.0, 0.42),
            0.0,
            1.3,
            stone,
            hex(0x8c8f90),
            Skin::Rooms,
        );
        s.block(
            b.part(0.0, 0.05, 0.36, 0.62),
            0.0,
            1.8,
            stone,
            hex(0x8c8f90),
            Skin::Rooms,
        );
        s.round(b.x, b.y, &[(0.75, 1.8), (0.75, 2.5)], stone);
        s.dome(b.x, b.y, 2.5, 0.8, 1.1, hex(0x7ea093));
        s.round(
            b.x,
            b.y,
            &[(0.12, 3.3), (0.1, 3.8), (0.0, 4.4)],
            hex(0xc9a24a),
        );
    }
    fn chimney(&mut self, x: f32, y: f32, h: f32) {
        let red = hex(0xa85644);
        let pale = hex(0xd8d2c8);
        self.scene
            .round(x, y, &[(0.3, 0.0), (0.24, h * 0.72)], pale);
        self.scene
            .round(x, y, &[(0.245, h * 0.72), (0.23, h * 0.84)], red);
        self.scene
            .round(x, y, &[(0.235, h * 0.84), (0.21, h)], pale);
    }
    /// A plant of one kind on its own ground.
    fn plant(&mut self, kind: usize, level: i32, b: Spot, dice: &mut Dice) {
        if dice.roll() < self.plan.ruin as f32 / 10.0 {
            for (u, v) in [(-0.25, -0.2), (0.25, 0.2), (0.2, -0.25), (-0.2, 0.25)] {
                self.rubble(b.part(u, v, 0.45, 0.4), 1.6, dice);
            }
            return;
        }
        let big = level as f32;
        match kind {
            // Assembly halls under sawtooth roofs.
            0 => {
                let wall = hex(dice.pick(&[0xa7adb1, 0x9d8f84, 0xb4b2ab]));
                let n = 3 + level;
                self.scene.block(
                    b.part(0.0, 0.1, 0.96, 0.6),
                    0.0,
                    1.0,
                    wall,
                    hex(0x73797d),
                    Skin::Plain,
                );
                for i in 0..n {
                    let u = (i as f32 + 0.5) / n as f32 * 0.96 - 0.48;
                    let row = b.part(u, 0.1, 0.9 / n as f32, 0.6);
                    let f = row.corners().map(|p| V(p.0, p.1, 1.0));
                    let up = |p: V| V(p.0, p.1, 1.55);
                    self.scene.polygon(
                        &[f[1], up(f[1]), up(f[0]), f[0]].map(|p| p),
                        hex(0x9fc0cc),
                        Skin::Glass,
                    );
                    self.scene.polygon(
                        &[f[3], up(f[0]), up(f[1]), f[2]],
                        hex(0x7f868b),
                        Skin::Plain,
                    );
                    self.scene
                        .polygon(&[f[1], up(f[1]), f[2]], wall, Skin::Plain);
                }
                for i in 0..level.min(2) {
                    let p = b.part(-0.3 + 0.25 * i as f32, -0.38, 1.0, 1.0);
                    self.chimney(p.x, p.y, 4.2 + 0.5 * big);
                }
            }
            // Tanks, a column and a flare.
            1 => {
                let n = 3 + level;
                for i in 0..n {
                    let (u, v) = (-0.34 + 0.34 * (i % 3) as f32, -0.02 + 0.36 * (i / 3) as f32);
                    let p = b.part(u, v, 1.0, 1.0);
                    let r = b.w * 0.145;
                    self.scene.round(
                        p.x,
                        p.y,
                        &[(r, 0.0), (r, 0.85), (r * 0.5, 1.0)],
                        hex(dice.pick(&[0xd6d8d6, 0xc7cdd0, 0xbfc4bd])),
                    );
                }
                for (u, h) in [(-0.2, 3.0), (0.0, 3.8), (0.16, 2.4)] {
                    let p = b.part(u, -0.38, 1.0, 1.0);
                    self.scene
                        .round(p.x, p.y, &[(0.26, 0.0), (0.26, h), (0.1, h + 0.2)], STEEL);
                }
                let p = b.part(0.42, -0.4, 1.0, 1.0);
                self.scene
                    .round(p.x, p.y, &[(0.1, 0.0), (0.08, 4.6)], STEEL);
                let flame = [(0.12, 4.6), (0.24, 5.0), (0.0, 5.8)];
                let first = self.scene.faces.len();
                self.scene.round(p.x, p.y, &flame, hex(0xffa646));
                for f in &mut self.scene.faces[first..] {
                    f.skin = Skin::Glow;
                }
            }
            // Winding towers and a heap.
            2 => {
                for i in 0..level.clamp(1, 2) {
                    let p = b.part(-0.25 + 0.42 * i as f32, 0.05, 1.0, 1.0);
                    let (x, y, h) = (p.x, p.y, 3.2);
                    let iron = hex(0x7c5a4c);
                    for (a, c) in [(-0.45, -0.35), (0.45, -0.35), (-0.45, 0.35), (0.45, 0.35)] {
                        self.scene.beam(
                            V(x + a, y + c, 0.0),
                            V(x + a * 0.4, y + c * 0.4, h),
                            0.15,
                            iron,
                        );
                    }
                    self.scene
                        .beam(V(x + 1.7, y - 0.2, 0.2), V(x + 0.1, y, h), 0.17, iron);
                    let top = Spot {
                        x,
                        y,
                        w: 0.75,
                        d: 0.55,
                        dir: b.dir,
                    };
                    self.scene
                        .block(top, h, 0.42, iron, times(iron, 1.2), Skin::Plain);
                    let house = Spot {
                        x: x + 1.9,
                        y: y - 0.2,
                        w: 1.0,
                        d: 0.85,
                        dir: b.dir,
                    };
                    self.scene
                        .gable(house, 0.8, 0.35, hex(0xa3745c), hex(0x65605c));
                }
                let p = b.part(0.0, -0.36, 1.0, 1.0);
                let r = 0.9 + 0.25 * big;
                self.scene.round(
                    p.x,
                    p.y,
                    &[(r, 0.0), (r * 0.45, r * 0.62), (0.0, r * 0.85)],
                    hex(0x5b534c),
                );
            }
            // Silos with a working tower.
            3 => {
                let n = 3 + level;
                let pale = hex(0xd8d2c1);
                for i in 0..n {
                    let u = (i as f32 + 0.5) / n as f32 * 0.8 - 0.42;
                    for v in [-0.09, 0.09] {
                        let p = b.part(u, v, 1.0, 1.0);
                        let r = b.w * 0.37 / n as f32;
                        self.scene
                            .round(p.x, p.y, &[(r, 0.0), (r, 2.3), (0.05, 2.6)], pale);
                    }
                }
                let t = b.part(0.42, 0.0, 0.16, 0.3);
                self.scene
                    .block(t, 0.0, 3.4, pale, hex(0x8c8f90), Skin::Rooms);
                self.scene.gable(
                    b.part(0.0, 0.38, 0.7, 0.2),
                    0.7,
                    0.35,
                    hex(0xb89a78),
                    hex(0x8a5442),
                );
            }
            // Blast furnace, stoves and a long hall.
            4 => {
                let rust = hex(0x8a5a47);
                let p = b.part(-0.2, -0.1, 1.0, 1.0);
                self.scene.round(
                    p.x,
                    p.y,
                    &[(0.75, 0.0), (0.85, 1.3), (0.5, 2.8), (0.32, 3.5)],
                    rust,
                );
                self.scene.beam(
                    V(p.x - 1.9, p.y + 0.2, 0.1),
                    V(p.x, p.y, 3.4),
                    0.2,
                    times(rust, 0.8),
                );
                for i in 0..3 {
                    let q = b.part(0.06 + 0.13 * i as f32, -0.24, 1.0, 1.0);
                    self.scene.round(
                        q.x,
                        q.y,
                        &[(0.3, 0.0), (0.3, 2.3), (0.0, 2.6)],
                        hex(0x9a8f88),
                    );
                }
                self.scene.gable(
                    b.part(0.05, 0.3, 0.9, 0.26),
                    1.0,
                    0.4,
                    hex(0x8c8d8c),
                    hex(0x5e5a58),
                );
                let q = b.part(0.44, -0.3, 1.0, 1.0);
                self.chimney(q.x, q.y, 4.8);
            }
            // Cooling towers.
            _ => {
                for i in 0..level.clamp(1, 3) {
                    let p = b.part(-0.32 + 0.33 * i as f32, -0.1, 1.0, 1.0);
                    let ring = [(0.98, 0.0), (0.76, 1.3), (0.62, 2.3), (0.68, 3.0)];
                    self.scene.round(p.x, p.y, &ring, hex(0xcfcbc2));
                    // The dark mouth.
                    self.scene
                        .round(p.x, p.y, &[(0.56, 3.01), (0.55, 3.02)], hex(0x55524e));
                }
                self.scene.block(
                    b.part(0.0, 0.34, 0.8, 0.24),
                    0.0,
                    1.1,
                    hex(0xb0b2b0),
                    STEEL,
                    Skin::Rooms,
                );
            }
        }
    }
    fn crane(&mut self, x: f32, y: f32, h: f32) {
        let yellow = hex(0xd9a23a);
        self.scene.beam(V(x, y, 0.0), V(x, y, h), 0.17, yellow);
        self.scene.beam(
            V(x - 0.9, y, h - 0.35),
            V(x + 2.3, y, h - 0.35),
            0.16,
            yellow,
        );
        self.scene
            .beam(V(x, y, h), V(x + 2.0, y, h - 0.3), 0.07, yellow);
    }
    /// A finished frame going up under a crane.
    fn site(&mut self, b: Spot) {
        let grey = hex(0xa49e94);
        for k in 0..4 {
            let z = 0.7 * k as f32;
            self.scene.block(
                b.part(-0.1, 0.0, 0.6, 0.6),
                z + 0.5,
                0.16,
                grey,
                times(grey, 1.1),
                Skin::Plain,
            );
            for (u, v) in [(-0.36, -0.26), (0.16, -0.26), (-0.36, 0.26), (0.16, 0.26)] {
                self.scene
                    .block(b.part(u, v, 0.07, 0.07), z, 0.5, grey, grey, Skin::Plain);
            }
        }
        let p = b.part(0.36, 0.1, 1.0, 1.0);
        self.crane(p.x, p.y, 5.4);
    }
    fn harbour(&mut self, dice: &mut Dice) {
        let Some(((u, v), q)) = self.water else {
            return;
        };
        // Along the quay, and out to sea.
        let along = (-v, u);
        let at = |s: f32, out: f32| (along.0 * s + u * (q + out), along.1 * s + v * (q + out));
        let docks = self.plan.docks;
        if docks == 0 {
            return;
        }
        let reach = (self.size * self.size - q * q).max(4.0).sqrt() * 0.86;
        let hulls = [0x33475a, 0x7a3b33, 0x2f4a45, 0x4b4f55];
        let boxes = [0xa8513f, 0x3f6f8f, 0xc08a3a, 0x4f7f5c, 0x9a9f9f, 0x7a4a6a];
        let n = 1 + docks;
        for i in 0..n {
            let s = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * reach;
            // A pier with a gantry crane.
            let length = (2.6 + 0.35 * docks as f32).min(self.size * 0.4);
            let (x, y) = at(s, length / 2.0 - 0.2);
            let pier = Spot {
                x,
                y,
                w: length,
                d: 1.0,
                dir: (u, v),
            };
            self.scene.block(
                pier,
                0.0,
                0.22,
                CONCRETE,
                times(CONCRETE, 0.95),
                Skin::Plain,
            );
            let red = hex(dice.pick(&[0xb0503f, 0x4a7391, 0xc79340]));
            let h = 2.7;
            for w in [-0.55, 0.55] {
                for o in [0.3, 1.2] {
                    let (x, y) = at(s + w, o);
                    self.scene.beam(V(x, y, 0.2), V(x, y, h), 0.14, red);
                }
            }
            let ((x0, y0), (x1, y1)) = (at(s, -0.9), at(s, length + 0.3));
            self.scene
                .beam(V(x0, y0, h), V(x1, y1, h + 0.25), 0.22, red);
            // Containers behind the quay.
            for k in 0..3 {
                for r in 0..2 {
                    let (x, y) = at(s - 0.95 + 0.95 * k as f32, -0.75 - 0.6 * r as f32);
                    let pile = Spot {
                        x,
                        y,
                        w: 0.86,
                        d: 0.42,
                        dir: along,
                    };
                    for z in 0..=(dice.roll() * 3.0) as i32 {
                        let c = hex(dice.pick(&boxes));
                        self.scene.block(
                            pile,
                            0.34 * z as f32,
                            0.33,
                            c,
                            times(c, 1.1),
                            Skin::Plain,
                        );
                    }
                }
            }
            // A ship beside the pier.
            if self.plan.ruin < 6 && dice.roll() < 0.55 + 0.1 * docks as f32 {
                let (x, y) = at(s + 1.15, length * 0.62 + 0.4);
                let hull = Spot {
                    x,
                    y,
                    w: 3.4,
                    d: 0.86,
                    dir: (u, v),
                };
                let c = hex(dice.pick(&hulls));
                let [a, b, d, e] = hull.corners();
                let bow = hull.part(0.66, 0.0, 1.0, 1.0);
                let foot = [a, b, d, (bow.x, bow.y), e];
                self.scene.walls(&foot, 0.0, 0.5, c, Skin::Plain);
                self.scene.lid(&foot, 0.5, hex(0x8a5a48));
                let bridge = hull.part(-0.38, 0.0, 0.16, 0.8);
                let white = hex(0xe2ded4);
                self.scene
                    .block(bridge, 0.5, 0.9, white, white, Skin::Rooms);
                for k in 0..4 {
                    let c = hex(dice.pick(&boxes));
                    self.scene.block(
                        hull.part(-0.17 + 0.18 * k as f32, 0.0, 0.16, 0.74),
                        0.5,
                        0.25 + 0.3 * (dice.roll() * 2.0).floor(),
                        c,
                        times(c, 1.1),
                        Skin::Plain,
                    );
                }
            }
        }
    }
    fn build(&mut self) {
        let plan = self.plan;
        let mut dice = Dice::new(plan.seed ^ 0x51);
        self.harbour(&mut dice);
        // Plants first: they need the room.
        let kinds = [
            plan.works.halls,
            plan.works.tanks,
            plan.works.mines,
            plan.works.silos,
            plan.works.furnaces,
            plan.works.power,
        ];
        let base = self.yard.1.atan2(self.yard.0);
        let mut turn = 0;
        for (kind, level) in kinds.into_iter().enumerate() {
            if level == 0 {
                continue;
            }
            let side = 4.6 + 0.5 * level as f32;
            // The next free place, walking round from the industrial quarter.
            for _ in 0..14 {
                let step = [
                    0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0, 5.0, -5.0, 6.0, -6.0, 7.0,
                ][turn % 14];
                turn += 1;
                let far = self.size * 0.80;
                let a = base + step * (side * 1.05 / far).min(0.8);
                let (x, y) = (a.cos() * far, a.sin() * far);
                if self.free(x, y, side * 0.52) {
                    let b = Spot {
                        x,
                        y,
                        w: side * 0.86,
                        d: side * 0.86,
                        dir: self.dir,
                    };
                    self.taken.push((x, y, side * 0.56));
                    self.plant(kind, level, b, &mut Dice::new(plan.seed ^ kind as u64));
                    break;
                }
            }
        }
        let n = (self.size / PITCH) as i32 + 2;
        let (c, s) = self.dir;
        let mut sites = plan.sites;
        for j in -n..=n {
            for i in -n..=n {
                let (u, v) = (i as f32 * PITCH, j as f32 * PITCH);
                let (x, y) = (u * c - v * s, u * s + v * c);
                let far = x.hypot(y) / self.edge(x, y).max(1.0);
                let mut dice = cell(plan.seed, i, j);
                if far > 1.0 - 0.12 * dice.roll() || !self.free(x, y, PITCH * 0.42) {
                    continue;
                }
                let side = PITCH - STREET;
                let b = Spot {
                    x,
                    y,
                    w: side,
                    d: side,
                    dir: self.dir,
                };
                let mid = (1.0 - far).clamp(0.0, 1.0).powf(0.8);
                let ruined = plan.ruin >= 6;
                match (i, j) {
                    (0, 0) if plan.capital && !ruined => self.seat(b),
                    (1, 0) if plan.capital && !ruined => self.trees(b, 7, &mut dice),
                    (0, 1) if !ruined && self.size > 5.5 => self.sight(b, &mut dice),
                    _ if sites > 0 && !ruined && far > 0.3 && dice.roll() < 0.3 => {
                        sites -= 1;
                        self.site(b);
                    }
                    _ => self.quarter(b, mid, &mut dice),
                }
            }
        }
    }
    /// Ground under a point: colour and how much of it shows.
    fn ground(&self, x: f32, y: f32) -> (Rgb, f32) {
        let far = x.hypot(y) / self.edge(x, y).max(1.0);
        let land: Rgb = match self.plan.style {
            Style::MiddleEast => hex(0xa8946d),
            Style::Africa => hex(0x8d7a56),
            Style::SouthAsia => hex(0x8a8060),
            Style::NorthAmerica | Style::Oceania => hex(0x6b7353),
            _ => hex(0x6d7257),
        };
        let rim = ((1.12 - far) / 0.26).clamp(0.0, 1.0);
        let cover = rim * rim * (3.0 - 2.0 * rim);
        let (c, s) = self.dir;
        let (u, v) = (x * c + y * s, -x * s + y * c);
        let cell = |w: f32| ((w / PITCH).round(), (w - (w / PITCH).round() * PITCH).abs());
        let ((i, du), (j, dv)) = (cell(u), cell(v));
        let gap = du.max(dv) - (PITCH - STREET) / 2.0;
        let wide = (i as i32 % 3 == 0 && du > dv) || (j as i32 % 3 == 0 && dv > du);
        let road = if gap > if wide { 0.0 } else { 0.12 } {
            hex(if wide { 0x5d5b58 } else { 0x686560 })
        } else {
            mix(land, hex(0x8b867b), (1.2 - far).clamp(0.0, 0.75))
        };
        let mut color = if self
            .taken
            .iter()
            .any(|(a, b, r)| (a - x).abs().max((b - y).abs()) < r * 0.96)
        {
            hex(0x79736a)
        } else {
            mix(road, land, ((far - 0.72) / 0.3).clamp(0.0, 0.8))
        };
        color = mix(color, hex(0x2f2a27), self.plan.ruin as f32 * 0.055);
        if let Some(((p, q), quay)) = self.water {
            let out = x * p + y * q - quay;
            let along = (-x * q + y * p) / self.size;
            if out > 0.0 {
                // Open water, fading into the sea of the map.
                let far = (out / (self.size * 0.62)).powi(2) + (along / 1.02).powi(2);
                let soft = (1.0 - far).clamp(0.0, 1.0);
                let soft = soft * soft * (3.0 - 2.0 * soft);
                return (hex(0x1f4259), soft * 0.92);
            }
            if out > -1.9 && self.plan.docks > 0 && along.abs() < 0.86 {
                color = mix(CONCRETE, color, 0.25);
            }
            if out > -0.3 {
                color = hex(0xb9b4a8);
            }
        }
        (color, cover * 0.94)
    }
}

struct Buffer {
    w: usize,
    h: usize,
    depth: Vec<f32>,
    face: Vec<u32>,
}
impl Buffer {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            depth: vec![f32::NEG_INFINITY; w * h],
            face: vec![u32::MAX; w * h],
        }
    }
    /// Points are pixel positions with a depth that grows towards the eye.
    fn fill(&mut self, p: [V; 3], id: u32) {
        let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
        if area.abs() < 1e-4 {
            return;
        }
        let low = |a: f32, b: f32, c: f32| a.min(b).min(c).floor().max(0.0) as usize;
        let high =
            |a: f32, b: f32, c: f32, n: usize| (a.max(b).max(c).ceil().max(0.0) as usize).min(n);
        let (x0, x1) = (
            low(p[0].0, p[1].0, p[2].0),
            high(p[0].0, p[1].0, p[2].0, self.w),
        );
        let (y0, y1) = (
            low(p[0].1, p[1].1, p[2].1),
            high(p[0].1, p[1].1, p[2].1, self.h),
        );
        for y in y0..y1 {
            for x in x0..x1 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let edge = |a: V, b: V| (b.0 - a.0) * (fy - a.1) - (b.1 - a.1) * (fx - a.0);
                let (a, b) = (edge(p[1], p[2]) / area, edge(p[2], p[0]) / area);
                let c = 1.0 - a - b;
                if a < -1e-4 || b < -1e-4 || c < -1e-4 {
                    continue;
                }
                let d = a * p[0].2 + b * p[1].2 + c * p[2].2;
                let k = y * self.w + x;
                if d > self.depth[k] {
                    self.depth[k] = d;
                    self.face[k] = id;
                }
            }
        }
    }
}

/// Paints a city. Takes some milliseconds; call it away from the interface.
pub fn paint(plan: &Plan) -> Picture {
    let size = plan.size as f32 / 10.0;
    let mut dice = Dice::new(plan.seed);
    let angle = dice.range(0.22, 0.6) * if dice.roll() < 0.5 { -1.0 } else { 1.0 };
    let bearing = |deg: f32| {
        let a = deg.to_radians();
        (a.sin(), -a.cos())
    };
    let water = plan.water.map(|b| {
        // Never square to the view: walls seen head-on look flat.
        let off = (b + 45).rem_euclid(90) - 45;
        let turn = if off.abs() < 14 {
            14 * if off < 0 { -1 } else { 1 } - off
        } else {
            0
        };
        (bearing((b + turn) as f32), size * dice.range(0.52, 0.6))
    });
    // Streets of a port run along the quay.
    let dir = match water {
        Some(((u, v), _)) => {
            let quarter = std::f32::consts::FRAC_PI_2;
            let a = (v.atan2(u) + quarter / 2.0).rem_euclid(quarter) - quarter / 2.0;
            (a.cos(), a.sin())
        }
        None => (angle.cos(), angle.sin()),
    };
    let away = dice.range(-0.6, 0.6);
    let yard = match water {
        Some(((u, v), _)) => {
            let a = (-v).atan2(-u) + away;
            (a.cos(), a.sin())
        }
        None => {
            let a = dice.range(0.0, std::f32::consts::TAU);
            (a.cos(), a.sin())
        }
    };
    let mut town = Town {
        plan,
        size,
        dir,
        water,
        yard,
        scene: Scene::default(),
        taken: vec![],
    };
    town.build();
    let half = size * 1.25 + 1.0;
    let (up, down) = (half * SIN + 9.0, half * SIN + 0.5);
    // Whole multiples keep the smaller pictures exact halves.
    let whole = |v: f32| ((v * RES / 4.0).ceil() as usize) * 4;
    let (w, h) = (whole(half * 2.0), whole(up + down));
    let half = w as f32 / RES / 2.0;
    let down = h as f32 / RES - up;
    let fine = RES * SAMPLES as f32;
    let mut view = Buffer::new(w * SAMPLES, h * SAMPLES);
    let eye = |p: V| {
        V(
            (p.0 + half) * fine,
            (p.1 * SIN - p.2 * COS + up) * fine,
            p.1 * COS + p.2 * SIN,
        )
    };
    // The sun looks along its own axes.
    let sun = SUN.unit();
    let side = V(-sun.1, sun.0, 0.0).unit();
    let rise = sun.cross(side);
    let reach = half * 1.5 + 6.0;
    let grain = 9.0_f32.min(1100.0 / (2.0 * reach));
    let n = (2.0 * reach * grain) as usize;
    let mut shade = Buffer::new(n, n);
    let lit = |p: V| {
        V(
            (p.dot(side) + reach) * grain,
            (p.dot(rise) + reach) * grain,
            p.dot(sun),
        )
    };
    for (t, id) in town.scene.points.iter().zip(&town.scene.owner) {
        let face = &town.scene.faces[*id as usize];
        view.fill(t.map(eye), *id);
        if face.skin != Skin::Glow {
            shade.fill(t.map(lit), *id);
        }
    }
    // Heights seen from above, blurred: narrow places get less sky.
    let cells = (half * 2.0 * 2.0) as usize + 1;
    let mut sky = vec![0.0_f32; cells * cells];
    let index = |x: f32, y: f32| {
        let at = |v: f32| (((v + half) * 2.0).max(0.0) as usize).min(cells - 1);
        at(y) * cells + at(x)
    };
    for t in &town.scene.points {
        let mid = V(
            (t[0].0 + t[1].0 + t[2].0) / 3.0,
            (t[0].1 + t[1].1 + t[2].1) / 3.0,
            (t[0].2 + t[1].2 + t[2].2) / 3.0,
        );
        let k = index(mid.0, mid.1);
        sky[k] = sky[k].max(mid.2);
    }
    for _ in 0..2 {
        let old = sky.clone();
        for y in 1..cells - 1 {
            for x in 1..cells - 1 {
                let mut sum = 0.0;
                for dy in [cells, 0] {
                    for dx in 0..3 {
                        sum += old[y * cells + dy + x + dx - 1];
                    }
                }
                for dx in 0..3 {
                    sum += old[(y - 1) * cells + x + dx - 1];
                }
                sky[y * cells + x] = sum / 9.0;
            }
        }
    }
    let shaded = |p: V, normal: V| -> f32 {
        // Step off the surface so that it does not shade itself.
        let p = V(
            p.0 + normal.0 * 0.12 + sun.0 * 0.05,
            p.1 + normal.1 * 0.12 + sun.1 * 0.05,
            p.2 + normal.2 * 0.12 + sun.2 * 0.05,
        );
        let q = lit(p);
        let mut sum = 0.0;
        for (dx, dy) in [(0.0, 0.0), (0.8, 0.3), (-0.5, 0.8), (-0.3, -0.8)] {
            let (x, y) = (q.0 + dx, q.1 + dy);
            if x < 0.0 || y < 0.0 || x >= n as f32 || y >= n as f32 {
                continue;
            }
            let d = shade.depth[y as usize * n + x as usize];
            sum += f32::from(u8::from(d > q.2 + 0.06));
        }
        sum / 4.0
    };
    let sunlight: Rgb = [1.20, 1.08, 0.88];
    let skylight: Rgb = [0.34, 0.40, 0.50];
    let mut out = vec![[0.0_f32; 4]; w * h];
    let share = 1.0 / (SAMPLES * SAMPLES) as f32;
    for y in 0..view.h {
        for x in 0..view.w {
            let k = y * view.w + x;
            let sx = (x as f32 + 0.5) / fine - half;
            let sy = (y as f32 + 0.5) / fine - up;
            let id = view.face[k];
            let (color, alpha) = if id == u32::MAX {
                let p = V(sx, sy / SIN, 0.0);
                let (color, cover) = town.ground(p.0, p.1);
                let dark = shaded(p, V(0.0, 0.0, 1.0));
                if cover <= 0.003 && dark == 0.0 {
                    continue;
                }
                let near = (sky[index(p.0, p.1)] * 0.22).min(0.5);
                let sunny = (1.0 - dark) * sun.2;
                let light = [0, 1, 2].map(|i| sunlight[i] * sunny + skylight[i] * (1.0 - near));
                let c = [0, 1, 2].map(|i| color[i] * light[i]);
                // A shadow also falls on land outside the town.
                let alpha = cover.max(dark * 0.42 * (1.0 - cover));
                (times(c, cover / alpha.max(1e-3)), alpha)
            } else {
                let face = &town.scene.faces[id as usize];
                let d = view.depth[k];
                let p = V(sx, sy * SIN + d * COS, -sy * COS + d * SIN);
                let facing = face.normal.dot(sun).max(0.0);
                let dark = if facing > 0.0 {
                    shaded(p, face.normal)
                } else {
                    1.0
                };
                let open = (sky[index(p.0, p.1)] - p.2).max(0.0) * 0.16;
                let sunny = facing * (1.0 - dark);
                let sky = (0.72 + 0.28 * face.normal.2) * (1.0 - open.min(0.5));
                let mut base = face.color;
                let mut glow = [0.0; 3];
                match face.skin {
                    Skin::Plain => {}
                    Skin::Glow => glow = times(base, 1.0),
                    Skin::Rooms | Skin::Glass => {
                        let from = p.minus(face.at);
                        let across = -face.normal.1 * from.0 + face.normal.0 * from.1;
                        let tall = face.skin == Skin::Glass;
                        let (col, row) = (across / 0.42, p.2 / if tall { 0.40 } else { 0.46 });
                        let (fx, fy) = (col - col.floor(), row - row.floor());
                        let pane = if tall {
                            fy > 0.24
                        } else {
                            (0.24..0.76).contains(&fx) && (0.32..0.80).contains(&fy)
                        };
                        if pane {
                            let mut dice =
                                cell(u64::from(id), col.floor() as i32, row.floor() as i32);
                            let light = dice.roll();
                            base = times(base, if tall { 0.86 + 0.22 * light } else { 0.50 });
                            if light > 0.90 && plan.ruin < 4 {
                                glow = [0.62, 0.44, 0.20];
                            }
                        }
                        if tall {
                            // Glass mirrors the sky higher up.
                            base = mix(base, hex(0xbfd3df), (p.2 * 0.035).min(0.35));
                        }
                    }
                }
                let c = [0, 1, 2]
                    .map(|i| base[i] * (sunlight[i] * sunny + skylight[i] * sky) + glow[i]);
                (c, 1.0)
            };
            let cell = &mut out[(y / SAMPLES) * w + x / SAMPLES];
            for i in 0..3 {
                // A soft shoulder keeps bright roofs from burning out.
                let v = color[i] * 0.94;
                let v = if v > 0.7 { 0.7 + (v - 0.7) * 0.45 } else { v };
                cell[i] += v.clamp(0.0, 1.0) * alpha * share;
            }
            cell[3] += alpha * share;
        }
    }
    let mut levels = vec![];
    let (mut w, mut h) = (w, h);
    for step in 0..3 {
        if step > 0 {
            let small: Vec<[f32; 4]> = (0..h / 2)
                .flat_map(|y| (0..w / 2).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let at = |dx: usize, dy: usize| out[(2 * y + dy) * w + 2 * x + dx];
                    let all = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                    [0, 1, 2, 3].map(|i| all.iter().map(|p| p[i]).sum::<f32>() / 4.0)
                })
                .collect();
            out = small;
            (w, h) = (w / 2, h / 2);
        }
        let bytes = out
            .iter()
            .flat_map(|p| p.map(|v| (v * 255.0 + 0.5) as u8))
            .collect();
        levels.push((w, h, bytes));
    }
    Picture {
        levels,
        half,
        up,
        down,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(style: Style, people: i64) -> Plan {
        Plan {
            seed: 7,
            style,
            size: (extent(people) * 10.0) as i32,
            ruin: 0,
            capital: false,
            water: None,
            docks: 0,
            works: Works::default(),
            sites: 0,
        }
    }
    #[test]
    fn every_style_paints_a_city_with_soft_edges() {
        use Style::*;
        for style in [
            Europe,
            NorthAmerica,
            LatinAmerica,
            Africa,
            MiddleEast,
            SouthAsia,
            SoutheastAsia,
            EastAsia,
            Eurasia,
            Oceania,
        ] {
            let picture = paint(&plan(style, 400_000));
            let (w, h, bytes) = &picture.levels[0];
            assert_eq!(bytes.len(), w * h * 4);
            let alpha = |x: usize, y: usize| bytes[(y * w + x) * 4 + 3];
            assert!(alpha(w / 2, h * 3 / 5) > 250, "{style:?}");
            for x in 0..*w {
                assert!(alpha(x, 0) < 8 && alpha(x, h - 1) < 60, "{style:?}");
            }
            for p in bytes.as_chunks::<4>().0 {
                assert!(p[..3].iter().all(|v| *v <= p[3].saturating_add(1)));
            }
        }
    }
    #[test]
    fn growth_ruin_and_water_change_the_picture() {
        let first = plan(Style::Europe, 100_000);
        let same = paint(&first).levels[0].2 == paint(&first).levels[0].2;
        assert!(same, "a plan always gives the same picture");
        assert!(extent(5_000_000) > extent(500_000) && extent(500_000) > extent(20_000));
        let bright = |p: &Plan| -> u64 {
            let picture = paint(p);
            picture.levels[2].2.iter().map(|v| u64::from(*v)).sum()
        };
        let ruined = Plan {
            ruin: 9,
            ..first.clone()
        };
        assert!(bright(&ruined) < bright(&first) * 9 / 10);
        let port = Plan {
            water: Some(180),
            docks: 3,
            ..first.clone()
        };
        assert_ne!(paint(&port).levels[1].2, paint(&first).levels[1].2);
    }
}
