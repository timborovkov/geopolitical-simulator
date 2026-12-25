//! What a government can do about its money, what it costs and who has to agree.
use super::trouble::percent_text;
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FinanceOrder {
    SellBonds {
        plan: BondPlan,
    },
    CancelSale,
    /// Standing instructions to the debt office.
    Instruct {
        refinance: bool,
        term: BondTerm,
        paydown: i32,
    },
    BuyBack {
        amount: Money,
    },
    /// A one-off tax rebate from spare cash.
    GiveBack {
        amount: Money,
    },
    SetBudgetRule {
        rule: BudgetRule,
    },
    SetMandate {
        mandate: BankMandate,
    },
    /// How closely banks are watched, and a levy on share and property deals.
    Supervise {
        level: BankSupervision,
        levy: bool,
    },
    /// Lean on a bank that is not under orders to cut its rate.
    LeanOnBank,
    /// Order a rate from a bank that is.
    OrderRate {
        rate: i32,
    },
    PrintMoney {
        amount: Money,
    },
    AskRescue,
    AnswerRescue {
        answer: RescueAnswer,
    },
    LeaveRescue,
    /// Ask holders to give up part of what they are owed.
    Settle {
        cut: i32,
    },
    Default {
        scope: DefaultScope,
    },
    Lend {
        target: CountryId,
        amount: Money,
        extra: i32,
    },
    AnswerLoan {
        request: u64,
        accept: bool,
    },
    ForgiveLoans {
        target: CountryId,
    },
    FoundFund {
        purpose: FundPurpose,
        risk: FundRisk,
        source: FundSource,
        amount: Money,
    },
    RunFund {
        risk: FundRisk,
        source: FundSource,
        payout: i32,
    },
    PayIntoFund {
        amount: Money,
    },
    TakeFromFund {
        amount: Money,
    },
    BuyStake {
        target: CountryId,
        amount: Money,
    },
    SellStake {
        target: CountryId,
    },
    /// The currency and prices.
    Money(MoneyOrder),
}
simple_enum!(RescueAnswer { Accept => "Accept", Bargain => "Bargain", Refuse => "Refuse" });

/// A matter the regime has to agree to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreditMatter {
    Sale,
    FreeBank,
    TieBank,
    Brake,
    DropBrake,
    Rescue,
    Default(DefaultScope),
    Fund,
    RaidFund,
    Controls,
    JoinUnion,
    LeaveUnion,
    Reform,
}
impl CreditMatter {
    fn key(self) -> &'static str {
        match self {
            Self::Sale => "sale",
            Self::FreeBank | Self::TieBank => "bank",
            Self::Brake | Self::DropBrake => "rule",
            Self::Rescue => "rescue",
            Self::Default(_) => "default",
            Self::Fund => "fund",
            Self::RaidFund => "raid",
            Self::Controls => "controls",
            Self::JoinUnion | Self::LeaveUnion => "union",
            Self::Reform => "reform",
        }
    }
    /// The case for it, then each group from −3 to 3 in `GroupKind::ALL` order: business,
    /// labour, farmers, professionals, security, civil service, faith, civic movements.
    fn views(self) -> (&'static str, i32, [i32; 8]) {
        match self {
            Self::Sale => ("The state has bills to pay", 14, [-1, 1, 1, -1, 1, 1, 0, 0]),
            Self::FreeBank => ("Lower rates in the long run", 4, [3, -1, 0, 2, -1, 0, 0, 1]),
            Self::TieBank => (
                "The government wants the lever",
                4,
                [-3, 1, 1, -2, 1, 0, 0, -1],
            ),
            Self::Brake => (
                "Lenders reward discipline",
                5,
                [3, -2, -1, 2, -1, -1, 1, -1],
            ),
            Self::DropBrake => ("Freedom to spend", 4, [-2, 2, 1, -1, 1, 1, 0, 1]),
            Self::Rescue => ("The money is needed", 10, [2, -3, -1, 1, -1, -2, -1, -2]),
            Self::Default(DefaultScope::ForeignOnly) => {
                ("Why pay foreigners first?", 0, [-2, 2, 1, -2, 1, 0, 1, 1])
            }
            Self::Default(DefaultScope::Everyone) => {
                ("The debt cannot be paid", -8, [-3, 0, 0, -3, 0, -1, -1, 0])
            }
            Self::Fund => ("Savings for the country", 8, [1, -1, 0, 2, 0, 1, 0, 1]),
            Self::RaidFund => ("The money is there", 0, [-1, 1, 1, -2, 1, 0, -1, -2]),
            Self::Controls => ("Money must not flee", 6, [-3, 1, 0, -2, 1, 1, 0, 0]),
            Self::JoinUnion => ("A currency others trust", 4, [3, 0, -1, 2, -1, 1, 0, 0]),
            Self::LeaveUnion => ("Our own money again", -14, [-3, 1, 1, -3, 1, -1, 0, 0]),
            Self::Reform => ("Nobody trusts the old notes", 12, [2, 0, 0, -1, 0, 1, 0, 0]),
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Sale => "the bond sale",
            Self::FreeBank => "a free central bank",
            Self::TieBank => "closer control of the central bank",
            Self::Brake => "a debt brake",
            Self::DropBrake => "an end to the debt brake",
            Self::Rescue => "the rescue programme",
            Self::Default(_) => "a default",
            Self::Fund => "a wealth fund",
            Self::RaidFund => "taking the savings of future generations",
            Self::Controls => "limits on moving money abroad",
            Self::JoinUnion => "joining the shared currency",
            Self::LeaveUnion => "leaving the shared currency",
            Self::Reform => "new money",
        }
    }
}
/// Longest a government may be asked to wait after a refusal at home.
const REFUSED_DAYS: u32 = 60;

