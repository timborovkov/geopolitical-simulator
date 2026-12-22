//! Visual identity: palette, type, icons, flags and the shared widget kit.
//!
//! Smoked glass over a lit map: layered translucent panels with soft shadows and a
//! light upper edge, one contemporary grotesk, an apricot accent for whatever the
//! player can act on, and a hue per area of government so screens stay
//! recognisable. Every screen draws through these helpers, never raw egui styling.
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, RichText, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2, epaint::Mesh,
};
use std::{collections::BTreeMap, sync::Arc};

pub const INK: Color32 = Color32::from_rgb(9, 12, 17);
pub const PANEL: Color32 = Color32::from_rgb(17, 22, 30);
pub const RAISED: Color32 = Color32::from_rgb(29, 37, 49);
pub const RAISED_HOVER: Color32 = Color32::from_rgb(42, 53, 69);
pub const LINE: Color32 = Color32::from_rgb(46, 57, 73);
/// Accent: selection, primary actions, things worth clicking.
pub const BRASS: Color32 = Color32::from_rgb(255, 158, 94);
/// Hairlines around raised surfaces.
pub const BRASS_DIM: Color32 = Color32::from_rgb(58, 70, 88);
/// Headings and selected text.
pub const BRASS_BRIGHT: Color32 = Color32::from_rgb(255, 247, 238);
pub const PARCHMENT: Color32 = Color32::from_rgb(228, 233, 240);
pub const MUTED: Color32 = Color32::from_rgb(147, 160, 178);
pub const GOOD: Color32 = Color32::from_rgb(72, 211, 154);
pub const BAD: Color32 = Color32::from_rgb(255, 98, 110);
pub const WARN: Color32 = Color32::from_rgb(255, 207, 92);
pub const INFO: Color32 = Color32::from_rgb(98, 184, 255);
/// Lower end of the accent gradient, and the dark ink set on it.
pub const EMBER: Color32 = Color32::from_rgb(243, 108, 70);
pub const ON_ACCENT: Color32 = Color32::from_rgb(38, 16, 8);
/// Fill behind a chosen row or option.
pub const CHOSEN: Color32 = Color32::from_rgb(70, 48, 40);
/// Hues that identify areas of government.
pub const NATION: Color32 = Color32::from_rgb(255, 178, 92);
pub const POLITICS: Color32 = Color32::from_rgb(255, 122, 156);
pub const ECONOMY: Color32 = Color32::from_rgb(76, 214, 166);
pub const SCIENCE: Color32 = Color32::from_rgb(170, 148, 255);
pub const DIPLOMACY: Color32 = Color32::from_rgb(92, 178, 255);
pub const MILITARY: Color32 = Color32::from_rgb(255, 112, 92);

/// Corner radii: controls, cards, floating panels.
pub const R: f32 = 7.0;
pub const R_CARD: f32 = 10.0;
pub const R_PANEL: f32 = 16.0;

