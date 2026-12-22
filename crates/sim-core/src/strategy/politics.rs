//! Domestic politics: interest groups, coalitions, legitimacy, laws and unrest.
use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PoliticsState {}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PoliticsOrder {}

impl PoliticsState {
    pub(super) fn opening(_content: &Content) -> Self {
        Self::default()
    }
}
impl World {
    /// Every day, after agendas, recruits and wars have moved.
    pub(super) fn politics_daily(&mut self, _content: &Content, _ids: &[CountryId]) {}
    /// Every thirtieth day, after the strategic cash settlement.
    pub(super) fn politics_monthly(&mut self, _content: &Content, _ids: &[CountryId]) {}
    /// Once a month for each government the player does not control.
    pub(super) fn politics_ai(&mut self, _content: &Content, _id: &CountryId) {}
    /// Price, legality and plain-language consequences. The shared quote then checks
    /// that the government can pay.
    pub(super) fn politics_terms(
        &self,
        _content: &Content,
        _actor: &CountryId,
        order: &PoliticsOrder,
    ) -> Result<Quote, String> {
        match *order {}
    }
    /// Influence in the quote is already charged; cash is not.
    pub(super) fn politics_apply(
        &mut self,
        _content: &Content,
        _id: &CountryId,
        order: &PoliticsOrder,
        _quote: &Quote,
    ) -> Result<(), String> {
        match *order {}
    }
    pub(super) fn politics_validate(&self, _content: &Content) -> Result<(), String> {
        Ok(())
    }
}
