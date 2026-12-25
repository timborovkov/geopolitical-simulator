//! Embassies between the powers, regional embassies in smaller states, and the ladder
//! of diplomatic steps below war.
//!
//! Envoys and embassies are different things. An **envoy** is a travelling negotiator
//! with one job at a time and works month by month. An **embassy** is a house: it stays,
//! has an ambassador, changes how everything else goes, and can be closed in anger.
//!
//! [`OPENING_TIES`] simplifies well-known facts of 1 January 2000 to one level for each
//! pair. Everything else here (talents, prices, odds, which missions count as large) is an
//! AUTHORED GAME VALUE. All ambassadors are invented.
mod monthly;
mod orders;
mod people;
mod troubles;
pub use people::*;
pub(in crate::strategy) use people::{Pool, has_envoys};
pub use troubles::*;

use super::*;
use crate::strategy::views::{bps, name, target_name};

simple_enum!(
    /// The state of relations between two powers, coldest first.
    Ties {
        Severed => "No relations",
        Interests => "Interests sections",
        Charge => "Chargés d'affaires",
        Embassy => "Full embassies",
        Mission => "Large missions",
    }
);
impl Ties {
    pub fn about(self) -> &'static str {
        match self {
            Self::Severed => "No diplomats at all. Messages travel through other governments.",
            Self::Interests => "A few officials work under another country's flag.",
            Self::Charge => "The embassies are open, but no ambassadors have been sent.",
            Self::Embassy => "Ambassadors in both capitals.",
            Self::Mission => "Hundreds of staff: trade, culture and military offices.",
        }
    }
    pub fn raised(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }
    pub fn lowered(self) -> Option<Self> {
        (self as usize).checked_sub(1).map(|i| Self::ALL[i])
    }
    /// Where relations settle, compared with ordinary embassies.
    fn warmth(self) -> i32 {
        match self {
            Self::Severed => -4,
            Self::Interests => -2,
            Self::Charge => -1,
            Self::Embassy => 0,
            Self::Mission => 2,
        }
    }
    /// Points on their answer to treaties and pacts.
    fn treaty(self) -> i32 {
        match self {
            Self::Severed => -60,
            Self::Interests => -12,
            Self::Charge => -4,
            Self::Embassy => 0,
            Self::Mission => 3,
        }
    }
    /// Percent of trade income gained or lost.
    fn trade(self) -> i32 {
        match self {
            Self::Severed => -60,
            Self::Interests => -30,
            Self::Charge => -5,
            Self::Embassy => 0,
            Self::Mission => 8,
        }
    }
    /// Monthly growth of an intelligence network.
    fn cover(self) -> i32 {
        match self {
            Self::Severed => -3,
            Self::Interests => -2,
            Self::Charge => -1,
            Self::Embassy => 0,
            Self::Mission => 1,
        }
    }
}
/// One government's house in another's capital.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Post {
    pub ambassador: Option<Ambassador>,
    /// Set while a full embassy has no ambassador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vacant_since: Option<CampaignDay>,
    /// Called home for consultations until this day at the latest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recalled_until: Option<CampaignDay>,
    /// Rounds of expulsions not yet made good, 0 through [`EMPTY_HOUSE`].
    #[serde(default, skip_serializing_if = "is_none_lost")]
    pub staff_lost: i32,
    /// When the next group of replacements is accredited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restaffed: Option<CampaignDay>,
    /// This government may not summon the host's ambassador, or expel staff, before then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summon_after: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expel_after: Option<CampaignDay>,
}
fn is_none_lost(v: &i32) -> bool {
    *v == 0
}
/// Diplomatic relations between two powers.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Link {
    pub a: CountryId,
    pub b: CountryId,
    pub level: Ties,
    /// The house `a` keeps in the capital of `b`, and the other way round.
    pub a_post: Post,
    pub b_post: Post,
    /// Neither side raises the level again before then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled_until: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_visit: Option<CampaignDay>,
    /// The last expulsion or break between them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_quarrel: Option<CampaignDay>,
}
impl Link {
    pub fn post(&self, owner: &CountryId) -> &Post {
        if owner == &self.a {
            &self.a_post
        } else {
            &self.b_post
        }
    }
    fn post_mut(&mut self, owner: &CountryId) -> &mut Post {
        if owner == &self.a {
            &mut self.a_post
        } else {
            &mut self.b_post
        }
    }
}
/// A large house in a smaller state. Ordinary embassies exist everywhere and are not listed.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegionalEmbassy {
    pub owner: CountryId,
    pub state: String,
    pub since: CampaignDay,
}
/// An answer in kind that a cabinet has already decided on.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Reprisal {
    pub by: CountryId,
    pub against: CountryId,
    pub day: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateVisit {
    pub guest: CountryId,
    pub host: CountryId,
    pub day: CampaignDay,
}
/// What an ambassador learned about the host cabinet this month.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Intention {
    /// If they confront anyone, it will be you, with this.
    Demand(CrisisDemand),
    /// In a crisis with you: whether they would fight rather than fold.
    Resolve { firm: bool },
    /// You are the government they like least.
    Hostile,
    /// They would sign this today.
    WouldSign(Pact),
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmbassyReport {
    pub day: CampaignDay,
    pub intention: Intention,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EmbassyState {
    /// Sorted by (a, b) with a < b. An absent pair keeps ordinary embassies.
    pub links: Vec<Link>,
    /// Sorted by owner, then state.
    pub regional: Vec<RegionalEmbassy>,
    /// Matters on the player's desk.
    pub troubles: Vec<Trouble>,
    pub reprisals: Vec<Reprisal>,
    /// Newest last.
    pub visits: Vec<StateVisit>,
    /// What the player's ambassadors reported this month, by host.
    pub reports: BTreeMap<CountryId, EmbassyReport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_trouble: Option<CampaignDay>,
}
/// A proposal about embassies that waits for the player's answer.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmbassyOffer {
    Raise(Ties),
    Visit,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmbassyOrder {
    /// Ask for the next level of relations.
    Raise {
        target: CountryId,
    },
    /// Step down one level without asking.
    Lower {
        target: CountryId,
    },
    Sever {
        target: CountryId,
    },
    Appoint {
        target: CountryId,
        calling: Calling,
    },
    /// Call the ambassador home for consultations.
    Recall {
        target: CountryId,
    },
    SendBack {
        target: CountryId,
    },
    Expel {
        target: CountryId,
    },
    /// Call in their ambassador to hear a complaint.
    Summon {
        target: CountryId,
    },
    Visit {
        target: CountryId,
    },
    Settle {
        trouble: u64,
        option: usize,
    },
    OpenRegional {
        state: String,
    },
    CloseRegional {
        state: String,
    },
}

/// Expulsions after which a house can no longer work as an embassy.
pub const EMPTY_HOUSE: i32 = 3;
/// Large missions one foreign ministry can run.
pub const MAX_MISSIONS: usize = 4;
/// Hundredths of influence a day for each large mission and each regional embassy.
pub const MISSION_UPKEEP: i32 = 1;
/// How much higher a share settles where a regional embassy stands.
pub const REGIONAL_HOLD: i32 = 8;
/// Extra monthly share for an envoy who can work from a regional embassy.
pub const REGIONAL_HELP: i32 = 1;
pub(super) const RECALL_DAYS: u32 = 180;
/// A vacant embassy is filled by the ministry after this long.
pub const VACANCY_DAYS: u32 = 60;
/// Days before the same pair can hold another state visit, and before a leader travels again.
pub const VISIT_PAIR_DAYS: u32 = 540;
pub const VISIT_REST_DAYS: u32 = 120;
pub(super) const UPKEEP_SOURCE: &str = "Embassy network";

/// Pairs that did not simply keep embassies on 1 January 2000. The levels simplify
/// well-known facts: where one side had an office and the other did not, or where an
/// ambassador covered the country from a neighbour, one level stands for both.
/// `Mission` entries are an authored judgement about size, not a record.
const OPENING_TIES: [(&str, &str, Ties, &str); 24] = [
    (
        "BRA",
        "MMR",
        Ties::Charge,
        "Relations exist, but the ambassadors cover the country from a neighbouring capital.",
    ),
    (
        "BRA",
        "PRK",
        Ties::Severed,
        "No diplomatic relations have ever been established.",
    ),
    (
        "CUB",
        "MMR",
        Ties::Charge,
        "Relations exist, but the ambassadors cover the country from a neighbouring capital.",
    ),
    (
        "CUB",
        "SAU",
        Ties::Charge,
        "Relations exist, but neither keeps a resident ambassador.",
    ),
    (
        "CUB",
        "USA",
        Ties::Interests,
        "No embassies since 1961. Each has kept an interests section in the other capital since 1977.",
    ),
    (
        "DEU",
        "FRA",
        Ties::Mission,
        "One of the closest working relationships between any two governments.",
    ),
    (
        "DEU",
        "PRK",
        Ties::Interests,
        "No full relations yet. Germany keeps an office in Pyongyang under another flag.",
    ),
    (
        "DEU",
        "USA",
        Ties::Mission,
        "A very large mission on both sides since the Cold War.",
    ),
    (
        "FRA",
        "PRK",
        Ties::Severed,
        "France has never established diplomatic relations with the government in Pyongyang.",
    ),
    (
        "GBR",
        "PRK",
        Ties::Severed,
        "No diplomatic relations have been established yet.",
    ),
    (
        "GBR",
        "USA",
        Ties::Mission,
        "Among the largest missions either country runs.",
    ),
    (
        "IRN",
        "MMR",
        Ties::Charge,
        "Relations exist, but the ambassadors cover the country from a neighbouring capital.",
    ),
    (
        "IRN",
        "USA",
        Ties::Interests,
        "Relations were broken in 1980. Switzerland and Pakistan look after each side's interests.",
    ),
    (
        "JPN",
        "PRK",
        Ties::Severed,
        "No diplomatic relations have ever been established.",
    ),
    (
        "JPN",
        "USA",
        Ties::Mission,
        "A very large mission on both sides since the alliance was signed.",
    ),
    (
        "MMR",
        "PRK",
        Ties::Severed,
        "Myanmar broke off relations after the Rangoon bombing of 1983.",
    ),
    (
        "MMR",
        "SAU",
        Ties::Severed,
        "No diplomatic relations have been established yet.",
    ),
    (
        "MMR",
        "USA",
        Ties::Charge,
        "The United States has sent no ambassador since 1990, only a chargé d'affaires.",
    ),
    (
        "MMR",
        "ZAF",
        Ties::Charge,
        "Relations are new, and the ambassadors cover the country from elsewhere.",
    ),
    (
        "PRK",
        "SAU",
        Ties::Severed,
        "No diplomatic relations have ever been established.",
    ),
    (
        "PRK",
        "USA",
        Ties::Severed,
        "The two have never had diplomatic relations. A back channel runs through New York.",
    ),
    (
        "PRK",
        "ZAF",
        Ties::Charge,
        "Relations date from 1998 and neither keeps a resident ambassador.",
    ),
    (
        "GBR",
        "IRN",
        Ties::Embassy,
        "Ambassadors returned to both capitals only in 1999.",
    ),
    (
        "CHN",
        "ZAF",
        Ties::Embassy,
        "Full relations began in 1998, when South Africa moved its embassy from Taipei to Beijing.",
    ),
];
fn opening_entry(a: &CountryId, b: &CountryId) -> Option<(Ties, &'static str)> {
    let (a, b) = if a < b { (a, b) } else { (b, a) };
    OPENING_TIES
        .iter()
        .find(|t| t.0 == a.0 && t.1 == b.0)
        .map(|t| (t.2, t.3))
        .or_else(|| kit_ties(&a.0, &b.0))
}
/// The level of relations on 1 January 2000.
pub fn opening_ties(a: &CountryId, b: &CountryId) -> Ties {
    opening_entry(a, b).map_or(Ties::Embassy, |t| t.0)
}
/// What was special about this pair on 1 January 2000, simplified.
pub fn opening_ties_note(a: &CountryId, b: &CountryId) -> Option<&'static str> {
    opening_entry(a, b).map(|t| t.1)
}

