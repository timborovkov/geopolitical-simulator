//! What a sanctions package is, why it was imposed, and what would end it.
use super::super::views::{name, target_name};
use super::*;

simple_enum!(
    /// One thing a government can deny another.
    SanctionMeasure {
        Travel => "Travel and asset bans", Arms => "Arms embargo",
        Technology => "Technology controls", Finance => "Financial sanctions",
        Energy => "Energy embargo", FullTrade => "Full trade ban",
    }
);
impl SanctionMeasure {
    pub fn about(self) -> &'static str {
        match self {
            Self::Travel => "Officials cannot travel or reach their accounts. Unsettles elites.",
            Self::Arms => "No arms either way. Their procurement suffers.",
            Self::Technology => {
                "No machinery, electronics or software, and your laboratories close to them."
            }
            Self::Finance => "Banks close their books. Hurts most when you are the larger economy.",
            Self::Energy => "No oil, gas or coal either way.",
            Self::FullTrade => "Nothing is bought or sold either way.",
        }
    }
    /// Hard enough to end agreements between the two governments.
    pub fn heavy(self) -> bool {
        matches!(self, Self::Finance | Self::Energy | Self::FullTrade)
    }
}
simple_enum!(
    /// The reason given to the world.
    SanctionReason {
        Aggression => "Aggression", Meddling => "Agents and meddling",
        Repression => "Repression at home", BrokenWord => "Broken promises",
        Barriers => "Unfair trade", Hostility => "Hostile policy",
        NuclearProgramme => "Nuclear weapons programme", NuclearTest => "Nuclear test",
        InspectionRefused => "Inspectors turned away", NuclearBreach => "Broken nuclear treaty",
        NuclearHelp => "Nuclear help to others", NuclearUse => "Use of nuclear weapons",
    }
);
/// What the target has to do before the package is lifted.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SanctionDemand {
    /// Nothing they do ends it; the point is to weaken them.
    Contain,
    EndWar,
    LeaveState {
        state: String,
    },
    Reform,
    StopAgents,
    HaltProgramme,
    DropBarriers,
    MendRelations,
    AdmitInspectors,
    FreezeProgramme,
    RejoinTreaty,
    GiveUpWeapons,
}
impl SanctionDemand {
    pub fn text(&self, content: &Content) -> String {
        match self {
            Self::Contain => "No demand: keep them weak".into(),
            Self::EndWar => "End the war they started".into(),
            Self::LeaveState { state } => format!("Leave {}", target_name(content, state)),
            Self::Reform => "Loosen political controls".into(),
            Self::StopAgents => "Withdraw their agents".into(),
            Self::HaltProgramme => "Halt their weapons programme".into(),
            Self::DropBarriers => "Lift their own sanctions and embargoes".into(),
            Self::MendRelations => "Make amends in public".into(),
            Self::AdmitInspectors => "Admit nuclear inspectors".into(),
            Self::FreezeProgramme => "Freeze the nuclear programme".into(),
            Self::RejoinTreaty => "Rejoin the non-proliferation treaty".into(),
            Self::GiveUpWeapons => "Give up nuclear weapons".into(),
        }
    }
    pub(super) fn known(&self, state: &StrategyState) -> bool {
        match self {
            Self::LeaveState { state: s } => state.minors.contains_key(s),
            _ => true,
        }
    }
    /// How much giving in costs a government, in points of its answer.
    fn weight(&self, closed: bool) -> i32 {
        match self {
            Self::Contain | Self::EndWar => 100,
            Self::LeaveState { .. } => 30,
            Self::Reform => {
                if closed {
                    34
                } else {
                    10
                }
            }
            Self::HaltProgramme => 22,
            Self::StopAgents => 10,
            Self::DropBarriers => 8,
            Self::MendRelations => 6,
            Self::AdmitInspectors => 14,
            Self::RejoinTreaty => 16,
            Self::FreezeProgramme => 28,
            Self::GiveUpWeapons => 70,
        }
    }
}
/// A package as a government writes it, before anyone else has answered.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SanctionsPlan {
    pub measures: Vec<SanctionMeasure>,
    pub reason: SanctionReason,
    pub demand: SanctionDemand,
    /// Governments asked to act together.
    #[serde(default)]
    pub with: Vec<CountryId>,
    /// Food and medicine still pass.
    pub exempt: bool,
    /// Punish third countries that help the target get round it.
    #[serde(default)]
    pub secondary: bool,
}
impl SanctionsPlan {
    /// Everything at once, as an undifferentiated order to impose sanctions means it.
    pub fn full(reason: SanctionReason, demand: SanctionDemand) -> Self {
        Self {
            measures: SanctionMeasure::ALL.to_vec(),
            reason,
            demand,
            with: vec![],
            exempt: true,
            secondary: false,
        }
    }
}
simple_enum!(
    SanctionsAnswer {
        Concede => "Give in", Retaliate => "Answer in kind",
        Substitute => "Pay for home production", WaitOut => "Wait it out",
    }
);
/// One government's package against another, in force.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SanctionsCase {
    pub by: CountryId,
    pub target: CountryId,
    /// In `SanctionMeasure::ALL` order.
    pub measures: Vec<SanctionMeasure>,
    pub reason: SanctionReason,
    pub demand: SanctionDemand,
    pub since: CampaignDay,
    pub exempt: bool,
    #[serde(default)]
    pub secondary: bool,
    /// How far the machinery is running, in thousandths; full after about eight months.
    pub bite: i32,
    /// How much the target has learned to live without, in thousandths.
    pub adapted: i32,
    /// How tired the public that enforces it has become.
    pub fatigue: i32,
    /// This package closed the laboratories, so ending it opens them again.
    #[serde(default)]
    pub labs: bool,
    /// The government whose call this one answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub led_by: Option<CountryId>,
    /// What the target has decided to do, once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<SanctionsAnswer>,
}
/// Bite on the first day, and what each month adds.
const FIRST_BITE: i32 = 150;
const MONTHLY_BITE: i32 = 125;
/// Days before new suppliers and home workshops begin to fill the gap.
const ADAPT_AFTER: u32 = 180;

