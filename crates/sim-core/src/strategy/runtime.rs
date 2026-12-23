//! Daily and monthly strategic processing.
use super::views::{bps, gdp, name, target_name};
use super::*;

impl World {
    /// Lasting mood added to the monthly household approval target.
    pub(crate) fn strategy_mood(&self, id: &CountryId) -> i32 {
        self.strategy
            .as_ref()
            .and_then(|s| s.nations.get(id))
            .map_or(0, |n| {
                n.modifier(EffectKind::PublicMood).clamp(-30, 30)
                    - n.exhaustion / 3
                    - n.expectations
            })
    }
    /// Runs once per day after every country has settled and before validation.
    pub(crate) fn step_strategy(&mut self, content: &Content) -> Result<(), String> {
        if self.strategy.is_none() {
            return Ok(());
        }
        let day = self.day.units();
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in &ids {
            self.step_nation(content, id);
        }
        self.finish_interventions(content);
        self.step_wars(content);
        self.politics_daily(content, &ids);
        self.industry_daily(content, &ids);
        self.statecraft_daily(content, &ids);
        self.theatre_daily(content, &ids);
        self.trade_daily(content);
        self.finance_daily(content, &ids);
        self.expire_offers(content);
        self.dated_events(content, &ids);
        if day % 15 == 7 {
            self.recurring_event(content);
        }
        if day.is_multiple_of(30) {
            self.settle_strategy_month(content, &ids);
            self.politics_monthly(content, &ids);
            self.industry_monthly(content, &ids);
            self.statecraft_monthly(content, &ids);
            self.theatre_monthly(content, &ids);
            self.trade_monthly(content);
            self.finance_monthly(content, &ids);
        }
        if day % 30 == 12 {
            for id in &ids {
                if id != &self.player {
                    self.ai_strategy_turn(content, id);
                    self.politics_ai(content, id);
                    self.industry_ai(content, id);
                    self.theatre_ai(content, id);
                    self.trade_ai(content, id);
                    self.finance_ai(content, id);
                }
            }
            self.regional_crisis(content, &ids);
        }
        if self.st().score_history.is_empty() || day.is_multiple_of(90) {
            let scores = self
                .power_ranking(content)
                .into_iter()
                .map(|s| (s.country.clone(), s.total()))
                .collect();
            let day = self.day;
            self.st_mut()
                .score_history
                .push(ScoreRecord { day, scores });
        }
        self.review_ambition(content);
        if day.is_multiple_of(30) {
            self.review_achievements(content);
        }
        Ok(())
    }
    fn step_nation(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let gain = self.influence_total(content, id);
        let readiness = self.readiness_target(content, id, self.nation(id).mobilisation);
        let n = self.nation_mut(id);
        n.gain_influence(gain);
        n.modifiers.retain(|m| m.until.is_none_or(|d| d > day));
        if n.disarmed_until.is_some_and(|d| d <= day) {
            n.disarmed_until = None;
        }
        if day.units().is_multiple_of(7) {
            // Alertness is built faster than it fades.
            n.readiness += (readiness - n.readiness).clamp(-1, 4);
        }
        let ready: Vec<Recruit> = n
            .recruits
            .iter()
            .filter(|r| r.ready <= day)
            .cloned()
            .collect();
        n.recruits.retain(|r| r.ready > day);
        for r in &ready {
            let force = n.force_mut(r.branch);
            *force = (*force + r.points).min(999);
        }
        let done = n.agenda.take_if(|a| a.ready <= day);
        for r in ready {
            self.event(
                id,
                false,
                format!("{} +{}: training complete.", r.branch.label(), r.points),
            );
        }
        if let Some(done) = done {
            self.complete_agenda(content, id, &done.id);
        }
    }
    fn complete_agenda(&mut self, content: &Content, id: &CountryId, agenda: &str) {
        let Some(d) = content.strategy.as_ref().and_then(|s| s.agenda(agenda)) else {
            return;
        };
        self.apply_effects(content, id, &d.effects, &d.name);
        self.nation_mut(id).completed.push(agenda.into());
        let summary = d
            .effects
            .iter()
            .map(|e| effect_text(content, id, e))
            .collect::<Vec<_>>()
            .join(", ");
        let important = id == &self.player;
        self.event(
            id,
            important,
            format!("Agenda complete: {} ({summary}).", d.name),
        );
        self.review_spheres(content);
    }
    fn finish_interventions(&mut self, content: &Content) {
        let day = self.day;
        let ready: Vec<Intervention> = self
            .st()
            .interventions
            .iter()
            .filter(|i| i.ready <= day)
            .cloned()
            .collect();
        if ready.is_empty() {
            return;
        }
        self.st_mut().interventions.retain(|i| i.ready > day);
        for i in ready {
            let success =
                self.roll(&format!("intervene:{}:{}", i.actor.0, i.target), 100) < i.chance;
            let place = target_name(content, &i.target);
            let others: Vec<_> = self
                .countries
                .keys()
                .filter(|c| **c != i.actor)
                .cloned()
                .collect();
            let player = self.player.clone();
            let own = i.actor == player;
            for c in &others {
                self.st_mut()
                    .shift_opinion(&i.actor, c, if success { -5 } else { -3 });
            }
            if success {
                let state = self.st_mut();
                let minor = state.minors.get_mut(&i.target).expect("regional state");
                let previous = minor.sphere.clone();
                let own_share = minor.influence.get(&i.actor).copied().unwrap_or(0);
                minor.gain(&i.actor, (70 - own_share).max(0));
                minor.sphere = Some(i.actor.clone());
                minor.stability = (minor.stability - 20).max(0);
                if let Some(owner) = previous.filter(|p| p != &i.actor) {
                    state.shift_opinion(&i.actor, &owner, -25);
                    self.event(
                        &owner,
                        owner == player,
                        format!(
                            "{} forces {place} out of your sphere.",
                            name(content, &i.actor)
                        ),
                    );
                }
                self.shift_tension(4);
                self.event(
                    &i.actor,
                    own,
                    format!("The intervention succeeds: {place} joins your sphere."),
                );
            } else {
                let n = self.nation_mut(&i.actor);
                n.gain_prestige(-10);
                n.army -= n.army * 5 / 100;
                n.exhaustion = (n.exhaustion + 8).min(100);
                self.shift_tension(2);
                self.event(
                    &i.actor,
                    own,
                    format!("The intervention in {place} collapses: −10 prestige."),
                );
            }
            if !own {
                let actor = name(content, &i.actor);
                self.event(
                    &player,
                    false,
                    if success {
                        format!("World news: {place} falls into the orbit of {actor}.")
                    } else {
                        format!("World news: {actor} withdraws from {place} in disarray.")
                    },
                );
            }
        }
    }
    fn expire_offers(&mut self, content: &Content) {
        let day = self.day;
        let decisions: Vec<u64> = self
            .st()
            .decisions
            .iter()
            .filter(|d| d.expires <= day)
            .map(|d| d.id)
            .collect();
        for id in decisions {
            self.resolve_decision(content, id, 0, true);
        }
        let proposals: Vec<u64> = self
            .st()
            .proposals
            .iter()
            .filter(|p| p.expires <= day)
            .map(|p| p.id)
            .collect();
        for id in proposals {
            self.answer_proposal(content, id, false, true);
        }
    }
    fn open_decision(&mut self, event: &StrategyEvent) {
        let day = self.day;
        let state = self.st_mut();
        let id = state.allocate();
        state.decisions.push(PendingDecision {
            id,
            event: event.id.clone(),
            day,
            expires: CampaignDay::new(day.units() + DECISION_DAYS),
        });
        state.event_history.insert(event.id.clone(), day);
        let player = self.player.clone();
        self.event(&player, true, format!("Decision needed: {}.", event.title));
    }
    fn dated_events(&mut self, content: &Content, ids: &[CountryId]) {
        let rules = content.strategy.as_ref().expect("strategy rules");
        let today = self.day.units();
        for event in rules.events.iter().filter(|e| e.trigger.day == Some(today)) {
            self.open_decision(event);
            for id in ids {
                if id == &self.player {
                    continue;
                }
                let choice = self.roll(
                    &format!("event:{}:{}", event.id, id.0),
                    event.options.len() as i32,
                ) as usize;
                let option = &event.options[choice];
                // World tension follows the player's answer, not fourteen echoes of it.
                let effects: Vec<Effect> = option
                    .effects
                    .iter()
                    .filter(|e| e.kind != EffectKind::Tension)
                    .cloned()
                    .collect();
                self.apply_effects(content, id, &effects, &event.title);
                self.event(id, false, format!("{}: \"{}\".", event.title, option.label));
            }
        }
    }
    fn recurring_event(&mut self, content: &Content) {
        let rules = content.strategy.as_ref().expect("strategy rules");
        let state = self.st();
        let today = self.day.units();
        let last = state.event_history.values().map(|d| d.units()).max();
        if state.decisions.len() >= 2
            || today < 30
            || last.is_some_and(|d| today - d < 45)
            || self.roll("event:chance", 100) >= 45
        {
            return;
        }
        let c = &self.countries[&self.player];
        let eligible: Vec<&StrategyEvent> = rules
            .events
            .iter()
            .filter(|e| {
                let t = &e.trigger;
                t.every.is_some_and(|every| {
                    state
                        .event_history
                        .get(&e.id)
                        .is_none_or(|d| today - d.units() >= every)
                }) && t.max_approval.is_none_or(|v| c.approval <= v)
                    && t.min_approval.is_none_or(|v| c.approval >= v)
                    && t.max_energy.is_none_or(|v| c.energy_capacity <= v)
                    && t.min_tension.is_none_or(|v| state.tension >= v)
                    && !state.decisions.iter().any(|d| d.event == e.id)
            })
            .collect();
        if eligible.is_empty() {
            return;
        }
        let pick = self.roll("event:pick", eligible.len() as i32) as usize;
        self.open_decision(eligible[pick]);
    }
    /// Monthly cash, opinion, sphere and recovery settlement.
    fn settle_strategy_month(&mut self, content: &Content, ids: &[CountryId]) {
        let day = self.day;
        for id in ids {
            self.settle_strategy_cash(content, id);
            // Good government becomes the new normal: two thirds of what lifts approval
            // above an ordinary cabinet is taken for granted within a couple of years.
            let approval = self.countries[id].approval;
            let n = self.nation_mut(id);
            // What lasting national programmes earn is credited in full, up to a point.
            let earned = n.modifier(EffectKind::PublicMood).clamp(0, 8);
            let settled = ((approval + n.expectations - earned - 52) * 2 / 3).clamp(0, 45);
            // A government this popular is taken for granted sooner.
            let pace = if approval > 70 { 2 } else { 1 };
            n.expectations += (settled - n.expectations).clamp(-1, pace);
        }
        // Envoys, treaties and memory pull each relationship towards its own level.
        let rules = content.strategy.as_ref().expect("strategy rules");
        let mut posted: Vec<(CountryId, CountryId, i32)> = vec![];
        for id in ids {
            let gain = self.envoy_opinion(id);
            for e in &self.nation(id).envoys {
                let target = CountryId(e.target.clone());
                if self.st().nations.contains_key(&target) {
                    posted.push((id.clone(), target, gain));
                }
            }
        }
        // Conduct moves where a relationship settles; see `opinion_parts`.
        let conduct = self.conduct_levels();
        let disputes = self.flashpoint_tension();
        let state = self.st_mut();
        for (r, conduct) in state.relations.iter_mut().zip(conduct) {
            let natural = rules
                .relations
                .binary_search_by(|p| (&p.a, &p.b).cmp(&(&r.a, &r.b)))
                .map_or(0, |i| rules.relations[i].opinion)
                + r.pacts
                    .iter()
                    .map(|p| match p {
                        Pact::Alliance => 15,
                        Pact::Trade => 10,
                        Pact::Nonaggression => 5,
                        Pact::Sanctions => -10,
                    })
                    .sum::<i32>()
                + conduct;
            let courted = posted
                .iter()
                .any(|(x, y, _)| (x == &r.a && y == &r.b) || (x == &r.b && y == &r.a));
            if !courted || r.opinion < natural {
                let gap = natural - r.opinion;
                // Grudges between open rivals fade slowly.
                let pace = if gap > 0 && r.opinion <= -30 {
                    0
                } else {
                    gap.abs() / 40
                };
                r.opinion += gap.signum() * (1 + pace);
            }
            r.opinion = r.opinion.clamp(-100, 100);
            if r.truce_until.is_some_and(|d| d <= day) {
                r.truce_until = None;
            }
            if r.cooldown_until.is_some_and(|d| d <= day) {
                r.cooldown_until = None;
            }
        }
        for (x, y, gain) in &posted {
            // Goodwill is easy to win and hard to perfect.
            let gain = if state.opinion(x, y) >= 60 {
                (gain / 2).max(1)
            } else {
                *gain
            };
            state.shift_opinion(x, y, gain);
        }
        // The world is as calm as its worst quarrels allow.
        let quarrels = state.relations.iter().filter(|r| r.opinion <= -40).count() as i32;
        // A handful of feuds is ordinary; beyond that the world grows used to them.
        let feuds = quarrels.min(6) + (quarrels - 6).max(0) / 3 + disputes;
        let calm = (8 + feuds + 8 * state.wars.len() as i32).min(60) - state.tension;
        state.tension += calm.signum() * (1 + calm.abs() / 8);
        let codes: Vec<String> = state.minors.keys().cloned().collect();
        let next: Vec<Minor> = codes
            .iter()
            .filter_map(|code| self.stepped_minor(content, code))
            .collect();
        for (code, minor) in codes.iter().zip(next) {
            self.st_mut().minors.insert(code.clone(), minor);
        }
        self.sphere_friction();
        self.regional_upheaval(content);
        self.review_spheres(content);
        self.review_clients(content);
        for profile in &rules.nations {
            let fighting = self.st().wars_of(&profile.country).next().is_some();
            // Reputation settles around history, reach and tutelage.
            let settled = (profile.prestige
                + self.nation(&profile.country).completed.len() as i32 / 2
                + self.sphere_weight(content, &profile.country) / 4
                + 8 * self.st().clients(&profile.country).count() as i32)
                .min(95);
            let n = self.nation_mut(&profile.country);
            let gap = settled - n.prestige;
            n.prestige += gap.signum() * (1 + gap.abs() / 10);
            if !fighting {
                n.exhaustion = (n.exhaustion - 2).max(0);
                // Reconstitution up to 80% of the opening establishment is routine work.
                if n.disarmed_until.is_none() {
                    for (branch, opening) in [
                        (Branch::Army, profile.army),
                        (Branch::Navy, profile.navy),
                        (Branch::Air, profile.air),
                    ] {
                        let force = n.force_mut(branch);
                        if *force * 100 < opening * 80 {
                            *force += 1;
                        }
                    }
                }
            }
        }
    }
    fn settle_strategy_cash(&mut self, content: &Content, id: &CountryId) {
        let (_, parts) = self.strategy_income(content, id);
        let month = |total: i64| total * 30 / 365;
        let income = month(parts.iter().map(|(_, v)| (*v).max(0)).sum());
        let cost = month(parts.iter().map(|(_, v)| (-*v).max(0)).sum());
        let idle = month(self.idle_cash_spending(content, id));
        let military = month(
            parts
                .iter()
                .filter(|(label, _)| label == "Force upkeep" || label == "Mobilisation")
                .map(|(_, v)| (-*v).max(0))
                .sum(),
        )
        .min(cost);
        if income > 0 {
            self.strategy_receive(
                id,
                income,
                "Strategic income: spheres, trade and programmes",
            );
        }
        let mut paid = 0;
        if military > 0 {
            paid += self.strategy_spend(id, Account::Firms, military, MONTHLY_COSTS[0], false);
        }
        let idle = idle.min(cost - military);
        if idle > 0 {
            paid += self.strategy_spend(id, Account::External, idle, MONTHLY_COSTS[1], false);
        }
        if cost > military + idle {
            paid += self.strategy_spend(
                id,
                Account::External,
                cost - military - idle,
                MONTHLY_COSTS[2],
                false,
            );
        }
        if paid < cost && military > 0 {
            let n = self.nation_mut(id);
            n.readiness = (n.readiness - 5).max(0);
            if id == &self.player {
                self.event(
                    id,
                    false,
                    format!(
                        "The armed forces went short by {}: −5 readiness.",
                        money_text(cost - paid)
                    ),
                );
            }
        }
    }
    /// Governments fall in fragile states and their patrons start again from less.
    fn regional_upheaval(&mut self, content: &Content) {
        if self.roll("upheaval", 100) >= 30 {
            return;
        }
        let fragile: Vec<(i32, String)> = self
            .st()
            .minors
            .iter()
            .filter(|(code, m)| m.sphere.is_some() && self.holder_of(code).is_none())
            .map(|(code, m)| ((95 - m.stability).max(1), code.clone()))
            .collect();
        let mut draw = self.roll("upheaval:where", fragile.iter().map(|f| f.0).sum());
        let Some((_, code)) = fragile.into_iter().find(|(weight, _)| {
            draw -= weight;
            draw < 0
        }) else {
            return;
        };
        let place = target_name(content, &code);
        let minor = self.st_mut().minors.get_mut(&code).expect("regional state");
        let patron = minor.sphere.clone().expect("patron");
        // A solid state changes ministers; a hollow one changes sides.
        let loss = (50 - minor.stability / 2).clamp(12, 35);
        if let Some(share) = minor.influence.get_mut(&patron) {
            *share = (*share - loss).max(1);
        }
        minor.stability = (minor.stability - 5).max(10);
        let text = format!(
            "A new government in {place} turns on its patron: −{loss} share for {}.",
            name(content, &patron)
        );
        let own = patron == self.player;
        self.event(&patron, own, text.clone());
        if !own {
            let player = self.player.clone();
            self.event(&player, false, format!("World news: {text}"));
        }
    }
    /// The two leading contenders for a state sour their own relations while both court it.
    fn sphere_friction(&mut self) {
        let mut pairs = std::collections::BTreeSet::new();
        let state = self.st();
        for (code, m) in &state.minors {
            let mut rivals: Vec<(i32, &CountryId)> = m
                .influence
                .iter()
                .filter(|(id, v)| {
                    **v >= 20 && state.nations[*id].envoys.iter().any(|e| &e.target == code)
                })
                .map(|(id, v)| (-v, id))
                .collect();
            rivals.sort();
            if let [(_, x), (_, y), ..] = rivals.as_slice()
                && !state.has_pact(x, y, Pact::Alliance)
                && state.opinion(x, y) > -40
            {
                pairs.insert(((*x).min(*y).clone(), (*x).max(*y).clone()));
            }
        }
        for (x, y) in pairs {
            self.st_mut().shift_opinion(&x, &y, -2);
        }
    }
    /// Award and withdraw spheres after any change in alignment.
    pub(super) fn review_spheres(&mut self, content: &Content) {
        let mut changes = vec![];
        for (code, m) in &mut self.st_mut().minors {
            let mut shares: Vec<_> = m.influence.iter().map(|(c, v)| (*v, c)).collect();
            shares.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
            let second = shares.get(1).map_or(0, |s| s.0);
            let next = match shares.first() {
                Some((top, id)) if *top >= SPHERE_THRESHOLD && top - second >= 15 => {
                    Some((*id).clone())
                }
                _ => m
                    .sphere
                    .clone()
                    .filter(|s| m.influence.get(s).is_some_and(|v| *v >= SPHERE_LOSS)),
            };
            if next != m.sphere {
                changes.push((code.clone(), m.sphere.clone(), next.clone()));
                m.sphere = next;
            }
        }
        let player = self.player.clone();
        for (code, old, new) in changes {
            let place = target_name(content, &code);
            if let Some(old) = &old {
                self.st_mut()
                    .nations
                    .get_mut(old)
                    .expect("nation")
                    .gain_prestige(-1);
                self.event(
                    old,
                    old == &player,
                    match &new {
                        Some(new) => {
                            format!("{place} leaves your sphere for {}.", name(content, new))
                        }
                        None => format!("{place} drifts out of your sphere."),
                    },
                );
                if let Some(new) = &new {
                    self.st_mut().shift_opinion(old, new, -10);
                }
            }
            if let Some(new) = &new {
                self.st_mut()
                    .nations
                    .get_mut(new)
                    .expect("nation")
                    .gain_prestige(1);
                self.event(
                    new,
                    new == &player,
                    format!("{place} enters your sphere of influence."),
                );
                if new != &player && old.as_ref() != Some(&player) {
                    self.event(
                        &player,
                        false,
                        format!(
                            "World news: {place} enters the sphere of {}.",
                            name(content, new)
                        ),
                    );
                }
            }
        }
    }
    /// Now and then two governments simply collide. Assertive ones collide more.
    fn regional_crisis(&mut self, content: &Content, ids: &[CountryId]) {
        if self.day.units() < 60 || self.roll("crisis", 100) >= 30 {
            return;
        }
        let rules = content.strategy.as_ref().expect("strategy rules");
        let mut pairs: Vec<(i32, &CountryId, &CountryId)> = vec![];
        for (i, x) in ids.iter().enumerate() {
            for y in &ids[i + 1..] {
                let state = self.st();
                if state.has_pact(x, y, Pact::Alliance)
                    || state.at_war(x, y)
                    || state.opinion(x, y) > 40
                    || state.nations[x].overlord.as_ref() == Some(y)
                    || state.nations[y].overlord.as_ref() == Some(x)
                {
                    continue;
                }
                let heat = |c: &CountryId| rules.nation(c).map_or(0, |n| n.assertiveness);
                let weight = heat(x)
                    + heat(y)
                    + (20 - state.opinion(x, y)).max(0)
                    + 2 * self.quarrel(content, x, y)
                    + if rules.adjacent(x, y) { 30 } else { 0 }
                    + if rules.neighbourhood(x, y) { 70 } else { 0 };
                pairs.push((weight, x, y));
            }
        }
        let total: i32 = pairs.iter().map(|p| p.0).sum();
        if total <= 0 {
            return;
        }
        let mut draw = self.roll("crisis:pair", total);
        let Some((_, x, y)) = pairs.iter().find(|(w, _, _)| {
            draw -= w;
            draw < 0
        }) else {
            return;
        };
        let cause = [
            "a seized freighter",
            "an expelled ambassador",
            "a disputed fishing zone",
            "a leaked telephone call",
            "a downed drone",
            "an arrested engineer",
        ][self.roll("crisis:cause", 6) as usize];
        self.st_mut().shift_opinion(x, y, -25);
        self.remember(x, y, &format!("Quarrel over {cause}"), -12);
        self.shift_tension(3);
        self.world_news(
            &[x, y],
            &format!(
                "Incident over {cause}: relations between {} and {} plunge.",
                name(content, x),
                name(content, y)
            ),
        );
    }
    fn review_ambition(&mut self, content: &Content) {
        if self.st().ambition_won.is_some() {
            return;
        }
        let ambition = self.st().ambition;
        // Cheap necessary conditions avoid ranking every power every day.
        let met = self.ambition_goals(content, ambition).iter().all(|g| g.met);
        let day = self.day;
        let state = self.st_mut();
        state.ambition_days = if met {
            state.ambition_days + 1
        } else {
            state.ambition_days.saturating_sub(1)
        };
        if state.ambition_days >= AMBITION_DAYS {
            state.ambition_won = Some(day);
            let player = self.player.clone();
            self.nation_mut(&player).gain_prestige(20);
            self.event(
                &player,
                true,
                format!(
                    "Ambition fulfilled: {}. History will be kind; you may keep playing.",
                    ambition.label()
                ),
            );
        }
    }
    fn review_achievements(&mut self, content: &Content) {
        let id = self.player.clone();
        let missing: Vec<_> = achievement_catalogue()
            .iter()
            .filter(|a| !self.st().achievements.contains_key(a.id))
            .collect();
        for a in missing {
            if self.achieved(content, &id, a.id) {
                let day = self.day;
                self.st_mut().achievements.insert(a.id.into(), day);
                self.event(&id, true, format!("Achievement: {}. {}", a.name, a.text));
            }
        }
    }
    fn achieved(&self, content: &Content, id: &CountryId, achievement: &str) -> bool {
        let state = self.st();
        let n = &state.nations[id];
        let c = &self.countries[id];
        let days = self.day.units();
        let won = || {
            state
                .concluded
                .iter()
                .filter(|w| w.winner.as_ref() == Some(id))
        };
        let national = || {
            content
                .strategy
                .iter()
                .flat_map(|s| &s.agendas)
                .filter(|a| a.country.as_ref() == Some(id))
        };
        match achievement {
            "frequent_flyer" => {
                n.envoys.len() as i32 >= self.envoy_slots(content, id) && !n.envoys.is_empty()
            }
            "good_neighbour" => content.strategy.as_ref().is_some_and(|rules| {
                state.sphere_members(id).any(|code| {
                    rules
                        .minor(code)
                        .is_some_and(|m| m.leanings.get(id).is_none_or(|v| *v < SPHERE_THRESHOLD))
                })
            }),
            "sun_never_sets" => self.sphere_weight(content, id) >= 40,
            "duty_free" => state.partners(id, Pact::Trade).len() >= 8,
            "group_photo" => state.partners(id, Pact::Alliance).len() >= 5,
            "to_do_list" => n.completed.len() >= 5,
            "inbox_zero" => n.completed.len() >= 20,
            "main_character" => {
                national().next().is_some() && national().all(|a| n.completed.contains(&a.id))
            }
            "terms_and_conditions" => won().next().is_some(),
            "home_before_christmas" => {
                won().any(|w| &w.attacker == id && w.ended.units() - w.started.units() < 200)
            }
            "not_today" => won().any(|w| &w.defender == id),
            "some_assembly" => state.clients(id).next().is_some(),
            "boring" => {
                let start = content.start_day().map_or(0, CampaignDay::units);
                days >= start + 1825
                    && state.wars_of(id).next().is_none()
                    && !state
                        .concluded
                        .iter()
                        .any(|w| &w.attacker == id || &w.defender == id)
            }
            "suspiciously_popular" => c.approval >= 85,
            "household_name" => n.prestige >= 95,
            "dragons_hoard" => c.available_cash().0 >= gdp(content, id) / 10,
            "nobodys_debtor" => c.debt.0 * 20 < gdp(content, id) && c.arrears.0 == 0,
            "punching_up" => {
                let rank = 1 + self
                    .power_ranking(content)
                    .iter()
                    .position(|s| &s.country == id)
                    .unwrap_or(99);
                rank + 3 <= self.opening_rank(content, id)
            }
            "two_minutes" => state.tension >= 70,
            "mission_accomplished" => state.ambition_won.is_some(),
            _ => false,
        }
    }
    pub(super) fn cash_reserve(&self, content: &Content, id: &CountryId, floor_bps: i32) -> i64 {
        self.countries[id].available_cash().0 - bps(content, id, floor_bps)
    }
    pub(crate) fn validate_strategy(&self, content: &Content) -> Result<(), String> {
        let (state, rules) = match (&self.strategy, &content.strategy) {
            (None, None) => return Ok(()),
            (Some(state), Some(rules)) => (state, rules),
            _ => return Err("Grand-strategy state differs from its rules".into()),
        };
        self.politics_validate(content)?;
        self.industry_validate(content)?;
        self.statecraft_validate(content)?;
        self.theatre_validate(content)?;
        self.trade_validate()?;
        self.finance_validate(content)?;
        let fail = |what: &str| Err(format!("Invalid grand-strategy state: {what}"));
        let day = self.day.units();
        let percent = |v: i32| (0..=100).contains(&v);
        let known = |id: &CountryId| state.nations.contains_key(id);
        let soon = |d: CampaignDay, span: u32| d.units() > day && d.units() <= day + span;
        if !percent(state.tension)
            || state.nations.len() != rules.nations.len()
            || rules.nations.iter().any(|n| !known(&n.country))
            || state.next_id == 0
            || state.ambition_won.is_some_and(|d| d.units() > day)
        {
            return fail("overview");
        }
        for (id, n) in &state.nations {
            if !(0..=INFLUENCE_CAP).contains(&n.influence)
                || !percent(n.prestige)
                || !percent(n.readiness)
                || !percent(n.exhaustion)
                || !(0..=45).contains(&n.expectations)
                || [n.army, n.navy, n.air]
                    .iter()
                    .any(|v| !(0..=999).contains(v))
                || !(0..=1500).contains(&n.baseline_force)
                || n.recruits.len() > MAX_RECRUITS
                || n.recruits
                    .iter()
                    .any(|r| !(1..=RECRUIT_POINTS).contains(&r.points) || !soon(r.ready, 400))
                || n.agenda.as_ref().is_some_and(|a| {
                    rules.agenda(&a.id).is_none()
                        || !soon(a.ready, 400)
                        || n.completed.contains(&a.id)
                })
                || n.completed.iter().any(|a| rules.agenda(a).is_none())
                || n.modifiers
                    .iter()
                    .any(|m| !m.kind.lasting() || m.until.is_some_and(|d| !soon(d, 3650)))
                || n.envoys.len() > 32
                || n.envoys.iter().any(|e| {
                    e.target == id.0
                        || !known(&CountryId(e.target.clone()))
                            && !state.minors.contains_key(&e.target)
                })
                || n.overlord.as_ref().is_some_and(|o| o == id || !known(o))
                || n.overlord.is_some() != n.overlord_since.is_some()
                || n.capacity_changes
                    .iter()
                    .any(|c| c.day.units() > day || c.before > self.next_command)
            {
                return fail(&format!("nation {}", id.0));
            }
        }
        let mut previous: Option<(&CountryId, &CountryId)> = None;
        for r in &state.relations {
            if r.a >= r.b
                || !known(&r.a)
                || !known(&r.b)
                || !(-100..=100).contains(&r.opinion)
                || previous.is_some_and(|p| p >= (&r.a, &r.b))
                || r.pacts.contains(&Pact::Sanctions) != r.sanctioned_by.is_some()
                || r.sanctioned_by
                    .as_ref()
                    .is_some_and(|s| s != &r.a && s != &r.b)
                || r.truce_until.is_some_and(|d| d.units() > day + TRUCE_DAYS)
            {
                return fail("relations");
            }
            previous = Some((&r.a, &r.b));
        }
        if state.minors.len() != rules.minors.len()
            || rules.minors.iter().any(|m| {
                state.minors.get(&m.code).is_none_or(|s| {
                    !percent(s.stability)
                        || s.influence.values().any(|v| !(1..=100).contains(v))
                        || s.influence.values().sum::<i32>() > 100
                        || s.influence.keys().any(|c| !known(c))
                        || s.sphere.as_ref().is_some_and(|c| !known(c))
                })
            })
        {
            return fail("regional states");
        }
        if state.wars.iter().any(|w| {
            w.id >= state.next_id
                || w.started.units() > day
                || w.score.abs() > 100
                || !w.attackers.contains(&w.attacker)
                || !w.defenders.contains(&w.defender)
                || w.attackers.iter().any(|a| w.defenders.contains(a))
                || w.attackers.iter().chain(&w.defenders).any(|c| !known(c))
        }) || state.interventions.iter().any(|i| {
            !known(&i.actor) || !state.minors.contains_key(&i.target) || !soon(i.ready, 120)
        }) {
            return fail("conflicts");
        }
        if state.decisions.iter().any(|d| {
            d.id >= state.next_id
                || rules.event(&d.event).is_none()
                || !soon(d.expires, DECISION_DAYS)
        }) || state.proposals.iter().any(|p| {
            p.id >= state.next_id
                || !known(&p.from)
                || p.from == self.player
                || !soon(p.expires, PROPOSAL_DAYS)
        }) || state
            .event_history
            .iter()
            .any(|(e, d)| rules.event(e).is_none() || d.units() > day)
            || state
                .achievements
                .iter()
                .any(|(a, d)| d.units() > day || !achievement_catalogue().iter().any(|x| x.id == a))
        {
            return fail("events, offers or achievements");
        }
        Ok(())
    }
}
