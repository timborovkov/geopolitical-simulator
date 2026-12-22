//! Visual identity: palette, type, icons, flags and the shared widget kit.
//!
//! The look is a night-shift situation room: ink-blue lacquer panels, brass
//! hairlines and parchment text, so the lit map stays the brightest thing on
//! screen. Every screen draws through these helpers instead of raw egui styling.
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, RichText, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2, epaint::Mesh,
};
use std::{collections::BTreeMap, sync::Arc};

pub const INK: Color32 = Color32::from_rgb(9, 14, 22);
pub const PANEL: Color32 = Color32::from_rgb(17, 25, 37);
pub const RAISED: Color32 = Color32::from_rgb(27, 39, 56);
pub const RAISED_HOVER: Color32 = Color32::from_rgb(38, 54, 76);
pub const LINE: Color32 = Color32::from_rgb(52, 68, 90);
pub const BRASS: Color32 = Color32::from_rgb(201, 162, 90);
pub const BRASS_DIM: Color32 = Color32::from_rgb(122, 99, 58);
pub const BRASS_BRIGHT: Color32 = Color32::from_rgb(242, 211, 145);
pub const PARCHMENT: Color32 = Color32::from_rgb(233, 226, 208);
pub const MUTED: Color32 = Color32::from_rgb(154, 168, 184);
pub const GOOD: Color32 = Color32::from_rgb(120, 190, 118);
pub const BAD: Color32 = Color32::from_rgb(226, 98, 84);
pub const WARN: Color32 = Color32::from_rgb(232, 178, 82);
pub const INFO: Color32 = Color32::from_rgb(112, 170, 220);

