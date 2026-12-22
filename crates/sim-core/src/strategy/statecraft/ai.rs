//! How governments the player does not control use statecraft. Every choice is an
//! ordinary order that passes the same quote as the player's.
use super::*;

/// The least time between two crises anywhere in the world.
pub(super) const QUIET_DAYS: u32 = 45;
/// The player is not confronted more often than this.
pub(super) const PLAYER_REST: u32 = 480;

pub(super) fn order(order: StatecraftOrder) -> StrategyAction {
    StrategyAction::Statecraft(order)
}
impl World {
    /// Once a month for each government the player does not control.
    pub(in crate::strategy) fn statecraft_ai(&mut self, content: &Content, id: &CountryId) {
        self.ai_treaties(content, id);
        self.ai_blocs(content, id);
        self.ai_council(content, id);
        self.ai_intelligence(content, id);
        self.ai_rivalry(content, id);
        self.ai_embassies(content, id);
        self.ai_alliances(content, id);
        self.ai_flashpoints(content, id);
        if self.ai_chance(id, "confront", 2 + self.assertiveness(content, id) / 7) {
            self.ai_confront(content, id, None);
        }
    }
    pub(super) fn spare_influence(&self, id: &CountryId) -> i32 {
        self.nation(id).influence / 100
    }
    pub(super) fn others(&self, id: &CountryId) -> Vec<CountryId> {
        self.countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect()
    }
    pub(super) fn ai_rivalry(&mut self, content: &Content, id: &CountryId) {
        let done: Option<CountryId> = self
            .sc()
            .rivals(id)
            .into_iter()
            .find(|r| self.st().opinion(id, r) > -10)
            .cloned();
        if let Some(target) = done
            && self.ai_chance(id, "bury", 25)
        {
            self.ai_order(content, id, order(StatecraftOrder::EndRivalry { target }));
        } else if self.spare_influence(id) >= 60 && self.ai_chance(id, "rival", 10) {
            let foe = self
                .others(id)
                .into_iter()
                .filter(|c| !self.sc().is_rival(id, c) && self.st().opinion(id, c) <= -45)
                .min_by_key(|c| self.st().opinion(id, c));
            if let Some(target) = foe {
                self.ai_order(
                    content,
                    id,
                    order(StatecraftOrder::DeclareRivalry { target }),
                );
            }
        }
    }

    // ---- Treaties ------------------------------------------------------------

