//! Emblems of organisations: original drawings from simple shapes, made for this game.
use super::*;
use std::f32::consts::TAU;

/// Enamel colour behind each emblem, also the organisation's colour on the map.
pub(in crate::grand) fn org_color(emblem: OrgEmblem) -> Color32 {
    use OrgEmblem as M;
    let [r, g, b] = match emblem {
        M::Columns => [92, 128, 214],
        M::Bridge => [76, 158, 196],
        M::Tower => [170, 126, 204],
        M::Shield => [74, 124, 190],
        M::Waves => [68, 164, 178],
        M::Leaf => [98, 172, 104],
        M::Sun => [222, 162, 64],
        M::Compass => [122, 140, 208],
        M::Derrick => [178, 118, 74],
        M::Lantern => [214, 146, 88],
        M::Balance => [146, 158, 120],
        M::Road => [198, 104, 92],
        M::Tree => [126, 164, 78],
        M::Peaks => [138, 142, 188],
        M::Palm => [84, 170, 134],
        M::Dunes => [206, 156, 92],
        M::Wheat => [200, 172, 80],
        M::Anchor => [86, 144, 172],
        M::Key => [186, 130, 150],
        M::Knot => [194, 98, 126],
        M::Table => [150, 124, 194],
        M::River => [82, 150, 214],
        M::Gate => [190, 90, 86],
    };
    Color32::from_rgb(r, g, b)
}
/// A round enamel badge with a brass rim.
pub(in crate::grand) fn paint_emblem(p: &Painter, center: Pos2, radius: f32, emblem: OrgEmblem) {
    use OrgEmblem as M;
    let color = org_color(emblem);
    let dark = color.lerp_to_gamma(Color32::from_rgb(14, 15, 18), 0.62);
    p.circle_filled(
        center + Vec2::new(0.0, radius * 0.08),
        radius * 1.04,
        Color32::from_black_alpha(110),
    );
    p.circle_filled(center, radius, BRASS_DIM);
    p.circle_stroke(
        center,
        radius - 0.6,
        Stroke::new((radius * 0.07).max(1.0), BRASS_BRIGHT),
    );
    p.circle_filled(center, radius * 0.86, dark);
    p.circle_filled(
        center - Vec2::new(0.0, radius * 0.1),
        radius * 0.7,
        dark.lerp_to_gamma(color, 0.35),
    );
    if radius >= 16.0 {
        p.circle_stroke(
            center,
            radius * 0.78,
            Stroke::new(1.0_f32, color.gamma_multiply(0.8)),
        );
    }
    let ink = Color32::from_rgb(240, 230, 206);
    // Shapes are drawn on a square from -1 to 1 inside the rim.
    let r = radius * 0.62;
    let at = |x: f32, y: f32| center + Vec2::new(x * r, y * r);
    let pen = Stroke::new((radius * 0.085).max(1.2), ink);
    let thin = Stroke::new((radius * 0.05).max(1.0), ink);
    let fill = |points: &[(f32, f32)]| {
        p.add(Shape::convex_polygon(
            points.iter().map(|(x, y)| at(*x, *y)).collect(),
            ink,
            Stroke::NONE,
        ));
    };
    let trace = |points: &[(f32, f32)], stroke: Stroke| {
        p.add(Shape::line(
            points.iter().map(|(x, y)| at(*x, *y)).collect(),
            stroke,
        ));
    };
    let bar = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_filled(Rect::from_two_pos(at(x0, y0), at(x1, y1)), 0.0, ink);
    };
    let wave = |y: f32, amp: f32, stroke: Stroke| {
        let points: Vec<_> = (0..=16)
            .map(|i| {
                let x = i as f32 / 8.0 - 1.0;
                (x * (1.0 - y * y * 0.35), y + amp * (x * TAU).sin())
            })
            .collect();
        trace(&points, stroke);
    };
    let arc = |cx: f32, cy: f32, size: f32, from: f32, to: f32, stroke: Stroke| {
        let points: Vec<_> = (0..=14)
            .map(|i| {
                let t = (from + (to - from) * i as f32 / 14.0) * TAU;
                (cx + size * t.cos(), cy + size * t.sin())
            })
            .collect();
        trace(&points, stroke);
    };
    match emblem {
        M::Columns => {
            fill(&[(-0.95, -0.42), (0.0, -0.95), (0.95, -0.42)]);
            for x in [-0.72, -0.24, 0.24, 0.72] {
                bar(x - 0.1, -0.28, x + 0.1, 0.55);
            }
            bar(-0.95, 0.66, 0.95, 0.88);
        }
        M::Bridge => {
            arc(-0.48, 0.42, 0.46, 0.5, 1.0, pen);
            arc(0.48, 0.42, 0.46, 0.5, 1.0, pen);
            bar(-1.0, -0.3, 1.0, -0.12);
            bar(-0.07, -0.85, 0.07, 0.42);
            trace(&[(-1.0, -0.3), (0.0, -0.85), (1.0, -0.3)], thin);
            wave(0.72, 0.07, thin);
        }
        M::Tower => {
            fill(&[(-0.42, 0.85), (-0.28, -0.35), (0.28, -0.35), (0.42, 0.85)]);
            for x in [-0.42, -0.1, 0.22] {
                bar(x, -0.72, x + 0.2, -0.42);
            }
            bar(-0.42, -0.5, 0.42, -0.35);
            p.circle_filled(at(0.0, 0.1), r * 0.14, dark);
        }
        M::Shield => {
            fill(&[
                (-0.72, -0.72),
                (0.72, -0.72),
                (0.72, 0.05),
                (0.42, 0.55),
                (0.0, 0.92),
                (-0.42, 0.55),
                (-0.72, 0.05),
            ]);
            p.line_segment([at(0.0, -0.72), at(0.0, 0.9)], Stroke::new(pen.width, dark));
            p.line_segment(
                [at(-0.72, -0.12), at(0.72, -0.12)],
                Stroke::new(pen.width, dark),
            );
        }
        M::Waves => {
            for y in [-0.5, 0.0, 0.5] {
                wave(y, 0.15, pen);
            }
        }
        M::Leaf => {
            fill(&[
                (0.0, -0.95),
                (0.42, -0.45),
                (0.5, 0.05),
                (0.3, 0.45),
                (0.0, 0.62),
                (-0.3, 0.45),
                (-0.5, 0.05),
                (-0.42, -0.45),
            ]);
            p.line_segment(
                [at(0.0, -0.6), at(0.0, 0.98)],
                Stroke::new(thin.width, dark),
            );
            p.line_segment([at(0.0, 0.55), at(0.0, 0.98)], pen);
        }
        M::Sun => {
            p.circle_filled(center, r * 0.4, ink);
            for i in 0..12 {
                let t = i as f32 / 12.0 * TAU;
                p.line_segment(
                    [
                        at(0.56 * t.cos(), 0.56 * t.sin()),
                        at(0.95 * t.cos(), 0.95 * t.sin()),
                    ],
                    pen,
                );
            }
        }
        M::Compass => {
            for i in 0..4 {
                let t = i as f32 / 4.0 * TAU;
                let (c, s) = (t.cos(), t.sin());
                fill(&[
                    (0.95 * c, 0.95 * s),
                    (-0.2 * s, 0.2 * c),
                    (0.2 * s, -0.2 * c),
                ]);
            }
            p.circle_stroke(center, r * 0.55, thin);
        }
        M::Derrick => {
            trace(&[(-0.55, 0.85), (0.0, -0.8), (0.55, 0.85)], pen);
            trace(&[(-0.4, 0.4), (0.27, -0.02)], thin);
            trace(&[(0.4, 0.4), (-0.27, -0.02)], thin);
            trace(&[(-0.27, -0.02), (0.27, -0.02)], thin);
            trace(&[(-0.4, 0.4), (0.4, 0.4)], thin);
            bar(-0.8, 0.82, 0.8, 0.95);
            p.circle_filled(at(0.0, -0.82), r * 0.14, ink);
        }
        M::Lantern => {
            arc(0.0, -0.6, 0.24, 0.5, 1.0, pen);
            fill(&[(-0.5, -0.32), (-0.3, -0.58), (0.3, -0.58), (0.5, -0.32)]);
            for x in [-0.44, 0.44] {
                p.line_segment([at(x, -0.32), at(x, 0.6)], pen);
            }
            fill(&[(0.0, -0.2), (0.18, 0.14), (0.0, 0.42), (-0.18, 0.14)]);
            bar(-0.56, 0.6, 0.56, 0.82);
        }
        M::Balance => {
            bar(-0.06, -0.85, 0.06, 0.8);
            bar(-0.85, -0.62, 0.85, -0.5);
            bar(-0.4, 0.76, 0.4, 0.9);
            for x in [-0.66, 0.66] {
                trace(&[(x - 0.3, 0.1), (x, -0.52), (x + 0.3, 0.1)], thin);
                fill(&[
                    (x - 0.36, 0.1),
                    (x + 0.36, 0.1),
                    (x + 0.16, 0.34),
                    (x - 0.16, 0.34),
                ]);
            }
        }
        M::Road => {
            fill(&[(-0.16, -0.72), (0.16, -0.72), (0.78, 0.86), (-0.78, 0.86)]);
            let mid = Stroke::new(pen.width, dark);
            for (a, b) in [(-0.55, -0.32), (-0.1, 0.2), (0.45, 0.8)] {
                p.line_segment([at(0.0, a), at(0.0, b)], mid);
            }
            arc(0.0, -0.72, 0.34, 0.5, 1.0, thin);
        }
        M::Tree => {
            bar(-0.1, 0.2, 0.1, 0.9);
            for (x, y, s) in [
                (0.0, -0.5, 0.42),
                (-0.42, -0.1, 0.36),
                (0.42, -0.1, 0.36),
                (0.0, -0.05, 0.36),
            ] {
                p.circle_filled(at(x, y), r * s, ink);
            }
            bar(-0.5, 0.82, 0.5, 0.93);
        }
        M::Peaks => {
            fill(&[(-1.0, 0.65), (-0.3, -0.45), (0.35, 0.65)]);
            fill(&[(-0.2, 0.65), (0.38, -0.8), (1.0, 0.65)]);
            p.add(Shape::convex_polygon(
                vec![
                    at(0.18, -0.3),
                    at(0.38, -0.8),
                    at(0.58, -0.3),
                    at(0.38, -0.14),
                ],
                color,
                Stroke::NONE,
            ));
            bar(-0.9, 0.78, 0.9, 0.88);
        }
        M::Palm => {
            trace(&[(-0.08, 0.88), (0.04, 0.3), (0.0, -0.25)], pen);
            for (x, y, dx, dy) in [
                (-0.9, 0.12, -0.5, -0.62),
                (0.9, 0.12, 0.5, -0.62),
                (-0.62, -0.72, -0.28, -0.6),
                (0.62, -0.72, 0.28, -0.6),
            ] {
                trace(&[(0.0, -0.28), (dx, dy), (x, y)], pen);
            }
            arc(0.0, 0.98, 0.5, 0.56, 0.94, thin);
        }
        M::Dunes => {
            arc(0.15, -0.42, 0.34, 0.0, 1.0, thin);
            p.circle_filled(at(0.15, -0.42), r * 0.26, ink);
            trace(
                &[
                    (-1.0, 0.5),
                    (-0.5, 0.12),
                    (0.1, 0.42),
                    (0.6, 0.16),
                    (1.0, 0.36),
                ],
                pen,
            );
            trace(
                &[(-0.85, 0.82), (-0.2, 0.52), (0.4, 0.76), (0.85, 0.62)],
                pen,
            );
        }
        M::Wheat => {
            bar(-0.05, -0.55, 0.05, 0.95);
            for i in 0..4 {
                let y = -0.6 + 0.32 * i as f32;
                for s in [-1.0, 1.0] {
                    fill(&[
                        (0.04 * s, y + 0.24),
                        (0.14 * s, y - 0.04),
                        (0.44 * s, y - 0.2),
                        (0.36 * s, y + 0.1),
                    ]);
                }
            }
            fill(&[(0.0, -0.98), (0.13, -0.74), (0.0, -0.52), (-0.13, -0.74)]);
        }
        M::Anchor => {
            p.circle_stroke(at(0.0, -0.72), r * 0.2, pen);
            bar(-0.07, -0.52, 0.07, 0.85);
            bar(-0.42, -0.32, 0.42, -0.18);
            arc(0.0, 0.12, 0.74, 0.02, 0.48, pen);
        }
        M::Key => {
            p.circle_stroke(at(-0.48, 0.0), r * 0.36, pen);
            bar(-0.12, -0.08, 0.95, 0.08);
            bar(0.52, 0.0, 0.66, 0.36);
            bar(0.78, 0.0, 0.92, 0.28);
        }
        M::Knot => {
            for i in 0..3 {
                let t = (i as f32 / 3.0 - 0.25) * TAU;
                p.circle_stroke(at(0.34 * t.cos(), 0.34 * t.sin()), r * 0.5, pen);
            }
        }
        M::Table => {
            p.circle_filled(center, r * 0.42, ink);
            for i in 0..8 {
                let t = i as f32 / 8.0 * TAU;
                p.circle_filled(at(0.8 * t.cos(), 0.8 * t.sin()), r * 0.15, ink);
            }
        }
        M::River => {
            for x in [-0.34, 0.0, 0.34] {
                let points: Vec<_> = (0..=14)
                    .map(|i| {
                        let y = i as f32 / 7.0 - 1.0;
                        (x + 0.2 * (y * 3.4).sin(), y * 0.92)
                    })
                    .collect();
                trace(&points, if x == 0.0 { pen } else { thin });
            }
        }
        M::Gate => {
            for x in [-0.7, 0.46] {
                bar(x, -0.45, x + 0.24, 0.85);
            }
            bar(-0.95, -0.72, 0.95, -0.5);
            bar(-0.75, -0.95, 0.75, -0.82);
            arc(0.0, 0.2, 0.34, 0.5, 1.0, thin);
            p.line_segment([at(-0.34, 0.2), at(-0.34, 0.85)], thin);
            p.line_segment([at(0.34, 0.2), at(0.34, 0.85)], thin);
        }
    }
}
/// An emblem taking its place in a layout.
pub(in crate::grand) fn emblem(ui: &mut Ui, size: f32, emblem: OrgEmblem) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_emblem(ui.painter(), rect.center(), size / 2.0 - 1.0, emblem);
    response
}
