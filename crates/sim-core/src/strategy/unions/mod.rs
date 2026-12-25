//! Peaceful changes of statehood: smaller states that draw closer step by step or walk
//! away again, and unions between powers.
//!
//! A smaller state climbs a ladder: sphere of influence, association, protectorate by
//! agreement, integration treaty, union. Each step takes a year or more and ends with a
//! decision there. Powers negotiate a treaty, ratify it at home and then hand over one
//! power after another during a transition. A finished union is a [`Federation`].
//!
//! No country is ever deleted. After a full merger the junior state keeps its record as
//! a constituent state, because every other system expects each power to exist. Every
//! threshold, speed and size here is an AUTHORED GAME VALUE.
mod federation;
mod ladder;
mod leaving;
mod orders;
mod project;
mod terms;
mod union_ai;
pub use federation::*;
pub use ladder::*;
pub use leaving::*;
pub use orders::*;
pub use project::*;
pub use terms::*;

use super::*;

simple_enum!(
    /// How closely a smaller state is tied to its patron.
    StateStep {
        Associated => "Associated state",
        Protected => "Protectorate by agreement",
        Integrating => "Joining your country",
        United => "Part of your country",
    }
);
simple_enum!(
    /// Who decides over a step of statehood.
    VoteRoute {
        Parliament => "Vote in parliament",
        Referendum => "Referendum",
        Decree => "Decree",
    }
);
simple_enum!(
    /// How a government tries to win the decision.
    UnionManner {
        Fair => "Fair campaign",
        Pressure => "Economic pressure",
        Rigged => "Rigged count",
    }
);
simple_enum!(
    /// How deep a union between powers goes.
    UnionForm {
        Political => "Political union",
        Confederation => "Confederation",
        Federation => "Federation",
        Merger => "Full merger",
    }
);
simple_enum!(
    /// What the members decide together.
    FederalPower {
        Budget => "Common budget",
        Currency => "Common currency",
        Defence => "Common defence",
        Foreign => "Common foreign policy",
    }
);
simple_enum!(
    /// How the common government is chosen.
    FederalRule {
        Council => "Council of governments",
        President => "Elected president",
        Party => "Ruling party of the seat",
        Crown => "Shared head of state",
    }
);
simple_enum!(
    /// How votes in the common council are counted.
    PowerShare {
        Equal => "One state, one vote",
        Population => "Votes by population",
        SeatLeads => "The seat holds half the votes",
    }
);

