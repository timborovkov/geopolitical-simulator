//! What a government has been shown to have done, and what the world asks for it.
//! The sanctions module reads its evidence for nuclear reasons here.
use super::*;

simple_enum!(
    NuclearOffenceKind {
        Programme => "Weapons programme", Test => "Nuclear test",
        RefusedInspection => "Inspectors turned away", TreatyBreach => "Broken nuclear treaty",
        Help => "Nuclear help to others", Use => "Use of nuclear weapons",
    }
);
impl NuclearOffenceKind {
    /// How grave the world finds it, 0 through 10.
    pub fn gravity(self) -> i32 {
        match self {
            Self::RefusedInspection => 3,
            Self::Programme => 4,
            Self::TreatyBreach => 5,
            Self::Help => 6,
            Self::Test => 7,
            Self::Use => 10,
        }
    }
    pub fn reason(self) -> SanctionReason {
        match self {
            Self::Programme => SanctionReason::NuclearProgramme,
            Self::Test => SanctionReason::NuclearTest,
            Self::RefusedInspection => SanctionReason::InspectionRefused,
            Self::TreatyBreach => SanctionReason::NuclearBreach,
            Self::Help => SanctionReason::NuclearHelp,
            Self::Use => SanctionReason::NuclearUse,
        }
    }
    pub fn of(reason: SanctionReason) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.reason() == reason)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearOffence {
    pub kind: NuclearOffenceKind,
    pub day: CampaignDay,
    /// How well it is proven, 0 through 10.
    pub proof: i32,
    /// The partner betrayed or the country helped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<CountryId>,
}

