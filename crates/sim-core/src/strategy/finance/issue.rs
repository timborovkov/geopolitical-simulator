//! The bond book: sales, refinancing, interest, repayment and buy-backs.
use super::*;

const MAX_BONDS: usize = 120;
pub const SMALLEST_SALE_BPS: i32 = 10;

impl DebtInstrument {
    /// Holder, term, foreign money and whether payments are stopped, for bonds.
    pub fn bond_terms(&self) -> Option<(&CreditHolder, BondTerm, bool, bool)> {
        match &self.origin {
            DebtOrigin::Bond {
                holder,
                term,
                foreign_money,
                stopped,
            } => Some((holder, *term, *foreign_money, *stopped)),
            _ => None,
        }
    }
}
impl World {
    /// Money between the treasury and savers at home, by what each group has saved. It is
    /// their own money coming and going, so it counts as neither pay nor profit.
    pub(super) fn savers_pay(
        &mut self,
        id: &CountryId,
        from: Account,
        amount: i64,
        reason: &str,
    ) -> i64 {
        let c = &mut **self.countries.get_mut(id).expect("country");
        let saved: Vec<i64> = c.households.iter().map(|h| h.cash.0).collect();
        let to_savers = from == Account::Treasury;
        let to = if to_savers {
            Account::Households
        } else {
            Account::Treasury
        };
        let limit = if to_savers {
            c.available_cash().0
        } else {
            c.accounts.households.0
        };
        if saved.iter().all(|v| *v <= 0) || c.households.iter().all(|h| h.population.0 == 0) {
            return 0;
        }
        let paid = c.accounts.transfer(from, to, amount.max(0).min(limit));
        if paid <= 0 {
            return 0;
        }
        for (h, part) in c.households.iter_mut().zip(apportion(paid, &saved)) {
            let part = if to_savers { part } else { -part };
            h.cash.0 += part;
            // The day's purchases are settled already; their receipt has to say so.
            if let Some(receipt) = &mut h.delivery {
                receipt.moved_after.0 += part;
            }
        }
        self.ledger.push(LedgerEntry {
            day: self.day,
            country: id.clone(),
            from,
            to,
            amount: Money(paid),
            reason: reason.into(),
        });
        paid
    }
    /// Treasury cash to whoever holds the bond.
    fn pay_holder(
        &mut self,
        id: &CountryId,
        holder: &CreditHolder,
        amount: i64,
        reason: &str,
    ) -> i64 {
        match holder {
            CreditHolder::Domestic => self.savers_pay(id, Account::Treasury, amount, reason),
            _ => self.pay(id, Account::Treasury, Account::External, amount, reason),
        }
    }
    pub(super) fn bonds(&self, id: &CountryId) -> &[DebtInstrument] {
        self.countries[id]
            .financing
            .as_ref()
            .map_or(&[], |f| &f.instruments)
    }
    /// Debt on which payments have been stopped.
    pub fn stopped_debt(&self, id: &CountryId) -> i64 {
        self.bonds(id)
            .iter()
            .filter(|b| b.bond_terms().is_some_and(|t| t.3))
            .map(|b| b.outstanding.0)
            .sum()
    }
    pub(super) fn overdue(&self, id: &CountryId) -> i64 {
        self.countries[id].arrears_external.0
            + self
                .bonds(id)
                .iter()
                .filter(|b| b.maturity_day.is_some_and(|d| d <= self.day))
                .filter(|b| b.bond_terms().is_some_and(|t| !t.3))
                .map(|b| b.outstanding.0)
                .sum::<i64>()
    }
    /// Principal that must be found in cash up to a day, after the usual refinancing.
    pub fn principal_in_cash(&self, id: &CountryId, day: CampaignDay) -> i64 {
        if self.strategy.is_none() {
            return self.countries[id]
                .financing
                .as_ref()
                .map_or(0, |f| f.principal_due_through(day).0);
        }
        let share = i64::from(self.refinancing_share(id));
        self.bonds(id)
            .iter()
            .filter(|b| b.maturity_day.is_some_and(|d| d <= day))
            .filter_map(|b| {
                let (holder, _, _, stopped) = b.bond_terms()?;
                Some(match holder {
                    _ if stopped => 0,
                    CreditHolder::Domestic | CreditHolder::Foreign => {
                        let (share, _) = self.holders_refinance(id, b, share);
                        b.outstanding.0 - b.outstanding.0 * share / 100
                    }
                    _ => b.outstanding.0,
                })
            })
            .sum()
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn add_bond(
        &mut self,
        id: &CountryId,
        holder: CreditHolder,
        term: BondTerm,
        foreign_money: bool,
        amount: i64,
        rate: i32,
        due: CampaignDay,
    ) {
        if amount <= 0 {
            return;
        }
        let day = self.day;
        let mut next = self.fin().next_bond;
        let b = bond(
            &mut next,
            id,
            holder,
            term,
            foreign_money,
            amount,
            rate,
            day,
            due,
        );
        self.fin_mut().next_bond = next;
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.debt.0 += amount;
        let f = c.financing.as_mut().expect("financing");
        f.instruments.retain(|b| b.outstanding.0 > 0);
        f.instruments.push(b);
    }
    /// Cash from lenders at home or abroad becomes debt of the same size.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn borrow_from(
        &mut self,
        id: &CountryId,
        holder: CreditHolder,
        term: BondTerm,
        foreign_money: bool,
        amount: i64,
        rate: i32,
        reason: &str,
    ) -> i64 {
        let got = match holder {
            CreditHolder::Domestic => self.savers_pay(id, Account::Households, amount, reason),
            _ => self.pay(id, Account::External, Account::Treasury, amount, reason),
        };
        self.countries
            .get_mut(id)
            .expect("country")
            .budget
            .borrowing
            .0 += got;
        let due = CampaignDay::new(self.day.units() + term.days());
        self.add_bond(id, holder, term, foreign_money, got, rate, due);
        got
    }
    /// Pay down one bond at a price in percent of its face; returns (face, cash).
    pub(super) fn pay_bond(
        &mut self,
        content: &Content,
        id: &CountryId,
        bond: LoanId,
        face: i64,
        price: i64,
        reason: &str,
    ) -> (i64, i64) {
        let Some(b) = self.bonds(id).iter().find(|b| b.id == bond) else {
            return (0, 0);
        };
        let holder = b
            .bond_terms()
            .map_or(CreditHolder::Foreign, |t| t.0.clone());
        let face = face.min(b.outstanding.0);
        let wanted = (face * price + 99) / 100;
        let paid = self.pay_holder(id, &holder, wanted, reason);
        let face = if paid == wanted {
            face
        } else {
            paid * 100 / price
        };
        let day = self.day;
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.budget.principal_repaid.0 += paid;
        c.debt.0 -= face;
        if let Some(b) = c
            .financing
            .as_mut()
            .and_then(|f| f.instruments.iter_mut().find(|b| b.id == bond))
        {
            b.outstanding.0 -= face;
            if let Some(r) = &mut b.maturity_repaid {
                r.0 += face;
            }
            b.last_maturity_payment_day = Some(day);
        }
        if let CreditHolder::State(lender) = &holder
            && paid > 0
        {
            let place = name(content, id);
            self.strategy_receive(lender, paid, "Loan repaid by another state");
            if lender == &self.player {
                self.event(
                    lender,
                    false,
                    format!("{place} repays {} of its loan.", money_text(paid)),
                );
            }
        }
        (face, paid)
    }
    /// Voluntary repayment at face value, earliest bonds first.
    pub(crate) fn redeem_public_debt(&mut self, content: &Content, id: &CountryId, amount: i64) {
        let mut left = amount;
        for (bond, open) in self.by_due_day(id) {
            if left <= 0 {
                break;
            }
            left -= self
                .pay_bond(
                    content,
                    id,
                    bond,
                    open.min(left),
                    100,
                    "Public debt repaid early",
                )
                .1;
        }
    }
    fn by_due_day(&self, id: &CountryId) -> Vec<(LoanId, i64)> {
        let mut list: Vec<_> = self
            .bonds(id)
            .iter()
            .filter(|b| b.outstanding.0 > 0)
            .map(|b| (b.maturity_day, b.id, b.outstanding.0))
            .collect();
        list.sort();
        list.into_iter().map(|(_, id, v)| (id, v)).collect()
    }