impl EmbassyState {
    pub(super) fn opening(content: &Content) -> Self {
        let Some(rules) = &content.strategy else {
            return Self::default();
        };
        let start = content.start_day().unwrap_or(CampaignDay::new(0));
        let mut ids: Vec<&CountryId> = rules.nations.iter().map(|n| &n.country).collect();
        ids.sort();
        let mut links = vec![];
        let dealings: std::collections::BTreeSet<(&CountryId, &CountryId)> =
            (rules.relations.iter())
                .flat_map(|r| [(&r.a, &r.b), (&r.b, &r.a)])
                .collect();
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                // Two smaller countries without dealings share an ambassador accredited
                // from elsewhere: ordinary relations, but no house to keep.
                if is_world_power(&a.0)
                    && is_world_power(&b.0)
                    && !dealings.contains(&(*a, *b))
                    && opening_entry(a, b).is_none()
                {
                    continue;
                }
                let level = opening_ties(a, b);
                let post = |owner, host| Post {
                    ambassador: (level >= Ties::Embassy)
                        .then(|| opening_ambassador(owner, host, start)),
                    ..Default::default()
                };
                links.push(Link {
                    a: (*a).clone(),
                    b: (*b).clone(),
                    level,
                    a_post: post(a, b),
                    b_post: post(b, a),
                    settled_until: None,
                    next_visit: None,
                    last_quarrel: None,
                });
            }
        }
        Self {
            links,
            ..Default::default()
        }
    }
    fn place(&self, x: &CountryId, y: &CountryId) -> Result<usize, usize> {
        let (a, b) = if x < y { (x, y) } else { (y, x) };
        self.links.binary_search_by(|l| (&l.a, &l.b).cmp(&(a, b)))
    }
    pub fn link(&self, x: &CountryId, y: &CountryId) -> Option<&Link> {
        self.place(x, y).ok().map(|i| &self.links[i])
    }
    fn link_mut(&mut self, x: &CountryId, y: &CountryId) -> &mut Link {
        let i = match self.place(x, y) {
            Ok(i) => i,
            Err(i) => {
                let (a, b) = if x < y { (x, y) } else { (y, x) };
                self.links.insert(
                    i,
                    Link {
                        a: a.clone(),
                        b: b.clone(),
                        level: Ties::Embassy,
                        a_post: Post::default(),
                        b_post: Post::default(),
                        settled_until: None,
                        next_visit: None,
                        last_quarrel: None,
                    },
                );
                i
            }
        };
        &mut self.links[i]
    }
    pub fn level(&self, x: &CountryId, y: &CountryId) -> Ties {
        self.link(x, y).map_or(Ties::Embassy, |l| l.level)
    }
    pub(super) fn missions_by_country(&self) -> BTreeMap<CountryId, i32> {
        let mut count = BTreeMap::new();
        for l in self.links.iter().filter(|l| l.level == Ties::Mission) {
            *count.entry(l.a.clone()).or_insert(0) += 1;
            if l.a != l.b {
                *count.entry(l.b.clone()).or_insert(0) += 1;
            }
        }
        count
    }
    fn missions(&self, id: &CountryId) -> usize {
        self.links
            .iter()
            .filter(|l| l.level == Ties::Mission && (&l.a == id || &l.b == id))
            .count()
    }
    pub fn regional_of<'a>(
        &'a self,
        id: &'a CountryId,
    ) -> impl Iterator<Item = &'a RegionalEmbassy> {
        self.regional.iter().filter(move |r| &r.owner == id)
    }
}

