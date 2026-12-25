//! Doctrine, who may order a launch, alert, survivability and false alarms.
use super::*;

simple_enum!(
    /// When the weapons may be used.
    NuclearDoctrine {
        RetaliationOnly => "Retaliation only", NoFirstUse => "No first use",
        Ambiguity => "Deliberate ambiguity", FirstUse => "First use if pressed",
        LaunchOnWarning => "Launch on warning",
    }
);
impl NuclearDoctrine {
    pub fn about(self) -> &'static str {
        match self {
            Self::RetaliationOnly => {
                "Use only after a nuclear attack on your own country. Reassures rivals but does not protect allies."
            }
            Self::NoFirstUse => {
                "Never strike first, but answer any nuclear attack on you or those you protect."
            }
            Self::Ambiguity => {
                "Never say when you would use them. Rivals must take every threat seriously."
            }
            Self::FirstUse => {
                "Use may answer a defeat in conventional war. Alarms enemies and allies."
            }
            Self::LaunchOnWarning => {
                "Launch when an attack is detected. Protects land missiles, but a false alarm could start a war."
            }
        }
    }
    /// Would its officers fire before anyone else has?
    pub fn first(self) -> bool {
        matches!(
            self,
            Self::Ambiguity | Self::FirstUse | Self::LaunchOnWarning
        )
    }
    /// How believable a threat becomes.
    pub(super) fn menace(self) -> i32 {
        match self {
            Self::RetaliationOnly => -25,
            Self::NoFirstUse => -18,
            Self::Ambiguity => 0,
            Self::FirstUse => 10,
            Self::LaunchOnWarning => 8,
        }
    }
}
simple_enum!(
    NuclearAim { Minimum => "Minimum deterrence", Warfighting => "War-fighting" }
);
impl NuclearAim {
    pub fn about(self) -> &'static str {
        match self {
            Self::Minimum => {
                "A small force that can answer an attack. Cheap and less alarming to others."
            }
            Self::Warfighting => {
                "Plans for every stage of a nuclear war. Upkeep rises by a sixth, and others arm in response."
            }
        }
    }
}
simple_enum!(
    /// Whose word sets the weapons free.
    LaunchAuthority {
        Leader => "One leader", LeaderAndMinister => "Leader and a minister",
        Cabinet => "Cabinet or committee", Party => "Party leadership",
        Council => "Military council",
    }
);
impl LaunchAuthority {
    pub fn about(self) -> &'static str {
        match self {
            Self::Leader => {
                "Fastest. One person's mistake, or one strike on the capital, could decide everything."
            }
            Self::LeaderAndMinister => "Nearly as fast, but a second person must agree.",
            Self::Cabinet => {
                "Slow, with several people able to refuse. Hard to disable with one strike."
            }
            Self::Party => "The inner leadership decides together in secret.",
            Self::Council => {
                "Officers can order a launch. Fast and hard to disable, but it gives the military power at home."
            }
        }
    }
    /// Days between the order and the moment it can be carried out.
    pub fn days(self) -> u32 {
        match self {
            Self::Leader | Self::LeaderAndMinister => 1,
            Self::Party | Self::Council => 2,
            Self::Cabinet => 3,
        }
    }
    /// Percent chance that somebody refuses a first strike.
    pub fn refusal(self) -> i32 {
        match self {
            Self::Leader => 14,
            Self::LeaderAndMinister => 26,
            Self::Council => 24,
            Self::Party => 34,
            Self::Cabinet => 45,
        }
    }
    /// Percent chance that a blow at the capital leaves nobody to give the order.
    pub fn fragility(self) -> i32 {
        match self {
            Self::Leader => 60,
            Self::LeaderAndMinister => 48,
            Self::Party => 32,
            Self::Cabinet => 28,
            Self::Council => 18,
        }
    }
    /// Added to the risk of an accident, in hundredths of a percent a month.
    pub(super) fn hazard(self) -> i32 {
        match self {
            Self::Leader => 14,
            Self::LeaderAndMinister => 8,
            Self::Council => 10,
            Self::Party => 5,
            Self::Cabinet => 2,
        }
    }
}
/// The arrangement each system of rule falls into by itself. Authored.
pub fn natural_authority(regime: &Regime) -> LaunchAuthority {
    use LaunchAuthority as L;
    match regime {
        Regime::Presidential
        | Regime::SemiPresidential
        | Regime::AbsoluteMonarchy
        | Regime::Personalist => L::Leader,
        Regime::Parliamentary => L::Cabinet,
        Regime::SingleParty => L::Party,
        Regime::Theocracy => L::LeaderAndMinister,
        Regime::Military => L::Council,
    }
}
/// Which arrangements a system of rule can live with.
pub fn authority_fits(authority: LaunchAuthority, regime: &Regime) -> bool {
    use LaunchAuthority as L;
    match authority {
        L::Leader | L::LeaderAndMinister | L::Cabinet => true,
        L::Party => matches!(regime, Regime::SingleParty),
        L::Council => !regime.competitive(),
    }
}

