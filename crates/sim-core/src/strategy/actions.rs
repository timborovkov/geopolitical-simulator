//! Applying validated strategic orders.
use super::views::{name, target_name};
use super::*;

/// Influence charged when another government turns an offer down.
const REFUSED_OFFER: i32 = 5;

impl World {
    /// Pay from uncommitted national cash and keep the budget book reconciled.
    pub(super) fn strategy_spend(
        &mut self,
        id: &CountryId,
        to: Account,
        amount: i64,
        reason: &str,
        capital: bool,
    ) -> i64 {
        let paid = self.pay(id, Account::Treasury, to, amount, reason);
        let budget = &mut self.countries.get_mut(id).expect("country").budget;
        if capital {
            budget.capital.0 += paid;
        } else {
            budget.payments.0 += paid;
        }
        paid
    }
    pub(super) fn strategy_receive(&mut self, id: &CountryId, amount: i64, reason: &str) -> i64 {
        let paid = self.pay(id, Account::External, Account::Treasury, amount, reason);
        self.countries
            .get_mut(id)
            .expect("country")
            .budget
            .revenue
            .0 += paid;
        paid
    }
    pub(super) fn shift_approval(&mut self, id: &CountryId, by: i32) {
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.approval = (c.approval + by).clamp(0, 100);
        for h in &mut c.households {
            h.approval = (h.approval + by).clamp(0, 100);
        }
    }
    pub(super) fn shift_tension(&mut self, by: i32) {
        let state = self.st_mut();
        // An anxious world is harder to frighten further; the last step stays open to
        // events that would shock anyone.
        let by = if (1..20).contains(&by) && state.tension >= 45 {
            (by * (100 - state.tension) / 55).max(1)
        } else {
            by
        };
        state.tension = (state.tension + by).clamp(0, 100);
    }
    pub(super) fn apply_effects(
        &mut self,
        content: &Content,
        id: &CountryId,
        effects: &[Effect],
        source: &str,
    ) {
        use EffectKind as E;
        for e in effects {
            let v = e.amount;
            match e.kind {
                E::Approval => self.shift_approval(id, v),
                E::EliteSupport => {
                    let c = &mut **self.countries.get_mut(id).expect("country");
                    c.elite_support = (c.elite_support + v).clamp(0, 100);
                }
                E::LegislativeSupport => {
                    let c = &mut **self.countries.get_mut(id).expect("country");
                    c.legislative_support = (c.legislative_support + v).clamp(0, 100);
                }
                E::Administration | E::EnergyCapacity | E::FoodCapacity => {
                    let c = &mut **self.countries.get_mut(id).expect("country");
                    let (field, level) = match e.kind {
                        E::Administration => ("administration", &mut c.administration),
                        E::EnergyCapacity => ("energy_capacity", &mut c.energy_capacity),
                        _ => ("food_capacity", &mut c.food_capacity),
                    };
                    let ceiling = if e.kind == E::Administration {
                        100
                    } else {
                        // Programmes already above 200 keep what they built.
                        (*level).max(200)
                    };
                    *level = (*level + v).clamp(1, ceiling);
                    let change = CapacityChange {
                        day: self.day,
                        before: self.next_command,
                        field: field.into(),
                        after: *level,
                    };
                    self.nation_mut(id).capacity_changes.push(change);
                }
                E::Cash => {
                    let amount = self.bps(content, id, v);
                    if amount >= 0 {
                        self.strategy_receive(id, amount, source);
                    } else {
                        self.strategy_spend(id, Account::Firms, -amount, source, false);
                    }
                }
                E::Influence => self.nation_mut(id).gain_influence(v * 100),
                E::Prestige => self.nation_mut(id).gain_prestige(v),
                E::Tension => self.shift_tension(v),
                E::Readiness => {
                    let n = self.nation_mut(id);
                    n.readiness = (n.readiness + v).clamp(0, 100);
                }
                E::Army | E::Navy | E::Air => {
                    let branch = match e.kind {
                        E::Army => Branch::Army,
                        E::Navy => Branch::Navy,
                        _ => Branch::Air,
                    };
                    let force = self.nation_mut(id).force_mut(branch);
                    let change = (*force * v.abs() + 50) / 100;
                    let change = change.max(1) * v.signum();
                    *force = (*force + change).clamp(0, 999);
                }
                E::Opinion => {
                    let targets: Vec<CountryId> = match e.target.as_deref() {
                        Some("all") => self.countries.keys().cloned().collect(),
                        Some(t) => vec![CountryId(t.into())],
                        None => vec![],
                    };
                    for t in targets.iter().filter(|t| *t != id) {
                        self.st_mut().shift_opinion(id, t, v);
                    }
                }
                E::RegionInfluence => {
                    let codes: Vec<String> = content
                        .strategy
                        .as_ref()
                        .expect("strategy rules")
                        .minors
                        .iter()
                        .filter(|m| Some(&m.region) == e.target.as_ref())
                        .map(|m| m.code.clone())
                        .collect();
                    for code in codes {
                        if let Some(m) = self.st_mut().minors.get_mut(&code) {
                            m.gain(id, v);
                        }
                    }
                }
                _ => {
                    let until = e
                        .days
                        .map(|d| CampaignDay::new(self.day.units().saturating_add(d)));
                    let mut change = Modifier {
                        kind: e.kind,
                        amount: v,
                        until,
                        source: source.into(),
                        growing_to: None,
                    };
                    // A passing windfall is felt at once; a lasting change has to settle in.
                    if e.days.is_none_or(|d| d >= 720) {
                        change.settle_in();
                    }
                    self.nation_mut(id).modifiers.push(change);
                }
            }
        }
    }
    pub(super) fn sign_pact(&mut self, x: &CountryId, y: &CountryId, pact: Pact) {
        let r = self.st_mut().relation_mut(x, y);
        if !r.pacts.contains(&pact) {
            r.pacts.push(pact);
        }
        if pact == Pact::Alliance {
            r.pacts.retain(|p| *p != Pact::Nonaggression);
        }
        r.pacts.sort();
        r.opinion = (r.opinion + 5).min(100);
    }
    pub(super) fn set_cooldown(&mut self, x: &CountryId, y: &CountryId, days: u32) {
        let until = CampaignDay::new(self.day.units() + days);
        self.st_mut().relation_mut(x, y).cooldown_until = Some(until);
    }

