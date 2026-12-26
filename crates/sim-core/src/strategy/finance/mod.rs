//! Public finance: bonds, interest rates, credit ratings, the central bank, debt
//! trouble, rescue programmes, loans between states and wealth funds.
//!
//! Money is real: every payment moves between the accounts of one country, and a loan
//! between two states is a payment out of one treasury and into the other. Bonds live in
//! `Country::financing`, so public debt has one record. What a fund owns and what a bond
//! would sell for are paper values, kept here and never counted as cash.
//!
//! Money in the game is in constant prices, so every rate is a rate over and above
//! ordinary inflation. Weights, thresholds and rates are AUTHORED GAME VALUES; the few
//! figures taken from public statistics are named in `data.rs`.
mod ai;
mod bank;
mod coins;
mod currency;
mod data;
mod fund;
mod issue;
mod lending;
mod market;
mod money_ai;
mod money_orders;
mod orders;
mod prices;
mod shared;
mod trouble;
mod views;
pub use bank::*;
pub use coins::*;
pub use currency::*;
pub use data::*;
pub use fund::*;
pub use issue::*;
pub use lending::*;
pub use market::*;
pub use money_orders::*;
pub use orders::*;
pub use prices::*;
pub use shared::*;
pub use trouble::*;
pub use views::*;

use super::views::{bps, gdp, name};
use super::*;

simple_enum!(
    /// How long the state borrows for.
    BondTerm { Short => "1 year", Medium => "5 years", Long => "15 years" }
);
impl BondTerm {
    pub fn days(self) -> u32 {
        match self {
            Self::Short => 365,
            Self::Medium => 5 * 365,
            Self::Long => 15 * 365,
        }
    }
    pub(in crate::strategy) fn index(self) -> usize {
        self as usize
    }
}
/// Who holds a bond.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum CreditHolder {
    /// Banks, pension funds and savers at home.
    Domestic,
    Foreign,
    /// Another government.
    State(CountryId),
    /// The international lender behind rescue programmes.
    Lender,
}
simple_enum!(
    /// Credit in the world as a whole.
    CreditClimate { Easy => "Easy money", Normal => "Ordinary times", Tight => "Tight money", Crunch => "Credit crunch" }
);
simple_enum!(
    /// Who decides the central bank's rate.
    BankMandate { Independent => "Independent", Guided => "Guided", Controlled => "Under orders" }
);
simple_enum!(
    /// A rule the government binds itself to.
    BudgetRule { Free => "No rule", Brake => "Debt brake" }
);
simple_enum!(
    /// Which creditors a default hits.
    DefaultScope { ForeignOnly => "Foreign holders only", Everyone => "All holders" }
);

pub const RATING_WARNING_DAYS: u32 = 90;
pub const DEFAULT_MEMORY_DAYS: u32 = 15 * 365;
pub const MISSED_LIMIT_DAYS: u32 = 180;
pub const MANDATE_REST_DAYS: u32 = 730;
/// Ordinary inflation, already inside constant prices.
pub const ORDINARY_INFLATION: i32 = 200;
/// The central bank rate that neither pushes nor holds back.
pub const NEUTRAL_RATE: i32 = 250;
pub(crate) const FIRST_BOND: u64 = 1_000_000_000;
const HISTORY: usize = 120;
/// Lasting modifiers this system owns.
const RISING_PRICES: &str = "Rising prices";
const BANK_STANCE: &str = "Central bank rate";
const RESCUE_SOURCE: &str = "Rescue programme";
const HOME_FUND: &str = "Home development fund";
const BRAKE_SOURCE: &str = "Debt brake";
const EXCHANGE_RATE: &str = "Exchange rate";
const REAL_PAY: &str = "What wages buy";
const PRICES_AND_TAXES: &str = "Prices and taxes";
const MONEY_CONTROLS: &str = "Limits on moving money";
const PRICE_CONTROLS: &str = "Price controls";
const CHEAP_BREAD: &str = "Cheap food and fuel";
const OWN: [&str; 11] = [
    RISING_PRICES,
    BANK_STANCE,
    RESCUE_SOURCE,
    HOME_FUND,
    BRAKE_SOURCE,
    EXCHANGE_RATE,
    REAL_PAY,
    PRICES_AND_TAXES,
    MONEY_CONTROLS,
    PRICE_CONTROLS,
    CHEAP_BREAD,
];

