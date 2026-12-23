//! Quieter settings: a sick-room, a courtroom, a desk at night, a river and a station.
use super::*;

const INK: Color32 = c(16, 16, 24);

/// A hospital ward in the early morning.
pub(super) fn ward(s: &Canvas) {
    s.sky(&[
        (0.0, c(58, 92, 104)),
        (0.55, c(142, 172, 170)),
        (0.74, c(172, 190, 180)),
    ]);
    // Tall windows with the light behind them.
    for (i, x) in [0.06, 0.29, 0.52, 0.75].into_iter().enumerate() {
        let pane = Rect::from_min_max(s.at(x, 0.08), s.at(x + 0.16, 0.56));
        s.haze(
            pane.center(),
            pane.size() * 1.1,
            c(255, 236, 190).gamma_multiply(0.45),
        );
        gradient(s.p, pane, c(190, 214, 222), c(255, 226, 176));
        s.buildings_in(pane, 140 + i as u32, c(132, 150, 160));
        let frame = c(224, 226, 216);
        s.p.rect_stroke(
            pane,
            0.0,
            Stroke::new(3.0_f32, frame),
            egui::StrokeKind::Outside,
        );
        s.line(pane.center_top(), pane.center_bottom(), 2.0, frame);
        let bar = pane.top() + pane.height() * 0.36;
        s.line(
            Pos2::new(pane.left(), bar),
            Pos2::new(pane.right(), bar),
            2.0,
            frame,
        );
    }
    s.band(0.74, 1.0, c(120, 138, 134), c(44, 56, 62));
    for x in [0.10, 0.33, 0.56, 0.79] {
        s.poly(
            vec![
                s.at(x, 0.76),
                s.at(x + 0.12, 0.76),
                s.at(x + 0.06, 1.0),
                s.at(x - 0.12, 1.0),
            ],
            c(255, 236, 196).gamma_multiply(0.13),
        );
    }
    for x in [0.05, 0.28, 0.51, 0.74] {
        bed(s, x);
    }
    nurse(s, 0.455, 0.90);
}
fn bed(s: &Canvas, x: f32) {
    let o = s.at(x, 0.86);
    let q = |dx: f32, dy: f32| o + Vec2::new(s.u(dx), s.u(dy));
    let steel = c(74, 88, 96);
    for dx in [0.0, 0.46] {
        s.line(q(dx, -0.24), q(dx, 0.04), 3.0, steel);
    }
    s.line(q(-0.005, -0.24), q(0.0, -0.10), 3.0, steel);
    s.p.rect_filled(
        Rect::from_min_max(q(0.0, -0.13), q(0.46, -0.03)),
        3.0,
        c(226, 230, 224),
    );
    // A sleeper under the blanket, and the pillow.
    s.p.rect_filled(
        Rect::from_min_max(q(0.02, -0.19), q(0.13, -0.11)),
        4.0,
        c(246, 246, 240),
    );
    s.p.circle_filled(q(0.10, -0.185), s.u(0.032), c(98, 72, 60));
    let hump = (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0;
            q(
                0.14 + t * 0.32,
                -0.13 - 0.075 * (t * std::f32::consts::PI).sin().max(0.0).powf(0.6),
            )
        })
        .chain([q(0.46, -0.06), q(0.14, -0.06)])
        .collect();
    s.poly(hump, c(104, 142, 156));
    // Drip stand.
    s.line(q(-0.05, -0.42), q(-0.05, 0.04), 1.6, steel);
    s.line(q(-0.05, -0.42), q(-0.01, -0.42), 1.6, steel);
    s.p.rect_filled(
        Rect::from_min_max(q(-0.035, -0.41), q(0.01, -0.32)),
        2.0,
        c(222, 238, 240),
    );
    s.line(q(-0.012, -0.32), q(0.05, -0.12), 1.0, c(210, 226, 228));
}
fn nurse(s: &Canvas, x: f32, base: f32) {
    let o = s.at(x, base);
    let q = |dx: f32, dy: f32| o + Vec2::new(s.u(dx), s.u(dy));
    let coat = c(240, 242, 238);
    s.line(q(-0.025, -0.10), q(-0.03, 0.05), 4.0, c(46, 56, 68));
    s.line(q(0.025, -0.10), q(0.03, 0.05), 4.0, c(46, 56, 68));
    s.poly(
        vec![
            q(-0.055, -0.36),
            q(0.055, -0.36),
            q(0.075, -0.08),
            q(-0.075, -0.08),
        ],
        coat,
    );
    s.line(q(0.05, -0.33), q(0.11, -0.22), 5.0, coat);
    s.line(q(0.11, -0.22), q(0.05, -0.20), 4.0, coat);
    s.poly(
        vec![
            q(0.02, -0.27),
            q(0.10, -0.25),
            q(0.09, -0.17),
            q(0.01, -0.19),
        ],
        c(176, 128, 74),
    );
    s.p.circle_filled(q(0.0, -0.42), s.u(0.045), c(120, 86, 68));
    s.p.circle_filled(q(-0.008, -0.437), s.u(0.043), c(44, 32, 34));
}

