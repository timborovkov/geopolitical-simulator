//! What a crisis is worth to everyone in it: explained scores, legality and quotes.
use super::super::views::{name, target_name};
use super::*;

const SAME_PAIR_DAYS: u32 = 540;
const WORLD_CRISES: usize = 3;

impl World {
    /// Weight of one side: forces that can be brought to bear and the friends behind them.
    pub fn crisis_strength(&self, content: &Content, crisis: &Crisis, claimant: bool) -> i32 {
        let force = |id: &CountryId| {
            let n = self.nation(id);
            n.total_force() * (50 + n.readiness / 2) / 100
        };
        let leader = crisis.leader(claimant);
        let backers: i32 = crisis
            .backers(claimant)
            .iter()
            .map(|b| force(b) * 6 / 10)
            .sum();
        let bomb = if self.is_nuclear(content, leader) {
            25
        } else {
            0
        };
        (force(leader) + backers + bomb).max(1)
    }
    /// The same weight as another government believes it to be.
    pub fn crisis_strength_seen(
        &self,
        content: &Content,
        crisis: &Crisis,
        claimant: bool,
        reader: &CountryId,
    ) -> Strength {
        let truth = self.crisis_strength(content, crisis, claimant);
        let (leader, backers) = (crisis.leader(claimant), crisis.backers(claimant));
        self.judged_strength(reader, leader, backers, truth, false)
    }
    /// Reasons for one leader to give way. At zero or above it is ready to.
    /// `reveal` adds the private firmness that only its own cabinet knows.
    pub fn crisis_give_way(
        &self,
        content: &Content,
        crisis: &Crisis,
        claimant: bool,
        reveal: bool,
    ) -> Acceptance {
        let me = crisis.leader(claimant);
        let foe = crisis.leader(!claimant);
        let n = self.nation(me);
        let mut a = Acceptance::default();
        a.add(
            if claimant {
                "Walking away empty-handed"
            } else {
                "What the demand would cost"
            },
            if claimant {
                -14
            } else {
                -crisis.demand.severity()
            },
        );
        a.add("National pride", -12);
        // Each cabinet weighs the other side by what its own service believes.
        let seen = |side| {
            self.crisis_strength_seen(content, crisis, side, me)
                .believed
        };
        let (own, other) = (seen(claimant), seen(!claimant));
        // Twice their weight is as persuasive as half of it is reassuring.
        let balance = if other >= own {
            (other * 22 / own - 22).min(32)
        } else {
            -(own * 22 / other - 22).min(32)
        };
        a.add("Balance of strength", balance);
        a.add(
            "Governments standing with the other side",
            4 * crisis.backers(!claimant).len() as i32,
        );
        a.add(
            "Governments standing with them",
            -5 * crisis.backers(claimant).len() as i32,
        );
        a.add("Temperament", -self.temper(content, me) / 4);
        if let Some(code) = crisis.demand.place() {
            a.add(
                format!("A vital interest: {}", target_name(content, code)),
                -4 * interest_in(me, code),
            );
        }
        a.add("Promises made in public", -crisis.resolve(claimant) / 3);
        a.add("Resolve of the other side", crisis.resolve(!claimant) / 3);
        a.add("Quiet understandings", crisis.goodwill / 4);
        a.add(
            "Control of your fuel supply",
            (self.energy_leverage(foe, me) / 60).min(14),
        );
        self.embassy_pressure(me, foe, &mut a);
        if self.is_competitive(content, me) {
            a.add("Voters fear a war", crisis.escalation / 9);
        } else {
            a.add("A regime that cannot look weak", -5);
        }
        if self.is_nuclear(content, me) && !self.is_nuclear(content, foe) {
            a.add("Nuclear deterrent", -10);
        }
        if self.is_nuclear(content, foe) && !self.is_nuclear(content, me) {
            a.add("The other side's nuclear weapons", 6);
        }
        a.add("War exhaustion", n.exhaustion / 2);
        if self.st().wars_of(me).next().is_some() {
            a.add("Already at war elsewhere", 15);
        }
        if self.council_condemns(me) {
            a.add("Condemned by the world council", 8);
        }
        if self.council_condemns(foe) {
            a.add("The council condemned the other side", -8);
        }
        a.add("They are not trusted anyway", -(self.infamy(me) / 12));
        a.add("Friends who defend sovereignty", -self.org_resolve(me));
        if self.sc().is_rival(me, foe) {
            a.add("They will not bow to a rival", -6);
        }
        if reveal {
            a.add(
                "Private firmness",
                -if claimant {
                    crisis.claimant_nerve
                } else {
                    crisis.target_nerve
                },
            );
        }
        a
    }
    /// How one leader answers the compromise on the table.
    pub fn crisis_compromise(
        &self,
        content: &Content,
        crisis: &Crisis,
        claimant: bool,
    ) -> Acceptance {
        let me = crisis.leader(claimant);
        let foe = crisis.leader(!claimant);
        let mut a = Acceptance::default();
        if claimant {
            a.add("Only half of what was asked", -16);
            a.add("A result to show at home", crisis.demand.severity() / 3);
        } else {
            a.add("Half of the demand", -crisis.demand.severity() / 2);
            a.add("An end to the crisis", 4);
        }
        let press = self
            .crisis_give_way(content, crisis, claimant, true)
            .score();
        a.add(
            "How strong their position feels",
            (press / 2).clamp(-25, 25),
        );
        a.add("Danger of war", crisis.escalation / 5);
        a.add("Quiet understandings", crisis.goodwill / 2);
        a.add("Trust", self.trust(me, foe) / 8);
        a
    }
    /// Which way an uncommitted government leans; positive favours the claimant.
    pub fn crisis_leaning(&self, content: &Content, crisis: &Crisis, id: &CountryId) -> Acceptance {
        let (c, t) = (&crisis.claimant, &crisis.target);
        let state = self.st();
        let (cn, tn) = (name(content, c), name(content, t));
        let mut a = Acceptance::default();
        a.add(format!("Opinion of {cn}"), state.opinion(id, c) / 3);
        a.add(format!("Opinion of {tn}"), -state.opinion(id, t) / 3);
        a.add(format!("Trust in {cn}"), self.trust(id, c) / 8);
        a.add(format!("Trust in {tn}"), -self.trust(id, t) / 8);
        for (who, label, sign) in [(c, &cn, 1), (t, &tn, -1)] {
            if state.has_pact(id, who, Pact::Alliance) {
                a.add(format!("Allied to {label}"), 26 * sign);
            }
            if state.statecraft.share_org(id, who) {
                a.add(format!("Partner of {label}"), 10 * sign);
            }
            if state.nations[id].overlord.as_ref() == Some(who) {
                a.add(format!("Client of {label}"), 60 * sign);
            }
            if state.statecraft.is_rival(id, who) {
                a.add(format!("Rival of {label}"), -18 * sign);
            }
            a.add(format!("Infamy of {label}"), -(self.infamy(who) / 4) * sign);
            if state
                .statecraft
                .containment(who)
                .is_some_and(|x| x.members.contains(id))
            {
                a.add(format!("Sworn to contain {label}"), -30 * sign);
            }
        }
        a.add(
            "What they want for themselves",
            self.interest_leaning(content, id, c, t),
        );
        a.add("Dislike of ultimatums", -5);
        if self.council_condemns(t) {
            a.add(format!("The council condemned {tn}"), 10);
        }
        if self.council_condemns(c) {
            a.add(format!("The council condemned {cn}"), -10);
        }
        if let Some(code) = crisis.demand.place() {
            let own = self.share_in(id, code);
            if own >= 20 {
                a.add(
                    format!("Their own interests in {}", target_name(content, code)),
                    -(own / 5),
                );
            }
        }
        if crisis.demand == CrisisDemand::RegimeConcession {
            a.add(
                "The principle at stake",
                if self.is_competitive(content, id) {
                    8
                } else {
                    -16
                },
            );
        }
        // Who else is on each side matters as much as the cause.
        for (list, sign) in [(&crisis.claimant_backers, 1), (&crisis.target_backers, -1)] {
            let (mut friends, mut foes) = (0, 0);
            for b in list.iter().filter(|b| *b != id) {
                if self.estranged(id, b) {
                    foes += 1;
                } else if state.has_pact(id, b, Pact::Alliance) {
                    friends += 1;
                }
            }
            a.add(
                "They hardly need the help",
                -6 * (list.len() as i32 - 2).clamp(0, 4) * sign,
            );
            a.add("Friends already committed", 4 * friends.min(2) * sign);
            a.add("Unwelcome company on that side", -12 * foes.min(2) * sign);
        }
        // A quarrel far away between strangers is somebody else's business.
        let rules = content.strategy.as_ref().expect("strategy rules");
        let involved = [c, t].into_iter().any(|x| {
            rules.adjacent(id, x)
                || rules.neighbourhood(id, x)
                || state.has_pact(id, x, Pact::Alliance)
                || state.statecraft.share_org(id, x)
                || state.statecraft.is_rival(id, x)
                || state.nations[id].overlord.as_ref() == Some(x)
        });
        if !involved {
            let now = a.score();
            a.add(
                "No stake in this quarrel",
                -now.signum() * now.abs().min(14),
            );
        }
        a.add(
            "Persuasion so far",
            crisis.pulls.get(id).copied().unwrap_or(0),
        );
        a
    }
    /// Whether an undecided government would accept a promise and join a side.
    pub fn crisis_sway(
        &self,
        content: &Content,
        crisis: &Crisis,
        by: &CountryId,
        power: &CountryId,
        promise: &TreatyArticle,
        favour: bool,
    ) -> Acceptance {
        let claimant = crisis.leads(by).unwrap_or(true);
        let lean = self.crisis_leaning(content, crisis, power).score();
        let mut a = Acceptance::default();
        a.add("Reluctance to get involved", -30);
        a.add(
            "Which way they lean already",
            if claimant { lean } else { -lean },
        );
        a.add(
            format!(
                "The promise: {}",
                article_text(content, promise).to_lowercase_first()
            ),
            self.article_points(content, by, power, promise, false),
        );
        a.add("Danger of being dragged into war", -crisis.escalation / 6);
        let foe = self.nation(crisis.leader(!claimant)).total_force();
        a.add(
            "Strength of the other side",
            -(foe * 5 / self.nation(power).total_force().max(20)).min(12),
        );
        if favour {
            a.add("The favour they owe you", FAVOUR_WEIGHT);
        }
        if by == &self.player {
            match self.st().difficulty {
                Difficulty::Relaxed => a.add("Relaxed difficulty", 6),
                Difficulty::Standard => {}
                Difficulty::Ruthless => a.add("Ruthless difficulty", -6),
            }
        }
        a
    }
    /// Whether a power may stand on a side at all.
    pub(super) fn crisis_side_legal(
        &self,
        content: &Content,
        crisis: &Crisis,
        id: &CountryId,
        claimant: bool,
    ) -> Result<(), String> {
        let state = self.st();
        let foe = crisis.leader(!claimant);
        let them = name(content, foe);
        if crisis.side(id).is_some() {
            return Err(format!("{} has already taken a side.", name(content, id)));
        }
        if state.has_pact(id, foe, Pact::Alliance) || state.has_pact(id, foe, Pact::Nonaggression) {
            return Err(format!("A pact with {them} rules this out."));
        }
        if state.nations[id].overlord.as_ref() == Some(foe)
            || state.nations[foe].overlord.as_ref() == Some(id)
        {
            return Err(format!("{} is bound to {them}.", name(content, id)));
        }
        if state.at_war(id, crisis.leader(claimant)) {
            return Err("They are at war with each other.".into());
        }
        if state
            .relation(id, foe)
            .and_then(|r| r.truce_until)
            .is_some_and(|d| d > self.day)
        {
            return Err(format!("A truce with {them} still holds."));
        }
        Ok(())
    }
    /// Whether the demand itself makes sense between these two today.
    pub fn demand_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        demand: &CrisisDemand,
    ) -> Result<(), String> {
        let state = self.st();
        let them = name(content, target);
        match demand {
            CrisisDemand::OpenMarket => {
                if state.has_pact(actor, target, Pact::Trade)
                    || self
                        .article_legal(content, target, actor, &TreatyArticle::TradeAccess)
                        .is_err()
                {
                    return Err(format!("You already trade with {them} on good terms."));
                }
            }
            CrisisDemand::WithdrawInfluence { state: code } => {
                let place = target_name(content, code);
                if !state.minors.contains_key(code) {
                    return Err("Unknown regional state.".into());
                }
                if self.share_in(target, code) < 20 {
                    return Err(format!("{them} holds less than 20% influence in {place}."));
                }
                if self.share_in(actor, code) < 10 {
                    return Err(format!("You need 10% influence in {place} to have a case."));
                }
            }
            CrisisDemand::RecogniseSphere { state: code } => {
                let place = target_name(content, code);
                if !state.minors.contains_key(code) {
                    return Err("Unknown regional state.".into());
                }
                if self.share_in(actor, code) < 30 {
                    return Err(format!("You need 30% influence in {place} to have a case."));
                }
                if self.share_in(target, code) < 8 {
                    return Err(format!("{them} is no obstacle to you in {place}."));
                }
            }
            CrisisDemand::StopProgramme => {
                if self.temper(content, target) < 25
                    && !self.is_nuclear(content, target)
                    && self.offence_proof(target, NuclearOffenceKind::Programme) == 0
                {
                    return Err(format!("{them} runs no programme that alarms anyone."));
                }
                if self
                    .nation(target)
                    .modifiers
                    .iter()
                    .any(|m| m.source == HALTED)
                {
                    return Err(format!("{them} has already halted its programme."));
                }
            }
            CrisisDemand::RegimeConcession => {
                if self.is_competitive(content, target) {
                    return Err(format!("{them} already holds contested elections."));
                }
                if !self.is_competitive(content, actor) {
                    return Err("Your own government is in no position to ask for this.".into());
                }
            }
            CrisisDemand::Reparations => {
                if !self
                    .sc()
                    .incidents
                    .iter()
                    .any(|i| &i.actor == target && &i.target == actor && i.amount <= -8)
                {
                    return Err(format!(
                        "{them} has done nothing recent that you could bill."
                    ));
                }
            }
            CrisisDemand::ReleaseClient { client } => {
                if state
                    .nations
                    .get(client)
                    .is_none_or(|n| n.overlord.as_ref() != Some(target))
                {
                    return Err(format!("That country is not a client of {them}."));
                }
                if client == actor {
                    return Err("A client cannot make this demand itself.".into());
                }
            }
            CrisisDemand::HandOverDissidents => {
                if self.is_competitive(content, actor) {
                    return Err("Your country has no exiles it wants back by force.".into());
                }
                if self
                    .article_legal(content, target, actor, &TreatyArticle::Extradition)
                    .is_err()
                {
                    return Err(format!("{them} already hands them over."));
                }
            }
            CrisisDemand::OpenPassage { strait } => {
                if !self.passage_denied(actor, target, *strait) {
                    return Err(format!("{them} does not hold up your ships there."));
                }
            }
            CrisisDemand::RestoreFuel => {
                if self.fuel_held_back(actor, target) < 60 {
                    return Err(format!("{them} holds back no fuel you depend on."));
                }
            }
        }
        Ok(())
    }
    pub(in crate::strategy) fn crisis_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        let them = self.other_power(content, actor, target)?;
        self.war_legal(content, actor, target)?;
        let s = self.sc();
        if s.crises.iter().any(|c| c.leads(actor).is_some()) {
            return Err("You are already in a crisis; see it through first.".into());
        }
        if s.crises.iter().any(|c| c.leads(target).is_some()) {
            return Err(format!("{them} is already in a crisis."));
        }
        if s.crises.len() >= WORLD_CRISES {
            return Err("The world has all the crises it can follow. Wait for one to end.".into());
        }
        if let Some(last) = s.settled_crises.iter().rev().find(|c| {
            (&c.claimant == actor && &c.target == target)
                && c.ended.units() + SAME_PAIR_DAYS > self.day.units()
        }) {
            return Err(format!(
                "You confronted {them} recently. Nobody would take another demand seriously before {}.",
                spelled(CampaignDay::new(last.ended.units() + SAME_PAIR_DAYS))
            ));
        }
        Ok(())
    }
    pub(super) fn crisis_start_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        demand: &CrisisDemand,
    ) -> Result<Quote, String> {
        self.crisis_legal(content, actor, target)?;
        self.demand_legal(content, actor, target, demand)?;
        let them = name(content, target);
        let rival = self.sc().is_rival(actor, target);
        let mut q = Quote {
            influence: if rival { 25 } else { 35 },
            days: Some(DEMAND_DAYS + POSTURING_DAYS + BRINK_DAYS),
            ..Default::default()
        };
        q.lines = vec![
            format!(
                "If {them} gives way: {}",
                self.demand_result(content, actor, target, demand, true)
            ),
            "+8 prestige if you win, −10 if you back down".into(),
            format!(
                "+{} infamy now; a war out of a crisis costs far less infamy than one out of the blue",
                Self::demand_infamy(demand, rival)
            ),
            "Every other power will be asked to pick a side".into(),
        ];
        Ok(q)
    }
    pub(super) fn demand_infamy(demand: &CrisisDemand, rival: bool) -> i32 {
        let base = 2 + demand.severity() / 7;
        if rival { base / 2 } else { base }
    }
    /// What the target gives up, in full or by half.
    pub fn demand_result(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        demand: &CrisisDemand,
        full: bool,
    ) -> String {
        let years = if full { 5 } else { 2 };
        let pick = |a: i32, b: i32| if full { a } else { b };
        match demand {
            CrisisDemand::OpenMarket => format!("trade access for {years} years"),
            CrisisDemand::WithdrawInfluence { state } => format!(
                "{} loses {}% influence in {} and stays out for {years} years",
                name(content, target),
                pick(40, 20),
                target_name(content, state)
            ),
            CrisisDemand::RecogniseSphere { state } => format!(
                "+{}% influence in {}, uncontested for {years} years",
                pick(25, 12),
                target_name(content, state)
            ),
            CrisisDemand::StopProgramme => {
                format!("their forces fight {}% worse for three years", pick(10, 5))
            }
            CrisisDemand::RegimeConcession => format!(
                "their elites lose {} support and reforms begin, for {years} years",
                pick(18, 13)
            ),
            CrisisDemand::Reparations => format!(
                "{} is paid",
                money_text(self.bps(content, target, pick(80, 35)).min(self.bps(
                    content,
                    actor,
                    pick(200, 90)
                )))
            ),
            CrisisDemand::ReleaseClient { client } => {
                format!("{} is free again", name(content, client))
            }
            CrisisDemand::HandOverDissidents => format!("extradition for {years} years"),
            CrisisDemand::OpenPassage { strait } if full => {
                format!("{} opens to every ship", strait.label())
            }
            CrisisDemand::OpenPassage { strait } => {
                format!("your ships pass {} for {years} years", strait.the())
            }
            CrisisDemand::RestoreFuel if full => "the valves open again".into(),
            CrisisDemand::RestoreFuel => "the valves open halfway".into(),
        }
    }
    pub(super) fn crisis_move_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        crisis: u64,
        action: &CrisisMove,
    ) -> Result<Quote, String> {
        use CrisisMove as M;
        let c = self
            .sc()
            .crisis(crisis)
            .ok_or("That crisis is already over.")?;
        let mut q = Quote::default();
        let leads = c.leads(actor);
        let leader_only = || leads.ok_or_else(|| "Only the two leaders can do this.".to_string());
        if !matches!(
            action,
            M::AcceptCompromise | M::GiveWay | M::GoToWar | M::Back { .. }
        ) && let Some(free) = c.next_move.get(actor).filter(|d| **d > self.day)
        {
            return Err(format!(
                "Your last move is still sinking in. Next move on {}.",
                spelled(*free)
            ));
        }
        let foe = name(content, c.leader(!leads.unwrap_or(true)));
        match action {
            M::Mobilise => {
                leader_only()?;
                if self.nation(actor).mobilisation == Mobilisation::Mobilised {
                    return Err("Your forces are already fully mobilised.".into());
                }
                q.influence = 12;
                q.lines = vec![
                    "Armed forces move one step closer to war, with the bill that brings".into(),
                    format!("Your resolve rises, and {foe} notices"),
                    "+14 escalation".into(),
                ];
            }
            M::ThreatenSanctions => {
                leader_only()?;
                q.influence = 10;
                q.lines = vec![
                    format!("Raises the price of defiance for {foe}"),
                    "+8 escalation".into(),
                ];
            }
            M::RallyCouncil => {
                leader_only()?;
                q.influence = 15;
                q.lines = vec![
                    format!(
                        "Undecided governments lean {} points your way",
                        self.rally_weight(actor)
                    ),
                    "+4 escalation".into(),
                ];
            }
            M::OfferCompromise => {
                let claimant = leader_only()?;
                if matches!(c.demand, CrisisDemand::ReleaseClient { .. }) {
                    return Err("A demand for independence can only be accepted or refused.".into());
                }
                if c.compromise.as_ref() == Some(actor) {
                    return Err("Your compromise is already on the table.".into());
                }
                if c.compromise.is_some() {
                    return Err(format!("{foe} has already tabled a compromise; answer it."));
                }
                q.influence = 6;
                q.lines = vec![
                    format!(
                        "Settle for less: {}",
                        self.demand_result(content, &c.claimant, &c.target, &c.demand, false)
                    ),
                    "−8 escalation, and your own resolve softens".into(),
                ];
                let other = c.leader(!claimant);
                if other != &self.player {
                    q.acceptance = Some(self.crisis_compromise(content, c, !claimant));
                }
            }
            M::BackChannel => {
                leader_only()?;
                q.influence = 8;
                q.lines = vec![
                    "−7 escalation, seen by nobody".into(),
                    "Both sides find it easier to settle".into(),
                ];
            }
            M::Sway {
                power,
                promise,
                favour,
            } => {
                let claimant = leader_only()?;
                let who = self.other_power(content, actor, power)?;
                self.crisis_side_legal(content, c, power, claimant)?;
                if power == &self.player {
                    return Err(format!("{who} answers to nobody but itself."));
                }
                if let Some(day) = c.approached.get(power).filter(|d| **d > self.day) {
                    return Err(format!("{who} has heard enough until {}.", spelled(*day)));
                }
                self.article_legal(content, actor, power, promise)?;
                if *favour && self.sc().esteem(actor, power).favours == 0 {
                    return Err(format!("{who} owes you no favour."));
                }
                q.influence = 10;
                q.lines = vec![
                    format!("{who} takes your side, and fights if it comes to war"),
                    format!(
                        "You owe them: {}, for three years once the crisis ends",
                        article_text(content, promise).to_lowercase_first()
                    ),
                ];
                q.acceptance = Some(self.crisis_sway(content, c, actor, power, promise, *favour));
            }
            M::AcceptCompromise => {
                let claimant = leader_only()?;
                if c.compromise.as_ref() != Some(c.leader(!claimant)) {
                    return Err(format!("{foe} has not tabled a compromise."));
                }
                q.lines = vec![
                    format!(
                        "The crisis ends: {}",
                        self.demand_result(content, &c.claimant, &c.target, &c.demand, false)
                    ),
                    "+3 prestige for both sides".into(),
                    "Trust grows a little".into(),
                ];
            }
            M::GiveWay => {
                let claimant = leader_only()?;
                q.lines = if claimant {
                    vec![
                        "You drop the demand".into(),
                        format!("−10 prestige; +6 for {foe}"),
                        "Promises to those who backed you still stand".into(),
                    ]
                } else {
                    vec![
                        format!(
                            "You give in: {}",
                            self.demand_result(content, &c.claimant, &c.target, &c.demand, true)
                        ),
                        format!("−10 prestige; +8 for {foe}"),
                    ]
                };
            }
            M::GoToWar => {
                if leader_only()? {
                    if c.phase != CrisisPhase::Brink {
                        return Err(
                            "It is too early for war. The crisis must reach the brink.".into()
                        );
                    }
                    self.war_legal(content, actor, &c.target)?;
                } else {
                    return Err("Only the side that made the demand can carry it to war.".into());
                }
                q.influence = 15;
                let names = |list: &[CountryId]| {
                    and_list(&list.iter().map(|b| name(content, b)).collect::<Vec<_>>())
                };
                q.lines = vec![
                    format!(
                        "War with {foe}, for {}",
                        c.demand.war_goal().label().to_lowercase()
                    ),
                    "Winning also enforces your demand".into(),
                    "+8 infamy instead of the +28 of an unprovoked war".into(),
                ];
                if !c.claimant_backers.is_empty() {
                    q.lines.push(format!(
                        "{} will fight beside you",
                        names(&c.claimant_backers)
                    ));
                }
                if !c.target_backers.is_empty() {
                    q.lines
                        .push(format!("{} will fight for {foe}", names(&c.target_backers)));
                }
            }
            M::Back { claimant } => {
                if leads.is_some() {
                    return Err("This is your own crisis.".into());
                }
                self.crisis_side_legal(content, c, actor, *claimant)?;
                let friend = name(content, c.leader(*claimant));
                let foe = name(content, c.leader(!claimant));
                q.influence = 12;
                q.lines = vec![
                    format!("You stand with {friend}, and fight beside them if it comes to war"),
                    format!("+15 opinion and +10 trust with {friend}, who owes you a favour"),
                    format!("−15 opinion with {foe}"),
                ];
            }
            M::Mediate => {
                if c.side(actor).is_some() {
                    return Err("Only a government that has not taken sides can mediate.".into());
                }
                if c.mediators.contains(actor) {
                    return Err("Your mediator is already at the table.".into());
                }
                q.influence = 18;
                q.lines = vec![
                    "−14 escalation, and both sides find it easier to settle".into(),
                    "+6 prestige if they reach a settlement".into(),
                    "You can still pick a side later".into(),
                ];
            }
        }
        Ok(q)
    }
    pub(super) fn rally_weight(&self, id: &CountryId) -> i32 {
        (5 + self.nation(id).prestige / 10 - self.infamy(id) / 10).max(2)
    }
}
