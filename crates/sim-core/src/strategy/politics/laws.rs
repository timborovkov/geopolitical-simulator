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
    Statute { ParliamentaryRule => "Parliamentary government", PresidentialRule => "Presidential government", SemiPresidentialRule => "Semi-presidential government", OnePartyRule => "One-party state", RoyalRule => "Royal rule", ClericalRule => "Clerical rule", PersonalRule => "Personal rule", MilitaryRule => "Military rule", NoBallot => "No national ballot", ApprovedLists => "Approved candidates only", OpenBallot => "Open elections", ProportionalBallot => "Proportional elections", StatePress => "State press only", LicensedPress => "Licensed press and permits", FreePress => "Free press and assembly", OpenRecords => "Open government records", CommunityPolicing => "Community policing", NationalPolice => "National police", Gendarmerie => "Militarised police", SecretPolice => "Secret police", VolunteerArmy => "Volunteer army", SelectiveService => "Selective service", NationalService => "National service", PoliticalArmy => "Politically controlled army", FreeMarket => "Free market", SocialMarket => "Social market", GuidedMarket => "State-guided market", CommandEconomy => "Command economy", OpenTrade => "Open trade", ManagedTrade => "Managed trade", ProtectedMarkets => "Protected markets", SelfReliance => "Self-reliance", FlatTax => "One flat rate", ProgressiveTax => "Progressive income tax", ConsumptionTax => "Sales and value taxes", StateLevies => "State rents and levies", UnionsBanned => "Independent unions banned", OfficialUnions => "Official unions only", FreeUnions => "Free unions", BoardSeats => "Workers on the board", FamilyCare => "Family and charity", WorkTested => "Work-tested benefits", SocialInsurance => "Social insurance", UniversalCare => "Universal welfare", BasicSchools => "Basic schooling", FaithSchools => "Religious schooling", NationalSchools => "National curriculum", OpenUniversities => "Universities for all", ClosedBorders => "Closed borders", GuestWorkers => "Guest workers", SkilledEntry => "Skilled entry", OpenDoor => "Open door", ExtractFirst => "Extraction first", EnergyIndependence => "Energy independence", CleanAir => "Clean air and water", GreenTransition => "Green transition", LoyalCourts => "Loyal courts", LimitedReview => "Judges defer to lawmakers", IndependentCourts => "Independent courts", ConstitutionalCourt => "Constitutional court", OutOfPocket => "Pay at the clinic", PrivateCover => "Private insurance", HealthFunds => "Health insurance funds", NationalHealth => "National health service", StateMonopoly => "State energy monopoly", NationalChampion => "National champion", Concessions => "Foreign concessions", PrivateEnergy => "Private energy market", TreasuryBank => "Treasury runs the bank", GrowthMandate => "Jobs and prices", IndependentBank => "Independent central bank", FixedAnchor => "Currency anchor", BulkCollection => "Mass surveillance", WarrantOnly => "Judicial warrants only", DataRights => "Data protection", HandsOffNet => "Hands-off internet", QuietFavours => "Unregulated donations", OpenDonations => "Declared donations", PublicFunding => "Public party funding", WatchdogAgency => "Anti-corruption agency", DisciplineInspectors => "Discipline inspectors", StateLand => "State and collective land", GreatEstates => "Protected estates", LandMarket => "Free land market", LandReform => "Land reform", PublicHousing => "Public housing", Guardianship => "Male guardianship", TraditionalFamily => "Traditional family law", EqualRights => "Equal rights", FamilyLeave => "Equal rights and family leave", CentralRule => "Rule from the capital", AppointedGovernors => "Appointed governors", ElectedCouncils => "Elected local councils", FederalStates => "Federal states", OldAgeAtHome => "Old age at home", StatePension => "State pension at 60", LaterPension => "Retire at 67", PensionAccounts => "Private pension accounts", FreeDeparture => "Free to leave", ExitPermits => "Exit permits", NoDeparture => "Nobody may leave", FreeResidence => "Free choice of home", ResidencePermits => "Residence permits", FixedResidence => "No moving without orders", FreeLabour => "Free labour", PrisonLabour => "Prison and state labour", BondedLabour => "Bonded labour", Serfdom => "Serfdom" }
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
            Self::Rule => "How the government is formed and how it can be removed.",
            Self::Ballot => "Who chooses the government.",
            Self::Speech => "How far people may speak, publish and protest.",
            Self::Policing => "How order is kept.",
            Self::Army => "Who serves in the armed forces and who controls them.",
            Self::Economy => "Who owns businesses and directs the economy.",
            Self::Trade => "How freely goods may cross the border.",
            Self::Taxation => "How the state raises its revenue.",
            Self::Labour => "What workers may demand.",
            Self::Welfare => "How the state supports people in need.",
            Self::Schools => "What schools teach and who can study.",
            Self::Migration => "Who may enter the country to live or work.",
            Self::Environment => "How land and natural resources may be used.",
            Self::Courts => "How far courts can overrule the government.",
            Self::Health => "Who pays for medical treatment.",
            Self::Resources => "Who owns oil, gas and electricity, and who receives the profits.",
            Self::Money => "Who controls interest rates and the currency.",
            Self::Privacy => "What the state and companies may learn about citizens.",
            Self::Integrity => "How gifts and donations to politicians are regulated.",
            Self::Land => "Who may own land and how housing is provided.",
            Self::Family => "What rights the law gives men and women in the family and at work.",
            Self::Regions => "How much power the capital leaves to the regions.",
            Self::Pensions => "When people retire and who pays their pensions.",
            Self::Leaving => "Whether citizens may leave the country.",
            Self::Residence => "Whether people may choose where in the country they live.",
            Self::Bondage => "Whether anyone can be forced to work.",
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
                refuse("An elected government cannot give orders to judges.")
            }
            Self::ConstitutionalCourt if !regime.competitive() => {
                refuse("A court above the government needs an elected system of rule.")
            }
            Self::OpenDonations | Self::PublicFunding if !regime.competitive() => {
                refuse("There are no rival parties here to receive the money.")
            }
            Self::NoDeparture | Self::FixedResidence if regime.competitive() => {
                refuse("An elected government cannot forbid its citizens to move or to leave.")
            }
            Self::BondedLabour | Self::Serfdom if regime.competitive() => {
                refuse("This cannot stand where the workers concerned may vote.")
            }
            Self::DisciplineInspectors if regime.competitive() => refuse(
                "This needs a single ruling party that can discipline its members. Set up an agency.",
            ),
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
        text: "One leader controls the state through personal loyalty and patronage.",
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
        text: "The leadership appoints officials without a national election.",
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
        text: "Seats are shared in proportion to votes, so small parties gain representation.",
        stances: [0, 1, 1, 1, -1, 0, 0, 2],
        effects: &[],
        order: 0,
        legitimacy: 7,
        clout: &[(GroupKind::Civic, 10), (GroupKind::Business, -5)],
    },
    StatuteDefinition {
        law: Statute::StatePress,
        category: LawCategory::Speech,
        text: "All newspapers belong to the state and follow its instructions.",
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
        text: "Newspapers and marches need a permit, which the state can withdraw.",
        stances: [0, -1, 0, -1, 1, 1, 1, -1],
        effects: &[],
        order: 3,
        legitimacy: 0,
        clout: &[(GroupKind::Civic, -10)],
    },
    StatuteDefinition {
        law: Statute::FreePress,
        category: LawCategory::Speech,
        text: "People may publish, protest and criticise the government without permission.",
        stances: [1, 1, 0, 2, 0, -1, 0, 1],
        effects: &[(EffectKind::InfluenceGain, 3)],
        order: 0,
        legitimacy: 2,
        clout: &[(GroupKind::Civic, 5)],
    },
    StatuteDefinition {
        law: Statute::OpenRecords,
        category: LawCategory::Speech,
        text: "Citizens and journalists have a legal right to see government records.",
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
        text: "Local forces work with residents under local supervision.",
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
        text: "Armed units patrol the cities and suppress disorder by force.",
        stances: [1, -1, 0, -1, 2, 0, 0, -2],
        effects: &[(EffectKind::PublicMood, -1), (EffectKind::Income, -3)],
        order: 7,
        legitimacy: -1,
        clout: &[(GroupKind::Security, 10)],
    },
    StatuteDefinition {
        law: Statute::SecretPolice,
        category: LawCategory::Policing,
        text: "Secret officers and informers watch the population for signs of opposition.",
        stances: [-1, -2, -1, -2, 1, 1, -1, -2],
        effects: &[(EffectKind::PublicMood, -3), (EffectKind::Covert, 15)],
        order: 11,
        legitimacy: -3,
        clout: &[(GroupKind::Security, 20), (GroupKind::Civic, -20)],
    },
    StatuteDefinition {
        law: Statute::VolunteerArmy,
        category: LawCategory::Army,
        text: "A smaller professional force, well trained but expensive.",
        stances: [0, 1, 1, 1, 1, 0, 0, 1],
        effects: &[(EffectKind::Combat, 4), (EffectKind::Procurement, -5)],
        order: 0,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::SelectiveService,
        category: LawCategory::Army,
        text: "Young people are drafted by lottery when there are too few volunteers.",
        stances: [0, 0, 0, 0, 1, 0, 1, -1],
        effects: &[(EffectKind::Procurement, 4)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::NationalService,
        category: LawCategory::Army,
        text: "Every young adult serves in the forces for one or two years.",
        stances: [-1, -1, -1, -1, 2, 1, 1, -2],
        effects: &[(EffectKind::Procurement, 12), (EffectKind::PublicMood, -2)],
        order: 2,
        legitimacy: 0,
        clout: &[(GroupKind::Security, 10)],
    },
    StatuteDefinition {
        law: Statute::PoliticalArmy,
        category: LawCategory::Army,
        text: "Political officers supervise commanders to secure their loyalty.",
        stances: [-1, 0, 0, -1, -1, 1, 1, -2],
        effects: &[(EffectKind::Procurement, 8), (EffectKind::Combat, -4)],
        order: 4,
        legitimacy: 0,
        clout: &[(GroupKind::CivilService, 5)],
    },
    StatuteDefinition {
        law: Statute::FreeMarket,
        category: LawCategory::Economy,
        text: "Private owners make the decisions and the state enforces basic rules.",
        stances: [2, -2, 0, 1, 0, -1, 0, -1],
        effects: &[(EffectKind::Income, 10), (EffectKind::PublicMood, -1)],
        order: 0,
        legitimacy: 0,
        clout: &[(GroupKind::Business, 15), (GroupKind::Labour, -5)],
    },
    StatuteDefinition {
        law: Statute::SocialMarket,
        category: LawCategory::Economy,
        text: "Private enterprise operates under rules that protect workers and the poor.",
        stances: [1, 1, 1, 1, 0, 1, 0, 1],
        effects: &[(EffectKind::Income, 4)],
        order: 0,
        legitimacy: 1,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::GuidedMarket,
        category: LawCategory::Economy,
        text: "Ministries choose key industries and steer bank loans towards them.",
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
        text: "State planners set production and prices, which often leads to shortages.",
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
        text: "Low tariffs bring cheap imports but expose home industry to competition.",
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
        text: "Markets are opened through negotiation, one industry at a time.",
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
        text: "Imports are replaced by home production wherever possible.",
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
        text: "Everyone pays the same share of income, whatever they earn.",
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
        text: "Taxes on goods bring steady revenue but weigh more on the poor.",
        stances: [1, -1, -1, 0, 0, 1, 0, -1],
        effects: &[(EffectKind::Income, 9), (EffectKind::PublicMood, -2)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::StateLevies,
        category: LawCategory::Taxation,
        text: "The state lives on oil and mineral income, permits and customs duties.",
        stances: [-1, 0, -1, 0, 1, 1, 0, -1],
        effects: &[(EffectKind::Income, 5), (EffectKind::InfluenceGain, -3)],
        order: 0,
        legitimacy: -2,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::UnionsBanned,
        category: LawCategory::Labour,
        text: "The police break up any attempt to form an independent union.",
        stances: [2, -2, 0, -1, 1, 0, 0, -2],
        effects: &[(EffectKind::Income, 6), (EffectKind::PublicMood, -2)],
        order: 1,
        legitimacy: -1,
        clout: &[(GroupKind::Labour, -35), (GroupKind::Business, 5)],
    },
    StatuteDefinition {
        law: Statute::OfficialUnions,
        category: LawCategory::Labour,
        text: "Only unions approved by the state may represent workers.",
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
        text: "Employees elect members to the boards of large firms.",
        stances: [-2, 2, 0, 1, 0, 0, 0, 1],
        effects: &[(EffectKind::PublicMood, 2), (EffectKind::Income, -5)],
        order: 1,
        legitimacy: 1,
        clout: &[(GroupKind::Labour, 20), (GroupKind::Business, -5)],
    },
    StatuteDefinition {
        law: Statute::FamilyCare,
        category: LawCategory::Welfare,
        text: "Families, neighbours and religious charities provide the only support.",
        stances: [1, -2, -1, -1, 0, -1, 2, -1],
        effects: &[(EffectKind::Income, 8), (EffectKind::PublicMood, -3)],
        order: 0,
        legitimacy: -1,
        clout: &[(GroupKind::Faith, 10)],
    },
    StatuteDefinition {
        law: Statute::WorkTested,
        category: LawCategory::Welfare,
        text: "Support is paid to people who can show that they are looking for work.",
        stances: [1, -1, 0, 0, 0, 0, 0, -1],
        effects: &[(EffectKind::Income, 3), (EffectKind::PublicMood, -1)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::SocialInsurance,
        category: LawCategory::Welfare,
        text: "Contributions from wages pay for pensions, sickness and unemployment.",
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
        text: "Children learn basic skills and most leave school early to work.",
        stances: [0, -1, 0, -2, 0, 0, 1, -1],
        effects: &[(EffectKind::Income, 3), (EffectKind::PublicMood, -1)],
        order: 0,
        legitimacy: 0,
        clout: &[(GroupKind::Professionals, -5)],
    },
    StatuteDefinition {
        law: Statute::FaithSchools,
        category: LawCategory::Schools,
        text: "Religious authorities set the syllabus and run most schools.",
        stances: [-1, -1, 1, -2, 0, -1, 2, -2],
        effects: &[(EffectKind::InfluenceGain, -2)],
        order: 2,
        legitimacy: 0,
        clout: &[(GroupKind::Faith, 15), (GroupKind::Professionals, -5)],
    },
    StatuteDefinition {
        law: Statute::NationalSchools,
        category: LawCategory::Schools,
        text: "All schools follow one syllabus set by the government.",
        stances: [1, 1, 0, 1, 0, 1, 0, 0],
        effects: &[(EffectKind::InfluenceGain, 1)],
        order: 1,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::OpenUniversities,
        category: LawCategory::Schools,
        text: "University places are free for every qualified student.",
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
        text: "Few people may settle, and citizens need permission to leave.",
        stances: [-1, 0, 0, -1, 2, 1, 1, -2],
        effects: &[],
        order: 2,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::GuestWorkers,
        category: LawCategory::Migration,
        text: "Foreign workers may come for a limited time but may not settle.",
        stances: [2, -1, 1, 0, 0, 0, -1, -1],
        effects: &[],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::SkilledEntry,
        category: LawCategory::Migration,
        text: "Applicants are chosen by education, language skills and job offers.",
        stances: [1, 0, 0, 1, 0, 1, 0, 0],
        effects: &[],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::OpenDoor,
        category: LawCategory::Migration,
        text: "Most people who wish to settle may do so, which divides voters.",
        stances: [1, -1, 0, 1, -2, -1, -1, 2],
        effects: &[],
        order: -2,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::ExtractFirst,
        category: LawCategory::Environment,
        text: "Mining, drilling and logging come before environmental protection.",
        stances: [2, 0, -1, -1, 1, 0, 0, -2],
        effects: &[(EffectKind::Income, 7), (EffectKind::PublicMood, -2)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::EnergyIndependence,
        category: LawCategory::Environment,
        text: "Invest in reactors, dams and reserves to depend less on imports.",
        stances: [1, 1, 1, 0, 1, 1, 0, 0],
        effects: &[(EffectKind::Procurement, 2)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::CleanAir,
        category: LawCategory::Environment,
        text: "Factories must reduce pollution or pay fines.",
        stances: [-1, 0, -1, 2, 0, 0, 0, 1],
        effects: &[(EffectKind::PublicMood, 2), (EffectKind::Income, -4)],
        order: 0,
        legitimacy: 0,
        clout: &[],
    },
    StatuteDefinition {
        law: Statute::GreenTransition,
        category: LawCategory::Environment,
        text: "Move from coal to wind power, railways and better insulation.",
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
