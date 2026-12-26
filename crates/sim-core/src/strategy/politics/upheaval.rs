//! Legitimacy, unrest, plots, uprisings and what follows them.
use super::engine::stage_for;
use super::views::{lower, total};
use super::*;

impl World {
    pub(super) fn weekly_politics(&mut self, content: &Content, id: &CountryId) {
        let step = |now: i32, target: i32| {
            let gap = target.clamp(0, 100) - now;
            gap.signum() * (1 + gap.abs() / 12).min(4).min(gap.abs())
        };
        let legitimacy = total(&self.legitimacy_reasons(id));
        let p = self.polity_mut(id);
        p.legitimacy += step(p.legitimacy, legitimacy);
        let unrest = total(&self.unrest_reasons(id));
        let day = self.day;
        let p = self.polity_mut(id);
        p.unrest += step(p.unrest, unrest);
        let before = p.stage;
        p.stage = stage_for(p.unrest, before, p.upheaval.is_some());
        let after = p.stage;
        if after >= UnrestStage::Crisis {
            p.crisis_since.get_or_insert(day);
        } else {
            p.crisis_since = None;
        }
        if before != after {
            self.refresh_effects(content, id);
            let place = super::super::views::name(content, id);
            let (text, news) = match after {
                UnrestStage::Calm => ("The streets are calm again.", None),
                UnrestStage::Protests if before > after => {
                    ("The strikes end. Marches go on.", None)
                }
                UnrestStage::Protests => ("Protests spread through the cities.", None),
                UnrestStage::Strikes if before > after => (
                    "The crisis eases, though strikes continue.",
                    Some("pulls back from the brink"),
                ),
                UnrestStage::Strikes => (
                    "Strikes close ports, schools and depots. Income suffers.",
                    None,
                ),
                _ => (
                    "National crisis. If this lasts, someone will try to bring the government down.",
                    Some("slides into a national crisis"),
                ),
            };
            self.record_politics(id, after != UnrestStage::Calm, text.into());
            if let Some(news) = news {
                self.world_politics(id, &format!("{place} {news}."));
            }
        }
        self.watch_officers(id);
        self.start_upheaval(content, id);
    }
    pub(super) fn watch_officers(&mut self, id: &CountryId) {
        let day = self.day;
        let p = self.polity(id);
        let share = p.clout()[GroupKind::Security as usize];
        let mood = p.group(GroupKind::Security).mood;
        let grip = if p.regime.competitive() {
            p.legitimacy
        } else {
            p.loyalty
        };
        // Where voting is an old habit and judges are independent, officers stay in barracks
        // through troubles that would bring them out elsewhere.
        let grip = grip + self.officers_restraint(id);
        let plotting = p.plot_since.is_some();
        // Deep anger and a slipping grip each make up for some of the other.
        let starts = share >= 12 && mood < 40 && grip < 46 && mood + grip < 72;
        let ends = share < 10 || mood >= 48 || grip >= 56 || mood + grip >= 88;
        if !plotting && starts && p.rest_until <= day {
            self.polity_mut(id).plot_since = Some(day);
            self.record_politics(
                id,
                true,
                "Officers have begun to meet in private. Win back the security services or the ruling circle."
                    .into(),
            );
        } else if plotting && ends {
            self.polity_mut(id).plot_since = None;
            self.record_politics(
                id,
                true,
                "The plot dissolves, and those involved deny it.".into(),
            );
        }
    }
    /// Points of grip that settled elections and independent courts are worth against a plot.
    pub fn officers_restraint(&self, id: &CountryId) -> i32 {
        let open = self.politics_of(id).is_some_and(|p| p.regime.competitive());
        self.basic_law(id).filter(|_| open).map_or(0, |b| {
            let settled = (b.culture.value(CultureAxis::Elections) + b.capacity.courts) / 2;
            (settled - 500).max(0) / 20
        })
    }
    pub(super) fn start_upheaval(&mut self, content: &Content, id: &CountryId) {
        let Some((kind, 0)) = self.breaking_point(id) else {
            return;
        };
        let p = self.polity(id);
        if p.transition.is_some()
            || kind == UpheavalKind::Revolution && p.unrest < 68
            || self.roll(&format!("upheaval:{}", id.0), 100) >= 35
        {
            return;
        }
        let clout = p.clout();
        let leader = if kind == UpheavalKind::Coup {
            GroupKind::Security
        } else {
            p.movements
                .iter()
                .max_by_key(|m| (m.support * m.radicalism, std::cmp::Reverse(m.id)))
                .map(|m| m.leader)
                .filter(|k| !matches!(k, GroupKind::Security | GroupKind::CivilService))
                .unwrap_or_else(|| {
                    p.groups
                        .iter()
                        .filter(|g| {
                            !matches!(g.kind, GroupKind::Security | GroupKind::CivilService)
                        })
                        .max_by_key(|g| {
                            (
                                clout[g.kind as usize] * (100 - g.mood),
                                std::cmp::Reverse(g.kind),
                            )
                        })
                        .map_or(GroupKind::Civic, |g| g.kind)
                })
        };
        let day = self.day;
        let deadline = CampaignDay::new(day.units() + UPHEAVAL_DAYS);
        let p = self.polity_mut(id);
        p.upheaval = Some(Upheaval {
            kind,
            leader,
            started: day,
            deadline,
            answers: vec![],
        });
        p.stage = UnrestStage::Uprising;
        p.crisis_since.get_or_insert(day);
        self.refresh_effects(content, id);
        let who = self.group_name(id, leader);
        let place = super::super::views::name(content, id);
        let (text, news) = match kind {
            UpheavalKind::Coup => (
                format!("Tanks leave their barracks. Behind them: {who}."),
                format!("Troops move on the capital of {place}."),
            ),
            UpheavalKind::Revolution => (
                format!("Protesters occupy the main square. At the front: {who}."),
                format!("Crowds besiege government buildings across {place}."),
            ),
        };
        self.record_politics(id, true, text);
        self.world_politics(id, &news);
    }
    pub(super) fn resolve_upheaval(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        let Some(u) = p.upheaval.clone() else {
            return;
        };
        let place = super::super::views::name(content, id);
        let defused = match u.kind {
            UpheavalKind::Revolution => p.unrest < 50,
            UpheavalKind::Coup => p.group(GroupKind::Security).mood >= 45,
        };
        if defused {
            self.end_upheaval(content, id);
            self.group_remember(id, MemoryTopic::Legitimacy, 4, 365, "Crisis defused");
            self.record_politics(
                id,
                true,
                "The standoff ends without violence and the crowds go home.".into(),
            );
            self.world_politics(id, &format!("The standoff in {place} ends peacefully."));
        } else if u.deadline <= self.day {
            let odds = self.upheaval_odds(id);
            if self.roll(&format!("upheaval:end:{}", id.0), 100) < odds {
                let hard = u.answers.contains(&UpheavalAnswer::Resist);
                self.end_upheaval(content, id);
                let p = self.polity_mut(id);
                p.unrest = p.unrest.min(55);
                self.group_remember(id, MemoryTopic::Unrest, -30, 540, "The upheaval failed");
                self.group_remember(
                    id,
                    MemoryTopic::Legitimacy,
                    if hard { -6 } else { 5 },
                    540,
                    if hard {
                        "Protesters were killed"
                    } else {
                        "The upheaval failed"
                    },
                );
                self.group_remember(
                    id,
                    MemoryTopic::Group(u.leader),
                    -12,
                    540,
                    "Defeated in the streets",
                );
                if hard {
                    self.world_opinion(id, -6);
                }
                let g = self.polity_mut(id).group_mut(u.leader);
                g.power = (g.power * 3 / 4).max(1);
                self.replace_leader(id, u.leader, "takes over");
                self.record_politics(
                    id,
                    true,
                    "The government survives. It now decides how to treat its opponents.".into(),
                );
                self.world_politics(
                    id,
                    &format!(
                        "The government of {place} survives the {}.",
                        lower(u.kind.label())
                    ),
                );
            } else {
                self.fall(content, id, false);
            }
        }
    }
    pub(super) fn end_upheaval(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let p = self.polity_mut(id);
        p.upheaval = None;
        p.plot_since = None;
        p.crisis_since = None;
        p.rest_until = CampaignDay::new(day.units() + UPHEAVAL_REST_DAYS);
        for m in &mut p.movements {
            m.radicalism /= 2;
        }
        p.stage = stage_for(p.unrest.min(59), UnrestStage::Calm, false);
        self.refresh_effects(content, id);
    }
    pub(in crate::strategy) fn world_opinion(&mut self, id: &CountryId, by: i32) {
        let others: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        for c in others {
            self.st_mut().shift_opinion(id, &c, by);
        }
    }
    /// The government loses. The country, and the campaign, go on.
    pub(super) fn fall(&mut self, content: &Content, id: &CountryId, yielded: bool) {
        let Some(u) = self.polity(id).upheaval.clone() else {
            return;
        };
        let target = self.upheaval_target(id);
        let place = super::super::views::name(content, id);
        self.abandon_overhaul(id, u.leader);
        self.end_upheaval(content, id);
        let harm = |kind: EffectKind, amount: i32| Effect {
            kind,
            amount,
            days: None,
            target: None,
        };
        let mut effects = vec![
            harm(EffectKind::Prestige, if yielded { -5 } else { -12 }),
            harm(EffectKind::Cash, if yielded { -10 } else { -35 }),
        ];
        if !yielded {
            effects.push(harm(EffectKind::Administration, -4));
            effects.push(harm(EffectKind::Readiness, -15));
            effects.push(harm(EffectKind::Army, -8));
        }
        self.apply_effects(content, id, &effects, "Fall of the government");
        let p = self.polity_mut(id);
        p.unrest = p.unrest.min(48);
        self.group_remember(
            id,
            MemoryTopic::Unrest,
            -35,
            720,
            "The old government is gone",
        );
        self.group_remember(id, MemoryTopic::Group(u.leader), 20, 540, "Their side won");
        let since = self.day;
        let text = if let Some(target) = target {
            let label = lower(target.label());
            self.polity_mut(id).transition = Some(Transition {
                target,
                cause: match u.kind {
                    UpheavalKind::Coup => TransitionCause::Coup,
                    UpheavalKind::Revolution => TransitionCause::Revolution,
                },
                leader: u.leader,
                since,
            });
            self.prune_movements(id);
            format!("The government falls. A provisional council prepares {label}.")
        } else if self.polity(id).regime.competitive() {
            self.call_early_election(id);
            "The government falls and the country goes back to the polls.".into()
        } else {
            // The older rules replace leaders who have lost the elite.
            let c = &mut **self.countries.get_mut(id).expect("country");
            c.elite_support = c.elite_support.min(35);
            "The inner circle turns on the leader. A successor is being chosen.".into()
        };
        self.record_politics(id, true, text);
        self.world_politics(id, &format!("The government of {place} has fallen."));
    }
    pub(in crate::strategy) fn call_early_election(&mut self, id: &CountryId) {
        let soon = CampaignDay::new(self.day.units() + 30);
        let c = &mut **self.countries.get_mut(id).expect("country");
        let announced = c
            .electoral_authority
            .as_ref()
            .is_some_and(|a| a.announced().is_some());
        if !announced && c.next_election.is_some_and(|d| d > soon) {
            c.next_election = Some(soon);
        }
    }
}
