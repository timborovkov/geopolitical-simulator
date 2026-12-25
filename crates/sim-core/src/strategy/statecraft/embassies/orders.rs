//! Embassy orders: what they cost, who may give them and what they change.
use super::*;
use EmbassyOrder as E;

/// Days for which an expulsion still counts as an answer to theirs.
const ANSWER_DAYS: u32 = 30;
const EXPEL_REST: u32 = 60;
const SUMMON_REST: u32 = 90;
pub(super) const RESTAFF_DAYS: u32 = 180;

/// Influence and ten-thousandths of GDP for reaching a level.
fn raise_price(level: Ties) -> (i32, i32) {
    match level {
        Ties::Severed => (0, 0),
        Ties::Interests => (10, 0),
        Ties::Charge => (10, 1),
        Ties::Embassy => (15, 1),
        Ties::Mission => (25, 3),
    }
}
pub(super) fn later(day: CampaignDay, days: u32) -> CampaignDay {
    CampaignDay::new(day.units() + days)
}
impl World {
    /// Years since a pair last quarrelled over diplomats, or since the campaign opened.
    fn quiet_years(&self, content: &Content, a: &CountryId, b: &CountryId) -> i32 {
        let start = content.start_day().map_or(0, CampaignDay::units);
        let since = self
            .em()
            .link(a, b)
            .and_then(|l| l.last_quarrel)
            .map_or(start, CampaignDay::units);
        (self.day.units().saturating_sub(since) / 360) as i32
    }
    /// How `to` answers when `from` asks for closer relations.
    pub fn raise_answer(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        level: Ties,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        match level {
            Ties::Severed | Ties::Interests => a.add("Talking costs nothing", 14),
            Ties::Charge => a.add("A flag of one's own is useful", 8),
            Ties::Embassy => a.add("Ambassadors are the normal state of affairs", 5),
            Ties::Mission => a.add("Hundreds more foreigners to watch", -14),
        }
        a.add("Opinion of you", state.opinion(from, to) / 3);
        a.add("Trust in your word", self.trust(to, from) / 8);
        if state.has_pact(from, to, Pact::Alliance) {
            a.add("Your alliance", 10);
        }
        if state.has_pact(from, to, Pact::Sanctions) {
            a.add("Sanctions between you", -12);
        }
        if self.sc().is_rival(from, to) || self.sc().is_rival(to, from) {
            a.add("Declared rivalry", -12);
        }
        let quarrel = self.em().link(from, to).and_then(|l| l.last_quarrel);
        let years = self.quiet_years(content, from, to);
        if quarrel.is_some() && years < 1 {
            a.add("The quarrel is still fresh", -12);
        }
        if level < Ties::Mission {
            a.add("A lack of contact helps neither side", years.min(12));
        }
        a.add("Your infamy", -(self.infamy(from) - 20).max(0) / 4);
        a
    }
    /// How `host` answers when `guest` offers to come.
    pub fn visit_answer(
        &self,
        content: &Content,
        guest: &CountryId,
        host: &CountryId,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        a.add("A state banquet is always welcome", 6);
        a.add("Opinion of you", state.opinion(guest, host) / 3);
        a.add("Trust in your word", self.trust(host, guest) / 8);
        a.add(
            "Your international standing",
            (state.nations[guest].prestige - 45) / 5,
        );
        if self.sc().is_rival(guest, host) || self.sc().is_rival(host, guest) {
            a.add("Declared rivalry", -12);
        }
        a.add("Your infamy", -(self.infamy(guest) - 20).max(0) / 3);
        let talent = self.talent(guest, host);
        a.add(
            "Your ambassador prepares the ground",
            talent.warmth.max(0) + talent.treaty / 2,
        );
        a.add(
            "Time has passed since the last quarrel",
            self.quiet_years(content, guest, host).min(5),
        );
        a
    }
    /// (opinion, trust, prestige for the guest) of a visit today.
    fn visit_worth(&self, guest: &CountryId, host: &CountryId) -> (i32, i32, i32) {
        if self.st().opinion(guest, host) < 0 {
            (12, 5, 4)
        } else {
            (7, 3, 2)
        }
    }
    fn visit_legal(
        &self,
        content: &Content,
        guest: &CountryId,
        host: &CountryId,
    ) -> Result<(), String> {
        let them = name(content, host);
        if self.ties(guest, host) < Ties::Embassy {
            return Err(format!("A state visit needs full embassies with {them}."));
        }
        if self
            .sc()
            .crises
            .iter()
            .any(|c| c.leads(guest).is_some() && c.leads(host).is_some())
        {
            return Err("Nobody travels in the middle of a crisis.".into());
        }
        if self.st().wars_of(guest).next().is_some() {
            return Err("The leader stays at home while the country is at war.".into());
        }
        if let Some(day) = self
            .em()
            .link(guest, host)
            .and_then(|l| l.next_visit)
            .filter(|d| *d > self.day)
        {
            return Err(format!(
                "The last visit is too recent. Ask again after {}.",
                spelled(day)
            ));
        }
        if let Some(v) = self
            .em()
            .visits
            .iter()
            .rev()
            .find(|v| &v.guest == guest)
            .filter(|v| later(v.day, VISIT_REST_DAYS) > self.day)
        {
            return Err(format!(
                "The leader has only just travelled. Free again on {}.",
                spelled(later(v.day, VISIT_REST_DAYS))
            ));
        }
        Ok(())
    }
    /// An expulsion that answers one of theirs costs less and ends the round.
    pub fn is_answer(&self, by: &CountryId, against: &CountryId) -> bool {
        self.em()
            .link(by, against)
            .and_then(|l| l.post(against).expel_after)
            .is_some_and(|d| d.units() > self.day.units() + EXPEL_REST - ANSWER_DAYS)
    }
    fn regional_legal(&self, content: &Content, id: &CountryId, code: &str) -> Result<(), String> {
        let state = self.st();
        if !state.minors.contains_key(code) {
            return Err("Unknown state.".into());
        }
        let place = target_name(content, code);
        if self.regional_embassy(id, code) {
            return Err(format!("You already run a regional embassy in {place}."));
        }
        self.occupied_refusal(content, code)?;
        if self.pledged_out(id, code).is_some() {
            return Err(format!("A treaty keeps you out of {place}."));
        }
        if self.share_in(id, code) < 10 {
            return Err(format!(
                "You are strangers in {place}. An envoy must win a 10% share first."
            ));
        }
        let slots = self.regional_embassy_slots(content, id);
        if self.em().regional_of(id).count() >= slots {
            return Err(format!(
                "Your ministry can staff {slots} regional embassies. Close one first."
            ));
        }
        Ok(())
    }
    pub(in crate::strategy::statecraft) fn embassy_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &EmbassyOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        match order {
            E::Raise { target } => {
                let them = self.other_power(content, actor, target)?;
                self.raise_legal(content, actor, target)?;
                let Some(next) = self.ties(actor, target).raised() else {
                    return Err(format!("Relations with {them} are as close as they get."));
                };
                if let Some(day) = self
                    .em()
                    .link(actor, target)
                    .and_then(|l| l.settled_until)
                    .filter(|d| *d > self.day)
                {
                    return Err(format!(
                        "{them} will not discuss it again before {}.",
                        spelled(day)
                    ));
                }
                if target == &self.player && self.sc().offers.iter().any(|o| &o.from == actor) {
                    return Err("An offer is already on the table.".into());
                }
                let (influence, cash) = raise_price(next);
                q.influence = influence;
                q.cash = Money(self.bps(content, actor, cash));
                q.lines = Self::level_lines(next, &them);
                if target != &self.player {
                    q.acceptance = Some(self.raise_answer(content, actor, target, next));
                }
            }
            E::Lower { target } => {
                let them = self.other_power(content, actor, target)?;
                let level = self.ties(actor, target);
                let Some(next) = level.lowered().filter(|l| *l > Ties::Severed) else {
                    return Err("The next step down is to break off relations.".into());
                };
                q.lines = Self::level_lines(next, &them);
                q.lines.push(format!("−6 opinion with {them}"));
                q.lines.push(
                    "They need not agree. Going back up takes both sides and half a year".into(),
                );
            }
            E::Sever { target } => {
                let them = self.other_power(content, actor, target)?;
                if self.ties(actor, target) == Ties::Severed {
                    return Err(format!("You have no relations with {them} to break off."));
                }
                if self.st().has_pact(actor, target, Pact::Alliance)
                    || self.sc().share_org(actor, target)
                {
                    return Err(format!(
                        "{them} is your partner; leave that arrangement first."
                    ));
                }
                q.influence = 10;
                q.lines = vec![
                    format!("−20 opinion and −15 trust with {them}"),
                    "+2 world tension".into(),
                    "All diplomats go home on both sides".into(),
                    "No new treaties or pacts; those in force run on".into(),
                    format!("A trade agreement earns {}% less", -Ties::Severed.trade()),
                    "Talks about returning cannot start for a year".into(),
                ];
            }
            E::Appoint { target, calling } => {
                let them = self.other_power(content, actor, target)?;
                if self.ties(actor, target) < Ties::Embassy {
                    return Err(format!("Only a full embassy in {them} has an ambassador."));
                }
                let post = self.em().link(actor, target).map(|l| l.post(actor));
                if post.is_some_and(|p| p.recalled_until.is_some()) {
                    return Err(
                        "Your ambassador is at home for consultations. Send them back first."
                            .into(),
                    );
                }
                let sitting = post.and_then(|p| p.ambassador.as_ref());
                let list = self.ambassador_candidates(content, actor, target);
                let c = list
                    .iter()
                    .find(|c| c.calling == *calling)
                    .ok_or("That person is no longer available.")?;
                q.influence = match sitting {
                    None => 3,
                    Some(a) if later(a.since, 360) > self.day => 12,
                    Some(_) => 6,
                };
                q.lines = vec![
                    format!("{}, {}", c.name, c.title.to_lowercase()),
                    calling.strength().into(),
                    calling.weakness().into(),
                    format!("Serves until {}", spelled(later(self.day, c.days))),
                ];
                if let Some(a) = sitting {
                    q.lines.push(format!("Replaces {}", a.name));
                }
            }
            E::Recall { target } => {
                let them = self.other_power(content, actor, target)?;
                if self.ambassador(actor, target).is_none() {
                    return Err(format!("You have no ambassador at work in {them}."));
                }
                q.influence = 3;
                q.lines = vec![
                    format!("−4 opinion with {them}"),
                    "In a crisis your demands and refusals carry more weight".into(),
                    "The embassy goes on without its ambassador's help or warnings".into(),
                    format!(
                        "Returns on {} at the latest",
                        spelled(later(self.day, RECALL_DAYS))
                    ),
                ];
            }
            E::SendBack { target } => {
                let them = self.other_power(content, actor, target)?;
                if self
                    .em()
                    .link(actor, target)
                    .is_none_or(|l| l.post(actor).recalled_until.is_none())
                {
                    return Err("Your ambassador has not been called home.".into());
                }
                q.lines = vec![
                    format!("+3 opinion with {them}"),
                    "The ambassador goes back to work".into(),
                ];
            }
            E::Expel { target } => {
                let them = self.other_power(content, actor, target)?;
                if self.ties(actor, target) < Ties::Charge {
                    return Err(format!("{them} has hardly any diplomats left to expel."));
                }
                let answer = self.is_answer(actor, target);
                let link = self.em().link(actor, target);
                if let Some(day) = link
                    .and_then(|l| l.post(actor).expel_after)
                    .filter(|d| *d > self.day)
                {
                    return Err(format!(
                        "You expelled a group only recently. The next cannot go before {}.",
                        spelled(day)
                    ));
                }
                q.influence = if answer { 3 } else { 8 };
                q.lines = vec![
                    format!("−{} opinion with {them}", if answer { 4 } else { 8 }),
                    "Their embassy loses staff for about half a year: less cover, fewer reports"
                        .into(),
                    "−8 strength for any network they run here".into(),
                    if answer {
                        "Answers their expulsion: they rarely strike again".into()
                    } else {
                        "They will most likely answer in kind within days".into()
                    },
                ];
                if link.is_some_and(|l| l.post(target).staff_lost + 1 >= EMPTY_HOUSE) {
                    q.lines.push(
                        "Too few are left to keep the embassy going: relations drop a level".into(),
                    );
                }
            }
            E::Summon { target } => {
                let them = self.other_power(content, actor, target)?;
                if self.ties(actor, target) < Ties::Charge {
                    return Err(format!("{them} has nobody here to call in."));
                }
                if let Some(day) = self
                    .em()
                    .link(actor, target)
                    .and_then(|l| l.post(actor).summon_after)
                    .filter(|d| *d > self.day)
                {
                    return Err(format!(
                        "Another complaint so soon would be ignored. Wait until {}.",
                        spelled(day)
                    ));
                }
                q.influence = 4;
                q.lines = vec![
                    format!("−3 opinion with {them}"),
                    "Pressed on the spot, they show what their cabinet intends".into(),
                    "Any network they run here learns to be careful: −5 strength".into(),
                ];
            }
            E::Visit { target } => {
                let them = self.other_power(content, actor, target)?;
                self.visit_legal(content, actor, target)?;
                if target == &self.player && self.sc().offers.iter().any(|o| &o.from == actor) {
                    return Err("An offer is already on the table.".into());
                }
                q.influence = 15;
                q.cash = Money(self.bps(content, actor, 2));
                q.lines = self.visit_lines(actor, target, &them, true);
                if target != &self.player {
                    q.acceptance = Some(self.visit_answer(content, actor, target));
                }
            }
            E::Settle { trouble, option } => {
                return self.trouble_terms(content, actor, *trouble, *option);
            }
            E::OpenRegional { state } => {
                self.regional_legal(content, actor, state)?;
                let place = target_name(content, state);
                q.influence = 15;
                q.cash = Money(self.bps(content, actor, 1));
                q.lines = vec![
                    format!(
                        "Without an envoy your share in {place} stops drifting down {REGIONAL_HOLD} points sooner"
                    ),
                    format!("An envoy posted there wins {REGIONAL_HELP} point a month more"),
                    "Costs 0.01% of GDP a year and 0.01 influence a day".into(),
                    format!(
                        "Uses 1 of the {} regional embassies you can staff",
                        self.regional_embassy_slots(content, actor)
                    ),
                ];
            }
            E::CloseRegional { state } => {
                if !self.regional_embassy(actor, state) {
                    return Err("You run no regional embassy there.".into());
                }
                q.lines = vec![
                    "Frees its staff for another state".into(),
                    "Your share starts to drift down again".into(),
                ];
            }
        }
        Ok(q)
    }
    pub(super) fn raise_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        let them = name(content, target);
        if self.st().at_war(actor, target) {
            return Err(format!("You are at war with {them}."));
        }
        if self
            .sc()
            .crises
            .iter()
            .any(|c| c.leads(actor).is_some() && c.leads(target).is_some())
        {
            return Err("Not while you face each other in a crisis.".into());
        }
        if self.ties(actor, target) == Ties::Embassy {
            if self.st().has_pact(actor, target, Pact::Sanctions) {
                return Err("Sanctions stand in the way of a larger mission.".into());
            }
            for id in [actor, target] {
                if self.em().missions(id) >= MAX_MISSIONS {
                    return Err(format!(
                        "{} already runs {MAX_MISSIONS} large missions.",
                        name(content, id)
                    ));
                }
            }
        }
        Ok(())
    }
    fn level_lines(level: Ties, them: &str) -> Vec<String> {
        let mut lines = vec![format!("{} with {them}. {}", level.label(), level.about())];
        if level.treaty() != 0 {
            lines.push(format!("{:+} to answers on treaties", level.treaty()).replace('-', "−"));
        }
        if level.trade() != 0 {
            lines.push(
                format!("{:+}% income from a trade agreement", level.trade()).replace('-', "−"),
            );
        }
        if level.cover() != 0 {
            lines.push(
                format!("{:+} a month for networks on both sides", level.cover()).replace('-', "−"),
            );
        }
        match level {
            Ties::Embassy => lines.push("You can send an ambassador of your choice".into()),
            Ties::Mission => lines.push("Costs each side 0.01 influence a day".into()),
            _ => {}
        }
        lines
    }
    fn visit_lines(
        &self,
        guest: &CountryId,
        host: &CountryId,
        them: &str,
        travelling: bool,
    ) -> Vec<String> {
        let (opinion, trust, pride) = self.visit_worth(guest, host);
        let mut lines = vec![
            format!("+{opinion} opinion with {them}"),
            format!("+{trust} trust on both sides"),
            format!("+{} prestige for you", if travelling { pride } else { 1 }),
        ];
        if self.st().opinion(guest, host) < 0 {
            lines.push("A visit between cold governments counts for more".into());
        }
        if travelling {
            lines.push(format!(
                "The leader cannot travel again for {VISIT_REST_DAYS} days, nor to them for {VISIT_PAIR_DAYS}"
            ));
        }
        lines
    }
    /// Terms of a letter about embassies on the player's desk.
    pub(in crate::strategy::statecraft) fn embassy_offer_terms(
        &self,
        content: &Content,
        from: &CountryId,
        offer: EmbassyOffer,
        q: &mut Quote,
    ) -> Result<(), String> {
        let me = &self.player;
        let them = name(content, from);
        match offer {
            EmbassyOffer::Raise(level) => {
                self.raise_legal(content, me, from)?;
                if self.ties(me, from).raised() != Some(level) {
                    return Err("Relations have changed since the letter was written.".into());
                }
                q.cash = Money(self.bps(content, me, raise_price(level).1));
                q.lines = Self::level_lines(level, &them);
            }
            EmbassyOffer::Visit => {
                self.visit_legal(content, from, me)?;
                q.cash = Money(self.bps(content, me, 1));
                q.lines = self.visit_lines(from, me, &them, false);
            }
        }
        Ok(())
    }
    pub(in crate::strategy::statecraft) fn accept_embassy_offer(
        &mut self,
        content: &Content,
        from: &CountryId,
        offer: EmbassyOffer,
        quote: &Quote,
    ) {
        let me = self.player.clone();
        self.embassy_pay(&me, quote);
        match offer {
            EmbassyOffer::Raise(level) => self.raise_ties(content, from, &me, level),
            EmbassyOffer::Visit => self.hold_visit(content, from, &me),
        }
    }
    fn embassy_pay(&mut self, id: &CountryId, quote: &Quote) {
        if quote.cash.0 > 0 {
            self.strategy_spend(
                id,
                Account::External,
                quote.cash.0,
                "Embassies abroad",
                false,
            );
        }
    }
    /// Move to a level and tidy up both houses.
    pub(super) fn set_ties(&mut self, a: &CountryId, b: &CountryId, level: Ties) {
        let day = self.day;
        let link = self.em_mut().link_mut(a, b);
        let before = link.level;
        link.level = level;
        for post in [&mut link.a_post, &mut link.b_post] {
            if level < Ties::Embassy {
                post.ambassador = None;
                post.vacant_since = None;
                post.recalled_until = None;
            } else if before < Ties::Embassy {
                post.vacant_since = Some(day);
            }
            if level < before {
                post.staff_lost = 0;
                post.restaffed = None;
            }
        }
    }
    fn raise_ties(&mut self, content: &Content, from: &CountryId, to: &CountryId, level: Ties) {
        self.set_ties(from, to, level);
        let until = later(self.day, 180);
        self.em_mut().link_mut(from, to).settled_until = Some(until);
        self.incident(from, to, "Closer diplomatic relations", 4);
        let (a, b) = (name(content, from), name(content, to));
        let text = match level {
            Ties::Severed | Ties::Interests => {
                format!("{a} and {b} open interests sections and talk again.")
            }
            Ties::Charge => {
                format!("{a} and {b} raise their flags again. Chargés d'affaires take over.")
            }
            Ties::Embassy => format!("{a} and {b} exchange ambassadors."),
            Ties::Mission => format!("{a} and {b} agree on large missions in both capitals."),
        };
        if level == Ties::Mission {
            self.event(from, false, text.clone());
            self.event(to, false, text);
        } else {
            self.world_news(&[from, to], &text);
        }
    }
    fn hold_visit(&mut self, content: &Content, guest: &CountryId, host: &CountryId) {
        let (opinion, trust, pride) = self.visit_worth(guest, host);
        let historic = self.st().opinion(guest, host) < 0;
        let day = self.day;
        self.incident(guest, host, "A state visit", opinion);
        self.shift_trust(guest, host, trust);
        self.shift_trust(host, guest, trust);
        self.nation_mut(guest).gain_prestige(pride);
        self.nation_mut(host).gain_prestige(1);
        let state = self.em_mut();
        state.link_mut(guest, host).next_visit = Some(later(day, VISIT_PAIR_DAYS));
        state.visits.push(StateVisit {
            guest: guest.clone(),
            host: host.clone(),
            day,
        });
        if state.visits.len() > 40 {
            state.visits.remove(0);
        }
        let (a, b) = (name(content, guest), name(content, host));
        let text = if historic {
            format!("After years of coldness the leader of {a} pays a state visit to {b}.")
        } else {
            format!("The leader of {a} pays a state visit to {b}.")
        };
        if historic {
            self.world_news(&[guest, host], &text);
        } else {
            self.event(guest, false, text.clone());
            self.event(host, false, text);
        }
    }
    /// One round of staff is gone. A house that is emptied closes a level lower.
    pub(super) fn lose_staff(&mut self, content: &Content, owner: &CountryId, host: &CountryId) {
        let day = self.day;
        let link = self.em_mut().link_mut(owner, host);
        link.last_quarrel = Some(day);
        let level = link.level;
        let post = link.post_mut(owner);
        post.staff_lost += 1;
        post.restaffed = Some(later(day, RESTAFF_DAYS));
        if post.staff_lost < EMPTY_HOUSE {
            return;
        }
        post.staff_lost = 0;
        post.restaffed = None;
        if let Some(next) = level.lowered().filter(|l| *l > Ties::Severed) {
            self.set_ties(owner, host, next);
            let (a, b) = (name(content, owner), name(content, host));
            self.world_news(
                &[owner, host],
                &format!(
                    "The embassy of {a} in {b} is too empty to go on. Relations fall to {}.",
                    next.label().to_lowercase()
                ),
            );
        }
    }
    fn expel(&mut self, content: &Content, id: &CountryId, target: &CountryId) {
        let answer = self.is_answer(id, target);
        let day = self.day;
        self.incident(
            id,
            target,
            if answer {
                "Expulsions answered in kind"
            } else {
                "Diplomats expelled"
            },
            if answer { -4 } else { -8 },
        );
        self.em_mut().link_mut(id, target).post_mut(id).expel_after = Some(later(day, EXPEL_REST));
        self.lose_staff(content, target, id);
        self.weaken_network(target, id, 8);
        let (me, them) = (name(content, id), name(content, target));
        let text = if answer {
            format!("{me} answers in kind and expels diplomats of {them}.")
        } else {
            format!("{me} expels diplomats of {them}.")
        };
        self.world_news(&[id, target], &text);
        self.em_mut()
            .reprisals
            .retain(|r| !(&r.by == id && &r.against == target));
        let odds = if answer { 12 } else { 85 };
        if self.roll(&format!("reprisal:{}:{}", target.0, id.0), 100) < odds {
            self.plan_reprisal(target, id);
        }
    }
    /// The other cabinet decides to expel somebody within the week or so.
    pub(super) fn plan_reprisal(&mut self, by: &CountryId, against: &CountryId) {
        if by == &self.player {
            return;
        }
        let days = 3 + self.roll(&format!("reprisal-day:{}:{}", by.0, against.0), 8) as u32;
        let day = later(self.day, days);
        let list = &mut self.em_mut().reprisals;
        if !list.iter().any(|r| &r.by == by && &r.against == against) {
            list.push(Reprisal {
                by: by.clone(),
                against: against.clone(),
                day,
            });
        }
    }
    fn weaken_network(&mut self, owner: &CountryId, target: &CountryId, by: i32) {
        if let Some(x) = self
            .sc_mut()
            .networks
            .iter_mut()
            .find(|x| &x.owner == owner && &x.target == target)
        {
            nudge(&mut x.strength, -by, 1, 100);
        }
    }
    pub(in crate::strategy::statecraft) fn apply_embassy(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &EmbassyOrder,
        quote: &Quote,
    ) {
        let me = name(content, id);
        let player = self.player.clone();
        let day = self.day;
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        match order {
            E::Raise { target } | E::Visit { target } => {
                let them = name(content, target);
                let raise = matches!(order, E::Raise { .. });
                let next = self.ties(id, target).raised().unwrap_or(Ties::Mission);
                if target == &player {
                    let kind = if raise {
                        EmbassyOffer::Raise(next)
                    } else {
                        EmbassyOffer::Visit
                    };
                    let expires = later(day, OFFER_DAYS);
                    let state = self.st_mut();
                    let offer = state.allocate();
                    state.statecraft.offers.push(StatecraftOffer {
                        id: offer,
                        from: id.clone(),
                        kind: StatecraftOfferKind::Embassy(kind),
                        expires,
                    });
                    let link = self.em_mut().link_mut(id, target);
                    if raise {
                        link.settled_until = Some(later(day, 360));
                    } else {
                        link.next_visit = Some(later(day, 360));
                    }
                    self.event(id, false, format!("A letter goes to {them}."));
                    self.event(
                        target,
                        true,
                        if raise {
                            format!(
                                "{me} proposes closer relations: {}.",
                                next.label().to_lowercase()
                            )
                        } else {
                            format!("The leader of {me} would like to pay you a state visit.")
                        },
                    );
                } else if refused {
                    let link = self.em_mut().link_mut(id, target);
                    if raise {
                        link.settled_until = Some(later(day, 90));
                    } else {
                        link.next_visit = Some(later(day, 90));
                    }
                    self.event(
                        id,
                        false,
                        if raise {
                            format!("{them} does not want closer relations yet.")
                        } else {
                            format!("{them} regrets that no date can be found for a visit.")
                        },
                    );
                } else {
                    self.embassy_pay(id, quote);
                    if raise {
                        self.raise_ties(content, id, target, next);
                    } else {
                        self.hold_visit(content, id, target);
                    }
                }
            }
            E::Lower { target } => {
                let Some(next) = self.ties(id, target).lowered() else {
                    return;
                };
                self.set_ties(id, target, next);
                let link = self.em_mut().link_mut(id, target);
                link.settled_until = Some(later(day, 180));
                link.last_quarrel = Some(day);
                self.incident(id, target, "Relations downgraded", -6);
                let them = name(content, target);
                self.world_news(
                    &[id, target],
                    &format!(
                        "{me} downgrades its relations with {them} to {}.",
                        next.label().to_lowercase()
                    ),
                );
            }
            E::Sever { target } => {
                self.sever_ties(id, target);
                self.em_mut().link_mut(id, target).settled_until = Some(later(day, 360));
                self.incident(id, target, "Relations broken off", -20);
                self.add_ground(content, target, id, GroundKind::EmbassyAffair, None, 12);
                self.shift_trust(id, target, -15);
                self.shift_trust(target, id, -15);
                self.shift_tension(2);
                let them = name(content, target);
                self.world_news(
                    &[id, target],
                    &format!("{me} breaks off diplomatic relations with {them}."),
                );
            }
            E::Appoint { target, calling } => {
                let list = self.ambassador_candidates(content, id, target);
                let Some(c) = list.into_iter().find(|c| c.calling == *calling) else {
                    return;
                };
                self.event(
                    id,
                    false,
                    format!(
                        "{} takes up the embassy in {}.",
                        c.name,
                        name(content, target)
                    ),
                );
                let post = self.em_mut().link_mut(id, target).post_mut(id);
                post.vacant_since = None;
                post.ambassador = Some(Ambassador {
                    name: c.name,
                    calling: c.calling,
                    since: day,
                    until: later(day, c.days),
                });
            }
            E::Recall { target } => {
                let link = self.em_mut().link_mut(id, target);
                link.last_quarrel = Some(day);
                link.post_mut(id).recalled_until = Some(later(day, RECALL_DAYS));
                self.incident(id, target, "An ambassador called home", -4);
                let them = name(content, target);
                self.event(
                    id,
                    false,
                    format!("Your ambassador in {them} is called home for consultations."),
                );
                self.event(
                    target,
                    target == &player,
                    format!("{me} calls its ambassador home for consultations."),
                );
            }
            E::SendBack { target } => {
                self.em_mut()
                    .link_mut(id, target)
                    .post_mut(id)
                    .recalled_until = None;
                self.incident(id, target, "An ambassador returned", 3);
                let them = name(content, target);
                self.event(id, false, format!("Your ambassador returns to {them}."));
                self.event(target, false, format!("The ambassador of {me} is back."));
            }
            E::Expel { target } => self.expel(content, id, target),
            E::Summon { target } => {
                self.em_mut().link_mut(id, target).post_mut(id).summon_after =
                    Some(later(day, SUMMON_REST));
                self.incident(id, target, "An ambassador called in", -3);
                self.weaken_network(target, id, 5);
                let them = name(content, target);
                if id == &player {
                    let text = match self.cabinet_intention(content, target) {
                        Some(intention) => {
                            let text = self.intention_text(content, target, &intention);
                            self.em_mut()
                                .reports
                                .insert(target.clone(), EmbassyReport { day, intention });
                            text
                        }
                        None => "They have nothing against you worth reporting.".into(),
                    };
                    self.event(
                        id,
                        false,
                        format!("The ambassador of {them} is called in. {text}"),
                    );
                } else {
                    self.event(id, false, format!("The ambassador of {them} is called in."));
                }
                self.event(
                    target,
                    target == &player,
                    format!("{me} calls in your ambassador to complain."),
                );
            }
            E::Settle { trouble, option } => self.settle_trouble(content, *trouble, *option),
            E::OpenRegional { state } => {
                self.embassy_pay(id, quote);
                let list = &mut self.em_mut().regional;
                list.push(RegionalEmbassy {
                    owner: id.clone(),
                    state: state.clone(),
                    since: day,
                });
                list.sort_by(|a, b| (&a.owner, &a.state).cmp(&(&b.owner, &b.state)));
                let place = target_name(content, state);
                self.event(
                    id,
                    false,
                    format!("Your regional embassy opens in {place}."),
                );
            }
            E::CloseRegional { state } => {
                self.em_mut()
                    .regional
                    .retain(|r| !(&r.owner == id && &r.state == state));
                let place = target_name(content, state);
                self.event(
                    id,
                    false,
                    format!("Your regional embassy in {place} closes."),
                );
            }
        }
    }
    /// What a recalled ambassador or a broken relation adds to pressure in a crisis:
    /// how much more likely `me` is to yield to `foe`.
    pub(in crate::strategy::statecraft) fn embassy_pressure(
        &self,
        me: &CountryId,
        foe: &CountryId,
        a: &mut Acceptance,
    ) {
        let Some(link) = self.em().link(me, foe) else {
            return;
        };
        let fresh = link.last_quarrel.is_some_and(|d| later(d, 360) > self.day);
        if link.level == Ties::Severed && fresh {
            a.add("Relations have been broken off", 4);
        } else if link.post(foe).recalled_until.is_some() {
            a.add("The other side has called its ambassador home", 3);
        }
        if link.post(me).recalled_until.is_some() {
            a.add("Their own ambassador has been called home", -3);
        }
    }
}
