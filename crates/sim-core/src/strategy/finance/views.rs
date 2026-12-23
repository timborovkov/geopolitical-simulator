//! Read-only summaries for screens, other systems and tests.
use super::*;

/// One year of the repayment calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BondYear {
    pub year: u32,
    pub principal: i64,
    /// Average rate of what falls due, in basis points.
    pub rate: i32,
    pub foreign_money: i64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BondHolding {
    pub holder: CreditHolder,
    pub amount: i64,
}
impl World {
    /// What falls due in each calendar year, earliest first.
    pub fn bond_calendar(&self, id: &CountryId) -> Vec<BondYear> {
        let mut years: BTreeMap<u32, (i64, i64, i64)> = BTreeMap::new();
        for b in self.countries[id]
            .financing
            .iter()
            .flat_map(|f| &f.instruments)
        {
            let (Some(due), Some((_, _, fm, _))) = (b.maturity_day, b.bond_terms()) else {
                continue;
            };
            if b.outstanding.0 == 0 {
                continue;
            }
            let year = date(due.max(self.day))[..4].parse().unwrap_or(2000);
            let e = years.entry(year).or_default();
            e.0 += b.outstanding.0;
            e.1 += b.outstanding.0 * i64::from(b.annual_rate_bps.units());
            e.2 += if fm { b.outstanding.0 } else { 0 };
        }
        years
            .into_iter()
            .map(|(year, (principal, weighted, foreign_money))| BondYear {
                year,
                principal,
                rate: (weighted / principal.max(1)) as i32,
                foreign_money,
            })
            .collect()
    }
    /// Who holds the debt, largest first.
    pub fn bond_holdings(&self, id: &CountryId) -> Vec<BondHolding> {
        let mut by: BTreeMap<CreditHolder, i64> = BTreeMap::new();
        for b in self.countries[id]
            .financing
            .iter()
            .flat_map(|f| &f.instruments)
        {
            if let Some((h, ..)) = b.bond_terms()
                && b.outstanding.0 > 0
            {
                *by.entry(h.clone()).or_default() += b.outstanding.0;
            }
        }
        let mut list: Vec<BondHolding> = by
            .into_iter()
            .map(|(holder, amount)| BondHolding { holder, amount })
            .collect();
        list.sort_by_key(|h| std::cmp::Reverse(h.amount));
        list
    }
    /// Average rate on the whole debt, in basis points.
    pub fn average_debt_rate(&self, id: &CountryId) -> i32 {
        (self.yearly_interest(id) * 10_000 / self.countries[id].debt.0.max(1)) as i32
    }
    /// Debt owed in foreign money.
    pub fn foreign_money_debt(&self, id: &CountryId) -> i64 {
        self.countries[id]
            .financing
            .iter()
            .flat_map(|f| &f.instruments)
            .filter(|b| b.bond_terms().is_some_and(|t| t.2))
            .map(|b| b.outstanding.0)
            .sum()
    }
    /// For the negotiating table: what loans and stakes are worth to `from` with `to`.
    pub(in crate::strategy) fn credit_ties(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
    ) -> [(&'static str, i32); 2] {
        [
            (
                "The money they owe you",
                self.debt_leverage(content, from, to),
            ),
            (
                "Your stakes in their industry",
                self.stake_weight(content, from, to),
            ),
        ]
    }
}
