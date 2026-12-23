//! Why prices rise, what wages do about it and what a government can try.
//!
//! The accounts count constant prices, so inflation never moves cash by itself. It works
//! on what people feel, on wages, on the bank's rate, on the currency and on what old debt
//! weighs. All weights are AUTHORED GAME VALUES.
use super::*;

/// Prices may fall as well as rise.
pub const LOWEST_INFLATION: i32 = -500;
pub const WAGE_PACT_DAYS: u32 = 540;
/// Above this people drop their money as fast as they can, if more keeps being printed.
const FLIGHT_FROM: i32 = 1500;
const STRIKE_DAYS: u32 = 40;
const STRIKES: &str = "Strikes over pay";
/// Household goods: grain, oil and gas are what people call food and energy.
const FACTORY_INPUTS: [Good; 4] = [Good::Oil, Good::Gas, Good::Steel, Good::Electronics];

impl World {
    /// Everything that pushes prices before the state steps in.
    fn price_pushes(&self, content: &Content, id: &CountryId) -> Vec<(String, i32)> {
        let p = self.purse(id);
        let m = &p.money;
        let size = gdp(content, id);
        let mut out = vec![(
            "Ordinary rise".to_string(),
            m.target
                + match p.bank.mandate {
                    BankMandate::Independent => 0,
                    BankMandate::Guided => 70,
                    BankMandate::Controlled => 120,
                },
        )];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        add(
            "Demand at home",
            (-self.public_balance(content, id) / 9).clamp(-50, 180) as i32
                + match self.fin().climate {
                    CreditClimate::Easy => 30,
                    CreditClimate::Normal => 0,
                    CreditClimate::Tight => -30,
                    CreditClimate::Crunch => -90,
                },
        );
        add("Money printed", (p.printed * 10_000 / size * 5 / 2) as i32);
        if p.printed * 100 > size * 3 {
            add(
                "Flight from money",
                ((p.expected_inflation - FLIGHT_FROM).max(0) * 9 / 20).min(20_000),
            );
        }
        let stance = p.bank.rate - NEUTRAL_RATE - (p.expected_inflation - ORDINARY_INFLATION) / 2;
        add("Central bank rate", (-stance * 3 / 4).clamp(-900, 400));
        add(
            "What people expect",
            (p.expected_inflation - m.target) * 6 / 10,
        );
        add(
            "Dearer imports",
            (-self.currency_change(id, 12) / 6).clamp(-150, 700),
        );
        add(
            if p.currency > 10_000 {
                "Dear currency"
            } else {
                "Cheap currency"
            },
            ((10_000 - p.currency) / 40).clamp(-120, 120),
        );
        let (now, then) = (m.living.last(), m.living.first());
        if let (Some(now), Some(then)) = (now, then) {
            add(
                "Food and energy",
                ((now - then) * 10_000 / (*then).max(1) / 6).clamp(-120, 350) as i32,
            );
        }
        let market = &self.st().industry;
        let inputs: i32 = FACTORY_INPUTS
            .iter()
            .map(|g| market.price_trend(*g, 12))
            .sum::<i32>()
            / FACTORY_INPUTS.len() as i32;
        add("Factory inputs", (inputs * 2).clamp(-60, 120));
        add("Wages", ((m.wages - p.inflation) / 4).clamp(-120, 400));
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
    /// What price controls keep off the shop tags today.
    fn controlled_part(&self, content: &Content, id: &CountryId) -> i32 {
        if !self.coin(id).price_controls {
            return 0;
        }
        let pushed: i32 = self.price_pushes(content, id).iter().map(|p| p.1).sum();
        ((pushed - 150) / 2).clamp(0, 2000)
    }
    /// Where prices are heading, reason by reason, in basis points a year.
    pub fn inflation_parts(&self, content: &Content, id: &CountryId) -> Vec<(String, i32)> {
        let m = self.coin(id);
        let mut out = self.price_pushes(content, id);
        if m.subsidies {
            out.push(("Cheap bread and fuel".into(), -90));
        }
        if m.price_controls {
            out.push(("Price controls".into(), -self.controlled_part(content, id)));
        } else if m.held_back > 0 {
            out.push(("Prices held back before".into(), m.held_back / 2 + 1));
        }
        out
    }
    pub fn inflation_heading(&self, content: &Content, id: &CountryId) -> i32 {
        self.inflation_parts(content, id)
            .iter()
            .map(|p| p.1)
            .sum::<i32>()
            .clamp(LOWEST_INFLATION, MAX_INFLATION)
    }
    /// One month of prices, expectations and pay.
    pub(super) fn step_prices(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let living = self.industry_books(content, id).living;
        let goal = self.inflation_heading(content, id);
        let hidden = self.controlled_part(content, id);
        let shock = self.roll(&format!("prices:{}", id.0), 61) - 30;
        let labour = self.polity(id).clout()[GroupKind::Labour as usize];
        let old = self.purse(id).inflation;
        let p = self.purse_mut(id);
        p.inflation =
            (p.inflation + (goal - p.inflation) / 6 + shock).clamp(LOWEST_INFLATION, MAX_INFLATION);
        // A bank that has kept its word is believed: small misses change few minds.
        let miss = (p.money.target - p.inflation).clamp(-300, 300);
        let anchor = match p.bank.mandate {
            BankMandate::Independent => miss * 40 / 100,
            BankMandate::Guided => miss * 20 / 100,
            BankMandate::Controlled => miss / 10,
        };
        p.expected_inflation += (p.inflation + anchor - p.expected_inflation) / 9;
        p.printed -= (p.printed + 11) / 12;
        let (prices, expected) = (p.inflation, p.expected_inflation);
        let m = &mut p.money;
        m.living.push(living);
        if m.living.len() > 13 {
            m.living.remove(0);
        }
        if m.price_controls {
            m.held_back = (m.held_back + hidden / 10).min(MAX_INFLATION);
        } else {
            m.held_back -= (m.held_back + 9) / 10;
        }
        if m.wage_pact.is_some_and(|d| d <= day) {
            m.wage_pact = None;
        }
        // Workers ask for what they expect to need, and for what they have lost.
        let wanted = expected + (10_000 - m.real_pay) / 5 + (labour - 13) * 3
            - if m.wage_pact.is_some() { 160 } else { 0 };
        m.wages = (m.wages + (wanted - m.wages) / 4).clamp(LOWEST_INFLATION, MAX_INFLATION);
        let gain = ((m.wages - prices) / 12).clamp(-250, 100);
        m.real_pay = (m.real_pay + gain + (10_000 - m.real_pay) / 60).clamp(4000, 20_000);
        m.price_history.push(prices);
        if m.price_history.len() > HISTORY {
            m.price_history.remove(0);
        }
        self.price_feelings(id);
        self.maybe_strike(content, id);
        if id == &self.player {
            for (line, text) in [
                (
                    500,
                    "Prices rise more than 5% a year. People begin to notice.",
                ),
                (
                    1500,
                    "Prices rise more than 15% a year. Savings melt and wages chase prices.",
                ),
                (
                    5000,
                    "Hyperinflation: money loses half its worth and more within a year.",
                ),
            ] {
                if old < line && prices >= line {
                    self.event(id, true, text);
                }
            }
            if old >= 0 && prices < 0 {
                self.event(
                    id,
                    false,
                    "Prices fall. Shoppers wait, and old debts weigh more.",
                );
            }
        }
    }
    /// Who loses when money loses its worth. One memory each, renewed while it lasts.
    fn price_feelings(&mut self, id: &CountryId) {
        let p = self.purse(id);
        let melted = ((p.inflation - p.bank.rate - 200) / 120).clamp(0, 10);
        let squeezed = ((p.inflation - 900) / 200).clamp(0, 8);
        for (group, points, reason) in [
            (GroupKind::Professionals, melted, "Savings lose their worth"),
            (GroupKind::Business, squeezed, "No price holds for a month"),
        ] {
            if points > 0 {
                self.group_remember(id, MemoryTopic::Group(group), -points, 60, reason);
            }
        }
    }
    fn maybe_strike(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let m = self.coin(id);
        let lost = 10_000 - m.real_pay;
        let rested = self.purse(id).rests.get("strike").is_none_or(|d| *d <= day);
        // Where strikes are banned they are rarer, not unknown.
        let nerve = if self.polity(id).regime.competitive() {
            1
        } else {
            3
        };
        if lost < 350
            || m.wage_pact.is_some()
            || !rested
            || self.roll(&format!("strike:{}", id.0), 100 * nerve) >= (lost / 50).min(30)
        {
            return;
        }
        self.rest(id, "strike", 420);
        let m = self.coin_mut(id);
        m.wages = (m.wages + 200).min(MAX_INFLATION);
        let until = CampaignDay::new(day.units() + STRIKE_DAYS);
        self.nation_mut(id).modifiers.push(Modifier {
            kind: EffectKind::Production,
            amount: -4,
            until: Some(until),
            source: STRIKES.into(),
        });
        self.group_remember(id, MemoryTopic::Unrest, 5, 180, STRIKES);
        let me = name(content, id);
        self.event(
            id,
            true,
            format!("Strikes over pay in {me}: wages buy {}% less than they did. Factories slow for {STRIKE_DAYS} days.", lost / 100),
        );
    }
    /// What prices and the currency do to the country, for the shared list of effects.
    pub(super) fn money_effects(&self, id: &CountryId) -> Vec<(&'static str, EffectKind, i32)> {
        let p = self.purse(id);
        let m = &p.money;
        let mut out = vec![
            (
                EXCHANGE_RATE,
                EffectKind::Production,
                ((10_000 - p.currency) / 450).clamp(-4, 4),
            ),
            (
                REAL_PAY,
                EffectKind::PublicMood,
                ((m.real_pay - 10_000) / 180).clamp(-6, 2),
            ),
            (
                PRICES_AND_TAXES,
                EffectKind::Income,
                if p.inflation < 0 {
                    -4
                } else {
                    -((p.inflation - 1000) / 300).clamp(0, 25)
                },
            ),
        ];
        if m.controls {
            out.push((MONEY_CONTROLS, EffectKind::Income, -3));
        }
        if m.price_controls {
            out.push((
                PRICE_CONTROLS,
                EffectKind::Production,
                -(1 + m.held_back / 200).min(10),
            ));
            // Cheap goods please people until the shelves are bare.
            out.push((
                PRICE_CONTROLS,
                EffectKind::PublicMood,
                (3 - m.held_back / 150).max(-8),
            ));
        }
        if m.subsidies {
            out.push((CHEAP_BREAD, EffectKind::PublicMood, 2));
        }
        out
    }
    /// Subsidies are real money: out of the treasury, into people's pockets.
    pub(super) fn pay_subsidies(&mut self, content: &Content, id: &CountryId) {
        if !self.coin(id).subsidies {
            return;
        }
        let due = bps(content, id, SUBSIDY_BPS) / 12;
        let paid = self.savers_pay(id, Account::Treasury, due, "Subsidies on food and fuel");
        self.countries
            .get_mut(id)
            .expect("country")
            .budget
            .payments
            .0 += paid;
        if paid < due {
            self.coin_mut(id).subsidies = false;
            self.event(
                id,
                true,
                "The treasury cannot pay for cheap food and fuel any longer. Subsidies end.",
            );
        }
    }
}
