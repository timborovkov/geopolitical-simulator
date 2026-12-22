//! The small world map at the map desk: the current mode at a glance, the part of the
//! world on screen, and a quick way to travel.
use super::{canvas::Frame, *};
use crate::{material, theme};
use eframe::egui::{Shape, Ui};
use std::hash::{Hash, Hasher};

pub const HEIGHT: f32 = 132.0;
/// Miller latitudes at the upper and lower edge: Greenland to Cape Horn.
const TOP: f32 = 105.0;
const BOTTOM: f32 = -61.0;
const SEA: Color32 = Color32::from_rgb(21, 26, 31);

/// Texture and the colours it was drawn from.
pub type Cached = Option<(u64, egui::TextureHandle)>;

impl WorldMap {
    /// The small map is cut from the same raster as the large one, which loads in the
    /// background after start.
    pub fn has_miniature(&self) -> bool {
        self.canvas.field.get().is_some()
    }
    fn miniature_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        let field = self.canvas.field.get()?;
        let mut hash = std::hash::DefaultHasher::new();
        self.canvas.fills.hash(&mut hash);
        let key = hash.finish();
        if let Some((old, texture)) = &self.canvas.miniature
            && *old == key
        {
            return Some(texture.id());
        }
        let (w, h) = (600usize, 276usize);
        let at = |x: usize, y: usize| {
            let lon = (x as f32 + 0.5) / w as f32 * 360.0 - 180.0;
            let lat = TOP - (y as f32 + 0.5) / h as f32 * (TOP - BOTTOM);
            field.id_at(lon, lat)
        };
        let mut pixels = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let id = at(x, y);
                let fill = (id as usize)
                    .checked_sub(1)
                    .and_then(|i| self.canvas.fills.get(i));
                pixels.push(match fill {
                    None => SEA,
                    // Darker along the lower and right edge of land and states.
                    Some(c) if at((x + 1).min(w - 1), (y + 1).min(h - 1)) != id => {
                        c.lerp_to_gamma(Color32::BLACK, 0.45)
                    }
                    Some(c) => c.lerp_to_gamma(Color32::BLACK, 0.08),
                });
            }
        }
        let texture = ctx.load_texture(
            "world-miniature",
            egui::ColorImage::new([w, h], pixels),
            egui::TextureOptions::LINEAR,
        );
        let id = texture.id();
        self.canvas.miniature = Some((key, texture));
        Some(id)
    }
    /// Draw the small map across the free width. Click or drag to travel.
    pub fn miniature(&mut self, ui: &mut Ui) {
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), HEIGHT),
            Sense::click_and_drag(),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Small world map")
        });
        let Some(texture) = self.miniature_texture(ui.ctx()) else {
            return;
        };
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.image(
            texture,
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        let mut lip = rect;
        lip.set_height(9.0);
        theme::wash(
            &painter,
            lip,
            Color32::from_black_alpha(130),
            Color32::TRANSPARENT,
        );
        let size = self.canvas.size.unwrap_or(Vec2::new(1600.0, 1000.0));
        let frame = Frame::new(self.camera, Rect::from_min_size(Pos2::ZERO, size));
        let scale = Vec2::new(rect.width() / 360.0, rect.height() / (TOP - BOTTOM));
        if let Some(p) = response.interact_pointer_pos()
            && (response.clicked() || response.dragged())
        {
            let longitude = (p.x - rect.left()) / scale.x - 180.0;
            let y = TOP - (p.y - rect.top()) / scale.y;
            self.canvas.release();
            // Aim at the middle of the part no panel covers.
            self.camera.longitude = canvas::wrap_longitude(
                longitude - self.canvas.covered.min(size.x) * 0.5 / frame.scale,
            );
            self.camera.latitude = field::unmiller(y.clamp(BOTTOM, TOP)).clamp(-85.0, 85.0);
            ui.ctx().request_repaint();
        }
        let (left, right) = (
            frame.center[0] - (size.x * 0.5 - self.canvas.covered) / frame.scale,
            frame.center[0] + size.x * 0.5 / frame.scale,
        );
        let half = size.y * 0.5 / frame.scale;
        let place = |lon: f32, y: f32| {
            Pos2::new(
                rect.left() + (lon + 180.0) * scale.x,
                rect.top() + (TOP - y) * scale.y,
            )
        };
        for shift in [-360.0, 0.0, 360.0] {
            let view = Rect::from_min_max(
                place(left + shift, frame.center[1] + half),
                place(right + shift, frame.center[1] - half),
            )
            .intersect(rect.shrink(1.0));
            if !view.is_positive() {
                continue;
            }
            painter.rect_filled(view, 0.0, Color32::from_white_alpha(16));
            painter.add(Shape::rect_stroke(
                view,
                0.0,
                Stroke::new(1.0_f32, theme::BRASS_BRIGHT),
                egui::StrokeKind::Inside,
            ));
        }
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0_f32, material::SEAM),
            egui::StrokeKind::Inside,
        );
        ui.painter().rect_stroke(
            rect.expand(1.0),
            0.0,
            Stroke::new(1.0_f32, theme::BRASS_DIM),
            egui::StrokeKind::Inside,
        );
        response.on_hover_cursor(egui::CursorIcon::Crosshair);
    }
}