    pub(super) fn ai_treaties(&mut self, content: &Content, id: &CountryId) {
        let day = self.day.units();
        let due = self
            .sc()
            .treaties
            .iter()
            .find(|t| {
                t.binds(id)
                    && !t.imposed
                    && t.expires.units() < day + RENEWAL_DAYS
                    && t.other(id) != &self.player
            })
            .cloned();
        if let Some(t) = due {
            let other = t.other(id).clone();
            let worth = t
                .receives(id)
                .iter()
                .map(|x| self.article_points(content, &other, id, x, false))
                .sum::<i32>()
                + t.gives(id)
                    .iter()
                    .map(|x| self.article_points(content, id, &other, x, true))
                    .sum::<i32>();
            let action = order(StatecraftOrder::RenewTreaty { treaty: t.id });
            let agreed = self
                .strategy_quote(content, id, &action)
                .is_ok_and(|q| q.acceptance.is_some_and(|a| a.accepted()));
            if worth + self.st().opinion(id, &other) / 5 >= 0 && agreed {
                self.ai_order(content, id, action);
                return;
            }
        }
        let held = self.sc().treaties.iter().filter(|t| t.binds(id)).count();
        if held >= 4
            || self.spare_influence(id) < 45
            || !self.ai_chance(id, "bargain", if held < 2 { 14 } else { 6 })
        {
            return;
        }
        // A few likely partners a month, never the whole world.
        let busy = |c: &CountryId| self.sc().treaties.iter().filter(|t| t.binds(c)).count() >= 5;
        let mut partners: Vec<(i32, CountryId)> = self
            .others(id)
            .into_iter()
            .filter(|c| {
                self.st().opinion(id, c) >= -5
                    && !busy(c)
                    && (c != &self.player
                        || self.sc().offers.is_empty() && self.ai_chance(id, "write", 70))
            })
            .map(|c| {
                let score = self.st().opinion(id, &c)
                    + self.roll(&format!("partner:{}:{}", id.0, c.0), 70)
                    - 25 * self.sc().treaties_between(id, &c).count() as i32
                    + if c == self.player { 25 } else { 0 };
                (score, c)
            })
            .collect();
        partners.sort_by(|a, b| b.cmp(a));
        for (_, partner) in partners.into_iter().take(3) {
            let Some(draft) = self.ai_draft(content, id, &partner) else {
                continue;
            };
            if self.ai_order(
                content,
                id,
                order(StatecraftOrder::ProposeTreaty {
                    target: partner,
                    draft,
                }),
            ) {
                return;
            }
        }
    }
    /// The most useful request that a fair price would buy.
    pub(super) fn ai_draft(
        &self,
        content: &Content,
        id: &CountryId,
        partner: &CountryId,
    ) -> Option<TreatyDraft> {
        let bare = |give: Vec<TreatyArticle>, want: Vec<TreatyArticle>| TreatyDraft {
            give,
            want,
            years: 5,
            favour: false,
        };
        self.treaty_legal(
            content,
            id,
            partner,
            &bare(vec![TreatyArticle::Favour], vec![]),
        )
        .ok()?;
        let mut wants: Vec<(i32, TreatyArticle)> = TreatyArticle::GENERAL
            .into_iter()
            .filter(|x| !matches!(x, TreatyArticle::Cash { size: 2.. }))
            .chain(self.contested_with(id, partner))
            .filter(|x| self.article_legal(content, partner, id, x).is_ok())
            .map(|x| {
                let taste = self.roll(&format!("taste:{}:{x:?}", id.0), 9);
                (
                    self.article_points(content, partner, id, &x, false) + taste,
                    x,
                )
            })
            .filter(|(v, _)| *v >= 6)
            .collect();
        wants.sort_by(|a, b| b.cmp(a));
        let offers: Vec<TreatyArticle> = TreatyArticle::GENERAL
            .into_iter()
            .filter(|x| {
                self.article_legal(content, id, partner, x).is_ok()
                    && self.article_points(content, id, partner, x, false) > 0
                    // Reform is conceded under pressure, never volunteered.
                    && *x != TreatyArticle::PoliticalReform
            })
            .collect();
        let mut best: Option<(i32, TreatyDraft)> = None;
        for (_, want) in wants.into_iter().take(3) {
            let price = offers
                .iter()
                .filter(|x| **x != want)
                .map(|x| bare(vec![x.clone()], vec![want.clone()]))
                .chain([bare(vec![], vec![want.clone()])]);
            for d in price {
                let gain = self.treaty_balance(content, id, partner, &d);
                if gain < 3 || best.as_ref().is_some_and(|b| b.0 >= gain) {
                    continue;
                }
                // The player gets drafts this cabinet would itself find fair.
                let margin = if partner == &self.player { -2 } else { 0 };
                if self.treaty_acceptance(content, id, partner, &d).score() >= margin {
                    best = Some((gain, d));
                }
            }
        }
        best.map(|(_, d)| d)
    }
    /// The regional state both sides want most, as articles worth asking for.
    pub(super) fn contested_with(&self, id: &CountryId, other: &CountryId) -> Vec<TreatyArticle> {
        self.st()
            .minors
            .keys()
            .map(|code| {
                (
                    self.share_in(id, code).min(self.share_in(other, code)),
                    code,
                )
            })
            .filter(|(v, code)| *v >= 12 && self.share_in(id, code) >= 25)
            .max()
            .map_or(vec![], |(_, code)| {
                vec![
                    TreatyArticle::NonInterference {
                        state: code.clone(),
                    },
                    TreatyArticle::SphereRecognition {
                        state: code.clone(),
                    },
                ]
            })
    }

