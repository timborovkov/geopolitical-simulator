//! Daily and monthly strategic processing.
use super::*;

impl World {
    /// Runs once per day after every country has settled and before validation.
    pub(crate) fn step_strategy(&mut self, _content: &Content) -> Result<(), String> {
        Ok(())
    }
    pub(crate) fn validate_strategy(&self, content: &Content) -> Result<(), String> {
        if self.strategy.is_some() != content.strategy.is_some() {
            return Err("Grand-strategy state differs from its rules".into());
        }
        Ok(())
    }
}
