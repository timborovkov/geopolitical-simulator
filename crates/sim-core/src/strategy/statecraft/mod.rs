//! Statecraft: remembered conduct, infamy, negotiated treaties, diplomatic crises,
//! the world council, blocs and intelligence.
//!
//! Every opening value here (trust, infamy, bloc membership, energy exporters, vote
//! weights) is an AUTHORED GAME VALUE for a 1 January 2000 start, not a measurement.
//! Bloc names are original descriptions of groupings, not the names of institutions.
mod ai;
mod ai_crises;
mod alliances;
mod blocs;
mod council;
mod council_votes;
mod crises;
mod embassies;
mod espionage;
mod flashpoints;
mod intelligence;
mod interests;
mod memory;
mod pressure;
mod treaties;
mod treaty_orders;
pub use alliances::*;
pub use blocs::*;
pub use council::*;
pub use crises::*;
pub use embassies::*;
pub use espionage::*;
pub use flashpoints::*;
pub use intelligence::*;
pub use interests::*;
pub use treaties::*;

use super::*;

/// Infamy at which other powers start to organise against a government.
pub const CONTAINMENT_AT: i32 = 32;
/// Infamy at which cabinets become wary of new commitments.
pub const WARY_AT: i32 = 25;
pub const FAVOUR_CAP: i32 = 5;
pub const MAX_RIVALS: usize = 2;
/// Rivalries are not declared for a season.
pub const RIVALRY_DAYS: u32 = 720;
/// How much a favour adds when it is called in.
pub const FAVOUR_WEIGHT: i32 = 22;
pub(super) const OFFER_DAYS: u32 = 45;

