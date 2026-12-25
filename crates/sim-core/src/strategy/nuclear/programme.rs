//! Becoming a nuclear power, being found out, and giving it up again.
use super::*;

simple_enum!(
    /// Political milestones on the way to a weapon, nothing more.
    ProgrammeStage {
        Study => "Quiet study", Groundwork => "Groundwork",
        BuildUp => "Build-up", Threshold => "At the threshold",
    }
);
impl ProgrammeStage {
    pub fn about(self) -> &'static str {
        match self {
            Self::Study => "A small team studies what a weapon would require. Easy to deny.",
            Self::Groundwork => "Money and staff are assigned. Foreign services may notice.",
            Self::BuildUp => {
                "Too large to hide for ever. Needs a civil industry of 20 to support it."
            }
            Self::Threshold => {
                "A weapon can now be built. You can go ahead, stop here or give up the programme in negotiations."
            }
        }
    }
}
simple_enum!(
    ProgrammeEffort { Slow => "Slow and careful", Steady => "Steady", Crash => "At any price" }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearProgramme {
    pub stage: ProgrammeStage,
    /// Percent of the present stage.
    pub progress: i32,
    pub effort: ProgrammeEffort,
    /// Announced to the world.
    pub open: bool,
    /// Runs behind civil power stations and research.
    pub cover: bool,
    /// Work has stopped; everything built so far remains.
    pub frozen: bool,
    /// The government passing on help.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<CountryId>,
    pub started: CampaignDay,
    /// How sure each foreign service is, 0 through 100.
    #[serde(default)]
    pub known: BTreeMap<CountryId, i32>,
    /// Somebody has laid the evidence before the world.
    pub exposed: bool,
}
/// Civil industry a programme needs before the build-up.
pub const CIVIL_NEEDED: i32 = 20;
/// A foreign service this sure can go public.
pub const EXPOSE_AT: i32 = 60;
/// A foreign service this sure tells its own government.
pub const SUSPECT_AT: i32 = 35;

impl World {
    /// Yearly cost of a programme in millions.
    pub fn programme_price(
        &self,
        content: &Content,
        id: &CountryId,
        effort: ProgrammeEffort,
    ) -> i64 {
        let (flat, share) = match effort {
            ProgrammeEffort::Slow => (20, 5),
            ProgrammeEffort::Steady => (45, 10),
            ProgrammeEffort::Crash => (90, 22),
        };
        flat + self.bps(content, id, share)
    }
    /// Percent of the present stage gained in a month.
    pub fn programme_pace(&self, id: &CountryId) -> i32 {
        let n = self.nuclear_nation(id);
        let Some(p) = n.programme.as_ref().filter(|p| !p.frozen) else {
            return 0;
        };
        if p.stage == ProgrammeStage::Threshold
            || p.stage == ProgrammeStage::Groundwork && p.progress >= 90 && n.civil < CIVIL_NEEDED
        {
            return 0;
        }
        let effort = match p.effort {
            ProgrammeEffort::Slow => 2,
            ProgrammeEffort::Steady => 4,
            ProgrammeEffort::Crash => 7,
        };
        effort + n.civil / 40 + if p.help.is_some() { 2 } else { 0 }
    }
    pub(super) fn step_nuclear_programme(&mut self, id: &CountryId) {
        let pace = self.programme_pace(id);
        let help_ends = self.nuclear_nation(id).programme.as_ref().is_some_and(|p| {
            p.help.as_ref().is_some_and(|h| {
                !self.st().statecraft.treaties_between(h, id).any(|t| {
                    t.gives(h)
                        .contains(&TreatyArticle::Nuclear(NuclearArticle::Assistance))
                })
            })
        });
        let Some(p) = self.nun_mut(id).programme.as_mut() else {
            return;
        };
        if help_ends {
            p.help = None;
        }
        if pace == 0 {
            return;
        }
        p.progress += pace;
        if p.progress < 100 {
            return;
        }
        p.progress = 0;
        p.stage = match p.stage {
            ProgrammeStage::Study => ProgrammeStage::Groundwork,
            ProgrammeStage::Groundwork => ProgrammeStage::BuildUp,
            _ => ProgrammeStage::Threshold,
        };
        let stage = p.stage;
        let own = id == &self.player;
        self.event(
            id,
            own,
            format!(
                "The weapons programme reaches a new stage: {}. {}",
                stage.label().to_lowercase(),
                stage.about()
            ),
        );
    }
    /// Percent chance a month that one foreign service learns more.
    pub fn programme_exposure(&self, observer: &CountryId, id: &CountryId) -> i32 {
        let n = self.nuclear_nation(id);
        let Some(p) = &n.programme else {
            return 0;
        };
        if p.open {
            return 100;
        }
        if p.frozen {
            return 0;
        }
        let v = self.coverage(observer, id) / 8
            + 2 * p.stage as i32
            + [0, 2, 6][p.effort as usize]
            + if n.policy.inspectors {
                3 + 3 * p.stage as i32
            } else {
                0
            }
            - if p.cover { 5 } else { 0 };
        v.clamp(1, 60)
    }
    pub(super) fn discover_nuclear_programmes(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            if self.nuclear_nation(id).programme.is_none() {
                continue;
            }
            for o in ids.iter().filter(|o| *o != id) {
                let chance = self.programme_exposure(o, id);
                if self.roll(&format!("programme:{}:{}", o.0, id.0), 100) >= chance {
                    continue;
                }
                let gain = 8 + self.roll(&format!("programme-find:{}:{}", o.0, id.0), 13);
                let open = self
                    .nuclear_nation(id)
                    .programme
                    .as_ref()
                    .is_some_and(|p| p.open);
                self.learn_of_programme(content, o, id, if open { 100 } else { gain });
            }
            // Governments that fear it lay their evidence on the table.
            let exposed = self
                .nuclear_nation(id)
                .programme
                .as_ref()
                .is_none_or(|p| p.exposed || p.frozen);
            if exposed {
                continue;
            }
            let accuser = ids.iter().find(|o| {
                **o != self.player
                    && *o != id
                    && self.programme_suspicion(o, id) >= EXPOSE_AT
                    && self.st().opinion(o, id) <= 5
                    && self.roll(&format!("accuse:{}:{}", o.0, id.0), 100) < 25
            });
            if let Some(o) = accuser.cloned() {
                self.expose_nuclear_programme(content, &o, id);
            }
        }
    }
    /// How sure one government is of another's programme, 0 through 100.
    pub fn programme_suspicion(&self, observer: &CountryId, id: &CountryId) -> i32 {
        self.nuclear_nation(id)
            .programme
            .as_ref()
            .and_then(|p| p.known.get(observer).copied())
            .unwrap_or(0)
    }
    pub(super) fn learn_of_programme(
        &mut self,
        content: &Content,
        observer: &CountryId,
        id: &CountryId,
        gain: i32,
    ) {
        let Some(p) = self.nun_mut(id).programme.as_mut() else {
            return;
        };
        let v = p.known.entry(observer.clone()).or_insert(0);
        let before = *v;
        *v = (*v + gain).min(100);
        let after = *v;
        if observer != &self.player {
            return;
        }
        let them = name(content, id);
        if before < SUSPECT_AT && after >= SUSPECT_AT {
            self.event(
                observer,
                true,
                format!("Your service suspects that {them} has begun to work on nuclear weapons."),
            );
        } else if before < EXPOSE_AT && after >= EXPOSE_AT {
            self.event(
                observer,
                true,
                format!("Your service can now prove it: {them} runs a nuclear weapons programme."),
            );
        }
    }
    /// Lay the evidence before the world. The programme becomes everybody's business.
    pub(super) fn expose_nuclear_programme(
        &mut self,
        content: &Content,
        by: &CountryId,
        id: &CountryId,
    ) {
        let proof = 4 + self.programme_suspicion(by, id) / 20;
        let member = self
            .nuclear_nation(id)
            .member(NuclearAccord::NonProliferation);
        let (helper, observers) = {
            let others: Vec<CountryId> = self
                .st()
                .nations
                .keys()
                .filter(|c| *c != id)
                .cloned()
                .collect();
            let Some(p) = self.nun_mut(id).programme.as_mut() else {
                return;
            };
            p.exposed = true;
            for o in &others {
                let v = p.known.entry(o.clone()).or_insert(0);
                *v = (*v).max(EXPOSE_AT);
            }
            (p.help.clone(), others)
        };
        self.note_offence(id, NuclearOffenceKind::Programme, proof, None);
        if member {
            self.note_offence(id, NuclearOffenceKind::TreatyBreach, proof - 1, None);
            self.add_infamy(id, 8, "A secret weapons programme against a signed promise");
        } else {
            self.add_infamy(id, 3, "A nuclear weapons programme");
        }
        for o in observers.iter().filter(|o| *o != by) {
            self.st_mut().shift_opinion(o, id, -4);
        }
        self.shift_tension(5);
        let (me, them) = (name(content, by), name(content, id));
        self.world_news(
            &[id, by],
            &format!("{me} shows the world its evidence: {them} is working on nuclear weapons."),
        );
        if let Some(h) = helper {
            self.note_offence(&h, NuclearOffenceKind::Help, proof - 1, Some(id));
            self.add_infamy(&h, 8, &format!("Passed nuclear help to {them}"));
            self.world_news(
                &[&h],
                &format!(
                    "The papers name {} as the source of outside help.",
                    name(content, &h)
                ),
            );
        }
        if self.nuclear_nation(id).policy.exports == NuclearExports::Loose {
            self.shift_tension(1);
        }
    }
    /// Stop the work where it stands.
    pub(in crate::strategy) fn freeze_nuclear_programme(&mut self, id: &CountryId) {
        if let Some(p) = self.nun_mut(id).programme.as_mut() {
            p.frozen = true;
        }
    }
    /// Sabotage, accidents and bombs throw a programme back. True when there was one.
    pub(in crate::strategy) fn set_back_nuclear_programme(
        &mut self,
        id: &CountryId,
        points: i32,
    ) -> bool {
        let Some(p) = self.nun_mut(id).programme.as_mut() else {
            return false;
        };
        p.progress -= points;
        if p.progress < 0 {
            if p.stage == ProgrammeStage::Study {
                p.progress = 0;
            } else {
                p.stage = ProgrammeStage::ALL[p.stage as usize - 1];
                p.progress = (p.progress + 100).clamp(0, 99);
            }
        }
        true
    }
    /// End a programme for good, whether or not anybody asked.
    pub(in crate::strategy) fn end_nuclear_programme(
        &mut self,
        content: &Content,
        id: &CountryId,
        public: bool,
    ) {
        let Some(p) = self.nun_mut(id).programme.take() else {
            return;
        };
        self.nun_mut(id).renounced = true;
        self.settle_offences(id, NuclearOffenceKind::Programme);
        if public || p.exposed {
            self.nation_mut(id).gain_prestige(3);
            self.shift_tension(-4);
            let text = format!(
                "{} gives up its nuclear weapons programme.",
                name(content, id)
            );
            self.world_news(&[id], &text);
        }
    }
    /// The programme is complete: with a test the world cannot miss, or in silence.
    pub(super) fn cross_nuclear_threshold(
        &mut self,
        content: &Content,
        id: &CountryId,
        test: bool,
    ) {
        let n = self.nun_mut(id);
        let Some(p) = n.programme.take() else {
            return;
        };
        n.legs[NuclearLeg::Air as usize] = NuclearForce {
            strength: 2,
            quality: 35,
            readiness: 30,
            baseline: 0,
        };
        n.renounced = false;
        n.undeclared = !test;
        if test {
            self.nuclear_test(content, id);
        } else {
            // Those who already knew are not fooled.
            for (o, v) in p.known {
                if v >= EXPOSE_AT {
                    self.st_mut().shift_opinion(&o, id, -8);
                }
            }
            if p.exposed {
                self.note_offence(id, NuclearOffenceKind::Programme, 7, None);
            }
            self.event(
                id,
                id == &self.player,
                "The final stage is completed in secret. You have nuclear weapons, and no other government has been told."
                    .to_string(),
            );
        }
        self.nation_mut(id).gain_prestige(if test { 6 } else { 0 });
        self.group_remember(
            id,
            MemoryTopic::Group(GroupKind::Security),
            8,
            1095,
            "The country has nuclear weapons",
        );
    }
    /// A test: the ground shakes and every government knows.
    pub(super) fn nuclear_test(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let first = !self.nuclear_nation(id).tested;
        let n = self.nun_mut(id);
        n.tested = true;
        n.undeclared = false;
        n.last_test = Some(day);
        for l in &mut n.legs {
            if l.strength > 0 {
                l.quality = (l.quality + 6).min(100);
            }
        }
        let member = n.member(NuclearAccord::NonProliferation);
        let ban = n.standing(NuclearAccord::TestBan).stage;
        let me = name(content, id);
        let text = format!(
            "{NUCLEAR_TEST} {me} has set off a nuclear device underground. {}",
            if first {
                "The world has another nuclear power."
            } else {
                "Governments everywhere protest."
            }
        );
        self.nuclear_news(&[id], &text);
        self.note_offence(id, NuclearOffenceKind::Test, 10, None);
        if ban >= AccordStage::Signed || first && member {
            self.note_offence(id, NuclearOffenceKind::TreatyBreach, 10, None);
            self.add_infamy(id, 8, "A nuclear test against a signed promise");
        }
        self.add_infamy(id, if first { 12 } else { 6 }, "A nuclear test");
        self.shift_tension(if first { 16 } else { 8 });
        let ids: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        for o in &ids {
            let friend = self.st().has_pact(o, id, Pact::Alliance);
            let near = self.nuclear_neighbours(content, id, o);
            self.st_mut().shift_opinion(
                o,
                id,
                if friend {
                    -4
                } else if near {
                    -18
                } else {
                    -10
                },
            );
        }
        self.shift_approval(id, if first { 5 } else { 1 });
    }
    /// Close enough for one to feel threatened by the other's arsenal.
    pub(super) fn nuclear_neighbours(
        &self,
        content: &Content,
        a: &CountryId,
        b: &CountryId,
    ) -> bool {
        content
            .strategy
            .as_ref()
            .is_some_and(|r| r.adjacent(a, b) || r.neighbourhood(a, b))
    }
    /// An air raid on the programme of another country, without a declaration of war.
    pub(super) fn raid_nuclear_programme(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) {
        let chance = self.nuclear_raid_chance(id, target);
        let hit = self.roll(&format!("raid:{}:{}", id.0, target.0), 100) < chance;
        let proof = self.offence_proof(target, NuclearOffenceKind::Programme);
        let (me, them) = (name(content, id), name(content, target));
        if hit {
            self.set_back_nuclear_programme(target, 110);
        }
        self.add_infamy(
            id,
            if proof >= 6 { 6 } else { 14 },
            &format!("Bombed {them} without a war"),
        );
        self.st_mut().shift_opinion(id, target, -45);
        self.shift_trust(target, id, -20);
        self.hold_grievance(target, id, 30, "They bombed your country".into());
        self.shift_tension(12);
        let n = self.nation_mut(id);
        n.air = (n.air - 2).max(0);
        n.exhaustion = (n.exhaustion + 2).min(100);
        self.world_news(
            &[id, target],
            &format!(
                "Aircraft from {me} bomb nuclear sites in {them}. {}",
                if hit {
                    "The work there is set back by years."
                } else {
                    "The damage is slight."
                }
            ),
        );
        // A proud government answers a raid with war, if it has any chance at all.
        if target != &self.player
            && !self.st().at_war(id, target)
            && self.assertiveness(content, target) >= 40
            && self
                .war_forecast(content, target, id)
                .is_some_and(|f| f.attacker_power * 100 >= f.defender_power * 85)
            && self.war_legal(content, target, id).is_ok()
        {
            self.start_war(content, target, id, WarGoal::Humiliate);
        }
    }
    pub fn nuclear_raid_chance(&self, id: &CountryId, target: &CountryId) -> i32 {
        let (mine, theirs) = (self.nation(id).air, self.nation(target).air);
        (30 + self.programme_suspicion(id, target) / 3 + (mine - theirs) / 3).clamp(10, 85)
    }
}
