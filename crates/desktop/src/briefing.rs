//! Acknowledgement is client state; notices never issue simulation commands.
use crate::{screens::kit::*, theme};
use eframe::egui;
use sim_core::{CountryId, World};
fn has_own_window(text: &str) -> bool {
    text.starts_with("Welcome. ")
        || text.starts_with("Decision needed")
        || text.starts_with("Achievement:")
        || text.starts_with("Ambition fulfilled")
        || text.contains(" declares war on ")
        || text.contains(": white peace between ")
        || text.contains(" defeats ")
        || text.contains(" proposes: ")
        || text.contains(" offers terms: ")
        || text.contains(" sends a treaty draft.")
        || text.contains(" invites you to join the ")
        || text.contains(" sends peace terms. ")
        || text.starts_with("Crisis: ")
        || text.ends_with("on the brink of war.")
        || text.contains(" calls on your alliance: ")
}
#[derive(PartialEq, Eq)]
struct NoticeKey {
    content: u64,
    seed: u64,
    player: CountryId,
    day: u32,
    events: Vec<String>,
}
#[derive(Default)]
pub struct Briefing {
    dismissed: Option<NoticeKey>,
    /// Whether a card was on screen this frame.
    pub shown: bool,
}
impl Briefing {
    /// Returns true only when the player explicitly opens their chronicle.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        world: &World,
        area: egui::Rect,
        avoid: Option<egui::Rect>,
    ) -> bool {
        self.shown = false;
        let events: Vec<_> = world
            .events
            .iter()
            .rev()
            .filter(|event| {
                event.important
                    && event.country == world.player
                    && event.day == world.day
                    // Decisions and offers open their own window.
                    && !(world.strategy.is_some() && has_own_window(&event.text))
            })
            .collect();
        if events.is_empty() {
            return false;
        }
        let key = NoticeKey {
            content: world.content_hash,
            seed: world.seed,
            player: world.player.clone(),
            day: world.day.units(),
            events: events.iter().map(|event| event.text.clone()).collect(),
        };
        if self.dismissed.as_ref() == Some(&key) {
            return false;
        }
        self.shown = true;
        let mut open = false;
        let mut dismiss = false;
        let width = (area.width() - 24.0).clamp(300.0, 480.0);
        let mut rect = egui::Rect::from_min_size(
            egui::pos2(area.center().x - width / 2.0, area.top() + 58.0),
            egui::vec2(width, if events.len() > 1 { 196.0 } else { 158.0 }),
        );
        if let Some(avoid) = avoid.filter(|avoid| avoid.intersects(rect)) {
            // Beside the outliner when there is room, otherwise under it.
            if avoid.left() - 10.0 - width >= area.left() + 12.0 {
                rect = rect.translate(egui::vec2(avoid.left() - 10.0 - rect.right(), 0.0));
            } else {
                rect = rect.translate(egui::vec2(0.0, avoid.bottom() + 10.0 - rect.top()));
            }
        }
        crate::shell::ground(ctx, "government_event_brief", rect, |ui| {
            theme::plate(ui.painter(), rect);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink(12.0)), |ui| {
                ui.horizontal(|ui| {
                    ui.label(theme::icon_text("newspaper", 22.0, theme::BRASS_BRIGHT));
                    ui.label(
                        egui::RichText::new(if events.len() == 1 {
                            "Important news".into()
                        } else {
                            format!("{} important events", events.len())
                        })
                        .font(theme::display(19.0))
                        .color(theme::BRASS_BRIGHT),
                    );
                    ui.label(egui::RichText::new(theme::long_date(world.day)).color(theme::MUTED));
                });
                egui::ScrollArea::vertical()
                    .id_salt("government_event_brief_text")
                    .max_height(rect.height() - 96.0)
                    .min_scrolled_height(rect.height() - 96.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for event in events.iter().take(3) {
                            ui.line(event_text(&event.text));
                        }
                        if events.len() > 3 {
                            ui.line(format!("{} more in your chronicle.", events.len() - 3));
                        }
                    });
                ui.horizontal(|ui| {
                    dismiss = ui
                        .button("Dismiss brief")
                        .on_hover_text("The chronicle keeps the original records.")
                        .clicked();
                    open = ui.button("Open chronicle").clicked();
                });
            });
        });
        if dismiss || open {
            self.dismissed = Some(key);
        }
        open
    }
}
