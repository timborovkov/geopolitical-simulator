//! How laws hang together: what one needs, rules out or strengthens, the way to a
//! law that is out of reach today, national programmes and the mood of the times.
use super::*;

political_enum!(TieKind {
    Needs => "Needs", RulesOut => "Rules out", Strengthens => "Strengthens",
});
/// One authored link between a law and others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tie {
    pub law: Statute,
    pub kind: TieKind,
    /// For `Needs`, any one of these is enough.
    pub others: &'static [Statute],
    pub why: &'static str,
}
const fn needs(law: Statute, others: &'static [Statute], why: &'static str) -> Tie {
    Tie {
        law,
        kind: TieKind::Needs,
        others,
        why,
    }
}
const fn rules_out(law: Statute, others: &'static [Statute], why: &'static str) -> Tie {
    Tie {
        law,
        kind: TieKind::RulesOut,
        others,
        why,
    }
}
const fn helps(law: Statute, others: &'static [Statute], why: &'static str) -> Tie {
    Tie {
        law,
        kind: TieKind::Strengthens,
        others,
        why,
    }
}
use Statute::*;
const INDEPENDENT: &[Statute] = &[IndependentCourts, ConstitutionalCourt];
const MARKETS: &[Statute] = &[FreeMarket, SocialMarket, GuidedMarket];
const VOTES: &[Statute] = &[ApprovedLists, OpenBallot, ProportionalBallot];
/// Every link. Each rule holds in all fifteen openings.
pub static TIES: &[Tie] = &[
    needs(
        DataRights,
        INDEPENDENT,
        "Data rights need independent courts to enforce them.",
    ),
    needs(
        WatchdogAgency,
        &[LimitedReview, IndependentCourts, ConstitutionalCourt],
        "Investigators need courts that will hear their cases.",
    ),
    needs(
        PrivateEnergy,
        MARKETS,
        "A private energy market needs a market economy.",
    ),
    needs(
        IndependentBank,
        MARKETS,
        "An independent bank has no role where the state plans prices.",
    ),
    needs(
        PensionAccounts,
        &[IndependentBank, FixedAnchor],
        "Private savings need a currency that keeps its value.",
    ),
    needs(
        FamilyLeave,
        &[SocialInsurance, UniversalCare],
        "Paid leave needs a social insurance fund to pay for it.",
    ),
    needs(
        ElectedCouncils,
        VOTES,
        "Local councils need some kind of election.",
    ),
    needs(
        FederalStates,
        VOTES,
        "Federal states need some kind of election.",
    ),
    needs(
        BoardSeats,
        &[LimitedReview, IndependentCourts, ConstitutionalCourt],
        "Workers need courts that will enforce their board seats.",
    ),
    rules_out(
        NationalHealth,
        &[FlatTax],
        "A flat tax cannot raise enough to pay for it.",
    ),
    rules_out(
        UniversalCare,
        &[FlatTax],
        "A flat tax cannot raise enough to pay for it.",
    ),
    rules_out(
        LandMarket,
        &[CommandEconomy],
        "A command economy keeps the land in state hands.",
    ),
    rules_out(
        StateLand,
        &[FreeMarket],
        "A free market needs land that can be bought and sold.",
    ),
    rules_out(
        Guardianship,
        &[OpenUniversities, ProportionalBallot],
        "It conflicts with equal access to education and equal votes.",
    ),
    rules_out(
        BulkCollection,
        &[OpenRecords],
        "Open records would reveal the surveillance.",
    ),
    rules_out(
        SecretPolice,
        &[DataRights, ConstitutionalCourt],
        "The courts would forbid secret informers.",
    ),
    rules_out(
        Concessions,
        &[SelfReliance, GreenTransition],
        "That policy rules out foreign drilling.",
    ),
    rules_out(
        CommandEconomy,
        &[IndependentCourts, ConstitutionalCourt],
        "Independent courts would overturn planning orders.",
    ),
    needs(
        Serfdom,
        &[GreatEstates],
        "Serfs are bound to estates, and somebody must own those.",
    ),
    needs(
        Serfdom,
        &[SecretPolice, Gendarmerie],
        "Serfs are kept on the estates by force, which needs armed police.",
    ),
    needs(
        BondedLabour,
        &[SecretPolice, Gendarmerie, NationalPolice],
        "Police have to return workers who leave.",
    ),
    rules_out(
        BondedLabour,
        &[IndependentCourts, ConstitutionalCourt, FreeUnions],
        "Such courts and rights would forbid it.",
    ),
    rules_out(
        Serfdom,
        &[
            IndependentCourts,
            ConstitutionalCourt,
            FreeUnions,
            EqualRights,
        ],
        "Such courts and rights would forbid it.",
    ),
    rules_out(
        NoDeparture,
        &[OpenDoor, IndependentCourts, ConstitutionalCourt],
        "Citizens who may not leave cannot also have open borders or a court to appeal to.",
    ),
    helps(
        WatchdogAgency,
        &[OpenRecords, FreePress],
        "Journalists and open records uncover cases for the agency.",
    ),
    helps(
        DisciplineInspectors,
        &[OnePartyRule],
        "A single party can discipline all of its officials.",
    ),
    helps(
        LandMarket,
        &[IndependentCourts, ConstitutionalCourt],
        "Independent courts protect property and contracts.",
    ),
    helps(
        SecretPolice,
        &[BulkCollection, LoyalCourts],
        "Surveillance and loyal judges make its work easier.",
    ),
    helps(
        HealthFunds,
        &[SocialInsurance],
        "The same contributions can pay for both.",
    ),
    helps(
        NationalHealth,
        &[ProgressiveTax],
        "Higher taxes on the rich help to pay for hospitals.",
    ),
    helps(
        StateMonopoly,
        &[StateLevies],
        "Energy income goes straight to the treasury.",
    ),
    helps(
        NationalChampion,
        &[EnergyIndependence],
        "One strong company can carry out the national energy plan.",
    ),
    helps(
        GreenTransition,
        &[NationalChampion, GrowthMandate],
        "Long-term investors help to pay for the new power grid.",
    ),
    helps(
        OpenUniversities,
        &[EqualRights, FamilyLeave],
        "More women go to university.",
    ),
    helps(
        CommunityPolicing,
        &[ElectedCouncils, FederalStates],
        "Elected local councils supervise the police.",
    ),
    helps(
        LandReform,
        &[ProtectedMarkets],
        "Tariffs keep prices high enough for new farmers.",
    ),
    helps(
        FaithSchools,
        &[TraditionalFamily, Guardianship],
        "Family law and religious schools support each other.",
    ),
    helps(
        LoyalCourts,
        &[CentralRule, StatePress],
        "Newspapers and local bodies do not question the verdicts.",
    ),
    helps(
        LaterPension,
        &[IndependentBank],
        "Stable prices make pension costs easier to predict.",
    ),
    helps(
        PublicHousing,
        &[ElectedCouncils, SocialMarket],
        "Councils and social rules help to provide the homes.",
    ),
];
impl Statute {
    /// Links written for this law, and links from other laws to it.
    pub fn ties(self) -> impl Iterator<Item = &'static Tie> {
        TIES.iter()
            .filter(move |t| t.law == self || t.others.contains(&self))
    }
    fn needs(self) -> impl Iterator<Item = &'static Tie> {
        TIES.iter()
            .filter(move |t| t.law == self && t.kind == TieKind::Needs)
    }
}
/// "Independent courts or Constitutional court"
pub fn any_of(laws: &[Statute]) -> String {
    let names: Vec<_> = laws.iter().map(|l| l.label()).collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => names.concat(),
    }
}
impl Polity {
    pub fn has(&self, law: Statute) -> bool {
        self.law(law.category()) == law
    }
    /// Whether the laws in force leave room for this one, and what is in the way.
    pub fn law_open(&self, law: Statute) -> Result<(), String> {
        law.suits(&self.regime)?;
        for t in law.needs() {
            if !t.others.iter().any(|o| self.has(*o)) {
                return Err(format!("Needs {} first. {}", any_of(t.others), t.why));
            }
        }
        match self.barriers(law).next() {
            Some((other, why)) => Err(format!("{} stands in the way. {why}", other.label())),
            None => Ok(()),
        }
    }
    /// Laws in force that cannot live beside this one.
    pub fn barriers(&self, law: Statute) -> impl Iterator<Item = (Statute, &'static str)> {
        TIES.iter()
            .filter(|t| t.kind == TieKind::RulesOut)
            .flat_map(move |t| {
                t.others.iter().filter_map(move |o| {
                    let other = if t.law == law {
                        *o
                    } else if *o == law {
                        t.law
                    } else {
                        return None;
                    };
                    (self.has(other) && other.category() != law.category())
                        .then_some((other, t.why))
                })
            })
    }
    /// Laws in force that make this one work better.
    pub fn helpers(&self, law: Statute) -> impl Iterator<Item = Statute> {
        TIES.iter()
            .filter(move |t| t.law == law && t.kind == TieKind::Strengthens)
            .flat_map(|t| t.others.iter().copied())
            .filter(|o| self.has(*o))
    }
    /// A law whose foundation has been repealed under it.
    pub fn undermined(&self, law: Statute) -> Option<&'static Tie> {
        law.needs().find(|t| !t.others.iter().any(|o| self.has(*o)))
    }
}
/// Changes needed before a law can be proposed, in order, with the law itself last.
pub type ReformPath = Vec<Statute>;
impl World {
    /// The shortest sensible way to a law, or why there is none under this system of rule.
    pub fn reform_path(&self, id: &CountryId, goal: Statute) -> Result<ReformPath, String> {
        let mut p = self.polity(id).clone();
        let mut path = vec![];
        self.walk(id, &mut p, goal, &mut path, 0)?;
        Ok(path)
    }
    fn walk(
        &self,
        id: &CountryId,
        p: &mut Polity,
        goal: Statute,
        path: &mut ReformPath,
        depth: u8,
    ) -> Result<(), String> {
        goal.suits(&p.regime)?;
        if depth > 5 {
            return Err(
                "These laws depend on each other, so they cannot be passed one by one.".into(),
            );
        }
        let easiest = |options: Vec<Statute>, p: &Polity| {
            options
                .into_iter()
                .filter(|o| o.suits(&p.regime).is_ok() && o.category() != LawCategory::Rule)
                .max_by_key(|o| {
                    (
                        p.law_open(*o).is_ok(),
                        self.law_odds(id, *o).advance,
                        std::cmp::Reverse(*o),
                    )
                })
        };
        loop {
            let Some(other) = p.barriers(goal).next().map(|(other, _)| other) else {
                break;
            };
            let options = other
                .category()
                .laws()
                .map(|d| d.law)
                .filter(|o| *o != other && !clashes(*o, goal))
                .collect();
            let next = easiest(options, p).ok_or_else(|| {
                format!(
                    "{} stands in the way and has no alternative here.",
                    other.label()
                )
            })?;
            self.walk(id, p, next, path, depth + 1)?;
        }
        for t in goal.needs() {
            if t.others.iter().any(|o| p.has(*o)) {
                continue;
            }
            let next = easiest(t.others.to_vec(), p).ok_or_else(|| {
                format!(
                    "Needs {}, which this system of rule forbids.",
                    any_of(t.others)
                )
            })?;
            self.walk(id, p, next, path, depth + 1)?;
        }
        p.laws.insert(goal.category(), goal);
        path.push(goal);
        Ok(())
    }
}
/// Two laws that can never be in force together.
pub fn clashes(a: Statute, b: Statute) -> bool {
    TIES.iter().any(|t| {
        t.kind == TieKind::RulesOut
            && (t.law == a && t.others.contains(&b) || t.law == b && t.others.contains(&a))
    })
}

