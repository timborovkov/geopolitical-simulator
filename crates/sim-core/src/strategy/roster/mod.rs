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

mod abroad;
mod dual;
mod fold;
mod gaps;
mod handover;
mod kit;
mod leaders;
pub use gaps::roster_gaps;
pub(in crate::strategy) use handover::president_elect;
pub(in crate::strategy) use kit::*;
pub use leaders::opening_leader_since;

mod canada;
mod egypt;
mod finland;
mod italy;
mod pakistan;
mod poland;
mod south_korea;
mod turkey;
mod ukraine;
mod weight;
mod world;
pub use weight::within_reach;
pub(in crate::strategy) use weight::{world_quarrels, worth_a_quarrel};
pub(in crate::strategy) use world::{
    WorldPlan, WorldSituation, world_capital, world_peoples, world_power_mix,
};
pub use world::{debt_is_estimated, output_is_estimated};

/// Every country added by hand. Append only: a save begun with the first few of them still
/// finds its own pack through [`Content::with_added_powers`].
static HAND: &[&PowerKit] = &[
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

/// The kits written by hand, then the countries built from the tables.
struct Roster {
    kits: Vec<&'static PowerKit>,
    /// Place of a kit by its code, one slot for every three capital letters.
    place: Vec<u16>,
}
fn slot(code: &str) -> Option<usize> {
    let letters: [u8; 3] = code.as_bytes().try_into().ok()?;
    let digit = |b: u8| b.is_ascii_uppercase().then(|| usize::from(b - b'A'));
    Some((digit(letters[0])? * 26 + digit(letters[1])?) * 26 + digit(letters[2])?)
}
fn roster() -> &'static Roster {
    static ROSTER: std::sync::OnceLock<Roster> = std::sync::OnceLock::new();
    ROSTER.get_or_init(|| {
        let kits: Vec<_> = HAND
            .iter()
            .chain(&world::world_countries(HAND).kits)
            .copied()
            .collect();
        let mut place = vec![u16::MAX; 26 * 26 * 26];
        for (i, k) in kits.iter().enumerate() {
            place[slot(k.code).expect("three capital letters")] = i as u16;
        }
        Roster { kits, place }
    })
}
pub(in crate::strategy) fn power_kits() -> &'static [&'static PowerKit] {
    &roster().kits
}
pub(in crate::strategy) fn power_kit(code: &str) -> Option<&'static PowerKit> {
    let roster = roster();
    let at = roster.place[slot(code)?];
    roster.kits.get(usize::from(at)).copied()
}
/// What the shared national plan needs to know about the countries built from the tables.
pub(in crate::strategy) fn world_plans() -> &'static [WorldPlan] {
    &world::world_countries(HAND).plans
}
/// Codes of the countries that were added by hand, in order.
pub fn added_powers() -> impl Iterator<Item = &'static str> {
    HAND.iter().map(|k| k.code)
}
/// Codes of the countries built from the tables, in order.
pub fn world_powers() -> impl Iterator<Item = &'static str> {
    power_kits()[HAND.len()..].iter().map(|k| k.code)
}
/// True for a country built from the tables. It is a full nation and keeps its entry among
/// the smaller states as the face it shows to others.
pub fn is_world_power(code: &str) -> bool {
    power_kit(code).is_some() && !added_powers().any(|c| c == code)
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
    let kits = power_kits().iter().filter(|k| k.nuclear.sheltered);
    kits.map(|k| k.code)
}
pub(in crate::strategy) fn kit_provinces() -> impl Iterator<Item = ProvinceProfile> {
    power_kits().iter().flat_map(|k| {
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
