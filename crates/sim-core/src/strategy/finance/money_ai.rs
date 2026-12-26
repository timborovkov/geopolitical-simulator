//! How other governments look after their currency and their prices.
use super::*;

impl World {
    pub(super) fn money_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: MoneyOrder,
    ) -> bool {
        let action = StrategyAction::Finance(FinanceOrder::Money(order));
        self.strategy_quote(content, id, &action)
            .is_ok_and(|q| q.acceptance.is_none_or(|a| a.accepted()))
            && self.ai_order(content, id, action)
    }
    pub(super) fn ai_money(&mut self, content: &Content, id: &CountryId) {
        self.ai_prices(content, id);
        if self.currency_union_of(id).is_some() {
            // A union tied to another currency gives its members little rate to quarrel about.
            if self.currency_union_of(id).is_some_and(|u| u.tie.is_some()) {
                return;
            }
            // Only a country at the end of its rope leaves overnight.
            let lost = self.polity(id).unrest > 65 && self.purse(id).rating < SAFE_GRADE;
            let strain = self.shared_money_strain(content, id);
            if lost && self.ai_chance(id, "leave-union", 4) {
                self.money_order(content, id, MoneyOrder::LeaveUnion);
            } else if self.coin(id).leaving.is_some() {
                if strain < 25 && self.ai_chance(id, "stay-in", 15) {
                    self.money_order(content, id, MoneyOrder::StayInUnion);
                }
            } else if strain > 60 && self.ai_chance(id, "prepare-exit", 2) {
                self.money_order(content, id, MoneyOrder::PrepareExit);
            }
            return;
        }
        self.ai_shared_money(content, id);
        self.ai_currency(content, id);
    }
    fn ai_currency(&mut self, content: &Content, id: &CountryId) {
        let m = self.coin(id).clone();
        let open = self.polity(id).regime.competitive();
        let cover = self.currency_cover(content, id);
        let size = self.gdp(content, id);
        let cash = self.countries[id].available_cash().0;
        let dear = self.purse(id).currency - self.currency_fair_value(content, id);
        let held = matches!(m.regime, CurrencyRegime::Peg | CurrencyRegime::Managed);
        let friend = |w: &Self| {
            w.st()
                .nations
                .keys()
                .filter(|c| *c != id && w.st().opinion(id, c) >= 30)
                .max_by_key(|c| (w.st().opinion(id, c), (*c).clone()))
                .cloned()
        };
        if held && (m.pressure >= 40 || cover < 200) {
            if self.ai_chance(id, "defend", 40)
                && self.money_order(content, id, MoneyOrder::DefendCurrency)
            {
                return;
            }
            if m.swap.is_none()
                && self.ai_chance(id, "swap", 30)
                && let Some(friend) = friend(self)
                && self.money_order(content, id, MoneyOrder::AskSwapLine { friend })
            {
                return;
            }
            if !open
                && !m.controls
                && self.ai_chance(id, "controls", 25)
                && self.money_order(content, id, MoneyOrder::MoneyControls { on: true })
            {
                return;
            }
        }
        // A wise treasury moves in time. Pride makes many wait too long.
        if held && dear > 500 && self.ai_chance(id, "devalue", if dear > 1200 { 8 } else { 3 }) {
            let percent = -(dear / 100 + 2).clamp(4, 25);
            if self.money_order(content, id, MoneyOrder::MoveRate { percent }) {
                return;
            }
        }
        if held && dear < -1200 && cover > 2500 && self.ai_chance(id, "revalue", 5) {
            self.money_order(content, id, MoneyOrder::MoveRate { percent: 5 });
        }
        // Letting go in time costs less than being broken.
        let odds = if m.regime == CurrencyRegime::Peg {
            10
        } else {
            6
        };
        if held && open && m.pressure > 55 && self.ai_chance(id, "float", odds) {
            let regime = CurrencyRegime::Float;
            self.money_order(content, id, MoneyOrder::SetRegime { regime });
            return;
        }
        // After a crash the hard currencies stay free; others long for order.
        let calm = m.pressure < 15
            && m.crises
                .last()
                .is_some_and(|c| self.day.units() - c.day.units() > 900);
        if m.regime == CurrencyRegime::Float
            && calm
            && cover > 400
            && self.ai_chance(id, "order", 4)
        {
            let regime = if open {
                CurrencyRegime::Managed
            } else {
                CurrencyRegime::Peg
            };
            self.money_order(content, id, MoneyOrder::SetRegime { regime });
            return;
        }
        if m.controls && open && m.pressure < 10 && cover > 900 && self.ai_chance(id, "open-up", 1)
        {
            self.money_order(content, id, MoneyOrder::MoneyControls { on: false });
        }
        let wanted = if held { 700 } else { 400 };
        if !self.currency_trusted(id)
            && cover < wanted
            && cash > size * 7 / 100
            && self.ai_chance(id, "reserves", 30)
        {
            let amount = Money((cash - size * 6 / 100).min(size / 100));
            self.money_order(content, id, MoneyOrder::BuyReserves { amount });
        }
        // The treaty right to stay out is given up only where the euro is popular already.
        if open && self.euro_opt_out(id) && self.roll(&format!("opt-out:{}", id.0), 400) < 1 {
            self.money_order(content, id, MoneyOrder::EndOptOut);
        }
        if open
            && m.joining.is_none()
            && self.roll(&format!("join-union:{}", id.0), 600) < 1
            && self.union_entry_bars(content, id).is_empty()
        {
            self.money_order(content, id, MoneyOrder::JoinUnion);
        }
    }
    fn ai_prices(&mut self, content: &Content, id: &CountryId) {
        let p = self.purse(id).clone();
        let m = &p.money;
        let open = self.polity(id).regime.competitive();
        if p.inflation > 4000 && p.expected_inflation > 3000 && self.ai_chance(id, "reform", 20) {
            self.money_order(content, id, MoneyOrder::ReformCurrency);
            return;
        }
        if m.price_controls {
            let enough = m.held_back > 500 || p.inflation < 400;
            if enough && self.ai_chance(id, "free-prices", 15) {
                self.money_order(content, id, MoneyOrder::PriceControls { on: false });
            }
        } else if p.inflation > 1000 && self.ai_chance(id, "fix-prices", if open { 2 } else { 7 }) {
            self.money_order(content, id, MoneyOrder::PriceControls { on: true });
        }
        let rich = self.countries[id].available_cash().0 * 100 > self.gdp(content, id) * 6;
        if m.subsidies {
            if (!rich || p.inflation < 300) && self.ai_chance(id, "end-subsidies", 8) {
                self.money_order(content, id, MoneyOrder::Subsidies { on: false });
            }
        } else if rich && p.inflation > 500 && self.ai_chance(id, "subsidies", 8) {
            self.money_order(content, id, MoneyOrder::Subsidies { on: true });
        }
        if open && (m.real_pay < 9700 || p.inflation > 500) && self.ai_chance(id, "pact", 5) {
            self.money_order(content, id, MoneyOrder::WagePact);
        }
    }
}
