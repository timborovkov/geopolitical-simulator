//! The statute book: the categories of law with authored stances and effects.
use super::laws_modern::MODERN;
use super::laws_people::PEOPLE;
use super::*;

political_enum!(
    /// One question every country has answered somehow.
    LawCategory { Rule => "System of rule", Ballot => "Elections", Speech => "Press and assembly", Policing => "Policing", Army => "Army", Economy => "Economic system", Trade => "Trade policy", Taxation => "Taxation", Labour => "Work and unions", Welfare => "Welfare", Schools => "Education", Migration => "Migration", Environment => "Energy and environment", Courts => "Courts", Health => "Health care", Resources => "Oil, gas and power", Money => "Central bank", Privacy => "Privacy and surveillance", Integrity => "Money in politics", Land => "Land and housing", Family => "Family and women's rights", Regions => "Local autonomy", Pensions => "Pensions and retirement", Leaving => "Leaving the country", Residence => "Moving within the country", Bondage => "Forced labour" }
);
political_enum!(
    /// A law on the books or on the table.
    Statute { ParliamentaryRule => "Parliamentary government", PresidentialRule => "Presidential government", SemiPresidentialRule => "Semi-presidential government", OnePartyRule => "One-party state", RoyalRule => "Royal rule", ClericalRule => "Clerical rule", PersonalRule => "Personal rule", MilitaryRule => "Military rule", NoBallot => "No national ballot", ApprovedLists => "Approved candidates only", OpenBallot => "Open elections", ProportionalBallot => "Proportional elections", StatePress => "State press only", LicensedPress => "Licensed press and permits", FreePress => "Free press and assembly", OpenRecords => "Open government records", CommunityPolicing => "Community policing", NationalPolice => "National police", Gendarmerie => "Militarised police", SecretPolice => "Secret police", VolunteerArmy => "Volunteer army", SelectiveService => "Selective service", NationalService => "National service", PoliticalArmy => "Politically controlled army", FreeMarket => "Free market", SocialMarket => "Social market", GuidedMarket => "State-guided market", CommandEconomy => "Command economy", OpenTrade => "Open trade", ManagedTrade => "Managed trade", ProtectedMarkets => "Protected markets", SelfReliance => "Self-reliance", FlatTax => "One flat rate", ProgressiveTax => "Progressive income tax", ConsumptionTax => "Sales and value taxes", StateLevies => "State rents and levies", UnionsBanned => "Independent unions banned", OfficialUnions => "Official unions only", FreeUnions => "Free unions", BoardSeats => "Workers on the board", FamilyCare => "Family and charity", WorkTested => "Work-tested benefits", SocialInsurance => "Social insurance", UniversalCare => "Universal welfare", BasicSchools => "Basic schooling", FaithSchools => "Religious schooling", NationalSchools => "National curriculum", OpenUniversities => "Universities for all", ClosedBorders => "Closed borders", GuestWorkers => "Guest workers", SkilledEntry => "Skilled entry", OpenDoor => "Open door", ExtractFirst => "Extraction first", EnergyIndependence => "Energy independence", CleanAir => "Clean air and water", GreenTransition => "Green transition", LoyalCourts => "Loyal courts", LimitedReview => "Judges defer to lawmakers", IndependentCourts => "Independent courts", ConstitutionalCourt => "Constitutional court", OutOfPocket => "Pay at the clinic", PrivateCover => "Private insurance", HealthFunds => "Health insurance funds", NationalHealth => "National health service", StateMonopoly => "State energy monopoly", NationalChampion => "National champion", Concessions => "Foreign concessions", PrivateEnergy => "Private energy market", TreasuryBank => "Treasury runs the bank", GrowthMandate => "Jobs and prices", IndependentBank => "Independent central bank", FixedAnchor => "Currency anchor", BulkCollection => "Mass surveillance", WarrantOnly => "A judge's warrant", DataRights => "Data protection", HandsOffNet => "Hands-off internet", QuietFavours => "No questions asked", OpenDonations => "Declared donations", PublicFunding => "Public party funding", WatchdogAgency => "Anti-corruption agency", DisciplineInspectors => "Discipline inspectors", StateLand => "State and collective land", GreatEstates => "Protected estates", LandMarket => "Free land market", LandReform => "Land reform", PublicHousing => "Public housing", Guardianship => "Male guardianship", TraditionalFamily => "Traditional family law", EqualRights => "Equal rights", FamilyLeave => "Equal rights and family leave", CentralRule => "Rule from the capital", AppointedGovernors => "Appointed governors", ElectedCouncils => "Elected local councils", FederalStates => "Federal states", OldAgeAtHome => "Old age at home", StatePension => "State pension at 60", LaterPension => "Retire at 67", PensionAccounts => "Private pension accounts", FreeDeparture => "Free to leave", ExitPermits => "Exit permits", NoDeparture => "Nobody may leave", FreeResidence => "Free choice of home", ResidencePermits => "Residence permits", FixedResidence => "No moving without orders", FreeLabour => "Free labour", PrisonLabour => "Prison and state labour", BondedLabour => "Bonded labour", Serfdom => "Serfdom" }
);
/// Authored definition of one law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatuteDefinition {
    pub law: Statute,
    pub category: LawCategory,
    pub text: &'static str,
    /// Like or dislike from −2 to 2, in `GroupKind::ALL` order.
    pub stances: [i32; 8],
    pub effects: &'static [(EffectKind, i32)],
    /// How firmly the state holds the street.
    pub order: i32,
    /// Direct contribution to legitimacy.
    pub legitimacy: i32,
    /// Percent change in the clout of a group.
    pub clout: &'static [(GroupKind, i32)],
}
impl LawCategory {
    pub fn text(self) -> &'static str {
        match self {
            Self::Rule => "Who holds power and how they lose it.",
            Self::Ballot => "Who chooses the government.",
            Self::Speech => "What may be said, printed and marched for.",
            Self::Policing => "How order is kept.",
            Self::Army => "Who serves and whom they answer to.",
            Self::Economy => "Who owns and who decides.",
            Self::Trade => "How open the borders are to goods.",
            Self::Taxation => "Who pays for the state.",
            Self::Labour => "What workers may demand.",
            Self::Welfare => "Who catches those who fall.",
            Self::Schools => "What the next generation learns.",
            Self::Migration => "Who may come and stay.",
            Self::Environment => "What the land is for.",
            Self::Courts => "Who tells the government it broke the law.",
            Self::Health => "Who pays when somebody falls ill.",
            Self::Resources => "Who owns the wells, the grid and the profits.",
            Self::Money => "Who can print money, and when.",
            Self::Privacy => "What the state and companies may know about you.",
            Self::Integrity => "What a favour costs and who has to declare it.",
            Self::Land => "Who owns the ground and who can afford a home on it.",
            Self::Family => "What the law expects of husbands, wives and employers.",
            Self::Regions => "How much the capital lets others decide.",
            Self::Pensions => "When people may stop working, and who pays then.",
            Self::Leaving => "Whether citizens may go.",
            Self::Residence => "Whether people choose where they live.",
            Self::Bondage => "Whether anyone can be made to work.",
        }
    }
    pub fn laws(self) -> impl Iterator<Item = &'static StatuteDefinition> {
        STATUTES.iter().filter(move |d| d.category == self)
    }
}
impl Statute {
    pub fn definition(self) -> &'static StatuteDefinition {
        &STATUTES[self as usize]
    }
    pub fn category(self) -> LawCategory {
        self.definition().category
    }
    pub fn stance(self, group: GroupKind) -> i32 {
        self.definition().stances[group as usize]
    }
    /// The system of rule a constitutional law stands for.
    pub fn regime(self) -> Option<Regime> {
        Some(match self {
            Self::ParliamentaryRule => Regime::Parliamentary,
            Self::PresidentialRule => Regime::Presidential,
            Self::SemiPresidentialRule => Regime::SemiPresidential,
            Self::OnePartyRule => Regime::SingleParty,
            Self::RoyalRule => Regime::AbsoluteMonarchy,
            Self::ClericalRule => Regime::Theocracy,
            Self::PersonalRule => Regime::Personalist,
            Self::MilitaryRule => Regime::Military,
            _ => return None,
        })
    }
    pub fn of_regime(regime: &Regime) -> Self {
        match regime {
            Regime::Parliamentary => Self::ParliamentaryRule,
            Regime::Presidential => Self::PresidentialRule,
            Regime::SemiPresidential => Self::SemiPresidentialRule,
            Regime::SingleParty => Self::OnePartyRule,
            Regime::AbsoluteMonarchy => Self::RoyalRule,
            Regime::Theocracy => Self::ClericalRule,
            Regime::Personalist => Self::PersonalRule,
            Regime::Military => Self::MilitaryRule,
        }
    }
    /// Laws an open society adopts only under a determined government.
    pub fn repressive(self) -> bool {
        matches!(
            self,
            Self::UnionsBanned
                | Self::OfficialUnions
                | Self::StatePress
                | Self::SecretPolice
                | Self::PoliticalArmy
                | Self::ApprovedLists
                | Self::ClosedBorders
                | Self::CommandEconomy
                | Self::Guardianship
                | Self::BulkCollection
                | Self::ExitPermits
                | Self::NoDeparture
                | Self::ResidencePermits
                | Self::FixedResidence
                | Self::PrisonLabour
                | Self::BondedLabour
                | Self::Serfdom
        )
    }
    /// Whether people under this system would march for the law. Where voters choose
    /// the government, nobody campaigns for less freedom until the state is failing.
    pub(super) fn has_a_public(self, regime: &Regime, legitimacy: i32) -> bool {
        // Nobody marches to be locked in or put to work.
        if self.binds_people() {
            return false;
        }
        !regime.competitive()
            || !self.repressive()
                && (legitimacy < 45
                    || !matches!(
                        self,
                        Self::LicensedPress | Self::CentralRule | Self::AppointedGovernors
                    ))
    }
    /// Laws that take away where people live, whether they go or for whom they work.
    pub fn binds_people(self) -> bool {
        matches!(
            self,
            Self::ExitPermits
                | Self::NoDeparture
                | Self::ResidencePermits
                | Self::FixedResidence
                | Self::PrisonLabour
                | Self::BondedLabour
                | Self::Serfdom
        )
    }
    /// Whether the law can exist under a system of rule, and what to do if not.
    pub fn suits(self, regime: &Regime) -> Result<(), String> {
        let refuse = |text: &str| Err(text.to_string());
        match self {
            Self::OpenBallot | Self::ProportionalBallot if !regime.competitive() => {
                refuse("Open elections need an elected system of rule. Change that first.")
            }
            Self::NoBallot if regime.competitive() => refuse(
                "An elected government cannot abolish elections. Change the system of rule first.",
            ),
            Self::PoliticalArmy if regime.competitive() => {
                refuse("An elected government cannot put commissars in the army.")
            }
            Self::LoyalCourts if regime.competitive() => {
                refuse("An elected government cannot appoint the verdicts.")
            }
            Self::ConstitutionalCourt if !regime.competitive() => {
                refuse("A court above the government needs an elected system of rule.")
            }
            Self::OpenDonations | Self::PublicFunding if !regime.competitive() => {
                refuse("There are no rival parties here to pay for.")
            }
            Self::NoDeparture | Self::FixedResidence if regime.competitive() => {
                refuse("An elected government cannot lock its voters in.")
            }
            Self::BondedLabour | Self::Serfdom if regime.competitive() => {
                refuse("People who can vote cannot be owned or bound.")
            }
            Self::DisciplineInspectors if regime.competitive() => {
                refuse("No leadership here can investigate everybody else. Set up an agency.")
            }
            _ => Ok(()),
        }
    }
    /// The nearest law a new system of rule can live with.
    pub(super) fn conformed(self, regime: &Regime) -> Self {
        if self.suits(regime).is_ok() {
            return self;
        }
        match self {
            Self::LoyalCourts => Self::LimitedReview,
            Self::NoDeparture => Self::ExitPermits,
            Self::FixedResidence => Self::ResidencePermits,
            Self::BondedLabour | Self::Serfdom => Self::FreeLabour,
            Self::ConstitutionalCourt => Self::LoyalCourts,
            Self::OpenDonations | Self::PublicFunding | Self::DisciplineInspectors => {
                Self::QuietFavours
            }
            other => other,
        }
    }
}
/// Every law, in `Statute::ALL` order.
pub static STATUTES: [StatuteDefinition; FOUNDING.len() + MODERN.len() + PEOPLE.len()] = {
    let mut all = [FOUNDING[0]; FOUNDING.len() + MODERN.len() + PEOPLE.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = if i < FOUNDING.len() {
            FOUNDING[i]
        } else if i < FOUNDING.len() + MODERN.len() {
            MODERN[i - FOUNDING.len()]
        } else {
            PEOPLE[i - FOUNDING.len() - MODERN.len()]
        };
        i += 1;
    }
    all
};
const FOUNDING: [StatuteDefinition; 56] = [
    StatuteDefinition {
        law: Statute::ParliamentaryRule,
        category: LawCategory::Rule,
        text: "The cabinet answers to an elected chamber, which can bring it down.",
        stances: [0, 1, 0, 2, -1, 1, 0, 2],
        effects: &[],
        order: 0,
        legitimacy: 4,
        clout: &[(GroupKind::Civic, 10), (GroupKind::Security, -5)],
    },
    StatuteDefinition {
        law: Statute::PresidentialRule,
        category: LawCategory::Rule,
        text: "An elected president governs alongside a separate legislature.",
        stances: [1, 1, 0, 1, 0, 0, 0, 1],
        effects: &[],
        order: 0,
        legitimacy: 4,
        clout: &[(GroupKind::Business, 5)],
    },
    StatuteDefinition {
        law: Statute::SemiPresidentialRule,
        category: LawCategory::Rule,
        text: "An elected president shares power with a prime minister.",
        stances: [1, 1, 0, 1, 0, 1, 0, 1],
        effects: &[],
        order: 0,
        legitimacy: 4,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::OnePartyRule,
        category: LawCategory::Rule,
        text: "A single party appoints the state, the courts and the press.",
        stances: [-1, 1, 0, -1, 0, 2, -1, -2],
        effects: &[],
        order: 4,
        legitimacy: 0,
        clout: &[(GroupKind::CivilService, 25), (GroupKind::Civic, -30)],
    },
    StatuteDefinition {
        law: Statute::RoyalRule,
        category: LawCategory::Rule,
        text: "The crown governs through its household and a consultative council.",
        stances: [0, -1, 1, -1, 1, 0, 2, -2],
        effects: &[],
        order: 3,
        legitimacy: 2,
        clout: &[(GroupKind::Faith, 15), (GroupKind::Civic, -30)],
    },
    StatuteDefinition {
        law: Statute::ClericalRule,
        category: LawCategory::Rule,
        text: "Religious authorities hold the final word on law and office.",
        stances: [-1, -1, 1, -2, 0, 0, 2, -2],
        effects: &[],
        order: 3,
        legitimacy: 1,
        clout: &[(GroupKind::Faith, 35), (GroupKind::Civic, -25)],
    },
    StatuteDefinition {
        law: Statute::PersonalRule,
        category: LawCategory::Rule,
        text: "Power runs through one leader and those who owe him everything.",
        stances: [0, -1, 0, -2, 1, 0, 0, -2],
        effects: &[],
        order: 4,
        legitimacy: -2,
        clout: &[(GroupKind::Security, 20), (GroupKind::Civic, -35)],
    },
    StatuteDefinition {
        law: Statute::MilitaryRule,
        category: LawCategory::Rule,
        text: "A council of officers governs by order.",
        stances: [0, -2, 0, -2, 2, 0, 0, -2],
        effects: &[],
        order: 5,
        legitimacy: -3,
        clout: &[(GroupKind::Security, 35), (GroupKind::Civic, -35)],
    },
    StatuteDefinition {
        law: Statute::NoBallot,
        category: LawCategory::Ballot,
        text: "Offices are filled from above. Nobody has to count anything.",
        stances: [0, -1, 0, -1, 1, 1, 0, -2],
        effects: &[],
        order: 3,
        legitimacy: -4,
        clout: &[(GroupKind::Civic, -10)],
    },
    StatuteDefinition {
        law: Statute::ApprovedLists,
        category: LawCategory::Ballot,
        text: "People vote, but someone else decides who may stand.",
        stances: [0, 0, 0, -1, 1, 1, 1, -1],
        effects: &[],
        order: 2,
        legitimacy: -1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::OpenBallot,
        category: LawCategory::Ballot,
        text: "Any party may stand and the winner takes office.",
        stances: [1, 1, 1, 1, 0, 0, 0, 1],
        effects: &[],
        order: 0,
        legitimacy: 5,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ProportionalBallot,
        category: LawCategory::Ballot,
        text: "Seats follow votes, so smaller voices reach the chamber.",
        stances: [0, 1, 1, 1, -1, 0, 0, 2],
        effects: &[],
        order: 0,
        legitimacy: 7,
        clout: &[(GroupKind::Civic, 10), (GroupKind::Business, -5)],
    },
    StatuteDefinition {
        law: Statute::StatePress,
        category: LawCategory::Speech,
        text: "Newspapers print what the ministry sends them.",
        stances: [-1, -1, 0, -2, 1, 1, 0, -2],
        effects: &[
            (EffectKind::InfluenceGain, -4),
            (EffectKind::PublicMood, -1),
        ],
        order: 6,
        legitimacy: -2,
        clout: &[(GroupKind::Civic, -25), (GroupKind::Professionals, -10)],
    },
    StatuteDefinition {
        law: Statute::LicensedPress,
        category: LawCategory::Speech,
        text: "Papers and marches both need a permit, and permits can lapse.",
        stances: [0, -1, 0, -1, 1, 1, 1, -1],
        effects: &[],
        order: 3,
        legitimacy: 0,
        clout: &[(GroupKind::Civic, -10)],
    },
    StatuteDefinition {
        law: Statute::FreePress,
        category: LawCategory::Speech,
        text: "People may publish, march and complain without asking.",
        stances: [1, 1, 0, 2, 0, -1, 0, 1],
        effects: &[(EffectKind::InfluenceGain, 3)],
        order: 0,
        legitimacy: 2,
        clout: &[(GroupKind::Civic, 5)],
    },
    StatuteDefinition {
        law: Statute::OpenRecords,
        category: LawCategory::Speech,
        text: "Anyone can ask to see the file, including the embarrassing one.",
        stances: [0, 1, 1, 1, -1, -2, -1, 2],
        effects: &[
            (EffectKind::InfluenceGain, 5),
            (EffectKind::PublicMood, 1),
            (EffectKind::Covert, -5),
        ],
        order: -2,
        legitimacy: 3,
        clout: &[(GroupKind::Civic, 15)],
    },
    StatuteDefinition {
        law: Statute::CommunityPolicing,
        category: LawCategory::Policing,
        text: "Local forces, local oversight, few surprises.",
        stances: [0, 1, 1, 1, -1, 0, 1, 2],
        effects: &[(EffectKind::PublicMood, 1)],
        order: 1,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::NationalPolice,
        category: LawCategory::Policing,
        text: "One professional force under the interior ministry.",
        stances: [1, 0, 1, 0, 1, 1, 1, 0],
        effects: &[],
        order: 4,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::Gendarmerie,
        category: LawCategory::Policing,
        text: "Armoured vehicles on street corners settle most arguments.",
        stances: [1, -1, 0, -1, 2, 0, 0, -2],
        effects: &[(EffectKind::PublicMood, -1), (EffectKind::Income, -3)],
        order: 7,
        legitimacy: -1,
        clout: &[(GroupKind::Security, 10)],
    },
    StatuteDefinition {
        law: Statute::SecretPolice,
        category: LawCategory::Policing,
        text: "Informers in every office and a file on every neighbour.",
        stances: [-1, -2, -1, -2, 1, 1, -1, -2],
        effects: &[(EffectKind::PublicMood, -3), (EffectKind::Covert, 15)],
        order: 11,
        legitimacy: -3,
        clout: &[(GroupKind::Security, 20), (GroupKind::Civic, -20)],
    },
    StatuteDefinition {
        law: Statute::VolunteerArmy,
        category: LawCategory::Army,
        text: "Well trained, well paid and expensive.",
        stances: [0, 1, 1, 1, 1, 0, 0, 1],
        effects: &[(EffectKind::Combat, 4), (EffectKind::Procurement, -5)],
        order: 0,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::SelectiveService,
        category: LawCategory::Army,
        text: "A lottery fills whatever the recruiting office cannot.",
        stances: [0, 0, 0, 0, 1, 0, 1, -1],
        effects: &[(EffectKind::Procurement, 4)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::NationalService,
        category: LawCategory::Army,
        text: "Every young adult gives the state a year or two.",
        stances: [-1, -1, -1, -1, 2, 1, 1, -2],
        effects: &[(EffectKind::Procurement, 12), (EffectKind::PublicMood, -2)],
        order: 2,
        legitimacy: 0,
        clout: &[(GroupKind::Security, 10)],
    },
    StatuteDefinition {
        law: Statute::PoliticalArmy,
        category: LawCategory::Army,
        text: "Commissars check that officers fight for the right people.",
        stances: [-1, 0, 0, -1, -1, 1, 1, -2],
        effects: &[(EffectKind::Procurement, 8), (EffectKind::Combat, -4)],
        order: 4,
        legitimacy: 0,
        clout: &[(GroupKind::CivilService, 5)],
    },
    StatuteDefinition {
        law: Statute::FreeMarket,
        category: LawCategory::Economy,
        text: "Private owners decide, and the state referees.",
        stances: [2, -2, 0, 1, 0, -1, 0, -1],
        effects: &[(EffectKind::Income, 10), (EffectKind::PublicMood, -1)],
        order: 0,
        legitimacy: 0,
        clout: &[(GroupKind::Business, 15), (GroupKind::Labour, -5)],
    },
    StatuteDefinition {
        law: Statute::SocialMarket,
        category: LawCategory::Economy,
        text: "Private enterprise within rules that share the gains.",
        stances: [1, 1, 1, 1, 0, 1, 0, 1],
        effects: &[(EffectKind::Income, 4)],
        order: 0,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::GuidedMarket,
        category: LawCategory::Economy,
        text: "Ministries pick champions and banks take the hint.",
        stances: [1, 0, 0, -1, 1, 2, 0, -1],
        effects: &[
            (EffectKind::Income, 7),
            (EffectKind::PublicMood, -1),
            (EffectKind::InfluenceGain, 2),
        ],
        order: 1,
        legitimacy: 0,
        clout: &[(GroupKind::CivilService, 10)],
    },
    StatuteDefinition {
        law: Statute::CommandEconomy,
        category: LawCategory::Economy,
        text: "The plan sets output, prices and disappointment.",
        stances: [-2, 1, -1, -1, 1, 2, 0, -1],
        effects: &[
            (EffectKind::Income, -8),
            (EffectKind::Procurement, 8),
            (EffectKind::PublicMood, 1),
        ],
        order: 2,
        legitimacy: 0,
        clout: &[(GroupKind::Business, -40), (GroupKind::CivilService, 20)],
    },
    StatuteDefinition {
        law: Statute::OpenTrade,
        category: LawCategory::Trade,
        text: "Low tariffs, full containers and some empty factories.",
        stances: [2, -1, -1, 1, 0, 0, 0, 0],
        effects: &[
            (EffectKind::Income, 8),
            (EffectKind::EnvoyEffect, 5),
            (EffectKind::PublicMood, -1),
        ],
        order: 0,
        legitimacy: 0,
        clout: &[(GroupKind::Business, 5)],
    },
    StatuteDefinition {
        law: Statute::ManagedTrade,
        category: LawCategory::Trade,
        text: "Openness by negotiation, one industry at a time.",
        stances: [0, 1, 1, 0, 0, 1, 0, 0],
        effects: &[(EffectKind::Income, 3)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ProtectedMarkets,
        category: LawCategory::Trade,
        text: "Tariffs shelter farms and factories from cheaper rivals.",
        stances: [-1, 1, 2, -1, 0, 1, 1, 0],
        effects: &[(EffectKind::Income, -3), (EffectKind::PublicMood, 1)],
        order: 0,
        legitimacy: 0,
        clout: &[(GroupKind::Farmers, 10)],
    },
    StatuteDefinition {
        law: Statute::SelfReliance,
        category: LawCategory::Trade,
        text: "If it cannot be made at home, it is not needed.",
        stances: [-2, 0, 1, -2, 1, 1, 1, -1],
        effects: &[
            (EffectKind::Income, -9),
            (EffectKind::EnvoyEffect, -10),
            (EffectKind::Covert, 5),
        ],
        order: 1,
        legitimacy: 0,
        clout: &[(GroupKind::Business, -10)],
    },
    StatuteDefinition {
        law: Statute::FlatTax,
        category: LawCategory::Taxation,
        text: "Everyone pays the same share. Accountants look for new work.",
        stances: [2, -2, 1, 0, 0, 0, 0, -1],
        effects: &[(EffectKind::Income, 4), (EffectKind::PublicMood, -1)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ProgressiveTax,
        category: LawCategory::Taxation,
        text: "Higher earners pay a higher share.",
        stances: [-2, 2, 1, 0, 0, 1, 0, 1],
        effects: &[(EffectKind::PublicMood, 1), (EffectKind::Income, 1)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ConsumptionTax,
        category: LawCategory::Taxation,
        text: "Reliable revenue, collected one shopping basket at a time.",
        stances: [1, -1, -1, 0, 0, 1, 0, -1],
        effects: &[(EffectKind::Income, 9), (EffectKind::PublicMood, -2)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::StateLevies,
        category: LawCategory::Taxation,
        text: "Oil wells, permits and customs posts pay the bills.",
        stances: [-1, 0, -1, 0, 1, 1, 0, -1],
        effects: &[(EffectKind::Income, 5), (EffectKind::InfluenceGain, -3)],
        order: 0,
        legitimacy: -2,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::UnionsBanned,
        category: LawCategory::Labour,
        text: "Organising at work is a police matter.",
        stances: [2, -2, 0, -1, 1, 0, 0, -2],
        effects: &[(EffectKind::Income, 6), (EffectKind::PublicMood, -2)],
        order: 1,
        legitimacy: -1,
        clout: &[(GroupKind::Labour, -35), (GroupKind::Business, 5)],
    },
    StatuteDefinition {
        law: Statute::OfficialUnions,
        category: LawCategory::Labour,
        text: "The union exists, and it agrees with management.",
        stances: [0, -1, 0, -1, 0, 2, 0, -1],
        effects: &[(EffectKind::Income, 3), (EffectKind::PublicMood, -1)],
        order: 2,
        legitimacy: 0,
        clout: &[(GroupKind::Labour, -15)],
    },
    StatuteDefinition {
        law: Statute::FreeUnions,
        category: LawCategory::Labour,
        text: "Workers may organise, bargain and strike.",
        stances: [-1, 2, 0, 1, -1, 0, 0, 2],
        effects: &[(EffectKind::PublicMood, 1)],
        order: -1,
        legitimacy: 1,
        clout: &[(GroupKind::Labour, 10)],
    },
    StatuteDefinition {
        law: Statute::BoardSeats,
        category: LawCategory::Labour,
        text: "Large firms share their boardrooms with their staff.",
        stances: [-2, 2, 0, 1, 0, 0, 0, 1],
        effects: &[(EffectKind::PublicMood, 2), (EffectKind::Income, -5)],
        order: 1,
        legitimacy: 1,
        clout: &[(GroupKind::Labour, 20), (GroupKind::Business, -5)],
    },
    StatuteDefinition {
        law: Statute::FamilyCare,
        category: LawCategory::Welfare,
        text: "Help comes from relatives, neighbours and prayer.",
        stances: [1, -2, -1, -1, 0, -1, 2, -1],
        effects: &[(EffectKind::Income, 8), (EffectKind::PublicMood, -3)],
        order: 0,
        legitimacy: -1,
        clout: &[(GroupKind::Faith, 10)],
    },
    StatuteDefinition {
        law: Statute::WorkTested,
        category: LawCategory::Welfare,
        text: "Support for those who can show they looked for a job.",
        stances: [1, -1, 0, 0, 0, 0, 0, -1],
        effects: &[(EffectKind::Income, 3), (EffectKind::PublicMood, -1)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::SocialInsurance,
        category: LawCategory::Welfare,
        text: "Contributions in, pensions and care out.",
        stances: [0, 1, 1, 2, 0, 1, 0, 1],
        effects: &[(EffectKind::PublicMood, 1), (EffectKind::Income, -3)],
        order: 0,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::UniversalCare,
        category: LawCategory::Welfare,
        text: "Health, housing and income support as a right.",
        stances: [-2, 2, 1, 0, 0, 1, 0, 2],
        effects: &[(EffectKind::PublicMood, 4), (EffectKind::Income, -13)],
        order: 0,
        legitimacy: 2,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::BasicSchools,
        category: LawCategory::Schools,
        text: "Reading, arithmetic and an early start at work.",
        stances: [0, -1, 0, -2, 0, 0, 1, -1],
        effects: &[(EffectKind::Income, 3), (EffectKind::PublicMood, -1)],
        order: 0,
        legitimacy: 0,
        clout: &[(GroupKind::Professionals, -5)],
    },
    StatuteDefinition {
        law: Statute::FaithSchools,
        category: LawCategory::Schools,
        text: "Clergy set the syllabus and most of the exams.",
        stances: [-1, -1, 1, -2, 0, -1, 2, -2],
        effects: &[(EffectKind::InfluenceGain, -2)],
        order: 2,
        legitimacy: 0,
        clout: &[(GroupKind::Faith, 15), (GroupKind::Professionals, -5)],
    },
    StatuteDefinition {
        law: Statute::NationalSchools,
        category: LawCategory::Schools,
        text: "The same textbooks from the capital to the border.",
        stances: [1, 1, 0, 1, 0, 1, 0, 0],
        effects: &[(EffectKind::InfluenceGain, 1)],
        order: 1,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::OpenUniversities,
        category: LawCategory::Schools,
        text: "Free places, crowded lecture halls and lively corridors.",
        stances: [0, 1, 0, 2, 0, 0, -1, 2],
        effects: &[
            (EffectKind::Income, -6),
            (EffectKind::InfluenceGain, 6),
            (EffectKind::PublicMood, 1),
        ],
        order: -1,
        legitimacy: 1,
        clout: &[(GroupKind::Professionals, 15), (GroupKind::Civic, 10)],
    },
    StatuteDefinition {
        law: Statute::ClosedBorders,
        category: LawCategory::Migration,
        text: "Few arrive, and leaving takes paperwork.",
        stances: [-1, 0, 0, -1, 2, 1, 1, -2],
        effects: &[],
        order: 2,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::GuestWorkers,
        category: LawCategory::Migration,
        text: "Welcome to work, less welcome to stay.",
        stances: [2, -1, 1, 0, 0, 0, -1, -1],
        effects: &[],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::SkilledEntry,
        category: LawCategory::Migration,
        text: "Points for degrees, languages and a job offer.",
        stances: [1, 0, 0, 1, 0, 1, 0, 0],
        effects: &[],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::OpenDoor,
        category: LawCategory::Migration,
        text: "Newcomers build lives, businesses and election issues.",
        stances: [1, -1, 0, 1, -2, -1, -1, 2],
        effects: &[],
        order: -2,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ExtractFirst,
        category: LawCategory::Environment,
        text: "Dig, drill and fell now, and tidy up later.",
        stances: [2, 0, -1, -1, 1, 0, 0, -2],
        effects: &[(EffectKind::Income, 7), (EffectKind::PublicMood, -2)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::EnergyIndependence,
        category: LawCategory::Environment,
        text: "Reactors, dams and strategic stocks before cheap imports.",
        stances: [1, 1, 1, 0, 1, 1, 0, 0],
        effects: &[(EffectKind::Procurement, 2)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::CleanAir,
        category: LawCategory::Environment,
        text: "Factories clean up or pay up.",
        stances: [-1, 0, -1, 2, 0, 0, 0, 1],
        effects: &[(EffectKind::PublicMood, 2), (EffectKind::Income, -4)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::GreenTransition,
        category: LawCategory::Environment,
        text: "Wind, rail and insulation, whatever the coal lobby says.",
        stances: [-2, -1, 1, 1, 0, 0, 0, 2],
        effects: &[
            (EffectKind::PublicMood, 1),
            (EffectKind::InfluenceGain, 5),
            (EffectKind::Income, -8),
        ],
        order: 0,
        legitimacy: 1,
        clout: &[(GroupKind::Civic, 5)],
    },
];
