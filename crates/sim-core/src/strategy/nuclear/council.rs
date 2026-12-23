//! Nuclear questions before the world council.
use super::*;

impl World {
    /// Weight a proven nuclear offence adds to a vote on sanctions.
    pub(in crate::strategy) fn nuclear_council_weight(&self, target: &CountryId) -> i32 {
        self.worst_offence(target)
            .map_or(0, |o| o.kind.gravity() * o.proof * 2 / 5)
    }
    pub(in crate::strategy) fn nuclear_motion_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        motion: &Motion,
    ) -> Result<(), String> {
        match motion {
            Motion::NuclearInspection { target } => {
                if actor == target || !self.st().nations.contains_key(target) {
                    return Err("Choose another government.".into());
                }
                let them = name(content, target);
                if self.nuclear_nation(target).policy.inspectors {
                    return Err(format!("Inspectors already go where they like in {them}."));
                }
                if RECOGNISED_POWERS.contains(&target.0.as_str()) {
                    return Err(format!("The treaty asks no inspections of {them}."));
                }
                if self.worst_offence(target).is_none()
                    && self.programme_suspicion(actor, target) < SUSPECT_AT
                {
                    return Err(format!("There is nothing to show against {them}."));
                }
            }
            Motion::DisarmamentConference => {
                if self.nuclear_powers().len() < 2 {
                    return Err("There are no arsenals left to talk about.".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub(in crate::strategy) fn nuclear_motion_stance(
        &self,
        content: &Content,
        id: &CountryId,
        motion: &Motion,
        a: &mut Acceptance,
    ) {
        let n = self.nuclear_nation(id);
        match motion {
            Motion::NuclearInspection { target } => {
                let them = name(content, target);
                if id == target {
                    a.add("It is aimed at them", -100);
                    return;
                }
                a.add(
                    format!("Opinion of {them}"),
                    -self.st().opinion(id, target) / 3,
                );
                a.add(
                    "Suspicion of a secret programme",
                    self.programme_suspicion(id, target) / 4,
                );
                a.add(
                    "What has been proven",
                    self.nuclear_council_weight(target) / 2,
                );
                if self.st().has_pact(id, target, Pact::Alliance) {
                    a.add(format!("Allied to {them}"), -35);
                }
                if n.programme.is_some() {
                    a.add("They would be next", -30);
                }
            }
            Motion::TestBanAppeal => {
                a.add(
                    "Their own standing on tests",
                    match n.standing(NuclearAccord::TestBan).stage {
                        AccordStage::Member => 22,
                        AccordStage::Signed => 6,
                        AccordStage::Outside => -14,
                    },
                );
                if n.programme.is_some() {
                    a.add("They may want to test one day", -25);
                }
            }
            _ => {
                a.add("Lower tension", 4 + self.st().tension / 5);
                if n.armed() {
                    a.add(
                        "An arsenal to protect",
                        -8 - self.assertiveness(content, id) / 4,
                    );
                    a.add("The cost of keeping it", n.total().min(80) / 12);
                } else {
                    a.add("Nothing to lose by it", 18);
                }
            }
        }
    }
    pub(in crate::strategy) fn nuclear_motion_effects(
        &self,
        content: &Content,
        motion: &Motion,
    ) -> Vec<String> {
        match motion {
            Motion::NuclearInspection { target } => {
                let them = name(content, target);
                vec![
                    format!("{them} must admit inspectors or be known for refusing"),
                    "A refusal is a proven reason for sanctions".into(),
                ]
            }
            Motion::TestBanAppeal => vec![
                "Governments that hesitate are more likely to join the test ban".into(),
                "−3 world tension".into(),
            ],
            _ => vec![
                "Every nuclear power that votes for it cuts its arsenal by about a tenth a year, for three years".into(),
                "−8 world tension".into(),
            ],
        }
    }
    pub(in crate::strategy) fn enact_nuclear_motion(
        &mut self,
        content: &Content,
        motion: &Motion,
        yes: &[CountryId],
    ) {
        match motion {
            Motion::NuclearInspection { target } => {
                let from = yes
                    .iter()
                    .find(|c| *c != target)
                    .or_else(|| self.countries.keys().find(|c| *c != target))
                    .cloned();
                let Some(from) = from else {
                    return;
                };
                if target == &self.player {
                    self.add_nuclear_matter(NuclearMatterKind::Inspectors { from }, 30);
                } else if self.would_admit_inspectors(content, target, &from)
                    || self.roll(&format!("council-inspectors:{}", target.0), 100) < 35
                {
                    self.nun_mut(target).policy.inspectors = true;
                    self.inspect_nuclear_sites(content, target);
                } else {
                    self.refuse_inspectors(content, target, &from);
                    self.note_offence(target, NuclearOffenceKind::RefusedInspection, 10, None);
                }
            }
            Motion::TestBanAppeal => {
                self.shift_tension(-3);
                for id in yes {
                    let n = self.nuclear_nation(id);
                    if id != &self.player
                        && n.programme.is_none()
                        && !n.member(NuclearAccord::TestBan)
                        && self.roll(&format!("ban-appeal:{}", id.0), 100) < 40
                    {
                        self.join_nuclear_accord(content, id, NuclearAccord::TestBan);
                    }
                }
            }
            _ => {
                self.shift_tension(-8);
                let members: Vec<CountryId> = yes
                    .iter()
                    .filter(|c| self.nuclear_nation(c).armed())
                    .cloned()
                    .collect();
                if members.is_empty() {
                    return;
                }
                for id in &members {
                    self.nation_mut(id).gain_prestige(3);
                }
                let names: Vec<String> = members.iter().map(|c| name(content, c)).collect();
                let until = later(self.day, 1080);
                self.nu_mut().conference = Some(DisarmamentConference { members, until });
                self.world_news(
                    &[],
                    &format!(
                        "A disarmament conference ends with cuts by {}.",
                        and_list(&names)
                    ),
                );
            }
        }
    }
    /// Motions a cabinet might bring about these weapons.
    pub(in crate::strategy) fn nuclear_motion_ideas(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> Vec<Motion> {
        let mut ideas = vec![];
        if self.nuclear_nation(id).member(NuclearAccord::TestBan) && self.nu().strikes.is_empty() {
            ideas.push(Motion::TestBanAppeal);
        }
        if self.st().tension < 40 {
            ideas.push(Motion::DisarmamentConference);
        }
        for t in self.countries.keys().filter(|c| *c != id) {
            let motion = Motion::NuclearInspection { target: t.clone() };
            if self.nuclear_motion_legal(content, id, &motion).is_ok()
                && self.st().opinion(id, t) <= 0
            {
                ideas.push(motion);
            }
            if self.nuclear_council_case(t) && self.st().opinion(id, t) <= -10 {
                ideas.push(Motion::Sanctions { target: t.clone() });
            }
        }
        ideas
    }
}
