//! Joins the map, the grand-strategy panels and the campaign shell.
use super::*;

impl GameApp {
    /// The world map fills everything behind the interface.
    pub(crate) fn world_map(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::INK))
            .show(ctx, |ui| {
                self.map
                    .world_screen(ui, &self.content, self.world.as_ref(), &mut self.selected);
            });
    }
    pub(crate) fn map_tools(&mut self, _ui: &mut egui::Ui) {}
    pub(crate) fn strategy_panel(&mut self, ui: &mut egui::Ui) {
        ui.label("…");
    }
    pub(crate) fn strategy_windows(&mut self, _ctx: &egui::Context) {}
    pub(crate) fn refresh_ranking(&mut self) {
        let Some(world) = &self.world else {
            return;
        };
        let key = (world.seed, world.player.clone(), world.day.units() / 15);
        if self.shell.ranking_key.as_ref() != Some(&key) {
            self.shell.ranking = world
                .power_ranking(&self.content)
                .into_iter()
                .map(|score| score.country)
                .collect();
            self.shell.ranking_key = Some(key);
        }
    }
}
