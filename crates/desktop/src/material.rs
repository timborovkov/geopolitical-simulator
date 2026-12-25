//! Surfaces of the interface, painted in code: grained graphite slabs, sunken wells,
//! brass trim, header plates and pressed buttons. Light always falls from above, so
//! raised things carry a bright upper edge and sunken ones a dark one.
use crate::theme::{BRASS, BRASS_BRIGHT, INK, PARCHMENT, bold, wash};
use eframe::egui::{
    self, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    epaint::Mesh, pos2, vec2,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}
/// Upper and lower shade of the body of a panel.
pub const BODY: (Color32, Color32) = (rgb(16, 21, 31), rgb(11, 15, 23));
/// Header plates, tabs in front, group headings.
pub const PLATE: (Color32, Color32) = (rgb(25, 32, 46), rgb(18, 24, 35));
/// Buttons and tiles standing on a panel.
pub const RAISED: (Color32, Color32) = (rgb(30, 38, 54), rgb(22, 28, 41));
/// The dark seam between any two pieces.
pub const SEAM: Color32 = rgb(6, 9, 14);
/// Crisp modern translucent edge stroke.
fn edge_stroke() -> Color32 {
    rgba(148, 163, 184, 40)
}

/// Kept as a clean no-op so panels stay smooth and modern without gritty noise.
pub fn grained(_painter: &Painter, _rect: Rect, _strength: f32) {}
fn hline(painter: &Painter, rect: Rect, y: f32, color: Color32) {
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.left(), y), pos2(rect.right(), y + 1.0)),
        0.0,
        color,
    );
}
/// Clean single hairline border with a subtle top specular sheen.
pub fn bevel(painter: &Painter, rect: Rect, light: u8) {
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0_f32, edge_stroke()),
        StrokeKind::Inside,
    );
    if light > 0 {
        let inner = rect.shrink2(vec2(3.0, 1.0));
        if inner.is_positive() {
            hline(
                painter,
                inner,
                inner.top(),
                Color32::from_white_alpha((light / 2).min(24)),
            );
        }
    }
}
/// A raised piece: sleek rounded fill, subtle gradient, single clean border.
pub fn slab(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    if !rect.is_positive() {
        return;
    }
    painter.rect_filled(rect, 5.0, bottom);
    wash(painter, rect.shrink(1.0), top, bottom);
    painter.rect_stroke(
        rect,
        5.0,
        Stroke::new(1.0_f32, edge_stroke()),
        StrokeKind::Inside,
    );
}
/// A sunken field: clean dark obsidian slot with a subtle hairline border.
pub fn well(painter: &Painter, rect: Rect) {
    if !rect.is_positive() {
        return;
    }
    painter.rect_filled(rect, 5.0, INK);
    painter.rect_stroke(
        rect,
        5.0,
        Stroke::new(1.0_f32, rgba(148, 163, 184, 28)),
        StrokeKind::Inside,
    );
}
/// The body of a docked or floating panel: clean dark obsidian-glass with a single crisp edge.
pub fn body(painter: &Painter, rect: Rect) {
    if !rect.is_positive() {
        return;
    }
    wash(painter, rect, BODY.0, BODY.1);
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0_f32, edge_stroke()),
        StrokeKind::Inside,
    );
    hline(
        painter,
        rect.shrink(1.0),
        rect.top() + 1.0,
        Color32::from_white_alpha(16),
    );
}
/// Colour on one side of a rectangle that runs out to nothing on the other.
pub fn fade(painter: &Painter, rect: Rect, from_right: bool, color: Color32) {
    let (left, right) = if from_right {
        (Color32::TRANSPARENT, color)
    } else {
        (color, Color32::TRANSPARENT)
    };
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}
/// Clean 1px accent hairline along a horizontal edge.
pub fn moulding(painter: &Painter, rect: Rect, y: f32) {
    hline(painter, rect, y, rgba(148, 163, 184, 54));
    hline(painter, rect, y + 1.0, Color32::from_black_alpha(120));
}
/// A thin modern section rule that starts in gold and fades cleanly to the right.
pub fn rule(painter: &Painter, x: egui::Rangef, y: f32) {
    let rect = Rect::from_min_max(pos2(x.min, y), pos2(x.max, y + 1.0));
    hline(painter, rect, y, rgba(148, 163, 184, 30));
    fade(painter, rect, false, BRASS.gamma_multiply(0.75));
}
/// Rectangle with cut corners: left top, right top, right bottom, left bottom.
pub fn cut(rect: Rect, [lt, rt, rb, lb]: [f32; 4]) -> Vec<Pos2> {
    let mut points = Vec::with_capacity(8);
    let mut corner = |at: Pos2, size: f32, enter: Vec2, leave: Vec2| {
        if size > 0.0 {
            points.push(at + enter * size);
            points.push(at + leave * size);
        } else {
            points.push(at);
        }
    };
    let (right, down) = (vec2(1.0, 0.0), vec2(0.0, 1.0));
    corner(rect.left_top(), lt, down, right);
    corner(rect.right_top(), rt, -right, down);
    corner(rect.right_bottom(), rb, -down, -right);
    corner(rect.left_bottom(), lb, right, -down);
    points
}
/// A convex raised piece of any outline, with sleek gradient and single clean border.
pub fn shaped(painter: &Painter, points: &[Pos2], top: Color32, bottom: Color32, metal: Color32) {
    let bounds = Rect::from_points(points);
    let shade = |y: f32| {
        top.lerp_to_gamma(
            bottom,
            ((y - bounds.top()) / bounds.height().max(1.0)).clamp(0.0, 1.0),
        )
    };
    let mut plain = Mesh::default();
    for p in points {
        plain.colored_vertex(*p, shade(p.y));
    }
    for i in 2..points.len() as u32 {
        plain.add_triangle(0, i - 1, i);
    }
    painter.add(Shape::mesh(plain));
    painter.add(Shape::closed_line(
        points.to_vec(),
        Stroke::new(1.0_f32, metal.gamma_multiply(0.7)),
    ));
}
/// Soft ambient shadow of a floating or docked piece over the map.
pub fn cast(painter: &Painter, rect: Rect) {
    painter.add(
        egui::Shadow {
            offset: [0, 6],
            blur: 26,
            spread: 2,
            color: Color32::from_black_alpha(180),
        }
        .as_shape(rect, 4.0),
    );
}

