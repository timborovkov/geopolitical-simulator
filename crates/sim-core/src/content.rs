//! Versioned, validated content, separate from authoritative formulas.
use crate::{
    AnnualGdp, BasisPoints, CurrencyId, DaySpan, HouseholdGroupId, PartyId, Percent, PolicyId,
    Population,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize, Eq)]
#[serde(transparent)]
pub struct CountryId(pub String);
impl CountryId {
    /// The three letters of an ordinary code as one number in the same order. Codes are
    /// compared millions of times a day of the campaign.
    #[inline]
    fn letters(&self) -> Option<u32> {
        match *self.0.as_bytes() {
            [a, b, c] => Some(u32::from_be_bytes([0, a, b, c])),
            _ => None,
        }
    }
}
/// The same answers as comparing the text.
impl PartialEq for CountryId {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        match (self.letters(), other.letters()) {
            (Some(a), Some(b)) => a == b,
            (None, None) => self.0 == other.0,
            _ => false,
        }
    }
}
impl Ord for CountryId {
    #[inline]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.letters(), other.letters()) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => self.0.cmp(&other.0),
        }
    }
}
impl PartialOrd for CountryId {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Regime {
    Parliamentary,
    Presidential,
    SemiPresidential,
    SingleParty,
    AbsoluteMonarchy,
    Theocracy,
    Personalist,
    Military,
}
impl Regime {
    /// Player-facing wording; persisted identifiers and diagnostic Debug stay stable.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Parliamentary => "Parliamentary government",
            Self::Presidential => "Presidential government",
            Self::SemiPresidential => "Semi-presidential government",
            Self::SingleParty => "Single-party state",
            Self::AbsoluteMonarchy => "Absolute monarchy",
            Self::Theocracy => "Theocracy",
            Self::Personalist => "Personalist rule",
            Self::Military => "Military government",
        }
    }
    pub fn competitive(&self) -> bool {
        matches!(
            self,
            Self::Parliamentary | Self::Presidential | Self::SemiPresidential
        )
    }
    pub fn route(&self) -> &'static str {
        match self {
            Self::Parliamentary | Self::Presidential | Self::SemiPresidential => {
                "Legislative vote (50 support required)"
            }
            Self::SingleParty => "Party leadership decision (40 elite backing required)",
            Self::AbsoluteMonarchy => "Royal decree (40 elite backing required)",
            Self::Theocracy => "Religious council approval (40 elite backing required)",
            Self::Personalist => "Executive decree (40 elite backing required)",
            Self::Military => "Military council decision (40 elite backing required)",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PartyDefinition {
    pub id: PartyId,
    pub name: String,
    pub leader: String,
    pub ideology: String,
    pub seats: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountryDefinition {
    pub id: CountryId,
    pub name: String,
    pub capital: String,
    pub regime: Regime,
    pub executive: String,
    pub office: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub governing_office: Option<crate::OfficeId>,
    pub currency: CurrencyId,
    pub population: Population,
    /// Annual output is a calibration, separate from a cash balance.
    /// ```compile_fail
    /// use sim_core::{CountryDefinition, Money};
    /// fn cannot_set_output_as_cash(country: &mut CountryDefinition) {
    ///     country.gdp = Money(1_000_000);
    /// }
    /// ```
    /// ```compile_fail
    /// use sim_core::CountryDefinition;
    /// fn cannot_set_output_as_an_untyped_count(country: &mut CountryDefinition) {
    ///     country.gdp = 1_000_000_i64;
    /// }
    /// ```
    pub gdp: AnnualGdp,
    /// An opening whole-percent rate, separate from hundredths of a percent.
    /// ```compile_fail
    /// use sim_core::{BasisPoints, CountryDefinition};
    /// fn cannot_set_opening_tax_in_basis_points(country: &mut CountryDefinition) {
    ///     country.tax = BasisPoints::new(2800);
    /// }
    /// ```
    pub tax: Percent,
    pub services: Percent,
    pub welfare: Percent,
    pub energy: Percent,
    pub food: Percent,
    /// Opening administrative capacity is a rate, not an elapsed period.
    /// ```compile_fail
    /// use sim_core::{CountryDefinition, DaySpan};
    /// fn cannot_set_capacity_as_a_duration(country: &mut CountryDefinition) {
    ///     country.capacity = DaySpan::new(92);
    /// }
    /// ```
    pub capacity: Percent,
    pub approval: Percent,
    pub longitude: i32,
    pub latitude: i32,
    pub ruling_party: PartyId,
    pub coalition: Vec<PartyId>,
    pub parties: Vec<PartyDefinition>,
    pub households: Vec<crate::HouseholdDefinition>,
    pub government: crate::GovernmentDefinition,
    pub quality: String,
    pub identity_source: String,
    pub economic_source: String,
}
impl CountryDefinition {
    /// Resolve an attributed cohort within this country's population definitions.
    pub fn household(&self, id: &HouseholdGroupId) -> Option<&crate::HouseholdDefinition> {
        self.households.iter().find(|group| &group.id == id)
    }
    /// Resolve a stable party reference within this country's public roster.
    pub fn party(&self, id: &PartyId) -> Option<&PartyDefinition> {
        self.parties.iter().find(|party| &party.id == id)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyDefinition {
    pub id: PolicyId,
    pub name: String,
    pub min: i32,
    pub max: i32,
    pub days: DaySpan,
    /// An authored GDP fraction, distinct from a cash amount.
    /// ```compile_fail
    /// use sim_core::{Money, PolicyDefinition};
    /// fn cannot_assign_cash(policy: &mut PolicyDefinition, cash: Money) {
    ///     policy.cost_bps = cash.0;
    /// }
    /// ```
    pub cost_bps: BasisPoints,
    pub description: String,
    pub groups: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Source {
    pub id: String,
    pub quality: String,
    pub description: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoricalFact {
    pub country: CountryId,
    pub field: String,
    pub observation_period: String,
    pub original_value: String,
    pub original_units: String,
    pub applied_value: i64,
    pub source: String,
    pub source_version: String,
    pub quality: String,
    pub transformation: String,
}
thread_local! {
    /// Address and hash of each pack borrowed by a running [`Content::pinned`].
    static PINNED: std::cell::RefCell<Vec<(usize, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
    static PLACES: [std::cell::Cell<u16>; 4096] = const { [const { std::cell::Cell::new(0) }; 4096] };
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Content {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diplomacy: Option<crate::DiplomacyDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_payroll: Option<crate::PrivatePayrollDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_investment: Option<crate::PrivateInvestmentDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_finance: Option<crate::BusinessFinanceDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_costs: Option<crate::BusinessCostDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consumption: Option<crate::ConsumptionDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub businesses: Option<crate::BusinessDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub industrial_trade: Option<crate::IndustrialTradeDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub industry: Option<crate::IndustryInvestmentDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub production: Option<crate::ProductionDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social_memberships: Option<crate::SocialMembershipDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demographics: Option<crate::DemographicDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_management: Option<crate::CashManagementDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reserves: Option<crate::ReserveDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legislation: Option<crate::LegislationDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub governing_institutions: Option<crate::GoverningInstitutionsDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executive_identities: Option<crate::ExecutiveIdentityDefinition>,
    pub schema: u32,
    #[serde(
        default = "crate::markets::legacy_rules",
        skip_serializing_if = "crate::markets::is_legacy_rules"
    )]
    pub rules: u32,
    pub id: String,
    pub name: String,
    pub start: String,
    pub description: String,
    pub sources: Vec<Source>,
    #[serde(default)]
    pub facts: Vec<HistoricalFact>,
    pub countries: Vec<CountryDefinition>,
    pub policies: Vec<PolicyDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identities: Option<crate::IdentityCatalogue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technologies: Option<crate::TechnologyRules>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sovereignty: Option<crate::SovereigntyCatalogue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party_preferences: Option<crate::PartyPreferenceDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markets: Option<crate::MarketDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finance: Option<crate::FinanceDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constitutions: Option<crate::ConstitutionDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitments: Option<crate::CommitmentDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cabinet: Option<crate::CabinetDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elections: Option<crate::ElectionDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subnational: Option<crate::SubnationalDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub territorial: Option<crate::TerritorialDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undertakings: Option<crate::UndertakingDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fiscal_plans: Option<crate::FiscalPlanDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_taxes: Option<crate::IncomeTaxDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<crate::StrategyDefinition>,
}
/// A pack that can no longer be edited, so its hash is computed only once.
/// Cloning shares the pack.
#[derive(Clone, Debug)]
pub struct SharedContent {
    pack: std::sync::Arc<Content>,
    hash: u64,
}
impl SharedContent {
    /// Run work with the hash already known; see [`Content::pinned`].
    pub fn pinned<R>(&self, work: impl FnOnce() -> R) -> R {
        self.pack.pinned_as(self.hash, work)
    }
}
impl From<Content> for SharedContent {
    fn from(pack: Content) -> Self {
        let hash = pack.computed_hash();
        Self {
            pack: std::sync::Arc::new(pack),
            hash,
        }
    }
}
impl std::ops::Deref for SharedContent {
    type Target = Content;
    fn deref(&self) -> &Content {
        &self.pack
    }
}
impl Content {
    /// Preserved governing starter for existing callers and compatibility fixtures.
    pub fn bundled() -> Result<Self, String> {
        Self::governing_institutions_bundled()
    }
    /// Recommended new campaigns combine the tested government, population,
    /// production, consumption and business-finance systems. Old saves retain their pack.
    pub fn recommended_bundled() -> Result<Self, String> {
        Self::business_finance_bundled()
    }
    /// Preserved paid public equipment exercise.
    pub fn industry_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-industry-investment.json"
        ))
    }
    /// Bounded, cash-settled auxiliary input imports and surplus exports.
    pub fn industrial_trade_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-industrial-trade.json"
        ))
    }
    /// Authored household-owned aggregate enterprises and autonomous cash distributions.
    pub fn businesses_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-businesses.json"))
    }
    pub fn private_payroll_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-private-payroll.json"
        ))
    }
    pub fn private_investment_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-private-investment.json"
        ))
    }
    pub fn business_finance_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-business-finance.json"
        ))
    }
    pub fn business_costs_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-business-costs.json"
        ))
    }
    /// Food charges depend on actual delivery, with exact planned/realized receipts.
    pub fn consumption_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-delivered-consumption.json"
        ))
    }
    /// Paid retirement of public additions, preserving sunk costs and creditor claims.
    pub fn industry_lifecycle_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-industry-lifecycle.json"
        ))
    }
    /// Authored auxiliary infrastructure recipes, not historical national output.
    pub fn production_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-sector-production.json"
        ))
    }
    /// Authored joint memberships; these are not observed national prevalence.
    pub fn social_memberships_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-overlapping-memberships.json"
        ))
    }
    /// Authored aggregate transitions, not historical national vital statistics.
    pub fn demographic_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-demographic-balances.json"
        ))
    }
    pub fn governing_institutions_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-governing-institutions.json"
        ))
    }
    /// Live reference identities and generated executives; historical terms do not force campaign outcomes.
    pub fn executive_identities_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-executive-identities.json"
        ))
    }
    /// Authored statutory workflow; this does not claim historical legal accuracy.
    pub fn legislation_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-statutory-authority.json"
        ))
    }
    /// Preserved rules-24 starter before combined opening references and archived reviews.
    pub fn stable_elections_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-stable-elections.json"
        ))
    }
    /// Statistical retention with preserved recent reviews and older annual sample summaries.
    pub fn statistical_history_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-statistical-history.json"
        ))
    }
    /// Optional opening-only identity crosswalk; historical tenure coverage is incomplete.
    pub fn bookmark_identities_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-bookmark-identities.json"
        ))
    }
    /// Preserved rules-23 roster before party-ID election ordering.
    pub fn programme_events_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-project-events.json"
        ))
    }
    /// Preserved rules-22 roster before typed programme outcome links.
    pub fn event_reference_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-event-references.json"
        ))
    }
    /// Preserved rules-21 roster before stable event references.
    pub fn reserve_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-national-reserves.json"
        ))
    }
    /// Preserved rules-20 roster before national reserve contracts.
    pub fn party_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-party-preferences.json"
        ))
    }
    /// Preserved rules-18 roster before economic party preferences.
    pub fn technology_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-technology-eligibility.json"
        ))
    }
    /// Preserved rules-17 roster before programme technology prerequisites.
    pub fn interest_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-interest-accrual.json"
        ))
    }
    /// Preserved rules-16 roster before fractional interest accrual.
    pub fn cash_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-cash-management.json"
        ))
    }
    /// Preserved rules-15 roster before temporary national cash retention.
    pub fn debt_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-debt-maturities.json"
        ))
    }
    /// Preserved rules-14 roster before newly issued loans gained dated principal.
    pub fn national_fiscal_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-fiscal-ai.json"))
    }
    /// Preserved rules-13 roster before national-balance fiscal AI reviews.
    pub fn income_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-income-bands.json"))
    }
    /// Preserved rules-12 roster before progressive private-income withholding.
    pub fn fiscal_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-fiscal-plans.json"))
    }
    /// Preserved rules-11 roster before combined fiscal proposals/calendar execution.
    pub fn undertaking_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-undertakings.json"))
    }
    /// Preserved rules-10 roster before domestic delivery undertakings.
    pub fn territorial_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-territorial.json"))
    }
    /// Preserved rules-8 roster before authored territorial government.
    pub fn observed_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-observed.json"))
    }
    /// Preserved rules-8 roster before expanded population/GDP observations.
    pub fn electoral_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-elections.json"))
    }
    /// Preserved rules-7 pack for campaigns begun before independent electoral mandates.
    pub fn cabinet_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-cabinet.json"))
    }
    /// Preserved rules-6 pack for campaigns begun before ministerial appointments.
    pub fn commitment_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-commitments.json"))
    }
    /// Preserved rules-5 pack for campaigns begun before policy lifecycle controls.
    pub fn constitution_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/initial-2000-constitutions.json"
        ))
    }
    /// Preserved rules-4 pack for campaigns begun before constitutional changes.
    pub fn finance_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-finance.json"))
    }
    /// Preserved rules-3 pack for campaigns begun before financing authority.
    pub fn market_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000-markets.json"))
    }
    /// Original rules-2 data is retained verbatim for existing campaigns.
    pub fn classic_bundled() -> Result<Self, String> {
        Self::from_json(include_str!("../../../data/initial-2000.json"))
    }
    pub fn diplomacy_bundled() -> Result<Self, String> {
        Self::from_json(include_str!(
            "../../../data/synthetic-bilateral-agreements-test.json"
        ))
    }
    pub fn bundled_for_hash(hash: u64) -> Result<Self, String> {
        for factory in [
            Self::bundled as fn() -> Result<Self, String>,
            Self::diplomacy_bundled,
            Self::grand_strategy_bundled,
            Self::legislation_bundled,
            Self::executive_identities_bundled,
            Self::statistical_history_bundled,
            Self::bookmark_identities_bundled,
            Self::stable_elections_bundled,
            Self::programme_events_bundled,
            Self::event_reference_bundled,
            Self::reserve_bundled,
            Self::party_bundled,
            Self::technology_bundled,
            Self::interest_bundled,
            Self::cash_bundled,
            Self::debt_bundled,
            Self::national_fiscal_bundled,
            Self::income_bundled,
            Self::fiscal_bundled,
            Self::undertaking_bundled,
            Self::territorial_bundled,
            Self::observed_bundled,
            Self::electoral_bundled,
            Self::cabinet_bundled,
            Self::commitment_bundled,
            Self::constitution_bundled,
            Self::finance_bundled,
            Self::market_bundled,
            Self::classic_bundled,
            Self::demographic_bundled,
            Self::social_memberships_bundled,
            Self::production_bundled,
            Self::industry_bundled,
            Self::industry_lifecycle_bundled,
            Self::industrial_trade_bundled,
            Self::businesses_bundled,
            Self::consumption_bundled,
            Self::private_investment_bundled,
            Self::private_payroll_bundled,
            Self::business_finance_bundled,
            Self::business_costs_bundled,
        ] {
            let pack = factory()?;
            if pack.hash() == hash {
                return Ok(pack);
            }
        }
        if let Some(pack) = Self::earlier_roster(hash) {
            return Ok(pack);
        }
        Err(format!(
            "This campaign comes from another version of the game: the countries and figures it was played with are not part of this one. The file is unchanged and opens in the version that saved it, or with --content and its original pack ({hash:016x})."
        ))
    }
    pub fn from_json(json: &str) -> Result<Self, String> {
        let header: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("Content JSON: {e}"))?;
        if !matches!(header.get("schema").and_then(|v| v.as_u64()), Some(2..=42)) {
            return Err("Unsupported content schema: expected version 2 through 41".into());
        }
        let mut content: Self =
            serde_json::from_str(json).map_err(|e| format!("Content JSON: {e}"))?;
        content.assemble_bookmark()?;
        content.validate()?;
        Ok(content)
    }
    pub fn country(&self, id: &CountryId) -> Option<&CountryDefinition> {
        // Where each three-letter code was last found; a wrong hint only costs a search.
        let slot =
            id.0.bytes()
                .fold(0, |n, b| (n * 31 + usize::from(b)) % 4096);
        let hint = PLACES.with(|p| usize::from(p[slot].get()));
        if let Some(c) = self.countries.get(hint).filter(|c| &c.id == id) {
            return Some(c);
        }
        let found = self.countries.iter().position(|c| &c.id == id)?;
        PLACES.with(|p| p[slot].set(u16::try_from(found).unwrap_or(0)));
        self.countries.get(found)
    }
    pub fn policy(&self, id: &PolicyId) -> Option<&PolicyDefinition> {
        self.policies.iter().find(|p| &p.id == id)
    }
    pub fn hash(&self) -> u64 {
        let known = PINNED.with_borrow(|pins| {
            pins.iter()
                .rev()
                .find(|(address, _)| *address == std::ptr::from_ref(self).addr())
                .map(|(_, hash)| *hash)
        });
        known.unwrap_or_else(|| self.computed_hash())
    }
    fn computed_hash(&self) -> u64 {
        crate::stable_hash(&serde_json::to_vec(self).expect("content serialization"))
    }
    /// Run work that asks for this pack's hash many times, computing it once.
    ///
    /// The pack stays borrowed until `work` returns, so neither its fields nor
    /// its address can change while the remembered value is in use. Nothing is
    /// kept afterwards, and other threads are unaffected.
    pub fn pinned<R>(&self, work: impl FnOnce() -> R) -> R {
        self.pinned_as(self.hash(), work)
    }
    fn pinned_as<R>(&self, hash: u64, work: impl FnOnce() -> R) -> R {
        struct Unpin;
        impl Drop for Unpin {
            fn drop(&mut self) {
                PINNED.with_borrow_mut(|pins| pins.pop());
            }
        }
        PINNED.with_borrow_mut(|pins| pins.push((std::ptr::from_ref(self).addr(), hash)));
        let _unpin = Unpin;
        work()
    }
    /// The bookmark is an absolute date, independently of the elapsed campaign age.
    /// ```compile_fail
    /// use sim_core::{Content, DaySpan};
    /// fn wrong_bookmark_unit(content: &Content) {
    ///     let elapsed: DaySpan = content.start_day().unwrap();
    /// }
    /// ```
    pub fn start_day(&self) -> Result<crate::CampaignDay, String> {
        crate::parse_date(&self.start)
    }
    pub fn at_bookmark(&self, start: &str) -> Result<Self, String> {
        let mut content = self.clone();
        content.start = start.into();
        content.assemble_bookmark()?;
        content.validate()?;
        Ok(content)
    }
    fn assemble_bookmark(&mut self) -> Result<(), String> {
        self.start_day()?;
        self.review_day()?;
        if let Some(identities) = &self.identities {
            identities.validate(self)?;
            let date = self.start.parse()?;
            for country in &mut self.countries {
                identities.resolve(country, date)?;
            }
        }
        Ok(())
    }
    pub fn bookmark_offices(&self, country: &CountryId) -> Vec<crate::BookmarkOffice> {
        self.identities
            .as_ref()
            .map_or_else(Vec::new, |identities| {
                identities.offices_at(country, self.start.parse().expect("validated bookmark"))
            })
    }
    pub fn review_day(&self) -> Result<crate::CampaignDay, String> {
        self.start
            .parse::<crate::CivilDate>()?
            .anniversary(5)?
            .campaign_day()
            .map_err(|_| "Bookmark must permit a five-year review no later than 2100-01-01".into())
    }
    pub fn validate(&self) -> Result<(), String> {
        if !matches!(self.schema, 2..=42) || self.countries.is_empty() {
            return Err("Unsupported content schema, bookmark or empty roster".into());
        }
        self.start_day()?;
        self.review_day()?;
        match (self.rules, &self.markets, &self.finance, &self.constitutions) {
            (2, None, None, None) => {}
            (3, Some(markets), None, None) if self.schema == 3 => markets.validate(self)?,
            (4, Some(markets), Some(finance), None) if self.schema == 4 => {
                markets.validate(self)?; finance.validate(self)?;
            }
            (5..=42, Some(markets), Some(finance), Some(constitutions)) if self.schema == self.rules => {
                markets.validate(self)?; finance.validate(self)?; constitutions.validate(self)?;
            }
            _ => return Err("Supported rules/content definitions are 2 (fixed prices), 3 (markets), 4 (financing authority), 5 (constitutional transitions), 6 (commitment lifecycle), 7 (ministerial appointments), 8 (electoral authorities), 9 (subnational mandates), 10 (territorial reforms), 11 (delivery undertakings), 12 (fiscal plans), 13 (private-income bands), 14 (national fiscal AI), 15 (dated loan principal), 16 (temporary cash retention), 17 (carried daily interest), 18 (dated technology eligibility), 19 (bookmark sovereignty references), 20 (party policy preferences), 21 (national commodity reserves), 22 (stable event references), 23 (linked programme outcomes), 24 (stable political selection), 25 (archived review statistics), 26 (statutory authority), 27 (live executive identities), 28 (governing institutions), 29 (demographic balances), 30 (overlapping social memberships), 31 (auxiliary infrastructure production), 32 (paid industrial capacity), 33 (public industry retirement), 34 (paid auxiliary trade), 35 (household-owned aggregate enterprises), 36 (delivery-based household settlement), 37 (business production costs), 38 (earnings-protected payouts), 39 (private productive equipment), 40 (private payroll obligations), 41 (bilateral agreements), and 42 (grand strategy)".into()),
        }
        match (&self.strategy, self.rules) {
            (Some(definition), 42) => definition.validate(self)?,
            (None, 2..=41) => {}
            _ => return Err("Grand strategy requires its rules-42 definitions".into()),
        }
        match (&self.diplomacy, self.rules) {
            (Some(definition), 41) => definition.validate(self)?,
            (None, 2..=40 | 42) => {}
            _ => return Err("Bilateral agreements require their rules-41 definitions".into()),
        }
        match (&self.production, self.rules) {
            (Some(definition), 31..=42) => definition.validate(self)?,
            (None, 2..=30) => {}
            _ => return Err("Auxiliary production requires rules/content 31 or later".into()),
        }
        match (&self.industry, self.rules) {
            (Some(definition), 32..=42) => definition.validate(self)?,
            (None, 2..=31) => {}
            _ => return Err("Industrial investment requires rules/content 32 or later".into()),
        }
        match (&self.private_payroll, self.rules) {
            (Some(d), 40..=42) => d.validate(self)?,
            (None, 2..=39 | 42) => {}
            _ => return Err("Private payroll requires rules/content 40".into()),
        }
        match (&self.private_investment, self.rules) {
            (Some(d), 39..=42) => d.validate(self)?,
            (None, 2..=38 | 42) => {}
            _ => return Err("Private equipment requires rules/content 39 or 40".into()),
        }
        match (&self.business_finance, self.rules) {
            (Some(d), 38..=42) => d.validate(self)?,
            (None, 2..=37) => {}
            _ => return Err("Business finance requires rules/content 38 through 40".into()),
        }
        match (&self.business_costs, self.rules) {
            (Some(d), 37..=42) => d.validate(self)?,
            (None, 2..=36) => {}
            _ => return Err("Business valuation requires rules/content 37 through 40".into()),
        }
        match (&self.consumption, self.rules) {
            (Some(definition), 36..=42) => definition.validate(self)?,
            (None, 2..=35) => {}
            _ => return Err("Delivered consumption requires rules/content 36".into()),
        }
        match (&self.businesses, self.rules) {
            (Some(definition), 35..=42) => definition.validate(self)?,
            (None, 2..=34) => {}
            _ => return Err("Business ownership requires rules/content 35".into()),
        }
        match (&self.industrial_trade, self.rules) {
            (Some(definition), 34..=42) => definition.validate(self)?,
            (None, 2..=33) => {}
            _ => return Err("Industrial trade requires rules/content 34".into()),
        }
        match (&self.social_memberships, self.rules) {
            (Some(definition), 30..=42) => definition.validate(self)?,
            (None, 2..=29) => {}
            _ => return Err("Joint social memberships require rules/content 30".into()),
        }
        match (&self.demographics, self.rules) {
            (Some(definition), 29..=42) => definition.validate(self)?,
            (None, 2..=28) => {}
            _ => return Err("Population balances require rules/content 29".into()),
        }
        match (&self.governing_institutions, self.rules) {
            (Some(definition), 28..=42) => definition.validate(self)?,
            (None, 2..=27) => {}
            _ => return Err("Governing institution context requires rules/content 28".into()),
        }
        match (&self.executive_identities, self.rules) {
            (Some(definition), 27..=42) => definition.validate(self)?,
            (None, 2..=26) => {}
            _ => return Err("Live executive identities require rules/content 27".into()),
        }
        match (&self.legislation, self.rules) {
            (Some(rules), 26..=42) => rules.validate(self)?,
            (None, 2..=25) => {}
            _ => return Err("Statutory legislation requires rules/content 26".into()),
        }
        match (&self.reserves, self.rules) {
            (Some(rules), 21..=42) => rules.validate(self)?,
            (None, 2..=20) => {}
            _ => return Err("National reserves require rules/content 21".into()),
        }
        match (&self.party_preferences, self.rules) {
            (Some(rules), 20..=42) => rules.validate(self)?,
            (None, 2..=19) => {}
            _ => return Err("Party policy preferences require rules/content 20".into()),
        }
        match (&self.sovereignty, self.rules) {
            (Some(catalogue), 19..=42) => catalogue.validate(self)?,
            // Later rule sets may leave unrelated reference geography unknown.
            (None, 2..=18 | 20..=42) => {}
            _ => return Err("Bookmark sovereignty references require rules/content 19".into()),
        }
        match (&self.technologies, self.rules) {
            (Some(rules), 18..=42) => rules.validate(self)?,
            (None, 2..=17) => {}
            _ => return Err("Dated technology eligibility requires rules/content 18".into()),
        }
        match (&self.cash_management, self.rules) {
            (Some(rules), 16..=42) => rules.validate(self)?,
            (None, 2..=15) => {}
            _ => return Err("Temporary cash retention requires rules/content 16".into()),
        }
        match (&self.commitments, self.rules) {
            (Some(rules), 6..=42) => rules.validate(self)?,
            (None, 2..=5) => {}
            _ => return Err("Commitment lifecycle requires rules/content 6".into()),
        }
        match (&self.cabinet, self.rules) {
            (Some(rules), 7..=42) => rules.validate(self)?,
            (None, 2..=6) => {}
            _ => return Err("Ministerial appointments require rules/content 7".into()),
        }
        match (&self.elections, self.rules) {
            (Some(rules), 8..=42) => rules.validate(self)?,
            (None, 2..=7) => {}
            _ => return Err("Electoral authority workflow requires rules/content 8".into()),
        }
        match (&self.subnational, self.rules) {
            (Some(rules), 9..=42) => rules.validate(self)?,
            (None, 2..=8) => {}
            _ => return Err("Subnational mandates require rules/content 9".into()),
        }
        match (&self.territorial, self.rules) {
            (Some(rules), 10..=42) => rules.validate(self)?,
            (None, 2..=9) => {}
            _ => return Err("Territorial reform requires rules/content 10".into()),
        }
        match (&self.income_taxes, self.rules) {
            (Some(rules), 13..=42) => rules.validate(self)?,
            (None, 2..=12) => {}
            _ => return Err("Private-income bands require rules/content 13".into()),
        }
        match (&self.fiscal_plans, self.rules) {
            (Some(rules), 12..=42) => rules.validate(self)?,
            (None, 2..=11) => {}
            _ => return Err("Fiscal plans require rules/content 12".into()),
        }
        match (&self.undertakings, self.rules) {
            (Some(rules), 11..=42) => rules.validate(self)?,
            (None, 2..=10) => {}
            _ => return Err("Delivery undertakings require rules/content 11".into()),
        }
        if let Some(identities) = &self.identities {
            identities.validate(self)?;
            let date = self.start.parse()?;
            for country in &self.countries {
                let mut resolved = country.clone();
                identities.resolve(&mut resolved, date)?;
                if resolved.executive != country.executive
                    || resolved.office != country.office
                    || resolved.currency != country.currency
                {
                    return Err(
                        "Stale bookmark identity cache; assemble the content for its start date"
                            .into(),
                    );
                }
            }
        } else if self
            .countries
            .iter()
            .any(|country| country.governing_office.is_some())
        {
            return Err("Governing-office reference requires an identity catalogue".into());
        }
        let sources: BTreeSet<_> = self.sources.iter().map(|s| &s.id).collect();
        if sources.len() != self.sources.len()
            || self.sources.iter().any(|source| {
                source.id.is_empty() || source.quality.is_empty() || source.description.is_empty()
            })
        {
            return Err("Duplicate or incomplete source definition".into());
        }
        let mut ids = BTreeSet::new();
        let mut party_ids = BTreeSet::new();
        for c in &self.countries {
            if self.rules >= 22
                && (c.id.0.len() > 128
                    || c.id
                        .0
                        .chars()
                        .any(|ch| ch.is_whitespace() || ch.is_control()))
            {
                return Err("Event reference country IDs require at most 128 bytes and no whitespace or control characters".into());
            }
            if c.id.0.is_empty()
                || !ids.insert(&c.id)
                || c.name.is_empty()
                || c.population.0 < 1000
                || c.population.0 > 2_000_000_000
                || !(1_000..=100_000_000).contains(&c.gdp.units())
                || !(10..=45).contains(&c.tax.units())
                || !(4..=18).contains(&c.services.units())
                || !(0..=12).contains(&c.welfare.units())
                || !(1..=200).contains(&c.energy.units())
                || !(1..=200).contains(&c.food.units())
                || !(1..=100).contains(&c.capacity.units())
                || !(0..=100).contains(&c.approval.units())
                || !(-180..=180).contains(&c.longitude)
                || !(-90..=90).contains(&c.latitude)
                || c.executive.is_empty()
                || !sources.contains(&c.identity_source)
                || !sources.contains(&c.economic_source)
            {
                return Err(format!("Invalid country fields or provenance: {}", c.id.0));
            }
            let mut groups = BTreeSet::new();
            if c.households.len() != 4
                || c.households.iter().any(|h| {
                    !groups.insert(&h.id)
                        || !["workers", "public", "vulnerable", "owners"].contains(&h.id.as_str())
                        || h.name.is_empty()
                        || !(1..=100).contains(&h.population_share)
                        || !(0..=100).contains(&h.income_share)
                        || !(0..=100).contains(&h.savings_share)
                        || !(1..=100).contains(&h.working_age_share)
                })
                || c.households.iter().map(|h| h.population_share).sum::<i64>() != 100
                || c.households.iter().map(|h| h.income_share).sum::<i64>() != 100
                || c.households.iter().map(|h| h.savings_share).sum::<i64>() != 100
                || !(1..=100).contains(&c.government.threshold)
                || !(0..=100).contains(&c.government.council_threshold)
                || c.government.consent_days.units() > 60
                || c.government
                    .leadership_review_days
                    .is_some_and(|days| !(30..=1827).contains(&days.units()))
                || c.regime.competitive()
                    != (c.government.route == crate::DecisionRoute::Legislature)
            {
                return Err(format!(
                    "Invalid household partition or government rules: {}",
                    c.id.0
                ));
            }
            let parties: BTreeSet<_> = c.parties.iter().map(|p| &p.id).collect();
            if c.parties.is_empty()
                || c.parties.iter().map(|p| u32::from(p.seats)).sum::<u32>() != 100
                || !parties.contains(&c.ruling_party)
                || c.coalition.is_empty()
                || !c.coalition.contains(&c.ruling_party)
                || c.coalition.iter().collect::<BTreeSet<_>>().len() != c.coalition.len()
                || c.coalition.iter().any(|p| !parties.contains(p))
                || c.parties
                    .iter()
                    .any(|p| p.id.is_empty() || !party_ids.insert(&p.id))
            {
                return Err(format!("Invalid parties, coalition or seats: {}", c.id.0));
            }
        }
        let mut fact_keys = BTreeSet::new();
        let bookmark_year = self.start.parse::<crate::CivilDate>()?.year();
        for fact in &self.facts {
            let c = self
                .country(&fact.country)
                .ok_or("Observation references absent country")?;
            if !fact_keys.insert((&fact.country, &fact.field))
                || !sources.contains(&fact.source)
                || fact.observation_period.len() != 4
                || !fact
                    .observation_period
                    .bytes()
                    .all(|byte| byte.is_ascii_digit())
                || fact
                    .observation_period
                    .parse::<u16>()
                    .ok()
                    .is_none_or(|year| year == 0 || year > bookmark_year)
                || fact.source_version.is_empty()
                || fact.quality.is_empty()
                || fact.original_value.is_empty()
                || fact.transformation.is_empty()
                || match fact.field.as_str() {
                    "population" => {
                        fact.applied_value != c.population.0 as i64
                            || fact.original_units != "persons"
                    }
                    "gdp" => {
                        fact.applied_value != c.gdp.units() || fact.original_units != "current USD"
                    }
                    _ => true,
                }
            {
                return Err("Invalid dated observation, units or applied transformation".into());
            }
        }
        let mut policies = BTreeSet::new();
        let mut expected = vec![
            "income_tax",
            "services",
            "welfare",
            "energy",
            "agriculture",
            "administration",
            "coalition",
        ];
        if let Some(industry) = &self.industry {
            expected.extend(industry.policies.keys().map(|p| p.as_str()));
            if let Some(retirement) = &industry.retirement {
                expected.extend(retirement.policies.keys().map(|p| p.as_str()));
            }
        }
        for p in &self.policies {
            if !expected.contains(&p.id.as_str())
                || !policies.insert(p.id.as_str())
                || p.min > p.max
                || p.days.units() == 0
                || p.days.units() > 365
                || !(0..=1000).contains(&p.cost_bps.units_i64())
                || match p.id.as_str() {
                    "income_tax" => p.min < 10 || p.max > 45,
                    "services" => p.min < 4 || p.max > 18,
                    "welfare" => p.min < 0 || p.max > 12,
                    _ => p.min != 1 || p.max != 1,
                }
            {
                return Err(format!("Invalid policy: {}", p.id));
            }
        }
        if policies.len() != expected.len() {
            return Err("Missing required policy definitions".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod pinned_hash {
    use super::*;

    #[test]
    fn a_remembered_hash_never_outlives_the_borrow_or_covers_another_pack() {
        let mut content = Content::bundled().unwrap();
        let before = content.computed_hash();
        content.pinned(|| {
            let mut other = content.clone();
            other.start.push('x');
            assert_eq!(content.hash(), before);
            assert_eq!(other.hash(), other.computed_hash());
            assert_ne!(other.hash(), before);
            other.pinned(|| assert_eq!(content.hash(), before));
        });
        let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            content.pinned(|| panic!("stop inside the pin"));
        }));
        assert!(unwound.is_err());
        content.start.push('x');
        assert_eq!(content.hash(), content.computed_hash());
        assert_ne!(content.hash(), before);
        let shared = SharedContent::from(content);
        shared.pinned(|| assert_eq!(shared.hash(), shared.computed_hash()));
    }
}