impl World {
    /// Percent of one leg that would outlive a surprise attack.
    pub fn nuclear_leg_survival(&self, id: &CountryId, leg: NuclearLeg) -> i32 {
        let n = self.nuclear_nation(id);
        let f = n.leg(leg);
        if f.strength == 0 {
            return 0;
        }
        let alert = n.alert as i32;
        let v = match leg {
            NuclearLeg::Land => {
                10 + f.quality / 6
                    + if n.doctrine == NuclearDoctrine::LaunchOnWarning {
                        n.warning * 3 / 5
                    } else {
                        n.warning / 12
                    }
            }
            NuclearLeg::Sea => 50 + f.quality / 3 + 4 * alert,
            NuclearLeg::Air => 12 + 17 * alert + n.warning / 6,
        };
        v.clamp(5, 95)
    }
    /// Percent of the whole arsenal left for an answer.
    pub fn nuclear_survival(&self, id: &CountryId) -> i32 {
        let n = self.nuclear_nation(id);
        let total = n.total();
        if total == 0 {
            return 0;
        }
        NuclearLeg::ALL
            .iter()
            .map(|l| n.leg(*l).strength * self.nuclear_leg_survival(id, *l))
            .sum::<i32>()
            / total
    }
    /// Percent of the arsenal that could still be called back after the order.
    pub fn nuclear_recallable(&self, id: &CountryId) -> i32 {
        let n = self.nuclear_nation(id);
        n.leg(NuclearLeg::Air).strength * 100 / n.total().max(1)
    }
    /// Percent risk of a serious false alarm within a year.
    pub fn nuclear_accident_risk(&self, id: &CountryId) -> i32 {
        (self.alarm_hazard(id) * 12 / 100).clamp(0, 95)
    }
    /// Hundredths of a percent a month.
    fn alarm_hazard(&self, id: &CountryId) -> i32 {
        let n = self.nuclear_nation(id);
        if !n.armed() {
            return 0;
        }
        let quality = n
            .legs
            .iter()
            .filter(|l| l.strength > 0)
            .map(|l| l.quality)
            .min()
            .unwrap_or(50);
        let calm = 8
            + n.authority.hazard()
            + (100 - n.warning) / 6
            + (100 - quality) / 6
            + if n.delegated { 25 } else { 0 }
            + if n.doctrine == NuclearDoctrine::LaunchOnWarning {
                20
            } else {
                0
            }
            + (self.st().tension - 30).max(0) / 2;
        calm * [1, 2, 5, 9][n.alert as usize]
    }
    pub(super) fn watch_for_false_alarms(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let hazard = self.alarm_hazard(id);
            if hazard == 0 || self.roll(&format!("nuclear-alarm:{}", id.0), 300_000) >= hazard {
                continue;
            }
            let Some(from) = self.nuclear_bogey(id) else {
                continue;
            };
            let confidence = 35 + self.roll(&format!("alarm-look:{}", id.0), 50);
            self.raise_nuclear_alarm(content, id, &from, confidence, None);
        }
    }
    /// The armed government they fear most.
    pub(super) fn nuclear_bogey(&self, id: &CountryId) -> Option<CountryId> {
        self.nu()
            .nations
            .iter()
            .filter(|(c, n)| *c != id && n.armed())
            .map(|(c, _)| c)
            .min_by_key(|c| (self.st().opinion(id, c), (*c).clone()))
            .cloned()
    }
    /// Screens show an attack. `flight` is set when it is real.
    pub fn raise_nuclear_alarm(
        &mut self,
        content: &Content,
        id: &CountryId,
        from: &CountryId,
        confidence: i32,
        flight: Option<u64>,
    ) {
        if id == &self.player {
            let text = format!(
                "{NUCLEAR_WARNING} the warning centre reports launches from {}. You have one day.",
                name(content, from)
            );
            self.event(id, true, text);
            self.add_nuclear_matter(
                NuclearMatterKind::Alarm {
                    from: from.clone(),
                    confidence,
                    flight,
                },
                2,
            );
            return;
        }
        if flight.is_some() {
            return;
        }
        // Another government's false alarm: almost always somebody has the nerve to wait.
        let n = self.nuclear_nation(id).clone();
        let rash = n.alert == NuclearAlert::Brink
            && n.doctrine == NuclearDoctrine::LaunchOnWarning
            && self.st().at_war(id, from)
            && self.st().tension >= 85;
        if rash && self.roll(&format!("alarm-panic:{}", id.0), 100) < 6 {
            self.carry_out_strike(
                content,
                id,
                from,
                NuclearStrike::Limited,
                NuclearLeg::Land,
                0,
            );
            return;
        }
        self.shift_tension(3);
        let text = format!(
            "{NUCLEAR_WARNING} for some minutes {} believed it was under attack from {}. An officer waited, and the screens cleared.",
            name(content, id),
            name(content, from)
        );
        let known = from == &self.player || self.coverage(&self.player.clone(), id) >= 40;
        if known {
            let player = self.player.clone();
            self.event(&player, false, text);
        }
    }
    pub(super) fn set_nuclear_alert(
        &mut self,
        content: &Content,
        id: &CountryId,
        alert: NuclearAlert,
    ) {
        let day = self.day;
        let n = self.nun_mut(id);
        let before = n.alert;
        if before == alert || !n.armed() {
            return;
        }
        n.alert = alert;
        n.alert_since = day;
        let step = alert as i32 - before as i32;
        self.shift_tension(if step > 0 { 3 * alert as i32 } else { 2 * step });
        let player = self.player.clone();
        let text = format!(
            "{} {} its nuclear forces to {}.",
            name(content, id),
            if step > 0 { "raises" } else { "lowers" },
            alert.label().to_lowercase()
        );
        self.event(&player, alert >= NuclearAlert::High && step > 0, text);
    }
    /// How far those under a promise of protection, and their enemies, believe it.
    pub fn umbrella_credibility(&self, by: &CountryId, ally: &CountryId) -> Acceptance {
        let n = self.nuclear_nation(by);
        let mut a = Acceptance::default();
        if !n.armed() {
            return a;
        }
        a.add("Size of the arsenal", 15 + n.total().min(60) / 3);
        a.add(
            "What survives a first strike",
            self.nuclear_survival(by) / 4,
        );
        a.add(
            format!("Declared doctrine: {}", n.declared.label().to_lowercase()),
            match n.declared {
                NuclearDoctrine::RetaliationOnly => -40,
                NuclearDoctrine::NoFirstUse => -6,
                NuclearDoctrine::Ambiguity => 6,
                NuclearDoctrine::FirstUse | NuclearDoctrine::LaunchOnWarning => 12,
            },
        );
        if n.policy.hosts.contains(&ally.0) {
            a.add("Weapons stationed on their soil", 14);
        }
        a.add("Trust in your word", self.trust(ally, by) / 4);
        if !self.st().has_pact(by, ally, Pact::Alliance) {
            a.add("No alliance behind the promise", -25);
        }
        a
    }
    /// The most believable protector of a country, with its credibility in percent.
    pub fn nuclear_protector(&self, id: &CountryId) -> Option<(CountryId, i32)> {
        self.strategy.as_ref()?;
        self.nu()
            .nations
            .iter()
            .filter(|(c, n)| *c != id && n.armed() && n.policy.umbrella.contains(id))
            .map(|(c, _)| {
                (
                    c.clone(),
                    self.umbrella_credibility(c, id).score().clamp(0, 95),
                )
            })
            .max_by_key(|(c, v)| (*v, std::cmp::Reverse(c.clone())))
    }
    /// Lasting mood at home and influence abroad that come from policy alone.
    /// Everything is measured against the arrangements a country opened with.
    pub fn nuclear_politics(&self, content: &Content, id: &CountryId) -> (i32, i32) {
        let n = self.nuclear_nation(id);
        let open = self.competitive_rule(content, id);
        let (mut mood, mut gain) = (0, 0);
        if n.armed() {
            if n.policy.purpose == NuclearPurpose::Standing {
                mood += if open { -1 } else { 1 };
                gain += 4;
            }
            if n.policy.purpose == NuclearPurpose::Abolition {
                mood += i32::from(open);
                gain += if n.disarming.is_some() || n.declared <= NuclearDoctrine::NoFirstUse {
                    5
                } else {
                    -2
                };
            }
            if n.delegated && open {
                mood -= 1;
            }
            if n.alert >= NuclearAlert::High {
                mood -= 1;
            }
        } else if n.renounced && n.policy.purpose == NuclearPurpose::Abolition {
            gain += 4;
        }
        gain += match n.policy.exports {
            NuclearExports::Loose => -4,
            NuclearExports::Ordinary | NuclearExports::Strict => 0,
        };
        let guests = self
            .nu()
            .nations
            .values()
            .filter(|x| x.policy.hosts.contains(&id.0))
            .count() as i32;
        // The hosts of 2000 had long made their peace with it.
        let old = i32::from(["DEU", "GBR"].contains(&id.0.as_str()));
        if open {
            mood -= (guests - old).max(0);
        }
        (mood, gain)
    }
}
