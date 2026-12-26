//! International organisations: members, charters, votes, entry, exit and founding.
//!
//! Membership at the start of 2000 is historical and cited in docs/organisations.md.
//! Strengths, costs, speeds and leanings are AUTHORED GAME VALUES, not measurements.
mod ai;
mod charter;
mod data;
mod effects;
mod entry;
mod home;
mod life;
mod orders;
mod tendencies;
mod union;
mod views;
mod votes;
pub(in crate::strategy) use ai::founding_city;
pub use charter::*;
pub use data::{OrgEmblem, org_opening_status};
pub(in crate::strategy) use data::{founding_members, was_closed};
pub use home::*;
pub use orders::*;
pub use union::*;
pub use views::*;
pub use votes::*;

use super::*;

/// Days between tabling and voting.
pub const ORG_VOTE_DAYS: u32 = 45;
/// Days a parliament or the voters get before they decide.
pub const ORG_HOME_DAYS: u32 = 120;
/// Days members get to ratify a treaty.
pub const ORG_RATIFY_DAYS: u32 = 420;
/// New rules and new members need this long before they work in full.
pub const ORG_SETTLE_DAYS: u32 = 1800;
/// Least time between two treaties that deepen an organisation.
pub const ORG_TREATY_GAP: u32 = 1800;
/// How far a round of lobbying moves a government.
pub const ORG_LOBBY: i32 = 12;
const ORG_LOG: usize = 24;
/// A summit is not a monthly habit.
const ORG_SUMMIT_DAYS: u32 = 180;
const ORG_SUMMIT: i32 = 6;
const ORG_REFUSED_DAYS: u32 = 1080;
pub const ORG_MOTIONS: usize = 3;

