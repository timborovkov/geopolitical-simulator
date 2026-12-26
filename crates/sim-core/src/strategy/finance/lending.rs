//! Loans between governments, and the strings attached.
use super::*;

pub const FRIENDLY_LOAN_YEARS: u32 = 10;

impl World {
    /// What one government owes another.
    pub fn owed_between(&self, lender: &CountryId, debtor: &CountryId) -> i64 {
        self.countries
            .get(debtor)
            .and_then(|c| c.financing.as_ref())
            .map_or(0, |f| {
                f.instruments
                    .iter()
                    .filter(|b| matches!(b.bond_terms(), Some((CreditHolder::State(s), ..)) if s == lender))
                    .map(|b| b.outstanding.0)
                    .sum()
            })
    }
    /// Points a debtor gives its creditor at any negotiating table.
    pub fn debt_leverage(&self, content: &Content, lender: &CountryId, debtor: &CountryId) -> i32 {
        let owed = self.owed_between(lender, debtor);
        if owed <= 0 {
            0
        } else {
            (owed * 10_000 / self.gdp(content, debtor) / 40).clamp(1, 10) as i32
        }
    }
    /// Money already placed with others.
    pub fn lent_out(&self, lender: &CountryId) -> Vec<(CountryId, i64)> {
        self.countries
            .keys()
            .map(|c| (c.clone(), self.owed_between(lender, c)))
            .filter(|(_, v)| *v > 0)
            .collect()
    }
    /// Would this government take a loan from that one?
    pub(super) fn loan_welcome(
        &self,
        content: &Content,
        lender: &CountryId,
        debtor: &CountryId,
        amount: i64,
        rate: i32,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let market = self.borrowing_rate(content, debtor, BondTerm::Medium, true);
        a.add(
            "Cheaper than the market",
            ((market - rate) / 12).clamp(-30, 30),
        );
        let cash = self.countries[debtor].available_cash().0 * 100 / self.gdp(content, debtor);
        a.add(
            "Need for money",
            (12 - 4 * cash.clamp(0, 6) as i32).max(-12),
        );
        if self.market_closed(debtor).is_some() {
            a.add("Nobody else will lend", 20);
        }
        a.add("Opinion of you", self.st().opinion(lender, debtor) / 5);
        a.add(
            "Fear of owing you too much",
            -(((self.owed_between(lender, debtor) + amount) * 100 / self.gdp(content, debtor))
                as i32
                * 2),
        );
        if self.rivals_with(lender, debtor) || self.rivals_with(debtor, lender) {
            a.add("Declared rivalry", -25);
        }
        a
    }
    /// Two real payments: out of one treasury, into the other.
    pub(super) fn lend_between(
        &mut self,
        content: &Content,
        lender: &CountryId,
        debtor: &CountryId,
        amount: i64,
        rate: i32,
    ) -> i64 {
        let room = self.countries[debtor].accounts.external.0;
        let paid = self.pay(
            lender,
            Account::Treasury,
            Account::External,
            amount.min(room),
            "Loan to another state",
        );
        self.countries
            .get_mut(lender)
            .expect("country")
            .budget
            .capital
            .0 += paid;
        let term = BondTerm::Medium;
        let got = self.borrow_from(
            debtor,
            CreditHolder::State(lender.clone()),
            term,
            true,
            paid,
            rate,
            "Loan from another state",
        );
        debug_assert_eq!(got, paid);
        self.st_mut().shift_opinion(lender, debtor, 6);
        let (a, b) = (name(content, lender), name(content, debtor));
        let text = format!(
            "{a} lends {b} {} for five years at {}.",
            money_text(paid),
            rate_text(rate)
        );
        self.event(lender, false, text.clone());
        self.event(debtor, false, text.clone());
        self.world_news(&[lender, debtor], &text);
        got
    }
    /// The borrower's daily interest reaches the lending treasury once a month.
    pub(super) fn collect_loan_interest(&mut self, _content: &Content, id: &CountryId) {
        if self.countries[id].arrears_external.0 > 0 {
            return;
        }
        let mut due: BTreeMap<CountryId, i64> = BTreeMap::new();
        if let Some(f) = &self.countries[id].financing {
            for b in &f.instruments {
                if let Some((CreditHolder::State(s), _, _, false)) = b.bond_terms() {
                    let days = self
                        .day
                        .units()
                        .saturating_sub(b.issued_day.units())
                        .min(30);
                    *due.entry(s.clone()).or_default() +=
                        b.outstanding.0 * i64::from(b.annual_rate_bps.units()) * i64::from(days)
                            / 3_650_000;
                }
            }
        }
        for (lender, amount) in due {
            if amount > 0 {
                self.strategy_receive(&lender, amount, "Interest on loans to other states");
            }
        }
    }
    pub(super) fn forgive_loans(
        &mut self,
        content: &Content,
        lender: &CountryId,
        debtor: &CountryId,
    ) -> i64 {
        let owed = self.owed_between(lender, debtor);
        let c = &mut **self.countries.get_mut(debtor).expect("country");
        c.debt.0 -= owed;
        if let Some(f) = &mut c.financing {
            for b in &mut f.instruments {
                if matches!(b.bond_terms(), Some((CreditHolder::State(s), ..)) if s == lender) {
                    b.outstanding.0 = 0;
                }
            }
        }
        let points = (owed * 1000 / self.gdp(content, debtor)).clamp(4, 25) as i32;
        self.st_mut().shift_opinion(lender, debtor, points);
        self.nation_mut(lender).gain_prestige(2);
        self.shift_worth(debtor, owed);
        owed
    }
    /// A write-off is a gift, not good housekeeping: keep it out of the yearly balance.
    pub(super) fn shift_worth(&mut self, id: &CountryId, by: i64) {
        for w in &mut self.purse_mut(id).worth {
            *w += by;
        }
    }
    /// For other systems: record a claim such as reparations as a debt to be paid in time,
    /// without any cash changing hands today.
    pub fn bond_owed_to_state(
        &mut self,
        debtor: &CountryId,
        creditor: &CountryId,
        amount: Money,
        rate: i32,
        term: BondTerm,
    ) {
        if self.strategy.is_none() || debtor == creditor || amount.0 <= 0 {
            return;
        }
        let due = CampaignDay::new(self.day.units() + term.days());
        self.add_bond(
            debtor,
            CreditHolder::State(creditor.clone()),
            term,
            true,
            amount.0,
            rate.clamp(0, 2500),
            due,
        );
        self.shift_worth(debtor, -amount.0);
    }
}
impl World {
    pub(in crate::strategy) fn rivals_with(&self, a: &CountryId, b: &CountryId) -> bool {
        self.st().statecraft.is_rival(a, b)
    }
}