    // ---- Blocs ---------------------------------------------------------------

    pub(super) fn ai_blocs(&mut self, content: &Content, id: &CountryId) {
        let influence = self.spare_influence(id);
        let led: Vec<PowerBloc> = self
            .sc()
            .blocs_of(id)
            .filter(|b| &b.leader == id)
            .cloned()
            .collect();
        for b in led {
            if b.principles.len() < 2 && b.cohesion >= SECOND_PRINCIPLE_AT + 10 && influence >= 90 {
                for p in BlocPrinciple::ALL {
                    if self.ai_chance(id, "charter", 12)
                        && self.ai_order(
                            content,
                            id,
                            order(StatecraftOrder::AdoptPrinciple {
                                bloc: b.id,
                                principle: *p,
                            }),
                        )
                    {
                        return;
                    }
                }
            }
            if b.cohesion < 60 && influence >= 60 && self.ai_chance(id, "summit", 40) {
                self.ai_order(
                    content,
                    id,
                    order(StatecraftOrder::HostSummit { bloc: b.id }),
                );
            }
            if influence >= 60 && b.members.len() < 6 && self.ai_chance(id, "invite", 6) {
                let mut best: Option<(i32, CountryId)> = None;
                for c in self.others(id) {
                    let score = self.bloc_appeal(content, &b, &c).score();
                    if !blocs::outside_founding_circle(&b, &c)
                        && self.bloc_join_legal(content, &c, b.id).is_ok()
                        && score >= 0
                        && self.bloc_welcome(content, &b, &c).accepted()
                        && best.as_ref().is_none_or(|x| score > x.0)
                        && (c != self.player || self.sc().offers.is_empty())
                    {
                        best = Some((score, c));
                    }
                }
                if let Some((_, target)) = best {
                    self.ai_order(
                        content,
                        id,
                        order(StatecraftOrder::InviteToBloc { bloc: b.id, target }),
                    );
                    return;
                }
            }
        }
        // Founding is a rare act of ambition.
        if influence >= 110
            && self.sc().blocs.len() < 7
            && self.nation(id).prestige >= 40
            && self.ai_chance(id, "found", 3)
        {
            let open = self.is_competitive(content, id);
            let wishes = if open {
                [
                    (BlocPrinciple::CustomsUnion, "Trade Partnership"),
                    (BlocPrinciple::CommonDefence, "Mutual Defence Pact"),
                    (
                        BlocPrinciple::OpenGovernment,
                        "Assembly of Free Governments",
                    ),
                ]
            } else {
                [
                    (BlocPrinciple::CommonFund, "Development Union"),
                    (BlocPrinciple::SharedIntelligence, "Security Dialogue"),
                    (BlocPrinciple::Sovereignty, "Non-Interference League"),
                ]
            };
            let (principle, noun) = wishes[self.roll(&format!("wish:{}", id.0), 3) as usize];
            let title = format!("{} {noun}", super::super::views::name(content, id));
            let partner = self
                .others(id)
                .into_iter()
                .filter(|c| c != &self.player)
                .max_by_key(|c| self.st().opinion(id, c));
            if let Some(partner) = partner {
                let action = order(StatecraftOrder::FoundBloc {
                    name: title.chars().take(40).collect(),
                    principle,
                    partner,
                });
                if self
                    .strategy_quote(content, id, &action)
                    .is_ok_and(|q| q.acceptance.is_some_and(|a| a.accepted()))
                {
                    self.ai_order(content, id, action);
                }
            }
        }
    }

    // ---- World council -------------------------------------------------------

