//! Held states: resistance, garrisons, integration, risings and what they yield.
use super::super::views::{name, target_name};
use super::*;

impl World {
    /// Occupied and annexed states answer to nobody but their holder.
    pub(in crate::strategy) fn keep_holdings(&mut self) {
        let state = &mut **self.strategy.as_mut().expect("strategy state");
        for (code, h) in &state.theatre.holdings {
            if let Some(m) = state.minors.get_mut(code)
                && (m.influence.len() != 1 || m.influence.get(&h.owner) != Some(&100))
            {
                m.influence = [(h.owner.clone(), 100)].into();
                m.sphere = Some(h.owner.clone());
            }
        }
    }
    /// Occupation never feeds back into the ordinary diplomatic contest.
    pub(crate) fn occupied_refusal(&self, content: &Content, code: &str) -> Result<(), String> {
        let place = target_name(content, code);
        if let Some((owner, annexed)) = self.holder_of(code) {
            let owner = name(content, &owner);
            return Err(if annexed {
                format!("{place} has been annexed by {owner}.")
            } else {
                format!("{place} is occupied by {owner}.")
            });
        }
        if let Some(f) = self.absorbed_into(code) {
            return Err(format!("{place} is part of the {}.", f.title));
        }
        if self.th().campaigns.iter().any(|c| c.target == code) {
            return Err(format!("There is fighting in {place}."));
        }
        Ok(())
    }
    /// Where resistance is heading, with reasons.
    pub fn resistance_target(&self, content: &Content, code: &str) -> (i32, Vec<(String, i32)>) {
        let Some(h) = self.th().holdings.get(code) else {
            return (0, vec![]);
        };
        // A state that joined by treaty resists only as far as it wants to leave.
        let bond = self.state_bond(code);
        if h.voluntary {
            let wish = bond.map_or(0, |b| b.independence);
            let parts = vec![("Wish for independence".into(), (wish - 25).max(0))];
            return ((wish - 25).max(0), parts);
        }
        let mut parts = vec![(
            "National feeling".to_string(),
            self.defiance(content, &h.owner, code),
        )];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.into(), v));
            }
        };
        add("Memory of the campaign", h.bitterness);
        add(
            "Home rule",
            if bond.is_some_and(|b| b.home_rule) {
                -22
            } else {
                0
            },
        );
        add("Garrison", -h.garrison.calm());
        add("Integration", -h.integration / 3);
        add("Recognised by treaty", if h.recognised { -6 } else { 0 });
        add(
            "Under pressure to assimilate",
            if h.integrating { 6 } else { 0 },
        );
        // Garrisons are weakest when the army is elsewhere.
        if self.st().wars_of(&h.owner).next().is_some() {
            add("The army is busy elsewhere", 8);
        }
        let total: i32 = parts.iter().map(|(_, v)| v).sum();
        (total.clamp(0, 100), parts)
    }
    /// A month under occupation: resistance, incidents, integration, risings.
    pub(super) fn settle_holdings(&mut self, content: &Content) {
        let codes: Vec<String> = self.th().holdings.keys().cloned().collect();
        for code in codes {
            let (target, _) = self.resistance_target(content, &code);
            let strike = self.roll(&format!("resist:{code}"), 100);
            let state = self.st_mut();
            let h = state.theatre.holdings.get_mut(&code).expect("holding");
            let gap = target - h.resistance;
            h.resistance += gap.signum() * gap.abs().min(3);
            if h.bitterness > 0 && strike % 3 == 0 {
                h.bitterness -= 1;
            }
            if h.integrating && !h.annexed {
                let gain = match h.resistance {
                    0..=15 => 3,
                    16..=28 => 2,
                    29..=40 => 1,
                    _ => -1,
                } + i32::from(h.recognised);
                h.integration = (h.integration + gain).clamp(0, 100);
            }
            let (owner, resistance, garrison) = (h.owner.clone(), h.resistance, h.garrison);
            let own = owner == self.player;
            let place = target_name(content, &code);
            if resistance >= 80 && strike < if garrison == Garrison::Light { 20 } else { 8 } {
                self.free_state(content, &code);
                self.nation_mut(&owner).gain_prestige(-12);
                self.world_news(
                    &[&owner],
                    &format!(
                        "{place} rises and drives out the forces of {}.",
                        name(content, &owner)
                    ),
                );
            } else if strike < resistance / 3 {
                let n = self.nation_mut(&owner);
                n.exhaustion = (n.exhaustion + 1).min(100);
                if strike < resistance / 8 {
                    n.army = (n.army - 1).max(0);
                }
                if own {
                    self.event(
                        &owner,
                        false,
                        format!("Attack on the garrison in {place}. Resistance {resistance}%."),
                    );
                }
            }
        }
        self.post_formations();
    }
    /// End an occupation and let the state find its own friends again.
    pub(crate) fn free_state(&mut self, content: &Content, code: &str) {
        let Some(h) = self.th_mut().holdings.remove(code) else {
            return;
        };
        if let Some(m) = self.st_mut().minors.get_mut(code) {
            m.influence.clear();
            m.influence.insert(h.owner.clone(), 5);
            m.sphere = None;
        }
        self.territory_accounts(content, &h.owner);
    }
    /// Yearly cost of garrisons and yield of annexed land, as named modifiers.
    pub(crate) fn territory_accounts(&mut self, content: &Content, id: &CountryId) {
        let size = self.scale(content, id).max(1) as i32;
        let (mut cost, mut gain) = (0, 0);
        for (_, h) in self.th().held_by(id) {
            let worth = (h.weight * 10_000 / size).clamp(1, 60);
            if h.annexed {
                gain += worth;
            } else {
                cost += h.garrison_points() * 3 + h.resistance / 15 + worth / 2;
                if h.integrating {
                    cost += h.weight * 2;
                }
            }
        }
        let n = self.nation_mut(id);
        n.set_modifier("Occupation costs", EffectKind::Income, -cost.min(250));
        n.set_modifier("Annexed territories", EffectKind::Income, gain.min(200));
    }
}
