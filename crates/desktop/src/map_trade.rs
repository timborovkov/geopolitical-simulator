//! The largest trade of one government as slow streams between capitals. Amounts are the
//! simulation's own yearly estimates; the course of a line is a symbol, not a route.
use super::{
    canvas::{Frame, wrap_longitude},
    disputed::{Note, to_segment},
};
use crate::theme;
use eframe::egui::{self, Color32, Pos2, Shape, Stroke, Vec2};
use sim_core::{Content, CountryId, Good, World};
use std::sync::Arc;

/// More lines than this and none can be followed.
const MOST: usize = 9;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Route {
    from: CountryId,
    to: CountryId,
    good: Good,
    /// Millions a year in that good, and in everything sent the same way.
    value: i64,
    total: i64,
    /// Sanctions stop this good.
    held: bool,
}
/// Routes change slowly, so they are worked out once a week for one government.
pub(super) type Cache = Option<(u32, CountryId, Arc<Vec<Route>>)>;

/// Colour family of a good, shared with the legend.
fn family(good: Good) -> (Color32, &'static str) {
    match good {
        Good::Oil | Good::Gas | Good::Coal => (Color32::from_rgb(240, 166, 70), "Fuel"),
        Good::Grain => (Color32::from_rgb(232, 222, 140), "Grain"),
        Good::Metals | Good::Chemicals | Good::Steel => {
            (Color32::from_rgb(186, 194, 204), "Materials")
        }
        Good::Arms => (Color32::from_rgb(224, 116, 160), "Arms"),
        _ => (Color32::from_rgb(110, 186, 232), "Finished goods"),
    }
}
/// One row for each colour, in the order the goods come.
pub(super) fn legend() -> Vec<(Color32, &'static str)> {
    let mut rows: Vec<(Color32, &str)> = Vec::new();
    for good in Good::ALL {
        let row = family(*good);
        if !rows.contains(&row) {
            rows.push(row);
        }
    }
    rows
}
pub(super) fn routes(
    cache: &mut Cache,
    content: &Content,
    world: &World,
    of: &CountryId,
) -> Arc<Vec<Route>> {
    let week = world.day.units() / 7;
    if let Some((when, whose, routes)) = cache
        && *when == week
        && whose == of
    {
        return routes.clone();
    }
    let mut found = Vec::new();
    let nations = world.strategy.iter().flat_map(|s| s.nations.keys());
    for other in nations.filter(|n| *n != of) {
        for (from, to) in [(of, other), (other, of)] {
            let flows = Good::ALL
                .iter()
                .map(|g| (world.trade_flow(from, to, *g), *g));
            let flows: Vec<_> = flows.collect();
            let total = flows.iter().map(|f| f.0).sum();
            let Some((value, good)) = flows.into_iter().max_by_key(|f| f.0) else {
                continue;
            };
            if value > 0 {
                found.push(Route {
                    from: from.clone(),
                    to: to.clone(),
                    good,
                    value,
                    total,
                    held: false,
                });
            }
        }
    }
    found.sort_by_key(|r| (-r.total, r.from.clone(), r.to.clone()));
    found.truncate(MOST);
    let cases = world.trade_state().map_or(&[][..], |t| &t.sanctions);
    for r in &mut found {
        r.held = cases.iter().any(|c| {
            let pair = (&c.by, &c.target);
            (pair == (&r.from, &r.to) || pair == (&r.to, &r.from))
                && world
                    .sanctions_price(content, &c.by, &c.target, &c.measures, c.exempt)
                    .goods
                    .iter()
                    .any(|(g, _)| *g == r.good)
        });
    }
    let found = Arc::new(found);
    *cache = Some((week, of.clone(), found.clone()));
    found
}
/// Draw the streams; returns a note for the one under the pointer.
pub(super) fn paint(
    painter: &egui::Painter,
    frame: &Frame,
    content: &Content,
    routes: &[Route],
    seat: &dyn Fn(&str) -> Option<[f32; 2]>,
    pointer: Option<Pos2>,
    // `None` keeps the streams still.
    time: Option<f32>,
) -> Option<Note> {
    let name = |id: &CountryId| {
        let country = content.country(id);
        country.map_or_else(|| id.0.clone(), |c| c.name.clone())
    };
    let largest = routes.first().map_or(1, |r| r.total.max(1)) as f32;
    let mut nearest = 7.0;
    let mut note = None;
    for r in routes.iter().rev() {
        let (Some(from), Some(to)) = (seat(&r.from.0), seat(&r.to.0)) else {
            continue;
        };
        let a = frame.project(from);
        let dx = wrap_longitude(to[0] - from[0]) * frame.scale;
        let b = Pos2::new(a.x + dx, frame.project(to).y);
        let across = b - a;
        // Goods bend to their own right, so both directions stay apart.
        let bend = Vec2::new(-across.y, across.x) * 0.16;
        let middle = a.lerp(b, 0.5) + bend;
        let points: Vec<Pos2> = (0..=40)
            .map(|i| {
                let t = i as f32 / 40.0;
                a.lerp(middle, t).lerp(middle.lerp(b, t), t)
            })
            .collect();
        let bounds = egui::Rect::from_points(&points);
        if !bounds.expand(12.0).intersects(painter.clip_rect()) {
            continue;
        }
        let width = 1.3 + 3.0 * (r.total as f32 / largest).sqrt();
        let color = if r.held {
            theme::MUTED
        } else {
            family(r.good).0
        };
        painter.add(Shape::line(
            points.clone(),
            Stroke::new(width + 2.4, Color32::from_black_alpha(70)),
        ));
        painter.add(Shape::line(
            points.clone(),
            Stroke::new(
                width,
                color.gamma_multiply(if r.held { 0.35 } else { 0.42 }),
            ),
        ));
        if !r.held {
            // Short bright runs show the direction.
            let long = points.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
            let cargo = ((long / 90.0) as usize).clamp(1, 12);
            for i in 0..cargo {
                let start = time.map_or(0.5, |t| t * 13.0 / long.max(60.0));
                let t = (start + i as f32 / cargo as f32).fract() * 40.0;
                let at = (t as usize).min(39);
                let here = points[at].lerp(points[at + 1], t.fract());
                let along = (points[at + 1] - points[at]).normalized();
                painter.line_segment(
                    [here - along * 5.0, here + along * 5.0],
                    Stroke::new(width + 0.6, color),
                );
                painter.circle_filled(here + along * 5.0, width * 0.5 + 0.9, color);
            }
        }
        let gap = pointer.map_or(f32::MAX, |p| {
            let gaps = points.windows(2).map(|w| to_segment(p, w[0], w[1]));
            gaps.fold(f32::MAX, f32::min)
        });
        if gap < nearest {
            nearest = gap;
            let state = if r.held {
                format!("Sanctions hold back the {}.", r.good.lower())
            } else {
                format!(
                    "Mostly {}, about {} a year of {} in all.",
                    r.good.lower(),
                    theme::dollars(r.value),
                    theme::dollars(r.total)
                )
            };
            note = Some(Note {
                title: format!("Trade from {} to {}", name(&r.from), name(&r.to)),
                text: state,
            });
        }
    }
    note
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_flows_come_first_and_are_kept_for_a_week() {
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let mut cache = None;
        let of = CountryId("DEU".into());
        let found = routes(&mut cache, &content, &world, &of);
        assert!(!found.is_empty() && found.len() <= MOST);
        for r in found.iter() {
            assert!(r.from == of || r.to == of);
            assert!(r.value > 0 && r.value <= r.total);
            assert_eq!(world.trade_flow(&r.from, &r.to, r.good), r.value);
        }
        assert!(found.windows(2).all(|w| w[0].total >= w[1].total));
        assert!(Arc::ptr_eq(
            &found,
            &routes(&mut cache, &content, &world, &of)
        ));
        assert_eq!(legend().len(), 5);
    }
}