    pub(super) fn ai_council(&mut self, content: &Content, id: &CountryId) {
        let own = self
            .sc()
            .docket
            .iter()
            .find(|m| m.sponsor.as_ref() == Some(id))
            .cloned();
        // Persuade the delegations that are nearest to changing their minds.
        if let Some(m) = own {
            let p = self.council_projection(content, &m);
            let mut swing: Vec<(i32, String)> = p
                .delegations
                .iter()
                .filter(|d| d.ballot != Ballot::Yes && d.voter != id.0 && d.voter != self.player.0)
                .map(|d| (d.reasons.score() + d.votes * 3, d.voter.clone()))
                .collect();
            swing.sort_by(|a, b| b.cmp(a));
            for (_, voter) in swing.into_iter().take(if p.passes { 1 } else { 3 }) {
                if self.spare_influence(id) < 35 {
                    break;
                }
                let favour = self.sc().esteem(id, &CountryId(voter.clone())).favours > 0;
                self.ai_order(
                    content,
                    id,
                    order(StatecraftOrder::Lobby {
                        motion: m.id,
                        voter,
                        support: true,
                        favour,
                    }),
                );
            }
            return;
        }
        // Whoever is under attack fights for abstentions.
        let against = self
            .sc()
            .docket
            .iter()
            .find(|m| m.motion.target() == Some(id))
            .cloned();
        if let Some(m) = against {
            let p = self.council_projection(content, &m);
            let voter = p
                .delegations
                .iter()
                .filter(|d| {
                    d.ballot == Ballot::Yes
                        && d.voter != self.player.0
                        && m.sponsor.as_ref().is_none_or(|s| s.0 != d.voter)
                })
                .min_by_key(|d| d.reasons.score())
                .map(|d| d.voter.clone());
            if let Some(voter) = voter.filter(|_| self.spare_influence(id) >= 25) {
                self.ai_order(
                    content,
                    id,
                    order(StatecraftOrder::Lobby {
                        motion: m.id,
                        voter,
                        support: false,
                        favour: false,
                    }),
                );
            }
            return;
        }
        if self.spare_influence(id) < 65 || !self.ai_chance(id, "motion", 14) {
            return;
        }
        let mut ideas: Vec<Motion> = vec![
            Motion::TradeRound,
            Motion::ClimateCompact,
            Motion::ArmsLimits,
        ];
        for c in self.others(id) {
            if self.st().opinion(id, &c) <= -20 && self.infamy(&c) >= 15 {
                ideas.push(Motion::Condemn { target: c.clone() });
                ideas.push(Motion::Sanctions { target: c });
            }
        }
        ideas.extend(
            self.st()
                .wars
                .iter()
                .map(|w| Motion::Ceasefire { war: w.id }),
        );
        let shaky = self
            .st()
            .minors
            .iter()
            .filter(|(_, m)| m.sphere.as_ref() == Some(id) && m.stability < 45)
            .min_by_key(|(code, m)| (m.stability, (*code).clone()))
            .map(|(code, _)| code.clone());
        if let Some(state) = shaky {
            ideas.push(Motion::Peacekeepers { state });
        }
        let regions: Vec<String> = content
            .strategy
            .as_ref()
            .expect("strategy rules")
            .regions
            .keys()
            .cloned()
            .collect();
        // A few spheres are worth asking the world to accept.
        let sphere = self
            .st()
            .minors
            .iter()
            .filter(|(_, m)| m.sphere.as_ref() == Some(id))
            .map(|(code, _)| {
                (
                    self.roll(&format!("recognise:{}:{code}", id.0), 1000),
                    code.clone(),
                )
            })
            .max();
        if let Some((_, state)) = sphere {
            ideas.push(Motion::Recognition { state });
        }
        ideas.push(Motion::AidProgramme {
            region: regions
                [self.roll(&format!("aid-region:{}", id.0), regions.len() as i32) as usize]
                .clone(),
        });
        let mut best: Option<(i32, Motion)> = None;
        for motion in ideas {
            let action = order(StatecraftOrder::TableMotion {
                motion: motion.clone(),
            });
            if self.strategy_quote(content, id, &action).is_err() {
                continue;
            }
            // Would this cabinet want it if somebody else had proposed it?
            let wish = self.council_stance(content, &motion, None, &id.0).score();
            let p = self.council_projection(content, &self.draft_motion(id, &motion));
            // Making a rival veto in public can be the whole point of a motion.
            let quarrel = motion.target().is_some();
            if wish < 6 || !quarrel && !p.vetoes.is_empty() || p.yes * 10 < p.no * 7 {
                continue;
            }
            let weight = match &motion {
                Motion::Condemn { .. } | Motion::Sanctions { .. } => 45,
                Motion::Ceasefire { .. } => 50,
                Motion::Peacekeepers { .. } | Motion::Recognition { .. } => 25,
                Motion::AidProgramme { .. } => -15,
                _ => 0,
            };
            let score = weight
                + wish
                + (p.yes - p.no) / 3
                + self.roll(&format!("idea:{}:{motion:?}", id.0), 25);
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, motion));
            }
        }
        if let Some((_, motion)) = best {
            self.ai_order(content, id, order(StatecraftOrder::TableMotion { motion }));
        }
    }

    // ---- Intelligence --------------------------------------------------------

    pub(super) fn ai_intelligence(&mut self, content: &Content, id: &CountryId) {
        let influence = self.spare_influence(id);
        // Alarm raises the guard; a quiet world lets it down again.
        let watch = self.counter_intelligence(id);
        let alarmed = self
            .sc()
            .incidents
            .iter()
            .filter(|i| &i.target == id && i.text.starts_with("Agents") && i.left < 0)
            .count() as i32;
        let base = if self.is_competitive(content, id) {
            1
        } else {
            2
        };
        let level = (base + alarmed).min(MAX_WATCH);
        if level != watch && influence >= 40 && self.ai_chance(id, "watch", 20) {
            self.ai_order(
                content,
                id,
                order(StatecraftOrder::SetCounterIntelligence { level }),
            );
        }
        let will = self.assertiveness(content, id);
        let mine: Vec<SpyNetwork> = self
            .sc()
            .networks
            .iter()
            .filter(|n| &n.owner == id)
            .cloned()
            .collect();
        for n in &mine {
            let opinion = self.st().opinion(id, &n.target);
            if opinion >= 45 {
                self.ai_order(
                    content,
                    id,
                    order(StatecraftOrder::CloseNetwork {
                        target: n.target.clone(),
                    }),
                );
                continue;
            }
            if influence < 60
                || n.strength < 45
                || !self.ai_chance(id, &format!("operate:{}", n.target.0), 6 + will / 8)
            {
                continue;
            }
            let hostile = opinion <= -30;
            let liked: &[OperationKind] = if hostile {
                &[
                    OperationKind::LeakScandal,
                    OperationKind::SupportMovement,
                    OperationKind::Sabotage,
                    OperationKind::StealTechnology,
                ]
            } else {
                &[
                    OperationKind::StealTechnology,
                    OperationKind::InfluencePolitics,
                ]
            };
            let kind = liked[self.roll(
                &format!("method:{}:{}", id.0, n.target.0),
                liked.len() as i32,
            ) as usize];
            let (chance, exposure) = self.operation_odds(id, &n.target, kind);
            if chance >= 45 && exposure <= 30 + will / 2 {
                self.ai_order(
                    content,
                    id,
                    order(StatecraftOrder::RunOperation {
                        target: n.target.clone(),
                        operation: kind,
                    }),
                );
                return;
            }
        }
        if mine.len() < 2 && influence >= 60 && self.ai_chance(id, "agents", 4 + will / 8) {
            let target = self
                .others(id)
                .into_iter()
                .filter(|c| self.network(id, c).is_none() && self.st().opinion(id, c) < 30)
                .max_by_key(|c| {
                    (
                        -self.st().opinion(id, c)
                            + (super::super::views::scale(content, c) / 60) as i32
                            + self.roll(&format!("spy:{}:{}", id.0, c.0), 40),
                        c.clone(),
                    )
                });
            if let Some(target) = target {
                self.ai_order(content, id, order(StatecraftOrder::BuildNetwork { target }));
            }
        }
    }
}