impl World {
    pub(super) fn em(&self) -> &EmbassyState {
        &self.sc().embassies
    }
    pub(super) fn em_mut(&mut self) -> &mut EmbassyState {
        &mut self.sc_mut().embassies
    }
    /// The state of diplomatic relations between two powers.
    pub fn ties(&self, a: &CountryId, b: &CountryId) -> Ties {
        self.strategy
            .as_ref()
            .map_or(Ties::Embassy, |s| s.statecraft.embassies.level(a, b))
    }
    /// The ambassador `owner` has at work in the capital of `host` today.
    pub fn ambassador(&self, owner: &CountryId, host: &CountryId) -> Option<&Ambassador> {
        let link = self
            .strategy
            .as_ref()?
            .statecraft
            .embassies
            .link(owner, host)?;
        let post = link.post(owner);
        post.ambassador
            .as_ref()
            .filter(|_| link.level >= Ties::Embassy && post.recalled_until.is_none())
    }
    fn talent(&self, owner: &CountryId, host: &CountryId) -> Talent {
        self.ambassador(owner, host)
            .map_or_else(Talent::default, |a| a.calling.talent())
    }
    pub fn regional_embassy(&self, owner: &CountryId, code: &str) -> bool {
        self.strategy.as_ref().is_some_and(|s| {
            s.statecraft
                .embassies
                .regional
                .iter()
                .any(|r| &r.owner == owner && r.state == code)
        })
    }
    /// How many regional embassies a foreign ministry can staff.
    pub fn regional_embassy_slots(&self, content: &Content, id: &CountryId) -> usize {
        content
            .strategy
            .as_ref()
            .and_then(|s| s.nation(id))
            .map_or(0, |n| n.envoys.max(0) as usize)
    }