simple_enum!(
    /// What an organisation is mainly for.
    OrgField { Security => "Security", Economic => "Economy", Political => "Politics" }
);
simple_enum!(OrgScope {
    World => "Any country",
    Invited => "By invitation only",
    Europe => "European countries",
    Atlantic => "Europe and North America",
    Eurasia => "Former Soviet countries",
    InnerAsia => "Russia, China and their neighbours",
    SoutheastAsia => "Southeast Asian countries",
    SouthAsia => "South Asian countries",
    Pacific => "Countries on the Pacific",
    Arab => "Arab countries",
    Gulf => "Arab monarchies of the Gulf",
    Africa => "African countries",
    WestAfrica => "West African countries",
    SouthernAfrica => "Southern African countries",
    Americas => "American countries",
    SouthAmerica => "South American countries",
    NorthAmerica => "North American countries",
    Muslim => "Countries with a large Muslim population",
    Oil => "Countries that export much oil",
    Industrial => "Leading industrial countries",
    OldEmpire => "Mostly countries with old ties to Britain",
    Unaligned => "Countries outside the great alliances",
});
simple_enum!(
    /// What an applicant has to meet before it is let in.
    OrgCondition {
        OpenGovernment => "Contested elections", Stable => "Stable enough at home",
        AtPeace => "Not at war", SoundMoney => "Prices and debts under control",
    }
);
simple_enum!(OrgStage {
    Applied => "Applied",
    Talks => "In talks",
    Ratifying => "Ratification at home",
});

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrgStanding {
    Full,
    Suspended {
        since: CampaignDay,
    },
    Leaving {
        until: CampaignDay,
        /// Rounds of exit talks held, 0 through 3. Each makes leaving cheaper.
        talks: i32,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgMember {
    /// A major power or a smaller state.
    pub code: String,
    /// Empty for those who were members when the campaign began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined: Option<CampaignDay>,
    pub standing: OrgStanding,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opt_outs: Vec<OrgArticle>,
}
impl OrgMember {
    pub fn full(&self) -> bool {
        self.standing == OrgStanding::Full
    }
    /// Suspended members neither vote nor benefit; those on their way out still do.
    pub fn active(&self) -> bool {
        !matches!(self.standing, OrgStanding::Suspended { .. })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgCandidate {
    pub code: String,
    pub stage: OrgStage,
    pub since: CampaignDay,
    /// Talks completed, in thousandths.
    pub progress: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backers: Vec<CountryId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opponents: Vec<CountryId>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgClause {
    pub article: OrgArticle,
    /// Empty for rules in force when the campaign began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgNote {
    pub day: CampaignDay,
    pub text: String,
}
/// A treaty between the members, waiting for each of them to ratify it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgTreaty {
    /// Empty for the last treaty, the one that founds a federation.
    pub article: Option<OrgArticle>,
    pub until: CampaignDay,
    pub ratified: Vec<String>,
    pub refused: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Organisation {
    pub id: u64,
    /// Short lasting key: "eu", "nato", or "own" for those founded in play.
    pub key: String,
    pub name: String,
    pub short: String,
    pub purpose: String,
    pub field: OrgField,
    pub emblem: OrgEmblem,
    /// Year it was founded.
    pub year: i32,
    /// The day the charter takes effect; empty once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts: Option<CampaignDay>,
    pub scope: OrgScope,
    pub conditions: Vec<OrgCondition>,
    pub charter: Vec<OrgClause>,
    pub rules: BTreeMap<OrgMatter, OrgRule>,
    pub notice_days: u32,
    /// Contributions, 0 through 3.
    pub dues: i32,
    /// How far production is cut back, 0 through 3.
    #[serde(default)]
    pub quota: i32,
    pub members: Vec<OrgMember>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<OrgCandidate>,
    pub chair: Option<String>,
    /// Months in the chair; zero when nobody rotates.
    pub term: u32,
    pub chair_until: Option<CampaignDay>,
    pub cohesion: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub motions: Vec<OrgMotion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub treaty: Option<OrgTreaty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_treaty: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_summit: Option<CampaignDay>,
    /// Set when the members have become one federation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub federal: Option<CampaignDay>,
    /// Turned down, and until when nobody wants to hear of it again.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub refused: BTreeMap<String, CampaignDay>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<OrgNote>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgState {
    /// Older campaigns get the organisations of 2000 on their next day.
    #[serde(default)]
    pub opened: bool,
    pub list: Vec<Organisation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home: Vec<OrgHomeVote>,
    /// Smaller states that have held their first contested elections since 2000.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opened_up: Vec<String>,
}

impl Organisation {
    pub fn member(&self, code: &str) -> Option<&OrgMember> {
        self.members.iter().find(|m| m.code == code)
    }
    fn member_mut(&mut self, code: &str) -> Option<&mut OrgMember> {
        self.members.iter_mut().find(|m| m.code == code)
    }
    pub fn has_member(&self, code: &str) -> bool {
        self.member(code).is_some()
    }
    pub fn active(&self, code: &str) -> bool {
        self.member(code).is_some_and(OrgMember::active)
    }
    pub fn candidate(&self, code: &str) -> Option<&OrgCandidate> {
        self.candidates.iter().find(|c| c.code == code)
    }
    fn candidate_mut(&mut self, code: &str) -> Option<&mut OrgCandidate> {
        self.candidates.iter_mut().find(|c| c.code == code)
    }
    pub fn has(&self, article: OrgArticle) -> bool {
        self.charter.iter().any(|c| c.article == article)
    }
    /// The article is in the charter and this member takes part in it.
    pub fn binds(&self, code: &str, article: OrgArticle) -> bool {
        self.has(article)
            && self
                .member(code)
                .is_some_and(|m| m.active() && !m.opt_outs.contains(&article))
    }
    pub fn rule(&self, matter: OrgMatter) -> OrgRule {
        self.rules
            .get(&matter)
            .copied()
            .unwrap_or(OrgRule::Unanimity)
    }
    pub fn rule_for(&self, kind: &OrgMotionKind) -> OrgRule {
        // Nobody can be voted into a federation, so nobody can veto one either:
        // those who say no stay outside.
        if *kind == OrgMotionKind::Federate {
            OrgRule::Qualified
        } else {
            self.rule(kind.matter())
        }
    }
    /// Close enough that members count one another as partners.
    pub fn close(&self) -> bool {
        self.charter.iter().any(|c| c.article.close())
    }
    pub fn depth(&self) -> i32 {
        self.charter.iter().map(|c| c.article.weight()).sum()
    }
    /// Months of talks an average applicant needs.
    pub fn talk_months(&self) -> i32 {
        let least = if self.has(OrgArticle::TradeRules) {
            96
        } else if self.has(OrgArticle::DefenceClause) {
            if self.key == "own" { 24 } else { 60 }
        } else if self.key == "eu" {
            72
        } else if self.has(OrgArticle::FreeTrade) {
            18
        } else {
            3
        };
        self.depth().min(60).max(least)
    }
    /// Light organisations admit on one vote, without talks.
    pub fn light(&self) -> bool {
        self.talk_months() < 12
    }
    /// The charter has taken effect.
    pub fn in_force(&self) -> bool {
        self.starts.is_none()
    }
    pub fn motion(&self, id: u64) -> Option<&OrgMotion> {
        self.motions.iter().find(|m| m.id == id)
    }
    fn note(&mut self, day: CampaignDay, text: impl Into<String>) {
        self.log.push(OrgNote {
            day,
            text: text.into(),
        });
        if self.log.len() > ORG_LOG {
            self.log.remove(0);
        }
    }
}
/// The active seats of every country: which organisation, whether it is a close one, and
/// whether a close one is in force. Sorted by organisation.
pub(in super::super) struct Seating<'a>(BTreeMap<&'a str, Vec<(usize, bool, bool)>>);
impl Seating<'_> {
    /// The same as `loose_ties` and `close_pair`.
    pub(in super::super) fn shared(&self, a: &str, b: &str) -> (i32, bool) {
        let (mut loose, mut together) = (0, false);
        let (Some(x), Some(y)) = (self.0.get(a), self.0.get(b)) else {
            return (0, false);
        };
        let mut y = y.iter().peekable();
        for (org, close, bound) in x {
            while y.next_if(|s| s.0 < *org).is_some() {}
            if y.peek().is_some_and(|s| s.0 == *org) {
                loose += i32::from(!close);
                together |= bound;
            }
        }
        (loose, together)
    }
}
impl OrgState {
    pub(super) fn opening(content: &Content) -> Self {
        Self {
            opened: true,
            list: data::opening_orgs(content),
            ..Self::default()
        }
    }
    pub fn get(&self, id: u64) -> Option<&Organisation> {
        self.list.iter().find(|o| o.id == id)
    }
    pub fn find(&self, key: &str) -> Option<&Organisation> {
        self.list.iter().find(|o| o.key == key)
    }
    fn get_mut(&mut self, id: u64) -> Option<&mut Organisation> {
        self.list.iter_mut().find(|o| o.id == id)
    }
    pub fn of<'a>(&'a self, code: &'a str) -> impl Iterator<Item = &'a Organisation> {
        self.list.iter().filter(move |o| o.has_member(code))
    }
    /// Partners in at least one organisation that binds its members closely.
    pub fn close_pair(&self, a: &str, b: &str) -> bool {
        self.list
            .iter()
            .any(|o| o.in_force() && o.close() && o.active(a) && o.active(b))
    }
    pub fn loose_ties(&self, a: &str, b: &str) -> i32 {
        self.list
            .iter()
            .filter(|o| !o.close() && o.active(a) && o.active(b))
            .count() as i32
    }
    /// Who sits where, for a caller that asks about every pair of countries.
    pub(in super::super) fn seating(&self) -> Seating<'_> {
        let mut seats: BTreeMap<&str, Vec<(usize, bool, bool)>> = BTreeMap::new();
        for (i, o) in self.list.iter().enumerate() {
            let (close, bound) = (o.close(), o.in_force() && o.close());
            let mut seen = std::collections::BTreeSet::new();
            for m in &o.members {
                // The first entry of a member is the one that counts.
                if seen.insert(m.code.as_str()) && m.active() {
                    seats.entry(&m.code).or_default().push((i, close, bound));
                }
            }
        }
        Seating(seats)
    }
    /// Both take part in this article of one organisation.
    pub fn both(&self, a: &str, b: &str, article: OrgArticle) -> bool {
        self.list
            .iter()
            .any(|o| o.in_force() && o.binds(a, article) && o.binds(b, article))
    }
    /// The members of each free trade area in force who take part in it.
    pub(in crate::strategy) fn free_trade_areas(
        &self,
    ) -> impl Iterator<Item = std::collections::BTreeSet<&str>> {
        let article = OrgArticle::FreeTrade;
        (self.list.iter())
            .filter(move |o| o.in_force() && o.has(article))
            .map(move |o| {
                (o.members.iter())
                    .filter(|m| m.active() && !m.opt_outs.contains(&article))
                    .map(|m| m.code.as_str())
                    .collect()
            })
    }
    pub fn free_trade(&self, a: &str, b: &str) -> bool {
        self.both(a, b, OrgArticle::FreeTrade)
    }
}
impl StatecraftState {
    pub fn share_org(&self, a: &CountryId, b: &CountryId) -> bool {
        self.orgs.close_pair(&a.0, &b.0)
    }
}
