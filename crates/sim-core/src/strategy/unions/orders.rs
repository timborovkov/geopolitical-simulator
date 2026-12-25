//! Orders about statehood: what each one costs, needs and does.
use super::*;
use crate::strategy::views::{money_text, name, target_name};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnionOrder {
    /// Talks with a smaller state about the next step.
    OpenTalks {
        state: String,
        route: VoteRoute,
        manner: UnionManner,
    },
    BreakOffTalks {
        state: String,
    },
    /// Schools, clinics and broadcasts in a state tied to you.
    Programme {
        state: String,
    },
    /// Protest against another power's talks with a state.
    ObjectToTalks {
        state: String,
    },
    HomeRule {
        state: String,
    },
    LeavingVote {
        state: String,
    },
    /// Let a state go in peace, or end an agreement with it.
    GrantIndependence {
        state: String,
    },
    /// A union between powers, or an invitation into the one you lead.
    ProposeUnion {
        partners: Vec<CountryId>,
        terms: UnionTerms,
    },
    ChooseRoute {
        project: u64,
        route: VoteRoute,
    },
    CampaignForUnion {
        project: u64,
    },
    AbandonUnion {
        project: u64,
    },
    FederalMotion {
        motion: FederalMotion,
    },
    /// Work for the leadership before the next election.
    RunForLeadership,
    LeaveUnion,
    AnswerUnionMatter {
        matter: u64,
        choice: UnionChoice,
    },
}

