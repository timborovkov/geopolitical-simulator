//! What happens to a law after it passes: it takes hold slowly, is obeyed to a
//! degree, is fought in court or in the corridors, runs out, wears out and is
//! repealed by the next government.
use super::engine::law_key;
use super::views::{lower, total};
use super::*;

/// Optional wording agreed while a bill is under way.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum BillClause {
    /// The law lapses after five years unless it is renewed.
    Sunset,
    /// One opposed group is let off.
    Exempt(GroupKind),
    /// Inspectors, deadlines and fines.
    Enforced,
    /// Starts slowly, so fewer people panic.
    Phased,
    /// Opponents' amendment meant to make the law unworkable.
    PoisonPill,
    /// Signed by the president alone; the next one can undo it.
    Executive,
    /// A court or council cut the law back.
    Narrowed,
}
impl BillClause {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sunset => "Five-year limit",
            Self::Exempt(_) => "Exemption",
            Self::Enforced => "Inspectors",
            Self::Phased => "Gradual start",
            Self::PoisonPill => "Wrecking amendment",
            Self::Executive => "Executive order",
            Self::Narrowed => "Cut back on appeal",
        }
    }
    /// Points on where enforcement settles.
    pub(super) fn grip(self) -> i32 {
        match self {
            Self::Sunset => -4,
            Self::Exempt(_) => -12,
            Self::Enforced => 15,
            Self::Phased => 0,
            Self::PoisonPill => -18,
            Self::Executive => -12,
            Self::Narrowed => -25,
        }
    }
}
/// Clauses one bill can carry besides an opponent's.
pub const MAX_CLAUSES: usize = 3;
pub const SUNSET_DAYS: u32 = 1826;
/// How long before it lapses a law can be renewed.
pub const LAW_RENEWAL_DAYS: u32 = 365;
/// Years after which people start to blame a law for whatever goes wrong.
pub const WEAR_YEARS: i32 = 8;

/// A law passed during the campaign and how far it has taken hold.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rollout {
    pub law: Statute,
    /// The law it replaced, still obeyed where the new one is not.
    pub old: Statute,
    pub since: CampaignDay,
    /// Percent of the country where the law works as written.
    pub level: i32,
    pub clauses: Vec<BillClause>,
    pub until: Option<CampaignDay>,
}
political_enum!(
    /// Who can still stop a law that has passed.
    ChallengeKind {
        Court => "Court challenge", Bargaining => "Elite bargaining",
        Palace => "Intrigue at court", Clerics => "Clerical veto", Officers => "Officers' objection",
    }
);
political_enum!(ChallengeAnswer { Defend => "Defend the law", Settle => "Settle quietly" });
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Challenge {
    pub kind: ChallengeKind,
    pub law: Statute,
    pub leader: GroupKind,
    pub started: CampaignDay,
    pub deadline: CampaignDay,
    pub defended: bool,
}
pub const CHALLENGE_DAYS: u32 = 120;

