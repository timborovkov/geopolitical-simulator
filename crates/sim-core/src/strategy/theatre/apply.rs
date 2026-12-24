//! Carries out theatre orders after `theatre_terms` has accepted them.
use super::super::views::{name, target_name};
use super::{orders::EXERCISE_STORES, *};

impl World {
    pub(in super::super) fn theatre_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &TheatreOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        match order {
            TheatreOrder::SetFrontOrder { front, order } => {
                let f = self.th().front(*front).expect("quoted front");
                let (_, side) = self.war_side(id, f.war)?;
                let title = f.name.clone();
                let fronts = &mut self.th_mut().fronts;
                let f = fronts.iter_mut().find(|f| f.id == *front).expect("front");
                f.orders[side] = *order;
                let text = order.map_or("follow the national stance", FrontOrder::label);
                self.event(id, false, format!("{title}: {}.", text.to_lowercase()));
            }
            TheatreOrder::SetAxis { front, province } => {
                self.set_axis(content, id, *front, province.as_deref());
            }
            TheatreOrder::AssignFormation { formation, post } => {
                let f = self.formation_mut(id, *formation);
                f.pinned = post.is_some();
                f.post = *post;
                let title = f.name.clone();
                self.post_formations();
                let text = quote.lines.first().cloned().unwrap_or_default();
                let text = if post.is_some() {
                    format!("{text}.")
                } else {
                    format!("{title} returns to the general staff.")
                };
                self.event(id, false, text);
            }
            TheatreOrder::Reorganise { formation, kind } => {
                self.strategy_spend(id, Account::Firms, quote.cash.0, "Army reform", false);
                let until = CampaignDay::new(self.day.units() + REFIT_DAYS);
                let f = self.formation_mut(id, *formation);
                f.kind = *kind;
                f.refit_until = Some(until);
                f.organisation = f.organisation.min(40);
                let title = f.name.clone();
                self.event(
                    id,
                    false,
                    format!("{title} becomes: {}.", kind.label().to_lowercase()),
                );
            }
            TheatreOrder::ReplaceCommander { formation } => {
                let command = self.command_mut(id);
                command.officers += 1;
                let next = Commander::appoint(id, command.officers, 5);
                let f = self.formation_mut(id, *formation);
                let text = format!("{} takes command of the {}.", next.name, f.name);
                f.commander = next;
                self.event(id, false, text);
            }
            TheatreOrder::Exercise => {
                self.strategy_spend(id, Account::Firms, quote.cash.0, "Military exercise", false);
                let day = self.day;
                let command = self.command_mut(id);
                command.exercised = Some(day);
                command.equipment = (command.equipment - EXERCISE_STORES).max(0);
                command.fuel = (command.fuel - EXERCISE_STORES).max(0);
                for f in &mut command.formations {
                    f.organisation = (f.organisation + 25).min(100);
                    f.commander.experience = (f.commander.experience + 4).min(100);
                }
                let wary: Vec<CountryId> = self
                    .st()
                    .nations
                    .keys()
                    .filter(|c| *c != id && self.st().opinion(id, c) < -20)
                    .cloned()
                    .collect();
                for c in wary {
                    self.st_mut().shift_opinion(id, &c, -2);
                }
                self.event(
                    id,
                    false,
                    "The great exercise ends. The forces are sharper.",
                );
            }
            TheatreOrder::SetProduction { level } => {
                self.set_production(id, *level);
                self.event(id, false, format!("Arms policy: {}.", level.label()));
            }
            TheatreOrder::StudyDoctrine { path } => {
                let (started, days) = (self.day, quote.days.expect("course length"));
                self.command_mut(id).course = Some(Course {
                    path: *path,
                    started,
                    ready: CampaignDay::new(started.units() + days),
                });
                self.event(
                    id,
                    false,
                    format!("The staff college takes up {}.", path.label()),
                );
            }
            TheatreOrder::Blockade { war, impose } => {
                let (w, side) = self.war_side(id, *war)?;
                let enemy = if side == 0 { &w.defender } else { &w.attacker }.clone();
                self.th_mut().rooms.get_mut(war).expect("war room").blockade[side] = *impose;
                if *impose {
                    self.shift_tension(3);
                }
                self.blockade_accounts();
                let text = format!(
                    "{} {} {}.",
                    name(content, id),
                    if *impose {
                        "blockades the ports of"
                    } else {
                        "lifts the blockade of"
                    },
                    name(content, &enemy)
                );
                self.world_news(&[id, &enemy], &text);
            }
            TheatreOrder::BuildCase { target } => self.prepare_case(content, id, target),
            TheatreOrder::Invade { target } => {
                self.defy_warnings(id, target);
                self.hands_off_tested(content, id, target);
                self.guarantees_tested(content, id, target);
                self.begin_campaign(content, id, target);
                self.org_invasion_answered(content, id, target);
            }
            TheatreOrder::SetCampaignPace { campaign, pace } => {
                let list = &mut self.th_mut().campaigns;
                let c = list
                    .iter_mut()
                    .find(|c| c.id == *campaign)
                    .expect("campaign");
                c.pace = *pace;
                let place = target_name(content, &c.target);
                let text = format!("Campaign in {place}: {} pace.", pace.label().to_lowercase());
                self.event(id, false, text);
            }
            TheatreOrder::Withdraw { campaign } => self.end_campaign(content, *campaign, false),
            TheatreOrder::SetGarrison { state, level } => {
                self.holding_mut(state).garrison = *level;
                self.territory_accounts(content, id);
                let place = target_name(content, state);
                let text = format!("Garrison in {place}: {}.", level.label().to_lowercase());
                self.event(id, false, text);
            }
            TheatreOrder::Integrate { state, on } => {
                self.holding_mut(state).integrating = *on;
                self.territory_accounts(content, id);
                let place = target_name(content, state);
                let verb = if *on { "begins" } else { "is paused" };
                self.event(id, false, format!("Integration of {place} {verb}."));
            }
            TheatreOrder::Release { state } => {
                self.free_state(content, state);
                if let Some(m) = self.st_mut().minors.get_mut(state) {
                    m.influence.insert(id.clone(), 25);
                    m.stability = (m.stability + 5).min(95);
                }
                self.nation_mut(id).gain_prestige(4);
                let others: Vec<CountryId> = self
                    .st()
                    .nations
                    .keys()
                    .filter(|c| *c != id)
                    .cloned()
                    .collect();
                for c in others {
                    self.st_mut().shift_opinion(id, &c, 4);
                }
                let text = format!(
                    "{} restores the independence of {}.",
                    name(content, id),
                    target_name(content, state)
                );
                self.world_news(&[id], &text);
            }
            TheatreOrder::MakeProtectorate { state } => {
                self.free_state(content, state);
                if let Some(m) = self.st_mut().minors.get_mut(state) {
                    m.influence.insert(id.clone(), 75);
                    m.sphere = Some(id.clone());
                    m.stability = (m.stability + 10).min(95);
                }
                let text = format!(
                    "{} becomes a protectorate of {}.",
                    target_name(content, state),
                    name(content, id)
                );
                self.world_news(&[id], &text);
            }
            TheatreOrder::Annex { state } => {
                let h = self.holding_mut(state);
                h.annexed = true;
                h.integrating = false;
                let h_weight = h.weight;
                let infamy = annexation_infamy(h_weight);
                let place = target_name(content, state);
                let alarm = annexation_alarm(h_weight);
                let title = format!("Annexation of {place}");
                self.theatre_infamy(id, infamy, &title);
                self.raise_alarm(content, id, state, alarm, &title);
                self.territory_accounts(content, id);
                let text = format!("{} annexes {place}.", name(content, id));
                self.world_news(&[id], &text);
            }
            TheatreOrder::OfferSettlement {
                war,
                demands,
                concessions,
            } => self.offer_settlement(
                content,
                id,
                *war,
                demands,
                concessions,
                quote.acceptance.as_ref(),
            ),
            TheatreOrder::AnswerSettlement { offer, accept } => {
                self.answer_settlement(content, *offer, *accept);
            }
            TheatreOrder::ProposeCeasefire { war } => {
                self.propose_ceasefire(content, id, *war, quote.acceptance.as_ref());
            }
            TheatreOrder::BreakCeasefire { war } => {
                let (_, side) = self.war_side(id, *war)?;
                self.end_ceasefire(content, *war, Some(side));
            }
            TheatreOrder::SeparatePeace { war, with } => {
                self.offer_separate(content, id, *war, with, quote.acceptance.as_ref());
            }
            TheatreOrder::BreakClause { clause } => self.break_clause(content, *clause, true),
            TheatreOrder::SignPeace { with } => {
                if quote.acceptance.as_ref().is_some_and(Acceptance::accepted) {
                    self.sign_final_peace(content, id, with);
                } else {
                    self.set_cooldown(id, with, 180);
                    let them = name(content, with);
                    self.event(
                        id,
                        false,
                        format!("{them} will not sign a final peace yet."),
                    );
                }
            }
            TheatreOrder::AnswerClash { clash, answer } => {
                self.answer_clash(content, *clash, *answer);
            }
            TheatreOrder::Strike { target, kind } => {
                self.launch_strike(content, id, target, *kind);
            }
            TheatreOrder::GuaranteeState { state } => {
                let until = CampaignDay::new(self.day.units() + GUARANTEE_DAYS);
                self.th_mut().guarantees.push(Guarantee {
                    guarantor: id.clone(),
                    state: state.clone(),
                    until,
                });
                let text = format!(
                    "{} guarantees the independence of {}.",
                    name(content, id),
                    target_name(content, state)
                );
                self.world_news(&[id], &text);
            }
            TheatreOrder::Defy { war } => {
                let (_, side) = self.war_side(id, *war)?;
                self.th_mut().rooms.get_mut(war).expect("room").defiant[side] = true;
                self.nation_mut(id).gain_prestige(-10);
                self.shift_tension(10);
                let text = format!(
                    "{} refuses to be stopped by the threat of nuclear war.",
                    name(content, id)
                );
                self.world_news(&[id], &text);
            }
            TheatreOrder::StandDown { war } => {
                let (_, side) = self.war_side(id, *war)?;
                self.th_mut().rooms.get_mut(war).expect("room").defiant[side] = false;
                self.nation_mut(id).gain_prestige(-4);
                self.shift_tension(-5);
                let text = format!("{} steps back from the brink.", name(content, id));
                self.world_news(&[id], &text);
            }
        }
        Ok(())
    }
    pub(super) fn set_production(&mut self, id: &CountryId, level: Production) {
        self.command_mut(id).production = level;
        let (cost, mood) = level.burden();
        let n = self.nation_mut(id);
        n.set_modifier("Arms production", EffectKind::Income, -cost);
        n.set_modifier("Arms production", EffectKind::PublicMood, mood);
    }
    pub(super) fn formation_mut(&mut self, id: &CountryId, formation: u32) -> &mut Formation {
        self.command_mut(id)
            .formations
            .iter_mut()
            .find(|f| f.id == formation)
            .expect("quoted formation")
    }
    pub(super) fn holding_mut(&mut self, code: &str) -> &mut Holding {
        self.th_mut()
            .holdings
            .get_mut(code)
            .expect("quoted holding")
    }
}