/// A smaller state tied to a power by agreement.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateBond {
    pub patron: CountryId,
    /// `None` while the first talks run.
    pub step: Option<StateStep>,
    /// When the present step began.
    pub since: CampaignDay,
    /// When the first agreement took effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<CampaignDay>,
    /// Confidence of its government in the patron, 0 through 100.
    pub trust: i32,
    /// Share of its people who favour belonging, 0 through 100.
    pub support: i32,
    /// Schools, roads and broadcasts paid by the patron; fades.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub goodwill: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_programme: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub talks: Option<StateTalks>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_talks: Option<CampaignDay>,
    /// Pressure or a proven fraud is not forgotten.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub bitterness: i32,
    /// The people were never asked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub decreed: bool,
    /// Its own government and laws inside the union.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub home_rule: bool,
    /// Strength of the independence movement, 0 through 100.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub independence: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_demand: Option<CampaignDay>,
    /// Day of a referendum on leaving.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaving_vote: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateTalks {
    pub goal: StateStep,
    pub route: VoteRoute,
    pub manner: UnionManner,
    pub started: CampaignDay,
    pub ready: CampaignDay,
    /// Powers that protest in public.
    pub objections: Vec<CountryId>,
}
/// One finished change, for the chronicle on the page.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatehoodRecord {
    pub day: CampaignDay,
    pub text: String,
    /// Countries and states it concerns.
    pub about: Vec<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct UnionsState {
    pub bonds: BTreeMap<String, StateBond>,
    pub projects: Vec<UnionProject>,
    pub federations: Vec<Federation>,
    /// Decisions waiting for the player.
    pub matters: Vec<UnionMatter>,
    /// Newest last.
    pub records: Vec<StatehoodRecord>,
    /// The last time a government the player does not run began a union of powers.
    pub last_ai_project: Option<CampaignDay>,
    /// Members that left without leave, and the war over it.
    pub breakaways: Vec<Breakaway>,
    /// Countries where the question of union rests until this day.
    pub rest: BTreeMap<CountryId, CampaignDay>,
}
/// Something about statehood that waits for the player's answer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnionMatter {
    pub id: u64,
    pub day: CampaignDay,
    pub expires: CampaignDay,
    pub kind: UnionMatterKind,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnionMatterKind {
    /// Another power proposes a union.
    Invitation { project: u64 },
    /// A state of yours wants its own country back.
    Independence { state: String },
    /// Another power binds a state you care about.
    Approach { state: String, patron: CountryId },
    /// A member of a union you lead wants to leave.
    Secession { federation: u64, member: CountryId },
    /// A vote in the common council.
    Vote { federation: u64, vote: u64 },
}
simple_enum!(
    /// Answers to a matter of statehood.
    UnionChoice {
        Accept => "Accept",
        Decline => "Decline",
        HomeRule => "Grant home rule",
        HoldVote => "Let them vote",
        LetGo => "Grant independence",
        Refuse => "Refuse",
        Concede => "Make them an offer",
        Object => "Object in public",
        StaySilent => "Say nothing",
        VoteYes => "Vote yes",
        VoteNo => "Vote no",
        Abstain => "Abstain",
    }
);
/// One requirement with its number, for the ladder and the treaty desk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnionCondition {
    pub label: String,
    pub have: i32,
    pub need: i32,
    /// The number must stay at or below `need`.
    pub at_most: bool,
    /// Why the number is what it is, or what raises it.
    pub note: String,
}
impl UnionCondition {
    pub(in crate::strategy) fn least(
        label: impl Into<String>,
        have: i32,
        need: i32,
        note: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            have,
            need,
            at_most: false,
            note: note.into(),
        }
    }
    pub(in crate::strategy) fn most(
        label: impl Into<String>,
        have: i32,
        need: i32,
        note: impl Into<String>,
    ) -> Self {
        Self {
            at_most: true,
            ..Self::least(label, have, need, note)
        }
    }
    /// A plain yes or no.
    pub(in crate::strategy) fn yes(
        label: impl Into<String>,
        met: bool,
        note: impl Into<String>,
    ) -> Self {
        Self::least(label, i32::from(met), 1, note)
    }
    pub fn met(&self) -> bool {
        if self.at_most {
            self.have <= self.need
        } else {
            self.have >= self.need
        }
    }
    /// A yes-or-no condition has no number worth showing.
    pub fn plain(&self) -> bool {
        !self.at_most && self.need == 1 && (0..=1).contains(&self.have)
    }
}

/// Lasting effects owned by this system.
pub(super) const ASSOCIATES_SOURCE: &str = "Associated states";
pub(super) const UNION_SOURCE: &str = "Union of states";
pub(super) const UNION_BUDGET_SOURCE: &str = "Common budget of the union";
const RECORDS: usize = 60;

/// Move a percentage towards a level, never more than `pace` at once.
pub(in crate::strategy) fn approach(value: &mut i32, target: i32, pace: i32) {
    *value = (*value + (target - *value).clamp(-pace, pace)).clamp(0, 100);
}

