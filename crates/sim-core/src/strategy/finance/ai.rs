//! How governments the player does not control look after their money.
use super::*;

fn finance(order: FinanceOrder) -> StrategyAction {
    StrategyAction::Finance(order)
}
impl World {
    fn finance_order(&mut self, content: &Content, id: &CountryId, order: FinanceOrder) -> bool {
        self.ai_order(content, id, finance(order))
    }
    /// The order, but only if those who must agree would agree.
    fn finance_agreed(&mut self, content: &Content, id: &CountryId, order: FinanceOrder) -> bool {
        let action = finance(order);
        self.strategy_quote(content, id, &action)
            .is_ok_and(|q| q.acceptance.is_none_or(|a| a.accepted()))
            && self.ai_order(content, id, action)
    }
    pub(in crate::strategy) fn finance_ai(&mut self, content: &Content, id: &CountryId) {
        if self.ai_debt_trouble(content, id) {
            return;
        }
        self.ai_central_bank(content, id);
        self.ai_money(content, id);
        self.ai_debt_office(content, id);
        self.ai_run_fund(content, id);
        if self.ai_find_cash(content, id) {
            return;
        }
        self.ai_spare_cash(content, id);
    }
    fn cash_share(&self, content: &Content, id: &CountryId) -> i64 {
        self.countries[id].available_cash().0 * 10_000 / self.gdp(content, id)
    }
    /// Rescue, settlement and default. True when the matter took the month.
    fn ai_debt_trouble(&mut self, content: &Content, id: &CountryId) -> bool {
        let p = self.purse(id).clone();
        let open = self.polity(id).regime.competitive();
        if p.offer.is_some() {
            if p.offer.as_ref().is_some_and(|o| !o.bargained) && self.ai_chance(id, "bargain", 60) {
                self.finance_order(
                    content,
                    id,
                    FinanceOrder::AnswerRescue {
                        answer: RescueAnswer::Bargain,
                    },
                );
            }
            if self.finance_agreed(
                content,
                id,
                FinanceOrder::AnswerRescue {
                    answer: RescueAnswer::Accept,
                },
            ) {
                return true;
            }
            return self.finance_order(
                content,
                id,
                FinanceOrder::AnswerRescue {
                    answer: RescueAnswer::Refuse,
                },
            );
        }
        if let Some(r) = &p.rescue {
            // Proud governments throw out a programme that costs them the street.
            if self.day.units() - r.since.units() > 360
                && self.polity(id).unrest > 60
                && self.ai_chance(id, "leave-rescue", 12)
            {
                return self.finance_order(content, id, FinanceOrder::LeaveRescue);
            }
        }
        if self.stopped_debt(id) > 0 || p.missed_since.is_some() && p.rating <= 3 {
            for cut in [50, 40, 30, 20] {
                if self.finance_agreed(content, id, FinanceOrder::Settle { cut }) {
                    return true;
                }
            }
        }
        if self.debt_trouble(content, id).is_none() {
            // In a crunch some closed states would rather stop paying foreigners in time.
            return !open
                && self.fin().climate == CreditClimate::Crunch
                && p.rating < SAFE_GRADE - 3
                && p.rescue.is_none()
                && self.default_memory(id) < 40
                && self.ai_chance(id, "walk-away", 5)
                && self.finance_agreed(
                    content,
                    id,
                    FinanceOrder::Default {
                        scope: DefaultScope::ForeignOnly,
                    },
                );
        }
        // Closed states would rather stop paying foreigners than let auditors in.
        let willing = if open { 70 } else { 30 };
        if p.rescue.is_none()
            && self.ai_chance(id, "rescue", willing)
            && self.finance_agreed(content, id, FinanceOrder::AskRescue)
        {
            return true;
        }
        if p.missed_since
            .is_some_and(|d| self.day.units() - d.units() >= 60)
            && self.ai_chance(id, "default", if open { 15 } else { 35 })
        {
            for scope in [DefaultScope::ForeignOnly, DefaultScope::Everyone] {
                if self.finance_agreed(content, id, FinanceOrder::Default { scope }) {
                    return true;
                }
            }
        }
        false
    }
    fn ai_central_bank(&mut self, content: &Content, id: &CountryId) {
        let p = self.purse(id).clone();
        match p.bank.mandate {
            BankMandate::Controlled => {
                // Even an obedient bank must answer runaway prices in the end.
                let wanted = (NEUTRAL_RATE + (p.inflation - 400).max(0) / 2) / 50 * 50;
                if (wanted - p.bank.ordered).abs() >= 100 {
                    self.finance_order(
                        content,
                        id,
                        FinanceOrder::OrderRate {
                            rate: wanted.min(MAX_BANK_RATE),
                        },
                    );
                }
                if (p.inflation > 1500 || p.rating < 5) && self.ai_chance(id, "free-bank", 4) {
                    self.finance_agreed(
                        content,
                        id,
                        FinanceOrder::SetMandate {
                            mandate: BankMandate::Guided,
                        },
                    );
                }
            }
            BankMandate::Guided
                if self.polity(id).regime.competitive() && self.ai_chance(id, "free-bank", 2) =>
            {
                self.finance_agreed(
                    content,
                    id,
                    FinanceOrder::SetMandate {
                        mandate: BankMandate::Independent,
                    },
                );
            }
            BankMandate::Independent
                if self.countries[id].approval < 45
                    && p.bank.rate > 400
                    && self.ai_chance(id, "lean", 6) =>
            {
                self.finance_order(content, id, FinanceOrder::LeanOnBank);
            }
            _ => {}
        }
    }
    fn ai_debt_office(&mut self, content: &Content, id: &CountryId) {
        let share = self.debt_share(content, id);
        let rich = self.cash_share(content, id) > 600;
        let usual = self.usual_debt(id);
        let world = self.fin().world_rate;
        // Lock in long when money is cheap, wait with short bonds when it is dear.
        let term = match world {
            ..=215 => BondTerm::Long,
            340.. if self.purse(id).rating >= SAFE_GRADE => BondTerm::Short,
            _ => BondTerm::Medium,
        };
        let paydown = match share {
            _ if !rich || share <= usual + 1500 => 0,
            _ if share <= usual + 3500 => 50,
            _ => 100,
        };
        let o = &self.purse(id).office;
        if (o.term != term || o.paydown != paydown) && self.ai_chance(id, "debt-office", 25) {
            self.finance_order(
                content,
                id,
                FinanceOrder::Instruct {
                    refinance: true,
                    term,
                    paydown,
                },
            );
        }
        self.ai_cheap_money(content, id);
        let rule = self.purse(id).office.rule;
        if rule == BudgetRule::Free && share > 7000 && self.ai_chance(id, "brake", 3) {
            self.finance_agreed(
                content,
                id,
                FinanceOrder::SetBudgetRule {
                    rule: BudgetRule::Brake,
                },
            );
        } else if rule == BudgetRule::Brake && share < 4000 && self.ai_chance(id, "brake", 2) {
            self.finance_agreed(
                content,
                id,
                FinanceOrder::SetBudgetRule {
                    rule: BudgetRule::Free,
                },
            );
        }
    }
    /// While lenders are relaxed, middling borrowers fill up on cheap money and find
    /// out in the next crunch what it costs to roll it over.
    fn ai_cheap_money(&mut self, content: &Content, id: &CountryId) {
        let p = self.purse(id);
        if self.fin().climate != CreditClimate::Easy
            || !(3..=13).contains(&p.rating)
            || p.sale.is_some()
            || p.rescue.is_some()
            || p.office.rule == BudgetRule::Brake
            || self.debt_share(content, id) > 7500
            || !self.ai_chance(id, "cheap-money", 12)
        {
            return;
        }
        let plan = BondPlan {
            amount: Money(self.gdp(content, id) * 3 / 100),
            term: BondTerm::Short,
            foreign: true,
            foreign_money: p.rating < SAFE_GRADE,
            extra: 0,
        };
        if self.expected_demand(content, id, &plan) >= 70 {
            self.finance_agreed(content, id, FinanceOrder::SellBonds { plan });
        }
    }
    /// Bonds, a friend's loan, the fund and, last of all, the printing press.
    fn ai_find_cash(&mut self, content: &Content, id: &CountryId) -> bool {
        let size = self.gdp(content, id);
        let ahead = self.principal_in_cash(id, CampaignDay::new(self.day.units() + 120));
        let cash = self.countries[id].available_cash().0;
        let short = ahead + size * 2 / 100 - cash;
        if short <= 0 || self.purse(id).sale.is_some() {
            return false;
        }
        let amount = Money(short.max(size / 50).min(size / 20));
        if self
            .purse(id)
            .fund
            .as_ref()
            .is_some_and(|f| f.purpose != FundPurpose::FutureGenerations || cash < size / 200)
        {
            let free = self.fund_free(id);
            if free > size / 200
                && self.finance_agreed(
                    content,
                    id,
                    FinanceOrder::TakeFromFund {
                        amount: Money(free.min(amount.0)),
                    },
                )
            {
                return true;
            }
        }
        for plan in self.sale_plans(content, id, amount) {
            if self.finance_agreed(content, id, FinanceOrder::SellBonds { plan }) {
                return true;
            }
        }
        if self.ai_borrow_from_friend(content, id, amount) {
            return true;
        }
        let limit = self.printing_limit(content, id);
        limit > 0
            && cash < size / 100
            && self.finance_order(
                content,
                id,
                FinanceOrder::PrintMoney {
                    amount: Money(limit.min(short)),
                },
            )
    }
    /// Sales that would find enough buyers, the cheapest first: at home, then abroad.
    fn sale_plans(&self, content: &Content, id: &CountryId, amount: Money) -> Vec<BondPlan> {
        let p = self.purse(id);
        let mut out = vec![];
        for foreign in [false, true] {
            for extra in [0, 100, 200] {
                let plan = BondPlan {
                    amount,
                    term: p.office.term,
                    foreign,
                    foreign_money: foreign && p.rating < SAFE_GRADE,
                    extra,
                };
                if self.expected_demand(content, id, &plan) >= 55 {
                    out.push(plan);
                }
            }
        }
        out
    }
    /// The debt office of the player borrows for bills it could not pay otherwise, as long
    /// as lenders lend and unless it has orders to pay in cash.
    pub(in crate::strategy) fn borrow_for_bills(&mut self, content: &Content, id: &CountryId) {
        let p = self.purse(id);
        if !p.office.refinance
            || p.sale.is_some()
            || p.rests.get("sale").is_some_and(|d| *d > self.day)
            || self.market_closed(id).is_some()
            || self.too_many_bonds(id)
        {
            return;
        }
        let size = self.gdp(content, id);
        let c = &self.countries[id];
        let quarter = (-self.public_balance(content, id)).max(0) / 4;
        let soon = self.principal_in_cash(id, CampaignDay::new(self.day.units() + 60));
        let short = c.arrears.0 + soon + quarter - c.available_cash().0;
        if short <= 0 {
            return;
        }
        let amount = short.max(size / 200).min(size / 20);
        if c.debt.0 + amount > size * 3 / 2 {
            return;
        }
        if let Some(plan) = self.sale_plans(content, id, Money(amount)).first() {
            self.sell_bonds(content, id, plan);
        }
    }
    fn ai_borrow_from_friend(&mut self, content: &Content, id: &CountryId, amount: Money) -> bool {
        let rate = self.fin().world_rate + 100;
        let mut friends: Vec<(i32, CountryId)> = self
            .st()
            .nations
            .keys()
            .filter(|c| *c != id && self.st().opinion(id, c) >= 25)
            .filter(|c| {
                self.countries[*c].available_cash().0 > self.gdp(content, c) * 7 / 100 + amount.0
            })
            .map(|c| (-self.st().opinion(id, c), c.clone()))
            .collect();
        friends.sort();
        for (_, friend) in friends {
            if friend == self.player {
                if self.fin().requests.is_empty() && self.ai_chance(id, "ask-player", 50) {
                    let request = self.st_mut().allocate();
                    let expires = CampaignDay::new(self.day.units() + 45);
                    self.fin_mut().requests.push(LoanRequest {
                        id: request,
                        from: id.clone(),
                        amount,
                        rate,
                        expires,
                    });
                    let (me, player) = (name(content, id), self.player.clone());
                    self.event(
                        &player,
                        true,
                        format!(
                            "{me} asks you for a loan of {} at {}. Its rating is {}.",
                            money_text(amount.0),
                            rate_text(rate),
                            credit_letters(self.purse(id).rating),
                        ),
                    );
                    return true;
                }
            } else if self.finance_agreed(
                content,
                &friend,
                FinanceOrder::Lend {
                    target: id.clone(),
                    amount,
                    extra: 100,
                },
            ) {
                return true;
            }
        }
        false
    }
    /// What this government thinks its savings should amount to, in percent of output.
    fn ai_fund_goal(&self, content: &Content, id: &CountryId, purpose: FundPurpose) -> i64 {
        let energy = (self.energy_exports(id) * 100 / self.gdp(content, id)).min(30);
        energy
            + match purpose {
                FundPurpose::FutureGenerations => 20,
                FundPurpose::RainyDay => 8,
                FundPurpose::Stakes => 14,
                FundPurpose::HomeDevelopment => 8,
            }
    }
    /// A loan to a friend with a poor name among lenders buys more goodwill than interest.
    fn ai_lend(&mut self, content: &Content, id: &CountryId, spare: i64) -> bool {
        let friends = self.st().nations.keys().filter(|c| {
            *c != id
                && **c != self.player
                && self.purse(c).rating <= SAFE_GRADE + 1
                && self.stopped_debt(c) == 0
                && self.st().opinion(id, c) >= 20
                && self.owed_between(id, c) * 100 < self.gdp(content, c) * 3
        });
        let Some(target) = friends
            .max_by_key(|c| (self.st().opinion(id, c), (*c).clone()))
            .cloned()
        else {
            return false;
        };
        let amount = Money((self.gdp(content, &target) / 50).min(spare / 2).max(1));
        self.finance_agreed(
            content,
            id,
            FinanceOrder::Lend {
                target,
                amount,
                extra: 100,
            },
        )
    }
    fn ai_fund_full(&self, content: &Content, id: &CountryId, fund: &WealthFund) -> bool {
        fund.value * 100 / self.gdp(content, id) >= self.ai_fund_goal(content, id, fund.purpose)
    }
    /// Saves energy money until the fund is large enough, then lets it pay its keep.
    fn ai_run_fund(&mut self, content: &Content, id: &CountryId) {
        let Some(fund) = self.purse(id).fund.clone() else {
            return;
        };
        let exports = self.energy_exports(id) * 100 / self.gdp(content, id);
        let (source, payout) = if self.ai_fund_full(content, id, &fund) {
            (FundSource::Reserves, 300)
        } else if exports >= 4 && self.cash_share(content, id) > 500 {
            (FundSource::Exports, 0)
        } else {
            (FundSource::Reserves, 0)
        };
        if (source, payout) != (fund.source, fund.payout) && self.ai_chance(id, "run-fund", 20) {
            self.finance_order(
                content,
                id,
                FinanceOrder::RunFund {
                    risk: fund.risk,
                    source,
                    payout,
                },
            );
        }
    }
    /// The debt a country has learned to live with, in basis points of GDP. Governments
    /// pay it down to here and no further, so their habits stay different.
    fn usual_debt(&self, id: &CountryId) -> i64 {
        (credit_opening(id).debt * 100).clamp(2500, 9000)
    }
    /// Cash beyond what a prudent treasury holds goes to work, a little at a time.
    fn ai_spare_cash(&mut self, content: &Content, id: &CountryId) {
        let size = self.gdp(content, id);
        let cash = self.countries[id].available_cash().0;
        let weak = self.purse(id).rating < SAFE_GRADE - 2;
        // Weak states spend what they have; strong ones keep a cushion.
        let spare = cash - size * if weak { 4 } else { 8 } / 100;
        if spare <= 0 || !self.ai_chance(id, "spare-cash", 50) {
            return;
        }
        let share = self.debt_share(content, id);
        if spare > size * if weak { 1 } else { 3 } / 100
            && share < 9000
            && self.ai_chance(id, "rebate", if weak { 90 } else { 65 })
        {
            let amount = Money((spare * 2 / 3).min(size * 3 / 100));
            if self.finance_order(content, id, FinanceOrder::GiveBack { amount }) {
                return;
            }
        }
        if self.ai_chance(id, "lend", 6) && self.ai_lend(content, id, spare) {
            return;
        }
        let slice = (spare / 2).min(size / 250).max(1);
        if share > self.usual_debt(id) && self.average_debt_rate(id) >= 220 {
            let amount = Money(slice.min(self.talks_cover(id)));
            if self.finance_order(content, id, FinanceOrder::BuyBack { amount }) {
                return;
            }
        }
        let Some(fund) = self.purse(id).fund.clone() else {
            if share < 6500 && self.purse(id).rating >= 7 && self.ai_chance(id, "found-fund", 4) {
                self.ai_found_fund(content, id, spare);
            }
            return;
        };
        if !self.ai_fund_full(content, id, &fund) {
            self.finance_order(
                content,
                id,
                FinanceOrder::PayIntoFund {
                    amount: Money(slice),
                },
            );
        }
        self.ai_buy_stake(content, id);
    }
    fn ai_found_fund(&mut self, content: &Content, id: &CountryId, spare: i64) {
        let open = self.polity(id).regime.competitive();
        let exports = self.energy_exports(id) * 100 / self.gdp(content, id) >= 4;
        let purpose = match self.roll(&format!("fund-purpose:{}", id.0), 100) {
            r if open && r < 45 => FundPurpose::FutureGenerations,
            r if open && r < 75 => FundPurpose::RainyDay,
            r if !open && r < 45 => FundPurpose::Stakes,
            r if r < 75 => FundPurpose::HomeDevelopment,
            _ => FundPurpose::RainyDay,
        };
        let risk = if open {
            FundRisk::Balanced
        } else {
            FundRisk::Careful
        };
        self.finance_agreed(
            content,
            id,
            FinanceOrder::FoundFund {
                purpose,
                risk,
                source: if exports {
                    FundSource::Exports
                } else {
                    FundSource::Reserves
                },
                amount: Money((spare / 2).max(self.bps(content, id, FUND_START_BPS))),
            },
        );
    }
    fn ai_buy_stake(&mut self, content: &Content, id: &CountryId) {
        let free = self.fund_free(id);
        let staked = self.purse(id).fund.as_ref().map_or(0, WealthFund::staked);
        if free < staked || !self.ai_chance(id, "stake", 12) {
            return;
        }
        let hosts: Vec<CountryId> = self
            .st()
            .nations
            .keys()
            .filter(|c| *c != id && self.st().opinion(id, c) >= 0)
            .cloned()
            .collect();
        if hosts.is_empty() {
            return;
        }
        let target =
            hosts[self.roll(&format!("stake-host:{}", id.0), hosts.len() as i32) as usize].clone();
        let amount = Money((free / 4).min(self.gdp(content, &target) / 100).max(1));
        self.finance_agreed(content, id, FinanceOrder::BuyStake { target, amount });
    }
}
