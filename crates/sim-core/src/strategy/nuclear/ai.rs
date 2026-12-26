//! Cabinets and the bomb. Fear restrains them all: weapons are sought rarely, for
//! reasons a reader would recognise, and used only when a state is about to fall.
use super::*;

impl World {
    fn nuclear_order(&mut self, content: &Content, id: &CountryId, order: NuclearOrder) -> bool {
        self.ai_order(content, id, StrategyAction::Nuclear(order))
    }
    /// Once a month for each government the player does not control.
    pub(in crate::strategy) fn nuclear_ai(&mut self, content: &Content, id: &CountryId) {
        if self.ai_last_resort(content, id) {
            return;
        }
        self.ai_nuclear_posture(content, id);
        self.ai_proliferation(content, id);
        self.ai_nuclear_accords(content, id);
        self.ai_nuclear_pressure(content, id);
        self.ease_nuclear_sanctions(content, id);
    }
    /// How badly a government wants weapons of its own, reason by reason.
    pub fn nuclear_hunger(&self, content: &Content, id: &CountryId) -> Acceptance {
        let mut a = Acceptance::default();
        let state = self.st();
        let n = self.nuclear_nation(id);
        a.add("The price and the shame", -58);
        let foe = self
            .nu()
            .nations
            .iter()
            .filter(|(c, x)| *c != id && x.armed() && !x.undeclared)
            .map(|(c, _)| state.opinion(id, c))
            .min()
            .unwrap_or(0);
        a.add(
            "A nuclear power that hates them",
            (-foe - 25).clamp(0, 60) / 2,
        );
        let near = self.nu().nations.iter().any(|(c, x)| {
            c != id
                && (x.armed() || self.programme_suspicion(id, c) >= EXPOSE_AT)
                && state.opinion(id, c) <= -35
                && self.nuclear_neighbours(content, id, c)
        });
        if near {
            a.add("A hostile neighbour has them or soon will", 16);
        }
        a.add(
            "Ambition of the leadership",
            self.assertiveness(content, id) / 2,
        );
        if state
            .concluded
            .iter()
            .any(|w| &w.defender == id && w.winner.as_ref().is_some_and(|x| x != id))
        {
            a.add("They have been attacked and beaten", 14);
        }
        if n.programme
            .as_ref()
            .is_some_and(|p| p.stage >= ProgrammeStage::BuildUp)
        {
            a.add("Most of the work is already done", 12);
        }
        a.add("Their civil industry", (n.civil / 10).min(6));
        if let Some((_, v)) = self.nuclear_protector(id) {
            a.add("Protected by an ally", -v / 2);
        } else if !state.partners(id, Pact::Alliance).is_empty() {
            a.add("They have allies", -6);
        }
        if self.competitive_rule(content, id) {
            a.add("Voters and parliament", -18);
        }
        if n.member(NuclearAccord::NonProliferation) {
            a.add("A signed promise", -6);
        }
        if n.renounced {
            a.add("They gave this up once", -25);
        }
        if self
            .nu()
            .strikes
            .iter()
            .any(|r| r.strike >= NuclearStrike::Tactical)
        {
            a.add("The weapons have been used", 14);
        }
        a
    }
    fn ai_proliferation(&mut self, content: &Content, id: &CountryId) {
        let n = self.nuclear_nation(id).clone();
        if n.armed() || self.nation(id).overlord.is_some() {
            return;
        }
        let hunger = self.nuclear_hunger(content, id).score();
        let cases = self.st().trade.against(id).count() as i32;
        match &n.programme {
            None => {
                if hunger >= 0
                    && self.roll(&format!("nuclear-want:{}", id.0), 1000) < 4 + hunger / 3
                {
                    self.nuclear_order(
                        content,
                        id,
                        NuclearOrder::StartProgramme {
                            open: false,
                            cover: n.civil >= 10,
                        },
                    );
                }
            }
            Some(p) if p.frozen => {
                if hunger >= 0 && self.roll(&format!("nuclear-resume:{}", id.0), 1000) < 8 + hunger
                {
                    self.nuclear_order(content, id, NuclearOrder::PauseProgramme { paused: false });
                } else if hunger < -12 && self.roll(&format!("nuclear-end:{}", id.0), 1000) < 6 {
                    self.nuclear_order(content, id, NuclearOrder::EndProgramme);
                }
            }
            Some(p) => {
                let known = p.exposed;
                // Pressure tells: sanctions, poverty and a change of heart.
                let weary = cases * 4 + if known { 6 } else { 0 } - hunger;
                if weary > 0 && self.roll(&format!("nuclear-weary:{}", id.0), 1000) < 4 + weary / 2
                {
                    let order = if hunger < 0 {
                        NuclearOrder::EndProgramme
                    } else {
                        NuclearOrder::PauseProgramme { paused: true }
                    };
                    self.nuclear_order(content, id, order);
                    return;
                }
                if n.civil < CIVIL_NEEDED && n.works.is_empty() {
                    let kind = NuclearWorkKind::Civil;
                    if self.countries[id].available_cash().0
                        > self.nuclear_work_price(content, id, kind) * 2
                    {
                        self.nuclear_order(content, id, NuclearOrder::Work { kind });
                    }
                }
                if p.stage == ProgrammeStage::Threshold {
                    // Most hesitate for years before the last step.
                    if self.roll(&format!("nuclear-cross:{}", id.0), 1000) < 10 + hunger.max(0) {
                        if n.member(NuclearAccord::NonProliferation)
                            && n.standing(NuclearAccord::NonProliferation)
                                .leaving
                                .is_none()
                            && self.nuclear_order(
                                content,
                                id,
                                NuclearOrder::LeaveAccord {
                                    accord: NuclearAccord::NonProliferation,
                                },
                            )
                        {
                            return;
                        }
                        self.nuclear_order(
                            content,
                            id,
                            NuclearOrder::CrossThreshold { test: true },
                        );
                    }
                }
            }
        }
    }
    fn ai_nuclear_posture(&mut self, content: &Content, id: &CountryId) {
        let n = self.nuclear_nation(id).clone();
        if !n.armed() {
            return;
        }
        if n.prepared.is_some() {
            return;
        }
        let quarrel = self.nu().standoffs.iter().any(|s| s.binds(id))
            || self.st().wars_of(id).any(|w| {
                w.leads(id)
                    && [&w.attacker, &w.defender]
                        .iter()
                        .any(|c| *c != id && self.nuclear_nation(c).armed())
            });
        if !quarrel && n.alert > NuclearAlert::Calm && self.ai_chance(id, "nuclear-calm", 50) {
            self.nuclear_order(
                content,
                id,
                NuclearOrder::SetAlert {
                    alert: NuclearAlert::Calm,
                },
            );
        }
        // Old machines are replaced now and then, when there is money to spare.
        let rich = self.countries[id].available_cash().0 * 100 / self.gdp(content, id);
        if n.disarming.is_none()
            && n.works.is_empty()
            && rich >= 12
            && self.ai_chance(id, "nuclear-works", 3)
        {
            let worst = NuclearLeg::ALL
                .iter()
                .copied()
                .filter(|l| n.leg(*l).strength > 0)
                .min_by_key(|l| (n.leg(*l).quality, *l));
            if let Some(leg) = worst {
                self.nuclear_order(
                    content,
                    id,
                    NuclearOrder::Work {
                        kind: NuclearWorkKind::Modernise { leg },
                    },
                );
            }
        }
        // A fearful or ambitious government adds a little, within its promises and its means.
        let bound = self.st().statecraft.treaties.iter().any(|t| {
            t.binds(id)
                && t.gives(id).iter().any(|x| match x {
                    TreatyArticle::Nuclear(NuclearArticle::Limit { cap }) => {
                        n.total() + NUCLEAR_BLOCK > *cap
                    }
                    TreatyArticle::Nuclear(NuclearArticle::Cut) => true,
                    _ => false,
                })
        }) || self
            .nu()
            .conference
            .as_ref()
            .is_some_and(|c| c.members.contains(id));
        let opened: i32 = n.legs.iter().map(|l| l.baseline).sum();
        if !bound
            && n.disarming.is_none()
            && n.works.is_empty()
            && rich >= 12
            && n.total() < opened.max(4) + 10
            && self
                .nuclear_powers()
                .iter()
                .any(|c| c != id && self.st().opinion(id, c) <= -30)
            && self.roll(&format!("nuclear-build:{}", id.0), 1000)
                < 6 + self.assertiveness(content, id) / 5
            && let Some(leg) = NuclearLeg::ALL
                .iter()
                .copied()
                .filter(|l| n.leg(*l).strength > 0)
                .min_by_key(|l| (n.leg(*l).strength, *l))
        {
            self.nuclear_order(
                content,
                id,
                NuclearOrder::Work {
                    kind: NuclearWorkKind::Build { leg },
                },
            );
        }
        if self.nu().standoffs.iter().any(|s| s.binds(id)) {
            self.ai_nuclear_standoff(content, id);
        } else {
            self.ai_show_of_force(content, id);
        }
    }
    /// Only the boldest reach for the threat, and only when they are being beaten.
    fn ai_show_of_force(&mut self, content: &Content, id: &CountryId) {
        let losing: Option<CountryId> = self
            .st()
            .wars_of(id)
            .find(|w| w.leads(id) && w.score_for(id) <= -35)
            .map(|w| {
                if &w.attacker == id {
                    w.defender.clone()
                } else {
                    w.attacker.clone()
                }
            });
        if let Some(target) = losing
            && self.ai_chance(id, "nuclear-show", 10 + self.assertiveness(content, id) / 2)
        {
            self.nuclear_order(
                content,
                id,
                NuclearOrder::Threaten {
                    target,
                    step: NuclearStep::Show,
                },
            );
        }
    }
    fn ai_nuclear_standoff(&mut self, content: &Content, id: &CountryId) {
        let Some(s) = self.nu().standoffs.iter().find(|s| s.binds(id)).cloned() else {
            return;
        };
        let target = s.other(id).clone();
        let desperate = self
            .st()
            .wars_of(id)
            .any(|w| w.leads(id) && w.score_for(id) <= -55);
        if desperate && s.step < NuclearStep::Ultimatum && self.ai_chance(id, "nuclear-climb", 25) {
            let step = NuclearStep::ALL[s.step as usize + 1];
            self.nuclear_order(content, id, NuclearOrder::Threaten { target, step });
        } else if !desperate && self.ai_chance(id, "nuclear-defuse", 45) {
            self.nuclear_order(content, id, NuclearOrder::Defuse { target });
        }
    }
    /// A regime facing destruction, a war lost on its own soil and an ultimatum ignored:
    /// only then, and even then rarely.
    fn ai_last_resort(&mut self, content: &Content, id: &CountryId) -> bool {
        let n = self.nuclear_nation(id).clone();
        if let Some(p) = &n.prepared {
            let still = self
                .st()
                .wars_of(id)
                .any(|w| w.opposes(id, &p.target) && w.score_for(id) <= -75);
            let order = if still {
                NuclearOrder::Launch
            } else {
                NuclearOrder::CancelLaunch
            };
            return self.nuclear_order(content, id, order);
        }
        if !n.armed() {
            return false;
        }
        let Some((target, score)) = self
            .st()
            .wars_of(id)
            .filter(|w| w.leads(id))
            .map(|w| {
                let foe = if &w.attacker == id {
                    &w.defender
                } else {
                    &w.attacker
                };
                (foe.clone(), w.score_for(id))
            })
            .min_by_key(|x| x.1)
        else {
            return false;
        };
        let warned = self.nuclear_standoff(id, &target).is_some_and(|s| {
            s.step >= NuclearStep::Ultimatum && s.since.units() + 20 <= self.day.units()
        });
        let falling =
            score <= -75 && self.countries[id].approval < 30 && self.nation(id).exhaustion >= 70;
        if !warned || !falling || !n.doctrine.first() || !self.ai_chance(id, "nuclear-last", 6) {
            return false;
        }
        let strike = if self.nuclear_nation(&target).armed() {
            NuclearStrike::Demonstration
        } else {
            NuclearStrike::Tactical
        };
        let leg = self.strongest_nuclear_leg(id, true);
        self.nuclear_order(
            content,
            id,
            NuclearOrder::Prepare {
                target,
                strike,
                leg,
            },
        )
    }
    fn ai_nuclear_accords(&mut self, content: &Content, id: &CountryId) {
        let n = self.nuclear_nation(id).clone();
        let ban = n.standing(NuclearAccord::TestBan);
        // Signatures of the 1990s turn into law slowly; doubters may never finish.
        if ban.stage != AccordStage::Member && n.programme.is_none() && ban.leaving.is_none() {
            let per_thousand = match (ban.stage, n.armed()) {
                (AccordStage::Signed, true) => 4,
                (AccordStage::Signed, false) => 9,
                _ => 2,
            };
            if self.roll(&format!("test-ban:{}", id.0), 1000) < per_thousand
                && self.nation(id).influence >= 5000
            {
                self.nuclear_order(
                    content,
                    id,
                    NuclearOrder::JoinAccord {
                        accord: NuclearAccord::TestBan,
                    },
                );
            }
        }
        // The two largest arsenals are the ones with something to cut.
        if n.total() >= 40
            && self.st().tension < 40
            && self.roll(&format!("arms-talks:{}", id.0), 1000) < 25
        {
            let partner = self
                .nuclear_powers()
                .into_iter()
                .find(|c| c != id && c != &self.player && self.nuclear_nation(c).total() >= 40);
            if let Some(target) = partner {
                let both = vec![
                    TreatyArticle::Nuclear(NuclearArticle::Cut),
                    TreatyArticle::Nuclear(NuclearArticle::NoTests),
                ];
                let action = StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
                    target,
                    draft: TreatyDraft {
                        give: both.clone(),
                        want: both,
                        years: 5,
                        favour: false,
                    },
                });
                if self
                    .strategy_quote(content, id, &action)
                    .is_ok_and(|q| q.acceptance.is_some_and(|a| a.accepted()))
                {
                    self.ai_order(content, id, action);
                }
            }
        }
        if !n.member(NuclearAccord::NonProliferation)
            && !n.armed()
            && n.programme.is_none()
            && self.roll(&format!("npt-join:{}", id.0), 1000) < 20
        {
            self.nuclear_order(
                content,
                id,
                NuclearOrder::JoinAccord {
                    accord: NuclearAccord::NonProliferation,
                },
            );
        }
    }
    /// Sanctions, inspections, accusations and bargains against those who break the rules.
    fn ai_nuclear_pressure(&mut self, content: &Content, id: &CountryId) {
        let suspects: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id && !self.st().at_war(id, c))
            .cloned()
            .collect();
        for t in suspects {
            let view = self.st().opinion(id, &t);
            let friend = self.st().has_pact(id, &t, Pact::Alliance)
                || self.nation(id).overlord.as_ref() == Some(&t)
                || self.nation(&t).overlord.as_ref() == Some(id);
            if friend {
                continue;
            }
            let x = self.nuclear_nation(&t).clone();
            let active = x.programme.as_ref().is_some_and(|p| !p.frozen);
            let suspicion = self.programme_suspicion(id, &t);
            let case = self.st().trade.case(id, &t).is_some();
            let key = |what: &str| format!("{what}:{}", t.0);
            // Inspectors first.
            if !x.policy.inspectors
                && !x.armed()
                && suspicion >= SUSPECT_AT
                && active
                && self.offence_proof(&t, NuclearOffenceKind::RefusedInspection) == 0
                && self.ai_chance(id, &key("inspect"), 6)
            {
                self.nuclear_order(
                    content,
                    id,
                    NuclearOrder::DemandInspectors { target: t.clone() },
                );
                continue;
            }
            let worst = self.worst_offence(&t).map(|o| (o.kind, o.proof));
            if let Some((kind, proof)) = worst
                && !case
                && proof >= 5
                && view < 40
                && self.ai_chance(
                    id,
                    &key("nuclear-sanction"),
                    3 + kind.gravity() * 2 - view / 10,
                )
                && self.ai_nuclear_sanction(content, id, &t, kind.reason(), proof)
            {
                return;
            }
            // Money and promises, from those who can afford them.
            if x.exposed_programme()
                && active
                && self.ai_chance(id, &key("nuclear-bargain"), 3)
                && self.scale_of(content, id) >= 1000
            {
                for (lift, aid) in [(false, 1), (true, 1), (true, 2), (true, 3)] {
                    let bargain = NuclearBargain {
                        ask: NuclearAsk::Freeze,
                        lift: lift && case,
                        aid,
                        guarantee: false,
                    };
                    if self
                        .bargain_acceptance(content, id, &t, &bargain)
                        .accepted()
                        || t == self.player
                    {
                        self.nuclear_order(
                            content,
                            id,
                            NuclearOrder::Bargain {
                                target: t.clone(),
                                bargain,
                            },
                        );
                        break;
                    }
                }
            }
            // A raid is the last word of a strong and frightened neighbour.
            let proof = self.offence_proof(&t, NuclearOffenceKind::Programme);
            let late = self
                .nuclear_nation(&t)
                .programme
                .as_ref()
                .is_some_and(|p| p.stage >= ProgrammeStage::BuildUp);
            if active
                && late
                && proof >= 6
                && view <= -60
                && self.assertiveness(content, id) >= 40
                && self.nation(id).air > self.nation(&t).air * 2
                && !self.nuclear_nation(&t).armed()
                && self.roll(&format!("nuclear-raid:{}:{}", id.0, t.0), 1000) < 5
            {
                self.nuclear_order(content, id, NuclearOrder::Raid { target: t.clone() });
            }
        }
    }
    fn ai_nuclear_sanction(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        reason: SanctionReason,
        proof: i32,
    ) -> bool {
        use SanctionMeasure as M;
        let Some(demand) = self
            .sanction_demands(content, id, target, reason)
            .into_iter()
            .next()
        else {
            return false;
        };
        let gravity = NuclearOffenceKind::of(reason).map_or(0, NuclearOffenceKind::gravity);
        let mut measures = vec![M::Travel, M::Arms, M::Technology];
        if gravity * proof >= 35 {
            measures.push(M::Finance);
        }
        if gravity * proof >= 65 {
            measures.push(M::Energy);
        }
        while measures.len() > 2
            && self
                .sanctions_price(content, id, target, &measures, true)
                .own_bps
                > 8
        {
            measures.pop();
        }
        let plan = SanctionsPlan {
            measures,
            reason,
            demand,
            with: vec![],
            exempt: true,
            secondary: false,
        };
        self.ai_order(
            content,
            id,
            StrategyAction::Trade(TradeOrder::Sanction {
                target: target.clone(),
                plan,
            }),
        )
    }
}
impl World {
    fn scale_of(&self, content: &Content, id: &CountryId) -> i64 {
        self.scale(content, id)
    }
}
