//! Building blocks for the ministry screens: page headers, ledgers, gauges,
//! drawers, trend and seat charts. Everything draws in the shared theme.
use crate::material;
use crate::theme::{self, BAD, BRASS, BRASS_BRIGHT, BRASS_DIM, INFO, INK, LINE, MUTED, PARCHMENT};
use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Rect, Response, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};

use sim_core::{DaySpan, DecisionRoute, GovernmentDefinition};

pub const TEXT: Color32 = Color32::from_rgb(212, 206, 194);

fn group_digits(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
/// Exact money in full and in dollars: 83276 (m) -> "83,276M", or "US$83,276M" where other
/// sums are in the player's money.
pub fn exact(millions: impl Into<i128>) -> String {
    let millions = millions.into();
    format!(
        "{}{}{}M",
        if millions < 0 { "-" } else { "" },
        crate::sums::mark(),
        group_digits(&millions.unsigned_abs().to_string())
    )
}
/// Exact count with thousands separators.
pub fn count(value: impl Into<i128>) -> String {
    let value = value.into();
    format!(
        "{}{}",
        if value < 0 { "-" } else { "" },
        group_digits(&value.unsigned_abs().to_string())
    )
}
/// Compact people: 58892514 -> "58.9M".
pub fn people(value: u64) -> String {
    match value {
        1_000_000_000.. => format!("{:.2}B", value as f64 / 1e9),
        1_000_000.. => format!("{:.1}M", value as f64 / 1e6),
        10_000.. => format!("{:.0}K", value as f64 / 1e3),
        _ => count(value),
    }
}
/// Money with an explicit sign and full digits, for changes.
pub fn signed_money(millions: i64) -> String {
    if millions > 0 {
        format!("+{}", theme::money(millions))
    } else {
        theme::money(millions)
    }
}
/// Make figures inside a sentence readable without losing a digit:
/// "paid 83276m of 120000m" -> "paid 83,276M of 120,000M".
pub fn tidy(text: impl Into<String>) -> String {
    let text = theme::told(&text.into());
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        let previous = i.checked_sub(1).map(|p| chars[p]);
        if !chars[i].is_ascii_digit()
            || previous.is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '#' | '_' | '@'))
        {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        let whole: String = chars[start..i].iter().collect();
        let mut decimals = String::new();
        if chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(char::is_ascii_digit) {
            decimals.push('.');
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                decimals.push(chars[i]);
                i += 1;
            }
        }
        let money = chars.get(i) == Some(&'m')
            && chars
                .get(i + 1)
                .is_none_or(|c| !c.is_alphanumeric() && *c != '_');
        let identifier = chars
            .get(i)
            .is_some_and(|c| c.is_alphabetic() || matches!(c, '_' | '@'));
        if money
            && decimals.is_empty()
            && !crate::sums::mark().is_empty()
            && let Ok(millions) = whole.parse()
        {
            out.push_str(&theme::money(millions));
            i += 1;
            continue;
        }
        if money || (whole.len() >= 5 && !identifier) {
            out.push_str(&group_digits(&whole));
        } else {
            out.push_str(&whole);
        }
        out.push_str(&decimals);
        if money {
            out.push('M');
            i += 1;
        }
    }
    out
}

/// Text helpers shared by every ministry panel.
pub trait Prose {
    /// Ordinary sentence with readable figures.
    fn line(&mut self, text: impl Into<String>) -> Response;
    /// Footnote: one muted line, clipped until the player opens it.
    fn fine(&mut self, text: impl Into<String>) -> Response;
    /// Emphasised lead-in.
    fn lead(&mut self, text: impl Into<String>) -> Response;
}
impl Prose for Ui {
    fn line(&mut self, text: impl Into<String>) -> Response {
        self.label(RichText::new(tidy(text)).color(TEXT))
    }
    fn lead(&mut self, text: impl Into<String>) -> Response {
        self.label(
            RichText::new(tidy(text))
                .font(theme::bold(15.0))
                .color(PARCHMENT),
        )
    }
    fn fine(&mut self, text: impl Into<String>) -> Response {
        let text = tidy(text);
        let id = self.id().with(("footnote", &text));
        let mut open = self.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        let response = self
            .horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(theme::icon_text("info", 13.0, BRASS_DIM));
                let label = egui::Label::new(
                    RichText::new(&text)
                        .font(theme::body(12.5))
                        .color(theme::MUTED),
                )
                .sense(Sense::click());
                ui.add(if open { label.wrap() } else { label.truncate() })
            })
            .inner;
        if response.clicked() {
            open = !open;
            self.data_mut(|d| d.insert_temp(id, open));
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// Paint one line of text, clipped with an ellipsis at `width`.
pub fn clipped(
    ui: &Ui,
    at: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(8.0));
    let galley = ui.painter().layout_job(job);
    let rect = align.anchor_size(at, galley.size());
    ui.painter().galley(rect.min, galley, color);
    rect
}

/// Standing line under the panel title. The panel header already names the screen.
pub fn page(ui: &mut Ui, icon: &str, title: &str, subtitle: &str) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, title));
    ui.painter().text(
        rect.left_center() + Vec2::new(9.0, 0.0),
        Align2::CENTER_CENTER,
        theme::icon(icon),
        theme::icon_font(15.0),
        MUTED,
    );
    clipped(
        ui,
        rect.left_center() + Vec2::new(24.0, 0.0),
        Align2::LEFT_CENTER,
        if subtitle.is_empty() { title } else { subtitle },
        theme::body(14.0),
        TEXT,
        rect.width() - 26.0,
    );
}

