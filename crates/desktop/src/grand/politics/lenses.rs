//! Regime and unrest map modes.
use super::super::lens::{self, Lens, Shade};
use super::*;

const REGIMES: [(Regime, Color32); 8] = [
    (Regime::Parliamentary, Color32::from_rgb(70, 150, 214)),
    (Regime::Presidential, Color32::from_rgb(84, 188, 172)),
    (Regime::SemiPresidential, Color32::from_rgb(122, 134, 220)),
    (Regime::SingleParty, Color32::from_rgb(206, 72, 78)),
    (Regime::AbsoluteMonarchy, Color32::from_rgb(222, 176, 78)),
    (Regime::Theocracy, Color32::from_rgb(98, 164, 96)),
    (Regime::Personalist, Color32::from_rgb(168, 98, 170)),
    (Regime::Military, Color32::from_rgb(136, 128, 88)),
];
fn regime_color(regime: &Regime) -> Color32 {
    REGIMES
        .iter()
        .find(|(r, _)| r == regime)
        .map_or(lens::QUIET, |(_, c)| *c)
}
/// Unrest of a power, or the fragility of a smaller state on the same scale.
fn trouble(world: &World, code: &str) -> Option<i32> {
    if let Some(p) = world.politics_of(&id(code)) {
        return Some(p.unrest);
    }
    let minor = state(world)?.minors.get(code)?;
    Some(((72 - minor.stability) * 5 / 4).clamp(0, 100))
}
fn trouble_color(value: i32) -> Color32 {
    let calm = Color32::from_rgb(70, 146, 116);
    match value {
        ..=19 => calm.lerp_to_gamma(WARN, value.max(0) as f32 / 40.0),
        20..=59 => WARN.lerp_to_gamma(BAD, (value - 20) as f32 / 40.0),
        _ => BAD.lerp_to_gamma(Color32::from_rgb(122, 22, 40), (value - 60) as f32 / 40.0),
    }
}
pub(in crate::grand) fn shade(
    lens: Lens,
    _content: &Content,
    world: &World,
    code: &str,
) -> Option<Shade> {
    match lens {
        Lens::Regime => {
            if let Some(p) = world.politics_of(&id(code)) {
                return Some(Shade {
                    fill: regime_color(&p.regime),
                    stripe: p.transition.as_ref().map(|t| regime_color(&t.target)),
                });
            }
            state(world)?.minors.get(code)?;
            regional_regime(code).map(|r| Shade::plain(regime_color(&r)))
        }
        Lens::Unrest => {
            let fill = trouble_color(trouble(world, code)?);
            let burning = world
                .politics_of(&id(code))
                .is_some_and(|p| p.upheaval.is_some());
            Some(Shade {
                fill,
                stripe: burning.then_some(INK),
            })
        }
        _ => None,
    }
}
pub(in crate::grand) fn legend(
    lens: Lens,
    _content: &Content,
    _world: &World,
) -> Vec<(Color32, String)> {
    match lens {
        Lens::Regime => REGIMES
            .iter()
            .map(|(r, c)| (*c, r.label().to_owned()))
            .collect(),
        Lens::Unrest => vec![
            (trouble_color(0), "Calm".into()),
            (trouble_color(30), "Protests".into()),
            (trouble_color(50), "Strikes".into()),
            (trouble_color(85), "Crisis".into()),
        ],
        _ => vec![],
    }
}
pub(in crate::grand) fn hint(
    lens: Lens,
    _content: &Content,
    world: &World,
    code: &str,
) -> Option<String> {
    let p = world.politics_of(&id(code));
    match lens {
        Lens::Regime => match p {
            Some(p) => Some(match &p.transition {
                Some(t) => format!(
                    "{}, changing to {}",
                    p.regime.label(),
                    t.target.label().to_lowercase()
                ),
                None => format!("{} · legitimacy {}", p.regime.label(), p.legitimacy),
            }),
            None => {
                state(world)?.minors.get(code)?;
                Some(
                    regional_regime(code)
                        .map_or("No working government", |r| r.label())
                        .into(),
                )
            }
        },
        Lens::Unrest => match p {
            Some(p) => Some(format!("{} · unrest {}", p.stage.label(), p.unrest)),
            None => {
                let minor = state(world)?.minors.get(code)?;
                Some(format!("Stability {}%", minor.stability))
            }
        },
        _ => None,
    }
}