impl World {
    fn weight_cost(&self, content: &Content, code: &str) -> i32 {
        self.minor_weight(content, code)
    }
    pub(crate) fn union_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &UnionOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let state = self.st();
        let nation = &state.nations[actor];
        let is_player = actor == &self.player;
        let known = |code: &str| {
            if state.minors.contains_key(code) {
                Ok(target_name(content, code))
            } else {
                Err("Unknown state.".to_string())
            }
        };
        let own = |code: &str| {
            self.state_bond(code)
                .filter(|b| &b.patron == actor && b.step.is_some())
                .ok_or_else(|| format!("{} has no agreement with you.", target_name(content, code)))
        };
        match order {
            UnionOrder::OpenTalks {
                state: code,
                route,
                manner,
            } => {
                let place = known(code)?;
                self.occupied_refusal(content, code)?;
                self.full_nation_refusal(content, code, "Propose a federation instead.")?;
                let goal = self.next_state_step(content, actor, code)?;
                if let Some(o) = &nation.overlord {
                    return Err(format!(
                        "{} conducts your foreign policy.",
                        name(content, o)
                    ));
                }
                if let Some(b) = self.state_bond(code) {
                    if b.talks.is_some() {
                        return Err(if &b.patron == actor {
                            format!("Talks with {place} are already running.")
                        } else {
                            format!(
                                "{place} is already in talks with {}.",
                                name(content, &b.patron)
                            )
                        });
                    }
                    if &b.patron == actor
                        && let Some(d) = b.next_talks.filter(|d| *d > self.day)
                    {
                        return Err(format!(
                            "{place} will not talk again before {}.",
                            spelled(d)
                        ));
                    }
                }
                if goal == StateStep::Integrating
                    && let Some(why) = Self::forbidden_union(actor, code)
                {
                    return Err(format!("{why}."));
                }
                if !self.state_routes(code).contains(route) {
                    return Err(match route {
                        VoteRoute::Decree => {
                            format!(
                                "{place} elects its government. It cannot be signed away by decree."
                            )
                        }
                        _ => format!("{place} has no parliament that could decide this."),
                    });
                }
                if state.minors[code].sphere.as_ref() != Some(actor) {
                    return Err(format!("{place} is not in your sphere of influence."));
                }
                if let Some(c) = self
                    .state_conditions(content, actor, code, goal)
                    .iter()
                    // A ruler who signs alone does not wait for the people.
                    .find(|c| {
                        !c.met() && !(*route == VoteRoute::Decree && c.label.starts_with("Support"))
                    })
                {
                    return Err(if c.plain() {
                        format!("Not met: {}.", c.label.to_lowercase())
                    } else {
                        format!(
                            "{}: {}, {} {} needed.",
                            c.label,
                            c.have,
                            if c.at_most { "at most" } else { "at least" },
                            c.need
                        )
                    });
                }
                let (points, cash) = self.state_cost(content, actor, code, goal);
                q.influence = points;
                q.cash = Money(cash);
                q.days = Some(goal.needs().talks);
                q.lines.push(goal.about().into());
                let vote = self.state_vote(content, actor, code, *route, *manner);
                q.lines.push(format!(
                    "{}: {}% expected, {}% needed. {}% chance today.",
                    route.label(),
                    vote.expected,
                    vote.need,
                    vote.chance
                ));
                q.lines.push(manner.about().into());
                let weight = self.weight_cost(content, code);
                let infamy = statehood_infamy(goal, weight, *manner, false);
                if infamy > 0 {
                    q.lines.push(format!(
                        "+{infamy} infamy if it succeeds. Annexing it by force would bring +{}.",
                        annexation_infamy(weight)
                    ));
                }
                if *manner == UnionManner::Rigged {
                    q.lines.push(format!(
                        "{FRAUD_EXPOSED}% risk that the fraud is proven: +{} infamy and no agreement.",
                        statehood_infamy(goal, weight, *manner, true)
                    ));
                }
                if goal > StateStep::Associated {
                    let against = self.state_objectors(actor, code);
                    if !against.is_empty() {
                        let names: Vec<String> =
                            against.iter().map(|(c, _)| name(content, c)).collect();
                        q.lines.push(format!("Could object: {}.", and_list(&names)));
                    }
                }
            }
            UnionOrder::BreakOffTalks { state: code } => {
                let place = known(code)?;
                if self
                    .state_bond(code)
                    .is_none_or(|b| &b.patron != actor || b.talks.is_none())
                {
                    return Err(format!("There are no talks with {place}."));
                }
                q.lines
                    .push("What was spent is lost. No new talks for five years.".into());
            }
            UnionOrder::Programme { state: code } => {
                let place = known(code)?;
                let b = own(code)?;
                if let Some(d) = b.next_programme.filter(|d| *d > self.day) {
                    return Err(format!("The last programme runs until {}.", spelled(d)));
                }
                let weight = self.weight_cost(content, code);
                q.influence = 8 + weight;
                q.cash = Money(self.bps(content, actor, 2 + weight / 2).max(1));
                q.lines.push(format!(
                    "+{PROGRAMME_GAIN} support in {place} over the coming months, +{} trust. It fades slowly.",
                    PROGRAMME_GAIN / 3
                ));
            }
            UnionOrder::ObjectToTalks { state: code } => {
                let place = known(code)?;
                let Some((b, t)) = self
                    .state_bond(code)
                    .and_then(|b| Some((b, b.talks.as_ref()?)))
                else {
                    return Err(format!("There are no talks about {place}."));
                };
                if &b.patron == actor {
                    return Err("These are your own talks.".into());
                }
                if t.objections.contains(actor) {
                    return Err("You have already objected.".into());
                }
                if self.speaks_for(actor) == b.patron {
                    return Err("You belong to the same union.".into());
                }
                q.influence = 15;
                q.lines.push(format!(
                    "{OBJECTION_WEIGHT} points against them in the decision. −8 opinion with {}.",
                    name(content, &b.patron)
                ));
            }
            UnionOrder::HomeRule { state: code } => {
                let place = known(code)?;
                let conquered = self.holder_of(code) == Some((actor.clone(), true));
                let bond = self
                    .state_bond(code)
                    .filter(|b| &b.patron == actor && b.step >= Some(StateStep::Protected));
                if bond.is_none() && !conquered {
                    return Err(format!("{place} already governs itself."));
                }
                if bond.is_some_and(|b| b.home_rule) {
                    return Err(format!("{place} already has home rule."));
                }
                q.influence = 10;
                q.lines.push("Its own parliament, laws and schools.".into());
                q.lines.push(if conquered {
                    "The wish for independence settles 22 points lower. Half of its yield stays there.".into()
                } else {
                    "The wish for independence settles 22 points lower.".into()
                });
            }
            UnionOrder::LeavingVote { state: code } => {
                let place = known(code)?;
                let b = own(code)?;
                if b.step < Some(StateStep::Protected) {
                    return Err(format!("{place} is free to leave without a vote."));
                }
                if b.leaving_vote.is_some() {
                    return Err("The day of the vote is already set.".into());
                }
                let vote = self.leaving_result(content, code);
                q.days = Some(LEAVING_VOTE_DAYS);
                q.lines.push(format!(
                    "Expected for leaving: {}%, {}% needed. {}% chance today.",
                    vote.expected, vote.need, vote.chance
                ));
                q.lines
                    .push("A lost vote settles the question for ten years.".into());
            }
            UnionOrder::GrantIndependence { state: code } => {
                let place = known(code)?;
                let held = self.holder_of(code).filter(|(o, _)| o == actor);
                if own(code).is_err() && !held.as_ref().is_some_and(|(_, a)| *a) {
                    return Err(format!("{place} is not yours to release."));
                }
                if self.state_bond(code).and_then(|b| b.step) == Some(StateStep::Associated) {
                    q.lines
                        .push("The agreement ends. It keeps a good memory of you.".into());
                } else {
                    q.lines
                        .push("It becomes an independent state again.".into());
                }
                q.lines.push(
                    "+5 opinion with every power, +3 prestige. It stays close to you.".into(),
                );
            }
            UnionOrder::ProposeUnion { partners, terms } => {
                self.propose_terms(content, actor, partners, terms, &mut q)?;
            }
            UnionOrder::ChooseRoute { project, route } => {
                let p = self.own_project(actor, *project)?;
                if p.stage == ProjectStage::Invited {
                    return Err("Answer the invitation first.".into());
                }
                if !self.treaty_routes(content, actor).contains(route) {
                    return Err(match route {
                        VoteRoute::Decree => {
                            "An elected government cannot ratify by decree.".into()
                        }
                        _ => "No parliament of yours could decide this freely.".to_string(),
                    });
                }
                if p.members[actor].route == *route {
                    return Err("This is already the plan.".into());
                }
                q.lines.push(match route {
                    VoteRoute::Referendum => {
                        "All citizens vote. More than half must agree.".to_string()
                    }
                    VoteRoute::Parliament => format!(
                        "Every chamber votes. More than {}% must agree.",
                        p.terms.form.majority()
                    ),
                    VoteRoute::Decree => {
                        "You sign alone. Loyalty −8 for five years, unrest +6 for three.".into()
                    }
                });
            }
            UnionOrder::CampaignForUnion { project } => {
                let p = self.own_project(actor, *project)?;
                let m = &p.members[actor];
                if p.stage == ProjectStage::Invited {
                    return Err("Answer the invitation first.".into());
                }
                if let Some(d) = m.next_campaign.filter(|d| *d > self.day) {
                    return Err(format!("The present campaign runs until {}.", spelled(d)));
                }
                if m.campaign >= CAMPAIGN_CAP {
                    return Err("Everybody has heard your arguments by now.".into());
                }
                q.influence = 15;
                q.cash = Money(self.bps(content, actor, 2).max(1));
                q.days = Some(UNION_CAMPAIGN_DAYS);
                q.lines.push(format!(
                    "+{} support at home over the coming months. Campaigns add up to +{CAMPAIGN_CAP}.",
                    CAMPAIGN_GAIN.min(CAMPAIGN_CAP - m.campaign)
                ));
            }
            UnionOrder::AbandonUnion { project } => {
                self.own_project(actor, *project)?;
                q.lines.push(
                    "−4 prestige, −8 opinion with every partner. No new attempt for five years."
                        .into(),
                );
            }
            UnionOrder::FederalMotion { motion } => {
                let f = self.federation_of(actor).ok_or("You belong to no union.")?;
                if f.vote.is_some() {
                    return Err("The council already debates a motion.".into());
                }
                if let Some(d) = f.next_motion.filter(|d| *d > self.day) {
                    return Err(format!(
                        "The council takes new motions from {}.",
                        spelled(d)
                    ));
                }
                self.federal_motion_legal(content, f, motion)?;
                q.influence = 20;
                q.days = Some(MOTION_DAYS);
                let v = FederalVote {
                    id: 0,
                    motion: motion.clone(),
                    by: actor.clone(),
                    ends: self.day,
                    ballots: [(actor.clone(), 1)].into(),
                };
                let (yes, no) = self.federal_count(content, f, &v);
                q.lines.push(format!(
                    "{}% of the votes in favour today; more than {}% needed.",
                    yes * 100 / (yes + no).max(1),
                    motion.need()
                ));
            }
            UnionOrder::RunForLeadership => {
                let f = self.federation_of(actor).ok_or("You belong to no union.")?;
                let Some(until) = f.term_until else {
                    return Err("The constitution gives the leadership to the seat.".into());
                };
                if until.units() > self.day.units() + 365 {
                    return Err(format!(
                        "The next election is on {}. The campaign opens a year before.",
                        spelled(until)
                    ));
                }
                if f.members[actor].campaign >= LEADERSHIP_CAP {
                    return Err("Your campaign is already everywhere.".into());
                }
                q.influence = 20;
                q.cash = Money(self.bps(content, actor, 1).max(1));
                q.lines.push(format!(
                    "+8 points for your candidate, up to +24. You stand at {}% today.",
                    self.federal_race(content, f)
                        .get(actor)
                        .copied()
                        .unwrap_or(0)
                ));
            }
            UnionOrder::LeaveUnion => {
                let f = self.federation_of(actor).ok_or("You belong to no union.")?;
                let m = &f.members[actor];
                if let Some(d) = m.leaves {
                    return Err(format!("You leave on {}.", spelled(d)));
                }
                if let Some(d) = m.next_demand.filter(|d| *d > self.day) {
                    return Err(format!("The question is closed until {}.", spelled(d)));
                }
                if state.wars_of(actor).next().is_some() {
                    return Err("Not in the middle of a common war.".into());
                }
                q.influence = 30;
                if f.exit_right || &f.leader == actor {
                    q.days = Some(EXIT_DAYS);
                    q.lines.push(format!(
                        "You leave the {} in a year. −10 opinion with every member.",
                        f.title
                    ));
                } else {
                    q.lines.push(format!(
                        "The treaty knows no exit. If {} refuses, you break away and it means war.",
                        name(content, &f.leader)
                    ));
                }
            }
            UnionOrder::AnswerUnionMatter { matter, choice } => {
                if !is_player {
                    return Err("This decision belongs to another government.".into());
                }
                let m = self
                    .un()
                    .matters
                    .iter()
                    .find(|m| m.id == *matter)
                    .ok_or("This question is settled.")?;
                let (_, text) = self
                    .union_choices(content, m)
                    .into_iter()
                    .find(|(c, _)| c == choice)
                    .ok_or("That is not an answer to this question.")?;
                // The answer itself charges what it costs; it must be there.
                let (points, cash) = match (choice, &m.kind) {
                    (UnionChoice::Object, _) => (15, 0),
                    (UnionChoice::Concede, _) => (20, self.bps(content, actor, 20)),
                    _ => (0, 0),
                };
                if nation.influence < points * 100 {
                    return Err(format!("Needs {points} influence."));
                }
                if self.countries[actor].available_cash().0 < cash {
                    return Err(format!("Needs {} in cash.", money_text(cash)));
                }
                q.lines.push(text);
            }
        }
        Ok(q)
    }
    fn own_project(&self, actor: &CountryId, id: u64) -> Result<&UnionProject, String> {
        self.un()
            .projects
            .iter()
            .find(|p| p.id == id && p.members.contains_key(actor))
            .ok_or_else(|| "There is no such plan any more.".into())
    }
    pub fn federal_motion_legal(
        &self,
        content: &Content,
        f: &Federation,
        motion: &FederalMotion,
    ) -> Result<(), String> {
        let ids: Vec<CountryId> = f.members.keys().cloned().collect();
        match motion {
            FederalMotion::Share(p) if f.powers.contains_key(p) => {
                Err("This power is already shared.".into())
            }
            FederalMotion::Share(FederalPower::Foreign)
                if !f.shares(FederalPower::Defence, self.day) =>
            {
                Err("A common foreign policy needs a common defence first.".into())
            }
            FederalMotion::Share(FederalPower::Currency) if !self.currency_can_unite(&ids) => {
                Err("No member uses a shared currency that the others could join.".into())
            }
            FederalMotion::Return(p) if !f.powers.contains_key(p) => {
                Err("The members already hold this power.".into())
            }
            FederalMotion::Return(FederalPower::Currency) => Err(
                "One money cannot be split by a motion. A member would have to leave it.".into(),
            ),
            FederalMotion::Return(FederalPower::Defence)
                if f.powers.contains_key(&FederalPower::Foreign) =>
            {
                Err("A common foreign policy cannot do without a common defence.".into())
            }
            FederalMotion::Share(_) | FederalMotion::Return(_) if f.merged => {
                Err("There is only one country left. Dissolve it instead.".into())
            }
            FederalMotion::Budget(v) => {
                if !f.powers.contains_key(&FederalPower::Budget) {
                    Err("There is no common budget yet.".into())
                } else if !(20..=MAX_FEDERAL_BUDGET).contains(v) || *v == f.budget {
                    Err("Choose another size between 0.2% and 3% of output.".into())
                } else {
                    Ok(())
                }
            }
            FederalMotion::Admit(code) => {
                self.may_join_as_state(content, code, &ids)?;
                let place = target_name(content, code);
                let minor = &self.st().minors[code];
                if !minor.sphere.as_ref().is_some_and(|o| ids.contains(o)) {
                    return Err(format!("{place} is not in the sphere of a member."));
                }
                match self
                    .state_bond(code)
                    .filter(|b| ids.contains(&b.patron) && b.step.is_some())
                {
                    Some(b) if b.support >= 40 => Ok(()),
                    Some(b) => Err(format!(
                        "Only {}% of its people want to join; 40% are needed.",
                        b.support
                    )),
                    None => Err(format!(
                        "{place} must first be an associated state of a member."
                    )),
                }
            }
            FederalMotion::Rule(r) if *r == f.rule => {
                Err("This is already the constitution.".into())
            }
            FederalMotion::Merge => {
                let years = (self.day.units() - f.founded.units()) / 365;
                if f.form == UnionForm::Merger {
                    Err("This is already decided.".into())
                } else if f.form != UnionForm::Federation || years < 10 {
                    Err("Only a federation of at least ten years can become one country.".into())
                } else if f.cohesion < 80 {
                    Err(format!("Cohesion is {}; 80 is needed.", f.cohesion))
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
    fn propose_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        partners: &[CountryId],
        terms: &UnionTerms,
        q: &mut Quote,
    ) -> Result<(), String> {
        let state = self.st();
        if partners.is_empty() || partners.len() >= MOST_FOUNDERS {
            return Err(format!("Choose one to {} partners.", MOST_FOUNDERS - 1));
        }
        let mut ids = vec![actor.clone()];
        for p in partners {
            if ids.contains(p) || !state.nations.contains_key(p) {
                return Err("Choose different governments.".into());
            }
            ids.push(p.clone());
        }
        let home = self.federation_of(actor);
        if let Some(f) = home {
            if &f.leader != actor {
                return Err(format!(
                    "Only {} can invite others into the {}.",
                    name(content, &f.leader),
                    f.title
                ));
            }
            if partners.len() > 1 {
                return Err("Invite one country at a time.".into());
            }
            if f.as_terms() != *terms {
                return Err("A new member joins on the terms of the union.".into());
            }
        } else {
            terms.check()?;
            if !ids.contains(&terms.seat) {
                return Err("The seat must be in a member country.".into());
            }
        }
        if let Some(p) = partners.iter().find_map(|p| self.federation_of(p)) {
            return Err(format!("A partner already belongs to the {}.", p.title));
        }
        if let Some(p) = self
            .un()
            .projects
            .iter()
            .find(|p| ids.iter().any(|i| p.members.contains_key(i)))
        {
            return Err(format!("The {} is still being negotiated.", p.terms.title));
        }
        if let Some((who, d)) = ids.iter().find_map(|i| {
            self.un()
                .rest
                .get(i)
                .filter(|d| **d > self.day)
                .map(|d| (i, d))
        }) {
            return Err(format!(
                "The question is closed in {} until {}.",
                name(content, who),
                spelled(*d)
            ));
        }
        if let Some(c) = self
            .union_conditions(content, &ids, terms)
            .iter()
            .find(|c| !c.met())
        {
            return Err(if c.plain() {
                format!("Not met: {}. {}", c.label.to_lowercase(), c.note)
            } else {
                format!(
                    "{}: {}, {} {} needed. {}",
                    c.label,
                    c.have,
                    if c.at_most { "at most" } else { "at least" },
                    c.need,
                    c.note
                )
            });
        }
        let depth = terms.form as i32;
        q.influence = 60 + 30 * depth;
        q.cash = Money(self.bps(content, actor, 2 + 2 * depth));
        q.days = Some(terms.form.needs().talks);
        q.lines.push(terms.form.about().into());
        q.lines.push(format!(
            "Every country must ratify the treaty {RATIFICATION_DAYS} days after the talks."
        ));
        // The least willing government decides.
        let answer = partners
            .iter()
            .filter(|p| **p != self.player)
            .map(|p| self.union_answer(content, p, &ids, actor, terms))
            .min_by_key(Acceptance::score);
        q.acceptance = answer;
        Ok(())
    }

    pub(crate) fn union_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &UnionOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let told = |w: &Self| w.event_sequences.as_ref().and_then(|s| s.get(id)).copied();
        let before = told(self);
        if quote.cash.0 > 0 && !refused {
            self.strategy_spend(
                id,
                Account::External,
                quote.cash.0,
                "Unions and agreements",
                false,
            );
        }
        let day = self.day;
        match order {
            UnionOrder::OpenTalks {
                state,
                route,
                manner,
            } => self.begin_state_talks(content, id, state, *route, *manner),
            UnionOrder::BreakOffTalks { state } => {
                let b = self.un_mut().bonds.get_mut(state).expect("tie");
                b.talks = None;
                b.next_talks = Some(CampaignDay::new(day.units() + RETRY_DAYS));
                b.trust = (b.trust - 4).max(0);
                let text = format!(
                    "{} breaks off the talks with {}.",
                    name(content, id),
                    target_name(content, state)
                );
                self.world_news(&[id], &text);
            }
            UnionOrder::Programme { state } => {
                let b = self.un_mut().bonds.get_mut(state).expect("tie");
                b.goodwill = (b.goodwill + PROGRAMME_GAIN).min(GOODWILL_CAP);
                b.next_programme = Some(CampaignDay::new(day.units() + PROGRAMME_DAYS));
                let place = target_name(content, state);
                self.event(
                    id,
                    false,
                    format!("Schools, clinics and broadcasts open in {place}."),
                );
            }
            UnionOrder::ObjectToTalks { state } => {
                // The shared charge has already been made.
                self.nation_mut(id).influence += quote.influence * 100;
                self.object_to_talks(content, id, state);
            }
            UnionOrder::HomeRule { state } => self.grant_home_rule(content, state),
            UnionOrder::LeavingVote { state } => self.call_leaving_vote(content, state),
            UnionOrder::GrantIndependence { state } => {
                self.grant_independence(content, state, true);
            }
            UnionOrder::ProposeUnion { partners, terms } => {
                if refused {
                    let reason = quote
                        .acceptance
                        .iter()
                        .flat_map(|a| &a.reasons)
                        .min_by_key(|r| r.1)
                        .map_or_else(String::new, |r| r.0.to_lowercase());
                    let names: Vec<String> = partners.iter().map(|p| name(content, p)).collect();
                    let until = CampaignDay::new(day.units() + 720);
                    self.un_mut().rest.insert(id.clone(), until);
                    self.event(
                        id,
                        false,
                        format!("{} will not sign: {reason}.", and_list(&names)),
                    );
                    return Ok(());
                }
                let joining = self.federation_of(id).map(|f| f.id);
                self.start_union_project(content, id, partners, terms, joining);
            }
            UnionOrder::ChooseRoute { project, route } => {
                if let Some(m) = self.project_member(*project, id) {
                    m.route = *route;
                }
            }
            UnionOrder::CampaignForUnion { project } => {
                if let Some(m) = self.project_member(*project, id) {
                    m.campaign = (m.campaign + CAMPAIGN_GAIN).min(CAMPAIGN_CAP);
                    m.next_campaign = Some(CampaignDay::new(day.units() + UNION_CAMPAIGN_DAYS));
                }
            }
            UnionOrder::AbandonUnion { project } => {
                let why = format!("{} walks away.", name(content, id));
                self.drop_union_project(*project, Some(id), &why);
            }
            UnionOrder::FederalMotion { motion } => {
                let f = self.federation_of(id).map(|f| f.id).expect("union");
                self.open_federal_vote(content, f, id, motion);
            }
            UnionOrder::RunForLeadership => {
                let f = self.federation_of(id).map(|f| f.id).expect("union");
                if let Some(m) = self.fed_mut(f).and_then(|f| f.members.get_mut(id)) {
                    m.campaign = (m.campaign + 8).min(LEADERSHIP_CAP);
                }
            }
            UnionOrder::LeaveUnion => {
                let f = self.federation_of(id).map(|f| f.id).expect("union");
                self.demand_exit(content, f, id);
            }
            UnionOrder::AnswerUnionMatter { matter, choice } => {
                let Some(m) = self.un().matters.iter().find(|m| m.id == *matter).cloned() else {
                    return Ok(());
                };
                self.un_mut().matters.retain(|x| x.id != m.id);
                self.answer_union_matter(content, &m, *choice);
            }
        }
        // Quiet orders still leave a line in the country's own record.
        if told(self) == before {
            let line = match order {
                UnionOrder::CampaignForUnion { .. } => {
                    "Ministers tour the country to speak for the union.".to_owned()
                }
                UnionOrder::ChooseRoute { route, .. } => {
                    format!(
                        "The treaty will be decided by: {}.",
                        route.label().to_lowercase()
                    )
                }
                UnionOrder::RunForLeadership => {
                    "A campaign for the leadership of the union begins.".to_owned()
                }
                UnionOrder::FederalMotion { motion } => {
                    format!("Motion before the council: {}.", motion.title(content))
                }
                UnionOrder::AnswerUnionMatter { choice, .. } => {
                    format!("The government answers: {}.", choice.label().to_lowercase())
                }
                _ => "The government acts on a question of statehood.".to_owned(),
            };
            self.event(id, false, line);
        }
        Ok(())
    }
    fn project_member(&mut self, project: u64, id: &CountryId) -> Option<&mut ProjectMember> {
        self.un_mut()
            .projects
            .iter_mut()
            .find(|p| p.id == project)?
            .members
            .get_mut(id)
    }
}
