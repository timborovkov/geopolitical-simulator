//! The part of the plan every power has in some form. Each country gives it its own
//! name and words and adds something of its own.
use super::*;
use EffectKind as E;
use FocusReward as R;

pub(super) const TRUNK: usize = 12;

/// Local name, words and extra rewards for one shared focus.
#[derive(Clone, Copy, Debug)]
pub struct FocusTrunk {
    pub name: &'static str,
    pub text: &'static str,
    pub more: &'static [FocusReward],
}
pub(super) const fn local(
    name: &'static str,
    text: &'static str,
    more: &'static [FocusReward],
) -> FocusTrunk {
    FocusTrunk { name, text, more }
}
const fn shared(
    id: &'static str,
    limb: FocusLimb,
    icon: &'static str,
    days: u32,
    all: &'static [&'static str],
    gives: &'static [FocusReward],
) -> NationalFocus {
    let mut f = NationalFocus::new(id, limb, "", icon, days, "")
        .all(all)
        .gives(gives);
    f.shared = true;
    f
}
/// The ids are those of the older shared agendas, so earlier campaigns keep their record.
static SHARED: [NationalFocus; TRUNK] = [
    shared(
        "growth_compact",
        FocusLimb::Economy,
        "coins",
        60,
        &[],
        &[R::Gain(E::Income, 10)],
    ),
    shared(
        "energy_security",
        FocusLimb::Economy,
        "lightning",
        120,
        &["growth_compact"],
        &[R::Gain(E::EnergyCapacity, 7)],
    ),
    shared(
        "harvest_guarantee",
        FocusLimb::Society,
        "grains",
        110,
        &["social_contract"],
        &[R::Gain(E::FoodCapacity, 7)],
    ),
    shared(
        "export_offensive",
        FocusLimb::Economy,
        "package",
        150,
        &["growth_compact"],
        &[R::Gain(E::Income, 12)],
    ),
    shared(
        "open_government",
        FocusLimb::State,
        "megaphone",
        45,
        &[],
        &[R::Gain(E::Influence, 10), R::Gain(E::Approval, 3)],
    ),
    shared(
        "civil_service",
        FocusLimb::State,
        "graduation",
        120,
        &["open_government"],
        &[R::Gain(E::Administration, 6), R::Gain(E::InfluenceGain, 15)],
    ),
    shared(
        "social_contract",
        FocusLimb::Society,
        "users",
        75,
        &[],
        &[R::Gain(E::PublicMood, 2)],
    ),
    shared(
        "foreign_service",
        FocusLimb::World,
        "briefcase",
        60,
        &[],
        &[R::Gain(E::EnvoySlots, 1)],
    ),
    shared(
        "summit_circuit",
        FocusLimb::World,
        "handshake",
        110,
        &["foreign_service"],
        &[R::World(4), R::Gain(E::InfluenceGain, 20)],
    ),
    shared(
        "listening_posts",
        FocusLimb::Arms,
        "ear",
        130,
        &["force_review"],
        &[
            R::Service(ServiceBranch::Signals, 8),
            R::Gain(E::Influence, 20),
        ],
    ),
    shared(
        "force_review",
        FocusLimb::Arms,
        "shield",
        60,
        &[],
        &[R::Gain(E::Readiness, 10), R::Gain(E::Procurement, 5)],
    ),
    shared(
        "joint_command",
        FocusLimb::Arms,
        "target",
        150,
        &["force_review"],
        &[
            R::Doctrine(Doctrine::Manoeuvre),
            R::Gain(E::Combat, 12),
            R::Gain(E::InfluenceGain, 20),
        ],
    ),
];
pub(super) fn localised(words: &[FocusTrunk; TRUNK]) -> Vec<NationalFocus> {
    SHARED
        .iter()
        .zip(words)
        .map(|(f, w)| NationalFocus {
            name: w.name,
            text: w.text,
            more: w.more,
            ..*f
        })
        .collect()
}