/// Section heading inside a screen.
pub fn heading(ui: &mut Ui, title: impl Into<String>) -> Rect {
    let at = ui.cursor().min;
    theme::section(ui, &tidy(title));
    Rect::from_min_size(at, Vec2::new(ui.available_width(), 30.0))
}

/// Equal-width cells that wrap onto more rows on narrow panels.
pub fn cells<R>(
    ui: &mut Ui,
    count: usize,
    min_width: f32,
    mut cell: impl FnMut(&mut Ui, usize) -> R,
) {
    let gap = ui.spacing().item_spacing.x;
    let mut columns = (((ui.available_width() + gap) / (min_width + gap)).floor() as usize)
        .clamp(1, count.max(1));
    // Two rows of two look better than a lone fourth cell.
    if count == 4 && columns == 3 {
        columns = 2;
    }
    for row in 0..count.div_ceil(columns) {
        ui.columns(columns, |uis| {
            for (ui, index) in uis.iter_mut().zip(row * columns..count) {
                cell(ui, index);
            }
        });
    }
}

/// One headline figure in a sunken tile.
pub fn figure(ui: &mut Ui, icon: &str, value: &str, caption: &str, color: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{caption}: {value}"))
    });
    if ui.is_rect_visible(rect) {
        material::well(ui.painter(), rect);
        ui.painter().text(
            rect.left_center() + Vec2::new(21.0, 0.0),
            Align2::CENTER_CENTER,
            theme::icon(icon),
            theme::icon_font(21.0),
            BRASS,
        );
        let width = rect.width() - 46.0;
        clipped(
            ui,
            rect.left_center() + Vec2::new(40.0, -8.0),
            Align2::LEFT_CENTER,
            value,
            theme::bold(18.0),
            color,
            width,
        );
        clipped(
            ui,
            rect.left_center() + Vec2::new(40.0, 11.0),
            Align2::LEFT_CENTER,
            caption,
            theme::body(12.0),
            MUTED,
            width,
        );
    }
    response
}

/// Ledger row: name left, figure right, thin rule between rows.
pub fn entry(ui: &mut Ui, label: &str, value: impl Into<String>, color: Color32) -> Response {
    let value = value.into();
    let galley = ui
        .painter()
        .layout_no_wrap(value.clone(), theme::bold(14.5), color);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 21.0), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{label}: {value}"))
    });
    if ui.is_rect_visible(rect) {
        // Alternating lines, as on ruled paper; the tint is fixed to the page.
        let pitch = rect.height() + ui.spacing().item_spacing.y;
        let row = ((rect.top() - ui.min_rect().top()) / pitch).round() as i64;
        if row % 2 == 0 {
            ui.painter().rect_filled(
                rect.expand2(Vec2::new(5.0, ui.spacing().item_spacing.y / 2.0)),
                0.0,
                Color32::from_white_alpha(7),
            );
        }
        let room = rect.width() - galley.size().x - 12.0;
        clipped(
            ui,
            rect.left_center(),
            Align2::LEFT_CENTER,
            label,
            theme::body(14.0),
            TEXT,
            room,
        );
        ui.painter().galley(
            Pos2::new(
                rect.right() - galley.size().x,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            color,
        );
    }
    response
}
/// Ledger row holding a longer value that may wrap under its label.
pub fn fact(ui: &mut Ui, label: &str, value: impl Into<String>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(label).color(MUTED));
        ui.label(RichText::new(tidy(value)).color(PARCHMENT));
    });
}

/// Named 0–100 score with an optional line it has to clear.
pub fn gauge(
    ui: &mut Ui,
    label: &str,
    value: i32,
    required: Option<i32>,
    color: Color32,
) -> Response {
    let text = required.filter(|r| *r > 0).map_or_else(
        || format!("{value}"),
        |required| format!("{value} / {required} needed"),
    );
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{label}: {text}"))
    });
    if ui.is_rect_visible(rect) {
        let value_rect = ui.painter().text(
            rect.right_top(),
            Align2::RIGHT_TOP,
            &text,
            theme::bold(14.0),
            color,
        );
        clipped(
            ui,
            rect.left_top(),
            Align2::LEFT_TOP,
            label,
            theme::body(14.0),
            TEXT,
            rect.width() - value_rect.width() - 10.0,
        );
        let track = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + 21.0), rect.max);
        theme::paint_meter(ui.painter(), track, value as f32 / 100.0, color, "");
        if let Some(required) = required.filter(|r| *r > 0) {
            let x = track.left() + track.width() * (required as f32 / 100.0).clamp(0.0, 1.0);
            ui.painter().vline(
                x,
                egui::Rangef::new(track.top() - 3.0, track.bottom() + 1.0),
                Stroke::new(2.0_f32, PARCHMENT),
            );
            ui.painter().add(Shape::convex_polygon(
                vec![
                    Pos2::new(x - 4.0, track.top() - 6.0),
                    Pos2::new(x + 4.0, track.top() - 6.0),
                    Pos2::new(x, track.top() - 1.0),
                ],
                PARCHMENT,
                Stroke::NONE,
            ));
        }
    }
    response
}

/// Tinted notice with an icon. Used for warnings and good news alike.
pub fn callout(ui: &mut Ui, color: Color32, text: impl Into<String>) -> Response {
    let icon = if color == theme::GOOD {
        "check"
    } else if color == INFO {
        "info"
    } else {
        "warning"
    };
    let text = tidy(text);
    let shown = egui::Frame::new()
        .fill(INK.lerp_to_gamma(color, 0.13))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.35)))
        .inner_margin(egui::Margin {
            left: 12,
            right: 9,
            top: 5,
            bottom: 5,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.label(theme::icon_text(icon, 16.0, color));
                ui.add(egui::Label::new(RichText::new(text).color(PARCHMENT)).wrap());
            });
        })
        .response;
    ui.painter().rect_filled(
        Rect::from_min_size(shown.rect.min, Vec2::new(3.0, shown.rect.height())),
        0.0,
        color,
    );
    shown
}