impl SanctionsCase {
    pub fn has(&self, m: SanctionMeasure) -> bool {
        self.measures.contains(&m)
    }
    pub fn closes(&self, good: Good) -> bool {
        closes(&self.measures, self.exempt, good)
    }
    pub fn months(&self, today: CampaignDay) -> u32 {
        today.units().saturating_sub(self.since.units()) / 30
    }
    /// Already in force when the campaign opened.
    pub fn inherited(&self, content: &Content) -> bool {
        content.start_day().is_ok_and(|d| self.since <= d)
    }
}
/// Whether a package keeps one good from passing between the two countries.
pub(super) fn closes(measures: &[SanctionMeasure], exempt: bool, good: Good) -> bool {
    use SanctionMeasure as M;
    let has = |m| measures.contains(&m);
    if exempt && matches!(good, Good::Grain | Good::Pharma) {
        return false;
    }
    has(M::FullTrade)
        || match good {
            Good::Arms => has(M::Arms),
            Good::Oil | Good::Gas | Good::Coal => has(M::Energy),
            Good::Machinery | Good::Electronics | Good::Services => has(M::Technology),
            _ => false,
        }
}
pub(super) fn measures_sane(list: &[SanctionMeasure]) -> bool {
    !list.is_empty() && list.windows(2).all(|w| w[0] < w[1])
}
/// Measures already in force on 1 January 2000, with an authored package for each.
pub(super) fn opening_cases(content: &Content) -> Vec<SanctionsCase> {
    use SanctionMeasure as M;
    let (Some(rules), Ok(start)) = (&content.strategy, content.start_day()) else {
        return vec![];
    };
    let mut out: Vec<SanctionsCase> = rules
        .relations
        .iter()
        .filter(|r| r.pacts.contains(&Pact::Sanctions))
        .map(|r| {
            let by = StrategyState::opening_imposer(&r.a, &r.b);
            let target = if by == r.a { r.b.clone() } else { r.a.clone() };
            let (measures, reason, demand): (Vec<M>, _, _) =
                match (by.0.as_str(), target.0.as_str()) {
                    ("USA", "IRN") => (
                        M::ALL.to_vec(),
                        SanctionReason::Hostility,
                        SanctionDemand::HaltProgramme,
                    ),
                    ("USA", "PRK") => (
                        M::ALL.to_vec(),
                        SanctionReason::Hostility,
                        SanctionDemand::HaltProgramme,
                    ),
                    ("USA", "CUB") => (
                        M::ALL.to_vec(),
                        SanctionReason::Repression,
                        SanctionDemand::Reform,
                    ),
                    ("USA", "MMR") => (
                        vec![M::Travel, M::Arms, M::Finance],
                        SanctionReason::Repression,
                        SanctionDemand::Reform,
                    ),
                    ("GBR", "MMR") => (
                        vec![M::Travel, M::Arms],
                        SanctionReason::Repression,
                        SanctionDemand::Reform,
                    ),
                    _ => (
                        M::ALL.to_vec(),
                        SanctionReason::Hostility,
                        SanctionDemand::MendRelations,
                    ),
                };
            SanctionsCase {
                by,
                target,
                measures,
                reason,
                demand,
                since: start,
                exempt: true,
                secondary: false,
                bite: 1000,
                adapted: 500,
                fatigue: 10,
                labs: false,
                led_by: None,
                answer: Some(SanctionsAnswer::WaitOut),
            }
        })
        .collect();
    out.sort_by(|x, y| (&x.by, &x.target).cmp(&(&y.by, &y.target)));
    out
}