impl ChallengeKind {
    pub fn of(regime: &Regime) -> Self {
        match regime {
            Regime::SingleParty | Regime::Personalist => Self::Bargaining,
            Regime::AbsoluteMonarchy => Self::Palace,
            Regime::Theocracy => Self::Clerics,
            Regime::Military => Self::Officers,
            _ => Self::Court,
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Court => "Judges will decide whether the law stands, shrinks or falls.",
            Self::Bargaining => {
                "Nobody says no. The files simply stop moving until a price is agreed."
            }
            Self::Palace => "Relatives and courtiers ask for a private audience about it.",
            Self::Clerics => "Senior clerics doubt that the law agrees with doctrine.",
            Self::Officers => "Commanders say the law cannot be carried out in their districts.",
        }
    }
}
impl Polity {
    /// How far the law in a field is obeyed. Laws older than the campaign are settled.
    pub fn enforced(&self, category: LawCategory) -> i32 {
        self.rollouts.get(&category).map_or(100, |r| r.level)
    }
    /// A law value as people feel it. In the modern fields only change counts.
    pub(super) fn felt(&self, law: Statute, value: impl Fn(Statute) -> i32) -> i32 {
        value(law) - self.customs.get(&law.category()).map_or(0, |l| value(*l))
    }
    /// Whole years the law in a field has been in force during the campaign.
    pub(super) fn law_years(&self, category: LawCategory, day: CampaignDay) -> i32 {
        let since = self
            .rollouts
            .get(&category)
            .map_or(self.opened, |r| r.since);
        ((day.units() - since.units()) / 365) as i32
    }
    /// Lasting effects of the laws in force, in hundredths, before the opening is taken off.
    pub(super) fn law_effects(&self, mut add: impl FnMut(EffectKind, i32)) {
        for (category, s) in &self.laws {
            let r = self.rollouts.get(category);
            let level = r.map_or(100, |r| r.level);
            let phasing = self.phasing.contains_key(category);
            for (kind, v) in s.definition().effects {
                let v = if phasing && *v > 0 { v * 50 } else { v * 100 };
                add(*kind, v * level / 100);
            }
            for (kind, v) in r.map_or(&[][..], |r| r.old.definition().effects) {
                add(*kind, v * (100 - level));
            }
        }
        for programme in &self.programmes_done {
            if self.programme_active(*programme) {
                for (kind, v) in programme.definition().bonus {
                    add(*kind, v * 100);
                }
            }
        }
    }
}
impl World {
    /// Where enforcement of the law in a field is heading and why.
    pub fn enforcement_reasons(&self, id: &CountryId, category: LawCategory) -> Reasons {
        let p = self.polity(id);
        let law = p.law(category);
        let mut out: Reasons = vec![];
        let mut add = |label: String, v: i32| {
            if v != 0 {
                out.push((label, v));
            }
        };
        add("Written into the books".into(), 55);
        let c = &self.countries[id];
        add("Capable administration".into(), (c.administration - 55) / 2);
        add("Respect for the government".into(), (p.legitimacy - 50) / 4);
        let clout = p.clout();
        let old = p.rollouts.get(&category).map_or(law, |r| r.old);
        let (mut with, mut against) = (0, 0);
        for k in GroupKind::ALL {
            let lean = law.stance(*k) - old.stance(*k);
            let weight = clout[*k as usize] * lean.clamp(-3, 3);
            if weight > 0 {
                with += weight;
            } else {
                against -= weight;
            }
        }
        add("Groups that make it work".into(), (with / 8).min(15));
        add("Groups that look away".into(), -(against / 6).min(22));
        add(
            "Officials' own view".into(),
            4 * (law.stance(GroupKind::CivilService) - old.stance(GroupKind::CivilService))
                .clamp(-2, 2),
        );
        for clause in p.rollouts.get(&category).iter().flat_map(|r| &r.clauses) {
            add(clause.label().into(), clause.grip());
        }
        for helper in p.helpers(law) {
            add(format!("Helped by {}", lower(helper.label())), 8);
        }
        if let Some(t) = p.undermined(law) {
            add(
                format!("Lost its footing: {}", lower(&any_of(t.others))),
                -25,
            );
        }
        if category != LawCategory::Integrity {
            match p.law(LawCategory::Integrity) {
                Statute::WatchdogAgency | Statute::DisciplineInspectors => {
                    add("Fewer bribes".into(), 6);
                }
                Statute::QuietFavours => add("Inspectors can be bought".into(), -8),
                _ => {}
            }
        }
        add("Disorder".into(), -(p.unrest - 30).max(0) / 3);
        add("What the state can carry out".into(), self.grip_bonus(id));
        out
    }
    pub(super) fn enforcement_target(&self, id: &CountryId, category: LawCategory) -> i32 {
        total(&self.enforcement_reasons(id, category)).clamp(5, 100)
    }
    /// Percentage points a law gains each month until it has settled.
    pub(super) fn rollout_pace(&self, id: &CountryId, r: &Rollout) -> i32 {
        let pace = 3 + self.countries[id].administration / 20;
        if r.clauses.contains(&BillClause::Phased) {
            pace / 2
        } else if r.clauses.contains(&BillClause::Enforced) {
            pace + 3
        } else {
            pace
        }
    }
    /// Months until a law stops gaining ground, for the panel.
    pub fn rollout_months(&self, id: &CountryId, category: LawCategory) -> Option<i32> {
        let r = self.polity(id).rollouts.get(&category)?;
        let gap = self.enforcement_target(id, category) - r.level;
        (gap > 0).then(|| (gap + self.rollout_pace(id, r) - 1) / self.rollout_pace(id, r))
    }
    pub(super) fn laws_monthly(&mut self, content: &Content, id: &CountryId) {
        let fields: Vec<LawCategory> = self.polity(id).rollouts.keys().copied().collect();
        for category in fields {
            let target = self.enforcement_target(id, category);
            let r = &self.polity(id).rollouts[&category];
            let pace = self.rollout_pace(id, r);
            let before = r.level;
            let next = before + (target - before).clamp(-4, pace);
            let r = self
                .polity_mut(id)
                .rollouts
                .get_mut(&category)
                .expect("rollout");
            r.level = next;
            if before < 60 && next >= 60 {
                let text = format!("{} now works in most of the country.", r.law.label());
                self.record_politics(id, false, text);
            }
        }
        if (self.day.units() / 30).is_multiple_of(3) {
            let p = self.polity_mut(id);
            p.floor_time = (p.floor_time + 1).min(MAX_FLOOR_TIME);
        }
        self.turn_climate(id);
        self.review_programme(content, id);
        self.table_side_bill(id);
    }
    pub(super) fn laws_daily(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let due: Vec<LawCategory> = self
            .polity(id)
            .rollouts
            .iter()
            .filter(|(_, r)| r.until.is_some_and(|d| d <= day))
            .map(|(c, _)| *c)
            .collect();
        for category in due {
            let law = self.polity(id).law(category);
            self.revert_law(content, id, category, "Its time ran out");
            self.record_politics(
                id,
                true,
                format!("{} lapses. Nobody renewed it.", law.label()),
            );
        }
        // Houses can be merged or abolished while a bill is under way.
        if let Some(b) = &self.polity(id).bill {
            let last = self.bill_route(id, b).len() - 1;
            if usize::from(b.phase) > last {
                self.polity_mut(id).bill.as_mut().expect("bill").phase = last as u8;
            }
        }
        self.settle_law_challenge(content, id);
        self.review_side_bill(content, id);
    }
    /// Put the law of a field in force and start its long way into daily life.
    pub(in crate::strategy) fn install_law(
        &mut self,
        id: &CountryId,
        law: Statute,
        clauses: Vec<BillClause>,
    ) {
        let day = self.day;
        let p = self.polity_mut(id);
        let category = law.category();
        let old = p.laws.insert(category, law).expect("law in force");
        let until = clauses
            .contains(&BillClause::Sunset)
            .then(|| CampaignDay::new(day.units() + SUNSET_DAYS));
        p.rollouts.insert(
            category,
            Rollout {
                law,
                old,
                since: day,
                level: 10,
                clauses,
                until,
            },
        );
        p.challenge.take_if(|c| c.law.category() == category);
        // A court or a new government may bring back the very law a bill asks for.
        p.side_bill.take_if(|b| b.law == law);
        if p.bill.take_if(|b| b.law == law).is_some() {
            let text = format!("{} is in force again, so its bill lapses.", law.label());
            self.record_politics(id, false, text);
        }
    }
    /// Undo a law and bring back the one before it.
    pub(super) fn revert_law(
        &mut self,
        content: &Content,
        id: &CountryId,
        category: LawCategory,
        reason: &str,
    ) {
        let Some(r) = self.polity(id).rollouts.get(&category).cloned() else {
            return;
        };
        if r.old.suits(&self.polity(id).regime).is_err() || r.old == r.law {
            self.polity_mut(id)
                .rollouts
                .get_mut(&category)
                .expect("rollout")
                .until = None;
            return;
        }
        for l in self.law_leanings(id, r.old) {
            if l.lean.abs() >= 2 {
                self.group_remember(
                    id,
                    MemoryTopic::Group(l.group),
                    2 * l.lean,
                    540,
                    &format!("{reason}: {}", r.law.label()),
                );
            }
        }
        self.install_law(id, r.old, vec![]);
        // Officials remember the old forms.
        let p = self.polity_mut(id);
        p.phasing.remove(&category);
        p.rollouts.get_mut(&category).expect("rollout").level = (100 - r.level).max(40);
        self.prune_movements(id);
        self.refresh_effects(content, id);
    }