/// Small coloured tag.
pub fn pill(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::bold(12.0), color);
    let (rect, response) =
        ui.allocate_exact_size(galley.size() + Vec2::new(14.0, 5.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 1.0, color.gamma_multiply(0.14));
    ui.painter().rect_stroke(
        rect,
        1.0,
        Stroke::new(1.0_f32, color.gamma_multiply(0.55)),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}
/// Toggle chip used by filters and segmented choices.
pub fn chip(ui: &mut Ui, on: bool, icon: &str, text: &str) -> Response {
    let color = if on { BRASS_BRIGHT } else { PARCHMENT };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::bold(13.0), color);
    let lead = if icon.is_empty() { 0.0 } else { 19.0 };
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(galley.size().x + 20.0 + lead, 25.0),
        Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, text)
    });
    let state = material::State::of(&response, true).on(on);
    material::button(ui.painter(), rect, material::Tone::Plain, state);
    if !icon.is_empty() {
        ui.painter().text(
            rect.left_center() + Vec2::new(17.0, 0.0),
            Align2::CENTER_CENTER,
            theme::icon(icon),
            theme::icon_font(14.0),
            color,
        );
    }
    let at = Pos2::new(
        rect.left() + 10.0 + lead,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(at, galley, color);
    response
}

/// Collapsible section with a full-width header bar.
pub struct Drawer {
    title: String,
    icon: Option<&'static str>,
    aside: Option<(String, Color32)>,
    id: Option<egui::Id>,
    default_open: bool,
    open: Option<bool>,
}
pub struct DrawerResponse<R> {
    pub header_response: Response,
    pub body_returned: Option<R>,
}
impl Drawer {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: tidy(title),
            icon: None,
            aside: None,
            id: None,
            default_open: false,
            open: None,
        }
    }
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Short figure on the right of the header, readable while closed.
    pub fn aside(mut self, text: impl Into<String>, color: Color32) -> Self {
        self.aside = Some((text.into(), color));
        self
    }
    pub fn id_salt(mut self, salt: impl std::hash::Hash) -> Self {
        self.id = Some(egui::Id::new(salt));
        self
    }
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    pub fn open(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> DrawerResponse<R> {
        let id = ui.make_persistent_id(self.id.unwrap_or_else(|| egui::Id::new(&self.title)));
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            id,
            self.default_open || expanded(),
        );
        if let Some(open) = self.open {
            state.set_open(open);
        }
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
        let header = ui.interact(rect, id.with("header"), Sense::click());
        if header.clicked() {
            state.toggle(ui);
        }
        let open = state.is_open();
        header.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::CollapsingHeader,
                ui.is_enabled(),
                open,
                &self.title,
            )
        });
        if ui.is_rect_visible(rect) {
            let lit = header.hovered() || header.has_focus();
            material::header(ui.painter(), rect, lit);
            let color = if open || lit { BRASS_BRIGHT } else { PARCHMENT };
            ui.painter().text(
                rect.left_center() + Vec2::new(14.0, 0.0),
                Align2::CENTER_CENTER,
                theme::icon(if open { "caret_down" } else { "caret_right" }),
                theme::icon_font(12.0),
                BRASS,
            );
            let mut left = 27.0;
            if let Some(icon) = self.icon {
                ui.painter().text(
                    rect.left_center() + Vec2::new(35.0, 0.0),
                    Align2::CENTER_CENTER,
                    theme::icon(icon),
                    theme::icon_font(15.0),
                    color,
                );
                left = 50.0;
            }
            let mut right = 10.0;
            if let Some((text, color)) = &self.aside {
                let text = ui.painter().text(
                    rect.right_center() - Vec2::new(10.0, 0.0),
                    Align2::RIGHT_CENTER,
                    text,
                    theme::bold(13.5),
                    *color,
                );
                right += text.width() + 10.0;
            }
            clipped(
                ui,
                rect.left_center() + Vec2::new(left, 0.0),
                Align2::LEFT_CENTER,
                &self.title,
                theme::display(15.5),
                color,
                rect.width() - left - right,
            );
        }
        let body = state.show_body_unindented(ui, |ui| {
            egui::Frame::new()
                .fill(theme::PANEL)
                .stroke(Stroke::new(1.0_f32, material::SEAM))
                .corner_radius(theme::R)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    body(ui)
                })
                .inner
        });
        DrawerResponse {
            header_response: header,
            body_returned: body.map(|b| b.inner),
        }
    }
}

/// A prioritised problem or opportunity with one way to act on it.
pub fn advice(
    ui: &mut Ui,
    color: Color32,
    icon: &str,
    title: &str,
    text: &str,
    actions: &[&str],
) -> Option<usize> {
    let mut clicked = None;
    let shown = egui::Frame::new()
        .fill(Color32::from_rgb(19, 25, 37))
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin {
            left: 14,
            right: 10,
            top: 8,
            bottom: 9,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 11.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                material::well(ui.painter(), rect);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    theme::icon(icon),
                    theme::icon_font(19.0),
                    color,
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(
                        RichText::new(title)
                            .font(theme::bold(16.0))
                            .color(PARCHMENT),
                    );
                    ui.label(RichText::new(tidy(text)).color(TEXT));
                    if !actions.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for (index, action) in actions.iter().enumerate() {
                                if ui.button(*action).clicked() {
                                    clicked = Some(index);
                                }
                            }
                        });
                    }
                });
            });
        });
    let rect = shown.response.rect;
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
        0.0,
        color,
    );
    clicked
}