impl World {
    pub fn unions_state(&self) -> Option<&UnionsState> {
        self.strategy.as_ref().map(|s| &s.unions)
    }
    pub(in crate::strategy) fn un(&self) -> &UnionsState {
        &self.st().unions
    }
    pub(in crate::strategy) fn un_mut(&mut self) -> &mut UnionsState {
        &mut self.st_mut().unions
    }
    pub fn state_bond(&self, code: &str) -> Option<&StateBond> {
        self.unions_state()?.bonds.get(code)
    }
    pub(in crate::strategy) fn record_statehood(&mut self, about: &[&str], text: &str) {
        let day = self.day;
        let list = &mut self.un_mut().records;
        list.push(StatehoodRecord {
            day,
            text: with_articles(text),
            about: about.iter().map(ToString::to_string).collect(),
        });
        if list.len() > RECORDS {
            list.remove(0);
        }
    }
    pub(in crate::strategy) fn union_matter(
        &mut self,
        days: u32,
        kind: UnionMatterKind,
        news: &str,
    ) {
        let day = self.day;
        let id = self.st_mut().allocate();
        self.un_mut().matters.push(UnionMatter {
            id,
            day,
            expires: CampaignDay::new(day.units() + days),
            kind,
        });
        self.note_card();
        let player = self.player.clone();
        self.event(&player, true, news.to_string());
    }

    // ---- Daily and monthly ----------------------------------------------------

