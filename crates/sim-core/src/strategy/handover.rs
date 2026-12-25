//! Handing the campaign to another government: the player leaves one desk and sits
//! down at the next, in the same world and on the same day.
//!
//! The order goes through the command journal like any other, so a campaign that
//! changed hands still replays from its first day. Whatever waited for an answer on
//! the old desk is settled the way silence would have settled it, because those
//! matters are addressed to the player and not to a country.
use super::views::name;
use super::*;

/// The player's change of government, kept so the journal can be read back.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Handover {
    /// The order that made the change; it is the last one the old government gave.
    pub command: CommandId,
    pub from: CountryId,
}

impl World {
    /// The government the player led when this command was given.
    pub fn player_at(&self, command: CommandId) -> &CountryId {
        self.strategy
            .as_ref()
            .and_then(|s| s.handovers.iter().find(|h| h.command >= command))
            .map_or(&self.player, |h| &h.from)
    }
    /// The government the campaign began with.
    pub fn opening_player(&self) -> &CountryId {
        self.player_at(CommandId(1))
    }
    pub(super) fn takeover_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<Quote, String> {
        if actor != &self.player {
            return Err("Only the player changes governments.".into());
        }
        if target == actor {
            return Err(format!("You already lead {}.", name(content, target)));
        }
        if !self.st().nations.contains_key(target) || !self.countries.contains_key(target) {
            return Err("Unknown government.".into());
        }
        let mut q = Quote::default();
        q.lines.push(format!(
            "You take over {} as it stands today",
            name(content, target)
        ));
        q.lines.push(format!(
            "{} carries on under the computer",
            name(content, actor)
        ));
        q.lines.push(
            "Your staff settle the decisions still on your desk, at your country's cost".into(),
        );
        if self.st().ambition_won.is_some() || self.st().ambition_days > 0 {
            q.lines
                .push("Your ambition starts again from nothing".into());
        }
        Ok(q)
    }
    pub(super) fn take_over(&mut self, content: &Content, target: &CountryId) {
        self.clear_desk(content);
        let command = self.next_command;
        let from = std::mem::replace(&mut self.player, target.clone());
        let state = self.st_mut();
        state.handovers.push(Handover {
            command,
            from: from.clone(),
        });
        state.ambition_days = 0;
        state.ambition_won = None;
        // The computer had these answers ready; the player gives their own.
        state
            .statecraft
            .embassies
            .reprisals
            .retain(|r| &r.by != target);
        // The journal looks for the outcome with the government that gave the order.
        self.event(
            &from,
            true,
            format!(
                "Another hand takes over {}. You leave for {}.",
                name(content, &from),
                name(content, target)
            ),
        );
        self.event(
            target,
            true,
            format!(
                "You now lead {}. {} carries on without you.",
                name(content, target),
                name(content, &from)
            ),
        );
    }
    /// Everything addressed to the player lapses today.
    fn clear_desk(&mut self, content: &Content) {
        let day = self.day;
        let state = self.st_mut();
        state.decisions.iter_mut().for_each(|d| d.expires = day);
        state.proposals.iter_mut().for_each(|p| p.expires = day);
        state.finance.requests.clear();
        state.industry.labs.offers.clear();
        (state.nuclear.matters.iter_mut()).for_each(|m| m.expires = day);
        (state.unions.matters.iter_mut()).for_each(|m| m.expires = day);
        (state.provinces.offers.iter_mut()).for_each(|o| o.expires = day);
        (state.theatre.skirmishes.iter_mut()).for_each(|c| c.expires = day);
        state.theatre.offers.clear();
        (state.statecraft.offers.iter_mut()).for_each(|o| o.expires = day);
        self.expire_offers(content);
        self.expire_nuclear_matters(content);
        self.lapse_union_matters(content);
        self.expire_province_offers(content);
        self.lapse_skirmishes(content);
        self.expire_statecraft_offers(content);
        self.clear_embassy_desk(content);
        self.clear_intelligence_desk(content);
    }
}
