//! Movements for self-rule and independence: who they speak for, which provinces they
//! claim, why people support them and what a government can answer.
//!
//! A movement belongs to a people inside one country and can claim several provinces.
//! Support is worked out from the people in each province (`reasons.rs`) and moves over
//! years; demands climb from rights to autonomy and beyond when they are refused, and
//! fall back when they are met (`course.rs`). `docs/independence-design.md` explains the
//! model, `data/README.md` the opening figures. Every threshold, speed and size here is an
//! AUTHORED GAME VALUE.
mod course;
mod friends;
mod orders;
mod reasons;
mod self_rule_ai;
mod table;
mod tempers;
mod votes;
pub use course::*;
pub use friends::*;
pub use orders::*;
pub use reasons::*;
pub use table::*;
pub use tempers::*;
pub use votes::*;

use super::views::{bps, money_text, name};
use super::*;
use std::collections::BTreeSet;
use tempers::plain_temper;

simple_enum!(
    /// What a movement asks for at present.
    SelfRuleAim {
        Rights => "Cultural rights",
        Autonomy => "Autonomy",
        Federation => "A federal state",
        Independence => "Independence",
    }
);
simple_enum!(
    /// The standing of the people's language in schools, courts and offices.
    LanguageStatus {
        Restricted => "Restricted",
        Tolerated => "Tolerated",
        Regional => "Used in its region",
        Official => "Official",
    }
);
simple_enum!(
    /// How far the people govern their own provinces.
    SelfRuleStatus {
        None => "No self-government",
        Paper => "Autonomy on paper",
        Real => "Own parliament",
        Separate => "Outside the government's control",
    }
);
simple_enum!(
    /// How the authorities treat the movement.
    SelfRulePolicy {
        Lawful => "Let it organise",
        Watched => "Keep it under watch",
        Suppressed => "Suppress it",
    }
);
simple_enum!(
    /// How a claimed province stands.
    ClaimStanding {
        Core => "Clear majority",
        Disputed => "Disputed",
        Homeland => "Homeland, now a minority",
    }
);

/// A demand on the government's desk.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelfRuleDemand {
    pub aim: SelfRuleAim,
    pub made: CampaignDay,
    /// Silence until this day counts as an answer.
    pub expires: CampaignDay,
}
/// The movement of one people in one country.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelfRuleMovement {
    pub id: u64,
    pub people: PeopleId,
    pub country: CountryId,
    pub aim: SelfRuleAim,
    pub since: CampaignDay,
    pub aim_since: CampaignDay,
    /// Wish for self-rule that no law or income explains: history, memory, institutions.
    /// Below zero for a people that feels at home in the state.
    pub will: i32,
    /// Tenths of a percent of the people who support the aim, by province.
    pub support: BTreeMap<String, i32>,
    /// Members, money, press and leaders, 0 through 100.
    pub organisation: i32,
    /// Refusals, arrests and broken promises people remember, 0 through 100.
    pub memory: i32,
    pub language: LanguageStatus,
    pub self_rule: SelfRuleStatus,
    pub policy: SelfRulePolicy,
    /// When the government last changed that; absent while it is as it was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_since: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demand: Option<SelfRuleDemand>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_demand: Option<CampaignDay>,
    /// The government promised an answer to this aim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promised: Option<SelfRuleAim>,
    /// Refusals of the present aim.
    #[serde(default)]
    pub refusals: i32,
    /// A vote on independence that has been called.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vote: Option<SelfRuleVote>,
    /// The last vote that was held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<SelfRuleResult>,
    /// Independence declared without agreement and not yet decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared: Option<CampaignDay>,
    /// How its provinces left the government's hands during the campaign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parted: Option<SelfRuleParting>,
    /// Provinces it runs since then. Those that had separated before run their homeland.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub area: Vec<String>,
    /// Governments that help it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub friends: BTreeMap<CountryId, SelfRuleFriend>,
    #[serde(default = "plain_temper")]
    pub temper: SelfRuleTemper,
    /// When others take over the lead.
    #[serde(default)]
    pub leads_until: CampaignDay,
    /// Percent points of support that come and go with the years.
    #[serde(default)]
    pub tide: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelfRuleParting {
    pub day: CampaignDay,
    /// Whether the government let them go.
    pub agreed: bool,
}
/// Something worth remembering in the history of a movement.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelfRuleRecord {
    pub day: CampaignDay,
    pub country: CountryId,
    pub people: PeopleId,
    pub text: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct IndependenceState {
    /// Number of the newest movement. It is counted apart from the campaign's other
    /// numbers, on which the chance of many unrelated events depends.
    pub last: u64,
    pub movements: Vec<SelfRuleMovement>,
    /// Newest last.
    pub records: Vec<SelfRuleRecord>,
    /// Peoples who recently gave a movement up do not found another before this day.
    pub rest: BTreeMap<String, CampaignDay>,
}
impl IndependenceState {
    /// Saves from before this system read the same as a world without movements.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    fn number(&mut self) -> u64 {
        self.last += 1;
        self.last
    }
    pub fn movement(&self, id: u64) -> Option<&SelfRuleMovement> {
        self.movements.iter().find(|m| m.id == id)
    }
    pub fn within<'a>(
        &'a self,
        country: &'a CountryId,
    ) -> impl Iterator<Item = &'a SelfRuleMovement> + 'a {
        self.movements.iter().filter(move |m| &m.country == country)
    }
}
/// Records kept.
const SELF_RULE_RECORDS: usize = 120;
fn rest_key(country: &CountryId, people: PeopleId) -> String {
    format!("{}:{}", country.0, people.id())
}

