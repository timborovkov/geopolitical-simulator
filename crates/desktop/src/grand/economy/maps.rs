//! Map modes of the economy: prices, output, makers and buyers of a good, and buildings.
use super::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The good that the map shows; the market page picks it.
static CHOSEN: AtomicUsize = AtomicUsize::new(0);
pub(super) fn choose(good: usize) {
    CHOSEN.store(good, Ordering::Relaxed);
}
fn chosen() -> usize {
    CHOSEN.load(Ordering::Relaxed) % ECO_GOODS
}
const QUIET: Color32 = Color32::from_rgb(70, 78, 96);
const MAKER: Color32 = Color32::from_rgb(56, 196, 158);
const BUYER: Color32 = Color32::from_rgb(120, 134, 196);

/// Cheap to dear, from blue over grey to red.
fn heat(price: i64) -> Color32 {
    let off = ((price - ECO_ONE) as f32 / 3500.0).clamp(-1.0, 1.0);
    let end = if off < 0.0 {
        Color32::from_rgb(52, 128, 196)
    } else {
        Color32::from_rgb(206, 72, 58)
    };
    Color32::from_rgb(128, 126, 122).lerp_to_gamma(end, off.abs())
}
const STOPS: [Color32; 4] = [
    Color32::from_rgb(58, 66, 86),
    Color32::from_rgb(78, 112, 136),
    Color32::from_rgb(170, 150, 86),
    Color32::from_rgb(214, 126, 60),
];
fn ramp(t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0) * 3.0;
    let i = (t as usize).min(2);
    STOPS[i].lerp_to_gamma(STOPS[i + 1], t - i as f32)
}
/// Weekly sales of a province outside smallholdings, per person, on a scale to 1.
fn density(e: &EcoState, p: &EcoPlace) -> f32 {
    let sales: i64 = p.buildings.iter().map(|b| b.sales).sum();
    let people = e.people.0.get(&p.id).map_or(1, |h| h.people).max(1);
    ((sales * ECO_WEEKS / people).max(50) as f32 / 50.0).ln() / 1500.0_f32.ln()
}
fn output_each(e: &EcoState, code: &str) -> Option<i64> {
    let l = e.lands.get(code)?;
    Some(l.flows.gdp * ECO_WEEKS / e.people_in(code).max(1))
}
pub(in crate::grand) fn shade(lens: Lens, world: &World, code: &str) -> Option<Shade> {
    let e = &state(world)?.economy;
    let good = chosen();
    let fill = match lens {
        Lens::Industry => {
            let each = output_each(e, code)?;
            ramp((each.max(150) as f32 / 150.0).ln() / 250.0_f32.ln())
        }
        Lens::Market => match e.place(code) {
            Some(p) => heat(e.price_in(p, good)),
            None => {
                e.lands.get(code)?;
                heat(e.mean_price(code, good))
            }
        },
        Lens::Factories => match e.place(code) {
            Some(p) => ramp(density(e, p)),
            None => {
                // A power seen from afar: the mean of its provinces.
                let all: Vec<f32> = e.places_of(code).map(|p| density(e, p)).collect();
                (!all.is_empty()).then(|| ramp(all.iter().sum::<f32>() / all.len() as f32))?
            }
        },
        _ => {
            let r = e
                .lands
                .contains_key(code)
                .then(|| e.good_report(code, good))?;
            if r.abroad.is_none() {
                QUIET
            } else {
                let net = r.exports - r.imports;
                let all = (r.used() + r.exports).max(1);
                let part = (net.abs() as f32 / all as f32).min(1.0).sqrt();
                QUIET.lerp_to_gamma(if net > 0 { MAKER } else { BUYER }, part)
            }
        }
    };
    Some(Shade::plain(fill))
}
/// Colours of single provinces, for the mode that has them.
pub(in crate::grand) fn fills(world: &World) -> BTreeMap<&'static str, Color32> {
    let Some(e) = state(world).map(|s| &s.economy) else {
        return BTreeMap::new();
    };
    province_profiles()
        .iter()
        .filter_map(|p| Some((p.id.as_str(), ramp(density(e, e.place(&p.id)?)))))
        .collect()
}
/// A line about the largest businesses of a province.
pub(in crate::grand) fn largest(world: &World, place: &str) -> Option<String> {
    let p = state(world)?.economy.place(place)?;
    let mut list: Vec<&EcoBuilding> = p
        .buildings
        .iter()
        .filter(|b| b.info().category != "subsistence" && !b.info().public())
        .collect();
    list.sort_by_key(|b| (-b.sales, b.kind));
    let names: Vec<String> = list.iter().take(3).map(|b| low(&b.info().name)).collect();
    Some(format!("Largest businesses: {}", names.join(", ")))
}
pub(in crate::grand) fn legend(lens: Lens) -> Vec<(Color32, String)> {
    let name = good_name(chosen());
    match lens {
        Lens::Industry => [100_f32, 1000.0, 5000.0, 20_000.0]
            .map(|v| {
                let t = (v.max(150.0) / 150.0).ln() / 250.0_f32.ln();
                (
                    ramp(t),
                    format!("${} of output a person", grouped(v as i64)),
                )
            })
            .to_vec(),
        Lens::Market => vec![
            (heat(13_500), format!("{name}: 135 or more")),
            (heat(11_500), "115".into()),
            (heat(10_000), "100, the usual price".into()),
            (heat(8_500), "85".into()),
            (heat(6_500), "65 or less".into()),
        ],
        Lens::Factories => vec![
            (ramp(1.0), "Most business for its people".into()),
            (ramp(0.5), "Some".into()),
            (ramp(0.0), "Little".into()),
        ],
        _ => vec![
            (MAKER, format!("Sells {} abroad", low(name))),
            (BUYER, format!("Buys {} abroad", low(name))),
            (QUIET, "Neither".into()),
        ],
    }
}
fn low(name: &str) -> String {
    let mut letters = name.chars();
    letters
        .next()
        .map_or(String::new(), |c| c.to_lowercase().chain(letters).collect())
}
pub(in crate::grand) fn hint(lens: Lens, world: &World, code: &str) -> Option<String> {
    let e = &state(world)?.economy;
    let (good, name) = (chosen(), good_name(chosen()));
    Some(match lens {
        Lens::Industry => {
            let each = output_each(e, code)?;
            format!(
                "Output {} a year, ${} a person",
                theme::dollars(e.lands[code].flows.gdp * ECO_WEEKS / ECO_MILLION),
                grouped(each)
            )
        }
        Lens::Market => {
            let price = match e.place(code) {
                Some(p) => e.price_in(p, good),
                None => {
                    e.lands.get(code)?;
                    e.mean_price(code, good)
                }
            };
            format!("{name}: {} (100 is usual)", price_text(price))
        }
        Lens::Factories => largest(world, code)?,
        _ => {
            let r = e
                .lands
                .contains_key(code)
                .then(|| e.good_report(code, good))?;
            format!(
                "{name}: makes {}, uses {} a year",
                amount(good, r.made()),
                amount(good, r.used())
            )
        }
    })
}