/// What one government has learned to expect from another.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Esteem {
    /// -100 through 100.
    pub trust: i32,
    /// Favours the other government owes this one.
    pub favours: i32,
    /// Set while this government names the other its rival.
    pub rival_since: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Incident {
    pub day: CampaignDay,
    pub actor: CountryId,
    pub target: CountryId,
    pub text: String,
    /// Opinion moved on the day itself.
    pub amount: i32,
    /// What is still remembered of it.
    pub left: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InfamyNote {
    pub day: CampaignDay,
    pub amount: i32,
    pub reason: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Infamy {
    pub level: i32,
    /// Most recent causes, newest last.
    pub notes: Vec<InfamyNote>,
}
/// Powers that have agreed to stand together against one government.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Containment {
    pub target: CountryId,
    pub members: Vec<CountryId>,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StatecraftOfferKind {
    /// The draft is written from the sender's side.
    Treaty(TreatyDraft),
    JoinBloc {
        bloc: u64,
    },
    Embassy(EmbassyOffer),
    Ally(AllyRequest),
    /// Help against a third government.
    Trade(TradeAppeal),
}
/// Something on the player's desk.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatecraftOffer {
    pub id: u64,
    pub from: CountryId,
    pub kind: StatecraftOfferKind,
    pub expires: CampaignDay,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatecraftState {
    /// Observer, then the government observed.
    pub esteem: BTreeMap<CountryId, BTreeMap<CountryId, Esteem>>,
    pub infamy: BTreeMap<CountryId, Infamy>,
    pub incidents: Vec<Incident>,
    pub containments: Vec<Containment>,
    pub offers: Vec<StatecraftOffer>,
    pub treaties: Vec<Treaty>,
    pub crises: Vec<Crisis>,
    pub settled_crises: Vec<SettledCrisis>,
    /// Demands that a war is now deciding.
    pub stakes: Vec<WarStake>,
    pub docket: Vec<CouncilMotion>,
    pub resolutions: Vec<Resolution>,
    pub votes: Vec<VoteRecord>,
    pub blocs: Vec<PowerBloc>,
    pub networks: Vec<SpyNetwork>,
    pub operations: Vec<SpyOperation>,
    /// Counter-intelligence effort, 0 through 3.
    pub counter_intelligence: BTreeMap<CountryId, i32>,
    pub embassies: EmbassyState,
    /// Services, officers, evidence and what the player knows of others.
    #[serde(default)]
    pub espionage: EspionageState,
    /// What stands behind each alliance pact, sorted by pair.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alliances: Vec<AllianceBond>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flashpoints: Vec<Flashpoint>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StatecraftOrder {
    DeclareRivalry {
        target: CountryId,
    },
    EndRivalry {
        target: CountryId,
    },
    ProposeTreaty {
        target: CountryId,
        draft: TreatyDraft,
    },
    AnswerOffer {
        offer: u64,
        accept: bool,
    },
    BreakTreaty {
        treaty: u64,
    },
    RenewTreaty {
        treaty: u64,
    },
    StartCrisis {
        target: CountryId,
        demand: CrisisDemand,
    },
    Crisis {
        crisis: u64,
        action: CrisisMove,
    },
    TableMotion {
        motion: Motion,
    },
    CastVote {
        motion: u64,
        ballot: Ballot,
    },
    Lobby {
        motion: u64,
        voter: String,
        support: bool,
        /// Spend a favour the voter owes instead of ordinary persuasion.
        favour: bool,
    },
    FoundBloc {
        name: String,
        principle: BlocPrinciple,
        partner: CountryId,
    },
    InviteToBloc {
        bloc: u64,
        target: CountryId,
    },
    JoinBloc {
        bloc: u64,
    },
    LeaveBloc {
        bloc: u64,
    },
    ExpelFromBloc {
        bloc: u64,
        target: CountryId,
    },
    HostSummit {
        bloc: u64,
    },
    AdoptPrinciple {
        bloc: u64,
        principle: BlocPrinciple,
    },
    JoinContainment {
        target: CountryId,
    },
    LeaveContainment {
        target: CountryId,
    },
    BuildNetwork {
        target: CountryId,
    },
    CloseNetwork {
        target: CountryId,
    },
    SetCounterIntelligence {
        level: i32,
    },
    RunOperation {
        target: CountryId,
        operation: OperationKind,
    },
    Embassy(EmbassyOrder),
    Intelligence(IntelligenceOrder),
    Alliance {
        target: CountryId,
        action: AllianceMove,
    },
    /// Answer a call to arms with money and arms, but no soldiers.
    AnswerCallWithAid {
        proposal: u64,
    },
    Flashpoint {
        flashpoint: FlashpointId,
        action: FlashpointMove,
    },
}

/// Infamy each power starts with: how the others already regard its conduct.
const OPENING_INFAMY: [(&str, i32); 6] = [
    ("PRK", 32),
    ("MMR", 20),
    ("IRN", 18),
    ("RUS", 14),
    ("USA", 8),
    ("CHN", 8),
];
/// Lasting effects owned by this system; anything else is left alone.
const OWN_SOURCES: [&str; 14] = [
    UPKEEP_SOURCE,
    "Treaties in force",
    "Security bloc",
    "Economic bloc",
    "Ideological bloc",
    "World council resolutions",
    "World council sanctions",
    "Containment",
    "Intelligence service",
    BUDGET_SOURCE,
    POWERS_SOURCE,
    "Bases abroad",
    "Allied soldiers stationed here",
    "Disputes you settled",
];

impl StatecraftState {
    pub(super) fn opening(content: &Content) -> Self {
        let mut state = Self::default();
        let Some(rules) = &content.strategy else {
            return state;
        };
        for r in &rules.relations {
            let allied = r.pacts.contains(&Pact::Alliance);
            let trust = r.opinion / 3 + if allied { 15 } else { 0 };
            for (x, y) in [(&r.a, &r.b), (&r.b, &r.a)] {
                state.esteem.entry(x.clone()).or_default().insert(
                    y.clone(),
                    Esteem {
                        trust,
                        favours: 0,
                        rival_since: (r.opinion <= -55)
                            .then(|| content.start_day().ok())
                            .flatten(),
                    },
                );
            }
        }
        for n in &rules.nations {
            let level = OPENING_INFAMY
                .iter()
                .find(|(c, _)| *c == n.country.0)
                .map_or(0, |(_, v)| *v);
            state.infamy.insert(
                n.country.clone(),
                Infamy {
                    level,
                    notes: if level > 0 {
                        vec![InfamyNote {
                            day: content.start_day().unwrap_or(CampaignDay::new(0)),
                            amount: level,
                            reason: "Reputation at the turn of the century".into(),
                        }]
                    } else {
                        vec![]
                    },
                },
            );
            // Closed systems watch their visitors more closely.
            let watch = content
                .country(&n.country)
                .map_or(1, |d| if d.regime.competitive() { 1 } else { 2 });
            state.counter_intelligence.insert(n.country.clone(), watch);
        }
        state.blocs = blocs::opening_blocs(content);
        state.embassies = EmbassyState::opening(content);
        state.espionage = EspionageState::opening(content);
        state.alliances = alliances::opening_bonds(content);
        state.flashpoints = flashpoints::opening_flashpoints();
        state
    }
    pub fn esteem(&self, observer: &CountryId, subject: &CountryId) -> Esteem {
        self.esteem
            .get(observer)
            .and_then(|m| m.get(subject))
            .cloned()
            .unwrap_or_default()
    }
    pub(super) fn esteem_mut(&mut self, observer: &CountryId, subject: &CountryId) -> &mut Esteem {
        self.esteem
            .entry(observer.clone())
            .or_default()
            .entry(subject.clone())
            .or_default()
    }
    pub fn is_rival(&self, a: &CountryId, b: &CountryId) -> bool {
        self.esteem(a, b).rival_since.is_some()
    }
    pub fn rivals<'a>(&'a self, id: &CountryId) -> Vec<&'a CountryId> {
        self.esteem.get(id).map_or(vec![], |m| {
            m.iter()
                .filter(|(_, e)| e.rival_since.is_some())
                .map(|(c, _)| c)
                .collect()
        })
    }
    pub fn treaties_between<'a>(
        &'a self,
        a: &'a CountryId,
        b: &'a CountryId,
    ) -> impl Iterator<Item = &'a Treaty> {
        self.treaties
            .iter()
            .filter(move |t| t.binds(a) && t.binds(b))
    }
    pub fn containment(&self, target: &CountryId) -> Option<&Containment> {
        self.containments.iter().find(|c| &c.target == target)
    }
    pub fn crisis(&self, id: u64) -> Option<&Crisis> {
        self.crises.iter().find(|c| c.id == id)
    }
    pub fn bloc(&self, id: u64) -> Option<&PowerBloc> {
        self.blocs.iter().find(|b| b.id == id)
    }
    pub fn blocs_of<'a>(&'a self, id: &'a CountryId) -> impl Iterator<Item = &'a PowerBloc> {
        self.blocs.iter().filter(move |b| b.members.contains(id))
    }
    pub fn share_bloc(&self, a: &CountryId, b: &CountryId) -> bool {
        self.blocs_of(a).any(|x| x.members.contains(b))
    }
}