/// A courtroom from the public benches.
pub(super) fn court(s: &Canvas) {
    s.sky(&[
        (0.0, c(44, 34, 34)),
        (0.4, c(108, 78, 56)),
        (0.8, c(74, 50, 40)),
    ]);
    // Light from a high window crosses the panelling.
    for x in [0.02, 0.17, 0.75, 0.90] {
        gradient(
            s.p,
            Rect::from_min_max(s.at(x, 0.12), s.at(x + 0.09, 0.62)),
            c(124, 90, 62),
            c(80, 54, 42),
        );
        s.line(s.at(x, 0.62), s.at(x + 0.09, 0.62), 2.0, c(166, 124, 76));
    }
    let apse = s.at(0.5, 0.34);
    s.glow(apse, s.u(0.75), c(255, 222, 160).gamma_multiply(0.45));
    s.columns(0.32, 0.68, 0.78, 0.70, 6, c(190, 164, 130));
    // The scales stand above the bench.
    let gold = c(238, 200, 118);
    let q = |dx: f32, dy: f32| s.at(0.5, 0.36) + Vec2::new(s.u(dx), s.u(dy));
    s.glow(q(0.0, 0.0), s.u(0.34), c(255, 226, 160).gamma_multiply(0.5));
    s.line(q(0.0, -0.15), q(0.0, 0.17), 3.0, gold);
    s.line(q(-0.17, -0.10), q(0.17, -0.12), 2.4, gold);
    s.p.circle_filled(q(0.0, -0.15), s.u(0.018), gold);
    for (dx, dy) in [(-0.17, -0.10), (0.17, -0.12)] {
        for side in [-0.06, 0.06] {
            s.line(q(dx, dy), q(dx + side, dy + 0.15), 1.1, gold);
        }
        let pan = (0..=10)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / 10.0;
                q(dx - 0.07 * a.cos(), dy + 0.15 + 0.035 * a.sin())
            })
            .collect();
        s.poly(pan, gold);
    }
    s.rect(q(-0.06, 0.16), q(0.06, 0.19), gold);
    // Three judges, raised.
    for (dx, lift) in [(-0.34, 0.0), (0.0, 0.035), (0.34, 0.0)] {
        let o = s.at(0.5, 0.68 - lift) + Vec2::new(s.u(dx), 0.0);
        s.p.rect_filled(
            Rect::from_min_max(
                o + Vec2::new(-s.u(0.085), -s.u(0.10)),
                o + Vec2::new(s.u(0.085), s.u(0.14)),
            ),
            s.u(0.04),
            INK,
        );
        s.p.circle_filled(o - Vec2::new(0.0, s.u(0.135)), s.u(0.042), INK);
        s.poly(
            vec![
                o + Vec2::new(-s.u(0.022), -s.u(0.095)),
                o + Vec2::new(s.u(0.022), -s.u(0.095)),
                o + Vec2::new(0.0, -s.u(0.02)),
            ],
            c(232, 226, 212),
        );
    }
    s.band_between(0.20, 0.80, 0.70, 0.90, c(132, 86, 52), c(72, 44, 32));
    s.rect(s.at(0.19, 0.69), s.at(0.81, 0.715), c(172, 122, 74));
    for i in 0..9 {
        let x = 0.215 + i as f32 * 0.0655;
        s.p.rect_stroke(
            Rect::from_min_max(s.at(x, 0.745), s.at(x + 0.046, 0.87)),
            0.0,
            Stroke::new(1.2_f32, c(56, 34, 28)),
            egui::StrokeKind::Inside,
        );
    }
    s.band(0.88, 1.0, c(60, 40, 34), c(26, 18, 20));
    s.crowd(143, 0.97, 0.12, c(14, 12, 18), 0.0);
}

