//! Politics panel.
use super::*;

#[derive(Default)]
pub struct Politics {}
impl Politics {
    pub fn show(&mut self, ui: &mut Ui, _content: &Content, _world: &World) -> Option<Outcome> {
        ui.colored_label(MUTED, "Nothing to show yet.");
        None
    }
}