/// Archivo, widened: headings, titles, country names.
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
/// Archivo Strong: figures, buttons, emphasis.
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
            "text0",
            include_bytes!("../assets/fonts/Archivo-Text-latin.ttf").as_slice(),
        ),
        (
            "text1",
            include_bytes!("../assets/fonts/Archivo-Text-latin-ext.ttf").as_slice(),
        ),
        (
            "text2",
            include_bytes!("../assets/fonts/Archivo-Text-vietnamese.ttf").as_slice(),
        ),
        (
            "strong0",
            include_bytes!("../assets/fonts/Archivo-Strong-latin.ttf").as_slice(),
        ),
        (
            "strong1",
            include_bytes!("../assets/fonts/Archivo-Strong-latin-ext.ttf").as_slice(),
        ),
        (
            "strong2",
            include_bytes!("../assets/fonts/Archivo-Strong-vietnamese.ttf").as_slice(),
        ),
        (
            "display0",
            include_bytes!("../assets/fonts/Archivo-Display-latin.ttf").as_slice(),
        ),
        (
            "display1",
            include_bytes!("../assets/fonts/Archivo-Display-latin-ext.ttf").as_slice(),
        ),
        (
            "display2",
            include_bytes!("../assets/fonts/Archivo-Display-vietnamese.ttf").as_slice(),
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
    let family = |style: &str| {
        (0..3)
            .map(|i| format!("{style}{i}"))
            .chain(fallback.iter().cloned())
            .collect::<Vec<_>>()
    };
    for (slot, style) in [
        (FontFamily::Proportional, "text"),
        (FontFamily::Name("bold".into()), "strong"),
        (FontFamily::Name("display".into()), "display"),
    ] {
        fonts.families.insert(slot, family(style));
    }
    fonts
        .families
        .insert(FontFamily::Name("icons".into()), vec!["phosphor".into()]);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = INK;
    v.faint_bg_color = Color32::from_rgb(22, 29, 39);
    v.override_text_color = None;
    v.window_stroke = Stroke::new(1.0_f32, BRASS_DIM);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_shadow = shadow_style(0.55);
    v.popup_shadow = shadow_style(0.45);
    v.selection.bg_fill = CHOSEN;
    v.selection.stroke = Stroke::new(1.0_f32, BRASS);
    v.hyperlink_color = BRASS;
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    v.slider_trailing_fill = true;
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = PANEL;
    w.noninteractive.weak_bg_fill = PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(203, 211, 222));
    w.inactive.bg_fill = RAISED;
    w.inactive.weak_bg_fill = RAISED;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, PARCHMENT);
    w.hovered.bg_fill = RAISED_HOVER;
    w.hovered.weak_bg_fill = RAISED_HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, BRASS);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, BRASS_BRIGHT);
    w.active.bg_fill = CHOSEN;
    w.active.weak_bg_fill = CHOSEN;
    w.active.bg_stroke = Stroke::new(1.0_f32, BRASS);
    w.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    w.open = w.hovered;
    for s in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        s.corner_radius = CornerRadius::same(7);
        s.expansion = 0.0;
    }
    ctx.set_visuals(v);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(14);
    style.text_styles = [
        (egui::TextStyle::Small, body(12.0)),
        (egui::TextStyle::Body, body(14.0)),
        (egui::TextStyle::Button, bold(13.5)),
        (egui::TextStyle::Heading, display(19.0)),
        (egui::TextStyle::Monospace, bold(14.0)),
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
/// Paint a flag with softened corners; unknown codes get a neutral pennant.
pub fn paint_flag(ctx: &egui::Context, painter: &egui::Painter, rect: Rect, code: &str) {
    let radius = (rect.height() * 0.14).clamp(1.5, 6.0);
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 1.5)).expand(0.5),
        radius,
        Color32::from_black_alpha(110),
    );
    let (texture, index, rows) = flag_sheet(ctx);
    if let Some(i) = index.get(code) {
        let (x, y) = ((i % 16) as f32, (i / 16) as f32);
        let inset = 0.012;
        let uv = Rect::from_min_max(
            Pos2::new((x + inset) / 16.0, (y + inset) / rows),
            Pos2::new((x + 1.0 - inset) / 16.0, (y + 1.0 - inset) / rows),
        );
        painter.add(
            egui::epaint::RectShape::filled(rect, radius, Color32::WHITE).with_texture(texture, uv),
        );
    } else {
        painter.rect_filled(rect, radius, RAISED);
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
        radius,
        Stroke::new(1.0_f32, Color32::from_white_alpha(38)),
        StrokeKind::Inside,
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

/// Square vertical gradient for full-bleed grounds and fades.
pub fn wash(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}
/// Rounded vertical gradient, used by buttons, meters and tiles.
pub fn gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    rounded(painter, rect, R, top, bottom);
}
pub fn rounded(painter: &egui::Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32) {
    if !rect.is_positive() {
        return;
    }
    let radius = radius.min(rect.height() / 2.0).min(rect.width() / 2.0);
    let steps = if radius > 9.0 { 8 } else { 4 };
    let mut mesh = Mesh::default();
    let shade = |y: f32| top.lerp_to_gamma(bottom, (y - rect.top()) / rect.height());
    mesh.colored_vertex(rect.center(), shade(rect.center().y));
    let inner = rect.shrink(radius);
    let corners = [
        (inner.right_top(), -0.25),
        (inner.right_bottom(), 0.0),
        (inner.left_bottom(), 0.25),
        (inner.left_top(), 0.5),
    ];
    for (center, turn) in corners {
        for i in 0..=steps {
            let angle = std::f32::consts::TAU * (turn + 0.25 * i as f32 / steps as f32);
            let p = center + radius * Vec2::angled(angle);
            mesh.colored_vertex(p, shade(p.y));
        }
    }
    let rim = mesh.vertices.len() as u32 - 1;
    for i in 0..rim {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % rim);
    }
    painter.add(Shape::mesh(mesh));
}
fn shadow_style(strength: f32) -> egui::Shadow {
    egui::Shadow {
        offset: [0, 10],
        blur: 34,
        spread: 0,
        color: Color32::from_black_alpha((255.0 * strength) as u8),
    }
}
/// Soft drop shadow under a floating surface.
pub fn shadow(painter: &egui::Painter, rect: Rect, radius: f32, strength: f32) {
    painter.add(shadow_style(strength).as_shape(rect, radius));
}
/// Coloured light that fades out sideways and downwards from a rounded top edge.
pub fn glow(painter: &egui::Painter, rect: Rect, color: Color32, strength: f32) {
    let lit = color.gamma_multiply(strength);
    let mut mesh = Mesh::default();
    for (x, amount) in [(0.0, 1.0), (0.45, 0.42), (1.0, 0.0)] {
        let x = rect.left() + rect.width() * x;
        mesh.colored_vertex(Pos2::new(x, rect.top()), lit.gamma_multiply(amount));
        mesh.colored_vertex(Pos2::new(x, rect.bottom()), Color32::TRANSPARENT);
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 2, i + 3);
    }
    painter.add(Shape::mesh(mesh));
}
/// Floating smoked glass: shadow, translucent body, light upper edge.
pub fn glass(painter: &egui::Painter, rect: Rect, radius: f32) {
    shadow(painter, rect, radius, 0.45);
    rounded(
        painter,
        rect,
        radius,
        Color32::from_rgba_unmultiplied(27, 34, 46, 246),
        Color32::from_rgba_unmultiplied(12, 16, 23, 250),
    );
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, Color32::from_white_alpha(20)),
        StrokeKind::Inside,
    );
    rim(painter, rect, radius);
}
/// The catch-light along the top of a surface.
pub fn rim(painter: &egui::Painter, rect: Rect, radius: f32) {
    let (left, right) = (rect.left() + radius, rect.right() - radius);
    if right <= left {
        return;
    }
    let line = Rect::from_min_max(
        Pos2::new(left, rect.top()),
        Pos2::new(right, rect.top() + 1.0),
    );
    let mut mesh = Mesh::default();
    for (x, alpha) in [(0.0, 10), (0.3, 70), (1.0, 8)] {
        let x = line.left() + line.width() * x;
        mesh.colored_vertex(Pos2::new(x, line.top()), Color32::from_white_alpha(alpha));
        mesh.colored_vertex(
            Pos2::new(x, line.bottom()),
            Color32::from_white_alpha(alpha),
        );
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 2, i + 3);
    }
    painter.add(Shape::mesh(mesh));
}
/// Feature ground inside a panel: a tile with a wash of light from the left.
pub fn plate(painter: &egui::Painter, rect: Rect) {
    tile(painter, rect, R_CARD);
    glow(painter, rect.shrink(3.0), INFO, 0.08);
}
/// Raised tile inside a panel.
pub fn tile(painter: &egui::Painter, rect: Rect, radius: f32) {
    rounded(
        painter,
        rect,
        radius,
        Color32::from_rgb(34, 43, 57),
        Color32::from_rgb(24, 31, 42),
    );
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, Color32::from_white_alpha(14)),
        StrokeKind::Inside,
    );
}
/// Frame for floating windows whose ground is painted by egui itself.
pub fn window_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(18, 23, 32, 250))
        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(26)))
        .corner_radius(R_PANEL)
        .inner_margin(egui::Margin::same(16))
        .shadow(shadow_style(0.6))
}
/// Raised card for grouped content.
pub fn card<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let ground = ui.painter().add(Shape::Noop);
    let result = egui::Frame::new()
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        });
    let rect = result.response.rect;
    ui.painter().set(
        ground,
        egui::epaint::RectShape::new(
            rect,
            R_CARD,
            Color32::from_rgb(26, 33, 45),
            Stroke::new(1.0_f32, Color32::from_white_alpha(14)),
            StrokeKind::Inside,
        ),
    );
    result
}
/// Section heading with room to breathe above it.
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(8.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    ui.painter().rect_filled(
        Rect::from_center_size(
            rect.left_center() + Vec2::new(1.5, 0.0),
            Vec2::new(3.0, 14.0),
        ),
        1.5,
        BRASS,
    );
    ui.painter().text(
        rect.left_center() + Vec2::new(11.0, 0.0),
        Align2::LEFT_CENTER,
        title,
        display(15.5),
        BRASS_BRIGHT,
    );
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
    let radius = rect.height() / 2.0;
    painter.rect_filled(rect, radius, INK);
    let mut fill = rect.shrink(1.5);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        fill.set_width((fill.width() * fraction).max(fill.height()));
        rounded(
            painter,
            fill,
            radius,
            color.lerp_to_gamma(Color32::WHITE, 0.14),
            color.lerp_to_gamma(INK, 0.30),
        );
    }
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, Color32::from_white_alpha(16)),
        StrokeKind::Inside,
    );
    if !text.is_empty() {
        for (offset, ink) in [
            // A dark outline keeps the words legible over any bar colour.
            (Vec2::new(-1.0, 0.0), Color32::from_black_alpha(170)),
            (Vec2::new(1.0, 0.0), Color32::from_black_alpha(170)),
            (Vec2::new(0.0, -1.0), Color32::from_black_alpha(170)),
            (Vec2::new(0.0, 1.0), Color32::from_black_alpha(200)),
            (Vec2::ZERO, Color32::WHITE),
        ] {
            painter.text(
                rect.center() + offset,
                Align2::CENTER_CENTER,
                text,
                bold(12.0),
                ink,
            );
        }
    }
}
/// A full-width menu entry with an icon.
pub fn menu_row(ui: &mut Ui, name: &str, label: &str) -> Response {
    let size = Vec2::new(ui.available_width(), 32.0);
    let sense = if ui.is_enabled() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let lit = enabled && (response.hovered() || response.has_focus());
    let p = ui.painter();
    if lit {
        p.rect_filled(rect, 8.0, Color32::from_white_alpha(18));
    }
    p.text(
        rect.left_center() + Vec2::new(18.0, 0.0),
        Align2::CENTER_CENTER,
        icon(name),
        icon_font(17.0),
        if lit { BRASS_BRIGHT } else { BRASS },
    );
    p.text(
        rect.left_center() + Vec2::new(36.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        bold(14.0),
        if enabled { PARCHMENT } else { MUTED },
    );
    response
}
/// Main call to action. Disabled buttons still explain themselves on hover.
pub fn primary_button(ui: &mut Ui, enabled: bool, label: &str) -> Response {
    primary_button_sized(ui, enabled, label, 120.0)
}
pub fn primary_button_sized(ui: &mut Ui, enabled: bool, label: &str, least: f32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), bold(14.5), PARCHMENT);
    let size = Vec2::new((galley.size().x + 34.0).max(least), 36.0);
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
        let hot = response.hovered() || response.has_focus();
        let (top, bottom, text) = if !enabled {
            (RAISED, PANEL, Color32::from_rgb(112, 124, 140))
        } else if response.is_pointer_button_down_on() {
            (EMBER, BRASS, ON_ACCENT)
        } else if hot {
            (Color32::from_rgb(255, 190, 132), BRASS, ON_ACCENT)
        } else {
            (BRASS, EMBER, ON_ACCENT)
        };
        if enabled {
            let light = egui::Shadow {
                offset: [0, 4],
                blur: if hot { 22 } else { 14 },
                spread: 0,
                color: EMBER.gamma_multiply(if hot { 0.55 } else { 0.32 }),
            };
            ui.painter().add(light.as_shape(rect, R + 2.0));
        }
        rounded(ui.painter(), rect, R + 2.0, top, bottom);
        ui.painter().rect_stroke(
            rect,
            R + 2.0,
            Stroke::new(
                1.0_f32,
                Color32::from_white_alpha(if enabled { 60 } else { 12 }),
            ),
            StrokeKind::Inside,
        );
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
