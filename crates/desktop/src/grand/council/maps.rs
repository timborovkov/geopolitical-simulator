//! Map modes for blocs, crises and infamy.
use super::*;
use crate::grand::lens::{Lens, QUIET, Shade};

/// Bloc colours by their place in the list; the oldest blocs come first.
pub(super) const BLOC_COLORS: [Color32; 7] = [
    Color32::from_rgb(82, 142, 214),
    Color32::from_rgb(226, 178, 72),
    Color32::from_rgb(206, 88, 84),
    Color32::from_rgb(104, 178, 122),
    Color32::from_rgb(166, 122, 208),
    Color32::from_rgb(86, 184, 190),
    Color32::from_rgb(222, 132, 84),
];
pub(super) fn bloc_color(index: usize) -> Color32 {
    BLOC_COLORS[index % BLOC_COLORS.len()]
}
fn infamy_color(level: i32) -> Color32 {
    let calm = Color32::from_rgb(92, 128, 112);
    let warm = Color32::from_rgb(222, 164, 70);
    let red = Color32::from_rgb(206, 58, 52);
    if level < CONTAINMENT_AT / 2 {
        calm.lerp_to_gamma(warm, level as f32 / (CONTAINMENT_AT / 2) as f32)
    } else {
        let over = (level - CONTAINMENT_AT / 2) as f32 / (CONTAINMENT_AT / 2) as f32;
        warm.lerp_to_gamma(red, over.min(1.0))
    }
}
/// A regional state follows whoever holds its sphere.
fn holder(state: &StrategyState, code: &str) -> Option<(CountryId, bool)> {
    let own = id(code);
    if state.nations.contains_key(&own) {
        return Some((own, true));
    }
    Some((state.minors.get(code)?.sphere.clone()?, false))
}
/// The most urgent crisis: the player's own, else the hottest.
fn main_crisis<'a>(world: &World, state: &'a StrategyState) -> Option<&'a Crisis> {
    state
        .statecraft
        .crises
        .iter()
        .max_by_key(|c| (c.side(&world.player).is_some(), c.escalation, c.id))
}
pub(in crate::grand) fn shade(
    lens: Lens,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<Shade> {
    let state = state(world)?;
    let s = &state.statecraft;
    let (who, power) = holder(state, code)?;
    let soften = |c: Color32| {
        if power {
            c
        } else {
            c.lerp_to_gamma(QUIET, 0.45)
        }
    };
    match lens {
        Lens::Blocs => {
            let mut colors = s
                .blocs
                .iter()
                .enumerate()
                .filter(|(_, b)| b.members.contains(&who))
                .map(|(i, _)| soften(bloc_color(i)));
            Some(Shade {
                fill: colors.next()?,
                stripe: colors.next(),
            })
        }
        Lens::Crises => {
            let c = main_crisis(world, state)?;
            if let Some(place) = c.demand.place()
                && place == code
            {
                return Some(Shade {
                    fill: CLAIMANT,
                    stripe: Some(DEFENDER),
                });
            }
            let tint = |claimant: bool| if claimant { CLAIMANT } else { DEFENDER };
            if let Some(side) = c.side(&who) {
                let leads = c.leads(&who).is_some();
                let color = tint(side);
                return Some(Shade::plain(soften(if leads {
                    color
                } else {
                    color.lerp_to_gamma(QUIET, 0.25)
                })));
            }
            if !power {
                return None;
            }
            let lean = world.crisis_leaning(content, c, &who).score();
            let t = (lean.abs() as f32 / COMMIT_AT as f32).min(1.0) * 0.6;
            Some(Shade::plain(QUIET.lerp_to_gamma(tint(lean > 0), t)))
        }
        Lens::Infamy => Some(Shade::plain(soften(infamy_color(world.infamy(&who))))),
        _ => None,
    }
}
pub(in crate::grand) fn legend(
    lens: Lens,
    content: &Content,
    world: &World,
) -> Vec<(Color32, String)> {
    let Some(state) = state(world) else {
        return vec![];
    };
    match lens {
        Lens::Blocs => state
            .statecraft
            .blocs
            .iter()
            .enumerate()
            .map(|(i, b)| (bloc_color(i), b.name.clone()))
            .chain([(QUIET, "No bloc".into())])
            .collect(),
        Lens::Crises => match main_crisis(world, state) {
            Some(c) => vec![
                (
                    CLAIMANT,
                    format!("With {}", name_of(content, &c.claimant.0)),
                ),
                (DEFENDER, format!("With {}", name_of(content, &c.target.0))),
                (QUIET, "Undecided".into()),
            ],
            None => vec![(QUIET, "No crisis today".into())],
        },
        Lens::Infamy => vec![
            (infamy_color(0), "Trusted".into()),
            (infamy_color(WARY_AT), format!("Watched ({WARY_AT})")),
            (
                infamy_color(CONTAINMENT_AT),
                format!("Contained ({CONTAINMENT_AT})"),
            ),
        ],
        _ => vec![],
    }
}
pub(in crate::grand) fn hint(
    lens: Lens,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<String> {
    let state = state(world)?;
    let s = &state.statecraft;
    let (who, power) = holder(state, code)?;
    match lens {
        Lens::Blocs => {
            let names: Vec<&str> = s.blocs_of(&who).map(|b| b.name.as_str()).collect();
            if names.is_empty() {
                None
            } else if power {
                Some(names.join(", "))
            } else {
                Some(format!("Through {}", name_of(content, &who.0)))
            }
        }
        Lens::Crises => {
            let c = main_crisis(world, state)?;
            if c.demand.place() == Some(code) {
                return Some("The prize of the crisis".into());
            }
            if let Some(side) = c.side(&who) {
                let leader = name_of(content, &c.leader(side).0);
                return Some(if c.leads(&who).is_some() {
                    demand_text(content, &c.demand)
                } else {
                    format!("Stands with {leader}")
                });
            }
            if !power {
                return None;
            }
            let lean = world.crisis_leaning(content, c, &who).score();
            Some(if lean.abs() < 10 {
                "Undecided".into()
            } else {
                format!(
                    "Leans {} to {}",
                    lean.abs(),
                    name_of(content, &c.leader(lean > 0).0)
                )
            })
        }
        Lens::Infamy => power.then(|| {
            let level = world.infamy(&who);
            match s.containment(&who) {
                Some(c) => format!(
                    "Infamy {level}, contained by {} governments",
                    c.members.len()
                ),
                None => format!("Infamy {level}"),
            }
        }),
        _ => None,
    }
}
