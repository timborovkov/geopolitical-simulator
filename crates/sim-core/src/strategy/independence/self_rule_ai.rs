//! How governments the player does not run answer movements at home.
use super::*;

/// Days before a computer government eases its treatment of a movement.
const GRIP_LASTS: u32 = 1800;

/// Powers that take sides in quarrels far from home.
const LEADING_POWERS: usize = 12;

impl World {
    pub(in crate::strategy) fn self_rule_ai(&mut self, content: &Content, id: &CountryId) {
        let mine: Vec<SelfRuleMovement> = self.ind().within(id).cloned().collect();
        if mine.is_empty() {
            return;
        }
        let open = self.polity(id).regime.competitive();
        let hard = self.self_rule_hardness(content, id);
        for m in mine {
            if m.vote.as_ref().is_some_and(|v| !v.agreed) || m.declared.is_some() {
                self.meet_self_rule_vote(content, id, &m, hard, open);
            } else if m.demand.is_some() {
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
            SelfRuleAim::Federation => 100,
            // Those who expect to win a vote risk it sooner.
            SelfRuleAim::Independence => {
                let (low, high) = self.vote_outlook(m, true);
                20 + (low + high - 70).max(0) / 2 + if open { 0 } else { 40 }
            }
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
    fn meet_self_rule_vote(
        &mut self,
        content: &Content,
        id: &CountryId,
        m: &SelfRuleMovement,
        hard: i32,
        open: bool,
    ) {
        if !self.ai_chance(id, &format!("vote-answer:{}", m.id), 25) {
            return;
        }
        let movement = m.id;
        let draw = self.roll(&format!("vote-answer:{movement}"), 100);
        if m.declared.is_some() {
            let yields = if open { 45 } else { 15 } + self.self_rule_strength(m) / 2 - hard;
            if draw < yields {
                self.self_rule_order(content, id, SelfRuleOrder::LetGo { movement });
            } else if draw >= 65 - hard / 2 {
                self.self_rule_order(content, id, SelfRuleOrder::Suspend { movement });
            }
            return;
        }
        if draw < if open { 30 } else { 5 } - hard / 2
            && self.self_rule_order(content, id, SelfRuleOrder::Vote { movement })
        {
            return;
        }
        // Many governments let such a vote pass and call it worthless.
        if draw >= 75 - hard {
            self.self_rule_order(content, id, SelfRuleOrder::StopVote { movement });
        }
    }
    /// Now and then a government helps a movement in a country it quarrels with, and hardly
    /// ever when it has one of its own.
    pub(in crate::strategy) fn self_rule_friends_ai(&mut self, content: &Content, id: &CountryId) {
        let list: Vec<SelfRuleMovement> = (self.ind().movements.iter())
            .filter(|m| &m.country != id && m.self_rule != SelfRuleStatus::Separate)
            .filter(|m| m.friends.contains_key(id) || self.st().opinion(id, &m.country) <= -45)
            .cloned()
            .collect();
        if list.is_empty() {
            return;
        }
        let glass = self.self_rule_at_home(id);
        let bold = self.assertiveness(content, id);
        for m in list {
            let movement = m.id;
            if let Some(f) = m.friends.get(id) {
                let made_up = self.st().opinion(id, &m.country) >= -15;
                let tired = if made_up {
                    20
                } else {
                    i32::from(f.known && f.help == SelfRuleHelp::Money) * 5 + 1
                };
                if self.ai_chance(id, &format!("unfriend:{movement}"), tired) {
                    self.self_rule_order(content, id, SelfRuleOrder::Unfriend { movement });
                }
                continue;
            }
            if self.self_rule_strength(&m) < 20 || glass && bold < 70 {
                continue;
            }
            if self.ai_chance(id, &format!("friend:{movement}"), 1 + bold / 50)
                && self.self_rule_stake(content, id, &m)
            {
                let paid = SelfRuleOrder::Befriend {
                    movement,
                    help: SelfRuleHelp::Money,
                };
                if self.cash_reserve(content, id, 40) <= 0
                    || !self.self_rule_order(content, id, paid)
                {
                    let help = SelfRuleHelp::Voice;
                    self.self_rule_order(content, id, SelfRuleOrder::Befriend { movement, help });
                }
                return;
            }
        }
    }
    /// Whether a quarrel in another country concerns this one: it lies next door, the same
    /// people live here, or this is one of the leading powers.
    fn self_rule_stake(&self, content: &Content, id: &CountryId, m: &SelfRuleMovement) -> bool {
        let near = (content.strategy.as_ref())
            .is_some_and(|d| d.adjacent(id, &m.country) || d.adjacent(&m.country, id));
        near || self.ind().within(id).any(|own| own.people == m.people)
            || (self.power_ranking(content).iter().take(LEADING_POWERS)).any(|p| &p.country == id)
    }
    /// Now and then a government moves before it is asked: it offers a vote or a parliament
    /// while the question is small, or takes a parliament away.
    fn take_initiative(
        &mut self,
        content: &Content,
        id: &CountryId,
        m: &SelfRuleMovement,
        hard: i32,
        strength: i32,
    ) -> bool {
        if strength < 18 || m.vote.is_some() || !self.ai_chance(id, &format!("early:{}", m.id), 2) {
            return false;
        }
        let movement = m.id;
        let own = self.self_rule_status(m) == SelfRuleStatus::Real;
        let draw = self.roll(&format!("early:{movement}"), 100);
        if draw < -hard && m.aim == SelfRuleAim::Independence && own {
            return self.self_rule_order(content, id, SelfRuleOrder::Vote { movement });
        }
        if draw < 30 - hard && m.aim >= SelfRuleAim::Autonomy && !own {
            return self.self_rule_order(content, id, SelfRuleOrder::Autonomy { movement });
        }
        if draw < 30 - hard && m.language < LanguageStatus::Regional {
            return self.self_rule_order(content, id, SelfRuleOrder::Language { movement });
        }
        own && m.aim == SelfRuleAim::Independence
            && draw < (hard - 55) / 2
            && self.self_rule_order(content, id, SelfRuleOrder::Revoke { movement })
    }
    fn review_treatment(
        &mut self,
        content: &Content,
        id: &CountryId,
        m: &SelfRuleMovement,
        hard: i32,
        open: bool,
    ) {
        let strength = self.self_rule_strength(m);
        if self.take_initiative(content, id, m, hard, strength)
            || !self.ai_chance(id, &format!("treat:{}", m.id), 2)
        {
            return;
        }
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
