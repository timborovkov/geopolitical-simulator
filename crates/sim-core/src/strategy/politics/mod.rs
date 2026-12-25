//! Domestic politics: interest groups, coalitions, legitimacy, laws and unrest.
//!
//! The layer works for every system of rule. It reads the older institutions
//! (approval, elite and legislative support, elections, constitutions) and feeds
//! them; it never keeps a second answer to "who governs and how". The system of
//! rule is always the campaign's constitution, and a politics-led change of regime
//! goes through that same constitutional workflow.
//!
//! Every number here is an authored game value. The opening positions for
//! 1 January 2000 are chosen for play, and all group leaders are fictional.
macro_rules! political_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident => $label:expr),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($v),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$v),+];
            pub fn label(self) -> &'static str { match self { $(Self::$v => $label),+ } }
        }
    };
}
mod agitators;
mod ai;
mod apply;
mod bills;
mod campaign;
mod chambers;
mod contests;
mod elections;
mod engine;
mod founding;
mod fusion;
mod parties;
mod party_ai;
mod party_data;
mod party_orders;
mod rebels;
mod regional;
pub(crate) use elections::opening_election;
pub(crate) use engine::{generated_government, invented_name as federal_person};
mod incidents;
mod law_ai;
mod law_life;
mod law_orders;
mod law_web;
mod laws;
mod laws_modern;
mod laws_people;
mod movements;
mod nations;
mod orders;
mod procedure;
mod society;
mod upheaval;
mod views;
pub use agitators::*;
pub use campaign::*;
pub use chambers::*;
pub use contests::*;
pub use elections::*;
pub use founding::*;
pub use fusion::*;
pub use law_life::*;
pub use law_orders::*;
pub use law_web::*;
pub use laws::*;
pub use movements::*;
pub use parties::*;
pub use party_data::VoteRegion;
pub use party_orders::*;
pub use procedure::*;
pub use society::*;
pub use views::*;

use super::*;
pub use nations::regional_regime;
use nations::{opening, party_bloc};
/// What one more playable country has to bring for its politics; see `roster`.
pub(in crate::strategy) use {
    agitators::{Names, has_agitators},
    chambers::{House, house},
    laws_modern::{ModernLaws, has_modern_laws},
    nations::{Opening, has_politics},
    party_data::{NO_DATE, Profile, Term, has_party_profile, part, profile, term},
    society::{SocialOpening, has_society, social},
};

political_enum!(
    /// The people any government has to live with.
    GroupKind {
        Business => "Business", Labour => "Labour", Farmers => "Farmers",
        Professionals => "Professionals", Security => "Security services",
        CivilService => "Civil service", Faith => "Faith and tradition", Civic => "Civic movements",
    }
);
political_enum!(
    /// What sets one group leader apart.
    GroupTrait {
        Firebrand => "Firebrand", Pragmatist => "Pragmatist", Hardliner => "Hardliner",
        Loyalist => "Loyalist", Critic => "Critic", Organiser => "Organiser",
        Dealmaker => "Dealmaker", Caretaker => "Caretaker",
    }
);
political_enum!(UnrestStage {
    Calm => "Calm", Protests => "Protests", Strikes => "Strikes", Crisis => "Crisis",
    Uprising => "Breaking point",
});
political_enum!(BillOutcome {
    Advanced => "Advanced", Debated => "Debated", Stalled => "Stalled",
});
political_enum!(UpheavalKind { Coup => "Coup attempt", Revolution => "Uprising" });
political_enum!(
    /// One answer to a government on the brink.
    UpheavalAnswer { Negotiate => "Open talks", Resist => "Hold the capital", Yield => "Step aside" }
);
political_enum!(TransitionCause {
    Settlement => "Constitutional settlement", Coup => "Coup", Revolution => "Revolution",
});

