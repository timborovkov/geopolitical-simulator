use crate::developer::CommandOrigin;
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Preserved governing-starter rules used by Content::bundled. New clients
/// select Content::recommended_bundled; each campaign retains its explicit rules.
pub const RULES_VERSION: u32 = 28;
pub const MAX_DAY: u32 = 36_525;
/// Money is in millions of constant-2000 USD-equivalent game credits.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct Money(pub i64);
/// A resident count shared by country definitions, live cohorts and public reports.
/// Counts remain unsigned scalar JSON; numerical conversion is explicit at boundaries.
///
/// ```compile_fail
/// use sim_core::{CountryDefinition, Money};
/// fn wrong_unit(country: &mut CountryDefinition) {
///     country.population = Money(1000);
/// }
/// ```
///
/// ```compile_fail
/// use sim_core::CountryDefinition;
/// fn implicit_scalar(country: &CountryDefinition) {
///     let residents: u64 = country.population;
/// }
/// ```
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct Population(pub u64);
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Account {
    Treasury,
    Households,
    Firms,
    External,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Accounts {
    pub treasury: Money,
    pub households: Money,
    pub firms: Money,
    pub external: Money,
}
impl Accounts {
    pub fn checked_total(&self) -> Option<i64> {
        self.treasury
            .0
            .checked_add(self.households.0)?
            .checked_add(self.firms.0)?
            .checked_add(self.external.0)
    }
    pub fn total(&self) -> i64 {
        self.treasury.0 + self.households.0 + self.firms.0 + self.external.0
    }
    pub fn balance(&self, account: Account) -> i64 {
        match account {
            Account::Treasury => self.treasury.0,
            Account::Households => self.households.0,
            Account::Firms => self.firms.0,
            Account::External => self.external.0,
        }
    }
    fn balance_mut(&mut self, account: Account) -> &mut i64 {
        match account {
            Account::Treasury => &mut self.treasury.0,
            Account::Households => &mut self.households.0,
            Account::Firms => &mut self.firms.0,
            Account::External => &mut self.external.0,
        }
    }
    pub(crate) fn transfer(&mut self, from: Account, to: Account, requested: i64) -> i64 {
        let paid = requested.max(0).min(self.balance(from));
        *self.balance_mut(from) -= paid;
        *self.balance_mut(to) += paid;
        paid
    }
}
/// The recorded stamp is an absolute campaign day; numeric snapshots are preserved.
/// ```compile_fail
/// use sim_core::{LedgerEntry, DaySpan};
/// fn cannot_assign_elapsed_or_untyped_time(record: &mut LedgerEntry) { record.day = 30_u32; }
/// ```
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LedgerEntry {
    pub day: crate::CampaignDay,
    pub country: CountryId,
    pub from: Account,
    pub to: Account,
    pub amount: Money,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyInstance {
    pub id: CommitmentId,
    pub policy: PolicyId,
    pub value: i32,
    pub start_day: crate::CampaignDay,
    pub due_day: crate::CampaignDay,
    pub cost: Money,
    pub stage: PolicyStage,
    pub consent_day: crate::CampaignDay,
    pub reserved: Money,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyReport {
    pub revenue: Money,
    pub spending: Money,
    pub interest: Money,
    pub unpaid: Money,
    pub wages: Money,
    pub consumption: Money,
    pub energy_coverage: i32,
    pub food_coverage: i32,
    pub service_delivery: i32,
    pub output: Money,
    pub shock: i32,
    pub energy_produced: Energy,
    pub energy_imported: Energy,
    pub energy_used: Energy,
    pub food_produced: Food,
    pub food_imported: Food,
    pub food_consumed: Food,
    pub food_lost: Food,
}
/// The recorded stamp is an absolute campaign day; numeric snapshots are preserved.
/// ```compile_fail
/// use sim_core::{Observation, DaySpan};
/// fn cannot_assign_elapsed_or_untyped_time(record: &mut Observation) { record.day = 30_u32; }
/// ```
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Observation {
    pub day: crate::CampaignDay,
    pub treasury: Money,
    pub debt: Money,
    pub approval: i32,
    pub needs: i32,
    pub output: Money,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Country {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_payroll: Option<crate::PrivatePayrollState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_investment: Option<crate::PrivateInvestmentState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_costs: Option<crate::BusinessCostBook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business: Option<crate::BusinessSector>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub industrial_trade: Option<crate::IndustrialTradeState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub industry: Option<crate::IndustryInvestmentState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executive_identity: Option<ExecutiveIdentityState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legislation: Option<LegislationState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reserves: Option<NationalReserves>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_management: Option<CashManagement>,
    pub id: CountryId,
    pub population: Population,
    pub accounts: Accounts,
    pub households: Vec<Household>,
    pub committed_cash: Money,
    pub council_support: i32,
    pub confidence_crises: u32,
    pub next_leadership_review: Option<crate::CampaignDay>,
    pub budget: BudgetPeriod,
    pub budget_reviews: Vec<BudgetReview>,
    pub opening_money: Money,
    pub debt: Money,
    pub arrears: Money,
    pub arrears_households: Money,
    pub arrears_external: Money,
    pub arrears_firms: Money,
    pub tax: i32,
    pub services: i32,
    pub welfare: i32,
    pub energy_capacity: i32,
    pub opening_energy_capacity: i32,
    pub opening_food_capacity: i32,
    pub food_capacity: i32,
    pub administration: i32,
    pub approval: i32,
    pub elite_support: i32,
    pub legislative_support: i32,
    pub ruling_party: PartyId,
    pub coalition: Vec<PartyId>,
    pub executive: String,
    pub seats: BTreeMap<PartyId, u16>,
    pub next_election: Option<crate::CampaignDay>,
    pub government_number: crate::GovernmentId,
    pub projects: Vec<PolicyInstance>,
    pub energy_stock: Energy,
    pub food_stock: Food,
    pub report: DailyReport,
    pub history: Vec<Observation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statistical_archive: Option<crate::StatisticalArchive>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markets: Option<Markets>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub financing: Option<Financing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constitution: Option<Constitution>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitments: Option<Vec<CommitmentRecord>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cabinet: Option<Cabinet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub electoral_authority: Option<ElectoralAuthority>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subnational: Option<SubnationalState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub territorial: Option<TerritorialState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undertakings: Option<Undertakings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fiscal_plans: Option<FiscalPlans>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_tax_report: Option<IncomeTaxReport>,
    /// What the economy pays and costs the government a day; `None` in campaigns without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_day: Option<crate::PublicDay>,
}
impl Country {
    /// Resolve one of this country's live population groups by stable identity.
    pub fn household(&self, id: &HouseholdGroupId) -> Option<&Household> {
        self.households.iter().find(|group| &group.id == id)
    }
    /// Resolve this country's complete programme record, including completed work.
    pub fn commitment(&self, id: &CommitmentId) -> Option<&CommitmentRecord> {
        self.commitments
            .as_ref()?
            .iter()
            .find(|record| &record.id == id)
    }
    /// Resolve a pending project owned by this country. Completed projects remain in history.
    pub fn project(&self, id: &CommitmentId) -> Option<&PolicyInstance> {
        self.projects.iter().find(|project| &project.id == id)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Action {
    Strategy {
        action: StrategyAction,
    },
    Diplomacy {
        action: TreatyAction,
    },
    OrderIndustrialTrade {
        good: GoodId,
        direction: IndustrialTradeDirection,
        quantity: ProductionQuantity,
    },
    /// Industrial contracts have a separate identity from civilian reserve orders.
    /// ```compile_fail
    /// use sim_core::{Action, ReserveOrderId};
    /// let action = Action::CancelIndustrialTrade { request: ReserveOrderId(1) };
    /// ```
    CancelIndustrialTrade {
        request: IndustrialTradeId,
    },
    ProposeLaw {
        law: LawId,
    },
    /// A statutory bill is not a commodity-reserve order.
    /// ```compile_fail
    /// use sim_core::{Action, ReserveOrderId};
    /// let action = Action::WithdrawLaw { request: ReserveOrderId(1) };
    /// ```
    WithdrawLaw {
        request: LawBillId,
    },
    /// A purchased stock quantity cannot be supplied as elapsed time.
    /// ```compile_fail
    /// use sim_core::{Action, DaySpan, GoodKind};
    /// fn cannot_buy_a_wait_duration() {
    ///     let action = Action::ProcureReserve { good: GoodKind::Energy, days: DaySpan::new(1) };
    /// }
    /// ```
    ProcureReserve {
        good: GoodKind,
        days: NeedDays,
    },
    CancelReserve {
        request: ReserveOrderId,
    },
    /// A requested retention period is elapsed time, separate from a target date.
    /// ```compile_fail
    /// use sim_core::{Action, Money};
    /// fn cannot_retain_until_a_raw_date(day: u32) {
    ///     let action = Action::HoldCash { target: Money(50), days: day };
    /// }
    /// ```
    HoldCash {
        target: Money,
        days: DaySpan,
    },
    ReleaseCash {
        request: CashHoldId,
    },
    ProposeBudget {
        year: u32,
        targets: FiscalTargets,
    },
    WithdrawBudget {
        request: BudgetBillId,
    },
    DeclareUndertaking {
        template: String,
        project: Option<CommitmentId>,
    },
    WithdrawUndertaking {
        request: UndertakingId,
    },
    ReformTerritory {
        target: TerritorialForm,
        contested: bool,
    },
    WithdrawTerritorialReform {
        request: TerritorialOrderId,
    },
    RequisitionRegionalFunds {
        region: RegionId,
        amount: Money,
    },
    RegionalOrder {
        region: RegionId,
        kind: RegionalOrderKind,
    },
    CancelRegionalOrder {
        order: RegionalOrderId,
    },
    RequestElection,
    WithdrawElectionRequest {
        request: ElectionRequestId,
    },
    Appoint {
        office: OfficeId,
        person: PersonId,
    },
    DismissMinister {
        office: OfficeId,
    },
    CancelAppointment {
        request: AppointmentId,
    },
    AmendCommitment {
        request: CommitmentId,
        value: i32,
    },
    CancelCommitment {
        request: CommitmentId,
    },
    Enact {
        policy: PolicyId,
        value: i32,
    },
    Borrow {
        amount: Money,
    },
    Reconstitute {
        target: Regime,
        contested: bool,
    },
    CancelConstitution {
        request: TransitionId,
    },
    EmergencyBorrow {
        amount: Money,
    },
    CancelBorrow {
        request: LoanId,
    },
    Repay {
        amount: Money,
    },
    Developer {
        target: CountryId,
        edit: DeveloperEdit,
    },
}
/// The recorded stamp is an absolute campaign day; numeric snapshots are preserved.
/// ```compile_fail
/// use sim_core::{Command, DaySpan};
/// fn cannot_assign_elapsed_or_untyped_time(record: &mut Command) { record.day = DaySpan::new(30); }
/// ```
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Command {
    pub id: CommandId,
    pub day: crate::CampaignDay,
    pub issuer: CountryId,
    pub action: Action,
}
/// The recorded stamp is an absolute campaign day; numeric snapshots are preserved.
/// ```compile_fail
/// use sim_core::{Event, DaySpan};
/// fn cannot_assign_elapsed_or_untyped_time(record: &mut Event) { record.day = DaySpan::new(30); }
/// ```
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<EventContext>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<EventId>,
    pub day: crate::CampaignDay,
    pub country: CountryId,
    pub important: bool,
    pub text: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JournalEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub governing_context: Option<crate::GoverningContext>,
    pub command: Command,
    pub ai: bool,
    #[serde(default, skip_serializing_if = "crate::developer::is_false")]
    pub developer: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_bill: Option<BudgetBillId>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Scenario {
    Sandbox,
    FiscalSupplyCrisis,
}
impl Scenario {
    pub fn id(self) -> &'static str {
        match self {
            Self::Sandbox => "sandbox",
            Self::FiscalSupplyCrisis => "crisis",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct World {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<crate::Shared<crate::StrategyState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diplomacy: Option<crate::DiplomacyState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub production: Option<crate::Shared<crate::NationalProduction>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demographics: Option<crate::Shared<crate::DemographyState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_sequences: Option<BTreeMap<CountryId, u64>>,
    #[serde(skip)]
    pub(crate) event_error: Option<String>,
    pub rules: u32,
    pub content_hash: u64,
    pub seed: u64,
    pub scenario: Scenario,
    /// The authoritative absolute clock is distinct from elapsed requests.
    /// ```compile_fail
    /// use sim_core::{DaySpan, World};
    /// fn cannot_assign_elapsed_time(world: &mut World) { world.day = DaySpan::new(30); }
    /// ```
    /// ```compile_fail
    /// use sim_core::World;
    /// fn cannot_assign_a_raw_count(world: &mut World) { world.day = 30; }
    /// ```
    pub day: CampaignDay,
    pub player: CountryId,
    pub countries: BTreeMap<CountryId, crate::Shared<Country>>,
    pub next_command: CommandId,
    pub next_project: u64,
    pub journal: Vec<JournalEntry>,
    pub events: Vec<Event>,
    pub ledger: Vec<LedgerEntry>,
    pub milestone_reported: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyPreview {
    pub cost: Money,
    /// Elapsed time until operation, not an absolute due date.
    /// ```compile_fail
    /// use sim_core::PolicyPreview;
    /// fn cannot_assign_a_duration_to_a_date(preview: &PolicyPreview) {
    ///     let due_day: u32 = preview.delay;
    /// }
    /// ```
    pub delay: DaySpan,
    pub annual_budget_change: Money,
    pub route: String,
    pub explanation: String,
    pub consent_delay: DaySpan,
    pub upfront_payment: Money,
    pub household_impacts: Vec<HouseholdImpact>,
}
impl World {
    pub fn new(content: &Content, player: CountryId, seed: u64) -> Result<Self, String> {
        Self::new_scenario(content, player, seed, Scenario::Sandbox)
    }
    pub fn new_scenario(
        content: &Content,
        player: CountryId,
        seed: u64,
        scenario: Scenario,
    ) -> Result<Self, String> {
        content.validate()?;
        if content.country(&player).is_none() {
            return Err("Unknown player country".into());
        }
        let start_day = content.start_day()?;
        let countries = content
            .countries
            .iter()
            .map(|definition| {
                let mut overlay = definition.clone();
                if scenario == Scenario::FiscalSupplyCrisis && definition.id == player {
                    overlay.tax = crate::Percent::new(10);
                    overlay.services = crate::Percent::new(18);
                    overlay.welfare = crate::Percent::new(12);
                    overlay.energy = crate::Percent::new(40);
                    overlay.food = crate::Percent::new(40);
                    overlay.capacity = crate::Percent::new(60);
                    overlay.approval = crate::Percent::new(20);
                }
                let d = &overlay;
                let accounts = Accounts {
                    treasury: Money(d.gdp.units() / 20),
                    households: Money(d.gdp.units() / 3),
                    firms: Money(d.gdp.units() / 2),
                    external: Money(d.gdp.units() * 3),
                };
                let opening_money = Money(accounts.total());
                let seats: BTreeMap<_, _> =
                    d.parties.iter().map(|p| (p.id.clone(), p.seats)).collect();
                let support = d.coalition.iter().map(|p| i32::from(seats[p])).sum();
                (
                    d.id.clone(),
                    Country {
                        private_payroll: None,
                        private_investment: content
                            .private_investment
                            .as_ref()
                            .map(|_| PrivateInvestmentState::opening(start_day)),
                        business_costs: content.business_costs.as_ref().map(|_| BusinessCostBook {
                            day_opening: BusinessProfitTotals {
                                payroll_obligations: content
                                    .private_payroll
                                    .as_ref()
                                    .map(|_| Money(0)),
                                private_capital: content
                                    .private_investment
                                    .as_ref()
                                    .map(|_| PrivateCapitalTotals::default()),
                                ..BusinessProfitTotals::default()
                            },
                            ..BusinessCostBook::default()
                        }),
                        business: content
                            .businesses
                            .as_ref()
                            .map(|_| BusinessSector::opening(&d.id, accounts.firms)),
                        industrial_trade: content
                            .industrial_trade
                            .as_ref()
                            .map(|_| IndustrialTradeState::default()),
                        industry: content
                            .industry
                            .as_ref()
                            .map(IndustryInvestmentState::opening),
                        executive_identity: None,
                        legislation: content
                            .legislation
                            .as_ref()
                            .map(|_| LegislationState::default()),
                        id: d.id.clone(),
                        population: d.population,
                        households: crate::households::initial_households(d, accounts.households),
                        committed_cash: Money(0),
                        council_support: 65,
                        confidence_crises: 0,
                        next_leadership_review: (d
                            .government
                            .leadership_review_days
                            .map(|days| (start_day).units() + days.units()))
                        .map(crate::CampaignDay::new),
                        budget: BudgetPeriod {
                            industrial_exports: content.industrial_trade.as_ref().map(|_| Money(0)),
                            start_day,
                            end_day: crate::budget::next_fiscal_end(start_day),
                            opening_cash: accounts.treasury,
                            opening_day_settled: content.fiscal_plans.as_ref().map(|_| false),
                            forecast: BudgetForecast {
                                industry_upkeep: None,
                                interest_accrual: None,
                                daily_revenue: crate::income_taxes::flat_withholding(
                                    Money(d.gdp.units() / 365 * 70 / 100),
                                    d.tax.units() as i32,
                                    d.capacity.units() as i32,
                                ),
                                daily_spending: Money(
                                    crate::budget::daily_policy_spending(
                                        Money(d.gdp.units() / 365),
                                        d.services.units() as i32,
                                    )
                                    .0 + crate::budget::daily_policy_spending(
                                        Money(d.gdp.units() / 365),
                                        d.welfare.units() as i32,
                                    )
                                    .0,
                                ),
                                daily_interest: crate::interest::minimum_daily_interest(Money(
                                    d.gdp.units() / 3,
                                )),
                            },
                            revenue: Money(0),
                            payments: Money(0),
                            capital: Money(0),
                            borrowing: Money(0),
                            principal_repaid: Money(0),
                        },
                        budget_reviews: Vec::new(),
                        accounts,
                        opening_money,
                        debt: Money(d.gdp.units() / 3),
                        arrears: Money(0),
                        arrears_households: Money(0),
                        arrears_external: Money(0),
                        arrears_firms: Money(0),
                        tax: d.tax.units() as i32,
                        services: d.services.units() as i32,
                        welfare: d.welfare.units() as i32,
                        energy_capacity: d.energy.units() as i32,
                        opening_energy_capacity: d.energy.units() as i32,
                        opening_food_capacity: d.food.units() as i32,
                        food_capacity: d.food.units() as i32,
                        administration: d.capacity.units() as i32,
                        approval: d.approval.units() as i32,
                        elite_support: 65,
                        legislative_support: support,
                        ruling_party: d.ruling_party.clone(),
                        coalition: d.coalition.clone(),
                        executive: d.executive.clone(),
                        seats,
                        next_election: if content.strategy.is_some() {
                            crate::strategy::opening_election(d, start_day)
                        } else {
                            d.regime
                                .competitive()
                                .then_some(crate::CampaignDay::new((start_day).units() + 730))
                        },
                        government_number: crate::GovernmentId(1),
                        projects: Vec::new(),
                        commitments: content.commitments.as_ref().map(|_| Vec::new()),
                        income_tax_report: None,
                        public_day: None,
                        fiscal_plans: content
                            .fiscal_plans
                            .as_ref()
                            .map(|_| FiscalPlans::new(start_day)),
                        cabinet: content
                            .cabinet
                            .as_ref()
                            .map(|rules| Cabinet::new(rules, &d.id, start_day)),
                        undertakings: content
                            .undertakings
                            .as_ref()
                            .map(|_| Undertakings::new(start_day)),
                        territorial: content
                            .territorial
                            .as_ref()
                            .map(|_| TerritorialState::new(start_day)),
                        subnational: content.subnational.as_ref().map(|rules| {
                            SubnationalState::new(rules.charter(&d.id).expect("charter"), start_day)
                        }),
                        electoral_authority: content.elections.as_ref().map(|rules| {
                            ElectoralAuthority::new(rules, d.regime.clone(), start_day)
                        }),
                        reserves: content.reserves.as_ref().map(|_| NationalReserves::new()),
                        energy_stock: Energy::ZERO,
                        food_stock: Food::ZERO,
                        report: DailyReport::default(),
                        history: Vec::new(),
                        statistical_archive: (content.rules >= 25)
                            .then(crate::StatisticalArchive::default),
                        markets: content.markets.as_ref().map(Markets::new),
                        constitution: content
                            .constitutions
                            .as_ref()
                            .map(|_| Constitution::new(d.regime.clone(), start_day)),
                        cash_management: content
                            .cash_management
                            .as_ref()
                            .map(|_| CashManagement::default()),
                        financing: content
                            .finance
                            .as_ref()
                            .map(|rules| Financing::with_rules(d, start_day, rules)),
                    },
                )
            })
            .map(|(id, country): (CountryId, Country)| (id, country.into()))
            .collect();
        let mut world = Self {
            strategy: crate::StrategyState::opening(content).map(crate::Shared::new),
            diplomacy: content
                .diplomacy
                .as_ref()
                .map(|_| crate::DiplomacyState::default()),
            production: None,
            demographics: None,
            rules: content.rules,
            content_hash: content.hash(),
            seed,
            scenario,
            day: start_day,
            player: player.clone(),
            countries,
            event_sequences: (content.rules >= 22).then(|| {
                content
                    .countries
                    .iter()
                    .map(|d| (d.id.clone(), 1))
                    .collect()
            }),
            event_error: None,
            next_command: CommandId(1),
            next_project: 1,
            journal: Vec::new(),
            events: Vec::new(),
            ledger: Vec::new(),
            milestone_reported: false,
        };
        world.open_public_finance(content);
        world.seed_demographics(content)?;
        world.seed_population(content)?;
        world.open_economy();
        world.seed_private_payroll(content)?;
        world.seed_production(content)?;
        world.seed_executive_identities(content)?;
        world.open_routes(content);
        for (id, country) in &mut world.countries {
            country.budget.forecast =
                country.forecast_for_content(content.country(id).expect("definition"), content);
        }
        world.event(&player, true, "Welcome. Review supply gaps, fiscal balance and governing support. Five-year objective: needs ≥90%, approval ≥50%, no arrears, debt ≤100% of opening GDP. Values are authored game approximations.");
        if scenario == Scenario::FiscalSupplyCrisis {
            world.event(&player,true,"Authored fiscal/supply crisis: selected government starts with 40% domestic supplies, 10% tax, 18% services and 12% welfare. These are scenario overrides, not historical observations. Stabilize finances, rebuild supply and maintain authority.");
        }
        world.open_old_wars(content);
        world.open_old_risings();
        world.live_with_old_wars();
        Ok(world)
    }
    pub fn player_country(&self) -> &Country {
        &self.countries[&self.player]
    }
    pub fn hash(&self) -> u64 {
        crate::stable_hash(&serde_json::to_vec(self).expect("world serialization"))
    }
    pub fn command(&self, issuer: CountryId, action: Action) -> Command {
        Command {
            id: self.next_command,
            day: self.day,
            issuer,
            action,
        }
    }
    pub fn execute(&mut self, content: &Content, command: Command) -> Result<(), String> {
        content.pinned(|| self.apply(content, command, CommandOrigin::Player))
    }
    pub fn issue(&mut self, content: &Content, action: Action) -> Result<(), String> {
        let command = self.command(self.player.clone(), action);
        content.pinned(|| self.apply(content, command, CommandOrigin::Player))
    }
    pub(crate) fn event(&mut self, country: &CountryId, important: bool, text: impl Into<String>) {
        self.event_with_context(country, important, text, EventContext::General);
    }
    pub(crate) fn event_with_context(
        &mut self,
        country: &CountryId,
        important: bool,
        text: impl Into<String>,
        context: EventContext,
    ) {
        let id = match self.allocate_event_reference(country) {
            Ok(id) => id,
            Err(reason) => {
                self.event_error.get_or_insert(reason);
                return;
            }
        };
        let text = text.into();
        let text = if self.strategy.is_some() {
            crate::strategy::with_articles(&text)
        } else {
            text
        };
        self.events.push(Event {
            context: (self.rules >= 23).then_some(context),
            id,
            day: self.day,
            country: country.clone(),
            important,
            text,
        });
        if self.events.len() > self.event_limit() {
            let oldest = self.oldest_event_to_drop();
            self.events.remove(oldest);
        }
    }
    /// Events kept for the chronicle. A strategic campaign has some 170 governments whose
    /// news would push out the player's own within weeks.
    pub(crate) fn event_limit(&self) -> usize {
        if self.strategy.is_some() { 1000 } else { 400 }
    }
    /// The player's own news stays longest and may fill four fifths of the space.
    fn oldest_event_to_drop(&self) -> usize {
        if self.strategy.is_none() {
            return 0;
        }
        let own = |e: &Event| e.country == self.player;
        let full = self.events.iter().filter(|e| own(e)).count() > self.event_limit() * 4 / 5;
        (self.events.iter())
            .position(|e| own(e) == full)
            .unwrap_or(0)
    }
    pub(crate) fn pay(
        &mut self,
        country: &CountryId,
        from: Account,
        to: Account,
        amount: i64,
        reason: &str,
    ) -> i64 {
        self.transfer(country, from, to, amount, reason, None)
    }
    pub(crate) fn transfer(
        &mut self,
        country: &CountryId,
        from: Account,
        to: Account,
        amount: i64,
        reason: &str,
        weights: Option<&[i64]>,
    ) -> i64 {
        let c = &mut **self.countries.get_mut(country).expect("known country");
        if self.rules >= 29
            && to == Account::Households
            && !weights.map_or_else(
                || c.households.iter().any(|h| h.population.0 > 0),
                |weights| weights.iter().any(|w| *w > 0),
            )
        {
            return 0;
        }
        let requested = if from == Account::Treasury {
            amount.max(0).min(c.available_cash().0)
        } else {
            amount
        };
        let paid = c.accounts.transfer(from, to, requested);
        c.record_business_transfer(from, to, paid);
        if from == Account::Households && paid > 0 {
            let split = apportion(
                paid,
                &c.households.iter().map(|h| h.cash.0).collect::<Vec<_>>(),
            );
            for (h, amount) in c.households.iter_mut().zip(split) {
                h.cash.0 -= amount;
            }
        }
        if to == Account::Households && paid > 0 {
            let default_weights: Vec<_> =
                c.households.iter().map(|h| h.population.0 as i64).collect();
            let split = apportion(paid, weights.unwrap_or(&default_weights));
            for (h, amount) in c.households.iter_mut().zip(split) {
                h.cash.0 += amount;
                h.income.0 += amount;
            }
        }
        if paid > 0 {
            self.ledger.push(LedgerEntry {
                day: self.day,
                country: country.clone(),
                from,
                to,
                amount: Money(paid),
                reason: reason.into(),
            });
        }
        paid
    }
    /// Resolve a command reference in the host journal. Player-facing knowledge
    /// remains subject to the normal projection boundary.
    pub fn journal_entry(&self, command: &CommandId) -> Option<&JournalEntry> {
        let index = usize::try_from(command.0.checked_sub(1)?).ok()?;
        self.journal
            .get(index)
            .filter(|entry| entry.command.id == *command)
    }
    /// Validate snapshot invariants before accepting a loaded campaign.
    pub fn validate(&self, content: &Content) -> Result<(), String> {
        content.pinned(|| self.validate_pinned(content))
    }
    fn validate_pinned(&self, content: &Content) -> Result<(), String> {
        content.validate()?;
        if self.rules != content.rules || self.content_hash != content.hash() {
            return Err("Rules or content pack mismatch".into());
        }
        self.validate_strategy(content)?;
        self.validate_treaties(content)?;
        self.validate_business_costs(content)?;
        self.validate_private_investment(content)?;
        self.validate_private_payroll(content)?;
        let start_day = content.start_day()?;
        if self.day.units() < (start_day).units()
            || self.day.units() > MAX_DAY
            || !self.countries.contains_key(&self.player)
            || self.countries.len() != content.countries.len()
            || self.next_command.0 != self.journal.len() as u64 + 1
        {
            return Err("Invalid world clock, player, roster or command sequence".into());
        }
        self.validate_industrial_trade(content)?;
        self.validate_demographics(content)?;
        self.validate_industry(content)?;
        self.validate_production(content)?;
        self.validate_event_references(content)?;
        let mut previous_day = start_day;
        for (index, entry) in self.journal.iter().enumerate() {
            self.validate_governing_context(content, entry)?;
            let command = &entry.command;
            let valid_action = match &command.action {
                Action::Strategy { .. } => content.strategy.is_some(),
                Action::Diplomacy { action } => {
                    self.valid_treaty_command_shape(content, &command.issuer, action)
                }
                Action::OrderIndustrialTrade { good, quantity, .. } => {
                    content
                        .industrial_trade
                        .as_ref()
                        .is_some_and(|d| d.goods.contains_key(good))
                        && quantity.0 > 0
                }
                Action::CancelIndustrialTrade { request } => {
                    content.industrial_trade.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self.journal.get(request.0 as usize - 1).is_some_and(|e| {
                            e.command.issuer == command.issuer
                                && matches!(e.command.action, Action::OrderIndustrialTrade { .. })
                        })
                }
                Action::ProposeLaw { law } => content
                    .legislation
                    .as_ref()
                    .and_then(|rules| rules.law(law))
                    .is_some_and(|law| law.eligible_countries.contains(&command.issuer)),
                Action::WithdrawLaw { request } => {
                    content.legislation.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self
                            .journal_entry(&CommandId(request.0))
                            .is_some_and(|entry| {
                                entry.command.issuer == command.issuer
                                    && matches!(entry.command.action, Action::ProposeLaw { .. })
                            })
                }
                Action::ProcureReserve { days, .. } => content
                    .reserves
                    .as_ref()
                    .is_some_and(|r| (1..=r.capacity_days.units()).contains(&days.units())),
                Action::CancelReserve { request } => {
                    content.reserves.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self.journal.get(request.0 as usize - 1).is_some_and(|e| {
                            e.command.issuer == command.issuer
                                && matches!(e.command.action, Action::ProcureReserve { .. })
                        })
                }
                Action::HoldCash { target, days } => {
                    content.cash_management.as_ref().is_some_and(|r| {
                        target.0 > 0 && (1..=r.max_days.units()).contains(&days.units())
                    })
                }
                Action::ReleaseCash { request } => {
                    content.cash_management.is_some() && request.0 > 0 && request.0 < command.id.0
                }
                Action::ProposeBudget { year, targets } => {
                    content.fiscal_plans.is_some()
                        && (2000..=2099).contains(year)
                        && targets.valid(content)
                }
                Action::WithdrawBudget { request } => {
                    content.fiscal_plans.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self.journal.get(request.0 as usize - 1).is_some_and(|e| {
                            e.command.issuer == command.issuer
                                && matches!(e.command.action, Action::ProposeBudget { .. })
                        })
                }
                Action::DeclareUndertaking { template, .. } => content
                    .undertakings
                    .as_ref()
                    .is_some_and(|r| r.template(template).is_some()),
                Action::WithdrawUndertaking { request } => {
                    content.undertakings.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self.journal.get(request.0 as usize - 1).is_some_and(|e| {
                            e.command.issuer == command.issuer
                                && matches!(e.command.action, Action::DeclareUndertaking { .. })
                        })
                }
                Action::ReformTerritory { .. } => content.territorial.is_some(),
                Action::RequisitionRegionalFunds { region, amount } => {
                    content.territorial.is_some()
                        && amount.0 > 0
                        && content
                            .subnational
                            .as_ref()
                            .and_then(|r| r.charter(&command.issuer))
                            .is_some_and(|c| c.regions.iter().any(|r| r.id == *region))
                }
                Action::WithdrawTerritorialReform { request } => {
                    content.territorial.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self.journal.get(request.0 as usize - 1).is_some_and(|e| {
                            e.command.issuer == command.issuer
                                && matches!(e.command.action, Action::ReformTerritory { .. })
                        })
                }
                Action::RegionalOrder { region, .. } => content
                    .subnational
                    .as_ref()
                    .is_some_and(|rules| rules.mandate(&command.issuer, region).is_some()),
                Action::CancelRegionalOrder { order } => {
                    content.subnational.is_some()
                        && order.0 > 0
                        && order.0 < command.id.0
                        && self.journal.get(order.0 as usize - 1).is_some_and(|entry| {
                            entry.command.issuer == command.issuer
                                && matches!(entry.command.action, Action::RegionalOrder { .. })
                        })
                }
                Action::RequestElection => content.elections.is_some(),
                Action::WithdrawElectionRequest { request } => {
                    content.elections.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self.journal.get(request.0 as usize - 1).is_some_and(|e| {
                            e.command.issuer == command.issuer
                                && matches!(e.command.action, Action::RequestElection)
                        })
                }
                Action::Appoint { office, person } => {
                    content.cabinet.as_ref().is_some_and(|rules| {
                        rules
                            .office(office)
                            .is_some_and(|o| o.country == command.issuer)
                            && rules.candidate(person).is_some_and(|p| p.office == *office)
                    })
                }
                Action::DismissMinister { office } => {
                    content.cabinet.as_ref().is_some_and(|rules| {
                        rules
                            .office(office)
                            .is_some_and(|o| o.country == command.issuer)
                    })
                }
                Action::CancelAppointment { request } => {
                    content.cabinet.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self
                            .journal
                            .get(request.0 as usize - 1)
                            .is_some_and(|entry| {
                                entry.command.issuer == command.issuer
                                    && matches!(entry.command.action, Action::Appoint { .. })
                            })
                }
                Action::Enact { policy, value } => content
                    .policy(policy)
                    .is_some_and(|definition| (definition.min..=definition.max).contains(value)),
                Action::AmendCommitment { request, .. } | Action::CancelCommitment { request } => {
                    content.commitments.is_some()
                        && self
                            .countries
                            .get(&command.issuer)
                            .and_then(|c| c.commitments.as_ref())
                            .is_some_and(|records| {
                                records
                                    .iter()
                                    .any(|r| r.id == *request && r.proposal_command < command.id)
                            })
                }
                Action::Borrow { amount } | Action::Repay { amount } => {
                    (1..=1_000_000_000_000).contains(&amount.0)
                }
                Action::Reconstitute { target, contested } => {
                    content.constitutions.as_ref().is_some_and(|rules| {
                        rules.template(target).is_some() && rules.route(*contested).is_ok()
                    })
                }
                Action::CancelConstitution { request } => {
                    content.constitutions.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self
                            .journal
                            .get(request.0 as usize - 1)
                            .is_some_and(|entry| {
                                entry.command.issuer == command.issuer
                                    && matches!(entry.command.action, Action::Reconstitute { .. })
                            })
                }
                Action::EmergencyBorrow { amount } => {
                    content
                        .finance
                        .as_ref()
                        .and_then(|f| f.emergency.as_ref())
                        .is_some()
                        && (1..=1_000_000_000_000).contains(&amount.0)
                }
                Action::CancelBorrow { request } => {
                    content.finance.is_some()
                        && request.0 > 0
                        && request.0 < command.id.0
                        && self
                            .journal
                            .get(request.0 as usize - 1)
                            .is_some_and(|origin| {
                                origin.command.issuer == command.issuer
                                    && matches!(origin.command.action, Action::Borrow { .. })
                            })
                }
                Action::Developer { target, edit } => {
                    self.countries.contains_key(target) && edit.validate().is_ok()
                }
            };
            if command.id.0 != index as u64 + 1
                || command.day < previous_day
                || command.day > self.day
                || !self.countries.contains_key(&command.issuer)
                || (entry.ai == (&command.issuer == self.player_at(command.id))
                    // A fallen player government does not choose its successor's constitution.
                    && !(entry.ai
                        && self.strategy.is_some()
                        && matches!(
                            command.action,
                            Action::Reconstitute { .. } | Action::CancelConstitution { .. }
                        )))
                || (entry.ai && entry.developer)
                || entry.developer != matches!(command.action, Action::Developer { .. })
                || (entry.budget_bill.is_some()
                    && (content.fiscal_plans.is_none()
                        || entry.developer
                        || !matches!(command.action, Action::Enact { .. })))
                || !valid_action
            {
                return Err(format!("Invalid command journal entry {}", index + 1));
            }
            if let (Some(technologies), Action::Enact { policy, .. }) =
                (&content.technologies, &command.action)
            {
                technologies.check_at(&command.issuer, policy, command.day)?;
            }
            previous_day = command.day;
        }
        let commitment_orders = self.commitment_orders();
        for (id, c) in &self.countries {
            match (&c.statistical_archive, self.rules >= 25) {
                (Some(archive), true) => archive.validate(start_day, &c.history)?,
                (None, false) => {}
                _ => return Err("Statistical archive differs from campaign rules".into()),
            }
            let d = content.country(id).ok_or("Unknown country in save")?;
            match (&c.markets, &content.markets) {
                (None, None) => {}
                (Some(_), Some(_)) if self.has_economy() => {}
                (Some(markets), Some(definition)) => markets.validate(
                    definition,
                    c,
                    self.day,
                    start_day,
                    content.demographics.as_ref().map(|_| d.population),
                )?,
                _ => return Err("Country markets differ from the campaign rules/content".into()),
            }
            match (&c.constitution, &content.constitutions) {
                (None, None) => {}
                (Some(state), Some(_)) => state.validate(self, content, id)?,
                _ => return Err("Constitution state differs from campaign rules/content".into()),
            }
            match (&c.financing, &content.finance) {
                (None, None) => {}
                (Some(financing), Some(_)) => financing.validate(self, content, id)?,
                _ => return Err("Country financing differs from campaign rules/content".into()),
            }
            self.validate_executive_identity(content, id)?;
            self.validate_legislation(content, id)?;
            self.validate_reserves(content, id)?;
            self.validate_cash_management(content, id)?;
            self.validate_income_taxes(content, id)?;
            self.validate_fiscal_plans(content, id)?;
            self.validate_commitments(content, id, &commitment_orders)?;
            self.validate_undertakings(content, id)?;
            self.validate_cabinet(content, id)?;
            self.validate_electoral_authority(content, id)?;
            self.validate_territorial(content, id)?;
            self.validate_subnational(content, id)?;
            if id != &c.id
                || !self.has_economy() && c.accounts.checked_total() != Some(c.opening_money.0)
                || c.opening_money.0
                    != d.gdp.units() / 20
                        + d.gdp.units() / 3
                        + d.gdp.units() / 2
                        + d.gdp.units() * 3
                || [
                    c.accounts.treasury.0,
                    c.accounts.households.0,
                    c.accounts.firms.0,
                    c.accounts.external.0,
                    c.debt.0,
                    c.arrears.0,
                    c.arrears_households.0,
                    c.arrears_external.0,
                    c.arrears_firms.0,
                ]
                .iter()
                .any(|v| !(0..=1_000_000_000_000).contains(v))
                || c.arrears.0 != c.arrears_households.0 + c.arrears_external.0 + c.arrears_firms.0
                || !(10..=45).contains(&c.tax)
                || !(4..=18).contains(&c.services)
                || !(0..=12).contains(&c.welfare)
                || !(0..=100).contains(&c.approval)
                || !(0..=100).contains(&c.elite_support)
                || !(0..=100).contains(&c.legislative_support)
                || !(1..=100).contains(&c.administration)
                || c.opening_energy_capacity
                    != if self.scenario == Scenario::FiscalSupplyCrisis
                        && id == self.opening_player()
                    {
                        40
                    } else {
                        d.energy.units() as i32
                    }
                || c.opening_food_capacity
                    != if self.scenario == Scenario::FiscalSupplyCrisis
                        && id == self.opening_player()
                    {
                        40
                    } else {
                        d.food.units() as i32
                    }
                || !(1..=content
                    .demographics
                    .as_ref()
                    .map_or(200, |d| d.maximum_capacity.units() as i32))
                    .contains(&c.energy_capacity)
                || !(1..=content
                    .demographics
                    .as_ref()
                    .map_or(200, |d| d.maximum_capacity.units() as i32))
                    .contains(&c.food_capacity)
                || content.demographics.is_none() && c.population != d.population
                || !(0..=1_000_000_000).contains(&c.energy_stock.units())
                || !(0..=1_000_000_000).contains(&c.food_stock.units())
                || [
                    c.report.energy_produced,
                    c.report.energy_imported,
                    c.report.energy_used,
                ]
                .iter()
                .any(|v| v.units() > 1_000_000_000)
                || [
                    c.report.food_produced,
                    c.report.food_imported,
                    c.report.food_consumed,
                    c.report.food_lost,
                ]
                .iter()
                .any(|v| v.units() > 1_000_000_000)
                || c.projects.len() > content.policies.len()
                || c.history.len() > 120
                || c.seats.values().map(|v| u32::from(*v)).sum::<u32>() != 100
                || (c.seats.len() != d.parties.len() && content.strategy.is_none())
                || d.parties.iter().any(|p| !c.seats.contains_key(&p.id))
                || !c.seats.contains_key(&c.ruling_party)
                || !c.coalition.contains(&c.ruling_party)
                || c.coalition.iter().any(|id| !c.seats.contains_key(id))
                || c.coalition
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    != c.coalition.len()
                || c.next_election.is_some_and(|day| {
                    day <= self.day || day > crate::CampaignDay::new(MAX_DAY + 1460)
                })
            {
                return Err(format!(
                    "Invalid country balances, institutions or ranges: {}",
                    id.0
                ));
            }
            if c.households
                .iter()
                .any(|h| h.arrears.0 < 0 || h.arrears.0 > 1_000_000_000_000)
                || c.households
                    .iter()
                    .map(|h| i128::from(h.arrears.0))
                    .sum::<i128>()
                    != i128::from(c.arrears_households.0)
            {
                return Err("Household creditor claims do not reconcile".into());
            }
            c.validate_business(self, content)?;
            self.validate_country_consumption(content, id)?;
            if c.households.len() != d.households.len()
                || c.households
                    .iter()
                    .map(|h| u128::from(h.population.0))
                    .sum::<u128>()
                    != u128::from(c.population.0)
                || c.households.iter().any(|h| {
                    ![
                        h.cash.0,
                        h.income.0,
                        h.tax.0,
                        h.consumption.0,
                        h.basket_cost.0,
                    ]
                    .iter()
                    .all(|v| (0..=1_000_000_000_000).contains(v))
                        || h.tax.0 > h.income.0
                        || h.working_age.0 > h.population.0
                        || h.employed.0 > h.working_age.0
                        || !(0..=100).contains(&h.food_coverage)
                        || !(0..=100).contains(&h.approval)
                })
                || c.households
                    .iter()
                    .map(|h| i128::from(h.cash.0))
                    .sum::<i128>()
                    != i128::from(c.accounts.households.0)
                || c.households
                    .iter()
                    .zip(&d.households)
                    .any(|(h, d)| h.id != d.id)
                || !(0..=100).contains(&c.council_support)
                || c.committed_cash.0 < 0
                || c.committed_cash.0 > c.accounts.treasury.0
                || c.projects
                    .iter()
                    .map(|p| i128::from(p.reserved.0))
                    .sum::<i128>()
                    + i128::from(
                        c.constitution
                            .as_ref()
                            .map_or(Money(0), Constitution::reserved_cash)
                            .0,
                    )
                    + i128::from(
                        c.territorial
                            .as_ref()
                            .map_or(Money(0), TerritorialState::reserved_cash)
                            .0,
                    )
                    + i128::from(
                        c.fiscal_plans
                            .as_ref()
                            .map_or(Money(0), FiscalPlans::reserved_cash)
                            .0,
                    )
                    + i128::from(
                        c.reserves
                            .as_ref()
                            .map_or(Money(0), NationalReserves::reserved_cash)
                            .0,
                    )
                    + i128::from(
                        c.legislation
                            .as_ref()
                            .map_or(Money(0), LegislationState::reserved_cash)
                            .0,
                    )
                    + i128::from(
                        c.industrial_trade
                            .as_ref()
                            .map_or(Money(0), IndustrialTradeState::reserved_cash)
                            .0,
                    )
                    != i128::from(c.committed_cash.0)
                || c.budget.start_day < start_day
                || c.budget.start_day > self.day
                || c.budget.end_day <= self.day
                || c.budget.end_day > crate::CampaignDay::new(MAX_DAY + 366)
                || c.budget.opening_day_settled
                    != content
                        .fiscal_plans
                        .as_ref()
                        .map(|_| c.budget.start_day != start_day)
                || (content.rules >= 17) != c.budget.forecast.interest_accrual.is_some()
                || (content.rules >= 32) != c.budget.forecast.industry_upkeep.is_some()
                || (content.rules >= 34) != c.budget.industrial_exports.is_some()
                || !c.budget.valid_ranges()
                || c.budget.expected_cash() != c.accounts.treasury.0
                || c.budget_reviews.iter().any(|r| {
                    r.period.start_day < start_day
                        || r.period.opening_day_settled
                            != content
                                .fiscal_plans
                                .as_ref()
                                .map(|_| r.period.start_day != start_day)
                        || (content.rules >= 17) != r.period.forecast.interest_accrual.is_some()
                        || (content.rules >= 32) != r.period.forecast.industry_upkeep.is_some()
                        || (content.rules >= 34) != r.period.industrial_exports.is_some()
                        || !r.period.valid_ranges()
                        || r.period.expected_cash() != r.closing_cash.0
                })
                || c.budget_reviews.len() > 10
                || c.next_leadership_review.is_some_and(|day| day <= self.day)
            {
                return Err(format!(
                    "Invalid household, commitment or budget reconciliation: {}",
                    id.0
                ));
            }
            if c.history.iter().any(|o| {
                o.day < start_day
                    || o.day > self.day
                    || !(0..=100).contains(&o.approval)
                    || !(0..=100).contains(&o.needs)
                    || [o.treasury.0, o.debt.0, o.output.0]
                        .iter()
                        .any(|v| !(0..=1_000_000_000_000).contains(v))
            }) || c.history.windows(2).any(|pair| pair[0].day >= pair[1].day)
            {
                return Err("Invalid statistical history dates or ranges".into());
            }
            let mut pending = std::collections::BTreeSet::new();
            for project in &c.projects {
                let p = content
                    .policy(&project.policy)
                    .ok_or("Missing pending policy definition")?;
                let waiting_for_material = project.stage == PolicyStage::Implementing
                    && content.production.as_ref().is_some_and(|definition| {
                        definition
                            .construction_required(id, &project.policy)
                            .ok()
                            .flatten()
                            .is_some_and(|required| {
                                self.construction_available(content, id)
                                    .is_some_and(|available| available.0 < required.0)
                            })
                    });
                if !pending.insert(&project.policy)
                    || project.id.0 >= self.next_project
                    || project.reserved.0 < 0
                    || (project.stage == PolicyStage::AwaitingConsent
                        && project.consent_day <= self.day)
                    || (project.stage == PolicyStage::Implementing && project.reserved.0 != 0)
                    || project.due_day <= self.day && !waiting_for_material
                    || project.due_day > crate::CampaignDay::new(MAX_DAY + 1000)
                    || !(p.min..=p.max).contains(&project.value)
                {
                    return Err("Invalid pending policy".into());
                }
            }
        }
        Ok(())
    }
}
/// Gregorian calendar from the fixed bookmark, including century leap-year rules.
/// A duration has no calendar date:
/// ```compile_fail
/// use sim_core::{date, DaySpan};
/// date(DaySpan::new(30));
/// ```
pub fn date(day: crate::CampaignDay) -> String {
    let day = day.units();
    let mut year = 2000;
    let mut remainder = day;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if leap { 366 } else { 365 };
        if remainder < length {
            let months = [
                31,
                if leap { 29 } else { 28 },
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ];
            for (month, days) in months.iter().enumerate() {
                if remainder < *days {
                    return format!("{year:04}-{:02}-{:02}", month + 1, remainder + 1);
                }
                remainder -= days;
            }
        }
        remainder -= length;
        year += 1;
    }
}

/// Strict Gregorian date input for the supported bookmark/campaign range.
/// Parsing retains the absolute-date unit:
/// ```compile_fail
/// use sim_core::parse_date;
/// let raw_day: u32 = parse_date("2000-02-29").unwrap();
/// ```
pub fn parse_date(input: &str) -> Result<crate::CampaignDay, String> {
    input.parse::<CivilDate>()?.campaign_day()
}
