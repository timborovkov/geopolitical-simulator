//! Weekly engagements, war score and settlements.
use super::views::{bps, name};
use super::*;

const BATTLE_KINDS: [&str; 6] = [
    "Battle of",
    "Fighting around",
    "Push through",
    "Siege of",
    "Clash at",
    "Struggle for",
];
const BATTLE_PLACES: [&str; 18] = [
    "the Northern Corridor",
    "the Old Causeway",
    "the Salt Flats",
    "Three Bridges",
    "the River Bend",
    "the Lighthouse Road",
    "the Eastern Ridge",
    "the Quarry Line",
    "the Harbour Approaches",
    "the Rail Junction",
    "the High Pass",
    "the Orchard Villages",
    "the Radar Hill",
    "the Outer Straits",
    "the Dry Lake",
    "the Winter Road",
    "the Airfield Plain",
    "the Southern Shoals",
];
/// Long wars end in a ceasefire even when nobody will sign one.
const LONGEST_WAR: u32 = 1095;

impl World {
    /// Fighting strength one belligerent brings against a set of enemies.
    pub(super) fn war_power(
        &self,
        content: &Content,
        id: &CountryId,
        enemies: &[CountryId],
        home: bool,
        leads: bool,
    ) -> i32 {
        let n = self.nation(id);
        let rules = content.strategy.as_ref().expect("strategy rules");
        let base = if home {
            (n.army * 10 + n.air * 8 + n.navy * 4) * 12 / 10
        } else if enemies.iter().any(|e| rules.adjacent(id, e)) {
            n.army * 10 + n.air * 8 + n.navy * 3
        } else {
            (n.army * 10).min(n.navy * 12) + n.air * 6 + n.navy * 5
        };
        let stance = match (n.stance, home) {
            (Stance::Offensive, _) | (Stance::Defensive, true) => 110,
            (Stance::Defensive, false) => 90,
            (Stance::Balanced, _) => 100,
        };
        let power = i64::from(base)
            * if leads { 10 } else { 6 }
            * i64::from(n.readiness.max(20))
            * i64::from((100 + n.modifier(EffectKind::Combat)).max(50))
            * i64::from(100 - n.exhaustion / 3)
            * stance
            / 10_000_000_000;
        power.max(1) as i32
    }
    fn side_power(&self, content: &Content, war: &War, attackers: bool) -> i32 {
        let (own, enemies, leader) = if attackers {
            (&war.attackers, &war.defenders, &war.attacker)
        } else {
            (&war.defenders, &war.attackers, &war.defender)
        };
        own.iter()
            .map(|id| {
                let leads = id == leader;
                let p = self.war_power(content, id, enemies, !attackers && leads, leads);
                if war.offensives.contains(id) {
                    p * 135 / 100
                } else {
                    p
                }
            })
            .sum()
    }
    /// Governments expected to enter on the defender's side, and the player when bound.
    pub(super) fn defending_allies(
        &self,
        attacker: &CountryId,
        defender: &CountryId,
    ) -> Vec<CountryId> {
        let state = self.st();
        let mut result: Vec<CountryId> = state
            .nations
            .keys()
            .filter(|id| {
                if *id == attacker
                    || *id == defender
                    || state.at_war(id, defender)
                    || state.has_pact(id, attacker, Pact::Alliance)
                    || state.nations[*id].overlord.as_ref() == Some(attacker)
                    || state.nations[attacker].overlord.as_ref() == Some(*id)
                {
                    return false;
                }
                let bound = *id != &self.player && self.statecraft_bound(id, attacker, defender)
                    || state.nations[*id].overlord.as_ref() == Some(defender)
                    || state.nations[defender].overlord.as_ref() == Some(*id);
                bound
                    || state.has_pact(id, defender, Pact::Alliance)
                        && (*id == &self.player || state.opinion(id, defender) >= 20)
            })
            .cloned()
            .collect();
        result.sort();
        result
    }
    fn attacking_clients(&self, attacker: &CountryId, defender: &CountryId) -> Vec<CountryId> {
        let state = self.st();
        state
            .clients(attacker)
            .filter(|c| *c != defender && *c != &self.player)
            .cloned()
            .collect()
    }
    pub fn war_forecast(
        &self,
        content: &Content,
        attacker: &CountryId,
        defender: &CountryId,
    ) -> Option<WarForecast> {
        let state = self.strategy.as_ref()?;
        let rules = content.strategy.as_ref()?;
        if attacker == defender
            || !state.nations.contains_key(attacker)
            || !state.nations.contains_key(defender)
        {
            return None;
        }
        let without = |all: &[CountryId], leader: &CountryId| {
            all.iter()
                .filter(|id| *id != leader)
                .cloned()
                .collect::<Vec<_>>()
        };
        let current = state
            .wars
            .iter()
            .find(|w| &w.attacker == attacker && &w.defender == defender);
        let war = current.cloned().unwrap_or_else(|| {
            let mut attackers = vec![attacker.clone()];
            attackers.extend(self.attacking_clients(attacker, defender));
            let mut defenders = vec![defender.clone()];
            defenders.extend(self.defending_allies(attacker, defender));
            War {
                id: 0,
                attacker: attacker.clone(),
                defender: defender.clone(),
                attackers,
                defenders,
                goal: WarGoal::Humiliate,
                started: self.day,
                score: 0,
                battles: vec![],
                attacker_losses: 0,
                defender_losses: 0,
                offensives: vec![],
            }
        });
        let attacker_power = self.side_power(content, &war, true);
        let defender_power = self.side_power(content, &war, false);
        let mut notes = vec![];
        if !rules.adjacent(attacker, defender) {
            notes
                .push("No shared border: only what ships and aircraft can carry will count".into());
        }
        notes.push(match attacker_power * 100 / defender_power.max(1) {
            200.. => "Overwhelming advantage for the attacker".into(),
            130..200 => "Clear advantage for the attacker".into(),
            80..130 => "Evenly matched; expect a long war".into(),
            _ => "The defender holds the advantage".into(),
        });
        let nuclear: Vec<_> = [attacker, defender]
            .into_iter()
            .filter(|id| rules.nation(id).is_some_and(|n| n.nuclear))
            .map(|id| name(content, id))
            .collect();
        if !nuclear.is_empty() {
            notes.push(format!(
                "{} {} nuclear weapons: pressing beyond 60 forces a standoff",
                nuclear.join(" and "),
                if nuclear.len() == 1 { "has" } else { "have" }
            ));
        }
        for id in [attacker, defender] {
            let n = &state.nations[id];
            if n.readiness < 60 {
                notes.push(format!(
                    "{} is at {}% readiness",
                    name(content, id),
                    n.readiness
                ));
            }
        }
        Some(WarForecast {
            attacker_power,
            defender_power,
            attacker_allies: without(&war.attackers, attacker),
            defender_allies: without(&war.defenders, defender),
            notes,
        })
    }
    /// A news line for the player, never interrupting unless the player is involved.
    pub(super) fn world_news(&mut self, involved: &[&CountryId], text: &str) {
        let player = self.player.clone();
        if !involved.contains(&&player) {
            self.event(&player, false, format!("World news: {text}"));
        }
        for id in involved {
            self.event(id, *id == &player, text.to_string());
        }
    }
    pub(super) fn start_war(
        &mut self,
        content: &Content,
        attacker: &CountryId,
        defender: &CountryId,
        goal: WarGoal,
    ) {
        let allies = self.defending_allies(attacker, defender);
        let clients = self.attacking_clients(attacker, defender);
        let day = self.day;
        let opinion = self.st().opinion(attacker, defender);
        let sanctioned = self.st().has_pact(attacker, defender, Pact::Sanctions);
        // Third parties judge the aggressor by how much they value the victim.
        let others: Vec<_> = self
            .st()
            .nations
            .keys()
            .filter(|id| *id != attacker && *id != defender)
            .cloned()
            .collect();
        for other in &others {
            let sympathy = self.st().opinion(other, defender);
            self.st_mut()
                .shift_opinion(other, attacker, -(3 + sympathy.max(0) / 6));
        }
        let state = self.st_mut();
        let id = state.allocate();
        state.wars.push(War {
            id,
            attacker: attacker.clone(),
            defender: defender.clone(),
            attackers: vec![attacker.clone()],
            defenders: vec![defender.clone()],
            goal,
            started: day,
            score: 0,
            battles: vec![],
            attacker_losses: 0,
            defender_losses: 0,
            offensives: vec![],
        });
        state.tension = (state.tension + 8).clamp(0, 100);
        if opinion > -30 {
            state
                .nations
                .get_mut(attacker)
                .expect("nation")
                .gain_prestige(-6);
        }
        self.sever(attacker, defender);
        self.st_mut().shift_opinion(attacker, defender, -50);
        self.world_news(
            &[attacker, defender],
            &format!(
                "{} declares war on {}. War goal: {}.",
                name(content, attacker),
                name(content, defender),
                goal.label().to_lowercase()
            ),
        );
        for client in clients {
            self.join_war(content, id, &client, true);
        }
        for ally in allies {
            if ally == self.player {
                let state = self.strategy.as_mut().expect("state");
                let proposal = state.allocate();
                state.proposals.push(Proposal {
                    id: proposal,
                    from: defender.clone(),
                    kind: ProposalKind::CallToArms { war: id },
                    expires: CampaignDay::new(day.units() + 30),
                });
                self.event(
                    &ally,
                    true,
                    format!(
                        "{} calls on your alliance: {} has attacked. Answer within 30 days.",
                        name(content, defender),
                        name(content, attacker)
                    ),
                );
            } else {
                self.join_war(content, id, &ally, false);
            }
        }
        self.statecraft_war_began(content, id, attacker, defender, opinion, sanctioned);
    }
    /// Belligerents lose every pact and embassy between them.
    fn sever(&mut self, x: &CountryId, y: &CountryId) {
        let player = self.player.clone();
        let state = self.st_mut();
        let r = state.relation_mut(x, y);
        r.pacts.clear();
        r.sanctioned_by = None;
        for (a, b) in [(x, y), (y, x)] {
            state
                .nations
                .get_mut(a)
                .expect("nation")
                .envoys
                .retain(|e| e.target != b.0);
        }
        if x == &player || y == &player {
            let other = if x == &player { y } else { x };
            state
                .proposals
                .retain(|p| &p.from != other || !matches!(p.kind, ProposalKind::Pact(_)));
        }
    }
    pub(super) fn join_war(
        &mut self,
        content: &Content,
        war: u64,
        id: &CountryId,
        attacking: bool,
    ) {
        let Some(w) = self.st_mut().wars.iter_mut().find(|w| w.id == war) else {
            return;
        };
        if w.side(id).is_some() {
            return;
        }
        let (enemies, friend) = if attacking {
            w.attackers.push(id.clone());
            (w.defenders.clone(), w.attacker.clone())
        } else {
            w.defenders.push(id.clone());
            (w.attackers.clone(), w.defender.clone())
        };
        for enemy in &enemies {
            self.sever(id, enemy);
            self.st_mut().shift_opinion(id, enemy, -30);
        }
        let state = self.st_mut();
        state.tension = (state.tension + 2).clamp(0, 100);
        if friend != *id {
            state.shift_opinion(id, &friend, 10);
        }
        let text = format!(
            "{} enters the war on the side of {}.",
            name(content, id),
            name(content, &friend)
        );
        let player = self.player.clone();
        self.event(id, id == &player, text.clone());
        if id != &player {
            let involved = self
                .st()
                .war(war)
                .is_some_and(|w| w.side(&player).is_some());
            self.event(&player, involved, text);
        }
    }
    /// Fight every engagement due today and settle wars that reach an end.
    pub(super) fn step_wars(&mut self, content: &Content) {
        let due: Vec<u64> = self
            .st()
            .wars
            .iter()
            .filter(|w| {
                let age = self.day.units() - w.started.units();
                age > 0 && age.is_multiple_of(7)
            })
            .map(|w| w.id)
            .collect();
        for id in due {
            self.engage(content, id);
            self.settle_exhausted_war(content, id);
        }
    }
    fn engage(&mut self, content: &Content, id: u64) {
        let Some(war) = self.st().war(id).cloned() else {
            return;
        };
        let attack = i64::from(self.side_power(content, &war, true).max(1));
        let defence = i64::from(self.side_power(content, &war, false).max(1));
        let ratio = (100 * (attack - defence) / (attack + defence)) as i32;
        let luck = self.roll(&format!("battle:{id}"), 71) - 35;
        let (sa, sd) = (
            self.nation(&war.attacker).stance,
            self.nation(&war.defender).stance,
        );
        let pace = |s: Stance| match s {
            Stance::Offensive => 130,
            Stance::Balanced => 100,
            Stance::Defensive => 80,
        };
        let raw = (ratio + luck) * pace(sa) / 100 * pace(sd) / 100;
        let mut change = (raw + raw.signum() * 6) / 13;
        if change == 0 {
            change = if luck >= 0 { 1 } else { -1 };
        }
        let pace = if war.offensives.is_empty() { 6 } else { 8 };
        let change = change.clamp(-pace, pace);
        let mut losses = [0_i64; 2];
        for (side, members, enemy) in [(0, &war.attackers, defence), (1, &war.defenders, attack)] {
            for member in members {
                losses[side] += self.take_losses(&war, member, enemy, attack + defence, id);
                let behind = if side == 0 { change <= -3 } else { change >= 3 };
                let ordered = war.offensives.contains(member);
                let n = self.nation_mut(member);
                n.exhaustion =
                    (n.exhaustion + 1 + i32::from(behind) + if ordered { 2 } else { 0 }).min(100);
            }
        }
        let kind = BATTLE_KINDS[self.roll(&format!("kind:{id}"), 6) as usize];
        let place = BATTLE_PLACES[self.roll(&format!("place:{id}"), 18) as usize];
        let day = self.day;
        let player = self.player.clone();
        let w = self
            .st_mut()
            .wars
            .iter_mut()
            .find(|w| w.id == id)
            .expect("war");
        w.score = (w.score + change).clamp(-100, 100);
        w.attacker_losses += losses[0];
        w.defender_losses += losses[1];
        w.offensives.clear();
        let title = format!("{kind} {place}");
        let own = w
            .side(&player)
            .map(|side| (if side { change } else { -change }, w.score_for(&player)));
        w.battles.push(Battle {
            day,
            change,
            name: title.clone(),
            attacker_losses: losses[0],
            defender_losses: losses[1],
        });
        if w.battles.len() > 60 {
            w.battles.remove(0);
        }
        if let Some((gain, score)) = own {
            self.event(
                &player,
                false,
                format!("{title}: {gain:+}, war score {score:+}."),
            );
        }
    }
    /// Remove strength from one belligerent and return the human cost.
    fn take_losses(&mut self, war: &War, id: &CountryId, enemy: i64, total: i64, key: u64) -> i64 {
        let ordered = war.offensives.contains(id);
        let n = self.nation(id);
        let mut weight: i64 = match n.stance {
            Stance::Offensive => 150,
            Stance::Balanced => 100,
            Stance::Defensive => 70,
        };
        if ordered {
            weight = weight * 3 / 2;
        }
        if !war.leads(id) {
            weight /= 2;
        }
        let mut casualties = 0;
        for (branch, permille) in [(Branch::Army, 18), (Branch::Navy, 6), (Branch::Air, 12)] {
            // Thousandths of a force point, settled whole by an indexed draw.
            let milli = i64::from(self.nation(id).force(branch)) * permille * weight / 100 * enemy
                / total.max(1);
            let draw = i64::from(self.roll(&format!("loss:{key}:{}:{branch:?}", id.0), 1000));
            let points = milli / 1000 + i64::from(draw < milli % 1000);
            let force = self.nation_mut(id).force_mut(branch);
            *force = (*force - points as i32).max(0);
            casualties += milli
                * match branch {
                    Branch::Army => 9,
                    Branch::Navy => 4,
                    Branch::Air => 1,
                }
                / 8;
        }
        casualties
    }
    fn settle_exhausted_war(&mut self, content: &Content, id: u64) {
        let Some(war) = self.st().war(id).cloned() else {
            return;
        };
        let rules = content.strategy.as_ref().expect("strategy rules");
        let nuclear = |c: &CountryId| rules.nation(c).is_some_and(|n| n.nuclear);
        let pressed = if war.score > 60 {
            nuclear(&war.defender)
        } else {
            war.score < -60 && nuclear(&war.attacker)
        };
        if pressed {
            let state = self.st_mut();
            state.tension = (state.tension + 25).clamp(0, 100);
            self.conclude_war(content, id, None, "Nuclear standoff");
        } else if war.score.abs() >= 100 {
            self.conclude_war(content, id, Some(war.score > 0), "Capitulation");
        } else if self.day.units() - war.started.units() >= LONGEST_WAR {
            self.conclude_war(content, id, None, "Ceasefire of exhaustion");
        }
    }
    /// End a war. `victory` is `Some(true)` when the attacking side dictates terms.
    pub(super) fn conclude_war(
        &mut self,
        content: &Content,
        id: u64,
        victory: Option<bool>,
        manner: &str,
    ) {
        let state = self.st_mut();
        let Some(index) = state.wars.iter().position(|w| w.id == id) else {
            return;
        };
        let war = state.wars.remove(index);
        state.proposals.retain(|p| match p.kind {
            ProposalKind::CallToArms { war } | ProposalKind::Peace { war, .. } => war != id,
            ProposalKind::Pact(_) => true,
        });
        state.tension = (state.tension - 5).clamp(0, 100);
        let truce = CampaignDay::new(self.day.units() + TRUCE_DAYS);
        for a in &war.attackers {
            for d in &war.defenders {
                self.st_mut().relation_mut(a, d).truce_until = Some(truce);
            }
        }
        let (outcome, winner) = match victory {
            None => (
                format!(
                    "{manner}: white peace between {} and {}.",
                    name(content, &war.attacker),
                    name(content, &war.defender)
                ),
                None,
            ),
            Some(attacker_won) => {
                let (winner, loser, goal) = if attacker_won {
                    (&war.attacker, &war.defender, war.goal)
                } else {
                    (&war.defender, &war.attacker, WarGoal::Humiliate)
                };
                let terms = self.enforce(content, winner, loser, goal);
                (
                    format!(
                        "{manner}: {} defeats {}. {terms}",
                        name(content, winner),
                        name(content, loser)
                    ),
                    Some(winner.clone()),
                )
            }
        };
        let ended = self.day;
        let state = self.st_mut();
        state.concluded.push(ConcludedWar {
            attacker: war.attacker.clone(),
            defender: war.defender.clone(),
            started: war.started,
            ended,
            outcome: outcome.clone(),
            winner,
        });
        if state.concluded.len() > 200 {
            state.concluded.remove(0);
        }
        let involved: Vec<&CountryId> = war.attackers.iter().chain(&war.defenders).collect();
        self.world_news(&involved, &outcome);
    }
    fn enforce(
        &mut self,
        content: &Content,
        winner: &CountryId,
        loser: &CountryId,
        goal: WarGoal,
    ) -> String {
        let (gain, loss) = if goal == WarGoal::Humiliate {
            (16, 22)
        } else {
            (8, 10)
        };
        self.nation_mut(winner).gain_prestige(gain);
        self.nation_mut(loser).gain_prestige(-loss);
        let them = name(content, loser);
        match goal {
            WarGoal::Client if self.client_legal(content, winner, loser).is_ok() => {
                let day = self.day;
                let state = self.st_mut();
                for n in state.nations.values_mut() {
                    if n.overlord.as_ref() == Some(loser) {
                        n.overlord = None;
                        n.overlord_since = None;
                    }
                }
                let n = state.nations.get_mut(loser).expect("nation");
                n.overlord = Some(winner.clone());
                n.overlord_since = Some(day);
                for r in &mut state.relations {
                    if &r.a == loser || &r.b == loser {
                        r.pacts.retain(|p| *p != Pact::Alliance);
                    }
                }
                format!("{them} becomes a client state.")
            }
            WarGoal::Humiliate | WarGoal::Client => {
                format!("{them} is publicly humiliated.")
            }
            WarGoal::Reparations => {
                let paid = self.strategy_spend(
                    loser,
                    Account::External,
                    bps(content, loser, 300),
                    "War reparations paid",
                    false,
                );
                let received = self.strategy_receive(winner, paid, "War reparations received");
                if received == 0 {
                    format!("{them} has nothing left to pay.")
                } else {
                    format!("{them} pays {} in reparations.", money_text(received))
                }
            }
            WarGoal::Disarm => {
                let until = CampaignDay::new(self.day.units() + 1825);
                let n = self.nation_mut(loser);
                for branch in Branch::ALL {
                    let f = n.force_mut(*branch);
                    *f -= *f * 40 / 100;
                }
                n.recruits.clear();
                n.disarmed_until = Some(until);
                format!("{them} must disarm until {}.", date(until))
            }
        }
    }
    /// Release clients whose overlord can no longer hold them.
    pub(super) fn review_clients(&mut self, content: &Content) {
        let freed: Vec<(CountryId, CountryId)> = self
            .st()
            .nations
            .iter()
            .filter_map(|(id, n)| {
                let overlord = n.overlord.as_ref()?;
                let strong = n.total_force() * 100 > self.nation(overlord).total_force() * 60;
                let distracted = self.st().wars_of(overlord).count() >= 2;
                (strong || distracted).then(|| (id.clone(), overlord.clone()))
            })
            .collect();
        for (client, overlord) in freed {
            let truce = CampaignDay::new(self.day.units() + TRUCE_DAYS);
            let n = self.nation_mut(&client);
            n.overlord = None;
            n.overlord_since = None;
            n.gain_prestige(10);
            self.st_mut().relation_mut(&client, &overlord).truce_until = Some(truce);
            self.world_news(
                &[&client, &overlord],
                &format!(
                    "{} throws off the tutelage of {}.",
                    name(content, &client),
                    name(content, &overlord)
                ),
            );
        }
    }
}
