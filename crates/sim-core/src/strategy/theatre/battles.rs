//! What happens on a front: battles, losses, the weekly review, blockades.
use super::*;

impl World {
    /// Ongoing war in which this country's ports are blockaded, and how tightly.
    pub fn blockaded(&self, id: &CountryId) -> Option<(u64, i32)> {
        let state = self.strategy.as_ref()?;
        state
            .wars_of(id)
            .filter_map(|w| self.blockaded_in(w, id))
            .max_by_key(|(_, control)| *control)
    }
    pub(super) fn blockaded_in(&self, war: &War, id: &CountryId) -> Option<(u64, i32)> {
        let room = self.th().rooms.get(&war.id)?;
        let enemy = usize::from(war.side(id)?);
        let control = if enemy == 0 {
            room.sea_control
        } else {
            -room.sea_control
        };
        (room.blockade[enemy] && control > 0).then_some((war.id, control))
    }

    /// Everything a war does in one day: battles, supplies, and the weekly review.
    pub(crate) fn step_war_day(&mut self, content: &Content, id: u64) {
        self.open_fronts(content, id);
        let Some(war) = self.st().war(id).cloned() else {
            return;
        };
        let age = self.day.units().saturating_sub(war.started.units());
        if age == 0 {
            return;
        }
        let due: Vec<u64> = self
            .th()
            .fronts_of(id)
            .enumerate()
            .filter(|(i, _)| age % 7 == BATTLE_DAYS[*i % MAX_FRONTS])
            .map(|(_, f)| f.id)
            .collect();
        for front in due {
            self.fight(content, id, front);
        }
        if age.is_multiple_of(7) {
            self.review_war_week(id);
        }
    }
    pub(super) fn fight(&mut self, content: &Content, war_id: u64, front_id: u64) {
        let Some(war) = self.st().war(war_id).cloned() else {
            return;
        };
        let Some(front) = self.th().front(front_id).cloned() else {
            return;
        };
        let report = self.report_on(content, &war, &front, false);
        let orders = [0, 1].map(|i| report.sides[i].order.expect("order"));
        let luck = self.roll(&format!("battle:{front_id}"), 2 * LUCK + 1) - LUCK
            + self.season(war_id, front_id);
        let ratio = edge(report.sides[0].power, report.sides[1].power);
        let gain = movement(ratio + luck, orders);
        // In the forest columns follow a few tracks: a third of the ground for the same
        // battle.
        let slow = front.terrain == Terrain::Jungle && front.kind == FrontKind::Land;
        let gain = if slow {
            gain.signum() * ((gain.abs() + self.roll(&format!("track:{front_id}"), 3)) / 3)
        } else {
            gain
        };
        let score = if front.primary {
            gain
        } else {
            (gain + gain.signum()) / 2
        };
        let mut losses = [0_i64; 2];
        let total = i64::from(report.sides[0].power + report.sides[1].power).max(1);
        for side in [0, 1] {
            let enemy = i64::from(report.sides[1 - side].power);
            for member in Self::members(&war, side).0 {
                losses[side] += self.bear_losses(&war, &front, member, orders[side], enemy, total);
            }
        }
        let kind = BATTLE_KINDS[self.roll(&format!("kind:{front_id}"), 6) as usize];
        let known = if front.kind == FrontKind::Landing {
            18
        } else {
            14
        };
        let place = BATTLE_PLACES[self.roll(&format!("place:{front_id}"), known) as usize];
        let title = format!("{kind} {place}");
        let mut reasons = report.reasons();
        reasons.truncate(4);
        if luck.abs() >= 18 {
            reasons.push(("Fortune of war".into(), luck / 2));
        }
        let day = self.day;
        let player = self.player.clone();
        let f = self
            .th_mut()
            .fronts
            .iter_mut()
            .find(|f| f.id == front_id)
            .expect("front");
        f.progress = (f.progress + gain * 2).clamp(-100, 100);
        f.actions.push(Engagement {
            day,
            name: title.clone(),
            change: gain,
            odds: report.odds,
            losses,
            reasons,
        });
        if f.actions.len() > 8 {
            f.actions.remove(0);
        }
        if front.kind == FrontKind::Proxy
            && let Some(m) = self.st_mut().minors.get_mut(&front.place)
        {
            m.stability = (m.stability - 1).max(5);
        }
        if let Some(room) = self.th_mut().rooms.get_mut(&war_id) {
            room.week += score;
        }
        let w = self
            .st_mut()
            .wars
            .iter_mut()
            .find(|w| w.id == war_id)
            .expect("war");
        w.score = (w.score + score).clamp(-100, 100);
        w.attacker_losses += losses[0];
        w.defender_losses += losses[1];
        let own = w
            .side(&player)
            .map(|side| (if side { score } else { -score }, w.score_for(&player)));
        w.battles.push(Battle {
            day,
            change: score,
            name: title.clone(),
            attacker_losses: losses[0],
            defender_losses: losses[1],
        });
        if w.battles.len() > 60 {
            w.battles.remove(0);
        }
        if let Some((gain, total)) = own {
            self.event(
                &player,
                false,
                format!("{}: {title}, {gain:+}. War score {total:+}.", front.name),
            );
        }
    }
    /// Good and bad half-years on a front: who commands there, what the rains and the
    /// roads do. Different in every campaign.
    fn season(&self, war: u64, front: u64) -> i32 {
        let key = format!(
            "{}:season:{war}:{front}:{}",
            self.seed,
            self.day.units() / 180
        );
        ((crate::stable_hash(key.as_bytes()) >> 33) % 31) as i32 - 15
    }
    /// Remove strength from one belligerent and return the human cost.
    pub(super) fn bear_losses(
        &mut self,
        war: &War,
        front: &Front,
        id: &CountryId,
        order: FrontOrder,
        enemy: i64,
        total: i64,
    ) -> i64 {
        let pressing = order.pressing();
        let m = self.muster(id, front, pressing, false);
        if m.points.iter().all(|p| *p == 0) {
            return 0;
        }
        let command = self.command_of(id);
        let posted = || {
            command
                .formations
                .iter()
                .filter(|f| f.post == Some(front.id))
        };
        let style = |s| posted().any(|f| f.commander.style == s);
        let mut weight = order.losses() * i64::from(100 + command.taught(2)) / 100;
        if style(CommanderTrait::Bold) && pressing {
            weight = weight * 115 / 100;
        }
        if style(CommanderTrait::Careful) {
            weight = weight * 80 / 100;
        }
        if !war.leads(id) {
            weight /= 2;
        }
        let mut casualties = 0;
        for (slot, (branch, permille)) in [(Branch::Army, 18), (Branch::Navy, 6), (Branch::Air, 12)]
            .into_iter()
            .enumerate()
        {
            // Thousandths of a force point, settled whole by an indexed draw.
            let milli = i64::from(m.points[slot]) * permille * weight / 100 * enemy / total;
            let draw =
                i64::from(self.roll(&format!("loss:{}:{}:{branch:?}", front.id, id.0), 1000));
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
        // About one in four casualties dies.
        if let Some(book) = self.st_mut().population.countries.get_mut(&id.0) {
            book.fallen += casualties / 4;
        }
        let leads = war.leads(id);
        let luck = self.roll(&format!("learn:{}:{}", front.id, id.0), 100);
        let command = self.command_mut(id);
        let used =
            (order.stores() * if leads { 100 } else { 50 } * (100 + command.taught(3))) / 10_000;
        command.equipment = (command.equipment - used).max(0);
        command.fuel = (command.fuel - used).max(0);
        for f in command
            .formations
            .iter_mut()
            .filter(|f| f.post == Some(front.id))
        {
            f.organisation = (f.organisation - order.wear()).max(5);
            // Officers learn by fighting, and slower the more they know.
            if luck < 60 - f.commander.experience / 2 {
                f.commander.experience = (f.commander.experience + 1).min(100);
            }
        }
        casualties
    }
    /// Plans, the sea, exhaustion and standing orders, once a week.
    pub(super) fn review_war_week(&mut self, id: u64) {
        let Some(war) = self.st().war(id).cloned() else {
            return;
        };
        let balance = self.naval_balance(&war);
        let mut hardest = [FrontOrder::FallBack; 2];
        let mut plans: Vec<(u64, [i32; 2])> = vec![];
        for front in self.th().fronts_of(id) {
            let next = [0, 1].map(|side| {
                let order = self.front_order(&war, front, side);
                if front.primary {
                    hardest[side] = order;
                }
                let command = self.command_of(&front.sides[side]);
                let planner = command.formations.iter().any(|f| {
                    f.post == Some(front.id) && f.commander.style == CommanderTrait::Planner
                });
                let pace = match order {
                    FrontOrder::FallBack => 1,
                    FrontOrder::Hold => 4,
                    FrontOrder::Probe => 2,
                    FrontOrder::Push => -5,
                    FrontOrder::AllOut => -12,
                };
                let pace = if pace > 0 {
                    pace * if planner { 2 } else { 1 } * (100 + command.taught(4)) / 100
                } else {
                    pace
                };
                (front.planning[side] + pace).clamp(0, PLANNING_CAP)
            });
            plans.push((front.id, next));
        }
        for (front, planning) in plans {
            let fronts = &mut self.th_mut().fronts;
            if let Some(f) = fronts.iter_mut().find(|f| f.id == front) {
                f.planning = planning;
            }
        }
        let room = self.th_mut().rooms.entry(id).or_default();
        let week = std::mem::take(&mut room.week);
        room.sea_control += (balance - room.sea_control).clamp(-15, 15);
        let control = room.sea_control;
        let mut lifted = None;
        for (side, own) in [(0, control), (1, -control)] {
            if room.blockade[side] && own < BLOCKADE_CONTROL / 2 {
                room.blockade[side] = false;
                lifted = Some(side);
            }
        }
        let blockade = room.blockade;
        for side in [0, 1] {
            let behind = if side == 0 { week <= -3 } else { week >= 3 };
            for member in Self::members(&war, side).0 {
                let strain = self.weekly_strain(&war, side, member, behind);
                let n = self.nation_mut(member);
                let cost = strain
                    + i32::from(blockade[1 - side] && n.exhaustion < 60)
                    + match hardest[side] {
                        FrontOrder::AllOut => 2,
                        _ => 0,
                    };
                n.exhaustion = (n.exhaustion + cost).clamp(0, 100);
            }
        }
        if let Some(w) = self.st_mut().wars.iter_mut().find(|w| w.id == id) {
            w.offensives.clear();
        }
        if let Some(side) = lifted {
            let leader = Self::members(&war, side).1.clone();
            let own = leader == self.player;
            self.event(
                &leader,
                own,
                "The blockade is broken: enemy ships are back at sea.",
            );
        }
        self.blockade_accounts();
    }
    /// Income lost behind a blockade, as one named modifier per country.
    pub(crate) fn blockade_accounts(&mut self) {
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in ids {
            let cost = self
                .blockaded(&id)
                .map_or(0, |(_, control)| -(20 + control));
            self.nation_mut(&id)
                .set_modifier("Naval blockade", EffectKind::Income, cost);
        }
    }
    /// Close every front of a war that has ended and pay out proxy theatres.
    pub(crate) fn close_fronts(&mut self, content: &Content, war: &War) {
        let ended: Vec<Front> = self.th().fronts_of(war.id).cloned().collect();
        for f in ended.iter().filter(|f| f.kind == FrontKind::Proxy) {
            if f.progress.abs() < 30 {
                continue;
            }
            let winner = &f.sides[usize::from(f.progress < 0)];
            if let Some(m) = self.st_mut().minors.get_mut(&f.place) {
                m.gain(winner, 25);
            }
            let place = target_name(content, &f.place);
            self.event(
                &winner.clone(),
                false,
                format!("Your side prevails in {place}: +25 share there."),
            );
        }
        let theatre = self.th_mut();
        theatre.fronts.retain(|f| f.war != war.id);
        theatre.rooms.remove(&war.id);
        theatre.offers.retain(|o| o.war != war.id);
        self.post_formations();
        self.blockade_accounts();
    }
}
/// Largest swing of fortune in one battle.
pub(super) const LUCK: i32 = 35;
/// Advantage of the first power over the second, −100 to 100.
pub(crate) fn edge(a: i32, d: i32) -> i32 {
    let (a, d) = (i64::from(a.max(1)), i64::from(d.max(1)));
    (100 * (a - d) / (a + d)) as i32
}
/// Ground gained by the attackers, given the margin and both sides' orders.
pub(super) fn movement(net: i32, orders: [FrontOrder; 2]) -> i32 {
    let winner = orders[usize::from(net < 0)];
    let loser = orders[usize::from(net >= 0)];
    let yields = match loser {
        FrontOrder::FallBack => 125,
        FrontOrder::Hold => 90,
        FrontOrder::AllOut => 115,
        _ => 100,
    };
    let raw = net * winner.reach() / 100 * yields / 100;
    let mut gain = (raw + raw.signum() * 6) / 13;
    // An army told to fall back does so whether or not it was beaten.
    if orders[0] == FrontOrder::FallBack {
        gain = gain.min(-2);
    }
    if orders[1] == FrontOrder::FallBack {
        gain = gain.max(2);
    }
    if orders[0] == FrontOrder::FallBack && orders[1] == FrontOrder::FallBack {
        gain = 0;
    }
    let pace = if orders.contains(&FrontOrder::AllOut) {
        8
    } else {
        6
    };
    gain.clamp(-pace, pace)
}
