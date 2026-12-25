//! How governments the player does not run answer uprisings, at home and abroad.
use super::*;

impl World {
    pub(in crate::strategy) fn rebels_ai(&mut self, content: &Content, id: &CountryId) {
        let mine: Vec<RebelRising> = self.rb().against(&id.0).cloned().collect();
        for r in &mine {
            self.answer_rising(content, id, r);
        }
        let others: Vec<RebelRising> = self
            .rb()
            .risings
            .iter()
            .filter(|r| r.armed() && r.country != id.0)
            .cloned()
            .collect();
        for r in &others {
            self.meddle(content, id, r);
        }
    }
    fn answer_rising(&mut self, content: &Content, id: &CountryId, r: &RebelRising) {
        // Cabinets take their time, and more so while nobody shoots.
        let pace = if r.armed() { 22 } else { 7 };
        if r.talks.is_some() || !self.ai_chance(id, &format!("rising:{}", r.id), pace) {
            return;
        }
        let open = self
            .governing_regime(content, id)
            .is_ok_and(|x| x.competitive());
        let hard = if r.movement.is_some() {
            self.self_rule_hardness(content, id)
        } else {
            self.assertiveness(content, id) / 2 + if open { 0 } else { 30 }
        };
        let draw = self.roll(&format!("answer:{}", r.id), 100);
        let order =
            |w: &mut Self, o: RebelOrder| w.ai_order(content, id, StrategyAction::Rebellion(o));
        let rising = r.id;
        let willing = self.rebel_talks(r).accepted();
        if !r.armed() {
            let _ = if draw < 60 - hard && willing && r.stage == RebelStage::Protest {
                order(self, RebelOrder::Talk { rising })
            } else if draw < 85 - hard / 2 {
                order(self, RebelOrder::Reform { rising })
            } else {
                order(
                    self,
                    RebelOrder::Handle {
                        rising,
                        stance: RebelStance::Police,
                    },
                )
            };
            return;
        }
        if willing
            && draw
                < if r.stage >= RebelStage::Rebellion {
                    70
                } else {
                    45
                } - hard / 2
        {
            order(self, RebelOrder::Talk { rising });
            return;
        }
        let stance = if r.stage >= RebelStage::Rebellion || r.strength >= 25 || hard >= 50 {
            RebelStance::Army
        } else {
            RebelStance::Police
        };
        if r.stance != stance && !(r.stance == RebelStance::Army && r.strength >= 15) {
            order(self, RebelOrder::Handle { rising, stance });
        } else if draw < 50 {
            order(self, RebelOrder::Reform { rising });
        } else if r.strength < 50 {
            order(self, RebelOrder::Amnesty { rising });
        }
    }
    /// Rivals see a chance and friends see a duty, both seldom.
    fn meddle(&mut self, content: &Content, id: &CountryId, r: &RebelRising) {
        let rising = r.id;
        if let Some(b) = r.backers.get(id) {
            // Being caught cools the enthusiasm.
            let tired = if b.known && b.side == RebelSide::Rebels {
                6
            } else {
                1
            };
            if self.ai_chance(id, &format!("unback:{rising}"), tired) {
                self.ai_order(
                    content,
                    id,
                    StrategyAction::Rebellion(RebelOrder::StopBacking { rising }),
                );
            }
            return;
        }
        let bold = self.assertiveness(content, id);
        let (side, chance) = if let Some(them) = self.rebel_power(r) {
            let opinion = self.st().opinion(id, &them);
            if self.st().has_pact(id, &them, Pact::Alliance) && opinion >= 20 {
                (RebelSide::Government, 6)
            } else if opinion <= -45 {
                (RebelSide::Rebels, bold / 25)
            } else {
                return;
            }
        } else {
            let m = &self.st().minors[&r.country];
            let share = m.influence.get(id).copied().unwrap_or(0);
            match &m.sphere {
                Some(p) if p == id => (RebelSide::Government, 14),
                Some(p) if share >= 10 && self.st().opinion(id, p) <= -30 => {
                    (RebelSide::Rebels, 1 + bold / 25)
                }
                None if share >= 25 => (RebelSide::Government, 4),
                _ => return,
            }
        };
        if self.ai_chance(id, &format!("back:{rising}"), chance)
            && self.cash_reserve(content, id, 40) > 0
        {
            self.ai_order(
                content,
                id,
                StrategyAction::Rebellion(RebelOrder::Back { rising, side }),
            );
        }
    }
}
