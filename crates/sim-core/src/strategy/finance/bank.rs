//! The central bank, prices and the printing press.
use super::*;

pub const MAX_INFLATION: i32 = 6000;
pub const MAX_BANK_RATE: i32 = 3000;
pub const PRINTING_REST_DAYS: u32 = 90;
pub const PRESSURE_DAYS: u32 = 270;

impl World {
    /// Where prices are heading, reason by reason, in basis points a year.
    pub fn inflation_parts(&self, content: &Content, id: &CountryId) -> Vec<(String, i32)> {
        let p = self.purse(id);
        let mut out = vec![(
            "Ordinary rise".to_string(),
            match p.bank.mandate {
                BankMandate::Independent => 200,
                BankMandate::Guided => 280,
                BankMandate::Controlled => 340,
            },
        )];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        add(
            "Money printed",
            (p.printed * 10_000 / gdp(content, id) * 5 / 2) as i32,
        );
        let stance = p.bank.rate - NEUTRAL_RATE - (p.expected_inflation - ORDINARY_INFLATION) / 2;
        add("Central bank rate", (-stance * 3 / 4).clamp(-900, 400));
        add("What people expect", (p.expected_inflation - 250) * 6 / 10);
        add(
            "Weak currency",
            ((10_000 - p.currency) / 14).clamp(-60, 500),
        );
        add(
            "War economy",
            self.st().wars_of(id).count().min(2) as i32 * 80,
        );
        add(
            "Mobilisation",
            if self.nation(id).mobilisation == Mobilisation::Mobilised {
                120
            } else {
                0
            },
        );
        out
    }
    /// The rate an unpressed central bank would choose.
    fn bank_choice(&self, id: &CountryId) -> i32 {
        let p = self.purse(id);
        let excess = p.inflation - ORDINARY_INFLATION;
        let world = (self.fin().world_rate - 260) / 3;
        let rate = match p.bank.mandate {
            BankMandate::Independent => NEUTRAL_RATE + excess * 4 / 5 + world,
            BankMandate::Guided => NEUTRAL_RATE - 20 + excess * 13 / 20 + world,
            BankMandate::Controlled => p.bank.ordered,
        };
        rate - p.bank.pressed_until.map_or(0, |_| 150)
    }
    pub(super) fn step_bank(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        if self.purse(id).bank.pressed_until.is_some_and(|d| d <= day) {
            self.purse_mut(id).bank.pressed_until = None;
        }
        let choice = self.bank_choice(id).clamp(0, MAX_BANK_RATE);
        let goal: i32 = self.inflation_parts(content, id).iter().map(|p| p.1).sum();
        let shock = self.roll(&format!("prices:{}", id.0), 61) - 30;
        let peers = self.fin().panic * (19 - self.purse(id).rating) * 2;
        let (stopped, printed) = (self.stopped_debt(id) > 0, self.purse(id).printed);
        let size = gdp(content, id);
        let p = self.purse_mut(id);
        let gap = choice - p.bank.rate;
        // Banks move in quarter points and dislike surprises.
        let step = (gap / 25 * 25).clamp(-100, 150);
        p.bank.rate = (p.bank.rate + step).clamp(0, MAX_BANK_RATE);
        p.inflation = (p.inflation + (goal - p.inflation) / 6 + shock).clamp(0, MAX_INFLATION);
        p.expected_inflation += (p.inflation - p.expected_inflation) / 9;
        p.printed -= (printed + 11) / 12;
        let excess = (p.inflation - ORDINARY_INFLATION - 150).max(0);
        let weak = 10_000
            - excess
            - peers.min(1500) / 2
            - if stopped { 2500 } else { 0 }
            - (printed * 40_000 / size).min(3000) as i32;
        let weak = weak.clamp(3000, 11_000);
        p.currency = (p.currency + (weak - p.currency) / 8).clamp(1000, 20_000);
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
        let c = self.countries.get_mut(id).expect("country");
        c.debt.0 += change;
        if id == &self.player && change.abs() * 100 > gdp(content, id) {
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
        bps(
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
