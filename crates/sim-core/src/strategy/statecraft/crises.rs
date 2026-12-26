//! Diplomatic crises: a demand, weeks of posturing, the brink, and a way out.
use super::super::views::{name, target_name};
use super::*;

pub const DEMAND_DAYS: u32 = 14;
pub const POSTURING_DAYS: u32 = 42;
pub const BRINK_DAYS: u32 = 28;
/// Days a government needs between two moves in one crisis.
pub const MOVE_DAYS: u32 = 6;
/// Tension at which posturing turns into the brink.
pub const BRINK_AT: i32 = 65;
/// Leaning at which an uncommitted government picks a side by itself.
pub const COMMIT_AT: i32 = 42;
/// Uncertainty in how firm a cabinet really is.
pub(super) const NERVE: i32 = 12;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum CrisisDemand {
    OpenMarket,
    WithdrawInfluence {
        state: String,
    },
    RecogniseSphere {
        state: String,
    },
    StopProgramme,
    RegimeConcession,
    Reparations,
    ReleaseClient {
        client: CountryId,
    },
    HandOverDissidents,
    /// Let ships through a passage they closed.
    OpenPassage {
        strait: Strait,
    },
    /// Open the valves of the pipelines that feed us.
    RestoreFuel,
}
impl CrisisDemand {
    pub fn label(&self) -> &'static str {
        match self {
            Self::OpenMarket => "Open your market",
            Self::WithdrawInfluence { .. } => "Withdraw your influence",
            Self::RecogniseSphere { .. } => "Recognise our sphere",
            Self::StopProgramme => "Halt your weapons programme",
            Self::RegimeConcession => "Loosen your grip at home",
            Self::Reparations => "Pay for what you did",
            Self::ReleaseClient { .. } => "Release your client",
            Self::HandOverDissidents => "Hand over our dissidents",
            Self::OpenPassage { .. } => "Open the sea lane",
            Self::RestoreFuel => "Restore our fuel deliveries",
        }
    }
    /// What giving way would cost the target, in the points its cabinet weighs.
    pub fn severity(&self) -> i32 {
        match self {
            Self::OpenMarket => 12,
            Self::HandOverDissidents => 12,
            Self::OpenPassage { .. } => 14,
            Self::RestoreFuel => 11,
            Self::WithdrawInfluence { .. } => 16,
            Self::RecogniseSphere { .. } => 13,
            Self::Reparations => 20,
            Self::ReleaseClient { .. } => 24,
            Self::StopProgramme => 26,
            Self::RegimeConcession => 28,
        }
    }
    /// The war aim that matches the demand.
    pub fn war_goal(&self) -> WarGoal {
        match self {
            Self::Reparations => WarGoal::Reparations,
            Self::StopProgramme => WarGoal::Disarm,
            _ => WarGoal::Humiliate,
        }
    }
    pub fn place(&self) -> Option<&str> {
        match self {
            Self::WithdrawInfluence { state } | Self::RecogniseSphere { state } => Some(state),
            _ => None,
        }
    }
}
pub fn demand_text(content: &Content, demand: &CrisisDemand) -> String {
    match demand {
        CrisisDemand::WithdrawInfluence { state } => {
            format!("Withdraw from {}", target_name(content, state))
        }
        CrisisDemand::RecogniseSphere { state } => {
            format!("Recognise our lead in {}", target_name(content, state))
        }
        CrisisDemand::ReleaseClient { client } => format!("Release {}", name(content, client)),
        CrisisDemand::OpenPassage { strait } => format!("Open {}", strait.the()),
        other => other.label().into(),
    }
}
/// The same demand inside a sentence about the government it was made of.
fn demand_clause(content: &Content, demand: &CrisisDemand) -> String {
    match demand {
        CrisisDemand::OpenMarket => "open its market".into(),
        CrisisDemand::RecogniseSphere { state } => {
            format!("accept a rival's lead in {}", target_name(content, state))
        }
        CrisisDemand::StopProgramme => "halt its weapons programme".into(),
        CrisisDemand::RegimeConcession => "loosen its grip at home".into(),
        CrisisDemand::Reparations => "pay for what it did".into(),
        CrisisDemand::HandOverDissidents => "hand over the dissidents it shelters".into(),
        CrisisDemand::RestoreFuel => "restore fuel deliveries".into(),
        other => demand_text(content, other).to_lowercase_first(),
    }
}
simple_enum!(CrisisPhase { Demand => "Demand", Posturing => "Posturing", Brink => "The brink" });
simple_enum!(CrisisEnd { Conceded => "The demand was met", StoodDown => "The demand was dropped", Compromise => "A settlement", War => "War" });

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CrisisMove {
    /// Put the armed forces on alert and say so.
    Mobilise,
    ThreatenSanctions,
    RallyCouncil,
    /// Table half of the demand.
    OfferCompromise,
    BackChannel,
    /// Win over another power with a concrete promise.
    Sway {
        power: CountryId,
        promise: TreatyArticle,
        favour: bool,
    },
    AcceptCompromise,
    /// The target meets the demand, or the claimant drops it.
    GiveWay,
    GoToWar,
    /// A third government picks a side.
    Back {
        claimant: bool,
    },
    Mediate,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrisisPromise {
    pub from: CountryId,
    pub to: CountryId,
    pub article: TreatyArticle,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrisisEntry {
    pub day: CampaignDay,
    pub by: CountryId,
    pub text: String,
    pub escalation: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Crisis {
    pub id: u64,
    pub claimant: CountryId,
    pub target: CountryId,
    pub demand: CrisisDemand,
    pub started: CampaignDay,
    pub phase: CrisisPhase,
    pub phase_ends: CampaignDay,
    /// 0 calm through 100, where accidents happen.
    pub escalation: i32,
    pub claimant_backers: Vec<CountryId>,
    pub target_backers: Vec<CountryId>,
    /// Public commitment of each leader; it frightens the other and binds oneself.
    pub claimant_resolve: i32,
    pub target_resolve: i32,
    /// Private firmness, never shown without good intelligence.
    pub claimant_nerve: i32,
    pub target_nerve: i32,
    /// Quiet understanding built through back channels and mediation.
    pub goodwill: i32,
    /// Persuasion of undecided governments; positive favours the claimant.
    pub pulls: BTreeMap<CountryId, i32>,
    pub next_move: BTreeMap<CountryId, CampaignDay>,
    pub approached: BTreeMap<CountryId, CampaignDay>,
    pub promises: Vec<CrisisPromise>,
    /// The leader whose compromise is on the table.
    pub compromise: Option<CountryId>,
    pub mediators: Vec<CountryId>,
    pub log: Vec<CrisisEntry>,
}
impl Crisis {
    /// `Some(true)` for the claimant, `Some(false)` for the target.
    pub fn leads(&self, id: &CountryId) -> Option<bool> {
        if &self.claimant == id {
            Some(true)
        } else if &self.target == id {
            Some(false)
        } else {
            None
        }
    }
    /// The side a government has taken, leaders included.
    pub fn side(&self, id: &CountryId) -> Option<bool> {
        self.leads(id).or(if self.claimant_backers.contains(id) {
            Some(true)
        } else if self.target_backers.contains(id) {
            Some(false)
        } else {
            None
        })
    }
    pub fn leader(&self, claimant: bool) -> &CountryId {
        if claimant {
            &self.claimant
        } else {
            &self.target
        }
    }
    pub fn backers(&self, claimant: bool) -> &[CountryId] {
        if claimant {
            &self.claimant_backers
        } else {
            &self.target_backers
        }
    }
    pub fn resolve(&self, claimant: bool) -> i32 {
        if claimant {
            self.claimant_resolve
        } else {
            self.target_resolve
        }
    }
    fn resolve_mut(&mut self, claimant: bool) -> &mut i32 {
        if claimant {
            &mut self.claimant_resolve
        } else {
            &mut self.target_resolve
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SettledCrisis {
    pub claimant: CountryId,
    pub target: CountryId,
    pub demand: CrisisDemand,
    pub started: CampaignDay,
    pub ended: CampaignDay,
    pub end: CrisisEnd,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WarStake {
    pub war: u64,
    pub claimant: CountryId,
    pub target: CountryId,
    pub demand: CrisisDemand,
}

impl World {
    /// A crisis as it would stand on its first day, for previews and for the AI.
    pub fn draft_crisis(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        demand: &CrisisDemand,
    ) -> Crisis {
        let day = self.day;
        Crisis {
            id: 0,
            claimant: actor.clone(),
            target: target.clone(),
            demand: demand.clone(),
            started: day,
            phase: CrisisPhase::Demand,
            phase_ends: CampaignDay::new(day.units() + DEMAND_DAYS),
            escalation: 15,
            claimant_backers: vec![],
            target_backers: vec![],
            claimant_resolve: 10,
            target_resolve: 0,
            claimant_nerve: 0,
            target_nerve: 0,
            goodwill: 0,
            pulls: BTreeMap::new(),
            next_move: BTreeMap::new(),
            approached: BTreeMap::new(),
            promises: vec![],
            compromise: None,
            mediators: vec![],
            log: vec![CrisisEntry {
                day,
                by: actor.clone(),
                text: demand_text(content, demand),
                escalation: 15,
            }],
        }
    }
    pub(super) fn open_crisis(
        &mut self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        demand: &CrisisDemand,
    ) {
        let rival = self.sc().is_rival(actor, target);
        let mut crisis = self.draft_crisis(content, actor, target, demand);
        crisis.claimant_nerve = self.roll(&format!("nerve:{}", actor.0), 2 * NERVE + 1) - NERVE;
        crisis.target_nerve = self.roll(&format!("nerve:{}", target.0), 2 * NERVE + 1) - NERVE;
        let state = self.st_mut();
        crisis.id = state.allocate();
        state.statecraft.crises.push(crisis);
        self.shift_tension(3);
        self.add_infamy(
            actor,
            Self::demand_infamy(demand, rival),
            &format!("Pressed a demand on {}", name(content, target)),
        );
        self.incident(actor, target, "A public ultimatum", -12);
        let (me, them) = (name(content, actor), name(content, target));
        let what = demand_clause(content, demand);
        self.world_news(
            &[actor, target],
            &format!("Crisis: {me} confronts {them} with a demand to {what}."),
        );
    }
    fn crisis_mut(&mut self, id: u64) -> Option<&mut Crisis> {
        self.sc_mut().crises.iter_mut().find(|c| c.id == id)
    }
    fn crisis_log(&mut self, id: u64, by: &CountryId, text: String, escalation: i32) {
        let day = self.day;
        if let Some(c) = self.crisis_mut(id) {
            let before = c.escalation;
            nudge(&mut c.escalation, escalation, 0, 100);
            c.log.push(CrisisEntry {
                day,
                by: by.clone(),
                text,
                escalation: c.escalation - before,
            });
            if c.log.len() > 24 {
                c.log.remove(0);
            }
        }
    }
    /// Let the player know about every open move in a crisis they are part of.
    fn crisis_notice(&mut self, content: &Content, id: u64, by: &CountryId, text: &str) {
        let player = self.player.clone();
        let involved = self
            .sc()
            .crisis(id)
            .is_some_and(|c| c.leads(&player).is_some());
        let who = name(content, by);
        self.event(by, false, text.to_string());
        if involved && by != &player {
            self.event(&player, false, format!("{who}: {text}"));
        }
    }
    pub(super) fn apply_crisis_move(
        &mut self,
        content: &Content,
        id: &CountryId,
        crisis: u64,
        action: &CrisisMove,
        quote: &Quote,
    ) {
        use CrisisMove as M;
        let Some(c) = self.sc().crisis(crisis).cloned() else {
            return;
        };
        let claimant = c.leads(id).unwrap_or(true);
        let foe = c.leader(!claimant).clone();
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let next = CampaignDay::new(self.day.units() + MOVE_DAYS);
        if !matches!(
            action,
            M::AcceptCompromise | M::GiveWay | M::GoToWar | M::Back { .. }
        ) && let Some(x) = self.crisis_mut(crisis)
        {
            x.next_move.insert(id.clone(), next);
        }
        let firm = |w: &mut Self, by: i32| {
            if let Some(x) = w.crisis_mut(crisis) {
                nudge(x.resolve_mut(claimant), by, 0, 60);
            }
        };
        match action {
            M::Mobilise => {
                let n = self.nation_mut(id);
                n.mobilisation = match n.mobilisation {
                    Mobilisation::Peacetime => Mobilisation::Heightened,
                    _ => Mobilisation::Mobilised,
                };
                let text = format!(
                    "The armed forces move to {}.",
                    n.mobilisation.label().to_lowercase()
                );
                firm(self, 15);
                self.shift_tension(1);
                self.crisis_log(crisis, id, text.clone(), 14);
                self.crisis_notice(content, crisis, id, &text);
            }
            M::ThreatenSanctions => {
                firm(self, 11);
                let text = "Sanctions are drawn up and shown to the press.";
                self.crisis_log(crisis, id, text.into(), 8);
                self.crisis_notice(content, crisis, id, text);
            }
            M::RallyCouncil => {
                let weight = self.rally_weight(id) * if claimant { 1 } else { -1 };
                let others: Vec<CountryId> = self
                    .countries
                    .keys()
                    .filter(|p| c.side(p).is_none())
                    .cloned()
                    .collect();
                if let Some(x) = self.crisis_mut(crisis) {
                    for o in others {
                        nudge(x.pulls.entry(o).or_insert(0), weight, -40, 40);
                    }
                }
                firm(self, 5);
                let text = "The case is put to the world council.";
                self.crisis_log(crisis, id, text.into(), 4);
                self.crisis_notice(content, crisis, id, text);
            }
            M::OfferCompromise => {
                firm(self, -8);
                if let Some(x) = self.crisis_mut(crisis) {
                    x.compromise = Some(id.clone());
                }
                self.crisis_log(crisis, id, "A compromise is tabled.".into(), -8);
                if quote.acceptance.as_ref().is_some_and(Acceptance::accepted) {
                    self.end_crisis(content, crisis, CrisisEnd::Compromise);
                } else if refused {
                    if let Some(x) = self.crisis_mut(crisis) {
                        x.compromise = None;
                    }
                    let them = name(content, &foe);
                    self.crisis_log(crisis, &foe, "The compromise is rejected.".into(), 0);
                    self.event(id, false, format!("{them} rejects the compromise."));
                } else {
                    self.event(id, false, "Your compromise is on the table.");
                    let me = name(content, id);
                    self.event(
                        &foe,
                        true,
                        format!("{me} tables a compromise. Answer it in the world council."),
                    );
                }
            }
            M::BackChannel => {
                if let Some(x) = self.crisis_mut(crisis) {
                    nudge(&mut x.goodwill, 14, 0, 80);
                    nudge(&mut x.escalation, -7, 0, 100);
                }
                self.event(id, false, "Envoys meet quietly in a third country.");
            }
            M::Sway {
                power,
                promise,
                favour,
            } => {
                let them = name(content, power);
                let until = CampaignDay::new(self.day.units() + 21);
                if let Some(x) = self.crisis_mut(crisis) {
                    x.approached.insert(power.clone(), until);
                }
                if refused {
                    self.event(id, false, format!("{them} declines to take your side."));
                    return;
                }
                if *favour {
                    self.spend_favour(id, power);
                }
                if let Some(x) = self.crisis_mut(crisis) {
                    x.promises.push(CrisisPromise {
                        from: id.clone(),
                        to: power.clone(),
                        article: promise.clone(),
                    });
                }
                self.take_side(content, crisis, power, claimant);
            }
            M::AcceptCompromise => self.end_crisis(content, crisis, CrisisEnd::Compromise),
            M::GiveWay => self.end_crisis(
                content,
                crisis,
                if claimant {
                    CrisisEnd::StoodDown
                } else {
                    CrisisEnd::Conceded
                },
            ),
            M::GoToWar => {
                let goal = c.demand.war_goal();
                self.start_war(content, id, &foe, goal);
            }
            M::Back { claimant } => {
                let friend = c.leader(*claimant).clone();
                self.take_side(content, crisis, id, *claimant);
                self.owe_favour(id, &friend);
                self.shift_trust(&friend, id, 10);
            }
            M::Mediate => {
                if let Some(x) = self.crisis_mut(crisis) {
                    nudge(&mut x.goodwill, 16, 0, 80);
                    x.mediators.push(id.clone());
                }
                let text = "A mediator brings both sides to one table.";
                self.crisis_log(crisis, id, text.into(), -14);
                self.crisis_notice(content, crisis, id, text);
            }
        }
    }
    /// A third government commits itself in public.
    pub(super) fn take_side(
        &mut self,
        content: &Content,
        crisis: u64,
        id: &CountryId,
        claimant: bool,
    ) {
        let Some(c) = self.crisis_mut(crisis) else {
            return;
        };
        let list = if claimant {
            &mut c.claimant_backers
        } else {
            &mut c.target_backers
        };
        list.push(id.clone());
        list.sort();
        let (friend, foe) = (c.leader(claimant).clone(), c.leader(!claimant).clone());
        self.incident(id, &friend, "Stood by them in a crisis", 15);
        self.incident(id, &foe, "Took the other side in a crisis", -15);
        let (who, whom) = (name(content, id), name(content, &friend));
        self.crisis_log(crisis, id, format!("{who} stands with {whom}."), 5);
        let text = format!("{who} takes the side of {whom}.");
        let player = self.player.clone();
        for x in [id, &friend, &foe] {
            self.event(x, x != id && x == &player, text.clone());
        }
        if ![id, &friend, &foe].contains(&&player) {
            self.event(&player, false, format!("World news: {text}"));
        }
    }
    pub(super) fn step_crises(&mut self, content: &Content) {
        let open: Vec<u64> = self.sc().crises.iter().map(|c| c.id).collect();
        let day = self.day;
        for id in open {
            let Some(c) = self.sc().crisis(id).cloned() else {
                continue;
            };
            // Events elsewhere can take the quarrel out of diplomats' hands.
            if self.st().nations[&c.target].overlord.as_ref() == Some(&c.claimant)
                || self.st().nations[&c.claimant].overlord.is_some()
                || self.st().at_war(&c.claimant, &c.target)
                || self.st().has_pact(&c.claimant, &c.target, Pact::Alliance)
            {
                self.sc_mut().crises.retain(|x| x.id != id);
                continue;
            }
            let age = day.units() - c.started.units();
            if age > 0 && age.is_multiple_of(7) {
                self.crisis_week(content, id);
                if self.sc().crisis(id).is_none() {
                    continue;
                }
                if let Some(x) = self.crisis_mut(id) {
                    nudge(&mut x.escalation, 3, 0, 100);
                }
            }
            let Some(c) = self.sc().crisis(id).cloned() else {
                continue;
            };
            self.crisis_clock(content, &c);
        }
    }
    /// Move a crisis to its next phase, warn the player, or end it.
    fn crisis_clock(&mut self, content: &Content, c: &Crisis) {
        let day = self.day.units();
        let player = self.player.clone();
        let party = c.leads(&player);
        let boiled = c.phase == CrisisPhase::Posturing && c.escalation >= BRINK_AT;
        if boiled || c.phase_ends.units() <= day + 1 {
            let next = match c.phase {
                CrisisPhase::Demand => Some((CrisisPhase::Posturing, POSTURING_DAYS)),
                CrisisPhase::Posturing => Some((CrisisPhase::Brink, BRINK_DAYS)),
                CrisisPhase::Brink => None,
            };
            let Some((phase, days)) = next else {
                self.crisis_verdict(content, c.id);
                return;
            };
            if let Some(x) = self.crisis_mut(c.id) {
                x.phase = phase;
                x.phase_ends = CampaignDay::new(day + days);
            }
            if phase == CrisisPhase::Brink {
                self.shift_tension(3);
                let (a, b) = (name(content, &c.claimant), name(content, &c.target));
                self.world_news(
                    &[&c.claimant, &c.target],
                    &format!("{a} and {b} are on the brink of war."),
                );
            } else if party.is_some() {
                self.event(
                    &player,
                    true,
                    format!(
                        "The crisis over the demand to {} enters its second phase. Governments are choosing sides.",
                        demand_clause(content, &c.demand)
                    ),
                );
            }
        } else if let Some(claimant) = party
            && c.phase == CrisisPhase::Brink
            && c.phase_ends.units() == day + 8
        {
            let them = name(content, c.leader(!claimant));
            self.event(
                &player,
                true,
                if claimant {
                    format!("One week left: go to war with {them}, settle, or be seen to back down.")
                } else {
                    format!("One week left before {them} must choose between war and retreat. Any last word?")
                },
            );
        }
    }
    /// The clock has run out at the brink.
    fn crisis_verdict(&mut self, content: &Content, id: u64) {
        let Some(c) = self.sc().crisis(id).cloned() else {
            return;
        };
        let target_yields =
            c.target != self.player && self.crisis_give_way(content, &c, false, true).accepted();
        if target_yields {
            self.end_crisis(content, id, CrisisEnd::Conceded);
            return;
        }
        if c.claimant != self.player && self.claimant_fights(content, &c) {
            let war = StrategyAction::Statecraft(StatecraftOrder::Crisis {
                crisis: id,
                action: CrisisMove::GoToWar,
            });
            if self.ai_order(content, &c.claimant, war) {
                return;
            }
        }
        self.end_crisis(content, id, CrisisEnd::StoodDown);
    }
    /// Consequences of a crisis that ended without war.
    pub(super) fn end_crisis(&mut self, content: &Content, id: u64, end: CrisisEnd) {
        let list = &mut self.sc_mut().crises;
        let Some(index) = list.iter().position(|c| c.id == id) else {
            return;
        };
        let c = list.remove(index);
        let (a, b) = (&c.claimant, &c.target);
        let (an, bn) = (name(content, a), name(content, b));
        let what = demand_clause(content, &c.demand);
        let text = match end {
            CrisisEnd::Conceded => {
                let rival = self.sc().is_rival(a, b);
                self.nation_mut(a).gain_prestige(if rival { 13 } else { 8 });
                self.nation_mut(b).gain_prestige(-10);
                self.add_infamy(
                    a,
                    1 + c.demand.severity() / 6,
                    &format!("Forced {bn} to give way"),
                );
                self.incident(a, b, "Gave way in a crisis", -18);
                self.enforce_demand(content, a, b, &c.demand, true);
                format!("{bn} gives way to {an} and agrees to {what}.")
            }
            CrisisEnd::StoodDown => {
                self.nation_mut(a).gain_prestige(-10);
                let rival = self.sc().is_rival(b, a);
                self.nation_mut(b).gain_prestige(if rival { 11 } else { 6 });
                let place = c.demand.place().map(str::to_string);
                self.add_ground(
                    content,
                    a,
                    b,
                    GroundKind::RefusedDemand,
                    place.as_deref(),
                    15,
                );
                self.incident(a, b, "An ultimatum that came to nothing", -6);
                format!("{an} backs down: {bn} will not {what}.")
            }
            CrisisEnd::Compromise => {
                self.nation_mut(a).gain_prestige(3);
                self.nation_mut(b).gain_prestige(3);
                self.shift_trust(a, b, 6);
                self.shift_trust(b, a, 6);
                self.incident(a, b, "A crisis settled at the table", 10);
                self.enforce_demand(content, a, b, &c.demand, false);
                for m in &c.mediators {
                    self.nation_mut(m).gain_prestige(6);
                    self.incident(m, a, "Mediated a settlement", 6);
                    self.incident(m, b, "Mediated a settlement", 6);
                }
                format!("{an} and {bn} settle their crisis over the demand to {what}.")
            }
            CrisisEnd::War => String::new(),
        };
        self.shift_tension(if end == CrisisEnd::Compromise { -5 } else { -3 });
        self.honour_promises(content, &c);
        self.record_crisis(&c, end);
        self.world_news(&[a, b], &text);
    }
    fn record_crisis(&mut self, c: &Crisis, end: CrisisEnd) {
        let ended = self.day;
        let list = &mut self.sc_mut().settled_crises;
        list.push(SettledCrisis {
            claimant: c.claimant.clone(),
            target: c.target.clone(),
            demand: c.demand.clone(),
            started: c.started,
            ended,
            end,
        });
        if list.len() > 80 {
            list.remove(0);
        }
    }
    /// Whoever was promised something for their support receives it, win or lose.
    fn honour_promises(&mut self, content: &Content, c: &Crisis) {
        for p in &c.promises {
            if self.st().at_war(&p.from, &p.to)
                || self
                    .article_legal(content, &p.from, &p.to, &p.article)
                    .is_err()
            {
                // What can no longer be delivered is owed as a favour instead.
                self.owe_favour(&p.to, &p.from);
                continue;
            }
            self.enact_treaty(
                content,
                &p.from,
                &p.to,
                std::slice::from_ref(&p.article),
                &[],
                3,
                false,
            );
            self.shift_trust(&p.to, &p.from, 8);
        }
    }
    pub(in crate::strategy) fn enforce_demand(
        &mut self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        demand: &CrisisDemand,
        full: bool,
    ) {
        use TreatyArticle as A;
        let years = if full { 5 } else { 2 };
        let pick = |a: i32, b: i32| if full { a } else { b };
        let impose = |w: &mut Self, article: A| {
            if w.article_legal(content, target, actor, &article).is_ok() {
                w.enact_treaty(content, target, actor, &[article], &[], years, true);
            }
        };
        match demand {
            CrisisDemand::OpenMarket => impose(self, A::TradeAccess),
            CrisisDemand::HandOverDissidents => impose(self, A::Extradition),
            CrisisDemand::OpenPassage { strait } => {
                self.force_passage(content, actor, target, *strait, full);
            }
            CrisisDemand::RestoreFuel => self.force_valves(actor, target, full),
            CrisisDemand::WithdrawInfluence { state } => {
                impose(
                    self,
                    A::NonInterference {
                        state: state.clone(),
                    },
                );
                if let Some(m) = self.st_mut().minors.get_mut(state) {
                    if let Some(v) = m.influence.get_mut(target) {
                        *v = (*v - pick(40, 20)).max(1);
                    }
                    m.gain(actor, pick(10, 5));
                }
                self.recall_from(target, state);
            }
            CrisisDemand::RecogniseSphere { state } => {
                // Recognition itself moves ten points.
                impose(
                    self,
                    A::SphereRecognition {
                        state: state.clone(),
                    },
                );
                if let Some(m) = self.st_mut().minors.get_mut(state) {
                    m.gain(actor, pick(15, 2));
                }
            }
            CrisisDemand::StopProgramme => {
                self.freeze_nuclear_programme(target);
                let until = Some(CampaignDay::new(self.day.units() + 1095));
                let n = self.nation_mut(target);
                n.readiness = (n.readiness - pick(15, 8)).max(0);
                n.modifiers.push(Modifier {
                    kind: EffectKind::Combat,
                    amount: -pick(10, 5),
                    until,
                    source: HALTED.into(),
                    growing_to: None,
                });
            }
            CrisisDemand::RegimeConcession => {
                let c = &mut **self.countries.get_mut(target).expect("country");
                nudge(&mut c.elite_support, -pick(10, 5), 0, 100);
                impose(self, A::PoliticalReform);
            }
            CrisisDemand::Reparations => {
                let sum = self.bps(content, target, pick(80, 35)).min(self.bps(
                    content,
                    actor,
                    pick(200, 90),
                ));
                let paid = self.strategy_spend(
                    target,
                    Account::External,
                    sum,
                    "Reparations agreed in a crisis",
                    false,
                );
                if paid > 0 {
                    self.strategy_receive(actor, paid, "Reparations won in a crisis");
                }
            }
            CrisisDemand::ReleaseClient { client } => {
                let n = self.nation_mut(client);
                if n.overlord.as_ref() == Some(target) {
                    n.overlord = None;
                    n.overlord_since = None;
                    n.gain_prestige(6);
                    self.incident(actor, client, "Won their freedom", 30);
                }
            }
        }
        self.review_spheres(content);
    }
    /// Called at the end of every declaration of war.
    pub(in crate::strategy) fn statecraft_war_began(
        &mut self,
        content: &Content,
        war: u64,
        attacker: &CountryId,
        defender: &CountryId,
        (opinion, sanctioned): (i32, bool),
        case: &WarCase,
    ) {
        let them = name(content, defender);
        let index = self
            .sc()
            .crises
            .iter()
            .position(|c| c.leads(attacker).is_some() && c.leads(defender).is_some());
        let crisis = index.map(|i| self.sc_mut().crises.remove(i));
        let habit = self.habitual_infamy(attacker);
        match crisis {
            Some(c) if &c.claimant == attacker && c.phase == CrisisPhase::Brink => {
                self.add_infamy(
                    attacker,
                    Self::reasoned(8 + habit, case, true),
                    &format!("Carried a crisis with {them} to war"),
                );
                for b in &c.claimant_backers {
                    self.backer_acts(content, war, b, attacker, defender, true);
                }
                for b in &c.target_backers {
                    self.backer_acts(content, war, b, defender, attacker, false);
                }
                self.sc_mut().stakes.push(WarStake {
                    war,
                    claimant: c.claimant.clone(),
                    target: c.target.clone(),
                    demand: c.demand.clone(),
                });
                self.honour_promises(content, &c);
                self.record_crisis(&c, CrisisEnd::War);
            }
            other => {
                let blow = Self::surprise_infamy(opinion, sanctioned) + habit;
                let blow = Self::reasoned(blow, case, false);
                self.add_infamy(attacker, blow, &format!("Attacked {them} without warning"));
                self.shift_world_trust(attacker, defender, -10);
                if let Some(c) = other {
                    self.honour_promises(content, &c);
                    self.record_crisis(&c, CrisisEnd::War);
                }
            }
        }
        self.remember(attacker, defender, "War", -40);
        self.shift_trust(defender, attacker, -40);
    }
    /// What a declaration of war today would do to the attacker's name.
    pub(in crate::strategy) fn war_infamy_line(
        &self,
        actor: &CountryId,
        target: &CountryId,
        opinion: i32,
        case: &WarCase,
    ) -> String {
        let ready =
            self.sc().crises.iter().any(|c| {
                &c.claimant == actor && &c.target == target && c.phase == CrisisPhase::Brink
            });
        let habit = self.habitual_infamy(actor);
        let known = if habit > 0 {
            format!(" ({habit} of it for your other recent wars)")
        } else {
            String::new()
        };
        if ready {
            format!(
                "+{} infamy: you went through a crisis first{known}",
                Self::reasoned(8 + habit, case, true)
            )
        } else {
            let sanctioned = self.hard_sanctions(actor, target);
            format!(
                "+{} infamy: no crisis led up to this war{known}",
                Self::reasoned(
                    Self::surprise_infamy(opinion, sanctioned) + habit,
                    case,
                    false
                )
            )
        }
    }
    /// Good grounds take some of the sting out of an attack, greed adds to it. A crisis
    /// that was carried to the brink has already had that discount.
    fn reasoned(blow: i32, case: &WarCase, crisis: bool) -> i32 {
        let change = if crisis {
            case.infamy.max(0)
        } else {
            case.infamy
        };
        (blow + change).max(4)
    }
    /// One war can be explained; the second and third in five years start to look like a habit.
    fn habitual_infamy(&self, id: &CountryId) -> i32 {
        let state = self.st();
        let since = self.day.units().saturating_sub(1825);
        let past = state
            .concluded
            .iter()
            .filter(|w| &w.attacker == id && w.started.units() >= since)
            .count();
        6 * past.min(2) as i32
    }
    /// Infamy for a war that no crisis led up to.
    pub(super) fn surprise_infamy(opinion: i32, sanctioned: bool) -> i32 {
        if opinion < -60 || sanctioned { 22 } else { 28 }
    }
    /// A demand carried to war is settled by the war's outcome.
    pub(super) fn settle_war_stakes(&mut self, content: &Content) {
        let over: Vec<WarStake> = self
            .sc()
            .stakes
            .iter()
            .filter(|s| self.st().war(s.war).is_none())
            .cloned()
            .collect();
        for s in over {
            self.sc_mut().stakes.retain(|x| x.war != s.war);
            let won = self
                .st()
                .concluded
                .iter()
                .rev()
                .find(|w| w.attacker == s.claimant && w.defender == s.target)
                .is_some_and(|w| w.winner.as_ref() == Some(&s.claimant));
            // The peace itself already collects reparations.
            if won && s.demand != CrisisDemand::Reparations {
                self.enforce_demand(content, &s.claimant, &s.target, &s.demand, true);
                let text = format!(
                    "The peace also settles the old demand: {}.",
                    demand_text(content, &s.demand).to_lowercase_first()
                );
                let player = self.player.clone();
                for x in [&s.claimant, &s.target] {
                    self.event(x, x == &player, text.clone());
                }
            }
        }
    }
}
pub(in crate::strategy) const HALTED: &str = "Weapons programme halted under pressure";
