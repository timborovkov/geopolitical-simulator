//! Trade orders: what they cost, who may give them and what they change.
use super::super::views::{bps, money_text, name};
use super::*;

/// Influence for announcing a package, for each measure in it, and for each partner.
const PACKAGE: i32 = 13;
const PER_MEASURE: i32 = 2;
const PER_PARTNER: i32 = 5;
const MAX_ASKED: usize = 6;

impl World {
    fn trade_partner(
        &self,
        content: &Content,
        actor: &CountryId,
        t: &CountryId,
    ) -> Result<String, String> {
        if actor == t {
            return Err("Choose another government.".into());
        }
        if !self.st().nations.contains_key(t) {
            return Err("Unknown government.".into());
        }
        Ok(name(content, t))
    }
    pub(in crate::strategy) fn trade_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &TradeOrder,
    ) -> Result<Quote, String> {
        let state = self.st();
        let mut q = Quote::default();
        match order {
            TradeOrder::Sanction { target, plan } => {
                return self.sanction_terms(content, actor, target, plan);
            }
            TradeOrder::LiftSanctions { target } => {
                let them = self.trade_partner(content, actor, target)?;
                self.tr().case(actor, target).ok_or_else(|| {
                    match self.tr().case(target, actor) {
                        Some(_) => format!("Only {them} can lift these sanctions."),
                        None => format!("You have no sanctions against {them}."),
                    }
                })?;
                q.lines = vec![format!("+10 opinion with {them}")];
                let led = self.followers(actor, target).len();
                if led > 0 {
                    q.lines
                        .push("Governments that joined you will reconsider too".into());
                }
                if self.tr().case(target, actor).is_some() {
                    q.lines.push(format!("{them} keeps its own sanctions"));
                }
            }
            TradeOrder::AskToJoin {
                target,
                partner,
                favour,
            } => {
                let who = self.trade_partner(content, actor, partner)?;
                let case = self
                    .tr()
                    .case(actor, target)
                    .ok_or("Impose sanctions of your own first.")?;
                self.joining_bar(content, partner, target)?;
                if state.at_war(actor, partner) {
                    return Err(format!("You are at war with {who}."));
                }
                self.trade_cooldown(content, actor, partner)?;
                if *favour && state.statecraft.esteem(actor, partner).favours == 0 {
                    return Err(format!("{who} owes you no favour."));
                }
                if partner == &self.player
                    && state.statecraft.offers.iter().any(|o| &o.from == actor)
                {
                    return Err("An offer is already on the table.".into());
                }
                q.influence = 10;
                let plan = plan_of(case);
                let price =
                    self.sanctions_price(content, partner, target, &plan.measures, plan.exempt);
                q.lines = vec![format!(
                    "Up to {} a year more pressure on {}",
                    money_text(price.target.max(1)),
                    name(content, target)
                )];
                if *favour {
                    q.lines.push("Uses up a favour".into());
                }
                if partner != &self.player {
                    q.acceptance =
                        Some(self.joining_answer(content, actor, partner, target, &plan, *favour));
                }
            }
            TradeOrder::AnswerSanctions { by, answer } => {
                let them = self.trade_partner(content, actor, by)?;
                let case = self
                    .tr()
                    .case(by, actor)
                    .ok_or_else(|| format!("{them} has no sanctions against you."))?;
                match answer {
                    SanctionsAnswer::Concede => {
                        match case.demand {
                            SanctionDemand::Contain => {
                                return Err(format!("{them} has asked for nothing."));
                            }
                            SanctionDemand::EndWar => {
                                return Err("Only peace ends these sanctions.".into());
                            }
                            _ => {}
                        }
                        let others = self.same_demand(case).len();
                        q.lines = self.concession_lines(content, case);
                        q.lines.push(match others {
                            0 => format!("{them} lifts its sanctions"),
                            1 => format!("{them} and one other government lift their sanctions"),
                            n => format!("{them} and {n} other governments lift their sanctions"),
                        });
                        q.lines.push("−4 prestige".into());
                    }
                    SanctionsAnswer::Retaliate => {
                        if self.tr().case(actor, by).is_some() {
                            return Err(format!(
                                "Your own sanctions against {them} are already in force. Change that package instead."
                            ));
                        }
                        let plan = self.mirror_plan(case);
                        let mut inner = self.sanction_terms(content, actor, by, &plan)?;
                        // Striking back needs less explaining.
                        inner.influence = (inner.influence + 1) / 2;
                        return Ok(inner);
                    }
                    SanctionsAnswer::Substitute => {
                        if case.answer == Some(SanctionsAnswer::Substitute) {
                            return Err("The programme is already running.".into());
                        }
                        q.influence = 10;
                        q.cash = Money(bps(content, actor, 12).max(1));
                        q.lines = vec![
                            "Home industry and new suppliers fill the gap nearly twice as fast"
                                .into(),
                            "In the end up to three quarters of the damage is avoided".into(),
                        ];
                    }
                    SanctionsAnswer::WaitOut => {
                        if case.answer == Some(SanctionsAnswer::WaitOut) {
                            return Err("You are already waiting it out.".into());
                        }
                        q.influence = 3;
                        q.lines = vec![
                            "You let it be known that nothing will change".into(),
                            format!("Their public tires sooner: +8 impatience in {them}"),
                        ];
                    }
                }
            }
            TradeOrder::EnergyCoalition { target, good, with } => {
                let them = self.trade_partner(content, actor, target)?;
                if !matches!(good, Good::Oil | Good::Gas) {
                    return Err("Producers only organise around oil and gas.".into());
                }
                let own = self.industry_terms(
                    content,
                    actor,
                    &IndustryOrder::Embargo {
                        target: target.clone(),
                        good: *good,
                    },
                )?;
                if with.is_empty() {
                    return Err("Choose at least one other producer.".into());
                }
                let offers = self.coalition_partners(content, actor, target, *good);
                let mut cut = self.import_dependence(content, target, actor, *good);
                for (i, c) in with.iter().enumerate() {
                    let who = self.trade_partner(content, actor, c)?;
                    if with[..i].contains(c) {
                        return Err(format!("{who} is listed twice."));
                    }
                    let (_, a) = offers
                        .iter()
                        .find(|(o, _)| o == c)
                        .ok_or_else(|| format!("{who} sells {them} no {}.", good.lower()))?;
                    if c == &self.player {
                        q.lines.push(format!("{who} will be asked"));
                    } else if a.accepted() {
                        cut += self.import_dependence(content, target, c, *good);
                        q.lines.push(format!("{who} would join"));
                    } else {
                        q.lines.push(format!("{who} would refuse"));
                    }
                }
                q.influence = own.influence + PER_PARTNER * with.len() as i32;
                q.lines.insert(
                    0,
                    format!(
                        "{them} loses about {}% of its {} at first",
                        cut / 10,
                        good.lower()
                    ),
                );
                q.lines
                    .push("The world price rises for everyone, sellers included".into());
                q.lines.push(format!("−20 opinion with {them}"));
            }
            TradeOrder::BackDeal { deal } => {
                let p = self.pending_deal(actor, *deal)?;
                if !p.voters.contains(actor) {
                    return Err("Your side has nothing left to approve.".into());
                }
                if p.rounds(actor) >= MAX_LOBBYING {
                    return Err("You have made every argument there is.".into());
                }
                q.influence = 8;
                q.lines = vec!["+12 points to the chance of approval at home".into()];
            }
            TradeOrder::WithdrawDeal { deal } => {
                let p = self.pending_deal(actor, *deal)?;
                let them = name(content, p.other(actor));
                q.lines = vec![format!("−8 trust and −5 opinion with {them}")];
            }
            TradeOrder::SettleDispute {
                dispute,
                settlement,
            } => {
                return self.dispute_terms(content, actor, *dispute, *settlement);
            }
        }
        Ok(q)
    }
    fn trade_cooldown(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        match self
            .st()
            .relation(actor, target)
            .and_then(|r| r.cooldown_until)
            .filter(|d| *d > self.day)
        {
            Some(day) => Err(format!(
                "{} will hear nothing new until {}.",
                name(content, target),
                spelled(day)
            )),
            None => Ok(()),
        }
    }
    /// Treaties that a package makes impossible to keep.
    fn treaties_voided(
        &self,
        actor: &CountryId,
        target: &CountryId,
        measures: &[SanctionMeasure],
    ) -> Vec<u64> {
        if !measures.iter().any(|m| m.heavy()) {
            return vec![];
        }
        self.st()
            .statecraft
            .treaties_between(actor, target)
            .filter(|t| {
                t.a_gives
                    .iter()
                    .chain(&t.b_gives)
                    .any(|x| matches!(x, TreatyArticle::Trade(_)))
            })
            .map(|t| t.id)
            .collect()
    }
    /// Infamy for a package: little when the case is good, more when it is thin.
    fn sanction_infamy(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        plan: &SanctionsPlan,
    ) -> i32 {
        let hunger = if !plan.exempt && closes_food(&plan.measures) {
            3
        } else {
            0
        };
        if self.council_sanctions(target) || self.tr().case(target, actor).is_some() {
            return hunger;
        }
        hunger
            + match self.sanction_evidence(content, actor, target, plan.reason) {
                7.. => 1,
                2..=6 => 2,
                _ => 4,
            }
    }
    fn sanction_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        plan: &SanctionsPlan,
    ) -> Result<Quote, String> {
        let state = self.st();
        let them = self.trade_partner(content, actor, target)?;
        let mut q = Quote::default();
        if state.at_war(actor, target) {
            return Err(format!("You are at war with {them}."));
        }
        if state.has_pact(actor, target, Pact::Alliance) {
            return Err(format!("{them} is your ally."));
        }
        if state.nations[actor].overlord.as_ref() == Some(target)
            || state.nations[target].overlord.as_ref() == Some(actor)
        {
            return Err("A client and its patron cannot take opposite sides.".into());
        }
        let mut measures = plan.measures.clone();
        measures.sort();
        if !measures_sane(&measures) {
            return Err("Choose at least one measure, each only once.".into());
        }
        if !plan.demand.known(state) {
            return Err("Unknown demand.".into());
        }
        let standing = self.tr().case(actor, target);
        if standing.is_none() && self.demand_met(content, actor, target, &plan.demand) {
            return Err(format!("{them} already does this; ask for something else."));
        }
        let price = self.sanctions_price(content, actor, target, &measures, plan.exempt);
        let (leak, routes) = self.sanction_leak(content, actor, target, plan.secondary);
        q.lines = vec![
            if price.target == 0 {
                format!("{them} hardly notices: the two of you trade next to nothing")
            } else {
                format!(
                    "{them} loses up to {} a year ({} of its economy)",
                    money_text(price.target),
                    share_text(price.target_bps)
                )
            },
            if price.own == 0 {
                "It costs you next to nothing".into()
            } else {
                format!(
                    "You lose up to {} a year ({})",
                    money_text(price.own),
                    share_text(price.own_bps)
                )
            },
        ];
        if let Some(c) = standing {
            let mut old = plan_of(c);
            old.with.clear();
            let new = SanctionsPlan {
                measures: measures.clone(),
                with: vec![],
                ..plan.clone()
            };
            if old == new {
                return Err("This is the package in force today.".into());
            }
            let added = measures.iter().filter(|m| !c.has(**m)).count() as i32;
            let secondary = i32::from(plan.secondary && !c.secondary);
            q.influence = 3 * added
                + 5 * secondary
                + if added > 0 || plan.demand != c.demand {
                    3
                } else {
                    0
                };
            if added > 0 {
                q.lines.push(format!("−{} opinion with {them}", 4 * added));
            } else if measures.len() < c.measures.len() {
                q.lines.push(format!("+4 opinion with {them}"));
            }
            if !plan.with.is_empty() {
                return Err("Ask others to join one at a time.".into());
            }
        } else {
            q.influence = PACKAGE
                + PER_MEASURE * measures.len() as i32
                + if plan.secondary { 8 } else { 0 }
                + PER_PARTNER * plan.with.len() as i32;
            q.lines
                .push("Pressure builds over eight months, then they start to adapt".into());
            q.lines
                .push(format!("−{} opinion with {them}", 8 + 2 * measures.len()));
        }
        let through: Vec<String> = routes.iter().take(2).map(|c| name(content, c)).collect();
        if !through.is_empty() {
            q.lines.push(format!(
                "About {}% gets round it, mostly through {}",
                leak / 10,
                and_list(&through)
            ));
        }
        if plan.secondary && standing.is_none_or(|c| !c.secondary) {
            q.lines
                .push(format!("−6 opinion with those who still trade with {them}"));
        }
        if measures.iter().any(|m| m.heavy()) {
            if state.has_pact(actor, target, Pact::Trade) {
                q.lines
                    .push(format!("Ends your trade agreement with {them}"));
            }
            if !self.treaties_voided(actor, target, &measures).is_empty() {
                q.lines
                    .push("Breaks your trade deal: −35 trust, +7 infamy".into());
            }
        }
        if standing.is_none() {
            let infamy = self.sanction_infamy(content, actor, target, plan);
            if infamy > 0 {
                q.lines.push(format!("+{infamy} infamy"));
            }
            if plan.with.len() > MAX_ASKED {
                return Err(format!("Ask at most {MAX_ASKED} governments at once."));
            }
            for (i, c) in plan.with.iter().enumerate() {
                let who = self.trade_partner(content, actor, c)?;
                if plan.with[..i].contains(c) {
                    return Err(format!("{who} is listed twice."));
                }
                if state.at_war(actor, c) {
                    return Err(format!("You are at war with {who}."));
                }
                self.joining_bar(content, c, target)?;
                q.lines.push(if c == &self.player {
                    format!("{who} will be asked")
                } else if self
                    .joining_answer(content, actor, c, target, plan, false)
                    .accepted()
                {
                    format!("{who} would join")
                } else {
                    format!("{who} would refuse")
                });
            }
        }
        Ok(q)
    }
    /// A government's answer in kind: the same measures, and an end to theirs.
    fn mirror_plan(&self, case: &SanctionsCase) -> SanctionsPlan {
        SanctionsPlan {
            measures: case.measures.clone(),
            reason: SanctionReason::Barriers,
            demand: SanctionDemand::DropBarriers,
            with: vec![],
            exempt: true,
            secondary: false,
        }
    }
    /// Other packages against the same government that ask for the same thing.
    fn same_demand(&self, case: &SanctionsCase) -> Vec<CountryId> {
        self.tr()
            .against(&case.target)
            .filter(|c| c.by != case.by && c.demand == case.demand)
            .map(|c| c.by.clone())
            .collect()
    }
    /// Governments that joined at this one's request and still take part.
    fn followers(&self, leader: &CountryId, target: &CountryId) -> Vec<CountryId> {
        self.tr()
            .against(target)
            .filter(|c| c.led_by.as_ref() == Some(leader))
            .map(|c| c.by.clone())
            .collect()
    }
    fn concession_lines(&self, content: &Content, case: &SanctionsCase) -> Vec<String> {
        use SanctionDemand as D;
        let them = name(content, &case.by);
        match &case.demand {
            D::LeaveState { state } => {
                vec![format!(
                    "Your forces leave {}",
                    super::super::views::target_name(content, state)
                )]
            }
            D::Reform => vec![
                "−10 elite support".into(),
                format!("A five-year promise of reform to {them}"),
            ],
            D::HaltProgramme => vec![
                "−15 readiness".into(),
                "10% weaker in battle for three years".into(),
            ],
            D::StopAgents => vec![format!("Your network in {them} is closed down")],
            D::DropBarriers => vec![format!("Your sanctions and embargoes on {them} end")],
            D::MendRelations => vec![format!("+20 opinion with {them}")],
            D::Contain | D::EndWar => vec![],
            D::AdmitInspectors | D::FreezeProgramme | D::RejoinTreaty | D::GiveUpWeapons => {
                self.nuclear_concession_lines(&case.demand)
            }
        }
    }
    /// Influence in the quote is already charged; cash is not.
    pub(in crate::strategy) fn trade_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &TradeOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let player = self.player.clone();
        let me = name(content, id);
        match order {
            TradeOrder::Sanction { target, plan } => {
                if self.tr().case(id, target).is_some() {
                    self.change_sanctions(content, id, target, plan);
                } else {
                    self.impose_sanctions(content, id, target, plan, None);
                }
            }
            TradeOrder::LiftSanctions { target } => self.lift_sanctions(content, id, target),
            TradeOrder::AskToJoin {
                target,
                partner,
                favour,
            } => {
                self.set_cooldown(id, partner, 120);
                let who = name(content, partner);
                if partner == &player {
                    self.appeal_to_player(
                        content,
                        id,
                        TradeAppeal::JoinSanctions {
                            target: target.clone(),
                        },
                    );
                } else if quote.acceptance.as_ref().is_some_and(Acceptance::accepted) {
                    if *favour {
                        self.spend_favour(id, partner);
                    }
                    self.join_sanctions(content, id, partner, target);
                    self.event(id, false, format!("{who} joins your sanctions."));
                } else {
                    self.event(id, false, format!("{who} will not join your sanctions."));
                }
            }
            TradeOrder::AnswerSanctions { by, answer } => {
                let them = name(content, by);
                match answer {
                    SanctionsAnswer::Concede => self.concede_sanctions(content, id, by),
                    SanctionsAnswer::Retaliate => {
                        let Some(case) = self.tr().case(by, id).cloned() else {
                            return Ok(());
                        };
                        let plan = self.mirror_plan(&case);
                        self.impose_sanctions(content, id, by, &plan, None);
                    }
                    SanctionsAnswer::Substitute => {
                        self.strategy_spend(
                            id,
                            Account::Firms,
                            quote.cash.0,
                            "Home production against sanctions",
                            true,
                        );
                        self.event(
                            id,
                            false,
                            "Factories are told to make what can no longer be bought.",
                        );
                    }
                    SanctionsAnswer::WaitOut => {
                        self.event(id, false, format!("You will wait out {them}."));
                    }
                }
                if let Some(c) = self.tr_mut().case_mut(by, id) {
                    c.answer = Some(*answer);
                    if *answer == SanctionsAnswer::WaitOut {
                        c.fatigue = (c.fatigue + 8).min(100);
                    }
                }
            }
            TradeOrder::EnergyCoalition { target, good, with } => {
                let answers = self.coalition_partners(content, id, target, *good);
                let mut joined = vec![id.clone()];
                for c in with {
                    if c == &player {
                        self.appeal_to_player(
                            content,
                            id,
                            TradeAppeal::JoinEmbargo {
                                target: target.clone(),
                                good: *good,
                            },
                        );
                    } else if answers.iter().any(|(o, a)| o == c && a.accepted()) {
                        joined.push(c.clone());
                    }
                }
                let them = name(content, target);
                for c in &joined {
                    self.close_tap(c, target, *good);
                }
                let names: Vec<String> = joined.iter().map(|c| name(content, c)).collect();
                let involved: Vec<&CountryId> = joined.iter().chain([target]).collect();
                self.shift_tension(joined.len() as i32);
                self.world_news(
                    &involved,
                    &format!(
                        "{} stop{} selling {} to {them}.",
                        and_list(&names),
                        if names.len() == 1 { "s" } else { "" },
                        good.lower()
                    ),
                );
            }
            TradeOrder::BackDeal { deal } => {
                for p in &mut self.tr_mut().pending {
                    if p.id == *deal {
                        *p.lobbied.entry(id.clone()).or_insert(0) += 1;
                    }
                }
                self.event(id, false, "You make the case for the deal at home.");
            }
            TradeOrder::WithdrawDeal { deal } => {
                let Some(at) = self.tr().pending.iter().position(|p| p.id == *deal) else {
                    return Ok(());
                };
                let p = self.tr_mut().pending.remove(at);
                let other = p.other(id).clone();
                self.shift_trust(&other, id, -8);
                self.st_mut().shift_opinion(id, &other, -5);
                let them = name(content, &other);
                self.event(id, false, format!("You drop the trade deal with {them}."));
                self.event(
                    &other,
                    other == player,
                    format!("{me} drops the trade deal with you."),
                );
            }
            TradeOrder::SettleDispute {
                dispute,
                settlement,
            } => self.settle_dispute(content, id, *dispute, *settlement, quote.cash.0),
        }
        self.reconcile_sanctions(content);
        self.refresh_trade(content);
        Ok(())
    }
    pub(in crate::strategy) fn close_tap(
        &mut self,
        seller: &CountryId,
        buyer: &CountryId,
        good: Good,
    ) {
        let since = self.day;
        let replace_days = self.replacement_days(seller, good);
        let list = &mut self
            .st_mut()
            .industry
            .nations
            .get_mut(seller)
            .expect("nation")
            .embargoes;
        if list.iter().any(|e| &e.target == buyer && e.good == good) {
            return;
        }
        list.push(Embargo {
            target: buyer.clone(),
            good,
            since,
            replace_days,
        });
        self.st_mut().shift_opinion(seller, buyer, -20);
    }
    /// Put a package in force and tell everyone it concerns. The legality of the order
    /// has been checked; `leader` is set when this government answers another's call.
    pub(in crate::strategy) fn impose_sanctions(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        plan: &SanctionsPlan,
        leader: Option<&CountryId>,
    ) {
        let player = self.player.clone();
        let (me, them) = (name(content, id), name(content, target));
        let infamy = self.sanction_infamy(content, id, target, plan);
        let answers: Vec<CountryId> = plan
            .with
            .iter()
            .filter(|c| {
                *c != &player
                    && self
                        .joining_answer(content, id, c, target, plan, false)
                        .accepted()
            })
            .cloned()
            .collect();
        for t in self.treaties_voided(id, target, &plan.measures) {
            self.break_treaty(content, id, t);
        }
        let heavy = plan.measures.iter().any(|m| m.heavy());
        let r = self.st_mut().relation_mut(id, target);
        if heavy {
            r.pacts
                .retain(|p| *p != Pact::Trade && *p != Pact::Nonaggression);
        }
        if !r.pacts.contains(&Pact::Sanctions) {
            r.pacts.push(Pact::Sanctions);
            r.pacts.sort();
            r.sanctioned_by = Some(id.clone());
        }
        r.opinion = (r.opinion - 8 - 2 * plan.measures.len() as i32).max(-100);
        self.file_case(id, target, plan, leader.cloned());
        self.remember(id, target, "Sanctions imposed", -8);
        if leader.is_none() {
            self.add_infamy(id, infamy, "Imposed sanctions");
        }
        self.event(id, false, format!("Sanctions imposed on {them}."));
        self.event(
            target,
            target == &player,
            format!(
                "{me} imposes sanctions on you. Reason: {}. Demand: {}.",
                plan.reason.label().to_lowercase(),
                lower_first(&plan.demand.text(content))
            ),
        );
        if leader.is_none() {
            for c in &answers {
                self.join_sanctions(content, id, c, target);
            }
            let names: Vec<String> = [id]
                .into_iter()
                .chain(&answers)
                .map(|c| name(content, c))
                .collect();
            if id != &player && target != &player {
                self.event(
                    &player,
                    false,
                    format!(
                        "World news: {} impose{} sanctions on {them}.",
                        and_list(&names),
                        if names.len() == 1 { "s" } else { "" }
                    ),
                );
            } else if id == &player && !plan.with.is_empty() {
                let text = if answers.is_empty() {
                    "Nobody you asked joins the sanctions.".to_string()
                } else {
                    format!("{} join your sanctions.", and_list(&names[1..]))
                };
                self.event(&player, false, text);
            }
            if plan.with.contains(&player) {
                self.appeal_to_player(
                    content,
                    id,
                    TradeAppeal::JoinSanctions {
                        target: target.clone(),
                    },
                );
            }
        }
        if plan.secondary {
            self.press_third_countries(content, id, target);
        }
        self.refresh_trade(content);
    }
    fn press_third_countries(&mut self, content: &Content, id: &CountryId, target: &CountryId) {
        let routes = self.sanction_leak(content, id, target, true).1;
        for c in routes {
            self.st_mut().shift_opinion(id, &c, -6);
        }
    }
    fn change_sanctions(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        plan: &SanctionsPlan,
    ) {
        for t in self.treaties_voided(id, target, &plan.measures) {
            self.break_treaty(content, id, t);
        }
        let mut measures = plan.measures.clone();
        measures.sort();
        let heavy = measures.iter().any(|m| m.heavy());
        let mut shift = 0;
        let mut pressed = false;
        if let Some(c) = self.tr_mut().case_mut(id, target) {
            let added = measures.iter().filter(|m| !c.measures.contains(m)).count() as i32;
            if added > 0 {
                // New measures start from nothing; the old ones keep running.
                c.bite = c.bite * (measures.len() as i32 - added) / measures.len() as i32;
                c.adapted = c.adapted * (measures.len() as i32 - added) / measures.len() as i32;
                shift = -4 * added;
            } else if measures.len() < c.measures.len() {
                shift = 4;
            }
            pressed = plan.secondary && !c.secondary;
            c.measures = measures;
            c.reason = plan.reason;
            c.demand = plan.demand.clone();
            c.exempt = plan.exempt;
            c.secondary = plan.secondary;
        }
        self.sync_laboratories(id, target);
        let r = self.st_mut().relation_mut(id, target);
        if heavy {
            r.pacts
                .retain(|p| *p != Pact::Trade && *p != Pact::Nonaggression);
        }
        r.opinion = (r.opinion + shift).clamp(-100, 100);
        if pressed {
            self.press_third_countries(content, id, target);
        }
        let player = self.player.clone();
        let (me, them) = (name(content, id), name(content, target));
        self.event(id, false, format!("Sanctions on {them} changed."));
        self.event(
            target,
            target == &player,
            format!("{me} changes its sanctions on you."),
        );
    }
    pub(super) fn join_sanctions(
        &mut self,
        content: &Content,
        leader: &CountryId,
        partner: &CountryId,
        target: &CountryId,
    ) {
        let Some(case) = self.tr().case(leader, target) else {
            return;
        };
        if self.joining_bar(content, partner, target).is_err() {
            return;
        }
        let plan = SanctionsPlan {
            secondary: false,
            ..plan_of(case)
        };
        self.impose_sanctions(content, partner, target, &plan, Some(leader));
        self.shift_trust(leader, partner, 5);
        self.st_mut().shift_opinion(leader, partner, 4);
    }
    /// End one government's package. The other side's own sanctions, if any, stay.
    ///
    /// This is the call for peace terms and any other system that ends sanctions.
    pub(in crate::strategy) fn lift_sanctions(
        &mut self,
        content: &Content,
        by: &CountryId,
        target: &CountryId,
    ) {
        self.reconcile_sanctions(content);
        let list = &mut self.tr_mut().sanctions;
        let Some(at) = list.iter().position(|c| &c.by == by && &c.target == target) else {
            return;
        };
        let case = list.remove(at);
        self.reopen_laboratories(&case);
        let other = self.tr().case(target, by).is_some();
        let r = self.st_mut().relation_mut(by, target);
        if !other {
            r.pacts.retain(|p| *p != Pact::Sanctions);
            r.sanctioned_by = None;
        }
        r.opinion = (r.opinion + 10).min(100);
        self.shift_trust(target, by, 3);
        self.remember(by, target, "Sanctions lifted", 4);
        let player = self.player.clone();
        let (me, them) = (name(content, by), name(content, target));
        self.event(by, false, format!("Sanctions on {them} lifted."));
        self.event(
            target,
            target == &player,
            format!("{me} lifts its sanctions."),
        );
        if by != &player && target != &player {
            self.event(
                &player,
                false,
                format!("World news: {me} lifts its sanctions on {them}."),
            );
        }
        self.reconcile_sanctions(content);
        self.refresh_trade(content);
    }
    fn concede_sanctions(&mut self, content: &Content, id: &CountryId, by: &CountryId) {
        use SanctionDemand as D;
        let Some(case) = self.tr().case(by, id).cloned() else {
            return;
        };
        let lifted: Vec<CountryId> = [by.clone()]
            .into_iter()
            .chain(self.same_demand(&case))
            .collect();
        match &case.demand {
            D::Reform => {
                self.enforce_demand(content, by, id, &CrisisDemand::RegimeConcession, true);
            }
            D::HaltProgramme => {
                self.enforce_demand(content, by, id, &CrisisDemand::StopProgramme, true);
            }
            D::LeaveState { state } => self.leave_state(content, id, state),
            D::StopAgents => {
                for c in &lifted {
                    self.st_mut()
                        .statecraft
                        .networks
                        .retain(|n| &n.owner != id || &n.target != c);
                }
            }
            D::DropBarriers => {
                for c in &lifted {
                    self.lift_sanctions(content, id, c);
                    self.st_mut()
                        .industry
                        .nations
                        .get_mut(id)
                        .expect("nation")
                        .embargoes
                        .retain(|e| &e.target != c);
                }
            }
            D::MendRelations => {
                for c in &lifted {
                    self.st_mut().shift_opinion(id, c, 20);
                }
            }
            D::Contain | D::EndWar => {}
            D::AdmitInspectors | D::FreezeProgramme | D::RejoinTreaty | D::GiveUpWeapons => {
                self.nuclear_concede(content, id, &case.demand);
            }
        }
        self.nation_mut(id).gain_prestige(-4);
        self.nation_mut(by).gain_prestige(3);
        let (me, them) = (name(content, id), name(content, by));
        for c in &lifted {
            self.lift_sanctions(content, c, id);
        }
        self.world_news(
            &[id, by],
            &format!(
                "{me} gives in to sanctions led by {them}: {}.",
                lower_first(&case.demand.text(content))
            ),
        );
    }
    fn leave_state(&mut self, content: &Content, id: &CountryId, state: &str) {
        let order = StrategyAction::Theatre(TheatreOrder::Release {
            state: state.into(),
        });
        // Losing the argument over sanctions costs no extra influence.
        if let Ok(q) = self.strategy_terms(content, id, &order)
            && let StrategyAction::Theatre(order) = &order
        {
            let _ = self.theatre_apply(content, id, order, &q);
        }
    }

    // ---- Letters to the player ------------------------------------------------

    fn appeal_to_player(&mut self, content: &Content, from: &CountryId, appeal: TradeAppeal) {
        if self.st().statecraft.offers.iter().any(|o| &o.from == from) {
            return;
        }
        let player = self.player.clone();
        let expires = CampaignDay::new(self.day.units() + PROPOSAL_DAYS);
        let text = format!(
            "{}. The request stands until {}.",
            appeal_title(content, &name(content, from), &appeal),
            spelled(expires)
        );
        let state = self.st_mut();
        let id = state.allocate();
        state.statecraft.offers.push(StatecraftOffer {
            id,
            from: from.clone(),
            kind: StatecraftOfferKind::Trade(appeal),
            expires,
        });
        self.event(&player, true, text);
    }
    /// What accepting a request for help means for the player.
    pub(in crate::strategy) fn appeal_terms(
        &self,
        content: &Content,
        from: &CountryId,
        appeal: &TradeAppeal,
    ) -> Result<Quote, String> {
        let me = self.player.clone();
        let mut q = Quote::default();
        match appeal {
            TradeAppeal::JoinSanctions { target } => {
                self.joining_bar(content, &me, target)?;
                let case = self
                    .tr()
                    .case(from, target)
                    .ok_or("Events have overtaken this request.")?;
                let plan = plan_of(case);
                let mut inner = self.sanction_terms(content, &me, target, &plan)?;
                inner.influence = 0;
                inner.lines.retain(|l| !l.ends_with("infamy"));
                inner.lines.push(format!(
                    "+5 trust and +4 opinion with {}",
                    name(content, from)
                ));
                q = inner;
            }
            TradeAppeal::JoinEmbargo { target, good } => {
                let inner = self.industry_terms(
                    content,
                    &me,
                    &IndustryOrder::Embargo {
                        target: target.clone(),
                        good: *good,
                    },
                )?;
                q.lines = inner.lines;
                q.lines
                    .push(format!("+6 opinion with {}", name(content, from)));
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn accept_appeal(
        &mut self,
        content: &Content,
        from: &CountryId,
        appeal: &TradeAppeal,
    ) {
        let me = self.player.clone();
        match appeal {
            TradeAppeal::JoinSanctions { target } => {
                self.join_sanctions(content, from, &me, target);
            }
            TradeAppeal::JoinEmbargo { target, good } => {
                self.close_tap(&me, target, *good);
                self.st_mut().shift_opinion(&me, from, 6);
            }
        }
    }
}
fn closes_food(measures: &[SanctionMeasure]) -> bool {
    super::sanctions::closes(measures, false, Good::Grain)
}
/// The package of a standing case, as a plan that would impose it again.
pub fn plan_of(case: &SanctionsCase) -> SanctionsPlan {
    SanctionsPlan {
        measures: case.measures.clone(),
        reason: case.reason,
        demand: case.demand.clone(),
        with: vec![],
        exempt: case.exempt,
        secondary: case.secondary,
    }
}
/// "0.18%", from hundredths of a percent.
pub fn share_text(bps: i32) -> String {
    format!("{}.{:02}%", bps / 100, bps % 100)
}
pub(super) fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_lowercase().collect::<String>() + chars.as_str()
    })
}
/// "France asks you to join its sanctions on Myanmar"
pub fn appeal_title(content: &Content, from: &str, appeal: &TradeAppeal) -> String {
    match appeal {
        TradeAppeal::JoinSanctions { target } => format!(
            "{from} asks you to join its sanctions on {}",
            name(content, target)
        ),
        TradeAppeal::JoinEmbargo { target, good } => format!(
            "{from} asks you to stop selling {} to {}",
            good.lower(),
            name(content, target)
        ),
    }
}