/// Marcellus: headings, titles, country names.
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
/// Barlow SemiBold: figures, buttons, emphasis.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Phosphor Fill glyphs by name. Unknown names fall back to a diamond.
pub fn icon(name: &str) -> char {
    match name {
        "coins" => '\u{e78e}',
        "lightning" => '\u{e2de}',
        "grains" => '\u{ec68}',
        "package" => '\u{e390}',
        "vault" => '\u{e76e}',
        "megaphone" => '\u{e324}',
        "graduation" => '\u{e62c}',
        "users" => '\u{e4d6}',
        "people" => '\u{e68e}',
        "user" => '\u{e4c2}',
        "book" => '\u{e0e6}',
        "scales" => '\u{e750}',
        "briefcase" => '\u{e0ee}',
        "handshake" => '\u{e582}',
        "heart" => '\u{e2a8}',
        "ear" => '\u{e70c}',
        "globe" => '\u{e28c}',
        "shield" => '\u{e40a}',
        "airplane" => '\u{e5d6}',
        "anchor" => '\u{e514}',
        "target" => '\u{e47c}',
        "crown" => '\u{e614}',
        "music" => '\u{e340}',
        "cpu" => '\u{e610}',
        "flag" => '\u{e244}',
        "factory" => '\u{e760}',
        "warning" => '\u{e4e0}',
        "trophy" => '\u{e67e}',
        "chart" => '\u{e156}',
        "bars" => '\u{e150}',
        "pie" => '\u{e158}',
        "play" => '\u{e3d0}',
        "pause" => '\u{e39e}',
        "forward" => '\u{e6a6}',
        "house" => '\u{e2c2}',
        "map" => '\u{e31a}',
        "bank" => '\u{e0b4}',
        "gavel" => '\u{ea32}',
        "scroll" => '\u{eb7a}',
        "question" => '\u{e3e8}',
        "gear" => '\u{e270}',
        "search" => '\u{e30c}',
        "close" => '\u{e4f6}',
        "left" => '\u{e058}',
        "right" => '\u{e06c}',
        "check" => '\u{e182}',
        "lock" => '\u{e2fa}',
        "clock" => '\u{e19a}',
        "star" => '\u{e46a}',
        "sword" => '\u{e5ba}',
        "medal" => '\u{ecfc}',
        "skull" => '\u{e916}',
        "fire" => '\u{e242}',
        "fist" => '\u{e57a}',
        "eye" => '\u{e220}',
        "envelope" => '\u{e214}',
        "plus" => '\u{e3d4}',
        "minus" => '\u{e32a}',
        "caret_right" => '\u{e13a}',
        "caret_left" => '\u{e138}',
        "caret_up" => '\u{e13c}',
        "caret_down" => '\u{e136}',
        "list" => '\u{e2f0}',
        "buildings" => '\u{e102}',
        "mountains" => '\u{e7ae}',
        "smiley" => '\u{e436}',
        "sad" => '\u{e43e}',
        "detective" => '\u{e83e}',
        "aid" => '\u{ea8c}',
        "prohibit" => '\u{e3de}',
        "peace" => '\u{e3a2}',
        "dove" => '\u{e72c}',
        "boat" => '\u{e786}',
        "jeep" => '\u{e2d4}',
        "path" => '\u{e39c}',
        "save" => '\u{e248}',
        "folder" => '\u{e256}',
        "exit" => '\u{e42a}',
        "info" => '\u{e2ce}',
        "bell" => '\u{e0ce}',
        "hourglass" => '\u{e2b8}',
        "calendar" => '\u{e108}',
        "compass" => '\u{e1c8}',
        "newspaper" => '\u{e344}',
        "trend_up" => '\u{e4ae}',
        "trend_down" => '\u{e4ac}',
        "rocket" => '\u{e3fe}',
        "hexagon" => '\u{e2ae}',
        "seal" => '\u{e606}',
        "drop" => '\u{e210}',
        "waves" => '\u{e6de}',
        "tractor" => '\u{ec6e}',
        "medic" => '\u{e570}',
        "flask" => '\u{e79e}',
        "atom" => '\u{e5e4}',
        "crosshair" => '\u{e1d6}',
        "binoculars" => '\u{ea64}',
        "fingerprint" => '\u{e23e}',
        "lightbulb" => '\u{e2dc}',
        "gas_pump" => '\u{e768}',
        "hammer" => '\u{e80e}',
        "wrench" => '\u{e5d4}',
        "truck" => '\u{e4b4}',
        "train" => '\u{e496}',
        "graph" => '\u{eb58}',
        "tree_structure" => '\u{e67c}',
        "church" => '\u{ecea}',
        "student" => '\u{e73e}',
        "hard_hat" => '\u{ed46}',
        "plant" => '\u{ebae}',
        "pill" => '\u{e700}',
        "device_mobile" => '\u{e1e0}',
        "t_shirt" => '\u{e670}',
        "cube" => '\u{e1da}',
        "stack" => '\u{e466}',
        "bomb" => '\u{ee0a}',
        "nuclear_plant" => '\u{ed7c}',
        "radioactive" => '\u{e9dc}',
        "parachute" => '\u{ea7c}',
        "chats" => '\u{e17c}',
        "swap" => '\u{e83c}',
        "arrows_left_right" => '\u{e0a0}',
        "sliders_horizontal" => '\u{e434}',
        "television" => '\u{e754}',
        "broadcast" => '\u{e0f2}',
        "key" => '\u{e2d6}',
        "map_pin" => '\u{e316}',
        "flag_banner" => '\u{e622}',
        "arrow_right" => '\u{e06c}',
        "arrow_up" => '\u{e08e}',
        "arrow_down" => '\u{e03e}',
        "caret_double_up" => '\u{e12c}',
        "caret_double_right" => '\u{e12a}',
        "x_circle" => '\u{e4f8}',
        "check_circle" => '\u{e184}',
        "thumbs_up" => '\u{e48e}',
        "thumbs_down" => '\u{e48c}',
        "users_three" => '\u{e68e}',
        "users_four" => '\u{e68c}',
        "suitcase" => '\u{e5ae}',
        "storefront" => '\u{e470}',
        "barricade" => '\u{e948}',
        "first_aid" => '\u{e56e}',
        "strategy" => '\u{ea3a}',
        "castle_turret" => '\u{e9d0}',
        "file_text" => '\u{e23a}',
        "pen_nib" => '\u{e3ac}',
        "signature" => '\u{ebac}',
        "wifi_high" => '\u{e4ea}',
        "robot" => '\u{e762}',
        "dna" => '\u{e924}',
        "microscope" => '\u{ec7a}',
        "squares_four" => '\u{e464}',
        "sidebar_simple" => '\u{ec24}',
        "confetti" => '\u{e81a}',
        "siren" => '\u{e9b8}',
        "leaf" => '\u{e2da}',
        "wind" => '\u{e5d2}',
        "percent" => '\u{e3b6}',
        "receipt" => '\u{e3ec}',
        "chart_line_up" => '\u{e156}',
        "gauge" => '\u{e628}',
        "hand_fist" => '\u{e57a}',
        "crown_simple" => '\u{e616}',
        "gear_six" => '\u{e272}',
        "fire_truck" => '\u{e574}',
        "engine" => '\u{ea80}',
        "circuitry" => '\u{e9c2}',
        "steering_wheel" => '\u{e9ac}',
        "anchor_simple" => '\u{e5d8}',
        "shield_chevron" => '\u{e40e}',
        "shield_star" => '\u{ec34}',
        "shield_warning" => '\u{e412}',
        "hand_coins" => '\u{ea8c}',
        "hand_heart" => '\u{e810}',
        "tree" => '\u{e6da}',
        "door_open" => '\u{e7e6}',
        "eye_slash" => '\u{e224}',
        "magnifying_glass_plus" => '\u{e310}',
        "arrows_out" => '\u{e0a2}',
        "arrows_merge" => '\u{ed3e}',
        "git_fork" => '\u{e27e}',
        "sailboat" => '\u{e78a}',
        "drone" => '\u{ed74}',
        "rocket_launch" => '\u{e3fe}',
        "dots_three_outline" => '\u{e204}',
        "map_trifold" => '\u{e31a}',
        "lego" => '\u{e8c6}',
        "brain" => '\u{e74e}',
        "car" => '\u{e112}',
        _ => '\u{e1ec}',
    }
}