/// Papers under a lamp, and the city asleep behind the window.
pub(super) fn desk(s: &Canvas) {
    s.sky(&[
        (0.0, c(22, 22, 34)),
        (0.7, c(52, 42, 44)),
        (1.0, c(40, 30, 32)),
    ]);
    let pane = Rect::from_min_max(s.at(0.30, 0.06), s.at(0.72, 0.60));
    gradient(s.p, pane, c(16, 30, 62), c(66, 88, 124));
    let inside = Canvas {
        p: &s.p.with_clip_rect(pane.intersect(s.p.clip_rect())),
        r: pane,
    };
    inside.stars(150, 46, 0.6);
    inside.buildings(
        151,
        1.0,
        0.50,
        0.06,
        0.4,
        c(20, 32, 58),
        c(34, 52, 82),
        Some((c(255, 210, 130), 0.30)),
    );
    for i in 0..60 {
        let o = inside.at(n(152, i * 2), n(152, i * 2 + 1));
        inside.line(
            o,
            o + Vec2::new(-1.0, 5.0),
            1.0,
            Color32::from_white_alpha(26),
        );
    }
    let wood = c(92, 64, 48);
    s.p.rect_stroke(
        pane,
        0.0,
        Stroke::new(4.0_f32, wood),
        egui::StrokeKind::Outside,
    );
    for t in [1.0 / 3.0, 2.0 / 3.0] {
        let x = pane.left() + pane.width() * t;
        s.line(
            Pos2::new(x, pane.top()),
            Pos2::new(x, pane.bottom()),
            2.5,
            wood,
        );
    }
    // Curtains, and shelves of files on both sides.
    for (left, right) in [(0.245, 0.315), (0.705, 0.775)] {
        s.band_between(left, right, 0.02, 0.72, c(112, 44, 42), c(66, 26, 32));
        for i in 1..5 {
            let x = left + (right - left) * i as f32 / 5.0;
            s.line(
                s.at(x, 0.02),
                s.at(x, 0.72),
                1.4,
                Color32::from_black_alpha(70),
            );
        }
    }
    let spines = [
        c(120, 54, 46),
        c(62, 84, 78),
        c(150, 116, 66),
        c(54, 66, 98),
        c(104, 84, 74),
    ];
    for (side, from) in [(0_u32, 0.0), (1, 0.80)] {
        for shelf in 0..3_u32 {
            let floor = 0.24 + shelf as f32 * 0.21;
            let mut x = from;
            let mut i = 0;
            while x < from + 0.20 {
                let w = 0.008 + n(160 + side, shelf * 40 + i) * 0.010;
                let h = 0.10 + n(161 + side, shelf * 40 + i) * 0.055;
                let color = spines[(n(162 + side, shelf * 40 + i) * 4.99) as usize];
                s.rect(
                    s.at(x, floor - h),
                    s.at(x + w * 0.9, floor),
                    color.gamma_multiply(0.75),
                );
                x += w;
                i += 1;
            }
            s.rect(
                s.at(from, floor),
                s.at(from + 0.20, floor + 0.016),
                c(74, 50, 40),
            );
        }
    }
    s.band(0.74, 1.0, c(122, 78, 48), c(52, 32, 28));
    s.line(s.at(0.0, 0.74), s.at(1.0, 0.74), 2.0, c(176, 122, 74));
    // The lamp throws a warm circle on the papers.
    let q = |dx: f32, dy: f32| s.at(0.63, 0.80) + Vec2::new(s.u(dx), s.u(dy));
    s.haze(
        q(-0.10, 0.04),
        Vec2::new(s.u(0.95), s.u(0.24)),
        c(255, 222, 140).gamma_multiply(0.75),
    );
    let brass = c(206, 164, 88);
    s.rect(q(-0.07, -0.02), q(0.07, 0.01), brass);
    s.line(q(0.0, -0.01), q(0.0, -0.26), 3.0, brass);
    s.poly(
        vec![
            q(-0.10, -0.33),
            q(0.10, -0.33),
            q(0.15, -0.23),
            q(-0.15, -0.23),
        ],
        c(38, 112, 84),
    );
    s.line(q(-0.15, -0.23), q(0.15, -0.23), 2.0, c(255, 240, 190));
    let sheet = |x: f32, y: f32, tilt: f32, w: f32, h: f32| {
        let o = s.at(x, y);
        let (a, b) = (
            Vec2::new(s.u(w), s.u(w * tilt)),
            Vec2::new(-s.u(h * 0.35), s.u(h)),
        );
        s.poly(vec![o, o + a, o + a + b, o + b], c(238, 228, 204));
        for i in 1..6 {
            let t = i as f32 / 6.5;
            let long = if i == 5 { 0.5 } else { 0.86 };
            s.line(
                o + b * t + a * 0.10,
                o + b * t + a * long,
                1.0,
                c(108, 98, 92),
            );
        }
    };
    sheet(0.36, 0.80, 0.04, 0.24, 0.12);
    sheet(0.44, 0.78, -0.05, 0.25, 0.13);
    sheet(0.53, 0.86, 0.09, 0.22, 0.10);
    s.line(s.at(0.515, 0.90), s.at(0.555, 0.82), 2.4, INK);
    // An opened envelope with its seal.
    let e = s.at(0.24, 0.82);
    let (w, h) = (s.u(0.24), s.u(0.12));
    s.rect(e, e + Vec2::new(w, h), c(216, 196, 158));
    s.poly(
        vec![e, e + Vec2::new(w, 0.0), e + Vec2::new(w / 2.0, h * 0.62)],
        c(186, 164, 126),
    );
    s.p.circle_filled(e + Vec2::new(w / 2.0, h * 0.58), s.u(0.024), c(168, 42, 40));
}

