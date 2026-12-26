//! Read-only answers shared by the panel, the rules and the AI. Every gauge is
//! computed from the same list of signed reasons the player sees.
use super::*;

pub type Reasons = Vec<(String, i32)>;

/// Chances of the next review of a bill, in percent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BillOdds {
    pub advance: i32,
    pub debate: i32,
    pub stall: i32,
    pub reasons: Reasons,
    /// Net weight of supporters against opponents.
    pub backing: i32,
}
/// How one group would take a change of law.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupLeaning {
    pub group: GroupKind,
    pub clout: i32,
    pub lean: i32,
    pub governs: bool,
}
pub(super) fn total(reasons: &Reasons) -> i32 {
    reasons.iter().map(|(_, v)| v).sum()
}
struct Tally(Reasons);
impl Tally {
    /// Beyond a comfortable level, further good news counts for half.
    fn soften(&mut self, label: &str, level: i32) {
        self.add(label, -(total(&self.0) - level).max(0) * 3 / 5);
    }
    fn add(&mut self, label: impl Into<String>, value: i32) {
        if value != 0 {
            self.0.push((label.into(), value));
        }
    }
}
/// How well two groups share a cabinet table.
pub fn affinity(a: GroupKind, b: GroupKind) -> i32 {
    use GroupKind::*;
    match (a.min(b), a.max(b)) {
        (Business, Labour) => -6,
        (Security, Civic) | (Faith, Civic) => -5,
        (Business, Civic) | (Labour, Security) | (Professionals, Faith) => -3,
        (Farmers, Civic) | (Professionals, Security) | (CivilService, Civic) => -2,
        (Labour, Faith) | (Farmers, Professionals) => -1,
        (Business, Farmers | Security | Faith)
        | (Labour, Professionals)
        | (Farmers, Security | CivilService) => 1,
        (Labour, Farmers | CivilService) | (Professionals, CivilService) | (Security, Faith) => 2,
        (Business, Professionals)
        | (Labour, Civic)
        | (Farmers, Faith)
        | (Professionals, Civic)
        | (Security, CivilService) => 3,
        _ => 0,
    }
}
/// Bonus steps a group gives (positive) or takes (negative) at its current clout and mood.
pub fn group_weight(clout: i32, mood: i32) -> i32 {
    let size = match clout {
        ..=7 => 0,
        8..=15 => 1,
        16..=24 => 2,
        _ => 3,
    };
    size * match mood {
        ..=20 => -2,
        21..=35 => -1,
        36..=64 => 0,
        65..=79 => 1,
        _ => 2,
    }
}
/// What one bonus step from a group is worth.
pub fn group_effect(kind: GroupKind) -> (EffectKind, i32) {
    match kind {
        GroupKind::Business => (EffectKind::Income, 4),
        GroupKind::Professionals => (EffectKind::Income, 3),
        GroupKind::Labour | GroupKind::Farmers | GroupKind::Faith => (EffectKind::PublicMood, 1),
        GroupKind::Security => (EffectKind::Combat, 2),
        GroupKind::CivilService | GroupKind::Civic => (EffectKind::InfluenceGain, 3),
    }
}
pub fn mood_word(mood: i32) -> &'static str {
    match mood {
        ..=20 => "Furious",
        21..=35 => "Angry",
        36..=49 => "Uneasy",
        50..=64 => "Content",
        65..=79 => "Supportive",
        _ => "Devoted",
    }
}
/// Yearly and lasting effects of serious unrest.
pub fn unrest_effects(stage: UnrestStage) -> &'static [(EffectKind, i32)] {
    match stage {
        UnrestStage::Calm => &[],
        UnrestStage::Protests => &[(EffectKind::InfluenceGain, -4)],
        UnrestStage::Strikes => &[(EffectKind::Income, -18), (EffectKind::InfluenceGain, -12)],
        UnrestStage::Crisis => &[
            (EffectKind::Income, -45),
            (EffectKind::InfluenceGain, -25),
            (EffectKind::Combat, -5),
        ],
        UnrestStage::Uprising => &[
            (EffectKind::Income, -80),
            (EffectKind::InfluenceGain, -35),
            (EffectKind::Combat, -12),
        ],
    }
}
impl World {
    pub fn politics_of(&self, id: &CountryId) -> Option<&Polity> {
        self.strategy.as_ref()?.politics.countries.get(id)
    }
    /// The local name of an interest group.
    pub fn group_name(&self, id: &CountryId, kind: GroupKind) -> &'static str {
        opening(id).groups[kind as usize]
    }
    /// The household whose fortunes a group speaks for.
    fn living(&self, id: &CountryId, kind: GroupKind) -> i32 {
        let c = &self.countries[id];
        let of = |name: &str| {
            c.households
                .iter()
                .find(|h| h.id == name)
                .map_or(c.approval, |h| h.approval)
        };
        match kind {
            GroupKind::Business => of("owners"),
            GroupKind::Labour => of("workers"),
            GroupKind::Farmers => of("vulnerable"),
            GroupKind::Professionals | GroupKind::CivilService => of("public"),
            _ => c.approval,
        }
    }
    /// Why a group feels as it does. The total is where its approval is heading.
    pub fn group_reasons(&self, id: &CountryId, kind: GroupKind) -> Reasons {
        let p = self.polity(id);
        let c = &self.countries[id];
        let nation = self.nation(id);
        let mut t = Tally(vec![]);
        t.add("Starting point", 45);
        t.add(
            if p.governs(kind) {
                "Part of the government"
            } else {
                "Shut out of government"
            },
            if p.governs(kind) {
                10
            } else if p.clout()[kind as usize] >= 15 {
                -11
            } else {
                -7
            },
        );
        for s in p.statutes() {
            t.add(
                s.label(),
                engine::LAW_WEIGHT * p.felt(s, |s| s.stance(kind)),
            );
        }
        if let Some(b) = &p.bill {
            let lean = self.law_lean(id, kind, b.law);
            t.add(format!("Bill under way: {}", b.law.label()), 2 * lean);
        }
        t.add("Living conditions", (self.living(id, kind) - 50) / 3);
        t.add(
            "Daily lives of its followers",
            self.followers_mood(id, kind),
        );
        t.add("Respect for the government", (p.legitimacy - 50) / 8);
        match p.group(kind).leader.quality {
            GroupTrait::Loyalist => t.add("Loyalist leader", 8),
            GroupTrait::Critic => t.add("Critical leader", -6),
            _ => {}
        }
        t.add("War weariness", -nation.exhaustion / 6);
        if c.arrears.0 > 0 {
            t.add(
                "Unpaid state bills",
                match kind {
                    GroupKind::CivilService => -14,
                    GroupKind::Security | GroupKind::Business => -9,
                    _ => -4,
                },
            );
        }
        if p.emergency() {
            t.add(
                "State of emergency",
                match kind {
                    GroupKind::Security => 6,
                    GroupKind::Civic => -12,
                    GroupKind::Labour | GroupKind::Professionals => -6,
                    _ => -2,
                },
            );
        }
        for m in p.remembered(MemoryTopic::Group(kind)) {
            t.add(m.reason.clone(), m.amount);
        }
        t.add(
            "Against what people are used to",
            self.custom_mood(id, kind),
        );
        t.soften("Rising expectations", 65);
        t.0
    }
    /// Where legitimacy is heading and why.
    pub fn legitimacy_reasons(&self, id: &CountryId) -> Reasons {
        let p = self.polity(id);
        let c = &self.countries[id];
        let clout = p.clout();
        let mut t = Tally(vec![]);
        let elected = p.regime.competitive();
        t.add(
            if elected {
                "Holding office"
            } else {
                "Holding power"
            },
            if elected { 14 } else { 13 },
        );
        let share: i32 = p.coalition.iter().map(|k| clout[*k as usize]).sum();
        t.add(format!("{share}% of clout in government"), share / 2);
        let years = (self.day.units() - p.office_since.units()) as i32 / 365;
        t.add(
            "Years in office",
            -(years * if elected { 2 } else { 1 }).min(if elected { 14 } else { 8 }),
        );
        let mut bond = 0;
        for (i, a) in p.coalition.iter().enumerate() {
            for b in &p.coalition[i + 1..] {
                bond += affinity(*a, *b);
            }
        }
        t.add(
            if bond < 0 {
                "Coalition pulls apart"
            } else {
                "Coalition pulls together"
            },
            bond.clamp(-20, 10),
        );
        t.add(
            "Crowded cabinet",
            -4 * (p.coalition.len() as i32 - 3).max(0),
        );
        for s in p.statutes() {
            t.add(s.label(), p.felt(s, |s| s.definition().legitimacy));
        }
        t.add(
            "Public approval",
            (c.approval - 50) / if elected { 2 } else { 4 },
        );
        if elected {
            let seats: i32 = c
                .coalition
                .iter()
                .filter_map(|party| c.seats.get(party))
                .map(|v| i32::from(*v))
                .sum();
            t.add("Seats in the chamber", ((seats - 50) / 2).clamp(-10, 8));
            if p.laws[&LawCategory::Ballot] == Statute::ApprovedLists {
                t.add("Elections nobody believes", -8);
            }
        } else {
            t.add("Control of the state", (p.order() / 2).min(10));
            t.add("Loyalty of the inner circle", (p.loyalty - 50) / 4);
            t.add("Succession", (p.succession - 50) / 5);
        }
        for (label, v) in self.electoral_reasons(id) {
            t.add(label, v);
        }
        t.add("Old grievances", -opening(id).grievances / 2);
        if p.transition.is_some() {
            t.add("Provisional government", -10);
        }
        if p.upheaval.is_some() {
            t.add("Authority openly defied", -10);
        }
        if p.emergency() {
            t.add("State of emergency", if elected { -8 } else { -3 });
        }
        for m in p.remembered(MemoryTopic::Legitimacy) {
            t.add(m.reason.clone(), m.amount);
        }
        t.soften("Rising expectations", 62);
        t.0
    }
    /// Where unrest is heading and why.
    pub fn unrest_reasons(&self, id: &CountryId) -> Reasons {
        let p = self.polity(id);
        let c = &self.countries[id];
        let clout = p.clout();
        let mut t = Tally(vec![]);
        t.add("Everyday friction", 6);
        t.add("Old grievances", opening(id).grievances);
        t.add(
            if c.approval < 48 {
                "Low approval"
            } else {
                "Popular government"
            },
            if c.approval < 48 {
                (48 - c.approval) * 3 / 4
            } else {
                -(c.approval - 56).max(0) / 3
            },
        );
        t.add(
            if p.legitimacy < 50 {
                "Weak legitimacy"
            } else {
                "Accepted government"
            },
            if p.legitimacy < 50 {
                (50 - p.legitimacy) / 2
            } else {
                -(p.legitimacy - 60).max(0) / 6
            },
        );
        for g in &p.groups {
            let anger = clout[g.kind as usize] * (42 - g.mood).max(0) / 50;
            t.add(format!("{} angry", self.group_name(id, g.kind)), anger);
        }
        for m in &p.movements {
            t.add(
                format!("Movement: {}", movement_title(m)),
                m.support * m.radicalism * self.movement_step(id, m.id).weight() / 12_500,
            );
        }
        t.add("Radicals against loyalists", self.social_heat(id));
        if c.report.energy_coverage > 0 || c.report.food_coverage > 0 {
            let short = (97 - c.report.energy_coverage.min(c.report.food_coverage)).max(0) / 2;
            t.add("Shortages", short.min(25));
        }
        if c.arrears.0 > 0 {
            t.add("Unpaid state bills", 8);
        }
        t.add("War weariness", self.nation(id).exhaustion / 5);
        t.add("Policing and control", -p.order() / 3);
        if p.emergency() {
            t.add("State of emergency", -14);
        }
        for m in p.remembered(MemoryTopic::Unrest) {
            t.add(m.reason.clone(), m.amount);
        }
        if id == &self.player {
            let sum = total(&t.0).max(0);
            match self.st().difficulty {
                Difficulty::Relaxed => t.add("Relaxed difficulty", -sum / 4),
                Difficulty::Ruthless => t.add("Ruthless difficulty", sum / 6),
                Difficulty::Standard => {}
            }
        }
        t.0
    }
    /// Where the loyalty of the inner circle is heading and why.
    pub fn loyalty_reasons(&self, id: &CountryId) -> Reasons {
        let p = self.polity(id);
        let c = &self.countries[id];
        let mut t = Tally(vec![]);
        t.add("Shared interests", 48);
        let mood: i32 = p.coalition.iter().map(|k| p.group(*k).mood).sum::<i32>()
            / p.coalition.len().max(1) as i32;
        t.add("Mood of the ruling groups", (mood - 50) / 2);
        t.add("Legitimacy", (p.legitimacy - 50) / 4);
        t.add("Elite support", (c.elite_support - 55) / 4);
        if p.laws[&LawCategory::Army] == Statute::PoliticalArmy {
            t.add("Politically controlled army", 5);
        }
        for m in p.remembered(MemoryTopic::Loyalty) {
            t.add(m.reason.clone(), m.amount);
        }
        t.0
    }
    pub fn law_in_force(&self, id: &CountryId, category: LawCategory) -> Statute {
        self.polity(id).law(category)
    }
    /// Who gains and who loses if this law replaces the one in force.
    pub fn law_leanings(&self, id: &CountryId, law: Statute) -> Vec<GroupLeaning> {
        let p = self.polity(id);
        let current = p.law(law.category());
        let clout = p.clout();
        GroupKind::ALL
            .iter()
            .map(|k| GroupLeaning {
                group: *k,
                clout: clout[*k as usize],
                lean: {
                    let own = self.law_lean(id, *k, law);
                    // The mood of the times decides for those without a firm view.
                    let pull = if own.abs() <= 1 && swings(*k) {
                        (p.climate.pull(law) - p.climate.pull(current)).signum()
                    } else {
                        0
                    };
                    (own + pull).clamp(-3, 3)
                },
                governs: p.governs(*k),
            })
            .collect()
    }
    /// Lasting effects gained or lost when this law replaces the one in force.
    pub fn law_change(&self, id: &CountryId, law: Statute) -> Vec<Effect> {
        let mut sums: BTreeMap<EffectKind, i32> = BTreeMap::new();
        for (sign, s) in [(1, law), (-1, self.polity(id).law(law.category()))] {
            for (kind, v) in s.definition().effects {
                *sums.entry(*kind).or_default() += sign * v;
            }
        }
        sums.into_iter()
            .filter(|(_, v)| *v != 0)
            .map(|(kind, amount)| Effect {
                kind,
                amount,
                days: None,
                target: None,
            })
            .collect()
    }
    pub fn review_days(&self, id: &CountryId) -> u32 {
        if self.polity(id).regime.competitive() {
            21
        } else {
            18
        }
    }
    /// Chances at the next review of the bill under way.
    pub fn bill_odds(&self, id: &CountryId) -> Option<BillOdds> {
        let b = self.polity(id).bill.as_ref()?;
        if b.decree {
            return Some(BillOdds {
                advance: 100,
                reasons: vec![("Signed by decree".into(), 100)],
                ..Default::default()
            });
        }
        let stage = self.bill_stage(id, b);
        Some(self.stage_odds(id, b, &stage))
    }
    /// Chances per review in drafting and committee if this law were proposed today.
    pub fn law_odds(&self, id: &CountryId, law: Statute) -> BillOdds {
        self.odds(id, &Bill::new(law, self.day, self.day))
    }
    /// Reviews in drafting and committee, where groups rather than benches weigh in.
    pub(super) fn odds(&self, id: &CountryId, b: &Bill) -> BillOdds {
        let law = b.law;
        let p = self.polity(id);
        let has = |c: BillClause| b.clauses.contains(&c);
        let (mut friends, mut foes) = (0, 0);
        for l in self.law_leanings(id, law) {
            if l.lean > 0 {
                friends += l.clout * l.lean * if l.governs { 150 } else { 100 } / 100;
            } else if l.lean < 0 && !has(BillClause::Exempt(l.group)) {
                let zeal = match p.group(l.group).leader.quality {
                    GroupTrait::Pragmatist => 50,
                    GroupTrait::Hardliner => 150,
                    _ => 100,
                };
                let zeal = if l.governs { zeal * 3 / 2 } else { zeal };
                let zeal = if has(BillClause::Sunset) {
                    zeal * 2 / 3
                } else {
                    zeal
                };
                let zeal = if has(BillClause::Enforced) {
                    zeal * 5 / 4
                } else {
                    zeal
                };
                foes += l.clout * -l.lean * zeal / 100 / if b.compromise { 2 } else { 1 };
            }
        }
        let mut t = Tally(vec![]);
        t.add("Ordinary business", 34);
        t.add("Groups in favour", (friends / 5).min(35));
        t.add("Groups against", -(foes / 5).min(40));
        t.add("Legitimacy", (p.legitimacy - 50) / 3);
        t.add("Momentum", b.momentum);
        if law.category() == LawCategory::Rule {
            t.add("Constitutions resist change", -12);
        }
        if p.programme
            .is_some_and(|k| k.definition().laws.contains(&law))
        {
            t.add("Part of the programme", 6);
        }
        if has(BillClause::Phased) {
            t.add("It starts slowly", 5);
        }
        if has(BillClause::PoisonPill) {
            t.add("Wrecking amendment", -10);
        }
        let years = p.law_years(law.category(), self.day);
        t.add(
            "The old law has lost support",
            ((years - WEAR_YEARS) * 2).clamp(0, 10),
        );
        if !p.regime.competitive() {
            t.add("Control of the chamber", (p.order() / 2).min(10));
        }
        if p.unrest >= 40 {
            t.add("Disorder outside", -6);
        }
        let advance = total(&t.0).clamp(5, 95);
        let backing = friends - foes;
        let stall = (24 - backing / 8 - (p.legitimacy - 50) / 4 + 3 * b.stalls - b.momentum / 3)
            .clamp(4, 70)
            .min(100 - advance);
        BillOdds {
            advance,
            debate: 100 - advance - stall,
            stall,
            reasons: t.0,
            backing,
        }
    }
    /// Chance that a national vote on the bill under way succeeds.
    pub fn referendum_reasons(&self, id: &CountryId, law: Statute) -> Reasons {
        let p = self.polity(id);
        let mut t = Tally(vec![("An even split".into(), 50)]);
        t.add("Public approval", (self.countries[id].approval - 50) / 2);
        let feeling: i32 = self
            .law_leanings(id, law)
            .iter()
            .map(|l| l.clout * l.lean)
            .sum();
        t.add("How groups will campaign", (feeling / 6).clamp(-25, 25));
        t.add("Legitimacy", (p.legitimacy - 50) / 5);
        t.0
    }
    /// Chance that the government survives the upheaval at its deadline.
    pub fn upheaval_reasons(&self, id: &CountryId) -> Reasons {
        let p = self.polity(id);
        let Some(u) = &p.upheaval else {
            return vec![];
        };
        let mut t = Tally(vec![("The state still stands".into(), 45)]);
        t.add("Legitimacy", (p.legitimacy - 35) / 2);
        t.add("Policing and control", (p.order() / 2).min(12));
        t.add(
            "Mood of the security services",
            (p.group(GroupKind::Security).mood - 50) / 3,
        );
        if !p.regime.competitive() {
            t.add("Loyalty of the inner circle", (p.loyalty - 50) / 4);
        }
        t.add("Anger in the streets", -(p.unrest - 60).max(0) / 2);
        for (answer, label, v) in [
            (UpheavalAnswer::Negotiate, "Talks with moderates", 15),
            (UpheavalAnswer::Resist, "Loyal units in the capital", 20),
        ] {
            if u.answers.contains(&answer) {
                t.add(label, v);
            }
        }
        if p.emergency() {
            t.add("State of emergency", 6);
        }
        t.0
    }
    pub fn upheaval_odds(&self, id: &CountryId) -> i32 {
        total(&self.upheaval_reasons(id)).clamp(5, 95)
    }
    /// Days of warning left before a crisis or a plot can become an attempt on the state.
    pub fn breaking_point(&self, id: &CountryId) -> Option<(UpheavalKind, u32)> {
        let p = self.politics_of(id)?;
        if p.upheaval.is_some() || p.rest_until > self.day {
            return None;
        }
        let left = |since: CampaignDay| {
            CRISIS_WARNING_DAYS.saturating_sub(self.day.units() - since.units())
        };
        let crisis = p.crisis_since.map(|d| (UpheavalKind::Revolution, left(d)));
        let plot = p.plot_since.map(|d| (UpheavalKind::Coup, left(d)));
        match (crisis, plot) {
            (Some(a), Some(b)) => Some(if b.1 <= a.1 { b } else { a }),
            (a, b) => a.or(b),
        }
    }
    /// The system of rule a successful uprising or coup would bring; `None` keeps it.
    pub fn upheaval_target(&self, id: &CountryId) -> Option<Regime> {
        let p = self.politics_of(id)?;
        let u = p.upheaval.as_ref()?;
        let target = match u.kind {
            UpheavalKind::Coup => match p.regime {
                Regime::Military | Regime::Personalist => return None,
                _ => Regime::Military,
            },
            UpheavalKind::Revolution => match (u.leader, &p.regime) {
                (_, r) if r.competitive() => return None,
                // Whoever rises against reform wants the old system without the reformers.
                (leader, _) if self.resists_overhaul(id, leader) => return None,
                // Whoever wants the reform to go further carries it out.
                _ if self.prepared_opening(id).is_some() => self.prepared_opening(id)?,
                (GroupKind::Faith, Regime::Theocracy) => return None,
                (GroupKind::Faith, _) => Regime::Theocracy,
                (
                    GroupKind::Labour | GroupKind::Farmers,
                    Regime::Military | Regime::Personalist | Regime::AbsoluteMonarchy,
                ) if p.law(LawCategory::Economy) == Statute::FreeMarket
                    || p.group(GroupKind::Civic).power < p.group(GroupKind::Labour).power / 2 =>
                {
                    Regime::SingleParty
                }
                _ => Regime::Presidential,
            },
        };
        (target != p.regime).then_some(target)
    }
}
/// Plain title of what a movement asks for.
pub fn movement_title(m: &PopularMovement) -> String {
    if m.defending {
        format!("Keep {}", lower(m.law.label()))
    } else {
        format!("Demand {}", lower(m.law.label()))
    }
}
pub(super) fn lower(label: &str) -> String {
    let mut chars = label.chars();
    chars
        .next()
        .map(|c| c.to_lowercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}
