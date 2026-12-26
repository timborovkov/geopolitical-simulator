//! One purse for the government: what the economy earns and costs each week meets what the
//! rest of the campaign spends from the Treasury. Campaigns with an economy use this in
//! place of the older daily accounts of firms and households.
use super::*;
use crate::households::apportion;
use crate::{DailyReport, Money};

/// Percent of output a year that a government keeps free for its own programmes.
const PROGRAMMES: i64 = 1;
/// Purchasing power at the start, in percent of what a home needs.
const COMFORT: i64 = 110;
/// Thousandths of the people of working age who want work.
const WANT_WORK: i64 = 890;
/// Weeks in which people grow used to a new standard of living.
const USED_TO: i64 = 52;
/// Foreigners always hold at least this part of all opening money, enough for any payment.
const ABROAD: i64 = 4;

/// Whole millions from dollars, never less than nothing.
fn millions(dollars: i64) -> i64 {
    (dollars / ECO_MILLION).max(0)
}
impl World {
    /// Whether goods, buildings and purses of the economy replace the older daily accounts.
    pub(crate) fn has_economy(&self) -> bool {
        self.strategy
            .as_ref()
            .is_some_and(|s| !s.economy.is_empty())
    }
    /// Join the Treasuries of the powers with the economy on its first day.
    pub(super) fn open_books(&mut self, economy: &mut EcoState, homes: &CampaignHomes) {
        let ids: Vec<CountryId> = self.countries.keys().cloned().collect();
        let mut plans = std::mem::take(&mut economy.books);
        for id in ids {
            let interest = self.interest_share(&id);
            let c = &self.countries[&id];
            let bonds = c.financing.as_ref().map_or((0, 0), |f| f.bond_numerator());
            let abroad = (bonds.0 - bonds.1) as i64 * 7;
            let owed = eco_part(
                abroad,
                ECO_MILLION,
                crate::interest::INTEREST_DENOMINATOR as i64,
            );
            let mut book = EcoBook {
                tax: c.tax,
                offices: c.administration,
                services: c.services,
                welfare: c.welfare,
                first_services: c.services,
                staffing: 1000,
                used_to: economy.bought(&id.0),
                first_output: economy.lands.get(&id.0).map_or(1, |l| l.flows.gdp),
                grown: ECO_ONE,
                first_works: economy.lands.get(&id.0).map_or(0, |l| l.works),
                ..plans.remove(&id.0).unwrap_or_default()
            };
            self.open_research(&id, &mut book);
            let Some(l) = economy.lands.get_mut(&id.0) else {
                continue;
            };
            let purse = c.accounts.treasury.0 * ECO_MILLION;
            l.issued += purse - l.treasury;
            l.treasury = purse;
            // Interest and the government's own programmes are part of what it spends.
            l.transfers = (l.transfers - interest - PROGRAMMES * 100).max(0);
            l.owed = owed;
            l.last = l.flows;
            economy.books.insert(id.0.clone(), book);
            self.close_book(economy, homes, &id);
        }
        // The homes are not with the economy at this moment.
        economy.own_money = economy.all_money() + homes.purse() - economy.all_issued();
    }
    /// Yearly interest in hundredths of a percent of output.
    fn interest_share(&self, id: &CountryId) -> i64 {
        let c = &self.countries[id];
        let daily = c.financing.as_ref().map_or(0, |f| f.bond_numerator().0);
        let yearly = daily as i64 * 365 / i64::from(crate::interest::INTEREST_DENOMINATOR);
        let output = c.opening_money.0 * 60 / 233;
        yearly * 10_000 / output.max(1)
    }
    /// Before the week: payments that others made since the last one, and new settings.
    pub(super) fn bring_books(&mut self, economy: &mut EcoState, pops: &mut CampaignHomes) {
        for (id, c) in &self.countries {
            let Some(book) = economy.books.get(&id.0) else {
                continue;
            };
            let a = &c.accounts;
            let moved = |now: i64, then: i64| (now - then) * ECO_MILLION;
            let (firms, homes, abroad) = (
                moved(a.firms.0, book.firms),
                moved(a.households.0, book.homes),
                moved(a.external.0, book.abroad),
            );
            if let Some(l) = economy.lands.get_mut(&id.0) {
                l.treasury -= firms + homes + abroad;
                // The Treasury of the campaign is what counts, also after somebody's cheat.
                let cents = l.treasury.rem_euclid(ECO_MILLION);
                let purse = (a.treasury.0 - c.arrears_firms.0) * ECO_MILLION + cents;
                l.issued += purse - l.treasury;
                l.treasury = purse;
                l.auto_taxes = id != &self.player;
            }
            economy.enter_payments(pops, &id.0, firms, homes, abroad);
            let settings = EcoSettings {
                tax: c.tax,
                offices: c.administration,
                services: c.services,
                welfare: c.welfare,
            };
            economy.follow_settings(&id.0, settings);
        }
    }
    /// After the week: the Treasury and the balances that the rest of the campaign sees.
    pub(super) fn close_books(&mut self, economy: &mut EcoState, homes: &CampaignHomes) {
        let ids: Vec<CountryId> = self.countries.keys().cloned().collect();
        for id in ids {
            if !economy.books.contains_key(&id.0) {
                continue;
            }
            let before = self.countries[&id].accounts.treasury.0;
            self.close_book(economy, homes, &id);
            let c = self.countries.get_mut(&id).expect("country");
            // Everything that reached the Treasury this week beyond what it paid out.
            let change = c.accounts.treasury.0 - before;
            let taken = (change + millions(economy.lands[&id.0].last.outlays)).max(0);
            c.budget.revenue.0 += taken;
            c.budget.payments.0 += taken - change;
        }
    }
    fn close_book(&mut self, economy: &mut EcoState, pops: &CampaignHomes, id: &CountryId) {
        let (firms, homes) = economy.purses_of(pops, &id.0);
        let c = self.countries.get_mut(id).expect("country");
        let total = c.accounts.total();
        let whole = economy.lands[&id.0].treasury.div_euclid(ECO_MILLION);
        // Money that is promised stays in the Treasury; the bills wait instead.
        let promised = c.accounts.treasury.0 - c.available_cash().0;
        let kept = whole.max(promised).max(0);
        c.accounts.treasury = Money(kept);
        let waiting = kept - whole;
        c.arrears.0 += waiting - c.arrears_firms.0;
        c.arrears_firms = Money(waiting);
        c.accounts.firms = Money(millions(firms));
        c.accounts.households = Money(millions(homes));
        // Money moves between the four balances; only an economy that has grown out of its
        // opening size needs more of it.
        let rest = total - kept - c.accounts.firms.0 - c.accounts.households.0;
        c.accounts.external = Money(rest.max(c.opening_money.0 / ABROAD));
        let saved: Vec<i64> = c.households.iter().map(|h| h.cash.0.max(1)).collect();
        let parts = apportion(c.accounts.households.0, &saved);
        for (h, cash) in c.households.iter_mut().zip(parts) {
            h.cash = Money(cash);
        }
        let flows = &economy.lands[&id.0].flows;
        let day = |weekly: i64| Money(millions(weekly / 7));
        c.public_day = Some(crate::PublicDay {
            revenue: day(flows.revenue()),
            spending: day(flows.outlays),
            services_cost: day(flows.outlays - flows.transfers),
            output: day(flows.gdp),
            tax: c.tax,
            administration: c.administration,
            services: c.services,
            welfare: c.welfare,
        });
        let buys = economy.bought(&id.0);
        let (week, output) = (economy.week, economy.lands[&id.0].flows.gdp);
        let book = economy.books.get_mut(&id.0).expect("a book");
        if week > 0 && week.is_multiple_of(ECO_YEAR) {
            book.grown = eco_part(output, ECO_ONE, book.first_output.max(1)).max(1);
        }
        // At first the average of all they have known, later that of the last years.
        let known = i64::from(week).clamp(1, USED_TO);
        book.used_to += (buys - book.used_to) / known;
        (book.firms, book.homes, book.abroad) = (
            c.accounts.firms.0,
            c.accounts.households.0,
            c.accounts.external.0,
        );
    }
    /// One day of a power: debts are served, and the day's figures come from the economy.
    pub(crate) fn settle_economy(&mut self, content: &Content, id: &CountryId) {
        self.begin_reserve_day(id);
        self.notice_cash_hold(id);
        self.settle_public_bonds(content, id);
        let due = self.assess_interest(id).0;
        let interest = self.pay_public_interest(id, due);
        let waiting = self.countries[id].arrears_external.0;
        let late = self.pay(
            id,
            Account::Treasury,
            Account::External,
            waiting,
            "Interest arrears paid to original creditors",
        );
        self.record_interest_payment(id, Money(interest + late));
        let c = self.countries.get_mut(id).expect("country");
        c.arrears_external.0 += due - interest - late;
        c.arrears.0 += due - interest - late;
        c.budget.payments.0 += interest + late;
        let Some(state) = &self.strategy else {
            return;
        };
        let economy = &state.economy;
        let (Some(l), Some(book)) = (economy.lands.get(&id.0), economy.books.get(&id.0)) else {
            return;
        };
        let d = content.country(id).expect("definition");
        let c = self.countries.get_mut(id).expect("country");
        let day = |weekly: i64| Money(millions(weekly / 7));
        let output = day(l.flows.gdp);
        let bought = economy.bought(&id.0) * 1000 / book.used_to.max(1);
        let work = economy.working(&*state.population, &id.0);
        let incomes = output.0 * 84 / 100;
        let spent = day(l.flows.homes);
        let burden = i64::from(c.tax * c.administration) * 77 / 100;
        for (h, first) in c.households.iter_mut().zip(&d.households) {
            let part = |sum: i64| sum * first.income_share / 100;
            h.income = Money(part(incomes));
            h.tax = Money(h.income.0 * burden / 10_000);
            h.consumption = Money(part(spent.0));
            let free = h.income.0 - h.tax.0;
            h.basket_cost = Money((free * 100_000 / (COMFORT * bought.max(1))).max(1));
            // Some people of working age keep house or study; the rest want work.
            let share = (work * WANT_WORK / 1000).clamp(0, 1000) as u64;
            h.employed.0 = h.working_age.0 * share / 1000;
            h.food_coverage = eased(economy.food_met(&id.0));
        }
        c.report = DailyReport {
            revenue: day(l.flows.revenue()),
            spending: day(l.flows.outlays),
            interest: Money(interest),
            unpaid: Money(due - interest),
            wages: day(l.flows.wages),
            consumption: spent,
            energy_coverage: eased(economy.energy_met(&id.0)),
            food_coverage: eased(economy.food_met(&id.0)),
            service_delivery: c.administration * economy.services_staffed(&id.0) / 100,
            output,
            ..c.report.clone()
        };
    }
}
/// Markets always have a few orders open; only more than that is a shortage.
fn eased(met: i32) -> i32 {
    (met + 5).clamp(0, 100)
}
