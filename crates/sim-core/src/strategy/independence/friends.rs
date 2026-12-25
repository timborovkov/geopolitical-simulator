//! Friends of a movement abroad: what they give, what it costs and how it comes out.
//! Weapons are a matter for an uprising and stay with the orders of `rebellion`.
use super::*;

simple_enum!(
    /// What a government gives a movement in another country.
    SelfRuleHelp {
        Voice => "Speak up for them",
        Money => "Pay them in secret",
    }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelfRuleFriend {
    pub help: SelfRuleHelp,
    pub since: CampaignDay,
    /// Whether the world knows.
    pub known: bool,
}
/// Movements that one government can help at a time.
const FRIEND_OF: usize = 2;
/// Strength of a spy network needed to bring money to a movement.
pub const SELF_RULE_NETWORK: i32 = 10;

impl SelfRuleMovement {
    /// Percent points of support that governments speaking up for it add.
    pub(super) fn voices(&self) -> i32 {
        (2 * self.helped_by(SelfRuleHelp::Voice)).min(6)
    }
    /// What money from abroad adds to its organisation in the long run.
    pub(super) fn funds(&self) -> i32 {
        (10 * self.helped_by(SelfRuleHelp::Money)).min(20)
    }
    fn helped_by(&self, help: SelfRuleHelp) -> i32 {
        self.friends.values().filter(|f| f.help == help).count() as i32
    }
}
impl World {
    /// Monthly chance in percent that payments come to light.
    pub fn self_rule_exposure(&self, m: &SelfRuleMovement, by: &CountryId) -> i32 {
        (3 + self.counter_intelligence(&m.country) - self.network_cover(by, &m.country) / 4)
            .clamp(1, 20)
    }
    pub(super) fn friend_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        m: &SelfRuleMovement,
        help: SelfRuleHelp,
        q: &mut Quote,
    ) -> Result<(), String> {
        let place = name(content, &m.country);
        if &m.country == actor {
            return Err("That is your own country.".into());
        }
        if m.friends.contains_key(actor) {
            return Err("You are already helping them.".into());
        }
        if self.st().has_pact(actor, &m.country, Pact::Alliance) {
            return Err(format!("{place} is your ally."));
        }
        let busy = (self.ind().movements.iter()).filter(|m| m.friends.contains_key(actor));
        if busy.count() >= FRIEND_OF {
            return Err(format!("You already help {FRIEND_OF} movements."));
        }
        match help {
            SelfRuleHelp::Voice => {
                q.influence = 15;
                q.lines
                    .push("Support for the movement settles 2 higher".into());
                q.lines.push(format!("−15 opinion with {place} at once"));
            }
            SelfRuleHelp::Money => {
                let strength = self.network(actor, &m.country).map_or(0, |n| n.strength);
                if strength < SELF_RULE_NETWORK {
                    return Err(format!(
                        "Needs a spy network of {SELF_RULE_NETWORK} in {place}; yours is {strength}."
                    ));
                }
                q.influence = 20;
                q.cash = Money(bps(content, actor, 2));
                q.lines.push("Its organisation settles 10 higher".into());
                q.lines
                    .push("Costs 0.03% of the economy a year while it lasts".into());
                q.lines.push(format!(
                    "{}% chance a month of being found out: −20 opinion and +3 infamy",
                    self.self_rule_exposure(m, actor)
                ));
            }
        }
        if self.self_rule_at_home(actor) {
            q.lines
                .push("Movements in your own country will quote you: remembered wrongs +5".into());
        }
        Ok(())
    }
    /// Whether a country has a movement of its own that wants out.
    pub(super) fn self_rule_at_home(&self, id: &CountryId) -> bool {
        self.ind()
            .within(id)
            .any(|m| m.aim == SelfRuleAim::Independence)
    }
    pub(super) fn befriend(
        &mut self,
        content: &Content,
        id: &CountryId,
        movement: u64,
        help: SelfRuleHelp,
    ) {
        let since = self.day;
        let open = help == SelfRuleHelp::Voice;
        let Some(m) = self.self_rule_mut(movement) else {
            return;
        };
        m.friends.insert(
            id.clone(),
            SelfRuleFriend {
                help,
                since,
                known: open,
            },
        );
        let m = m.clone();
        for own in self.ind_mut().movements.iter_mut() {
            if &own.country == id && own.aim == SelfRuleAim::Independence {
                own.memory = (own.memory + 5).min(100);
            }
        }
        let place = name(content, &m.country);
        if open {
            self.incident(id, &m.country, "Support for a movement", -15);
            let text = format!(
                "{} speaks up for the {} in {place}.",
                name(content, id),
                m.phrase()
            );
            self.note_self_rule(&m, &text);
            self.world_news(&[id, &m.country], &text);
        } else {
            let text = format!("Money begins to reach the {} in {place}.", m.phrase());
            self.event(id, false, text);
        }
    }
    pub(super) fn unfriend(&mut self, content: &Content, id: &CountryId, movement: u64) {
        let Some(m) = self.self_rule_mut(movement) else {
            return;
        };
        m.friends.remove(id);
        let m = m.clone();
        let text = format!(
            "Help for the {} in {} ends.",
            m.phrase(),
            name(content, &m.country)
        );
        self.event(id, false, text);
    }
    /// Payments may come to light, and then they have a price.
    pub(super) fn watch_friends(&mut self, content: &Content, m: &SelfRuleMovement) {
        for (id, _) in m.friends.iter().filter(|(_, f)| !f.known) {
            if self.roll(&format!("friend:{}:{}", m.id, id.0), 100)
                >= self.self_rule_exposure(m, id)
            {
                continue;
            }
            if let Some(f) = self.self_rule_mut(m.id).and_then(|m| m.friends.get_mut(id)) {
                f.known = true;
            }
            let (us, them) = (name(content, id), name(content, &m.country));
            self.incident(id, &m.country, "Secret money for a movement", -20);
            self.add_infamy(id, 3, &format!("Secret money for a movement in {them}"));
            let text = format!("Papers show that {us} pays the {} in {them}.", m.phrase());
            self.note_self_rule(m, &text);
            self.world_news(&[id, &m.country], &text);
        }
    }
}