/// Install fonts, palette and spacing. Safe to call for headless contexts.
pub fn install(ctx: &egui::Context) {
    use egui::{FontData, FontDefinitions};
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            "marcellus",
            include_bytes!("../assets/fonts/Marcellus-Regular.ttf").as_slice(),
        ),
        (
            "barlow",
            include_bytes!("../assets/fonts/Barlow-Medium.ttf").as_slice(),
        ),
        (
            "barlow-bold",
            include_bytes!("../assets/fonts/Barlow-SemiBold.ttf").as_slice(),
        ),
        (
            "phosphor",
            include_bytes!("../assets/fonts/Phosphor-Fill.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let family = |first: &str| {
        std::iter::once(first.to_owned())
            .chain(fallback.iter().cloned())
            .collect::<Vec<_>>()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, family("barlow"));
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), family("barlow-bold"));
    fonts
        .families
        .insert(FontFamily::Name("display".into()), family("marcellus"));
    fonts
        .families
        .insert(FontFamily::Name("icons".into()), vec!["phosphor".into()]);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = INK;
    v.faint_bg_color = Color32::from_rgb(22, 32, 46);
    v.override_text_color = None;
    v.window_stroke = Stroke::new(1.0_f32, BRASS_DIM);
    v.window_corner_radius = CornerRadius::same(3);
    v.menu_corner_radius = CornerRadius::same(3);
    v.selection.bg_fill = Color32::from_rgb(92, 72, 36);
    v.selection.stroke = Stroke::new(1.0_f32, BRASS_BRIGHT);
    v.hyperlink_color = BRASS_BRIGHT;
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    v.slider_trailing_fill = true;
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = PANEL;
    w.noninteractive.weak_bg_fill = PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(204, 208, 206));
    w.inactive.bg_fill = RAISED;
    w.inactive.weak_bg_fill = RAISED;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, PARCHMENT);
    w.hovered.bg_fill = RAISED_HOVER;
    w.hovered.weak_bg_fill = RAISED_HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, BRASS);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, BRASS_BRIGHT);
    w.active.bg_fill = Color32::from_rgb(92, 72, 36);
    w.active.weak_bg_fill = Color32::from_rgb(92, 72, 36);
    w.active.bg_stroke = Stroke::new(1.0_f32, BRASS_BRIGHT);
    w.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    w.open = w.hovered;
    for s in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        s.corner_radius = CornerRadius::same(2);
        s.expansion = 0.0;
    }
    ctx.set_visuals(v);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.spacing.window_margin = egui::Margin::same(12);
    style.text_styles = [
        (egui::TextStyle::Small, body(12.5)),
        (egui::TextStyle::Body, body(15.0)),
        (egui::TextStyle::Button, bold(15.0)),
        (egui::TextStyle::Heading, display(21.0)),
        (egui::TextStyle::Monospace, bold(15.0)),
    ]
    .into();
    ctx.set_style(style);
}