/// Progress of dated work: title, bar, dates.
pub fn progress(ui: &mut Ui, icon: &str, title: &str, note: &str, fraction: f32, color: Color32) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::ProgressIndicator,
            true,
            format!("{title}: {note}"),
        )
    });
    if !ui.is_rect_visible(rect) {
        return;
    }
    ui.painter().text(
        rect.left_center() + Vec2::new(14.0, 0.0),
        Align2::CENTER_CENTER,
        theme::icon(icon),
        theme::icon_font(20.0),
        BRASS,
    );
    let left = rect.left() + 34.0;
    let note_rect = ui.painter().text(
        Pos2::new(rect.right(), rect.top() + 11.0),
        Align2::RIGHT_CENTER,
        note,
        theme::body(12.5),
        MUTED,
    );
    clipped(
        ui,
        Pos2::new(left, rect.top() + 11.0),
        Align2::LEFT_CENTER,
        title,
        theme::bold(14.5),
        PARCHMENT,
        note_rect.left() - left - 10.0,
    );
    theme::paint_meter(
        ui.painter(),
        Rect::from_min_max(
            Pos2::new(left, rect.top() + 24.0),
            Pos2::new(rect.right(), rect.top() + 38.0),
        ),
        fraction,
        color,
        "",
    );
}

/// Time series of a 0–100 score with a target line and hover readout.
pub fn score_trend(ui: &mut Ui, points: &[(u32, i32)], target: i32, color: Color32) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 138.0), Sense::hover());
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(34.0, 8.0),
        rect.max - Vec2::new(10.0, 22.0),
    );
    let painter = ui.painter();
    material::well(painter, rect);
    let y = |value: f32| plot.bottom() - value / 100.0 * plot.height();
    for tick in [0, 25, 50, 75, 100] {
        painter.hline(
            plot.x_range(),
            y(tick as f32),
            Stroke::new(1.0_f32, LINE.gamma_multiply(0.45)),
        );
        if tick % 50 == 0 {
            painter.text(
                Pos2::new(plot.left() - 6.0, y(tick as f32)),
                Align2::RIGHT_CENTER,
                tick,
                theme::body(11.5),
                MUTED,
            );
        }
    }
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        painter.text(
            plot.center(),
            Align2::CENTER_CENTER,
            "The first monthly poll has not been published yet.",
            theme::body(13.5),
            MUTED,
        );
        return;
    };
    let span = last.0.saturating_sub(first.0).max(1) as f32;
    let at = |day: u32, value: i32| {
        Pos2::new(
            plot.left() + (day - first.0) as f32 / span * plot.width(),
            y(value as f32),
        )
    };
    let line: Vec<_> = points.iter().map(|(d, v)| at(*d, *v)).collect();
    if line.len() > 1 {
        let mut fill = egui::epaint::Mesh::default();
        for (index, point) in line.iter().enumerate() {
            fill.colored_vertex(*point, color.gamma_multiply(0.42));
            fill.colored_vertex(
                Pos2::new(point.x, plot.bottom()),
                color.gamma_multiply(0.04),
            );
            if index > 0 {
                let n = index as u32 * 2;
                fill.add_triangle(n - 2, n - 1, n);
                fill.add_triangle(n - 1, n + 1, n);
            }
        }
        painter.add(Shape::mesh(fill));
        painter.add(Shape::line(line.clone(), Stroke::new(2.0_f32, color)));
    }
    painter.extend(Shape::dashed_line(
        &[
            Pos2::new(plot.left(), y(target as f32)),
            Pos2::new(plot.right(), y(target as f32)),
        ],
        Stroke::new(1.0_f32, BRASS),
        5.0,
        4.0,
    ));
    painter.circle_filled(*line.last().expect("points"), 3.5, color);
    for (day, align, x) in [
        (first.0, Align2::LEFT_BOTTOM, plot.left()),
        (last.0, Align2::RIGHT_BOTTOM, plot.right()),
    ] {
        if align == Align2::RIGHT_BOTTOM && first.0 == last.0 {
            continue;
        }
        painter.text(
            Pos2::new(x, rect.bottom() - 5.0),
            align,
            month(day),
            theme::body(11.5),
            MUTED,
        );
    }
    if let Some(pointer) = response.hover_pos()
        && let Some((day, value)) = points
            .iter()
            .min_by_key(|(day, _)| (at(*day, 0).x - pointer.x).abs() as i32)
    {
        let point = at(*day, *value);
        painter.vline(
            point.x,
            plot.y_range(),
            Stroke::new(1.0_f32, PARCHMENT.gamma_multiply(0.6)),
        );
        painter.circle(point, 4.5, INK, Stroke::new(2.0_f32, color));
        response.on_hover_text(format!("{} · {value}%", month(*day)));
    }
}
/// "Mar 2001"
pub fn month(day: u32) -> String {
    let long = theme::long_date(sim_core::CampaignDay::new(day));
    let mut parts = long.split(' ').skip(1);
    let name = parts.next().unwrap_or_default();
    format!(
        "{} {}",
        &name[..name.len().min(3)],
        parts.next().unwrap_or_default()
    )
}

