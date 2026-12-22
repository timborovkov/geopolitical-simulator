//! Domestic politics for governments the player does not control.
use super::views::total;
use super::*;

impl World {
    fn politics_order(&mut self, content: &Content, id: &CountryId, order: PoliticsOrder) -> bool {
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
        let (mut best, mut order): (Option<(i32, Statute)>, Option<(i32, Statute)>) = (None, None);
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
            let score =
                want + 3 * (d.legitimacy - old.legitimacy) * 4 - 4 * caution + taste + wear + plan;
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
