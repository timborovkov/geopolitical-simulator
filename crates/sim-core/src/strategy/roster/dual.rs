//! Countries that are full nations and keep an entry among the smaller states.
//!
//! The entry is the face such a country shows to others: who has influence there and how
//! steady it looks. What happens at home decides that face, and what others do to it has
//! consequences at home. `is_dual` is false for every country of the earlier packs.
use super::super::views::{name, target_name};
use super::*;

/// Points of steadiness a face moves towards the state of its country in a month.
const FACE_STEP: i32 = 3;

impl World {
    /// A full nation that also has an entry among the smaller states.
    pub fn is_dual(&self, code: &str) -> bool {
        self.strategy.as_ref().is_some_and(|s| {
            s.minors.contains_key(code) && s.nations.contains_key(&CountryId(code.into()))
        })
    }
    /// How steady a nation looks from outside, from 5 to 95.
    pub fn nation_steadiness(&self, id: &CountryId) -> i32 {
        let p = self.polity(id);
        let war = if self.st().wars_of(id).next().is_some() {
            12
        } else {
            0
        };
        let calm = 100 - p.unrest;
        let mood = self.countries[id].approval;
        ((2 * p.legitimacy + 3 * calm + mood) / 6 - war).clamp(5, 95)
    }
    /// Once a month every face follows its country, and nobody has influence over himself.
    pub(in crate::strategy) fn keep_faces_in_step(&mut self) {
        let next: Vec<(String, i32)> = (self.st().minors.iter())
            .filter(|(code, _)| self.is_dual(code))
            .map(|(code, m)| {
                let goal = self.nation_steadiness(&CountryId(code.clone()));
                let step = (goal - m.stability).clamp(-FACE_STEP, FACE_STEP);
                (code.clone(), m.stability + step)
            })
            .collect();
        let absorbed: Vec<String> = (next.iter().map(|n| &n.0))
            .filter(|code| self.absorbed_into(code).is_some())
            .cloned()
            .collect();
        for (code, stability) in next {
            let own = CountryId(code.clone());
            let minor = self.st_mut().minors.get_mut(&code).expect("regional state");
            minor.stability = stability;
            minor.influence.remove(&own);
            if absorbed.contains(&code) {
                // Part of another state now: nobody courts it any more.
                minor.influence.clear();
                minor.sphere = None;
            }
        }
    }
    /// Orders for smaller states that a government cannot give about itself, or about a
    /// country with a government and forces of its own.
    pub(in crate::strategy) fn face_refusal(
        &self,
        content: &Content,
        actor: &CountryId,
        action: &StrategyAction,
    ) -> Result<(), String> {
        match action {
            StrategyAction::Develop { target } | StrategyAction::Intervene { target }
                if *target == actor.0 =>
            {
                Err("This is your own country.".into())
            }
            StrategyAction::Intervene { target }
                if self.is_dual(target) && self.st().at_war(actor, &CountryId(target.clone())) =>
            {
                Err(format!(
                    "You are at war with {}.",
                    target_name(content, target)
                ))
            }
            _ => Ok(()),
        }
    }
    /// A nation is invaded by declaring war on it, and joins others by its own decision.
    pub(in crate::strategy) fn full_nation_refusal(
        &self,
        content: &Content,
        code: &str,
        instead: &str,
    ) -> Result<(), String> {
        if self.is_dual(code) {
            return Err(format!(
                "{} is a full nation. {instead}",
                target_name(content, code)
            ));
        }
        Ok(())
    }
    /// An intervention from abroad succeeded: the government at home does not survive it.
    pub(in crate::strategy) fn topple_nation(
        &mut self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) {
        if !self.is_dual(code) {
            return;
        }
        let id = CountryId(code.into());
        let p = self.polity_mut(&id);
        p.legitimacy = (p.legitimacy - 20).max(0);
        p.loyalty = (p.loyalty - 15).max(0);
        // Short of an uprising, which has rules of its own.
        p.unrest = (p.unrest + 15).min(p.unrest.max(60));
        if self.polity(&id).regime.competitive() {
            self.call_early_election(&id);
        } else {
            let c = &mut **self.countries.get_mut(&id).expect("country");
            c.elite_support = c.elite_support.min(35);
        }
        // Whoever governs next owes the post to the power that made room for it.
        self.st_mut().shift_opinion(actor, &id, 20);
        let own = id == self.player;
        let text = format!(
            "An intervention by {} forces the government out of office.",
            name(content, actor)
        );
        self.event(&id, own, text);
    }
}
