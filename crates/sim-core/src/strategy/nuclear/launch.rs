//! The order itself: preparation, refusal, recall, the blow and the answer.
use super::*;

simple_enum!(
    NuclearStrike {
        Demonstration => "Demonstration", Tactical => "Use against a front",
        Limited => "Limited strike", General => "Everything",
    }
);
impl NuclearStrike {
    pub fn step(self) -> NuclearStep {
        match self {
            Self::Demonstration => NuclearStep::Demonstration,
            Self::Tactical => NuclearStep::Tactical,
            Self::Limited => NuclearStep::Limited,
            Self::General => NuclearStep::General,
        }
    }
}
/// An order given and not yet carried out. Everyone sees the forces move.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreparedLaunch {
    pub target: CountryId,
    pub strike: NuclearStrike,
    pub leg: NuclearLeg,
    pub ordered: CampaignDay,
    pub ready: CampaignDay,
    pub expires: CampaignDay,
}
/// Bombers on their way; until they arrive they can be called back.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearFlight {
    pub id: u64,
    pub by: CountryId,
    pub target: CountryId,
    pub strike: NuclearStrike,
    pub lands: CampaignDay,
    pub depth: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearStrikeRecord {
    pub day: CampaignDay,
    pub by: CountryId,
    pub target: CountryId,
    pub strike: NuclearStrike,
    /// Fired in answer to an earlier strike.
    pub answer: bool,
    /// People killed at once, in the game's own rough reckoning.
    pub dead: u64,
}
/// What the military and the foreign ministry expect, before the order is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NuclearForecast {
    pub days: u32,
    /// Percent chance that somebody refuses.
    pub refusal: Acceptance,
    /// Percent chance of a nuclear answer by the target or its protector.
    pub answer: i32,
    pub answered_by: Option<CountryId>,
    pub ruin_them: i32,
    pub ruin_us: i32,
    pub dead_them: u64,
    pub dead_us: u64,
    /// Powers and smaller states under the fallout.
    pub fallout: Vec<String>,
    /// Points added to the failed harvests of the whole world.
    pub winter: i32,
    /// Allies and friends who will turn away.
    pub against: Vec<CountryId>,
    pub recallable: bool,
}
const RECORD_LIMIT: usize = 64;