/// The packed flag sheet: 96×72 cells, sixteen per row, sorted by code.
fn flag_sheet(ctx: &egui::Context) -> (egui::TextureId, Arc<BTreeMap<&'static str, usize>>, f32) {
    type Sheet = (egui::TextureHandle, Arc<BTreeMap<&'static str, usize>>);
    let id = egui::Id::new("flag-sheet");
    let sheet = ctx.data(|d| d.get_temp::<Sheet>(id)).unwrap_or_else(|| {
        let image = image::load_from_memory_with_format(
            include_bytes!("../assets/flags/flags.png"),
            image::ImageFormat::Png,
        )
        .expect("bundled flag sheet")
        .into_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let texture = ctx.load_texture(
            "flags",
            egui::ColorImage::from_rgba_unmultiplied(size, &image),
            egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear)),
        );
        let index = include_str!("../assets/flags/index.txt")
            .split_whitespace()
            .enumerate()
            .map(|(i, c)| (c, i))
            .collect();
        let sheet: Sheet = (texture, Arc::new(index));
        ctx.data_mut(|d| d.insert_temp(id, sheet.clone()));
        sheet
    });
    let rows = sheet.1.len().div_ceil(16) as f32;
    (sheet.0.id(), sheet.1, rows)
}
/// Paint a framed flag; unknown codes get a neutral pennant.
pub fn paint_flag(ctx: &egui::Context, painter: &egui::Painter, rect: Rect, code: &str) {
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 1.5)).expand(1.0),
        1.0,
        Color32::from_black_alpha(130),
    );
    let (texture, index, rows) = flag_sheet(ctx);
    if let Some(i) = index.get(code) {
        let (x, y) = ((i % 16) as f32, (i / 16) as f32);
        let inset = 0.012;
        let uv = Rect::from_min_max(
            Pos2::new((x + inset) / 16.0, (y + inset) / rows),
            Pos2::new((x + 1.0 - inset) / 16.0, (y + 1.0 - inset) / rows),
        );
        painter.image(texture, rect, uv, Color32::WHITE);
    } else {
        painter.rect_filled(rect, 0.0, RAISED);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            icon("flag"),
            icon_font(rect.height() * 0.6),
            MUTED,
        );
    }
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0_f32, Color32::from_black_alpha(170)),
        StrokeKind::Outside,
    );
}
pub fn flag(ui: &mut Ui, code: &str, height: f32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(height * 4.0 / 3.0, height), Sense::click());
    if ui.is_rect_visible(rect) {
        paint_flag(ui.ctx(), ui.painter(), rect, code);
    }
    response
}

