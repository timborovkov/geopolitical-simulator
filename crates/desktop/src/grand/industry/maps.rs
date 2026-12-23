//! The Industry, Resources and Market map modes.
use super::super::lens::QUIET;
use super::*;
use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

/// Shares of every smaller state, which depend only on the bundled world.
fn minor_shares(content: &Content, code: &str) -> [i64; GOODS] {
    type Known = (String, String);
    // Campaigns differ in which countries are smaller states, so the content counts too.
    static SHARES: Mutex<BTreeMap<Known, [i64; GOODS]>> = Mutex::new(BTreeMap::new());
    let mut known = SHARES.lock().unwrap_or_else(PoisonError::into_inner);
    *known
        .entry((content.id.clone(), code.to_owned()))
        .or_insert_with(|| {
            let mut row = [0; GOODS];
            for g in Good::ALL {
                row[g.index()] = minor_supply_share(content, code, *g);
            }
            row
        })
}
/// Yearly output of a good by any country, in millions.
fn output(content: &Content, world: &World, code: &str, good: Good) -> i64 {
    let Some(state) = state(world) else {
        return 0;
    };
    let k = good.index();
    match state.industry.nations.get(&id(code)) {
        Some(n) => n.made[k],
        None => {
            state.industry.rest_base[k] * i64::from(state.industry.rest_capacity[k]) / 1000
                * minor_shares(content, code)[k]
                / 1_000_000
        }
    }
}
fn known(content: &Content, code: &str) -> bool {
    content.country(&id(code)).is_some() || rules(content).is_some_and(|r| r.minor(code).is_some())
}
fn ramp(t: f32) -> Color32 {
    let cold = Color32::from_rgb(52, 62, 88);
    let warm = Color32::from_rgb(214, 104, 70);
    let bright = Color32::from_rgb(255, 208, 110);
    let t = t.clamp(0.0, 1.0);
    if t < 0.6 {
        cold.lerp_to_gamma(warm, t / 0.6)
    } else {
        warm.lerp_to_gamma(bright, (t - 0.6) / 0.4)
    }
}
/// Steps for the industry map: yearly output in millions.
const SCALE: [(i64, &str); 5] = [
    (1_000_000, "Over 1T a year"),
    (200_000, "200B to 1T"),
    (50_000, "50B to 200B"),
    (10_000, "10B to 50B"),
    (0, "Less"),
];
fn scale_color(value: i64) -> Color32 {
    let step = SCALE
        .iter()
        .position(|(least, _)| value >= *least)
        .unwrap_or(4);
    ramp(1.0 - step as f32 / 4.0)
}
/// Blue where a good is cheap, red where it is dear.
fn heat(price: i32) -> Color32 {
    let cheap = Color32::from_rgb(64, 132, 214);
    let plain = Color32::from_rgb(150, 156, 160);
    let dear = Color32::from_rgb(226, 72, 50);
    let t = (price - 10_000) as f32 / 2_000.0;
    if t < 0.0 {
        plain.lerp_to_gamma(cheap, (-t).min(1.0))
    } else {
        plain.lerp_to_gamma(dear, t.min(1.0))
    }
}
/// Stripes over a dear country must not look like another shade of red.
const EMPTY: Color32 = Color32::from_rgb(38, 26, 34);
const SELLER: Color32 = Color32::from_rgb(56, 196, 158);
const BUYER: Color32 = Color32::from_rgb(120, 134, 196);
const SHORT: Color32 = Color32::from_rgb(226, 92, 84);
pub(in crate::grand) fn shade(
    lens: Lens,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<Shade> {
    let state = state(world)?;
    if !known(content, code) {
        return None;
    }
    if lens == Lens::Industry {
        let total = Good::ALL
            .iter()
            .map(|g| output(content, world, code, *g))
            .sum();
        return Some(Shade::plain(scale_color(total)));
    }
    if lens == Lens::Market {
        return Some(match state.industry.nations.get(&id(code)) {
            Some(n) if n.home.is_open() => Shade {
                fill: heat(n.home.prices[chosen_good().index()]),
                stripe: (n.supply[chosen_good().index()] < 920).then_some(EMPTY),
            },
            // Smaller states trade at the world price.
            _ => Shade::plain(
                heat(state.industry.prices[chosen_good().index()]).lerp_to_gamma(QUIET, 0.55),
            ),
        });
    }
    let good = chosen_good();
    let k = good.index();
    let quiet = Color32::from_rgb(70, 78, 96);
    let world_supply = state.industry.supply[k].max(1);
    if let Some(n) = state.industry.nations.get(&id(code)) {
        let share = (n.made[k] as f32 / world_supply as f32 * 5.0)
            .sqrt()
            .min(1.0);
        let base = if n.exported[k] * 10 > n.need[k] {
            quiet.lerp_to_gamma(SELLER, 0.35 + 0.65 * share)
        } else if n.imported[k] * 10 > n.need[k] {
            quiet.lerp_to_gamma(
                BUYER,
                (n.imported[k] as f32 / n.need[k].max(1) as f32).clamp(0.3, 1.0),
            )
        } else {
            quiet
        };
        return Some(Shade {
            fill: base,
            stripe: (n.supply[k] < 920).then_some(SHORT),
        });
    }
    let made = output(content, world, code, good) as f32 / world_supply as f32;
    let level = (made * 14.0).sqrt();
    Some(Shade::plain(if level > 0.24 {
        quiet.lerp_to_gamma(SELLER, level.min(1.0))
    } else {
        quiet
    }))
}
pub(in crate::grand) fn legend(
    lens: Lens,
    _content: &Content,
    _world: &World,
) -> Vec<(Color32, String)> {
    if lens == Lens::Industry {
        return SCALE
            .iter()
            .map(|(least, label)| (scale_color(*least), label.to_string()))
            .collect();
    }
    let good = chosen_good();
    if lens == Lens::Market {
        return vec![
            (heat(12_000), format!("{} at 120 or more", good.label())),
            (heat(11_000), "110".into()),
            (heat(10_000), "100, the ordinary price".into()),
            (heat(8_000), "80 or less".into()),
            (EMPTY, "Striped: runs short".into()),
        ];
    }
    vec![
        (SELLER, format!("Sells {}", good.lower())),
        (BUYER, format!("Buys {}", good.lower())),
        (EMPTY, "Striped: runs short".into()),
    ]
}
pub(in crate::grand) fn hint(
    lens: Lens,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<String> {
    let state = state(world)?;
    if !known(content, code) {
        return None;
    }
    if lens == Lens::Industry {
        let mut rows: Vec<(i64, Good)> = Good::ALL
            .iter()
            .map(|g| (output(content, world, code, *g), *g))
            .collect();
        let total: i64 = rows.iter().map(|r| r.0).sum();
        rows.sort_by(|a, b| b.cmp(a));
        return Some(format!(
            "Makes {} a year, mostly {} and {}",
            money(total),
            rows[0].1.lower(),
            rows[1].1.lower()
        ));
    }
    let good = chosen_good();
    let k = good.index();
    if lens == Lens::Market {
        return Some(match state.industry.nations.get(&id(code)) {
            Some(n) if n.home.is_open() => {
                let why = world
                    .home_price_reasons(&id(code), good)
                    .into_iter()
                    .max_by_key(|(_, v)| v.abs())
                    .filter(|(_, v)| v.abs() >= 2)
                    .map_or(String::new(), |(label, v)| {
                        format!("; {} {}", label.to_lowercase(), theme::signed(i64::from(v)))
                    });
                format!(
                    "{}: {} here, {} in the world{why}",
                    good.label(),
                    index(n.home.prices[k]),
                    index(state.industry.prices[k])
                )
            }
            _ => format!(
                "{}: world price, {}",
                good.label(),
                index(state.industry.prices[k])
            ),
        });
    }
    let made = output(content, world, code, good);
    let share = made as f32 * 100.0 / state.industry.supply[k].max(1) as f32;
    let mut text = format!(
        "{}: {} a year, {share:.1}% of the world",
        good.label(),
        money(made)
    );
    if let Some(n) = state.industry.nations.get(&id(code)) {
        if n.supply[k] < 920 {
            text += &format!("; only {}% of needs met", n.supply[k] / 10);
        } else if n.imported[k] * 10 > n.need[k] {
            text += &format!(
                "; imports {}% of its needs",
                n.imported[k] * 100 / n.need[k].max(1)
            );
        }
    }
    Some(text)
}
