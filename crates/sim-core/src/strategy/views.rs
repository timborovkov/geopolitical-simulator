//! Read-only projections shared by clients, command checks and the AI.
//! A quote is the single source of truth for what an order costs and whether it
//! is allowed: applying an order re-evaluates exactly the same function.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Quote {
    /// Whole influence points.
    pub influence: i32,
    /// National cash, in millions.
    pub cash: Money,
    pub days: Option<u32>,
    /// Plain-language consequences, most important first.
    pub lines: Vec<String>,
    /// Present when another government must agree.
    pub acceptance: Option<Acceptance>,
}
/// Transparent reasons behind another government's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Acceptance {
    pub reasons: Vec<(String, i32)>,
}
impl Acceptance {
    pub fn score(&self) -> i32 {
        self.reasons.iter().map(|(_, v)| v).sum()
    }
    /// The offer is accepted at zero or above.
    pub fn accepted(&self) -> bool {
        self.score() >= 0
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerScore {
    pub country: CountryId,
    pub economy: i32,
    pub military: i32,
    pub reach: i32,
    pub prestige: i32,
    pub society: i32,
}
impl PowerScore {
    pub fn total(&self) -> i32 {
        self.economy + self.military + self.reach + self.prestige + self.society
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmbitionGoal {
    pub label: String,
    pub current: i64,
    pub target: i64,
    pub met: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarForecast {
    pub attacker_power: i32,
    pub defender_power: i32,
    pub attacker_allies: Vec<CountryId>,
    pub defender_allies: Vec<CountryId>,
    pub notes: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgendaStatus {
    Completed,
    /// Days elapsed and required.
    Active(u32, u32),
    Available,
    Locked(String),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AchievementDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
}
pub fn achievement_catalogue() -> &'static [AchievementDefinition] {
    &[]
}
pub fn effect_text(_content: &Content, _country: &CountryId, effect: &Effect) -> String {
    format!("{:?} {:+}", effect.kind, effect.amount)
}
impl World {
    /// Cost, conditions and consequences of an order for one government today.
    pub fn strategy_quote(
        &self,
        _content: &Content,
        _actor: &CountryId,
        _action: &StrategyAction,
    ) -> Result<Quote, String> {
        Err("Grand-strategy orders are not available".into())
    }
    /// All nations, strongest first.
    pub fn power_ranking(&self, _content: &Content) -> Vec<PowerScore> {
        vec![]
    }
    /// Daily influence in hundredths with labelled contributions.
    pub fn influence_rate(&self, _content: &Content, _id: &CountryId) -> (i32, Vec<(String, i32)>) {
        (0, vec![])
    }
    /// Net yearly strategic income in millions with labelled contributions.
    pub fn strategy_income(
        &self,
        _content: &Content,
        _id: &CountryId,
    ) -> (i64, Vec<(String, i64)>) {
        (0, vec![])
    }
    pub fn envoy_slots(&self, _content: &Content, _id: &CountryId) -> i32 {
        0
    }
    /// Expected monthly change of one power's share in a regional state.
    pub fn minor_trend(&self, _content: &Content, _code: &str, _id: &CountryId) -> i32 {
        0
    }
    pub fn ambition_goals(&self, _content: &Content, _ambition: Ambition) -> Vec<AmbitionGoal> {
        vec![]
    }
    pub fn war_forecast(
        &self,
        _content: &Content,
        _attacker: &CountryId,
        _defender: &CountryId,
    ) -> Option<WarForecast> {
        None
    }
    pub fn agenda_status(
        &self,
        _content: &Content,
        _id: &CountryId,
        _agenda: &str,
    ) -> AgendaStatus {
        AgendaStatus::Locked("Unavailable".into())
    }
}
