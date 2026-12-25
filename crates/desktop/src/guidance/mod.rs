//! Help for people who have never seen the game: a guided first campaign, a short
//! list of useful next steps, explanations of the main numbers, a glossary, notes on
//! each country and the comforts around saving.
//!
//! Everything here reads the world. What a player has seen or switched off is kept in
//! `saves/first-hour.progress`, never in the campaign.
pub mod advisor;
pub mod briefs;
pub mod comfort;
pub mod explain;
pub mod glossary;
pub mod suggest;
#[cfg(test)]
mod tests;
pub mod tour;

use super::*;
use egui::{Id, Rect, Response, pos2, vec2};
use grand::alerts::AlertTarget;
use serde::{Deserialize, Serialize};
use sim_core::{IndustryOrder, PoliticsOrder, StatecraftOrder, Statute, StrategyAction};
use theme::{BRASS, BRASS_BRIGHT, PARCHMENT};

/// A place in the interface the guide can point at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    Ministry(Tab),
    /// A readout of the top bar, by its icon.
    Readout(String),
    Clock,
    Alerts,
    /// A button that gives this kind of order.
    Order(Task),
    /// A tab inside a panel that is not open yet.
    Choice(String),
}
/// The kinds of order the guide teaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Focus,
    Envoy,
    Law,
    Build,
    Research,
    Deal,
    Letter,
}
impl Task {
    pub fn of(action: &StrategyAction) -> Option<Self> {
        Some(match action {
            StrategyAction::Focus(sim_core::FocusOrder::Start { .. }) => Self::Focus,
            StrategyAction::AssignEnvoy { .. } => Self::Envoy,
            StrategyAction::Politics(PoliticsOrder::Propose { .. }) => Self::Law,
            StrategyAction::Industry(IndustryOrder::Expand { .. })
            | StrategyAction::Economy(sim_core::EcoOrder::Build { .. }) => Self::Build,
            StrategyAction::Industry(IndustryOrder::Research { .. }) => Self::Research,
            StrategyAction::ProposePact { .. }
            | StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty { .. }) => Self::Deal,
            StrategyAction::ResolveDecision { .. }
            | StrategyAction::Respond { .. }
            | StrategyAction::Statecraft(StatecraftOrder::AnswerOffer { .. }) => Self::Letter,
            _ => return None,
        })
    }
}
type Marks = Vec<(Spot, Rect)>;
fn marks_id() -> Id {
    Id::new("guidance-marks")
}
/// Remember where a control stands this frame. Costs nothing while no guide runs.
pub fn mark(response: &Response, spot: impl FnOnce() -> Spot) {
    // Controls scrolled out of view are not there to point at.
    mark_at(&response.ctx, response.interact_rect, spot);
}
pub fn mark_at(ctx: &egui::Context, rect: Rect, spot: impl FnOnce() -> Spot) {
    let on = ctx.data(|d| d.get_temp::<Marks>(marks_id()).is_some());
    if on && rect.width() > 6.0 && rect.height() > 6.0 {
        let entry = (spot(), rect);
        ctx.data_mut(|d| {
            d.get_temp_mut_or_default::<Marks>(marks_id()).push(entry);
        });
    }
}
/// Marks an order button that can be pressed today, and brings it into view when
/// the player has just asked to be taken there.
pub fn mark_order(response: Response, action: &StrategyAction, open: bool) -> Response {
    if let Some(task) = Task::of(action).filter(|_| open) {
        mark(&response, || Spot::Order(task));
        let now = response.ctx.input(|i| i.time);
        let wanted = response.ctx.data(|d| d.get_temp::<(Task, f64)>(seek_id()));
        if wanted.is_some_and(|(sought, until)| sought == task && now < until) {
            response
                .ctx
                .data_mut(|d| d.remove::<(Task, f64)>(seek_id()));
            if response.interact_rect.height() < response.rect.height() - 1.0 {
                response.scroll_to_me(Some(egui::Align::Center));
            }
        }
    }
    response
}
fn seek_id() -> Id {
    Id::new("guidance-seek")
}

/// Where a piece of advice leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Go {
    Alert(AlertTarget),
    Open(Tab),
    Focus(&'static str),
    Law(Statute),
    /// The bilateral page of another power.
    Country(CountryId),
    /// A smaller state worth an envoy.
    Posting(String),
    /// A card on the Policies page.
    Programme(&'static str),
}

/// What outlives a session. Unknown or damaged files count as a first visit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    /// Step the guide stands at; none before it was ever started.
    pub step: Option<String>,
    pub running: bool,
    pub finished: bool,
    /// The list of next steps is folded to its title.
    pub folded: bool,
    /// Named anew when calmer news became the rule, so older files take the new default.
    #[serde(rename = "clock_stops")]
    pub stops: comfort::Stops,
    /// Other news stays in the chronicle instead of passing by beside the map.
    pub quiet: bool,
}
const PROGRESS: &str = "saves/first-hour.progress";

