use crate::{screens::kit::*, theme};
use eframe::egui;
use sim_core::*;

/// Backing meters for the bodies that decide. True when the council is included.
pub fn show(ui: &mut egui::Ui, content: &Content, world: &World) -> bool {
    match world.governing_institutions_view(
        content,
        Viewer::Government(world.player.clone()),
        &world.player,
    ) {
        Ok(Some(view)) => {
            backing_gauge(
                ui,
                &institution_name(&view.primary.name),
                view.backing,
                view.threshold,
            )
            .on_hover_text(format!(
                "Budgets and programmes need this backing. It follows legitimacy, which Politics explains; the loyalty shown there decides whether officers plot.\nGovernment #{} · a support score, not a vote count. Source: {} / {}.",
                view.context.government, view.primary.source, view.primary.source_version
            ));
            if let Some(council) = &view.council {
                backing_gauge(
                    ui,
                    &institution_name(&council.name),
                    view.council_backing,
                    view.council_threshold,
                )
                .on_hover_text("Some decisions need more. Large royal spending rises need 65.");
            }
            view.council.is_some()
        }
        Ok(None) => false,
        Err(reason) => {
            callout(ui, theme::WARN, reason);
            false
        }
    }
}
