//! The settlement table: terms, prices, acceptance and counter-offers.
//! The fifteen powers never lose their own territory; becoming a client is the
//! heaviest term one of them can sign.

use super::super::views::{goal_text, name, target_name};
use super::*;

pub const MAX_TERMS: usize = 5;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Demand {
    Goal(WarGoal),
    /// Give up a sphere, or any strong position, in a regional state.
    Withdraw {
        state: String,
    },
    /// Lift sanctions and drop hostile policy.
    Realign,
    ReleaseClient {
        country: CountryId,
    },
    RecogniseOccupation {
        state: String,
    },
    /// Hand over an occupied state, or a state in the loser's sphere.
    Cede {
        state: String,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settlement {
    pub id: u64,
    pub war: u64,
    pub from: CountryId,
    /// What `from` asks for.
    pub demands: Vec<Demand>,
    /// What `from` gives.
    pub concessions: Vec<Demand>,
    pub expires: CampaignDay,
}
/// How a war ends: who came out ahead and what changes hands.
#[derive(Clone, Debug, Default)]
pub(crate) struct Verdict {
    pub winner: Option<CountryId>,
    /// Taker, giver and term.
    pub terms: Vec<(CountryId, CountryId, Demand)>,
}

impl World {
    /// War score a term is worth.
    pub fn demand_price(&self, content: &Content, demand: &Demand) -> i32 {
        let weight = |code: &str| {
            content
                .strategy
                .as_ref()
                .and_then(|s| s.minor(code))
                .map_or(1, |m| m.weight)
        };
        match demand {
            Demand::Goal(WarGoal::Humiliate) => 40,
            Demand::Goal(WarGoal::Reparations) => 48,
            Demand::Goal(WarGoal::Disarm) => 54,
            Demand::Goal(WarGoal::Client) => 66,
            Demand::Withdraw { state } => 10 + weight(state) * 2,
            Demand::Realign => 15,
            Demand::ReleaseClient { .. } => 20,
            Demand::RecogniseOccupation { state } => 8 + weight(state),
            Demand::Cede { state } => 15 + weight(state) * 4,
        }
    }
    pub fn demand_name(&self, content: &Content, demand: &Demand) -> String {
        match demand {
            Demand::Goal(goal) => goal.label().into(),
            Demand::Withdraw { state } => format!("Withdraw from {}", target_name(content, state)),
            Demand::Realign => "Change of policy".into(),
            Demand::ReleaseClient { country } => format!("Release {}", name(content, country)),
            Demand::RecogniseOccupation { state } => {
                format!("Recognise our hold on {}", target_name(content, state))
            }
            Demand::Cede { state } => format!("Hand over {}", target_name(content, state)),
        }
    }
    pub fn demand_text(&self, content: &Content, demand: &Demand) -> String {
        match demand {
            Demand::Goal(goal) => goal_text(*goal).into(),
            Demand::Withdraw { state } => format!(
                "they give up their position in {}",
                target_name(content, state)
            ),
            Demand::Realign => {
                "they lift sanctions, end hostile alliances and sign a non-aggression pact".into()
            }
            Demand::ReleaseClient { country } => {
                format!("{} answers to nobody", name(content, country))
            }
            Demand::RecogniseOccupation { .. } => {
                "less resistance there, and integration runs faster".into()
            }
            Demand::Cede { state } => {
                if self.holder_of(state).is_some() {
                    "their occupation becomes yours".into()
                } else {
                    "it moves from their sphere to yours".into()
                }
            }
        }
    }
    pub(crate) fn peace_demand_legal(
        &self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        demand: &Demand,
    ) -> Result<(), String> {
        let state = self.st();
        let them = name(content, giver);
        let minor = |code: &String| {
            state
                .minors
                .get(code)
                .ok_or_else(|| "Unknown regional state.".to_string())
        };
        match demand {
            Demand::Goal(WarGoal::Client) => self.client_legal(content, taker, giver),
            Demand::Goal(_) => Ok(()),
            Demand::Withdraw { state: code } => {
                let m = minor(code)?;
                let place = target_name(content, code);
                match self.holder_of(code) {
                    Some((owner, true)) if &owner == giver => {
                        Err(format!("{place} is annexed; ask for a handover."))
                    }
                    Some((owner, _)) if &owner == giver => Ok(()),
                    _ if m.influence.get(giver).is_some_and(|v| *v >= 20) => Ok(()),
                    _ => Err(format!("{them} has no real position in {place}.")),
                }
            }
            Demand::Realign => Ok(()),
            Demand::ReleaseClient { country } => {
                if country != taker
                    && state
                        .nations
                        .get(country)
                        .is_some_and(|n| n.overlord.as_ref() == Some(giver))
                {
                    Ok(())
                } else {
                    Err(format!("{them} has no such client."))
                }
            }
            Demand::RecogniseOccupation { state: code } => {
                if state
                    .theatre
                    .holdings
                    .get(code)
                    .is_some_and(|h| &h.owner == taker && !h.recognised)
                {
                    Ok(())
                } else {
                    Err("There is no unrecognised occupation there.".into())
                }
            }
            Demand::Cede { state: code } => {
                let m = minor(code)?;
                let place = target_name(content, code);
                if state.theatre.campaigns.iter().any(|c| &c.target == code) {
                    return Err(format!("{place} is still being fought over."));
                }
                match self.holder_of(code) {
                    Some((owner, _)) if &owner == giver => Ok(()),
                    None if m.sphere.as_ref() == Some(giver) => Ok(()),
                    _ => Err(format!("{place} is not theirs to give.")),
                }
            }
        }
    }
    /// Every term one side could ask of the other today, cheapest first.
    pub fn possible_peace_demands(
        &self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
    ) -> Vec<Demand> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let mut all: Vec<Demand> = WarGoal::ALL.iter().map(|g| Demand::Goal(*g)).collect();
        all.push(Demand::Realign);
        all.extend(
            state
                .nations
                .keys()
                .map(|c| Demand::ReleaseClient { country: c.clone() }),
        );
        for code in state.minors.keys() {
            all.push(Demand::Withdraw {
                state: code.clone(),
            });
            all.push(Demand::RecogniseOccupation {
                state: code.clone(),
            });
            all.push(Demand::Cede {
                state: code.clone(),
            });
        }
        all.retain(|d| self.peace_demand_legal(content, taker, giver, d).is_ok());
        all.sort_by_key(|d| (self.demand_price(content, d), d.clone()));
        all
    }
    /// Terms on both sides of the table must be legal and must not contradict each other.
    pub(crate) fn settlement_legal(
        &self,
        content: &Content,
        from: &CountryId,
        other: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Result<(), String> {
        for (taker, giver, list) in [(from, other, demands), (other, from, concessions)] {
            if list.len() > MAX_TERMS {
                return Err(format!("At most {MAX_TERMS} terms on each side."));
            }
            let mut places = std::collections::BTreeSet::new();
            let mut seen = std::collections::BTreeSet::new();
            for d in list {
                self.peace_demand_legal(content, taker, giver, d)?;
                let place = match d {
                    Demand::Withdraw { state } | Demand::Cede { state } => Some(state),
                    _ => None,
                };
                if !seen.insert(d) || place.is_some_and(|p| !places.insert(p)) {
                    return Err("The same thing is asked for twice.".into());
                }
            }
        }
        let goals = |list: &[Demand]| list.iter().any(|d| matches!(d, Demand::Goal(_)));
        if goals(demands) && goals(concessions) {
            return Err("Both sides cannot win the war.".into());
        }
        Ok(())
    }
    /// How the other side sees a settlement, with every reason.
    pub fn settlement_acceptance(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let (other, theirs) = if &war.attacker == from {
            (&war.defender, war.score_for(&war.defender))
        } else {
            (&war.attacker, war.score_for(&war.attacker))
        };
        let months = (self.day.units().saturating_sub(war.started.units()) / 30) as i32;
        a.add("Their military position", -theirs);
        a.add("Their war exhaustion", self.nation(other).exhaustion / 2);
        a.add("Length of the war", months.min(24));
        a.add("Hope of a better outcome", -30);
        let room = self.th().rooms.get(&war.id);
        if room.is_some_and(|r| r.ladder >= 3) {
            a.add("Fear of a nuclear war", 25);
        }
        if room.is_some_and(|r| r.blockade[usize::from(&war.attacker != from)]) {
            a.add("The blockade", 6);
        }
        let asked: i32 = demands.iter().map(|d| self.demand_price(content, d)).sum();
        let given: i32 = concessions
            .iter()
            .map(|d| self.demand_price(content, d))
            .sum();
        for d in demands {
            a.add(self.demand_name(content, d), -self.demand_price(content, d));
        }
        for d in concessions {
            a.add(
                format!("Offered: {}", self.demand_name(content, d)),
                self.demand_price(content, d),
            );
        }
        if asked > given {
            a.add("Accepting defeat", -15);
            if Self::nuclear_power(content, other) {
                a.add("Nuclear deterrent", -25);
            }
        }
        a
    }
    /// The most the other side would sign: your own terms with the hardest ones struck out.
    pub fn counter_offer(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Option<Vec<Demand>> {
        let mut left = demands.to_vec();
        while !left.is_empty() {
            let worst = (0..left.len())
                .max_by_key(|i| self.demand_price(content, &left[*i]))
                .expect("term");
            left.remove(worst);
            if self
                .settlement_acceptance(content, war, from, &left, concessions)
                .accepted()
            {
                return Some(left);
            }
        }
        None
    }
    /// Terms a victorious government asks for, up to what its position buys.
    pub(crate) fn fitting_demands(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
    ) -> Vec<Demand> {
        let other = if &war.attacker == from {
            &war.defender
        } else {
            &war.attacker
        };
        let goal = if &war.attacker == from {
            war.goal
        } else {
            WarGoal::Humiliate
        };
        let mut wishes = vec![Demand::Goal(goal)];
        let mut places: Vec<Demand> = self
            .possible_peace_demands(content, from, other)
            .into_iter()
            .filter(|d| !matches!(d, Demand::Goal(_) | Demand::Realign))
            .collect();
        places.sort_by_key(|d| {
            let kind = match d {
                Demand::RecogniseOccupation { .. } => 0,
                Demand::Cede { .. } => 1,
                Demand::ReleaseClient { .. } => 2,
                _ => 3,
            };
            (kind, -self.demand_price(content, d), d.clone())
        });
        wishes.extend(places);
        wishes.push(Demand::Realign);
        let mut chosen: Vec<Demand> = vec![];
        for wish in wishes {
            if chosen.len() >= 3 {
                break;
            }
            let mut next = chosen.clone();
            next.push(wish);
            if self
                .settlement_legal(content, from, other, &next, &[])
                .is_ok()
                && self
                    .settlement_acceptance(content, war, from, &next, &[])
                    .accepted()
            {
                chosen = next;
            }
        }
        chosen
    }
    pub(crate) fn verdict(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
        demands: &[Demand],
        concessions: &[Demand],
    ) -> Verdict {
        let other = if &war.attacker == from {
            &war.defender
        } else {
            &war.attacker
        };
        let worth =
            |list: &[Demand]| -> i32 { list.iter().map(|d| self.demand_price(content, d)).sum() };
        let terms = demands
            .iter()
            .map(|d| (from.clone(), other.clone(), d.clone()))
            .chain(
                concessions
                    .iter()
                    .map(|d| (other.clone(), from.clone(), d.clone())),
            )
            .collect();
        Verdict {
            winner: match worth(demands).cmp(&worth(concessions)) {
                std::cmp::Ordering::Greater => Some(from.clone()),
                std::cmp::Ordering::Less => Some(other.clone()),
                std::cmp::Ordering::Equal => None,
            },
            terms,
        }
    }
    /// Carry out one term other than a classic war goal, and say what happened.
    pub(crate) fn fulfil(
        &mut self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        demand: &Demand,
    ) -> String {
        if self
            .peace_demand_legal(content, taker, giver, demand)
            .is_err()
        {
            return String::new();
        }
        let them = name(content, giver);
        match demand {
            Demand::Goal(goal) => self.enforce(content, taker, giver, *goal),
            Demand::Withdraw { state } => {
                self.free_state(content, state);
                if let Some(m) = self.st_mut().minors.get_mut(state) {
                    m.influence.remove(giver);
                    if m.sphere.as_ref() == Some(giver) {
                        m.sphere = None;
                    }
                }
                format!("{them} withdraws from {}.", target_name(content, state))
            }
            Demand::Realign => {
                let state = self.st_mut();
                for r in &mut state.relations {
                    let other = if &r.a == giver {
                        &r.b
                    } else if &r.b == giver {
                        &r.a
                    } else {
                        continue;
                    };
                    if other == taker {
                        r.pacts.retain(|p| *p != Pact::Sanctions);
                        r.sanctioned_by = None;
                        r.opinion = (r.opinion + 25).min(100);
                    }
                }
                let hostile: Vec<CountryId> = state
                    .nations
                    .keys()
                    .filter(|c| {
                        *c != taker
                            && *c != giver
                            && state.has_pact(c, giver, Pact::Alliance)
                            && state.opinion(c, taker) <= -20
                    })
                    .cloned()
                    .collect();
                for c in hostile {
                    state
                        .relation_mut(&c, giver)
                        .pacts
                        .retain(|p| *p != Pact::Alliance);
                }
                self.sign_pact(taker, giver, Pact::Nonaggression);
                format!("{them} abandons its hostile policy.")
            }
            Demand::ReleaseClient { country } => {
                let n = self.nation_mut(country);
                n.overlord = None;
                n.overlord_since = None;
                self.st_mut().shift_opinion(country, taker, 25);
                format!("{} regains its independence.", name(content, country))
            }
            Demand::RecogniseOccupation { state } => {
                if let Some(h) = self.th_mut().holdings.get_mut(state) {
                    h.recognised = true;
                }
                format!(
                    "{them} recognises the occupation of {}.",
                    target_name(content, state)
                )
            }
            Demand::Cede { state } => {
                let place = target_name(content, state);
                if let Some(old) = self.th_mut().holdings.remove(state) {
                    self.occupy(content, taker, state, old.bitterness);
                    if let Some(h) = self.th_mut().holdings.get_mut(state) {
                        h.recognised = true;
                    }
                    self.territory_accounts(content, giver);
                    format!("{place} passes to {}.", name(content, taker))
                } else {
                    if let Some(m) = self.st_mut().minors.get_mut(state) {
                        m.influence.remove(giver);
                        m.influence.values_mut().for_each(|v| *v = (*v).min(20));
                        m.influence.insert(taker.clone(), 70);
                        // Two rivals at 20 leave no room for 70: trim them to fit.
                        m.gain(taker, 0);
                        m.sphere = Some(taker.clone());
                    }
                    format!("{place} enters the sphere of {}.", name(content, taker))
                }
            }
        }
    }
    /// Put terms in front of the player, or let another government answer them.
    pub(crate) fn offer_settlement(
        &mut self,
        content: &Content,
        from: &CountryId,
        war_id: u64,
        demands: &[Demand],
        concessions: &[Demand],
        answer: Option<&Acceptance>,
    ) {
        let Some(war) = self.st().war(war_id).cloned() else {
            return;
        };
        let other = if &war.attacker == from {
            war.defender.clone()
        } else {
            war.attacker.clone()
        };
        let them = name(content, &other);
        let day = self.day;
        let expires = CampaignDay::new(day.units() + PROPOSAL_DAYS);
        if other == self.player {
            let id = self.st_mut().allocate();
            self.th_mut().offers.push(Settlement {
                id,
                war: war_id,
                from: from.clone(),
                demands: demands.to_vec(),
                concessions: concessions.to_vec(),
                expires,
            });
            let me = name(content, from);
            self.event(from, false, format!("Peace terms sent to {them}."));
            self.event(
                &other,
                true,
                format!("{me} sends peace terms. Answer by {}.", spelled(expires)),
            );
        } else if answer.is_some_and(Acceptance::accepted) {
            self.event(from, false, format!("{them} signs your terms."));
            let verdict = self.verdict(content, &war, from, demands, concessions);
            self.settle_war(content, war_id, &verdict, "Peace treaty");
        } else {
            self.set_cooldown(from, &other, 30);
            let counter = (from == &self.player)
                .then(|| self.counter_offer(content, &war, from, demands, concessions))
                .flatten();
            if let Some(terms) = counter {
                let id = self.st_mut().allocate();
                let offers = &mut self.th_mut().offers;
                offers.retain(|o| o.war != war_id);
                // Seen from their side of the table.
                offers.push(Settlement {
                    id,
                    war: war_id,
                    from: other.clone(),
                    demands: concessions.to_vec(),
                    concessions: terms,
                    expires,
                });
                self.event(
                    from,
                    false,
                    format!("{them} refuses your terms and makes a counter-offer."),
                );
            } else {
                self.event(from, false, format!("{them} rejects your terms."));
            }
        }
    }
    pub(crate) fn answer_settlement(&mut self, content: &Content, offer: u64, accept: bool) {
        let offers = &mut self.th_mut().offers;
        let Some(index) = offers.iter().position(|o| o.id == offer) else {
            return;
        };
        let offer = offers.remove(index);
        let them = name(content, &offer.from);
        let player = self.player.clone();
        if !accept {
            self.set_cooldown(&player, &offer.from, 30);
            self.event(
                &player,
                false,
                format!("You turn down the terms from {them}; the war goes on."),
            );
            return;
        }
        if let Some(war) = self.st().war(offer.war).cloned() {
            let verdict = self.verdict(
                content,
                &war,
                &offer.from,
                &offer.demands,
                &offer.concessions,
            );
            self.settle_war(content, offer.war, &verdict, "Peace treaty");
        }
    }
}
