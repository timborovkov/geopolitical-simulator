//! How governments left to themselves start, play and end crises.
use super::ai::*;
use super::*;

impl World {
    // ---- Crises --------------------------------------------------------------

    /// Demands this government could make of that one.
    pub fn possible_demands(
        &self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) -> Vec<CrisisDemand> {
        let state = self.st();
        let mut list = vec![
            CrisisDemand::OpenMarket,
            CrisisDemand::HandOverDissidents,
            CrisisDemand::StopProgramme,
            CrisisDemand::RegimeConcession,
            CrisisDemand::Reparations,
            CrisisDemand::RestoreFuel,
        ];
        list.extend(
            Strait::ALL
                .iter()
                .map(|s| CrisisDemand::OpenPassage { strait: *s }),
        );
        list.extend(
            state
                .clients(target)
                .map(|c| CrisisDemand::ReleaseClient { client: c.clone() }),
        );
        let weight = |code: &str| {
            content
                .strategy
                .as_ref()
                .and_then(|s| s.minor(code))
                .map_or(0, |m| m.weight)
        };
        let mut places: Vec<(i32, &String)> = state
            .minors
            .keys()
            .filter(|code| self.share_in(id, code) >= 10 && self.share_in(target, code) >= 8)
            .map(|code| {
                (
                    weight(code) * (self.share_in(id, code) + self.share_in(target, code)),
                    code,
                )
            })
            .collect();
        places.sort_by(|a, b| b.cmp(a));
        for (_, code) in places.into_iter().take(3) {
            list.push(CrisisDemand::WithdrawInfluence {
                state: code.clone(),
            });
            list.push(CrisisDemand::RecogniseSphere {
                state: code.clone(),
            });
        }
        list.retain(|d| self.demand_legal(content, id, target, d).is_ok());
        list
    }
    /// Open a crisis worth the risk. `prey` narrows it to one target chosen for war.
    pub(in crate::strategy) fn ai_confront(
        &mut self,
        content: &Content,
        id: &CountryId,
        prey: Option<&CountryId>,
    ) -> bool {
        let day = self.day.units();
        let state = self.st();
        let start = content.start_day().map_or(0, CampaignDay::units);
        let recent = |c: &SettledCrisis, days: u32| c.started.units() + days > day;
        let s = self.sc();
        if self.spare_influence(id) < 60
            || self.nation(id).exhaustion > 20
            || state.wars_of(id).next().is_some()
            || s.crises
                .iter()
                .any(|c| c.started.units() + QUIET_DAYS > day)
            || s.settled_crises.iter().any(|c| recent(c, QUIET_DAYS))
            || s.settled_crises
                .iter()
                .any(|c| &c.claimant == id && recent(c, 720))
        {
            return false;
        }
        let grace = match state.difficulty {
            Difficulty::Relaxed => 540,
            Difficulty::Standard => 270,
            Difficulty::Ruthless => 120,
        };
        let player_rests = day < start + grace
            || s.settled_crises.iter().any(|c| {
                (c.claimant == self.player || c.target == self.player) && recent(c, PLAYER_REST)
            });
        let rules = content.strategy.as_ref().expect("strategy rules");
        let global = Self::projection(self.nation(id)) >= 60;
        let mut best: Option<(i32, CountryId, CrisisDemand)> = None;
        for c in self.others(id) {
            if prey.is_some_and(|p| p != &c)
                || c == self.player && player_rests
                || state.opinion(id, &c) > 15
                || self.quarrel(content, id, &c) < 6
                || self.still_remembers_war(id, &c)
                || !global && !rules.adjacent(id, &c) && !rules.neighbourhood(id, &c)
                || self.crisis_legal(content, id, &c).is_err()
            {
                continue;
            }
            for demand in self.possible_demands(content, id, &c) {
                let draft = self.draft_crisis(content, id, &c, &demand);
                // Friends of the target count before they have even spoken.
                let lean: i32 = self
                    .countries
                    .keys()
                    .filter(|p| draft.leads(p).is_none())
                    .map(|p| {
                        let v = self.crisis_leaning(content, &draft, p).score();
                        if v >= COMMIT_AT - 12 {
                            6
                        } else if v <= 12 - COMMIT_AT {
                            -7
                        } else {
                            0
                        }
                    })
                    .sum();
                let odds = self.crisis_give_way(content, &draft, false, false).score() + lean;
                let greed = match &demand {
                    CrisisDemand::OpenMarket => 8,
                    CrisisDemand::HandOverDissidents => 5,
                    // Empty tankers concentrate minds.
                    CrisisDemand::OpenPassage { .. } | CrisisDemand::RestoreFuel => 34,
                    other => other.severity(),
                };
                let score = odds + greed - state.opinion(id, &c) / 4
                    + self.quarrel(content, id, &c).min(50) / 2
                    + self.roll(&format!("confront:{}:{}:{demand:?}", id.0, c.0), 24);
                if odds >= -42 && best.as_ref().is_none_or(|b| score > b.0) {
                    best = Some((score, c.clone(), demand));
                }
            }
        }
        let Some((_, target, demand)) = best else {
            return false;
        };
        self.ai_order(
            content,
            id,
            order(StatecraftOrder::StartCrisis { target, demand }),
        )
    }
    /// A government that was ready to fight anyway does not bluff.
    pub(in crate::strategy) fn harden_claim(&mut self, id: &CountryId) {
        if let Some(c) = self.sc_mut().crises.iter_mut().find(|c| &c.claimant == id) {
            c.claimant_nerve = NERVE;
        }
    }
    /// Would the AI claimant carry this to war rather than back down?
    pub(in crate::strategy) fn claimant_fights(&self, content: &Content, c: &Crisis) -> bool {
        let id = &c.claimant;
        let state = self.st();
        if self.crisis_give_way(content, c, true, true).accepted()
            || self.war_legal(content, id, &c.target).is_err()
            || self.is_nuclear(content, &c.target)
            || self.nuclear_shield(content, id, &c.target)
            || self.too_well_guarded(content, id, &c.target)
            || state.wars.len() >= 3
            || self.in_ruins(&c.target)
            || self.nation(id).exhaustion > 20
            || self.cash_reserve(content, id, 60) <= 0
        {
            return false;
        }
        // A demand is one thing; a war far from home needs more behind it.
        let borders = content
            .strategy
            .as_ref()
            .is_some_and(|r| r.adjacent(id, &c.target));
        if !borders && !self.worth_an_expedition(content, id, &c.target) {
            return false;
        }
        if c.target_backers.iter().any(|b| self.is_nuclear(content, b))
            && !self.is_nuclear(content, id)
        {
            return false;
        }
        let Some(f) = self.war_forecast(content, id, &c.target) else {
            return false;
        };
        let side = |claimant| self.crisis_strength_seen(content, c, claimant, id).believed;
        let help: i32 = side(true) * 100 / side(false).max(1);
        let ratio = Self::believed_ratio(&f);
        ratio.min(help + 40) >= 112 - self.assertiveness(content, id) / 2
    }
    /// Seven days have passed: leaders act and onlookers make up their minds.
    pub(super) fn crisis_week(&mut self, content: &Content, crisis: u64) {
        for claimant in [true, false] {
            let Some(c) = self.sc().crisis(crisis).cloned() else {
                return;
            };
            let id = c.leader(claimant).clone();
            if id != self.player {
                self.ai_crisis_turn(content, &c, claimant, &id);
            }
        }
        let Some(c) = self.sc().crisis(crisis).cloned() else {
            return;
        };
        if c.phase == CrisisPhase::Demand {
            return;
        }
        let onlookers: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|p| **p != self.player && c.side(p).is_none())
            .cloned()
            .collect();
        for p in onlookers {
            let Some(c) = self.sc().crisis(crisis).cloned() else {
                return;
            };
            let lean = self.crisis_leaning(content, &c, &p).score();
            let key = format!("side:{crisis}");
            let action = if lean.abs() >= COMMIT_AT
                && self.would_back(content, &c, &p, lean > 0)
                && self.ai_chance(&p, &key, 45)
            {
                CrisisMove::Back { claimant: lean > 0 }
            } else if lean.abs() < 14
                && c.mediators.is_empty()
                && self.nation(&p).prestige >= 42
                && self.temper(content, &p) <= 30
                && self.ai_chance(&p, &key, 9)
            {
                CrisisMove::Mediate
            } else {
                continue;
            };
            self.ai_order(
                content,
                &p,
                order(StatecraftOrder::Crisis { crisis, action }),
            );
        }
    }
    pub(super) fn ai_crisis_turn(
        &mut self,
        content: &Content,
        c: &Crisis,
        claimant: bool,
        id: &CountryId,
    ) {
        let mv = |action| {
            order(StatecraftOrder::Crisis {
                crisis: c.id,
                action,
            })
        };
        let foe = c.leader(!claimant);
        let yielding = self.crisis_give_way(content, c, claimant, true).score();
        // Fold early only when the position is hopeless; the closer the brink the lower the bar.
        let bar = match (c.phase, claimant) {
            (CrisisPhase::Demand, _) => 28,
            (CrisisPhase::Posturing, false) => 22,
            (CrisisPhase::Brink, false) => 11,
            (CrisisPhase::Posturing, true) => 26,
            (CrisisPhase::Brink, true) => 12,
        };
        if yielding >= bar && self.ai_order(content, id, mv(CrisisMove::GiveWay)) {
            return;
        }
        if c.compromise.as_ref() == Some(foe) {
            if self.crisis_compromise(content, c, claimant).accepted() {
                self.ai_order(content, id, mv(CrisisMove::AcceptCompromise));
                return;
            }
        } else if c.phase != CrisisPhase::Demand && c.compromise.is_none() {
            // Offer half once neither side can expect the whole.
            let happy = self.crisis_compromise(content, c, claimant).score();
            let theirs = if foe == &self.player {
                0
            } else {
                self.crisis_compromise(content, c, !claimant).score()
            };
            if happy >= 0
                && theirs >= -3
                && self.ai_chance(
                    id,
                    "settle",
                    if c.phase == CrisisPhase::Brink {
                        55
                    } else {
                        25
                    },
                )
                && self.ai_order(content, id, mv(CrisisMove::OfferCompromise))
            {
                return;
            }
        }
        let wary = yielding > -8;
        if c.phase != CrisisPhase::Demand
            && self.ai_chance(id, "sway", 50)
            && self.ai_sway(content, c, claimant, id)
        {
            return;
        }
        let draw = self.roll(&format!("ai:{}:posture", id.0), 100);
        let bold = 20 + self.assertiveness(content, id) / 2 - if wary { 15 } else { 0 };
        let choice = if draw < bold && self.nation(id).mobilisation == Mobilisation::Peacetime {
            CrisisMove::Mobilise
        } else if draw < bold + 20 {
            CrisisMove::ThreatenSanctions
        } else if draw < bold + 42 {
            CrisisMove::RallyCouncil
        } else if draw < bold + 62 {
            CrisisMove::BackChannel
        } else {
            return;
        };
        self.ai_order(content, id, mv(choice));
    }
    /// Offer the cheapest promise that wins the most useful undecided power.
    pub(super) fn ai_sway(
        &mut self,
        content: &Content,
        c: &Crisis,
        claimant: bool,
        id: &CountryId,
    ) -> bool {
        let mut best: Option<(i32, CrisisMove)> = None;
        for power in self.others(id) {
            if power == self.player
                || c.approached.get(&power).is_some_and(|d| *d > self.day)
                || self
                    .crisis_side_legal(content, c, &power, claimant)
                    .is_err()
            {
                continue;
            }
            if !self.would_back(content, c, &power, claimant) {
                continue;
            }
            let lean = self.crisis_leaning(content, c, &power).score();
            if (if claimant { lean } else { -lean }) < -5 {
                continue;
            }
            let favour = self.sc().esteem(id, &power).favours > 0;
            for promise in [
                TreatyArticle::Favour,
                TreatyArticle::TradeAccess,
                TreatyArticle::TechnologySharing,
                TreatyArticle::Investment,
                TreatyArticle::CouncilSupport,
                TreatyArticle::Cash { size: 2 },
            ] {
                if self.article_legal(content, id, &power, &promise).is_err()
                    || !self
                        .crisis_sway(content, c, id, &power, &promise, favour)
                        .accepted()
                {
                    continue;
                }
                let cost = self.article_points(content, id, &power, &promise, true);
                let score = self.nation(&power).total_force() / 4 + cost;
                if best.as_ref().is_none_or(|b| score > b.0) {
                    best = Some((
                        score,
                        CrisisMove::Sway {
                            power: power.clone(),
                            promise,
                            favour,
                        },
                    ));
                }
            }
        }
        best.is_some_and(|(_, action)| {
            self.ai_order(
                content,
                id,
                order(StatecraftOrder::Crisis {
                    crisis: c.id,
                    action,
                }),
            )
        })
    }
}