impl World {
    pub(in crate::strategy) fn ind(&self) -> &IndependenceState {
        &self.st().independence
    }
    pub(in crate::strategy) fn ind_mut(&mut self) -> &mut IndependenceState {
        &mut self.st_mut().independence
    }
    fn self_rule_mut(&mut self, id: u64) -> Option<&mut SelfRuleMovement> {
        self.ind_mut().movements.iter_mut().find(|m| m.id == id)
    }
    fn note_self_rule(&mut self, m: &SelfRuleMovement, text: &str) {
        let (day, me) = (self.day, self.player.clone());
        let list = &mut self.ind_mut().records;
        list.push(SelfRuleRecord {
            day,
            country: m.country.clone(),
            people: m.people,
            text: with_articles(text),
        });
        while list.len() > SELF_RULE_RECORDS {
            // What happened at home is kept longest.
            let oldest = list.iter().position(|r| r.country != me).unwrap_or(0);
            list.remove(oldest);
        }
    }
    /// Movements that existed when the campaign began, at rest: their support is what the
    /// opening state of things explains.
    pub(in crate::strategy) fn open_self_rule(&mut self) {
        let day = self.day;
        for row in movement_rows() {
            let country = CountryId(row.country.clone());
            let Some(people) = PeopleId::find(&row.people) else {
                continue;
            };
            if !self.st().nations.contains_key(&country) {
                continue;
            }
            let id = self.ind_mut().number();
            let mut m = SelfRuleMovement {
                id,
                people,
                country,
                aim: row.aim,
                since: day,
                aim_since: day,
                will: 0,
                support: BTreeMap::new(),
                organisation: row.organisation,
                memory: row.memory,
                language: row.language,
                self_rule: row.self_rule,
                policy: row.policy,
                policy_since: None,
                demand: None,
                next_demand: Some(CampaignDay::new(day.units() + OPENING_QUIET)),
                promised: None,
                refusals: 0,
                vote: None,
                result: None,
                declared: None,
                parted: None,
                area: vec![],
                friends: BTreeMap::new(),
                temper: plain_temper(),
                leads_until: day,
                tide: 0,
            };
            (m.temper, m.leads_until) = self.choose_temper(&m);
            self.settle_will(&mut m, row.support);
            self.ind_mut().movements.push(m);
            if let Some(war) = &row.war {
                self.open_war(id, war);
            }
        }
    }
    /// The same once more when the economy of the first day has settled how well people live.
    pub(in crate::strategy) fn settle_opening_movements(&mut self) {
        let mut list = std::mem::take(&mut self.ind_mut().movements);
        for m in list.iter_mut().filter(|m| m.since == self.day) {
            let row = movement_rows()
                .iter()
                .find(|r| r.country == m.country.0 && PeopleId::find(&r.people) == Some(m.people));
            if let Some(row) = row {
                (m.will, m.support) = (0, BTreeMap::new());
                self.settle_will(m, row.support);
            }
        }
        self.ind_mut().movements = list;
    }
    pub(in crate::strategy) fn independence_valid(&self) -> Result<(), String> {
        let state = self.st();
        let s = &state.independence;
        let mut seen = BTreeSet::new();
        let ok = s.movements.iter().all(|m| {
            m.id <= s.last
                && seen.insert((m.country.clone(), m.people))
                && state.nations.contains_key(&m.country)
                && [m.organisation, m.memory]
                    .iter()
                    .all(|v| (0..=100).contains(v))
                && (-50..=100).contains(&m.will)
                && m.tide.abs() <= SELF_RULE_TIDE
                && m.support.iter().all(
                    |(p, v)| // Annexed land has people but no profile of its own.
                    (0..=1000).contains(v)
                        && (province_profile(p).is_some()
                            || state.population.provinces.contains_key(p)),
                )
                && m.demand.as_ref().is_none_or(|d| d.expires >= d.made)
                && m.friends
                    .keys()
                    .all(|f| *f != m.country && state.nations.contains_key(f))
                && (m.parted.is_none() || m.self_rule == SelfRuleStatus::Separate)
                && m.area.iter().all(|p| province_profile(p).is_some())
        }) && s.records.iter().all(|r| r.day <= self.day);
        if ok {
            Ok(())
        } else {
            Err("Invalid state of the movements for self-rule".into())
        }
    }
}