#[derive(Default)]
pub struct Guidance {
    /// Nothing is read or written without a path, as in tests.
    path: Option<PathBuf>,
    pub saved: Saved,
    written: Saved,
    pub tour: tour::Tour,
    pub advisor: advisor::Advisor,
    pub comfort: comfort::Comfort,
    pub briefing_height: f32,
}
impl Guidance {
    pub fn load() -> Self {
        Self::at(PROGRESS.into())
    }
    fn at(path: PathBuf) -> Self {
        let small = std::fs::metadata(&path).is_ok_and(|m| m.len() < 65_536);
        let saved: Saved = small
            .then(|| std::fs::read(&path).ok())
            .flatten()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path: Some(path),
            written: saved.clone(),
            saved,
            ..Default::default()
        }
    }
    /// Written only when something changed. Losing it costs a few clicks, no more.
    fn store(&mut self) {
        if self.saved == self.written {
            return;
        }
        self.written = self.saved.clone();
        let Some(path) = &self.path else {
            return;
        };
        if let Some(folder) = path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(&self.saved) {
            let _ = std::fs::write(path, bytes);
        }
    }
}

/// A titled plate in the background layer, in the manner of the other boards.
fn board(
    ctx: &egui::Context,
    id: &str,
    rect: Rect,
    (icon, title): (&str, &str),
    body: impl FnOnce(&mut egui::Ui),
) -> f32 {
    const HEAD: f32 = 28.0;
    let mut used = 0.0;
    shell::ground(ctx, id, rect, |ui| {
        theme::glass(ui.painter(), rect, 0.0);
        let head = Rect::from_min_size(rect.min + Vec2::splat(1.0), vec2(rect.width() - 2.0, HEAD));
        shell::panel_header(ui, head, icon, theme::NATION);
        ui.painter().text(
            head.left_center() + vec2(10.0, -1.5),
            egui::Align2::LEFT_CENTER,
            title,
            theme::display(16.0),
            BRASS_BRIGHT,
        );
        let inner = Rect::from_min_max(
            rect.min + vec2(10.0, HEAD + 8.0),
            rect.max - vec2(10.0, 8.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            body(ui);
            used = ui.min_rect().bottom() - rect.top() + 9.0;
        });
    });
    used
}

impl GameApp {
    /// Something else has the player's whole attention.
    fn occupied(&self, ctx: &egui::Context) -> bool {
        self.new_setup.is_some()
            || self.shell.browse_saves
            || !self.recovery.is_empty()
            || self.guidance.comfort.asking()
            || ctx.memory(|m| m.top_modal_layer().is_some())
    }
    /// The guide, the list of next steps and the questions before losing progress.
    pub(crate) fn guidance_windows(&mut self, ctx: &egui::Context) {
        let marks = ctx
            .data_mut(|d| d.remove_temp::<Marks>(marks_id()))
            .unwrap_or_default();
        let strategic = self.world.as_ref().is_some_and(|w| w.strategy.is_some());
        if strategic && !self.occupied(ctx) {
            if self.guidance.saved.running {
                self.tour_card(ctx, &marks);
            } else {
                self.advisor_board(ctx);
            }
        }
        if strategic && self.guidance.saved.running {
            ctx.data_mut(|d| d.insert_temp(marks_id(), Marks::new()));
        }
        self.comfort_questions(ctx);
        self.guidance.store();
    }
    pub(crate) fn follow(&mut self, ctx: &egui::Context, go: Go) {
        let Some(me) = self.world.as_ref().map(|w| w.player.clone()) else {
            return;
        };
        self.shell.reset_scroll = true;
        let task = match &go {
            Go::Focus(_) => Some(Task::Focus),
            Go::Law(_) => Some(Task::Law),
            Go::Posting(_) => Some(Task::Envoy),
            Go::Country(_) => Some(Task::Deal),
            Go::Open(Tab::Industry) => Some(Task::Build),
            Go::Open(Tab::Research) => Some(Task::Research),
            _ => None,
        };
        if let Some(task) = task {
            let until = ctx.input(|i| i.time) + 1.5;
            ctx.data_mut(|d| d.insert_temp(seek_id(), (task, until)));
        }
        match go {
            Go::Alert(target) => self.open_alert(ctx, target),
            Go::Open(tab) => {
                self.selected = me;
                self.tab = tab;
            }
            Go::Focus(id) => {
                self.selected = me;
                self.shell.agendas.open(id);
                self.tab = Tab::Agendas;
            }
            Go::Law(law) => {
                self.selected = me;
                self.shell.politics.open_law(law);
                self.tab = Tab::Factions;
            }
            Go::Country(id) => {
                self.shell.focus = Some(id.0.clone());
                self.selected = id;
                self.tab = Tab::Diplomacy;
            }
            Go::Posting(code) => self.open_alert(ctx, AlertTarget::Minor(code)),
            Go::Programme(policy) => {
                self.selected = me;
                if let Some(definition) = self.content.policy(&policy.into()) {
                    self.value = definition.min;
                    self.policy = policy.into();
                }
                self.tab = Tab::Policies;
            }
        }
    }
}
