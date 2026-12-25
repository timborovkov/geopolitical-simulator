//! Weekly engagements, war score and settlements.
use super::views::{bps, name};
use super::*;

/// Long wars freeze along the front even when nobody will sign anything.
const LONGEST_WAR: u32 = 3650;
/// Battles that change this little show that neither army can win.
const DEADLOCK: i32 = 12;

/// What imposing each war goal does to the victor's name.
pub(super) fn goal_infamy(goal: WarGoal) -> i32 {
    match goal {
        WarGoal::Humiliate => 0,
        WarGoal::Reparations => 4,
        WarGoal::Disarm => 6,
        WarGoal::Client => 14,
    }
}

impl World {
    /// Two governments that will not fight on the same side.
    pub(super) fn estranged(&self, a: &CountryId, b: &CountryId) -> bool {
        let state = self.st();
        state.opinion(a, b) <= -25
            && !state.has_pact(a, b, Pact::Alliance)
            && state.nations[a].overlord.as_ref() != Some(b)
            && state.nations[b].overlord.as_ref() != Some(a)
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
            let coming = |leader, foe, defending| {
                self.allied_answers(content, leader, foe, defending)
                    .into_iter()
                    .filter(move |c| {
                        c.answer == CallAnswer::Comes || defending && c.answer == CallAnswer::Asked
                    })
                    .map(|c| c.ally)
            };
            attackers.extend(coming(attacker, defender, false));
            let mut defenders = vec![defender.clone()];
            defenders.extend(coming(defender, attacker, true));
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
        let (front, report) = self.imagined_front(content, &war)?;
        // The attacker plans with what its service believes, not with the truth.
        let strength = |i: usize, all: &[CountryId], leader| {
            let helpers = without(all, leader);
            let power = report.sides[i].power;
            self.judged_strength(attacker, leader, &helpers, power, current.is_some())
        };
        let ours = strength(0, &war.attackers, attacker);
        let theirs = strength(1, &war.defenders, defender);
        let mut notes = vec![];
        if !rules.adjacent(attacker, defender) {
            notes
                .push("No shared border: only what ships and aircraft can carry will count".into());
        }
        if front.terrain.penalty() >= 10 {
            notes.push(format!("{}: hard ground to attack", front.terrain.label()));
        }
        if report.season.is_some() {
            notes.push("The season favours the defender".into());
        }
        notes.push(match ours.believed * 100 / theirs.believed.max(1) {
            200.. => "Overwhelming advantage for the attacker".into(),
            130..200 => "Clear advantage for the attacker".into(),
            80..130 => "Evenly matched; expect a long war".into(),
            _ => "The defender holds the advantage".into(),
        });
        for p in self.likely_protectors(content, attacker, defender) {
            if !war.defenders.contains(&p) && !war.attackers.contains(&p) {
                notes.push(format!(
                    "{} has a known interest in {} and may not stand aside",
                    name(content, &p),
                    name(content, defender)
                ));
            }
        }
        notes.push(format!(
            "The figures for {} are estimates. How sure your service is: {}",
            name(content, defender),
            confidence_word(theirs.confidence)
        ));
        let nuclear: Vec<_> = [attacker, defender]
            .into_iter()
            .filter(|id| self.nuclear_power(content, id))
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
            if id != &self.player {
                // Of others the ministry knows what the service reports.
                if let Some(e) = self
                    .estimate(id, Subject::Readiness)
                    .filter(|e| e.high < 60)
                {
                    notes.push(format!(
                        "{} is thought to be at {} to {}% readiness",
                        name(content, id),
                        e.low,
                        e.high
                    ));
                }
            } else if state.nations[id].readiness < 60 {
                notes.push(format!(
                    "{} is at {}% readiness",
                    name(content, id),
                    state.nations[id].readiness
                ));
            }
        }
        Some(WarForecast {
            attacker: ours,
            defender: theirs,
            attacker_allies: without(&war.attackers, attacker),
            defender_allies: without(&war.defenders, defender),
            notes: notes
                .iter()
                .map(|n| crate::strategy::with_articles(n))
                .collect(),
        })
    }
    /// Percent of the defender's strength the attacker believes it can bring.
    pub(super) fn believed_ratio(f: &WarForecast) -> i32 {
        f.attacker.believed * 100 / f.defender.believed.max(1)
    }
    /// A news line for the player, never interrupting unless the player is involved.
    pub(super) fn world_news(&mut self, involved: &[&CountryId], text: &str) {
        let player = self.player.clone();
        if !involved.contains(&&player) {
            self.event(&player, false, format!("World news: {text}"));
        }
        let mut own = text.to_string();
        if let Some(first) = own.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        for id in involved {
            self.event(id, *id == &player, own.clone());
        }
    }
    pub(super) fn start_war(
        &mut self,
        content: &Content,
        attacker: &CountryId,
        defender: &CountryId,
        goal: WarGoal,
    ) {
        let case = self.war_case(content, attacker, defender, goal);
        let helpers = self.allied_answers(content, attacker, defender, false);
        let allies = self.allied_answers(content, defender, attacker, true);
        let day = self.day;
        let opinion = self.st().opinion(attacker, defender);
        let sanctioned = self.hard_sanctions(attacker, defender);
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
            let blow = 3 + sympathy.max(0) / 6;
            // A sound case is not applauded, but it is understood.
            let blow = blow * (100 - case.weight) / 100;
            self.st_mut().shift_opinion(other, attacker, -blow);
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
        self.offend_friends(content, attacker, defender);
        let place = &defender.0;
        let title = format!("Attack on {}", name(content, defender));
        let severity = self.assault_alarm(content, defender, case.weight);
        self.raise_alarm(content, attacker, place, severity, &title);
        self.tear_up_peace(attacker, defender);
        self.go_to_war_with(attacker, defender, id, &case);
        self.sever(attacker, defender);
        self.st_mut().shift_opinion(attacker, defender, -50);
        self.world_news(
            &[attacker, defender],
            &format!(
                "{} declares war on {}. War goal: {}. {}.",
                name(content, attacker),
                name(content, defender),
                goal.label().to_lowercase(),
                match &case.cited {
                    Some(g) => format!("Stated reason: {}", g.title),
                    None => "No reason is given".into(),
                }
            ),
        );
        self.tire(attacker, 35);
        for (calls, leader, foe, attacking) in [
            (&helpers, attacker, defender, true),
            (&allies, defender, attacker, false),
        ] {
            for call in calls {
                match call.answer {
                    CallAnswer::Comes => self.join_war(content, id, &call.ally, attacking),
                    CallAnswer::Asked => self.call_player(content, id, leader, foe, attacking),
                    _ => {}
                }
            }
            self.settle_calls(content, leader, foe, calls, !attacking);
        }
        self.nation_attacked(content, attacker, defender, &allies);
        self.open_fronts(content, id);
        self.statecraft_war_began(
            content,
            id,
            attacker,
            defender,
            (opinion, sanctioned),
            &case,
        );
    }
    /// Belligerents lose every pact and embassy between them.
    pub(super) fn sever(&mut self, x: &CountryId, y: &CountryId) {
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
        self.sever_ties(x, y);
        let state = self.st_mut();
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
        let wars: Vec<(u64, u32)> = self
            .st()
            .wars
            .iter()
            .map(|w| (w.id, self.day.units() - w.started.units()))
            .collect();
        for (id, age) in wars {
            if self.step_ceasefire(content, id) {
                continue;
            }
            self.step_war_day(content, id);
            if age > 0 && age.is_multiple_of(7) {
                self.settle_exhausted_war(content, id);
            }
        }
    }
    /// Both leaders are at the end of their strength and the front no longer moves.
    fn fought_to_a_standstill(&self, war: &War) -> bool {
        let spent = |id| self.nation(id).exhaustion >= 85;
        let moved: i32 = war.battles.iter().rev().take(24).map(|b| b.change).sum();
        war.battles.len() >= 24
            && moved.abs() <= DEADLOCK
            && spent(&war.attacker)
            && spent(&war.defender)
    }
    fn settle_exhausted_war(&mut self, content: &Content, id: u64) {
        let Some(war) = self.st().war(id).cloned() else {
            return;
        };
        if self.step_ladder(content, id) {
            return;
        }
        // At the brink nobody capitulates: the ladder decides.
        let brink = self.th().rooms.get(&id).is_some_and(|r| r.ladder >= 4);
        if war.score.abs() >= 100 && !brink {
            self.conclude_war(content, id, Some(war.score > 0), "Capitulation");
        } else if self.day.units() - war.started.units() >= LONGEST_WAR
            || self.fought_to_a_standstill(&war)
        {
            self.freeze_war(content, id, "Armistice of exhaustion");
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
        let Some(war) = self.st().war(id) else {
            return;
        };
        let verdict = victory.map_or_else(Verdict::default, |attacker_won| {
            let (winner, loser, goal) = if attacker_won {
                (&war.attacker, &war.defender, war.goal)
            } else {
                (&war.defender, &war.attacker, WarGoal::Humiliate)
            };
            // A victor who can no longer hold a client still wins the argument.
            let goal =
                if goal == WarGoal::Client && self.client_legal(content, winner, loser).is_err() {
                    WarGoal::Humiliate
                } else {
                    goal
                };
            let first = match self.first_term(war, winner) {
                Demand::Goal(_) => Demand::Goal(goal),
                aim => aim,
            };
            let terms = std::iter::once(first)
                .chain(self.reclaimed_ground(content, winner, loser))
                .map(|d| (winner.clone(), loser.clone(), d))
                .collect();
            Verdict {
                winner: Some(winner.clone()),
                terms,
            }
        });
        self.settle_war(content, id, &verdict, manner);
    }
    /// Close a war on the given terms: truces, prestige, transfers and the record.
    pub(super) fn settle_war(
        &mut self,
        content: &Content,
        id: u64,
        verdict: &Verdict,
        manner: &str,
    ) {
        if self.st().war(id).is_none() {
            return;
        }
        // While the war is still on record, so that partners in it are found.
        for (taker, giver, demand) in &verdict.terms {
            if *demand == Demand::LiftSanctions {
                for by in self.sanctioners(taker, giver) {
                    self.lift_sanctions(content, &by, taker);
                }
            }
        }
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
        let theatre = self.th_mut();
        theatre.ceasefires.remove(&id);
        // A signed peace answers what both sides held against each other.
        if verdict.winner.is_some() || !verdict.terms.is_empty() {
            theatre.grounds.retain(|g| {
                !((g.holder == war.attacker && g.against == war.defender)
                    || (g.holder == war.defender && g.against == war.attacker))
            });
        }
        let truce = CampaignDay::new(self.day.units() + TRUCE_DAYS);
        for a in &war.attackers {
            for d in &war.defenders {
                self.st_mut().relation_mut(a, d).truce_until = Some(truce);
            }
        }
        let months = ((self.day.units() - war.started.units()) / 30) as i32;
        self.tire(&war.attacker, (months / 2).min(20));
        self.close_fronts(content, &war);
        let (first, second) = (name(content, &war.attacker), name(content, &war.defender));
        let mut spoken = vec![];
        for (taker, giver, demand) in &verdict.terms {
            spoken.push(self.fulfil(content, taker, giver, demand));
        }
        spoken.retain(|t| !t.is_empty());
        self.divide_the_spoils(content, &war, verdict);
        self.conquest_noticed(content, verdict);
        self.th_mut().causes.remove(&id);
        let terms = spoken.join(" ");
        let outcome = match &verdict.winner {
            Some(winner) => {
                let loser = if winner == &war.attacker {
                    &war.defender
                } else {
                    &war.attacker
                };
                self.nation_mut(winner).gain_prestige(8);
                self.nation_mut(loser).gain_prestige(-10);
                self.hold_grievance(loser, winner, 25, "The last peace".into());
                self.war_comes_home(winner, loser);
                format!(
                    "{manner}: {} defeats {}. {terms}",
                    name(content, winner),
                    name(content, loser)
                )
            }
            None if manner == CATASTROPHE => {
                format!("{manner}: {first} and {second} lie in ruins. Nobody won.")
            }
            None if manner.starts_with("Armistice") => {
                format!(
                    "{manner}: the front between {first} and {second} becomes a border. No peace is signed."
                )
            }
            None if terms.is_empty() => {
                format!("{manner}: white peace between {first} and {second}.")
            }
            None => format!("{manner}: {first} and {second} settle. {terms}"),
        };
        let ended = self.day;
        let state = self.st_mut();
        state.concluded.push(ConcludedWar {
            attacker: war.attacker.clone(),
            defender: war.defender.clone(),
            started: war.started,
            ended,
            outcome: outcome.clone(),
            winner: verdict.winner.clone(),
        });
        if state.concluded.len() > 200 {
            state.concluded.remove(0);
        }
        let involved: Vec<&CountryId> = war.attackers.iter().chain(&war.defenders).collect();
        self.world_news(&involved, &outcome);
    }
    /// The world measures a victor by what it takes, not only by how it began.
    fn conquest_noticed(&mut self, content: &Content, verdict: &Verdict) {
        for (taker, giver, demand) in &verdict.terms {
            let (place, shock) = match demand {
                Demand::Goal(WarGoal::Client) => (giver.0.clone(), 30),
                Demand::Goal(WarGoal::Disarm) => (giver.0.clone(), 12),
                Demand::Cede { state } => (
                    state.clone(),
                    6 + content
                        .strategy
                        .as_ref()
                        .and_then(|s| s.minor(state))
                        .map_or(1, |m| m.weight)
                        * 2,
                ),
                Demand::CedeProvince { province } => (
                    giver.0.clone(),
                    6 + province_profile(province).map_or(0, |p| p.economy) / 9,
                ),
                _ => continue,
            };
            let title = format!(
                "Dictated terms to {}: {}",
                name(content, giver),
                self.demand_name(content, demand)
            );
            self.raise_alarm(content, taker, &place, shock, &title);
        }
    }
    pub(super) fn enforce(
        &mut self,
        content: &Content,
        winner: &CountryId,
        loser: &CountryId,
        goal: WarGoal,
    ) -> String {
        let blow = goal_infamy(goal);
        if blow > 0 {
            let reason = format!("Dictated terms to {}", name(content, loser));
            self.add_infamy(winner, blow, &reason);
        }
        // Every victory brings prestige; a humiliation is about nothing else.
        if goal == WarGoal::Humiliate {
            self.nation_mut(winner).gain_prestige(8);
            self.nation_mut(loser).gain_prestige(-12);
        }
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
                self.follows_patron(winner, loser);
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
                self.write_clause(winner, loser, ClauseKind::Disarmament);
                format!("{them} must disarm until {}.", spelled(until))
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
            self.leaves_patron(&client, &overlord);
            self.add_ground(
                content,
                &overlord,
                &client,
                GroundKind::ClientRebellion,
                None,
                40,
            );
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