    // ---- Those who can still stop it ------------------------------------------------

    /// How likely it is that somebody contests a law once it passes, in percent.
    pub fn challenge_risk(&self, id: &CountryId, law: Statute, decree: bool) -> i32 {
        let p = self.polity(id);
        let foes: i32 = self
            .law_leanings(id, law)
            .iter()
            .filter(|l| l.lean < 0)
            .map(|l| l.clout * -l.lean)
            .sum();
        let conflict = self.conflict_risk(id, law);
        if foes < 12 {
            return conflict;
        }
        let base = match p.law(LawCategory::Courts) {
            _ if !p.regime.competitive() => 4 + (55 - p.loyalty).max(0) / 2,
            Statute::ConstitutionalCourt => 18,
            Statute::IndependentCourts => 8,
            _ => return conflict,
        };
        (base
            + foes / 5
            + if decree { 15 } else { 0 }
            + if p.regime.competitive() && law.repressive() {
                20
            } else {
                0
            })
        .clamp(0, 70)
        .max(conflict)
    }
    pub(super) fn start_challenge(&mut self, id: &CountryId, bill: &Bill, risk: i32) {
        let law = bill.law;
        if self.polity(id).challenge.is_some()
            || self.roll(&format!("challenge:{}", id.0), 100) >= risk
        {
            return;
        }
        let p = self.polity(id);
        let old = p.rollouts[&law.category()].old;
        let clout = p.clout();
        let Some(leader) = GroupKind::ALL
            .iter()
            .copied()
            .filter(|k| {
                self.law_taste(id, *k, law) < self.law_taste(id, *k, old)
                    && !bill.clauses.contains(&BillClause::Exempt(*k))
            })
            .max_by_key(|k| {
                (
                    clout[*k as usize]
                        * (self.law_taste(id, *k, old) - self.law_taste(id, *k, law)),
                    std::cmp::Reverse(*k),
                )
            })
        else {
            return;
        };
        let kind = ChallengeKind::of(&p.regime);
        let day = self.day;
        self.polity_mut(id).challenge = Some(Challenge {
            kind,
            law,
            leader,
            started: day,
            deadline: CampaignDay::new(day.units() + CHALLENGE_DAYS),
            defended: false,
        });
        let who = self.group_name(id, leader);
        self.record_politics(
            id,
            true,
            format!(
                "{} against {}. Behind it: {who}.",
                kind.label(),
                lower(law.label())
            ),
        );
    }
    /// Chance that the contested law survives untouched.
    pub fn challenge_reasons(&self, id: &CountryId) -> Reasons {
        let p = self.polity(id);
        let Some(c) = &p.challenge else {
            return vec![];
        };
        let mut out: Reasons = vec![("The law has passed".into(), 55)];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        add("Legitimacy", (p.legitimacy - 50) / 3);
        if c.kind == ChallengeKind::Court {
            if p.has(Statute::ConstitutionalCourt) {
                add("A bold constitutional court", -10);
            }
            if self.law_conflict(id, c.law).is_some() {
                add("It breaks the constitution", -35);
            } else if c.law.repressive() {
                add("It limits basic rights", -18);
            }
        } else {
            add("Loyalty of the inner circle", (p.loyalty - 50) / 2);
            if pillar(&p.regime) == Some(c.leader) {
                add("The state's own people object", -15);
            }
        }
        if p.rollouts
            .get(&c.law.category())
            .is_some_and(|r| r.clauses.contains(&BillClause::Executive))
        {
            add("Signed without the legislature", -15);
        }
        add("Clout of its opponents", -p.clout()[c.leader as usize] / 3);
        if c.defended {
            add("The government's best people on the case", 20);
        }
        out
    }
    pub fn challenge_odds(&self, id: &CountryId) -> i32 {
        total(&self.challenge_reasons(id)).clamp(5, 95)
    }
    fn settle_law_challenge(&mut self, content: &Content, id: &CountryId) {
        let Some(c) = self.polity(id).challenge.clone() else {
            return;
        };
        if !self.polity(id).has(c.law) {
            self.polity_mut(id).challenge = None;
            return;
        }
        if c.deadline > self.day {
            return;
        }
        let odds = self.challenge_odds(id);
        let roll = self.roll(&format!("challenge:end:{}", id.0), 100);
        self.polity_mut(id).challenge = None;
        let title = c.law.label();
        let place = super::super::views::name(content, id);
        let court = c.kind == ChallengeKind::Court;
        if roll < odds {
            self.group_remember(id, MemoryTopic::Legitimacy, 3, 365, "The law was upheld");
            let text = if court {
                format!("The judges uphold {}.", lower(title))
            } else {
                format!("The objections to {} fall silent.", lower(title))
            };
            self.record_politics(id, true, text);
        } else if roll < odds + (100 - odds) / 2 {
            let r = self
                .polity_mut(id)
                .rollouts
                .get_mut(&c.law.category())
                .expect("rollout");
            if !r.clauses.contains(&BillClause::Narrowed) {
                r.clauses.push(BillClause::Narrowed);
                r.clauses.sort_unstable();
            }
            let text = if court {
                format!("The judges cut {} back to its bare bones.", lower(title))
            } else {
                format!("{title} stays in force, on paper. Large parts are quietly ignored.")
            };
            self.record_politics(id, true, text);
        } else {
            self.revert_law(content, id, c.law.category(), "Struck down");
            self.group_remember(id, MemoryTopic::Legitimacy, -5, 365, "A law struck down");
            let days = FAILED_LAW_REST_DAYS;
            self.set_politics_cooldown(id, law_key(c.law.category()), days);
            let text = if court {
                format!("The judges strike down {}.", lower(title))
            } else {
                format!("{title} is withdrawn. The objectors outweighed the leader.")
            };
            self.record_politics(id, true, text);
            self.world_politics(id, &format!("{} is overturned in {place}.", title));
        }
    }
    /// A new elected government undoes orders its predecessor signed alone.
    pub(super) fn reverse_orders(&mut self, content: &Content, id: &CountryId) {
        let undo: Vec<LawCategory> = self
            .polity(id)
            .rollouts
            .iter()
            .filter(|(_, r)| r.clauses.contains(&BillClause::Executive))
            .map(|(c, r)| (*c, r.old))
            .filter(|(_, old)| {
                self.law_leanings(id, *old)
                    .iter()
                    .filter(|l| l.governs)
                    .map(|l| l.clout * l.lean)
                    .sum::<i32>()
                    > 0
            })
            .map(|(c, _)| c)
            .collect();
        for category in undo {
            let law = self.polity(id).law(category);
            self.revert_law(content, id, category, "Order revoked");
            self.record_politics(
                id,
                true,
                format!(
                    "The new government revokes an order: {}.",
                    lower(law.label())
                ),
            );
        }
    }
    pub(super) fn law_life_valid(&self, p: &Polity) -> bool {
        let day = self.day;
        p.rollouts.iter().all(|(c, r)| {
            p.laws.get(c) == Some(&r.law)
                && r.old.category() == *c
                && (0..=100).contains(&r.level)
                && r.since <= day
                && r.clauses.windows(2).all(|w| w[0] < w[1])
                && r.until.is_none_or(|d| d > day)
        }) && p
            .customs
            .iter()
            .all(|(c, l)| c.modern() && l.category() == *c)
            && p.customs.len() == LawCategory::ALL.iter().filter(|c| c.modern()).count()
            && p.challenge
                .as_ref()
                .is_none_or(|c| c.deadline > day && c.started <= day)
            && (0..=MAX_FLOOR_TIME).contains(&p.floor_time)
            && p.climate_since <= day
            && p.programmes_done.windows(2).all(|w| w[0] < w[1])
            && p.programme.is_none_or(|k| !p.programmes_done.contains(&k))
            && p.divisions.len() <= DIVISIONS
            && p.side_bill
                .as_ref()
                .is_none_or(|b| b.next > day && !p.has(b.law))
    }
}
