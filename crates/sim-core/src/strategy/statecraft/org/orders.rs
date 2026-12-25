//! What a government can do with, in and against an organisation.
use super::super::super::views::{name, target_name};
use super::*;

pub const ORG_FOUND_COST: i32 = 45;
pub const ORG_MAX_ARTICLES: usize = 6;

/// A charter on the drawing board.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgDraft {
    pub name: String,
    pub purpose: String,
    pub field: OrgField,
    pub emblem: OrgEmblem,
    pub scope: OrgScope,
    pub charter: Vec<OrgArticle>,
    /// How members decide everything but the charter itself.
    pub rule: OrgRule,
    pub dues: i32,
    /// Governments asked to found it with you.
    pub founders: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrgOrder {
    Apply {
        org: u64,
    },
    Withdraw {
        org: u64,
    },
    /// Speak for or against somebody's application.
    Speak {
        org: u64,
        code: String,
        support: bool,
    },
    Invite {
        org: u64,
        code: String,
    },
    Leave {
        org: u64,
        route: OrgRoute,
    },
    /// Take back the notice.
    Stay {
        org: u64,
    },
    ExitTalks {
        org: u64,
    },
    Propose {
        org: u64,
        motion: OrgMotionKind,
    },
    Vote {
        org: u64,
        motion: u64,
        ballot: Ballot,
    },
    Lobby {
        org: u64,
        motion: u64,
        voter: String,
        support: bool,
    },
    Summit {
        org: u64,
    },
    Found {
        draft: OrgDraft,
    },
    HomeRoute {
        vote: u64,
        route: OrgRoute,
    },
    Campaign {
        vote: u64,
    },
    /// Take part in an article after all.
    OptIn {
        org: u64,
        article: OrgArticle,
    },
}

