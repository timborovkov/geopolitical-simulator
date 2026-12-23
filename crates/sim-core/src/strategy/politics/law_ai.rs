//! How governments the player does not control use the legislature and the courts.
use super::*;

impl World {
    fn law_order(&mut self, content: &Content, id: &CountryId, order: LawOrder) -> bool {
        self.ai_order(
            content,
            id,
            StrategyAction::Politics(PoliticsOrder::Law(order)),
        )
    }
    /// Look after laws already passed, challenges, outsiders' bills and the programme.
    pub(super) fn ai_laws(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        let rich = self.nation(id).influence > 8_000;
        let day = self.day;
        // Weight of the governing groups for a law against another in the same field.
        let liked = |law: Statute, old: Statute| -> i32 {
            let clout = p.clout();
            p.coalition
                .iter()
                .map(|k| clout[*k as usize] * (law.stance(*k) - old.stance(*k)))
                .sum()
        };
        let mut orders = vec![];
        if let Some(c) = &p.challenge
            && let Some(r) = p.rollouts.get(&c.law.category())
            && liked(r.law, r.old) > 0
        {
            let odds = self.challenge_odds(id);
            if !c.defended && rich {
                orders.push(LawOrder::AnswerChallenge {
                    answer: ChallengeAnswer::Defend,
                });
            } else if odds < 40 && c.deadline.units() - day.units() < 60 {
                orders.push(LawOrder::AnswerChallenge {
                    answer: ChallengeAnswer::Settle,
                });
            }
        }
        for (category, r) in &p.rollouts {
            if r.until
                .is_some_and(|d| d.units() - day.units() < LAW_RENEWAL_DAYS)
                && liked(r.law, r.old) > 0
            {
                orders.push(LawOrder::Renew {
                    category: *category,
                });
            }
        }
        if rich
            && let Some((category, _)) = p
                .rollouts
                .iter()
                .filter(|(_, r)| r.level < 45 && liked(r.law, r.old) > 0)
                .min_by_key(|(_, r)| r.level)
            && self.ai_chance(id, "enforce", 15)
        {
            orders.push(LawOrder::Enforce {
                category: *category,
            });
        }
        if let Some(s) = &p.side_bill {
            let gain = liked(s.law, p.law(s.law.category()));
            let likely = || {
                self.side_counts(id)
                    .iter()
                    .map(|c| c.chance)
                    .min()
                    .unwrap_or(0)
            };
            let answer = if s.passed {
                (gain < -10 && s.share < 67).then_some(SideAnswer::Veto)
            } else if gain > 0 && p.bill.is_none() && self.ai_chance(id, "side", 40) {
                Some(SideAnswer::GiveTime)
            } else if gain < -15 && likely() >= 30 && self.ai_chance(id, "side", 45) {
                Some(SideAnswer::Block)
            } else {
                None
            };
            orders.extend(answer.map(|answer| LawOrder::AnswerSideBill { answer }));
        }
        if p.programme.is_none()
            && self.nation(id).influence > 9_000
            && self.ai_chance(id, "programme", 4)
        {
            let best = LawProgramme::ALL
                .iter()
                .copied()
                .filter(|k| p.programme_open(*k).is_ok())
                .map(|k| {
                    let score: i32 = p
                        .programme_left(k)
                        .iter()
                        .map(|l| liked(*l, p.law(l.category())))
                        .sum::<i32>()
                        / p.programme_left(k).len().max(1) as i32;
                    (score, k)
                })
                .max_by_key(|(v, k)| (*v, std::cmp::Reverse(*k)));
            if let Some((score, k)) = best
                && score > 5
            {
                orders.push(LawOrder::Programme { programme: Some(k) });
            }
        }
        for order in orders {
            self.law_order(content, id, order);
        }
    }
    /// Work the benches for the bill under way.
    pub(super) fn ai_votes(&mut self, content: &Content, id: &CountryId, b: &Bill) {
        let influence = self.nation(id).influence;
        if b.clauses.contains(&BillClause::PoisonPill) && influence > 6_000 {
            self.law_order(content, id, LawOrder::StripAmendment);
        }
        if b.delaying > 0 {
            self.law_order(content, id, LawOrder::Closure);
        }
        let route = self.bill_route(id, b);
        let worst = route
            .iter()
            .skip(usize::from(b.phase))
            .filter_map(|s| Some((self.head_count(id, b, s)?, s.clone())))
            .filter(|(_, s)| {
                s.kind == StageKind::Council
                    || self.polity(id).chambers[s.house].power == ChamberPower::Equal
            })
            .min_by_key(|(c, _)| c.chance);
        let Some((count, stage)) = worst else { return };
        if count.chance >= 60 {
            return;
        }
        // Wording first: it is cheaper than votes.
        let foe = self
            .law_leanings(id, b.law)
            .into_iter()
            .filter(|l| l.lean < 0)
            .max_by_key(|l| (l.clout * -l.lean, std::cmp::Reverse(l.group)));
        let clause = if b.clauses.is_empty() && self.ai_chance(id, "sunset", 35) {
            Some(BillClause::Sunset)
        } else if b.clauses.len() < 2
            && let Some(l) = foe
        {
            Some(BillClause::Exempt(l.group))
        } else {
            None
        };
        if let Some(clause) = clause {
            self.law_order(content, id, LawOrder::Amend { clause });
        }
        if influence > 8_000 {
            let bench = count
                .benches
                .iter()
                .filter(|x| x.stance < 45 && x.stance > -55 && !b.deals.contains(&x.bench))
                .max_by_key(|x| (x.seats, std::cmp::Reverse(&x.bench)));
            if let Some(x) = bench {
                let bench = x.bench.clone();
                self.law_order(content, id, LawOrder::Deal { bench });
            }
        }
        if stage.house == 0
            && self.bill_stage(id, b) == stage
            && (45..75).contains(&count.chance)
            && self.polity(id).legitimacy >= 50
            && self.ai_chance(id, "confidence", 15)
        {
            self.law_order(content, id, LawOrder::Confidence);
        }
    }
}
