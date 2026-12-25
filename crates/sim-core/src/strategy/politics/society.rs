//! The people behind the politics: ten social groups and two shared identities, how
//! they live, what they expect, and which interest groups they stand behind.
//!
//! Shares, living standards and tastes of the fifteen powers are authored, rounded game
//! values for 1 January 2000. They are not census figures. Believers and minorities cut
//! across the ten groups; they describe a common concern with the law, never how any
//! community "is".
use super::agitators::alike;
use super::engine::law_key;
use super::views::{lower, total};
use super::*;

political_enum!(
    /// Who people are, by how they earn their living.
    SocialGroup {
        Workers => "Industrial workers", Farmers => "Farmers and rural poor",
        Clerks => "Office workers", Professionals => "Professionals",
        Owners => "Business owners", StateEmployees => "State employees",
        Students => "Students", Pensioners => "Pensioners",
        Veterans => "Soldiers and veterans", Precarious => "Unemployed and informal workers",
        Believers => "Religious communities", Minorities => "Minority communities",
    }
);
political_enum!(
    /// What a season of protest is about. Causes rise, peak, fade and rest for years.
    Cause {
        Wages => "Fair wages", Prices => "The cost of living", Land => "Land and farm prices",
        Care => "Health and pensions", Schooling => "Schools and universities",
        Freedoms => "Civil freedoms", CleanHands => "Honest government", Faith => "Faith in public life",
        Nation => "National independence", Order => "Law and order", Peace => "Peace",
        Nature => "Clean air and water", Belonging => "Language and equal rights",
        Enterprise => "Freedom to do business",
    }
);
political_enum!(DemandAnswer { Grant => "Pay", Promise => "Promise", Refuse => "Refuse" });

