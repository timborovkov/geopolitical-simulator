//! Disputed borders as neutral dashes, and land under foreign occupation as hatching.
//! The lines come from `data/map-disputed-borders.json`; no line decides who is right.
use super::{canvas::Frame, field};
use crate::theme;
use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use serde::Deserialize;
use std::sync::OnceLock;

/// Lines appear once a region fills the screen, in points per degree.
const FROM: f32 = 6.5;

#[derive(Deserialize)]
struct Line {
    kind: String,
    sides: Vec<String>,
    claim: String,
    points: Vec<[f32; 2]>,
    #[serde(skip)]
    bounds: [f32; 4],
}
#[derive(Deserialize)]
struct Occupied {
    code: String,
    name: String,
    rings: Vec<Vec<[f32; 2]>>,
}
#[derive(Deserialize)]
struct Record {
    lines: Vec<Line>,
    occupied: Vec<Occupied>,
}
fn record() -> &'static Record {
    static RECORD: OnceLock<Record> = OnceLock::new();
    RECORD.get_or_init(|| {
        let mut record: Record =
            serde_json::from_str(include_str!("../../../data/map-disputed-borders.json"))
                .expect("disputed borders are checked in");
        for line in &mut record.lines {
            line.bounds = line
                .points
                .iter()
                .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, [x, y]| {
                    [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)]
                });
            for p in &mut line.points {
                p[1] = field::miller(p[1]);
            }
        }
        for ring in record.occupied.iter_mut().flat_map(|o| &mut o.rings) {
            for p in ring {
                p[1] = field::miller(p[1]);
            }
        }
        record
    })
}
impl Line {
    fn title(&self) -> &'static str {
        match self.kind.as_str() {
            "control" => "Line of control",
            "undefined" => "Undefined border",
            "claim" => "Extent of a claim",
            "separate" => "Line of separation",
            _ => "Disputed border",
        }
    }
    fn about(&self) -> String {
        let place = self.sides.join(" and ");
        match (self.claim.is_empty(), place.is_empty()) {
            (true, true) => "Not agreed between the two shores.".into(),
            (true, false) => format!("{place}. Not agreed between them."),
            (false, true) => format!("{}.", self.claim),
            (false, false) => format!("{} in {place}.", self.claim),
        }
    }
}

/// What the pointer rests on, for the tooltip.
pub(super) struct Note {
    pub title: String,
    pub text: String,
}

/// Parallel strokes across an area given as rings in longitude and Miller degrees.
/// Usable for any land that needs a second meaning on top of its colour.
pub(super) fn hatch(
    painter: &egui::Painter,
    frame: &Frame,
    rings: &[Vec<[f32; 2]>],
    spacing: f32,
    stroke: Stroke,
) {
    let Some(first) = rings.first().and_then(|r| r.first()) else {
        return;
    };
    let clip = painter.clip_rect();
    let turn = |p: Pos2| Vec2::new(p.x + p.y, p.y - p.x) * std::f32::consts::FRAC_1_SQRT_2;
    let back = |v: Vec2| Pos2::new(v.x - v.y, v.x + v.y) * std::f32::consts::FRAC_1_SQRT_2;
    let edges: Vec<(Vec2, Vec2)> = rings
        .iter()
        .flat_map(|ring| {
            (0..ring.len()).map(|i| {
                let at = |i: usize| turn(frame.place(ring[i % ring.len()], first[0]));
                (at(i), at(i + 1))
            })
        })
        .collect();
    // Strokes hang on the geography, so they do not swim while the map moves.
    let origin = turn(frame.place(*first, first[0])).y;
    let corners = [
        clip.left_top(),
        clip.right_top(),
        clip.right_bottom(),
        clip.left_bottom(),
    ]
    .map(|p| turn(p).y);
    let low = corners.iter().fold(f32::MAX, |a, b| a.min(*b));
    let high = corners.iter().fold(f32::MIN, |a, b| a.max(*b));
    let (from, to) = edges.iter().fold((f32::MAX, f32::MIN), |(a, b), (p, _)| {
        (a.min(p.y), b.max(p.y))
    });
    let (from, to) = (from.max(low), to.min(high));
    let mut row = ((from - origin) / spacing).ceil();
    let mut cuts = Vec::new();
    while origin + row * spacing < to {
        let y = origin + row * spacing;
        row += 1.0;
        cuts.clear();
        cuts.extend(
            edges
                .iter()
                .filter(|(a, b)| (a.y <= y) != (b.y <= y))
                .map(|(a, b)| a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y)),
        );
        cuts.sort_by(f32::total_cmp);
        for pair in cuts.as_chunks::<2>().0 {
            let ends = [Vec2::new(pair[0], y), Vec2::new(pair[1], y)].map(back);
            painter.line_segment(ends, stroke);
        }
    }
}

