//! Movements that existed on 1 January 2000, read once from `data/movements-2000.json`.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MovementFact {
    pub text: String,
    pub url: String,
}
/// Facts have sources; every figure is an authored judgement.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MovementRow {
    pub people: String,
    pub country: String,
    pub aim: SelfRuleAim,
    /// Percent of the people who support the aim.
    pub support: i32,
    pub organisation: i32,
    pub memory: i32,
    pub language: LanguageStatus,
    pub self_rule: SelfRuleStatus,
    pub policy: SelfRulePolicy,
    /// What the group calls itself where the name of one people would mislead.
    #[serde(default)]
    pub name: Option<String>,
    /// Further peoples that the movement speaks for.
    #[serde(default)]
    pub with: Vec<String>,
    /// The movement is of a region: it claims its homeland and nothing else, although
    /// the same people lives elsewhere too.
    #[serde(default)]
    pub region: bool,
    /// Provinces that count as homeland whatever share lives there today.
    #[serde(default)]
    pub homeland: Vec<String>,
    #[serde(default)]
    pub facts: Vec<MovementFact>,
}
#[derive(Deserialize)]
struct MovementTable {
    movements: Vec<MovementRow>,
}
/// Every row of the table, also of countries that this campaign does not play as powers.
pub fn movement_rows() -> &'static [MovementRow] {
    static ROWS: OnceLock<Vec<MovementRow>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let text = include_str!("../../../../../data/movements-2000.json");
        serde_json::from_str::<MovementTable>(text)
            .expect("the bundled table of movements is valid")
            .movements
    })
}
pub fn movement_row(country: &CountryId, people: PeopleId) -> Option<&'static MovementRow> {
    movement_rows()
        .iter()
        .find(|r| r.country == country.0 && r.people == people.id())
}
