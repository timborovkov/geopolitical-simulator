//! Ways out: home rule, independence movements, referendums and peaceful separation.
use super::*;
use crate::strategy::views::{name, target_name};

/// Strength at which an independence movement puts its demand to the government.
pub const INDEPENDENCE_ASKS: i32 = 55;
/// Days of campaign before a vote on leaving.
pub const LEAVING_VOTE_DAYS: u32 = 270;
/// Days before a movement that was answered raises its demand again.
const QUIET_DAYS: u32 = 1095;
const VERDICT_DAYS: u32 = 3650;

impl World {
    /// Where an independence movement is heading, with reasons.
    pub fn independence_target(&self, content: &Content, code: &str) -> (i32, Reasons) {
        let Some(b) = self.state_bond(code) else {
            return (0, vec![]);
        };
        let id = &b.patron;
        let mut parts: Reasons = vec![(
            "National feeling".into(),
            30 + 2 * self.minor_weight(content, code),
        )];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.into(), v));
            }
        };
        add("Support for belonging", (50 - b.support).clamp(-30, 40));
        add("Memory of pressure", b.bitterness / 2);
        if b.decreed {
            add("The people were never asked", 14);
        }
        if b.home_rule {
            add("Home rule", -22);
        }
        if self.countries[id].approval < 40 {
            add("Your government is unpopular", 8);
        }
        add("Years together", -b.years(self.day).min(20));
        let total: i32 = parts.iter().map(|p| p.1).sum();
        (total.clamp(0, 100), parts)
    }
    /// The vote on leaving, as it would go today: percent who want independence.
    pub fn leaving_result(&self, content: &Content, code: &str) -> StateVote {
        let Some(b) = self.state_bond(code) else {
            return StateVote::new(vec![], 50);
        };
        let _ = content;
        let mut parts = vec![("Do not want to belong".to_string(), 100 - b.support)];
        // Many who grumble still fear the day after.
        parts.push(("Fear of the unknown".into(), -10));
        if b.home_rule {
            parts.push(("Home rule already answers much".into(), -8));
        }
        if b.independence > 40 {
            parts.push(("A strong movement".into(), (b.independence - 40) / 4));
        }
        StateVote::new(parts, 50)
    }
    /// The movement speaks up when it is strong enough.
    pub(in crate::strategy) fn review_independence(&mut self, content: &Content, code: &str) {
        let Some(b) = self.state_bond(code).cloned() else {
            return;
        };
        if b.step < Some(StateStep::Protected)
            || b.step == Some(StateStep::Integrating)
            || b.independence < INDEPENDENCE_ASKS
            || b.talks.is_some()
            || b.leaving_vote.is_some()
            || b.next_demand.is_some_and(|d| d > self.day)
            || self.un().matters.iter().any(
                |m| matches!(&m.kind, UnionMatterKind::Independence { state } if state == code),
            )
        {
            return;
        }
        let place = target_name(content, code);
        if b.patron == self.player {
            self.union_matter(
                90,
                UnionMatterKind::Independence { state: code.into() },
                &format!("Crowds in {place} demand their own country."),
            );
            return;
        }
        // Another cabinet decides by its own nature.
        let id = b.patron;
        let open = self
            .governing_regime(content, &id)
            .is_ok_and(|r| r.competitive());
        let hard = self.assertiveness(content, &id) + if open { 0 } else { 30 };
        let choice = if !b.home_rule && self.roll(&format!("rule:{code}"), 100) < 70 - hard / 2 {
            UnionChoice::HomeRule
        } else if open && self.roll(&format!("ask:{code}"), 100) < 70 - hard / 2 {
            UnionChoice::HoldVote
        } else if b.independence >= 80 {
            UnionChoice::LetGo
        } else {
            UnionChoice::Refuse
        };
        self.answer_independence(content, code, choice);
    }
    pub(in crate::strategy) fn independence_choices(
        &self,
        content: &Content,
        code: &str,
    ) -> Vec<(UnionChoice, String)> {
        use UnionChoice as C;
        let vote = self.leaving_result(content, code);
        let mut list = vec![];
        if self.state_bond(code).is_some_and(|b| !b.home_rule) {
            list.push((
                C::HomeRule,
                "Its own parliament, laws and schools. The movement settles 22 points lower; half its yield stays there.".to_string(),
            ));
        }
        list.push((
            C::HoldVote,
            format!(
                "A referendum in {} days. Expected for leaving: {}%, chance {}%. Losing the vote ends the question for ten years.",
                LEAVING_VOTE_DAYS, vote.expected, vote.chance
            ),
        ));
        list.push((
            C::LetGo,
            "It leaves in friendship: +5 opinion with everybody, +3 prestige, and it stays close to you.".into(),
        ));
        list.push((
            C::Refuse,
            "+3 infamy, −2 approval, and the movement grows by 10. In the end it may rise in arms."
                .into(),
        ));
        list
    }
    pub(in crate::strategy) fn answer_independence(
        &mut self,
        content: &Content,
        code: &str,
        choice: UnionChoice,
    ) {
        let Some(b) = self.state_bond(code).cloned() else {
            return;
        };
        let day = self.day.units();
        let id = b.patron;
        let (me, place) = (name(content, &id), target_name(content, code));
        let quiet = CampaignDay::new(day + QUIET_DAYS);
        match choice {
            UnionChoice::HomeRule => self.grant_home_rule(content, code),
            UnionChoice::HoldVote => self.call_leaving_vote(content, code),
            UnionChoice::LetGo => self.grant_independence(content, code, true),
            _ => {
                let bond = self.un_mut().bonds.get_mut(code).expect("tie");
                bond.next_demand = Some(quiet);
                bond.independence = (bond.independence + 10).min(100);
                bond.bitterness = (bond.bitterness + 8).min(60);
                if let Some(h) = self.th_mut().holdings.get_mut(code) {
                    h.resistance = (h.resistance + 12).min(100);
                }
                self.add_infamy(&id, 3, &format!("Refused {place} a vote"));
                self.shift_approval(&id, -2);
                let text = format!("{me} refuses the demand for independence in {place}.");
                self.world_news(&[&id], &text);
                self.record_statehood(&[code, &id.0], &text);
            }
        }
    }
    pub(in crate::strategy) fn grant_home_rule(&mut self, content: &Content, code: &str) {
        let day = self.day;
        // Land taken by force has no agreement yet; home rule is the first one.
        if self.state_bond(code).is_none()
            && let Some((owner, true)) = self.holder_of(code)
        {
            let support = self.state_support(content, &owner, code).0;
            let trust = self.state_trust(content, &owner, code).0;
            let bitterness = self.th().holdings[code].resistance.clamp(0, 60);
            let wish = self.th().holdings[code].resistance;
            self.un_mut().bonds.insert(
                code.into(),
                StateBond {
                    step: Some(StateStep::United),
                    first: Some(day),
                    support,
                    trust,
                    bitterness,
                    independence: wish,
                    decreed: true,
                    ..StateBond::fresh(owner, day)
                },
            );
        }
        let Some(b) = self.un_mut().bonds.get_mut(code) else {
            return;
        };
        b.home_rule = true;
        b.next_demand = Some(CampaignDay::new(day.units() + QUIET_DAYS));
        b.independence = (b.independence - 10).max(0);
        let id = b.patron.clone();
        let text = format!(
            "{} receives home rule within {}.",
            target_name(content, code),
            name(content, &id)
        );
        self.world_news(&[&id], &text);
        self.record_statehood(&[code, &id.0], &text);
        self.statehood_accounts(content, &id);
    }
    pub(in crate::strategy) fn call_leaving_vote(&mut self, content: &Content, code: &str) {
        let on = CampaignDay::new(self.day.units() + LEAVING_VOTE_DAYS);
        let Some(b) = self.un_mut().bonds.get_mut(code) else {
            return;
        };
        b.leaving_vote = Some(on);
        let id = b.patron.clone();
        let text = format!(
            "{} will vote on independence from {} on {}.",
            target_name(content, code),
            name(content, &id),
            spelled(on)
        );
        self.world_news(&[&id], &text);
    }
    pub(in crate::strategy) fn hold_leaving_votes(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<String> = self
            .un()
            .bonds
            .iter()
            .filter(|(_, b)| b.leaving_vote.is_some_and(|d| d <= day))
            .map(|(c, _)| c.clone())
            .collect();
        for code in due {
            let vote = self.leaving_result(content, &code);
            let luck = self.roll(&format!("leave:{code}"), 2 * VOTE_LUCK + 1) - VOTE_LUCK;
            let result = (vote.expected + luck).clamp(1, 99);
            let place = target_name(content, &code);
            let bond = self.un_mut().bonds.get_mut(&code).expect("tie");
            bond.leaving_vote = None;
            let id = bond.patron.clone();
            let us = name(content, &id);
            if result >= vote.need {
                let text =
                    format!("{place} votes for independence from {us}, with {result}% in favour.");
                self.world_news(&[&id], &text);
                self.record_statehood(&[&code, &id.0], &text);
                self.grant_independence(content, &code, true);
            } else {
                bond.independence = (bond.independence - 25).max(0);
                bond.decreed = false;
                bond.bitterness /= 2;
                bond.next_demand = Some(CampaignDay::new(day.units() + VERDICT_DAYS));
                self.nation_mut(&id).gain_prestige(3);
                let text = format!("{place} votes to stay with {us}. {result}% wanted to leave.");
                self.world_news(&[&id], &text);
                self.record_statehood(&[&code, &id.0], &text);
            }
        }
    }
    /// A state goes its own way with a handshake.
    pub(in crate::strategy) fn grant_independence(
        &mut self,
        content: &Content,
        code: &str,
        friendly: bool,
    ) {
        let Some((id, _)) = self
            .state_bond(code)
            .map(|b| (b.patron.clone(), true))
            .or_else(|| self.holder_of(code))
        else {
            return;
        };
        self.un_mut().bonds.remove(code);
        self.free_state(content, code);
        self.leaves_patron(&CountryId(code.into()), &id);
        if let Some(m) = self.st_mut().minors.get_mut(code) {
            let share = if friendly { 45 } else { 15 };
            m.influence.clear();
            m.influence.insert(id.clone(), share);
            m.sphere = None;
            m.stability = (m.stability + 4).min(95);
        }
        self.territory_accounts(content, &id);
        self.statehood_accounts(content, &id);
        if friendly {
            let others: Vec<CountryId> = self
                .countries
                .keys()
                .filter(|c| **c != id)
                .cloned()
                .collect();
            for c in others {
                self.st_mut().shift_opinion(&id, &c, 5);
            }
            self.nation_mut(&id).gain_prestige(3);
        }
        let text = format!(
            "{} is independent again. {} lets it go in peace.",
            target_name(content, code),
            name(content, &id)
        );
        self.world_news(&[&id], &text);
        self.record_statehood(&[code, &id.0], &text);
    }
}