    // ---- What other systems ask of the embassies -----------------------------

    /// Reasons an embassy adds to `to`'s answer when `from` proposes something.
    pub(in crate::strategy) fn embassy_reasons(
        &self,
        from: &CountryId,
        to: &CountryId,
        pact: Option<Pact>,
        answer: &mut Acceptance,
    ) {
        let level = self.ties(from, to);
        answer.add(
            match level {
                Ties::Severed => "No diplomatic relations",
                Ties::Interests => "Only interests sections to talk through",
                Ties::Charge => "No ambassadors between you",
                _ => "The large mission in their capital",
            },
            level.treaty(),
        );
        let talent = self.talent(from, to);
        let defence = matches!(pact, Some(Pact::Alliance | Pact::Nonaggression));
        let points = talent.treaty + if defence { talent.defence } else { 0 };
        if let Some(a) = self.ambassador(from, to) {
            answer.add(format!("Your ambassador, {}", a.name), points);
        }
        if let Some(post) = self.em().link(from, to).map(|l| l.post(from)) {
            if post.recalled_until.is_some() {
                answer.add("Your ambassador was called home", -4);
            }
            answer.add("Your embassy is short of staff", -2 * post.staff_lost);
        }
    }
    /// Nothing can be signed where there is nobody to sign with.
    pub(in crate::strategy) fn embassy_bar(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
    ) -> Result<(), String> {
        if self.ties(from, to) == Ties::Severed {
            return Err(format!(
                "You have no diplomatic relations with {}. Agree on interests sections first.",
                name(content, to)
            ));
        }
        Ok(())
    }
    /// Percent added to the income `id` draws from trade with `with`.
    pub(in crate::strategy) fn embassy_trade(&self, id: &CountryId, with: &CountryId) -> i32 {
        self.ties(id, with).trade() + self.talent(id, with).trade
    }
    /// What the embassies add to where a relationship settles. The state of relations in
    /// January 2000 is already part of the shared history, so only change counts.
    pub(super) fn embassy_warmth(&self, a: &CountryId, b: &CountryId) -> i32 {
        self.ties(a, b).warmth() - opening_ties(a, b).warmth()
            + self.talent(a, b).warmth
            + self.talent(b, a).warmth
    }
    /// Points a month by which old grievances between two governments fade sooner.
    pub(super) fn embassy_calm(&self, a: &CountryId, b: &CountryId) -> i32 {
        i32::from(self.ties(a, b) == Ties::Mission)
            + self.talent(a, b).calm
            + self.talent(b, a).calm
    }
    /// Monthly growth an embassy lends a network, with its label.
    pub(super) fn embassy_cover(&self, owner: &CountryId, host: &CountryId) -> (String, i32) {
        let level = self.ties(owner, host);
        let label = match level {
            Ties::Severed => "No embassy to hide behind",
            Ties::Interests | Ties::Charge => "Only a small office to work from",
            _ => "The embassy and its ambassador",
        };
        let lost = self
            .em()
            .link(owner, host)
            .map_or(0, |l| l.post(owner).staff_lost);
        (
            label.into(),
            level.cover() + self.talent(owner, host).cover - lost,
        )
    }
    /// How much higher a share settles because of a regional embassy.
    pub(in crate::strategy) fn regional_hold(&self, owner: &CountryId, code: &str) -> i32 {
        if self.regional_embassy(owner, code) {
            REGIONAL_HOLD
        } else {
            0
        }
    }
    pub(in crate::strategy) fn regional_help(&self, owner: &CountryId, code: &str) -> i32 {
        if self.regional_embassy(owner, code) {
            REGIONAL_HELP
        } else {
            0
        }
    }
    pub(super) fn embassy_effects(
        &self,
        id: &CountryId,
        missions: i32,
        wanted: &mut Vec<(&'static str, EffectKind, i32)>,
    ) {
        let regional = self.em().regional_of(id).count() as i32;
        wanted.push((UPKEEP_SOURCE, EffectKind::Income, -regional));
        wanted.push((
            UPKEEP_SOURCE,
            EffectKind::InfluenceGain,
            -MISSION_UPKEEP * (regional + missions),
        ));
    }
    /// Everything `owner`'s house in `host` does today, as (what, good or bad).
    pub fn embassy_work(&self, owner: &CountryId, host: &CountryId) -> Vec<(String, bool)> {
        let mut work = vec![];
        let mut add = |text: String, good: bool| work.push((text, good));
        let mut answer = Acceptance::default();
        self.embassy_reasons(owner, host, None, &mut answer);
        let level = self.ties(owner, host);
        if level == Ties::Severed {
            add("No treaties or pacts can be signed".into(), false);
        } else if answer.score() != 0 {
            add(
                format!("{:+} to their answer on treaties", answer.score()).replace('-', "−"),
                answer.score() > 0,
            );
        }
        let talent = self.talent(owner, host);
        if talent.defence > 0 {
            add(
                format!(
                    "+{} more on alliances and non-aggression pacts",
                    talent.defence
                ),
                true,
            );
        }
        let trade = self.embassy_trade(owner, host);
        if trade != 0 {
            add(
                format!("{trade:+}% income from a trade agreement").replace('-', "−"),
                trade > 0,
            );
        }
        let cover = self.embassy_cover(owner, host).1;
        if cover != 0 {
            add(
                format!("{cover:+} a month for your network there").replace('-', "−"),
                cover > 0,
            );
        }
        let warmth = self.embassy_warmth(owner, host);
        if warmth != 0 {
            add(
                format!(
                    "Relations settle {} point{} {}",
                    warmth.abs(),
                    if warmth.abs() == 1 { "" } else { "s" },
                    if warmth > 0 { "warmer" } else { "colder" }
                ),
                warmth > 0,
            );
        }
        let calm = self.embassy_calm(owner, host);
        if calm > 0 {
            add(
                format!("Old grievances fade {calm} points a month sooner")
                    .replace("1 points", "1 point"),
                true,
            );
        }
        let warning = self.warning_chance(owner, host);
        add(
            if warning > 0 {
                format!("{warning}% chance each month to learn what the cabinet intends")
            } else {
                "No warning of what the cabinet intends".into()
            },
            warning > 0,
        );
        work
    }
    /// Percent chance each month that the embassy reads the host cabinet correctly.
    pub fn warning_chance(&self, owner: &CountryId, host: &CountryId) -> i32 {
        let base = self.talent(owner, host).warning;
        if base == 0 {
            return 0;
        }
        let lost = self
            .em()
            .link(owner, host)
            .map_or(0, |l| l.post(owner).staff_lost);
        let large = self.ties(owner, host) == Ties::Mission;
        (base + if large { 15 } else { 0 } - 10 * lost).clamp(5, 95)
    }
    /// Diplomats leave, papers burn. War ends every form of relations.
    pub(in crate::strategy) fn sever_ties(&mut self, x: &CountryId, y: &CountryId) {
        let day = self.day;
        let state = self.em_mut();
        let link = state.link_mut(x, y);
        let had = link.level;
        link.level = Ties::Severed;
        link.a_post = Post::default();
        link.b_post = Post::default();
        link.settled_until = None;
        link.next_visit = None;
        link.last_quarrel = Some(day);
        let pair = |a: &CountryId, b: &CountryId| (a == x && b == y) || (a == y && b == x);
        state.troubles.retain(|t| !pair(&t.owner, &t.host));
        state.reprisals.retain(|r| !pair(&r.by, &r.against));
        state.reports.remove(x);
        state.reports.remove(y);
        let player = self.player.clone();
        if x == &player || y == &player {
            let other = if x == &player { y } else { x };
            self.sc_mut()
                .offers
                .retain(|o| &o.from != other || !matches!(o.kind, StatecraftOfferKind::Embassy(_)));
            if had >= Ties::Charge {
                self.event(
                    &player,
                    false,
                    "The embassy burns its papers. Your diplomats are on the last flight home.",
                );
            }
        }
    }
    pub(super) fn embassy_validate(&self, content: &Content) -> Result<(), String> {
        let state = self.st();
        let e = &state.statecraft.embassies;
        let fail = |what: &str| Err(format!("Invalid embassy state: {what}"));
        let known = |c: &CountryId| state.nations.contains_key(c);
        let today = self.day.units();
        let near = |d: &Option<CampaignDay>, span: u32| d.is_none_or(|d| d.units() <= today + span);
        let post = |p: &Post, level: Ties| {
            (0..EMPTY_HOUSE).contains(&p.staff_lost)
                && (level >= Ties::Embassy
                    || p.ambassador.is_none()
                        && p.vacant_since.is_none()
                        && p.recalled_until.is_none())
                && (p.recalled_until.is_none() || p.ambassador.is_some())
                && (p.vacant_since.is_none() || p.ambassador.is_none())
                && p.ambassador
                    .as_ref()
                    .is_none_or(|a| !a.name.is_empty() && a.since.units() <= today)
                && p.vacant_since.is_none_or(|d| d.units() <= today)
                && near(&p.recalled_until, RECALL_DAYS)
                && near(&p.restaffed, 400)
                && near(&p.summon_after, 400)
                && near(&p.expel_after, 400)
        };
        if e.links
            .windows(2)
            .any(|w| (&w[0].a, &w[0].b) >= (&w[1].a, &w[1].b))
            || e.links.iter().any(|l| {
                l.a >= l.b
                    || !known(&l.a)
                    || !known(&l.b)
                    || !post(&l.a_post, l.level)
                    || !post(&l.b_post, l.level)
                    || l.level != Ties::Severed && state.at_war(&l.a, &l.b)
                    || !near(&l.settled_until, 720)
                    || !near(&l.next_visit, VISIT_PAIR_DAYS)
                    || l.last_quarrel.is_some_and(|d| d.units() > today)
            })
        {
            return fail("relations");
        }
        if e.regional
            .windows(2)
            .any(|w| (&w[0].owner, &w[0].state) >= (&w[1].owner, &w[1].state))
            || e.regional.iter().any(|r| {
                !state.minors.contains_key(&r.state)
                    || r.since.units() > today
                    || e.regional_of(&r.owner).count()
                        > self.regional_embassy_slots(content, &r.owner)
            })
        {
            return fail("regional embassies");
        }
        if e.troubles.iter().any(|t| {
            t.id >= state.next_id
                || !known(&t.owner)
                || !known(&t.host)
                || t.owner == t.host
                || (t.owner != self.player && t.host != self.player)
                || t.expires.units() <= today
        }) || e.reprisals.iter().any(|r| {
            !known(&r.by) || !known(&r.against) || r.by == r.against || r.by == self.player
        }) || e.visits.iter().any(|v| !known(&v.guest) || !known(&v.host))
            || e.reports
                .iter()
                .any(|(c, r)| !known(c) || r.day.units() > today)
            || e.last_trouble.is_some_and(|d| d.units() > today)
        {
            return fail("incidents");
        }
        Ok(())
    }
}
