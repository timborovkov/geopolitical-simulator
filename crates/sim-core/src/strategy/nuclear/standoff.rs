//! The ladder between two governments, decisions under pressure, and stepping back.
use super::*;

simple_enum!(
    /// The rungs, in order. The first three are words; the rest cannot be taken back.
    NuclearStep {
        Show => "Show of force", Alert => "Alert", Ultimatum => "Ultimatum",
        Demonstration => "Demonstration", Tactical => "Use against a front",
        Limited => "Limited strike", General => "General exchange",
    }
);
impl NuclearStep {
    pub fn about(self) -> &'static str {
        match self {
            Self::Show => "Bombers fly near the border, submarines put to sea. Everyone sees it.",
            Self::Alert => "Your forces go on high alert, and so may theirs.",
            Self::Ultimatum => "Give way or face the weapons. The world will remember who said it.",
            Self::Demonstration => {
                "One weapon where nobody lives. The rule against use is broken for ever."
            }
            Self::Tactical => "Weapons against armies in the field, and everyone near them.",
            Self::Limited => "A few cities and bases. Hundreds of thousands die or worse.",
            Self::General => "Everything that is left. Neither country survives as it was.",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearStandoff {
    pub id: u64,
    /// Who made the first move.
    pub a: CountryId,
    pub b: CountryId,
    pub step: NuclearStep,
    /// Who took the last step up.
    pub by: CountryId,
    pub since: CampaignDay,
}
impl NuclearStandoff {
    pub fn other(&self, id: &CountryId) -> &CountryId {
        if &self.a == id { &self.b } else { &self.a }
    }
    pub fn binds(&self, id: &CountryId) -> bool {
        &self.a == id || &self.b == id
    }
}
/// Days before the same government can climb another step.
pub const NUCLEAR_STEP_DAYS: u32 = 10;
/// A standoff nobody feeds fades after this long.
const QUIET_DAYS: u32 = 60;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NuclearMatterKind {
    /// Screens show an attack. `flight` is only set when it is real; never show it.
    Alarm {
        from: CountryId,
        confidence: i32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        flight: Option<u64>,
    },
    Threat {
        from: CountryId,
        step: NuclearStep,
    },
    /// A government asks to have inspectors let in.
    Inspectors {
        from: CountryId,
    },
    Bargain {
        from: CountryId,
        bargain: NuclearBargain,
    },
    /// You, or a country you promised to protect, have been struck.
    Struck {
        by: CountryId,
        victim: CountryId,
        strike: NuclearStrike,
        depth: u8,
    },
    /// The country you led is gone as it was. The campaign may go on.
    Epilogue {
        /// Your own forces fired too.
        fired: bool,
    },
}
impl NuclearMatterKind {
    pub(super) fn known(&self, state: &StrategyState) -> bool {
        let known = |c: &CountryId| state.nations.contains_key(c);
        match self {
            Self::Alarm {
                from, confidence, ..
            } => known(from) && (0..=100).contains(confidence),
            Self::Threat { from, .. } | Self::Inspectors { from } | Self::Bargain { from, .. } => {
                known(from)
            }
            Self::Struck { by, victim, .. } => known(by) && known(victim),
            Self::Epilogue { .. } => true,
        }
    }
    pub fn from(&self) -> Option<&CountryId> {
        match self {
            Self::Alarm { from, .. }
            | Self::Threat { from, .. }
            | Self::Inspectors { from }
            | Self::Bargain { from, .. } => Some(from),
            Self::Struck { by, .. } => Some(by),
            Self::Epilogue { .. } => None,
        }
    }
}
/// A decision waiting on the player's desk.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearMatter {
    pub id: u64,
    pub to: CountryId,
    pub kind: NuclearMatterKind,
    pub day: CampaignDay,
    pub expires: CampaignDay,
}
simple_enum!(
    NuclearChoice {
        Wait => "Wait for proof", CallThem => "Use the direct line", RaiseAlert => "Raise the alert",
        FireNow => "Launch now", Match => "Answer in kind", StepBack => "Step back",
        StandFirm => "Stand firm", Admit => "Let them in", Refuse => "Turn them away",
        Accept => "Accept", Decline => "Decline", AnswerInKind => "Strike back in kind",
        AnswerAll => "Strike back with everything", HoldFire => "Hold fire", GoOn => "Go on",
    }
);

impl World {
    pub fn nuclear_standoff(&self, a: &CountryId, b: &CountryId) -> Option<&NuclearStandoff> {
        self.strategy
            .as_ref()?
            .nuclear
            .standoffs
            .iter()
            .find(|s| s.binds(a) && s.binds(b))
    }
    /// Two governments with something to threaten each other about.
    pub fn nuclear_quarrel(&self, a: &CountryId, b: &CountryId) -> bool {
        self.st().at_war(a, b)
            || self.nuclear_standoff(a, b).is_some()
            || self.nuclear_crisis(a, b).is_some()
    }
    fn nuclear_crisis(&self, a: &CountryId, b: &CountryId) -> Option<usize> {
        self.st()
            .statecraft
            .crises
            .iter()
            .position(|c| c.leads(a).is_some() && c.leads(b).is_some() && a != b)
    }
    /// The lowest rung a war between two nuclear powers stands on because of a standoff.
    pub(in crate::strategy) fn standoff_floor(&self, a: &CountryId, b: &CountryId) -> i32 {
        self.nuclear_standoff(a, b).map_or(0, |s| match s.step {
            NuclearStep::Show => 2,
            _ => 3,
        })
    }
    /// Why the other side would give way to a threat, reason by reason.
    pub fn nuclear_fear(
        &self,
        content: &Content,
        from: &CountryId,
        target: &CountryId,
        step: NuclearStep,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let (n, t) = (self.nuclear_nation(from), self.nuclear_nation(target));
        a.add(
            step.label(),
            match step {
                NuclearStep::Show => 6,
                NuclearStep::Alert => 16,
                NuclearStep::Ultimatum => 34,
                _ => 60,
            },
        );
        a.add("Your arsenal", 4 + n.total().min(60) / 5);
        a.add(
            format!(
                "Your declared doctrine: {}",
                n.declared.label().to_lowercase()
            ),
            n.declared.menace(),
        );
        if t.armed() {
            let left = t.total() * self.nuclear_survival(target) / 100;
            a.add("They can strike back", -(20 + left.min(40) / 2));
        } else if let Some((_, v)) = self.nuclear_protector(target).filter(|(p, _)| p != from) {
            a.add("A protector stands behind them", -v / 2);
        }
        a.add("Their pride", -self.assertiveness(content, target) / 3);
        a.add(
            "Nobody has used these weapons since 1945",
            if self.nu().strikes.is_empty() { -14 } else { 0 },
        );
        a.add("Hope that it is a bluff", -12);
        a
    }
    /// Climb one rung with words and movements.
    pub(super) fn climb_nuclear_ladder(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        step: NuclearStep,
    ) {
        let day = self.day;
        let matched = self
            .nuclear_standoff(id, target)
            .is_some_and(|s| s.step >= step);
        if let Some(s) = self
            .nu_mut()
            .standoffs
            .iter_mut()
            .find(|s| s.binds(id) && s.binds(target))
        {
            s.step = s.step.max(step);
            s.by = id.clone();
            s.since = day;
        } else {
            let new = self.st_mut().allocate();
            self.nu_mut().standoffs.push(NuclearStandoff {
                id: new,
                a: id.clone(),
                b: target.clone(),
                step,
                by: id.clone(),
                since: day,
            });
        }
        let alert = match step {
            NuclearStep::Show => NuclearAlert::Watch,
            _ => NuclearAlert::High,
        };
        if self.nuclear_nation(id).alert < alert {
            self.set_nuclear_alert(content, id, alert);
        }
        self.shift_tension([3, 6, 12, 20, 40, 60, 100][step as usize]);
        let (me, them) = (name(content, id), name(content, target));
        if !matched {
            let unarmed = !self.nuclear_nation(target).armed();
            let shame = [2, 4, 10, 0, 0, 0, 0][step as usize] * if unarmed { 2 } else { 1 };
            self.add_infamy(id, shame, &format!("Nuclear threats against {them}"));
            self.st_mut()
                .shift_opinion(id, target, -5 - 4 * step as i32);
            if step == NuclearStep::Ultimatum {
                if !self.nuclear_nation(id).declared.first() {
                    for o in self.countries.keys().cloned().collect::<Vec<_>>() {
                        self.shift_trust(&o, id, -8);
                    }
                }
                for o in self.countries.keys().cloned().collect::<Vec<_>>() {
                    if &o != id && !self.st().has_pact(&o, id, Pact::Alliance) {
                        self.st_mut().shift_opinion(id, &o, -4);
                    }
                }
            }
        }
        self.press_nuclear_quarrel(id, target, step, &format!("{}: {me}", step.label()));
        let text = match step {
            NuclearStep::Show => {
                format!("{me} moves its nuclear forces where {them} can see them.")
            }
            NuclearStep::Alert => format!("{me} puts its nuclear forces on alert against {them}."),
            _ => format!("{me} gives {them} a nuclear ultimatum."),
        };
        self.world_news(&[id, target], &text);
        if target == &self.player {
            self.add_nuclear_matter(
                NuclearMatterKind::Threat {
                    from: id.clone(),
                    step,
                },
                6,
            );
        } else if !matched {
            self.answer_nuclear_threat(content, target, id, step);
        }
    }
    /// A threat weighs on the crisis or war it was made in.
    fn press_nuclear_quarrel(
        &mut self,
        id: &CountryId,
        target: &CountryId,
        step: NuclearStep,
        text: &str,
    ) {
        let day = self.day;
        let k = step as i32 + 1;
        if let Some(at) = self.nuclear_crisis(id, target) {
            let c = &mut self.st_mut().statecraft.crises[at];
            let before = c.escalation;
            // The last ten points belong to the crisis itself.
            c.escalation = (c.escalation + 5 * k).min(90).max(before);
            let nerve = if &c.target == target {
                &mut c.target_nerve
            } else {
                &mut c.claimant_nerve
            };
            *nerve = (*nerve - 3 * k).max(-12).min(*nerve);
            let gain = c.escalation - before;
            c.log.push(CrisisEntry {
                day,
                by: id.clone(),
                text: text.into(),
                escalation: gain,
            });
            if c.log.len() > 24 {
                c.log.remove(0);
            }
        }
        if self.st().at_war(id, target) {
            let n = self.nation_mut(target);
            n.exhaustion = (n.exhaustion + 2 * k).min(100);
        }
    }
    fn answer_nuclear_threat(
        &mut self,
        content: &Content,
        id: &CountryId,
        from: &CountryId,
        step: NuclearStep,
    ) {
        let fear = self.nuclear_fear(content, from, id, step).score();
        let draw = self.roll(&format!("nuclear-fear:{}:{}", id.0, from.0), 40) - 20;
        if fear + draw >= 0 {
            self.step_back_from_nuclear(content, id, from);
        } else if self.nuclear_nation(id).armed()
            && self.nuclear_nation(id).alert < NuclearAlert::High
            && step >= NuclearStep::Alert
        {
            // Matching an alert is caution, not a threat of its own.
            self.set_nuclear_alert(content, id, NuclearAlert::High);
        }
    }
    /// One side gives ground. The other is asked to stand down in return.
    pub(super) fn step_back_from_nuclear(
        &mut self,
        content: &Content,
        id: &CountryId,
        from: &CountryId,
    ) {
        self.nu_mut()
            .standoffs
            .retain(|s| !(s.binds(id) && s.binds(from)));
        self.nation_mut(id).gain_prestige(-5);
        self.nation_mut(from).gain_prestige(2);
        self.press_nuclear_quarrel(
            from,
            id,
            NuclearStep::Alert,
            "They gave ground under a threat",
        );
        for x in [id, from] {
            if x != &self.player && self.nuclear_nation(x).alert > NuclearAlert::Watch {
                self.set_nuclear_alert(content, x, NuclearAlert::Watch);
            }
        }
        self.shift_tension(-4);
        // At war, giving ground means asking for an end to it.
        let war = self
            .st()
            .wars
            .iter()
            .find(|w| w.leads(id) && w.leads(from))
            .map(|w| w.id);
        if let Some(war) = war
            && from == &self.player
            && !self
                .st()
                .proposals
                .iter()
                .any(|p| matches!(p.kind, ProposalKind::Peace { war: w, .. } if w == war))
        {
            let expires = later(self.day, 28);
            let state = self.st_mut();
            let pid = state.allocate();
            state.proposals.push(Proposal {
                id: pid,
                from: id.clone(),
                kind: ProposalKind::Peace {
                    war,
                    terms: PeaceTerms::White,
                },
                expires,
            });
        }
        let text = format!(
            "{} steps back from the nuclear standoff with {}.",
            name(content, id),
            name(content, from)
        );
        self.world_news(&[id, from], &text);
    }
    /// Would the other side stand down together with you?
    pub fn nuclear_defusal(
        &self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Fear of what comes next", 14 + self.st().tension / 6);
        if self.nuclear_hotline(id, target) {
            a.add("A direct line between the capitals", 16);
        }
        a.add("Opinion of you", self.st().opinion(id, target) / 6);
        a.add("Trust in your word", self.trust(target, id) / 6);
        a.add("Their pride", -self.assertiveness(content, target) / 3);
        if self.st().at_war(id, target) {
            a.add("The war goes on", -10);
        }
        if self
            .nuclear_standoff(id, target)
            .is_some_and(|s| &s.by == target)
        {
            a.add("They took the last step themselves", -6);
        }
        a
    }
    /// Both step down together, and neither has lost.
    pub(super) fn defuse_nuclear_standoff(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) {
        self.nu_mut()
            .standoffs
            .retain(|s| !(s.binds(id) && s.binds(target)));
        self.nu_mut().matters.retain(
            |m| !matches!(&m.kind, NuclearMatterKind::Threat { from, .. } if from == id || from == target),
        );
        for x in [id, target] {
            self.set_nuclear_alert(content, x, NuclearAlert::Calm);
            self.nation_mut(x).gain_prestige(2);
        }
        self.st_mut().shift_opinion(id, target, 8);
        self.shift_tension(-10);
        if let Some(at) = self.nuclear_crisis(id, target) {
            let c = &mut self.st_mut().statecraft.crises[at];
            c.escalation = (c.escalation - 12).max(0);
        }
        let text = format!(
            "{} and {} stand their nuclear forces down together.",
            name(content, id),
            name(content, target)
        );
        self.world_news(&[id, target], &text);
    }
    pub(super) fn step_nuclear_standoffs(&mut self, content: &Content) {
        let day = self.day;
        let list = self.nu().standoffs.clone();
        for s in list {
            let age = day.units() - s.since.units();
            let quarrel = self.st().at_war(&s.a, &s.b) || self.nuclear_crisis(&s.a, &s.b).is_some();
            let ai = [&s.a, &s.b]
                .into_iter()
                .find(|c| **c != self.player)
                .cloned();
            if age >= if quarrel { QUIET_DAYS } else { 20 } {
                self.nu_mut().standoffs.retain(|x| x.id != s.id);
                for x in [&s.a, &s.b] {
                    if x != &self.player && self.nuclear_nation(x).alert > NuclearAlert::Calm {
                        self.set_nuclear_alert(content, x, NuclearAlert::Calm);
                    }
                }
                let text = format!(
                    "The nuclear standoff between {} and {} fades.",
                    name(content, &s.a),
                    name(content, &s.b)
                );
                self.world_news(&[&s.a, &s.b], &text);
            } else if age > 0
                && age.is_multiple_of(10)
                && let Some(id) = ai
                && s.other(&id) != &self.player
                && self.nuclear_defusal(content, &id, s.other(&id)).accepted()
                && self.roll(&format!("defuse:{}", s.id), 100) < 40
            {
                let other = s.other(&id).clone();
                self.defuse_nuclear_standoff(content, &id, &other);
            }
        }
    }

