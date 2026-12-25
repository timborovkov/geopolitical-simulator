//! The central bank, old debt and the printing press.
use super::*;

pub const MAX_INFLATION: i32 = 50_000;
pub const MAX_BANK_RATE: i32 = 3000;
pub const PRINTING_REST_DAYS: u32 = 90;
pub const PRESSURE_DAYS: u32 = 270;
/// What the bank adds to its rate while it defends the currency.
pub const DEFENCE_BPS: i32 = 300;

impl World {
    /// The rate this central bank would choose today.
    fn bank_choice(&self, id: &CountryId) -> i32 {
        let p = self.purse(id);
        let m = &p.money;
        let excess = p.inflation - m.target;
        let base = NEUTRAL_RATE + (m.target - ORDINARY_INFLATION) / 2;
        let world = (self.fin().world_rate - 260) / 3;
        let rate = match p.bank.mandate {
            BankMandate::Independent => base + excess * 4 / 5 + world,
            BankMandate::Guided => base - 20 + excess * 13 / 20 + world,
            BankMandate::Controlled => p.bank.ordered,
        };
        // A fixed rate has to be paid for with interest when the market doubts it.
        let guard = if m.regime == CurrencyRegime::Peg {
            m.pressure * 3
        } else {
            0
        };
        rate + guard - p.bank.pressed_until.map_or(0, |_| 150)
            + m.defended_until.map_or(0, |_| DEFENCE_BPS)
    }
    /// Banks move in quarter points and dislike surprises.
    fn bank_step(now: i32, choice: i32) -> i32 {
        let gap = choice.clamp(0, MAX_BANK_RATE) - now;
        (now + (gap / 25 * 25).clamp(-100, 150)).clamp(0, MAX_BANK_RATE)
    }
    /// One rate for all who share the currency, from their prices weighed by size.
    pub(super) fn step_shared_banks(&mut self, content: &Content) {
        for u in self.fin().currency_unions.clone() {
            self.step_shared_bank(content, &u);
        }
    }
    fn step_shared_bank(&mut self, content: &Content, u: &CurrencyUnion) {
        let (mut weight, mut sum) = (0i64, 0i64);
        for id in &u.members {
            let w = match u.votes {
                MoneyVotes::BySize => self.gdp(content, id) / 1000,
                MoneyVotes::Equal => 1,
            };
            weight += w;
            sum += w * i64::from(self.bank_choice(id));
        }
        let choice = (sum / weight.max(1)) as i32;
        let rate = Self::bank_step(self.purse(&u.members[0]).bank.rate, choice);
        for id in &u.members {
            self.purse_mut(id).bank.rate = rate;
        }
    }
    pub(super) fn step_bank(&mut self, id: &CountryId) {
        let day = self.day;
        if self.purse(id).bank.pressed_until.is_some_and(|d| d <= day) {
            self.purse_mut(id).bank.pressed_until = None;
        }
        if self.currency_union_of(id).is_some() {
            return;
        }
        let choice = self.bank_choice(id);
        let bank = &mut self.purse_mut(id).bank;
        bank.rate = Self::bank_step(bank.rate, choice);
    }
    /// Rising prices eat bonds in home money; a weak currency swells those in foreign money.
    pub(super) fn revalue_bonds(&mut self, content: &Content, id: &CountryId) {
        let p = self.purse(id);
        let eaten = i64::from((p.inflation - 400).max(0));
        let (now, before) = (i64::from(p.currency), i64::from(p.currency_mark));
        self.purse_mut(id).currency_mark = now as i32;
        let Some(f) = &mut self.countries.get_mut(id).expect("country").financing else {
            return;
        };
        let mut change = 0;
        for b in &mut f.instruments {
            let DebtOrigin::Bond {
                foreign_money,
                stopped,
                ..
            } = &b.origin
            else {
                continue;
            };
            let old = b.outstanding.0;
            if *foreign_money {
                b.outstanding.0 = old * before / now;
            } else if !stopped {
                b.outstanding.0 = old - old * eaten / 120_000;
            }
            change += b.outstanding.0 - old;
        }
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.debt.0 += change;
        if id == &self.player && change.abs() * 100 > self.gdp(content, id) {
            self.event(
                id,
                change > 0,
                if change > 0 {
                    format!(
                        "A weaker currency adds {} to the debt owed in foreign money.",
                        money_text(change)
                    )
                } else {
                    format!(
                        "Rising prices and the exchange rate shrink the debt by {}.",
                        money_text(-change)
                    )
                },
            );
        }
    }
    /// Most a government may print in one go.
    pub fn printing_limit(&self, content: &Content, id: &CountryId) -> i64 {
        self.bps(
            content,
            id,
            match self.purse(id).bank.mandate {
                BankMandate::Independent => 0,
                BankMandate::Guided => 100,
                BankMandate::Controlled => 250,
            },
        )
    }
    /// New money buys nothing new: what the treasury gains, savers lose.
    pub(super) fn print_money(&mut self, id: &CountryId, amount: i64) -> i64 {
        const REASON: &str = "Money printed: savings lose what the state gains";
        let got = self.savers_pay(id, Account::Households, amount, REASON);
        self.countries
            .get_mut(id)
            .expect("country")
            .budget
            .revenue
            .0 += got;
        let day = self.day;
        let p = self.purse_mut(id);
        p.printed += got;
        p.next_printing = CampaignDay::new(day.units() + PRINTING_REST_DAYS);
        got
    }
}
