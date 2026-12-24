//! How governments the player does not control use sanctions, embargoes and deals.
use super::super::views::gdp;
use super::*;

fn act(order: TradeOrder) -> StrategyAction {
    StrategyAction::Trade(order)
}
impl World {
    /// Once a month for each government the player does not control.
    pub(in crate::strategy) fn trade_ai(&mut self, content: &Content, id: &CountryId) {
        self.ai_answer_sanctions(content, id);
        self.ai_settle_disputes(content, id);
        self.ai_back_deals(content, id);
        self.ai_answer_embargo(content, id);
        self.ai_close_ranks(content, id);
        self.ai_seek_deal(content, id);
    }
    /// End a package that has done its work, lost its reason or worn out its public.
    pub(in crate::strategy) fn ai_lift_sanctions(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) -> bool {
        let mine: Vec<SanctionsCase> = self.tr().imposed_by(id).cloned().collect();
        for c in mine {
            let leader_left = c
                .led_by
                .as_ref()
                .is_some_and(|l| self.tr().case(l, &c.target).is_none());
            let view = self.st().opinion(id, &c.target);
            let odds = if self.demand_met(content, id, &c.target, &c.demand) {
                50
            } else if view > -15 {
                20
            } else if leader_left {
                15
            } else if c.fatigue >= 70 && view > -60 {
                8
            } else {
                0
            };
            if odds > 0
                && self.ai_chance(id, &format!("lift:{}", c.target.0), odds)
                && self.ai_order(
                    content,
                    id,
                    act(TradeOrder::LiftSanctions { target: c.target }),
                )
            {
                return true;
            }
        }
        false
    }
    /// Impose the package this cabinet can justify and afford, with whoever will help.
    pub(in crate::strategy) fn ai_sanction(
        &mut self,
        content: &Content,
        id: &CountryId,
        enemy: &CountryId,
    ) -> bool {
        use SanctionMeasure as M;
        if self.tr().case(id, enemy).is_some() {
            return false;
        }
        let (reason, proof) = self.best_sanction_reason(content, id, enemy);
        let view = self.st().opinion(id, enemy);
        // Nobody starts a trade war over a mood alone.
        if proof < 4 {
            return false;
        }
        let Some(demand) = self
            .sanction_demands(content, id, enemy, reason)
            .into_iter()
            .next()
        else {
            return false;
        };
        let mut measures = vec![M::Travel, M::Arms];
        if proof >= 5 || view <= -55 {
            measures.push(M::Technology);
            measures.push(M::Finance);
        }
        if proof >= 8 && view <= -50 {
            measures.extend([M::Energy, M::FullTrade]);
        }
        // Drop whatever would hurt at home before it hurts them.
        while measures.len() > 2
            && self
                .sanctions_price(content, id, enemy, &measures, true)
                .own_bps
                > 8
        {
            measures.pop();
        }
        let mut plan = SanctionsPlan {
            measures,
            reason,
            demand,
            with: vec![],
            exempt: true,
            secondary: false,
        };
        let spare = self.nation(id).influence / 100 - 45;
        plan.with = self
            .sanction_partners(content, id, enemy, &plan)
            .into_iter()
            .filter(|(c, a)| {
                a.accepted()
                    && (c != &self.player
                        || !self.st().statecraft.offers.iter().any(|o| &o.from == id))
            })
            .map(|(c, _)| c)
            .take((spare / 5).clamp(0, 3) as usize)
            .collect();
        self.ai_order(
            content,
            id,
            act(TradeOrder::Sanction {
                target: enemy.clone(),
                plan,
            }),
        )
    }
    fn ai_answer_sanctions(&mut self, content: &Content, id: &CountryId) {
        let cases: Vec<SanctionsCase> = self.tr().against(id).cloned().collect();
        for c in cases {
            let answer = |answer| {
                act(TradeOrder::AnswerSanctions {
                    by: c.by.clone(),
                    answer,
                })
            };
            let months = c.months(self.day);
            // Giving in is thought about for a while, and then again every season.
            if months >= 4
                && self.concession_answer(content, &c).accepted()
                && self.ai_chance(id, &format!("concede:{}", c.by.0), 25)
                && self.ai_order(content, id, answer(SanctionsAnswer::Concede))
            {
                return;
            }
            if c.answer.is_some() {
                continue;
            }
            let hawk = self.assertiveness(content, id);
            let mirror = self.sanctions_price(content, id, &c.by, &c.measures, c.exempt);
            let costly = mirror.own_bps > 2 * mirror.target_bps + 10;
            if self.tr().case(id, &c.by).is_none()
                && !costly
                && self.ai_chance(id, &format!("retaliate:{}", c.by.0), hawk / 2)
                && self.ai_order(content, id, answer(SanctionsAnswer::Retaliate))
            {
                continue;
            }
            if self.sanction_pain(content, id) >= 12
                && self.cash_reserve(content, id, 300) > 0
                && self.ai_order(content, id, answer(SanctionsAnswer::Substitute))
            {
                continue;
            }
            if months >= 3 {
                self.ai_order(content, id, answer(SanctionsAnswer::WaitOut));
            }
        }
    }
    fn ai_settle_disputes(&mut self, content: &Content, id: &CountryId) {
        let open: Vec<TradeDispute> = self
            .tr()
            .disputes
            .iter()
            .filter(|d| &d.against == id)
            .cloned()
            .collect();
        for d in open {
            let settle = |settlement| {
                act(TradeOrder::SettleDispute {
                    dispute: d.id,
                    settlement,
                })
            };
            let first = if self.ai_chance(id, &format!("settle:{}", d.id), 65) {
                DisputeSettlement::Comply
            } else {
                DisputeSettlement::Compensate
            };
            if !self.ai_order(content, id, settle(first)) {
                self.ai_order(content, id, settle(DisputeSettlement::Comply));
            }
        }
    }
    fn ai_back_deals(&mut self, content: &Content, id: &CountryId) {
        let waiting: Vec<PendingDeal> = self
            .tr()
            .pending
            .iter()
            .filter(|p| p.voters.contains(id) && p.rounds(id) == 0)
            .cloned()
            .collect();
        for p in waiting {
            let (gives, gets) = p.sides(id);
            let odds = self.approval_odds(content, id, p.other(id), gives, gets, 0);
            if odds.score() < 15 && self.nation(id).influence >= 5000 {
                self.ai_order(content, id, act(TradeOrder::BackDeal { deal: p.id }));
            }
        }
    }
    /// Answer an embargo with one, where there is something they need.
    fn ai_answer_embargo(&mut self, content: &Content, id: &CountryId) {
        let state = self.st();
        let hawk = self.assertiveness(content, id);
        if state.industry.nations[id].embargoes.len() >= 2 {
            return;
        }
        let foes: Vec<CountryId> = state
            .industry
            .nations
            .iter()
            .filter(|(c, n)| {
                n.embargoes.iter().any(|e| &e.target == id)
                    && state.industry.nations[id]
                        .embargoes
                        .iter()
                        .all(|e| &e.target != *c)
            })
            .map(|(c, _)| c.clone())
            .collect();
        for foe in foes {
            if !self.ai_chance(id, &format!("answer-embargo:{}", foe.0), 4 + hawk / 5) {
                continue;
            }
            let best = self
                .dependencies(content, id, &foe)
                .into_iter()
                .find(|d| d.buyer == foe && !matches!(d.good, Good::Grain | Good::Pharma));
            if let Some(d) = best {
                self.ai_order(
                    content,
                    id,
                    StrategyAction::Industry(IndustryOrder::Embargo {
                        target: foe,
                        good: d.good,
                    }),
                );
            }
        }
    }
    /// Producers of fuel act together against somebody they all resent. Rare.
    fn ai_close_ranks(&mut self, content: &Content, id: &CountryId) {
        let hawk = self.assertiveness(content, id);
        if self.nation(id).influence < 7000 || !self.ai_chance(id, "coalition", hawk / 15) {
            return;
        }
        let state = self.st();
        let mut best: Option<(i32, CountryId, Good, Vec<CountryId>)> = None;
        for good in [Good::Oil, Good::Gas] {
            if state.industry.nations[id].exported[good.index()] == 0 {
                continue;
            }
            for target in state.nations.keys().filter(|c| *c != id) {
                if state.opinion(id, target) > -45 {
                    continue;
                }
                let with: Vec<CountryId> = self
                    .coalition_partners(content, id, target, good)
                    .into_iter()
                    .filter(|(_, a)| a.accepted())
                    .map(|(c, _)| c)
                    .take(3)
                    .collect();
                if with.is_empty() {
                    continue;
                }
                let grip = [id]
                    .into_iter()
                    .chain(&with)
                    .map(|c| self.import_dependence(content, target, c, good))
                    .sum::<i32>();
                if grip >= 60 && best.as_ref().is_none_or(|b| grip > b.0) {
                    best = Some((grip, target.clone(), good, with));
                }
            }
        }
        if let Some((_, target, good, with)) = best {
            self.ai_order(
                content,
                id,
                act(TradeOrder::EnergyCoalition { target, good, with }),
            );
        }
    }
    /// Now and then a trade ministry comes home with a draft.
    fn ai_seek_deal(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).influence < 5500 || !self.ai_chance(id, "deal", 7) {
            return;
        }
        let state = self.st();
        if self.trade_deals(id).len() >= 4 {
            return;
        }
        let partner = state
            .nations
            .keys()
            .filter(|c| {
                *c != id
                    && state.opinion(id, c) >= 10
                    && self
                        .tr()
                        .pending
                        .iter()
                        .all(|p| !p.binds(id) || !p.binds(c))
                    && !state.statecraft.treaties_between(id, c).any(|t| {
                        t.a_gives
                            .iter()
                            .chain(&t.b_gives)
                            .any(|x| matches!(x, TreatyArticle::Trade(_)))
                    })
            })
            .max_by_key(|c| {
                let size = (gdp(content, c).isqrt() / 40) as i32;
                (
                    state.opinion(id, c) / 2
                        + size
                        + self.roll(&format!("deal:{}:{}", id.0, c.0), 60),
                    (*c).clone(),
                )
            })
            .cloned();
        let Some(partner) = partner else {
            return;
        };
        let best = |world: &Self, giver: &CountryId, taker: &CountryId, for_giver: bool| {
            world
                .trade_options(content, giver, taker)
                .into_iter()
                .map(|x| {
                    let mine = world.article_points(content, giver, taker, &x, for_giver);
                    let theirs = world.article_points(content, giver, taker, &x, !for_giver);
                    (2 * mine + theirs, mine, x)
                })
                .max_by_key(|(v, mine, x)| (*v, *mine, std::cmp::Reverse(x.clone())))
        };
        // Ask for what is worth most to this government and offer what costs least.
        let Some((_, gain, want)) = best(self, &partner, id, false) else {
            return;
        };
        let mut draft = TreatyDraft {
            give: vec![],
            want: vec![want.clone()],
            years: 3 + self.roll(&format!("deal-years:{}", id.0), 6) as u32,
            favour: false,
        };
        if want == TreatyArticle::Trade(TradeArticle::FreeTrade) {
            // Free trade already binds both sides.
            draft.give = vec![];
        } else if let Some((_, _, give)) = best(self, id, &partner, true) {
            draft.give.push(give);
        }
        if gain <= 0 && draft.give.is_empty() {
            return;
        }
        if !self
            .treaty_acceptance(content, id, &partner, &draft)
            .accepted()
        {
            let Some(next) = self.treaty_counter(content, id, &partner, &draft) else {
                return;
            };
            draft = next;
        }
        if self.treaty_balance(content, id, &partner, &draft) < 0 {
            return;
        }
        if partner == self.player && !self.ai_chance(id, "deal-player", 40) {
            return;
        }
        self.ai_order(
            content,
            id,
            StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
                target: partner,
                draft,
            }),
        );
    }
}