impl World {
    /// Points of public evidence for a reason, 0 through 10. Five convinces most people.
    pub fn sanction_evidence(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        reason: SanctionReason,
    ) -> i32 {
        let state = self.st();
        let s = &state.statecraft;
        match reason {
            SanctionReason::Aggression => {
                if state.wars.iter().any(|w| &w.attacker == target) {
                    10
                } else if self.held_state(target).is_some() {
                    8
                } else {
                    (self.infamy(target) / 6).min(5)
                }
            }
            SanctionReason::Meddling => {
                let caught = s
                    .incidents
                    .iter()
                    .filter(|i| &i.actor == target && i.text.starts_with("Agents") && i.left < 0)
                    .map(|i| if &i.target == by { 8 } else { 4 })
                    .sum::<i32>();
                caught.min(10)
            }
            SanctionReason::Repression => {
                let bound = self.bondage_weight(&target.0);
                if self.competitive(content, target) {
                    bound
                } else {
                    let unrest = state.politics.countries[target].unrest;
                    (4 + (unrest / 15).min(4) + bound).min(10)
                }
            }
            SanctionReason::BrokenWord => (-self.trust(by, target) / 8).clamp(0, 9),
            SanctionReason::Barriers => {
                let theirs = &state.industry.nations[target];
                let refused = theirs.embargoes.iter().filter(|e| &e.target == by).count() as i32;
                let walls = theirs.tariffs.iter().filter(|t| **t >= 20).count() as i32;
                let cases = i32::from(state.trade.case(target, by).is_some());
                (5 * refused + 2 * walls + 6 * cases).min(9)
            }
            SanctionReason::Hostility => {
                2 + 2 * i32::from(s.is_rival(by, target) || s.is_rival(target, by))
                    + i32::from(state.opinion(by, target) <= -60)
            }
            SanctionReason::NuclearProgramme
            | SanctionReason::NuclearTest
            | SanctionReason::InspectionRefused
            | SanctionReason::NuclearBreach
            | SanctionReason::NuclearHelp
            | SanctionReason::NuclearUse => NuclearOffenceKind::of(reason)
                .map_or(0, |kind| self.nuclear_evidence(by, target, kind)),
        }
    }
    /// A regional state the government holds by force.
    fn held_state(&self, id: &CountryId) -> Option<String> {
        self.st()
            .theatre
            .holdings
            .iter()
            .find(|(_, h)| &h.owner == id && !h.annexed && !h.recognised)
            .map(|(code, _)| code.clone())
    }
    /// The reason with the most evidence behind it, and how much there is.
    pub fn best_sanction_reason(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
    ) -> (SanctionReason, i32) {
        SanctionReason::ALL
            .iter()
            .map(|r| (*r, self.sanction_evidence(content, by, target, *r)))
            .max_by_key(|(r, v)| (*v, std::cmp::Reverse(*r)))
            .expect("reasons")
    }
    /// Demands that make sense today, most fitting for the reason first.
    pub fn sanction_demands(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        reason: SanctionReason,
    ) -> Vec<SanctionDemand> {
        use SanctionDemand as D;
        use SanctionReason as R;
        let mut list = self.nuclear_demands(target, reason);
        if let Some(state) = self.held_state(target) {
            list.push((matches!(reason, R::Aggression), D::LeaveState { state }));
        }
        for (d, fits) in [
            (D::EndWar, reason == R::Aggression),
            (D::Reform, reason == R::Repression),
            (D::StopAgents, reason == R::Meddling),
            (D::DropBarriers, reason == R::Barriers),
            (
                D::HaltProgramme,
                matches!(reason, R::Hostility | R::Aggression),
            ),
            (
                D::MendRelations,
                matches!(reason, R::BrokenWord | R::Hostility),
            ),
            (D::Contain, false),
        ] {
            list.push((fits, d));
        }
        list.retain(|(_, d)| !self.demand_met(content, by, target, d));
        list.sort_by_key(|(fits, _)| !fits);
        list.into_iter().map(|(_, d)| d).collect()
    }
    /// True once the target does what was asked, whoever brought it about.
    pub fn demand_met(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        demand: &SanctionDemand,
    ) -> bool {
        use SanctionDemand as D;
        let state = self.st();
        match demand {
            D::Contain => false,
            D::EndWar => !state.wars.iter().any(|w| &w.attacker == target),
            D::LeaveState { state: s } => state
                .theatre
                .holdings
                .get(s)
                .is_none_or(|h| &h.owner != target),
            D::Reform => {
                self.competitive(content, target)
                    || state.statecraft.treaties.iter().any(|t| {
                        t.binds(target) && t.gives(target).contains(&TreatyArticle::PoliticalReform)
                    })
            }
            D::StopAgents => self.network(target, by).is_none(),
            D::HaltProgramme => state.nations[target]
                .modifiers
                .iter()
                .any(|m| m.source == HALTED),
            D::DropBarriers => {
                state.trade.case(target, by).is_none()
                    && state.industry.nations[target]
                        .embargoes
                        .iter()
                        .all(|e| &e.target != by)
            }
            D::MendRelations => state.opinion(by, target) >= -10,
            D::AdmitInspectors | D::FreezeProgramme | D::RejoinTreaty | D::GiveUpWeapons => {
                self.nuclear_demand_met(target, demand)
            }
        }
    }
    /// Why `partner` would or would not join sanctions led by `by`.
    pub fn joining_answer(
        &self,
        content: &Content,
        by: &CountryId,
        partner: &CountryId,
        target: &CountryId,
        plan: &SanctionsPlan,
        favour: bool,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        a.add("Nobody likes to close a door on trade", -12);
        let price = self.sanctions_price(content, partner, target, &plan.measures, plan.exempt);
        a.add("What it would cost them", -(price.own_bps * 2).min(24));
        let fuel = [Good::Oil, Good::Gas]
            .iter()
            .filter(|g| closes(&plan.measures, plan.exempt, **g))
            .map(|g| self.import_dependence(content, partner, target, *g))
            .max()
            .unwrap_or(0);
        a.add("Fuel they buy from the target", -(fuel / 15).min(25));
        let view = state.opinion(partner, target);
        let them = name(content, target);
        a.add(format!("Their opinion of {them}"), -view / 3);
        a.add("Opinion of you", state.opinion(by, partner) / 5);
        a.add("Trust in your word", self.trust(partner, by) / 8);
        if state.has_pact(by, partner, Pact::Alliance) {
            a.add("Your alliance", 8);
        }
        if state.statecraft.share_org(by, partner) {
            a.add("Partners in an organisation", 5);
        }
        if state.statecraft.share_org(target, partner) {
            a.add(format!("Partner of {them}"), -20);
        }
        let proof = self.sanction_evidence(content, by, target, plan.reason);
        a.add(
            format!("The case you make: {}", plan.reason.label().to_lowercase()),
            (proof - 4) * 2,
        );
        a.add(
            "How grave it is",
            self.nuclear_gravity(by, target, plan.reason),
        );
        if self.council_sanctions(target) {
            a.add("The world council has already ruled", 12);
        }
        let others = state
            .trade
            .against(target)
            .filter(|c| &c.by != by && &c.by != partner)
            .count() as i32;
        a.add("Others are already taking part", (3 * others).min(9));
        if plan.measures.iter().all(|m| !m.heavy()) {
            a.add("A limited package", 5);
        }
        if state.nations[partner].overlord.as_ref() == Some(by) {
            a.add("You are their patron", 25);
        }
        if favour {
            a.add("The favour they owe you", FAVOUR_WEIGHT);
        }
        a
    }
    /// A council resolution on sanctions against this government is in force.
    pub fn council_sanctions(&self, target: &CountryId) -> bool {
        self.st()
            .statecraft
            .resolutions
            .iter()
            .any(|r| matches!(&r.motion, Motion::Sanctions { target: t } if t == target))
    }
    /// Why a government cannot join, whatever it thinks.
    pub(in crate::strategy) fn joining_bar(
        &self,
        content: &Content,
        partner: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        let state = self.st();
        let who = name(content, partner);
        let them = name(content, target);
        if partner == target || !state.nations.contains_key(partner) {
            return Err("Choose a third government.".into());
        }
        if state.has_pact(partner, target, Pact::Alliance) {
            return Err(format!("{who} is allied to {them}."));
        }
        if let Some(o) = self.org_trade_peace(partner, target) {
            return Err(format!("{who} and {them} trade freely in the {}.", o.name));
        }
        if state.at_war(partner, target) {
            return Err(format!("{who} is at war with {them} already."));
        }
        if state.trade.case(partner, target).is_some() {
            return Err(format!("{who} already sanctions {them}."));
        }
        if state.nations[partner].overlord.as_ref() == Some(target)
            || state.nations[target].overlord.as_ref() == Some(partner)
        {
            return Err("A client and its patron cannot take opposite sides.".into());
        }
        Ok(())
    }
    /// Everyone who could be asked, most willing first.
    pub fn sanction_partners(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        plan: &SanctionsPlan,
    ) -> Vec<(CountryId, Acceptance)> {
        let mut list: Vec<(CountryId, Acceptance)> = self
            .st()
            .nations
            .keys()
            .filter(|c| *c != by && self.joining_bar(content, c, target).is_ok())
            .filter(|c| !self.st().at_war(by, c) && self.st().opinion(by, c) > -20)
            .map(|c| {
                let a = self.joining_answer(content, by, c, target, plan, false);
                (c.clone(), a)
            })
            .collect();
        list.sort_by(|a, b| b.1.score().cmp(&a.1.score()).then_with(|| a.0.cmp(&b.0)));
        list
    }
    /// Whether the target would give in to one package today, and why.
    pub fn concession_answer(&self, content: &Content, case: &SanctionsCase) -> Acceptance {
        let state = self.st();
        let closed = !self.competitive(content, &case.target);
        let mut a = Acceptance::default();
        a.add(
            "What the demand would cost them",
            -case.demand.weight(closed),
        );
        a.add("No government likes to be seen giving in", -14);
        let pain = self.sanction_pain(content, &case.target);
        a.add("Damage to their economy", (pain * 2 / 3).min(36));
        if case.has(SanctionMeasure::Travel) && closed {
            a.add("Elites who miss their accounts", 4 * case.bite / 1000);
        }
        let others = state
            .trade
            .against(&case.target)
            .filter(|c| c.by != case.by)
            .count() as i32;
        a.add("Others stand behind the demand", (4 * others).min(16));
        let months = case.months(self.day) as i32;
        if months < 12 {
            a.add("The country rallies round", -if closed { 10 } else { 6 });
        }
        a.add("They have waited a long time", (months / 9).min(8));
        a.add("They have learned to manage", -case.adapted / 60);
        a.add(
            "Their opinion of you",
            state.opinion(&case.by, &case.target) / 8,
        );
        let c = &self.countries[&case.target];
        a.add("Discontent at home", (50 - c.approval).clamp(0, 30) / 3);
        a
    }
    /// Third countries through which goods still reach the target, and how much of the
    /// effect is lost, in thousandths.
    pub fn sanction_leak(
        &self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
        secondary: bool,
    ) -> (i32, Vec<CountryId>) {
        let state = self.st();
        let mut open = 0i64;
        let mut all = 0i64;
        let mut routes: Vec<(i64, CountryId)> = vec![];
        for c in state.nations.keys() {
            if c == by || c == target {
                continue;
            }
            let size = super::super::views::scale(content, c);
            all += size;
            if state.trade.case(c, target).is_some() || state.at_war(c, target) {
                continue;
            }
            let view = state.opinion(c, target);
            let mut will = match view {
                30.. => 100,
                0..30 => 60,
                -30..0 => 35,
                _ => 10,
            };
            if secondary && view < 45 {
                will /= 2;
            }
            if state.has_pact(by, c, Pact::Alliance) {
                will = will * 2 / 3;
            }
            open += size * will;
            routes.push((size * will, c.clone()));
        }
        routes.sort_by(|a, b| b.cmp(a));
        let mut leak = 100 + open * 5 / all.max(1);
        if self.council_sanctions(target) {
            leak -= 80;
        }
        (
            leak.clamp(50, 600) as i32,
            routes.into_iter().take(3).map(|r| r.1).collect(),
        )
    }
    /// How much of a package's full weight the target feels today, in thousandths.
    pub fn sanction_strength(&self, content: &Content, case: &SanctionsCase) -> i32 {
        let leak = self
            .sanction_leak(content, &case.by, &case.target, case.secondary)
            .0;
        case.bite * (1000 - case.adapted) / 1000 * (1000 - leak) / 1000
    }
    /// Highest share of the loss a target can learn to avoid, in thousandths.
    fn adaptation_limit(&self, content: &Content, case: &SanctionsCase) -> i32 {
        let state = self.st();
        let (mut joined, mut all) = (0i64, 0i64);
        for c in state.nations.keys().filter(|c| **c != case.target) {
            let size = super::super::views::scale(content, c);
            all += size;
            if state.trade.case(c, &case.target).is_some() {
                joined += size;
            }
        }
        let base = if case.answer == Some(SanctionsAnswer::Substitute) {
            750
        } else {
            600
        };
        base - (joined * 250 / all.max(1)) as i32
    }
    /// Lasting effects on one government of the packages it bears and the ones it enforces.
    pub(super) fn sanction_effects(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> Vec<(&'static str, EffectKind, i32)> {
        let s = self.tr();
        let mut out = vec![];
        let mut add = |source, kind, v: i32| {
            if v != 0 {
                out.push((source, kind, v));
            }
        };
        let closed = !self.competitive(content, id);
        let (mut arms, mut fresh, mut hunger) = (0, 0, 0);
        for c in s.against(id) {
            let felt = self.sanction_strength(content, c);
            let weight = (super::super::views::scale(content, &c.by) / 500).clamp(1, 5) as i32;
            if c.has(SanctionMeasure::Arms) || c.has(SanctionMeasure::FullTrade) {
                arms += weight * felt;
            }
            if c.months(self.day) < 12 && !c.inherited(content) {
                fresh += 1;
            }
            if !c.exempt && c.has(SanctionMeasure::FullTrade) {
                hunger += felt;
            }
        }
        let rally = if fresh == 0 {
            0
        } else if closed {
            2
        } else {
            1
        };
        add(OWN_SOURCES[0], EffectKind::PublicMood, rally);
        let pain = self.sanction_pain(content, id);
        let hardship = match pain {
            0..12 => 0,
            12..28 => 1,
            28..50 => 2,
            _ => 3,
        } + i32::from(hunger >= 400);
        add(OWN_SOURCES[1], EffectKind::PublicMood, -hardship);
        let tired = s
            .imposed_by(id)
            .map(|c| c.fatigue)
            .max()
            .map_or(0, |f| i32::from(f >= 45) + i32::from(f >= 80));
        add(OWN_SOURCES[2], EffectKind::PublicMood, -tired);
        add(
            OWN_SOURCES[3],
            EffectKind::Procurement,
            -(arms / 500).min(10),
        );
        out
    }
    /// A month of enforcement: packages tighten, targets adapt, publics tire.
    pub(super) fn step_sanctions(&mut self, content: &Content) {
        let day = self.day;
        let cases = self.tr().sanctions.clone();
        for case in cases {
            let limit = self.adaptation_limit(content, &case);
            let price =
                self.sanctions_price(content, &case.by, &case.target, &case.measures, case.exempt);
            let elected = self.competitive(content, &case.by);
            let met = self.demand_met(content, &case.by, &case.target, &case.demand);
            let months = case.months(day);
            // Cheap sanctions can run for decades; dear ones wear out a public in years.
            let tiring = if met {
                5
            } else if months < 12 {
                0
            } else {
                price.own_bps.min(3) + i32::from(elected && months.is_multiple_of(4))
            };
            let travel = case.has(SanctionMeasure::Travel);
            let pace = if case.answer == Some(SanctionsAnswer::Substitute) {
                40
            } else {
                22
            };
            if let Some(c) = self.tr_mut().case_mut(&case.by, &case.target) {
                c.bite = (c.bite + MONTHLY_BITE).min(1000);
                if day.units().saturating_sub(c.since.units()) >= ADAPT_AFTER {
                    c.adapted += (limit - c.adapted).clamp(-15, pace);
                }
                c.fatigue = (c.fatigue + tiring).min(100);
            }
            // Closed systems depend on a small circle that travels and banks abroad.
            if travel
                && !case.inherited(content)
                && (2..=24).contains(&months)
                && months.is_multiple_of(3)
                && !self.competitive(content, &case.target)
            {
                let c = &mut **self.countries.get_mut(&case.target).expect("country");
                if c.elite_support > 45 {
                    c.elite_support -= 1;
                }
            }
            if met && case.by == self.player && months.is_multiple_of(6) {
                let them = name(content, &case.target);
                let by = case.by.clone();
                self.event(
                    &by,
                    true,
                    format!("{them} now does what your sanctions asked. You can lift them."),
                );
            }
        }
    }
    /// Keep cases, the pact and the named imposer telling the same story, whoever
    /// changed one of them.
    pub(in crate::strategy) fn reconcile_sanctions(&mut self, content: &Content) {
        let gone: Vec<SanctionsCase> = self
            .tr()
            .sanctions
            .iter()
            .filter(|c| !self.st().has_pact(&c.by, &c.target, Pact::Sanctions))
            .cloned()
            .collect();
        for case in gone {
            self.reopen_laboratories(&case);
            self.tr_mut().sanctions.retain(|c| c != &case);
        }
        let state = self.st_mut();
        let mut missing: Vec<(CountryId, CountryId)> = vec![];
        for r in &mut state.relations {
            if !r.pacts.contains(&Pact::Sanctions) {
                continue;
            }
            let oldest = state
                .trade
                .sanctions
                .iter()
                .filter(|c| (c.by == r.a && c.target == r.b) || (c.by == r.b && c.target == r.a))
                .min_by_key(|c| (c.since, &c.by))
                .map(|c| c.by.clone());
            // The first to act keeps the name for as long as its package stands.
            let stands = state.trade.sanctions.iter().any(|c| {
                Some(&c.by) == r.sanctioned_by.as_ref() && (c.target == r.a || c.target == r.b)
            });
            match oldest {
                Some(_) if stands => {}
                Some(by) => r.sanctioned_by = Some(by),
                None => {
                    if let Some(by) = &r.sanctioned_by {
                        let target = if by == &r.a { &r.b } else { &r.a };
                        missing.push((by.clone(), target.clone()));
                    }
                }
            }
        }
        for (by, target) in missing {
            let (reason, _) = self.best_sanction_reason(content, &by, &target);
            let plan = SanctionsPlan::full(reason, SanctionDemand::MendRelations);
            self.file_case(&by, &target, &plan, None);
        }
        let pairs: Vec<(CountryId, CountryId)> = self
            .tr()
            .sanctions
            .iter()
            .map(|c| (c.by.clone(), c.target.clone()))
            .collect();
        for (by, target) in pairs {
            self.sync_laboratories(&by, &target);
        }
    }
    pub(super) fn file_case(
        &mut self,
        by: &CountryId,
        target: &CountryId,
        plan: &SanctionsPlan,
        led_by: Option<CountryId>,
    ) {
        let since = self.day;
        let mut measures = plan.measures.clone();
        measures.sort();
        measures.dedup();
        let list = &mut self.tr_mut().sanctions;
        list.push(SanctionsCase {
            by: by.clone(),
            target: target.clone(),
            measures,
            reason: plan.reason,
            demand: plan.demand.clone(),
            since,
            exempt: plan.exempt,
            secondary: plan.secondary,
            bite: FIRST_BITE,
            adapted: 0,
            fatigue: 0,
            labs: false,
            led_by,
            answer: None,
        });
        list.sort_by(|x, y| (&x.by, &x.target).cmp(&(&y.by, &y.target)));
        self.sync_laboratories(by, target);
    }
    /// Technology measures are the ordinary technology controls of the laboratories,
    /// kept in step with the package.
    pub(super) fn sync_laboratories(&mut self, by: &CountryId, target: &CountryId) {
        let since = self.day;
        let state = self.st_mut();
        let labs = &mut state.industry.labs;
        let Some(case) = state
            .trade
            .sanctions
            .iter_mut()
            .find(|c| &c.by == by && &c.target == target)
        else {
            return;
        };
        let wanted = case.has(SanctionMeasure::Technology);
        if wanted && !labs.controls(by, target) {
            labs.controls.push(TechControl {
                owner: by.clone(),
                target: target.clone(),
                since,
            });
            labs.joint.retain(|j| j.partner(by) != Some(target));
            case.labs = true;
        } else if !wanted && case.labs {
            labs.controls
                .retain(|c| &c.owner != by || &c.target != target);
            case.labs = false;
        }
    }
    pub(super) fn reopen_laboratories(&mut self, case: &SanctionsCase) {
        if case.labs {
            self.st_mut()
                .industry
                .labs
                .controls
                .retain(|c| c.owner != case.by || c.target != case.target);
        }
    }
    /// True while a package in force includes technology, so its controls must stay.
    pub(in crate::strategy) fn technology_sanctioned(
        &self,
        by: &CountryId,
        target: &CountryId,
    ) -> bool {
        self.tr()
            .case(by, target)
            .is_some_and(|c| c.has(SanctionMeasure::Technology))
    }
}
