//! The life of a trade deal after the handshake: approval at home, disputes, renewal.
use super::super::views::{money_text, name};
use super::*;

pub const MAX_LOBBYING: i32 = 3;
/// Days a parliament takes over a trade deal, and days to settle a dispute.
pub const APPROVAL_DAYS: u32 = 90;
pub const DISPUTE_DAYS: u32 = 120;

/// A signed deal waiting for one or both parliaments.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingDeal {
    pub id: u64,
    pub from: CountryId,
    pub to: CountryId,
    /// Written from the sender's side.
    pub draft: TreatyDraft,
    /// Governments whose parliaments have to agree.
    pub voters: Vec<CountryId>,
    pub vote_on: CampaignDay,
    /// Rounds of persuasion paid for, by government.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lobbied: BTreeMap<CountryId, i32>,
}
impl PendingDeal {
    pub fn other(&self, id: &CountryId) -> &CountryId {
        if &self.from == id {
            &self.to
        } else {
            &self.from
        }
    }
    pub fn binds(&self, id: &CountryId) -> bool {
        &self.from == id || &self.to == id
    }
    /// What `id` promises and what it receives.
    pub fn sides(&self, id: &CountryId) -> (&[TreatyArticle], &[TreatyArticle]) {
        if &self.from == id {
            (&self.draft.give, &self.draft.want)
        } else {
            (&self.draft.want, &self.draft.give)
        }
    }
    pub fn rounds(&self, id: &CountryId) -> i32 {
        self.lobbied.get(id).copied().unwrap_or(0)
    }
}
/// An act that goes against a trade article.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TradeBreach {
    Tariff { good: Good },
    Exports { good: Good },
    Embargo { good: Good },
}
impl TradeBreach {
    pub fn good(self) -> Good {
        match self {
            Self::Tariff { good } | Self::Exports { good } | Self::Embargo { good } => good,
        }
    }
    pub fn text(&self) -> String {
        match self {
            Self::Tariff { good } => format!("a higher {} tariff", good.lower()),
            Self::Exports { good } => format!("limits on {} exports", good.lower()),
            Self::Embargo { good } => format!("an embargo on {}", good.lower()),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TradeDispute {
    pub id: u64,
    pub treaty: u64,
    /// The government that complains.
    pub by: CountryId,
    pub against: CountryId,
    pub breach: TradeBreach,
    pub opened: CampaignDay,
    pub due: CampaignDay,
}
simple_enum!(DisputeSettlement { Comply => "Undo the measure", Compensate => "Pay compensation" });

impl World {
    pub(super) fn pending_deal(&self, id: &CountryId, deal: u64) -> Result<&PendingDeal, String> {
        self.tr()
            .pending
            .iter()
            .find(|p| p.id == deal && p.binds(id))
            .ok_or_else(|| "That deal is no longer waiting.".into())
    }
    /// Governments whose parliaments would have to approve a draft.
    pub fn approval_needed(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) -> Vec<CountryId> {
        let heavy = draft
            .give
            .iter()
            .chain(&draft.want)
            .any(|x| matches!(x, TreatyArticle::Trade(t) if t.needs_approval()));
        if !heavy {
            return vec![];
        }
        [from, to]
            .into_iter()
            .filter(|c| self.competitive(content, c))
            .cloned()
            .collect()
    }
    /// How a parliament leans on a deal. Zero is an even chance.
    pub fn approval_odds(
        &self,
        content: &Content,
        id: &CountryId,
        other: &CountryId,
        gives: &[TreatyArticle],
        gets: &[TreatyArticle],
        lobbied: i32,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Most deals pass", 18);
        a.add(
            "Your majority",
            (self.countries[id].legislative_support - 50) / 2,
        );
        a.add(
            format!("Opinion of {}", name(content, other)),
            self.st().opinion(id, other) / 6,
        );
        let (mut won, mut lost) = (0i64, 0i64);
        for (_, v) in self.deal_sectors(id, other, gives, gets) {
            if v > 0 {
                won += v;
            } else {
                lost -= v;
            }
        }
        let felt = |v: i64| (v * 10_000 / self.gdp(content, id)).min(12) as i32;
        a.add("Industries that gain", felt(won));
        a.add("Industries that lose", -felt(lost) * 2);
        a.add("Arguments made at home", 12 * lobbied);
        a
    }
    /// Percent chance that a parliament approves.
    pub fn approval_chance(odds: &Acceptance) -> i32 {
        (50 + odds.score()).clamp(5, 95)
    }
    /// Put a fresh deal before the parliaments that must approve it. False when it can
    /// take effect at once.
    pub(in crate::strategy) fn hold_for_approval(
        &mut self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) -> bool {
        let voters = self.approval_needed(content, from, to, draft);
        if voters.is_empty() {
            return false;
        }
        let vote_on = CampaignDay::new(self.day.units() + APPROVAL_DAYS);
        let id = self.st_mut().allocate();
        self.tr_mut().pending.push(PendingDeal {
            id,
            from: from.clone(),
            to: to.clone(),
            draft: draft.clone(),
            voters,
            vote_on,
            lobbied: BTreeMap::new(),
        });
        for (x, y) in [(from, to), (to, from)] {
            let them = name(content, y);
            self.event(
                x,
                false,
                format!(
                    "Trade deal with {them} signed. Parliament decides on {}.",
                    spelled(vote_on)
                ),
            );
        }
        true
    }
    pub(super) fn step_pending_deals(&mut self, content: &Content) {
        let day = self.day;
        let player = self.player.clone();
        let due: Vec<PendingDeal> = self
            .tr()
            .pending
            .iter()
            .filter(|p| {
                p.vote_on <= day
                    || self.st().at_war(&p.from, &p.to)
                    || self.st().has_pact(&p.from, &p.to, Pact::Sanctions)
            })
            .cloned()
            .collect();
        for p in due {
            self.tr_mut().pending.retain(|x| x.id != p.id);
            let failed = p
                .voters
                .iter()
                .find(|v| {
                    let (gives, gets) = p.sides(v);
                    let odds = self.approval_odds(content, v, p.other(v), gives, gets, p.rounds(v));
                    self.roll(&format!("approve:{}:{}", p.id, v.0), 100)
                        >= Self::approval_chance(&odds)
                })
                .cloned();
            let dead = p.vote_on > day
                || self
                    .treaty_legal(content, &p.from, &p.to, &p.draft)
                    .is_err();
            if !dead && failed.is_none() {
                self.seal_treaty(content, &p.from, &p.to, &p.draft);
                continue;
            }
            for x in [&p.from, &p.to] {
                let them = name(content, p.other(x));
                let text = match &failed {
                    Some(v) if !dead => {
                        format!(
                            "Parliament in {} rejects the trade deal with {them}.",
                            name(content, v)
                        )
                    }
                    _ => format!("Events have overtaken the trade deal with {them}."),
                };
                self.event(x, x == &player, text);
            }
        }
    }
    /// Home politics of a deal that has just taken effect.
    pub(in crate::strategy) fn feel_deal(
        &mut self,
        content: &Content,
        id: &CountryId,
        other: &CountryId,
        gives: &[TreatyArticle],
        gets: &[TreatyArticle],
    ) {
        let rows = self.deal_sectors(id, other, gives, gets);
        let reason = format!("Trade deal with {}", name(content, other));
        let whole = self.gdp(content, id);
        let felt = |v: i64| (v.abs() * 10_000 / whole).clamp(1, 5) as i32;
        let won: i64 = rows.iter().map(|r| r.1.max(0)).sum();
        let farms: i64 = rows
            .iter()
            .filter(|r| r.0 == Good::Grain)
            .map(|r| r.1)
            .sum();
        let jobs: i64 = rows
            .iter()
            .filter(|r| r.0 != Good::Grain)
            .map(|r| r.1.min(0))
            .sum();
        let mut moods = vec![];
        if won > 0 {
            moods.push((GroupKind::Business, felt(won)));
        }
        if farms != 0 {
            moods.push((GroupKind::Farmers, farms.signum() as i32 * felt(farms)));
        }
        if jobs < 0 {
            moods.push((GroupKind::Labour, -felt(jobs)));
        }
        for (kind, amount) in moods {
            self.group_remember(id, MemoryTopic::Group(kind), amount, 540, &reason);
        }
    }

    // ---- Disputes --------------------------------------------------------------

    /// A government has just tightened its trade rules: who was promised otherwise?
    pub(super) fn open_disputes(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &IndustryOrder,
    ) {
        use TradeArticle as T;
        let (breach, only) = match order {
            IndustryOrder::SetTariff { good, .. } => (TradeBreach::Tariff { good: *good }, None),
            IndustryOrder::SetExports { good, .. } => (TradeBreach::Exports { good: *good }, None),
            IndustryOrder::Embargo { good, target } => {
                (TradeBreach::Embargo { good: *good }, Some(target))
            }
            _ => return,
        };
        let broken = |t: &Treaty| {
            let promised = |f: &dyn Fn(&T) -> bool| {
                t.gives(id)
                    .iter()
                    .any(|x| matches!(x, TreatyArticle::Trade(a) if f(a)))
            };
            let free = TreatyArticle::Trade(T::FreeTrade);
            let free = t.a_gives.contains(&free) || t.b_gives.contains(&free);
            let favoured = free || promised(&|a| *a == T::MostFavoured);
            let supplies = |good: Good| {
                promised(&|a| matches!(a, T::SupplyContract { good: g, .. } if *g == good))
            };
            match breach {
                TradeBreach::Tariff { good } => {
                    promised(&|a| *a == T::TariffCut { good })
                        || favoured && self.trade_flow(t.other(id), id, good) > 0
                }
                TradeBreach::Exports { good } => supplies(good),
                TradeBreach::Embargo { good } => favoured || supplies(good),
            }
        };
        let hit: Vec<(u64, CountryId)> = self
            .st()
            .statecraft
            .treaties
            .iter()
            .filter(|t| t.binds(id) && only.is_none_or(|o| t.binds(o)) && broken(t))
            .map(|t| (t.id, t.other(id).clone()))
            .collect();
        let player = self.player.clone();
        for (treaty, by) in hit {
            if self.tr().disputes.iter().any(|d| d.treaty == treaty) {
                continue;
            }
            let opened = self.day;
            let due = CampaignDay::new(opened.units() + DISPUTE_DAYS);
            let dispute = self.st_mut().allocate();
            self.tr_mut().disputes.push(TradeDispute {
                id: dispute,
                treaty,
                by: by.clone(),
                against: id.clone(),
                breach,
                opened,
                due,
            });
            self.st_mut().shift_opinion(id, &by, -4);
            let (me, them) = (name(content, id), name(content, &by));
            self.event(
                id,
                id == &player,
                format!(
                    "{them} opens a trade dispute over {}. Settle it by {} or the treaty falls.",
                    breach.text(),
                    spelled(due)
                ),
            );
            self.event(
                &by,
                by == player,
                format!(
                    "{me} goes against your trade deal with {}. A dispute is open.",
                    breach.text()
                ),
            );
        }
    }
    /// Compensation a dispute would cost, in millions.
    fn compensation(&self, content: &Content, d: &TradeDispute) -> i64 {
        let good = d.breach.good();
        let flow = self
            .trade_flow(&d.by, &d.against, good)
            .max(self.trade_flow(&d.against, &d.by, good));
        (flow / 10)
            .min(self.gdp(content, &d.against) * 15 / 10_000)
            .min(self.gdp(content, &d.by) * 40 / 10_000)
            .max(1)
    }
    pub(super) fn dispute_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        dispute: u64,
        settlement: DisputeSettlement,
    ) -> Result<Quote, String> {
        let d = self
            .tr()
            .disputes
            .iter()
            .find(|d| d.id == dispute && &d.against == actor)
            .ok_or("That dispute is over.")?;
        let them = name(content, &d.by);
        let mut q = Quote::default();
        match settlement {
            DisputeSettlement::Comply => {
                q.lines = vec![
                    match d.breach {
                        TradeBreach::Tariff { good } => {
                            format!("The {} tariff goes back to zero", good.lower())
                        }
                        TradeBreach::Exports { good } => {
                            format!("{} may be exported freely again", good.label())
                        }
                        TradeBreach::Embargo { good } => {
                            format!("You sell {} to {them} again", good.lower())
                        }
                    },
                    format!("+4 opinion with {them}"),
                    "The treaty stands".into(),
                ];
            }
            DisputeSettlement::Compensate => {
                q.cash = Money(self.compensation(content, d));
                q.lines = vec![
                    format!("{} goes to {them}", money_text(q.cash.0)),
                    "The measure and the treaty both stand".into(),
                ];
            }
        }
        Ok(q)
    }
    pub(super) fn settle_dispute(
        &mut self,
        content: &Content,
        id: &CountryId,
        dispute: u64,
        settlement: DisputeSettlement,
        cash: i64,
    ) {
        let Some(at) = self.tr().disputes.iter().position(|d| d.id == dispute) else {
            return;
        };
        let d = self.tr_mut().disputes.remove(at);
        let (me, them) = (name(content, id), name(content, &d.by));
        match settlement {
            DisputeSettlement::Comply => {
                let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                match d.breach {
                    TradeBreach::Tariff { good } => n.tariffs[good.index()] = 0,
                    TradeBreach::Exports { good } => {
                        n.controls[good.index()] = ExportControl::Open;
                    }
                    TradeBreach::Embargo { good } => {
                        n.embargoes.retain(|e| e.target != d.by || e.good != good);
                    }
                }
                self.st_mut().shift_opinion(id, &d.by, 4);
            }
            DisputeSettlement::Compensate => {
                let paid = self.strategy_spend(
                    id,
                    Account::External,
                    cash,
                    "Compensation in a trade dispute",
                    false,
                );
                if paid > 0 {
                    self.strategy_receive(&d.by, paid, "Compensation from a trade dispute");
                }
            }
        }
        self.event(
            id,
            false,
            format!("The trade dispute with {them} is settled."),
        );
        let own = d.by == self.player;
        self.event(
            &d.by,
            own,
            format!(
                "{me} settles the trade dispute: {}.",
                settlement.label().to_lowercase()
            ),
        );
    }
    pub(super) fn step_disputes(&mut self, content: &Content) {
        let day = self.day;
        let state = self.st_mut();
        let treaties = &state.statecraft.treaties;
        state
            .trade
            .disputes
            .retain(|d| treaties.iter().any(|t| t.id == d.treaty));
        let due: Vec<TradeDispute> = self
            .tr()
            .disputes
            .iter()
            .filter(|d| d.due <= day)
            .cloned()
            .collect();
        for d in due {
            self.tr_mut().disputes.retain(|x| x.id != d.id);
            self.break_treaty(content, &d.against, d.treaty);
        }
    }
    /// Contracts are renewed at the price of the day.
    pub(in crate::strategy) fn reprice_contracts(&mut self, treaty: u64) {
        let state = self.st_mut();
        let prices = state.industry.prices;
        for t in state
            .statecraft
            .treaties
            .iter_mut()
            .filter(|t| t.id == treaty)
        {
            for x in t.a_gives.iter_mut().chain(&mut t.b_gives) {
                if let TreatyArticle::Trade(TradeArticle::SupplyContract { good, price }) = x {
                    *price = prices[good.index()] / 100;
                }
            }
        }
    }
}
