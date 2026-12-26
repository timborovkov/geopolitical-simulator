//! Procedural banner art for decisions and announcements: layered gradient skies
//! and silhouettes. Everything is a pure function of the scene and rectangle.
use super::*;
use eframe::egui::epaint::Mesh;

mod rooms;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scene {
    Skyline,
    NightCity,
    Harbour,
    Mountains,
    Parade,
    Storm,
    Hall,
    Fields,
    Stage,
    Square,
    Bridge,
    Launch,
    Road,
    War,
    Ward,
    Court,
    Desk,
    River,
    Rails,
}
#[cfg(test)]
pub(crate) const ALL: [Scene; 19] = [
    Scene::Skyline,
    Scene::NightCity,
    Scene::Harbour,
    Scene::Mountains,
    Scene::Parade,
    Scene::Storm,
    Scene::Hall,
    Scene::Fields,
    Scene::Stage,
    Scene::Square,
    Scene::Bridge,
    Scene::Launch,
    Scene::Road,
    Scene::War,
    Scene::Ward,
    Scene::Court,
    Scene::Desk,
    Scene::River,
    Scene::Rails,
];
impl Scene {
    pub(crate) fn for_icon(icon: &str) -> Self {
        match icon {
            "chart" | "coins" | "bank" | "vault" | "buildings" => Self::Skyline,
            "book" | "ear" | "cpu" | "detective" | "heart" => Self::NightCity,
            "anchor" | "package" | "boat" => Self::Harbour,
            "target" | "shield" | "mountains" => Self::Mountains,
            "crown" | "trophy" | "flag" | "peace" | "dove" => Self::Parade,
            "warning" | "lightning" | "fire" => Self::Storm,
            "grains" | "tractor" => Self::Fields,
            "sword" | "skull" | "fist" => Self::War,
            "music" => Self::Stage,
            "megaphone" => Self::Square,
            "factory" => Self::Bridge,
            "rocket" => Self::Launch,
            "airplane" => Self::Skyline,
            "users" | "people" => Self::Road,
            "medic" | "flask" => Self::Ward,
            "gavel" | "scales" => Self::Court,
            "scroll" | "envelope" | "newspaper" | "lock" | "eye" | "hourglass" => Self::Desk,
            "waves" => Self::River,
            "path" => Self::Road,
            "drop" => Self::Harbour,
            "house" | "clock" => Self::NightCity,
            "gear" | "atom" => Self::Bridge,
            "graduation" | "star" | "user" => Self::Desk,
            "medal" => Self::Parade,
            "map" => Self::Mountains,
            "briefcase" => Self::Skyline,
            _ => Self::Hall,
        }
    }
}
const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
/// Stable noise in 0–1 for silhouettes.
fn n(seed: u32, i: u32) -> f32 {
    let mut x = seed
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(i.wrapping_mul(0x85EB_CA6B));
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFFFF) as f32 / 65535.0
}
struct Canvas<'a> {
    p: &'a Painter,
    r: Rect,
}
impl Canvas<'_> {
    /// Fractions of the banner: x rightwards, y downwards.
    fn at(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(
            self.r.left() + self.r.width() * x,
            self.r.top() + self.r.height() * y,
        )
    }
    /// One unit is the banner's height, so shapes keep their proportions.
    fn u(&self, v: f32) -> f32 {
        self.r.height() * v
    }
    fn sky(&self, stops: &[(f32, Color32)]) {
        for pair in stops.windows(2) {
            gradient(
                self.p,
                Rect::from_min_max(self.at(0.0, pair[0].0), self.at(1.0, pair[1].0)),
                pair[0].1,
                pair[1].1,
            );
        }
    }
    fn band(&self, top: f32, bottom: f32, a: Color32, b: Color32) {
        self.sky(&[(top, a), (bottom, b)]);
    }
    fn glow(&self, center: Pos2, radius: f32, color: Color32) {
        self.haze(center, Vec2::splat(radius), color);
    }
    fn haze(&self, center: Pos2, radius: Vec2, color: Color32) {
        let mut mesh = Mesh::default();
        mesh.colored_vertex(center, color);
        for i in 0..=40 {
            let a = std::f32::consts::TAU * i as f32 / 40.0;
            mesh.colored_vertex(
                center + radius * Vec2::new(a.cos(), a.sin()),
                Color32::TRANSPARENT,
            );
        }
        for i in 1..=40 {
            mesh.add_triangle(0, i, i + 1);
        }
        self.p.add(Shape::mesh(mesh));
    }
    fn stars(&self, seed: u32, count: u32, floor: f32) {
        for i in 0..count {
            let at = self.at(n(seed, i * 3), n(seed, i * 3 + 1) * floor);
            let bright = n(seed, i * 3 + 2);
            self.p.circle_filled(
                at,
                0.5 + bright * 0.8,
                Color32::from_white_alpha((60.0 + bright * 150.0) as u8),
            );
        }
    }
    fn poly(&self, points: Vec<Pos2>, color: Color32) {
        self.p
            .add(Shape::convex_polygon(points, color, Stroke::NONE));
    }
    fn rect(&self, min: Pos2, max: Pos2, color: Color32) {
        self.p.rect_filled(Rect::from_min_max(min, max), 0.0, color);
    }
    fn line(&self, a: Pos2, b: Pos2, width: f32, color: Color32) {
        self.p.line_segment([a, b], Stroke::new(width, color));
    }
    /// Filled height field: `height` maps 0–1 across to a fractional y.
    fn ground(&self, height: impl Fn(f32) -> f32, floor: f32, top: Color32, bottom: Color32) {
        let steps = 90;
        let mut mesh = Mesh::default();
        let mut crest = vec![];
        for i in 0..=steps {
            let x = i as f32 / steps as f32;
            let peak = self.at(x, height(x));
            mesh.colored_vertex(peak, top);
            mesh.colored_vertex(self.at(x, floor), bottom);
            crest.push(peak);
            if i > 0 {
                let k = i as u32 * 2;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k, k + 1);
            }
        }
        self.p.add(Shape::mesh(mesh));
        self.p.add(Shape::line(crest, Stroke::new(1.5_f32, top)));
    }
    fn ridge(&self, seed: u32, base: f32, amp: f32, top: Color32, bottom: Color32) {
        let phase = n(seed, 0) * 9.0;
        self.ground(
            |x| {
                let jag = |f: f32, i: u32| {
                    let t = x * f + n(seed, i) * 7.0;
                    let k = t.floor();
                    let (a, b) = (n(seed, 40 + k as u32), n(seed, 41 + k as u32));
                    a + (b - a) * (t - k)
                };
                base - amp
                    * (0.55 * jag(5.0, 1)
                        + 0.28 * jag(13.0, 2)
                        + 0.12 * jag(31.0, 3)
                        + 0.18 * (x * 5.0 + phase).sin())
            },
            1.0,
            top,
            bottom,
        );
    }
    /// A row of buildings standing on `base`, tallest near `peak`.
    #[allow(clippy::too_many_arguments)]
    fn buildings(
        &self,
        seed: u32,
        base: f32,
        height: f32,
        width: f32,
        peak: f32,
        top: Color32,
        bottom: Color32,
        lit: Option<(Color32, f32)>,
    ) {
        let mut x = -0.02;
        let mut i = 0;
        while x < 1.02 {
            let w = width * (0.6 + n(seed, i) * 0.8);
            let focus = 1.0 - ((x - peak).abs() * 1.5).min(0.75);
            let h = height * focus * (0.45 + n(seed, i + 500) * 0.75);
            let (min, max) = (self.at(x, base - h), self.at(x + w * 0.96, base));
            let body = Rect::from_min_max(min, max);
            gradient(self.p, body, top, bottom);
            match (n(seed, i + 900) * 6.0) as u32 {
                0 => self.line(
                    Pos2::new(body.center().x, min.y),
                    Pos2::new(body.center().x, min.y - self.u(0.09)),
                    1.5,
                    top,
                ),
                1 => self.rect(
                    Pos2::new(min.x + body.width() * 0.25, min.y - self.u(0.03)),
                    Pos2::new(max.x - body.width() * 0.25, min.y + 1.0),
                    top,
                ),
                2 => self.poly(
                    vec![
                        min,
                        Pos2::new(body.center().x, min.y - self.u(0.05)),
                        Pos2::new(max.x, min.y),
                    ],
                    top,
                ),
                _ => {}
            }
            if let Some((color, share)) = lit {
                let (step_x, step_y) = (5.0, 6.5);
                let columns = ((body.width() - 4.0) / step_x) as u32;
                let rows = ((body.height() - 5.0) / step_y) as u32;
                for row in 0..rows {
                    for column in 0..columns {
                        let roll = n(seed ^ 0x5A5A, i * 4096 + row * 64 + column);
                        if roll < share {
                            let q = min
                                + Vec2::new(
                                    3.0 + column as f32 * step_x,
                                    4.0 + row as f32 * step_y,
                                );
                            self.rect(
                                q,
                                q + Vec2::new(2.2, 3.0),
                                color.gamma_multiply(0.45 + roll / share * 0.55),
                            );
                        }
                    }
                }
            }
            x += w;
            i += 1;
        }
    }
    fn water(&self, top: f32, a: Color32, b: Color32, glint: f32, light: Color32, seed: u32) {
        self.band(top, 1.0, a, b);
        for i in 0..70 {
            let depth = n(seed, i * 4);
            let y = top + 0.01 + (0.99 - top) * depth * depth;
            let spread = 0.03 + depth * 0.20;
            let x = glint + (n(seed, i * 4 + 1) - 0.5) * spread * 2.0;
            let w = 0.008 + n(seed, i * 4 + 2) * 0.05 * (0.4 + depth);
            self.line(
                self.at(x - w, y),
                self.at(x + w, y),
                1.0 + depth * 1.2,
                light.gamma_multiply(0.15 + 0.5 * n(seed, i * 4 + 3)),
            );
        }
        for i in 0..26 {
            let y = top + (1.0 - top) * n(seed + 9, i * 2);
            let x = n(seed + 9, i * 2 + 1);
            self.line(
                self.at(x, y),
                self.at(x + 0.05, y),
                1.0,
                Color32::from_white_alpha(12),
            );
        }
    }
    /// A waving three-stripe flag on a pole.
    fn flag(&self, foot: Pos2, height: f32, stripes: [Color32; 3], phase: f32) {
        let top = foot - Vec2::new(0.0, height);
        self.line(foot, top, (height * 0.022).max(1.2), c(28, 24, 26));
        self.p
            .circle_filled(top, (height * 0.022).max(1.6), c(224, 186, 104));
        let (w, h) = (height * 0.46, height * 0.28);
        let steps = 14;
        let mut mesh = Mesh::default();
        let point = |i: usize, v: f32| {
            let t = i as f32 / steps as f32;
            top + Vec2::new(
                t * w,
                height * 0.03
                    + v * h
                    + (t * 6.0 + phase).sin() * h * 0.13 * t.sqrt()
                    + t * h * 0.10,
            )
        };
        for (s, color) in stripes.iter().enumerate() {
            let start = mesh.vertices.len() as u32;
            for i in 0..=steps {
                let shade = 0.80 + 0.20 * (i as f32 / steps as f32 * 6.0 + phase).cos();
                let lit = c(
                    (f32::from(color.r()) * shade) as u8,
                    (f32::from(color.g()) * shade) as u8,
                    (f32::from(color.b()) * shade) as u8,
                );
                mesh.colored_vertex(point(i, s as f32 / 3.0), lit);
                mesh.colored_vertex(point(i, (s + 1) as f32 / 3.0), lit);
                if i > 0 {
                    let k = start + i as u32 * 2;
                    mesh.add_triangle(k - 2, k - 1, k);
                    mesh.add_triangle(k - 1, k, k + 1);
                }
            }
        }
        self.p.add(Shape::mesh(mesh));
    }
    /// Heads and shoulders along the lower edge.
    fn crowd(&self, seed: u32, base: f32, size: f32, color: Color32, arms: f32) {
        let step = size * 1.05;
        let count = (self.r.width() / self.u(step)) as u32 + 2;
        for i in 0..count {
            let x = self.r.left() + self.u(step) * (i as f32 + n(seed, i) * 0.5 - 0.3);
            let y = self.at(0.0, base).y + self.u(size) * (n(seed, i + 300) - 0.5) * 0.7;
            let head = self.u(size) * 0.30;
            self.p.circle_filled(Pos2::new(x, y), head, color);
            let shoulder = self.u(size) * 0.52;
            self.p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(x - shoulder, y + head * 1.15),
                    Pos2::new(x + shoulder, self.r.bottom()),
                ),
                shoulder * 0.7,
                color,
            );
            if n(seed, i + 700) < arms {
                let lean = (n(seed, i + 800) - 0.5) * head * 2.0;
                self.line(
                    Pos2::new(x + shoulder * 0.8, y + head * 1.8),
                    Pos2::new(x + shoulder * 0.9 + lean, y - head * 1.9),
                    head * 0.55,
                    color,
                );
            }
        }
    }
    fn beam(&self, origin: Pos2, angle: f32, spread: f32, length: f32, color: Color32) {
        let tip = |a: f32| origin + length * Vec2::new(a.sin(), -a.cos());
        let mut mesh = Mesh::default();
        mesh.colored_vertex(origin, color);
        mesh.colored_vertex(tip(angle - spread), Color32::TRANSPARENT);
        mesh.colored_vertex(tip(angle), Color32::TRANSPARENT);
        mesh.colored_vertex(tip(angle + spread), Color32::TRANSPARENT);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        self.p.add(Shape::mesh(mesh));
    }
    fn cloud(&self, x: f32, y: f32, size: f32, seed: u32, color: Color32) {
        // Long, flat streaks read as cloud; round puffs read as lens flare.
        for i in 0..11 {
            let dx = (n(seed, i) - 0.5) * size * 5.0;
            let dy = (n(seed, i + 20) - 0.5) * size * 0.7;
            let reach = self.u(size) * (0.8 + n(seed, i + 40) * 1.5);
            let center = self.at(x, y) + Vec2::new(self.u(dx), self.u(dy));
            self.haze(center, Vec2::new(reach * 1.4, reach * 0.24), color);
        }
    }
    fn bolt(&self, from: Pos2, to: Pos2, seed: u32) {
        let mut path = vec![from];
        for i in 1..9 {
            let t = i as f32 / 9.0;
            path.push(from + (to - from) * t + Vec2::new((n(seed, i) - 0.5) * self.u(0.13), 0.0));
        }
        path.push(to);
        for (width, color) in [
            (9.0_f32, c(150, 180, 255).gamma_multiply(0.16)),
            (4.0, c(180, 205, 255).gamma_multiply(0.40)),
            (1.6, c(246, 250, 255)),
        ] {
            self.p
                .add(Shape::line(path.clone(), Stroke::new(width, color)));
        }
        let fork = path[4];
        let end = fork + Vec2::new(self.u(0.16), self.u(0.20));
        self.p.add(Shape::line(
            vec![
                fork,
                fork + (end - fork) * 0.5 + Vec2::new(self.u(0.04), 0.0),
                end,
            ],
            Stroke::new(1.2_f32, c(214, 228, 255)),
        ));
    }
    fn columns(&self, left: f32, right: f32, base: f32, height: f32, count: u32, stone: Color32) {
        let dark = stone.lerp_to_gamma(Color32::BLACK, 0.45);
        let (a, b) = (self.at(left, base), self.at(right, base));
        let h = self.u(height);
        self.rect(a - Vec2::new(6.0, h * 0.10), b + Vec2::new(6.0, 0.0), dark);
        self.rect(
            a - Vec2::new(0.0, h * 0.16),
            b - Vec2::new(0.0, h * 0.10),
            stone,
        );
        let width = b.x - a.x;
        gradient(
            self.p,
            Rect::from_min_max(a - Vec2::new(0.0, h * 0.72), b - Vec2::new(0.0, h * 0.16)),
            dark.lerp_to_gamma(Color32::BLACK, 0.35),
            dark,
        );
        for i in 0..count {
            let x = a.x + width * (i as f32 + 0.5) / count as f32;
            let w = width / count as f32 * 0.22;
            let shaft = Rect::from_min_max(
                Pos2::new(x - w, a.y - h * 0.72),
                Pos2::new(x + w, a.y - h * 0.16),
            );
            gradient(
                self.p,
                shaft,
                stone,
                stone.lerp_to_gamma(Color32::BLACK, 0.2),
            );
            self.rect(
                shaft.min,
                Pos2::new(shaft.left() + w * 0.6, shaft.bottom()),
                Color32::from_white_alpha(22),
            );
        }
        self.rect(
            a - Vec2::new(8.0, h * 0.82),
            b + Vec2::new(8.0, -h * 0.72),
            stone,
        );
        self.poly(
            vec![
                a - Vec2::new(8.0, h * 0.82),
                Pos2::new((a.x + b.x) / 2.0, a.y - h * 1.08),
                b + Vec2::new(8.0, -h * 0.82),
            ],
            stone.lerp_to_gamma(Color32::BLACK, 0.18),
        );
    }
}
/// Paint one scene, finished with a vignette and a brass sill.
pub(crate) fn paint(painter: &Painter, rect: Rect, scene: Scene) {
    let p = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let s = Canvas { p: &p, r: rect };
    match scene {
        Scene::Skyline => skyline(&s),
        Scene::NightCity => night_city(&s),
        Scene::Harbour => harbour(&s),
        Scene::Mountains => mountains(&s),
        Scene::Parade => parade(&s),
        Scene::Storm => storm(&s),
        Scene::Hall => hall(&s),
        Scene::Fields => fields(&s),
        Scene::Stage => stage(&s),
        Scene::Square => square(&s),
        Scene::Bridge => bridge(&s),
        Scene::Launch => launch(&s),
        Scene::Road => road(&s),
        Scene::War => war(&s),
        Scene::Ward => rooms::ward(&s),
        Scene::Court => rooms::court(&s),
        Scene::Desk => rooms::desk(&s),
        Scene::River => rooms::river(&s),
        Scene::Rails => rooms::rails(&s),
    }
    let shade = Color32::from_black_alpha(120);
    let edge = rect.width() * 0.16;
    for (outer, inner) in [
        (rect.left(), rect.left() + edge),
        (rect.right(), rect.right() - edge),
    ] {
        let mut mesh = Mesh::default();
        mesh.colored_vertex(Pos2::new(outer, rect.top()), shade);
        mesh.colored_vertex(Pos2::new(inner, rect.top()), Color32::TRANSPARENT);
        mesh.colored_vertex(Pos2::new(inner, rect.bottom()), Color32::TRANSPARENT);
        mesh.colored_vertex(Pos2::new(outer, rect.bottom()), shade);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(mesh));
    }
    s.band(
        0.70,
        1.0,
        Color32::TRANSPARENT,
        Color32::from_black_alpha(150),
    );
    p.hline(
        rect.x_range(),
        rect.bottom() - 1.0,
        Stroke::new(2.0_f32, BRASS),
    );
}
fn skyline(s: &Canvas) {
    s.sky(&[
        (0.0, c(38, 34, 78)),
        (0.35, c(116, 62, 104)),
        (0.60, c(226, 122, 88)),
        (0.78, c(250, 196, 120)),
    ]);
    let sun = s.at(0.66, 0.66);
    s.glow(sun, s.u(0.75), c(255, 208, 130).gamma_multiply(0.65));
    s.p.circle_filled(sun, s.u(0.11), c(255, 232, 184));
    for (x, y, size, seed) in [
        (0.2, 0.26, 0.16, 3),
        (0.48, 0.17, 0.12, 8),
        (0.88, 0.30, 0.15, 5),
    ] {
        s.cloud(x, y, size, seed, c(255, 170, 150).gamma_multiply(0.16));
    }
    s.buildings(
        11,
        0.80,
        0.38,
        0.040,
        0.42,
        c(150, 84, 104),
        c(214, 126, 104),
        None,
    );
    s.buildings(
        23,
        0.81,
        0.56,
        0.052,
        0.35,
        c(74, 46, 84),
        c(128, 72, 92),
        Some((c(255, 214, 140), 0.16)),
    );
    s.buildings(
        37,
        0.83,
        0.46,
        0.070,
        0.88,
        c(30, 24, 50),
        c(52, 36, 62),
        Some((c(255, 206, 120), 0.30)),
    );
    s.water(
        0.82,
        c(118, 66, 86),
        c(34, 26, 52),
        0.66,
        c(255, 206, 140),
        4,
    );
}
fn night_city(s: &Canvas) {
    s.sky(&[
        (0.0, c(8, 14, 36)),
        (0.5, c(18, 38, 74)),
        (0.9, c(44, 84, 118)),
    ]);
    s.stars(5, 90, 0.55);
    let moon = s.at(0.20, 0.27);
    s.glow(moon, s.u(0.50), c(170, 200, 240).gamma_multiply(0.35));
    s.p.circle_filled(moon, s.u(0.10), c(236, 240, 246));
    s.p.circle_filled(
        moon + Vec2::new(-s.u(0.03), s.u(0.02)),
        s.u(0.018),
        c(206, 214, 226),
    );
    s.p.circle_filled(
        moon + Vec2::new(s.u(0.035), -s.u(0.03)),
        s.u(0.013),
        c(210, 218, 230),
    );
    s.buildings(
        51,
        0.92,
        0.50,
        0.045,
        0.6,
        c(28, 52, 84),
        c(42, 78, 108),
        Some((c(150, 200, 230), 0.10)),
    );
    s.buildings(
        64,
        0.95,
        0.66,
        0.058,
        0.68,
        c(14, 26, 48),
        c(24, 44, 70),
        Some((c(255, 214, 138), 0.34)),
    );
    s.buildings(
        79,
        1.0,
        0.40,
        0.085,
        0.05,
        c(8, 14, 28),
        c(12, 20, 36),
        Some((c(255, 190, 96), 0.42)),
    );
    // Street glow.
    s.glow(
        s.at(0.55, 1.05),
        s.u(0.7),
        c(255, 180, 90).gamma_multiply(0.30),
    );
}
fn ship(s: &Canvas, x: f32, y: f32, scale: f32, dark: Color32) {
    let o = s.at(x, y);
    let u = s.u(scale);
    let q = |dx: f32, dy: f32| o + Vec2::new(dx * u, dy * u);
    s.poly(
        vec![
            q(-1.55, -0.30),
            q(1.75, -0.36),
            q(1.45, 0.02),
            q(-1.40, 0.02),
        ],
        dark,
    );
    s.line(q(-1.48, -0.10), q(1.60, -0.12), 2.0, c(176, 66, 54));
    s.rect(
        q(-1.35, -0.95),
        q(-0.90, -0.29),
        dark.lerp_to_gamma(Color32::WHITE, 0.55),
    );
    s.rect(
        q(-1.42, -1.02),
        q(-0.82, -0.90),
        dark.lerp_to_gamma(Color32::WHITE, 0.68),
    );
    for i in 0..4 {
        let left = -1.28 + i as f32 * 0.10;
        s.rect(q(left, -0.84), q(left + 0.06, -0.76), c(255, 214, 130));
    }
    s.rect(q(-1.12, -1.25), q(-0.98, -1.0), c(170, 70, 56));
    let boxes = [
        c(186, 84, 62),
        c(70, 116, 152),
        c(206, 160, 78),
        c(94, 140, 110),
        c(150, 158, 166),
    ];
    for column in 0..7 {
        let height = 2 + (n(12, column) * 2.4) as u32;
        for level in 0..height {
            let left = -0.78 + column as f32 * 0.31;
            let top = -0.44 - level as f32 * 0.14;
            let color = boxes[(n(33, column * 8 + level) * 4.99) as usize];
            s.rect(
                q(left, top),
                q(left + 0.29, top + 0.13),
                color.lerp_to_gamma(dark, 0.25),
            );
        }
    }
}
fn crane(s: &Canvas, x: f32, base: f32, scale: f32, color: Color32) {
    let o = s.at(x, base);
    let u = s.u(scale);
    let q = |dx: f32, dy: f32| o + Vec2::new(dx * u, dy * u);
    let w = (u * 0.035).max(1.5);
    for (a, b) in [
        ((-0.22, 0.0), (-0.12, -1.0)),
        ((0.22, 0.0), (0.12, -1.0)),
        ((-0.18, -0.4), (0.18, -0.4)),
        ((-0.20, -0.2), (0.16, -0.7)),
        ((-0.55, -0.98), (1.15, -0.98)),
        ((0.0, -1.35), (1.05, -1.0)),
        ((0.0, -1.35), (-0.5, -1.0)),
        ((0.0, -1.35), (-0.1, -0.98)),
        ((0.0, -1.35), (0.1, -0.98)),
    ] {
        s.line(q(a.0, a.1), q(b.0, b.1), w, color);
    }
    s.line(q(0.75, -0.98), q(0.75, -0.55), 1.0, color);
    s.rect(q(0.64, -0.55), q(0.86, -0.45), c(206, 150, 70));
}
fn harbour(s: &Canvas) {
    s.sky(&[
        (0.0, c(28, 62, 92)),
        (0.35, c(78, 128, 144)),
        (0.58, c(206, 190, 158)),
        (0.68, c(250, 214, 160)),
    ]);
    let sun = s.at(0.30, 0.60);
    s.glow(sun, s.u(0.8), c(255, 222, 160).gamma_multiply(0.7));
    s.p.circle_filled(sun, s.u(0.07), c(255, 244, 212));
    for (x, y, size, seed) in [
        (0.62, 0.18, 0.14, 2),
        (0.12, 0.24, 0.12, 9),
        (0.86, 0.32, 0.13, 6),
    ] {
        s.cloud(x, y, size, seed, c(255, 236, 214).gamma_multiply(0.15));
    }
    s.ridge(14, 0.70, 0.16, c(110, 132, 140), c(150, 156, 150));
    s.buildings(
        17,
        0.69,
        0.13,
        0.024,
        0.62,
        c(84, 104, 116),
        c(116, 126, 128),
        None,
    );
    s.water(
        0.68,
        c(150, 152, 142),
        c(20, 52, 72),
        0.30,
        c(255, 236, 196),
        7,
    );
    for (x, scale) in [(0.67, 0.40), (0.80, 0.44), (0.93, 0.48)] {
        crane(s, x, 0.74, scale, c(36, 48, 60));
    }
    s.rect(s.at(0.58, 0.735), s.at(1.0, 0.80), c(26, 36, 46));
    ship(s, 0.30, 0.84, 0.26, c(24, 36, 50));
    for (x, y) in [(0.44, 0.30), (0.49, 0.25), (0.53, 0.34), (0.15, 0.42)] {
        let o = s.at(x, y);
        for d in [-1.0, 1.0] {
            s.line(o, o + Vec2::new(d * 6.0, -3.0), 1.3, c(238, 240, 236));
        }
    }
}
fn mountains(s: &Canvas) {
    s.sky(&[
        (0.0, c(20, 32, 62)),
        (0.45, c(72, 96, 136)),
        (0.80, c(208, 170, 160)),
    ]);
    s.stars(8, 40, 0.3);
    s.glow(
        s.at(0.72, 0.62),
        s.u(0.7),
        c(255, 200, 170).gamma_multiply(0.5),
    );
    s.ridge(21, 0.66, 0.42, c(150, 160, 190), c(190, 170, 176));
    s.ridge(34, 0.78, 0.40, c(94, 110, 148), c(140, 138, 160));
    s.band(
        0.66,
        0.86,
        Color32::TRANSPARENT,
        c(222, 196, 190).gamma_multiply(0.35),
    );
    s.ridge(47, 0.90, 0.32, c(48, 62, 92), c(72, 82, 108));
    s.ridge(58, 1.02, 0.24, c(20, 28, 46), c(16, 22, 36));
    // Watchtower and its searchlight over the frontier.
    let foot = s.at(0.24, 0.90);
    let u = s.u(1.0);
    let q = |dx: f32, dy: f32| foot + Vec2::new(dx * u, dy * u);
    let ink = c(12, 16, 28);
    s.beam(
        q(0.0, -0.44),
        1.42,
        0.10,
        u * 1.9,
        c(255, 244, 200).gamma_multiply(0.55),
    );
    for d in [-1.0, 1.0] {
        s.line(q(0.085 * d, 0.02), q(0.05 * d, -0.36), 2.5, ink);
        s.line(q(0.075 * d, -0.06), q(-0.06 * d, -0.22), 1.4, ink);
    }
    s.rect(q(-0.085, -0.37), q(0.085, -0.34), ink);
    s.rect(q(-0.07, -0.48), q(0.07, -0.36), ink);
    s.rect(q(-0.05, -0.46), q(0.05, -0.41), c(255, 220, 140));
    s.poly(vec![q(-0.10, -0.48), q(0.0, -0.56), q(0.10, -0.48)], ink);
    for i in 0..26 {
        let x = i as f32 * 0.04;
        let (a, b) = (s.at(x, 0.97), s.at(x, 0.88));
        s.line(a, b, 1.6, ink);
        for y in [0.90, 0.93, 0.96] {
            s.line(s.at(x, y), s.at(x + 0.04, y - 0.003), 0.9, ink);
        }
    }
}
const BANNERS: [[Color32; 3]; 6] = [
    [c(176, 52, 56), c(236, 228, 208), c(58, 92, 156)],
    [c(208, 164, 74), c(176, 52, 56), c(208, 164, 74)],
    [c(62, 128, 96), c(236, 228, 208), c(206, 128, 62)],
    [c(58, 92, 156), c(208, 164, 74), c(58, 92, 156)],
    [c(236, 228, 208), c(176, 52, 56), c(236, 228, 208)],
    [c(44, 60, 92), c(236, 228, 208), c(62, 128, 96)],
];
fn parade(s: &Canvas) {
    s.sky(&[
        (0.0, c(70, 116, 158)),
        (0.5, c(150, 184, 196)),
        (0.9, c(240, 222, 184)),
    ]);
    s.glow(
        s.at(0.5, 0.35),
        s.u(0.9),
        c(255, 246, 214).gamma_multiply(0.55),
    );
    s.cloud(0.18, 0.18, 0.15, 4, Color32::from_white_alpha(34));
    s.cloud(0.80, 0.15, 0.17, 7, Color32::from_white_alpha(34));
    s.buildings(
        91,
        0.84,
        0.30,
        0.09,
        0.5,
        c(166, 156, 150),
        c(196, 180, 160),
        None,
    );
    s.columns(0.31, 0.69, 0.84, 0.62, 8, c(216, 202, 176));
    s.band(0.83, 1.0, c(168, 148, 122), c(96, 80, 72));
    for (i, x) in [0.05, 0.15, 0.25, 0.74, 0.84, 0.94].into_iter().enumerate() {
        s.flag(
            s.at(x, 0.93),
            s.u(0.74 - 0.05 * (i % 2) as f32),
            BANNERS[i],
            i as f32 * 1.3,
        );
    }
    for i in 0..70 {
        let o = s.at(n(71, i * 3), n(71, i * 3 + 1) * 0.75);
        let color = BANNERS[(i % 6) as usize][(i % 3) as usize];
        s.poly(
            vec![
                o,
                o + Vec2::new(3.5, 1.0),
                o + Vec2::new(3.0, 3.5),
                o + Vec2::new(-0.5, 2.5),
            ],
            color.gamma_multiply(0.9),
        );
    }
    s.crowd(16, 0.88, 0.11, c(54, 46, 52), 0.25);
    s.crowd(29, 0.96, 0.14, c(24, 22, 30), 0.30);
}
fn storm(s: &Canvas) {
    s.sky(&[
        (0.0, c(14, 18, 30)),
        (0.45, c(38, 50, 72)),
        (0.72, c(86, 104, 118)),
    ]);
    s.glow(
        s.at(0.63, 0.30),
        s.u(0.9),
        c(140, 170, 230).gamma_multiply(0.45),
    );
    for i in 0..13 {
        s.cloud(
            n(3, i) * 1.1 - 0.05,
            0.02 + n(3, i + 30) * 0.24,
            0.42,
            i + 50,
            if i % 3 == 0 {
                c(74, 88, 112).gamma_multiply(0.42)
            } else {
                c(10, 14, 24).gamma_multiply(0.62)
            },
        );
    }
    s.bolt(s.at(0.63, 0.20), s.at(0.58, 0.74), 6);
    s.bolt(s.at(0.86, 0.16), s.at(0.90, 0.56), 19);
    s.ridge(66, 0.80, 0.14, c(38, 48, 62), c(30, 38, 50));
    for (i, (x, h)) in [(0.12, 0.60), (0.36, 0.46), (0.54, 0.36)]
        .into_iter()
        .enumerate()
    {
        pylon(s, x, 0.86 - i as f32 * 0.02, h);
    }
    // Lines sag between the towers.
    for (a, b) in [
        ((-0.10, 0.20), (0.12, 0.33)),
        ((0.12, 0.33), (0.36, 0.44)),
        ((0.36, 0.44), (0.54, 0.51)),
        ((0.54, 0.51), (0.70, 0.60)),
    ] {
        for lift in [0.0, 0.055] {
            let path = (0..=12)
                .map(|i| {
                    let t = i as f32 / 12.0;
                    s.at(
                        a.0 + (b.0 - a.0) * t,
                        a.1 + (b.1 - a.1) * t + lift + 0.07 * 4.0 * t * (1.0 - t),
                    )
                })
                .collect();
            s.p.add(Shape::line(path, Stroke::new(1.0_f32, c(12, 16, 24))));
        }
    }
    s.ground(
        |x| 0.86 + 0.02 * (x * 9.0).sin(),
        1.0,
        c(18, 24, 32),
        c(8, 11, 17),
    );
    for i in 0..150 {
        let o = s.at(n(88, i * 2) * 1.1, n(88, i * 2 + 1));
        s.line(
            o,
            o + Vec2::new(-4.0, 13.0),
            1.0,
            c(190, 210, 235).gamma_multiply(0.18),
        );
    }
}
fn pylon(s: &Canvas, x: f32, base: f32, h: f32) {
    let o = s.at(x, base);
    let u = s.u(h);
    let q = |dx: f32, dy: f32| o + Vec2::new(dx * u, dy * u);
    let ink = c(12, 16, 24);
    for d in [-1.0, 1.0] {
        s.line(q(0.14 * d, 0.0), q(0.03 * d, -0.95), 2.0, ink);
        s.line(q(0.12 * d, -0.12), q(-0.09 * d, -0.42), 1.2, ink);
        s.line(q(0.09 * d, -0.42), q(-0.06 * d, -0.68), 1.2, ink);
        s.line(q(0.0, -1.0), q(0.24 * d, -0.86), 1.4, ink);
        s.line(q(0.0, -0.84), q(0.28 * d, -0.72), 1.4, ink);
    }
    s.line(q(-0.26, -0.86), q(0.26, -0.86), 2.0, ink);
    s.line(q(-0.30, -0.72), q(0.30, -0.72), 2.0, ink);
}
fn hall(s: &Canvas) {
    // Panelled chamber lit from above.
    s.sky(&[
        (0.0, c(34, 24, 26)),
        (0.45, c(92, 62, 44)),
        (1.0, c(52, 34, 30)),
    ]);
    for i in 0..15 {
        let x = i as f32 / 14.0;
        s.line(
            s.at(x, 0.0),
            s.at(x, 0.66),
            1.0,
            Color32::from_black_alpha(70),
        );
    }
    s.line(s.at(0.0, 0.14), s.at(1.0, 0.14), 2.0, c(170, 124, 70));
    s.line(s.at(0.0, 0.66), s.at(1.0, 0.66), 2.0, c(40, 26, 24));
    // Emblem.
    let o = s.at(0.5, 0.33);
    s.glow(o, s.u(0.55), c(255, 214, 140).gamma_multiply(0.55));
    s.p.circle_filled(o, s.u(0.165), c(38, 62, 90));
    s.p.circle_stroke(o, s.u(0.165), Stroke::new(2.5_f32, c(230, 190, 110)));
    for k in [0.33, 0.70] {
        s.p.add(Shape::ellipse_stroke(
            o,
            Vec2::new(s.u(0.165 * k), s.u(0.165)),
            Stroke::new(1.1_f32, c(220, 186, 120)),
        ));
    }
    for dy in [-0.085_f32, 0.0, 0.085] {
        let half = (0.165_f32.powi(2) - dy * dy).sqrt();
        s.line(
            o + Vec2::new(-s.u(half), s.u(dy)),
            o + Vec2::new(s.u(half), s.u(dy)),
            1.1,
            c(220, 186, 120),
        );
    }
    for (i, x) in [0.06, 0.14, 0.22, 0.30, 0.66, 0.74, 0.82, 0.90]
        .into_iter()
        .enumerate()
    {
        s.flag(s.at(x, 0.70), s.u(0.48), BANNERS[i % 6], i as f32 * 0.9);
    }
    for x in [0.2, 0.5, 0.8] {
        s.beam(
            s.at(x, -0.05),
            std::f32::consts::PI,
            0.35,
            s.u(0.95),
            c(255, 226, 160).gamma_multiply(0.20),
        );
    }
    // Delegates behind a curved table.
    for i in 0..11 {
        let t = (i as f32 + 0.5) / 11.0;
        let x = 0.08 + t * 0.84;
        let y = 0.735 - 0.055 * (1.0 - (2.0 * t - 1.0).powi(2));
        let q = s.at(x, y);
        let head = s.u(0.034);
        let ink = c(22, 18, 24);
        s.p.circle_filled(q - Vec2::new(0.0, head * 1.7), head, ink);
        s.p.rect_filled(
            Rect::from_min_max(
                q - Vec2::new(head * 1.9, head * 0.6),
                q + Vec2::new(head * 1.9, s.u(0.14)),
            ),
            head,
            ink,
        );
        s.poly(
            vec![
                q + Vec2::new(-head * 0.45, -head * 0.6),
                q + Vec2::new(head * 0.45, -head * 0.6),
                q + Vec2::new(0.0, head * 1.2),
            ],
            c(214, 208, 198),
        );
    }
    let curve = |x: f32| 0.80 - 0.055 * (1.0 - (2.0 * x - 1.0).powi(2));
    s.ground(curve, 1.0, c(134, 84, 48), c(50, 30, 24));
    s.ground(|x| curve(x) + 0.035, 1.0, c(88, 54, 36), c(32, 20, 20));
    for i in 0..11 {
        let t = (i as f32 + 0.5) / 11.0;
        let x = 0.08 + t * 0.84;
        let q = s.at(x, curve(x) + 0.012);
        s.rect(
            q - Vec2::new(7.0, 2.0),
            q + Vec2::new(7.0, 2.0),
            c(240, 232, 212),
        );
        s.line(
            q + Vec2::new(11.0, 1.0),
            q + Vec2::new(14.0, -9.0),
            1.4,
            c(20, 18, 22),
        );
    }
}
fn fields(s: &Canvas) {
    s.sky(&[
        (0.0, c(70, 124, 164)),
        (0.35, c(162, 192, 184)),
        (0.60, c(252, 220, 150)),
    ]);
    let sun = s.at(0.38, 0.50);
    s.glow(sun, s.u(0.95), c(255, 232, 160).gamma_multiply(0.75));
    s.p.circle_filled(sun, s.u(0.09), c(255, 250, 222));
    s.cloud(0.72, 0.18, 0.18, 4, Color32::from_white_alpha(36));
    s.cloud(0.10, 0.22, 0.14, 8, Color32::from_white_alpha(32));
    s.ridge(27, 0.64, 0.12, c(116, 142, 130), c(150, 160, 120));
    s.ground(
        |x| 0.62 + 0.03 * (x * 5.0).sin(),
        1.0,
        c(168, 158, 78),
        c(150, 130, 60),
    );
    for i in 0..18 {
        let x = 0.02 + n(55, i) * 0.60;
        let o = s.at(x, 0.625 + 0.03 * (x * 5.0).sin());
        s.p.circle_filled(o, s.u(0.022 + n(55, i + 40) * 0.02), c(70, 96, 62));
    }
    // Farmstead and silos.
    for (x, h) in [(0.77, 0.27), (0.825, 0.32), (0.88, 0.27)] {
        let (a, b) = (s.at(x, 0.68 - h), s.at(x + 0.043, 0.70));
        gradient(
            s.p,
            Rect::from_min_max(a, b),
            c(214, 206, 190),
            c(150, 140, 126),
        );
        s.rect(
            a + Vec2::new((b.x - a.x) * 0.62, 0.0),
            b,
            Color32::from_black_alpha(50),
        );
        let middle = (a.x + b.x) / 2.0;
        s.poly(
            vec![a, Pos2::new(middle, a.y - s.u(0.055)), Pos2::new(b.x, a.y)],
            c(170, 74, 56),
        );
    }
    let barn = s.at(0.68, 0.70);
    let q = |dx: f32, dy: f32| barn + Vec2::new(s.u(dx), s.u(dy));
    s.rect(q(-0.14, -0.14), q(0.14, 0.0), c(150, 58, 46));
    s.poly(
        vec![
            q(-0.17, -0.13),
            q(-0.08, -0.23),
            q(0.08, -0.23),
            q(0.17, -0.13),
        ],
        c(74, 44, 44),
    );
    s.rect(q(-0.045, -0.09), q(0.045, 0.0), c(84, 34, 32));
    // Furrows converge on the horizon.
    let near = |x: f32| 0.72 + 0.02 * (x * 4.0 + 1.0).sin();
    s.ground(near, 1.0, c(226, 180, 78), c(150, 98, 38));
    for i in 0..34 {
        let t = i as f32 / 33.0;
        let top = 0.44 + (t - 0.5) * 0.9;
        let bottom = 0.44 + (t - 0.5) * 3.6;
        s.line(
            s.at(top, near(top) + 0.01),
            s.at(bottom, 1.0),
            1.6,
            c(122, 78, 30).gamma_multiply(0.45),
        );
    }
    for i in 0..230 {
        let x = n(77, i * 2);
        let depth = n(77, i * 2 + 1);
        let y = 0.76 + depth * 0.28;
        let tall = s.u(0.02 + depth * 0.055);
        let o = s.at(x, y);
        let lean = (n(77, i + 900) - 0.3) * tall * 0.5;
        s.line(
            o,
            o + Vec2::new(lean, -tall),
            1.0 + depth * 0.8,
            c(250, 212, 110).gamma_multiply(0.75),
        );
        s.p.circle_filled(
            o + Vec2::new(lean, -tall),
            0.9 + depth * 1.1,
            c(255, 226, 134),
        );
    }
}
fn stage(s: &Canvas) {
    s.sky(&[
        (0.0, c(16, 10, 36)),
        (0.6, c(58, 24, 74)),
        (1.0, c(20, 10, 30)),
    ]);
    s.glow(
        s.at(0.5, 0.68),
        s.u(0.95),
        c(255, 120, 150).gamma_multiply(0.55),
    );
    let colors = [
        c(255, 120, 170),
        c(120, 190, 255),
        c(255, 206, 120),
        c(170, 130, 255),
        c(120, 240, 210),
    ];
    for i in 0..10 {
        let x = 0.09 + i as f32 * 0.091;
        s.beam(
            s.at(x, 0.12),
            std::f32::consts::PI + (x - 0.5) * 1.1 * if i % 2 == 0 { 1.0 } else { -0.7 },
            0.10,
            s.u(1.05),
            colors[i % 5].gamma_multiply(0.50),
        );
    }
    let ink = c(10, 8, 20);
    s.rect(s.at(0.05, 0.08), s.at(0.95, 0.12), ink);
    for i in 0..30 {
        let x = 0.05 + i as f32 * 0.03;
        s.line(s.at(x, 0.08), s.at(x + 0.03, 0.12), 1.0, c(70, 56, 96));
    }
    for i in 0..10 {
        let o = s.at(0.09 + i as f32 * 0.091, 0.135);
        s.glow(o, s.u(0.07), Color32::from_white_alpha(170));
        s.p.circle_filled(o, 2.6, Color32::WHITE);
    }
    for x in [0.06, 0.88] {
        s.rect(s.at(x, 0.12), s.at(x + 0.06, 0.74), ink);
        for i in 0..5 {
            let o = s.at(x + 0.03, 0.22 + i as f32 * 0.11);
            s.p.circle_filled(o, s.u(0.040), c(34, 28, 50));
            s.p.circle_filled(o, s.u(0.018), c(70, 60, 96));
        }
    }
    s.rect(s.at(0.10, 0.72), s.at(0.90, 0.80), c(26, 16, 40));
    s.line(s.at(0.10, 0.72), s.at(0.90, 0.72), 2.0, c(255, 170, 190));
    // The band.
    for (x, lift) in [(0.36, 0.0), (0.50, 0.03), (0.64, 0.0)] {
        let o = s.at(x, 0.72 - lift);
        let u = s.u(0.21);
        let q = |dx: f32, dy: f32| o + Vec2::new(dx * u, dy * u);
        s.p.circle_filled(q(0.0, -0.92), u * 0.11, ink);
        s.poly(
            vec![
                q(-0.15, -0.76),
                q(0.15, -0.76),
                q(0.09, -0.38),
                q(-0.09, -0.38),
            ],
            ink,
        );
        s.line(q(-0.06, -0.40), q(-0.16, lift * 5.0), u * 0.10, ink);
        s.line(q(0.06, -0.40), q(0.15, lift * 5.0), u * 0.10, ink);
        if lift > 0.0 {
            s.line(q(0.12, -0.70), q(0.30, -1.10), u * 0.07, ink);
            s.line(q(-0.13, -0.70), q(-0.10, -0.95), u * 0.07, ink);
        } else {
            s.line(q(-0.26, -0.36), q(0.34, -0.72), u * 0.06, ink);
            s.p.circle_filled(q(-0.14, -0.45), u * 0.12, ink);
        }
    }
    s.crowd(41, 0.90, 0.12, c(30, 14, 42), 0.55);
    s.crowd(43, 0.98, 0.15, c(10, 6, 18), 0.65);
}
fn square(s: &Canvas) {
    s.sky(&[
        (0.0, c(92, 104, 120)),
        (0.45, c(160, 160, 158)),
        (0.85, c(226, 204, 170)),
    ]);
    s.cloud(0.25, 0.16, 0.22, 4, c(70, 80, 96).gamma_multiply(0.28));
    s.cloud(0.76, 0.20, 0.24, 12, c(70, 80, 96).gamma_multiply(0.28));
    s.buildings(
        19,
        0.80,
        0.34,
        0.07,
        0.1,
        c(122, 118, 122),
        c(160, 148, 138),
        Some((c(90, 88, 96), 0.45)),
    );
    // Domed parliament.
    let stone = c(196, 182, 158);
    let shade = c(122, 110, 102);
    let o = s.at(0.5, 0.42);
    s.p.circle_filled(o, s.u(0.150), shade);
    s.p.circle_filled(o + Vec2::new(-s.u(0.012), 0.0), s.u(0.138), stone);
    s.rect(
        s.at(0.5, 0.42) - Vec2::new(s.u(0.17), 0.0),
        s.at(0.5, 0.52) + Vec2::new(s.u(0.17), 0.0),
        stone,
    );
    s.rect(
        s.at(0.5, 0.42) - Vec2::new(s.u(0.17), 0.0),
        s.at(0.5, 0.435) + Vec2::new(s.u(0.17), 0.0),
        shade,
    );
    s.line(
        o - Vec2::new(0.0, s.u(0.14)),
        o - Vec2::new(0.0, s.u(0.26)),
        2.5,
        shade,
    );
    s.columns(0.31, 0.69, 0.82, 0.32, 9, stone);
    s.band(0.80, 1.0, c(140, 124, 108), c(70, 62, 62));
    let papers = [
        c(238, 232, 216),
        c(206, 84, 66),
        c(238, 206, 112),
        c(238, 232, 216),
    ];
    for i in 0..15 {
        let x = 0.03 + i as f32 * 0.066 + (n(61, i) - 0.5) * 0.03;
        let y = 0.60 + n(61, i + 20) * 0.13;
        let tilt = (n(61, i + 40) - 0.5) * 0.35;
        let size = s.u(0.052 + n(61, i + 60) * 0.02);
        let o = s.at(x, y);
        s.line(o, s.at(x - tilt * 0.03, 0.95), 2.0, c(74, 56, 44));
        let spin = |dx: f32, dy: f32| {
            o + Vec2::new(
                dx * tilt.cos() - dy * tilt.sin(),
                dx * tilt.sin() + dy * tilt.cos(),
            )
        };
        let paper = papers[(i % 4) as usize];
        s.poly(
            vec![
                spin(-size * 1.35, -size),
                spin(size * 1.35, -size),
                spin(size * 1.35, size),
                spin(-size * 1.35, size),
            ],
            paper,
        );
        for (k, width) in [(-0.4, 0.9), (0.05, 0.7), (0.5, 0.85)] {
            s.line(
                spin(-size * width, size * k),
                spin(size * width, size * k),
                1.6,
                paper.lerp_to_gamma(Color32::BLACK, 0.6),
            );
        }
    }
    s.crowd(24, 0.84, 0.10, c(78, 68, 72), 0.3);
    s.crowd(35, 0.91, 0.12, c(48, 42, 50), 0.4);
    s.crowd(52, 0.98, 0.15, c(22, 20, 28), 0.4);
}
fn bridge(s: &Canvas) {
    s.sky(&[
        (0.0, c(46, 78, 116)),
        (0.4, c(148, 162, 172)),
        (0.66, c(250, 202, 156)),
    ]);
    let sun = s.at(0.50, 0.62);
    s.glow(sun, s.u(0.9), c(255, 216, 160).gamma_multiply(0.7));
    s.p.circle_filled(sun, s.u(0.10), c(255, 240, 206));
    s.ridge(44, 0.72, 0.18, c(118, 130, 146), c(176, 160, 150));
    s.water(
        0.70,
        c(196, 164, 142),
        c(30, 56, 82),
        0.50,
        c(255, 230, 190),
        13,
    );
    let ink = c(30, 36, 50);
    let deck = |x: f32| 0.655 - 0.035 * (1.0 - (2.0 * x - 1.0).powi(2));
    for tower in [0.27, 0.73] {
        let (top, foot) = (s.at(tower, 0.10), s.at(tower, 0.86));
        for i in 1..=9 {
            for d in [-1.0, 1.0] {
                let reach = tower + d * i as f32 * 0.0255;
                s.line(
                    Pos2::new(top.x, top.y + i as f32 * s.u(0.018)),
                    s.at(reach, deck(reach)),
                    1.1,
                    c(52, 60, 78),
                );
            }
        }
        for d in [-1.0, 1.0] {
            s.line(
                Pos2::new(foot.x + d * s.u(0.055), foot.y),
                Pos2::new(top.x + d * s.u(0.012), top.y),
                s.u(0.022),
                ink,
            );
        }
        s.line(
            s.at(tower, 0.42) - Vec2::new(s.u(0.03), 0.0),
            s.at(tower, 0.42) + Vec2::new(s.u(0.03), 0.0),
            3.0,
            ink,
        );
        s.p.circle_filled(top, 2.6, c(255, 96, 76));
        s.rect(
            foot - Vec2::new(s.u(0.09), s.u(0.02)),
            foot + Vec2::new(s.u(0.09), s.u(0.03)),
            c(44, 48, 60),
        );
    }
    let path: Vec<_> = (0..=40)
        .map(|i| {
            let x = i as f32 / 40.0;
            s.at(x, deck(x) + 0.012)
        })
        .collect();
    s.p.add(Shape::line(path, Stroke::new(s.u(0.034), ink)));
    for i in 0..15 {
        let x = n(28, i);
        let o = s.at(x, deck(x) - 0.012);
        s.rect(o, o + Vec2::new(7.0, 3.5), c(230, 214, 180));
    }
}
fn launch(s: &Canvas) {
    s.sky(&[
        (0.0, c(8, 12, 34)),
        (0.5, c(38, 42, 88)),
        (0.80, c(170, 96, 92)),
        (0.95, c(250, 176, 110)),
    ]);
    s.stars(31, 110, 0.6);
    let o = s.at(0.55, 0.26);
    let foot = s.at(0.55, 0.90);
    s.glow(foot, s.u(0.75), c(255, 190, 110).gamma_multiply(0.75));
    // Exhaust column, widening as it falls.
    for i in 0..30 {
        let t = i as f32 / 29.0;
        let q = o + (foot - o) * (0.24 + t * 0.76);
        let wobble = (n(47, i) - 0.5) * s.u(0.05) * t;
        s.glow(
            q + Vec2::new(wobble, 0.0),
            s.u(0.05 + t * 0.12),
            c(255, 226, 190).gamma_multiply(0.42 - 0.18 * t),
        );
    }
    for i in 0..30 {
        let side = n(48, i) - 0.5;
        s.glow(
            foot + Vec2::new(side * s.u(1.7), -n(48, i + 50) * s.u(0.13)),
            s.u(0.15),
            c(240, 196, 170).gamma_multiply(0.30),
        );
    }
    let u = s.u(0.15);
    let q = |dx: f32, dy: f32| o + Vec2::new(dx * u, dy * u);
    s.glow(q(0.0, 1.35), u * 1.5, c(255, 220, 140).gamma_multiply(0.9));
    s.poly(
        vec![q(-0.13, 0.98), q(0.13, 0.98), q(0.0, 2.0)],
        c(255, 246, 214),
    );
    for d in [-1.0, 1.0] {
        s.poly(
            vec![q(0.15 * d, 0.52), q(0.40 * d, 1.08), q(0.15 * d, 0.95)],
            c(176, 62, 54),
        );
    }
    s.rect(q(-0.18, -0.45), q(0.18, 1.0), c(232, 230, 224));
    s.rect(q(0.05, -0.45), q(0.18, 1.0), c(172, 174, 184));
    s.poly(
        vec![
            q(-0.18, -0.44),
            q(-0.10, -0.80),
            q(0.0, -1.0),
            q(0.10, -0.80),
            q(0.18, -0.44),
        ],
        c(176, 62, 54),
    );
    s.p.circle_filled(q(0.0, -0.16), u * 0.085, c(40, 66, 104));
    // Gantry and observers.
    let ink = c(14, 14, 28);
    let g = s.at(0.72, 0.94);
    for i in 0..9 {
        let y = i as f32 * s.u(0.065);
        s.line(
            g + Vec2::new(-9.0, -y),
            g + Vec2::new(9.0, -y - s.u(0.065)),
            1.5,
            ink,
        );
    }
    for dx in [-9.0, 9.0] {
        s.line(
            g + Vec2::new(dx, 0.0),
            g + Vec2::new(dx, -s.u(0.60)),
            2.5,
            ink,
        );
    }
    s.line(
        g + Vec2::new(-34.0, -s.u(0.52)),
        g + Vec2::new(9.0, -s.u(0.52)),
        3.0,
        ink,
    );
    s.ground(|x| 0.92 + 0.012 * (x * 7.0).sin(), 1.0, ink, c(8, 8, 16));
    for i in 0..7 {
        let q = s.at(0.13 + i as f32 * 0.032, 0.905 - n(9, i) * 0.012);
        s.p.circle_filled(q, s.u(0.016), ink);
        s.line(q, q + Vec2::new(0.0, s.u(0.05)), s.u(0.026), ink);
    }
}
fn road(s: &Canvas) {
    s.sky(&[
        (0.0, c(40, 48, 78)),
        (0.4, c(126, 96, 110)),
        (0.72, c(240, 160, 104)),
    ]);
    let sun = s.at(0.76, 0.58);
    s.glow(sun, s.u(0.85), c(255, 196, 120).gamma_multiply(0.7));
    s.p.circle_filled(sun, s.u(0.10), c(255, 226, 170));
    s.cloud(0.30, 0.22, 0.20, 4, c(255, 170, 140).gamma_multiply(0.14));
    s.ridge(39, 0.70, 0.22, c(122, 90, 106), c(170, 116, 104));
    s.ridge(53, 0.80, 0.15, c(78, 58, 76), c(110, 76, 80));
    let hill = |x: f32| 0.88 - 0.17 * x - 0.02 * (x * 6.0).sin();
    s.ground(hill, 1.0, c(38, 30, 44), c(18, 15, 26));
    // Walkers, with bundles and children, climbing towards the light.
    let ink = c(20, 16, 28);
    for i in 0..19 {
        let x = 0.03 + i as f32 * 0.049 + (n(83, i) - 0.5) * 0.015;
        let child = n(83, i + 30) < 0.25;
        let u = s.u(if child { 0.10 } else { 0.165 }) * (1.12 - x * 0.40);
        let o = s.at(x, hill(x) + 0.008);
        let q = |dx: f32, dy: f32| o + Vec2::new(dx * u, dy * u);
        s.p.circle_filled(q(0.03, -0.90), u * 0.10, ink);
        s.poly(
            vec![
                q(-0.10, -0.76),
                q(0.13, -0.76),
                q(0.16, -0.34),
                q(-0.14, -0.34),
            ],
            ink,
        );
        s.line(q(-0.03, -0.38), q(-0.15, 0.0), u * 0.10, ink);
        s.line(q(0.05, -0.38), q(0.16, 0.0), u * 0.10, ink);
        match (n(83, i + 60) * 4.0) as u32 {
            0 => {
                s.p.circle_filled(q(-0.17, -0.60), u * 0.15, ink);
            }
            1 => s.rect(q(0.16, -0.36), q(0.38, -0.18), ink),
            2 => s.line(q(0.12, -0.60), q(0.30, 0.02), 1.4, ink),
            _ => {}
        }
    }
    for (x, h) in [(0.12, 0.5), (0.47, 0.42), (0.80, 0.34)] {
        let a = s.at(x, hill(x));
        let b = a - Vec2::new(0.0, s.u(h));
        s.line(a, b, 2.2, ink);
        s.line(b + Vec2::new(-9.0, 6.0), b + Vec2::new(9.0, 6.0), 2.0, ink);
    }
}
fn warship(s: &Canvas, x: f32, y: f32, scale: f32, ink: Color32) {
    let o = s.at(x, y);
    let u = s.u(scale);
    let q = |dx: f32, dy: f32| o + Vec2::new(dx * u, dy * u);
    s.poly(
        vec![q(-1.6, -0.20), q(1.9, -0.30), q(1.5, 0.03), q(-1.5, 0.03)],
        ink,
    );
    s.rect(q(-0.85, -0.42), q(0.75, -0.18), ink);
    s.poly(
        vec![
            q(-0.35, -0.42),
            q(-0.22, -0.72),
            q(0.30, -0.72),
            q(0.48, -0.42),
        ],
        ink,
    );
    s.poly(
        vec![
            q(-0.75, -0.40),
            q(-0.70, -0.62),
            q(-0.45, -0.62),
            q(-0.40, -0.40),
        ],
        ink,
    );
    s.line(q(0.05, -0.70), q(0.05, -1.25), 2.0, ink);
    for (dy, half) in [(-0.95, 0.17), (-1.08, 0.11)] {
        s.line(q(0.05 - half, dy), q(0.05 + half, dy), 1.6, ink);
    }
    // Turrets, guns raised.
    for (dx, reach) in [(1.02, 0.42), (-1.12, -0.40)] {
        s.rect(q(dx - 0.14, -0.36), q(dx + 0.14, -0.20), ink);
        s.line(q(dx, -0.31), q(dx + reach, -0.50), 2.4, ink);
    }
    for i in 0..5 {
        let left = -0.18 + i as f32 * 0.10;
        s.rect(q(left, -0.64), q(left + 0.05, -0.59), c(255, 190, 110));
    }
}
fn war(s: &Canvas) {
    s.sky(&[
        (0.0, c(18, 12, 26)),
        (0.35, c(74, 26, 38)),
        (0.60, c(186, 66, 46)),
        (0.70, c(250, 158, 84)),
    ]);
    s.glow(
        s.at(0.40, 0.68),
        s.u(0.95),
        c(255, 150, 70).gamma_multiply(0.60),
    );
    for i in 0..12 {
        s.cloud(
            n(5, i),
            0.03 + n(5, i + 30) * 0.36,
            0.32,
            i + 70,
            if i % 3 == 0 {
                c(220, 90, 60).gamma_multiply(0.20)
            } else {
                c(16, 10, 18).gamma_multiply(0.55)
            },
        );
    }
    for (x, tilt) in [(0.08, 0.30), (0.21, -0.12), (0.93, -0.42)] {
        s.beam(
            s.at(x, 0.70),
            tilt,
            0.05,
            s.u(0.95),
            c(255, 226, 180).gamma_multiply(0.40),
        );
    }
    s.ridge(73, 0.71, 0.08, c(62, 28, 38), c(80, 34, 40));
    // Smoke leaning downwind from fires on the shore.
    for (x, seed) in [(0.12, 1), (0.27, 2), (0.76, 3)] {
        s.glow(s.at(x, 0.69), s.u(0.10), c(255, 190, 90));
        for i in 0..14 {
            let t = i as f32 / 13.0;
            s.glow(
                s.at(x + t * 0.09, 0.67 - t * 0.46)
                    + Vec2::new((n(seed, i) - 0.5) * s.u(0.05), 0.0),
                s.u(0.045 + t * 0.10),
                c(14, 10, 16).gamma_multiply(0.62 - 0.35 * t),
            );
        }
    }
    s.water(
        0.70,
        c(170, 72, 52),
        c(20, 14, 28),
        0.40,
        c(255, 178, 110),
        21,
    );
    let ink = c(12, 10, 18);
    warship(s, 0.87, 0.755, 0.12, c(38, 20, 30));
    warship(s, 0.62, 0.86, 0.22, ink);
    // Muzzle flash.
    let flash = s.at(0.62, 0.86) + Vec2::new(s.u(0.22) * 1.52, -s.u(0.22) * 0.55);
    s.glow(flash, s.u(0.17), c(255, 214, 130));
    s.glow(flash, s.u(0.06), Color32::WHITE);
    // Jets in echelon with their trails.
    for (x, y, k) in [(0.62, 0.20, 1.0), (0.52, 0.29, 0.8), (0.74, 0.32, 0.8)] {
        let o = s.at(x, y);
        let u = s.u(0.085 * k);
        let along = Vec2::new(0.94, -0.34);
        let across = Vec2::new(0.34, 0.94);
        let q = |a: f32, b: f32| o + along * (a * u) + across * (b * u);
        s.line(
            q(-0.9, 0.0),
            q(-7.0, 0.15),
            1.6,
            c(255, 206, 170).gamma_multiply(0.35),
        );
        s.poly(vec![q(1.2, 0.0), q(-0.8, 0.13), q(-0.8, -0.13)], ink);
        for d in [-1.0, 1.0] {
            s.poly(
                vec![
                    q(0.25, 0.0),
                    q(-0.55, 0.78 * d),
                    q(-0.75, 0.78 * d),
                    q(-0.45, 0.0),
                ],
                ink,
            );
            s.poly(
                vec![
                    q(-0.55, 0.0),
                    q(-1.0, 0.36 * d),
                    q(-1.12, 0.36 * d),
                    q(-0.85, 0.0),
                ],
                ink,
            );
        }
        s.glow(q(-0.95, 0.0), u * 0.35, c(255, 170, 90));
    }
}
