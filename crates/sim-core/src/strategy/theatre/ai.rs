//! War, peace and occupation decisions of governments the player does not control.
use super::*;

/// Pretext a government wants before it starts a war of its own.
fn scruples(content: &Content, id: &CountryId, w: &World) -> i32 {
    let free = w
        .governing_regime(content, id)
        .is_ok_and(|r| r.competitive());
    let base = if free { 45 } else { 32 };
    base + w.command_of(id).weariness / 2
}
/// Days of quiet after a first war between two governments, and again for each one since.
const WAR_MEMORY: u32 = 1825;
/// Days during which nobody opens another war against a state after its last one, for each
/// war it went through in the two decades before, up to three.
const RUINS: u32 = 1095;
const RUINS_WINDOW: u32 = 7300;
/// Of so many moments in which a government could go to war with a power, it means one.
const WAR_RESOLVE: i32 = 2;

impl World {
    pub(super) fn order(&mut self, content: &Content, id: &CountryId, order: TheatreOrder) -> bool {
        self.ai_order(content, id, StrategyAction::Theatre(order))
    }
    /// Monthly military housekeeping after the ordinary strategic turn.
    pub(super) fn ai_theatre_turn(&mut self, content: &Content, id: &CountryId) {
        let fighting = self.st().wars_of(id).next().is_some();
        let campaigning = self.th().campaigns.iter().any(|c| &c.actor == id);
        self.ai_supplies(content, id, fighting || campaigning);
        self.ai_clauses(content, id);
        self.ai_occupations(content, id);
        if campaigning {
            self.ai_campaign(content, id);
        }
        if fighting {
            return;
        }
        self.ai_doctrine(content, id);
        self.ai_strike(content, id);
        if !campaigning && self.ai_chance(id, "exercise", 12) {
            self.order(content, id, TheatreOrder::Exercise);
        }
        self.ai_invade(content, id);
    }
    fn ai_supplies(&mut self, content: &Content, id: &CountryId, busy: bool) {
        let command = self.command_of(id);
        let low = command.equipment.min(command.fuel);
        let solvent = self.cash_reserve(content, id, 80) > 0;
        let want = match (busy, low) {
            (true, ..45) if solvent => Production::Total,
            (true, _) if solvent => Production::Priority,
            (true, _) => Production::Standard,
            (false, ..60) if solvent => Production::Priority,
            (false, 95..) => Production::Civilian,
            (false, 60..) if command.production == Production::Civilian => return,
            (false, _) => Production::Standard,
        };
        if self.command_of(id).production != want {
            self.order(content, id, TheatreOrder::SetProduction { level: want });
        }
    }
    fn ai_doctrine(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).influence < 12_000 || !self.ai_chance(id, "doctrine", 7) {
            return;
        }
        let will = self.assertiveness(content, id);
        let path = self.command_of(id).doctrine.unwrap_or(match will {
            ..20 => Doctrine::Depth,
            20..35 => Doctrine::Manoeuvre,
            _ => Doctrine::Firepower,
        });
        self.order(content, id, TheatreOrder::StudyDoctrine { path });
    }
    fn ai_occupations(&mut self, content: &Content, id: &CountryId) {
        let held: Vec<(String, Holding)> = self
            .th()
            .held_by(id)
            .map(|(c, h)| (c.clone(), h.clone()))
            .collect();
        for (code, h) in held {
            let months = (self.day.units() - h.since.units()) / 30;
            if h.annexed {
                continue;
            }
            let free = self
                .governing_regime(content, id)
                .is_ok_and(|r| r.competitive());
            let hopeless = h.resistance >= 65 && months >= 18;
            if hopeless && self.ai_chance(id, &format!("leave:{code}"), 25) {
                self.order(content, id, TheatreOrder::Release { state: code });
                continue;
            }
            if h.integration >= 100 && self.nation(id).influence >= 14_000 {
                self.order(content, id, TheatreOrder::Annex { state: code });
                continue;
            }
            // Elected governments leave a friendly cabinet behind; others stay longer.
            if months >= if free { 7 } else { 14 }
                && !h.integrating
                && self.order(
                    content,
                    id,
                    TheatreOrder::MakeProtectorate {
                        state: code.clone(),
                    },
                )
            {
                continue;
            }
            if !free && h.recognised && !h.integrating {
                self.order(
                    content,
                    id,
                    TheatreOrder::Integrate {
                        state: code.clone(),
                        on: true,
                    },
                );
            }
            let level = match h.resistance {
                45.. => Garrison::Heavy,
                18..45 => Garrison::Standard,
                _ => Garrison::Light,
            };
            if level != h.garrison && (level > h.garrison || h.resistance < 14) {
                self.order(
                    content,
                    id,
                    TheatreOrder::SetGarrison { state: code, level },
                );
            }
        }
    }
    fn ai_campaign(&mut self, content: &Content, id: &CountryId) {
        let Some(c) = self.th().campaigns.iter().find(|c| &c.actor == id).cloned() else {
            return;
        };
        let weeks = (self.day.units() - c.started.units()) / 7;
        if c.progress <= -15 || weeks >= 40 && c.progress < 50 {
            self.order(content, id, TheatreOrder::Withdraw { campaign: c.id });
            return;
        }
        let pace = match c.last {
            ..2 if c.progress > 0 => CampaignPace::Storm,
            8.. => CampaignPace::Cautious,
            _ => CampaignPace::Steady,
        };
        if pace != c.pace {
            self.order(
                content,
                id,
                TheatreOrder::SetCampaignPace {
                    campaign: c.id,
                    pace,
                },
            );
        }
    }
    /// Now and then an assertive power settles a regional quarrel by force.
    fn ai_invade(&mut self, content: &Content, id: &CountryId) {
        let n = self.nation(id);
        let will = self.assertiveness(content, id);
        if self.th().campaigns.len() >= 2
            || self.th().held_by(id).count() >= 2
            || n.influence < 7000
            || n.exhaustion > 8
            || self.command_of(id).weariness > 12
            || will < 20
            || self.cash_reserve(content, id, 100) <= 0
            || self.day.units() < content.start_day().map_or(0, CampaignDay::units) + 300
        {
            return;
        }
        // A finished case is acted on; otherwise the thought occurs rarely.
        let prepared: Vec<String> = self
            .th()
            .cases
            .iter()
            .filter(|c| {
                &c.actor == id
                    && c.ready <= self.day
                    && self.st().minors.contains_key(&c.target)
                    && !self.is_dual(&c.target)
            })
            .map(|c| c.target.clone())
            .collect();
        for target in prepared {
            if self.promising(content, id, &target) && self.ai_chance(id, "march", 50) {
                self.order(content, id, TheatreOrder::Invade { target });
                return;
            }
        }
        if self.roll(&format!("ai:{}:prey", id.0), 1000) >= will * 3 / 4 {
            return;
        }
        let global = Self::projection(self.nation(id)) >= 80;
        let rules = content.strategy.as_ref().expect("strategy rules");
        let mut best: Option<(i32, String)> = None;
        for (code, m) in &self.st().minors {
            if self.is_dual(code) {
                continue;
            }
            let near = by_land(id, code);
            // Far from home, armies only go where the country already has a stake.
            let stake = m.influence.get(id).is_some_and(|v| *v >= 20)
                || rules
                    .minor(code)
                    .is_some_and(|d| d.leanings.get(id).is_some_and(|v| *v >= 20));
            if !near && !(global && stake)
                || m.stability >= 60
                || m.sphere.as_ref() == Some(id)
                || self.warned_off(id, code)
                || self.guarantor_of(code).any(|g| {
                    &g.guarantor != id
                        && self.nation(&g.guarantor).total_force() * 10
                            >= self.nation(id).total_force() * 6
                })
                || m.sphere.as_ref() == Some(&self.player) && self.player_is_new(content)
            {
                continue;
            }
            let pretext = self.pretext_total(content, id, code);
            if pretext < 15 || !self.promising(content, id, code) {
                continue;
            }
            let score = pretext * 2
                + if near { 30 } else { 0 }
                + self.roll(&format!("ai:{}:prey:{code}", id.0), 50);
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, code.clone()));
            }
        }
        if let Some((_, target)) = best {
            self.order(content, id, TheatreOrder::BuildCase { target });
        }
    }
    pub(super) fn player_is_new(&self, content: &Content) -> bool {
        self.day.units() < content.start_day().map_or(0, CampaignDay::units) + self.ai_grace()
    }
    fn ai_grace(&self) -> u32 {
        match self.st().difficulty {
            Difficulty::Relaxed => 1080,
            Difficulty::Standard => 540,
            Difficulty::Ruthless => 270,
        }
    }
    fn promising(&self, content: &Content, id: &CountryId, code: &str) -> bool {
        self.occupied_refusal(content, code).is_ok()
            && self.org_guardian(code, id).is_none()
            && self
                .campaign_forecast(content, id, code)
                .is_some_and(|f| f.odds >= 80 && f.weeks.is_some_and(|w| w <= 26))
    }

    /// Two governments that fought each other leave it at that for years, and for longer
    /// after every further war: a generation has to pass before the same quarrel is
    /// worth the same dead again.
    pub(in super::super) fn still_remembers_war(&self, a: &CountryId, b: &CountryId) -> bool {
        let wars = self.st().concluded.iter().filter(|w| {
            &w.attacker == a && &w.defender == b || &w.attacker == b && &w.defender == a
        });
        let (count, last) = wars.fold((0, 0), |(n, last), w| (n + 1, w.ended.units().max(last)));
        count > 0 && self.day.units() < last + WAR_MEMORY * (1 + count.min(3))
    }
    /// A state that has just been through a war is left alone for years, and for longer
    /// when it was not the first: there is little left to win, and no assembly or
    /// neighbour accepts one more government queuing up to attack the same country.
    pub(in super::super) fn in_ruins(&self, target: &CountryId) -> bool {
        let today = self.day.units();
        let wars = (self.st().concluded.iter())
            .filter(|w| &w.attacker == target || &w.defender == target)
            .filter(|w| today - w.ended.units() < RUINS_WINDOW);
        let (count, last) = wars.fold((0, 0), |(n, last), w| (n + 1, w.ended.units().max(last)));
        count > 0 && today < last + RUINS * count.min(3)
    }
    /// Whether an attack on `target` risks a nuclear power that has promised to defend it.
    /// The promise counts even while the protector is busy, tired or far away: nobody
    /// stakes a country on the hope that it will be broken.
    pub(in super::super) fn nuclear_shield(
        &self,
        content: &Content,
        attacker: &CountryId,
        target: &CountryId,
    ) -> bool {
        self.countries.keys().any(|p| {
            p != attacker
                && p != target
                && self.nuclear_power(content, p)
                && (self.promised_defence(p, target)
                    || self.nation(target).overlord.as_ref() == Some(p))
        })
    }
    /// Everything short of war: a crisis, an armed message, sanctions or trouble at home.
    fn ai_press(&mut self, content: &Content, id: &CountryId, target: &CountryId) -> bool {
        let nuclear = self.nuclear_power(content, target);
        let first = self.roll(&format!("ai:{}:means", id.0), 4);
        (0..4).any(|i| match (first + i) % 4 {
            0 => self.ai_confront(content, id, Some(target)),
            1 if !nuclear => self.ai_strike_at(content, id, target),
            2 => self.ai_sanction(content, id, target),
            3 => {
                let target = target.clone();
                self.ai_order(content, id, StrategyAction::Destabilise { target })
            }
            _ => false,
        })
    }
    pub(in super::super) fn ai_declare_war(&mut self, content: &Content, id: &CountryId) -> bool {
        let state = self.st();
        let n = self.nation(id);
        if state.new_wars() >= 3
            || n.influence < 6000
            || n.exhaustion > 10
            || self.th().campaigns.iter().any(|c| &c.actor == id)
            || self.cash_reserve(content, id, 100) <= 0
        {
            return false;
        }
        let will = self.assertiveness(content, id);
        let today = self.day.units();
        let recent = |who: &CountryId, days: u32| {
            state.concluded.iter().any(|w| {
                (&w.attacker == who || &w.defender == who) && today - w.ended.units() < days
            })
        };
        // A government that keeps going to war needs longer to find the will for the next.
        let started = state
            .concluded
            .iter()
            .filter(|w| &w.attacker == id && today - w.started.units() < 3650)
            .count() as u32;
        if recent(id, 540 + 240 * started.min(4)) {
            return false;
        }
        // Middling powers fight where their interests are; only a few reach across oceans.
        let global = Self::projection(n) >= 80;
        // World tension makes gambles look reasonable; recent wars make them unthinkable.
        let permille =
            will * 5 + state.tension + 2 * self.hot_dispute(id) - self.command_of(id).weariness * 3;
        let mood = self.roll(&format!("ai:{}:war", id.0), 1000);
        if mood >= permille {
            return false;
        }
        // Powers have learned what open war between them costs: most plans end in pressure.
        let resolved = mood * WAR_RESOLVE < permille;
        let needed = scruples(content, id, self);
        let rules = content.strategy.as_ref().expect("strategy rules");
        let nuclear = |c: &CountryId| self.nuclear_power(content, c);
        let mut best: Option<(i32, i32, CountryId)> = None;
        let mut pressed: Option<(i32, CountryId)> = None;
        for c in self.countries.keys() {
            if c == id
                || state.opinion(id, c) > -30
                || c == &self.player && self.player_is_new(content)
                || state.wars_of(c).next().is_some()
                || self.in_ruins(c)
                || self.still_remembers_war(id, c)
                || self.war_legal(content, id, c).is_err()
            {
                continue;
            }
            let near = rules.adjacent(id, c) || rules.neighbourhood(id, c);
            // Half a world away takes real hatred and a crushing advantage.
            if !near && (!global || state.opinion(id, c) > -50) {
                continue;
            }
            // Nor does anyone cross a sea over a dispute that is not theirs.
            if !rules.adjacent(id, c) && !self.worth_an_expedition(content, id, c) {
                continue;
            }
            // Dislike alone starts no wars; there has to be something to fight about.
            let quarrel = self.quarrel(content, id, c);
            if quarrel < if near { 8 } else { 17 } {
                continue;
            }
            // Where war is out of the question the quarrel still goes on by other means.
            let out = nuclear(c) || self.nuclear_shield(content, id, c);
            if !resolved || out || self.too_well_guarded(content, id, c) {
                let heat = quarrel - state.opinion(id, c)
                    + self.roll(&format!("ai:{}:press:{}", id.0, c.0), 40);
                if pressed.as_ref().is_none_or(|b| heat > b.0) {
                    pressed = Some((heat, c.clone()));
                }
                continue;
            }
            let pretext = self.pretext_total(content, id, &c.0);
            if pretext + CASE_VALUE < needed {
                continue;
            }
            let Some(f) = self.war_forecast(content, id, c) else {
                continue;
            };
            // Readiness doubles for both sides once mobilised, so the ratio is what matters.
            let ratio = Self::believed_ratio(&f);
            if ratio < if near { 115 - will / 2 } else { 170 }
                || f.defender_allies.iter().any(nuclear)
            {
                continue;
            }
            let score = ratio.min(300) / 4 - state.opinion(id, c)
                + quarrel
                + self.war_case(content, id, c, WarGoal::Humiliate).weight
                + if near { 60 } else { 0 }
                + self.roll(&format!("ai:{}:prey:{}", id.0, c.0), 60);
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, pretext, c.clone()));
            }
        }
        let Some((_, pretext, target)) = best else {
            return pressed.is_some_and(|(_, c)| self.ai_press(content, id, &c));
        };
        if pretext < needed {
            // Not enough of a reason yet: make one, in public, where everyone can see it.
            return self.order(content, id, TheatreOrder::BuildCase { target: target.0 });
        }
        // A cabinet asks for what its reasons support; the greedy sometimes for more.
        let wish = WarGoal::ALL[self.roll(&format!("ai:{}:goal", id.0), 4) as usize];
        let possible = wish != WarGoal::Client || self.client_legal(content, id, &target).is_ok();
        let covered = self.war_case(content, id, &target, wish).covers;
        let greedy = self.ai_chance(id, "greed", 20 + will);
        let goal = if possible && (covered || greedy) {
            wish
        } else {
            WarGoal::Humiliate
        };
        // Most cabinets present a demand first; only the reckless strike without warning.
        let reckless = self.assertiveness(content, id) >= 45 && self.ai_chance(id, "strike", 30);
        if !reckless && self.ai_confront(content, id, Some(&target)) {
            self.harden_claim(id);
            return true;
        }
        // While the world digests another crisis most wait for their turn; some do not.
        if !reckless
            && self.crisis_legal(content, id, &target).is_ok()
            && !self.ai_chance(id, "impatient", 50)
        {
            return false;
        }
        // Hatred is not a reason one can print. Many cabinets look for a better one first.
        let case = self.war_case(content, id, &target, goal);
        if case.weight < THIN_CASE && self.ai_chance(id, "scruple", 50 - will / 2) {
            return self.order(content, id, TheatreOrder::BuildCase { target: target.0 });
        }
        self.ai_order(content, id, StrategyAction::DeclareWar { target, goal })
    }
    pub(in super::super) fn ai_wage_war(&mut self, content: &Content, id: &CountryId) {
        let level = Mobilisation::Mobilised;
        if self.nation(id).mobilisation != level && self.cash_reserve(content, id, 60) > 0 {
            self.ai_order(content, id, StrategyAction::Mobilise { level });
        }
        let led: Vec<u64> = self
            .st()
            .wars_of(id)
            .filter(|w| w.leads(id))
            .map(|w| w.id)
            .collect();
        self.ai_separate_peace(content, id);
        for war in led {
            if self.ai_negotiate(content, id, war) || self.ceasefire(war).is_some() {
                continue;
            }
            let Some(w) = self.st().war(war).cloned() else {
                continue;
            };
            let score = w.score_for(id);
            let deterred = self
                .th()
                .rooms
                .get(&war)
                .is_some_and(|r| r.ladder >= 2 && score > 0);
            let stance = if score < -20 || deterred {
                Stance::Defensive
            } else if score > 15 && &w.attacker == id && self.nation(id).exhaustion < 30 {
                Stance::Offensive
            } else {
                Stance::Balanced
            };
            if self.nation(id).stance != stance {
                self.ai_order(content, id, StrategyAction::SetStance { stance });
            }
            self.ai_fronts(content, id, &w, deterred);
            let side = usize::from(&w.attacker != id);
            let control = self.th().rooms.get(&war).map_or(0, |r| {
                if side == 0 {
                    r.sea_control
                } else {
                    -r.sea_control
                }
            });
            if control >= BLOCKADE_CONTROL + 5 && self.nation(id).influence >= 4000 {
                self.order(content, id, TheatreOrder::Blockade { war, impose: true });
            }
            if !deterred
                && self.nation(id).influence >= 4000
                && score.abs() < 80
                && self.ai_chance(id, "offensive", 40)
            {
                self.ai_order(content, id, StrategyAction::LaunchOffensive { war });
            }
        }
    }
    /// Press where the odds are good, hold where they are not.
    fn ai_fronts(&mut self, content: &Content, id: &CountryId, war: &War, deterred: bool) {
        let side = usize::from(!war.side(id).unwrap_or(true));
        let fronts: Vec<Front> = self
            .th()
            .fronts_of(war.id)
            .filter(|f| &f.sides[side] == id)
            .cloned()
            .collect();
        let command = self.command_of(id);
        let empty = command.equipment.min(command.fuel) < 25;
        for f in fronts {
            self.ai_axis(content, id, &f, side);
            let Some(report) = self.front_report(content, f.id) else {
                continue;
            };
            let odds = report.odds_for(side == 0);
            let planned = f.planning[side] >= 20;
            let next = match odds {
                _ if deterred => FrontOrder::Hold,
                ..12 if f.progress.abs() > 40 => FrontOrder::FallBack,
                ..38 => FrontOrder::Hold,
                38..55 => FrontOrder::Probe,
                _ if empty => FrontOrder::Probe,
                _ if planned || odds >= 65 => FrontOrder::Push,
                _ => FrontOrder::Probe,
            };
            if f.orders[side] != Some(next) {
                self.order(
                    content,
                    id,
                    TheatreOrder::SetFrontOrder {
                        front: f.id,
                        order: Some(next),
                    },
                );
            }
        }
    }
    /// True when the war ended or an offer went out.
    fn ai_negotiate(&mut self, content: &Content, id: &CountryId, war: u64) -> bool {
        let Some(w) = self.st().war(war).cloned() else {
            return true;
        };
        let score = w.score_for(id);
        // Reasons, not months: the dead, the money, what is at stake, the people at home.
        let will = self.war_will(content, &w, id).score();
        let tired = self.nation(id).exhaustion;
        let weary = will + tired / 2;
        let other = if &w.attacker == id {
            &w.defender
        } else {
            &w.attacker
        };
        let to_player = other == &self.player;
        let brink = self.th().rooms.get(&war).is_some_and(|r| r.ladder >= 3);
        let agreeable =
            |terms| to_player || self.peace_acceptance(content, &w, id, terms).accepted();
        if brink && agreeable(PeaceTerms::White) {
            let terms = PeaceTerms::White;
            return self.ai_order(content, id, StrategyAction::SeekPeace { war, terms });
        }
        if score <= -85 || score <= -60 && (tired >= 50 || weary >= 30) {
            let terms = PeaceTerms::Concede;
            return self.ai_order(content, id, StrategyAction::SeekPeace { war, terms });
        }
        // A winner asks for what its position buys: everything, or a smaller prize when
        // its own people have had enough.
        let modest = weary >= 18;
        if score >= if modest { 25 } else { 45 } {
            let demands = self.fitting_demands(content, &w, id);
            let whole = demands.contains(&self.first_term(&w, id));
            // Prisoners alone are no prize: that would be a white peace.
            let prize = demands.iter().any(|d| *d != Demand::Prisoners);
            if whole || prize && modest {
                return self.order(
                    content,
                    id,
                    TheatreOrder::OfferSettlement {
                        war,
                        demands,
                        concessions: vec![],
                    },
                );
            }
        }
        if (score < 0 && weary >= 18 || score < 30 && weary >= 25 || tired >= 80)
            && agreeable(PeaceTerms::White)
        {
            // Those who still have reasons to fight do not go home with their leader.
            if self.leave_the_lead(content, war, id)
                || !to_player && self.leave_the_lead(content, war, w.opponent(id))
            {
                return true;
            }
            let terms = PeaceTerms::White;
            return self.ai_order(content, id, StrategyAction::SeekPeace { war, terms });
        }
        // Losing slowly: buy a way out while it is still for sale.
        if score <= -30
            && weary >= 10
            && self.ai_chance(id, "sue", 40)
            && let Some(concessions) = self.lightest_concessions(content, &w, id)
            && !concessions.is_empty()
            && concessions
                .iter()
                .map(|d| self.demand_price(content, d))
                .sum::<i32>()
                <= 20 - score
        {
            return self.order(
                content,
                id,
                TheatreOrder::OfferSettlement {
                    war,
                    demands: vec![],
                    concessions,
                },
            );
        }
        self.ai_ceasefire(content, id, &w, score, weary)
    }
    /// Stop shooting for a while when neither victory nor peace is in reach.
    fn ai_ceasefire(
        &mut self,
        content: &Content,
        id: &CountryId,
        w: &War,
        score: i32,
        weary: i32,
    ) -> bool {
        let to_player = w.opponent(id) == &self.player;
        let standing = self.ceasefire(w.id).map(|c| c.until);
        let wants = match standing {
            // Between two cabinets renewal settles itself on the last day.
            Some(until) => {
                to_player && until.units() <= self.day.units() + RENEWAL_NOTICE + 10 && score < 35
            }
            None => {
                self.day.units() - w.started.units() >= 30
                    && score < 20
                    && weary >= 12
                    && self.ai_chance(id, "ceasefire", 25)
            }
        };
        if !wants || !to_player && !self.ceasefire_acceptance(content, w, id).accepted() {
            return false;
        }
        self.order(content, id, TheatreOrder::ProposeCeasefire { war: w.id })
    }
    /// Junior partners who have had enough look for the door.
    fn ai_separate_peace(&mut self, content: &Content, id: &CountryId) {
        let tired = self.nation(id).exhaustion;
        let wars: Vec<War> = self
            .st()
            .wars_of(id)
            .filter(|w| !w.leads(id))
            .cloned()
            .collect();
        for w in wars {
            let friend = w.leader_of(id);
            let cold = self.st().opinion(id, friend) < 10;
            // Every partner has its own reasons to stay or to leave.
            let weary = self.war_will(content, &w, id).score() + tired / 2;
            if (tired >= 60 || weary >= if cold { 14 } else { 24 })
                && self.ai_chance(id, "separate", 30)
            {
                let with = w.opponent(friend).clone();
                self.order(content, id, TheatreOrder::SeparatePeace { war: w.id, with });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_busy_protector_still_protects() {
        let content = Content::grand_strategy_bundled().unwrap();
        let id = |code: &str| CountryId(code.into());
        let mut world = World::new(&content, id("BRA"), 1).unwrap();
        let shielded = |w: &World, a: &str, b: &str| w.nuclear_shield(&content, &id(a), &id(b));
        assert!(shielded(&world, "CHN", "JPN"), "the American guarantee");
        assert!(shielded(&world, "USA", "PRK"), "the Chinese treaty of 1961");
        // A protector does not shield anyone from itself, and Iran and Cuba have none.
        assert!(!shielded(&world, "USA", "JPN"));
        assert!(!shielded(&world, "USA", "IRN"));
        assert!(!shielded(&world, "USA", "CUB"));
        // At war elsewhere the protector may not march, but its promise still counts.
        world.start_war(&content, &id("USA"), &id("IRN"), WarGoal::Humiliate);
        assert!(shielded(&world, "CHN", "JPN"));
        // Without the alliance the shield is gone.
        for r in &mut world.st_mut().relations {
            if r.a.0 == "JPN" && r.b.0 == "USA" {
                r.pacts.retain(|p| *p != Pact::Alliance);
            }
        }
        assert!(!shielded(&world, "CHN", "JPN"));
    }

    #[test]
    fn a_war_is_not_fought_again_until_it_is_history() {
        let content = Content::grand_strategy_bundled().unwrap();
        let id = |code: &str| CountryId(code.into());
        let mut world = World::new(&content, id("BRA"), 1).unwrap();
        let (a, b, start) = (id("CHN"), id("JPN"), world.day.units());
        assert!(!world.still_remembers_war(&a, &b));
        let fought = |world: &mut World, from: u32, to: u32| {
            let war = ConcludedWar {
                attacker: a.clone(),
                defender: b.clone(),
                started: CampaignDay::new(from),
                ended: CampaignDay::new(to),
                outcome: String::new(),
                winner: None,
            };
            world.strategy.as_mut().unwrap().concluded.push(war);
        };
        fought(&mut world, start, start + 100);
        // Either side remembers; a third country has nothing to remember.
        world.day = CampaignDay::new(start + 100 + 2 * WAR_MEMORY - 1);
        assert!(world.still_remembers_war(&id("CHN"), &id("JPN")));
        assert!(world.still_remembers_war(&id("JPN"), &id("CHN")));
        assert!(!world.still_remembers_war(&id("CHN"), &id("IND")));
        world.day = CampaignDay::new(start + 100 + 2 * WAR_MEMORY);
        assert!(!world.still_remembers_war(&id("CHN"), &id("JPN")));
        // Every further war is remembered for longer.
        let second = world.day.units();
        fought(&mut world, second, second + 50);
        world.day = CampaignDay::new(second + 50 + 3 * WAR_MEMORY - 1);
        assert!(world.still_remembers_war(&id("CHN"), &id("JPN")));
    }

    /// One seed saw Iran attacked nine times in 25 years, by seven different powers.
    #[test]
    fn a_country_that_was_just_at_war_is_left_alone_by_everyone() {
        let content = Content::grand_strategy_bundled().unwrap();
        let id = |code: &str| CountryId(code.into());
        let mut world = World::new(&content, id("BRA"), 1).unwrap();
        assert!(!world.in_ruins(&id("IRN")));
        let start = world.day.units();
        let fought = |world: &mut World, by: &str, ended: u32| {
            let war = ConcludedWar {
                attacker: id(by),
                defender: id("IRN"),
                started: CampaignDay::new(ended - 30),
                ended: CampaignDay::new(ended),
                outcome: String::new(),
                winner: None,
            };
            world.strategy.as_mut().unwrap().concluded.push(war);
        };
        fought(&mut world, "USA", start + 100);
        world.day = CampaignDay::new(start + 100 + RUINS - 1);
        assert!(world.in_ruins(&id("IRN")) && !world.in_ruins(&id("SAU")));
        world.day = CampaignDay::new(start + 100 + RUINS);
        assert!(!world.in_ruins(&id("IRN")), "it does not last for ever");
        // A second war, by somebody else, is remembered for longer.
        let second = world.day.units() + 100;
        fought(&mut world, "PAK", second);
        world.day = CampaignDay::new(second + 2 * RUINS - 1);
        assert!(world.in_ruins(&id("IRN")));
        world.day = CampaignDay::new(second + 2 * RUINS);
        assert!(!world.in_ruins(&id("IRN")));
    }
}