/// Two opposing flows as bars on one scale.
pub fn versus(ui: &mut Ui, rows: &[(&str, i64, Color32)]) {
    let scale = rows.iter().map(|(_, v, _)| *v).max().unwrap_or(1).max(1) as f32;
    for (label, value, color) in rows {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Label,
                true,
                format!("{label}: {}", exact(*value)),
            )
        });
        ui.painter().text(
            rect.left_center(),
            Align2::LEFT_CENTER,
            label,
            theme::body(14.0),
            TEXT,
        );
        let figure = 78.0;
        let track = Rect::from_min_max(
            Pos2::new(rect.left() + 84.0, rect.top() + 3.0),
            Pos2::new(rect.right() - figure, rect.bottom() - 3.0),
        );
        theme::paint_meter(ui.painter(), track, *value as f32 / scale, *color, "");
        ui.painter().text(
            rect.right_center(),
            Align2::RIGHT_CENTER,
            theme::money(*value),
            theme::bold(15.0),
            *color,
        );
        response.on_hover_text(exact(*value));
    }
}

/// One party's block of seats.
pub struct Bench {
    pub name: String,
    pub color: Color32,
    pub seats: u32,
    pub governing: bool,
}
/// Seats as rows of dots around a half circle, parties in order from the left.
pub fn hemicycle(ui: &mut Ui, benches: &[Bench], majority: u32) {
    let total: u32 = benches.iter().map(|b| b.seats).sum();
    if total == 0 {
        return;
    }
    let width = ui.available_width().min(460.0);
    let height = width * 0.5 + 12.0;
    let (outer, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    if !ui.is_rect_visible(outer) {
        return;
    }
    let origin = Pos2::new(outer.center().x, outer.bottom() - 10.0);
    let radius = width / 2.0 - 10.0;
    let rows = 5;
    let radii: Vec<f32> = (0..rows)
        .map(|row| radius * (0.46 + 0.54 * row as f32 / (rows - 1) as f32))
        .collect();
    // Seats per row follow row length; the outer row takes the remainder.
    let length: f32 = radii.iter().sum();
    let mut counts: Vec<u32> = radii
        .iter()
        .map(|r| (total as f32 * r / length).round() as u32)
        .collect();
    let given: u32 = counts[..rows - 1].iter().sum();
    counts[rows - 1] = total.saturating_sub(given);
    let mut seats = Vec::with_capacity(total as usize);
    for (radius, count) in radii.iter().zip(&counts) {
        for index in 0..*count {
            let angle =
                std::f32::consts::PI * (1.0 - (index as f32 + 0.5) / (*count).max(1) as f32);
            seats.push((
                angle,
                origin + Vec2::new(angle.cos() * radius, -angle.sin() * radius),
            ));
        }
    }
    seats.sort_by(|a, b| b.0.total_cmp(&a.0));
    let dot = (radius * 0.54 / (rows - 1) as f32 * 0.42).clamp(3.0, 9.0);
    let mut seat = seats.iter();
    let hover = ui.input(|i| i.pointer.hover_pos());
    let mut hovered = None;
    for bench in benches {
        for _ in 0..bench.seats {
            let Some((_, at)) = seat.next() else { break };
            if bench.governing {
                ui.painter().circle_filled(*at, dot + 1.8, BRASS_BRIGHT);
                ui.painter().circle_filled(*at, dot + 0.6, INK);
            }
            ui.painter().circle_filled(
                *at,
                if bench.governing { dot - 0.4 } else { dot },
                bench.color,
            );
            if hover.is_some_and(|p| p.distance(*at) < dot + 2.0) {
                hovered = Some(bench);
            }
        }
    }
    let governing: u32 = benches
        .iter()
        .filter(|b| b.governing)
        .map(|b| b.seats)
        .sum();
    let color = if governing >= majority {
        theme::GOOD
    } else {
        BAD
    };
    // Who governs is not public for every country.
    if governing > 0 {
        ui.painter().text(
            origin - Vec2::new(0.0, radius * 0.16),
            Align2::CENTER_CENTER,
            format!("{governing}"),
            theme::display(34.0),
            color,
        );
    }
    ui.painter().text(
        origin + Vec2::new(0.0, 2.0),
        Align2::CENTER_CENTER,
        if governing == 0 {
            format!("majority {majority}")
        } else if governing >= majority {
            format!("government seats · majority {majority}")
        } else {
            format!("government seats · {} short", majority - governing)
        },
        theme::body(12.5),
        MUTED,
    );
    if let Some(bench) = hovered {
        ui.interact(outer, ui.id().with("hemicycle"), Sense::hover())
            .on_hover_text(format!("{} · {} seats", bench.name, bench.seats));
    }
}
/// Party colour from its ideology, kept distinct inside one chamber.
pub fn party_colors(ideologies: &[&str]) -> Vec<Color32> {
    const SPARE: [Color32; 6] = [
        Color32::from_rgb(143, 124, 196),
        Color32::from_rgb(92, 168, 160),
        Color32::from_rgb(196, 128, 84),
        Color32::from_rgb(170, 178, 188),
        Color32::from_rgb(190, 110, 150),
        Color32::from_rgb(128, 150, 92),
    ];
    let mut used: Vec<Color32> = Vec::new();
    for ideology in ideologies {
        let i = ideology.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| i.contains(w));
        let first = if has(&["communis", "marx", "lenin", "maois"]) {
            Color32::from_rgb(176, 44, 44)
        } else if has(&["social", "labour", "left", "worker"]) {
            Color32::from_rgb(214, 86, 84)
        } else if has(&["green", "ecolog", "environment"]) {
            Color32::from_rgb(104, 168, 88)
        } else if has(&["liberal", "centr", "radical"]) {
            Color32::from_rgb(222, 180, 74)
        } else if has(&["conserv", "christian", "right", "republican"]) {
            Color32::from_rgb(82, 132, 206)
        } else if has(&["national", "popul", "patriot"]) {
            Color32::from_rgb(120, 96, 164)
        } else if has(&["islam", "relig", "cleric"]) {
            Color32::from_rgb(74, 150, 112)
        } else {
            SPARE[3]
        };
        let color = std::iter::once(first)
            .chain(SPARE)
            .find(|c| !used.contains(c))
            .unwrap_or(first);
        used.push(color);
    }
    used
}

