//! Rare initiatives of governments the player does not run. They use the same orders.
use super::*;

/// Chance in a thousand each month that a government offers an old friend an association.
const DRAWS_CLOSER: i32 = 8;
/// The same for a protectorate or a treaty of union.
const BINDS: i32 = 4;
/// Chance in a thousand each month that a government which could found a union tries.
const PROPOSES: i32 = 3;
/// Days between two union projects started by any of these governments.
const WORLD_REST: u32 = 4380;
/// Protectorates and unions one government takes on.
const MOST_WARDS: usize = 2;

impl World {
    pub(in crate::strategy) fn unions_ai(&mut self, content: &Content, id: &CountryId) {
        if self.st().wars_of(id).next().is_some() || self.nation(id).overlord.is_some() {
            return;
        }
        self.ai_state_steps(content, id);
        self.ai_union_of_powers(content, id);
        self.ai_federal_work(content, id);
    }
    fn ai_state_steps(&mut self, content: &Content, id: &CountryId) {
        let bonds = &self.un().bonds;
        let wards = bonds
            .iter()
            .filter(|(_, b)| &b.patron == id && b.step >= Some(StateStep::Protected))
            .count();
        if bonds.values().any(|b| &b.patron == id && b.talks.is_some()) {
            return;
        }
        let rules = content.strategy.as_ref().expect("rules");
        let codes: Vec<String> = self
            .st()
            .sphere_members(id)
            .map(ToString::to_string)
            .collect();
        for code in codes {
            let old = rules
                .minor(&code)
                .and_then(|m| m.leanings.get(id).copied())
                .unwrap_or(0);
            let tied = self.state_bond(&code).is_some_and(|b| &b.patron == id);
            // Only old friends come this close.
            if old < 50 && !tied || !tied && self.minor_share(id, &code) < 65 {
                continue;
            }
            let Ok(goal) = self.next_state_step(content, id, &code) else {
                continue;
            };
            if goal > StateStep::Associated && wards >= MOST_WARDS && {
                self.state_bond(&code)
                    .is_none_or(|b| b.step < Some(StateStep::Protected))
            } {
                continue;
            }
            // Friends deserve attention even when nothing more is wanted.
            if tied && self.ai_chance(id, &format!("programme:{code}"), 5) {
                self.issue_union(
                    content,
                    id,
                    UnionOrder::Programme {
                        state: code.clone(),
                    },
                );
            }
            let eager = if goal == StateStep::Associated {
                DRAWS_CLOSER
            } else {
                BINDS
            };
            if self.roll(&format!("closer:{}:{code}", id.0), 1000) >= eager {
                continue;
            }
            let hard = self
                .governing_regime(content, id)
                .is_ok_and(|r| !r.competitive());
            let manner = if hard
                && self.assertiveness(content, id) >= 55
                && self.ai_chance(id, "pressure", 40)
            {
                UnionManner::Pressure
            } else {
                UnionManner::Fair
            };
            let best = self
                .state_routes(&code)
                .into_iter()
                .map(|r| (self.state_vote(content, id, &code, r, manner).chance, r))
                .max();
            if let Some((chance, route)) = best
                && chance >= 60
                && self.issue_union(
                    content,
                    id,
                    UnionOrder::OpenTalks {
                        state: code,
                        route,
                        manner,
                    },
                )
            {
                return;
            }
        }
    }
    fn issue_union(&mut self, content: &Content, id: &CountryId, order: UnionOrder) -> bool {
        self.ai_order(content, id, StrategyAction::Union(order))
    }
    fn ai_union_of_powers(&mut self, content: &Content, id: &CountryId) {
        let day = self.day.units();
        if self.federation_of(id).is_some()
            || self
                .un()
                .last_ai_project
                .is_some_and(|d| day < d.units() + WORLD_REST)
            || !self.un().projects.is_empty()
            || self.roll(&format!("union:{}", id.0), 1000) >= PROPOSES
        {
            return;
        }
        let partners = self.st().partners(id, Pact::Alliance);
        let Some(partner) = partners
            .into_iter()
            // Neighbours under the same kind of rule; nobody unites across an ocean on a whim.
            .filter(|p| {
                self.st().opinion(id, p) >= 60
                    && self.federation_of(p).is_none()
                    && self.similar_rule(content, id, p)
                    && content.strategy.as_ref().is_some_and(|r| r.adjacent(id, p))
            })
            .max_by_key(|p| (self.st().opinion(id, p), std::cmp::Reverse(p.clone())))
        else {
            return;
        };
        let members = [id.clone(), partner.clone()];
        let title = crate::with_articles(&format!(
            "Union of {} and {}",
            crate::strategy::views::name(content, id),
            crate::strategy::views::name(content, &partner)
        ));
        // The deepest form for which everything is ready; a full merger is never offered.
        for form in [
            UnionForm::Federation,
            UnionForm::Confederation,
            UnionForm::Political,
        ] {
            let mut terms = UnionTerms::draft(form, id, title.clone());
            if terms.title.chars().count() > 40 {
                terms.title = "Union of States".into();
            }
            if self
                .union_conditions(content, &members, &terms)
                .iter()
                .all(UnionCondition::met)
                && self
                    .union_answer(content, &partner, &members, id, &terms)
                    .score()
                    >= 5
            {
                self.issue_union(
                    content,
                    id,
                    UnionOrder::ProposeUnion {
                        partners: vec![partner],
                        terms,
                    },
                );
                return;
            }
        }
    }
    fn ai_federal_work(&mut self, content: &Content, id: &CountryId) {
        let Some(f) = self.federation_of(id).cloned() else {
            return;
        };
        if f.term_until
            .is_some_and(|d| d.units() <= self.day.units() + 365)
            && self.ai_chance(id, "office", 12)
        {
            self.issue_union(content, id, UnionOrder::RunForLeadership);
        }
        if f.vote.is_some() || !self.ai_chance(id, "motion", 2) {
            return;
        }
        let members: Vec<CountryId> = f.members.keys().cloned().collect();
        let age = (self.day.units() - f.founded.units()) / 365;
        let motion = if f.cohesion >= 70 && age >= 6 {
            // One power at a time, and foreign policy last.
            [
                FederalPower::Defence,
                FederalPower::Budget,
                FederalPower::Foreign,
            ]
            .into_iter()
            .zip([6, 12, 20])
            .find(|(p, years)| !f.powers.contains_key(p) && age >= *years)
            .map(|(p, _)| p)
            .map(FederalMotion::Share)
        } else if f.cohesion < 25 {
            Some(FederalMotion::Dissolve)
        } else if self.federal_balance(content, &f, id) < -20 && f.budget > 40 {
            Some(FederalMotion::Budget((f.budget - 20).max(20)))
        } else {
            self.un()
                .bonds
                .iter()
                .find(|(_, b)| {
                    // Only states that already lean fully on a member are asked in.
                    members.contains(&b.patron)
                        && b.step >= Some(StateStep::Protected)
                        && b.support >= 55
                })
                .map(|(c, _)| FederalMotion::Admit(c.clone()))
        };
        let Some(motion) = motion else {
            return;
        };
        let vote = FederalVote {
            id: 0,
            motion: motion.clone(),
            by: id.clone(),
            ends: self.day,
            ballots: [(id.clone(), 1)].into(),
        };
        let (yes, no) = self.federal_count(content, &f, &vote);
        if Self::federal_vote_passes(&motion, yes, no) {
            self.issue_union(content, id, UnionOrder::FederalMotion { motion });
        }
    }
}
