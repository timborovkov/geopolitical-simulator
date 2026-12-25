//! Domestic politics for governments the player does not control.
use super::views::total;
use super::*;

impl World {
    pub(super) fn politics_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: PoliticsOrder,
    ) -> bool {
        self.ai_order(content, id, StrategyAction::Politics(order))
    }
    /// Once a month for each government the player does not control.
    pub(in crate::strategy) fn politics_ai(&mut self, content: &Content, id: &CountryId) {
        if self.polity(id).upheaval.is_some() {
            self.ai_survive(content, id);
            return;
        }
        if self.polity(id).transition.is_some() {
            return;
        }
        self.ai_authority(content, id);
        self.ai_answer_movements(content, id);
        self.ai_coalition(content, id);
        self.ai_laws(content, id);
        self.party_programme(content, id);
        self.ai_bill(content, id);
        self.ai_groups(content, id);
        self.ai_society(content, id);
        self.party_ai(content, id);
    }
    fn ai_survive(&mut self, content: &Content, id: &CountryId) {
        let elected = self.polity(id).regime.competitive();
        let odds = self.upheaval_odds(id);
        // A government that cannot win and is not armed to the teeth leaves in time.
        if elected && odds < 25 && self.ai_chance(id, "yield", 60) {
            self.politics_order(
                content,
                id,
                PoliticsOrder::AnswerUpheaval {
                    answer: UpheavalAnswer::Yield,
                },
            );
            return;
        }
        let first = if elected {
            UpheavalAnswer::Negotiate
        } else {
            UpheavalAnswer::Resist
        };
        self.politics_order(content, id, PoliticsOrder::Emergency { declare: true });
        if !self.politics_order(content, id, PoliticsOrder::AnswerUpheaval { answer: first })
            && elected
            && odds < 50
        {
            self.politics_order(
                content,
                id,
                PoliticsOrder::AnswerUpheaval {
                    answer: UpheavalAnswer::Resist,
                },
            );
        }
    }
    /// Shore up legitimacy, loyalty and the succession before they become a problem.
    fn ai_authority(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        let elected = p.regime.competitive();
        let (legitimacy, unrest, loyalty, succession, stage, plot, emergency) = (
            p.legitimacy,
            p.unrest,
            p.loyalty,
            p.succession,
            p.stage,
            p.plot_since.is_some(),
            p.emergency(),
        );
        if emergency && unrest < 25 {
            self.politics_order(content, id, PoliticsOrder::Emergency { declare: false });
        }
        if stage == UnrestStage::Crisis || stage == UnrestStage::Strikes && !elected {
            self.politics_order(content, id, PoliticsOrder::Emergency { declare: true });
        }
        if legitimacy < 48 || unrest >= 30 {
            self.politics_order(content, id, PoliticsOrder::Broadcast);
        }
        if unrest >= 30 && elected {
            self.politics_order(content, id, PoliticsOrder::Inquiry);
        }
        if unrest >= 45 {
            self.politics_order(content, id, PoliticsOrder::SackMinisters);
        }
        if elected {
            return;
        }
        if succession < 45 && loyalty >= 45 {
            self.politics_order(content, id, PoliticsOrder::Succession);
        }
        if plot || loyalty < 32 {
            if self.polity(id).group(GroupKind::Security).mood < 45 {
                self.politics_order(
                    content,
                    id,
                    PoliticsOrder::Court {
                        group: GroupKind::Security,
                    },
                );
            }
            if let Some(group) = self.angriest(id, 20) {
                self.politics_order(content, id, PoliticsOrder::Purge { group });
            }
        }
    }
    /// The most dangerous unhappy group of at least this clout.
    fn angriest(&self, id: &CountryId, below: i32) -> Option<GroupKind> {
        let p = self.polity(id);
        let clout = p.clout();
        p.groups
            .iter()
            .filter(|g| g.mood < below.max(35) && clout[g.kind as usize] >= 8)
            .max_by_key(|g| {
                (
                    clout[g.kind as usize] * (60 - g.mood),
                    std::cmp::Reverse(g.kind),
                )
            })
            .map(|g| g.kind)
    }
    fn ai_answer_movements(&mut self, content: &Content, id: &CountryId) {
        let elected = self.polity(id).regime.competitive();
        let movements = self.polity(id).movements.clone();
        for m in movements {
            if m.radicalism * m.support < 900 && m.radicalism < 45 {
                continue;
            }
            let desperate = self.polity(id).unrest >= 45;
            let odds = self.law_odds(id, m.law).advance;
            let constitutional = m.law.category() == LawCategory::Rule;
            let current = self.law_in_force(id, m.law.category()).definition().order;
            let opening_up = !elected && m.law.definition().order + 2 < current;
            let concede = PoliticsOrder::Concede { movement: m.id };
            if !m.defending
                && (!(constitutional || opening_up) || desperate)
                && odds >= if elected { 30 } else { 45 }
                && self.ai_chance(
                    id,
                    &format!("concede:{}", m.id),
                    if elected { 45 } else { 20 },
                )
                && self.politics_order(content, id, concede)
            {
                continue;
            }
            // Free presses make batons expensive, so elected governments talk.
            let harsh =
                !elected && self.law_in_force(id, LawCategory::Speech) != Statute::FreePress;
            if harsh && m.support >= 12 {
                self.politics_order(content, id, PoliticsOrder::Repress { movement: m.id });
            } else {
                self.politics_order(content, id, PoliticsOrder::Negotiate { movement: m.id });
            }
        }
    }
    fn ai_coalition(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        if p.next_reshuffle > self.day || p.legitimacy >= 62 && p.unrest < 30 {
            return;
        }
        let now = total(&self.legitimacy_reasons(id)).clamp(0, 100);
        let mut best: Option<(i32, PoliticsOrder)> = None;
        for k in GroupKind::ALL {
            let add = !p.governs(*k);
            let list = self.with_group(id, *k, add);
            if list.is_empty() {
                continue;
            }
            let gain = self.legitimacy_with(id, &list) - now;
            // An insider is worth keeping, and a feared outsider worth a seat.
            let mood = if add {
                (40 - p.group(*k).mood).max(0) / 5
            } else {
                -4
            };
            let order = if add {
                PoliticsOrder::Include { group: *k }
            } else {
                PoliticsOrder::Exclude { group: *k }
            };
            if gain + mood >= 5 && best.as_ref().is_none_or(|(v, _)| gain + mood > *v) {
                best = Some((gain + mood, order));
            }
        }
        if let Some((_, order)) = best {
            self.politics_order(content, id, order);
        }
    }
    fn ai_bill(&mut self, content: &Content, id: &CountryId) {
        let elected = self.polity(id).regime.competitive();
        if let Some(b) = self.polity(id).bill.clone() {
            if b.decree || b.referendum.is_some() {
                return;
            }
            let Some(odds) = self.bill_odds(id) else {
                return;
            };
            if odds.advance < 15 && b.stalls > 0 {
                self.politics_order(content, id, PoliticsOrder::Withdraw);
                return;
            }
            self.ai_votes(content, id, &b);
            if odds.advance < 45 && !b.compromise {
                self.politics_order(content, id, PoliticsOrder::Compromise);
            }
            if odds.advance < 65 && self.nation(id).influence > 9_000 {
                self.politics_order(content, id, PoliticsOrder::Push);
            }
            if elected && odds.advance < 45 && self.referendum_odds(id, b.law) >= 62 {
                self.politics_order(content, id, PoliticsOrder::Referendum);
            }
            return;
        }
        let p = self.polity(id);
        if self.nation(id).influence < 5_000 || p.unrest >= 55 || !self.ai_chance(id, "reform", 7) {
            return;
        }
        // A president short of votes may reach for the pen instead.
        let pen = p.executive_orders()
            && !p.cooldowns.contains_key("executive order")
            && self.ai_chance(id, "order", 35);
        let mut best: Option<(i32, Statute)> = None;
        let mut order = best;
        for d in &STATUTES {
            if d.category == LawCategory::Rule
                || d.law == p.law(d.category)
                || p.law_open(d.law).is_err()
                || elected && d.law.repressive()
                || p.cooldowns.contains_key(&engine::law_key(d.category))
            {
                continue;
            }
            let leanings = self.law_leanings(id, d.law);
            let want: i32 = leanings
                .iter()
                .map(|l| l.clout * l.lean * if l.governs { 3 } else { 1 })
                .sum();
            let old = p.law(d.category).definition();
            // Hardly any government binds its people, and most that do keep doing it.
            if d.law.binds_people() && !self.would_bind(id, d.law) {
                continue;
            }
            // Closed systems do not open up on a whim, nor open ones close down.
            let caution = if elected {
                5 * (d.order - old.order).max(0)
            } else {
                8 * (old.order - d.order).max(0)
            };
            let taste = self.roll(&format!("taste:{}:{}", id.0, d.law.label()), 30);
            let wear = (p.law_years(d.category, self.day) - WEAR_YEARS).clamp(0, 10) * 5;
            let plan = if p
                .programme
                .is_some_and(|k| k.definition().laws.contains(&d.law))
            {
                40
            } else {
                0
            };
            let score = want + 3 * (d.legitimacy - old.legitimacy) * 4 - 4 * caution
                + taste
                + wear
                + plan
                + 8 * self.current_pull(id, d.law);
            let sponsored = leanings.iter().any(|l| l.governs && l.lean > 0);
            let blocked =
                pen && !constitutional(d.law) && score > 20 && order.is_none_or(|(v, _)| score > v);
            let wanted = score > 60 && best.is_none_or(|(v, _)| score > v);
            if !sponsored || !blocked && !wanted {
                continue;
            }
            let chance = self.law_outlook(id, d.law).chance;
            if blocked && chance < 65 {
                order = Some((score, d.law));
            }
            if wanted && chance >= 40 {
                best = Some((score, d.law));
            }
        }
        if let Some((_, law)) = order.or(best) {
            let decree = order.is_some()
                || !elected && self.polity(id).legitimacy >= 60 && self.ai_chance(id, "decree", 25);
            self.politics_order(content, id, PoliticsOrder::Propose { law, decree });
        }
    }
    /// Whether a government of the computer would lock people in or put them to work: only
    /// a hated one that holds the street, and forced labour hardly ever.
    fn would_bind(&self, id: &CountryId, law: Statute) -> bool {
        let p = self.polity(id);
        let hard = matches!(
            law,
            Statute::PrisonLabour | Statute::BondedLabour | Statute::Serfdom
        );
        !p.regime.competitive()
            && p.legitimacy < 45
            && p.law(LawCategory::Policing).definition().order >= 2
            && self.roll(&format!("bind:{}:{}", id.0, law.label()), 1000)
                < if hard { 2 } else { 12 }
    }
    /// Keep the powerful from drifting into opposition.
    fn ai_groups(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).influence < 7_000 {
            return;
        }
        if let Some(group) = self.angriest(id, 35)
            && self.ai_chance(id, "court", 45)
        {
            self.politics_order(content, id, PoliticsOrder::Court { group });
        }
    }
}
impl World {
    fn society_order(&mut self, content: &Content, id: &CountryId, order: SocietyOrder) -> bool {
        self.politics_order(content, id, PoliticsOrder::Society(order))
    }
    /// Demands, agitators and smaller concessions, at the pace of a busy cabinet.
    fn ai_society(&mut self, content: &Content, id: &CountryId) {
        self.ai_demand(content, id);
        self.ai_settle(content, id);
        self.ai_critics(content, id);
        self.ai_exiles(content, id);
    }
    fn ai_demand(&mut self, content: &Content, id: &CountryId) {
        let Some(d) = self.polity(id).society.demand.clone() else {
            return;
        };
        if d.promised || !self.ai_chance(id, "demand", 35) {
            return;
        }
        let answer = |answer| SocietyOrder::Demand { answer };
        match d.kind {
            DemandKind::Funds => {
                if self.nation(id).influence < 0
                    || !self.society_order(content, id, answer(DemandAnswer::Grant))
                {
                    self.society_order(content, id, answer(DemandAnswer::Refuse));
                }
            }
            DemandKind::Seat => {
                let with = self.legitimacy_with(id, &self.with_group(id, d.group, true));
                let now = total(&self.legitimacy_reasons(id)).clamp(0, 100);
                let open = PoliticsOrder::Include { group: d.group };
                if with + 3 < now || !self.politics_order(content, id, open) {
                    self.society_order(content, id, answer(DemandAnswer::Refuse));
                }
            }
            DemandKind::Law(law) => {
                let likely = self.law_outlook(id, law).chance >= 45;
                let open = PoliticsOrder::Propose { law, decree: false };
                if likely && self.politics_order(content, id, open) {
                    return;
                }
                let next = if likely {
                    DemandAnswer::Promise
                } else {
                    DemandAnswer::Refuse
                };
                self.society_order(content, id, answer(next));
            }
        }
    }
    fn ai_settle(&mut self, content: &Content, id: &CountryId) {
        for m in self.polity(id).movements.clone() {
            if m.radicalism < 35 || !self.ai_chance(id, &format!("settle:{}", m.id), 25) {
                continue;
            }
            let elected = self.polity(id).regime.competitive();
            let asks = if elected {
                [
                    MovementAsk::Amnesty,
                    MovementAsk::Hearing,
                    MovementAsk::Relief,
                ]
            } else {
                [
                    MovementAsk::Relief,
                    MovementAsk::Hearing,
                    MovementAsk::Hearing,
                ]
            };
            for ask in asks {
                if self.society_order(
                    content,
                    id,
                    SocietyOrder::Settle {
                        movement: m.id,
                        ask,
                    },
                ) {
                    break;
                }
            }
        }
    }
    /// What this government does about its own agitators.
    fn ai_critics(&mut self, content: &Content, id: &CountryId) {
        let elected = self.polity(id).regime.competitive();
        for a in self.agitators_of(id).to_vec() {
            if a.next_approach > self.day {
                continue;
            }
            let p = self.polity(id);
            let (legitimacy, unrest) = (p.legitimacy, p.unrest);
            let odds = |approach| self.approach_odds(id, id, &a, approach);
            let loud = a.popularity >= if elected { 32 } else { 20 };
            let choice = match a.place {
                Place::Prison { .. } => {
                    (elected || legitimacy >= 72).then_some((Approach::Release, 25))
                }
                Place::Abroad { .. } => {
                    (elected && legitimacy >= 55).then_some((Approach::Recall, 8))
                }
                Place::Home if !loud => None,
                Place::Home if odds(Approach::CoOpt) >= 45 => Some((Approach::CoOpt, 12)),
                Place::Home if elected => {
                    if unrest >= 60 && odds(Approach::Arrest) >= 50 {
                        Some((Approach::Arrest, 5))
                    } else if odds(Approach::Debate) >= 55 {
                        Some((Approach::Debate, 12))
                    } else {
                        Some((Approach::Meet, 15))
                    }
                }
                Place::Home if a.popularity >= 28 && a.id.is_multiple_of(3) => {
                    Some((Approach::Exile, 12))
                }
                Place::Home if odds(Approach::Arrest) >= 45 => Some((Approach::Arrest, 12)),
                Place::Home if a.popularity >= 45 => Some((Approach::Exile, 12)),
                Place::Home => Some((Approach::Discredit, 10)),
                _ => None,
            };
            if let Some((approach, chance)) = choice
                && self.ai_chance(id, &format!("critic:{}", a.id), chance)
            {
                self.society_order(
                    content,
                    id,
                    SocietyOrder::Approach {
                        home: id.clone(),
                        agitator: a.id,
                        approach,
                    },
                );
            }
        }
    }
    /// Refuge for other people's critics, and money for a rival's.
    fn ai_exiles(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).influence < 8_000 {
            return;
        }
        let guests: Vec<(CountryId, u64, Approach)> = self
            .agitators_abroad(id)
            .into_iter()
            .filter_map(|(home, a)| {
                let opinion = self.st().opinion(id, &home);
                let approach = if matches!(a.place, Place::Transit { .. }) {
                    (opinion < 5).then_some(Approach::Shelter)?
                } else {
                    (opinion <= -50 && a.backer.is_none()).then_some(Approach::Fund)?
                };
                Some((home, a.id, approach))
            })
            .collect();
        for (home, agitator, approach) in guests {
            let chance = if approach == Approach::Shelter { 20 } else { 1 };
            if self.ai_chance(id, &format!("exile:{agitator}"), chance) {
                self.society_order(
                    content,
                    id,
                    SocietyOrder::Approach {
                        home,
                        agitator,
                        approach,
                    },
                );
                return;
            }
        }
    }
}