/// Icon for a household or social group.
pub fn group_icon(id: &str) -> &'static str {
    match id {
        "workers" => "factory",
        "public" => "medic",
        "vulnerable" => "heart",
        "owners" => "house",
        _ => "people",
    }
}
/// Icon for a policy programme.
pub fn policy_icon(id: &str) -> &'static str {
    match id {
        "income_tax" => "coins",
        "services" => "buildings",
        "welfare" => "heart",
        "energy" => "lightning",
        "agriculture" => "grains",
        "administration" => "graduation",
        "coalition" => "handshake",
        id if id.starts_with("retire_") => "minus",
        id if id.starts_with("industry_") => "factory",
        _ => "scroll",
    }
}

/// Short in-game name for a programme; the content name covers anything new.
pub fn policy_name(content: &sim_core::Content, id: &sim_core::PolicyId) -> String {
    match id.as_str() {
        "income_tax" => "Income tax".into(),
        "services" => "Public services".into(),
        "welfare" => "Welfare".into(),
        "energy" => "Energy programme".into(),
        "agriculture" => "Food programme".into(),
        "administration" => "Civil service reform".into(),
        "coalition" => "Coalition talks".into(),
        other => content
            .policy(id)
            .map_or(other, |policy| policy.name.as_str())
            .replace(" · capacity investment", "")
            .replace(" · retire added capacity", " · retire"),
    }
}
/// Support score against the line it has to clear.
pub fn backing_gauge(ui: &mut Ui, label: &str, value: i32, needed: i32) -> Response {
    let color = if value < needed {
        BAD
    } else if value < needed + 8 {
        theme::WARN
    } else {
        theme::GOOD
    };
    gauge(ui, label, value, Some(needed), color)
}