/// Most groups one government can hold together.
pub const MAX_COALITION: usize = 5;
pub const RESHUFFLE_DAYS: u32 = 90;
/// Days a crisis must last before anyone tries to bring the state down.
pub const CRISIS_WARNING_DAYS: u32 = 90;
pub const UPHEAVAL_DAYS: u32 = 45;
/// Years of calm after an upheaval during which nobody has the strength for another.
pub const UPHEAVAL_REST_DAYS: u32 = 1095;
pub const EMERGENCY_DAYS: u32 = 180;
pub const MAX_MOVEMENTS: usize = 3;
pub const LAW_REST_DAYS: u32 = 730;
pub const FAILED_LAW_REST_DAYS: u32 = 240;
/// Stalled reviews after which a bill dies.
pub const MAX_STALLS: i32 = 3;
const MAX_MEMORIES: usize = 40;
const HISTORY_MONTHS: usize = 60;
const RECORDS: usize = 36;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PoliticsState {
    pub countries: BTreeMap<CountryId, Polity>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Polity {
    /// In `GroupKind::ALL` order.
    pub groups: Vec<InterestGroup>,
    /// Every category except the system of rule, which the constitution answers.
    pub laws: BTreeMap<LawCategory, Statute>,
    /// Groups in government, in `GroupKind::ALL` order.
    pub coalition: Vec<GroupKind>,
    pub next_reshuffle: CampaignDay,
    pub legitimacy: i32,
    pub unrest: i32,
    pub stage: UnrestStage,
    /// First day of the current unbroken crisis.
    pub crisis_since: Option<CampaignDay>,
    /// First day officers began to plot.
    pub plot_since: Option<CampaignDay>,
    /// How far the inner circle can be trusted.
    pub loyalty: i32,
    /// How settled the question of who comes next is.
    pub succession: i32,
    pub bill: Option<Bill>,
    pub movements: Vec<PopularMovement>,
    pub upheaval: Option<Upheaval>,
    /// Nobody can mount another upheaval before this day.
    pub rest_until: CampaignDay,
    pub emergency_until: Option<CampaignDay>,
    pub transition: Option<Transition>,
    pub memories: Vec<Memory>,
    /// First day an order or law category may be used again.
    pub cooldowns: BTreeMap<String, CampaignDay>,
    /// Laws passed in play, how far they are obeyed and what they replaced.
    pub rollouts: BTreeMap<LawCategory, Rollout>,
    /// What the country was used to in the modern fields when the campaign opened.
    pub customs: BTreeMap<LawCategory, Statute>,
    /// First day of the campaign.
    pub opened: CampaignDay,
    pub challenge: Option<Challenge>,
    /// Slots of parliamentary or council time in hand.
    pub floor_time: i32,
    /// Latest recorded votes, newest last.
    pub divisions: Vec<Division>,
    pub side_bill: Option<SideBill>,
    pub climate: PublicTemper,
    pub climate_since: CampaignDay,
    pub programme: Option<LawProgramme>,
    pub programmes_done: Vec<LawProgramme>,
    /// Compromise laws whose benefits arrive in full on this day.
    pub phasing: BTreeMap<LawCategory, CampaignDay>,
    pub regime: Regime,
    pub government: GovernmentId,
    /// When the present leadership took over.
    pub office_since: CampaignDay,
    pub legitimacy_history: Vec<i32>,
    pub unrest_history: Vec<i32>,
    pub records: Vec<PoliticalRecord>,
    pub society: Society,
    /// Lower house first; empty where no assembly sits.
    pub chambers: Vec<Chamber>,
    pub parties: Vec<Party>,
    pub elections: ElectionState,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InterestGroup {
    pub kind: GroupKind,
    /// Raw power; clout is its share of the national total.
    pub power: i32,
    pub mood: i32,
    pub leader: GroupLeader,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GroupLeader {
    pub name: String,
    pub quality: GroupTrait,
    pub since: CampaignDay,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum MemoryTopic {
    Group(GroupKind),
    Legitimacy,
    Unrest,
    Loyalty,
}
/// Something people have not forgotten yet.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Memory {
    pub topic: MemoryTopic,
    pub amount: i32,
    pub until: CampaignDay,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bill {
    pub law: Statute,
    pub decree: bool,
    pub started: CampaignDay,
    pub phase: u8,
    pub next_review: CampaignDay,
    pub stalls: i32,
    /// Percentage points added to the chance of the next review.
    pub momentum: i32,
    pub pushed: bool,
    pub compromise: bool,
    /// Started to satisfy a movement, so it needs no sponsor in government.
    pub conceded: bool,
    pub referendum: Option<CampaignDay>,
    pub reviews: Vec<BillReview>,
    pub clauses: Vec<BillClause>,
    /// Benches or council groups whose votes were bought for this bill.
    pub deals: Vec<BenchRef>,
    pub urgent: bool,
    pub confidence: bool,
    /// Reviews that opponents will still talk out.
    pub delaying: u8,
    /// Sent back once by the upper house or the president.
    pub returned: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BillReview {
    pub day: CampaignDay,
    pub phase: u8,
    pub outcome: BillOutcome,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PopularMovement {
    pub id: u64,
    /// The law it wants, or wants to keep.
    pub law: Statute,
    /// Born to stop a bill rather than to change a law.
    pub defending: bool,
    pub leader: GroupKind,
    pub support: i32,
    pub radicalism: i32,
    pub started: CampaignDay,
    pub talks_until: Option<CampaignDay>,
    pub next_answer: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Upheaval {
    pub kind: UpheavalKind,
    pub leader: GroupKind,
    pub started: CampaignDay,
    pub deadline: CampaignDay,
    pub answers: Vec<UpheavalAnswer>,
}
/// A change of regime waiting for the constitution to catch up.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Transition {
    pub target: Regime,
    pub cause: TransitionCause,
    pub leader: GroupKind,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PoliticalRecord {
    pub day: CampaignDay,
    pub text: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PoliticsOrder {
    Include {
        group: GroupKind,
    },
    Exclude {
        group: GroupKind,
    },
    /// A party deal in elected systems, patronage elsewhere.
    Court {
        group: GroupKind,
    },
    Purge {
        group: GroupKind,
    },
    Propose {
        law: Statute,
        decree: bool,
    },
    Push,
    Compromise,
    Withdraw,
    Referendum,
    Concede {
        movement: u64,
    },
    Negotiate {
        movement: u64,
    },
    Repress {
        movement: u64,
    },
    /// A public campaign in elected systems, propaganda elsewhere.
    Broadcast,
    Inquiry,
    SackMinisters,
    Succession,
    Emergency {
        declare: bool,
    },
    AnswerUpheaval {
        answer: UpheavalAnswer,
    },
    /// Wording, votes, enforcement and programmes.
    Law(LawOrder),
    Society(SocietyOrder),
    /// Orders to the governing party and the electoral machinery.
    Party(PartyOrder),
}

impl PoliticsState {
    pub(super) fn opening(content: &Content) -> Self {
        let day = content.start_day().unwrap_or(CampaignDay::new(0));
        let countries = content
            .countries
            .iter()
            .map(|d| (d.id.clone(), Polity::opening(d, day)))
            .collect();
        Self { countries }
    }
}
impl Polity {
    fn opening(d: &CountryDefinition, day: CampaignDay) -> Self {
        let o = opening(&d.id);
        // A free press and open files make for honest referees.
        let commission = match o.laws[1] {
            Statute::StatePress => 5,
            Statute::LicensedPress => 25,
            Statute::FreePress => 60,
            _ => 70,
        };
        let mut polity = Self {
            groups: GroupKind::ALL
                .iter()
                .map(|kind| InterestGroup {
                    kind: *kind,
                    power: o.power[*kind as usize] * 10,
                    mood: 50,
                    leader: engine::new_leader(&d.id, *kind, 0, day),
                })
                .collect(),
            laws: laws_modern::opening_laws(&d.id)
                .map(|l| (l.category(), l))
                .collect(),
            coalition: o.coalition.to_vec(),
            next_reshuffle: day,
            legitimacy: 55,
            unrest: o.unrest,
            stage: UnrestStage::Calm,
            crisis_since: None,
            plot_since: None,
            loyalty: o.loyalty,
            succession: o.succession,
            bill: None,
            movements: vec![],
            upheaval: None,
            rest_until: day,
            emergency_until: None,
            transition: None,
            memories: vec![],
            cooldowns: BTreeMap::new(),
            rollouts: BTreeMap::new(),
            customs: laws_modern::opening_laws(&d.id)
                .filter(|l| l.category().modern())
                .map(|l| (l.category(), l))
                .collect(),
            opened: day,
            challenge: None,
            floor_time: 2,
            divisions: vec![],
            side_bill: None,
            climate: PublicTemper::Settled,
            climate_since: day,
            programme: None,
            programmes_done: vec![],
            phasing: BTreeMap::new(),
            regime: d.regime.clone(),
            government: GovernmentId(1),
            office_since: day,
            legitimacy_history: vec![],
            unrest_history: vec![],
            records: vec![],
            society: Society::opening(d, day, o),
            chambers: chambers::opening_chambers(d),
            parties: vec![],
            elections: ElectionState::opening(d, commission, day),
        };
        polity.parties = parties::opening_parties(d, &polity, day);
        polity.elections.regions_held = regional::opening_regions(&d.id, &polity);
        // Groups open where today's laws and seats at the table would leave them.
        for kind in GroupKind::ALL {
            let laws: i32 = polity
                .statutes()
                .map(|s| engine::LAW_WEIGHT * polity.felt(s, |s| s.stance(*kind)))
                .sum();
            let place = if polity.governs(*kind) { 10 } else { -7 };
            polity.groups[*kind as usize].mood = (47 + laws + place).clamp(0, 75);
        }
        polity.stage = engine::stage_for(polity.unrest, UnrestStage::Calm, false);
        polity
    }
    pub fn group(&self, kind: GroupKind) -> &InterestGroup {
        &self.groups[kind as usize]
    }
    pub(in crate::strategy) fn group_mut(&mut self, kind: GroupKind) -> &mut InterestGroup {
        &mut self.groups[kind as usize]
    }
    pub fn governs(&self, kind: GroupKind) -> bool {
        self.coalition.contains(&kind)
    }
    pub fn law(&self, category: LawCategory) -> Statute {
        if category == LawCategory::Rule {
            return Statute::of_regime(&self.regime);
        }
        self.laws[&category]
    }
    /// The whole statute book, system of rule first.
    pub fn statutes(&self) -> impl Iterator<Item = Statute> {
        LawCategory::ALL.iter().map(|c| self.law(*c))
    }
    /// Percent shares of national clout, adding up to exactly 100.
    pub fn clout(&self) -> [i32; 8] {
        let total: i64 = self
            .groups
            .iter()
            .map(|g| i64::from(g.power))
            .sum::<i64>()
            .max(1);
        let mut shares = [0; 8];
        let mut rest = vec![];
        for (i, g) in self.groups.iter().enumerate() {
            let scaled = i64::from(g.power) * 100;
            shares[i] = (scaled / total) as i32;
            rest.push((-(scaled % total), i));
        }
        rest.sort_unstable();
        let missing = 100 - shares.iter().sum::<i32>();
        for (_, i) in rest.into_iter().take(missing.max(0) as usize) {
            shares[i] += 1;
        }
        shares
    }
    pub fn emergency(&self) -> bool {
        self.emergency_until.is_some()
    }
    /// How firmly the state holds the street, from the laws in force.
    pub fn order(&self) -> i32 {
        self.statutes()
            .map(|s| self.felt(s, |s| s.definition().order))
            .sum()
    }
    pub(super) fn remembered(&self, topic: MemoryTopic) -> impl Iterator<Item = &Memory> {
        self.memories.iter().filter(move |m| m.topic == topic)
    }
}
impl GroupTrait {
    pub fn text(self) -> &'static str {
        match self {
            Self::Firebrand => "Movements they lead turn radical faster.",
            Self::Pragmatist => "Fights only half as hard against laws they dislike.",
            Self::Hardliner => "Fights half as hard again against laws they dislike.",
            Self::Loyalist => "+8 approval of any government.",
            Self::Critic => "−6 approval of any government.",
            Self::Organiser => "+15% clout.",
            Self::Dealmaker => "Deals and patronage win half as much again.",
            Self::Caretaker => "−10% clout, and never starts a movement.",
        }
    }
}
/// Laws in force on the first day of the campaign, without the system of rule.
pub(super) fn opening_laws_of(id: &CountryId) -> Vec<Statute> {
    laws_modern::opening_laws(id).collect()
}
/// The group a non-elected system cannot govern without.
pub fn pillar(regime: &Regime) -> Option<GroupKind> {
    match regime {
        Regime::SingleParty | Regime::AbsoluteMonarchy => Some(GroupKind::CivilService),
        Regime::Theocracy => Some(GroupKind::Faith),
        Regime::Military | Regime::Personalist => Some(GroupKind::Security),
        _ => None,
    }
}
impl World {
    /// The law a country had in one field on the first day of the campaign.
    pub(super) fn law_at_start(id: &CountryId, category: LawCategory) -> Option<Statute> {
        society::opening_laws(id)
            .into_iter()
            .find(|law| law.definition().category == category)
    }
    pub(super) fn polity(&self, id: &CountryId) -> &Polity {
        &self.st().politics.countries[id]
    }
    pub(super) fn polity_mut(&mut self, id: &CountryId) -> &mut Polity {
        self.st_mut()
            .politics
            .countries
            .get_mut(id)
            .expect("domestic politics")
    }
    pub(super) fn politics_validate(&self, content: &Content) -> Result<(), String> {
        let state = &self.st().politics;
        let day = self.day;
        let percent = |v: i32| (0..=100).contains(&v);
        if state.countries.len() != content.countries.len() {
            return Err("Invalid politics: countries".into());
        }
        for (id, p) in &state.countries {
            let fail = |what: &str| Err(format!("Invalid politics of {}: {what}", id.0));
            let regime = self.governing_regime(content, id)?;
            if p.groups.len() != GroupKind::ALL.len()
                || p.groups.iter().zip(GroupKind::ALL).any(|(g, k)| {
                    g.kind != *k
                        || !percent(g.mood)
                        || !(1..=20_000).contains(&g.power)
                        || g.leader.name.is_empty()
                        || g.leader.since > day
                })
            {
                return fail("interest groups");
            }
            if p.coalition.is_empty()
                || p.coalition.len() > MAX_COALITION
                || p.coalition.windows(2).any(|w| w[0] >= w[1])
                || pillar(&p.regime).is_some_and(|k| !p.governs(k))
            {
                return fail("government");
            }
            if &p.regime != regime || p.government > self.countries[id].government_number {
                return fail("system of rule");
            }
            if p.laws.len() + 1 != LawCategory::ALL.len()
                || p.laws.iter().any(|(c, s)| {
                    *c == LawCategory::Rule || s.category() != *c || s.suits(&p.regime).is_err()
                })
            {
                return fail("laws");
            }
            if ![p.legitimacy, p.unrest, p.loyalty, p.succession]
                .into_iter()
                .all(percent)
                || (p.stage == UnrestStage::Uprising) != p.upheaval.is_some()
                || p.crisis_since.is_some_and(|d| d > day)
                || p.plot_since.is_some_and(|d| d > day)
                || p.emergency_until.is_some_and(|d| d <= day)
            {
                return fail("standing");
            }
            if p.bill.as_ref().is_some_and(|b| {
                p.law(b.law.category()) == b.law
                    || b.next_review <= day
                    || usize::from(b.phase) >= self.bill_route(id, b).len()
                    || !(0..MAX_STALLS).contains(&b.stalls)
                    || !(-60..=80).contains(&b.momentum)
                    || b.reviews.len() > 64
                    || b.referendum.is_some_and(|d| d <= day)
            }) {
                return fail("the bill under way");
            }
            if !self.law_life_valid(p) {
                return fail("the life of its laws");
            }
            if p.movements.len() > MAX_MOVEMENTS + 1
                || p.movements.iter().any(|m| {
                    !percent(m.support)
                        || !percent(m.radicalism)
                        || m.started > day
                        || m.id >= self.st().next_id
                })
                || p.upheaval.as_ref().is_some_and(|u| u.deadline <= day)
                || p.transition
                    .as_ref()
                    .is_some_and(|t| t.target == p.regime || t.since > day)
            {
                return fail("movements");
            }
            if !chambers::chambers_valid(&p.chambers) {
                return fail("chambers");
            }
            let c = &self.countries[id];
            if p.parties.len() > MAX_PARTIES + 2
                || !p.parties.iter().all(|x| x.valid(day))
                || p.party(&c.ruling_party).is_none()
                || c.seats.iter().any(|(k, n)| p.party(k).is_none() && *n != 0)
                || !p.parties.iter().all(|x| c.seats.contains_key(&x.id))
            {
                return fail("parties");
            }
            if !p.elections.valid(day) {
                return fail("elections");
            }
            if p.memories.len() > MAX_MEMORIES
                || p.memories.iter().any(|m| m.until <= day || m.amount == 0)
                || p.legitimacy_history.len() > HISTORY_MONTHS
                || p.unrest_history.len() > HISTORY_MONTHS
                || p.records.len() > RECORDS
            {
                return fail("records");
            }
            if let Err(what) = self.society_validate(id) {
                return fail(&what);
            }
        }
        Ok(())
    }
}
