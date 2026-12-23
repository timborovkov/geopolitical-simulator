//! The one place where an organisation of states becomes a state.
use super::*;

impl World {
    /// Called once, when the members have ratified the last treaty.
    ///
    /// The union system takes over from here. Until it is connected this changes
    /// nothing; the organisation itself records the federation and its effects.
    pub(super) fn begin_federation(
        &mut self,
        _content: &Content,
        _members: &[CountryId],
        _small_members: &[String],
        _title: &str,
        _seat: &CountryId,
    ) -> Result<(), String> {
        Ok(())
    }
}
