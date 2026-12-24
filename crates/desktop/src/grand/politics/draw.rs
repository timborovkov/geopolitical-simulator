//! Painted shapes of the politics panel: wedges, arcs, portraits and reason lists.
use super::*;

pub(super) fn sum(reasons: &Reasons) -> i32 {
    reasons.iter().map(|(_, v)| v).sum()
}
/// The signed reasons behind a gauge and where it is heading.
pub(super) fn why(ui: &mut Ui, title: &str, now: i32, reasons: &Reasons, higher_is_better: bool) {
    let sign = if higher_is_better { 1 } else { -1 };
    let mut lines: Vec<(String, String, Color32)> = reasons
        .iter()
        .map(|(label, v)| {
            (
                label.clone(),
                theme::signed(i64::from(*v)),
                sign_color(i64::from(v * sign)),
            )
        })
        .collect();
    let target = sum(reasons).clamp(0, 100);
    let limit = 16;
    if lines.len() > limit {
        let rest: i32 = reasons[limit..].iter().map(|(_, v)| v).sum();
        lines.truncate(limit);
        lines.push((
            "Everything else".into(),
            theme::signed(i64::from(rest)),
            sign_color(i64::from(rest * sign)),
        ));
    }
    breakdown(
        ui,
        title,
        (
            target.to_string(),
            sign_color(i64::from((target - now) * sign)),
        ),
        &lines,
    );
    note(
        ui,
        match target - now {
            0 => format!("Steady at {now}."),
            d if d > 0 => format!("Now {now}, rising towards {target}."),
            _ => format!("Now {now}, falling towards {target}."),
        },
    );
}
/// One wedge of a ring between two angles, measured clockwise from the left.
pub(super) fn wedge(
    p: &Painter,
    center: Pos2,
    radii: (f32, f32),
    from: f32,
    to: f32,
    color: Color32,
) {
    let steps = (((to - from) * radii.1 / 5.0).ceil() as usize).max(1);
    let at = |angle: f32, r: f32| center + Vec2::new(-angle.cos(), -angle.sin()) * r;
    let shade = color.lerp_to_gamma(INK, 0.32);
    let mut mesh = egui::epaint::Mesh::default();
    for i in 0..=steps {
        let angle = from + (to - from) * i as f32 / steps as f32;
        mesh.colored_vertex(at(angle, radii.0), shade);
        mesh.colored_vertex(at(angle, radii.1), color);
        if i > 0 {
            let n = i as u32 * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n + 1, n);
        }
    }
    p.add(Shape::mesh(mesh));
}
pub(super) fn arc(p: &Painter, center: Pos2, radius: f32, from: f32, to: f32, stroke: Stroke) {
    let steps = (((to - from).abs() * radius / 4.0).ceil() as usize).max(2);
    let points = (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f32 / steps as f32;
            center + Vec2::new(-a.cos(), -a.sin()) * radius
        })
        .collect();
    p.add(Shape::line(points, stroke));
}
/// A small drawn portrait; the same name always gives the same face.
pub(in crate::grand) fn portrait(p: &Painter, rect: Rect, name: &str, color: Color32) {
    let h = name.bytes().fold(2_166_136_261_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    });
    let c = rect.center();
    let r = rect.width() / 2.0;
    p.circle_filled(c, r, color.lerp_to_gamma(INK, 0.62));
    let clip = p.with_clip_rect(rect.shrink(r * 0.06));
    let skin = [
        Color32::from_rgb(236, 200, 170),
        Color32::from_rgb(214, 170, 132),
        Color32::from_rgb(176, 126, 92),
        Color32::from_rgb(122, 84, 62),
    ][(h >> 3) as usize % 4];
    let hair = [
        Color32::from_rgb(38, 32, 34),
        Color32::from_rgb(92, 66, 48),
        Color32::from_rgb(168, 168, 172),
        Color32::from_rgb(66, 54, 52),
    ][(h >> 7) as usize % 4];
    let suit = color.lerp_to_gamma(INK, 0.28);
    clip.add(egui::epaint::EllipseShape::filled(
        c + Vec2::new(0.0, r * 0.86),
        Vec2::new(r * 0.70, r * 0.46),
        suit,
    ));
    clip.add(Shape::convex_polygon(
        vec![
            c + Vec2::new(-r * 0.16, r * 0.42),
            c + Vec2::new(r * 0.16, r * 0.42),
            c + Vec2::new(0.0, r * 0.76),
        ],
        PARCHMENT,
        Stroke::NONE,
    ));
    let long = h & 1 == 1;
    clip.circle_filled(
        c + Vec2::new(0.0, -r * 0.16),
        r * if long { 0.47 } else { 0.42 },
        hair,
    );
    if long {
        clip.rect_filled(
            Rect::from_center_size(c + Vec2::new(0.0, r * 0.14), Vec2::new(r * 0.90, r * 0.44)),
            r * 0.12,
            hair,
        );
    }
    clip.add(egui::epaint::EllipseShape::filled(
        c + Vec2::new(0.0, -r * 0.02),
        Vec2::new(r * 0.32, r * 0.40),
        skin,
    ));
    if h & 6 == 6 {
        for side in [-1.0, 1.0] {
            clip.circle_stroke(
                c + Vec2::new(side * r * 0.14, -r * 0.04),
                r * 0.10,
                Stroke::new((r * 0.05).max(0.7), INK),
            );
        }
    }
    p.circle_stroke(c, r, Stroke::new((r * 0.08).max(1.0), color));
}
