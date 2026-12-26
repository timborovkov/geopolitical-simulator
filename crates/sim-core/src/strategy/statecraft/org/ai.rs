//! What other governments do with their memberships. Rarely, and within the rules.
use super::*;

fn order(o: OrgOrder) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::Organisation(o))
}
/// Organisations are often named after the place where they were founded.
pub(in crate::strategy) fn founding_city(code: &str) -> &'static str {
    match code {
        "BRA" => "Brasília",
        "CHN" => "Beijing",
        "CUB" => "Havana",
        "DEU" => "Berlin",
        "FRA" => "Paris",
        "GBR" => "London",
        "IND" => "New Delhi",
        "IRN" => "Tehran",
        "JPN" => "Tokyo",
        "MMR" => "Yangon",
        "PRK" => "Pyongyang",
        "RUS" => "Moscow",
        "SAU" => "Riyadh",
        "USA" => "Washington",
        "ZAF" => "Pretoria",
        _ => power_kit(code).map_or("New", |k| k.city),
    }
}
impl World {
    pub(in super::super) fn ai_orgs(&mut self, content: &Content, id: &CountryId) {
        let influence = self.spare_influence(id);
        if influence < 45 {
            return;
        }
        let me = id.0.clone();
        let mine: Vec<Organisation> = self
            .sc()
            .orgs
            .of(&me)
            .filter(|o| o.in_force() && o.member(&me).is_some_and(OrgMember::full))
            .cloned()
            .collect();
        for o in &mine {
            if o.chair.as_ref() == Some(&me)
                && o.cohesion < 60
                && influence >= 60
                && self.ai_chance(id, "org-summit", 30)
                && self.ai_order(content, id, order(OrgOrder::Summit { org: o.id }))
            {
                return;
            }
        }
        // Friends at the door are helped in, rivals' friends held off.
        if influence >= 60 && self.ai_chance(id, "org-speak", 5) && self.ai_org_speak(content, id) {
            return;
        }
        if influence >= 60 && !mine.is_empty() && self.ai_chance(id, "org-propose", 7) {
            let pick = self.roll(&format!("org-pick:{me}"), mine.len() as i32) as usize;
            if self.ai_org_propose(content, id, &mine[pick]) {
                return;
            }
        }
        if influence >= 60 && self.ai_chance(id, "org-apply", 5) && self.ai_org_apply(content, id) {
            return;
        }
        if influence >= 70 && self.ai_chance(id, "org-leave", 2) {
            for o in &mine {
                let score = self.org_appeal(content, o, &me).score();
                if o.key == "nam" || o.key == "oau" || score > -30 {
                    continue;
                }
                let route = *self.org_routes(content, id).last().expect("a route");
                if self.ai_order(content, id, order(OrgOrder::Leave { org: o.id, route })) {
                    return;
                }
            }
        }
        // Founding is a rare act of ambition.
        if influence >= 110 && self.nation(id).prestige >= 40 && self.ai_chance(id, "org-found", 1)
        {
            self.ai_org_found(content, id);
        }
    }
    fn ai_org_speak(&mut self, content: &Content, id: &CountryId) -> bool {
        let mut best: Option<(i32, OrgOrder)> = None;
        for o in &self.sc().orgs.list {
            let member = o.active(&id.0);
            for c in &o.candidates {
                if c.code == id.0 || c.backers.contains(id) || c.opponents.contains(id) {
                    continue;
                }
                let regard = self.org_regard(content, &id.0, &c.code);
                let friends = self
                    .org_powers(o)
                    .iter()
                    .map(|p| self.st().opinion(id, p))
                    .sum::<i32>();
                let alien = !member
                    && o.has(OrgArticle::DefenceClause)
                    && friends < 20 * self.org_powers(o).len() as i32;
                let support = if alien && regard >= 25 {
                    false
                } else if member && regard >= 30 {
                    true
                } else {
                    continue;
                };
                if best.as_ref().is_none_or(|b| regard > b.0) {
                    best = Some((
                        regard,
                        OrgOrder::Speak {
                            org: o.id,
                            code: c.code.clone(),
                            support,
                        },
                    ));
                }
            }
        }
        best.is_some_and(|(_, o)| self.ai_order(content, id, order(o)))
    }
    fn ai_org_propose(&mut self, content: &Content, id: &CountryId, o: &Organisation) -> bool {
        let mut ideas: Vec<OrgMotionKind> = vec![];
        let eager = self.org_eagerness(o, &id.0);
        if o.has(OrgArticle::ProductionQuotas) {
            let price = self.st().industry.prices[Good::Oil.index()];
            if price < 8_500 && o.quota < 3 {
                ideas.push(OrgMotionKind::Quota { cut: o.quota + 1 });
            } else if price > 14_000 && o.quota > 0 {
                ideas.push(OrgMotionKind::Quota { cut: o.quota - 1 });
            }
        }
        if o.has(OrgArticle::Consultation) {
            let bad = self
                .others(id)
                .into_iter()
                .filter(|t| {
                    self.st().opinion(id, t) <= -35
                        && self.infamy(t) >= CONTAINMENT_AT
                        && (self.st().wars.iter().any(|w| &w.attacker == t)
                            || self.th().campaigns.iter().any(|c| &c.actor == t))
                })
                .max_by_key(|t| self.infamy(t));
            if let Some(target) = bad {
                ideas.push(OrgMotionKind::Sanction { target });
            }
        }
        if eager >= 2 && o.key != "nafta" {
            let (step, bar) = self.org_next_step(content, o);
            if bar.is_ok() && o.integration() >= 1 {
                ideas.push(step.map_or(OrgMotionKind::Federate, |article| {
                    OrgMotionKind::AddArticle { article }
                }));
            } else if o.key == "own" || o.members.len() <= 20 {
                // Shared dangers put shared answers on the table.
                let sick = self.fever_scare();
                let hot = self.carbon_score(id) >= 12;
                for article in [
                    OrgArticle::HealthService,
                    OrgArticle::ClimateTreaty,
                    OrgArticle::Court,
                    OrgArticle::DevelopmentBank,
                    OrgArticle::Consultation,
                ] {
                    let fits = article != OrgArticle::Court
                        || o.has(OrgArticle::FreeTrade)
                        || o.has(OrgArticle::HumanRights);
                    let fits = match article {
                        OrgArticle::HealthService => sick,
                        OrgArticle::ClimateTreaty => hot,
                        _ => fits,
                    };
                    if fits
                        && !article.strange_to(o.field)
                        && self.org_article_legal(content, o, article).is_ok()
                    {
                        ideas.push(OrgMotionKind::AddArticle { article });
                        break;
                    }
                }
            }
        }
        // A closed circle opens to one more big economy now and then.
        if o.scope == OrgScope::Invited && self.ai_chance(id, "org-widen", 6) {
            let guest = self
                .others(id)
                .into_iter()
                .filter(|c| c != &self.player && self.st().opinion(id, c) >= 20)
                .filter(|c| self.org_join_legal(content, o, &c.0, true).is_ok())
                .max_by_key(|c| self.org_mass(content, &c.0));
            if let Some(guest) = guest {
                let kind = OrgMotionKind::Admit {
                    code: guest.0.clone(),
                };
                let invite = OrgOrder::Invite {
                    org: o.id,
                    code: guest.0,
                };
                if self
                    .org_trial_tally(content, o, kind, Some(id.0.clone()))
                    .passes
                    && self.ai_order(content, id, order(invite))
                {
                    return true;
                }
            }
        }
        for motion in ideas {
            // Nobody spends goodwill on a lost cause.
            let hope = self.org_motion_legal(content, o, &motion).is_ok()
                && self
                    .org_trial_tally(content, o, motion.clone(), Some(id.0.clone()))
                    .passes;
            if hope && self.ai_order(content, id, order(OrgOrder::Propose { org: o.id, motion })) {
                return true;
            }
        }
        false
    }
    fn ai_org_apply(&mut self, content: &Content, id: &CountryId) -> bool {
        let mut best: Option<(i32, u64)> = None;
        for o in self.sc().orgs.list.iter().filter(|o| o.in_force()) {
            if self.org_join_legal(content, o, &id.0, false).is_err() {
                continue;
            }
            let score = self.org_appeal(content, o, &id.0).score();
            let kind = if o.light() {
                OrgMotionKind::Admit { code: id.0.clone() }
            } else {
                OrgMotionKind::OpenTalks { code: id.0.clone() }
            };
            if score >= 12
                && best.is_none_or(|b| score > b.0)
                && self.org_trial_tally(content, o, kind, None).passes
            {
                best = Some((score, o.id));
            }
        }
        best.is_some_and(|(_, org)| self.ai_order(content, id, order(OrgOrder::Apply { org })))
    }
    fn ai_org_found(&mut self, content: &Content, id: &CountryId) {
        let me = &id.0;
        let own = |o: &&Organisation| o.key == "own";
        if self.sc().orgs.list.iter().filter(own).count() >= 3
            || self
                .sc()
                .orgs
                .list
                .iter()
                .any(|o| o.key == "own" && o.chair.as_ref() == Some(me))
        {
            return;
        }
        let open = self.is_competitive(content, id);
        use OrgArticle as A;
        let wishes = if open {
            [
                (
                    OrgField::Economic,
                    vec![A::Consultation, A::FreeTrade],
                    "Trade Partnership",
                    OrgEmblem::Bridge,
                ),
                (
                    OrgField::Political,
                    vec![A::Consultation, A::HumanRights],
                    "Assembly of Free Governments",
                    OrgEmblem::Lantern,
                ),
                (
                    OrgField::Economic,
                    vec![A::DevelopmentBank],
                    "Development Union",
                    OrgEmblem::Wheat,
                ),
            ]
        } else {
            [
                (
                    OrgField::Economic,
                    vec![A::Consultation, A::DevelopmentBank],
                    "Development Union",
                    OrgEmblem::Wheat,
                ),
                (
                    OrgField::Security,
                    vec![A::Consultation, A::SharedIntelligence],
                    "Security Dialogue",
                    OrgEmblem::Gate,
                ),
                (
                    OrgField::Political,
                    vec![A::NonInterference],
                    "Non-Interference League",
                    OrgEmblem::Anchor,
                ),
            ]
        };
        let (field, charter, noun, emblem) =
            wishes[self.roll(&format!("org-wish:{me}"), 3) as usize].clone();
        // At home in its own part of the world, or a hand-picked circle.
        let near: Vec<OrgScope> = OrgScope::ALL
            .iter()
            .copied()
            .filter(|s| s.regional() && data::in_scope(content, *s, me))
            .collect();
        let pick = self.roll(&format!("org-place:{me}"), near.len() as i32 + 1) as usize;
        let scope = near.get(pick).copied().unwrap_or(OrgScope::Invited);
        let mut draft = OrgDraft {
            name: format!("{} {noun}", founding_city(me)),
            purpose: String::new(),
            field,
            emblem,
            scope,
            charter,
            rule: if open {
                OrgRule::Qualified
            } else {
                OrgRule::Unanimity
            },
            dues: 0,
            founders: vec![],
        };
        let mut asked: Vec<(i32, String)> = self
            .others(id)
            .into_iter()
            .filter(|c| c != &self.player)
            .map(|c| c.0)
            .chain(
                (self.st().minors.keys())
                    .filter(|c| !self.is_dual(c))
                    .cloned(),
            )
            .filter(|c| scope == OrgScope::Invited || data::in_scope(content, scope, c))
            .filter(|c| self.org_regard(content, me, c) >= 25)
            .filter(|c| self.org_founder_bar(content, &draft, c).is_ok())
            .map(|c| (self.org_founder_answer(content, &draft, id, &c).score(), c))
            .filter(|(s, _)| *s >= 0)
            .collect();
        asked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        draft.founders = asked.into_iter().take(6).map(|a| a.1).collect();
        if draft.founders.len() >= 2 {
            self.ai_order(content, id, order(OrgOrder::Found { draft }));
        }
    }
}
