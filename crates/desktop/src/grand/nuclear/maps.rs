//! The nuclear map mode, and the marks of strikes and fallout.
use super::*;

const UMBRELLA: Color32 = Color32::from_rgb(92, 124, 156);
const FALLOUT: Color32 = Color32::from_rgb(166, 156, 62);
const RUIN: Color32 = Color32::from_rgb(92, 48, 44);

fn fill(rank: NuclearRank) -> Option<Color32> {
    Some(match rank {
        NuclearRank::Armed => Color32::from_rgb(178, 84, 52),
        NuclearRank::Unconfirmed => Color32::from_rgb(150, 74, 96),
        NuclearRank::Proven => Color32::from_rgb(196, 134, 56),
        NuclearRank::Suspected => Color32::from_rgb(170, 146, 92),
        NuclearRank::Renounced => Color32::from_rgb(86, 138, 104),
        NuclearRank::Civil => Color32::from_rgb(96, 112, 122),
        NuclearRank::None => return None,
    })
}
pub(crate) fn shade(world: &World, code: &str) -> Option<lens::Shade> {
    let x = world.nuclear_place(&world.player, code);
    if x.ruin >= 20 {
        return Some(lens::Shade {
            fill: RUIN,
            stripe: (x.fallout > 0).then_some(FALLOUT),
        });
    }
    let mut base = x.rank.and_then(fill);
    if x.protector.is_some() && x.rank.is_none_or(|r| r <= NuclearRank::Civil)
        || x.host_of.is_some()
    {
        base = Some(UMBRELLA);
    }
    let stripe = if x.fallout > 0 {
        Some(FALLOUT)
    } else if x.host_of.is_some() {
        fill(NuclearRank::Armed)
    } else {
        None
    };
    match (base, stripe) {
        (None, None) => None,
        (base, stripe) => Some(lens::Shade {
            fill: base.unwrap_or(lens::QUIET),
            stripe,
        }),
    }
}
pub(crate) fn legend(world: &World) -> Vec<(Color32, String)> {
    let mut out: Vec<(Color32, String)> = [
        NuclearRank::Armed,
        NuclearRank::Unconfirmed,
        NuclearRank::Proven,
        NuclearRank::Suspected,
        NuclearRank::Renounced,
        NuclearRank::Civil,
    ]
    .into_iter()
    .filter_map(|r| Some((fill(r)?, r.label().to_owned())))
    .collect();
    out.push((UMBRELLA, "Under an ally's protection".into()));
    if world.nuclear_state().is_some_and(|s| !s.scars.is_empty()) {
        out.push((RUIN, "Devastated".into()));
        out.push((FALLOUT, "Radioactive land".into()));
    }
    out
}
pub(crate) fn hint(content: &Content, world: &World, code: &str) -> Option<String> {
    let x = world.nuclear_place(&world.player, code);
    let mut parts: Vec<String> = vec![];
    if x.ruin > 0 {
        parts.push(format!("{}% destroyed", x.ruin));
    }
    if x.fallout > 0 {
        parts.push(format!("Radioactivity {}%", x.fallout));
    }
    if let Some(r) = x.rank.filter(|r| *r != NuclearRank::None) {
        parts.push(r.label().into());
    }
    if let Some(p) = &x.protector {
        parts.push(format!("Protected by {}", name_of(content, &p.0)));
    }
    if let Some(h) = &x.host_of {
        parts.push(format!(
            "Weapons of {} stationed here",
            name_of(content, &h.0)
        ));
    }
    (!parts.is_empty()).then(|| parts.join(". "))
}
/// Places to mark in every map mode: code, destroyed percent, radioactivity.
pub(crate) fn scars(world: &World) -> Vec<(String, i32, i32)> {
    world.nuclear_state().map_or(vec![], |s| {
        s.scars
            .iter()
            .filter(|(_, x)| x.ruin > 0 || x.fallout >= 15)
            .map(|(c, x)| (c.clone(), x.ruin, x.fallout))
            .collect()
    })
}