    pub(in crate::strategy) fn unions_daily(&mut self, content: &Content) {
        self.finish_state_talks(content);
        self.hold_leaving_votes(content);
        self.step_union_projects(content);
        self.federations_daily(content);
        self.lapse_union_matters(content);
    }
    pub(in crate::strategy) fn unions_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.settle_state_bonds(content);
        self.federations_monthly(content);
        for id in ids {
            self.statehood_accounts(content, id);
        }
    }
    pub(in crate::strategy) fn lapse_union_matters(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<UnionMatter> = self
            .un()
            .matters
            .iter()
            .filter(|m| m.expires <= day || !self.union_matter_lives(m))
            .cloned()
            .collect();
        for m in due {
            self.un_mut().matters.retain(|x| x.id != m.id);
            if self.union_matter_lives(&m) {
                let silence = match m.kind {
                    UnionMatterKind::Invitation { .. } => UnionChoice::Decline,
                    UnionMatterKind::Independence { .. } | UnionMatterKind::Secession { .. } => {
                        UnionChoice::Refuse
                    }
                    UnionMatterKind::Approach { .. } => UnionChoice::StaySilent,
                    UnionMatterKind::Vote { .. } => UnionChoice::Abstain,
                };
                self.answer_union_matter(content, &m, silence);
            }
        }
    }
    fn union_matter_lives(&self, m: &UnionMatter) -> bool {
        let me = &self.player;
        match &m.kind {
            UnionMatterKind::Invitation { project } => self
                .un()
                .projects
                .iter()
                .any(|p| p.id == *project && p.stage == ProjectStage::Invited),
            UnionMatterKind::Independence { state } => self
                .state_bond(state)
                .is_some_and(|b| &b.patron == me && b.step >= Some(StateStep::Protected)),
            UnionMatterKind::Approach { state, .. } => {
                self.state_bond(state).is_some_and(|b| b.talks.is_some())
            }
            UnionMatterKind::Secession { federation, member } => self
                .federation(*federation)
                .is_some_and(|f| &f.leader == me && f.members.contains_key(member)),
            UnionMatterKind::Vote { federation, vote } => self
                .federation(*federation)
                .is_some_and(|f| f.vote.as_ref().is_some_and(|v| v.id == *vote)),
        }
    }
    /// Choices for a matter, each with its consequence.
    pub fn union_choices(&self, content: &Content, m: &UnionMatter) -> Vec<(UnionChoice, String)> {
        use UnionChoice as C;
        match &m.kind {
            UnionMatterKind::Invitation { .. } => vec![
                (
                    C::Accept,
                    "Talks begin. Nothing binds you until your country has ratified the treaty."
                        .into(),
                ),
                (
                    C::Decline,
                    "−4 opinion. They will not ask again for five years.".into(),
                ),
            ],
            UnionMatterKind::Independence { state } => self.independence_choices(content, state),
            UnionMatterKind::Approach { patron, .. } => vec![
                (
                    C::Object,
                    format!(
                        "15 influence. {OBJECTION_WEIGHT} points against them in the decision, −8 opinion with {}.",
                        crate::strategy::views::name(content, patron)
                    ),
                ),
                (C::StaySilent, "Nothing changes between you.".into()),
            ],
            UnionMatterKind::Secession { federation, member } => {
                self.secession_choices(content, *federation, member)
            }
            UnionMatterKind::Vote { .. } => vec![
                (C::VoteYes, "Your votes count in favour.".into()),
                (C::VoteNo, "Your votes count against.".into()),
                (C::Abstain, "Your votes are not counted.".into()),
            ],
        }
    }
    pub(in crate::strategy) fn answer_union_matter(
        &mut self,
        content: &Content,
        m: &UnionMatter,
        choice: UnionChoice,
    ) {
        match &m.kind {
            UnionMatterKind::Invitation { project } => {
                self.answer_invitation(content, *project, choice == UnionChoice::Accept);
            }
            UnionMatterKind::Independence { state } => {
                self.answer_independence(content, state, choice);
            }
            UnionMatterKind::Approach { state, .. } => {
                if choice == UnionChoice::Object {
                    let me = self.player.clone();
                    self.object_to_talks(content, &me, state);
                }
            }
            UnionMatterKind::Secession { federation, member } => {
                if choice == UnionChoice::Concede {
                    self.concede_to_member(content, *federation, member);
                } else {
                    let consent = choice == UnionChoice::LetGo;
                    self.answer_secession(content, *federation, member, consent);
                }
            }
            UnionMatterKind::Vote { federation, .. } => {
                let ballot = match choice {
                    UnionChoice::VoteYes => 1,
                    UnionChoice::VoteNo => -1,
                    _ => 0,
                };
                let me = self.player.clone();
                self.cast_federal_vote(*federation, &me, ballot);
            }
        }
    }

    // ---- What a union forbids ---------------------------------------------------

    /// Orders that an agreement of statehood takes out of a government's hands.
    pub(in crate::strategy) fn statehood_bar(
        &self,
        content: &Content,
        actor: &CountryId,
        action: &StrategyAction,
    ) -> Result<(), String> {
        use crate::strategy::views::{name, target_name};
        use StatecraftOrder as S;
        use StrategyAction as A;
        use TheatreOrder as T;
        if self.un().federations.is_empty() && self.un().bonds.is_empty() {
            return Ok(());
        }
        // A protectorate has handed its foreign relations to its patron.
        let courted = match action {
            A::AssignEnvoy { target } | A::Develop { target } | A::Intervene { target } => {
                Some(target)
            }
            _ => None,
        };
        if let Some(code) = courted {
            if let Some(b) = self
                .state_bond(code)
                .filter(|b| b.step >= Some(StateStep::Protected) && &b.patron != actor)
            {
                return Err(format!(
                    "{} conducts the foreign relations of {}.",
                    name(content, &b.patron),
                    target_name(content, code)
                ));
            }
            if let Some(f) = self.federation_of_small(code).filter(|f| {
                f.shares(FederalPower::Foreign, self.day) && !f.members.contains_key(actor)
            }) {
                return Err(format!(
                    "{} belongs to the {}, which speaks for it abroad.",
                    target_name(content, code),
                    f.title
                ));
            }
        }
        let Some(f) = self.federation_of(actor) else {
            return Ok(());
        };
        let fellow = |t: &CountryId| f.members.contains_key(t);
        let hostile = match action {
            A::DeclareWar { target, .. }
            | A::Denounce { target }
            | A::Destabilise { target }
            | A::BreakPact { target, .. }
            | A::ProposePact {
                target,
                pact: Pact::Sanctions,
            }
            | A::Trade(TradeOrder::Sanction { target, .. })
            | A::Trade(TradeOrder::EnergyCoalition { target, .. })
            | A::Statecraft(
                S::StartCrisis { target, .. }
                | S::DeclareRivalry { target }
                | S::JoinContainment { target }
                | S::RunOperation { target, .. }
                | S::Alliance {
                    target,
                    action: AllianceMove::GiveNotice,
                },
            )
            | A::Theatre(T::Strike { target, .. }) => Some(target),
            _ => None,
        };
        if let Some(t) = hostile
            && fellow(t)
        {
            return Err(format!(
                "You and {} belong to the {}. Leave it first.",
                name(content, t),
                f.title
            ));
        }
        if let A::Theatre(T::Invade { target } | T::BuildCase { target }) = action
            && (f.small.contains_key(target) || fellow(&CountryId(target.clone())))
        {
            return Err(format!(
                "{} belongs to the {}.",
                target_name(content, target),
                f.title
            ));
        }
        if &f.leader == actor {
            return Ok(());
        }
        let abroad = matches!(
            action,
            A::DeclareWar { .. }
                | A::ProposePact { .. }
                | A::BreakPact { .. }
                | A::Intervene { .. }
                | A::Statecraft(
                    S::StartCrisis { .. }
                        | S::DeclareRivalry { .. }
                        | S::JoinContainment { .. }
                        | S::Alliance { .. }
                )
                | A::Theatre(T::Invade { .. } | T::BuildCase { .. } | T::Strike { .. })
        );
        if abroad && f.shares(FederalPower::Foreign, self.day) {
            return Err(format!(
                "Foreign policy belongs to the {}, led by {}. Win its leadership to give this order.",
                f.title,
                name(content, &f.leader)
            ));
        }
        let forces = matches!(
            action,
            A::Recruit { .. } | A::Mobilise { .. } | A::LaunchOffensive { .. }
        );
        if forces && f.merged {
            return Err(format!(
                "The {} has one army, commanded by {}.",
                f.title,
                name(content, &f.leader)
            ));
        }
        Ok(())
    }

    pub(in crate::strategy) fn unions_validate(&self, content: &Content) -> Result<(), String> {
        let (state, rules) = (self.st(), content.strategy.as_ref().expect("rules"));
        let u = &state.unions;
        let fail = |what: &str| Err(format!("Invalid statehood state: {what}"));
        let known = |id: &CountryId| state.nations.contains_key(id);
        let percent = |v: i32| (0..=100).contains(&v);
        let mut open = std::collections::BTreeSet::new();
        for (code, b) in &u.bonds {
            if rules.minor(code).is_none()
                || !known(&b.patron)
                || ![b.trust, b.support, b.goodwill, b.bitterness, b.independence]
                    .iter()
                    .all(|v| percent(*v))
                || b.since > self.day
                || b.step.is_none() && b.talks.is_none() && b.next_talks.is_none()
                || b.talks
                    .as_ref()
                    .is_some_and(|t| t.ready <= t.started || t.objections.iter().any(|o| !known(o)))
                || b.step == Some(StateStep::United)
                    && state
                        .theatre
                        .holdings
                        .get(code)
                        .is_none_or(|h| !h.annexed || h.owner != b.patron)
            {
                return fail(&format!("ties of {code}"));
            }
        }
        for p in &u.projects {
            if p.id >= state.next_id
                || p.members.len() < 2
                || !p.members.keys().all(known)
                || !p.members.contains_key(&p.terms.seat)
                || p.members.values().any(|m| !percent(m.support))
            {
                return fail("treaty of union");
            }
        }
        for f in &u.federations {
            if f.id >= state.next_id
                || f.members.len() + f.small.len() < 2
                || f.members.is_empty()
                || !f.members.keys().all(known)
                || !f.members.contains_key(&f.leader)
                || !f.members.contains_key(&f.seat)
                || f.small.keys().any(|c| rules.minor(c).is_none())
                || !percent(f.cohesion)
                || !(0..=MAX_FEDERAL_BUDGET).contains(&f.budget)
                || f.members
                    .values()
                    .any(|m| !percent(m.support) || !percent(m.discontent))
                || f.small.values().any(|m| !percent(m.support))
            {
                return fail("federation");
            }
            // Nobody belongs to two unions.
            if f.members.keys().any(|m| !open.insert(m.0.clone()))
                || f.small.keys().any(|m| !open.insert(m.clone()))
            {
                return fail("two unions with one member");
            }
        }
        if u.matters
            .iter()
            .any(|m| m.id >= state.next_id || m.day > self.day)
            || u.breakaways.iter().any(|b| !known(&b.member))
        {
            return fail("open matters");
        }
        Ok(())
    }
}
