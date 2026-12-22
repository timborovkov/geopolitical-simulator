//! Trade as statecraft: graded sanctions, embargoes and negotiated trade deals.
//!
//! A sanctions case is a package of measures one government holds against another.
//! `Pact::Sanctions` stays the plain fact that some package is in force between two
//! powers, and `Relation::sanctioned_by` names the government whose package is oldest;
//! both are kept in step with the cases here. Trade deals are articles of ordinary
//! treaties, so the treaty table, its explained answers and its counter-offers serve
//! them too.
//!
//! Every number is an AUTHORED GAME VALUE. That Cuba, Iran, North Korea and Myanmar
//! were under United States measures in January 2000 is well known; the exact package,
//! demand and strength given to each here is chosen for play.
mod ai;
mod articles;
mod deals;
mod orders;
mod price;
mod sanctions;
mod views;
pub use articles::*;
pub use deals::*;
pub use orders::*;
pub use price::*;
pub use sanctions::*;
pub use views::*;

use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TradeState {
    /// Sorted by the government that imposed them, then by target.
    pub sanctions: Vec<SanctionsCase>,
    /// Signed deals that a parliament has yet to approve.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending: Vec<PendingDeal>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disputes: Vec<TradeDispute>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TradeOrder {
    /// Impose a package, or change the one already in force.
    Sanction {
        target: CountryId,
        plan: SanctionsPlan,
    },
    LiftSanctions {
        target: CountryId,
    },
    /// Ask another government to join sanctions already in force.
    AskToJoin {
        target: CountryId,
        partner: CountryId,
        /// Call in a favour the partner owes.
        #[serde(default)]
        favour: bool,
    },
    /// What to do about sanctions another government holds against you.
    AnswerSanctions {
        by: CountryId,
        answer: SanctionsAnswer,
    },
    /// Producers of one fuel stop selling it to one buyer together.
    EnergyCoalition {
        target: CountryId,
        good: Good,
        with: Vec<CountryId>,
    },
    /// Win votes at home for a deal awaiting approval.
    BackDeal {
        deal: u64,
    },
    WithdrawDeal {
        deal: u64,
    },
    SettleDispute {
        dispute: u64,
        settlement: DisputeSettlement,
    },
}
/// A letter to the player asking for help against a third government.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TradeAppeal {
    JoinSanctions { target: CountryId },
    JoinEmbargo { target: CountryId, good: Good },
}

/// Lasting effects owned by this system.
const OWN_SOURCES: [&str; 4] = [
    "Standing up to sanctions",
    "Hardship under sanctions",
    "Impatience with your own sanctions",
    "Arms embargo against you",
];