    // ---- Decisions on the player's desk ----------------------------------------
    pub(super) fn add_nuclear_matter(&mut self, kind: NuclearMatterKind, days: u32) {
        let day = self.day;
        let to = self.player.clone();
        let state = self.st_mut();
        let id = state.allocate();
        // One matter of a kind from one government is enough.
        state.nuclear.matters.retain(|m| {
            std::mem::discriminant(&m.kind) != std::mem::discriminant(&kind)
                || m.kind.from() != kind.from()
        });
        state.nuclear.matters.push(NuclearMatter {
            id,
            to,
            kind,
            day,
            expires: later(day, days),
        });
    }
    /// The answers open to the player, each with what it means.
    pub fn nuclear_choices(
        &self,
        content: &Content,
        matter: &NuclearMatter,
    ) -> Vec<(NuclearChoice, String)> {
        use NuclearChoice as C;
        let me = &matter.to;
        let n = self.nuclear_nation(me);
        let mut out: Vec<(C, String)> = vec![];
        match &matter.kind {
            NuclearMatterKind::Alarm { from, .. } => {
                out.push((
                    C::Wait,
                    "Most such alarms have been false. If this one is not, your land missiles are lost.".into(),
                ));
                if self.nuclear_hotline(me, from) {
                    out.push((
                        C::CallThem,
                        format!(
                            "Ask {} outright. They will know how close it was.",
                            name(content, from)
                        ),
                    ));
                }
                out.push((
                    C::RaiseAlert,
                    "Bombers take off, submarines spread out. Others will see it and wonder."
                        .into(),
                ));
                if n.armed() && n.doctrine.first() {
                    out.push((
                        C::FireNow,
                        "If the screens are wrong, you will have started it.".into(),
                    ));
                }
            }
            NuclearMatterKind::Threat { from, step } => {
                if n.armed() {
                    out.push((
                        C::Match,
                        "Your forces go on alert as well. Accidents become likelier.".into(),
                    ));
                }
                out.push((C::StandFirm, "Say nothing and change nothing.".into()));
                if self.nuclear_hotline(me, from) || n.armed() {
                    out.push((
                        C::CallThem,
                        if self.nuclear_defusal(content, me, from).accepted() {
                            "Offer to stand down together. They seem ready to.".into()
                        } else {
                            "Offer to stand down together. They will probably refuse.".into()
                        },
                    ));
                }
                out.push((
                    C::StepBack,
                    format!(
                        "Give ground before the {}. −5 prestige, and the danger passes.",
                        step.label().to_lowercase()
                    ),
                ));
            }
            NuclearMatterKind::Inspectors { .. } => {
                let working = n.programme.as_ref().is_some_and(|p| !p.frozen);
                out.push((
                    C::Admit,
                    if working {
                        "They will find the programme.".into()
                    } else {
                        "They will find nothing, and suspicion ends.".into()
                    },
                ));
                out.push((
                    C::Refuse,
                    "Everyone will draw their own conclusions. It is a reason for sanctions."
                        .into(),
                ));
            }
            NuclearMatterKind::Bargain { .. } => {
                out.push((
                    C::Accept,
                    "A treaty of ten years, checked by inspectors.".into(),
                ));
                out.push((C::Decline, "Nothing changes.".into()));
            }
            NuclearMatterKind::Struck { victim, strike, .. } => {
                let left = n.total() * self.nuclear_survival(me) / 100;
                if n.armed() {
                    out.push((
                        C::AnswerInKind,
                        format!("{} for {}.", strike.label(), strike.label().to_lowercase()),
                    ));
                    out.push((
                        C::AnswerAll,
                        format!(
                            "Strength {left} is left. After this neither country remains as it was."
                        ),
                    ));
                }
                out.push((
                    C::HoldFire,
                    if victim == me {
                        "No more dead by your hand. The world will stand with you.".into()
                    } else {
                        "Your promise to them is broken, and every ally will know it.".into()
                    },
                ));
            }
            NuclearMatterKind::Epilogue { .. } => {
                out.push((
                    C::GoOn,
                    "Lead what is left. Nothing was won, and the years ahead are for repair."
                        .into(),
                ));
            }
        }
        out
    }
    pub(super) fn resolve_nuclear_matter(
        &mut self,
        content: &Content,
        m: &NuclearMatter,
        choice: NuclearChoice,
    ) {
        use NuclearChoice as C;
        let me = m.to.clone();
        self.nu_mut().matters.retain(|x| x.id != m.id);
        match (&m.kind, choice) {
            (NuclearMatterKind::Alarm { from, .. }, C::FireNow) => {
                let leg = self.strongest_nuclear_leg(&me, false);
                self.carry_out_strike(content, &me, from, NuclearStrike::Limited, leg, 0);
            }
            (NuclearMatterKind::Alarm { from, flight, .. }, _) => {
                if choice == C::RaiseAlert {
                    self.set_nuclear_alert(content, &me, NuclearAlert::High);
                }
                if choice == C::CallThem {
                    self.st_mut().shift_opinion(&me, from, 2);
                }
                if flight.is_none() {
                    self.event(
                        &me,
                        false,
                        "The screens clear. It was a false alarm. Few people will ever know how close it came."
                            .to_string(),
                    );
                    self.shift_tension(1);
                }
            }
            (NuclearMatterKind::Threat { from, step }, C::Match) => {
                let step = (*step).min(NuclearStep::Alert);
                self.climb_nuclear_ladder(content, &me, from, step);
            }
            (NuclearMatterKind::Threat { from, .. }, C::StepBack) => {
                self.step_back_from_nuclear(content, &me, from);
            }
            (NuclearMatterKind::Threat { from, .. }, C::CallThem) => {
                if self.nuclear_defusal(content, &me, from).accepted() {
                    self.defuse_nuclear_standoff(content, &me, from);
                } else {
                    self.event(
                        &me,
                        false,
                        format!("{} will not stand down.", name(content, from)),
                    );
                }
            }
            (NuclearMatterKind::Inspectors { .. }, C::Admit) => {
                self.nun_mut(&me).policy.inspectors = true;
                self.inspect_nuclear_sites(content, &me);
            }
            (NuclearMatterKind::Inspectors { from }, _) => {
                self.refuse_inspectors(content, &me, from);
            }
            (NuclearMatterKind::Bargain { from, bargain }, C::Accept) => {
                self.strike_nuclear_bargain(content, from, &me, bargain);
            }
            (NuclearMatterKind::Bargain { from, .. }, _) => {
                self.st_mut().shift_opinion(from, &me, -3);
            }
            (
                NuclearMatterKind::Struck {
                    by,
                    victim,
                    strike,
                    depth,
                },
                _,
            ) => {
                let answer = match choice {
                    C::AnswerInKind => Some(*strike),
                    C::AnswerAll => Some(NuclearStrike::General),
                    _ => None,
                };
                self.settle_nuclear_answer(content, &me, by, victim, answer, *depth);
            }
            _ => {}
        }
    }
    pub(super) fn refuse_inspectors(
        &mut self,
        content: &Content,
        id: &CountryId,
        from: &CountryId,
    ) {
        self.nun_mut(id).policy.inspectors = false;
        let proof = if self
            .nuclear_nation(id)
            .member(NuclearAccord::NonProliferation)
        {
            8
        } else {
            6
        };
        self.note_offence(id, NuclearOffenceKind::RefusedInspection, proof, None);
        self.add_infamy(id, 5, "Turned nuclear inspectors away");
        if from != id {
            self.st_mut().shift_opinion(from, id, -8);
        }
        self.shift_tension(3);
        let text = format!("{} turns nuclear inspectors away.", name(content, id));
        self.world_news(&[id, from], &text);
    }
    pub(in crate::strategy) fn expire_nuclear_matters(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<NuclearMatter> = self
            .nu()
            .matters
            .iter()
            .filter(|m| m.expires <= day)
            .cloned()
            .collect();
        for m in due {
            let n = self.nuclear_nation(&m.to);
            // Silence lets standing orders decide.
            let choice = match &m.kind {
                NuclearMatterKind::Alarm { .. } => NuclearChoice::Wait,
                NuclearMatterKind::Threat { .. } => NuclearChoice::StandFirm,
                NuclearMatterKind::Inspectors { .. } => NuclearChoice::Refuse,
                NuclearMatterKind::Bargain { .. } => NuclearChoice::Decline,
                NuclearMatterKind::Struck { victim, .. } => {
                    if n.armed() && n.delegated && victim == &m.to {
                        NuclearChoice::AnswerInKind
                    } else {
                        NuclearChoice::HoldFire
                    }
                }
                NuclearMatterKind::Epilogue { .. } => NuclearChoice::GoOn,
            };
            self.resolve_nuclear_matter(content, &m, choice);
        }
    }
}
