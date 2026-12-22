//! Applying validated strategic orders.
use super::*;

impl World {
    pub(crate) fn apply_strategy(
        &mut self,
        content: &Content,
        id: &CountryId,
        action: &StrategyAction,
    ) -> Result<(), String> {
        self.strategy_quote(content, id, action).map(|_| ())
    }
}