    /// Interest due today, split between holders at home and abroad.
    pub(crate) fn pay_public_interest(&mut self, id: &CountryId, due: i64) -> i64 {
        const REASON: &str = "Interest on public debt";
        let (all, home) = self.countries[id]
            .financing
            .as_ref()
            .map_or((0, 0), Financing::bond_numerator);
        let domestic = if all == 0 {
            0
        } else {
            (i128::from(due) * i128::from(home) / i128::from(all)) as i64
        };
        self.savers_pay(id, Account::Treasury, domestic, REASON)
            + self.pay(
                id,
                Account::Treasury,
                Account::External,
                due - domestic,
                REASON,
            )
    }
    /// Swap what falls due for new bonds, pay the rest in cash, and record what is missed.
    pub(crate) fn settle_public_bonds(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        if id == &self.player {
            let market = i64::from(self.refinancing_share(id));
            let (soon, renewed) = self
                .bonds(id)
                .iter()
                .filter(|b| {
                    b.maturity_day
                        .is_some_and(|d| d.units() == day.units() + 30)
                })
                .fold((0, 0), |(all, renewed), b| {
                    let share = self.holders_refinance(id, b, market).0;
                    let open = b.outstanding.0;
                    (all + open, renewed + open * share)
                });
            if soon > 0 {
                let share = renewed / soon;
                // Only worth stopping for when lenders will not roll all of it over.
                self.event(id, share < 100, format!(
                    "Bonds worth {} fall due on {}. Lenders would refinance about {share}%; the treasury must find {}.",
                    money_text(soon),
                    spelled(CampaignDay::new(day.units() + 30)),
                    money_text(soon - soon * share / 100),
                ));
            }
        }
        let share = i64::from(self.refinancing_share(id));
        let due: Vec<_> = self
            .bonds(id)
            .iter()
            .filter(|b| b.outstanding.0 > 0 && b.maturity_day.is_some_and(|d| d <= day))
            .filter_map(|b| {
                let (holder, _, fm, stopped) = b.bond_terms()?;
                (!stopped).then(|| {
                    (
                        b.id,
                        holder.clone(),
                        fm,
                        b.outstanding.0,
                        b.maturity_day.unwrap_or(day),
                        self.holders_refinance(id, b, share),
                    )
                })
            })
            .collect();
        if due.is_empty() {
            return;
        }
        let term = self.purse(id).office.term;
        let (mut swapped, mut paid, mut missed) = (0, 0, 0);
        for (bond, holder, foreign_money, open, since, (share, old_rate)) in due {
            let mut left = open;
            let asked = (day.units() - since.units()).is_multiple_of(30);
            if asked
                && share > 0
                && matches!(holder, CreditHolder::Domestic | CreditHolder::Foreign)
            {
                let part = open * share / 100;
                // States and development banks renew an old loan on its old terms.
                let term = old_rate.map_or(term, |_| BondTerm::Long);
                let rate = old_rate
                    .unwrap_or_else(|| self.borrowing_rate(content, id, term, foreign_money));
                let c = &mut **self.countries.get_mut(id).expect("country");
                c.debt.0 -= part;
                if let Some(b) = c
                    .financing
                    .as_mut()
                    .and_then(|f| f.instruments.iter_mut().find(|b| b.id == bond))
                {
                    b.outstanding.0 -= part;
                }
                let until = CampaignDay::new(day.units() + term.days());
                self.add_bond(id, holder, term, foreign_money, part, rate, until);
                left -= part;
                swapped += part;
            }
            if left > 0 {
                let (face, _) = self.pay_bond(
                    content,
                    id,
                    bond,
                    left,
                    100,
                    "Bonds repaid on their due day",
                );
                paid += face;
                left -= face;
            }
            missed += left;
        }
        if swapped + paid > 0 {
            let rate = rate_text(self.borrowing_rate(content, id, term, false));
            let rest = if missed > 0 {
                format!(" {} could not be paid.", money_text(missed))
            } else {
                String::new()
            };
            self.event(id, missed > 0, format!(
                "Bonds fell due: {} refinanced for {} at about {rate}, {} repaid in cash.{rest}",
                money_text(swapped), term.label(), money_text(paid),
            ));
        }
    }
    /// Sell on the promised day at the day's rate, to whoever still wants them.
    pub(super) fn step_bond_sale(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let Some(sale) = self.purse(id).sale.clone().filter(|s| s.sale_day <= day) else {
            return;
        };
        self.purse_mut(id).sale = None;
        self.sell_bonds(content, id, &sale.plan);
    }
    pub(super) fn sell_bonds(&mut self, content: &Content, id: &CountryId, plan: &BondPlan) {
        if let Some(why) = self.market_closed(id) {
            self.event(id, true, format!("The bond sale is called off. {why}"));
            return;
        }
        let mood = self.roll(&format!("sale:{}", id.0), 21) - 10;
        let demand = (self
            .bond_demand(content, id, plan)
            .iter()
            .map(|d| d.1)
            .sum::<i32>()
            + mood)
            .clamp(0, 100);
        let rate = (self.borrowing_rate(content, id, plan.term, plan.foreign_money) + plan.extra)
            .min(2500);
        let holder = if plan.foreign {
            CreditHolder::Foreign
        } else {
            CreditHolder::Domestic
        };
        if demand < 25 {
            self.failed_sale(content, id, demand);
            return;
        }
        let got = self.borrow_from(
            id,
            holder,
            plan.term,
            plan.foreign_money,
            plan.amount.0 * i64::from(demand) / 100,
            rate,
            "Bonds sold",
        );
        self.purse_mut(id).borrowed += got;
        self.event(
            id,
            true,
            format!(
                "Bond sale: {} raised of {} asked, for {} at {}. It costs {} a year until {}.",
                money_text(got),
                money_text(plan.amount.0),
                plan.term.label(),
                rate_text(rate),
                money_text(got * i64::from(rate) / 10_000),
                spelled(CampaignDay::new(day_after(self.day, plan.term))),
            ),
        );
    }
    fn failed_sale(&mut self, content: &Content, id: &CountryId, demand: i32) {
        let f = self.fin_mut();
        f.panic = (f.panic + 3).min(100);
        let day = self.day;
        self.purse_mut(id)
            .rests
            .insert("sale".into(), CampaignDay::new(day.units() + 60));
        self.group_remember(
            id,
            MemoryTopic::Group(GroupKind::Business),
            -6,
            360,
            "A bond sale that failed",
        );
        self.event(id, true, format!(
            "The bond sale fails: buyers want only {demand}% of it. Lenders are uneasy, and no new sale is possible for 60 days."
        ));
        let place = name(content, id);
        self.world_news(&[id], &format!("a bond sale by {place} finds no buyers."));
    }
    /// What the open market would ask for a bond today, in percent of its face.
    pub fn bond_price(&self, content: &Content, id: &CountryId, b: &DebtInstrument) -> i64 {
        let Some((_, term, fm, stopped)) = b.bond_terms() else {
            return 100;
        };
        if stopped {
            return 45;
        }
        let years = b
            .maturity_day
            .map_or(0, |d| d.units().saturating_sub(self.day.units()) / 365);
        let gap = i64::from(b.annual_rate_bps.units())
            - i64::from(self.borrowing_rate(content, id, term, fm));
        (100 + gap * i64::from(years.min(12)) / 100).clamp(70, 120)
    }
    /// Buy back bonds on the open market, dearest interest first; returns (face, cash).
    pub(super) fn buy_back(&mut self, content: &Content, id: &CountryId, cash: i64) -> (i64, i64) {
        let mut list: Vec<_> = self
            .bonds(id)
            .iter()
            .filter(|b| b.outstanding.0 > 0)
            .filter(|b| {
                matches!(
                    b.bond_terms(),
                    Some((CreditHolder::Domestic | CreditHolder::Foreign, _, _, false))
                )
            })
            .map(|b| {
                (
                    std::cmp::Reverse(b.annual_rate_bps.units()),
                    b.id,
                    b.outstanding.0,
                    self.bond_price(content, id, b),
                )
            })
            .collect();
        list.sort();
        let (mut face, mut spent) = (0, 0);
        for (_, bond, open, price) in list {
            let afford = (cash - spent) * 100 / price;
            if afford <= 0 {
                break;
            }
            let (f, c) = self.pay_bond(
                content,
                id,
                bond,
                open.min(afford),
                price,
                "Bonds bought back",
            );
            face += f;
            spent += c;
        }
        (face, spent)
    }
    /// The sinking fund: a fixed yearly slice of spare cash retires debt.
    pub(super) fn step_paydown(&mut self, content: &Content, id: &CountryId) {
        let yearly = self.purse(id).office.paydown;
        if yearly == 0 {
            return;
        }
        let spare = self.countries[id].available_cash().0 - bps(content, id, 200);
        let slice = (bps(content, id, yearly) / 12).min(spare);
        if slice > 0 && self.countries[id].debt.0 > 0 {
            self.buy_back(content, id, slice);
        }
    }
    pub(super) fn bonds_validate(&self, id: &CountryId) -> Result<(), String> {
        let c = &self.countries[id];
        let next = self.fin().next_bond;
        let mut seen = std::collections::BTreeSet::new();
        let mut total = 0;
        for b in self.bonds(id) {
            let Some((holder, ..)) = b.bond_terms() else {
                return Err(format!(
                    "Public debt of {} holds something that is not a bond",
                    id.0
                ));
            };
            total += b.outstanding.0;
            if b.outstanding.0 < 0
                || b.original_principal.0 <= 0
                || b.id.0 < FIRST_BOND
                || b.id.0 >= next
                || !seen.insert(b.id)
                || b.issued_day > self.day
                || b.maturity_day.is_none_or(|d| d < b.issued_day)
                || b.annual_rate_bps.units() > 2700
                || matches!(holder, CreditHolder::State(s) if s == id || !self.countries.contains_key(s))
            {
                return Err(format!("Invalid bond of {}", id.0));
            }
        }
        if total != c.debt.0 || self.bonds(id).len() > MAX_BONDS + 60 {
            return Err(format!(
                "Bonds of {} do not add up to its public debt",
                id.0
            ));
        }
        Ok(())
    }
    pub(super) fn too_many_bonds(&self, id: &CountryId) -> bool {
        self.bonds(id).len() >= MAX_BONDS
    }
}
fn day_after(day: CampaignDay, term: BondTerm) -> u32 {
    day.units() + term.days()
}