/// Raise a value that must stay between two bounds.
fn nudge(value: &mut i32, by: i32, low: i32, high: i32) {
    *value = (*value + by).clamp(low, high);
}
/// "a", "a and b", "a, b and c"
pub(in crate::strategy) fn and_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

impl World {
    pub(super) fn sc(&self) -> &StatecraftState {
        &self.st().statecraft
    }
    pub(super) fn sc_mut(&mut self) -> &mut StatecraftState {
        &mut self.st_mut().statecraft
    }

    // ---- Daily, monthly and orders -------------------------------------------

    /// Every day, after agendas, recruits and wars have moved.
    pub(in crate::strategy) fn statecraft_daily(&mut self, content: &Content, ids: &[CountryId]) {
        // Foreign ministries work on different days, so news arrives spread out.
        for (i, id) in ids.iter().enumerate() {
            if self.day.units() % 30 == (2 * i as u32 + 1) % 30 && id != &self.player {
                self.statecraft_ai(content, id);
            }
        }
        self.end_noticed_alliances(content);
        self.reconcile_alliances();
        self.settle_war_stakes(content);
        self.step_crises(content);
        self.finish_operations(content);
        self.council_day(content);
        let day = self.day;
        let lapsed: Vec<StatecraftOffer> = self
            .sc()
            .offers
            .iter()
            .filter(|o| o.expires <= day)
            .cloned()
            .collect();
        for offer in lapsed {
            self.sc_mut().offers.retain(|o| o.id != offer.id);
            let player = self.player.clone();
            let them = super::views::name(content, &offer.from);
            if let StatecraftOfferKind::Ally(request) = &offer.kind {
                self.answer_ally_request(content, &offer.from, request, false);
            }
            self.event(
                &player,
                false,
                format!("{them} withdraws its unanswered offer."),
            );
        }
        self.expire_treaties(content);
        self.embassies_daily(content);
        self.espionage_daily(content);
        self.refresh_statecraft(content);
    }
    /// Every thirtieth day, after the strategic cash settlement.
    pub(in crate::strategy) fn statecraft_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        let day = self.day;
        for i in &mut self.sc_mut().incidents {
            let step = (i.amount.abs() + 17) / 18;
            i.left -= i.left.signum() * step.min(i.left.abs());
        }
        self.sc_mut().incidents.retain(|i| i.left != 0);
        // Nobody forgets while the guns are still firing or the garrisons still there.
        let wars = self.st().wars.iter().map(|w| w.attacker.clone());
        let garrisons = self
            .th()
            .holdings
            .values()
            .filter(|h| !h.annexed)
            .map(|h| h.owner.clone());
        let live: std::collections::BTreeSet<CountryId> = wars.chain(garrisons).collect();
        let odd = (day.units() / 30) % 2 == 1;
        for (id, i) in &mut self.sc_mut().infamy {
            if !live.contains(id) || odd {
                i.level = (i.level - 1).max(0);
            }
        }
        // Kept agreements build confidence; idle suspicion slowly wears off.
        for id in ids {
            for other in ids {
                if id == other {
                    continue;
                }
                let state = self.st();
                let kept = state.statecraft.treaties_between(id, other).count() as i32
                    + i32::from(state.has_pact(id, other, Pact::Alliance));
                let trust = self.trust(id, other);
                let mending = trust < 0 && day.units().is_multiple_of(60);
                if (kept > 0 && trust < 60) || mending {
                    self.shift_trust(id, other, 1);
                }
            }
        }
        self.step_alliances(content);
        self.step_flashpoints(content);
        self.review_containment(content, ids);
        self.step_blocs(content);
        self.step_networks(content);
        self.embassies_monthly(content);
        self.espionage_monthly(content, ids);
        self.refresh_statecraft(content);
    }
    /// Rebuild every lasting effect of treaties, blocs, resolutions and agencies.
    pub(in crate::strategy) fn refresh_statecraft(&mut self, content: &Content) {
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in ids {
            let mut wanted: Vec<(&'static str, EffectKind, i32)> = vec![];
            self.treaty_effects(content, &id, &mut wanted);
            self.bloc_effects(content, &id, &mut wanted);
            self.council_effects(&id, &mut wanted);
            self.embassy_effects(&id, &mut wanted);
            self.alliance_effects(&id, &mut wanted);
            self.espionage_effects(&id, &mut wanted);
            if let Some(c) = self.sc().containment(&id) {
                wanted.push((
                    "Containment",
                    EffectKind::Income,
                    -(4 * c.members.len() as i32).min(24),
                ));
            }
            let service = 3 * self.sc().networks.iter().filter(|n| n.owner == id).count() as i32
                + 4 * self.counter_intelligence(&id);
            wanted.push(("Intelligence service", EffectKind::InfluenceGain, -service));
            wanted.retain(|w| w.2 != 0);
            let n = self.nation_mut(&id);
            let current: Vec<(&str, EffectKind, i32)> = n
                .modifiers
                .iter()
                .filter(|m| m.until.is_none() && OWN_SOURCES.contains(&m.source.as_str()))
                .map(|m| (m.source.as_str(), m.kind, m.amount))
                .collect();
            if current != wanted {
                n.modifiers
                    .retain(|m| m.until.is_some() || !OWN_SOURCES.contains(&m.source.as_str()));
                for (source, kind, amount) in wanted {
                    n.set_modifier(source, kind, amount);
                }
            }
        }
    }
    /// Another power, never the actor itself.
    fn other_power(
        &self,
        content: &Content,
        actor: &CountryId,
        t: &CountryId,
    ) -> Result<String, String> {
        if actor == t {
            return Err("Choose another government.".into());
        }
        if !self.st().nations.contains_key(t) {
            return Err("Unknown government.".into());
        }
        Ok(super::views::name(content, t))
    }
    /// Price, legality and plain-language consequences. The shared quote then checks
    /// that the government can pay.
    pub(in crate::strategy) fn statecraft_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &StatecraftOrder,
    ) -> Result<Quote, String> {
        use StatecraftOrder as O;
        let mut q = Quote::default();
        match order {
            O::DeclareRivalry { target } => {
                let them = self.other_power(content, actor, target)?;
                let state = self.st();
                if self.sc().is_rival(actor, target) {
                    return Err(format!("{them} is already your rival."));
                }
                if state.has_pact(actor, target, Pact::Alliance)
                    || self.sc().share_bloc(actor, target)
                {
                    return Err(format!(
                        "{them} is your partner; leave that arrangement first."
                    ));
                }
                if state.opinion(actor, target) > 10 {
                    return Err(format!(
                        "Relations with {them} are too warm for a credible rivalry (10 or below)."
                    ));
                }
                if self.sc().rivals(actor).len() >= MAX_RIVALS {
                    return Err(format!(
                        "{MAX_RIVALS} rivals at most; end one rivalry first."
                    ));
                }
                q.influence = 10;
                q.lines = vec![
                    format!("Demands on {them} cost 10 less influence and half the infamy"),
                    format!("+5 prestige whenever {them} backs down to you"),
                    "Relations settle 12 points colder".into(),
                    format!("Lasts at least {} years", RIVALRY_DAYS / 360),
                ];
            }
            O::EndRivalry { target } => {
                let them = self.other_power(content, actor, target)?;
                let Some(since) = self.sc().esteem(actor, target).rival_since else {
                    return Err(format!("{them} is not your rival."));
                };
                let free = CampaignDay::new(since.units() + RIVALRY_DAYS);
                if free > self.day {
                    return Err(format!(
                        "A rivalry cannot be dropped before {}.",
                        spelled(free)
                    ));
                }
                q.influence = 5;
                q.lines = vec![format!("+8 opinion with {them}")];
            }
            O::AnswerOffer { offer, accept } => {
                if actor != &self.player {
                    return Err("This offer belongs to another government.".into());
                }
                let offer = self
                    .sc()
                    .offers
                    .iter()
                    .find(|o| o.id == *offer)
                    .ok_or("That offer has been withdrawn.")?;
                let them = super::views::name(content, &offer.from);
                match (&offer.kind, accept) {
                    (_, false) => q.lines.push(format!("−2 opinion with {them}")),
                    (StatecraftOfferKind::Treaty(draft), true) => {
                        self.treaty_legal(content, &offer.from, actor, draft)?;
                        q.cash = Money(self.treaty_cash(content, &offer.from, actor, draft).1);
                        q.lines = self.treaty_lines(content, &offer.from, actor, draft);
                    }
                    (StatecraftOfferKind::JoinBloc { bloc }, true) => {
                        self.bloc_join_legal(content, actor, *bloc)?;
                        q.lines = self.bloc_lines(content, *bloc);
                    }
                    (StatecraftOfferKind::Embassy(e), true) => {
                        self.embassy_offer_terms(content, &offer.from, *e, &mut q)?;
                    }
                    (StatecraftOfferKind::Ally(request), true) => {
                        return self.ally_request_terms(content, &offer.from, request);
                    }
                    (StatecraftOfferKind::Trade(appeal), true) => {
                        return self.appeal_terms(content, &offer.from, appeal);
                    }
                }
            }
            O::ProposeTreaty { .. } | O::BreakTreaty { .. } | O::RenewTreaty { .. } => {
                return self.treaty_order_terms(content, actor, order);
            }
            O::StartCrisis { target, demand } => {
                return self.crisis_start_terms(content, actor, target, demand);
            }
            O::Crisis { crisis, action } => {
                return self.crisis_move_terms(content, actor, *crisis, action);
            }
            O::TableMotion { .. } | O::CastVote { .. } | O::Lobby { .. } => {
                return self.council_terms(content, actor, order);
            }
            O::FoundBloc { .. }
            | O::InviteToBloc { .. }
            | O::JoinBloc { .. }
            | O::LeaveBloc { .. }
            | O::ExpelFromBloc { .. }
            | O::HostSummit { .. }
            | O::AdoptPrinciple { .. } => return self.bloc_terms(content, actor, order),
            O::JoinContainment { target } => {
                let them = self.other_power(content, actor, target)?;
                self.containment_legal(content, actor, target)?;
                q.influence = 20;
                q.lines = vec![
                    format!("{them} loses 0.04% of GDP a year for every member"),
                    format!(
                        "If {them} attacks a member, the members who can get there fight together"
                    ),
                    format!("−10 opinion with {them}"),
                ];
            }
            O::LeaveContainment { target } => {
                let them = self.other_power(content, actor, target)?;
                if self
                    .sc()
                    .containment(target)
                    .is_none_or(|c| !c.members.contains(actor))
                {
                    return Err(format!("You are not in a coalition against {them}."));
                }
                q.lines = vec![
                    "−8 trust from every member you leave behind".into(),
                    format!("+5 opinion with {them}"),
                ];
            }
            O::BuildNetwork { .. }
            | O::CloseNetwork { .. }
            | O::SetCounterIntelligence { .. }
            | O::RunOperation { .. } => return self.intelligence_terms(content, actor, order),
            O::Embassy(order) => return self.embassy_terms(content, actor, order),
            O::Intelligence(order) => return self.espionage_terms(content, actor, order),
            O::Alliance { target, action } => {
                return self.alliance_terms(content, actor, target, action);
            }
            O::AnswerCallWithAid { proposal } => {
                if actor != &self.player {
                    return Err("This call was made to another government.".into());
                }
                return self.call_aid_terms(content, *proposal);
            }
            O::Flashpoint { flashpoint, action } => {
                return self.flashpoint_terms(content, actor, *flashpoint, *action);
            }
        }
        Ok(q)
    }
    /// Influence in the quote is already charged; cash is not.
    pub(in crate::strategy) fn statecraft_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &StatecraftOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        use StatecraftOrder as O;
        let me = super::views::name(content, id);
        let player = self.player.clone();
        let day = self.day;
        match order {
            O::DeclareRivalry { target } => {
                let them = super::views::name(content, target);
                self.sc_mut().esteem_mut(id, target).rival_since = Some(day);
                self.incident(id, target, "Named a rival", -8);
                self.event(id, false, format!("{them} is now your declared rival."));
                self.event(
                    target,
                    target == &player,
                    format!("{me} names you its rival."),
                );
            }
            O::EndRivalry { target } => {
                let them = super::views::name(content, target);
                self.sc_mut().esteem_mut(id, target).rival_since = None;
                self.incident(id, target, "A rivalry laid to rest", 8);
                self.event(id, false, format!("The rivalry with {them} is over."));
                self.event(target, false, format!("{me} no longer calls you a rival."));
            }
            O::AnswerOffer { offer, accept } => {
                let index = self
                    .sc()
                    .offers
                    .iter()
                    .position(|o| o.id == *offer)
                    .ok_or("That offer has been withdrawn.")?;
                let offer = self.sc_mut().offers.remove(index);
                let them = super::views::name(content, &offer.from);
                if let StatecraftOfferKind::Ally(request) = &offer.kind {
                    self.answer_ally_request(content, &offer.from, request, *accept);
                }
                if !accept {
                    self.st_mut().shift_opinion(id, &offer.from, -2);
                    self.event(id, false, format!("You decline the offer from {them}."));
                } else {
                    match offer.kind {
                        StatecraftOfferKind::Treaty(draft) => {
                            self.sign_treaty(content, &offer.from, id, &draft);
                        }
                        StatecraftOfferKind::JoinBloc { bloc } => {
                            self.enter_bloc(content, id, bloc);
                        }
                        StatecraftOfferKind::Embassy(e) => {
                            self.accept_embassy_offer(content, &offer.from, e, quote);
                        }
                        StatecraftOfferKind::Ally(_) => {}
                        StatecraftOfferKind::Trade(appeal) => {
                            self.accept_appeal(content, &offer.from, &appeal);
                        }
                    }
                }
            }
            O::ProposeTreaty { .. } | O::BreakTreaty { .. } | O::RenewTreaty { .. } => {
                self.apply_treaty_order(content, id, order, quote);
            }
            O::StartCrisis { target, demand } => self.open_crisis(content, id, target, demand),
            O::Crisis { crisis, action } => {
                self.apply_crisis_move(content, id, *crisis, action, quote);
            }
            O::TableMotion { .. } | O::CastVote { .. } | O::Lobby { .. } => {
                self.apply_council(content, id, order);
            }
            O::FoundBloc { .. }
            | O::InviteToBloc { .. }
            | O::JoinBloc { .. }
            | O::LeaveBloc { .. }
            | O::ExpelFromBloc { .. }
            | O::HostSummit { .. }
            | O::AdoptPrinciple { .. } => self.apply_bloc(content, id, order, quote),
            O::JoinContainment { target } => {
                let them = super::views::name(content, target);
                let list = &mut self.sc_mut().containments;
                match list.iter_mut().find(|c| &c.target == target) {
                    Some(c) => {
                        c.members.push(id.clone());
                        c.members.sort();
                    }
                    None => list.push(Containment {
                        target: target.clone(),
                        members: vec![id.clone()],
                        since: day,
                    }),
                }
                self.incident(id, target, "Joined the coalition against them", -10);
                self.event(id, false, format!("You join the effort to contain {them}."));
                self.event(
                    target,
                    target == &player,
                    format!("{me} joins the coalition against you."),
                );
            }
            O::LeaveContainment { target } => {
                let them = super::views::name(content, target);
                let members = self
                    .sc()
                    .containment(target)
                    .map_or(vec![], |c| c.members.clone());
                for m in members.iter().filter(|m| *m != id) {
                    self.shift_trust(m, id, -8);
                }
                let list = &mut self.sc_mut().containments;
                if let Some(c) = list.iter_mut().find(|c| &c.target == target) {
                    c.members.retain(|m| m != id);
                }
                list.retain(|c| !c.members.is_empty());
                self.incident(id, target, "Left the coalition against them", 5);
                self.event(
                    id,
                    false,
                    format!("You leave the coalition against {them}."),
                );
            }
            O::BuildNetwork { .. }
            | O::CloseNetwork { .. }
            | O::SetCounterIntelligence { .. }
            | O::RunOperation { .. } => self.apply_intelligence(content, id, order, quote),
            O::Embassy(order) => self.apply_embassy(content, id, order, quote),
            O::Intelligence(order) => self.apply_espionage(content, id, order, quote),
            O::Alliance { target, action } => {
                self.apply_alliance(content, id, target, action, quote);
            }
            O::AnswerCallWithAid { proposal } => self.answer_call_with_aid(content, *proposal),
            O::Flashpoint { flashpoint, action } => {
                self.apply_flashpoint(content, id, *flashpoint, *action, quote);
            }
        }
        self.refresh_statecraft(content);
        Ok(())
    }
    /// A draw that stays the same for the whole campaign.
    fn fixed_draw(&self, key: &str, n: i32) -> i32 {
        let h = crate::stable_hash(format!("{}:fixed:{key}", self.seed).as_bytes());
        let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        ((mixed >> 33) % u64::from(n.unsigned_abs().max(1))) as i32
    }
    fn is_competitive(&self, content: &Content, id: &CountryId) -> bool {
        self.governing_regime(content, id)
            .is_ok_and(|r| r.competitive())
    }
    fn temper(&self, content: &Content, id: &CountryId) -> i32 {
        content
            .strategy
            .as_ref()
            .and_then(|s| s.nation(id))
            .map_or(0, |n| n.assertiveness)
    }
    fn is_nuclear(&self, content: &Content, id: &CountryId) -> bool {
        content
            .strategy
            .as_ref()
            .and_then(|s| s.nation(id))
            .is_some_and(|n| n.nuclear)
    }
    /// One power's share of alignment in a regional state.
    fn share_in(&self, id: &CountryId, code: &str) -> i32 {
        self.st()
            .minors
            .get(code)
            .and_then(|m| m.influence.get(id).copied())
            .unwrap_or(0)
    }
    pub(in crate::strategy) fn statecraft_validate(&self, content: &Content) -> Result<(), String> {
        let state = self.st();
        let s = &state.statecraft;
        let fail = |what: &str| Err(format!("Invalid statecraft state: {what}"));
        let known = |c: &CountryId| state.nations.contains_key(c);
        let day = self.day.units();
        let percent = |v: i32| (0..=100).contains(&v);
        if s.esteem.iter().any(|(a, m)| {
            !known(a)
                || m.iter().any(|(b, e)| {
                    !known(b)
                        || a == b
                        || !(-100..=100).contains(&e.trust)
                        || !(0..=FAVOUR_CAP).contains(&e.favours)
                        || e.rival_since.is_some_and(|d| d.units() > day)
                })
        }) || s
            .infamy
            .iter()
            .any(|(a, i)| !known(a) || !percent(i.level) || i.notes.len() > 8)
            || s.incidents
                .iter()
                .any(|i| !known(&i.actor) || !known(&i.target) || i.left.abs() > i.amount.abs())
        {
            return fail("memory");
        }
        if s.containments
            .iter()
            .any(|c| !known(&c.target) || c.members.is_empty() || c.members.contains(&c.target))
            || s.offers.iter().any(|o| {
                o.id >= state.next_id
                    || !known(&o.from)
                    || o.from == self.player
                    || o.expires.units() <= day
            })
        {
            return fail("offers");
        }
        if s.treaties.iter().any(|t| {
            t.id >= state.next_id
                || t.a == t.b
                || !known(&t.a)
                || !known(&t.b)
                || t.expires.units() <= day
                || t.a_gives.iter().chain(&t.b_gives).any(|x| !x.known(state))
        }) {
            return fail("treaties");
        }
        for c in &s.crises {
            if c.id >= state.next_id
                || c.claimant == c.target
                || !known(&c.claimant)
                || !known(&c.target)
                || !percent(c.escalation)
                || c.phase_ends.units() <= day
                || c.claimant_backers.iter().any(|b| {
                    !known(b) || c.target_backers.contains(b) || b == &c.claimant || b == &c.target
                })
                || c.target_backers
                    .iter()
                    .any(|b| !known(b) || b == &c.claimant || b == &c.target)
            {
                return fail("crises");
            }
        }
        let regions = &content.strategy.as_ref().expect("rules").regions;
        if s.docket.iter().any(|m| {
            m.id >= state.next_id
                || m.vote_on.units() <= day
                || m.pressure
                    .keys()
                    .any(|v| !regions.contains_key(v) && !known(&CountryId(v.clone())))
        }) || s.resolutions.iter().any(|r| r.until.units() <= day)
        {
            return fail("council");
        }
        if s.blocs.iter().any(|b| {
            b.id >= state.next_id && b.id < blocs::OPENING_BLOC_ID
                || !b.members.contains(&b.leader)
                || b.members.iter().any(|m| !known(m))
                || !percent(b.cohesion)
                || !(1..=3).contains(&b.level)
                || !(1..=2).contains(&b.principles.len())
        }) {
            return fail("blocs");
        }
        if s.networks.iter().any(|n| {
            n.owner == n.target || !known(&n.owner) || !known(&n.target) || !percent(n.strength)
        }) || s.operations.iter().any(|o| o.ready.units() <= day)
            || s.counter_intelligence
                .iter()
                .any(|(c, v)| !known(c) || !(0..=MAX_WATCH).contains(v))
        {
            return fail("intelligence");
        }
        self.embassy_validate(content)?;
        self.espionage_validate()?;
        if !self.alliances_valid() {
            return fail("alliances");
        }
        if !self.flashpoints_valid() {
            return fail("flashpoints");
        }
        Ok(())
    }
}