impl World {
    fn org_open_seat(&self, org: u64) -> Result<&Organisation, String> {
        self.sc()
            .orgs
            .get(org)
            .ok_or("That organisation no longer exists.".into())
    }
    fn org_my_seat(
        &self,
        actor: &CountryId,
        org: u64,
    ) -> Result<(&Organisation, &OrgMember), String> {
        let o = self.org_open_seat(org)?;
        let m = o
            .member(&actor.0)
            .ok_or(format!("You are not a member of the {}.", o.short))?;
        Ok((o, m))
    }
    fn org_full_seat(&self, actor: &CountryId, org: u64) -> Result<&Organisation, String> {
        let (o, m) = self.org_my_seat(actor, org)?;
        match m.standing {
            OrgStanding::Full => Ok(o),
            OrgStanding::Suspended { .. } => Err("Your membership is suspended.".into()),
            OrgStanding::Leaving { .. } => {
                Err("You are on your way out and no longer have a say.".into())
            }
        }
    }
    fn org_home_mine(&self, actor: &CountryId, vote: u64) -> Result<&OrgHomeVote, String> {
        self.sc()
            .orgs
            .home
            .iter()
            .find(|h| h.id == vote && &h.who == actor)
            .ok_or("That decision has been made.".into())
    }
    /// The count today, told in one line.
    fn org_count(t: &OrgTally) -> String {
        format!(
            "Count today: {} for, {} against, {} undecided. {}",
            t.yes,
            t.no,
            t.abstain,
            if t.passes {
                "It would pass"
            } else {
                "It would fail"
            }
        )
    }
    /// A government's answer when asked to found something together.
    pub fn org_founder_answer(
        &self,
        content: &Content,
        draft: &OrgDraft,
        leader: &CountryId,
        code: &str,
    ) -> Acceptance {
        let o = self.org_from_draft(draft, vec![leader.0.clone()], "own", None, 0);
        let mut a = self.org_appeal(content, &o, code);
        a.add("Asked to be there from the first day", 14);
        if draft.scope == OrgScope::World || data::in_scope(content, draft.scope, code) {
            a.add(
                "It would be a voice of its own part of the world",
                if draft.scope == OrgScope::World { 0 } else { 5 },
            );
        }
        a
    }
    pub(super) fn org_founder_bar(
        &self,
        content: &Content,
        draft: &OrgDraft,
        code: &str,
    ) -> Result<(), String> {
        let o = self.org_from_draft(draft, vec![], "own", None, 0);
        self.org_join_legal(content, &o, code, true).map_err(|why| {
            format!(
                "{}: {}",
                target_name(content, code),
                lower_first_plain(&why)
            )
        })
    }
    pub(in super::super) fn org_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &OrgOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        match order {
            OrgOrder::Apply { org } => {
                let o = self.org_open_seat(*org)?;
                self.org_join_legal(content, o, &actor.0, false)?;
                q.influence = 20;
                q.lines = self.org_offer_lines(content, o, &actor.0);
                let kind = if o.light() {
                    OrgMotionKind::Admit {
                        code: actor.0.clone(),
                    }
                } else {
                    OrgMotionKind::OpenTalks {
                        code: actor.0.clone(),
                    }
                };
                let t = self.org_tally(content, o, &Self::org_trial(kind, None));
                q.lines.push(Self::org_count(&t));
            }
            OrgOrder::Withdraw { org } => {
                let o = self.org_open_seat(*org)?;
                o.candidate(&actor.0).ok_or("You have not applied.")?;
                q.lines = vec![
                    "The talks end and their progress is lost".into(),
                    "−2 prestige".into(),
                ];
            }
            OrgOrder::Speak { org, code, support } => {
                let o = self.org_open_seat(*org)?;
                let c = o.candidate(code).ok_or("It is not an applicant.")?;
                if code == &actor.0 {
                    return Err("You cannot support your own application.".into());
                }
                let list = if *support { &c.backers } else { &c.opponents };
                if list.contains(actor) {
                    return Err("You have said so already.".into());
                }
                let who = target_name(content, code);
                q.influence = 12;
                q.lines = vec![
                    format!(
                        "Members who like you lean {} {who}",
                        if *support { "towards" } else { "away from" }
                    ),
                    format!(
                        "Entry talks go {} faster",
                        if *support { "10%" } else { "−10%" }
                    ),
                    if self.countries.contains_key(&CountryId(code.clone())) {
                        format!("{} opinion with {who}", if *support { "+6" } else { "−10" })
                    } else {
                        format!("{} influence in {who}", if *support { "+2" } else { "−3" })
                    },
                ];
            }
            OrgOrder::Invite { org, code } => {
                let o = self.org_full_seat(actor, *org)?;
                if code == &actor.0 {
                    return Err("Choose another country.".into());
                }
                if o.motions.len() >= ORG_MOTIONS {
                    return Err("The agenda is full. Wait for a vote.".into());
                }
                self.org_join_legal(content, o, code, true)?;
                let target = CountryId(code.clone());
                if let Some(d) = self
                    .st()
                    .relation(actor, &target)
                    .and_then(|r| r.cooldown_until)
                    .filter(|d| *d > self.day && self.countries.contains_key(&target))
                {
                    return Err(format!("They will hear nothing new until {}.", spelled(d)));
                }
                q.influence = 15;
                q.lines = vec![
                    format!(
                        "{} applies with you as its sponsor",
                        target_name(content, code)
                    ),
                    "The members still have to agree".into(),
                ];
                if code != &self.player.0 {
                    let mut a = self.org_appeal(content, o, code);
                    a.add("You ask in person", 10);
                    q.acceptance = Some(a);
                }
            }
            OrgOrder::Leave { org, route } => {
                let (o, m) = self.org_my_seat(actor, *org)?;
                if matches!(m.standing, OrgStanding::Leaving { .. }) {
                    return Err("You have given notice already.".into());
                }
                if o.federal.is_some() && !m.opt_outs.contains(&OrgArticle::CommonDefence) {
                    return Err("Leaving a federation takes more than a letter of notice.".into());
                }
                if self
                    .sc()
                    .orgs
                    .home
                    .iter()
                    .any(|h| &h.who == actor && h.org == *org && h.matter == OrgHomeMatter::Leave)
                {
                    return Err("Your country is already deciding on this.".into());
                }
                if !self.org_routes(content, actor).contains(route) {
                    return Err("Your system of rule does not know this way.".into());
                }
                if o.binds(&actor.0, OrgArticle::CommonCurrency) {
                    return Err(
                        "Leave the common currency first. It is under Economy, Currency.".into(),
                    );
                }
                q.influence = if o.light() { 10 } else { 30 };
                if o.light() {
                    q.lines.push(format!("Out in {} days", o.notice_days));
                } else {
                    let vote = OrgHomeVote {
                        id: 0,
                        org: *org,
                        who: actor.clone(),
                        matter: OrgHomeMatter::Leave,
                        route: *route,
                        on: self.day,
                        campaigned: 0,
                    };
                    q.days = Some(ORG_HOME_DAYS);
                    q.lines.push(format!(
                        "{} in {ORG_HOME_DAYS} days. Chance of a yes: {}%",
                        route.label(),
                        Self::org_home_chance(&self.org_home_support(content, &vote))
                    ));
                    q.lines
                        .push(format!("After a yes: {} days of notice", o.notice_days));
                }
                let cost = Self::org_exit_cost(o, 0);
                if cost > 0 {
                    q.lines
                        .push(format!("Then −0.{cost:02}% of GDP a year for three years"));
                }
                if o.close() {
                    q.lines
                        .push("−8 trust and −8 opinion with every larger member".into());
                }
            }
            OrgOrder::Stay { org } => {
                let (_, m) = self.org_my_seat(actor, *org)?;
                if !matches!(m.standing, OrgStanding::Leaving { .. }) {
                    return Err("You are not leaving.".into());
                }
                q.influence = 20;
                q.lines = vec!["You keep your seat".into(), "−4 prestige".into()];
            }
            OrgOrder::ExitTalks { org } => {
                let (o, m) = self.org_my_seat(actor, *org)?;
                let OrgStanding::Leaving { talks, .. } = m.standing else {
                    return Err("There is nothing to talk about while you stay.".into());
                };
                if talks >= 3 {
                    return Err("The terms are as good as they get.".into());
                }
                q.influence = 20;
                q.lines = vec![
                    format!(
                        "Leaving costs 0.{:02}% of GDP a year instead of 0.{:02}%",
                        Self::org_exit_cost(o, talks + 1),
                        Self::org_exit_cost(o, talks)
                    ),
                    "Members take it better: 2 points less trust and opinion lost".into(),
                ];
            }
            OrgOrder::Propose { org, motion } => {
                let o = self.org_full_seat(actor, *org)?;
                self.org_motion_legal(content, o, motion)?;
                if motion.subject() == Some(&actor.0)
                    && !matches!(motion, OrgMotionKind::Chair { .. })
                {
                    return Err("Leave this one to the others.".into());
                }
                q.influence = match motion {
                    OrgMotionKind::AddArticle { article } => 20 + article.weight(),
                    OrgMotionKind::Federate => 80,
                    OrgMotionKind::Dissolve
                    | OrgMotionKind::Sanction { .. }
                    | OrgMotionKind::Expel { .. } => 25,
                    _ => 15,
                };
                if o.chair.as_ref() == Some(&actor.0) {
                    q.influence = q.influence * 2 / 3;
                    q.lines.push("You hold the chair: a third cheaper".into());
                }
                q.days = Some(ORG_VOTE_DAYS);
                q.lines.extend(self.org_motion_lines(content, o, motion));
                let t = self.org_tally(
                    content,
                    o,
                    &Self::org_trial(motion.clone(), Some(actor.0.clone())),
                );
                if let OrgMotionKind::Sanction { target } = motion {
                    q.lines
                        .push(format!("−8 opinion with {}", name(content, target)));
                }
                q.lines
                    .push(format!("Decided by {}", lower_first_plain(t.rule.label())));
                q.lines.push(Self::org_count(&t));
            }
            OrgOrder::Vote {
                org,
                motion,
                ballot,
            } => {
                let o = self.org_full_seat(actor, *org)?;
                let m = o.motion(*motion).ok_or("That vote is over.")?;
                if actor != &self.player {
                    return Err("Other governments vote on the day.".into());
                }
                if m.sponsor.as_ref() == Some(&actor.0) && *ballot != Ballot::Yes {
                    return Err("You cannot abandon your own motion.".into());
                }
                if m.kind.subject() == Some(&actor.0)
                    && !matches!(m.kind, OrgMotionKind::Chair { .. })
                {
                    return Err("Nobody votes on its own case.".into());
                }
                if m.ballot == Some(*ballot) {
                    return Err("Your delegation already has these instructions.".into());
                }
                q.lines = vec![format!(
                    "Your delegation votes: {}",
                    ballot.label().to_lowercase()
                )];
                if o.rule_for(&m.kind) == OrgRule::Unanimity && *ballot == Ballot::No {
                    q.lines.push("Your no is enough to stop it".into());
                }
                if let Some(s) = m
                    .kind
                    .subject()
                    .filter(|s| *s != actor.0 && *ballot == Ballot::No)
                    && self.countries.contains_key(&CountryId(s.into()))
                    && m.kind.matter() == OrgMatter::Admission
                {
                    q.lines
                        .push(format!("−6 opinion with {}", target_name(content, s)));
                }
            }
            OrgOrder::Lobby {
                org,
                motion,
                voter,
                support,
            } => {
                let o = self.org_open_seat(*org)?;
                let m = o.motion(*motion).ok_or("That vote is over.")?;
                if voter == &actor.0 {
                    return Err("Give your own delegation its instructions instead.".into());
                }
                if voter == &self.player.0 {
                    return Err("That government makes up its own mind.".into());
                }
                if !self.org_voters(o, &m.kind).contains(&voter.as_str()) {
                    return Err("It has no vote on this.".into());
                }
                if m.lobbied.iter().any(|(a, v)| a == actor && v == voter) {
                    return Err(format!(
                        "You have already made your case to {}.",
                        target_name(content, voter)
                    ));
                }
                q.influence = 6 + self.org_weight(content, voter) / 3;
                q.lines = vec![format!(
                    "{} moves {ORG_LOBBY} points {}",
                    target_name(content, voter),
                    if *support { "for" } else { "against" }
                )];
            }
            OrgOrder::Summit { org } => {
                let o = self.org_full_seat(actor, *org)?;
                let host = o.chair.as_ref().is_none_or(|c| {
                    c == &actor.0 || !self.countries.contains_key(&CountryId(c.clone()))
                });
                if !host {
                    return Err(format!(
                        "{} holds the chair and calls the summits.",
                        target_name(content, o.chair.as_deref().unwrap_or_default())
                    ));
                }
                if let Some(next) = o
                    .last_summit
                    .map(|d| CampaignDay::new(d.units() + ORG_SUMMIT_DAYS))
                    .filter(|d| *d > self.day)
                {
                    return Err(format!(
                        "The next summit can be held from {}.",
                        spelled(next)
                    ));
                }
                q.influence = 18;
                q.lines = vec![
                    format!("+{ORG_SUMMIT} cohesion (now {})", o.cohesion),
                    "+3 opinion with every larger member".into(),
                ];
            }
            OrgOrder::Found { draft } => {
                let title = draft.name.trim();
                if !(3..=48).contains(&title.chars().count()) || title.chars().any(char::is_control)
                {
                    return Err("Give it a name of 3 to 48 letters.".into());
                }
                if draft.purpose.chars().count() > 160
                    || draft.purpose.chars().any(char::is_control)
                {
                    return Err("Say what it is for in 160 letters at most.".into());
                }
                if self.sc().orgs.list.iter().any(|o| o.name == title) {
                    return Err("An organisation of that name already exists.".into());
                }
                if self
                    .sc()
                    .orgs
                    .list
                    .iter()
                    .filter(|o| o.key == "own")
                    .count()
                    >= 12
                {
                    return Err("The world has more organisations than it can use.".into());
                }
                if self.st().nations[actor].overlord.is_some() {
                    return Err("Client states cannot found organisations.".into());
                }
                if draft.charter.is_empty() || draft.charter.len() > ORG_MAX_ARTICLES {
                    return Err(format!(
                        "Write 1 to {ORG_MAX_ARTICLES} articles into the charter."
                    ));
                }
                if !(0..=3).contains(&draft.dues) {
                    return Err("Choose a contribution.".into());
                }
                for (i, a) in draft.charter.iter().enumerate() {
                    if draft.charter[..i].contains(a) {
                        return Err("An article is there twice.".into());
                    }
                    if !a.at_founding() {
                        return Err(format!(
                            "{} takes a treaty among settled members.",
                            a.label()
                        ));
                    }
                    if let Some(n) = a.needs().iter().find(|n| !draft.charter.contains(n)) {
                        return Err(format!(
                            "{} needs this too: {}.",
                            a.label(),
                            n.label().to_lowercase()
                        ));
                    }
                }
                if draft.charter.contains(&OrgArticle::ProductionQuotas)
                    && draft.scope != OrgScope::Oil
                {
                    return Err("Production quotas are for countries that export oil.".into());
                }
                if draft.charter.contains(&OrgArticle::HumanRights)
                    && !self.is_competitive(content, actor)
                {
                    return Err("You hold no contested elections yourself.".into());
                }
                self.org_founder_bar(content, draft, &actor.0)?;
                if draft.founders.is_empty() || draft.founders.len() > 14 {
                    return Err("Ask 1 to 14 governments to found it with you.".into());
                }
                for (i, f) in draft.founders.iter().enumerate() {
                    if f == &actor.0 || draft.founders[..i].contains(f) {
                        return Err("Choose other founders.".into());
                    }
                    if self.countries.contains_key(&CountryId(f.clone())) {
                        if f == &self.player.0 {
                            return Err("That government would rather be asked in person.".into());
                        }
                    } else if content
                        .strategy
                        .as_ref()
                        .is_none_or(|s| s.minor(f).is_none())
                    {
                        return Err("Unknown government.".into());
                    }
                    self.org_founder_bar(content, draft, f)?;
                }
                q.influence = ORG_FOUND_COST + 3 * draft.charter.len() as i32;
                q.days = Some(ORG_HOME_DAYS);
                let mut best: Option<Acceptance> = None;
                let mut yes = vec![];
                for f in &draft.founders {
                    let a = self.org_founder_answer(content, draft, actor, f);
                    if a.accepted() {
                        yes.push(target_name(content, f));
                    }
                    if best.as_ref().is_none_or(|b| a.score() > b.score()) {
                        best = Some(a);
                    }
                }
                q.lines = vec![
                    if yes.is_empty() {
                        "Nobody you asked would sign".into()
                    } else {
                        format!("Would sign: {}", and_list(&yes))
                    },
                    format!(
                        "The charter takes effect in {ORG_HOME_DAYS} days and needs five years to work in full"
                    ),
                    "You hold the chair for the first three years".into(),
                ];
                q.acceptance = best;
            }
            OrgOrder::HomeRoute { vote, route } => {
                let h = self.org_home_mine(actor, *vote)?;
                if h.route == *route {
                    return Err("That is the plan already.".into());
                }
                if !self.org_routes(content, actor).contains(route) {
                    return Err("Your system of rule does not know this way.".into());
                }
                if h.campaigned > 0 {
                    return Err("The campaign has begun. Too late to change the rules.".into());
                }
                let next = OrgHomeVote {
                    route: *route,
                    ..h.clone()
                };
                q.influence = 5;
                q.lines = vec![
                    format!("Chance of a yes: {}%", Self::org_home_chance(&self.org_home_support(content, &next))),
                    match route {
                        OrgRoute::Referendum => "The people care about sharing power, and about you. Lose it and the government may fall".into(),
                        OrgRoute::Parliament => "Your majority decides".into(),
                        OrgRoute::Government => "A handful of people decide".into(),
                    },
                ];
            }
            OrgOrder::Campaign { vote } => {
                let h = self.org_home_mine(actor, *vote)?;
                if h.campaigned >= 3 {
                    return Err("Everybody has heard you.".into());
                }
                q.influence = 12;
                q.cash = Money(super::super::super::views::bps(content, actor, 1));
                q.lines = vec!["+8% chance of a yes".into()];
                if h.route == OrgRoute::Referendum {
                    q.lines.push(
                        "The more you stake on it, the harder a defeat hits the government".into(),
                    );
                }
            }
            OrgOrder::OptIn { org, article } => {
                let o = self.org_full_seat(actor, *org)?;
                if !o
                    .member(&actor.0)
                    .is_some_and(|m| m.opt_outs.contains(article))
                {
                    return Err("You take part in it already.".into());
                }
                if *article == OrgArticle::CommonCurrency {
                    return Err("Apply for the currency under Economy, Currency.".into());
                }
                q.influence = 15;
                q.lines = vec![
                    article.effect().into(),
                    article.duty().into(),
                    "Works in full after five years".into(),
                ];
            }
        }
        Ok(q)
    }
    fn org_trial(kind: OrgMotionKind, sponsor: Option<String>) -> OrgMotion {
        OrgMotion {
            id: 0,
            kind,
            sponsor,
            vote_on: CampaignDay::new(0),
            pressure: BTreeMap::new(),
            lobbied: vec![],
            ballot: None,
        }
    }
    /// How a motion would go if it were tabled today.
    pub fn org_trial_tally(
        &self,
        content: &Content,
        org: &Organisation,
        kind: OrgMotionKind,
        sponsor: Option<String>,
    ) -> OrgTally {
        self.org_tally(content, org, &Self::org_trial(kind, sponsor))
    }
    /// What follows if a motion passes.
    pub fn org_motion_lines(
        &self,
        content: &Content,
        o: &Organisation,
        kind: &OrgMotionKind,
    ) -> Vec<String> {
        match kind {
            OrgMotionKind::AddArticle { article } => {
                let mut out = vec![article.effect().to_string(), article.duty().to_string()];
                if article.deep() {
                    out.push(format!(
                        "A treaty: every member ratifies within {ORG_RATIFY_DAYS} days"
                    ));
                    if article.may_opt_out() {
                        out.push("Members who say no may stay out of it".into());
                    } else {
                        out.push("One no and the treaty fails".into());
                    }
                }
                out
            }
            OrgMotionKind::Federate => vec![
                "One state with one government for all who ratify".into(),
                "Members who say no stay outside".into(),
                "Every member asks its people first; governments may fall over it".into(),
            ],
            OrgMotionKind::OpenTalks { code } => {
                let c = OrgCandidate {
                    code: code.clone(),
                    stage: OrgStage::Talks,
                    since: self.day,
                    progress: 0,
                    backers: vec![],
                    opponents: vec![],
                };
                let pace: i32 = self.org_talk_pace(content, o, &c).iter().map(|p| p.1).sum();
                vec![format!(
                    "Talks take about {} at this pace",
                    org_years(o.talk_months() * 100 / pace.max(10))
                )]
            }
            OrgMotionKind::Admit { code } => {
                let who = target_name(content, code);
                vec![if o.light() {
                    format!("{who} joins at once")
                } else {
                    format!("{who} then decides at home")
                }]
            }
            OrgMotionKind::Suspend { .. } => {
                vec!["No vote and no benefits until the seat is given back".into()]
            }
            OrgMotionKind::Restore { .. } => vec!["It votes and benefits again".into()],
            OrgMotionKind::Expel { .. } => vec!["The seat is lost".into()],
            OrgMotionKind::DropArticle { article } => {
                vec![format!("Lost: {}", lower_first_plain(article.effect()))]
            }
            OrgMotionKind::SetRule { rule, .. } => vec![rule.text().into()],
            OrgMotionKind::Sanction { target } => vec![
                format!(
                    "Full sanctions on {} by the members who vote yes",
                    name(content, target)
                ),
                if o.has(OrgArticle::CommonForeignPolicy) {
                    "The common foreign policy binds the others too".into()
                } else {
                    "The others are free to stay out".into()
                },
            ],
            OrgMotionKind::Dues { level } => vec![format!(
                "Richer members pay about 0.0{level}% of GDP a year; +{} cohesion over time",
                2 * level
            )],
            OrgMotionKind::Quota { cut } => vec![format!(
                "Members pump {}% less, if they keep their word",
                5 * cut
            )],
            OrgMotionKind::Chair { .. } => {
                vec!["+5% envoy effect, cheaper motions, and it calls the summits".into()]
            }
            OrgMotionKind::Dissolve => vec!["Everything in the charter ends".into()],
        }
    }
    pub(in super::super) fn org_offer_lines(
        &self,
        content: &Content,
        o: &Organisation,
        code: &str,
    ) -> Vec<String> {
        let mut lines: Vec<String> = o
            .charter
            .iter()
            .filter(|c| c.article.weight() >= 3 || o.charter.len() <= 3)
            .take(5)
            .map(|c| {
                format!(
                    "{}: {}",
                    c.article.label(),
                    lower_first_plain(c.article.effect())
                )
            })
            .collect();
        if o.light() {
            lines.push("The members vote; a yes is enough".into());
        } else {
            lines.push(format!(
                "Talks take {} or more, then your country decides",
                org_years(o.talk_months())
            ));
        }
        for (c, met) in self.org_conditions(content, o, code) {
            if !met {
                lines.push(format!("Condition not met: {}", c.label().to_lowercase()));
            }
        }
        lines
    }
    pub(super) fn org_from_draft(
        &self,
        d: &OrgDraft,
        members: Vec<String>,
        key: &str,
        starts: Option<CampaignDay>,
        id: u64,
    ) -> Organisation {
        let title = d.name.trim();
        let initials: String = title
            .split_whitespace()
            .filter_map(|w| w.chars().next().filter(|c| c.is_uppercase()))
            .collect();
        let short = if (2..=5).contains(&initials.chars().count()) && title.chars().count() > 16 {
            initials
        } else {
            title.to_string()
        };
        let mut rules: BTreeMap<OrgMatter, OrgRule> =
            OrgMatter::ALL.iter().map(|m| (*m, d.rule)).collect();
        if d.rule != OrgRule::Leader {
            rules.insert(OrgMatter::Charter, OrgRule::Unanimity);
        }
        let mut list: Vec<OrgMember> = members
            .into_iter()
            .map(|code| OrgMember {
                code,
                joined: Some(starts.unwrap_or(self.day)),
                standing: OrgStanding::Full,
                opt_outs: vec![],
            })
            .collect();
        list.sort_by(|a, b| a.code.cmp(&b.code));
        Organisation {
            id,
            key: key.into(),
            name: title.into(),
            short,
            purpose: d.purpose.trim().into(),
            field: d.field,
            emblem: d.emblem,
            year: life::theme_year(self.day),
            starts,
            scope: d.scope,
            conditions: if d.charter.contains(&OrgArticle::HumanRights) {
                vec![OrgCondition::OpenGovernment]
            } else {
                vec![]
            },
            charter: d
                .charter
                .iter()
                .map(|a| OrgClause {
                    article: *a,
                    since: starts,
                })
                .collect(),
            rules,
            notice_days: 360,
            dues: d.dues,
            quota: 0,
            members: list,
            candidates: vec![],
            chair: None,
            term: 36,
            chair_until: None,
            cohesion: 50,
            motions: vec![],
            treaty: None,
            last_treaty: None,
            last_summit: None,
            federal: None,
            refused: BTreeMap::new(),
            log: vec![],
        }
    }
    pub(super) fn org_create(
        &mut self,
        draft: &OrgDraft,
        members: Vec<String>,
        key: &str,
        chair: Option<&CountryId>,
    ) -> u64 {
        let starts = CampaignDay::new(self.day.units() + ORG_HOME_DAYS);
        let id = self.st_mut().allocate();
        let mut o = self.org_from_draft(draft, members, key, Some(starts), id);
        o.chair = Some(chair.map_or_else(|| o.members[0].code.clone(), |c| c.0.clone()));
        o.chair_until = Some(CampaignDay::new(starts.units() + 1080));
        o.note(self.day, "Founded");
        self.sc_mut().orgs.list.push(o);
        id
    }
    pub(in super::super) fn org_apply_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &OrgOrder,
        quote: &Quote,
    ) {
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let player = self.player.clone();
        let day = self.day;
        match order {
            OrgOrder::Apply { org } => self.org_apply_for(content, *org, &id.0, None),
            OrgOrder::Withdraw { org } => {
                self.sc_mut()
                    .orgs
                    .home
                    .retain(|h| h.org != *org || &h.who != id);
                let mut title = String::new();
                if let Some(o) = self.sc_mut().orgs.get_mut(*org) {
                    o.candidates.retain(|c| c.code != id.0);
                    o.motions.retain(|m| m.kind.subject() != Some(&id.0));
                    title = o.name.clone();
                }
                self.nation_mut(id).gain_prestige(-2);
                let me = name(content, id);
                self.world_news(
                    &[id],
                    &format!("{me} withdraws its application to the {title}."),
                );
            }
            OrgOrder::Speak { org, code, support } => {
                let mut title = String::new();
                if let Some(o) = self.sc_mut().orgs.get_mut(*org) {
                    title = o.short.clone();
                    if let Some(c) = o.candidate_mut(code) {
                        c.backers.retain(|x| x != id);
                        c.opponents.retain(|x| x != id);
                        let list = if *support {
                            &mut c.backers
                        } else {
                            &mut c.opponents
                        };
                        list.push(id.clone());
                        list.sort();
                    }
                }
                let them = CountryId(code.clone());
                if self.countries.contains_key(&them) {
                    let (text, v) = if *support {
                        ("Spoke for their membership", 6)
                    } else {
                        ("Stood in their way", -10)
                    };
                    self.incident(id, &them, text, v);
                } else if let Some(m) = self.st_mut().minors.get_mut(code) {
                    if *support {
                        m.gain(id, 2);
                    } else if let Some(v) = m.influence.get_mut(id) {
                        *v = (*v - 3).max(1);
                    }
                }
                let (me, who) = (name(content, id), target_name(content, code));
                let side = if *support {
                    "speaks for"
                } else {
                    "speaks against"
                };
                self.world_news(&[id], &format!("{me} {side} {who} in the {title}."));
            }
            OrgOrder::Invite { org, code } => {
                let target = CountryId(code.clone());
                let who = target_name(content, code);
                let title = self
                    .sc()
                    .orgs
                    .get(*org)
                    .map_or(String::new(), |o| o.name.clone());
                if self.countries.contains_key(&target) {
                    self.set_cooldown(id, &target, 90);
                }
                if target == player {
                    let state = self.st_mut();
                    let offer = state.allocate();
                    state.statecraft.offers.push(StatecraftOffer {
                        id: offer,
                        from: id.clone(),
                        kind: StatecraftOfferKind::JoinOrg { org: *org },
                        expires: CampaignDay::new(day.units() + OFFER_DAYS),
                    });
                    let me = name(content, id);
                    self.event(
                        &player,
                        true,
                        format!("{me} invites you to join the {title}."),
                    );
                } else if refused {
                    self.event(
                        id,
                        false,
                        format!("{who} does not want to join the {title}."),
                    );
                } else {
                    self.event(
                        id,
                        false,
                        format!("{who} accepts your invitation to the {title}."),
                    );
                    self.org_apply_for(content, *org, code, Some(id));
                }
            }
            OrgOrder::Leave { org, route } => {
                let light = self.sc().orgs.get(*org).is_some_and(Organisation::light);
                if light {
                    self.org_give_notice(content, *org, &id.0);
                } else {
                    self.org_ask_home(content, *org, id, OrgHomeMatter::Leave, Some(*route));
                }
            }
            OrgOrder::Stay { org } => {
                let mut title = String::new();
                if let Some(o) = self.sc_mut().orgs.get_mut(*org) {
                    title = o.name.clone();
                    if let Some(m) = o.member_mut(&id.0) {
                        m.standing = OrgStanding::Full;
                    }
                }
                self.nation_mut(id).gain_prestige(-4);
                let me = name(content, id);
                self.world_news(&[id], &format!("{me} stays in the {title} after all."));
            }
            OrgOrder::ExitTalks { org } => {
                if let Some(m) = self
                    .sc_mut()
                    .orgs
                    .get_mut(*org)
                    .and_then(|o| o.member_mut(&id.0))
                    && let OrgStanding::Leaving { talks, .. } = &mut m.standing
                {
                    *talks += 1;
                }
                self.event(id, false, "The exit talks bring better terms.");
            }
            OrgOrder::Propose { org, motion } => {
                self.org_table(content, *org, motion.clone(), Some(id.0.clone()));
                let short = self
                    .sc()
                    .orgs
                    .get(*org)
                    .map_or(String::new(), |o| o.short.clone());
                self.event(
                    id,
                    false,
                    format!("You propose to the {short}: {}.", motion.title(content)),
                );
                if let OrgMotionKind::Sanction { target } = motion {
                    self.incident(id, target, "Asked others for sanctions", -8);
                }
            }
            OrgOrder::Vote {
                org,
                motion,
                ballot,
            } => {
                let mut subject = None;
                if let Some(m) = self
                    .sc_mut()
                    .orgs
                    .get_mut(*org)
                    .and_then(|o| o.motions.iter_mut().find(|m| m.id == *motion))
                {
                    m.ballot = Some(*ballot);
                    if m.kind.matter() == OrgMatter::Admission && *ballot == Ballot::No {
                        subject = m.kind.subject().map(|s| CountryId(s.into()));
                    }
                }
                self.event(
                    id,
                    false,
                    format!(
                        "Your delegation has its instructions: {}.",
                        ballot.label().to_lowercase()
                    ),
                );
                if let Some(s) = subject.filter(|s| self.countries.contains_key(s) && s != id) {
                    self.incident(id, &s, "Voted against their membership", -6);
                }
            }
            OrgOrder::Lobby {
                org,
                motion,
                voter,
                support,
            } => {
                if let Some(m) = self
                    .sc_mut()
                    .orgs
                    .get_mut(*org)
                    .and_then(|o| o.motions.iter_mut().find(|m| m.id == *motion))
                {
                    let v = if *support { ORG_LOBBY } else { -ORG_LOBBY };
                    nudge(m.pressure.entry(voter.clone()).or_insert(0), v, -48, 48);
                    m.lobbied.push((id.clone(), voter.clone()));
                }
                let who = target_name(content, voter);
                self.event(
                    id,
                    false,
                    format!("{who} hears your case and shifts its position."),
                );
            }
            OrgOrder::Summit { org } => {
                let mut title = String::new();
                let mut powers = vec![];
                if let Some(o) = self.sc_mut().orgs.get_mut(*org) {
                    nudge(&mut o.cohesion, ORG_SUMMIT, 0, 100);
                    o.last_summit = Some(day);
                    o.note(day, "Summit held");
                    title = o.name.clone();
                }
                if let Some(o) = self.sc().orgs.get(*org) {
                    powers = self.org_powers(o);
                }
                for m in powers.iter().filter(|m| *m != id) {
                    self.st_mut().shift_opinion(id, m, 3);
                }
                self.event(id, false, format!("The {title} meets at your invitation."));
            }
            OrgOrder::Found { draft } => {
                let mut members = vec![id.0.clone()];
                for f in &draft.founders {
                    if self.org_founder_answer(content, draft, id, f).accepted() {
                        members.push(f.clone());
                    }
                }
                if members.len() < 2 {
                    self.event(
                        id,
                        false,
                        format!("Nobody signs the charter of the {}.", draft.name.trim()),
                    );
                    return;
                }
                let names = self.org_name_list(content, &members);
                let powers: Vec<CountryId> = members
                    .iter()
                    .map(|m| CountryId(m.clone()))
                    .filter(|m| self.countries.contains_key(m))
                    .collect();
                self.org_create(draft, members, "own", Some(id));
                let list: Vec<&CountryId> = powers.iter().collect();
                self.world_news(&list, &format!("{names} found the {}.", draft.name.trim()));
            }
            OrgOrder::HomeRoute { vote, route } => {
                if let Some(h) = self.sc_mut().orgs.home.iter_mut().find(|h| h.id == *vote) {
                    h.route = *route;
                }
                self.event(id, false, format!("{} on the matter.", route.label()));
            }
            OrgOrder::Campaign { vote } => {
                self.strategy_spend(
                    id,
                    Account::External,
                    quote.cash.0,
                    "Campaign for a vote",
                    false,
                );
                if let Some(h) = self.sc_mut().orgs.home.iter_mut().find(|h| h.id == *vote) {
                    h.campaigned += 1;
                }
                self.event(id, false, "Your government takes its case to the country.");
            }
            OrgOrder::OptIn { org, article } => {
                let mut title = String::new();
                if let Some(o) = self.sc_mut().orgs.get_mut(*org) {
                    title = o.short.clone();
                    nudge(&mut o.cohesion, 2, 0, 100);
                    if let Some(m) = o.member_mut(&id.0) {
                        m.opt_outs.retain(|a| a != article);
                    }
                }
                let me = name(content, id);
                self.world_news(
                    &[id],
                    &format!(
                        "{me} takes part in the {title}'s {} after all.",
                        article.label().to_lowercase()
                    ),
                );
            }
        }
    }
}
/// "Two years", for months of talks.
pub fn org_years(months: i32) -> String {
    match months {
        ..=1 => "a month".into(),
        2..=23 => format!("{months} months"),
        _ => format!("{} years", (months + 6) / 12),
    }
}
/// Lower case at the start, unless the word is a name or an abbreviation.
pub(super) fn lower_first_plain(text: &str) -> String {
    let mut c = text.chars();
    match (c.next(), c.next()) {
        (Some(_), Some(b)) if b.is_lowercase() || b == ' ' => {
            let mut c = text.chars();
            let first = c.next().expect("a letter");
            first.to_lowercase().chain(c).collect()
        }
        _ => text.into(),
    }
}
