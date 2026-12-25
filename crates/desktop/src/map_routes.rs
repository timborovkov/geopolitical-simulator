//! Sea lanes, pipelines and narrow passages of the Trade routes map mode. A lane is as
//! wide as its traffic; colours tell how safe the passage on it is today.
use super::{
    canvas::Frame,
    disputed::{Note, to_segment},
    field,
};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use sim_core::{
    Content, PIPELINES, PipelineStage, ROUTE_LANES, RouteCargo, STRAIT_CLOSED, STRAIT_THREATENED,
    Strait, World,
};
use std::sync::{Arc, OnceLock};

pub(super) const CALM: Color32 = Color32::from_rgb(120, 196, 232);
pub(super) const OIL: Color32 = Color32::from_rgb(236, 168, 82);
pub(super) const GAS: Color32 = Color32::from_rgb(166, 232, 196);

/// Traffic of every lane, worked out once a week.
pub(super) type Cache = Option<(u32, Arc<Vec<i32>>)>;
pub(super) fn traffic(cache: &mut Cache, content: &Content, world: &World) -> Arc<Vec<i32>> {
    let week = world.day.units() / 7;
    if let Some((when, load)) = cache
        && *when == week
    {
        return load.clone();
    }
    let load = Arc::new(world.route_traffic(content));
    *cache = Some((week, load.clone()));
    load
}
/// Colour of a passage by the danger in it, in thousandths.
pub(crate) fn danger_color(grip: i32) -> Color32 {
    match grip {
        STRAIT_CLOSED.. => theme::BAD,
        STRAIT_THREATENED.. => theme::WARN,
        _ => CALM,
    }
}
pub(super) fn cargo_color(cargo: RouteCargo) -> Color32 {
    if cargo == RouteCargo::Gas { GAS } else { OIL }
}
/// A smooth course through the points of a chart, in degrees and Miller degrees.
fn smooth(path: &[[i32; 2]], steps: usize) -> Vec<[f32; 2]> {
    let at = |i: isize| {
        let p = path[i.clamp(0, path.len() as isize - 1) as usize];
        [p[0] as f32 / 10.0, field::miller(p[1] as f32 / 10.0)]
    };
    let mut out = vec![at(0)];
    for i in 0..path.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            out.push(std::array::from_fn(|k| {
                0.5 * (2.0 * b[k]
                    + (c[k] - a[k]) * t
                    + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t
                    + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t)
            }));
        }
    }
    out
}
type Course = Vec<[f32; 2]>;
fn courses() -> &'static (Vec<Course>, Vec<Course>) {
    static COURSES: OnceLock<(Vec<Course>, Vec<Course>)> = OnceLock::new();
    COURSES.get_or_init(|| {
        (
            ROUTE_LANES.iter().map(|l| smooth(l.path, 7)).collect(),
            PIPELINES.iter().map(|l| smooth(l.path, 5)).collect(),
        )
    })
}
/// The course on screen, once for every copy of the world in view.
fn on_screen(frame: &Frame, clip: Rect, course: &[[f32; 2]]) -> Vec<Vec<Pos2>> {
    [-360.0, 0.0, 360.0]
        .into_iter()
        .map(|turn| {
            course
                .iter()
                .map(|p| {
                    frame.rect.center()
                        + Vec2::new(
                            (p[0] + turn - frame.center[0]) * frame.scale,
                            (frame.center[1] - p[1]) * frame.scale,
                        )
                })
                .collect::<Vec<Pos2>>()
        })
        .filter(|points| Rect::from_points(points).expand(14.0).intersects(clip))
        .collect()
}
/// Points along a line at equal distances, `phase` of a step from its start.
fn beads(points: &[Pos2], gap: f32, phase: f32) -> Vec<(Pos2, Vec2)> {
    let mut out = vec![];
    let mut next = gap * phase;
    let mut run = 0.0;
    for w in points.windows(2) {
        let long = w[0].distance(w[1]);
        while next <= run + long && long > 0.0 {
            let along = (w[1] - w[0]) / long;
            out.push((w[0] + along * (next - run), along));
            next += gap;
        }
        run += long;
    }
    out
}
fn near(pointer: Option<Pos2>, points: &[Pos2]) -> f32 {
    pointer.map_or(f32::MAX, |p| {
        points
            .windows(2)
            .map(|w| to_segment(p, w[0], w[1]))
            .fold(f32::MAX, f32::min)
    })
}
fn percent(v: i32) -> i32 {
    (v + 5) / 10
}
/// Draw everything below the marks; returns a note for the line under the pointer.
pub(super) fn paint(
    painter: &egui::Painter,
    frame: &Frame,
    content: &Content,
    world: &World,
    traffic: &[i32],
    pointer: Option<Pos2>,
    // `None` keeps everything still.
    time: Option<f32>,
) -> Option<Note> {
    let state = world.strategy.as_ref()?;
    let routes = &state.routes;
    let clip = painter.clip_rect();
    let (lanes, pipes) = courses();
    let close = (frame.scale / 12.0).clamp(0.55, 1.5);
    let mut nearest = 7.0;
    let mut note = None;
    for (i, lane) in ROUTE_LANES.iter().enumerate() {
        let load = traffic.get(i).copied().unwrap_or(0);
        if load < 8 {
            continue;
        }
        let grip = lane
            .strait
            .and_then(|s| world.strait(s))
            .map_or(0, |s| s.grip);
        let color = danger_color(grip);
        let width = (0.9 + 4.6 * (load as f32 / 1000.0).sqrt()) * close;
        for points in on_screen(frame, clip, &lanes[i]) {
            painter.add(Shape::line(
                points.clone(),
                Stroke::new(width + 5.0, color.gamma_multiply(0.07)),
            ));
            painter.add(Shape::line(
                points.clone(),
                Stroke::new(width, color.gamma_multiply(0.30)),
            ));
            // Ships are small bright wakes; fewer pass where it is dangerous.
            let gap = 34.0 * close * (1.0 + grip as f32 / 220.0);
            let speed = time.map_or(0.0, |t| t * 7.0 / gap);
            for (way, side) in [(speed.fract(), 1.0), (1.0 - speed.fract(), -1.0)] {
                for (at, along) in beads(&points, gap, way) {
                    if !clip.contains(at) {
                        continue;
                    }
                    let at = at + Vec2::new(-along.y, along.x) * side * width * 0.28;
                    painter.line_segment(
                        [at - along * 2.6 * close, at + along * 2.6 * close],
                        Stroke::new(1.5 * close, color.gamma_multiply(0.95)),
                    );
                }
            }
            let gap = near(pointer, &points);
            if gap < nearest {
                nearest = gap;
                note = Some(Note {
                    title: lane.strait.map_or("Open sea lane".into(), |s| {
                        format!("Shipping through {}", s.the())
                    }),
                    text: format!(
                        "{} to {}. Traffic is {}% of the busiest lane in the world.{}",
                        lane.from.label(),
                        lane.to.label(),
                        percent(load),
                        match grip {
                            STRAIT_CLOSED.. => " The passage is closed.",
                            STRAIT_THREATENED.. => " The passage is dangerous.",
                            _ => "",
                        }
                    ),
                });
            }
        }
    }
    for (line, course) in PIPELINES.iter().zip(pipes) {
        let Some(p) = routes.pipelines.get(line.id) else {
            continue;
        };
        let mine = line.touches(&world.player.0);
        let planned = p.stage == PipelineStage::Planned;
        // Lines that nobody builds yet are for the player's own plans.
        if planned && !(mine && frame.scale >= 9.0) {
            continue;
        }
        let full = cargo_color(line.cargo);
        let color = if p.stage == PipelineStage::Open && p.flow < 400 {
            theme::BAD
        } else {
            full
        };
        let width = (if line.normal.max(line.most) >= 100 {
            2.8
        } else {
            2.0
        }) * close.max(0.8);
        for points in on_screen(frame, clip, course) {
            if p.stage == PipelineStage::Open {
                painter.add(Shape::line(
                    points.clone(),
                    Stroke::new(width + 2.4, Color32::from_black_alpha(190)),
                ));
                painter.add(Shape::line(
                    points.clone(),
                    Stroke::new(width, color.gamma_multiply(0.55)),
                ));
                let gap = 13.0 * close.max(0.8) * 1000.0 / p.flow.clamp(160, 1000) as f32;
                let speed = p.flow as f32 / 1000.0;
                let phase = time.map_or(0.5, |t| (t * 9.0 * speed / gap).fract());
                if p.flow > 30 {
                    for (at, _) in beads(&points, gap, phase) {
                        painter.circle_filled(at, width * 0.62, color);
                    }
                }
            } else {
                let ink = if planned {
                    theme::MUTED.gamma_multiply(0.75)
                } else {
                    color
                };
                painter.extend(Shape::dashed_line(
                    &points,
                    Stroke::new(width + 1.6, Color32::from_black_alpha(150)),
                    6.0,
                    5.0,
                ));
                painter.extend(Shape::dashed_line(
                    &points,
                    Stroke::new(width, ink),
                    6.0,
                    5.0,
                ));
            }
            let gap = near(pointer, &points);
            if gap < nearest {
                nearest = gap;
                note = Some(Note {
                    title: format!("{} pipeline", line.name),
                    text: describe(content, world, line.id),
                });
            }
        }
    }
    // Names of the passages, where the map is large enough to read them.
    if frame.scale >= 4.6 {
        for strait in Strait::ALL {
            let at = strait.info().at.map(|v| v as f32 / 10.0);
            let p = frame.project(at) + Vec2::new(0.0, 15.0);
            if !clip.contains(p) {
                continue;
            }
            let grip = world.strait(*strait).map_or(0, |s| s.grip);
            let ink = if grip >= STRAIT_THREATENED {
                danger_color(grip)
            } else {
                theme::PARCHMENT
            };
            let font = theme::bold(if frame.scale >= 11.0 { 13.0 } else { 11.0 });
            for shift in [
                Vec2::new(1.0, 1.0),
                Vec2::new(-1.0, 1.0),
                Vec2::new(0.0, -1.0),
            ] {
                painter.text(
                    p + shift,
                    Align2::CENTER_TOP,
                    strait.label(),
                    font.clone(),
                    Color32::from_black_alpha(210),
                );
            }
            painter.text(p, Align2::CENTER_TOP, strait.label(), font, ink);
        }
    }
    note
}
/// A pipeline in two or three sentences.
fn describe(content: &Content, world: &World, id: &str) -> String {
    let (Some(line), Some(state)) = (sim_core::pipeline_line(id), world.strategy.as_ref()) else {
        return String::new();
    };
    let p = &state.routes.pipelines[id];
    let name = |code: &str| crate::grand::name_of(content, code);
    let way = std::iter::once(line.from)
        .chain(line.through.iter().copied())
        .map(name)
        .collect::<Vec<_>>()
        .join(", ");
    let status = match p.stage {
        PipelineStage::Open => format!("Flow {}% of normal.", percent(p.flow)),
        PipelineStage::Building => format!(
            "Under construction, {}% built.",
            p.done * 100 / line.days.max(1)
        ),
        PipelineStage::Planned => "Not built.".into(),
    };
    let why = world
        .pipeline_causes(content, id)
        .into_iter()
        .map(|(t, v)| format!("\n{t}: {}%", theme::signed(i64::from(v / 10))))
        .collect::<String>();
    let mine = line.customer(&world.player.0);
    let share = if mine > 0 && p.stage == PipelineStage::Open {
        format!(
            " Carries {}% of your {} imports.",
            percent(mine),
            line.cargo.label().to_lowercase()
        )
    } else {
        String::new()
    };
    format!("{way}. {}. {status}{share}{why}", line.capacity)
}
/// Rows for the legend.
pub(super) fn legend() -> Vec<(Color32, &'static str)> {
    vec![
        (CALM, "Safe sea lane"),
        (theme::WARN, "Threatened"),
        (theme::BAD, "Closed or cut"),
        (OIL, "Oil pipeline"),
        (GAS, "Gas pipeline"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn courses_pass_through_their_straits_and_beads_keep_their_distance() {
        let (lanes, pipes) = courses();
        assert_eq!(lanes.len(), ROUTE_LANES.len());
        assert_eq!(pipes.len(), PIPELINES.len());
        for (lane, course) in ROUTE_LANES.iter().zip(lanes) {
            if let Some(s) = lane.strait {
                let [x, y] = s.info().at.map(|v| v as f32 / 10.0);
                let near = course
                    .iter()
                    .any(|p| (p[0] - x).abs() < 0.6 && (p[1] - field::miller(y)).abs() < 0.6);
                assert!(near, "{} misses its passage", s.label());
            }
        }
        let line = [Pos2::ZERO, Pos2::new(100.0, 0.0)];
        let found = beads(&line, 20.0, 0.5);
        assert_eq!(found.len(), 5);
        assert!((found[1].0.x - 30.0).abs() < 0.01);
    }
}