impl World {
    pub(super) fn note_offence(
        &mut self,
        id: &CountryId,
        kind: NuclearOffenceKind,
        proof: i32,
        against: Option<&CountryId>,
    ) {
        let day = self.day;
        let list = &mut self.nun_mut(id).offences;
        let proof = proof
            .clamp(0, 10)
            .max(list.iter().find(|o| o.kind == kind).map_or(0, |o| o.proof));
        list.retain(|o| o.kind != kind);
        list.push(NuclearOffence {
            kind,
            day,
            proof,
            against: against.cloned(),
        });
        list.sort_by_key(|o| o.kind);
    }
    pub(super) fn settle_offences(&mut self, id: &CountryId, kind: NuclearOffenceKind) {
        self.nun_mut(id).offences.retain(|o| o.kind != kind);
    }
    /// Memories of what cannot be undone fade slowly; use never does.
    pub(super) fn age_nuclear_offences(&mut self) {
        let day = self.day.units();
        for n in self.nu_mut().nations.values_mut() {
            for o in &mut n.offences {
                let age = day.saturating_sub(o.day.units());
                if o.kind != NuclearOffenceKind::Use && age > 720 && (age / 30).is_multiple_of(9) {
                    o.proof = (o.proof - 1).max(0);
                }
            }
            n.offences.retain(|o| o.proof > 0);
        }
    }
    pub fn offence_proof(&self, id: &CountryId, kind: NuclearOffenceKind) -> i32 {
        self.nuclear_nation(id)
            .offences
            .iter()
            .find(|o| o.kind == kind)
            .map_or(0, |o| o.proof)
    }
    /// The worst thing a government has been shown to have done.
    pub fn worst_offence(&self, id: &CountryId) -> Option<&NuclearOffence> {
        self.nuclear_nation(id)
            .offences
            .iter()
            .max_by_key(|o| (o.kind.gravity() * o.proof, std::cmp::Reverse(o.kind)))
    }
    /// Points of evidence for a nuclear reason: public proof, or what `by` knows itself.
    pub(in crate::strategy) fn nuclear_evidence(
        &self,
        by: &CountryId,
        target: &CountryId,
        kind: NuclearOffenceKind,
    ) -> i32 {
        let public = self.offence_proof(target, kind);
        if kind == NuclearOffenceKind::Programme {
            let working = self
                .nuclear_nation(target)
                .programme
                .as_ref()
                .is_some_and(|p| !p.frozen);
            if working {
                return public.max(self.programme_suspicion(by, target) / 15);
            }
            return if self.nuclear_nation(target).armed() {
                public
            } else {
                0
            };
        }
        public
    }
    /// Extra support a proven and grave case wins abroad, in points of an answer.
    pub(in crate::strategy) fn nuclear_gravity(
        &self,
        by: &CountryId,
        target: &CountryId,
        reason: SanctionReason,
    ) -> i32 {
        NuclearOffenceKind::of(reason).map_or(0, |k| {
            k.gravity() * self.nuclear_evidence(by, target, k) / 4
        })
    }
    /// Grave and proven enough for the world council to discuss without further infamy.
    pub fn nuclear_council_case(&self, target: &CountryId) -> bool {
        self.worst_offence(target)
            .is_some_and(|o| o.proof >= 6 && o.kind.gravity() >= 3)
    }
    /// Demands that fit a nuclear reason, the most fitting first.
    pub(in crate::strategy) fn nuclear_demands(
        &self,
        target: &CountryId,
        reason: SanctionReason,
    ) -> Vec<(bool, SanctionDemand)> {
        use NuclearOffenceKind as K;
        use SanctionDemand as D;
        let Some(kind) = K::of(reason) else {
            return vec![];
        };
        let n = self.nuclear_nation(target);
        let mut list = vec![(
            matches!(kind, K::RefusedInspection | K::Help),
            D::AdmitInspectors,
        )];
        if !n.armed() {
            // A member that cheats is asked to stop; one that left is asked to come back.
            let cheat = kind == K::TreatyBreach && n.member(NuclearAccord::NonProliferation);
            list.push((kind == K::Programme || cheat, D::FreezeProgramme));
        }
        if !n.armed() || RECOGNISED_POWERS.contains(&target.0.as_str()) {
            list.push((kind == K::TreatyBreach, D::RejoinTreaty));
        }
        if n.armed() || n.programme.is_some() {
            list.push((matches!(kind, K::Test | K::Use), D::GiveUpWeapons));
        }
        list
    }
    pub(in crate::strategy) fn nuclear_demand_met(
        &self,
        target: &CountryId,
        demand: &SanctionDemand,
    ) -> bool {
        let n = self.nuclear_nation(target);
        let idle = n.programme.as_ref().is_none_or(|p| p.frozen);
        match demand {
            SanctionDemand::AdmitInspectors => n.policy.inspectors,
            SanctionDemand::FreezeProgramme => idle && !n.armed(),
            SanctionDemand::RejoinTreaty => n.member(NuclearAccord::NonProliferation),
            SanctionDemand::GiveUpWeapons => n.programme.is_none() && !n.armed(),
            _ => false,
        }
    }
    /// Steps already taken towards a demand that has not been met in full, 0 through 3.
    pub fn nuclear_progress(&self, target: &CountryId, demand: &SanctionDemand) -> i32 {
        let n = self.nuclear_nation(target);
        let idle = n.programme.as_ref().is_none_or(|p| p.frozen);
        match demand {
            SanctionDemand::GiveUpWeapons => {
                i32::from(n.policy.inspectors)
                    + i32::from(n.disarming.is_some())
                    + i32::from(idle && !n.armed())
            }
            SanctionDemand::FreezeProgramme => {
                i32::from(n.policy.inspectors)
                    + i32::from(
                        n.programme
                            .as_ref()
                            .is_some_and(|p| p.effort == ProgrammeEffort::Slow),
                    )
            }
            SanctionDemand::RejoinTreaty => i32::from(n.policy.inspectors),
            _ => 0,
        }
    }
    pub(in crate::strategy) fn nuclear_concession_lines(
        &self,
        demand: &SanctionDemand,
    ) -> Vec<String> {
        match demand {
            SanctionDemand::AdmitInspectors => {
                vec!["Inspectors go where they ask, and find what there is".into()]
            }
            SanctionDemand::FreezeProgramme => vec![
                "All work on weapons stops".into(),
                "Inspectors stay to make sure".into(),
            ],
            SanctionDemand::RejoinTreaty => {
                vec!["You are bound by the non-proliferation treaty".into()]
            }
            SanctionDemand::GiveUpWeapons => vec![
                "The programme ends".into(),
                "The arsenal is taken apart within three years".into(),
            ],
            _ => vec![],
        }
    }
    pub(in crate::strategy) fn nuclear_concede(
        &mut self,
        content: &Content,
        id: &CountryId,
        demand: &SanctionDemand,
    ) {
        match demand {
            SanctionDemand::AdmitInspectors => {
                self.nun_mut(id).policy.inspectors = true;
                self.inspect_nuclear_sites(content, id);
            }
            SanctionDemand::FreezeProgramme => {
                self.freeze_nuclear_programme(id);
                self.nun_mut(id).policy.inspectors = true;
                self.settle_offences(id, NuclearOffenceKind::RefusedInspection);
            }
            SanctionDemand::RejoinTreaty => {
                self.join_nuclear_accord(content, id, NuclearAccord::NonProliferation);
            }
            SanctionDemand::GiveUpWeapons => {
                self.end_nuclear_programme(content, id, true);
                self.begin_disarmament(content, id);
            }
            _ => {}
        }
    }
    /// Governments ease a package when the target has gone part of the way.
    pub(super) fn ease_nuclear_sanctions(&mut self, content: &Content, id: &CountryId) {
        let cases: Vec<SanctionsCase> = self
            .st()
            .trade
            .sanctions
            .iter()
            .filter(|c| &c.by == id)
            .cloned()
            .collect();
        for c in cases {
            let steps = self.nuclear_progress(&c.target, &c.demand);
            // Everything at first, then without the heaviest measures.
            let allowed = 6 - 2 * steps;
            if steps == 0
                || c.measures.len() as i32 <= allowed.max(2)
                || !self.ai_chance(id, &format!("ease:{}", c.target.0), 30)
            {
                continue;
            }
            let mut plan = SanctionsPlan {
                measures: c.measures.clone(),
                reason: c.reason,
                demand: c.demand.clone(),
                with: vec![],
                exempt: c.exempt,
                secondary: false,
            };
            plan.measures.truncate(allowed.max(2) as usize);
            self.ai_order(
                content,
                id,
                StrategyAction::Trade(TradeOrder::Sanction {
                    target: c.target.clone(),
                    plan,
                }),
            );
        }
    }
}
