//! The industry ministry: the pages of the economy, trade deals, and energy with its routes.
use super::lens::{Lens, Shade};
use super::*;

pub(crate) mod energy;
mod fuel;
use fuel::{balance_strip, reserve, source_row};

pub(crate) fn good_icon(good: Good) -> &'static str {
    match good {
        Good::Oil => "drop",
        Good::Gas => "fire",
        Good::Coal => "hard_hat",
        Good::Metals => "cube",
        Good::Grain => "grains",
        Good::Chemicals => "flask",
        Good::Steel => "stack",
        Good::Machinery => "gear_six",
        Good::Vehicles => "car",
        Good::Electronics => "cpu",
        Good::Pharma => "pill",
        Good::Consumer => "t_shirt",
        Good::Services => "device_mobile",
        Good::Arms => "bomb",
    }
}
/// Identity colour of a good, kept to its icon and share bars.
pub(crate) fn good_color(good: Good) -> Color32 {
    let [r, g, b] = [
        [124, 140, 255],
        [90, 196, 238],
        [160, 160, 172],
        [222, 150, 96],
        [236, 200, 92],
        [120, 214, 170],
        [150, 176, 206],
        [238, 138, 74],
        [236, 104, 112],
        [84, 204, 214],
        [226, 118, 190],
        [178, 144, 240],
        [112, 176, 255],
        [170, 188, 120],
    ][good.index()];
    Color32::from_rgb(r, g, b)
}
fn order(order: IndustryOrder) -> StrategyAction {
    StrategyAction::Industry(order)
}
/// Ring gauge: a track with an arc from the top, clockwise.
pub(super) fn ring(p: &Painter, center: Pos2, radius: f32, width: f32, share: f32, color: Color32) {
    p.circle_stroke(center, radius, Stroke::new(width, LINE.gamma_multiply(0.7)));
    let share = share.clamp(0.0, 1.0);
    if share <= 0.005 {
        return;
    }
    let steps = (share * 48.0).ceil() as usize;
    let points = (0..=steps)
        .map(|i| {
            let a = std::f32::consts::TAU * share * i as f32 / steps as f32
                - std::f32::consts::FRAC_PI_2;
            center + radius * Vec2::new(a.cos(), a.sin())
        })
        .collect();
    p.add(Shape::line(points, Stroke::new(width, color)));
}
#[derive(Default)]
pub struct Industry {
    pub(super) energy: energy::Energy,
    pub(super) economy: economy::Economy,
}
impl Industry {
    /// Open the energy page at the thing a map mark or an alert names.
    pub fn open_route(&mut self, key: &str) -> bool {
        let found = self.energy.open(key);
        if found {
            self.economy.view = economy::View::Energy;
        }
        found
    }
    /// Whether the page of one building or good is open.
    pub fn inside(&self) -> bool {
        self.economy.inside()
    }
    /// Back to the list that the open page belongs to.
    pub fn leave(&mut self) {
        self.economy.leave();
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let mine = world.national_industry(&world.player);
        let Some(mine) = mine.filter(|_| economy::runs(world)) else {
            empty(ui, "factory", "This campaign has no industry.");
            return None;
        };
        match self.economy.show(ui, content, world) {
            Ok(outcome) => outcome,
            Err(economy::View::Energy) => self.energy.show(ui, content, world, mine),
            Err(_) => super::trade::page(ui, content, world),
        }
    }
}
