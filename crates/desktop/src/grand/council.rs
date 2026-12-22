//! World council panel.
use super::lens::{Lens, Shade};
use super::*;

#[derive(Default)]
pub struct Council {}
impl Council {
    pub fn show(&mut self, ui: &mut Ui, _content: &Content, _world: &World) -> Option<Outcome> {
        ui.colored_label(MUTED, "Nothing to show yet.");
        None
    }
}

// ---- Map modes ---------------------------------------------------------------
pub(super) fn shade(_lens: Lens, _content: &Content, _world: &World, _code: &str) -> Option<Shade> {
    None
}
pub(super) fn legend(_lens: Lens, _content: &Content, _world: &World) -> Vec<(Color32, String)> {
    vec![]
}
pub(super) fn hint(_lens: Lens, _content: &Content, _world: &World, _code: &str) -> Option<String> {
    None
}
