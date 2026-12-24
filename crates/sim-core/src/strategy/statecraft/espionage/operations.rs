//! Covert operations: odds with reasons, stages, complications and what they lead to.
use super::*;

simple_enum!(
    /// How a plan is prepared.
    SpyApproach {
        Quick => "Quick",
        Steady => "Steady",
        Patient => "Patient",
    }
);
impl SpyApproach {
    pub fn days(self, days: u32) -> u32 {
        match self {
            Self::Quick => days * 2 / 3,
            Self::Steady => days,
            Self::Patient => days * 3 / 2,
        }
    }
    /// Change in the chance of success and of being caught.
    pub fn change(self) -> (i32, i32) {
        match self {
            Self::Quick => (-8, 8),
            Self::Steady => (0, 0),
            Self::Patient => (8, -8),
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Quick => {
                "A third less time, 8% less likely to succeed and 8% more likely to be caught"
            }
            Self::Steady => "The usual preparation",
            Self::Patient => {
                "Half as long again, 8% more likely to succeed and 8% less likely to be caught"
            }
        }
    }
}
simple_enum!(OperationStage {
    Planning => "Planning",
    Preparing => "Getting into place",
    Acting => "Under way",
});
impl SpyOperation {
    pub fn stage(&self, today: CampaignDay) -> OperationStage {
        let total = self
            .ready
            .units()
            .saturating_sub(self.started.units())
            .max(1);
        let gone = today.units().saturating_sub(self.started.units());
        match gone * 100 / total {
            0..40 => OperationStage::Planning,
            40..80 => OperationStage::Preparing,
            _ => OperationStage::Acting,
        }
    }
}
/// Reasons for a pair of percentages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OperationOdds {
    pub success: Vec<(String, i32)>,
    pub exposure: Vec<(String, i32)>,
}
impl OperationOdds {
    fn sum(list: &[(String, i32)]) -> i32 {
        list.iter().map(|p| p.1).sum()
    }
    pub fn chance(&self) -> i32 {
        Self::sum(&self.success).clamp(10, 90)
    }
    pub fn caught(&self) -> i32 {
        Self::sum(&self.exposure).clamp(5, 80)
    }
    fn both(&mut self, label: &str, success: i32, exposure: i32) {
        for (list, v) in [(&mut self.success, success), (&mut self.exposure, exposure)] {
            if v != 0 {
                list.push((label.to_owned(), v));
            }
        }
    }
}
/// How much harder some kinds of work are than others.
fn hardness(kind: OperationKind) -> (&'static str, i32, i32) {
    use OperationKind as K;
    match kind {
        K::UncoverNetworks => ("Work on your own ground", 15, -15),
        K::DoubleAgent => ("Work on your own ground", 8, -10),
        K::SupportCoup => ("Everything has to fit", -18, 10),
        K::RecruitInsider => ("People are hard to win", -6, 0),
        K::ExtractDefector => ("A border to cross", -4, 5),
        K::TapCommunications => ("Nobody has to talk to anybody", 4, -6),
        _ => ("", 0, 0),
    }
}
impl World {
    /// Everything that decides an operation, as its planners see it.
    pub fn operation_reasons(
        &self,
        owner: &CountryId,
        target: &CountryId,
        kind: OperationKind,
    ) -> OperationOdds {
        use ServiceBranch as B;
        let strength = self.network(owner, target).map_or(0, |n| n.strength);
        let spare = strength - kind.strength_needed();
        let watch = self.counter_intelligence(target);
        let covert = self.nation(owner).modifier(EffectKind::Covert);
        let guard = self.nation(target).modifier(EffectKind::Covert).max(0);
        let edge = |id: &CountryId, b: B| (self.branch_level(id, b) - 45) / 6;
        let mut o = OperationOdds::default();
        o.both("Where every plan starts", 48, 34);
        o.both("Network beyond what is needed", spare / 2, -spare / 3);
        o.both(
            "Laws, treaties and habits of secrecy",
            covert / 4,
            -covert / 3,
        );
        o.both("Their counter-intelligence effort", -7 * watch, 8 * watch);
        o.both("Their laws and allies", -guard / 5, guard / 6);
        o.both(
            "Skill of your covert branch",
            edge(owner, B::CovertAction),
            0,
        );
        let hunters = edge(target, B::CounterIntelligence);
        o.both("Skill of their spy hunters", -hunters, hunters);
        let (label, easy, seen) = hardness(kind);
        o.both(label, easy, seen);
        if let Some(r) = self.esp().resident(owner, target) {
            let (mut good, mut bad) = (2 * r.skill, 0);
            match r.quality {
                OfficerTrait::Careful => bad -= 5,
                OfficerTrait::Daring => {
                    good += 5;
                    bad += 5;
                }
                _ => {}
            }
            if r.cover == Cover::FalseName {
                bad -= 8;
            }
            o.both(&format!("{} on the spot", r.name), good, bad);
        }
        if self.has_asset(AssetKind::Insider, owner, target) {
            o.both("Your insider opens doors", 8, -4);
        }
        if self.has_asset(AssetKind::Tap, owner, target) {
            o.both("You hear their telephones", 5, 0);
        }
        if self
            .service(target)
            .and_then(|s| s.protected)
            .is_some_and(|p| p.guards(kind))
        {
            o.both("They guard exactly this", -15, 10);
        }
        o
    }
    /// What the planners do not know: false papers, or a colleague who reports to
    /// the other side.
    fn hidden_trap(&self, owner: &CountryId, target: &CountryId) -> i32 {
        let papers = self.has_asset(AssetKind::Deception, target, owner);
        let traitor = self
            .esp()
            .officers
            .iter()
            .any(|o| &o.owner == owner && o.turned_by.as_ref() == Some(target));
        12 * i32::from(papers) + 18 * i32::from(traitor)
    }
    /// The chance that a result nobody was caught for is blamed on the right government.
    pub fn suspicion_chance(&self, exposure: i32, target: &CountryId) -> i32 {
        (exposure / 2 + (self.branch_level(target, ServiceBranch::Analysis) - 45) / 4).clamp(3, 45)
    }
    pub(in crate::strategy::statecraft) fn operation_draw(
        &self,
        o: &SpyOperation,
    ) -> (bool, bool, bool) {
        let key = format!("{}:{}:{:?}", o.owner.0, o.target.0, o.kind);
        let trap = self.hidden_trap(&o.owner, &o.target);
        let success = self.roll(&format!("operation:{key}"), 100) < o.chance - trap;
        let caught = self.roll(&format!("caught:{key}"), 100) < o.exposure + trap / 2;
        let suspected = !caught
            && !matches!(
                o.kind,
                OperationKind::UncoverNetworks | OperationKind::DoubleAgent
            )
            && self.roll(&format!("suspected:{key}"), 100)
                < self.suspicion_chance(o.exposure, &o.target);
        (success, caught, suspected)
    }
    /// Extra conditions of the newer kinds of work.
    pub(in crate::strategy::statecraft) fn operation_legal(
        &self,
        content: &Content,
        owner: &CountryId,
        target: &CountryId,
        kind: OperationKind,
    ) -> Result<(), String> {
        use OperationKind as K;
        let them = name(content, target);
        let kept = match kind {
            K::TapCommunications => Some((AssetKind::Tap, "You already listen to them.")),
            K::RecruitInsider => Some((AssetKind::Insider, "You already have somebody inside.")),
            K::Disinformation => Some((AssetKind::Deception, "They already believe your papers.")),
            _ => None,
        };
        if let Some((asset, text)) = kept
            && self.has_asset(asset, owner, target)
        {
            return Err(text.into());
        }
        match kind {
            K::SupportCoup => {
                let p = self.politics_of(target).ok_or("Unknown government.")?;
                if p.upheaval.is_some() || p.plot_since.is_some() || p.transition.is_some() {
                    return Err(format!("{them} is already on the brink without your help."));
                }
                if p.rest_until > self.day {
                    return Err(format!(
                        "Nobody in {them} has the strength for another upheaval yet."
                    ));
                }
            }
            K::DoubleAgent if self.network(target, owner).is_none() => {
                return Err(format!("{them} runs no network here that you could turn."));
            }
            _ => {}
        }
        Ok(())
    }
    /// Is this government so shaky that officers would listen?
    pub fn shaky(&self, id: &CountryId) -> bool {
        self.politics_of(id).is_some_and(|p| {
            let grip = if p.regime.competitive() {
                p.legitimacy
            } else {
                p.loyalty
            };
            grip < 52 && p.group(GroupKind::Security).mood < 50
        })
    }
    /// Results of the newer kinds of work.
    pub(in crate::strategy::statecraft) fn covert_success(
        &mut self,
        content: &Content,
        o: &SpyOperation,
    ) {
        use OperationKind as K;
        let (me, them) = (&o.owner, &o.target);
        match o.kind {
            K::TapCommunications => self.add_asset(AssetKind::Tap, me, them, 720),
            K::RecruitInsider => self.add_asset(AssetKind::Insider, me, them, 1440),
            K::Disinformation => self.add_asset(AssetKind::Deception, me, them, 360),
            K::DoubleAgent => {
                self.shift_network(them, me, -30);
                self.shift_network(me, them, 15);
                self.add_asset(AssetKind::Deception, me, them, 360);
            }
            K::ArmRebels => {
                let n = self.nation_mut(them);
                n.readiness = (n.readiness - 6).max(0);
                self.sway_politics(them, 5, 0, 0);
                self.shift_approval(them, -2);
                self.shift_tension(1);
                self.arm_rising(them, 6);
            }
            K::ForgeEvidence => {
                self.add_case(me, them, CaseKind::ForgedPapers, 55);
                self.add_infamy(them, 3, "Damaging papers of unclear origin");
            }
            K::ExtractDefector => {
                self.nation_mut(me).gain_prestige(3);
                self.nation_mut(them).gain_prestige(-3);
                self.grant_research(me, 120);
                self.incident(me, them, "A defector taken in", -8);
                if me == &self.player {
                    self.file_dossier(content, them, 25);
                }
            }
            K::SupportCoup => {
                let day = self.day;
                let shaky = self.shaky(them);
                self.sway_politics(them, 4, -8, -10);
                if let Some(p) = self.st_mut().politics.countries.get_mut(them) {
                    let g = p.group_mut(GroupKind::Security);
                    g.mood = (g.mood - 10).clamp(0, 100);
                    if shaky && p.upheaval.is_none() && p.plot_since.is_none() {
                        p.plot_since = Some(day);
                    }
                }
                let text = if shaky {
                    "Officers begin to meet at night. Whether they march is up to them."
                } else {
                    "The officers took the money and went back to their barracks."
                };
                self.event(me, false, text);
            }
            _ => {}
        }
    }
    fn sway_politics(&mut self, id: &CountryId, unrest: i32, legitimacy: i32, loyalty: i32) {
        if let Some(p) = self.st_mut().politics.countries.get_mut(id) {
            p.unrest = (p.unrest + unrest).clamp(0, 100);
            p.legitimacy = (p.legitimacy + legitimacy).clamp(0, 100);
            p.loyalty = (p.loyalty + loyalty).clamp(0, 100);
        }
    }
    /// The officer on the spot learns from success.
    pub(in crate::strategy::statecraft) fn officer_learns(
        &mut self,
        owner: &CountryId,
        target: &CountryId,
    ) {
        if let Some(id) = self.esp().resident(owner, target).map(|o| o.id)
            && self.roll(&format!("learn:{id}"), 100) < 50
            && let Some(o) = self.officer_mut(id)
        {
            o.skill = (o.skill + 1).min(MAX_SKILL);
        }
    }
    pub(super) fn plan_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        operation: OperationKind,
        approach: SpyApproach,
    ) -> Result<Quote, String> {
        let mut q = self.intelligence_terms(
            content,
            actor,
            &StatecraftOrder::RunOperation {
                target: target.clone(),
                operation,
            },
        )?;
        if approach != SpyApproach::Steady {
            let odds = self.operation_reasons(actor, target, operation);
            let (good, bad) = approach.change();
            q.days = q.days.map(|d| approach.days(d));
            let caught = (odds.caught() + bad).clamp(5, 80);
            q.lines[0] = format!(
                "{}% chance of success",
                (odds.chance() + good).clamp(10, 90)
            );
            if let Some(l) = q
                .lines
                .iter_mut()
                .find(|l| l.contains("chance of being caught"))
            {
                *l = caught_line(caught);
            }
        }
        Ok(q)
    }
    pub(super) fn apply_plan(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        operation: OperationKind,
        approach: SpyApproach,
        quote: &Quote,
    ) {
        self.apply_intelligence(
            content,
            id,
            &StatecraftOrder::RunOperation {
                target: target.clone(),
                operation,
            },
            quote,
        );
        let (good, bad) = approach.change();
        if let Some(o) = self
            .sc_mut()
            .operations
            .iter_mut()
            .find(|o| &o.owner == id && &o.target == target)
        {
            o.chance = (o.chance + good).clamp(10, 90);
            o.exposure = (o.exposure + bad).clamp(5, 80);
        }
    }
}
pub(in crate::strategy::statecraft) fn caught_line(exposure: i32) -> String {
    format!(
        "{exposure}% chance of being caught: −20 opinion, −20 trust, +5 infamy, and most of the network lost"
    )
}