/// How a button reads: ordinary, the main thing to do, or something grave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Prime,
    Grave,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub enabled: bool,
    pub hot: bool,
    pub down: bool,
    /// Latched, as the chosen one of several.
    pub on: bool,
}
impl State {
    pub fn of(response: &Response, enabled: bool) -> Self {
        Self {
            enabled,
            hot: enabled && (response.hovered() || response.has_focus()),
            down: enabled && response.is_pointer_button_down_on(),
            on: false,
        }
    }
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }
}
/// Paint a sleek modern rounded button. Returns the ink for its words and for its icon.
pub fn button(painter: &Painter, rect: Rect, tone: Tone, state: State) -> (Color32, Color32) {
    let faint = rgb(118, 130, 148);
    let r = 5.0;
    if !state.enabled && !state.on {
        painter.rect_filled(rect, r, rgb(18, 23, 33));
        painter.rect_stroke(
            rect,
            r,
            Stroke::new(1.0_f32, rgba(148, 163, 184, 24)),
            StrokeKind::Inside,
        );
        return (faint, faint);
    }
    let (mut fill, mut edge, ink, accent) = match tone {
        _ if state.on => (rgb(44, 54, 76), BRASS, BRASS_BRIGHT, BRASS),
        Tone::Plain => (rgb(28, 36, 51), edge_stroke(), PARCHMENT, BRASS),
        Tone::Prime => (
            rgb(168, 126, 48),
            rgb(238, 198, 112),
            rgb(255, 252, 244),
            rgb(255, 240, 192),
        ),
        Tone::Grave => (
            rgb(138, 42, 46),
            rgb(220, 96, 98),
            rgb(255, 240, 240),
            rgb(252, 186, 186),
        ),
    };
    if state.down {
        fill = fill.lerp_to_gamma(Color32::BLACK, 0.20);
    } else if state.hot && !state.on {
        fill = fill.lerp_to_gamma(Color32::WHITE, 0.10);
        if tone == Tone::Plain {
            edge = BRASS.gamma_multiply(0.85);
        }
    }
    painter.rect_filled(rect, r, fill);
    if !state.down {
        let top_sheen = Rect::from_min_max(
            pos2(rect.left() + r, rect.top() + 1.0),
            pos2(rect.right() - r, rect.top() + 2.0),
        );
        if top_sheen.is_positive() {
            painter.rect_filled(top_sheen, 0.0, Color32::from_white_alpha(26));
        }
    }
    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
    if state.hot && tone == Tone::Plain {
        (Color32::WHITE, BRASS_BRIGHT)
    } else {
        (ink, accent)
    }
}
/// A button of ordinary weight in the shared material.
pub fn text_button(ui: &mut Ui, enabled: bool, label: &str, size: f32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), bold(size), PARCHMENT);
    let (rect, response) = ui.allocate_exact_size(
        galley.size() + vec2(size * 1.4, size * 0.68),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    if ui.is_rect_visible(rect) {
        let state = State::of(&response, enabled);
        let (ink, _) = button(ui.painter(), rect, Tone::Plain, state);
        ui.painter().galley_with_override_text_color(
            rect.center() - galley.size() / 2.0,
            galley,
            ink,
        );
    }
    response
}
/// Heading of a table or group: a clean flat header strip.
pub fn header(painter: &Painter, rect: Rect, lit: bool) {
    let fill = if lit {
        PLATE.0.lerp_to_gamma(Color32::WHITE, 0.08)
    } else {
        PLATE.0
    };
    painter.rect_filled(rect, 4.0, fill);
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0_f32, rgba(148, 163, 184, 24)),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{
        BAD, DIPLOMACY, ECONOMY, GOOD, INFO, MILITARY, MUTED, POLITICS, SCIENCE, WARN,
    };

    fn contrast(ink: Color32, ground: Color32) -> f32 {
        let light = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b() + 0.05
        };
        light(ink).max(light(ground)) / light(ink).min(light(ground))
    }
    /// Text sits around the middle of a shaded surface.
    #[test]
    fn text_stays_readable_on_every_surface() {
        for surface in [BODY, PLATE, RAISED] {
            let ground = surface.0.lerp_to_gamma(surface.1, 0.5);
            for ink in [
                PARCHMENT,
                BRASS_BRIGHT,
                BRASS,
                MUTED,
                GOOD,
                BAD,
                WARN,
                INFO,
                POLITICS,
                ECONOMY,
                SCIENCE,
                DIPLOMACY,
                MILITARY,
            ] {
                let ratio = contrast(ink, ground);
                assert!(
                    ratio >= 4.5,
                    "{ink:?} on {ground:?} is only {ratio:.2} to 1"
                );
            }
        }
    }
}