impl TradeState {
    pub(in crate::strategy) fn opening(content: &Content) -> Self {
        Self {
            sanctions: sanctions::opening_cases(content),
            ..Self::default()
        }
    }
    /// Technology measures in force on the first day already bar the laboratories.
    pub(in crate::strategy) fn open_with(&mut self, labs: &mut LabState, since: CampaignDay) {
        for c in &mut self.sanctions {
            if c.has(SanctionMeasure::Technology) && !labs.controls(&c.by, &c.target) {
                labs.controls.push(TechControl {
                    owner: c.by.clone(),
                    target: c.target.clone(),
                    since,
                });
                c.labs = true;
            }
        }
    }
    pub fn case(&self, by: &CountryId, target: &CountryId) -> Option<&SanctionsCase> {
        self.sanctions
            .iter()
            .find(|c| &c.by == by && &c.target == target)
    }
    fn case_mut(&mut self, by: &CountryId, target: &CountryId) -> Option<&mut SanctionsCase> {
        self.sanctions
            .iter_mut()
            .find(|c| &c.by == by && &c.target == target)
    }
    /// Packages held against one government.
    pub fn against<'a>(
        &'a self,
        id: &'a CountryId,
    ) -> impl Iterator<Item = &'a SanctionsCase> + 'a {
        self.sanctions.iter().filter(move |c| &c.target == id)
    }
    /// Packages one government holds against others.
    pub fn imposed_by<'a>(
        &'a self,
        id: &'a CountryId,
    ) -> impl Iterator<Item = &'a SanctionsCase> + 'a {
        self.sanctions.iter().filter(move |c| &c.by == id)
    }
    /// How far sanctions close the road from a seller to a buyer, in thousandths.
    pub(in crate::strategy) fn denial(
        &self,
        seller: &CountryId,
        buyer: &CountryId,
        good: Good,
    ) -> i64 {
        self.sanctions
            .iter()
            .filter(|c| {
                (&c.by == seller && &c.target == buyer) || (&c.by == buyer && &c.target == seller)
            })
            .filter(|c| c.closes(good))
            .map(|c| i64::from(c.bite) * (1000 - i64::from(c.adapted) / 3) / 1000)
            .max()
            .unwrap_or(0)
    }
}
impl World {
    pub fn trade_state(&self) -> Option<&TradeState> {
        Some(&self.strategy.as_ref()?.trade)
    }
    fn tr(&self) -> &TradeState {
        &self.st().trade
    }
    fn tr_mut(&mut self) -> &mut TradeState {
        &mut self.st_mut().trade
    }
    fn competitive(&self, content: &Content, id: &CountryId) -> bool {
        self.governing_regime(content, id)
            .is_ok_and(|r| r.competitive())
    }
    /// Every day, after statecraft and the theatre have moved.
    pub(in crate::strategy) fn trade_daily(&mut self, content: &Content) {
        self.reconcile_sanctions(content);
        self.step_pending_deals(content);
        self.step_disputes(content);
    }
    /// Every thirtieth day.
    pub(in crate::strategy) fn trade_monthly(&mut self, content: &Content) {
        self.step_sanctions(content);
        self.refresh_trade(content);
    }
    /// After every strategic order, whoever gave it.
    pub(in crate::strategy) fn trade_witness(
        &mut self,
        content: &Content,
        id: &CountryId,
        action: &StrategyAction,
        tightened: bool,
    ) {
        self.reconcile_sanctions(content);
        if tightened && let StrategyAction::Industry(order) = action {
            self.open_disputes(content, id, order);
        }
    }
    /// Rebuild the lasting effects of sanctions on both sides.
    pub(in crate::strategy) fn refresh_trade(&mut self, content: &Content) {
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in ids {
            let wanted = self.sanction_effects(content, &id);
            let n = self.nation_mut(&id);
            let current: Vec<(&str, EffectKind, i32)> = n
                .modifiers
                .iter()
                .filter(|m| m.until.is_none() && OWN_SOURCES.contains(&m.source.as_str()))
                .map(|m| (m.source.as_str(), m.kind, m.amount))
                .collect();
            if current != wanted {
                n.modifiers
                    .retain(|m| m.until.is_some() || !OWN_SOURCES.contains(&m.source.as_str()));
                for (source, kind, amount) in wanted {
                    n.set_modifier(source, kind, amount);
                }
            }
        }
    }
    pub(in crate::strategy) fn trade_validate(&self) -> Result<(), String> {
        let state = self.st();
        let s = &state.trade;
        let fail = |what: &str| Err(format!("Invalid trade state: {what}"));
        let known = |c: &CountryId| state.nations.contains_key(c);
        let day = self.day;
        let permille = |v: i32| (0..=1000).contains(&v);
        if s.sanctions.iter().any(|c| {
            c.by == c.target
                || !known(&c.by)
                || !known(&c.target)
                || c.since > day
                || !measures_sane(&c.measures)
                || !permille(c.bite)
                || !permille(c.adapted)
                || !(0..=100).contains(&c.fatigue)
                || !c.demand.known(state)
                || c.led_by.as_ref().is_some_and(|l| !known(l) || l == &c.by)
                || !state.has_pact(&c.by, &c.target, Pact::Sanctions)
        }) || s
            .sanctions
            .windows(2)
            .any(|w| (&w[0].by, &w[0].target) >= (&w[1].by, &w[1].target))
        {
            return fail("sanctions");
        }
        if s.pending.iter().any(|p| {
            p.id >= state.next_id
                || p.from == p.to
                || !known(&p.from)
                || !known(&p.to)
                || p.vote_on <= day
                || p.lobbied.values().any(|v| !(1..=MAX_LOBBYING).contains(v))
                || !p
                    .draft
                    .give
                    .iter()
                    .chain(&p.draft.want)
                    .all(|x| x.known(state))
        }) {
            return fail("deals awaiting approval");
        }
        if s.disputes.iter().any(|d| {
            d.id >= state.next_id
                || d.opened > day
                || d.due <= day
                || !state.statecraft.treaties.iter().any(|t| {
                    t.id == d.treaty && t.binds(&d.against) && t.other(&d.against) == &d.by
                })
        }) {
            return fail("trade disputes");
        }
        Ok(())
    }
}