/// Goodwill bought by a rebate: two points for each percent of output, five at most.
fn rebate_points(amount: i64, size: i64) -> i32 {
    (1 + amount * 200 / size.max(1)).min(5) as i32
}
fn positive(m: Money) -> Result<i64, String> {
    if m.0 > 0 {
        Ok(m.0)
    } else {
        Err("Choose an amount.".into())
    }
}
impl World {
    /// Who has to agree under this system of rule, and days until they decide.
    pub fn credit_route(&self, content: &Content, id: &CountryId) -> (&'static str, u32) {
        match self.governing_rules(content, id).map(|g| g.route.clone()) {
            Ok(DecisionRoute::Legislature) => ("Parliament votes", 21),
            Ok(DecisionRoute::PartyCouncil) => ("The party leadership decides", 14),
            Ok(DecisionRoute::RoyalDecree) => ("The ruler decides with the council", 7),
            Ok(DecisionRoute::ReligiousCouncil) => ("The religious council decides", 14),
            Ok(DecisionRoute::MilitaryCouncil) => ("The military council decides", 7),
            _ => ("The leader decides", 5),
        }
    }
    /// How a matter would go down at home, reason by reason.
    pub fn home_approval(
        &self,
        content: &Content,
        id: &CountryId,
        matter: CreditMatter,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let (case, base, stances) = matter.views();
        a.add(case, base);
        let c = &self.countries[id];
        let polity = self.polity(id);
        let open = polity.regime.competitive();
        let clout = polity.clout();
        for (k, group) in GroupKind::ALL.iter().enumerate() {
            // Where nobody votes, only those with power behind them are heard.
            let weight = if open { 12 } else { 18 };
            a.add(
                format!(
                    "{} {}",
                    group.label(),
                    if stances[k] < 0 {
                        "against"
                    } else {
                        "in favour"
                    }
                ),
                stances[k] * clout[k] / weight,
            );
        }
        if open {
            a.add("Support in parliament", (c.legislative_support - 50) / 2);
        } else {
            let route = match self.governing_rules(content, id).map(|g| g.route.clone()) {
                Ok(DecisionRoute::PartyCouncil) => ("Party discipline", 5),
                Ok(DecisionRoute::RoyalDecree) => ("The ruler's word", 9),
                Ok(DecisionRoute::MilitaryCouncil) => ("Orders are orders", 6),
                Ok(DecisionRoute::ReligiousCouncil) => ("The council's blessing", 4),
                _ => ("The leader's word", 9),
            };
            a.add(route.0, route.1);
            a.add("Loyalty of the inner circle", (c.elite_support - 50) / 2);
        }
        let share = self.debt_share(content, id);
        let desperate = self.debt_trouble(content, id).is_some();
        match matter {
            CreditMatter::Sale => {
                a.add(
                    "Debt already owed",
                    -((share - 7000) / 400).clamp(0, 15) as i32,
                );
                if self.purse(id).office.rule == BudgetRule::Brake {
                    a.add("The debt brake", -14);
                }
            }
            CreditMatter::Brake => a.add(
                "Size of the debt",
                ((share - 5000) / 500).clamp(-6, 10) as i32,
            ),
            CreditMatter::Rescue | CreditMatter::Default(_) | CreditMatter::RaidFund => {
                if desperate {
                    a.add("The coffers are empty", 16);
                } else {
                    a.add("There is no need for it", -22);
                }
                if matter == CreditMatter::Default(DefaultScope::ForeignOnly)
                    && !desperate
                    && self.fin().climate == CreditClimate::Crunch
                    && self.purse(id).rating < SAFE_GRADE - 3
                {
                    a.add("Foreign lenders are closing the door", 12);
                }
                if matches!(matter, CreditMatter::Default(_))
                    && self.purse(id).missed_since.is_some()
                {
                    a.add("Payments are already being missed", 10);
                }
            }
            CreditMatter::LeaveUnion => {
                if desperate {
                    a.add("The coffers are empty", 14);
                }
                a.add("Anger in the streets", (polity.unrest - 40).max(0) / 3);
            }
            CreditMatter::Controls => {
                a.add("Pressure on the currency", self.coin(id).pressure / 5);
            }
            _ => {}
        }
        a
    }
    /// Groups remember how the matter was settled.
    fn credit_reaction(&mut self, id: &CountryId, matter: CreditMatter, reason: &str) {
        let (_, _, stances) = matter.views();
        for (k, group) in GroupKind::ALL.iter().enumerate() {
            if stances[k].abs() >= 2 {
                self.group_remember(id, MemoryTopic::Group(*group), stances[k] * 3, 720, reason);
            }
        }
    }
    /// Record how the matter ended at home. True when it may go ahead.
    pub(super) fn settle_matter(
        &mut self,
        content: &Content,
        id: &CountryId,
        m: CreditMatter,
        refused: bool,
    ) -> bool {
        if !refused {
            self.credit_reaction(id, m, &format!("What was decided on {}", m.title()));
            return true;
        }
        let route = self.credit_route(content, id).0;
        self.rest(id, m.key(), REFUSED_DAYS);
        self.group_remember(
            id,
            MemoryTopic::Legitimacy,
            -2,
            180,
            "Turned down on public finance",
        );
        self.event(
            id,
            true,
            format!(
                "{route}, and the answer is no to {}. The matter rests for {REFUSED_DAYS} days.",
                m.title()
            ),
        );
        false
    }
    pub(super) fn matter_open(&self, id: &CountryId, matter: CreditMatter) -> Result<(), String> {
        match self.purse(id).rests.get(matter.key()) {
            Some(day) if *day > self.day => {
                Err(format!("The matter is closed until {}.", spelled(*day)))
            }
            _ => Ok(()),
        }
    }
    fn fund_of(&self, id: &CountryId) -> Result<&WealthFund, String> {
        self.purse(id)
            .fund
            .as_ref()
            .ok_or_else(|| "There is no wealth fund yet.".into())
    }
    pub(in crate::strategy) fn finance_terms(
        &self,
        content: &Content,
        id: &CountryId,
        order: &FinanceOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let p = self.purse(id);
        let size = gdp(content, id);
        let (route, wait) = self.credit_route(content, id);
        let other = |target: &CountryId| -> Result<String, String> {
            if target == id {
                return Err("Choose another government.".into());
            }
            if !self.st().nations.contains_key(target) {
                return Err("Unknown government.".into());
            }
            if self.st().at_war(id, target) {
                return Err("You are at war with them.".into());
            }
            Ok(name(content, target))
        };
        let consult = |q: &mut Quote, matter: CreditMatter| -> Result<(), String> {
            self.matter_open(id, matter)?;
            q.lines.push(format!("{route}."));
            q.acceptance = Some(self.home_approval(content, id, matter));
            Ok(())
        };
        match order {
            FinanceOrder::SellBonds { plan } => {
                let amount = positive(plan.amount)?;
                if let Some(why) = self.market_closed(id) {
                    return Err(why.into());
                }
                if p.sale.is_some() {
                    return Err("A bond sale is already being prepared.".into());
                }
                if amount > size / 10 {
                    return Err("One sale can raise at most 10% of GDP.".into());
                }
                if amount < bps(content, id, SMALLEST_SALE_BPS) {
                    return Err("Too small to be worth a sale.".into());
                }
                if self.countries[id].debt.0 + amount > size * 3 / 2 {
                    return Err("No lender goes beyond a debt of 150% of GDP.".into());
                }
                if self.too_many_bonds(id) {
                    return Err(
                        "The debt office cannot manage more bonds. Let some fall due first.".into(),
                    );
                }
                if !(0..=MAX_EXTRA).contains(&plan.extra) || plan.foreign_money && !plan.foreign {
                    return Err("Those terms cannot be offered.".into());
                }
                consult(&mut q, CreditMatter::Sale)?;
                q.influence = 6;
                q.days = Some(wait);
                let rate =
                    self.borrowing_rate(content, id, plan.term, plan.foreign_money) + plan.extra;
                let demand = self.expected_demand(content, id, plan);
                let raised = amount * i64::from(demand) / 100;
                q.lines.push(format!(
                    "Expected rate {} for {}: {} a year",
                    rate_text(rate),
                    plan.term.label(),
                    money_text(raised * i64::from(rate) / 10_000)
                ));
                q.lines.push(match demand {
                    ..=24 => format!("Likely to fail: buyers for only {demand}%"),
                    25..=99 => format!("Buyers for about {demand}%: {} raised", money_text(raised)),
                    _ => "Buyers for all of it".into(),
                });
                q.lines
                    .push("Rate and demand are set on the day of the sale".into());
                if plan.foreign_money {
                    q.lines
                        .push("A weaker currency would make this debt larger".into());
                }
            }
            FinanceOrder::CancelSale => {
                if p.sale.is_none() {
                    return Err("No bond sale is being prepared.".into());
                }
                q.lines.push("Nothing is borrowed".into());
            }
            FinanceOrder::Instruct {
                refinance,
                term,
                paydown,
            } => {
                if !(0..=300).contains(paydown) {
                    return Err(
                        "The sinking fund takes between nothing and 3% of GDP a year.".into(),
                    );
                }
                if *refinance == p.office.refinance
                    && *term == p.office.term
                    && *paydown == p.office.paydown
                {
                    return Err("These are already the debt office's orders.".into());
                }
                q.lines.push(if *refinance {
                    format!(
                        "Bonds that fall due are swapped for new ones of {}",
                        term.label()
                    )
                } else {
                    "Bonds that fall due are paid in cash".into()
                });
                if *paydown > 0 {
                    q.lines.push(format!(
                        "Up to {} a year buys back debt, when cash stays above 2% of GDP",
                        money_text(bps(content, id, *paydown))
                    ));
                }
            }
            FinanceOrder::BuyBack { amount } => {
                let amount = positive(*amount)?;
                if self.stopped_debt(id) > 0 {
                    return Err("Settle the default first.".into());
                }
                if amount > size / 20 {
                    return Err("One buy-back can use at most 5% of GDP.".into());
                }
                if amount > self.talks_cover(id) {
                    return Err("There are not that many bonds left on the market.".into());
                }
                q.cash = Money(amount);
                q.lines.push(
                    "Bonds with the dearest interest go first, at today's market price".into(),
                );
            }
            FinanceOrder::GiveBack { amount } => {
                let amount = positive(*amount)?;
                if p.rescue.is_some() {
                    return Err("The rescue programme forbids it.".into());
                }
                if self.stopped_debt(id) > 0 || p.missed_since.is_some() {
                    return Err("Pay your debts first.".into());
                }
                if amount > size * 3 / 100 {
                    return Err("One rebate can cost at most 3% of GDP.".into());
                }
                if let Some(day) = p.rests.get("rebate").filter(|d| **d > self.day) {
                    return Err(format!("One rebate a year. Next: {}.", spelled(*day)));
                }
                q.cash = Money(amount);
                q.lines
                    .push("Households get the money and spend part of it".into());
                q.lines.push(format!(
                    "Workers and farmers remember it for a year (+{})",
                    rebate_points(amount, size)
                ));
            }
            FinanceOrder::SetBudgetRule { rule } => {
                if *rule == p.office.rule {
                    return Err("That is already the rule.".into());
                }
                consult(
                    &mut q,
                    if *rule == BudgetRule::Brake {
                        CreditMatter::Brake
                    } else {
                        CreditMatter::DropBrake
                    },
                )?;
                q.influence = 20;
                match rule {
                    BudgetRule::Brake => {
                        q.lines.push("+4 credit score, −1 public mood".into());
                        q.lines
                            .push("New bond sales are much harder to approve".into());
                    }
                    BudgetRule::Free => q
                        .lines
                        .push("The rating loses 4 points and trust suffers".into()),
                }
            }
            FinanceOrder::Money(order) => return self.money_terms(content, id, order),
            FinanceOrder::Supervise { level, levy } => {
                self.supervision_terms(content, id, *level, *levy, &mut q)?;
            }
            FinanceOrder::SetMandate { mandate } => {
                self.shared_money_bars(id)?;
                if *mandate == p.bank.mandate {
                    return Err("That is already the law.".into());
                }
                if p.rescue.is_some() && *mandate == BankMandate::Controlled {
                    return Err("The rescue programme forbids it.".into());
                }
                if *mandate == BankMandate::Independent
                    && !self.polity(id).regime.competitive()
                    && p.inflation < 900
                    && p.rating > 6
                {
                    return Err(
                        "No ruler gives up the lever while prices are calm and credit is good."
                            .into(),
                    );
                }
                consult(
                    &mut q,
                    if (*mandate as i32) < p.bank.mandate as i32 {
                        CreditMatter::FreeBank
                    } else {
                        CreditMatter::TieBank
                    },
                )?;
                q.influence = 30;
                q.lines.push(
                    match mandate {
                        BankMandate::Independent => {
                            "The bank fights inflation, prints nothing and wins trust"
                        }
                        BankMandate::Guided => {
                            "The bank listens to the government and may print a little"
                        }
                        BankMandate::Controlled => {
                            "You set the rate and may print; lenders and savers take fright"
                        }
                    }
                    .into(),
                );
                q.lines.push("It cannot change again for two years".into());
            }
            FinanceOrder::LeanOnBank => {
                self.shared_money_bars(id)?;
                if p.bank.mandate == BankMandate::Controlled {
                    return Err("The bank already takes orders. Set the rate.".into());
                }
                if p.bank.pressed_until.is_some() {
                    return Err("The bank is already under pressure.".into());
                }
                q.influence = 15;
                q.days = Some(PRESSURE_DAYS);
                q.lines
                    .push("The rate falls by about 1.5 points for nine months".into());
                q.lines
                    .push("Prices rise faster, savers and professionals object".into());
            }
            FinanceOrder::OrderRate { rate } => {
                if p.bank.mandate != BankMandate::Controlled {
                    return Err("The central bank does not take orders.".into());
                }
                if !(0..=MAX_BANK_RATE).contains(rate) || *rate == p.bank.ordered {
                    return Err("Choose another rate.".into());
                }
                q.lines.push(format!(
                    "The bank moves towards {} over the coming months",
                    rate_text(*rate)
                ));
            }
            FinanceOrder::PrintMoney { amount } => {
                self.shared_money_bars(id)?;
                let amount = positive(*amount)?;
                let limit = self.printing_limit(content, id);
                if limit == 0 {
                    return Err(
                        "An independent central bank does not print for the government.".into(),
                    );
                }
                if p.rescue.is_some() {
                    return Err("The rescue programme forbids it.".into());
                }
                if p.next_printing > self.day {
                    return Err(format!(
                        "The presses rest until {}.",
                        spelled(p.next_printing)
                    ));
                }
                if amount > limit {
                    return Err(format!("At most {} at a time.", money_text(limit)));
                }
                q.influence = 10;
                q.lines.push(format!(
                    "{} for the treasury, taken from what savings are worth",
                    money_text(amount)
                ));
                q.lines.push(format!(
                    "Prices rise by about {} points more a year at first",
                    percent_text((amount * 25_000 / size) as i32)
                ));
                q.lines
                    .push("The currency weakens and foreign debt grows with it".into());
            }
            FinanceOrder::AskRescue => {
                if p.rescue.is_some() || p.offer.is_some() {
                    return Err("The international lender is already at the table.".into());
                }
                if p.next_rescue > self.day {
                    return Err(format!(
                        "The lender will not talk before {}.",
                        spelled(p.next_rescue)
                    ));
                }
                let why = self
                    .debt_trouble(content, id)
                    .ok_or("The lender helps only governments in trouble.")?;
                let t = self.rescue_terms(content, id);
                q.influence = 10;
                q.acceptance = Some(self.rescue_welcome(content, id));
                q.lines.push(why);
                q.lines.push(format!(
                    "Offer: {} at {}",
                    money_text(t.amount.0),
                    rate_text(t.rate)
                ));
                q.lines.push(format!(
                    "Price: cuts of {}% of GDP a year for three years",
                    percent_text(t.cuts)
                ));
                q.lines.push("Asking commits you to nothing".into());
            }
            FinanceOrder::AnswerRescue { answer } => {
                let o = p.offer.as_ref().ok_or("No rescue has been offered.")?;
                match answer {
                    RescueAnswer::Accept => {
                        consult(&mut q, CreditMatter::Rescue)?;
                        q.influence = 10;
                        q.lines.push(format!(
                            "{} in four parts, the first at once",
                            money_text(o.amount.0)
                        ));
                        q.lines.push(format!(
                            "Cuts of {}% of GDP a year, −{} public mood",
                            percent_text(o.cuts),
                            o.cuts / 11
                        ));
                        q.lines
                            .push("No printing and no central bank under orders".into());
                    }
                    RescueAnswer::Bargain => {
                        if o.bargained {
                            return Err("The lender has made its last offer.".into());
                        }
                        q.influence = 15;
                        let mut a = Acceptance::default();
                        a.add("The lender wants a deal", 4);
                        a.add(
                            "It fears a default that spreads",
                            (size * 300
                                / self
                                    .st()
                                    .nations
                                    .keys()
                                    .map(|c| gdp(content, c))
                                    .sum::<i64>())
                            .min(15) as i32,
                        );
                        a.add("How the world is already", self.fin().panic / 8);
                        a.add(
                            "Programmes you walked out of",
                            -(p.rescues.min(3) as i32 * 5),
                        );
                        a.add("What it thinks your books need", -(8 - p.rating).max(0));
                        q.acceptance = Some(a);
                        q.lines
                            .push("If it agrees, the cuts are a quarter smaller".into());
                    }
                    RescueAnswer::Refuse => {
                        q.lines.push("Pride costs nothing today".into());
                    }
                }
            }
            FinanceOrder::LeaveRescue => {
                if p.rescue.is_none() {
                    return Err("There is no programme to leave.".into());
                }
                q.lines.push("The cuts end and the money stops".into());
                q.lines
                    .push("The rating falls by two steps; no new rescue for two years".into());
            }
            FinanceOrder::Settle { cut } => {
                if !(10..=70).contains(cut) {
                    return Err("A cut must lie between 10% and 70%.".into());
                }
                if self.talks_cover(id) <= 0 {
                    return Err("There is nothing to settle.".into());
                }
                if p.next_talks > self.day {
                    return Err(format!(
                        "The holders will not talk before {}.",
                        spelled(p.next_talks)
                    ));
                }
                if self.stopped_debt(id) == 0 && self.debt_trouble(content, id).is_none() {
                    return Err("Holders see no reason to give anything up.".into());
                }
                q.influence = 20;
                q.acceptance = Some(self.settlement_welcome(content, id, *cut));
                q.lines.push(format!(
                    "Debt falls by {}",
                    money_text(self.talks_cover(id) * i64::from(*cut) / 100)
                ));
                q.lines
                    .push("The rest is due in five, ten and fifteen years".into());
                if self.stopped_debt(id) == 0 {
                    q.lines
                        .push("It still counts as half a default in the eyes of lenders".into());
                }
            }
            FinanceOrder::Default { scope } => {
                if self.stopped_debt(id) > 0 {
                    return Err("Payments have stopped already.".into());
                }
                if self.talks_cover(id) <= 0 {
                    return Err("There is nothing to default on.".into());
                }
                consult(&mut q, CreditMatter::Default(*scope))?;
                q.influence = 20;
                q.lines.push(
                    match scope {
                        DefaultScope::Everyone => {
                            "Payments stop on every bond except the rescue loans"
                        }
                        DefaultScope::ForeignOnly => {
                            "Payments stop on bonds held abroad; savers at home are paid"
                        }
                    }
                    .into(),
                );
                q.lines
                    .push("The rating falls to D and nobody lends until you settle".into());
                q.lines.push("Lenders remember for fifteen years".into());
                q.lines
                    .push("The currency falls, −10 prestige, anger at home and abroad".into());
            }
            FinanceOrder::Lend {
                target,
                amount,
                extra,
            } => {
                let them = other(target)?;
                let amount = positive(*amount)?;
                if amount > gdp(content, target) / 20 {
                    return Err(format!(
                        "{them} cannot take more than 5% of its GDP at once."
                    ));
                }
                if amount > self.countries[target].accounts.external.0 {
                    return Err("The sum is out of reach.".into());
                }
                if !(0..=400).contains(extra) {
                    return Err("Choose a rate up to four points above the world rate.".into());
                }
                if self.too_many_bonds(target)
                    || self.countries[target].debt.0 + amount > gdp(content, target) * 3 / 2
                {
                    return Err(format!("{them} is over its head in debt."));
                }
                let rate = self.fin().world_rate + extra;
                q.influence = 8;
                q.cash = Money(amount);
                q.acceptance = Some(self.loan_welcome(content, id, target, amount, rate));
                q.lines.push(format!(
                    "Five years at {}: {} a year",
                    rate_text(rate),
                    money_text(amount * i64::from(rate) / 10_000)
                ));
                q.lines
                    .push("A debtor listens to its lender in every negotiation".into());
                q.lines.push(format!(
                    "Their rating is {}: {}",
                    credit_letters(self.purse(target).rating),
                    credit_word(self.purse(target).rating).to_lowercase()
                ));
            }
            FinanceOrder::AnswerLoan { request, accept } => {
                let r = self
                    .fin()
                    .requests
                    .iter()
                    .find(|r| r.id == *request)
                    .filter(|_| id == &self.player)
                    .ok_or("The request has lapsed.")?;
                if *accept {
                    if self.st().at_war(id, &r.from) {
                        return Err("You are at war with them.".into());
                    }
                    q.cash = r.amount;
                    q.lines.push(format!("Five years at {}", rate_text(r.rate)));
                    q.lines
                        .push("+6 opinion, and a voice in their affairs".into());
                } else {
                    q.lines.push("−3 opinion".into());
                }
            }
            FinanceOrder::ForgiveLoans { target } => {
                other(target)?;
                let owed = self.owed_between(id, target);
                if owed == 0 {
                    return Err("They owe you nothing.".into());
                }
                q.lines
                    .push(format!("{} will never be paid back", money_text(owed)));
                q.lines
                    .push("Gratitude and +2 prestige; the hold over them is gone".into());
            }
            FinanceOrder::FoundFund {
                purpose, amount, ..
            } => {
                if p.fund.is_some() {
                    return Err("There is a wealth fund already.".into());
                }
                let amount = positive(*amount)?;
                if amount < bps(content, id, FUND_START_BPS) {
                    return Err(format!(
                        "A fund needs at least {} to begin.",
                        money_text(bps(content, id, FUND_START_BPS))
                    ));
                }
                consult(&mut q, CreditMatter::Fund)?;
                q.influence = 20;
                q.cash = Money(amount);
                q.lines.push(purpose.text().into());
                q.lines
                    .push("The money leaves the treasury; the assets are not cash".into());
            }
            FinanceOrder::RunFund {
                risk,
                source,
                payout,
            } => {
                let f = self.fund_of(id)?;
                if !(0..=MAX_PAYOUT).contains(payout) {
                    return Err("The payout lies between nothing and 6% a year.".into());
                }
                if (f.risk, f.source, f.payout) == (*risk, *source, *payout) {
                    return Err("The fund already works this way.".into());
                }
                let (gain, swing) = Self::fund_prospects(f.purpose, *risk);
                q.lines.push(format!(
                    "About {} a year; a bad year can cost {}",
                    rate_text(gain),
                    rate_text(swing)
                ));
                if *payout > 0 {
                    q.lines.push(format!(
                        "Pays the treasury {} a year",
                        money_text(f.value * i64::from(*payout) / 10_000)
                    ));
                }
            }
            FinanceOrder::PayIntoFund { amount } => {
                self.fund_of(id)?;
                q.cash = Money(positive(*amount)?);
                q.lines
                    .push("The money leaves the treasury; the assets are not cash".into());
            }
            FinanceOrder::TakeFromFund { amount } => {
                let f = self.fund_of(id)?;
                let amount = positive(*amount)?;
                if f.withdrawals.len() >= 6 {
                    return Err("Wait for earlier withdrawals to arrive.".into());
                }
                let free = self.fund_free(id);
                if amount > free {
                    let (frozen, by) = self.fund_frozen(id);
                    return Err(if frozen > 0 {
                        format!(
                            "Only {} can be sold: {} lies frozen by {}.",
                            money_text(free),
                            money_text(frozen),
                            name(content, &by[0])
                        )
                    } else {
                        format!("Only {} can be sold.", money_text(free))
                    });
                }
                q.days = Some(f.purpose.notice());
                q.lines
                    .push(format!("The money arrives in {} days", f.purpose.notice()));
                if f.purpose == FundPurpose::FutureGenerations {
                    consult(&mut q, CreditMatter::RaidFund)?;
                    q.influence = 25;
                    q.lines.push("−6 trust in the government for years".into());
                }
            }
            FinanceOrder::BuyStake { target, amount } => {
                let them = other(target)?;
                let f = self.fund_of(id)?;
                if f.purpose != FundPurpose::Stakes {
                    return Err(
                        "Only a fund for strategic stakes buys into foreign industry.".into(),
                    );
                }
                let amount = positive(*amount)?;
                if amount > self.fund_free(id) {
                    return Err("The fund does not have that much to place.".into());
                }
                if amount > gdp(content, target) / 50 {
                    return Err(format!(
                        "{them} would never sell more than 2% of its GDP at once."
                    ));
                }
                if self.st().trade.against(target).any(|c| &c.by == id)
                    || self.st().trade.against(id).any(|c| &c.by == target)
                {
                    return Err("Sanctions stand in the way.".into());
                }
                self.stake_rested(id, target)?;
                q.influence = 12;
                q.acceptance = Some(self.stake_welcome(content, id, target, amount));
                q.lines.push(format!(
                    "Moves {} of the fund into {them}'s industry",
                    money_text(amount)
                ));
                q.lines
                    .push("They listen more, and rivals grow suspicious".into());
            }
            FinanceOrder::SellStake { target } => {
                let them = other(target)?;
                if !self.fund_of(id)?.stakes.contains_key(target) {
                    return Err(format!("The fund owns nothing in {them}."));
                }
                if self.fund_frozen(id).1.contains(target) {
                    return Err(format!("{them} has frozen it."));
                }
                q.lines
                    .push("The money goes back to the fund's other assets".into());
            }
        }

        Ok(q)
    }
    fn stake_rested(&self, id: &CountryId, target: &CountryId) -> Result<(), String> {
        match self.purse(id).rests.get(&format!("stake:{}", target.0)) {
            Some(day) if *day > self.day => Err(format!(
                "They have said no; ask again after {}.",
                spelled(*day)
            )),
            _ => Ok(()),
        }
    }
    pub(super) fn rest(&mut self, id: &CountryId, key: &str, days: u32) {
        let day = self.day;
        let p = self.purse_mut(id);
        p.rests.retain(|_, d| *d > day);
        p.rests
            .insert(key.into(), CampaignDay::new(day.units() + days));
    }
    pub(in crate::strategy) fn finance_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &FinanceOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let me = name(content, id);
        // A matter of domestic approval that failed.
        let matter = match order {
            FinanceOrder::SellBonds { .. } => Some(CreditMatter::Sale),
            FinanceOrder::SetBudgetRule {
                rule: BudgetRule::Brake,
            } => Some(CreditMatter::Brake),
            FinanceOrder::SetBudgetRule { .. } => Some(CreditMatter::DropBrake),
            FinanceOrder::SetMandate { mandate } => {
                Some(if (*mandate as i32) < self.purse(id).bank.mandate as i32 {
                    CreditMatter::FreeBank
                } else {
                    CreditMatter::TieBank
                })
            }
            FinanceOrder::AnswerRescue {
                answer: RescueAnswer::Accept,
            } => Some(CreditMatter::Rescue),
            FinanceOrder::Default { scope } => Some(CreditMatter::Default(*scope)),
            FinanceOrder::FoundFund { .. } => Some(CreditMatter::Fund),
            FinanceOrder::TakeFromFund { .. } if quote.acceptance.is_some() => {
                Some(CreditMatter::RaidFund)
            }
            _ => None,
        };
        if let Some(m) = matter
            && !self.settle_matter(content, id, m, refused)
        {
            return Ok(());
        }
        let day = self.day;
        match order {
            FinanceOrder::SellBonds { plan } => {
                let sale_day = CampaignDay::new(day.units() + quote.days.unwrap_or(7));
                self.purse_mut(id).sale = Some(PendingSale {
                    plan: plan.clone(),
                    sale_day,
                });
                self.event(
                    id,
                    false,
                    format!(
                        "Bond sale approved: {} for {}, to be sold {} on {}.",
                        money_text(plan.amount.0),
                        plan.term.label(),
                        if plan.foreign { "abroad" } else { "at home" },
                        spelled(sale_day),
                    ),
                );
            }
            FinanceOrder::CancelSale => {
                self.purse_mut(id).sale = None;
                self.event(id, false, "The bond sale is called off.");
            }
            FinanceOrder::Instruct {
                refinance,
                term,
                paydown,
            } => {
                let o = &mut self.purse_mut(id).office;
                (o.refinance, o.term, o.paydown) = (*refinance, *term, *paydown);
                self.event(
                    id,
                    false,
                    format!(
                        "New orders for the debt office: {}.",
                        quote.lines.join("; ").to_lowercase()
                    ),
                );
            }
            FinanceOrder::BuyBack { amount } => {
                let (face, paid) = self.buy_back(content, id, amount.0);
                self.event(
                    id,
                    false,
                    format!(
                        "Bonds worth {} bought back for {}.",
                        money_text(face),
                        money_text(paid)
                    ),
                );
            }
            FinanceOrder::GiveBack { amount } => {
                let paid = self.savers_pay(id, Account::Treasury, amount.0, "Tax rebate");
                self.countries
                    .get_mut(id)
                    .expect("country")
                    .budget
                    .payments
                    .0 += paid;
                self.rest(id, "rebate", 365);
                let points = rebate_points(paid, gdp(content, id));
                for group in [GroupKind::Labour, GroupKind::Farmers] {
                    self.group_remember(id, MemoryTopic::Group(group), points, 365, "A tax rebate");
                }
                self.event(
                    id,
                    false,
                    format!(
                        "The government gives money back: {} for households.",
                        money_text(paid)
                    ),
                );
            }
            FinanceOrder::SetBudgetRule { rule } => {
                self.purse_mut(id).office.rule = *rule;
                self.rest(id, "rule", MANDATE_REST_DAYS);
                if *rule == BudgetRule::Free {
                    self.group_remember(
                        id,
                        MemoryTopic::Legitimacy,
                        -3,
                        540,
                        "The debt brake was given up",
                    );
                }
                self.event(
                    id,
                    true,
                    match rule {
                        BudgetRule::Brake => "A debt brake becomes law.",
                        BudgetRule::Free => "The debt brake is lifted.",
                    },
                );
            }
            FinanceOrder::Money(order) => self.money_apply(content, id, order, quote)?,
            FinanceOrder::Supervise { level, levy } => self.supervision_apply(id, *level, *levy),
            FinanceOrder::SetMandate { mandate } => {
                let p = self.purse_mut(id);
                p.bank.mandate = *mandate;
                p.bank.ordered = p.bank.rate;
                p.bank.pressed_until = None;
                if *mandate == BankMandate::Controlled {
                    p.expected_inflation = (p.expected_inflation + 200).min(MAX_INFLATION);
                }
                self.rest(id, "bank", MANDATE_REST_DAYS);
                self.event(
                    id,
                    true,
                    format!(
                        "The central bank's standing changes: {}.",
                        mandate.label().to_lowercase()
                    ),
                );
                self.world_news(
                    &[id],
                    &format!(
                        "the central bank of {me} is now {}.",
                        mandate.label().to_lowercase()
                    ),
                );
            }
            FinanceOrder::LeanOnBank => {
                let p = self.purse_mut(id);
                p.bank.pressed_until = Some(CampaignDay::new(day.units() + PRESSURE_DAYS));
                p.expected_inflation = (p.expected_inflation + 60).min(MAX_INFLATION);
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Professionals),
                    -6,
                    540,
                    "Pressure on the central bank",
                );
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Business),
                    -3,
                    540,
                    "Pressure on the central bank",
                );
                self.event(
                    id,
                    false,
                    "The government leans on the central bank. It gives way, for now.",
                );
            }
            FinanceOrder::OrderRate { rate } => {
                self.purse_mut(id).bank.ordered = *rate;
                self.event(
                    id,
                    false,
                    format!("The central bank is told to move to {}.", rate_text(*rate)),
                );
            }
            FinanceOrder::PrintMoney { amount } => {
                let got = self.print_money(id, amount.0);
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Business),
                    -4,
                    540,
                    "Money was printed",
                );
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Professionals),
                    -5,
                    540,
                    "Money was printed",
                );
                self.event(
                    id,
                    true,
                    format!(
                        "The presses run: {} for the treasury. Prices will follow.",
                        money_text(got)
                    ),
                );
            }
            FinanceOrder::AskRescue => {
                if refused {
                    self.purse_mut(id).next_rescue = CampaignDay::new(day.units() + 120);
                    self.event(id, true, "The international lender turns the request down. It will not talk again for four months.");
                } else {
                    let offer = self.rescue_terms(content, id);
                    self.event(id, true, format!(
                        "The international lender offers {} at {} in return for cuts of {}% of GDP a year. The offer stands until {}.",
                        money_text(offer.amount.0), rate_text(offer.rate), percent_text(offer.cuts), spelled(offer.expires),
                    ));
                    self.purse_mut(id).offer = Some(offer);
                }
            }
            FinanceOrder::AnswerRescue { answer } => {
                let Some(mut offer) = self.purse(id).offer.clone() else {
                    return Err("No rescue has been offered.".into());
                };
                match answer {
                    RescueAnswer::Accept => self.start_rescue(content, id, &offer),
                    RescueAnswer::Bargain => {
                        offer.bargained = true;
                        if !refused {
                            offer.cuts = offer.cuts * 3 / 4;
                        }
                        let cuts = percent_text(offer.cuts);
                        self.purse_mut(id).offer = Some(offer);
                        self.event(
                            id,
                            false,
                            if refused {
                                format!("The lender does not move: cuts of {cuts}% of GDP a year.")
                            } else {
                                format!("The lender gives ground: cuts of {cuts}% of GDP a year.")
                            },
                        );
                    }
                    RescueAnswer::Refuse => {
                        let p = self.purse_mut(id);
                        p.offer = None;
                        p.next_rescue = CampaignDay::new(day.units() + 120);
                        self.group_remember(
                            id,
                            MemoryTopic::Legitimacy,
                            2,
                            240,
                            "Stood up to the international lender",
                        );
                        self.event(
                            id,
                            true,
                            "The government refuses the international lender's terms.",
                        );
                    }
                }
            }
            FinanceOrder::LeaveRescue => {
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Labour),
                    8,
                    540,
                    "The cuts were thrown out",
                );
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Business),
                    -8,
                    720,
                    "The rescue was thrown away",
                );
                self.end_rescue(
                    content,
                    id,
                    "The government walks out of the rescue programme.",
                );
            }
            FinanceOrder::Settle { cut } => {
                if refused {
                    self.purse_mut(id).next_talks = CampaignDay::new(day.units() + 60);
                    self.event(
                        id,
                        true,
                        format!(
                            "The holders reject a cut of {cut}%. They will talk again in 60 days."
                        ),
                    );
                } else {
                    self.settle_with_holders(content, id, *cut);
                }
            }
            FinanceOrder::Default { scope } => self.declare_default(content, id, *scope),
            FinanceOrder::Lend {
                target,
                amount,
                extra,
            } => {
                if refused {
                    let them = name(content, target);
                    self.event(id, false, format!("{them} declines your loan."));
                } else {
                    let rate = self.fin().world_rate + extra;
                    self.lend_between(content, id, target, amount.0, rate);
                }
            }
            FinanceOrder::AnswerLoan { request, accept } => {
                let f = self.fin_mut();
                let at = f
                    .requests
                    .iter()
                    .position(|r| r.id == *request)
                    .ok_or("The request has lapsed.")?;
                let r = f.requests.remove(at);
                if *accept {
                    self.lend_between(content, id, &r.from, r.amount.0, r.rate);
                } else {
                    self.st_mut().shift_opinion(id, &r.from, -3);
                    let them = name(content, &r.from);
                    self.event(
                        id,
                        false,
                        format!("You turn down {them}'s request for a loan."),
                    );
                }
            }
            FinanceOrder::ForgiveLoans { target } => {
                let owed = self.forgive_loans(content, id, target);
                let them = name(content, target);
                let text = format!("{me} forgives {them} a debt of {}.", money_text(owed));
                self.event(id, false, text.clone());
                self.event(target, true, text.clone());
                self.world_news(&[id, target], &text);
            }
            FinanceOrder::FoundFund {
                purpose,
                risk,
                source,
                amount,
            } => {
                self.purse_mut(id).fund = Some(WealthFund::new(day, *purpose, *risk, *source));
                let paid = self.fund_deposit(id, amount.0);
                self.event(
                    id,
                    true,
                    format!(
                        "A wealth fund opens with {}. Purpose: {}.",
                        money_text(paid),
                        purpose.label().to_lowercase()
                    ),
                );
                self.world_news(&[id], &format!("{me} founds a national wealth fund."));
            }
            FinanceOrder::RunFund {
                risk,
                source,
                payout,
            } => {
                if let Some(f) = &mut self.purse_mut(id).fund {
                    (f.risk, f.source, f.payout) = (*risk, *source, *payout);
                }
                self.event(
                    id,
                    false,
                    format!(
                        "New orders for the wealth fund: {} investments, {} paid out a year.",
                        risk.label().to_lowercase(),
                        rate_text(*payout)
                    ),
                );
            }
            FinanceOrder::PayIntoFund { amount } => {
                let paid = self.fund_deposit(id, amount.0);
                self.event(
                    id,
                    false,
                    format!("{} paid into the wealth fund.", money_text(paid)),
                );
            }
            FinanceOrder::TakeFromFund { amount } => {
                let ready = CampaignDay::new(day.units() + quote.days.unwrap_or(30));
                if let Some(f) = &mut self.purse_mut(id).fund {
                    f.withdrawals.push(FundWithdrawal {
                        amount: amount.0,
                        ready,
                    });
                }
                if matter.is_some() {
                    self.group_remember(
                        id,
                        MemoryTopic::Legitimacy,
                        -6,
                        1100,
                        "The savings of future generations were spent",
                    );
                }
                self.event(
                    id,
                    false,
                    format!(
                        "The wealth fund sells {} of its assets. The money arrives on {}.",
                        money_text(amount.0),
                        spelled(ready)
                    ),
                );
            }
            FinanceOrder::BuyStake { target, amount } => {
                let them = name(content, target);
                if refused {
                    self.rest(id, &format!("stake:{}", target.0), 180);
                    self.st_mut().shift_opinion(id, target, -3);
                    self.event(
                        id,
                        false,
                        format!("{them} blocks the purchase. Some things are not for sale."),
                    );
                    return Ok(());
                }
                if let Some(f) = &mut self.purse_mut(id).fund {
                    *f.stakes.entry(target.clone()).or_default() += amount.0;
                }
                self.rest(id, &format!("stake:{}", target.0), 180);
                self.st_mut().shift_opinion(id, target, 3);
                let watchers: Vec<CountryId> = self
                    .st()
                    .nations
                    .keys()
                    .filter(|c| *c != id && *c != target && self.rivals_with(c, id))
                    .cloned()
                    .collect();
                for w in &watchers {
                    self.st_mut().shift_opinion(id, w, -2);
                }
                let text = format!(
                    "the wealth fund of {me} buys {} of industry in {them}.",
                    money_text(amount.0)
                );
                self.event(
                    id,
                    false,
                    format!(
                        "The fund buys {} of industry in {them}.",
                        money_text(amount.0)
                    ),
                );
                self.world_news(&[id], &text);
            }
            FinanceOrder::SellStake { target } => {
                if let Some(f) = &mut self.purse_mut(id).fund {
                    f.stakes.remove(target);
                }
                let them = name(content, target);
                self.event(
                    id,
                    false,
                    format!("The fund sells what it owned in {them}."),
                );
            }
        }
        Ok(())
    }
}