/// Score you have against the score a decision asks for; nothing if it asks none.
pub fn requirement(ui: &mut Ui, label: &str, have: i32, need: i32) {
    if need > 0 {
        gauge(
            ui,
            label,
            have,
            Some(need),
            if have < need { BAD } else { theme::GOOD },
        );
    }
}
/// Points lost if a decision goes ahead, skipping those that do not move.
pub fn price(ui: &mut Ui, costs: &[(&str, i32)]) {
    for (label, cost) in costs.iter().filter(|(_, cost)| *cost != 0) {
        entry(ui, label, format!("-{cost}"), BAD);
    }
}
/// Institution names as the player reads them.
pub fn institution_name(name: &str) -> String {
    let name = name.strip_prefix("Modeled ").unwrap_or(name);
    let name = name.split(" · ").next().unwrap_or(name);
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
/// Generated candidates carry a scenario key; show what sets them apart.
pub fn candidate_name(name: &str) -> String {
    let Some(generated) = name.strip_prefix("Generated ") else {
        return name.to_owned();
    };
    let words: Vec<_> = generated.split(' ').collect();
    institution_name(&words[words.len().saturating_sub(2)..].join(" "))
}
/// Office notes that say again what the page of the decision already shows.
const FINE_PRINT: [&str; 15] = [
    "Administration remains spent",
    "Administration and ",
    "Administration, completed",
    "administration remains spent",
    "administration costs remain spent",
    "administration and interval remain",
    "administration and the ",
    "administration and preparation",
    "cooldown remains in force",
    "will be rechecked",
    "Withdrawal/refusal",
    "Withdrawal or refusal",
    "Cancellation/refusal",
    "not a certified",
    "This scenario does not model",
];
/// "2002-07-10" as "10 July 2002", and no file numbers.
fn plain_figures(text: &str) -> String {
    const MONTHS: [&str; 12] = [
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
    let date = |word: &str| {
        let mut parts = word.split('-');
        let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || (year.len(), month.len(), day.len()) != (4, 2, 2) {
            return None;
        }
        let month = MONTHS.get(month.parse::<usize>().ok()?.checked_sub(1)?)?;
        let (year, day) = (year.parse::<u32>().ok()?, day.parse::<u32>().ok()?);
        Some(format!("{day} {month} {year}"))
    };
    let mut out: Vec<String> = vec![];
    for word in text.split(' ') {
        let core = word.trim_end_matches(['.', ',', ';', ':', ')']);
        let tail = &word[core.len()..];
        let number = core.strip_prefix('#');
        if number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            match out.last_mut() {
                Some(last) => last.push_str(tail),
                None => out.push(word.into()),
            }
        } else if let Some(date) = date(core) {
            out.push(date + tail);
        } else {
            out.push(word.into());
        }
    }
    out.join(" ")
}
/// "OnePartyState" as "one party state".
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push(' ');
        }
        out.extend(c.to_lowercase());
    }
    out
}
/// The state's own records are written for the file. Say them as news.
fn plain_record(text: &str) -> String {
    let between = |from: &str, to: &str| {
        let (_, rest) = text.split_once(from)?;
        rest.split_once(to).map(|(inner, _)| inner)
    };
    if text.contains(" constitutional request #") && text.contains(". Paid ") {
        let target = spaced(between(": ", ". Paid ").unwrap_or("new"));
        let how = if text.starts_with("CONTESTED") {
            "A new constitution is being pushed through against the old rules"
        } else {
            "A new constitution is on the table"
        };
        let paid = between(". Paid ", "m,").unwrap_or("0");
        let day = between("Decision ", ";").unwrap_or("the day of the vote");
        return plain_figures(&format!(
            "{how}: {target} rule. Preparing it costs {paid}m. The decision falls on {day}."
        ));
    }
    if text.starts_with("Withdrew constitutional request") {
        return "You drop the new constitution. The money set aside comes back; the work on it was for nothing.".into();
    }
    if text.starts_with("Constitutional request #") {
        let reason = between("refused at decision: ", ". Released").unwrap_or("no majority");
        return format!("The new constitution fails: {reason}.");
    }
    if let Some((from, to)) = between(" constitution enacted: ", ". Government")
        .and_then(|change| change.split_once(" to "))
    {
        return format!(
            "The new constitution is in force. {} rule gives way to {} rule.",
            institution_name(&spaced(from)),
            spaced(to)
        );
    }
    for (start, plain) in [
        (
            "Successor cabinet ended prior ministerial terms",
            "The old ministers leave with the old government. You can appoint new ones.",
        ),
        (
            "Successor cabinet closed the previous cabinet's",
            "The new cabinet is not bound by the old one's promises, but people remember the broken ones.",
        ),
        (
            "Successor cabinet superseded pending regional offers",
            "Offers to the regions lapse with the old cabinet. Agreements already made still hold.",
        ),
        (
            "Successor cabinet superseded the pending territorial",
            "The reform of regional powers lapses with the old cabinet. Rights already granted still hold.",
        ),
    ] {
        if text.starts_with(start) {
            return plain.into();
        }
    }
    let kept: Vec<&str> = text
        .split_inclusive(". ")
        .enumerate()
        .filter(|(i, part)| *i == 0 || !FINE_PRINT.iter().any(|note| part.contains(note)))
        .map(|(_, part)| part)
        .collect();
    plain_figures(kept.concat().trim_end())
}
/// Chronicle text opens with a policy key in places; give it its proper name.
pub fn event_text(text: &str) -> String {
    let text = &plain_record(&plain_rules(text));

    if text.starts_with("Welcome. Review supply gaps") {
        return "You take office. In five years the country will judge you: meet at least 90% of food and energy needs, hold approval at 50% or more, leave no bills unpaid and keep debt below a year of opening GDP.".into();
    }
    let (first, rest) = text.split_once(' ').unwrap_or((text, ""));
    let name = match first {
        "income_tax" => "Income tax",
        "services" => "Public services",
        "welfare" => "Welfare",
        "energy" => "The energy programme",
        "agriculture" => "The food programme",
        "administration" => "Civil service reform",
        "coalition" => "Coalition talks",
        _ => return tidy(text),
    };
    tidy(format!("{name} {rest}"))
}
const ROUTES: [(DecisionRoute, &str); 6] = [
    (DecisionRoute::Legislature, "The legislature decides"),
    (DecisionRoute::PartyCouncil, "The party leadership decides"),
    (DecisionRoute::RoyalDecree, "You decide by royal decree"),
    (
        DecisionRoute::ReligiousCouncil,
        "The religious council decides",
    ),
    (
        DecisionRoute::MilitaryCouncil,
        "The military council decides",
    ),
    (DecisionRoute::ExecutiveDecree, "You decide by decree"),
];
/// Who decides, in a few words.
pub fn decided_by(route: &DecisionRoute) -> &'static str {
    ROUTES
        .iter()
        .find(|(known, _)| known == route)
        .map_or("The government decides", |(_, who)| who)
}
/// Who must agree to a decision and how long that takes, as a person would say it.
pub fn decision_rules(rules: &GovernmentDefinition) -> String {
    let who = decided_by(&rules.route);
    let days = rules.consent_days.units();
    let wait = match days {
        0 => "It takes effect at once.".to_owned(),
        1 => "A decision takes 1 day.".to_owned(),
        _ => format!("A decision takes {days} days."),
    };
    let mut needed = vec![];
    if rules.threshold > 0 {
        needed.push(format!(
            "{}% of {}",
            rules.threshold,
            if rules.route == DecisionRoute::Legislature {
                "the legislature"
            } else {
                "the elite"
            }
        ));
    }
    if rules.council_threshold > 0 {
        needed.push(format!("{}% of the council", rules.council_threshold));
    }
    if needed.is_empty() {
        format!("{who}. {wait}")
    } else {
        format!(
            "{who}. You need the backing of {}. {wait}",
            needed.join(" and ")
        )
    }
}
/// Reports quote decision rules in shorthand. Put them in words.
pub fn plain_rules(text: &str) -> String {
    let shorthand = |route: &DecisionRoute| {
        let rules = GovernmentDefinition {
            route: route.clone(),
            threshold: 0,
            consent_days: DaySpan::ZERO,
            council_threshold: 0,
            leadership_review_days: None,
        };
        let label = rules.label();
        label[..label.find('0').unwrap_or(label.len())].to_owned()
    };
    // The number at the start of what is left, and the text after it.
    fn number<'a>(rest: &'a str, lead: &str) -> Option<(i32, &'a str)> {
        let rest = rest.strip_prefix(lead)?;
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        Some((rest[..end].parse().ok()?, &rest[end..]))
    }
    for (route, _) in &ROUTES {
        let lead = shorthand(route);
        let Some(at) = text.find(&lead) else {
            continue;
        };
        let read = || {
            let (threshold, rest) = number(&text[at..], &lead)?;
            let (council_threshold, rest) = number(rest, ", council ≥")?;
            let (days, rest) = number(rest, "; consent ")?;
            let rest = rest.strip_prefix(" days")?;
            let rules = GovernmentDefinition {
                route: route.clone(),
                threshold,
                consent_days: DaySpan::new(u32::try_from(days).ok()?),
                council_threshold,
                leadership_review_days: None,
            };
            let mut words = decision_rules(&rules);
            let have = number(rest, "; current backing ").and_then(|(backing, rest)| {
                let (council, rest) = number(rest, ", council ")?;
                Some((
                    backing,
                    council,
                    rest.strip_prefix(". Negotiate governing support first.")?,
                ))
            });
            let rest = if let Some((backing, council, rest)) = have {
                words.push_str(&if council_threshold > 0 {
                    format!(" You have {backing}% and {council}%.")
                } else {
                    format!(" You have {backing}%.")
                });
                words.push_str(" Win more support first.");
                rest
            } else {
                rest
            };
            // Our sentence already ends in a full stop.
            let rest = rest.strip_prefix('.').unwrap_or(rest);
            Some(format!("{}{words}{rest}", &text[..at]))
        };
        if let Some(plain) = read() {
            return plain;
        }
    }
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_records_read_as_news() {
        assert_eq!(
            event_text(
                "CONTESTED constitutional request #2495: Presidential. Paid 1095m, reserved 0m. Decision 2002-07-10; backing and sponsorship will be rechecked. Political costs apply if enacted."
            ),
            "A new constitution is being pushed through against the old rules: presidential rule. Preparing it costs 1,095M. The decision falls on 10 July 2002."
        );
        assert_eq!(
            event_text(
                "CONTESTED constitution enacted: OnePartyState to Presidential. Government #3 uses Majority. Approval -4."
            ),
            "The new constitution is in force. One party state rule gives way to presidential rule."
        );
        assert_eq!(
            event_text("Loan #7 principal due 2001-02-03: paid 5m. Administration remains spent."),
            "Loan principal due 3 February 2001: paid 5M."
        );
    }
    #[test]
    fn figures_stay_exact_while_becoming_readable() {
        assert_eq!(
            tidy("Paid 83276m of 120000m; +12m/day, 0.1234m mean"),
            "Paid 83,276M of 120,000M; +12M/day, 0.1234M mean"
        );
        assert_eq!(tidy("58892514 residents"), "58,892,514 residents");
        assert_eq!(
            tidy("Loan #123456 on 2000-01-31, source a@20001231, 5min, 1440 units"),
            "Loan #123456 on 2000-01-31, source a@20001231, 5min, 1440 units"
        );
        assert_eq!(exact(-1234567), "-1,234,567M");
        assert_eq!(people(58_892_514), "58.9M");
        assert_eq!(month(59), "Feb 2000");
    }
    #[test]
    fn decision_rules_read_as_plain_english_wherever_they_are_quoted() {
        let content = sim_core::Content::grand_strategy_bundled().unwrap();
        for country in &content.countries {
            let rules = &country.government;
            let words = decision_rules(rules);
            assert_eq!(plain_rules(&rules.label()), words);
            let refusal = format!(
                "Rejected: {}; current backing 31, council 12. Negotiate governing support first.",
                rules.label()
            );
            let plain = plain_rules(&refusal);
            assert!(plain.starts_with(&format!("Rejected: {words} You have 31%")));
            assert!(plain.ends_with("Win more support first."), "{plain}");
            for text in [&words, &plain] {
                assert!(!text.contains('≥') && !text.contains("consent"), "{text}");
            }
        }
        assert_eq!(plain_rules("Nothing to change"), "Nothing to change");
    }
    #[test]
    fn parties_in_one_chamber_never_share_a_colour() {
        let colors = party_colors(&["social_democracy", "socialism", "labour", "conservatism"]);
        for (index, color) in colors.iter().enumerate() {
            assert!(!colors[..index].contains(color));
        }
    }
    #[test]
    fn a_footnote_opens_in_place_and_keeps_its_full_text() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let long = "An honest caveat that is far too long for one line. ".repeat(8);
        let run = |events: Vec<egui::Event>| {
            let mut rect = Rect::NOTHING;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(420.0, 400.0))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        rect = ui.fine(long.clone()).rect;
                    });
                },
            );
            rect
        };
        run(vec![]);
        let closed = run(vec![]);
        assert!(closed.height() < 24.0);
        for pressed in [true, false] {
            run(vec![
                egui::Event::PointerMoved(closed.center()),
                egui::Event::PointerButton {
                    pos: closed.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
        }
        assert!(run(vec![]).height() > 50.0);
    }
}

#[cfg(not(test))]
const fn expanded() -> bool {
    false
}
#[cfg(test)]
thread_local! {
    static EXPANDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[cfg(test)]
fn expanded() -> bool {
    EXPANDED.get()
}
/// Opens every drawer for the rest of this test, so its contents can be checked
/// without clicking through each header first.
#[cfg(test)]
pub fn expand_drawers() {
    EXPANDED.set(true);
}
/// A themed context for panel tests, with every drawer opened.
#[cfg(test)]
pub fn test_context() -> egui::Context {
    expand_drawers();
    themed_context()
}
/// A themed context for tests that open drawers themselves.
#[cfg(test)]
pub fn themed_context() -> egui::Context {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    ctx
}
