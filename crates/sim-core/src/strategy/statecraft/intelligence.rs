//! Networks abroad, counter-intelligence at home and operations with a price.
use super::super::views::name;
use super::espionage::caught_line;
use super::*;

pub const MAX_NETWORKS: usize = 4;
pub const MAX_WATCH: i32 = 3;
/// Strength at which a network can read the other cabinet's private position.
pub const INSIGHT_AT: i32 = 45;

simple_enum!(OperationKind {
    StealTechnology => "Steal technology",
    InfluencePolitics => "Influence politics",
    Sabotage => "Sabotage",
    LeakScandal => "Leak a scandal",
    SupportMovement => "Support a movement",
    UncoverNetworks => "Uncover their networks",
    TapCommunications => "Tap communications",
    RecruitInsider => "Recruit an insider",
    Disinformation => "Plant false papers",
    ForgeEvidence => "Forge evidence",
    ExtractDefector => "Bring out a defector",
    ArmRebels => "Smuggle arms to rebels",
    SupportCoup => "Back a coup",
    DoubleAgent => "Turn their network",
});
impl OperationKind {
    pub fn strength_needed(self) -> i32 {
        match self {
            Self::UncoverNetworks => 15,
            Self::InfluencePolitics => 25,
            Self::LeakScandal => 30,
            Self::SupportMovement => 35,
            Self::StealTechnology => 40,
            Self::Sabotage => 50,
            Self::DoubleAgent => 20,
            Self::TapCommunications | Self::Disinformation => 30,
            Self::ForgeEvidence => 35,
            Self::ExtractDefector | Self::ArmRebels => 40,
            Self::RecruitInsider => 45,
            Self::SupportCoup => 65,
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::StealTechnology => {
                "Copies work on something they know and you do not, and 6% cheaper forces for two years"
            }
            Self::InfluencePolitics => "+12 opinion, and their elites turn on one another",
            Self::Sabotage => "−14 readiness and 12% dearer forces for a year",
            Self::LeakScandal => "−6 prestige and −4 approval for them",
            Self::SupportMovement => "−6 approval and −5 elite support for them",
            Self::UncoverNetworks => "Breaks up most of their network in your country",
            Self::TapCommunications => {
                "For two years you know 15 more about them and plan 5% better there"
            }
            Self::RecruitInsider => {
                "For up to four years you know 18 more about them and plan 8% better there"
            }
            Self::Disinformation => {
                "For a year their operations against you fail 12% more often, and their estimates go wrong"
            }
            Self::ForgeEvidence => {
                "Papers you can hold against them for two years, and +3 infamy for them. Unmasked, they cost you 6 infamy"
            }
            Self::ExtractDefector => {
                "+3 prestige, −3 for them, a push to your research and a clear look inside. −8 opinion"
            }
            Self::ArmRebels => "−6 readiness, −2 approval and +5 unrest for them, +1 world tension",
            Self::SupportCoup => {
                "−8 legitimacy, −10 loyalty of the ruling circle. Officers start to plot, if they are unhappy enough"
            }
            Self::DoubleAgent => {
                "Their network here loses 30 strength, yours there gains 15, and they believe your papers for a year"
            }
        }
    }
    /// The victim notices that something happened, even without knowing who did it.
    fn leaves_traces(self) -> bool {
        !matches!(
            self,
            Self::UncoverNetworks
                | Self::TapCommunications
                | Self::RecruitInsider
                | Self::Disinformation
                | Self::ForgeEvidence
                | Self::DoubleAgent
        )
    }
    fn days(self) -> u32 {
        match self {
            Self::UncoverNetworks | Self::LeakScandal => 30,
            Self::InfluencePolitics | Self::SupportMovement => 45,
            Self::StealTechnology | Self::Sabotage | Self::ArmRebels => 60,
            Self::TapCommunications
            | Self::Disinformation
            | Self::ForgeEvidence
            | Self::ExtractDefector
            | Self::DoubleAgent => 45,
            Self::RecruitInsider => 75,
            Self::SupportCoup => 90,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpyNetwork {
    pub owner: CountryId,
    pub target: CountryId,
    pub strength: i32,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpyOperation {
    pub owner: CountryId,
    pub target: CountryId,
    pub kind: OperationKind,
    pub started: CampaignDay,
    pub ready: CampaignDay,
    pub chance: i32,
    pub exposure: i32,
}

impl World {
    pub fn network(&self, owner: &CountryId, target: &CountryId) -> Option<&SpyNetwork> {
        self.strategy
            .as_ref()?
            .statecraft
            .networks
            .iter()
            .find(|n| &n.owner == owner && &n.target == target)
    }
    pub fn counter_intelligence(&self, id: &CountryId) -> i32 {
        self.strategy
            .as_ref()
            .and_then(|s| s.statecraft.counter_intelligence.get(id).copied())
            .unwrap_or(0)
    }
    /// A strong network lets a government see what the other cabinet really thinks.
    pub fn has_insight(&self, owner: &CountryId, target: &CountryId) -> bool {
        owner == target
            || self
                .network(owner, target)
                .is_some_and(|n| n.strength >= INSIGHT_AT)
    }
    pub(in crate::strategy) fn network_cover(&self, owner: &CountryId, target: &CountryId) -> i32 {
        self.network(owner, target).map_or(0, |n| n.strength / 5)
    }
    /// Chance of success and of being caught, in percent.
    pub fn operation_odds(
        &self,
        owner: &CountryId,
        target: &CountryId,
        kind: OperationKind,
    ) -> (i32, i32) {
        let odds = self.operation_reasons(owner, target, kind);
        (odds.chance(), odds.caught())
    }
    /// Monthly growth of a network, with reasons.
    pub fn network_growth(&self, owner: &CountryId, target: &CountryId) -> Vec<(String, i32)> {
        let watch = self.counter_intelligence(target);
        let mut parts = vec![
            ("Patient recruitment".to_string(), 7),
            (
                "Your covert service".into(),
                (self.nation(owner).modifier(EffectKind::Covert) / 10).clamp(-3, 3),
            ),
            ("Their counter-intelligence".into(), -2 * watch),
        ];
        if self
            .nation(owner)
            .envoys
            .iter()
            .any(|e| e.target == target.0)
        {
            parts.push(("Your envoy opens doors".into(), 2));
        }
        parts.push(self.embassy_cover(owner, target));
        parts.push(self.officer_growth(owner, target));
        parts.push((
            "Your human sources branch".into(),
            (self.branch_level(owner, ServiceBranch::HumanSources) - 45) / 15,
        ));
        parts.retain(|p| p.1 != 0);
        parts
    }
    pub(super) fn intelligence_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &StatecraftOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        match order {
            StatecraftOrder::BuildNetwork { target } => {
                let them = self.other_power(content, actor, target)?;
                if self.network(actor, target).is_some() {
                    return Err(format!("You already run a network in {them}."));
                }
                if self
                    .sc()
                    .networks
                    .iter()
                    .filter(|n| &n.owner == actor)
                    .count()
                    >= MAX_NETWORKS
                {
                    return Err(format!("{MAX_NETWORKS} networks at most; close one first."));
                }
                let growth: i32 = self.network_growth(actor, target).iter().map(|p| p.1).sum();
                q.influence = 12;
                q.lines = vec![
                    format!("Grows about {} a month in {them}", growth.max(1)),
                    "Opens operations as it grows".into(),
                    format!("At {INSIGHT_AT} you can read their cabinet's private position"),
                    "Costs 0.03 influence a day".into(),
                ];
            }
            StatecraftOrder::CloseNetwork { target } => {
                let them = self.other_power(content, actor, target)?;
                if self.network(actor, target).is_none() {
                    return Err(format!("You run no network in {them}."));
                }
                q.lines = vec!["Agents come home and the network is lost".into()];
            }
            StatecraftOrder::SetCounterIntelligence { level } => {
                if !(0..=MAX_WATCH).contains(level) {
                    return Err(format!("Choose a level from 0 to {MAX_WATCH}."));
                }
                let now = self.counter_intelligence(actor);
                if now == *level {
                    return Err("That is already the current level.".into());
                }
                q.influence = 6 * (level - now).max(0);
                q.lines = vec![
                    format!("Foreign networks grow {} slower each month", 2 * level),
                    format!("Operations against you fail {}% more often", 7 * level),
                    format!("Costs 0.{:02} influence a day", 4 * level),
                ];
            }
            StatecraftOrder::RunOperation { target, operation } => {
                let them = self.other_power(content, actor, target)?;
                let strength = self.network(actor, target).map_or(0, |n| n.strength);
                let need = operation.strength_needed();
                if strength == 0 {
                    return Err(format!("You need a network in {them} first."));
                }
                if strength < need {
                    return Err(format!(
                        "Your network in {them} has strength {strength}; this needs {need}."
                    ));
                }
                if self
                    .sc()
                    .operations
                    .iter()
                    .any(|o| &o.owner == actor && &o.target == target)
                {
                    return Err(format!("An operation is already under way in {them}."));
                }
                if *operation != OperationKind::UncoverNetworks
                    && self.st().has_pact(actor, target, Pact::Alliance)
                {
                    return Err(format!("{them} is your ally."));
                }
                self.operation_legal(content, actor, target, *operation)?;
                let (chance, exposure) = self.operation_odds(actor, target, *operation);
                q.influence = 15;
                q.days = Some(operation.days());
                q.lines = vec![
                    format!("{chance}% chance of success"),
                    operation.text().into(),
                    caught_line(exposure),
                    "The network loses 12 strength either way".into(),
                ];
                if *operation == OperationKind::StealTechnology
                    && let Some((t, share)) = self.theft_prize(actor, target)
                {
                    q.lines
                        .insert(2, format!("The prize: {share}% of the work on {}", t.name));
                }
            }
            _ => return Err("Not an intelligence order.".into()),
        }
        Ok(q)
    }
    pub(super) fn apply_intelligence(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &StatecraftOrder,
        quote: &Quote,
    ) {
        let day = self.day;
        match order {
            StatecraftOrder::BuildNetwork { target } => {
                let them = name(content, target);
                self.sc_mut().networks.push(SpyNetwork {
                    owner: id.clone(),
                    target: target.clone(),
                    strength: 5,
                    since: day,
                });
                self.sc_mut()
                    .networks
                    .sort_by(|a, b| (&a.owner, &a.target).cmp(&(&b.owner, &b.target)));
                self.event(id, false, format!("First agents placed in {them}."));
            }
            StatecraftOrder::CloseNetwork { target } => {
                let them = name(content, target);
                self.sc_mut()
                    .networks
                    .retain(|n| &n.owner != id || &n.target != target);
                self.sc_mut()
                    .operations
                    .retain(|o| &o.owner != id || &o.target != target);
                self.event(id, false, format!("The network in {them} is wound up."));
            }
            StatecraftOrder::SetCounterIntelligence { level } => {
                self.sc_mut()
                    .counter_intelligence
                    .insert(id.clone(), *level);
                self.event(
                    id,
                    false,
                    format!("Counter-intelligence set to level {level}."),
                );
            }
            StatecraftOrder::RunOperation { target, operation } => {
                let (chance, exposure) = self.operation_odds(id, target, *operation);
                self.sc_mut().operations.push(SpyOperation {
                    owner: id.clone(),
                    target: target.clone(),
                    kind: *operation,
                    started: day,
                    ready: CampaignDay::new(day.units() + quote.days.unwrap_or(30)),
                    chance,
                    exposure,
                });
                let them = name(content, target);
                self.event(
                    id,
                    false,
                    format!(
                        "Operation under way in {them}: {}.",
                        operation.label().to_lowercase()
                    ),
                );
            }
            _ => {}
        }
    }
    pub(super) fn step_networks(&mut self, content: &Content) {
        for n in self.sc().networks.clone() {
            let growth: i32 = self
                .network_growth(&n.owner, &n.target)
                .iter()
                .map(|p| p.1)
                .sum();
            // Large networks are harder to run than to start.
            let growth = growth.max(1) - n.strength / 30;
            let watch = self.counter_intelligence(&n.target);
            let found = self.roll(&format!("spycatch:{}:{}", n.owner.0, n.target.0), 100)
                < watch * 2 + n.strength / 40;
            let loss = if found { 22 } else { 0 };
            if let Some(x) = self
                .sc_mut()
                .networks
                .iter_mut()
                .find(|x| x.owner == n.owner && x.target == n.target)
            {
                nudge(&mut x.strength, growth - loss, 1, 100);
            }
            if found {
                let (them, me) = (name(content, &n.target), name(content, &n.owner));
                self.shift_trust(&n.target, &n.owner, -6);
                self.incident(&n.owner, &n.target, "Agents expelled", -6);
                self.event(
                    &n.owner,
                    false,
                    format!("{them} breaks up part of your network: −{loss} strength."),
                );
                self.event(
                    &n.target,
                    false,
                    format!("Agents of {me} are arrested and expelled."),
                );
                if self.roll(
                    &format!("spycatch-officer:{}:{}", n.owner.0, n.target.0),
                    100,
                ) < 25
                {
                    self.officer_exposed(content, &n.owner, &n.target);
                }
            }
        }
    }
    pub(super) fn finish_operations(&mut self, content: &Content) {
        let day = self.day.units();
        // Concluded a day early so that nothing on file is ever overdue.
        let ready: Vec<SpyOperation> = self
            .sc()
            .operations
            .iter()
            .filter(|o| o.ready.units() <= day + 1)
            .cloned()
            .collect();
        for o in ready {
            self.sc_mut().operations.retain(|x| x != &o);
            let (success, caught, suspected) = self.operation_draw(&o);
            if success {
                self.operation_succeeds(content, &o);
                self.officer_learns(&o.owner, &o.target);
            }
            let loss = if caught { 45 } else { 12 };
            if let Some(x) = self
                .sc_mut()
                .networks
                .iter_mut()
                .find(|x| x.owner == o.owner && x.target == o.target)
            {
                nudge(&mut x.strength, -loss, 1, 100);
            }
            let (me, them) = (name(content, &o.owner), name(content, &o.target));
            let what = o.kind.label().to_lowercase();
            if caught {
                self.shift_trust(&o.target, &o.owner, -20);
                self.incident(&o.owner, &o.target, "Agents caught in the act", -20);
                self.add_infamy(&o.owner, 5, &format!("Agents caught in {them}"));
                self.shift_tension(1);
                self.add_case(&o.target, &o.owner, CaseKind::CaughtAgents, 70);
            }
            let player = self.player.clone();
            self.event(
                &o.owner,
                o.owner == player,
                match (success, caught) {
                    (true, false) if suspected => format!("Operation in {them} succeeds ({what}). They suspect you but can prove nothing."),
                    (false, false) if suspected => format!("Operation in {them} fails ({what}). They suspect you but can prove nothing."),
                    (true, false) => format!("Operation in {them} succeeds ({what}). Nobody suspects you."),
                    (true, true) => format!("Operation in {them} succeeds ({what}), but your agents are caught."),
                    (false, false) => format!("Operation in {them} fails quietly ({what})."),
                    (false, true) => format!("Operation in {them} fails ({what}) and your agents are paraded on television."),
                },
            );
            if caught {
                self.event(
                    &o.target,
                    o.target == player,
                    format!("Agents of {me} are caught at work ({what})."),
                );
                self.embassy_exposed(content, &o.owner, &o.target);
                if self.roll(&format!("officer:{}:{}", o.owner.0, o.target.0), 100) < 60 {
                    self.officer_exposed(content, &o.owner, &o.target);
                }
            } else if suspected {
                self.shift_trust(&o.target, &o.owner, -5);
                self.incident(&o.owner, &o.target, "Suspected of covert work", -5);
                self.event(
                    &o.target,
                    false,
                    format!("Something was tried here, and every trace leads towards {me}. There is no proof."),
                );
            } else if success && o.kind.leaves_traces() {
                self.event(
                    &o.target,
                    false,
                    match o.kind {
                        OperationKind::StealTechnology => {
                            "Blueprints are missing from a state laboratory."
                        }
                        OperationKind::Sabotage => {
                            "A fire guts a military depot. The cause is unclear."
                        }
                        OperationKind::LeakScandal => {
                            "Private papers appear in every newspaper at once."
                        }
                        OperationKind::ExtractDefector => {
                            "A trusted official has not come home from a holiday abroad."
                        }
                        OperationKind::SupportCoup => {
                            "Foreign money is found in a barracks. Nobody can say how it got there."
                        }
                        _ => "Unrest flares without an obvious cause.",
                    },
                );
            }
        }
    }
    fn operation_succeeds(&mut self, content: &Content, o: &SpyOperation) {
        let day = self.day.units();
        let timed = |kind, amount, days: u32, source: &str| Modifier {
            kind,
            amount,
            until: Some(CampaignDay::new(day + days)),
            source: source.into(),
            growing_to: None,
        };
        match o.kind {
            OperationKind::StealTechnology => {
                let n = self.nation_mut(&o.owner);
                n.modifiers.retain(|m| m.source != "Stolen designs");
                n.modifiers
                    .push(timed(EffectKind::Procurement, 6, 720, "Stolen designs"));
                self.steal_technology(&o.owner, &o.target);
            }
            OperationKind::InfluencePolitics => {
                self.st_mut().shift_opinion(&o.owner, &o.target, 12);
                let c = &mut **self.countries.get_mut(&o.target).expect("country");
                nudge(&mut c.elite_support, -4, 0, 100);
            }
            OperationKind::Sabotage => {
                self.set_back_nuclear_programme(&o.target, 45);
                let n = self.nation_mut(&o.target);
                n.readiness = (n.readiness - 14).max(0);
                n.modifiers.retain(|m| m.source != "Sabotaged depots");
                n.modifiers
                    .push(timed(EffectKind::Procurement, -12, 360, "Sabotaged depots"));
            }
            OperationKind::LeakScandal => {
                self.nation_mut(&o.target).gain_prestige(-6);
                self.shift_approval(&o.target, -4);
            }
            OperationKind::SupportMovement => {
                self.shift_approval(&o.target, -6);
                let c = &mut **self.countries.get_mut(&o.target).expect("country");
                nudge(&mut c.elite_support, -5, 0, 100);
                self.agitators_funded(&o.owner, &o.target);
            }
            OperationKind::UncoverNetworks => {
                if let Some(x) = self
                    .sc_mut()
                    .networks
                    .iter_mut()
                    .find(|x| x.owner == o.target && x.target == o.owner)
                {
                    nudge(&mut x.strength, -50, 1, 100);
                }
            }
            _ => self.covert_success(content, o),
        }
    }
}
