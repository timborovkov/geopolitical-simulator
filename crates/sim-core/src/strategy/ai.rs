//! Deterministic strategic decisions for governments the player does not control.
//! Every choice becomes an ordinary command checked by the shared quote.
use super::*;
use crate::developer::CommandOrigin;

impl World {
    /// Issue one order through the shared command path; false when it is not legal today.
    pub(super) fn ai_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        action: StrategyAction,
    ) -> bool {
        if self.strategy_quote(content, id, &action).is_err() {
            return false;
        }
        let command = self.command(id.clone(), Action::Strategy { action });
        // The quote above is the legality check, so a failure here is a defect: it
        // poisons the surrounding daily transaction instead of being swallowed.
        match self.apply_checked(content, command, CommandOrigin::Ai) {
            Ok(()) => true,
            Err(reason) => {
                self.event_error.get_or_insert(reason);
                false
            }
        }
    }
    /// One indexed chance in a hundred for this government this month.
    pub(super) fn ai_chance(&self, id: &CountryId, what: &str, percent: i32) -> bool {
        self.roll(&format!("ai:{}:{what}", id.0), 100) < percent
    }
    pub(super) fn assertiveness(&self, content: &Content, id: &CountryId) -> i32 {
        let base = content
            .strategy
            .as_ref()
            .and_then(|s| s.nation(id))
            .map_or(0, |n| n.assertiveness);
        match self.st().difficulty {
            Difficulty::Relaxed => base * 3 / 4,
            Difficulty::Standard => base,
            Difficulty::Ruthless => base * 3 / 2,
        }
    }
    pub(super) fn ai_strategy_turn(&mut self, content: &Content, id: &CountryId) {
        let fighting = self.st().wars_of(id).next().is_some();
        if fighting {
            self.ai_wage_war(content, id);
        } else if self.nation(id).mobilisation != Mobilisation::Peacetime {
            self.ai_order(
                content,
                id,
                StrategyAction::Mobilise {
                    level: Mobilisation::Peacetime,
                },
            );
        } else if self.nation(id).stance != Stance::Balanced {
            self.ai_order(
                content,
                id,
                StrategyAction::SetStance {
                    stance: Stance::Balanced,
                },
            );
        }
        self.ai_agenda(content, id);
        self.ai_envoys(content, id);
        if !fighting && self.ai_declare_war(content, id) {
            return;
        }
        let mut acted = false;
        // A full diplomatic bag means more than one initiative this month.
        for spare in [0, 12_000, 18_000] {
            if self.nation(id).influence >= spare {
                acted |= self.ai_diplomacy(content, id);
            }
        }
        if !acted || fighting {
            self.ai_forces(content, id, fighting);
        }
    }
    fn ai_agenda(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).agenda.is_some() {
            return;
        }
        let rules = content.strategy.as_ref().expect("strategy rules");
        let military = self.assertiveness(content, id) >= 40 || self.st().tension >= 40;
        let poor = self.cash_reserve(content, id, 200) < 0;
        let choice = rules
            .agendas
            .iter()
            .filter(|a| self.agenda_status(content, id, &a.id) == AgendaStatus::Available)
            .max_by_key(|a| {
                let taste = match a.branch.as_str() {
                    "national" => 60,
                    "economy" if poor => 50,
                    "military" if military => 40,
                    _ => 10,
                };
                let whim = self.roll(&format!("agenda:{}:{}", id.0, a.id), 30);
                (taste + whim - i32::from(a.tier) * 5, a.id.as_str())
            })
            .map(|a| a.id.clone());
        if let Some(agenda) = choice {
            self.ai_order(content, id, StrategyAction::StartAgenda { agenda });
        }
    }
    /// How much a posting in a regional state is worth to this government.
    fn envoy_value(&self, content: &Content, id: &CountryId, m: &MinorProfile) -> i32 {
        if self.pledged_out(id, &m.code).is_some() {
            return 0;
        }
        let state = self.st();
        let minor = &state.minors[&m.code];
        let own = minor.influence.get(id).copied().unwrap_or(0);
        let rival = minor
            .influence
            .iter()
            .filter(|(c, _)| *c != id)
            .map(|(_, v)| *v)
            .max()
            .unwrap_or(0);
        if minor.sphere.as_ref() == Some(id) {
            let contested = state
                .nations
                .iter()
                .any(|(c, n)| c != id && n.envoys.iter().any(|e| e.target == m.code));
            return if contested && own < 70 {
                m.weight * 60 / (own - SPHERE_LOSS + 5).max(5)
            } else {
                0
            };
        }
        let gain = self.envoy_share(content, id, &m.code);
        let need = (SPHERE_THRESHOLD - own).max(rival + 15 - own).max(1);
        let mut value = m.weight * 100 / (need / gain.max(1) + 6);
        if let Some(owner) = &minor.sphere
            && (state.has_pact(id, owner, Pact::Alliance) || state.opinion(id, owner) > 45)
        {
            value /= 4;
        }
        let crowd = state
            .nations
            .iter()
            .filter(|(c, n)| *c != id && n.envoys.iter().any(|e| e.target == m.code))
            .count() as i32;
        value / (1 + crowd) + own / 5 + self.roll(&format!("post:{}:{}", id.0, m.code), 8)
    }
    fn ai_envoys(&mut self, content: &Content, id: &CountryId) {
        let rules = content.strategy.as_ref().expect("strategy rules");
        let stale = self.nation(id).envoys.iter().find(|e| {
            let age = self.day.units() - e.since.units();
            if let Some(m) = self.st().minors.get(&e.target) {
                let own = m.influence.get(id).copied().unwrap_or(0);
                let secure = m.sphere.as_ref() == Some(id) && own >= 78;
                secure || age > 720 && m.sphere.as_ref() != Some(id)
            } else {
                let opinion = self.st().opinion(id, &CountryId(e.target.clone()));
                opinion >= 65 || age > 360
            }
        });
        if let Some(target) = stale.map(|e| e.target.clone()) {
            self.ai_order(content, id, StrategyAction::RecallEnvoy { target });
        }
        for turn in 0..2 {
            let posted = self.nation(id).envoys.len() as i32;
            if posted >= self.envoy_slots(content, id) {
                return;
            }
            let courting = self
                .nation(id)
                .envoys
                .iter()
                .any(|e| self.countries.contains_key(&CountryId(e.target.clone())));
            // One embassy works on a neighbour, a worried rival or a likely friend.
            let friend = (!courting && turn == 0).then(|| {
                self.countries
                    .keys()
                    .filter(|c| *c != id && (-10..60).contains(&self.st().opinion(id, c)))
                    .max_by_key(|c| {
                        let opinion = self.st().opinion(id, c);
                        let strength = self.nation(c).total_force() / 6;
                        let near = if rules.adjacent(id, c) { 15 } else { 0 };
                        let useful = if (5..60).contains(&opinion) {
                            opinion
                        } else {
                            0
                        };
                        (
                            useful
                                + strength
                                + near
                                + self.roll(&format!("court:{}:{}", id.0, c.0), 30),
                            c.0.as_str(),
                        )
                    })
                    .map(|c| c.0.clone())
            });
            let target = friend.flatten().or_else(|| {
                rules
                    .minors
                    .iter()
                    .filter(|m| !self.nation(id).envoys.iter().any(|e| e.target == m.code))
                    .map(|m| (self.envoy_value(content, id, m), m.code.as_str()))
                    .max()
                    .filter(|(value, _)| *value > 0)
                    .map(|(_, code)| code.to_string())
            });
            let Some(target) = target else {
                return;
            };
            if !self.ai_order(content, id, StrategyAction::AssignEnvoy { target }) {
                return;
            }
        }
    }
    /// At most one diplomatic initiative a month.
    fn ai_diplomacy(&mut self, content: &Content, id: &CountryId) -> bool {
        let influence = self.nation(id).influence / 100;
        let others: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        // Sanctions that have outlived their quarrel are lifted for free.
        if self.ai_chance(id, "lift", 20)
            && let Some(target) = others.iter().find(|c| {
                self.st().opinion(id, c) > -15
                    && self
                        .st()
                        .relation(id, c)
                        .is_some_and(|r| r.sanctioned_by.as_ref() == Some(id))
            })
        {
            return self.ai_order(
                content,
                id,
                StrategyAction::BreakPact {
                    target: target.clone(),
                    pact: Pact::Sanctions,
                },
            );
        }
        let eager = influence >= 110;
        if influence >= 30 && self.ai_chance(id, "treaty", if eager { 65 } else { 40 }) {
            let nuclear = |c: &CountryId| {
                content
                    .strategy
                    .as_ref()
                    .and_then(|s| s.nation(c))
                    .is_some_and(|n| n.nuclear)
            };
            let mut best: Option<(i32, CountryId, Pact)> = None;
            for c in &others {
                for pact in [Pact::Trade, Pact::Alliance, Pact::Nonaggression] {
                    if pact == Pact::Alliance && influence < 70
                        || pact == Pact::Nonaggression && self.st().has_pact(id, c, Pact::Alliance)
                        // Cabinets do not trade nuclear guarantees among themselves.
                        || pact == Pact::Alliance && c != &self.player && nuclear(id) != nuclear(c)
                        || pact == Pact::Alliance
                            && self.st().partners(id, Pact::Alliance).len() >= 3
                        || self
                            .st()
                            .relation(id, c)
                            .is_some_and(|r| r.pacts.contains(&pact))
                    {
                        continue;
                    }
                    // Their answer, or for the player the offer this cabinet would itself accept.
                    let score = if c == &self.player {
                        // Courteous neighbours do not write every month.
                        if !self.st().proposals.is_empty() || !self.ai_chance(id, "court", 12) {
                            continue;
                        }
                        self.pact_acceptance(content, c, id, pact).score() - 5
                    } else {
                        self.pact_acceptance(content, id, c, pact).score()
                    };
                    let bonus = match pact {
                        Pact::Alliance => 20,
                        Pact::Trade => 10,
                        _ => 0,
                    };
                    if score >= 0 && best.as_ref().is_none_or(|b| score + bonus > b.0) {
                        best = Some((score + bonus, c.clone(), pact));
                    }
                }
            }
            if let Some((_, target, pact)) = best {
                return self.ai_order(content, id, StrategyAction::ProposePact { target, pact });
            }
        }
        let enemy = others
            .iter()
            .min_by_key(|c| (self.st().opinion(id, c), c.0.as_str()))
            .filter(|c| self.st().opinion(id, c) <= if eager { -25 } else { -40 })
            .cloned();
        if let Some(enemy) = enemy {
            let hostile = self.assertiveness(content, id);
            if influence >= 70
                && self.ai_chance(id, "sanction", hostile / if eager { 3 } else { 6 })
            {
                return self.ai_order(
                    content,
                    id,
                    StrategyAction::ProposePact {
                        target: enemy,
                        pact: Pact::Sanctions,
                    },
                );
            }
            if influence >= 60
                && self.ai_chance(id, "destabilise", hostile / if eager { 4 } else { 8 })
            {
                return self.ai_order(content, id, StrategyAction::Destabilise { target: enemy });
            }
        }
        if influence >= 80
            && self.cash_reserve(content, id, 300) > 0
            && self.ai_chance(
                id,
                "intervene",
                self.assertiveness(content, id) / if eager { 5 } else { 10 },
            )
        {
            let rules = content.strategy.as_ref().expect("strategy rules");
            let target = rules
                .minors
                .iter()
                .filter(|m| {
                    let s = &self.st().minors[&m.code];
                    s.sphere.is_none() && s.influence.get(id).copied().unwrap_or(0) >= 8
                })
                .map(|m| {
                    (
                        self.intervention_chance(content, id, &m.code) + m.weight * 2,
                        m.code.clone(),
                    )
                })
                .max()
                .filter(|(score, _)| *score >= 55);
            if let Some((_, target)) = target {
                return self.ai_order(content, id, StrategyAction::Intervene { target });
            }
        }
        if influence >= 40
            && self.cash_reserve(content, id, 400) > 0
            && self.ai_chance(id, "aid", if eager { 25 } else { 5 })
        {
            let target = others
                .iter()
                .filter(|c| (-20..50).contains(&self.st().opinion(id, c)))
                .max_by_key(|c| {
                    (
                        self.roll(&format!("aid:{}:{}", id.0, c.0), 100),
                        c.0.as_str(),
                    )
                })
                .cloned();
            if let Some(target) = target {
                return self.ai_order(content, id, StrategyAction::SendAid { target });
            }
        }
        false
    }
    fn ai_forces(&mut self, content: &Content, id: &CountryId, fighting: bool) {
        let n = self.nation(id);
        if self.cash_reserve(content, id, 250) <= 0 {
            return;
        }
        let threatened = fighting
            || self.countries.keys().any(|c| {
                c != id
                    && self.st().opinion(id, c) <= -40
                    && self.nation(c).total_force() > n.total_force()
            });
        let ceiling = n.baseline_force * if threatened { 135 } else { 112 } / 100;
        let appetite = if threatened { 40 } else { 18 };
        if n.total_force() >= ceiling || !self.ai_chance(id, "recruit", appetite) {
            return;
        }
        let profile = content
            .strategy
            .as_ref()
            .and_then(|s| s.nation(id))
            .expect("nation profile");
        // Rebuild whichever branch has fallen furthest behind its opening shape.
        let branch = [
            (Branch::Army, profile.army),
            (Branch::Navy, profile.navy),
            (Branch::Air, profile.air),
        ]
        .into_iter()
        .min_by_key(|(b, opening)| (n.force(*b) * 100 / (*opening).max(1), *b))
        .map_or(Branch::Army, |(b, _)| b);
        self.ai_order(content, id, StrategyAction::Recruit { branch });
    }
    fn ai_declare_war(&mut self, content: &Content, id: &CountryId) -> bool {
        let state = self.st();
        let n = self.nation(id);
        if state.wars.len() >= 3
            || n.influence < 6000
            || n.exhaustion > 10
            || self.cash_reserve(content, id, 100) <= 0
        {
            return false;
        }
        let rules = content.strategy.as_ref().expect("strategy rules");
        let will = self.assertiveness(content, id);
        let today = self.day.units();
        let recent = |who: &CountryId, days: u32| {
            state.concluded.iter().any(|w| {
                (&w.attacker == who || &w.defender == who) && today - w.ended.units() < days
            })
        };
        if recent(id, 540) {
            return false;
        }
        // Middling powers fight where their interests are; only a few reach across oceans.
        let global = Self::projection(n) >= 80;
        // World tension makes gambles look reasonable.
        let permille = will * 3 + state.tension;
        if self.roll(&format!("ai:{}:war", id.0), 1000) >= permille {
            return false;
        }
        let nuclear = |c: &CountryId| rules.nation(c).is_none_or(|n| n.nuclear);
        let grace = match state.difficulty {
            Difficulty::Relaxed => 1080,
            Difficulty::Standard => 540,
            Difficulty::Ruthless => 270,
        };
        let start = content.start_day().map_or(0, CampaignDay::units);
        let mut best: Option<(i32, CountryId)> = None;
        for c in self.countries.keys() {
            if c == id
                || nuclear(c)
                || state.opinion(id, c) > -35
                || c == &self.player && self.day.units() < start + grace
                || state.wars_of(c).next().is_some()
                || recent(c, 1095)
                || self.war_legal(content, id, c).is_err()
            {
                continue;
            }
            let near = rules.adjacent(id, c) || rules.neighbourhood(id, c);
            if !near && !global {
                continue;
            }
            let Some(f) = self.war_forecast(content, id, c) else {
                continue;
            };
            // Readiness doubles for both sides once mobilised, so the ratio is what matters.
            let ratio = f.attacker_power * 100 / f.defender_power.max(1);
            if ratio < if near { 115 - will / 2 } else { 130 }
                || f.defender_allies.iter().any(nuclear)
            {
                continue;
            }
            let score = ratio.min(300) / 4 - state.opinion(id, c)
                + if near { 40 } else { 0 }
                + self.roll(&format!("ai:{}:prey:{}", id.0, c.0), 60);
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, c.clone()));
            }
        }
        let Some((_, target)) = best else {
            return false;
        };
        let wish = match self.roll(&format!("ai:{}:goal", id.0), 4) {
            0 => WarGoal::Humiliate,
            1 => WarGoal::Reparations,
            2 => WarGoal::Disarm,
            _ => WarGoal::Client,
        };
        let goal = if wish == WarGoal::Client && self.client_legal(content, id, &target).is_err() {
            WarGoal::Humiliate
        } else {
            wish
        };
        // Most cabinets present a demand first; only the reckless strike without warning.
        let reckless = will >= 45 && self.ai_chance(id, "strike", 30);
        if !reckless && self.ai_confront(content, id, Some(&target)) {
            return true;
        }
        if !reckless && self.crisis_legal(content, id, &target).is_ok() {
            return false;
        }
        self.ai_order(content, id, StrategyAction::DeclareWar { target, goal })
    }
    fn ai_wage_war(&mut self, content: &Content, id: &CountryId) {
        let level = Mobilisation::Mobilised;
        if self.nation(id).mobilisation != level && self.cash_reserve(content, id, 60) > 0 {
            self.ai_order(content, id, StrategyAction::Mobilise { level });
        }
        let led: Vec<u64> = self
            .st()
            .wars_of(id)
            .filter(|w| w.leads(id))
            .map(|w| w.id)
            .collect();
        for war in led {
            if self.ai_negotiate(content, id, war) {
                continue;
            }
            let Some(w) = self.st().war(war) else {
                continue;
            };
            let score = w.score_for(id);
            let stance = if score < -20 {
                Stance::Defensive
            } else if score > 15 && &w.attacker == id && self.nation(id).exhaustion < 30 {
                Stance::Offensive
            } else {
                Stance::Balanced
            };
            if self.nation(id).stance != stance {
                self.ai_order(content, id, StrategyAction::SetStance { stance });
            }
            if self.nation(id).influence >= 4000
                && score.abs() < 80
                && self.ai_chance(id, "offensive", 40)
            {
                self.ai_order(content, id, StrategyAction::LaunchOffensive { war });
            }
        }
    }
    /// True when the war ended or an offer went out.
    fn ai_negotiate(&mut self, content: &Content, id: &CountryId, war: u64) -> bool {
        let Some(w) = self.st().war(war) else {
            return true;
        };
        let score = w.score_for(id);
        let months = (self.day.units() - w.started.units()) / 30;
        let tired = self.nation(id).exhaustion;
        let other = if &w.attacker == id {
            &w.defender
        } else {
            &w.attacker
        };
        let to_player = other == &self.player;
        let agreeable =
            |terms| to_player || self.peace_acceptance(content, w, id, terms).accepted();
        let terms = if score <= -85 || score <= -60 && tired >= 50 {
            Some(PeaceTerms::Concede)
        } else if score >= 50 && agreeable(PeaceTerms::Enforce) && (!to_player || score >= 60) {
            Some(PeaceTerms::Enforce)
        } else if (score < 0 && tired + months as i32 >= 30
            || months >= 9 && score < 30
            || tired >= 60)
            && agreeable(PeaceTerms::White)
        {
            Some(PeaceTerms::White)
        } else {
            None
        };
        terms.is_some_and(|terms| {
            self.ai_order(content, id, StrategyAction::SeekPeace { war, terms })
        })
    }
}