    pub(crate) fn apply_strategy(
        &mut self,
        content: &Content,
        id: &CountryId,
        action: &StrategyAction,
    ) -> Result<(), String> {
        let quote = self.strategy_quote(content, id, action)?;
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let influence = if refused {
            quote.influence.min(REFUSED_OFFER)
        } else {
            quote.influence
        };
        self.nation_mut(id).influence -= influence * 100;
        let me = name(content, id);
        let player = self.player.clone();
        match action {
            StrategyAction::Politics(order) => self.politics_apply(content, id, order, &quote)?,
            StrategyAction::Industry(order) => self.industry_apply(content, id, order, &quote)?,
            StrategyAction::Statecraft(order) => {
                self.statecraft_apply(content, id, order, &quote)?
            }
            StrategyAction::Theatre(order) => self.theatre_apply(content, id, order, &quote)?,
            StrategyAction::Trade(order) => self.trade_apply(content, id, order, &quote)?,
            StrategyAction::Finance(order) => self.finance_apply(content, id, order, &quote)?,
            StrategyAction::Nuclear(order) => self.nuclear_apply(content, id, order, &quote)?,
            StrategyAction::Province(order) => self.province_apply(content, id, order, &quote)?,
            StrategyAction::Route(order) => self.route_apply(content, id, order, &quote)?,
            StrategyAction::Shock(order) => self.shock_apply(content, id, order, &quote)?,
            StrategyAction::Population(order) => self.population_apply(content, id, order)?,
            StrategyAction::Economy(order) => self.economy_apply(id, order, &quote)?,
            StrategyAction::Union(order) => self.union_apply(content, id, order, &quote)?,
            StrategyAction::Rebellion(order) => self.rebel_apply(content, id, order, &quote)?,
            StrategyAction::Charter(order) => self.charter_apply(content, id, order, &quote)?,
            StrategyAction::SelfRule(order) => self.self_rule_apply(content, id, order, &quote)?,
            StrategyAction::Configure {
                difficulty,
                ambition,
            } => {
                let state = self.st_mut();
                state.difficulty = *difficulty;
                if state.ambition != *ambition {
                    state.ambition = *ambition;
                    state.ambition_days = 0;
                }
                self.event(
                    id,
                    false,
                    format!(
                        "Grand ambition: {}. Difficulty: {}.",
                        ambition.label(),
                        difficulty.label()
                    ),
                );
            }
            StrategyAction::TakeOver { country } => self.take_over(content, country),
            StrategyAction::Cheat(order) => self.cheat_apply(content, id, order),
            StrategyAction::StartAgenda { agenda } => {
                let focus = agenda.clone();
                self.focus_apply(content, id, &FocusOrder::Start { focus }, &quote);
            }
            StrategyAction::Focus(order) => self.focus_apply(content, id, order, &quote),
            StrategyAction::ResolveDecision { decision, option } => {
                self.resolve_decision(content, *decision, *option, false);
            }
            StrategyAction::AssignEnvoy { target } => {
                let since = self.day;
                self.nation_mut(id).envoys.push(Envoy {
                    target: target.clone(),
                    since,
                });
                self.event(
                    id,
                    false,
                    format!("Envoy posted to {}.", target_name(content, target)),
                );
            }
            StrategyAction::RecallEnvoy { target } => {
                self.nation_mut(id).envoys.retain(|e| &e.target != target);
                self.event(
                    id,
                    false,
                    format!("Envoy recalled from {}.", target_name(content, target)),
                );
            }
            StrategyAction::ProposePact { target, pact } => {
                let them = name(content, target);
                if *pact == Pact::Sanctions {
                    let (reason, _) = self.best_sanction_reason(content, id, target);
                    let demand = self
                        .sanction_demands(content, id, target, reason)
                        .into_iter()
                        .next()
                        .unwrap_or(SanctionDemand::Contain);
                    let plan = SanctionsPlan::full(reason, demand);
                    self.impose_sanctions(content, id, target, &plan, None);
                } else if target == &player {
                    let expires = CampaignDay::new(self.day.units() + PROPOSAL_DAYS);
                    let state = self.st_mut();
                    let proposal = state.allocate();
                    state.proposals.push(Proposal {
                        id: proposal,
                        from: id.clone(),
                        kind: ProposalKind::Pact(*pact),
                        expires,
                    });
                    self.set_cooldown(id, target, 360);
                    self.event(id, false, format!("{} offered to {them}.", pact.label()));
                    self.event(
                        target,
                        true,
                        format!(
                            "{me} proposes: {}. The offer stands until {}.",
                            pact.label().to_lowercase(),
                            spelled(expires)
                        ),
                    );
                } else if refused {
                    self.set_cooldown(id, target, 60);
                    let reason = worst_reason(quote.acceptance.as_ref());
                    self.event(
                        id,
                        false,
                        format!(
                            "{them} turns down the {}: {reason}.",
                            pact.label().to_lowercase()
                        ),
                    );
                } else {
                    self.sign_pact(id, target, *pact);
                    self.event(id, false, format!("{} signed with {them}.", pact.label()));
                    self.event(target, false, format!("{} signed with {me}.", pact.label()));
                }
            }
            StrategyAction::BreakPact {
                target,
                pact: Pact::Sanctions,
            } => self.lift_sanctions(content, id, target),
            StrategyAction::BreakPact { target, pact } => {
                let them = name(content, target);
                let truce = CampaignDay::new(self.day.units() + 180);
                let state = self.st_mut();
                let r = state.relation_mut(id, target);
                r.pacts.retain(|p| p != pact);
                let shift = match pact {
                    Pact::Alliance => -30,
                    Pact::Nonaggression => {
                        r.truce_until = Some(r.truce_until.map_or(truce, |t| t.max(truce)));
                        -15
                    }
                    Pact::Trade | Pact::Sanctions => -15,
                };
                r.opinion = (r.opinion + shift).clamp(-100, 100);
                if *pact == Pact::Alliance {
                    self.nation_mut(id).gain_prestige(-10);
                }
                let label = pact.label().to_lowercase();
                let own = format!("You end the {label} with {them}.");
                let foreign = format!("{me} ends the {label} with you.");
                self.event(id, false, own);
                self.event(target, target == &player, foreign);
            }
            StrategyAction::Respond { proposal, accept } => {
                self.answer_proposal(content, *proposal, *accept, false);
            }
            StrategyAction::Denounce { target } => {
                let them = name(content, target);
                let critics: Vec<_> = self
                    .countries
                    .keys()
                    .filter(|c| *c != id && *c != target && self.st().opinion(c, target) <= -20)
                    .cloned()
                    .collect();
                let state = self.st_mut();
                state.shift_opinion(id, target, -15);
                for c in &critics {
                    state.shift_opinion(id, c, 3);
                }
                self.nation_mut(target).gain_prestige(-2);
                self.shift_tension(1);
                self.set_cooldown(id, target, 90);
                self.event(id, false, format!("You denounce {them} before the world."));
                self.event(target, false, format!("{me} denounces your government."));
            }
            StrategyAction::SendAid { target } => {
                let them = name(content, target);
                let opinion = self.aid_opinion(content, id, target);
                let paid = self.strategy_spend(
                    id,
                    Account::External,
                    quote.cash.0,
                    "Foreign aid sent",
                    false,
                );
                let received = self.strategy_receive(target, paid, "Foreign aid received");
                self.st_mut().shift_opinion(id, target, opinion);
                self.nation_mut(id).gain_prestige(1);
                self.set_cooldown(id, target, 60);
                self.event(
                    id,
                    false,
                    format!("{} in aid sent to {them}.", money_text(paid)),
                );
                self.event(
                    target,
                    false,
                    format!("{me} sends {} in aid.", money_text(received)),
                );
            }
            StrategyAction::Destabilise { target } => {
                let them = name(content, target);
                let exposed = self.roll(&format!("covert:{}:{}", id.0, target.0), 100)
                    < self.exposure_chance(id, target);
                self.shift_approval(target, -6);
                let c = &mut **self.countries.get_mut(target).expect("country");
                c.elite_support = (c.elite_support - 5).clamp(0, 100);
                self.set_cooldown(id, target, 90);
                if exposed {
                    self.covert_exposed(id, target);
                    self.st_mut().shift_opinion(id, target, -25);
                    self.nation_mut(id).gain_prestige(-4);
                    self.shift_tension(2);
                    self.event(
                        id,
                        false,
                        format!("Unrest spreads in {them}, and your agents are caught."),
                    );
                    self.event(
                        target,
                        target == &player,
                        format!("Agents of {me} are caught stirring unrest."),
                    );
                } else {
                    self.event(
                        id,
                        false,
                        format!("Unrest spreads in {them}. Your part in it is not discovered."),
                    );
                    self.event(
                        target,
                        false,
                        "Protests break out. The police suspect that money from abroad paid for them.",
                    );
                }
            }
            StrategyAction::Recruit { branch } => {
                self.strategy_spend(id, Account::Firms, quote.cash.0, "Force expansion", true);
                let started = self.day;
                let days = quote.days.unwrap_or(90);
                self.nation_mut(id).recruits.push(Recruit {
                    branch: *branch,
                    points: RECRUIT_POINTS,
                    started,
                    ready: CampaignDay::new(started.units() + days),
                });
                self.event(
                    id,
                    false,
                    format!(
                        "{} expansion ordered: +{RECRUIT_POINTS} strength in {days} days.",
                        branch.label()
                    ),
                );
            }
            StrategyAction::Mobilise { level } => {
                let before = self.nation(id).mobilisation;
                self.nation_mut(id).mobilisation = *level;
                if *level > before {
                    self.shift_tension(if *level == Mobilisation::Mobilised {
                        2
                    } else {
                        1
                    });
                }
                self.event(
                    id,
                    false,
                    format!("Armed forces moved to {}.", level.label().to_lowercase()),
                );
            }
            StrategyAction::SetStance { stance } => {
                self.nation_mut(id).stance = *stance;
                self.event(id, false, format!("Military stance: {}.", stance.label()));
            }
            StrategyAction::DeclareWar { target, goal } => {
                self.start_war(content, id, target, *goal);
            }
            StrategyAction::LaunchOffensive { war } => {
                let w = self
                    .st_mut()
                    .wars
                    .iter_mut()
                    .find(|w| w.id == *war)
                    .expect("quoted war");
                w.offensives.push(id.clone());
                self.event(
                    id,
                    false,
                    "Offensive ordered for the next weekly engagement.",
                );
            }
            StrategyAction::SeekPeace { war, terms } => {
                self.seek_peace(content, id, *war, *terms, quote.acceptance.as_ref());
            }
            StrategyAction::Develop { target } => {
                let share = self.deal_share(content, id, target);
                self.strategy_spend(
                    id,
                    Account::External,
                    quote.cash.0,
                    "Development deals abroad",
                    false,
                );
                let next = CampaignDay::new(self.day.units() + DEAL_DAYS);
                let minor = self
                    .st_mut()
                    .minors
                    .get_mut(target)
                    .expect("regional state");
                minor.gain(id, share);
                minor.stability = (minor.stability + DEAL_STABILITY).min(95);
                minor.next_deal.insert(id.clone(), next);
                let patron = minor.sphere.clone().filter(|o| o != id);
                let place = target_name(content, target);
                if let Some(owner) = patron {
                    self.st_mut().shift_opinion(id, &owner, -5);
                    self.event(
                        &owner,
                        owner == player,
                        format!("{me} signs a development deal in {place}, inside your sphere: +{share} share for them."),
                    );
                }
                self.event(
                    id,
                    false,
                    format!("Development deal signed in {place}: +{share} share."),
                );
                self.review_spheres(content);
            }
            StrategyAction::Intervene { target } => {
                self.strategy_spend(
                    id,
                    Account::Firms,
                    quote.cash.0,
                    "Overseas intervention",
                    false,
                );
                let chance = self.intervention_chance(content, id, target);
                let started = self.day;
                self.st_mut().interventions.push(Intervention {
                    actor: id.clone(),
                    target: target.clone(),
                    started,
                    ready: CampaignDay::new(started.units() + 120),
                    chance,
                });
                self.shift_tension(2);
                let place = target_name(content, target);
                self.event(
                    id,
                    false,
                    format!("Intervention begins in {place}; {chance}% chance of success."),
                );
                if id != &player {
                    self.event(
                        &player,
                        false,
                        format!("World news: {me} intervenes in {place}."),
                    );
                }
            }
        }
        self.statecraft_witness(content, id, action, refused);
        // Only orders that close trade further carry a price in influence.
        self.trade_witness(content, id, action, quote.influence > 0);
        self.settle_provinces();
        Ok(())
    }
    /// Apply a decision option; the budget only pays what is actually available.
    pub(super) fn resolve_decision(
        &mut self,
        content: &Content,
        decision: u64,
        option: usize,
        lapsed: bool,
    ) {
        let id = self.player.clone();
        let state = self.st_mut();
        let Some(index) = state.decisions.iter().position(|d| d.id == decision) else {
            return;
        };
        let pending = state.decisions.remove(index);
        if is_shock_card(&pending.event) {
            return self.resolve_shock(content, &pending.event, option, lapsed);
        }
        if is_story(&pending.event) {
            return self.resolve_story(content, &pending.event, option, lapsed);
        }
        let Some(event) = content
            .strategy
            .as_ref()
            .and_then(|s| s.event(&pending.event))
        else {
            return;
        };
        let Some(chosen) = event.options.get(option) else {
            return;
        };
        // An accepted order already paid its influence through the quote.
        let effects: Vec<Effect> = chosen
            .effects
            .iter()
            .filter(|e| lapsed || e.kind != EffectKind::Influence || e.amount >= 0)
            .cloned()
            .collect();
        let title = self.occasion_words(content, &id, event).0;
        let answer = answer_words(event, option).0;
        self.apply_effects(content, &id, &effects, &title);
        let summary = chosen
            .effects
            .iter()
            .filter(|e| e.amount != 0)
            .map(|e| self.effect_text(content, &id, e))
            .collect::<Vec<_>>()
            .join(", ");
        self.event(
            &id,
            false,
            if lapsed {
                format!("{title}: no answer came, so your staff chose \"{answer}\" ({summary}).")
            } else {
                format!("{title}: \"{answer}\" ({summary}).")
            },
        );
    }
    /// Carry out the player's answer, or the consequences of silence.
    pub(super) fn answer_proposal(
        &mut self,
        content: &Content,
        proposal: u64,
        accept: bool,
        lapsed: bool,
    ) {
        let id = self.player.clone();
        let state = self.st_mut();
        let Some(index) = state.proposals.iter().position(|p| p.id == proposal) else {
            return;
        };
        let p = state.proposals.remove(index);
        let them = name(content, &p.from);
        match (p.kind, accept) {
            (ProposalKind::Pact(pact), true) => {
                let state = self.st();
                if state.at_war(&id, &p.from)
                    || state.has_pact(&id, &p.from, Pact::Sanctions)
                    || pact == Pact::Alliance
                        && (state.nations[&id].overlord.is_some()
                            || state.nations[&p.from].overlord.is_some())
                {
                    self.event(
                        &id,
                        false,
                        format!("Events have overtaken the offer from {them}."),
                    );
                    return;
                }
                self.sign_pact(&id, &p.from, pact);
                self.event(&id, false, format!("{} signed with {them}.", pact.label()));
                let me = name(content, &id);
                self.event(
                    &p.from,
                    false,
                    format!("{} signed with {me}.", pact.label()),
                );
            }
            (ProposalKind::Pact(pact), false) => {
                if !lapsed {
                    self.st_mut().shift_opinion(&id, &p.from, -3);
                }
                self.event(
                    &id,
                    false,
                    format!(
                        "The {} offered by {them} {}.",
                        pact.label().to_lowercase(),
                        if lapsed { "lapses" } else { "is declined" }
                    ),
                );
            }
            (ProposalKind::CallToArms { war }, true) => {
                self.call_answered(&p.from, &id, true);
                self.nation_mut(&id).gain_prestige(5);
                let attacking = self.called_to_attack(&p.from, war);
                self.join_war(content, war, &id, attacking);
            }
            (ProposalKind::CallToArms { war }, false) if self.called_to_attack(&p.from, war) => {
                self.refuse_to_attack(content, &p.from);
            }
            (ProposalKind::CallToArms { .. }, false) => {
                self.call_answered(&p.from, &id, false);
                self.nation_mut(&id).gain_prestige(-12);
                let state = self.st_mut();
                let r = state.relation_mut(&id, &p.from);
                r.pacts.retain(|x| *x != Pact::Alliance);
                r.opinion = (r.opinion - 30).max(-100);
                let n = state.nations.get_mut(&p.from).expect("nation");
                if n.overlord.as_ref() == Some(&id) {
                    n.overlord = None;
                    n.overlord_since = None;
                }
                self.event(
                    &id,
                    lapsed,
                    format!("{them} fights without you. The alliance has ended, and other governments trust you less: −12 prestige."),
                );
            }
            (ProposalKind::Peace { war, terms }, true) => {
                let Some(w) = self.st().war(war) else {
                    return;
                };
                let from_attacker = w.attacker == p.from;
                let victory = match terms {
                    PeaceTerms::White => None,
                    PeaceTerms::Enforce => Some(from_attacker),
                    PeaceTerms::Concede => Some(!from_attacker),
                };
                self.conclude_war(content, war, victory, "Peace treaty");
            }
            (ProposalKind::Peace { .. }, false) => {
                self.set_cooldown(&id, &p.from, 60);
                self.event(
                    &id,
                    false,
                    format!("Peace terms from {them} are left unanswered; the war goes on."),
                );
            }
        }
    }
    fn seek_peace(
        &mut self,
        content: &Content,
        id: &CountryId,
        war: u64,
        terms: PeaceTerms,
        answer: Option<&Acceptance>,
    ) {
        let w = self.st().war(war).expect("quoted war");
        let from_attacker = &w.attacker == id;
        let other = if from_attacker {
            w.defender.clone()
        } else {
            w.attacker.clone()
        };
        let them = name(content, &other);
        let victory = match terms {
            PeaceTerms::White => None,
            PeaceTerms::Enforce => Some(from_attacker),
            PeaceTerms::Concede => Some(!from_attacker),
        };
        if terms == PeaceTerms::Concede {
            self.event(
                id,
                false,
                format!("You sue for peace and concede to {them}."),
            );
            self.conclude_war(content, war, victory, "Surrender");
        } else if other == self.player {
            let expires = CampaignDay::new(self.day.units() + PROPOSAL_DAYS);
            let state = self.st_mut();
            let proposal = state.allocate();
            state.proposals.push(Proposal {
                id: proposal,
                from: id.clone(),
                kind: ProposalKind::Peace { war, terms },
                expires,
            });
            let me = name(content, id);
            self.event(id, false, format!("Peace terms sent to {them}."));
            self.event(
                &other,
                true,
                format!(
                    "{me} offers terms: {}.",
                    if terms == PeaceTerms::White {
                        "a white peace"
                    } else {
                        "you accept defeat"
                    }
                ),
            );
        } else if answer.is_some_and(Acceptance::accepted) {
            self.event(id, false, format!("{them} accepts your peace terms."));
            self.conclude_war(content, war, victory, "Peace treaty");
        } else {
            self.set_cooldown(id, &other, 30);
            self.event(
                id,
                false,
                format!("{them} rejects your terms: {}.", worst_reason(answer)),
            );
        }
    }
}
/// The most negative stated reason, in lower case for use inside a sentence.
fn worst_reason(answer: Option<&Acceptance>) -> String {
    answer
        .and_then(|a| a.reasons.iter().min_by_key(|(_, v)| *v))
        .map_or_else(
            || "no reason given".into(),
            |(label, _)| {
                let mut chars = label.chars();
                chars.next().map_or_else(String::new, |c| {
                    c.to_lowercase().collect::<String>() + chars.as_str()
                })
            },
        )
}
