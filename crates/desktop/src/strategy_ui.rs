//! Joins the map, the grand-strategy panels and the campaign shell.
use super::*;

impl GameApp {
    /// The world map fills everything behind the interface.
    pub(crate) fn world_map(&mut self, ctx: &egui::Context) {
        let click = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::INK))
            .show(ctx, |ui| {
                self.map
                    .canvas(ui, &self.content, self.world.as_ref(), &mut self.selected)
            })
            .inner;
        // Older rule sets keep the plain inspector instead of strategy panels.
        if self.world.is_none() || self.content.strategy.is_none() {
            return;
        }
        match click {
            map::MapClick::Major(id) => {
                self.selected = id;
                self.tab = Tab::Diplomacy;
            }
            map::MapClick::Minor(code) => {
                self.shell.minor = Some(code);
                self.tab = Tab::Influence;
            }
            map::MapClick::None
            | map::MapClick::Reference(_)
            | map::MapClick::City(_)
            | map::MapClick::Ocean => {}
        }
    }
    pub(crate) fn map_tools(&mut self, ui: &mut egui::Ui) {
        self.map.mode_bar(ui, &self.content);
        self.map
            .tools(ui, &self.content, self.world.as_ref(), &mut self.selected);
    }
    pub(crate) fn map_inspection(&mut self, ctx: &egui::Context) {
        if self.world.is_none() || self.tab != Tab::Overview {
            return;
        }
        let bounds = self.map_window(ctx);
        if self.map.inspection_window(
            ctx,
            &self.content,
            self.world.as_ref(),
            &mut self.selected,
            bounds,
        ) {
            self.tab = Tab::Country;
        }
    }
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
