//! Playable countries added after the first fifteen, one folder each.
//!
//! A [`PowerKit`] holds what a country brings to every table of the game. All of its
//! fields are required, so a country that lacks something does not compile. The older
//! tables ask here when they do not know a code. [`fold`](fold::fold) writes the facts
//! of a kit into the newest content pack while it is read; the pack on disk and every
//! earlier pack stay exactly as they are.
//!
//! `docs/playable-countries.md` explains how to add another country.
use super::*;

mod fold;
mod gaps;
mod kit;
pub use gaps::roster_gaps;
pub(in crate::strategy) use kit::*;

mod canada;
mod egypt;
mod finland;
mod italy;
mod pakistan;
mod poland;
mod south_korea;
mod turkey;
mod ukraine;

/// Every added country. Append only: a save begun with the first few of them still finds
/// its own pack through [`Content::with_added_powers`].
static KITS: &[&PowerKit] = &[
    &italy::KIT,
    &turkey::KIT,
    &pakistan::KIT,
    &poland::KIT,
    &ukraine::KIT,
    &finland::KIT,
    &south_korea::KIT,
    &canada::KIT,
    &egypt::KIT,
];

pub(in crate::strategy) fn power_kits() -> &'static [&'static PowerKit] {
    KITS
}
pub(in crate::strategy) fn power_kit(code: &str) -> Option<&'static PowerKit> {
    KITS.iter().copied().find(|k| k.code == code)
}
/// Codes of the countries that were added, in order.
pub fn added_powers() -> impl Iterator<Item = &'static str> {
    KITS.iter().map(|k| k.code)
}
/// The country of the base pack whose neutral entries an added country starts from.
pub fn added_template(code: &str) -> Option<&'static str> {
    power_kit(code).map(|k| k.template)
}
pub(in crate::strategy) fn kit_party(party: &str) -> Option<&'static KitParty> {
    let kit = power_kit(party.split(':').next()?)?;
    kit.parties.iter().find(|p| p.profile.party == party)
}
/// The party suspended before the campaign that stands closest to a new one.
pub(in crate::strategy) fn kit_returning_party(
    code: &str,
    taken: &[&str],
    near: (i32, i32),
) -> Option<(&'static str, (i32, i32))> {
    let kit = power_kit(code)?;
    kit.suspended
        .iter()
        .filter(|(name, _)| !taken.contains(name))
        .min_by_key(|(_, at)| (at.0 - near.0).abs() + (at.1 - near.1).abs())
        .copied()
}
/// Opening diplomatic relations that differ from ordinary embassies. The later country
/// knows both sides, so either of the two may list the pair.
pub(in crate::strategy) fn kit_ties(a: &str, b: &str) -> Option<(Ties, &'static str)> {
    let known = |x: &str, y: &str| {
        let list = power_kit(x)?.ties;
        list.iter().find(|t| t.0 == y).map(|t| (t.1, t.2))
    };
    known(a, b).or_else(|| known(b, a))
}
/// The part of the world a country belongs to when it is not one of the smaller states.
pub(in crate::strategy) fn home_region(code: &str) -> &'static str {
    power_kit(code).map_or("", |k| k.home)
}
/// Codes of added powers under the American nuclear umbrella.
pub(in crate::strategy) fn sheltered_powers() -> impl Iterator<Item = &'static str> {
    let kits = KITS.iter().filter(|k| k.nuclear.sheltered);
    kits.map(|k| k.code)
}
pub(in crate::strategy) fn kit_provinces() -> impl Iterator<Item = ProvinceProfile> {
    KITS.iter().flat_map(|k| {
        k.provinces.iter().map(|p| ProvinceProfile {
            id: format!("{}.{}", k.code, p.key),
            country: CountryId(k.code.into()),
            name: p.name.into(),
            people: p.people,
            economy: p.economy,
            infrastructure: p.infrastructure,
            restive: p.restive,
            port: p.port,
            at: p.at,
            specialities: p.specialities.to_vec(),
            divisions: p.divisions.iter().map(|d| (*d).into()).collect(),
        })
    })
}
/// The opening briefing of an added country: situation, assets, weak spots, first steps.
pub fn added_brief(code: &str) -> Option<(&'static str, &'static PowerBrief)> {
    power_kit(code).map(|k| (k.code, &k.brief))
}
impl World {
    /// True for a country that plays as a power in this campaign.
    pub(in crate::strategy) fn is_power(&self, code: &str) -> bool {
        self.st().nations.contains_key(&CountryId(code.into()))
    }
}
impl StrategyDefinition {
    /// True for an added country that is a power in this campaign, not a smaller state.
    pub fn is_promoted(&self, code: &str) -> bool {
        power_kit(code).is_some() && self.nation(&CountryId(code.into())).is_some()
    }
}