fn ordinary_inflation() -> i32 {
    ORDINARY_INFLATION
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FinanceState {
    /// What the safest borrower pays, in basis points.
    pub world_rate: i32,
    pub climate: CreditClimate,
    pub climate_until: CampaignDay,
    /// Fear among lenders, 0 to 100.
    pub panic: i32,
    pub next_bond: u64,
    pub nations: BTreeMap<CountryId, PublicFinance>,
    /// Governments asking the player for a loan.
    pub requests: Vec<LoanRequest>,
    pub world_history: Vec<i32>,
    /// Currencies that several countries share.
    #[serde(
        default,
        alias = "currency_union",
        deserialize_with = "one_or_more_unions"
    )]
    pub currency_unions: Vec<CurrencyUnion>,
    /// Governments talking about a new shared currency, or about joining one.
    #[serde(default)]
    pub money_talks: Vec<SharedMoneyTalks>,
    /// How far trade balances have moved on average, in basis points of output.
    #[serde(default)]
    pub trade_drift: i32,
    /// Average yearly rise of prices in the world; what exchange rates are read against.
    #[serde(default = "ordinary_inflation")]
    pub world_prices: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublicFinance {
    /// Position on `CREDIT_GRADES`, worst first.
    pub rating: i32,
    /// −1 when a downgrade is coming, +1 when an upgrade is.
    pub outlook: i32,
    pub outlook_since: CampaignDay,
    pub bank: CentralBank,
    /// Yearly change of prices, in basis points.
    pub inflation: i32,
    pub expected_inflation: i32,
    /// Money printed, fading over a year.
    pub printed: i64,
    pub next_printing: CampaignDay,
    /// Real value of the currency abroad, after differences in prices; 10 000 at the start.
    pub currency: i32,
    /// The value at which bonds in foreign money were last counted.
    pub currency_mark: i32,
    pub office: DebtOffice,
    pub sale: Option<PendingSale>,
    /// First day of an unbroken run of missed payments.
    pub missed_since: Option<CampaignDay>,
    pub defaults: Vec<DefaultRecord>,
    pub next_talks: CampaignDay,
    pub rescue: Option<RescueProgramme>,
    pub offer: Option<RescueOffer>,
    pub next_rescue: CampaignDay,
    pub rescues: u32,
    pub fund: Option<WealthFund>,
    /// Net worth in cash and debt at each month's end, for the yearly balance.
    pub worth: Vec<i64>,
    /// Five-year borrowing rate by month.
    pub rate_history: Vec<i32>,
    pub rating_history: Vec<i32>,
    /// New borrowing in recent months, fading over a year.
    pub borrowed: i64,
    /// First day a matter turned down at home may be put forward again.
    pub rests: BTreeMap<String, CampaignDay>,
    #[serde(default)]
    pub money: CurrencyRecord,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CentralBank {
    pub mandate: BankMandate,
    pub rate: i32,
    /// The rate a government in control has ordered.
    pub ordered: i32,
    pub pressed_until: Option<CampaignDay>,
    pub next_change: CampaignDay,
}
/// Standing instructions to the debt office.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DebtOffice {
    /// Swap bonds that fall due for new ones, and borrow for bills before cash runs out.
    pub refinance: bool,
    pub term: BondTerm,
    /// Yearly buy-backs in basis points of GDP, from spare cash.
    pub paydown: i32,
    pub rule: BudgetRule,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BondPlan {
    pub amount: Money,
    pub term: BondTerm,
    pub foreign: bool,
    /// Owed in foreign money.
    #[serde(default)]
    pub foreign_money: bool,
    /// Basis points offered above the going rate.
    #[serde(default)]
    pub extra: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingSale {
    pub plan: BondPlan,
    pub sale_day: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DefaultRecord {
    pub day: CampaignDay,
    pub scope: DefaultScope,
    /// Weight of the memory: 100 for a refusal to pay, less for an agreed cut.
    pub weight: i32,
}
/// Another government's request for a loan from the player.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoanRequest {
    pub id: u64,
    pub from: CountryId,
    pub amount: Money,
    pub rate: i32,
    pub expires: CampaignDay,
}

impl FinanceState {
    pub(in crate::strategy) fn opening(content: &Content) -> Self {
        let nations = content.strategy.iter().flat_map(|rules| &rules.nations);
        let start = content.start_day().unwrap_or(CampaignDay::new(0));
        let mut nations: BTreeMap<CountryId, PublicFinance> = nations
            .map(|n| {
                (
                    n.country.clone(),
                    PublicFinance::opening(content, &n.country, start),
                )
            })
            .collect();
        let currency_unions = opening_unions(nations.keys());
        for u in &currency_unions {
            for id in &u.members {
                let bank = &mut nations.get_mut(id).expect("member").bank;
                bank.rate = NEUTRAL_RATE;
                // One bank for all of them, out of reach of any one government.
                bank.mandate = BankMandate::Independent;
            }
        }
        Self {
            world_rate: 260,
            climate: CreditClimate::Normal,
            climate_until: CampaignDay::new(start.units() + 420),
            panic: 5,
            next_bond: FIRST_BOND,
            nations,
            currency_unions,
            money_talks: vec![],
            trade_drift: 0,
            world_prices: ORDINARY_INFLATION,
            requests: vec![],
            world_history: vec![],
        }
    }
}
impl PublicFinance {
    fn opening(content: &Content, id: &CountryId, start: CampaignDay) -> Self {
        let d = credit_opening(id);
        Self {
            rating: 10,
            outlook: 0,
            outlook_since: start,
            bank: CentralBank {
                mandate: d.mandate,
                rate: (NEUTRAL_RATE + (d.inflation - ORDINARY_INFLATION) / 3)
                    .clamp(0, MAX_BANK_RATE),
                ordered: NEUTRAL_RATE,
                pressed_until: None,
                next_change: start,
            },
            inflation: d.inflation,
            expected_inflation: d.inflation,
            printed: 0,
            next_printing: start,
            currency: 10_000,
            currency_mark: 10_000,
            office: DebtOffice {
                refinance: true,
                term: BondTerm::Medium,
                paydown: 0,
                rule: BudgetRule::Free,
            },
            sale: None,
            missed_since: None,
            defaults: vec![],
            next_talks: start,
            rescue: None,
            offer: None,
            next_rescue: start,
            rescues: 0,
            fund: WealthFund::opening(content, id, start),
            worth: vec![],
            rate_history: vec![],
            rating_history: vec![],
            borrowed: 0,
            rests: BTreeMap::new(),
            money: CurrencyRecord::opening(content, id, d.inflation),
        }
    }
}

impl World {
    pub fn finance_state(&self) -> Option<&FinanceState> {
        Some(&self.strategy.as_ref()?.finance)
    }
    pub fn public_finance(&self, id: &CountryId) -> Option<&PublicFinance> {
        self.finance_state()?.nations.get(id)
    }
    fn fin(&self) -> &FinanceState {
        &self.st().finance
    }
    fn fin_mut(&mut self) -> &mut FinanceState {
        &mut self.st_mut().finance
    }
    pub(in crate::strategy) fn purse(&self, id: &CountryId) -> &PublicFinance {
        &self.fin().nations[id]
    }
    fn purse_mut(&mut self, id: &CountryId) -> &mut PublicFinance {
        self.fin_mut().nations.get_mut(id).expect("public finance")
    }
    /// Give every country its own opening debt instead of the shared calibration.
    pub(crate) fn open_public_finance(&mut self, content: &Content) {
        if self.strategy.is_none() {
            return;
        }
        let ids: Vec<CountryId> = self.fin().nations.keys().cloned().collect();
        for id in ids {
            let mut next = self.fin().next_bond;
            let bonds = opening_bonds(content, &id, self.day, &mut next);
            self.fin_mut().next_bond = next;
            let c = &mut **self.countries.get_mut(&id).expect("country");
            c.debt = Money(bonds.iter().map(|b| b.outstanding.0).sum());
            if let Some(f) = &mut c.financing {
                f.instruments = bonds;
                if let Some(i) = &mut f.interest_accrual {
                    i.bonds = Some(BondInterest::default());
                }
            }
            let grade = credit_grade_of(self.credit_score(content, &id));
            self.purse_mut(&id).rating = grade;
        }
    }
    pub(in crate::strategy) fn finance_daily(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            self.step_bond_sale(content, id);
            self.step_missed(content, id);
            self.step_fund(content, id);
            self.step_rescue(content, id);
        }
        let day = self.day;
        self.fin_mut().requests.retain(|r| r.expires > day);
    }
    pub(in crate::strategy) fn finance_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.step_world_credit(content);
        self.open_older_currencies(content);
        self.measure_world_trade(content);
        self.step_shared_banks(content);
        self.step_currency_unions(content);
        self.step_money_talks(content);
        self.weigh_unions(content);
        if self.day.units() % 360 < 31 {
            self.check_debt_rules(content);
        }
        // Whoever follows another currency moves after it.
        let mut ids = ids.to_vec();
        ids.sort_by_key(|id| self.tie_depth(id));
        for id in &ids {
            self.step_prices(content, id);
            self.step_bank(id);
            self.step_currency(content, id);
            self.pay_subsidies(content, id);
            self.step_paydown(content, id);
            self.fund_month(content, id);
            self.collect_loan_interest(content, id);
            self.step_credit(content, id);
        }
        for id in &ids {
            self.step_exit(content, id);
        }
        self.refresh_finance(content, &ids);
    }
    fn refresh_finance(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let wanted = self.finance_effects(content, id);
            let n = self.nation_mut(id);
            n.modifiers
                .retain(|m| m.until.is_some() || !OWN.contains(&m.source.as_str()));
            for (source, kind, amount) in wanted {
                n.set_modifier(source, kind, amount);
            }
        }
    }
    /// What public finance adds to or takes from ordinary government.
    fn finance_effects(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> Vec<(&'static str, EffectKind, i32)> {
        let p = self.purse(id);
        let mut out = vec![
            (
                RISING_PRICES,
                EffectKind::PublicMood,
                -((p.inflation - 350).max(0) / 250).min(14),
            ),
            (
                BANK_STANCE,
                EffectKind::Income,
                (-(p.bank.rate - NEUTRAL_RATE - (p.expected_inflation - ORDINARY_INFLATION) / 2)
                    / 40)
                    .clamp(-8, 6),
            ),
        ];
        out.extend(self.money_effects(id));
        if let Some(r) = &p.rescue {
            out.push((RESCUE_SOURCE, EffectKind::Income, r.cuts));
            out.push((RESCUE_SOURCE, EffectKind::PublicMood, -(r.cuts / 11)));
        }
        if p.office.rule == BudgetRule::Brake {
            out.push((BRAKE_SOURCE, EffectKind::PublicMood, -1));
        }
        if let Some(f) = p
            .fund
            .as_ref()
            .filter(|f| f.purpose == FundPurpose::HomeDevelopment)
        {
            out.push((
                HOME_FUND,
                EffectKind::Income,
                (f.value * 100 / self.gdp(content, id) / 2).clamp(0, 8) as i32,
            ));
        }
        out
    }
    pub(in crate::strategy) fn finance_validate(&self, content: &Content) -> Result<(), String> {
        let state = self.st();
        let s = &state.finance;
        let day = self.day;
        let fail = |what: &str| Err(format!("Invalid public finance: {what}"));
        if s.nations.len() != state.nations.len()
            || s.nations.keys().any(|c| !state.nations.contains_key(c))
            || !(0..=2000).contains(&s.world_rate)
            || !(0..=100).contains(&s.panic)
            || s.next_bond < FIRST_BOND
            || s.world_history.len() > HISTORY
        {
            return fail("world credit");
        }
        if s.requests.iter().any(|r| {
            r.id >= state.next_id
                || r.from == self.player
                || !state.nations.contains_key(&r.from)
                || r.amount.0 <= 0
                || !(0..=2500).contains(&r.rate)
                || r.expires <= day
        }) {
            return fail("loan requests");
        }
        if s.currency_unions.iter().enumerate().any(|(i, u)| {
            u.members.len() < 2
                || [&u.code, &u.name, &u.bank].iter().any(|t| t.is_empty())
                || s.currency_unions[..i]
                    .iter()
                    .any(|o| o.code == u.code || o.members.iter().any(|m| u.members.contains(m)))
                || u.tie.as_ref().is_some_and(|t| t.parity <= 0)
                || u.members.windows(2).any(|w| w[0] >= w[1])
                || u.members.iter().any(|m| !state.nations.contains_key(m))
        }) {
            return fail("shared currency");
        }
        if !self.money_talks_valid() {
            return fail("talks on a shared currency");
        }
        for (id, p) in &s.nations {
            let size = self.gdp(content, id);
            if !(0..CREDIT_GRADES.len() as i32).contains(&p.rating)
                || !(-1..=1).contains(&p.outlook)
                || p.outlook_since > day
                || !(LOWEST_INFLATION..=MAX_INFLATION).contains(&p.inflation)
                || !(LOWEST_INFLATION..=MAX_INFLATION).contains(&p.expected_inflation)
                || !(0..=MAX_BANK_RATE).contains(&p.bank.rate)
                || !(0..=MAX_BANK_RATE).contains(&p.bank.ordered)
                || !(1000..=20_000).contains(&p.currency)
                || !(1000..=20_000).contains(&p.currency_mark)
                || !(0..=size).contains(&p.printed)
                || p.borrowed < 0
                || !(0..=300).contains(&p.office.paydown)
                || p.missed_since.is_some_and(|d| d > day)
                || p.defaults
                    .iter()
                    .any(|d| d.day > day || !(1..=100).contains(&d.weight))
                || p.worth.len() > 13
                || p.rate_history.len() > HISTORY
                || p.rating_history.len() > HISTORY
            {
                return fail(&format!("record of {}", id.0));
            }
            let member = s.currency_unions.iter().any(|u| u.members.contains(id));
            if !p.money.valid(day, size, member)
                || p.money
                    .swap
                    .as_ref()
                    .is_some_and(|l| l.from == *id || !state.nations.contains_key(&l.from))
            {
                return fail(&format!("currency of {}", id.0));
            }
            if p.sale.as_ref().is_some_and(|x| {
                x.sale_day <= day
                    || x.plan.amount.0 <= 0
                    || x.plan.amount.0 > size / 10
                    || !(0..=MAX_EXTRA).contains(&x.plan.extra)
                    || x.plan.foreign_money && !x.plan.foreign
            }) {
                return fail(&format!("bond sale of {}", id.0));
            }
            if p.rescue.as_ref().is_some_and(|r| !r.valid(day))
                || p.offer.as_ref().is_some_and(|o| {
                    o.expires <= day || o.amount.0 <= 0 || !(0..=200).contains(&o.cuts)
                })
                || p.rescue.is_some() && p.offer.is_some()
            {
                return fail(&format!("rescue of {}", id.0));
            }
            if p.fund.as_ref().is_some_and(|f| {
                !f.valid(day)
                    || f.stakes
                        .keys()
                        .any(|c| c == id || !state.nations.contains_key(c))
            }) {
                return fail(&format!("wealth fund of {}", id.0));
            }
            self.bonds_validate(id)?;
        }
        Ok(())
    }
}
