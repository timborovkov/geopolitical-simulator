//! Laws about where people may live, whether they may leave, and whether anyone can be
//! made to work.
//!
//! None has a flat effect: what they do follows from the people they bind, in the
//! population system. Openings simplify the arrangements of 2000 to the closest answer.
//! Forced labour is in the game because it existed, and exists. It is never a bargain.
use super::*;

pub(super) const PEOPLE: [StatuteDefinition; 10] = [
    StatuteDefinition {
        law: Statute::FreeDeparture,
        category: LawCategory::Leaving,
        text: "A passport is a right, and so is not coming back.",
        stances: [1, 1, 0, 2, -1, 0, 0, 2],
        effects: &[],
        order: 0,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ExitPermits,
        category: LawCategory::Leaving,
        text: "Leaving needs a stamp, a reason and somebody who stays behind.",
        stances: [-1, -1, 0, -2, 2, 1, 0, -2],
        effects: &[],
        order: 1,
        legitimacy: -1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::NoDeparture,
        category: LawCategory::Leaving,
        text: "The border faces inwards.",
        stances: [-2, -2, -1, -2, 2, 0, -1, -2],
        effects: &[],
        order: 2,
        legitimacy: -4,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::FreeResidence,
        category: LawCategory::Residence,
        text: "People live where they can afford to.",
        stances: [2, 1, 0, 1, 0, -1, 0, 1],
        effects: &[],
        order: 0,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ResidencePermits,
        category: LawCategory::Residence,
        text: "Schools and clinics serve those who are registered there. The others work anyway.",
        stances: [-1, -1, -1, -1, 1, 1, 0, -1],
        effects: &[],
        order: 1,
        legitimacy: -1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::FixedResidence,
        category: LawCategory::Residence,
        text: "A checkpoint stands between every village and the next.",
        stances: [-2, -2, -2, -2, 2, 1, 0, -2],
        effects: &[],
        order: 2,
        legitimacy: -3,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::FreeLabour,
        category: LawCategory::Bondage,
        text: "Nobody works for another except by choice and for pay.",
        stances: [1, 2, 1, 1, -1, 0, 1, 2],
        effects: &[],
        order: 0,
        legitimacy: 2,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::PrisonLabour,
        category: LawCategory::Bondage,
        text: "Prisoners and conscripted villagers fill quotas. Families are seldom told where.",
        stances: [0, -2, -1, -1, 1, 0, -1, -2],
        effects: &[],
        order: 1,
        legitimacy: -3,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::BondedLabour,
        category: LawCategory::Bondage,
        text: "Debts are worked off, and never quite paid.",
        stances: [0, -2, 0, -2, 0, -1, -1, -2],
        effects: &[],
        order: 1,
        legitimacy: -6,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::Serfdom,
        category: LawCategory::Bondage,
        text: "Families belong to the land, and the land belongs to somebody else.",
        stances: [-1, -2, 1, -2, 0, -1, -1, -2],
        effects: &[],
        order: 2,
        legitimacy: -10,
        clout: &[],
    },
];
/// How a country answered the three questions on 1 January 2000.
pub(super) fn people_laws(code: &str) -> [Statute; 3] {
    use Statute::*;
    match code {
        // Passports by application, household registration, re-education through labour.
        "CHN" => [ExitPermits, ResidencePermits, PrisonLabour],
        "PRK" => [NoDeparture, FixedResidence, PrisonLabour],
        // The exit card, and permits to settle in the capital since 1997.
        "CUB" => [ExitPermits, ResidencePermits, FreeLabour],
        // An inquiry of the International Labour Organization found villagers made to
        // work for the army and the state in 1998.
        "MMR" => [ExitPermits, FreeResidence, PrisonLabour],
        _ => [FreeDeparture, FreeResidence, FreeLabour],
    }
}