/// A swollen river below a small town.
pub(super) fn river(s: &Canvas) {
    s.sky(&[
        (0.0, c(62, 82, 104)),
        (0.35, c(122, 138, 146)),
        (0.62, c(214, 196, 164)),
    ]);
    s.glow(
        s.at(0.72, 0.50),
        s.u(0.8),
        c(255, 226, 170).gamma_multiply(0.55),
    );
    for i in 0..7 {
        s.cloud(
            n(170, i) * 1.1,
            0.06 + n(170, i + 9) * 0.22,
            0.26,
            i + 171,
            c(58, 70, 88).gamma_multiply(0.34),
        );
    }
    s.ridge(172, 0.62, 0.18, c(96, 118, 118), c(134, 142, 128));
    s.ground(
        |x| 0.63 + 0.035 * (x * 6.0 + 2.0).sin(),
        1.0,
        c(92, 116, 76),
        c(70, 88, 62),
    );
    // Houses along the bank, some of them standing in the water.
    let walls = [
        c(222, 206, 176),
        c(204, 170, 140),
        c(186, 190, 184),
        c(214, 188, 128),
    ];
    for i in 0..11_u32 {
        let x = 0.04 + i as f32 * 0.088;
        let foot = 0.70 + 0.03 * n(173, i);
        let (w, h) = (0.17 + 0.05 * n(174, i), 0.12 + 0.05 * n(175, i));
        let o = s.at(x, foot);
        let q = |dx: f32, dy: f32| o + Vec2::new(s.u(dx), s.u(dy));
        s.rect(q(0.0, -h), q(w, 0.02), walls[(i % 4) as usize]);
        s.rect(q(w * 0.72, -h), q(w, 0.02), Color32::from_black_alpha(36));
        s.poly(
            vec![
                q(-0.02, -h),
                q(w * 0.25, -h - 0.075),
                q(w * 0.80, -h - 0.075),
                q(w + 0.02, -h),
            ],
            c(146, 70, 54),
        );
        for k in 0..2 {
            let left = w * (0.16 + 0.42 * k as f32);
            s.rect(
                q(left, -h + 0.03),
                q(left + 0.035, -h + 0.075),
                if n(176, i * 2 + k) < 0.4 {
                    c(255, 220, 140)
                } else {
                    c(58, 66, 78)
                },
            );
        }
    }
    // Church tower.
    let t = s.at(0.40, 0.70);
    let q = |dx: f32, dy: f32| t + Vec2::new(s.u(dx), s.u(dy));
    s.rect(q(0.0, -0.36), q(0.09, 0.02), c(196, 184, 162));
    s.rect(q(0.06, -0.36), q(0.09, 0.02), Color32::from_black_alpha(40));
    s.poly(
        vec![q(-0.01, -0.36), q(0.045, -0.54), q(0.10, -0.36)],
        c(74, 84, 92),
    );
    s.water(
        0.715,
        c(142, 134, 112),
        c(50, 58, 60),
        0.70,
        c(255, 234, 190),
        177,
    );
    // Trees and lamp posts up to their waists, and a row of sandbags.
    for (x, y, size) in [(0.10, 0.83, 0.10), (0.86, 0.80, 0.085), (0.95, 0.86, 0.11)] {
        let o = s.at(x, y);
        s.line(o, o - Vec2::new(0.0, s.u(size * 1.2)), 3.0, c(52, 42, 38));
        for (dx, dy, r) in [(0.0, -1.7, 0.75), (-0.5, -1.3, 0.55), (0.5, -1.35, 0.55)] {
            s.p.circle_filled(
                o + Vec2::new(s.u(size * dx), s.u(size * dy)),
                s.u(size * r),
                c(58, 82, 58),
            );
        }
        s.line(
            o - Vec2::new(s.u(0.05), 0.0),
            o + Vec2::new(s.u(0.05), 0.0),
            1.4,
            c(240, 226, 190).gamma_multiply(0.6),
        );
    }
    let boat = s.at(0.60, 0.86);
    let q = |dx: f32, dy: f32| boat + Vec2::new(s.u(dx), s.u(dy));
    s.poly(
        vec![
            q(-0.16, -0.035),
            q(0.17, -0.045),
            q(0.12, 0.02),
            q(-0.12, 0.02),
        ],
        c(172, 70, 48),
    );
    for (dx, tall) in [(-0.07, 0.09), (0.02, 0.12), (0.09, 0.08)] {
        s.line(q(dx, -0.03), q(dx, -tall), 5.0, INK);
        s.p.circle_filled(q(dx, -tall - 0.02), s.u(0.022), INK);
    }
    s.line(q(0.03, -0.10), q(-0.02, 0.04), 1.8, c(92, 66, 46));
}