// ---- The mood of the times -----------------------------------------------------

political_enum!(
    /// What ordinary people worry about most in these years.
    PublicTemper {
        Settled => "No single concern", Thrift => "Debt and waste",
        Solidarity => "Prices and public services", Order => "Crime and disorder",
        Liberty => "Freedom and privacy", Homeland => "National interests",
        Green => "Clean air and water",
    }
);
/// Shortest time one climate lasts.
pub const CLIMATE_DAYS: u32 = 720;
impl PublicTemper {
    pub fn text(self) -> &'static str {
        match self {
            Self::Settled => "No big cause. Undecided groups judge each law on its merits.",
            Self::Thrift => "Debts and waste worry people. Cheaper laws win over the undecided.",
            Self::Solidarity => {
                "Prices and queues worry people. Generous laws win over the undecided."
            }
            Self::Order => "Crime and disorder worry people. Firm laws win over the undecided.",
            Self::Liberty => {
                "Officials and informers worry people. Freer laws win over the undecided."
            }
            Self::Homeland => {
                "The outside world worries people. Protective laws win over the undecided."
            }
            Self::Green => "Smog and floods worry people. Cleaner laws win over the undecided.",
        }
    }
    /// How this climate colours a law for groups without a firm view: −1, 0 or 1.
    pub fn pull(self, law: Statute) -> i32 {
        let (likes, hates): (&[Statute], &[Statute]) = match self {
            Self::Settled => (&[], &[]),
            Self::Thrift => (
                &[
                    FreeMarket,
                    FlatTax,
                    WorkTested,
                    PrivateCover,
                    LaterPension,
                    PensionAccounts,
                    IndependentBank,
                    PrivateEnergy,
                    LandMarket,
                    WatchdogAgency,
                    DisciplineInspectors,
                    VolunteerArmy,
                ],
                &[
                    UniversalCare,
                    NationalHealth,
                    StatePension,
                    PublicHousing,
                    OpenUniversities,
                    FamilyLeave,
                    QuietFavours,
                    TreasuryBank,
                ],
            ),
            Self::Solidarity => (
                &[
                    UniversalCare,
                    SocialInsurance,
                    NationalHealth,
                    HealthFunds,
                    StatePension,
                    PublicHousing,
                    LandReform,
                    ProgressiveTax,
                    FamilyLeave,
                    FreeUnions,
                    OpenUniversities,
                    GrowthMandate,
                ],
                &[
                    FlatTax,
                    OutOfPocket,
                    LaterPension,
                    PensionAccounts,
                    FamilyCare,
                    FreeMarket,
                    OldAgeAtHome,
                ],
            ),
            Self::Order => (
                &[
                    NationalPolice,
                    Gendarmerie,
                    LicensedPress,
                    NationalService,
                    BulkCollection,
                    CentralRule,
                    AppointedGovernors,
                    TraditionalFamily,
                ],
                &[
                    HandsOffNet,
                    DataRights,
                    OpenDoor,
                    CommunityPolicing,
                    OpenRecords,
                ],
            ),
            Self::Liberty => (
                &[
                    FreePress,
                    OpenRecords,
                    CommunityPolicing,
                    DataRights,
                    HandsOffNet,
                    IndependentCourts,
                    ConstitutionalCourt,
                    EqualRights,
                    ElectedCouncils,
                    FederalStates,
                    ApprovedLists,
                    ProportionalBallot,
                ],
                &[
                    StatePress,
                    SecretPolice,
                    BulkCollection,
                    Guardianship,
                    CentralRule,
                    NoBallot,
                    LoyalCourts,
                ],
            ),
            Self::Homeland => (
                &[
                    ProtectedMarkets,
                    SelfReliance,
                    ClosedBorders,
                    SkilledEntry,
                    StateMonopoly,
                    NationalChampion,
                    SelectiveService,
                    EnergyIndependence,
                ],
                &[
                    OpenTrade,
                    OpenDoor,
                    Concessions,
                    GuestWorkers,
                    PrivateEnergy,
                ],
            ),
            Self::Green => (
                &[
                    CleanAir,
                    GreenTransition,
                    NationalChampion,
                    EnergyIndependence,
                    ElectedCouncils,
                ],
                &[ExtractFirst, Concessions, GreatEstates],
            ),
        };
        i32::from(likes.contains(&law)) - i32::from(hates.contains(&law))
    }
}
/// Groups that follow the mood of the times where they hold no firm view.
pub fn swings(group: GroupKind) -> bool {
    use GroupKind::*;
    matches!(group, Labour | Farmers | Professionals | Faith | Civic)
}
impl World {
    /// The national mood turns every few years, so that no set of laws stays right for ever.
    pub(super) fn turn_climate(&mut self, id: &CountryId) {
        let day = self.day.units();
        let p = self.polity(id);
        let age = day - p.climate_since.units();
        // About three to six years each.
        if age < CLIMATE_DAYS || self.roll(&format!("climate:{}", id.0), 100) >= 4 {
            return;
        }
        let c = &self.countries[id];
        let poor = c.approval < 50;
        let old = p.climate;
        let weights: Vec<(PublicTemper, i32)> = PublicTemper::ALL
            .iter()
            .filter(|k| **k != old)
            .map(|k| {
                let v = match k {
                    PublicTemper::Settled => 6 + (p.legitimacy - 55).max(0) / 3,
                    PublicTemper::Thrift => {
                        10 + if c.arrears.0 > 0 { 15 } else { 0 }
                            + if p.has(UniversalCare) || p.has(NationalHealth) {
                                6
                            } else {
                                0
                            }
                    }
                    PublicTemper::Solidarity => {
                        10 + if poor { 10 } else { 0 } + if p.has(FreeMarket) { 6 } else { 0 }
                    }
                    PublicTemper::Order => 6 + p.unrest / 3,
                    PublicTemper::Liberty => 7 + p.order().max(0) / 3,
                    PublicTemper::Homeland => 8 + self.nation(id).exhaustion / 4,
                    PublicTemper::Green => 6 + if p.has(ExtractFirst) { 5 } else { 0 },
                };
                (*k, v)
            })
            .collect();
        let total: i32 = weights.iter().map(|(_, v)| v).sum();
        let mut pick = self.roll(&format!("climate:turn:{}", id.0), total.max(1));
        let next = weights
            .iter()
            .find(|(_, v)| {
                pick -= v;
                pick < 0
            })
            .map_or(PublicTemper::Settled, |(k, _)| *k);
        let today = self.day;
        let p = self.polity_mut(id);
        p.climate = next;
        p.climate_since = today;
        self.record_politics(
            id,
            true,
            format!("The national mood turns: “{}”.", next.label()),
        );
    }
}

