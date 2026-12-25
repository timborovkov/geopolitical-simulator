//! What use leaves behind: ruin, fallout, dark harvests and a world that does not forget.
use super::*;

/// Lasting damage from which a country does not return as it was.
const BROKEN: i32 = 50;

impl World {
    /// Points one strike adds to the world's failed harvests.
    pub(super) fn nuclear_winter(strike: NuclearStrike) -> i32 {
        match strike {
            NuclearStrike::Demonstration => 0,
            NuclearStrike::Tactical => 1,
            NuclearStrike::Limited => 6,
            NuclearStrike::General => 36,
        }
    }
    /// A government that used the weapons first, for the rest of the campaign.
    pub fn nuclear_outcast(&self, id: &CountryId) -> bool {
        self.strategy.as_ref().is_some_and(|s| {
            s.nuclear
                .strikes
                .iter()
                .any(|r| &r.by == id && !r.answer && r.strike >= NuclearStrike::Tactical)
        })
    }
    /// Neighbours the wind reaches.
    pub(super) fn fallout_places(&self, content: &Content, target: &CountryId) -> Vec<String> {
        let Some(rules) = &content.strategy else {
            return vec![];
        };
        self.st()
            .nations
            .keys()
            .filter(|c| rules.adjacent(target, c))
            .map(|c| c.0.clone())
            .chain(
                self.st()
                    .minors
                    .keys()
                    .filter(|m| by_land(target, m))
                    .cloned(),
            )
            .collect()
    }
    pub(super) fn spread_fallout(&mut self, content: &Content, target: &CountryId, ruin: i32) {
        let places = self.fallout_places(content, target);
        let mut hurt = |code: &str, amount: i32| {
            let x = self.nu_mut().scars.entry(code.into()).or_default();
            x.fallout = (x.fallout + amount).min(100);
        };
        hurt(&target.0, 10 + ruin / 2);
        for p in &places {
            hurt(p, 3 + ruin / 5);
        }
        for p in places {
            if let Some(m) = self.st_mut().minors.get_mut(&p) {
                m.stability = (m.stability - 5 - ruin / 5).max(0);
            } else {
                let id = CountryId(p);
                self.shift_approval(&id, -2 - ruin / 15);
                self.event(
                    &id,
                    id == self.player,
                    format!(
                        "Fallout and refugees from {} cross your border.",
                        name(content, target)
                    ),
                );
            }
        }
    }
    /// Everything a blow does to the country it falls on.
    pub(super) fn nuclear_blow(&mut self, content: &Content, id: &CountryId, ruin: i32) {
        if ruin == 0 {
            self.shift_approval(id, -4);
            return;
        }
        let x = self.nu_mut().scars.entry(id.0.clone()).or_default();
        x.ruin = (x.ruin + ruin).min(100);
        let total = x.ruin;
        // People are counted once a day; the dead leave the count tomorrow morning.
        let toll = self.nu_mut().toll.entry(id.clone()).or_default();
        *toll = (*toll + nuclear_permille(ruin)).min(900);
        let n = self.nation_mut(id);
        for branch in Branch::ALL {
            let f = n.force_mut(*branch);
            *f = *f * (100 - ruin.min(85)) / 100;
        }
        n.recruits.clear();
        n.exhaustion = (n.exhaustion + 2 * ruin).min(100);
        n.readiness = (n.readiness - ruin).max(0);
        n.gain_prestige(-ruin / 2);
        self.shift_approval(id, -ruin / 2);
        self.group_remember(
            id,
            MemoryTopic::Unrest,
            (ruin / 4).max(2),
            1825,
            "Nuclear attack",
        );
        if total >= BROKEN {
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                -20,
                1825,
                "The state is broken",
            );
            self.ruin_command(id);
            // Nobody is left to hold clients or spheres together.
            let state = self.st_mut();
            for n in state.nations.values_mut() {
                if n.overlord.as_ref() == Some(id) {
                    n.overlord = None;
                    n.overlord_since = None;
                }
            }
            for m in state.minors.values_mut() {
                if let Some(v) = m.influence.get_mut(id) {
                    *v = (*v / 2).max(1);
                }
            }
            self.review_spheres(content);
            if id == &self.player {
                let fired = self.nu().strikes.iter().any(|r| &r.by == id);
                if !self
                    .nu()
                    .matters
                    .iter()
                    .any(|m| matches!(m.kind, NuclearMatterKind::Epilogue { .. }))
                {
                    self.add_nuclear_matter(NuclearMatterKind::Epilogue { fired }, 365);
                }
            }
        }
    }
    /// Remove the dead from the population the whole economy rests on, before the day's
    /// births and deaths are counted.
    pub(crate) fn bury_nuclear_dead(&mut self) {
        let Some(strategy) = self.strategy.as_mut() else {
            return;
        };
        // Where people are followed one by one, the population buries them.
        if !strategy.population.is_empty() {
            return;
        }
        let toll = std::mem::take(&mut strategy.nuclear.toll);
        let Some(state) = self.demographics.as_mut() else {
            return;
        };
        for (id, permille) in toll {
            let Some(groups) = state.balances.countries.get_mut(&id) else {
                continue;
            };
            for g in groups.values_mut() {
                for (people, dead) in [
                    (&mut g.people.young, &mut g.flows.deaths.young),
                    (&mut g.people.working_age, &mut g.flows.deaths.working_age),
                    (&mut g.people.older, &mut g.flows.deaths.older),
                ] {
                    let lost = people.0 / 1000 * u64::from(permille);
                    people.0 -= lost;
                    dead.0 += lost;
                }
            }
        }
    }
    /// The world turns on whoever breaks the rule that has held since 1945.
    pub(super) fn nuclear_horror(
        &mut self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        strike: NuclearStrike,
        answer: bool,
    ) {
        let grave = strike >= NuclearStrike::Tactical;
        let weight = match (grave, answer) {
            (true, false) => 100,
            (false, false) => 40,
            (true, true) => 12,
            (false, true) => 4,
        };
        self.shift_tension([25, 45, 70, 100][strike as usize]);
        self.add_infamy(by, weight, "Used nuclear weapons");
        let ids: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != by)
            .cloned()
            .collect();
        for o in &ids {
            let felt = if o == target { 80 } else { weight * 6 / 10 };
            self.st_mut().shift_opinion(by, o, -felt);
            self.shift_trust(o, by, -(weight / 3));
        }
        if answer {
            return;
        }
        self.note_offence(by, NuclearOffenceKind::Use, 10, Some(target));
        self.nation_mut(by).gain_prestige(-weight / 2);
        self.shift_approval(
            by,
            if self.competitive_rule(content, by) {
                -weight / 4
            } else {
                -weight / 8
            },
        );
        if !grave {
            return;
        }
        // Agreements end, whoever signed them.
        self.st_mut().statecraft.treaties.retain(|t| !t.binds(by));
        for o in &ids {
            if o != &self.player
                && [Pact::Alliance, Pact::Trade, Pact::Nonaggression]
                    .iter()
                    .any(|p| self.st().has_pact(by, o, *p))
            {
                let ours =
                    self.st().trade.case(o, by).is_some() || self.st().trade.case(by, o).is_some();
                if !ours {
                    self.sever(by, o);
                }
            }
        }
        let text = format!(
            "Governments tear up their treaties with {}. Ambassadors are leaving.",
            name(content, by)
        );
        self.world_news(&[by], &text);
        for o in &ids {
            if o == &self.player
                || self.st().at_war(o, by)
                || self.st().trade.case(o, by).is_some()
                || self.st().nations[o].overlord.as_ref() == Some(by)
                || self.st().nations[by].overlord.as_ref() == Some(o)
            {
                continue;
            }
            let plan =
                SanctionsPlan::full(SanctionReason::NuclearUse, SanctionDemand::GiveUpWeapons);
            self.impose_sanctions(content, o, by, &plan, None);
        }
    }
    /// Damage and radioactivity fade over many years; distrust does not.
    pub(super) fn heal_nuclear_scars(&mut self) {
        let month = self.day.units() / 30;
        let s = self.nu_mut();
        for x in s.scars.values_mut() {
            if month.is_multiple_of(4) {
                x.ruin = (x.ruin - 1).max(0);
            }
            if month.is_multiple_of(3) {
                x.fallout = (x.fallout - 1).max(0);
            }
        }
        s.scars.retain(|_, x| x.ruin > 0 || x.fallout > 0);
        if s.winter > 0 {
            s.winter -= 1;
        }
        let outcasts: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| self.nuclear_outcast(c))
            .cloned()
            .collect();
        for id in outcasts {
            for o in self.countries.keys().cloned().collect::<Vec<_>>() {
                if o != id && self.st().opinion(&id, &o) > -20 {
                    self.st_mut().shift_opinion(&id, &o, -2);
                }
            }
            if self.infamy(&id) < 40 {
                self.add_infamy(&id, 2, "Nobody forgets who used nuclear weapons");
            }
        }
    }
}
/// People killed by a blow, in thousandths of the population.
pub(super) fn nuclear_permille(ruin: i32) -> u32 {
    (ruin * ruin / 40).clamp(0, 180).unsigned_abs()
}