/// A station at dusk with a train waiting.
pub(super) fn rails(s: &Canvas) {
    s.sky(&[
        (0.0, c(30, 38, 66)),
        (0.4, c(98, 80, 102)),
        (0.66, c(236, 158, 108)),
    ]);
    let sun = s.at(0.50, 0.58);
    s.glow(sun, s.u(0.8), c(255, 206, 140).gamma_multiply(0.7));
    s.p.circle_filled(sun, s.u(0.07), c(255, 236, 196));
    s.buildings(
        181,
        0.64,
        0.20,
        0.035,
        0.75,
        c(96, 74, 94),
        c(150, 102, 98),
        Some((c(255, 214, 150), 0.12)),
    );
    s.band(0.63, 1.0, c(92, 76, 80), c(34, 30, 38));
    // Tracks run to the vanishing point.
    let vanish = s.at(0.50, 0.63);
    for i in 0..26 {
        let t = (i as f32 / 25.0).powi(2);
        let y = 0.64 + 0.36 * t;
        let half = 0.012 + 0.30 * t;
        for middle in [-0.10_f32, 0.20] {
            let x = 0.50 + middle * (0.04 + t * 1.55);
            s.line(
                s.at(x - half * 0.42, y),
                s.at(x + half * 0.42, y),
                1.0 + t * 5.0,
                c(62, 48, 46),
            );
        }
    }
    for x in [0.23, 0.445, 0.695, 0.93] {
        s.line(vanish, s.at(x, 1.0), 2.4, c(255, 214, 168));
    }
    // Overhead line.
    for (t, x) in [(0.12_f32, 0.545), (0.32, 0.61), (0.75, 0.735)] {
        let foot = s.at(x, 0.63 + 0.30 * t);
        let tall = s.u(0.20 + 0.62 * t);
        let ink = c(28, 24, 34);
        s.line(foot, foot - Vec2::new(0.0, tall), 1.4 + 2.6 * t, ink);
        s.line(
            foot - Vec2::new(0.0, tall * 0.92),
            foot - Vec2::new(tall * 0.62, tall * 0.98),
            1.0 + 1.6 * t,
            ink,
        );
    }
    s.line(vanish, s.at(0.20, 0.0), 1.1, c(28, 24, 34));
    // Train at the platform on the left.
    s.poly(
        vec![
            s.at(0.455, 0.575),
            s.at(0.455, 0.665),
            s.at(0.0, 0.99),
            s.at(0.0, 0.18),
        ],
        c(38, 62, 88),
    );
    let along = |t: f32, v: f32| {
        // v: 0 at the roof, 1 at the wheels; t: 0 near, 1 at the engine.
        let x = 0.455 * t;
        let top = 0.18 + (0.575 - 0.18) * t;
        let foot = 0.99 + (0.665 - 0.99) * t;
        s.at(x, top + (foot - top) * v)
    };
    s.poly(
        vec![
            along(0.0, 0.70),
            along(1.0, 0.70),
            along(1.0, 0.76),
            along(0.0, 0.76),
        ],
        c(208, 164, 88),
    );
    for i in 0..11 {
        // Windows shorten towards the engine.
        let far = |k: f32| 1.0 - (1.0 - k / 11.0).powf(1.7);
        let (a, b) = (far(i as f32 + 0.14), far(i as f32 + 0.82));
        s.poly(
            vec![
                along(a, 0.24),
                along(b, 0.24),
                along(b, 0.52),
                along(a, 0.52),
            ],
            if n(182, i) < 0.8 {
                c(255, 222, 150)
            } else {
                c(70, 88, 108)
            },
        );
    }
    // Platform on the right with its roof, clock and passengers.
    s.poly(
        vec![
            s.at(0.565, 0.655),
            s.at(1.0, 0.80),
            s.at(1.0, 1.0),
            s.at(0.99, 1.0),
        ],
        c(120, 100, 92),
    );
    s.poly(
        vec![
            s.at(0.60, 0.50),
            s.at(1.0, 0.12),
            s.at(1.0, 0.24),
            s.at(0.60, 0.53),
        ],
        c(48, 40, 50),
    );
    for (x, top, foot) in [(0.70, 0.43, 0.70), (0.82, 0.32, 0.74), (0.96, 0.20, 0.79)] {
        s.line(s.at(x, top), s.at(x, foot), 3.0, c(48, 40, 50));
    }
    let dial = s.at(0.625, 0.36);
    s.line(dial, s.at(0.625, 0.70), 2.4, c(48, 40, 50));
    s.p.circle_filled(dial, s.u(0.062), c(48, 40, 50));
    s.p.circle_filled(dial, s.u(0.050), c(250, 240, 214));
    s.line(dial, dial - Vec2::new(0.0, s.u(0.038)), 1.8, INK);
    s.line(dial, dial + Vec2::new(s.u(0.026), s.u(0.012)), 1.8, INK);
    for (i, x) in [0.67, 0.73, 0.79, 0.865, 0.91].into_iter().enumerate() {
        let size = 0.07 + (x - 0.62) * 0.36;
        let o = s.at(x, 0.70 + (x - 0.65) * 0.34);
        let q = |dx: f32, dy: f32| o + Vec2::new(s.u(size * dx), s.u(size * dy));
        s.p.circle_filled(q(0.0, -1.95), s.u(size * 0.24), INK);
        s.p.rect_filled(
            Rect::from_min_max(q(-0.36, -1.65), q(0.36, -0.5)),
            s.u(size * 0.22),
            INK,
        );
        s.line(q(-0.15, -0.7), q(-0.17, 0.0), 3.0, INK);
        s.line(q(0.15, -0.7), q(0.17, 0.0), 3.0, INK);
        if i % 2 == 0 {
            s.rect(q(0.44, -0.50), q(0.98, 0.0), c(116, 72, 50));
        }
    }
}
impl Canvas<'_> {
    /// Roofs seen through a window.
    fn buildings_in(&self, pane: Rect, seed: u32, color: Color32) {
        Canvas {
            p: &self.p.with_clip_rect(pane.intersect(self.p.clip_rect())),
            r: pane,
        }
        .buildings(
            seed,
            1.0,
            0.42,
            0.17,
            0.5,
            color,
            color.lerp_to_gamma(Color32::WHITE, 0.3),
            None,
        );
    }
    fn band_between(&self, left: f32, right: f32, top: f32, floor: f32, a: Color32, b: Color32) {
        gradient(
            self.p,
            Rect::from_min_max(self.at(left, top), self.at(right, floor)),
            a,
            b,
        );
    }
}
