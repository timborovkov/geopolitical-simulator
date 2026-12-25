//! Surfaces of the interface, painted in code: grained graphite slabs, sunken wells,
//! brass trim, header plates and pressed buttons. Light always falls from above, so
//! raised things carry a bright upper edge and sunken ones a dark one.
use crate::theme::{BRASS, BRASS_BRIGHT, BRASS_DIM, INK, PARCHMENT, bold, wash};
use eframe::egui::{
    self, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    epaint::Mesh, pos2, vec2,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
/// Upper and lower shade of the body of a panel.
pub const BODY: (Color32, Color32) = (rgb(22, 27, 38), rgb(14, 18, 26));
/// Header plates, tabs in front, group headings.
pub const PLATE: (Color32, Color32) = (rgb(36, 43, 58), rgb(24, 29, 40));
/// Buttons and tiles standing on a panel.
pub const RAISED: (Color32, Color32) = (rgb(40, 48, 64), rgb(26, 32, 44));
/// The dark seam between any two pieces.
pub const SEAM: Color32 = rgb(7, 9, 14);

const GRAIN: usize = 128;
/// Tileable brushed grain: fine speckle over short horizontal strokes.
fn grain(ctx: &egui::Context) -> egui::TextureId {
    let id = egui::Id::new("frame-grain");
    ctx.data(|d| d.get_temp::<egui::TextureHandle>(id))
        .unwrap_or_else(|| {
            let noise = |x: usize, y: usize| {
                let mut h = ((x % GRAIN) as u32).wrapping_mul(374_761_393)
                    ^ ((y % GRAIN) as u32).wrapping_mul(668_265_263);
                h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
                ((h ^ (h >> 16)) & 0xff) as f32 / 127.5 - 1.0
            };
            let mut pixels = Vec::with_capacity(GRAIN * GRAIN);
            for y in 0..GRAIN {
                for x in 0..GRAIN {
                    let stroke = (0..14).map(|i| noise(x + i, y + 7)).sum::<f32>() / 14.0;
                    let value = noise(x, y) * 0.34 + stroke * 1.7;
                    pixels.push(if value > 0.0 {
                        Color32::from_white_alpha((value * 13.0).min(16.0) as u8)
                    } else {
                        Color32::from_black_alpha((-value * 46.0).min(60.0) as u8)
                    });
                }
            }
            let texture = ctx.load_texture(
                "frame-grain",
                egui::ColorImage::new([GRAIN, GRAIN], pixels),
                egui::TextureOptions {
                    wrap_mode: egui::TextureWrapMode::Repeat,
                    ..egui::TextureOptions::LINEAR
                },
            );
            ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
            texture
        })
        .id()
}
fn grain_uv(painter: &Painter, p: Pos2) -> Pos2 {
    let scale = painter.pixels_per_point().max(1.0).floor() / GRAIN as f32;
    pos2(p.x * scale, p.y * scale)
}
/// Lay grain over a surface that is already coloured.
pub fn grained(painter: &Painter, rect: Rect, strength: f32) {
    if !rect.is_positive() {
        return;
    }
    let mut mesh = Mesh::with_texture(grain(painter.ctx()));
    mesh.add_rect_with_uv(
        rect,
        Rect::from_min_max(grain_uv(painter, rect.min), grain_uv(painter, rect.max)),
        Color32::from_white_alpha((255.0 * strength.clamp(0.0, 1.0)) as u8),
    );
    painter.add(Shape::mesh(mesh));
}
fn hline(painter: &Painter, rect: Rect, y: f32, color: Color32) {
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.left(), y), pos2(rect.right(), y + 1.0)),
        0.0,
        color,
    );
}
/// Dark outline with a lit upper and a dim lower inner edge.
pub fn bevel(painter: &Painter, rect: Rect, light: u8) {
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, SEAM), StrokeKind::Inside);
    let inner = rect.shrink(1.0);
    hline(
        painter,
        inner,
        inner.top(),
        Color32::from_white_alpha(light),
    );
    hline(
        painter,
        inner,
        inner.bottom() - 1.0,
        Color32::from_black_alpha(70),
    );
}
/// A raised piece: gradient, grain and bevel.
pub fn slab(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    if !rect.is_positive() {
        return;
    }
    wash(painter, rect, top, bottom);
    grained(painter, rect, 0.32);
    bevel(painter, rect, 38);
}
/// A sunken field: dark floor, shadow under the upper lip, light on the lower one.
pub fn well(painter: &Painter, rect: Rect) {
    if !rect.is_positive() {
        return;
    }
    painter.rect_filled(rect, 2.0, INK);
    let mut lip = rect;
    lip.set_height(rect.height().min(7.0));
    wash(
        painter,
        lip,
        Color32::from_black_alpha(150),
        Color32::TRANSPARENT,
    );
    painter.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, SEAM), StrokeKind::Inside);
    hline(
        painter,
        rect,
        rect.bottom() - 1.0,
        Color32::from_white_alpha(22),
    );
}
/// The body of a docked or floating panel.
pub fn body(painter: &Painter, rect: Rect) {
    if !rect.is_positive() {
        return;
    }
    wash(painter, rect, BODY.0, BODY.1);
    grained(painter, rect, 0.28);
    // Shade gathers along both long sides, as on a recessed board.
    let depth = 22.0_f32.min(rect.width() / 4.0);
    for (from, to) in [
        (rect.left(), rect.left() + depth),
        (rect.right(), rect.right() - depth),
    ] {
        fade(
            painter,
            Rect::from_two_pos(pos2(from, rect.top()), pos2(to, rect.bottom())),
            from > to,
            Color32::from_black_alpha(52),
        );
    }
    bevel(painter, rect, 28);
    painter.rect_stroke(
        rect.shrink(2.0),
        0.0,
        Stroke::new(1.0_f32, BRASS_DIM.gamma_multiply(0.50)),
        StrokeKind::Inside,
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
/// Brass moulding along a horizontal edge: seam, metal, seam.
pub fn moulding(painter: &Painter, rect: Rect, y: f32) {
    let band = |dy: f32, color: Color32| hline(painter, rect, y + dy, color);
    band(-1.0, SEAM);
    band(0.0, BRASS.lerp_to_gamma(Color32::WHITE, 0.12));
    band(1.0, BRASS_DIM);
    band(2.0, SEAM);
}
/// A thin rule that starts in brass and runs out to the right.
pub fn rule(painter: &Painter, x: egui::Rangef, y: f32) {
    let rect = Rect::from_min_max(pos2(x.min, y), pos2(x.max, y + 1.0));
    hline(
        painter,
        rect.translate(vec2(0.0, 1.0)),
        y + 1.0,
        Color32::from_black_alpha(120),
    );
    hline(painter, rect, y, BRASS_DIM.gamma_multiply(0.45));
    fade(painter, rect, false, BRASS);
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
/// A convex raised piece of any outline, with grain, seam and a metal edge.
pub fn shaped(painter: &Painter, points: &[Pos2], top: Color32, bottom: Color32, metal: Color32) {
    let bounds = Rect::from_points(points);
    let shade = |y: f32| {
        top.lerp_to_gamma(
            bottom,
            ((y - bounds.top()) / bounds.height().max(1.0)).clamp(0.0, 1.0),
        )
    };
    let mut plain = Mesh::default();
    let mut grained = Mesh::with_texture(grain(painter.ctx()));
    for p in points {
        plain.colored_vertex(*p, shade(p.y));
        grained.vertices.push(egui::epaint::Vertex {
            pos: *p,
            uv: grain_uv(painter, *p),
            color: Color32::from_white_alpha(200),
        });
    }
    for i in 2..points.len() as u32 {
        plain.add_triangle(0, i - 1, i);
        grained.add_triangle(0, i - 1, i);
    }
    painter.add(Shape::mesh(plain));
    painter.add(Shape::mesh(grained));
    let center = bounds.center();
    let inset = |by: f32| -> Vec<Pos2> {
        points
            .iter()
            .map(|p| {
                pos2(
                    p.x - (p.x - center.x).signum() * by,
                    p.y - (p.y - center.y).signum() * by,
                )
            })
            .collect()
    };
    painter.add(Shape::closed_line(inset(2.0), Stroke::new(1.0_f32, metal)));
    painter.add(Shape::closed_line(inset(0.5), Stroke::new(1.5_f32, SEAM)));
}
/// Shadow of a docked piece on the map beside or below it.
pub fn cast(painter: &Painter, rect: Rect) {
    painter.add(
        egui::Shadow {
            offset: [0, 3],
            blur: 18,
            spread: 1,
            color: Color32::from_black_alpha(165),
        }
        .as_shape(rect, 0.0),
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
/// Paint a button face. Returns the ink for its words and for its icon.
pub fn button(painter: &Painter, rect: Rect, tone: Tone, state: State) -> (Color32, Color32) {
    let faint = rgb(138, 146, 162);
    if !state.enabled && !state.on {
        painter.rect_filled(rect, 3.0, rgb(22, 27, 36));
        painter.rect_stroke(
            rect,
            3.0,
            Stroke::new(1.0_f32, rgb(42, 49, 64)),
            StrokeKind::Inside,
        );
        return (faint, faint);
    }
    let (mut top, mut bottom, metal, ink, accent) = match tone {
        _ if state.on => (
            rgb(62, 52, 30),
            rgb(96, 78, 42),
            BRASS,
            BRASS_BRIGHT,
            BRASS_BRIGHT,
        ),
        Tone::Plain => (RAISED.0, RAISED.1, Color32::TRANSPARENT, PARCHMENT, BRASS),
        Tone::Prime => (
            rgb(132, 102, 48),
            rgb(76, 58, 28),
            rgb(228, 192, 114),
            rgb(255, 249, 232),
            rgb(255, 234, 176),
        ),
        Tone::Grave => (
            rgb(122, 44, 42),
            rgb(74, 26, 28),
            rgb(186, 82, 74),
            rgb(252, 230, 224),
            rgb(246, 174, 160),
        ),
    };
    if state.down {
        std::mem::swap(&mut top, &mut bottom);
        top = top.lerp_to_gamma(Color32::BLACK, 0.18);
    } else if state.hot && !state.on {
        top = top.lerp_to_gamma(Color32::WHITE, 0.12);
        bottom = bottom.lerp_to_gamma(Color32::WHITE, 0.08);
    }
    let sunk = state.down || state.on;
    if tone == Tone::Prime && !state.on {
        // The main action is cut like a nameplate.
        shaped(painter, &cut(rect, [6.0; 4]), top, bottom, metal);
        return (ink, accent);
    }
    wash(painter, rect, top, bottom);
    grained(painter, rect, 0.30);
    bevel(painter, rect, if sunk { 0 } else { 44 });
    if sunk {
        let mut lip = rect.shrink(1.0);
        lip.set_height(5.0_f32.min(lip.height()));
        wash(
            painter,
            lip,
            Color32::from_black_alpha(130),
            Color32::TRANSPARENT,
        );
    }
    let edge = if state.hot && tone == Tone::Plain {
        BRASS
    } else {
        metal
    };
    if edge != Color32::TRANSPARENT {
        painter.rect_stroke(
            rect.shrink(1.0),
            0.0,
            Stroke::new(1.0_f32, edge.gamma_multiply(if sunk { 0.9 } else { 0.7 })),
            StrokeKind::Inside,
        );
    }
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
        galley.size() + vec2(size * 1.3, size * 0.62),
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
/// Heading of a table or group: a narrow plate with room for a figure at its end.
pub fn header(painter: &Painter, rect: Rect, lit: bool) {
    let (top, bottom) = if lit {
        (
            PLATE.0.lerp_to_gamma(Color32::WHITE, 0.08),
            PLATE.1.lerp_to_gamma(Color32::WHITE, 0.05),
        )
    } else {
        PLATE
    };
    slab(painter, rect, top, bottom);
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
