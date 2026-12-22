//! Read-only summaries of trade politics for clients.
use super::super::views::name;
use super::*;

/// One package as a reader on either side needs to see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SanctionsView {
    /// Yearly loss today to the target and to the government enforcing it, in millions.
    pub target_loss: i64,
    pub own_loss: i64,
    /// Percent of the package's full weight that is felt today.
    pub strength: i32,
    /// Percent of the effect lost through third countries, and the main ones.
    pub leak: i32,
    pub routes: Vec<CountryId>,
    /// The target already does what was asked.
    pub met: bool,
}
impl World {
    pub fn sanctions_view(&self, content: &Content, case: &SanctionsCase) -> SanctionsView {
        let (target_loss, own_loss) = self.sanctions_cost_now(content, case);
        let (leak, routes) = self.sanction_leak(content, &case.by, &case.target, case.secondary);
        SanctionsView {
            target_loss,
            own_loss,
            strength: self.sanction_strength(content, case) / 10,
            leak: leak / 10,
            routes,
            met: self.demand_met(content, &case.by, &case.target, &case.demand),
        }
    }
    /// Treaties of one government that carry a promise about trade.
    pub fn trade_deals(&self, id: &CountryId) -> Vec<&Treaty> {
        self.strategy.as_ref().map_or(vec![], |s| {
            s.statecraft
                .treaties
                .iter()
                .filter(|t| t.binds(id))
                .filter(|t| {
                    t.a_gives.iter().chain(&t.b_gives).any(|x| {
                        matches!(
                            x,
                            TreatyArticle::Trade(_)
                                | TreatyArticle::TradeAccess
                                | TreatyArticle::EnergySupply
                        )
                    })
                })
                .collect()
        })
    }
    /// "3 months, still tightening": where a package stands in its life.
    pub fn sanctions_stage(&self, content: &Content, case: &SanctionsCase) -> String {
        let months = case.months(self.day);
        let stage = if case.bite < 1000 {
            "still tightening"
        } else if case.adapted < 150 {
            "at full strength"
        } else if case.adapted < 400 {
            "they are adapting"
        } else {
            "they have largely adapted"
        };
        if case.inherited(content) {
            format!("Since before 2000, {stage}")
        } else if months == 0 {
            format!("New, {stage}")
        } else if months < 24 {
            format!(
                "{months} month{}, {stage}",
                if months == 1 { "" } else { "s" }
            )
        } else {
            format!("{} years, {stage}", months / 12)
        }
    }
    /// What needs an answer from one government's trade desk today.
    pub fn trade_worries(&self, content: &Content, id: &CountryId) -> Vec<String> {
        let Some(s) = self.trade_state() else {
            return vec![];
        };
        let mut out = vec![];
        for d in s.disputes.iter().filter(|d| &d.against == id) {
            out.push(format!(
                "{} disputes {}; settle by {}",
                name(content, &d.by),
                d.breach.text(),
                spelled(d.due)
            ));
        }
        for c in s.against(id).filter(|c| c.answer.is_none()) {
            out.push(format!(
                "Sanctions by {}: decide how to answer",
                name(content, &c.by)
            ));
        }
        for c in s.imposed_by(id) {
            if self.demand_met(content, &c.by, &c.target, &c.demand) {
                out.push(format!(
                    "{} has done what your sanctions asked",
                    name(content, &c.target)
                ));
            }
        }
        for p in s.pending.iter().filter(|p| p.voters.contains(id)) {
            out.push(format!(
                "The trade deal with {} goes to a vote on {}",
                name(content, p.other(id)),
                spelled(p.vote_on)
            ));
        }
        out
    }
}
