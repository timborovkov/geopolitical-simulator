//! Diplomatic crises, negotiated treaties, the world council and intelligence.
use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatecraftState {}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StatecraftOrder {}

impl StatecraftState {
    pub(super) fn opening(_content: &Content) -> Self {
        Self::default()
    }
}
impl World {
    /// Every day, after agendas, recruits and wars have moved.
    pub(super) fn statecraft_daily(&mut self, _content: &Content, _ids: &[CountryId]) {}
    /// Every thirtieth day, after the strategic cash settlement.
    pub(super) fn statecraft_monthly(&mut self, _content: &Content, _ids: &[CountryId]) {}
    /// Once a month for each government the player does not control.
    pub(super) fn statecraft_ai(&mut self, _content: &Content, _id: &CountryId) {}
    /// Price, legality and plain-language consequences. The shared quote then checks
    /// that the government can pay.
    pub(super) fn statecraft_terms(
        &self,
        _content: &Content,
        _actor: &CountryId,
        order: &StatecraftOrder,
    ) -> Result<Quote, String> {
        match *order {}
    }
    /// Influence in the quote is already charged; cash is not.
    pub(super) fn statecraft_apply(
        &mut self,
        _content: &Content,
        _id: &CountryId,
        order: &StatecraftOrder,
        _quote: &Quote,
    ) -> Result<(), String> {
        match *order {}
    }
    pub(super) fn statecraft_validate(&self, _content: &Content) -> Result<(), String> {
        Ok(())
    }
}