impl World {
    pub(super) fn strongest_nuclear_leg(&self, id: &CountryId, recallable: bool) -> NuclearLeg {
        let n = self.nuclear_nation(id);
        NuclearLeg::ALL
            .iter()
            .copied()
            .filter(|l| recallable || !l.recallable() || n.total() == n.leg(*l).strength)
            .max_by_key(|l| (n.leg(*l).strength, std::cmp::Reverse(*l)))
            .unwrap_or(NuclearLeg::Air)
    }
    /// Lasting damage one strike would do, 0 through 90.
    pub fn nuclear_ruin(&self, by: &CountryId, target: &CountryId, strike: NuclearStrike) -> i32 {
        let n = self.nuclear_nation(by);
        let ready: i32 = n
            .legs
            .iter()
            .map(|l| l.strength * (40 + l.readiness * 6 / 10) / 100)
            .sum::<i32>()
            .max(1);
        let through = 100 - self.nuclear_nation(target).shield;
        match strike {
            NuclearStrike::Demonstration => 0,
            NuclearStrike::Tactical => 6,
            NuclearStrike::Limited => (12 + ready.min(12)) * through / 100,
            NuclearStrike::General => (26 + ready.min(60)) * through / 100,
        }
    }
    /// Rough number of people killed by lasting damage of this size.
    pub fn nuclear_dead(&self, id: &CountryId, ruin: i32) -> u64 {
        let people = self.countries.get(id).map_or(0, |c| c.population.0);
        people / 1000 * u64::from(aftermath::nuclear_permille(ruin))
    }
    /// Percent chance that officers or ministers refuse, with the reasons.
    pub fn nuclear_refusal(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        strike: NuclearStrike,
    ) -> Acceptance {
        let n = self.nuclear_nation(by);
        let mut a = Acceptance::default();
        if self.struck_lately(by) {
            a.add("Your own country has been struck", 4);
            return a;
        }
        a.add(n.authority.label(), n.authority.refusal());
        a.add(
            strike.label(),
            match strike {
                NuclearStrike::Demonstration => -8,
                NuclearStrike::Tactical => 0,
                NuclearStrike::Limited => 12,
                NuclearStrike::General => 26,
            },
        );
        if !self.nuclear_nation(target).armed() {
            a.add("They have no such weapons", 12);
        }
        if !n.declared.first() {
            a.add("You promised never to strike first", 18);
        }
        if n.doctrine.first() && n.doctrine != NuclearDoctrine::Ambiguity {
            a.add("Officers trained for it", -10);
        }
        if let Some(p) = self.st().politics.countries.get(by) {
            let hold = if self.competitive_rule(content, by) {
                p.legitimacy
            } else {
                p.loyalty
            };
            a.add("Hold on the state", (50 - hold) / 4);
        }
        if self.st().wars_of(by).any(|w| w.score_for(by) <= -60) {
            a.add("The country is losing a war", -14);
        }
        a
    }
    fn struck_lately(&self, id: &CountryId) -> bool {
        let day = self.day.units();
        self.nu().strikes.iter().any(|r| {
            &r.target == id && r.strike >= NuclearStrike::Tactical && r.day.units() + 60 >= day
        })
    }
    /// Percent chance that an armed government answers a strike with its own.
    fn nuclear_answer_chance(&self, id: &CountryId, strike: NuclearStrike) -> i32 {
        let n = self.nuclear_nation(id);
        if !n.armed() {
            return 0;
        }
        match strike {
            NuclearStrike::Demonstration => 8,
            NuclearStrike::Tactical => 45,
            NuclearStrike::Limited => 85,
            NuclearStrike::General => 96,
        }
    }
    pub fn nuclear_forecast(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        strike: NuclearStrike,
        leg: NuclearLeg,
    ) -> NuclearForecast {
        let n = self.nuclear_nation(by);
        let own = self.nuclear_answer_chance(target, strike);
        let shield = self
            .nuclear_protector(target)
            .filter(|(p, _)| p != by)
            .map(|(p, v)| (p, v * strike as i32 / 4));
        let (answer, answered_by) = match shield {
            Some((p, v)) if v > own => (v, Some(p)),
            _ if own > 0 => (own, Some(target.clone())),
            _ => (0, None),
        };
        let ruin_them = self.nuclear_ruin(by, target, strike);
        let ruin_us = answered_by
            .as_ref()
            .map_or(0, |c| self.nuclear_ruin(c, by, strike));
        let against = self
            .countries
            .keys()
            .filter(|c| {
                *c != by
                    && *c != target
                    && (self.st().opinion(by, c) >= 15 || self.st().has_pact(by, c, Pact::Alliance))
            })
            .cloned()
            .collect();
        NuclearForecast {
            days: n.authority.days(),
            refusal: self.nuclear_refusal(content, by, target, strike),
            answer,
            answered_by,
            ruin_them,
            ruin_us,
            dead_them: self.nuclear_dead(target, ruin_them),
            dead_us: self.nuclear_dead(by, ruin_us),
            fallout: if strike >= NuclearStrike::Tactical {
                self.fallout_places(content, target)
            } else {
                vec![]
            },
            winter: Self::nuclear_winter(strike),
            against,
            recallable: leg.recallable() && strike != NuclearStrike::General,
        }
    }
    /// The confirmed order. Somebody may still refuse.
    pub(super) fn execute_prepared_launch(&mut self, content: &Content, id: &CountryId) {
        let Some(p) = self.nun_mut(id).prepared.take() else {
            return;
        };
        let refusal = self
            .nuclear_refusal(content, id, &p.target, p.strike)
            .score()
            .clamp(2, 92);
        if self.roll(&format!("nuclear-refusal:{}", id.0), 100) < refusal {
            self.refuse_nuclear_order(content, id, &p.target);
            return;
        }
        self.carry_out_strike(content, id, &p.target, p.strike, p.leg, 0);
    }
    fn refuse_nuclear_order(&mut self, content: &Content, id: &CountryId, target: &CountryId) {
        let until = later(self.day, 60);
        self.nun_mut(id).refused_until = Some(until);
        self.set_nuclear_alert(content, id, NuclearAlert::High);
        self.nation_mut(id).gain_prestige(-8);
        let reason = "Officers refused to fire";
        self.group_remember(id, MemoryTopic::Loyalty, -14, 1095, reason);
        self.group_remember(id, MemoryTopic::Legitimacy, -10, 1095, reason);
        self.group_remember(
            id,
            MemoryTopic::Group(GroupKind::Security),
            -12,
            1095,
            reason,
        );
        self.add_infamy(id, 14, "Ordered a nuclear strike that was refused");
        for o in self.countries.keys().cloned().collect::<Vec<_>>() {
            if &o != id {
                self.st_mut().shift_opinion(id, &o, -10);
            }
        }
        self.shift_tension(10);
        let who = match self.nuclear_nation(id).authority {
            LaunchAuthority::Cabinet => "Ministers",
            LaunchAuthority::Party => "Members of the leadership",
            _ => "Officers",
        };
        let text = format!(
            "{who} in {} refuse an order to use nuclear weapons against {}. The order dies there.",
            name(content, id),
            name(content, target)
        );
        self.world_news(&[id, target], &text);
        if id == &self.player {
            self.event(
                id,
                true,
                "Nobody will carry out such an order for some time, and your own position is weaker for having given it."
                    .to_string(),
            );
        }
    }
    /// Missiles arrive the same day. Bombers alone need until tomorrow.
    pub(super) fn carry_out_strike(
        &mut self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        strike: NuclearStrike,
        leg: NuclearLeg,
        depth: u8,
    ) {
        if !self.nuclear_nation(by).armed() || by == target {
            return;
        }
        if leg.recallable() && strike != NuclearStrike::General {
            let lands = later(self.day, 1);
            let state = self.st_mut();
            let id = state.allocate();
            state.nuclear.flights.push(NuclearFlight {
                id,
                by: by.clone(),
                target: target.clone(),
                strike,
                lands,
                depth,
            });
            self.shift_tension(10);
            self.event(
                by,
                by == &self.player,
                "The bombers are in the air. They arrive tomorrow, and until then they can be called back."
                    .to_string(),
            );
            if target == &self.player {
                self.raise_nuclear_alarm(content, target, by, 80, Some(id));
            }
            return;
        }
        self.land_nuclear_strike(content, by, target, strike, depth);
    }
    pub(super) fn land_nuclear_flights(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<NuclearFlight> = self
            .nu()
            .flights
            .iter()
            .filter(|f| f.lands <= day)
            .cloned()
            .collect();
        self.nu_mut().flights.retain(|f| f.lands > day);
        for f in due {
            self.land_nuclear_strike(content, &f.by, &f.target, f.strike, f.depth);
        }
    }
    fn spend_nuclear_strength(&mut self, id: &CountryId, strike: NuclearStrike) {
        let n = self.nun_mut(id);
        let total = n.total();
        let spent = match strike {
            NuclearStrike::Demonstration => 0,
            NuclearStrike::Tactical => 1,
            NuclearStrike::Limited => (total / 6).max(1),
            NuclearStrike::General => total * 4 / 5,
        }
        // Something always remains; a country does not disarm by firing.
        .min(total - 1);
        for _ in 0..spent {
            if let Some(l) = n
                .legs
                .iter_mut()
                .max_by_key(|l| l.strength)
                .filter(|l| l.strength > 0)
            {
                l.strength -= 1;
            }
        }
    }
    fn land_nuclear_strike(
        &mut self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        strike: NuclearStrike,
        depth: u8,
    ) {
        let day = self.day;
        let ruin = self.nuclear_ruin(by, target, strike);
        let dead = self.nuclear_dead(target, ruin);
        let answer = depth > 0;
        if strike >= NuclearStrike::Tactical && !self.st().at_war(by, target) {
            self.start_war(content, by, target, WarGoal::Humiliate);
        }
        // What a disarming blow would leave of their arsenal.
        if strike >= NuclearStrike::Limited && self.nuclear_nation(target).armed() {
            let share = if strike == NuclearStrike::General {
                100
            } else {
                30
            };
            let kept: Vec<i32> = NuclearLeg::ALL
                .iter()
                .map(|l| self.nuclear_leg_survival(target, *l))
                .collect();
            let n = self.nun_mut(target);
            for (l, kept) in n.legs.iter_mut().zip(kept) {
                l.strength -= l.strength * (100 - kept) * share / 10_000;
            }
            if !n.armed() {
                n.legs[NuclearLeg::Air as usize].strength = 1;
            }
        }
        self.spend_nuclear_strength(by, strike);
        let list = &mut self.nu_mut().strikes;
        if list.len() >= RECORD_LIMIT {
            list.remove(0);
        }
        list.push(NuclearStrikeRecord {
            day,
            by: by.clone(),
            target: target.clone(),
            strike,
            answer,
            dead,
        });
        let (me, them) = (name(content, by), name(content, target));
        let text = format!(
            "{NUCLEAR_USE} {}",
            match (strike, answer) {
                (NuclearStrike::Demonstration, _) =>
                    format!("{me} sets off a weapon where nobody lives, as a warning to {them}."),
                (NuclearStrike::Tactical, _) => format!(
                    "{me} strikes the armies of {them}. Whole towns near the front are gone."
                ),
                (NuclearStrike::Limited, false) =>
                    format!("{me} strikes {them}. Several cities have fallen silent."),
                (NuclearStrike::Limited, true) =>
                    format!("{me} strikes back at {them}. Several cities have fallen silent."),
                (NuclearStrike::General, false) => format!(
                    "{me} fires everything it has at {them}. There is no word from most of the country."
                ),
                (NuclearStrike::General, true) => format!(
                    "{me} answers with everything it has left. There is no word from most of {them}."
                ),
            }
        );
        self.nuclear_news(&[by, target], &text);
        self.nuclear_horror(content, by, target, strike, answer);
        self.nuclear_blow(content, target, ruin);
        if strike >= NuclearStrike::Tactical {
            self.spread_fallout(content, target, ruin);
        }
        let winter = Self::nuclear_winter(strike);
        let s = self.nu_mut();
        s.winter = (s.winter + winter).min(100);
        if strike == NuclearStrike::Tactical {
            if let Some(w) = self
                .st_mut()
                .wars
                .iter_mut()
                .find(|w| w.opposes(by, target))
            {
                let sign = if w.side(by) == Some(true) { 1 } else { -1 };
                w.score = (w.score + 10 * sign).clamp(-100, 100);
            }
        }
        // Silence at the top: nobody is left to give an order, unless officers may act alone.
        let n = self.nuclear_nation(target);
        let fragile = match strike {
            NuclearStrike::General => n.authority.fragility(),
            NuclearStrike::Limited => n.authority.fragility() / 3,
            _ => 0,
        };
        let silenced =
            n.armed() && self.roll(&format!("nuclear-silence:{}", target.0), 100) < fragile;
        let delegated = n.delegated;
        if silenced {
            self.nation_mut(target).gain_prestige(-5);
            self.group_remember(
                target,
                MemoryTopic::Loyalty,
                -15,
                720,
                "The leadership was struck",
            );
            self.group_remember(
                target,
                MemoryTopic::Legitimacy,
                -10,
                720,
                "The leadership was struck",
            );
            self.event(
                target,
                target == &self.player,
                if delegated {
                    "The capital is silent. Commanders act on the orders they were left."
                } else {
                    "The capital is silent. Nobody is left who may give the order to answer."
                }
                .to_string(),
            );
        }
        if silenced && delegated {
            self.settle_nuclear_answer(content, target, by, target, Some(strike), depth);
        } else if !silenced && self.nuclear_nation(target).armed() {
            if target == &self.player {
                self.add_nuclear_matter(
                    NuclearMatterKind::Struck {
                        by: by.clone(),
                        victim: target.clone(),
                        strike,
                        depth,
                    },
                    3,
                );
            } else {
                let will = self.nuclear_answer_chance(target, strike);
                let fires = depth < 6
                    && self.roll(&format!("nuclear-answer:{}:{depth}", target.0), 100) < will;
                let kind = if depth >= 3 {
                    NuclearStrike::General
                } else {
                    strike
                };
                self.settle_nuclear_answer(
                    content,
                    target,
                    by,
                    target,
                    fires.then_some(kind),
                    depth,
                );
            }
        } else {
            self.close_nuclear_exchange(content, by, target);
        }
        self.call_nuclear_protector(content, by, target, strike, depth);
        self.refresh_nuclear(content);
    }
    /// An armed ally promised to answer. Now everyone sees what the promise was worth.
    fn call_nuclear_protector(
        &mut self,
        content: &Content,
        by: &CountryId,
        victim: &CountryId,
        strike: NuclearStrike,
        depth: u8,
    ) {
        if depth > 0 || strike < NuclearStrike::Tactical {
            return;
        }
        let Some((p, credibility)) = self.nuclear_protector(victim).filter(|(p, _)| p != by) else {
            return;
        };
        if self.nuclear_nation(victim).armed() && victim != &self.player {
            return;
        }
        if p == self.player {
            self.add_nuclear_matter(
                NuclearMatterKind::Struck {
                    by: by.clone(),
                    victim: victim.clone(),
                    strike,
                    depth: 1,
                },
                3,
            );
            return;
        }
        let fires =
            self.roll(&format!("nuclear-shield:{}", p.0), 100) < credibility * strike as i32 / 4;
        self.settle_nuclear_answer(content, &p, by, victim, fires.then_some(strike), 1);
    }
    /// What `id` does after `by` struck `victim`.
    pub(super) fn settle_nuclear_answer(
        &mut self,
        content: &Content,
        id: &CountryId,
        by: &CountryId,
        victim: &CountryId,
        answer: Option<NuclearStrike>,
        depth: u8,
    ) {
        if id != victim && !self.st().at_war(id, by) {
            // Whatever else happens, the ally does not stand aside.
            self.start_war(content, id, by, WarGoal::Disarm);
        }
        match answer {
            Some(strike) if self.nuclear_nation(id).armed() => {
                self.land_nuclear_strike(content, id, by, strike, depth.saturating_add(1).max(1));
            }
            _ => {
                if id != victim {
                    for o in self.countries.keys().cloned().collect::<Vec<_>>() {
                        self.shift_trust(&o, id, -15);
                    }
                    self.nun_mut(id).policy.umbrella.retain(|c| c != victim);
                    let text = format!(
                        "{} does not answer the strike on {} with its own weapons.",
                        name(content, id),
                        name(content, victim)
                    );
                    self.world_news(&[id, victim], &text);
                } else {
                    // Restraint after a blow earns respect that lasts.
                    self.nation_mut(id).gain_prestige(6);
                }
                self.close_nuclear_exchange(content, by, victim);
            }
        }
    }
    /// After a general strike there is no war left to fight.
    fn close_nuclear_exchange(&mut self, content: &Content, a: &CountryId, b: &CountryId) {
        let day = self.day.units();
        let over = self.nu().strikes.iter().any(|r| {
            r.strike == NuclearStrike::General
                && r.day.units() + 10 >= day
                && (&r.by == a && &r.target == b || &r.by == b && &r.target == a)
        });
        let waiting =
            self.nu().matters.iter().any(
                |m| matches!(&m.kind, NuclearMatterKind::Struck { by, .. } if by == a || by == b),
            );
        if !over || waiting {
            return;
        }
        let war = self
            .st()
            .wars
            .iter()
            .find(|w| w.opposes(a, b))
            .map(|w| w.id);
        if let Some(war) = war {
            self.conclude_war(content, war, None, CATASTROPHE);
        }
        self.nu_mut()
            .standoffs
            .retain(|s| !(s.binds(a) && s.binds(b)));
    }
    /// The old ladder's last step: a war between two nuclear powers went over the brink.
    pub(in crate::strategy) fn nuclear_exchange_of_war(&mut self, content: &Content, war: &War) {
        let (a, b) = (war.attacker.clone(), war.defender.clone());
        let day = self.day;
        for (by, target) in [(&a, &b), (&b, &a)] {
            let ruin = self
                .nuclear_ruin(by, target, NuclearStrike::General)
                .max(60);
            let dead = self.nuclear_dead(target, ruin);
            self.nu_mut().strikes.push(NuclearStrikeRecord {
                day,
                by: by.clone(),
                target: target.clone(),
                strike: NuclearStrike::General,
                answer: by == &b,
                dead,
            });
            self.nuclear_horror(content, by, target, NuclearStrike::General, by == &b);
            self.nuclear_blow(content, target, ruin);
            self.spread_fallout(content, target, ruin);
        }
        for id in [&a, &b] {
            self.spend_nuclear_strength(id, NuclearStrike::General);
        }
        let s = self.nu_mut();
        s.winter = (s.winter + 2 * Self::nuclear_winter(NuclearStrike::General)).min(100);
        let excess = s.strikes.len().saturating_sub(RECORD_LIMIT);
        s.strikes.drain(..excess);
        s.standoffs.retain(|x| !(x.binds(&a) && x.binds(&b)));
        let text = format!(
            "{NUCLEAR_USE} the war between {} and {} goes over the brink. There is no word from most of either country.",
            name(content, &a),
            name(content, &b)
        );
        self.nuclear_news(&[&a, &b], &text);
        self.refresh_nuclear(content);
    }
}
