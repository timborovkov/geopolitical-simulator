//! What a government can do about its currency and its prices.
use super::*;

/// Yearly cost of subsidies on food and fuel, in basis points of output.
pub const SUBSIDY_BPS: i32 = 40;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MoneyOrder {
    /// Floating, managed or fixed. The shared currency has its own orders.
    SetRegime {
        regime: CurrencyRegime,
    },
    /// Move a fixed or managed rate, in percent; below zero is a devaluation.
    MoveRate {
        percent: i32,
    },
    MoneyControls {
        on: bool,
    },
    /// The bank keeps its rate three points higher for half a year.
    DefendCurrency,
    BuyReserves {
        amount: Money,
    },
    SellReserves {
        amount: Money,
    },
    AskSwapLine {
        friend: CountryId,
    },
    JoinUnion,
    /// Overnight, whatever it costs.
    LeaveUnion,
    /// Print notes and sort out debts for a year, then leave.
    PrepareExit,
    StayInUnion,
    /// Give up the treaty right to stay out of the euro.
    EndOptOut,
    /// Invite others to found a shared currency, or change the terms on the table.
    ProposeUnion {
        terms: SharedMoneyTerms,
    },
    AnswerUnion {
        host: CountryId,
        yes: bool,
    },
    SignUnion,
    LeaveTalks,
    SetPriceAim {
        target: i32,
    },
    PriceControls {
        on: bool,
    },
    Subsidies {
        on: bool,
    },
    WagePact,
    /// New notes, a new start: works once the presses stand still.
    ReformCurrency,
}
fn on_off(on: bool, now: bool) -> Result<(), String> {
    if on == now {
        Err("That is already so.".into())
    } else {
        Ok(())
    }
}
impl World {
    /// Orders that make no sense for a country without its own money.
    pub(super) fn shared_money_bars(&self, id: &CountryId) -> Result<(), String> {
        match self.currency_union_of(id) {
            Some(u) => Err(format!("The {} decides that for all members.", u.bank)),
            None => Ok(()),
        }
    }
    /// Would workers hold back for a while?
    fn pact_welcome(&self, id: &CountryId) -> Acceptance {
        let mut a = Acceptance::default();
        let labour = self.polity(id).group(GroupKind::Labour);
        a.add("Mood of the workers", (labour.mood - 50) / 2);
        a.add(
            "Pay has kept up",
            ((self.coin(id).real_pay - 10_000) / 60).clamp(-15, 10),
        );
        a.add(
            "Fear of rising prices",
            ((self.purse(id).inflation - 300) / 50).clamp(0, 15),
        );
        if self.coin(id).price_controls || self.coin(id).subsidies {
            a.add("Shops are kept cheap", 5);
        }
        if self.purse(id).rescue.is_some() {
            a.add("Cuts from abroad", -8);
        }
        a
    }
    fn swap_welcome(&self, content: &Content, id: &CountryId, friend: &CountryId) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Opinion of you", self.st().opinion(id, friend) / 2);
        a.add("Would rather keep its reserves", -12);
        if self.st().has_pact(id, friend, Pact::Alliance) {
            a.add("Allies", 15);
        }
        if self.st().has_pact(id, friend, Pact::Trade) {
            a.add("Trade between you", 6);
        }
        a.add("How the world is already", self.fin().panic / 8);
        a.add(
            "What you owe them already",
            -((self.owed_between(friend, id) * 200 / self.gdp(content, id)) as i32),
        );
        a.add(
            "Your credit rating",
            (self.purse(id).rating - SAFE_GRADE).min(4),
        );
        if self.rivals_with(id, friend) || self.rivals_with(friend, id) {
            a.add("Declared rivalry", -40);
        }
        a
    }
    pub(super) fn money_terms(
        &self,
        content: &Content,
        id: &CountryId,
        order: &MoneyOrder,
    ) -> Result<Quote, String> {
        if let Some(answer) = self.shared_terms(content, id, order) {
            return answer;
        }
        let mut q = Quote::default();
        let p = self.purse(id);
        let m = &p.money;
        let size = self.gdp(content, id);
        let cover = m.reserves * 10_000 / size;
        let consult = |q: &mut Quote, matter: CreditMatter| -> Result<(), String> {
            self.matter_open(id, matter)?;
            q.lines
                .push(format!("{}.", self.credit_route(content, id).0));
            q.acceptance = Some(self.home_approval(content, id, matter));
            Ok(())
        };
        let rested = |key: &str| match p.rests.get(key) {
            Some(day) if *day > self.day => Err(format!("Too soon. Next: {}.", spelled(*day))),
            _ => Ok(()),
        };
        match order {
            MoneyOrder::SetRegime { regime } => {
                self.shared_money_bars(id)?;
                if *regime == m.regime {
                    return Err("The currency already works that way.".into());
                }
                if *regime == CurrencyRegime::Union {
                    return Err("A shared currency has to be joined.".into());
                }
                if m.joining.is_some() {
                    return Err("The country is preparing for the shared currency.".into());
                }
                rested("regime")?;
                if *regime != CurrencyRegime::Float && cover < 150 {
                    return Err(
                        "Reserves below 1.5% of GDP cannot hold a rate. Buy some first.".into(),
                    );
                }
                q.influence = 20;
                q.lines.push(regime.text().into());
                let gap = self.currency_fair_value(content, id) - p.currency;
                match regime {
                    CurrencyRegime::Float => q.lines.push(match gap {
                        ..=-300 => {
                            format!("The market would push it down by about {}%", -gap / 100)
                        }
                        300.. => format!("The market would push it up by about {}%", gap / 100),
                        _ => "The rate is about right, so little would move at first".into(),
                    }),
                    _ => q.lines.push(format!(
                        "Reserves: {}. {}",
                        money_text(m.reserves),
                        match gap {
                            ..=-300 => "The rate is too high, and holding it will drain them",
                            300.. => "The rate is low, and they would grow",
                            _ => "The rate is about right",
                        }
                    )),
                }
                q.lines.push("It cannot change again for a year".into());
            }
            MoneyOrder::MoveRate { percent } => {
                self.shared_money_bars(id)?;
                if m.regime == CurrencyRegime::Float {
                    return Err("The market sets the rate. Fix or manage it first.".into());
                }
                if !(-30..=15).contains(percent) || *percent == 0 {
                    return Err("One step is at most 30% down or 15% up.".into());
                }
                rested("rate")?;
                q.influence = 12;
                if *percent < 0 {
                    q.lines
                        .push("Exports sell better, and reserves stop draining".into());
                    q.lines.push(format!(
                        "Imports cost more: about {} points on prices over the next year",
                        rate_text(-percent * 100 / 6)
                    ));
                    let owed = self.foreign_money_debt(id);
                    if owed > 0 {
                        q.lines.push(format!(
                            "Debt in foreign money grows by {}",
                            money_text(owed * i64::from(-percent) / i64::from(100 + percent))
                        ));
                    }
                } else {
                    q.lines
                        .push("Imports and foreign debt get cheaper, exports suffer".into());
                }
            }
            MoneyOrder::MoneyControls { on } => {
                self.shared_money_bars(id)?;
                on_off(*on, m.controls)?;
                if *on && p.rescue.is_some() {
                    return Err("The rescue programme forbids it.".into());
                }
                if *on {
                    consult(&mut q, CreditMatter::Controls)?;
                }
                q.influence = 15;
                q.lines.push(if *on {
                    "Money finds it harder to flee: a third less pressure on the rate".into()
                } else {
                    "Money may come and go. Investors like it; bad news hits harder".into()
                });
                if *on {
                    q.lines
                        .push("Trade suffers a little, and business objects".into());
                }
            }
            MoneyOrder::DefendCurrency => {
                self.shared_money_bars(id)?;
                if m.defended_until.is_some() {
                    return Err("The bank is already defending the currency.".into());
                }
                q.influence = 10;
                q.days = Some(180);
                q.lines
                    .push("The bank's rate rises by three points for half a year".into());
                q.lines
                    .push("The currency gains, borrowing and business slow down".into());
            }
            MoneyOrder::BuyReserves { amount } => {
                self.shared_reserves(id)?;
                if amount.0 <= 0 || amount.0 > size / 20 {
                    return Err("Buy between nothing and 5% of GDP at a time.".into());
                }
                if m.reserves + amount.0 > size {
                    return Err("The vaults are full.".into());
                }
                q.cash = *amount;
                q.lines.push(format!(
                    "Reserves rise to {}",
                    money_text(m.reserves + amount.0)
                ));
            }
            MoneyOrder::SellReserves { amount } => {
                self.shared_reserves(id)?;
                if amount.0 <= 0 || amount.0 > size / 20 {
                    return Err("Sell between nothing and 5% of GDP at a time.".into());
                }
                if amount.0 > m.reserves {
                    return Err("The bank does not hold that much.".into());
                }
                if p.bank.mandate == BankMandate::Independent {
                    return Err("An independent bank does not hand over its reserves.".into());
                }
                if amount.0 > self.countries[id].accounts.external.0 {
                    return Err("The sum is out of reach.".into());
                }
                q.influence = 6;
                q.lines
                    .push(format!("{} for the treasury", money_text(amount.0)));
                q.lines.push(format!(
                    "Reserves fall to {}",
                    money_text(m.reserves - amount.0)
                ));
            }
            MoneyOrder::AskSwapLine { friend } => {
                self.shared_money_bars(id)?;
                if friend == id || !self.st().nations.contains_key(friend) {
                    return Err("Choose another government.".into());
                }
                if self.st().at_war(id, friend) {
                    return Err("You are at war with them.".into());
                }
                if m.swap.is_some() {
                    return Err("A friend already stands behind the currency.".into());
                }
                rested("swap")?;
                let amount = self.swap_size(content, id, friend);
                if amount * 200 < size {
                    return Err("They have too little to spare.".into());
                }
                q.influence = 12;
                q.acceptance = Some(self.swap_welcome(content, id, friend));
                q.lines
                    .push(format!("{} on call for two years", money_text(amount)));
                q.lines
                    .push("If your reserves run out it is paid in, and you owe it back".into());
            }
            MoneyOrder::JoinUnion => {
                if m.regime == CurrencyRegime::Union || m.joining.is_some() {
                    return Err("You are already in, or on the way.".into());
                }
                if self.money_signed(id) {
                    return Err("You have signed for another shared currency.".into());
                }
                if let Some(why) = self.union_entry_bars(content, id).first() {
                    return Err(why.clone());
                }
                consult(&mut q, CreditMatter::JoinUnion)?;
                q.influence = 40;
                q.days = Some(UNION_PREPARATION_DAYS);
                q.lines
                    .push("The conditions are checked again on the day of entry".into());
                q.lines
                    .push("No own rate, no devaluation, no printing afterwards".into());
                q.lines
                    .push("Others trust the shared money and save in it".into());
            }
            MoneyOrder::LeaveUnion => {
                if m.regime != CurrencyRegime::Union {
                    return Err("You have your own currency.".into());
                }
                consult(&mut q, CreditMatter::LeaveUnion)?;
                q.influence = 60;
                q.lines
                    .push("The new currency loses about 15% at once".into());
                q.lines
                    .push("Debt held abroad stays in the old money and grows".into());
                q.lines
                    .push("Every other member takes it badly (−20 opinion)".into());
            }
            MoneyOrder::SetPriceAim { target } => {
                self.shared_money_bars(id)?;
                if !(0..=600).contains(target) || *target == m.target {
                    return Err("Choose another aim, between 0% and 6%.".into());
                }
                rested("aim")?;
                q.influence = 15;
                q.lines.push(format!(
                    "The bank aims for prices rising {} a year",
                    rate_text(*target)
                ));
                q.lines.push(if *target > m.target {
                    "Easier money now; people soon expect higher prices".into()
                } else {
                    "Steadier prices later; the rate goes up first".into()
                });
            }
            MoneyOrder::PriceControls { on } => {
                on_off(*on, m.price_controls)?;
                if *on && p.rescue.is_some() {
                    return Err("The rescue programme forbids it.".into());
                }
                q.influence = 12;
                if *on {
                    q.lines
                        .push("About half of the extra price rise stays off the shop tags".into());
                    q.lines.push(
                        "It is only put off: shelves empty and factories slow, month by month"
                            .into(),
                    );
                } else {
                    q.lines.push(format!(
                        "Prices held back so far come through: up to {} points",
                        rate_text(m.held_back / 2)
                    ));
                }
            }
            MoneyOrder::Subsidies { on } => {
                on_off(*on, m.subsidies)?;
                let cost = self.bps(content, id, SUBSIDY_BPS);
                if *on {
                    if self.countries[id].available_cash().0 < cost / 4 {
                        return Err("The treasury cannot pay for it.".into());
                    }
                    q.influence = 5;
                    q.lines.push(format!("Costs {} a year", money_text(cost)));
                    q.lines.push("+2 public mood, 0.9 points off prices".into());
                } else {
                    q.influence = 10;
                    q.lines.push(format!(
                        "Saves {} a year; workers and farmers object",
                        money_text(cost)
                    ));
                }
            }
            MoneyOrder::WagePact => {
                if m.wage_pact.is_some() {
                    return Err("A pact is in force.".into());
                }
                rested("pact")?;
                q.influence = 18;
                q.days = Some(WAGE_PACT_DAYS);
                q.acceptance = Some(self.pact_welcome(id));
                q.lines
                    .push("Wages rise 1.6 points less a year, and nobody strikes".into());
            }
            MoneyOrder::ReformCurrency => {
                self.shared_money_bars(id)?;
                if p.inflation < 1500 {
                    return Err("Only for money that has lost its name: prices must rise 15% a year or more.".into());
                }
                if p.printed * 100 > size {
                    return Err(
                        "Stop the presses first and wait for the last notes to be spent.".into(),
                    );
                }
                rested("reform")?;
                consult(&mut q, CreditMatter::Reform)?;
                q.influence = 35;
                q.lines.push(
                    "New notes, three zeros fewer. People expect far smaller price rises".into(),
                );
                q.lines.push(
                    "Savers are hit once more. If prices take off again, a second try is harder"
                        .into(),
                );
            }
            // `shared_terms` has dealt with the rest.
            _ => {}
        }
        Ok(q)
    }
    /// Members keep some reserves of their own, but those do not carry the rate.
    fn shared_reserves(&self, id: &CountryId) -> Result<(), String> {
        self.shared_money_bars(id)
    }
    fn swap_size(&self, content: &Content, id: &CountryId, friend: &CountryId) -> i64 {
        (self.coin(friend).reserves / 4).min(self.gdp(content, id) * 3 / 100)
    }
    pub(super) fn money_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &MoneyOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let me = name(content, id);
        let day = self.day;
        let later = |days: u32| CampaignDay::new(day.units() + days);
        if self.shared_apply(content, id, order, refused)? {
            return Ok(());
        }
        let matter = match order {
            MoneyOrder::MoneyControls { on: true } => Some(CreditMatter::Controls),
            MoneyOrder::JoinUnion => Some(CreditMatter::JoinUnion),
            MoneyOrder::LeaveUnion => Some(CreditMatter::LeaveUnion),
            MoneyOrder::ReformCurrency => Some(CreditMatter::Reform),
            _ => None,
        };
        if let Some(m) = matter
            && !self.settle_matter(content, id, m, refused)
        {
            return Ok(());
        }
        match order {
            MoneyOrder::SetRegime { regime } => {
                self.set_regime(id, *regime);
                self.coin_mut(id).pressure /= 2;
                self.rest(id, "regime", CURRENCY_REST_DAYS);
                let word = regime.label().to_lowercase();
                self.world_news(&[id], &format!("the currency of {me} changes: {word}."));
            }
            MoneyOrder::MoveRate { percent } => {
                self.jump_currency(id, percent * 100);
                let m = self.coin_mut(id);
                m.pressure = (m.pressure + percent * 2).clamp(0, 100);
                self.rest(id, "rate", 120);
                if *percent < 0 {
                    let p = self.purse_mut(id);
                    p.expected_inflation = (p.expected_inflation - percent * 6).min(MAX_INFLATION);
                    if *percent <= -10 {
                        self.group_remember(
                            id,
                            MemoryTopic::Legitimacy,
                            -2,
                            360,
                            "The currency was devalued",
                        );
                    }
                }
                let word = if *percent < 0 { "devalues" } else { "revalues" };
                self.world_news(
                    &[id],
                    &format!("{me} {word} its currency by {}%.", percent.abs()),
                );
            }
            MoneyOrder::MoneyControls { on } => {
                self.coin_mut(id).controls = *on;
                self.event(
                    id,
                    false,
                    if *on {
                        "Money may leave the country only with a permit."
                    } else {
                        "Limits on moving money abroad are lifted."
                    },
                );
            }
            MoneyOrder::DefendCurrency => {
                self.coin_mut(id).defended_until = Some(later(180));
                self.event(
                    id,
                    false,
                    "The central bank raises its rate to defend the currency.",
                );
            }
            MoneyOrder::BuyReserves { amount } => {
                let room = amount.0.min(self.countries[id].available_cash().0);
                let paid = self.pay(
                    id,
                    Account::Treasury,
                    Account::External,
                    room,
                    "Reserves bought for the central bank",
                );
                self.countries
                    .get_mut(id)
                    .expect("country")
                    .budget
                    .capital
                    .0 += paid;
                self.coin_mut(id).reserves += paid;
                self.shift_worth(id, -paid);
                self.event(
                    id,
                    false,
                    format!(
                        "The central bank gains reserves worth {}.",
                        money_text(paid)
                    ),
                );
            }
            MoneyOrder::SellReserves { amount } => {
                let got = self.strategy_receive(id, amount.0, "Reserves sold by the central bank");
                self.coin_mut(id).reserves -= got;
                self.shift_worth(id, got);
                self.event(
                    id,
                    false,
                    format!(
                        "Reserves worth {} are sold for the treasury.",
                        money_text(got)
                    ),
                );
            }
            MoneyOrder::AskSwapLine { friend } => {
                let them = name(content, friend);
                self.rest(id, "swap", 240);
                if refused {
                    self.event(
                        id,
                        false,
                        format!("{them} will not stand behind your currency."),
                    );
                } else {
                    let amount = self.swap_size(content, id, friend);
                    self.coin_mut(id).swap = Some(SwapLine {
                        from: friend.clone(),
                        amount,
                        until: later(730),
                    });
                    self.world_news(
                        &[id, friend],
                        &format!(
                            "{them} promises {me} up to {} to support its currency.",
                            money_text(amount)
                        ),
                    );
                }
            }
            MoneyOrder::JoinUnion => {
                self.coin_mut(id).joining = Some(later(UNION_PREPARATION_DAYS));
                self.world_news(
                    &[id],
                    &format!("{me} prepares to join the shared currency."),
                );
            }
            MoneyOrder::LeaveUnion => self.leave_currency_union(content, id, false),
            MoneyOrder::SetPriceAim { target } => {
                let p = self.purse_mut(id);
                // A softer aim is believed at once, a harder one only when it is kept.
                let step = target - p.money.target;
                p.expected_inflation += if step > 0 { step / 2 } else { step / 8 };
                p.expected_inflation = p.expected_inflation.clamp(LOWEST_INFLATION, MAX_INFLATION);
                p.money.target = *target;
                self.rest(id, "aim", 540);
                self.event(
                    id,
                    false,
                    format!(
                        "The central bank's new aim: prices rising {} a year.",
                        rate_text(*target)
                    ),
                );
            }
            MoneyOrder::PriceControls { on } => {
                self.coin_mut(id).price_controls = *on;
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Business),
                    if *on { -7 } else { 4 },
                    540,
                    "Price controls",
                );
                self.event(
                    id,
                    true,
                    if *on {
                        "Prices are fixed by law. The shelves are full, for now."
                    } else {
                        "Price controls end. What was held back comes through."
                    },
                );
            }
            MoneyOrder::Subsidies { on } => {
                self.coin_mut(id).subsidies = *on;
                let points = if *on { 3 } else { -6 };
                for group in [GroupKind::Labour, GroupKind::Farmers] {
                    self.group_remember(
                        id,
                        MemoryTopic::Group(group),
                        points,
                        360,
                        "Subsidies on food and fuel",
                    );
                }
                self.event(
                    id,
                    false,
                    if *on {
                        "The state pays part of every food and fuel bill."
                    } else {
                        "Subsidies on food and fuel end."
                    },
                );
            }
            MoneyOrder::WagePact => {
                if refused {
                    self.rest(id, "pact", 180);
                    self.event(id, false, "The unions will not sign a wage pact.");
                } else {
                    self.coin_mut(id).wage_pact = Some(later(WAGE_PACT_DAYS));
                    self.rest(id, "pact", WAGE_PACT_DAYS + 180);
                    self.group_remember(
                        id,
                        MemoryTopic::Group(GroupKind::Labour),
                        -3,
                        WAGE_PACT_DAYS,
                        "The wage pact",
                    );
                    self.event(id, false, "Unions and employers sign a wage pact.");
                }
            }
            MoneyOrder::ReformCurrency => {
                let p = self.purse_mut(id);
                // Each reform is believed less than the one before.
                let kept = 35 + 15 * p.money.reforms.min(3) as i32;
                p.expected_inflation = p.expected_inflation * kept / 100;
                p.inflation = p.inflation * (kept + 25).min(100) / 100;
                p.money.wages = p.money.wages * kept / 100;
                p.money.quote = p.money.quote.saturating_mul(1000).min(MOST_QUOTE);
                if let Some(t) = &mut p.money.tie {
                    t.parity = t.parity.saturating_mul(1000);
                }
                p.money.old_units = p.money.old_units.saturating_mul(1000);
                p.money.reforms += 1;
                self.rest(id, "reform", 1800);
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Professionals),
                    -6,
                    720,
                    "The old notes became worthless",
                );
                self.world_news(
                    &[id],
                    &format!("{me} brings in new money, three zeros lighter."),
                );
            }
            // `shared_apply` has dealt with the rest.
            _ => {}
        }
        Ok(())
    }
}