/// Draw everything in view. Returns a note for the line or area under the pointer.
pub(super) fn paint(
    painter: &egui::Painter,
    frame: &Frame,
    window: Rect,
    pointer: Option<Pos2>,
) -> Option<Note> {
    let mut note = None;
    if frame.scale < 3.0 {
        return None;
    }
    let shown = |b: [f32; 4]| {
        [-360.0, 0.0, 360.0].into_iter().any(|shift| {
            b[0] + shift < window.right()
                && b[2] + shift > window.left()
                && b[1] < window.bottom().max(window.top())
                && b[3] > window.top().min(window.bottom())
        })
    };
    for area in &record().occupied {
        let ink = Color32::from_rgb(24, 22, 26).gamma_multiply(0.50);
        hatch(painter, frame, &area.rings, 7.0, Stroke::new(1.6_f32, ink));
        if let Some(at) = pointer.map(|p| frame.unproject(p))
            && area
                .rings
                .iter()
                .any(|r| crate::geometry::inside_ring(r, [at[0], field::miller(at[1])]))
        {
            note = Some(Note {
                title: format!("{} · {}", area.name, area.code),
                text: "Ukrainian land. Hatched because the modern reference map finds it under Russian occupation since 2014; at the 2000 start it is governed from Kyiv.".into(),
            });
        }
    }
    if frame.scale < FROM {
        return note;
    }
    let fade = ((frame.scale - FROM) / 4.0).clamp(0.0, 1.0);
    let mut nearest = 6.0;
    for line in &record().lines {
        if !shown(line.bounds) {
            continue;
        }
        let beside = line.points[0][0];
        let mut points: Vec<Pos2> = Vec::with_capacity(line.points.len());
        for p in &line.points {
            let p = frame.place(*p, beside);
            if points.last().is_none_or(|q| q.distance_sq(p) > 2.0) {
                points.push(p);
            }
        }
        if points.len() < 2 {
            continue;
        }
        // Pale dashes in a dark bed read on glowing borders as well as on open land.
        let strong = line.claim.is_empty();
        painter.add(Shape::line(
            points.clone(),
            Stroke::new(
                if strong { 2.8_f32 } else { 1.9_f32 },
                Color32::from_rgb(18, 20, 26)
                    .gamma_multiply(fade * if strong { 0.75 } else { 0.35 }),
            ),
        ));
        painter.extend(Shape::dashed_line(
            &points,
            Stroke::new(
                if strong { 1.5_f32 } else { 1.1_f32 },
                Color32::from_rgb(226, 224, 216)
                    .gamma_multiply(fade * if strong { 0.85 } else { 0.5 }),
            ),
            5.0,
            4.5,
        ));
        if let Some(at) = pointer {
            let gap = points
                .windows(2)
                .map(|w| to_segment(at, w[0], w[1]))
                .fold(f32::MAX, f32::min);
            if gap < nearest {
                nearest = gap;
                note = Some(Note {
                    title: line.title().into(),
                    text: format!("{} Drawn without taking a side.", line.about()),
                });
            }
        }
    }
    note
}
pub(super) fn to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_sq().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}
impl Note {
    pub(super) fn show(&self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new(&self.title)
                .font(theme::bold(13.0))
                .color(theme::PARCHMENT),
        );
        ui.label(
            egui::RichText::new(&self.text)
                .font(theme::body(13.0))
                .color(theme::MUTED),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::Camera, reference_atlas::Atlas};

    #[test]
    fn crimea_is_hatched_as_ukrainian_land_and_never_cut_off_from_it() {
        let (atlas, _, _) = Atlas::load().unwrap();
        let area = &record().occupied[0];
        assert_eq!((area.code.as_str(), area.name.as_str()), ("UKR", "Crimea"));
        for city in ["Sevastopol", "Yalta", "Simferopol"] {
            let city = atlas.cities.iter().find(|c| c.name == city).unwrap();
            let at = city.position;
            let country = atlas.countries.iter().find(|c| c.id == city.country);
            assert_eq!(country.unwrap().code, "UKR");
            let russia = atlas.countries.iter().find(|c| c.code == "RUS").unwrap();
            assert!(russia.lods.iter().flatten().all(|m| !m.contains(at)));
        }
        let simferopol = [34.10, field::miller(44.95)];
        assert!(crate::geometry::inside_ring(&area.rings[0], simferopol));
        // No line separates the peninsula, and none grants what was seized later.
        for line in &record().lines {
            assert!(
                !line.sides.iter().any(|s| s == "Ukraine"),
                "{:?}",
                line.sides
            );
            assert!(line.points.len() > 1);
        }
    }
    #[test]
    fn hatching_stays_inside_its_area() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let frame = Frame::new(
            Camera {
                longitude: 0.0,
                latitude: 0.0,
                zoom: 4.0,
            },
            screen,
        );
        let square = vec![vec![[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]]];
        let output = ctx.run(Default::default(), |ctx| {
            let painter = egui::Painter::new(ctx.clone(), egui::LayerId::background(), screen);
            hatch(
                &painter,
                &frame,
                &square,
                8.0,
                Stroke::new(1.0_f32, Color32::WHITE),
            );
        });
        let bounds = Rect::from_center_size(screen.center(), Vec2::splat(10.0 * frame.scale));
        let mut strokes = 0;
        for shape in &output.shapes {
            if let Shape::LineSegment { points, .. } = &shape.shape {
                strokes += 1;
                assert!(points.iter().all(|p| bounds.expand(0.5).contains(*p)));
            }
        }
        assert!(strokes > 4);
    }
}
