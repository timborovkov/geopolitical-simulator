//! How governments the player does not run answer movements at home.
use super::*;

/// Days before a computer government eases its treatment of a movement.
const GRIP_LASTS: u32 = 1800;

impl World {
    pub(in crate::strategy) fn self_rule_ai(&mut self, content: &Content, id: &CountryId) {
        let mine: Vec<SelfRuleMovement> = self.ind().within(id).cloned().collect();
        if mine.is_empty() {
            return;
        }
        let open = self.polity(id).regime.competitive();
        // A country used to self-governing regions listens to them when it is governed by
        // consent. Rulers who answer to nobody see a danger instead.
        let regions = (self.charter(id).culture.value(CultureAxis::Autonomy) - 500) / 25;
        let hard = self.assertiveness(content, id) / 2 + if open { -regions.max(0) } else { 35 };
        for m in mine {
            if m.demand.is_some() {
                self.meet_self_rule_demand(content, id, &m, hard, open);
            } else if m.self_rule != SelfRuleStatus::Separate {
                self.review_treatment(content, id, &m, hard, open);
            }
        }
    }
    fn self_rule_order(&mut self, content: &Content, id: &CountryId, o: SelfRuleOrder) -> bool {
        self.ai_order(content, id, StrategyAction::SelfRule(o))
    }
    fn meet_self_rule_demand(
        &mut self,
        content: &Content,
        id: &CountryId,
        m: &SelfRuleMovement,
        hard: i32,
        open: bool,
    ) {
        // A cabinet meets about it for some months.
        if !self.ai_chance(id, &format!("demand:{}", m.id), 30) {
            return;
        }
        let Some(d) = &m.demand else {
            return;
        };
        let movement = m.id;
        let draw = self.roll(&format!("demand-answer:{movement}"), 100);
        let price = match d.aim {
            SelfRuleAim::Rights => 0,
            SelfRuleAim::Autonomy => 20 + if open { 0 } else { 25 },
            _ => 100,
        };
        let pressure = self.self_rule_strength(m) / 2;
        let order = |answer| SelfRuleOrder::Answer { movement, answer };
        if draw < 60 + pressure - hard - price
            && self.self_rule_order(content, id, order(SelfRuleAnswer::Grant))
        {
            return;
        }
        // Asked for more than any state gives, some offer less.
        if d.aim >= SelfRuleAim::Federation
            && draw < 40 + pressure - hard - if open { 0 } else { 25 }
            && self.self_rule_order(content, id, SelfRuleOrder::Autonomy { movement })
        {
            return;
        }
        if draw < 85 - hard / 2 && self.self_rule_order(content, id, order(SelfRuleAnswer::Promise))
        {
            return;
        }
        self.self_rule_order(content, id, order(SelfRuleAnswer::Refuse));
    }
    fn review_treatment(
        &mut self,
        content: &Content,
        id: &CountryId,
        m: &SelfRuleMovement,
        hard: i32,
        open: bool,
    ) {
        if !self.ai_chance(id, &format!("treat:{}", m.id), 2) {
            return;
        }
        let strength = self.self_rule_strength(m);
        let policy = if m.aim == SelfRuleAim::Independence && strength >= 25 && !open && hard >= 45
        {
            SelfRulePolicy::Suppressed
        } else if strength >= 20 && m.aim >= SelfRuleAim::Autonomy && hard >= 25 {
            SelfRulePolicy::Watched
        } else {
            SelfRulePolicy::Lawful
        };
        if policy < m.policy {
            // Loosening a grip takes a government that answers to voters or a movement that
            // frightens nobody, and never happens while people shoot.
            let calm = self
                .self_rule_claims(m)
                .iter()
                .all(|c| self.rb().rising_in(&c.province).is_none_or(|r| !r.armed()));
            let long = self.day.units() - m.policy_since.unwrap_or(m.since).units() >= GRIP_LASTS;
            if !calm || !long || !(open && strength < 30 || strength < 10) {
                return;
            }
        }
        self.self_rule_order(
            content,
            id,
            SelfRuleOrder::Treat {
                movement: m.id,
                policy,
            },
        );
    }
}