/// Two-tone vertical gradient, used behind headers and buttons.
pub fn gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}
/// Standard panel ground: soft gradient, dark keyline and brass inner hairline.
pub fn plate(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 3.0, PANEL);
    gradient(
        painter,
        rect.shrink(1.0),
        Color32::from_rgb(24, 35, 51),
        Color32::from_rgb(13, 20, 30),
    );
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0_f32, Color32::BLACK),
        StrokeKind::Outside,
    );
    painter.rect_stroke(
        rect.shrink(2.0),
        2.0,
        Stroke::new(1.0_f32, BRASS_DIM),
        StrokeKind::Inside,
    );
}
/// Frame for floating windows whose ground is painted by egui itself.
pub fn window_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgb(16, 24, 35))
        .stroke(Stroke::new(1.5_f32, BRASS_DIM))
        .corner_radius(3)
        .inner_margin(egui::Margin::same(14))
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 28,
            spread: 2,
            color: Color32::from_black_alpha(170),
        })
}
/// Raised card for grouped content.
pub fn card<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::new()
        .fill(Color32::from_rgb(23, 34, 49))
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(2)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
}
/// Section heading: display type followed by a fading brass rule.
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
    let text = ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        title,
        display(18.0),
        BRASS_BRIGHT,
    );
    if text.right() + 12.0 < rect.right() {
        let mut mesh = Mesh::default();
        let line = Rect::from_min_max(
            Pos2::new(text.right() + 10.0, rect.center().y),
            Pos2::new(rect.right(), rect.center().y + 1.0),
        );
        mesh.colored_vertex(line.left_top(), BRASS_DIM);
        mesh.colored_vertex(line.right_top(), Color32::TRANSPARENT);
        mesh.colored_vertex(line.right_bottom(), Color32::TRANSPARENT);
        mesh.colored_vertex(line.left_bottom(), BRASS_DIM);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(Shape::mesh(mesh));
    }
}
pub fn icon_text(name: &str, size: f32, color: Color32) -> RichText {
    RichText::new(icon(name)).font(icon_font(size)).color(color)
}
/// Labelled progress bar with an inset track. `fraction` is clamped to 0–1.
pub fn meter(ui: &mut Ui, fraction: f32, color: Color32, text: &str) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    paint_meter(ui.painter(), rect, fraction, color, text);
    response
}
pub fn paint_meter(painter: &egui::Painter, rect: Rect, fraction: f32, color: Color32, text: &str) {
    painter.rect_filled(rect, 1.0, INK);
    let mut fill = rect.shrink(1.5);
    fill.set_width(fill.width() * fraction.clamp(0.0, 1.0));
    if fill.width() > 0.5 {
        gradient(
            painter,
            fill,
            color.gamma_multiply(0.95),
            color.gamma_multiply(0.55),
        );
    }
    painter.rect_stroke(rect, 1.0, Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
    if !text.is_empty() {
        painter.text(
            rect.center() + Vec2::new(0.0, 1.0),
            Align2::CENTER_CENTER,
            text,
            bold(12.5),
            Color32::BLACK,
        );
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            bold(12.5),
            PARCHMENT,
        );
    }
}
/// Main call to action. Disabled buttons still explain themselves on hover.
pub fn primary_button(ui: &mut Ui, enabled: bool, label: &str) -> Response {
    primary_button_sized(ui, enabled, label, 120.0)
}
pub fn primary_button_sized(ui: &mut Ui, enabled: bool, label: &str, least: f32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), bold(15.5), PARCHMENT);
    let size = Vec2::new((galley.size().x + 34.0).max(least), 32.0);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    if ui.is_rect_visible(rect) {
        let (top, bottom, edge, text) = if !enabled {
            (RAISED, PANEL, LINE, Color32::from_rgb(112, 122, 134))
        } else if response.is_pointer_button_down_on() {
            (
                Color32::from_rgb(88, 66, 30),
                Color32::from_rgb(120, 92, 44),
                BRASS,
                PARCHMENT,
            )
        } else if response.hovered() || response.has_focus() {
            (
                Color32::from_rgb(170, 132, 66),
                Color32::from_rgb(108, 80, 36),
                BRASS_BRIGHT,
                Color32::WHITE,
            )
        } else {
            (
                Color32::from_rgb(140, 107, 52),
                Color32::from_rgb(88, 65, 29),
                BRASS,
                PARCHMENT,
            )
        };
        gradient(ui.painter(), rect, top, bottom);
        ui.painter()
            .rect_stroke(rect, 2.0, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
        ui.painter().galley_with_override_text_color(
            rect.center() - galley.size() / 2.0,
            galley,
            text,
        );
    }
    response
}
/// Colour for a figure where higher is better.
pub fn grade(value: i32, poor: i32, fair: i32) -> Color32 {
    if value < poor {
        BAD
    } else if value < fair {
        WARN
    } else {
        GOOD
    }
}
pub fn signed(value: i64) -> String {
    if value > 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}
/// Compact money: 83276 (m) -> "83.3B".
pub fn money(millions: i64) -> String {
    let v = millions.abs() as f64;
    let sign = if millions < 0 { "-" } else { "" };
    if v >= 1_000_000.0 {
        format!("{sign}{:.2}T", v / 1_000_000.0)
    } else if v >= 10_000.0 {
        format!("{sign}{:.0}B", v / 1000.0)
    } else if v >= 1000.0 {
        format!("{sign}{:.1}B", v / 1000.0)
    } else {
        format!("{sign}{v:.0}M")
    }
}
/// "14 March 2001" from a campaign day.
pub fn long_date(day: sim_core::CampaignDay) -> String {
    let iso = sim_core::date(day);
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let month: usize = iso[5..7].parse().unwrap_or(1);
    let date: u32 = iso[8..].parse().unwrap_or(1);
    format!("{date} {} {}", months[month - 1], &iso[..4])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_cover_every_strategic_state_and_figures_are_compact() {
        let content = sim_core::Content::grand_strategy_bundled().unwrap();
        let rules = content.strategy.as_ref().unwrap();
        let index: Vec<_> = include_str!("../assets/flags/index.txt")
            .split_whitespace()
            .collect();
        for code in rules
            .nations
            .iter()
            .map(|n| n.country.0.as_str())
            .chain(rules.minors.iter().map(|m| m.code.as_str()))
        {
            assert!(index.contains(&code), "missing flag {code}");
        }
        assert_eq!(money(83276), "83B");
        assert_eq!(money(-1500), "-1.5B");
        assert_eq!(
            long_date(sim_core::CampaignDay::new(59)),
            "29 February 2000"
        );
    }
}