// ---- National programmes ---------------------------------------------------------

political_enum!(
    /// A named set of laws that belong together.
    LawProgramme {
        OpenState => "Open State", WelfareCompact => "Welfare Compact",
        EnterpriseCharter => "Enterprise Charter", GreenSettlement => "Green Settlement",
        LandAndBread => "Land and Bread", ManagedOpening => "Managed Opening",
        IronState => "Iron State", FaithAndHearth => "Faith and Hearth",
        FortressEconomy => "Fortress Economy",
    }
);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgrammeDefinition {
    pub text: &'static str,
    pub laws: &'static [Statute],
    /// Lasting while every law of the set stays in force.
    pub bonus: &'static [(EffectKind, i32)],
    /// Some programmes make sense only with, or only without, open elections.
    pub elected: Option<bool>,
}
impl LawProgramme {
    pub fn definition(self) -> ProgrammeDefinition {
        use EffectKind::*;
        let (text, laws, bonus, elected): (_, &'static [_], &'static [_], _) = match self {
            Self::OpenState => (
                "Open records, strong courts and an independent agency make officials accountable.",
                &[OpenRecords, ConstitutionalCourt, WatchdogAgency, DataRights],
                &[(InfluenceGain, 10), (PublicMood, 1)],
                Some(true),
            ),
            Self::WelfareCompact => (
                "Public support covers people from birth to old age, at a high cost.",
                &[UniversalCare, NationalHealth, FamilyLeave, StatePension],
                &[(PublicMood, 3), (Production, 1)],
                None,
            ),
            Self::EnterpriseCharter => (
                "Free markets, a stable currency and private land attract investment.",
                &[FreeMarket, IndependentBank, LandMarket, PrivateEnergy],
                &[(Income, 9), (Research, 2)],
                None,
            ),
            Self::GreenSettlement => (
                "Clean power is developed at home with the support of local councils.",
                &[GreenTransition, NationalChampion, ElectedCouncils],
                &[(InfluenceGain, 6), (Production, 2)],
                None,
            ),
            Self::LandAndBread => (
                "Land is shared among farmers, who receive stable prices and social insurance.",
                &[LandReform, ProtectedMarkets, SocialInsurance],
                &[(PublicMood, 2), (Income, 3)],
                None,
            ),
            Self::ManagedOpening => (
                "The economy opens to trade and travel while political control remains.",
                &[
                    ApprovedLists,
                    GuidedMarket,
                    DisciplineInspectors,
                    SkilledEntry,
                ],
                &[(Income, 7), (EnvoyEffect, 5)],
                Some(false),
            ),
            Self::IronState => (
                "Central rule, surveillance and loyal courts suppress opposition.",
                &[SecretPolice, BulkCollection, LoyalCourts, CentralRule],
                &[(Covert, 8), (Combat, 3)],
                Some(false),
            ),
            Self::FaithAndHearth => (
                "Religious values guide schools, family law and social care.",
                &[FaithSchools, TraditionalFamily, FamilyCare],
                &[(PublicMood, 2), (InfluenceGain, 4)],
                Some(false),
            ),
            Self::FortressEconomy => (
                "The country produces its own fuel, steel and grain to withstand a blockade.",
                &[SelfReliance, StateMonopoly, EnergyIndependence],
                &[(Procurement, 8), (Production, 2)],
                None,
            ),
        };
        ProgrammeDefinition {
            text,
            laws,
            bonus,
            elected,
        }
    }
}
impl Polity {
    /// Laws of a programme still to pass.
    pub fn programme_left(&self, programme: LawProgramme) -> Vec<Statute> {
        programme
            .definition()
            .laws
            .iter()
            .copied()
            .filter(|l| !self.has(*l))
            .collect()
    }
    /// A completed programme whose laws are all still standing and obeyed.
    pub fn programme_active(&self, programme: LawProgramme) -> bool {
        self.programmes_done.contains(&programme)
            && programme
                .definition()
                .laws
                .iter()
                .all(|l| self.has(*l) && self.enforced(l.category()) >= 40)
    }
    pub(super) fn programme_open(&self, programme: LawProgramme) -> Result<(), String> {
        let d = programme.definition();
        match d.elected {
            Some(true) if !self.regime.competitive() => {
                return Err("Only an elected system can carry out this programme.".into());
            }
            Some(false) if self.regime.competitive() => {
                return Err("No elected government could carry out this programme.".into());
            }
            _ => {}
        }
        if self.programmes_done.contains(&programme) {
            return Err("Already completed once. Pass its laws again to restore the bonus.".into());
        }
        if self.programme_left(programme).len() < 2 {
            return Err("These laws are already in force, so there is no bonus to gain.".into());
        }
        if let Some(l) = d.laws.iter().find(|l| l.suits(&self.regime).is_err()) {
            return Err(l.suits(&self.regime).expect_err("unsuitable"));
        }
        Ok(())
    }
}
impl World {
    /// Close a programme whose last law has just taken hold.
    pub(super) fn review_programme(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        let Some(programme) = p.programme else { return };
        let laws = programme.definition().laws;
        if !laws
            .iter()
            .all(|l| p.has(*l) && p.enforced(l.category()) >= 40)
        {
            return;
        }
        let p = self.polity_mut(id);
        p.programme = None;
        p.programmes_done.push(programme);
        p.programmes_done.sort_unstable();
        self.group_remember(id, MemoryTopic::Legitimacy, 6, 720, "A programme delivered");
        self.refresh_effects(content, id);
        self.record_politics(
            id,
            true,
            format!("Programme completed: {}.", programme.label()),
        );
        let place = super::super::views::name(content, id);
        self.world_politics(
            id,
            &format!("{place} completes its “{}” reforms.", programme.label()),
        );
    }
}