/// The ten groups that divide the population; the remaining two cut across them.
pub const STRATA: usize = 10;
/// Shares are stored in thousandths of the adult population.
pub const WHOLE: i32 = 1000;
const MAX_CURRENTS: usize = 2;
pub const GROUP_DEMAND_DAYS: u32 = 180;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Society {
    /// In `SocialGroup::ALL` order. The first ten shares add up to 1000.
    pub strata: Vec<Stratum>,
    /// Causes of the day, oldest first.
    pub currents: Vec<Current>,
    /// Causes that have had their season, and when a new generation may take them up.
    pub rested: BTreeMap<Cause, CampaignDay>,
    /// One challenger per interest group, in `GroupKind::ALL` order.
    pub rivals: Vec<Rival>,
    pub demand: Option<GroupDemand>,
    pub next_demand: CampaignDay,
    pub agitators: Vec<Agitator>,
    pub lives: Vec<MovementLife>,
    /// Weight the opening society gave each interest group.
    pub base: Vec<i32>,
    /// The system of rule the agitators last lived under.
    pub regime: Regime,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stratum {
    pub kind: SocialGroup,
    pub share: i32,
    /// Standard of living from 0 to 100.
    pub living: i32,
    /// The standard its members think they are owed.
    pub expects: i32,
    /// Percent who back the government whatever happens, and percent ready to act against it.
    pub loyal: i32,
    pub radical: i32,
}
/// A cause sweeping the country for a few years.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Current {
    pub cause: Cause,
    pub since: CampaignDay,
    pub until: CampaignDay,
    pub peak: i32,
}
/// Somebody inside an interest group who wants the leader's chair.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rival {
    pub name: String,
    pub quality: GroupTrait,
    /// At 100 the challenger takes over.
    pub strength: i32,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DemandKind {
    Law(Statute),
    Seat,
    Funds,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GroupDemand {
    pub group: GroupKind,
    pub kind: DemandKind,
    pub since: CampaignDay,
    pub deadline: CampaignDay,
    pub promised: bool,
}

pub(in crate::strategy) struct SocialOpening {
    country: &'static str,
    /// Percent of adults in each of the ten groups.
    shares: [i32; STRATA],
    /// Percent who are practising believers, and percent in minority communities.
    shared: [i32; 2],
    /// Everyday standard of living of an industrial worker, 0 to 100.
    living: i32,
}
pub(in crate::strategy) const fn social(
    country: &'static str,
    shares: [i32; STRATA],
    shared: [i32; 2],
    living: i32,
) -> SocialOpening {
    SocialOpening {
        country,
        shares,
        shared,
        living,
    }
}
/// Authored and rounded. Order: workers, farmers, clerks, professionals, owners, state
/// employees, students, pensioners, soldiers and veterans, unemployed and informal.
static OPENINGS: [SocialOpening; 15] = [
    social("GBR", [19, 2, 20, 14, 8, 13, 5, 12, 2, 5], [20, 10], 62),
    social("USA", [18, 3, 22, 15, 9, 11, 5, 9, 4, 4], [45, 28], 66),
    social("FRA", [18, 5, 18, 13, 7, 16, 6, 10, 2, 5], [20, 12], 61),
    social("DEU", [22, 3, 19, 13, 7, 12, 5, 13, 1, 5], [25, 10], 63),
    social("RUS", [24, 13, 11, 10, 3, 14, 4, 11, 4, 6], [25, 20], 34),
    social("CHN", [18, 48, 7, 5, 3, 7, 2, 2, 2, 6], [15, 9], 34),
    social("IND", [12, 48, 6, 5, 6, 5, 3, 2, 1, 12], [60, 25], 27),
    social("JPN", [22, 5, 23, 13, 9, 8, 4, 12, 1, 3], [20, 5], 65),
    social("BRA", [20, 18, 12, 8, 6, 8, 4, 7, 1, 16], [50, 20], 42),
    social("ZAF", [18, 14, 11, 7, 5, 10, 4, 5, 2, 24], [50, 25], 38),
    social("SAU", [26, 9, 14, 8, 8, 17, 6, 3, 4, 5], [70, 15], 50),
    social("IRN", [18, 20, 10, 8, 10, 13, 5, 4, 5, 7], [55, 30], 39),
    social("CUB", [22, 14, 9, 12, 1, 22, 5, 9, 4, 2], [20, 15], 35),
    social("PRK", [30, 28, 5, 6, 1, 14, 3, 4, 8, 1], [5, 5], 24),
    social("MMR", [10, 56, 4, 3, 5, 6, 2, 2, 5, 7], [70, 30], 28),
];
pub(in crate::strategy) fn has_society(code: &str) -> bool {
    OPENINGS.iter().any(|o| o.country == code) || power_kit(code).is_some()
}
fn social_opening(id: &CountryId) -> &'static SocialOpening {
    if let Some(kit) = power_kit(&id.0) {
        return &kit.society;
    }
    OPENINGS
        .iter()
        .find(|o| o.country == id.0)
        .unwrap_or(&OPENINGS[0])
}
impl SocialGroup {
    /// Believers and minorities are found in every walk of life.
    pub fn shared(self) -> bool {
        self as usize >= STRATA
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Workers => "Workers in factories, mines, construction and transport.",
            Self::Farmers => "Farm owners, tenants and farm labourers.",
            Self::Clerks => "Employees in shops, banks and offices.",
            Self::Professionals => "Doctors, lawyers, engineers and journalists.",
            Self::Owners => "Owners of businesses, from small shops to large companies.",
            Self::StateEmployees => {
                "Teachers, nurses, inspectors and clerks on the public payroll."
            }
            Self::Students => "Young people at universities and colleges.",
            Self::Pensioners => "Retired people who depend on pensions and usually vote.",
            Self::Veterans => "Serving soldiers, former soldiers and their families.",
            Self::Precarious => {
                "People without secure work: day labourers, informal workers and the unemployed."
            }
            Self::Believers => {
                "People of every faith who practise it. Counted across all ten groups."
            }
            Self::Minorities => {
                "People whose language, origin or faith differs from the majority's. Counted across all ten groups."
            }
        }
    }
    /// How far above or below an industrial worker the group lives.
    fn comfort(self) -> i32 {
        match self {
            Self::Workers | Self::Veterans | Self::Believers => 0,
            Self::Farmers => -8,
            Self::Clerks => 5,
            Self::Professionals => 14,
            Self::Owners => 22,
            Self::StateEmployees => 4,
            Self::Students | Self::Minorities => -4,
            Self::Pensioners => -5,
            Self::Precarious => -16,
        }
    }
    /// Percent of its members inclined to each interest group, in `GroupKind::ALL` order.
    fn leaning(self) -> [i64; 8] {
        match self {
            Self::Workers => [4, 60, 3, 3, 5, 5, 10, 10],
            Self::Farmers => [5, 6, 62, 1, 5, 4, 14, 3],
            Self::Clerks => [14, 22, 2, 22, 5, 14, 8, 13],
            Self::Professionals => [14, 6, 1, 52, 2, 9, 4, 12],
            Self::Owners => [72, 0, 8, 9, 4, 3, 3, 1],
            Self::StateEmployees => [2, 14, 1, 12, 6, 54, 4, 7],
            Self::Students => [3, 6, 1, 28, 2, 3, 6, 51],
            Self::Pensioners => [10, 15, 12, 8, 9, 14, 22, 10],
            Self::Veterans => [4, 3, 3, 2, 74, 8, 5, 1],
            Self::Precarious => [4, 34, 16, 1, 5, 3, 18, 19],
            Self::Believers => [5, 5, 10, 4, 6, 4, 60, 6],
            Self::Minorities => [8, 16, 8, 10, 1, 3, 14, 40],
        }
    }
    /// Feelings about a law that the interest groups do not speak for.
    fn own_taste(self, law: Statute) -> i32 {
        use Statute::*;
        match (self, law) {
            (Self::Pensioners, SocialInsurance | UniversalCare | StatePension | NationalHealth)
            | (Self::Precarious, UniversalCare | PublicHousing | NationalHealth)
            | (Self::Farmers, LandReform)
            | (Self::Students, OpenUniversities | DataRights)
            | (Self::Minorities, OpenDoor | FederalStates) => 1,
            (Self::Pensioners | Self::Precarious, FamilyCare | OutOfPocket)
            | (Self::Pensioners, OldAgeAtHome | LaterPension)
            | (Self::Farmers, GreatEstates | StateLand)
            | (Self::Students, NationalService | BasicSchools)
            | (Self::Minorities, SecretPolice | ClosedBorders)
            | (Self::Precarious, WorkTested | GuestWorkers)
            | (Self::Farmers, CommandEconomy) => -1,
            _ => 0,
        }
    }
    /// Like or dislike of a law, in hundredths of a step.
    pub fn taste(self, law: Statute) -> i32 {
        let shared: i64 = self
            .leaning()
            .iter()
            .zip(GroupKind::ALL)
            .map(|(share, k)| share * i64::from(law.stance(*k)))
            .sum();
        (shared as i32 + 100 * self.own_taste(law)).clamp(-200, 200)
    }
    /// Political weight of one person against an industrial worker's 100.
    fn voice(self) -> i32 {
        match self {
            Self::Workers | Self::Believers | Self::Minorities => 100,
            Self::Farmers => 80,
            Self::Clerks | Self::Pensioners => 110,
            Self::Professionals => 190,
            Self::Owners => 420,
            Self::StateEmployees => 150,
            Self::Students => 90,
            Self::Veterans => 170,
            Self::Precarious => 50,
        }
    }
}
impl Cause {
    /// Laws that would answer the cause, best first.
    pub fn laws(self) -> &'static [Statute] {
        use Statute::*;
        match self {
            Self::Wages => &[BoardSeats, FreeUnions, SocialMarket],
            Self::Prices => &[
                UniversalCare,
                ProgressiveTax,
                PublicHousing,
                NationalHealth,
                ManagedTrade,
            ],
            Self::Land => &[LandReform, ProtectedMarkets, ManagedTrade],
            Self::Care => &[
                UniversalCare,
                NationalHealth,
                HealthFunds,
                StatePension,
                SocialInsurance,
            ],
            Self::Schooling => &[OpenUniversities, NationalSchools],
            Self::Freedoms => &[
                FreePress,
                OpenRecords,
                WarrantOnly,
                DataRights,
                IndependentCourts,
                ProportionalBallot,
                CommunityPolicing,
            ],
            Self::CleanHands => &[
                WatchdogAgency,
                OpenRecords,
                OpenDonations,
                PublicFunding,
                DisciplineInspectors,
                ProportionalBallot,
            ],
            Self::Faith => &[FaithSchools, TraditionalFamily, FamilyCare],
            Self::Nation => &[
                SelfReliance,
                NationalChampion,
                ProtectedMarkets,
                EnergyIndependence,
            ],
            Self::Order => &[NationalPolice, Gendarmerie],
            Self::Peace => &[VolunteerArmy, SelectiveService],
            Self::Nature => &[CleanAir, GreenTransition],
            Self::Belonging => &[
                OpenDoor,
                EqualRights,
                FederalStates,
                ElectedCouncils,
                CommunityPolicing,
                ProportionalBallot,
            ],
            Self::Enterprise => &[
                FreeMarket,
                OpenTrade,
                FlatTax,
                PrivateEnergy,
                LandMarket,
                IndependentBank,
            ],
        }
    }
    /// The groups that feel it first, most concerned first.
    pub fn felt_by(self) -> &'static [SocialGroup] {
        use SocialGroup::*;
        match self {
            Self::Wages => &[Workers, Clerks, Precarious],
            Self::Prices => &[Precarious, Pensioners, Workers],
            Self::Land => &[Farmers, Precarious],
            Self::Care => &[Pensioners, StateEmployees, Precarious],
            Self::Schooling => &[Students, StateEmployees, Clerks],
            Self::Freedoms => &[Students, Professionals, Minorities],
            Self::CleanHands => &[Professionals, Clerks, Owners],
            Self::Faith => &[Believers, Farmers, Pensioners],
            Self::Nation => &[Veterans, Farmers, Workers],
            Self::Order => &[Pensioners, Veterans, Owners],
            Self::Peace => &[Students, Veterans, Believers],
            Self::Nature => &[Students, Professionals, Farmers],
            Self::Belonging => &[Minorities, Students],
            Self::Enterprise => &[Owners, Professionals, Farmers],
        }
    }
    /// The cause a law belongs to, for movements nobody has claimed yet.
    pub fn of_law(law: Statute) -> Option<Self> {
        Self::ALL.iter().copied().find(|c| c.laws().contains(&law))
    }
    /// Whether money can soften it.
    pub fn about_money(self) -> bool {
        matches!(
            self,
            Self::Wages | Self::Prices | Self::Land | Self::Care | Self::Schooling
        )
    }
}
impl Current {
    /// Grows for the first third of its life, then slowly fades.
    pub fn strength(&self, day: CampaignDay) -> i32 {
        let life = (self.until.units() - self.since.units()).max(3) as i32;
        let age = day.units().saturating_sub(self.since.units()) as i32;
        let rise = life / 3;
        if age <= rise {
            self.peak * age / rise
        } else {
            self.peak * (life - age).max(0) / (life - rise)
        }
    }
}
impl Society {
    pub(super) fn opening(
        d: &CountryDefinition,
        day: CampaignDay,
        politics: &nations::Opening,
    ) -> Self {
        let o = social_opening(&d.id);
        let strata: Vec<Stratum> = SocialGroup::ALL
            .iter()
            .enumerate()
            .map(|(i, kind)| {
                let living = (o.living + kind.comfort()).clamp(4, 95);
                Stratum {
                    kind: *kind,
                    share: 10
                        * if i < STRATA {
                            o.shares[i]
                        } else {
                            o.shared[i - STRATA]
                        },
                    living,
                    expects: living + 2,
                    loyal: 14,
                    radical: 10,
                }
            })
            .collect();
        let leaders: Vec<String> = GroupKind::ALL
            .iter()
            .map(|k| engine::new_leader(&d.id, *k, 0, day).name)
            .collect();
        let mut society = Self {
            strata,
            currents: vec![],
            rested: BTreeMap::new(),
            rivals: GroupKind::ALL.iter().fold(vec![], |mut list, k| {
                list.push(new_rival(&d.id, *k, 0, |n, kin| {
                    list.iter().any(|r: &Rival| alike(&r.name, n, kin))
                        || leaders.iter().any(|l| alike(l, n, kin))
                }));
                list
            }),
            demand: None,
            next_demand: CampaignDay::new(day.units() + 150),
            agitators: vec![],
            lives: vec![],
            base: vec![],
            regime: d.regime.clone(),
        };
        let laws: Vec<Statute> = std::iter::once(Statute::of_regime(&d.regime))
            .chain(politics.laws)
            .collect();
        society.base = society.weights(&laws, politics.coalition);
        society
    }
    pub fn stratum(&self, kind: SocialGroup) -> &Stratum {
        &self.strata[kind as usize]
    }
    /// Raw weight each interest group draws from society.
    fn weights(&self, laws: &[Statute], coalition: &[GroupKind]) -> Vec<i32> {
        let mut sums = [0_i64; 8];
        for s in &self.strata {
            let weight = i64::from(self.weight(laws, s.kind)) * i64::from(100 + s.radical / 2);
            for (i, v) in self.backing(s.kind, coalition).iter().enumerate() {
                sums[i] += weight * i64::from(*v);
            }
        }
        sums.iter().map(|v| (v / 1000).max(1) as i32).collect()
    }
    /// Political weight of a whole group under these laws.
    fn weight(&self, laws: &[Statute], kind: SocialGroup) -> i32 {
        let voice = kind.voice() * voice_change(laws, kind).max(20) / 100;
        // Shared identities already count once in the ten groups.
        self.stratum(kind).share * voice / if kind.shared() { 400 } else { 100 }
    }
    /// How a group splits its backing between the interest groups today, in percent.
    pub fn backing(&self, kind: SocialGroup, coalition: &[GroupKind]) -> [i32; 8] {
        let s = self.stratum(kind);
        let mut lean = kind.leaning();
        for (v, k) in lean.iter_mut().zip(GroupKind::ALL) {
            // The loyal follow those in office, the angry those shut out of it.
            *v *= i64::from(
                100 + if coalition.contains(k) {
                    s.loyal
                } else {
                    s.radical
                },
            );
        }
        let split = crate::apportion(100, &lean);
        std::array::from_fn(|i| split[i] as i32)
    }
    /// Percent of political strength, group by group; the ten groups add up to 100.
    pub fn strengths(&self, laws: &[Statute]) -> Vec<i32> {
        let weights: Vec<i64> = SocialGroup::ALL[..STRATA]
            .iter()
            .map(|k| i64::from(self.weight(laws, *k)))
            .collect();
        crate::apportion(100, &weights)
            .into_iter()
            .map(|v| v as i32)
            .collect()
    }
    /// Percent of the whole country, weighted by political strength.
    pub fn temper(&self, laws: &[Statute]) -> (i32, i32) {
        let strengths = self.strengths(laws);
        let sum = |f: fn(&Stratum) -> i32| {
            self.strata
                .iter()
                .zip(&strengths)
                .map(|(s, w)| f(s) * w)
                .sum::<i32>()
                / 100
        };
        (sum(|s| s.loyal), sum(|s| s.radical))
    }
    pub fn life(&self, movement: u64) -> Option<&MovementLife> {
        self.lives.iter().find(|l| l.movement == movement)
    }
}
/// Percent of its natural voice a group keeps under these laws.
fn voice_change(laws: &[Statute], kind: SocialGroup) -> i32 {
    100 + voice_reasons(laws, kind).iter().map(|r| r.1).sum::<i32>()
}
fn voice_reasons(laws: &[Statute], kind: SocialGroup) -> Reasons {
    use SocialGroup as G;
    let mut list = vec![];
    let crowd = !matches!(kind, G::Owners | G::StateEmployees | G::Veterans);
    let learned = matches!(kind, G::Students | G::Professionals);
    for law in laws {
        let v = match law {
            Statute::NoBallot if crowd => -45,
            Statute::ApprovedLists if crowd => -30,
            Statute::StatePress if learned => -25,
            Statute::LicensedPress if learned => -10,
            Statute::OpenRecords if learned => 10,
            Statute::UnionsBanned if kind == G::Workers => -35,
            Statute::OfficialUnions if kind == G::Workers => -20,
            Statute::BoardSeats if kind == G::Workers => 20,
            Statute::CommandEconomy if kind == G::Owners => -60,
            Statute::CommandEconomy | Statute::OnePartyRule if kind == G::StateEmployees => 20,
            Statute::PoliticalArmy | Statute::MilitaryRule if kind == G::Veterans => 25,
            Statute::ClericalRule if kind == G::Believers => 30,
            _ => 0,
        };
        if v != 0 {
            list.push((law.label().to_string(), v));
        }
    }
    list
}
pub(super) fn new_rival(
    id: &CountryId,
    kind: GroupKind,
    serial: u64,
    taken: impl Fn(&str, bool) -> bool,
) -> Rival {
    let h = agitators::mix(&format!("rival:{}:{}:{serial}", id.0, kind.label()));
    Rival {
        name: agitators::fresh_name(id, h, taken),
        quality: GroupTrait::ALL[(h >> 13) as usize % GroupTrait::ALL.len()],
        strength: ((h >> 21) % 30) as i32,
    }
}
/// What the interest group believes, in its own words.
pub fn group_creed(kind: GroupKind) -> [&'static str; 3] {
    match kind {
        GroupKind::Business => [
            "The state should help companies make a profit.",
            "Rules should be few and predictable.",
            "Trade should be open, above all for our exports.",
        ],
        GroupKind::Labour => [
            "Workers should receive a fair share of the profits.",
            "Workers should be free to join a union.",
            "Nobody should become poor because of illness.",
        ],
        GroupKind::Farmers => [
            "The country should grow its own food.",
            "Prices should cover the cost of the harvest.",
            "The capital should not control our land.",
        ],
        GroupKind::Professionals => [
            "Posts should be given on merit.",
            "Good schools and free research make a country rich.",
            "Policy should be based on evidence.",
        ],
        GroupKind::Security => [
            "Public order comes first.",
            "Soldiers should be paid well and on time.",
            "The country needs strong armed forces.",
        ],
        GroupKind::CivilService => [
            "A country needs an experienced civil service.",
            "The state should direct the main industries.",
            "Changes should be gradual and well prepared.",
        ],
        GroupKind::Faith => [
            "Traditions should be protected.",
            "Families and congregations should care for people in need.",
            "Schools should teach religious values.",
        ],
        GroupKind::Civic => [
            "Everyone should have the same basic rights.",
            "Government records should be open.",
            "The environment should be protected.",
        ],
    }
}
/// What the group does when it is content, when it is angry, and out of office.
pub fn group_conduct(kind: GroupKind) -> [&'static str; 3] {
    match kind {
        GroupKind::Business => [
            "Invests at home: more income.",
            "Moves money abroad: less income.",
            "Pays for the opposition's campaign.",
        ],
        GroupKind::Labour => [
            "Settles wage rounds quietly: approval rises.",
            "Goes on strike and halts production: approval falls.",
            "Holds large demonstrations and recruits new members.",
        ],
        GroupKind::Farmers => [
            "Brings in a good harvest: approval rises.",
            "Blocks the roads with tractors: approval falls.",
            "Turns rural voters against the capital.",
        ],
        GroupKind::Professionals => [
            "Sends skilled people into public service: more income.",
            "Emigrates or works to rule: less income.",
            "Publishes open letters against the government.",
        ],
        GroupKind::Security => [
            "Trains hard and stays out of politics: stronger forces.",
            "Neglects its duties, then begins to plot: weaker forces.",
            "Keeps its own list of loyal officers.",
        ],
        GroupKind::CivilService => [
            "Prepares policy well and in good time: more influence.",
            "Delays decisions and paperwork: less influence.",
            "Leaks drafts to the opposition.",
        ],
        GroupKind::Faith => [
            "Preaches patience: approval rises.",
            "Preaches against you: approval falls.",
            "Builds schools and kitchens of its own.",
        ],
        GroupKind::Civic => [
            "Speaks well of the country abroad: more influence.",
            "Draws foreign attention to protests: less influence.",
            "Trains a new generation of protesters.",
        ],
    }
}

