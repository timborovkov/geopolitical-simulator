//! Motions inside an organisation: who stands where, why, and what follows.
use super::super::super::views::{name, target_name};
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrgMotionKind {
    /// Start talks with an applicant.
    OpenTalks {
        code: String,
    },
    /// Take an applicant in.
    Admit {
        code: String,
    },
    Suspend {
        code: String,
    },
    Restore {
        code: String,
    },
    Expel {
        code: String,
    },
    AddArticle {
        article: OrgArticle,
    },
    DropArticle {
        article: OrgArticle,
    },
    SetRule {
        matter: OrgMatter,
        rule: OrgRule,
    },
    Sanction {
        target: CountryId,
    },
    Dues {
        level: i32,
    },
    Quota {
        cut: i32,
    },
    Chair {
        code: String,
    },
    Dissolve,
    Federate,
}
impl OrgMotionKind {
    pub fn matter(&self) -> OrgMatter {
        match self {
            Self::OpenTalks { .. } | Self::Admit { .. } => OrgMatter::Admission,
            Self::Suspend { .. } | Self::Restore { .. } | Self::Expel { .. } => {
                OrgMatter::Suspension
            }
            Self::AddArticle { .. }
            | Self::DropArticle { .. }
            | Self::SetRule { .. }
            | Self::Dissolve
            | Self::Federate => OrgMatter::Charter,
            Self::Sanction { .. } => OrgMatter::Sanctions,
            Self::Dues { .. } | Self::Quota { .. } => OrgMatter::Budget,
            Self::Chair { .. } => OrgMatter::Chair,
        }
    }
    /// The country the motion is about, if any.
    pub fn subject(&self) -> Option<&str> {
        match self {
            Self::OpenTalks { code }
            | Self::Admit { code }
            | Self::Suspend { code }
            | Self::Restore { code }
            | Self::Expel { code }
            | Self::Chair { code } => Some(code),
            Self::Sanction { target } => Some(&target.0),
            _ => None,
        }
    }
    pub fn title(&self, content: &Content) -> String {
        let who = |c: &str| target_name(content, c);
        match self {
            Self::OpenTalks { code } => format!("Open entry talks with {}", who(code)),
            Self::Admit { code } => format!("Admit {}", who(code)),
            Self::Suspend { code } => format!("Suspend {}", who(code)),
            Self::Restore { code } => format!("Give {} its seat back", who(code)),
            Self::Expel { code } => format!("Expel {}", who(code)),
            Self::AddArticle { article } => {
                format!("Add to the charter: {}", article.label().to_lowercase())
            }
            Self::DropArticle { article } => {
                format!(
                    "Strike from the charter: {}",
                    article.label().to_lowercase()
                )
            }
            Self::SetRule { matter, rule } => {
                format!("{}: {}", matter.label(), rule.label().to_lowercase())
            }
            Self::Sanction { target } => format!("Sanctions against {}", who(&target.0)),
            Self::Dues { level } => {
                format!("Contributions: {}", org_dues_text(*level).to_lowercase())
            }
            Self::Quota { cut } => format!("Oil production: {}", org_quota_text(*cut)),
            Self::Chair { code } => format!("{} takes the chair", who(code)),
            Self::Dissolve => "Dissolve the organisation".into(),
            Self::Federate => "Become one federation".into(),
        }
    }
    pub fn icon(&self) -> &'static str {
        match self {
            Self::OpenTalks { .. } | Self::Admit { .. } => "users_three",
            Self::Suspend { .. } | Self::Expel { .. } => "x_circle",
            Self::Restore { .. } => "handshake",
            Self::AddArticle { article } | Self::DropArticle { article } => article.icon(),
            Self::SetRule { .. } => "scales",
            Self::Sanction { .. } => "prohibit",
            Self::Dues { .. } => "coins",
            Self::Quota { .. } => "drop",
            Self::Chair { .. } => "crown",
            Self::Dissolve => "x_circle",
            Self::Federate => "crown",
        }
    }
}
pub fn org_dues_text(level: i32) -> &'static str {
    match level {
        0 => "None",
        1 => "Small",
        2 => "Large",
        _ => "Very large",
    }
}
pub fn org_quota_text(cut: i32) -> &'static str {
    match cut {
        0 => "as much as each likes",
        1 => "a small cut",
        2 => "a large cut",
        _ => "a very large cut",
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgMotion {
    pub id: u64,
    pub kind: OrgMotionKind,
    /// Empty when the organisation's own office brings it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sponsor: Option<String>,
    pub vote_on: CampaignDay,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pressure: BTreeMap<String, i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lobbied: Vec<(CountryId, String)>,
    /// The player's instructions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ballot: Option<Ballot>,
}
/// One member's position on a motion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrgSeat {
    pub code: String,
    pub ballot: Ballot,
    pub weight: i32,
    pub reasons: Acceptance,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrgTally {
    pub rule: OrgRule,
    pub seats: Vec<OrgSeat>,
    pub yes: i32,
    pub no: i32,
    pub abstain: i32,
    /// Percent of all weight that votes yes.
    pub yes_weight: i32,
    pub no_weight: i32,
    pub passes: bool,
}
/// From here a government votes no, and from here yes.
const NO_AT: i32 = -8;
const YES_AT: i32 = 4;

impl World {
    /// Size of an economy on a square-root scale. Comparable for powers and small states.
    pub(super) fn org_mass(&self, content: &Content, code: &str) -> i64 {
        let id = CountryId(code.into());
        if self.countries.contains_key(&id) {
            i64::from(self.gdp(content, &id).max(1).unsigned_abs().isqrt() as u32)
        } else {
            let w = i64::from(
                content
                    .strategy
                    .as_ref()
                    .and_then(|s| s.minor(code))
                    .map_or(1, |m| m.weight),
            );
            13 * w * w
        }
    }
    pub fn org_weight(&self, content: &Content, code: &str) -> i32 {
        1 + (self.org_mass(content, code) / 100) as i32
    }
    /// What one country thinks of another, whatever their size, from −100 to 100.
    pub fn org_regard(&self, content: &Content, a: &str, b: &str) -> i32 {
        let state = self.st();
        let (x, y) = (CountryId(a.into()), CountryId(b.into()));
        let sore = if data::quarrel(a, b) { -60 } else { 0 };
        let (major_a, major_b) = (
            state.nations.contains_key(&x),
            state.nations.contains_key(&y),
        );
        if major_a && major_b {
            return state.opinion(&x, &y);
        }
        if major_a || major_b {
            let (power, small) = if major_a { (&x, b) } else { (&y, a) };
            let Some(m) = state.minors.get(small) else {
                return 0;
            };
            if self.holder_of(small).is_some_and(|h| &h.0 == power) {
                return -60;
            }
            let share = m.influence.get(power).copied().unwrap_or(0);
            let sphere = match &m.sphere {
                Some(s) if s == power => 20,
                Some(s) => state.opinion(s, power) / 4,
                None => 0,
            };
            return (6 + share + sphere + sore).clamp(-100, 100);
        }
        let (Some(m), Some(n)) = (state.minors.get(a), state.minors.get(b)) else {
            return 0;
        };
        let rules = content.strategy.as_ref();
        let region = |c: &str| rules.and_then(|r| r.minor(c)).map(|p| &p.region);
        let near = if region(a) == region(b) { 12 } else { 0 };
        let camp = match (&m.sphere, &n.sphere) {
            (Some(p), Some(q)) if p == q => 14,
            (Some(p), Some(q)) => state.opinion(p, q) / 6,
            _ => 0,
        };
        (8 + near + camp + sore).clamp(-100, 100)
    }
    /// How far a country likes to go in sharing power, from −20 to 15.
    pub fn org_eagerness(&self, org: &Organisation, code: &str) -> i32 {
        data::eagerness(&org.key, code)
            .unwrap_or_else(|| self.fixed_draw(&format!("org-eager:{}:{code}", org.id), 17) - 8)
    }
    /// Size of economy from which a member pays more than it gets: the richest quarter.
    fn org_payer_line(&self, content: &Content, org: &Organisation) -> i64 {
        let masses: Vec<i64> = (org.members.iter())
            .map(|m| self.org_mass(content, &m.code))
            .collect();
        Self::payer_line(org, &masses)
    }
    pub(super) fn payer_line(org: &Organisation, masses: &[i64]) -> i64 {
        let mut all: Vec<i64> = (org.members.iter().zip(masses))
            .filter(|(m, _)| m.active())
            .map(|(_, v)| *v)
            .collect();
        all.sort_unstable_by(|a, b| b.cmp(a));
        let last = org.members.len().div_ceil(4).min(all.len());
        last.checked_sub(1).map_or(0, |i| all[i])
    }
    /// The country pays more into the common purse than it gets out.
    pub fn org_pays(&self, content: &Content, org: &Organisation, code: &str) -> bool {
        self.org_mass(content, code) >= self.org_payer_line(content, org)
    }
    pub(super) fn org_open_government(&self, content: &Content, code: &str) -> bool {
        let id = CountryId(code.into());
        if self.countries.contains_key(&id) {
            self.is_competitive(content, &id)
        } else {
            !data::was_closed(code) || self.sc().orgs.opened_up.iter().any(|c| c == code)
        }
    }
    /// The entry conditions, and whether this country meets each today.
    pub fn org_conditions(
        &self,
        content: &Content,
        org: &Organisation,
        code: &str,
    ) -> Vec<(OrgCondition, bool)> {
        let state = self.st();
        let id = CountryId(code.into());
        org.conditions
            .iter()
            .map(|c| {
                let met = match c {
                    OrgCondition::OpenGovernment => self.org_open_government(content, code),
                    OrgCondition::Stable => state.minors.get(code).map_or_else(
                        || self.countries.get(&id).is_some_and(|c| c.approval >= 30),
                        |m| m.stability >= 48,
                    ),
                    OrgCondition::AtPeace => {
                        state.wars_of(&id).next().is_none() && self.holder_of(code).is_none()
                    }
                    OrgCondition::SoundMoney => {
                        !state.nations.contains_key(&id)
                            || self
                                .finance_state()
                                .and_then(|f| f.nations.get(&id))
                                .is_none_or(|p| p.inflation <= 800)
                                && self.debt_share(content, &id) <= 11_000
                    }
                };
                (*c, met)
            })
            .collect()
    }
    /// Where one member stands on a motion, with every reason.
    pub fn org_stance(
        &self,
        content: &Content,
        org: &Organisation,
        motion: &OrgMotion,
        code: &str,
    ) -> Acceptance {
        let line = self.org_payer_line(content, org);
        self.org_stance_at(content, org, motion, code, line)
    }
    fn org_stance_at(
        &self,
        content: &Content,
        org: &Organisation,
        motion: &OrgMotion,
        code: &str,
        line: i64,
    ) -> Acceptance {
        use OrgMotionKind as K;
        let pays = |c: &str| self.org_mass(content, c) >= line;
        let state = self.st();
        let mut a = Acceptance::default();
        if motion.sponsor.as_deref() == Some(code) {
            a.add("Its own proposal", 100);
            return a;
        }
        let who = |c: &str| target_name(content, c);
        let eager = self.org_eagerness(org, code);
        let bond = (org.cohesion - 50) / 5;
        match &motion.kind {
            K::OpenTalks { code: c } | K::Admit { code: c } => {
                a.add("A bigger circle", if org.key == "eu" { 20 } else { 14 });
                a.add(
                    format!("How it gets on with {}", who(c)),
                    self.org_regard(content, code, c) / 3,
                );
                a.add("Confidence in the organisation", bond);
                let unmet = self
                    .org_conditions(content, org, c)
                    .iter()
                    .filter(|x| !x.1)
                    .count() as i32;
                let step = if matches!(motion.kind, K::Admit { .. }) {
                    16
                } else {
                    8
                };
                a.add("Entry conditions not met", -step * unmet);
                a.add(
                    "Doubts among its own voters",
                    (eager / 3).min(0) - data::doubt(&org.key, c, life::theme_year(self.day)),
                );
                if !org.light() {
                    let fresh = org
                        .members
                        .iter()
                        .filter(|m| {
                            m.joined
                                .is_some_and(|d| self.day.units() < d.units() + 1080)
                        })
                        .count() as i32;
                    a.add("Last newcomers still settling in", -fresh.min(12));
                }
                if org.has(OrgArticle::SingleMarket) {
                    // Every newcomer makes it harder to agree on anything.
                    let many = org.members.iter().filter(|m| m.active()).count() as i32;
                    a.add(
                        "Hard enough to agree already",
                        -((many - 20).max(0) * 3 / 2),
                    );
                }
                if org.has(OrgArticle::CommonBudget) && !pays(c) && pays(code) {
                    a.add("Will have to pay for it", -6);
                }
                if !data::in_scope(content, org.scope, c) && org.scope != OrgScope::Invited {
                    a.add("Not the part of the world it is for", -30);
                }
                if let Some(cand) = org.candidate(c) {
                    for (list, sign) in [(&cand.backers, 1), (&cand.opponents, -1)] {
                        for b in list.iter().filter(|b| b.0 != code) {
                            let v = (4 + self.org_regard(content, code, &b.0) / 7).clamp(0, 14);
                            a.add(
                                format!(
                                    "{} speaks {} it",
                                    name(content, b),
                                    if sign > 0 { "for" } else { "against" }
                                ),
                                sign * v,
                            );
                        }
                    }
                }
            }
            K::Suspend { code: c } | K::Expel { code: c } => {
                a.add("Reluctance to expel a member", -16);
                let all: i64 = org
                    .members
                    .iter()
                    .map(|m| self.org_mass(content, &m.code))
                    .sum();
                let share = self.org_mass(content, c) * 100 / all.max(1);
                a.add(
                    "Too big to leave outside",
                    -((share - 25).max(0) as i32).min(45),
                );
                self.org_grounds(content, org, c)
                    .into_iter()
                    .for_each(|(t, v)| a.add(t, v));
                a.add(
                    format!("How it gets on with {}", who(c)),
                    -self.org_regard(content, code, c) / 3,
                );
            }
            K::Restore { code: c } => {
                let grounds: i32 = self.org_grounds(content, org, c).iter().map(|g| g.1).sum();
                a.add("Better inside than outside", 12);
                a.add("The reasons for it still stand", -grounds);
                a.add(
                    format!("How it gets on with {}", who(c)),
                    self.org_regard(content, code, c) / 4,
                );
            }
            K::AddArticle { article } => {
                a.add("Working together pays", 12);
                a.add(
                    "How far it likes to go",
                    eager * if article.deep() { 3 } else { 2 } / 2,
                );
                a.add("Freedom given up", -article.weight() / 2);
                if article.deep() && ORG_LADDER.iter().skip(4).any(|x| x == article) {
                    // Voters get used to a shared state over a generation.
                    let years = (life::theme_year(self.day) - 2000).max(0);
                    a.add("Voters are wary of a shared state", -(24 - years).max(0));
                }
                a.add(
                    "Not what it was founded for",
                    if article.strange_to(org.field) {
                        -18
                    } else {
                        0
                    },
                );
                if org.scope == OrgScope::Invited
                    && org.key != "own"
                    && !org.has(OrgArticle::FreeTrade)
                {
                    a.add("The leaders come to talk", -20);
                }
                if !org.close()
                    && !org.has(OrgArticle::FreeTrade)
                    && article.weight() >= 4
                    && org.key != "own"
                {
                    a.add("A meeting place, not a government", -14);
                }
                a.add(
                    "Hard to agree among so many",
                    -((org.members.len() as i32 - 30).max(0) / 4).min(20),
                );
                a.add(
                    format!("Cohesion against the {} this needs", article.cohesion()),
                    (org.cohesion - article.cohesion()) / 2,
                );
                if *article == OrgArticle::ClimateTreaty && self.is_power(code) {
                    let id = CountryId(code.into());
                    a.add(
                        "Its own view of carbon limits",
                        (self.carbon_score(&id) - 4).clamp(-24, 16),
                    );
                }
                if *article == OrgArticle::HumanRights && !self.org_open_government(content, code) {
                    a.add("It would be the first to break it", -60);
                }
                if matches!(
                    article,
                    OrgArticle::CommonBudget
                        | OrgArticle::FiscalUnion
                        | OrgArticle::DevelopmentBank
                ) {
                    let pays = pays(code);
                    a.add(
                        if pays {
                            "Will have to pay for it"
                        } else {
                            "Money from the richer members"
                        },
                        if pays { -8 } else { 10 },
                    );
                }
                a.add(
                    "May stay out itself",
                    if article.may_opt_out() { 16 } else { 0 },
                );
                if matches!(
                    article,
                    OrgArticle::DefenceClause | OrgArticle::CommonDefence
                ) {
                    a.add("A dangerous world", (state.tension - 25) / 4);
                }
            }
            K::DropArticle { article } => {
                a.add("Used to it by now", -14);
                a.add("How far it likes to go", -eager);
                a.add("Freedom regained", article.weight() / 3);
                a.add("Cohesion", (45 - org.cohesion) / 3);
            }
            K::SetRule { rule, matter } => {
                let ease = |r: OrgRule| match r {
                    OrgRule::Unanimity => 0,
                    OrgRule::Qualified => 1,
                    OrgRule::Majority | OrgRule::Weighted => 2,
                    OrgRule::Leader => 4,
                };
                let looser = ease(*rule) - ease(org.rule(*matter));
                a.add("Quicker decisions", 4 * looser.max(0));
                a.add(
                    "Loses its veto",
                    if org.rule(*matter) == OrgRule::Unanimity {
                        -10
                    } else {
                        0
                    },
                );
                a.add(
                    "Keeps a veto",
                    if *rule == OrgRule::Unanimity { 8 } else { 0 },
                );
                a.add("How far it likes to go", eager * looser.signum());
                a.add("Confidence in the organisation", bond);
                if matches!(rule, OrgRule::Weighted) {
                    let big = pays(code);
                    a.add(
                        if big {
                            "A big voice for a big country"
                        } else {
                            "Small countries would count for little"
                        },
                        if big { 12 } else { -16 },
                    );
                }
                if *rule == OrgRule::Leader {
                    a.add("One country would decide for all", -24);
                }
            }
            K::Sanction { target } => {
                a.add("Sanctions hurt both sides", -10);
                a.add(
                    format!("How it gets on with {}", who(&target.0)),
                    -self.org_regard(content, code, &target.0) / 2,
                );
                a.add(
                    format!("Infamy of {}", who(&target.0)),
                    self.infamy(target) / 2,
                );
                let aggressor = state.wars.iter().any(|w| &w.attacker == target)
                    || self.th().campaigns.iter().any(|c| &c.actor == target);
                a.add(
                    "It is waging a war of its own making",
                    if aggressor { 20 } else { 0 },
                );
            }
            K::Dues { level } => {
                let up = (level - org.dues).signum();
                let pays = pays(code);
                a.add(
                    if pays {
                        "Pays in more than it gets out"
                    } else {
                        "Gets out more than it pays in"
                    },
                    up * if pays { -9 } else { 14 },
                );
                a.add("How far it likes to go", up * eager);
                a.add("Confidence in the organisation", up * bond);
                a.add("Things work as they are", -3);
            }
            K::Quota { cut } => {
                let up = (cut - org.quota).signum();
                let price = self.st().industry.prices[Good::Oil.index()];
                a.add(
                    if price < 10_000 {
                        "Oil is cheap"
                    } else {
                        "Oil is dear"
                    },
                    up * ((10_000 - price) / 250).clamp(-24, 24),
                );
                let steady = state.minors.get(code).map_or(60, |m| m.stability);
                a.add("Needs the money today", up * (steady - 60).min(0) / 4);
                a.add("Trusts the others to keep to it", up * bond);
                a.add("Oil sales pay the bills", up * 4);
            }
            K::Chair { code: c } => {
                a.add("Somebody has to do it", 6);
                a.add(
                    format!("How it gets on with {}", who(c)),
                    self.org_regard(content, code, c) / 2,
                );
            }
            K::Dissolve => {
                a.add("What has been built", -30 - org.depth().min(40) / 2);
                a.add(
                    "Little left to hold it together",
                    (45 - org.cohesion).max(0),
                );
            }
            K::Federate => {
                a.add("Loss of national independence", -30);
                a.add("May stay out itself", 16);
                a.add("How far it likes to go", eager * 2);
                a.add("Cohesion against the 80 this needs", org.cohesion - 80);
                a.add("A generation of living together", (org.depth() - 60) / 3);
                a.add("A dangerous world", (state.tension - 30) / 4);
            }
        }
        if let Some(s) = &motion.sponsor {
            a.add(
                format!("{} asks for it", who(s)),
                (self.org_regard(content, code, s) / 8).clamp(-8, 8),
            );
        }
        a.add(
            "Arguments made in its capital",
            motion.pressure.get(code).copied().unwrap_or(0),
        );
        a
    }
    /// What can be held against a member.
    pub(super) fn org_grounds(
        &self,
        content: &Content,
        org: &Organisation,
        code: &str,
    ) -> Vec<(String, i32)> {
        let id = CountryId(code.into());
        let state = self.st();
        let mut out = vec![];
        if org.has(OrgArticle::HumanRights)
            && state.nations.contains_key(&id)
            && !self.is_competitive(content, &id)
        {
            out.push(("No contested elections".to_string(), 50));
        }
        if org.has(OrgArticle::HumanRights) && self.bondage_weight(code) > 0 {
            out.push((
                "Forced labour".to_string(),
                20 + self.bondage_weight(code) * 4,
            ));
        }
        if state.nations.contains_key(&id) {
            if self.infamy(&id) >= WARY_AT {
                out.push(("Its infamy".into(), self.infamy(&id) / 2));
            }
            let attacks = |x: &str| {
                state
                    .wars
                    .iter()
                    .any(|w| w.attacker == id && w.defender.0 == x)
                    || self
                        .th()
                        .campaigns
                        .iter()
                        .any(|c| c.actor == id && c.target == x)
            };
            if org.members.iter().any(|m| attacks(&m.code)) {
                out.push(("It attacks another member".into(), 60));
            } else if state.wars.iter().any(|w| w.attacker == id) {
                out.push(("It started a war".into(), 14));
            }
        }
        out
    }
    pub fn org_voters<'a>(&self, org: &'a Organisation, kind: &OrgMotionKind) -> Vec<&'a str> {
        org.members
            .iter()
            .filter(|m| m.full() && self.holder_of(&m.code).is_none())
            .map(|m| m.code.as_str())
            // Nobody judges its own case; an elected chair may vote for itself.
            .filter(|c| kind.subject() != Some(c) || matches!(kind, OrgMotionKind::Chair { .. }))
            .collect()
    }
    /// Count the members as they stand today.
    pub fn org_tally(&self, content: &Content, org: &Organisation, motion: &OrgMotion) -> OrgTally {
        let rule = org.rule_for(&motion.kind);
        let mut t = OrgTally {
            rule,
            seats: vec![],
            yes: 0,
            no: 0,
            abstain: 0,
            yes_weight: 0,
            no_weight: 0,
            passes: false,
        };
        let (mut yes, mut no, mut all) = (0, 0, 0);
        let line = self.org_payer_line(content, org);
        for code in self.org_voters(org, &motion.kind) {
            let reasons = self.org_stance_at(content, org, motion, code, line);
            let ballot = if code == self.player.0 && motion.sponsor.as_deref() != Some(code) {
                motion.ballot.unwrap_or(Ballot::Abstain)
            } else {
                match reasons.score() {
                    v if v <= NO_AT => Ballot::No,
                    v if v >= YES_AT => Ballot::Yes,
                    _ => Ballot::Abstain,
                }
            };
            let weight = self.org_weight(content, code);
            all += weight;
            match ballot {
                Ballot::Yes => {
                    t.yes += 1;
                    yes += weight;
                }
                Ballot::No => {
                    t.no += 1;
                    no += weight;
                }
                Ballot::Abstain => t.abstain += 1,
            }
            t.seats.push(OrgSeat {
                code: code.into(),
                ballot,
                weight,
                reasons,
            });
        }
        t.yes_weight = yes * 100 / all.max(1);
        t.no_weight = no * 100 / all.max(1);
        t.passes = match rule {
            OrgRule::Unanimity => t.no == 0 && t.yes > 0 && t.yes * 3 >= t.seats.len() as i32,
            OrgRule::Qualified => {
                t.yes * 3 >= (t.yes + t.no) * 2 && yes * 5 >= (yes + no) * 3 && t.yes > 0
            }
            OrgRule::Majority => t.yes > t.no,
            OrgRule::Weighted => yes > no,
            OrgRule::Leader => org
                .chair
                .as_ref()
                .and_then(|c| t.seats.iter().find(|s| &s.code == c))
                .map_or(t.yes > t.no, |s| s.ballot == Ballot::Yes),
        };
        t.seats
            .sort_by(|a, b| b.weight.cmp(&a.weight).then_with(|| a.code.cmp(&b.code)));
        t
    }
    /// Whether a member may bring this motion today.
    pub(super) fn org_motion_legal(
        &self,
        content: &Content,
        org: &Organisation,
        kind: &OrgMotionKind,
    ) -> Result<(), String> {
        use OrgMotionKind as K;
        if !org.in_force() {
            return Err("The charter is not in force yet.".into());
        }
        if org.motions.len() >= ORG_MOTIONS {
            return Err("The agenda is full. Wait for a vote.".into());
        }
        if org.motions.iter().any(|m| {
            &m.kind == kind
                || m.kind.subject().is_some() && m.kind.subject() == kind.subject()
                || std::mem::discriminant(&m.kind) == std::mem::discriminant(kind)
                    && kind.subject().is_none()
        }) {
            return Err("The members are already voting on this.".into());
        }
        let member = |c: &str| org.member(c).ok_or("It is not a member.".to_string());
        match kind {
            K::OpenTalks { code } => {
                let c = org.candidate(code).ok_or("It has not applied.")?;
                if c.stage != OrgStage::Applied {
                    return Err("Talks are already open.".into());
                }
                if org.light() {
                    return Err("No talks are needed; vote on admission.".into());
                }
            }
            K::Admit { code } => {
                let c = org.candidate(code).ok_or("It has not applied.")?;
                let ready = if org.light() {
                    c.stage == OrgStage::Applied
                } else {
                    c.stage == OrgStage::Talks && c.progress >= 1000
                };
                if !ready {
                    return Err("Entry talks have to finish first.".into());
                }
            }
            K::Suspend { code } => {
                if !member(code)?.full() {
                    return Err("It has no vote to lose.".into());
                }
                if self.org_grounds(content, org, code).is_empty() {
                    return Err("No grounds: it has broken no rule of the charter.".into());
                }
            }
            K::Restore { code } => {
                if member(code)?.active() {
                    return Err("It is not suspended.".into());
                }
            }
            K::Expel { code } => match member(code)?.standing {
                OrgStanding::Suspended { since } if self.day.units() >= since.units() + 360 => {}
                _ => return Err("Only a member suspended for a year can be expelled.".into()),
            },
            K::AddArticle { article } => self.org_article_legal(content, org, *article)?,
            K::DropArticle { article } => {
                if !org.has(*article) {
                    return Err("It is not in the charter.".into());
                }
                if let Some(c) = org
                    .charter
                    .iter()
                    .find(|c| c.article.needs().contains(article))
                {
                    return Err(format!("{} rests on it.", c.article.label()));
                }
                if *article == OrgArticle::CommonCurrency {
                    return Err(
                        "A currency in use cannot be voted away. Members leave one by one.".into(),
                    );
                }
                if org.charter.len() == 1 {
                    return Err("Nothing would be left. Dissolve it instead.".into());
                }
            }
            K::SetRule { matter, rule } => {
                if org.rule(*matter) == *rule {
                    return Err("That is already the rule.".into());
                }
                if *rule == OrgRule::Leader && org.chair.is_none() {
                    return Err("There is no chair to decide.".into());
                }
            }
            K::Sanction { target } => {
                if !org.has(OrgArticle::Consultation) {
                    return Err("Its charter says nothing about foreign policy.".into());
                }
                if org.has_member(&target.0) {
                    return Err("Suspend a member instead.".into());
                }
                if !self.st().nations.contains_key(target) {
                    return Err("Common sanctions are aimed at the larger powers.".into());
                }
                if !self
                    .org_powers(org)
                    .iter()
                    .any(|m| self.org_sanction_bar(content, m, target).is_ok())
                {
                    return Err("Its members cannot do more than they already do.".into());
                }
            }
            K::Dues { level } => {
                if !(0..=3).contains(level) || *level == org.dues {
                    return Err("That is already the contribution.".into());
                }
            }
            K::Quota { cut } => {
                if !org.has(OrgArticle::ProductionQuotas) {
                    return Err("Its charter knows no production quotas.".into());
                }
                if !(0..=3).contains(cut) || *cut == org.quota {
                    return Err("That is already the quota.".into());
                }
            }
            K::Chair { code } => {
                if !member(code)?.full() {
                    return Err("Only a full member can take the chair.".into());
                }
                if org.chair.as_ref() == Some(code) {
                    return Err("It already holds the chair.".into());
                }
                if org.term > 0 && org.term < 24 {
                    return Err("The chair rotates among the members.".into());
                }
            }
            K::Dissolve => {
                if org.federal.is_some() {
                    return Err("A federation is not dissolved by a vote of governments.".into());
                }
            }
            K::Federate => self.org_federation_legal(org)?,
        }
        Ok(())
    }
    /// Full members among the larger powers.
    pub(super) fn org_powers(&self, org: &Organisation) -> Vec<CountryId> {
        org.members
            .iter()
            .filter(|m| m.active())
            .map(|m| CountryId(m.code.clone()))
            .filter(|c| self.countries.contains_key(c))
            .collect()
    }
    pub(super) fn org_table(
        &mut self,
        content: &Content,
        org: u64,
        kind: OrgMotionKind,
        sponsor: Option<String>,
    ) {
        let day = self.day;
        let player = self.player.clone();
        let id = self.st_mut().allocate();
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        let vote_on = CampaignDay::new(day.units() + ORG_VOTE_DAYS);
        let text = kind.title(content);
        let votes =
            o.member(&player.0).is_some_and(OrgMember::full) && kind.subject() != Some(&player.0);
        let own = sponsor.as_deref() == Some(player.0.as_str());
        let (short, close) = (o.short.clone(), o.close());
        o.motions.push(OrgMotion {
            id,
            kind,
            sponsor,
            vote_on,
            pressure: BTreeMap::new(),
            lobbied: vec![],
            ballot: own.then_some(Ballot::Yes),
        });
        if votes && !own {
            self.event(
                &player,
                close,
                format!("{short} votes on {}: {text}.", spelled(vote_on)),
            );
        }
    }
    /// Hold a vote and carry out the result.
    pub(super) fn org_decide(&mut self, content: &Content, org: u64, motion: &OrgMotion) {
        let Some(o) = self.sc().orgs.get(org).cloned() else {
            return;
        };
        let t = self.org_tally(content, &o, motion);
        let title = motion.kind.title(content);
        let day = self.day;
        let sponsor = motion.sponsor.as_ref().map(|s| CountryId(s.clone()));
        if let Some(x) = self.sc_mut().orgs.get_mut(org) {
            x.note(
                day,
                format!(
                    "{title}: {} ({} for, {} against)",
                    if t.passes { "agreed" } else { "turned down" },
                    t.yes,
                    t.no
                ),
            );
        }
        if let Some(s) = sponsor.filter(|s| self.st().nations.contains_key(s)) {
            self.nation_mut(&s)
                .gain_prestige(if t.passes { 2 } else { -1 });
        }
        let player = self.player.clone();
        let mine = o.has_member(&player.0) || motion.kind.subject() == Some(&player.0);
        if !t.passes {
            if mine {
                let against: Vec<String> = t
                    .seats
                    .iter()
                    .filter(|s| s.ballot == Ballot::No)
                    .take(3)
                    .map(|s| target_name(content, &s.code))
                    .collect();
                let by = if against.is_empty() {
                    String::new()
                } else {
                    format!(" {} voted against.", and_list(&against))
                };
                self.event(
                    &player,
                    false,
                    format!("{}: {title} is turned down.{by}", o.short),
                );
            }
            self.org_turned_down(content, org, &motion.kind);
            return;
        }
        if mine {
            self.event(&player, false, format!("{}: {title} is agreed.", o.short));
        }
        self.org_carry_out(content, org, &motion.kind, &t);
    }
    fn org_turned_down(&mut self, content: &Content, org: u64, kind: &OrgMotionKind) {
        let until = CampaignDay::new(self.day.units() + ORG_REFUSED_DAYS);
        let light = self.sc().orgs.get(org).is_some_and(Organisation::light);
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        match kind {
            OrgMotionKind::OpenTalks { code } => {
                o.refused.insert(code.clone(), until);
            }
            OrgMotionKind::Admit { code } => {
                o.refused.insert(code.clone(), until);
                if light {
                    o.candidates.retain(|c| &c.code != code);
                } else if let Some(c) = o.candidate_mut(code) {
                    // The members ask for more work before they look again.
                    c.progress = 800;
                }
                let title = o.name.clone();
                let who = target_name(content, code);
                self.org_tell(code, format!("The {title} does not admit {who}."));
            }
            _ => {}
        }
    }
    /// News for a country the matter is about, and for the world when it is a small one.
    pub(super) fn org_tell(&mut self, code: &str, text: String) {
        let id = CountryId(code.into());
        if self.countries.contains_key(&id) {
            self.world_news(&[&id], &text);
        } else {
            self.world_news(&[], &text);
        }
    }
    fn org_carry_out(&mut self, content: &Content, org: u64, kind: &OrgMotionKind, t: &OrgTally) {
        use OrgMotionKind as K;
        let day = self.day;
        let Some(o) = self.sc().orgs.get(org).cloned() else {
            return;
        };
        let title = o.name.clone();
        match kind {
            K::OpenTalks { code } => {
                if let Some(c) = self
                    .sc_mut()
                    .orgs
                    .get_mut(org)
                    .and_then(|o| o.candidate_mut(code))
                {
                    c.stage = OrgStage::Talks;
                    c.since = day;
                }
                let who = target_name(content, code);
                self.org_tell(code, format!("The {title} opens entry talks with {who}."));
            }
            K::Admit { code } => self.org_accepted(content, org, code),
            K::Suspend { code } => {
                if let Some(m) = self
                    .sc_mut()
                    .orgs
                    .get_mut(org)
                    .and_then(|o| o.member_mut(code))
                {
                    m.standing = OrgStanding::Suspended { since: day };
                }
                let who = target_name(content, code);
                self.org_tell(code, format!("The {title} suspends {who}."));
            }
            K::Restore { code } => {
                if let Some(m) = self
                    .sc_mut()
                    .orgs
                    .get_mut(org)
                    .and_then(|o| o.member_mut(code))
                {
                    m.standing = OrgStanding::Full;
                }
                let who = target_name(content, code);
                self.org_tell(code, format!("{who} takes its seat in the {title} again."));
            }
            K::Expel { code } => {
                let who = target_name(content, code);
                self.org_tell(code, format!("The {title} expels {who}."));
                self.org_remove(content, org, code);
            }
            K::AddArticle { article } => {
                if article.deep() {
                    self.org_open_treaty(content, org, Some(*article));
                } else if let Some(x) = self.sc_mut().orgs.get_mut(org) {
                    x.charter.push(OrgClause {
                        article: *article,
                        since: Some(day),
                    });
                    nudge(&mut x.cohesion, -3, 0, 100);
                    self.org_members_news(
                        org,
                        &format!(
                            "The {title} writes {} into its charter.",
                            article.label().to_lowercase()
                        ),
                    );
                }
            }
            K::DropArticle { article } => {
                if let Some(x) = self.sc_mut().orgs.get_mut(org) {
                    x.charter.retain(|c| c.article != *article);
                    for m in &mut x.members {
                        m.opt_outs.retain(|a| a != article);
                    }
                    nudge(&mut x.cohesion, -8, 0, 100);
                }
                self.org_members_news(
                    org,
                    &format!(
                        "The {title} strikes {} from its charter.",
                        article.label().to_lowercase()
                    ),
                );
            }
            K::SetRule { matter, rule } => {
                if let Some(x) = self.sc_mut().orgs.get_mut(org) {
                    x.rules.insert(*matter, *rule);
                }
            }
            K::Dues { level } => {
                if let Some(x) = self.sc_mut().orgs.get_mut(org) {
                    x.dues = *level;
                }
            }
            K::Quota { cut } => {
                if let Some(x) = self.sc_mut().orgs.get_mut(org) {
                    x.quota = *cut;
                }
                self.org_members_news(org, &format!("{title}: {}.", org_quota_text(*cut)));
            }
            K::Chair { code } => self.org_seat_chair(content, org, code.clone()),
            K::Sanction { target } => {
                let bound = |m: &CountryId| {
                    o.binds(&m.0, OrgArticle::CommonForeignPolicy)
                        || t.seats
                            .iter()
                            .any(|s| s.code == m.0 && s.ballot == Ballot::Yes)
                };
                let all: Vec<CountryId> = self.org_powers(&o).into_iter().filter(bound).collect();
                self.org_sanction(content, &all, target);
                let them = name(content, target);
                self.world_news(
                    &[target],
                    &format!("The {title} imposes sanctions on {them}."),
                );
            }
            K::Dissolve => self.org_dissolve(org, "is dissolved by its members"),
            K::Federate => self.org_open_treaty(content, org, None),
        }
    }
    pub(super) fn org_members_news(&mut self, org: u64, text: &str) {
        let members = self
            .sc()
            .orgs
            .get(org)
            .map_or(vec![], |o| self.org_powers(o));
        let list: Vec<&CountryId> = members.iter().collect();
        self.world_news(&list, text);
    }
    /// News that need not stop anybody's clock.
    pub(super) fn org_whisper(&mut self, org: u64, text: &str) {
        let player = self.player.clone();
        if self
            .sc()
            .orgs
            .get(org)
            .is_some_and(|o| o.has_member(&player.0))
        {
            self.event(&player, false, text);
        }
    }
    pub(super) fn org_dissolve(&mut self, org: u64, how: &str) {
        let title = self.sc().orgs.get(org).map(|o| o.name.clone());
        if let Some(title) = title {
            self.org_members_news(org, &format!("The {title} {how}."));
            let s = self.sc_mut();
            s.orgs.list.retain(|o| o.id != org);
            s.orgs.home.retain(|h| h.org != org);
            s.offers
                .retain(|o| !matches!(o.kind, StatecraftOfferKind::JoinOrg { org: x } if x == org));
        }
    }
}
