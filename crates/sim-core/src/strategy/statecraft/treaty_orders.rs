//! Treaty orders: proposing, signing, renewing, breaking and running out.
use super::super::views::name;
use super::*;

impl World {
    pub(super) fn treaty_order_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &StatecraftOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        match order {
            StatecraftOrder::ProposeTreaty { target, draft } => {
                let them = self.other_power(content, actor, target)?;
                self.treaty_legal(content, actor, target, draft)?;
                if let Some(day) = self
                    .st()
                    .relation(actor, target)
                    .and_then(|r| r.cooldown_until)
                    .filter(|d| *d > self.day)
                {
                    return Err(format!(
                        "{them} will hear nothing new until {}.",
                        spelled(day)
                    ));
                }
                if target == &self.player && self.sc().offers.iter().any(|o| &o.from == actor) {
                    return Err("An offer is already on the table.".into());
                }
                q.influence = 6 + 3 * (draft.give.len() + draft.want.len()) as i32;
                q.cash = Money(self.treaty_cash(content, actor, target, draft).0);
                let mirrored = TreatyDraft {
                    give: draft.want.clone(),
                    want: draft.give.clone(),
                    ..draft.clone()
                };
                q.lines = self.treaty_lines(content, target, actor, &mirrored);
                if target != &self.player {
                    q.acceptance = Some(self.treaty_acceptance(content, actor, target, draft));
                }
            }
            StatecraftOrder::BreakTreaty { treaty } => {
                let t = self
                    .sc()
                    .treaties
                    .iter()
                    .find(|t| t.id == *treaty && t.binds(actor))
                    .ok_or("That treaty is no longer in force.")?;
                let them = name(content, t.other(actor));
                q.lines = if t.imposed {
                    vec![
                        format!("−15 trust and −15 opinion with {them}"),
                        format!("+3 infamy; {them} may press its demand again"),
                    ]
                } else {
                    vec![
                        format!("−35 trust and −25 opinion with {them}"),
                        "−6 trust from everyone else".into(),
                        "+7 infamy and −5 prestige".into(),
                    ]
                };
            }
            StatecraftOrder::RenewTreaty { treaty } => {
                let t = self
                    .sc()
                    .treaties
                    .iter()
                    .find(|t| t.id == *treaty && t.binds(actor))
                    .ok_or("That treaty is no longer in force.")?;
                let opens = CampaignDay::new(t.expires.units().saturating_sub(RENEWAL_DAYS));
                if opens > self.day {
                    return Err(format!("Renewal talks open on {}.", spelled(opens)));
                }
                let other = t.other(actor);
                let them = name(content, other);
                if self.st().at_war(actor, other)
                    || self.st().has_pact(actor, other, Pact::Sanctions)
                {
                    return Err(format!("{them} is in no mood to renew anything."));
                }
                q.influence = 8;
                q.lines = vec![format!(
                    "Extends the treaty with {them} by {} years",
                    t.years
                )];
                if other != &self.player {
                    let lasting = |list: &[TreatyArticle]| {
                        list.iter().filter(|x| !x.immediate()).cloned().collect()
                    };
                    let mut answer = self.treaty_acceptance(
                        content,
                        actor,
                        other,
                        &TreatyDraft {
                            give: lasting(t.gives(actor)),
                            want: lasting(t.gives(other)),
                            years: t.years,
                            favour: false,
                        },
                    );
                    answer.add(
                        "The habit of a working treaty",
                        if t.imposed { -10 } else { 14 },
                    );
                    q.acceptance = Some(answer);
                }
            }
            _ => return Err("Not a treaty order.".into()),
        }
        Ok(q)
    }
    pub(super) fn apply_treaty_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &StatecraftOrder,
        quote: &Quote,
    ) {
        let me = name(content, id);
        let player = self.player.clone();
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        match order {
            StatecraftOrder::ProposeTreaty { target, draft } => {
                let them = name(content, target);
                if target == &player {
                    let expires = CampaignDay::new(self.day.units() + OFFER_DAYS);
                    let state = self.st_mut();
                    let offer = state.allocate();
                    state.statecraft.offers.push(StatecraftOffer {
                        id: offer,
                        from: id.clone(),
                        kind: StatecraftOfferKind::Treaty(draft.clone()),
                        expires,
                    });
                    self.set_cooldown(id, target, 180);
                    self.event(id, false, format!("Treaty draft sent to {them}."));
                    self.event(
                        target,
                        true,
                        format!(
                            "{me} sends a treaty draft. It stands until {}.",
                            spelled(expires)
                        ),
                    );
                } else if refused {
                    self.set_cooldown(id, target, 20);
                    self.event(
                        id,
                        false,
                        format!("{them} will not sign the treaty as drafted."),
                    );
                } else {
                    self.sign_treaty(content, id, target, draft);
                    self.set_cooldown(id, target, 45);
                }
            }
            StatecraftOrder::BreakTreaty { treaty } => self.break_treaty(content, id, *treaty),
            StatecraftOrder::RenewTreaty { treaty } => {
                let Some(t) = self.sc().treaties.iter().find(|t| t.id == *treaty).cloned() else {
                    return;
                };
                let other = t.other(id).clone();
                let them = name(content, &other);
                if refused {
                    self.event(id, false, format!("{them} lets the treaty run out."));
                    return;
                }
                for x in &mut self.sc_mut().treaties {
                    if x.id == *treaty {
                        x.expires = CampaignDay::new(x.expires.units() + 365 * x.years);
                        x.imposed = false;
                    }
                }
                self.reprice_contracts(*treaty);
                self.shift_trust(id, &other, 6);
                self.shift_trust(&other, id, 6);
                self.event(id, false, format!("Treaty with {them} renewed."));
                self.event(
                    &other,
                    other == player,
                    format!("Treaty with {me} renewed."),
                );
            }
            _ => {}
        }
    }
    /// Agree to a draft written by `from`; trade deals may need a parliament first.
    pub(super) fn sign_treaty(
        &mut self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) {
        if !self.hold_for_approval(content, from, to, draft) {
            self.seal_treaty(content, from, to, draft);
        }
    }
    /// Put a draft written by `from` into force.
    pub(in crate::strategy) fn seal_treaty(
        &mut self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) {
        if draft.favour {
            self.spend_favour(from, to);
        }
        self.enact_treaty(
            content,
            from,
            to,
            &draft.give,
            &draft.want,
            draft.years,
            false,
        );
        self.feel_deal(content, from, to, &draft.give, &draft.want);
        self.feel_deal(content, to, from, &draft.want, &draft.give);
        self.shift_trust(from, to, 4);
        self.shift_trust(to, from, 4);
        self.st_mut().shift_opinion(from, to, 6);
        let (a, b) = (name(content, from), name(content, to));
        let summary = |list: &[TreatyArticle]| {
            if list.is_empty() {
                "nothing".to_string()
            } else {
                and_list(
                    &list
                        .iter()
                        .map(|x| article_text(content, x).to_lowercase_first())
                        .collect::<Vec<_>>(),
                )
            }
        };
        let text = format!(
            "{a} and {b} sign a treaty: {a} gives {}; {b} gives {}.",
            summary(&draft.give),
            summary(&draft.want)
        );
        let player = self.player.clone();
        self.event(from, false, text.clone());
        self.event(to, false, text.clone());
        // Only deals that touch the player's friends, rivals or neighbours are news.
        let watching = from != &player
            && to != &player
            && [from, to].into_iter().any(|x| {
                self.sc().is_rival(&player, x) || self.st().has_pact(&player, x, Pact::Alliance)
            });
        if watching {
            self.event(&player, false, format!("World news: {text}"));
        }
    }
    /// Create the treaty and settle everything that happens on signature.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::strategy) fn enact_treaty(
        &mut self,
        content: &Content,
        a: &CountryId,
        b: &CountryId,
        a_gives: &[TreatyArticle],
        b_gives: &[TreatyArticle],
        years: u32,
        imposed: bool,
    ) {
        use TreatyArticle as A;
        for (giver, taker, list) in [(a, b, a_gives), (b, a, b_gives)] {
            for x in list {
                let cash = self.article_cash(content, giver, taker, x);
                if cash > 0 {
                    let paid = self.strategy_spend(
                        giver,
                        Account::External,
                        cash,
                        "Treaty payment sent",
                        false,
                    );
                    if paid > 0 {
                        self.strategy_receive(taker, paid, "Treaty payment received");
                    }
                }
                match x {
                    A::Favour => self.owe_favour(taker, giver),
                    A::DebtRelief => {
                        self.nation_mut(giver).gain_prestige(1);
                        self.redeem_public_debt(content, taker, cash);
                    }
                    A::Extradition
                        if self.is_competitive(content, giver)
                            && !self.is_competitive(content, taker) =>
                    {
                        self.nation_mut(giver).gain_prestige(-3);
                    }
                    A::PoliticalReform => {
                        let c = &mut **self.countries.get_mut(giver).expect("country");
                        nudge(&mut c.elite_support, -8, 0, 100);
                        self.nation_mut(taker).gain_prestige(3);
                    }
                    A::SphereRecognition { state } => {
                        if let Some(m) = self.st_mut().minors.get_mut(state) {
                            if let Some(v) = m.influence.get_mut(giver) {
                                *v = (*v - 15).max(1);
                            }
                            m.gain(taker, 10);
                        }
                        self.recall_from(giver, state);
                    }
                    A::NonInterference { state } => self.recall_from(giver, state),
                    A::Nuclear(x) => self.nuclear_article_signed(content, giver, taker, x),
                    _ => {}
                }
            }
        }
        let lasting = |list: &[TreatyArticle]| -> Vec<TreatyArticle> {
            list.iter().filter(|x| !x.immediate()).cloned().collect()
        };
        let (a_gives, b_gives) = (lasting(a_gives), lasting(b_gives));
        // A deal of one-off payments leaves goodwill but no text to administer.
        if !(a_gives.is_empty() && b_gives.is_empty()) {
            let signed = self.day;
            let state = self.st_mut();
            let id = state.allocate();
            state.statecraft.treaties.push(Treaty {
                id,
                a: a.clone(),
                b: b.clone(),
                a_gives,
                b_gives,
                signed,
                expires: CampaignDay::new(signed.units() + 365 * years),
                years,
                imposed,
            });
        }
        self.review_spheres(content);
        self.refresh_statecraft(content);
    }
    pub(super) fn recall_from(&mut self, id: &CountryId, code: &str) {
        self.nation_mut(id).envoys.retain(|e| e.target != code);
    }
    pub(in crate::strategy) fn break_treaty(
        &mut self,
        content: &Content,
        id: &CountryId,
        treaty: u64,
    ) {
        let list = &mut self.sc_mut().treaties;
        let Some(index) = list.iter().position(|t| t.id == treaty) else {
            return;
        };
        let t = list.remove(index);
        let other = t.other(id).clone();
        let (me, them) = (name(content, id), name(content, &other));
        if t.imposed {
            self.shift_trust(&other, id, -15);
            self.incident(id, &other, "Threw off an imposed treaty", -15);
            self.add_infamy(id, 3, &format!("Threw off a treaty imposed by {them}"));
        } else {
            self.add_ground(content, &other, id, GroundKind::BrokenTreaty, None, 26);
            self.shift_trust(&other, id, -35);
            self.shift_world_trust(id, &other, -6);
            self.incident(id, &other, "A broken treaty", -25);
            self.nation_mut(id).gain_prestige(-5);
            self.add_infamy(id, 7, &format!("Broke a treaty with {them}"));
        }
        self.world_news(
            &[id, &other],
            &format!("{me} breaks its treaty with {them}."),
        );
    }
    /// True while a treaty keeps `id` out of a regional state.
    pub fn pledged_out(&self, id: &CountryId, code: &str) -> Option<&Treaty> {
        self.strategy
            .as_ref()?
            .statecraft
            .treaties
            .iter()
            .find(|t| t.binds(id) && t.gives(id).iter().any(|x| x.place() == Some(code)))
    }
    /// Acting in a state one has promised to leave alone breaks that promise.
    pub(super) fn breach_pledges(&mut self, content: &Content, id: &CountryId, code: &str) {
        while let Some(t) = self.pledged_out(id, code).map(|t| t.id) {
            self.break_treaty(content, id, t);
        }
    }
    pub(super) fn expire_treaties(&mut self, content: &Content) {
        let day = self.day;
        let ended: Vec<Treaty> = self
            .sc()
            .treaties
            .iter()
            .filter(|t| t.expires <= day || self.st().at_war(&t.a, &t.b))
            .cloned()
            .collect();
        let player = self.player.clone();
        for t in ended {
            self.sc_mut().treaties.retain(|x| x.id != t.id);
            let kept = t.expires <= day;
            for (x, y) in [(&t.a, &t.b), (&t.b, &t.a)] {
                if kept && !t.imposed {
                    self.shift_trust(x, y, 10);
                }
                let them = name(content, y);
                self.event(
                    x,
                    false,
                    if kept {
                        format!("The treaty with {them} runs out with every promise kept.")
                    } else {
                        format!("War tears up the treaty with {them}.")
                    },
                );
            }
        }
        // One reminder when renewal talks open.
        let soon: Vec<CountryId> = self
            .sc()
            .treaties
            .iter()
            .filter(|t| {
                t.binds(&player) && !t.imposed && t.expires.units() == day.units() + RENEWAL_DAYS
            })
            .map(|t| t.other(&player).clone())
            .collect();
        for other in soon {
            let them = name(content, &other);
            self.event(
                &player,
                false,
                format!("The treaty with {them} ends in six months. Renewal talks are open."),
            );
        }
    }
}