impl World {
    fn society(&self, id: &CountryId) -> &Society {
        &self.polity(id).society
    }
    fn book(&self, id: &CountryId) -> Vec<Statute> {
        self.polity(id).statutes().collect()
    }
    /// Why a group lives as it does. The total is where its standard is heading.
    pub fn living_reasons(&self, content: &Content, id: &CountryId, kind: SocialGroup) -> Reasons {
        self.living_from(content, id, kind, &self.industry_books(content, id))
    }
    fn living_from(
        &self,
        content: &Content,
        id: &CountryId,
        kind: SocialGroup,
        books: &IndustryBooks,
    ) -> Reasons {
        use SocialGroup as G;
        let c = &self.countries[id];
        let opening = content.country(id);
        let nation = self.nation(id);
        let mut t = vec![(
            "Standard of living in 2000".to_string(),
            (social_opening(id).living + kind.comfort()).clamp(4, 95),
        )];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                t.push((label.to_string(), v));
            }
        };
        let fragile = matches!(
            kind,
            G::Precarious | G::Pensioners | G::Farmers | G::Minorities
        );
        if c.report.food_coverage > 0 {
            let short = (98 - c.report.food_coverage).max(0);
            add(
                "Empty shelves",
                -(short / if fragile { 2 } else { 3 }).min(20),
            );
        }
        if c.report.energy_coverage > 0 {
            add(
                "Power cuts",
                -((98 - c.report.energy_coverage).max(0) / 5).min(8),
            );
        }
        if let Some(d) = opening {
            let services = self.felt_services(id) / 100 - d.services.units() as i32;
            add(
                "Public services",
                match kind {
                    G::Owners => 0,
                    G::StateEmployees => 3 * services,
                    _ if fragile => 2 * services,
                    _ => services,
                }
                .clamp(-14, 14),
            );
            let welfare = c.welfare - d.welfare.units() as i32;
            add(
                "Benefits and pensions",
                match kind {
                    G::Pensioners | G::Precarious => 3 * welfare,
                    G::Owners | G::Professionals => 0,
                    _ => welfare,
                }
                .clamp(-14, 14),
            );
            let tax = c.tax - d.tax.units() as i32;
            add(
                "Income tax",
                match kind {
                    G::Precarious | G::Students | G::Pensioners => 0,
                    G::Owners | G::Professionals => -tax,
                    _ => -tax / 2,
                }
                .clamp(-10, 10),
            );
        }
        for (label, v) in &books.mood {
            let weight = match (*label, kind) {
                ("Factory jobs", G::Workers | G::Precarious) => 2,
                ("Factory jobs", _) => 0,
                ("Smoke and dirty water", G::Owners) => 0,
                ("Cost of living", G::Owners | G::Farmers) => 0,
                ("Cost of living", _) if fragile => 2,
                // Each group feels its own purse below.
                ("Pay packets", _) => 0,
                _ => 1,
            };
            add(label, weight * v);
        }
        add("Household budget", self.home_purse_mood(id, kind));
        add("Pension rules", self.pension_living(id, kind));
        add("War economy", -nation.exhaustion / 8);
        if c.arrears.0 > 0 {
            add(
                "Unpaid state bills",
                match kind {
                    G::StateEmployees | G::Veterans => -10,
                    G::Pensioners => -8,
                    _ => -2,
                },
            );
        }
        let p = self.polity(id);
        let first = &opening_laws(id);
        let change: i32 = p
            .laws
            .iter()
            .zip(first)
            .filter(|((category, _), _)| {
                matches!(
                    category,
                    LawCategory::Economy
                        | LawCategory::Taxation
                        | LawCategory::Labour
                        | LawCategory::Welfare
                        | LawCategory::Schools
                        | LawCategory::Health
                        | LawCategory::Pensions
                        | LawCategory::Land
                )
            })
            .map(|((_, now), then)| kind.taste(*now) - kind.taste(*then))
            .sum();
        add("Laws passed since 2000", (change / 50).clamp(-12, 12));
        t
    }
    /// Why a group is with the government or against it. Positive totals make loyalists,
    /// negative ones radicals.
    pub fn temper_reasons(&self, id: &CountryId, kind: SocialGroup) -> Reasons {
        use SocialGroup as G;
        let p = self.polity(id);
        let s = p.society.stratum(kind);
        let mut t = vec![];
        let mut add = |label: String, v: i32| {
            if v != 0 {
                t.push((label, v));
            }
        };
        let gap = s.living - s.expects;
        add(
            if gap < 0 {
                "Life falls short of hopes"
            } else {
                "Life better than expected"
            }
            .into(),
            (gap * 3 / 2).clamp(-20, 20),
        );
        // People grow used to old laws; a change they can remember counts in full.
        let laws: i32 = p.statutes().map(|l| kind.taste(l)).sum();
        let first: i32 = opening_laws(id).iter().map(|l| kind.taste(*l)).sum();
        add(
            "The laws they live under".into(),
            ((laws - first * 2 / 3) / 80).clamp(-9, 9),
        );
        add("Respect for the government".into(), (p.legitimacy - 50) / 6);
        let held: i32 = kind
            .leaning()
            .iter()
            .zip(GroupKind::ALL)
            .filter(|(_, k)| p.governs(**k))
            .map(|(v, _)| *v as i32)
            .sum();
        add(
            if held >= 50 {
                "Spoken for in government"
            } else {
                "Nobody speaks for them in government"
            }
            .into(),
            ((held - 50) / 10).clamp(-5, 5),
        );
        let weary = self.nation(id).exhaustion;
        add(
            "War weariness".into(),
            -weary
                / if matches!(kind, G::Students | G::Veterans) {
                    5
                } else {
                    8
                },
        );
        for c in &p.society.currents {
            let place = c.cause.felt_by().iter().position(|g| *g == kind);
            if let Some(i) = place {
                add(
                    format!("Cause of the day: {}", lower(c.cause.label())),
                    -c.strength(self.day) * (4 - i as i32) / 4,
                );
            }
        }
        for a in p.society.agitators.iter().filter(|a| a.base == kind) {
            if a.speaks() {
                add(format!("{} speaks for them", a.name), -a.popularity / 12);
            }
        }
        add("Pension reform".into(), self.pension_anger(id, kind));
        add("Talk in the provinces".into(), self.population_temper(id));
        if p.emergency() && kind != G::Owners {
            add("State of emergency".into(), -4);
        }
        t
    }
    /// Laws the group would most like to see changed, best first.
    pub fn social_wants(&self, id: &CountryId, kind: SocialGroup) -> Vec<Statute> {
        self.wishes(id, |law| kind.taste(law))
    }
    /// Laws an interest group campaigns for, best first.
    pub fn group_wants(&self, id: &CountryId, kind: GroupKind) -> Vec<Statute> {
        self.wishes(id, |law| 100 * law.stance(kind))
    }
    fn wishes(&self, id: &CountryId, taste: impl Fn(Statute) -> i32) -> Vec<Statute> {
        let p = self.polity(id);
        let mut best: Vec<(i32, Statute)> = LawCategory::ALL[1..]
            .iter()
            .filter_map(|category| {
                let now = taste(p.law(*category));
                category
                    .laws()
                    .filter(|d| {
                        d.law == p.law(*category)
                            || p.law_open(d.law).is_ok()
                                && d.law.has_a_public(&p.regime, p.legitimacy)
                    })
                    .map(|d| (taste(d.law) - now, d.law))
                    .max_by_key(|(v, l)| (*v, std::cmp::Reverse(*l)))
            })
            .filter(|(v, _)| *v >= 50)
            .collect();
        best.sort_by_key(|(v, l)| (std::cmp::Reverse(*v), *l));
        best.into_iter().take(3).map(|(_, l)| l).collect()
    }
    /// Share of political strength of the ten groups, in percent, and what changed it.
    pub fn social_strength(&self, id: &CountryId, kind: SocialGroup) -> (i32, Reasons) {
        let laws = self.book(id);
        let share = if kind.shared() {
            0
        } else {
            self.society(id).strengths(&laws)[kind as usize]
        };
        (share, voice_reasons(&laws, kind))
    }
    pub fn social_backing(&self, id: &CountryId, kind: SocialGroup) -> [i32; 8] {
        let p = self.polity(id);
        p.society.backing(kind, &p.coalition)
    }
    /// Where an interest group finds its followers: the largest parts, in percent.
    pub fn group_followers(&self, id: &CountryId, kind: GroupKind) -> Vec<(SocialGroup, i32)> {
        let laws = self.book(id);
        let p = self.polity(id);
        let weights: Vec<i64> = SocialGroup::ALL
            .iter()
            .map(|g| {
                i64::from(p.society.weight(&laws, *g))
                    * i64::from(p.society.backing(*g, &p.coalition)[kind as usize])
            })
            .collect();
        let mut parts: Vec<_> = SocialGroup::ALL
            .iter()
            .copied()
            .zip(crate::apportion(100, &weights))
            .map(|(g, v)| (g, v as i32))
            .filter(|(_, v)| *v >= 4)
            .collect();
        parts.sort_by_key(|(g, v)| (-v, *g));
        parts
    }
    /// The party an interest group backs today, chosen from whichever parties exist.
    /// `None` in closed systems and where no party speaks for the group.
    pub fn group_party(&self, id: &CountryId, kind: GroupKind) -> Option<&Party> {
        let p = self.politics_of(id)?;
        if !p.regime.competitive() {
            return None;
        }
        let ruling = &self.countries.get(id)?.ruling_party;
        // Tenths of a percent an angry group knocks off a governing party.
        let anger = (45 - p.group(kind).mood).max(0) * 8;
        p.parties
            .iter()
            .filter(|x| x.speaks_for.contains(&kind))
            .max_by_key(|x| {
                let held = if &x.id == ruling { anger } else { 0 };
                (x.support - held, std::cmp::Reverse(&x.id))
            })
    }
    /// What organised groups add to a party, or take away when its own stand elsewhere.
    pub(super) fn party_backing(&self, id: &CountryId, party: &Party) -> i32 {
        if !self.polity(id).regime.competitive() {
            return 0;
        }
        let clout = self.polity(id).clout();
        let sum: i32 = party
            .speaks_for
            .iter()
            .map(|g| {
                let clout = clout[*g as usize];
                match self.group_party(id, *g) {
                    Some(x) if x.id == party.id => clout,
                    _ => -clout,
                }
            })
            .sum();
        (sum / 4).clamp(-10, 10)
    }
    /// Mood its followers pass on to an interest group.
    pub(super) fn followers_mood(&self, id: &CountryId, kind: GroupKind) -> i32 {
        let s = self.society(id);
        let sum: i32 = self
            .group_followers(id, kind)
            .iter()
            .map(|(g, share)| {
                let g = s.stratum(*g);
                share * (g.loyal - g.radical)
            })
            .sum();
        (sum / 800).clamp(-4, 4)
    }
    /// Percent change in clout since 2000 that comes from society itself.
    pub(super) fn society_pull(&self, id: &CountryId) -> [i32; 8] {
        let p = self.polity(id);
        let now = p.society.weights(&self.book(id), &p.coalition);
        let share = |list: &[i32], i: usize| {
            i64::from(list[i]) * 10_000 / list.iter().map(|v| i64::from(*v)).sum::<i64>().max(1)
        };
        std::array::from_fn(|i| {
            let (now, then) = (share(&now, i), share(&p.society.base, i).max(1));
            (((now - then) * 100 / then) as i32 / 2).clamp(-20, 20)
        })
    }
    /// Unrest that comes from how people live rather than from the groups that speak for them.
    pub(super) fn social_heat(&self, id: &CountryId) -> i32 {
        let (loyal, radical) = self.society(id).temper(&self.book(id));
        ((radical - loyal) / 4).clamp(-4, 2)
    }
    /// Extra pull a cause of the day gives to a law that would answer it.
    pub(super) fn current_pull(&self, id: &CountryId, law: Statute) -> i32 {
        self.society(id)
            .currents
            .iter()
            .filter(|c| c.cause.laws().contains(&law))
            .map(|c| c.strength(self.day))
            .sum()
    }

    // ---- The passing of time ---------------------------------------------------

    pub(super) fn step_society(&mut self, content: &Content, id: &CountryId) {
        let books = self.industry_books(content, id);
        self.shift_shares(content, id, &books);
        for kind in SocialGroup::ALL {
            let living = total(&self.living_from(content, id, *kind, &books)).clamp(2, 98);
            let score = total(&self.temper_reasons(id, *kind));
            let roll = self.roll(&format!("hopes:{}:{}", id.0, kind.label()), 6);
            let s = &mut self.polity_mut(id).society.strata[*kind as usize];
            let gap = living - s.living;
            s.living += gap.signum() * (gap.abs() / 6 + 1).min(gap.abs());
            // Each cohort takes a little more than the last one's gains for granted, and
            // lets go of its hopes more slowly than it raised them.
            let hope = (s.living + 3).min(99) - s.expects;
            if hope > 0 && roll < 2 || hope < 0 && roll == 0 {
                s.expects += hope.signum() * (1 + hope.abs() / 12);
            }
            for (now, target) in [
                (&mut s.loyal, (14 + score).clamp(2, 60)),
                (&mut s.radical, (11 - score).clamp(3, 60)),
            ] {
                let gap = target - *now;
                *now += gap.signum() * (gap.abs() / 5 + 1).min(gap.abs());
            }
        }
        self.shift_currents(id);
        self.shift_rivals(id);
        self.step_demand(id);
        self.step_lives(id);
        self.step_agitators(content, id);
    }
    /// Countries grow older, leave the land and follow the jobs.
    fn shift_shares(&mut self, content: &Content, id: &CountryId, books: &IndustryBooks) {
        use SocialGroup as G;
        let o = social_opening(id);
        let start = content.start_day().map_or(0, CampaignDay::units);
        // Where people are followed one by one, their real trades decide.
        let people = self.population_shift(id);
        let years = if people.is_some() {
            0
        } else {
            ((self.day.units() - start) / 365) as i32
        };
        let jobs = books
            .mood
            .iter()
            .find(|(l, _)| *l == "Factory jobs")
            .map_or(0, |(_, v)| *v);
        let c = &self.countries[id];
        let n = self.nation(id);
        let p = self.polity(id);
        let first = opening_laws(id);
        let new_law = |law: Statute| {
            i32::from(p.laws.values().any(|l| *l == law)) - i32::from(first.contains(&law))
        };
        let services = content
            .country(id)
            .map_or(0, |d| c.services - d.services.units() as i32);
        let mut target: Vec<i64> = o.shares.iter().map(|v| i64::from(v * 10)).collect();
        if let Some(shift) = people {
            for (k, v) in shift {
                target[k as usize] = target[k as usize] * i64::from(v) / 1000;
            }
        }
        let mut add = |k: G, v: i32| {
            let slot = &mut target[k as usize];
            *slot = (*slot + i64::from(v)).max(3);
        };
        let left = o.shares[G::Farmers as usize] * 10 * years.min(60) / 80;
        add(G::Farmers, -left);
        add(G::Workers, left / 3 + 8 * jobs);
        add(G::Clerks, left / 3 + years.min(40));
        add(
            G::Professionals,
            left / 8 + years.min(40) / 2 + 10 * new_law(Statute::OpenUniversities),
        );
        add(
            G::Precarious,
            left / 6 - 8 * jobs + if c.arrears.0 > 0 { 10 } else { 0 },
        );
        add(
            G::Pensioners,
            o.shares[G::Pensioners as usize] * 10 * years.min(50) / 90,
        );
        add(
            G::StateEmployees,
            5 * services + 40 * new_law(Statute::CommandEconomy),
        );
        add(
            G::Owners,
            10 * new_law(Statute::FreeMarket) - 30 * new_law(Statute::CommandEconomy),
        );
        add(G::Students, 10 * new_law(Statute::OpenUniversities));
        add(
            G::Veterans,
            n.exhaustion / 3
                + 10 * new_law(Statute::NationalService)
                + if n.mobilisation == Mobilisation::Mobilised {
                    20
                } else {
                    0
                },
        );
        let target = crate::apportion(i64::from(WHOLE), &target);
        let strata = &mut self.polity_mut(id).society.strata;
        for (s, t) in strata.iter_mut().zip(&target) {
            let gap = *t as i32 - s.share;
            s.share += gap.signum() * (gap.abs() / 12 + 1).min(gap.abs());
        }
        // Whoever is furthest from the target takes up the rounding.
        let spare = WHOLE - strata[..STRATA].iter().map(|s| s.share).sum::<i32>();
        let i = (0..STRATA)
            .max_by_key(|i| {
                let gap = target[*i] as i32 - strata[*i].share;
                (gap * spare.signum(), strata[*i].share)
            })
            .unwrap_or(0);
        strata[i].share += spare;
    }
    fn shift_currents(&mut self, id: &CountryId) {
        let day = self.day;
        let society = &mut self.polity_mut(id).society;
        let ended: Vec<Cause> = society
            .currents
            .iter()
            .filter(|c| c.until <= day)
            .map(|c| c.cause)
            .collect();
        society.currents.retain(|c| c.until > day);
        society.rested.retain(|_, d| *d > day);
        for cause in ended {
            let years = 7 + self.roll(&format!("rest:{}:{}", id.0, cause.label()), 9) as u32;
            self.polity_mut(id)
                .society
                .rested
                .insert(cause, CampaignDay::new(day.units() + 365 * years));
            self.record_politics(
                id,
                false,
                format!("{}: public interest in the cause has faded.", cause.label()),
            );
        }
        if self.society(id).currents.len() >= MAX_CURRENTS
            || self.roll(&format!("current:{}", id.0), 100) >= 4
        {
            return;
        }
        let s = self.society(id);
        let best = Cause::ALL
            .iter()
            .filter(|c| !s.rested.contains_key(c) && !s.currents.iter().any(|x| x.cause == **c))
            .map(|c| {
                let felt: i32 = c
                    .felt_by()
                    .iter()
                    .map(|g| s.stratum(*g).radical - s.stratum(*g).loyal / 2)
                    .sum::<i32>()
                    / c.felt_by().len() as i32;
                let luck = self.roll(&format!("current:{}:{}", id.0, c.label()), 45);
                (felt + luck + self.cause_bonus(id, *c), *c)
            })
            .max_by_key(|(v, c)| (*v, std::cmp::Reverse(*c)));
        let Some((_, cause)) = best else {
            return;
        };
        let days = 540 + self.roll(&format!("current:days:{}", id.0), 900) as u32;
        let peak = 5 + self.roll(&format!("current:peak:{}", id.0), 6);
        self.polity_mut(id).society.currents.push(Current {
            cause,
            since: day,
            until: CampaignDay::new(day.units() + days),
            peak,
        });
        self.record_politics(
            id,
            false,
            format!(
                "A new cause gains support: {}. It matters most to {}.",
                lower(cause.label()),
                lower(cause.felt_by()[0].label())
            ),
        );
    }
    /// What is actually wrong in the country points people to a cause.
    fn cause_bonus(&self, id: &CountryId, cause: Cause) -> i32 {
        let c = &self.countries[id];
        let p = self.polity(id);
        let n = self.nation(id);
        match cause {
            Cause::Prices if c.report.food_coverage > 0 => {
                (98 - c.report.food_coverage).clamp(0, 25)
            }
            Cause::Peace => n.exhaustion / 2,
            Cause::Nation if n.overlord.is_some() => 25,
            Cause::Order => (p.unrest - 20).clamp(0, 25),
            Cause::Freedoms | Cause::CleanHands => {
                (50 - p.legitimacy).clamp(0, 20) + if p.emergency() { 10 } else { 0 }
            }
            _ => 0,
        }
    }

    // ---- Rivals and demands ----------------------------------------------------

    fn shift_rivals(&mut self, id: &CountryId) {
        for kind in GroupKind::ALL {
            let mood = self.polity(id).group(*kind).mood;
            // Losers want a new general, and so do the merely bored.
            let push = self.roll(&format!("rival:{}:{}", id.0, kind.label()), 4) - 1
                + i32::from(mood < 35);
            let r = &mut self.polity_mut(id).society.rivals[*kind as usize];
            r.strength = (r.strength + push).clamp(0, 100);
            if r.strength >= 100 {
                self.replace_leader(id, *kind, "wins the contest and takes over");
            }
        }
    }
    /// A new leader who shares no name with anyone else in the country's public life.
    pub(super) fn fresh_leader(&self, id: &CountryId, kind: GroupKind) -> GroupLeader {
        let day = self.day;
        let mut spare = None;
        for attempt in 0..48 {
            let serial = u64::from(day.units()) + attempt * 100_000;
            let leader = engine::new_leader(id, kind, serial, day);
            if !self.name_taken(id, &leader.name, true) {
                return leader;
            }
            if spare.is_none() && !self.name_taken(id, &leader.name, false) {
                spare = Some(leader);
            }
        }
        spare.unwrap_or_else(|| engine::new_leader(id, kind, u64::from(day.units()), day))
    }
    /// The challenger steps up when one is ready; a new one starts behind them.
    pub(super) fn successor(&mut self, id: &CountryId, kind: GroupKind) -> Option<GroupLeader> {
        let day = self.day;
        let next = new_rival(id, kind, u64::from(day.units()), |n, kin| {
            self.name_taken(id, n, kin)
        });
        let slot = &mut self.polity_mut(id).society.rivals[kind as usize];
        if slot.strength < 35 {
            return None;
        }
        let old = std::mem::replace(slot, next);
        Some(GroupLeader {
            name: old.name,
            quality: old.quality,
            since: day,
        })
    }
    fn group_demand_met(&self, id: &CountryId, d: &GroupDemand) -> bool {
        let p = self.polity(id);
        match d.kind {
            DemandKind::Law(law) => {
                p.law(law.category()) == law || p.bill.as_ref().is_some_and(|b| b.law == law)
            }
            DemandKind::Seat => p.governs(d.group),
            DemandKind::Funds => false,
        }
    }
    pub fn demand_title(&self, d: &GroupDemand) -> String {
        match d.kind {
            DemandKind::Law(law) => format!("Bring in {}", lower(law.label())),
            DemandKind::Seat => "A seat in government".into(),
            DemandKind::Funds => "Money for its people".into(),
        }
    }
    pub(super) fn step_demand(&mut self, id: &CountryId) {
        let day = self.day;
        if let Some(d) = self.society(id).demand.clone() {
            let who = self.group_name(id, d.group);
            if self.group_demand_met(id, &d) {
                self.close_demand(id, 420);
                self.group_remember(id, MemoryTopic::Group(d.group), 9, 365, "Demand met");
                self.record_politics(id, false, format!("{who}: they got what they asked for."));
            } else if d.deadline <= day {
                self.close_demand(id, 420);
                let (cost, reason) = if d.promised {
                    (-14, "A broken promise")
                } else {
                    (-7, "Demand ignored")
                };
                self.group_remember(id, MemoryTopic::Group(d.group), cost, 365, reason);
                self.record_politics(
                    id,
                    true,
                    format!("{who}: the deadline has passed and nothing was done."),
                );
            }
            return;
        }
        let p = self.polity(id);
        if p.society.next_demand > day
            || p.upheaval.is_some()
            || p.transition.is_some()
            || self.roll(&format!("demand:{}", id.0), 100) >= 14
        {
            return;
        }
        let clout = p.clout();
        let Some(group) = GroupKind::ALL
            .iter()
            .copied()
            .filter(|k| clout[*k as usize] >= 8 && p.group(*k).mood < 60)
            .max_by_key(|k| {
                (
                    clout[*k as usize]
                        + (60 - p.group(*k).mood) / 2
                        + self.roll(&format!("demand:{}:{}", id.0, k.label()), 25),
                    std::cmp::Reverse(*k),
                )
            })
        else {
            return;
        };
        let law = self
            .group_wants(id, group)
            .into_iter()
            .find(|l| !p.cooldowns.contains_key(&law_key(l.category())));
        let draw = self.roll(&format!("demand:kind:{}", id.0), 100);
        let kind = match law {
            Some(law) if draw < 50 => DemandKind::Law(law),
            _ if !p.governs(group) && draw < 75 && p.coalition.len() < MAX_COALITION => {
                DemandKind::Seat
            }
            _ => DemandKind::Funds,
        };
        let demand = GroupDemand {
            group,
            kind,
            since: day,
            deadline: CampaignDay::new(day.units() + GROUP_DEMAND_DAYS),
            promised: false,
        };
        let text = format!(
            "New demand from {}: {}. They will wait until {}.",
            self.group_name(id, group),
            lower(&self.demand_title(&demand)),
            spelled(demand.deadline)
        );
        self.polity_mut(id).society.demand = Some(demand);
        self.record_politics(id, false, text);
    }
    fn close_demand(&mut self, id: &CountryId, rest: u32) {
        let next = CampaignDay::new(self.day.units() + rest);
        let s = &mut self.polity_mut(id).society;
        s.demand = None;
        s.next_demand = next;
    }
    pub(super) fn demand_terms(
        &self,
        content: &Content,
        id: &CountryId,
        answer: DemandAnswer,
    ) -> Result<Quote, String> {
        let d = self
            .society(id)
            .demand
            .as_ref()
            .ok_or("No group is waiting for an answer.")?;
        let who = self.group_name(id, d.group);
        let mut q = Quote::default();
        match answer {
            DemandAnswer::Grant => {
                if d.kind != DemandKind::Funds {
                    return Err(match d.kind {
                        DemandKind::Law(law) => format!(
                            "Money will not do. Propose {} or make a promise.",
                            lower(law.label())
                        ),
                        _ => "Money will not do. Bring them into government or make a promise."
                            .into(),
                    });
                }
                q.cash = Money(super::super::views::bps(content, id, 5).max(1));
                q.lines = vec![format!("+9 approval for a year: {who}")];
            }
            DemandAnswer::Promise => {
                if d.kind == DemandKind::Funds {
                    return Err("They have heard promises. They want the money.".into());
                }
                if d.promised {
                    return Err("You have already given your word.".into());
                }
                q.influence = 5;
                q.lines = vec![
                    format!("+4 approval for six months: {who}"),
                    "90 more days to deliver".into(),
                    "Broken, it costs 14 approval for a year instead of 7".into(),
                ];
            }
            DemandAnswer::Refuse => {
                q.lines = vec![
                    format!("−4 approval for a year: {who}"),
                    "+2 legitimacy for six months: a government that decides".into(),
                    "The matter is closed for a year".into(),
                ];
            }
        }
        Ok(q)
    }
    pub(super) fn answer_demand(&mut self, id: &CountryId, answer: DemandAnswer) -> String {
        let d = self.society(id).demand.clone().expect("a quoted demand");
        let who = self.group_name(id, d.group);
        let topic = MemoryTopic::Group(d.group);
        match answer {
            DemandAnswer::Grant => {
                self.close_demand(id, 420);
                self.group_remember(id, topic, 9, 365, "Demand met");
                format!("The Treasury pays, and {who} thank the government.")
            }
            DemandAnswer::Promise => {
                self.group_remember(id, topic, 4, 180, "A promise");
                let d = self.polity_mut(id).society.demand.as_mut().expect("demand");
                d.promised = true;
                d.deadline = CampaignDay::new(d.deadline.units() + 90);
                let deadline = spelled(d.deadline);
                format!("You give {who} your word. They will hold you to it on {deadline}.")
            }
            DemandAnswer::Refuse => {
                self.close_demand(id, 365);
                self.group_remember(id, topic, -4, 365, "Turned away");
                self.group_remember(id, MemoryTopic::Legitimacy, 2, 180, "A firm answer");
                format!("The answer to {who} is no.")
            }
        }
    }
    pub(super) fn society_validate(&self, id: &CountryId) -> Result<(), String> {
        let s = self.society(id);
        let day = self.day;
        let percent = |v: i32| (0..=100).contains(&v);
        if s.strata.len() != SocialGroup::ALL.len()
            || s.strata.iter().zip(SocialGroup::ALL).any(|(s, k)| {
                s.kind != *k
                    || !(0..=WHOLE).contains(&s.share)
                    || ![s.living, s.expects, s.loyal, s.radical]
                        .into_iter()
                        .all(percent)
                    || s.loyal + s.radical > 120
            })
            || s.strata[..STRATA].iter().map(|s| s.share).sum::<i32>() != WHOLE
        {
            return Err("social groups".into());
        }
        if s.currents.len() > MAX_CURRENTS
            || s.currents
                .iter()
                .any(|c| c.since > day || !(0..=20).contains(&c.peak) || c.until <= c.since)
            || s.base.len() != GroupKind::ALL.len()
            || s.base.iter().any(|v| *v < 1)
            || s.rivals.len() != GroupKind::ALL.len()
            || s.rivals
                .iter()
                .any(|r| r.name.is_empty() || !percent(r.strength))
            || s.demand
                .as_ref()
                .is_some_and(|d| d.since > day || d.deadline <= d.since)
        {
            return Err("causes, rivals or demands".into());
        }
        self.agitators_validate(id)
    }
}
/// Laws in force on 1 January 2000, without the system of rule.
pub(super) fn opening_laws(id: &CountryId) -> Vec<Statute> {
    opening(id).laws.to_vec()
}
