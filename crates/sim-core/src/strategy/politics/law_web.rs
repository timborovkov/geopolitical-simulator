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
        "Rights need judges who will enforce them.",
    ),
    needs(
        WatchdogAgency,
        &[LimitedReview, IndependentCourts, ConstitutionalCourt],
        "Investigators need courts that will hear the case.",
    ),
    needs(PrivateEnergy, MARKETS, "Somebody must be allowed to sell."),
    needs(
        IndependentBank,
        MARKETS,
        "Interest rates mean little where the plan sets prices.",
    ),
    needs(
        PensionAccounts,
        &[IndependentBank, FixedAnchor],
        "Savers need money that keeps its value.",
    ),
    needs(
        FamilyLeave,
        &[SocialInsurance, UniversalCare],
        "Paid leave needs a fund to pay it.",
    ),
    needs(
        ElectedCouncils,
        VOTES,
        "Local votes need some kind of ballot.",
    ),
    needs(
        FederalStates,
        VOTES,
        "Regions with their own laws need some kind of ballot.",
    ),
    needs(
        BoardSeats,
        &[LimitedReview, IndependentCourts, ConstitutionalCourt],
        "Staff need courts that will seat them.",
    ),
    rules_out(NationalHealth, &[FlatTax], "One flat rate cannot carry it."),
    rules_out(UniversalCare, &[FlatTax], "One flat rate cannot carry it."),
    rules_out(LandMarket, &[CommandEconomy], "The plan owns the land."),
    rules_out(
        StateLand,
        &[FreeMarket],
        "A free market needs land it can buy.",
    ),
    rules_out(
        Guardianship,
        &[OpenUniversities, ProportionalBallot],
        "Equal places and equal votes leave no room for guardians.",
    ),
    rules_out(
        BulkCollection,
        &[OpenRecords],
        "Someone would ask to see the file.",
    ),
    rules_out(
        SecretPolice,
        &[DataRights, ConstitutionalCourt],
        "Informers do not survive a court order.",
    ),
    rules_out(
        Concessions,
        &[SelfReliance, GreenTransition],
        "Foreign rigs are what that policy rejects.",
    ),
    rules_out(
        CommandEconomy,
        &[IndependentCourts, ConstitutionalCourt],
        "The plan loses its first court case.",
    ),
    needs(
        Serfdom,
        &[GreatEstates],
        "Serfs are bound to estates, and somebody must own those.",
    ),
    needs(
        Serfdom,
        &[SecretPolice, Gendarmerie],
        "Nobody stays on the land without armed men on the road.",
    ),
    needs(
        BondedLabour,
        &[SecretPolice, Gendarmerie, NationalPolice],
        "Somebody has to bring back those who run.",
    ),
    rules_out(
        BondedLabour,
        &[IndependentCourts, ConstitutionalCourt, FreeUnions],
        "The first case would end it.",
    ),
    rules_out(
        Serfdom,
        &[
            IndependentCourts,
            ConstitutionalCourt,
            FreeUnions,
            EqualRights,
        ],
        "The first case would end it.",
    ),
    rules_out(
        NoDeparture,
        &[OpenDoor, IndependentCourts, ConstitutionalCourt],
        "A closed door opens for nobody.",
    ),
    helps(
        WatchdogAgency,
        &[OpenRecords, FreePress],
        "Journalists do half the work.",
    ),
    helps(
        DisciplineInspectors,
        &[OnePartyRule],
        "One party, one card index.",
    ),
    helps(
        LandMarket,
        &[IndependentCourts, ConstitutionalCourt],
        "A deed is worth what a judge says.",
    ),
    helps(
        SecretPolice,
        &[BulkCollection, LoyalCourts],
        "Files and judges on call.",
    ),
    helps(
        HealthFunds,
        &[SocialInsurance],
        "The same contributions pay for both.",
    ),
    helps(
        NationalHealth,
        &[ProgressiveTax],
        "The richer half pays for the wards.",
    ),
    helps(
        StateMonopoly,
        &[StateLevies],
        "The wells and the tax office share a building.",
    ),
    helps(
        NationalChampion,
        &[EnergyIndependence],
        "One company can build to a plan.",
    ),
    helps(
        GreenTransition,
        &[NationalChampion, GrowthMandate],
        "Somebody patient has to pay for the grid.",
    ),
    helps(
        OpenUniversities,
        &[EqualRights, FamilyLeave],
        "Twice as many talented students.",
    ),
    helps(
        CommunityPolicing,
        &[ElectedCouncils, FederalStates],
        "Local police answer to a local vote.",
    ),
    helps(
        LandReform,
        &[ProtectedMarkets],
        "New farmers need a price they can live on.",
    ),
    helps(
        FaithSchools,
        &[TraditionalFamily, Guardianship],
        "School and home teach the same lesson.",
    ),
    helps(
        LoyalCourts,
        &[CentralRule, StatePress],
        "Nobody hears about the verdicts.",
    ),
    helps(
        LaterPension,
        &[IndependentBank],
        "Steady prices make the sums believable.",
    ),
    helps(
        PublicHousing,
        &[ElectedCouncils, SocialMarket],
        "Councils know where the queue is.",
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
            return Err("These laws need each other. No order of steps works.".into());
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
        Settled => "Leave well alone", Thrift => "Live within our means",
        Solidarity => "Nobody left behind", Order => "Order first",
        Liberty => "More room to breathe", Homeland => "Our own people first",
        Green => "Clean up the country",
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
                "Government in a glass house: records, judges and investigators nobody can sack.",
                &[OpenRecords, ConstitutionalCourt, WatchdogAgency, DataRights],
                &[(InfluenceGain, 10), (PublicMood, 1)],
                Some(true),
            ),
            Self::WelfareCompact => (
                "From the maternity ward to the pension, and one bill for all of it.",
                &[UniversalCare, NationalHealth, FamilyLeave, StatePension],
                &[(PublicMood, 3), (Production, 1)],
                None,
            ),
            Self::EnterpriseCharter => (
                "Low barriers, hard money and land anyone can buy.",
                &[FreeMarket, IndependentBank, LandMarket, PrivateEnergy],
                &[(Income, 9), (Research, 2)],
                None,
            ),
            Self::GreenSettlement => (
                "Clean power, built at home, with towns that want it.",
                &[GreenTransition, NationalChampion, ElectedCouncils],
                &[(InfluenceGain, 6), (Production, 2)],
                None,
            ),
            Self::LandAndBread => (
                "Fields for those who work them and a market that pays them.",
                &[LandReform, ProtectedMarkets, SocialInsurance],
                &[(PublicMood, 2), (Income, 3)],
                None,
            ),
            Self::ManagedOpening => (
                "Growth, travel and complaints, in that order and within limits.",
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
                "One will, one file on everybody and no surprises.",
                &[SecretPolice, BulkCollection, LoyalCourts, CentralRule],
                &[(Covert, 8), (Combat, 3)],
                Some(false),
            ),
            Self::FaithAndHearth => (
                "School, home and court speak with one voice.",
                &[FaithSchools, TraditionalFamily, FamilyCare],
                &[(PublicMood, 2), (InfluenceGain, 4)],
                Some(false),
            ),
            Self::FortressEconomy => (
                "Fuel, steel and grain that no blockade can stop.",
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
                return Err("Only an elected system can carry this programme.".into());
            }
            Some(false) if self.regime.competitive() => {
                return Err("No elected government could carry this programme.".into());
            }
            _ => {}
        }
        if self.programmes_done.contains(&programme) {
            return Err("Already completed once. Pass its laws again to restore the bonus.".into());
        }
        if self.programme_left(programme).len() < 2 {
            return Err("The country already lives this way. There is nothing left to win.".into());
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
