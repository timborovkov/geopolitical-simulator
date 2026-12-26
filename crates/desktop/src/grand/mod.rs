//! Grand-strategy panels: nation, diplomacy, regional states, military, the national plan,
//! decisions, alerts and the outliner.
//!
//! Panels only read the world. Every order they offer is priced by
//! `World::strategy_quote` and handed back to the caller as an [`Outcome`].
pub mod agendas;
pub mod alerts;
pub mod casus;
pub mod cities;
pub mod council;
pub mod decisions;
pub mod diplomacy;
pub mod economy;
pub mod embassies;
pub mod finance;
mod focus_tree;
pub mod industry;
pub mod intelligence;
mod labs;
pub mod lens;
pub mod military;
pub mod movements;
pub mod nuclear;
pub mod politics;
pub mod population;
pub mod power;
pub mod provinces;
pub mod rebellion;
pub mod regional;
pub mod research;
#[cfg(test)]
mod sample;
mod scenes;
pub mod shocks;
mod techmap;
#[cfg(test)]
mod tests;
pub mod theatre;
mod trade;
pub mod unions;

pub(crate) use industry::energy;

use crate::{
    material,
    theme::{self, *},
};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Galley, Painter, Pos2, Rect, Response, RichText, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2, text::LayoutJob,
};
use sim_core::*;
use std::sync::Arc;

/// What the player asked for. The caller issues orders and moves the view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Order(StrategyAction),
    Select(CountryId),
    SelectMinor(String),
    SelectProvince(String),
    /// Country, regional state or province.
    FocusMap(String),
    OpenDiplomacy(CountryId),
    /// The secret service, at one country's file or at matters at home.
    OpenIntelligence(Option<CountryId>),
    /// Another ministry's panel.
    Open(crate::Tab),
    /// Colour the map by one of the strategy layers.
    MapMode(lens::Lens),
}

pub const VIOLET: Color32 = theme::SCIENCE;
/// Icon and colour used for influence points throughout these panels.
pub const INFLUENCE_ICON: &str = "hexagon";
pub const INFLUENCE_COLOR: Color32 = VIOLET;
const FAINT: Color32 = Color32::from_rgb(134, 147, 167);
const ROW: Color32 = Color32::from_rgb(19, 25, 37);
/// Every other line of a table.
const ROW_ALT: Color32 = Color32::from_rgb(24, 31, 45);

pub(crate) fn state(world: &World) -> Option<&StrategyState> {
    world.strategy.as_deref()
}
pub(crate) fn rules(content: &Content) -> Option<&StrategyDefinition> {
    content.strategy.as_ref()
}
pub(crate) fn id(code: &str) -> CountryId {
    CountryId(code.to_owned())
}
/// Player-facing name of a major power or regional state.
pub fn name_of(content: &Content, code: &str) -> String {
    content
        .country(&id(code))
        .map(|c| c.name.clone())
        .or_else(|| rules(content)?.minor(code).map(|m| m.name.clone()))
        .or_else(|| province_profile(code).map(|p| p.name.clone()))
        .unwrap_or_else(|| code.to_owned())
}
/// Political colour, lifted so it stays legible on dark panels.
pub fn nation_color(content: &Content, id: &CountryId) -> Color32 {
    let [r, g, b] = rules(content)
        .and_then(|s| s.nation(id))
        .map_or([120, 130, 140], |n| n.color);
    let lift = |v: u8| (f32::from(v) * 0.86 + 34.0).min(255.0) as u8;
    Color32::from_rgb(lift(r), lift(g), lift(b))
}
/// "14 Mar 2001"
pub(crate) fn short_date(day: CampaignDay) -> String {
    let long = theme::long_date(day);
    let mut parts = long.split(' ');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(d), Some(m), Some(y)) => format!("{d} {} {y}", &m[..3]),
        _ => long,
    }
}
pub(crate) fn days_left(world: &World, until: CampaignDay) -> u32 {
    until.units().saturating_sub(world.day.units())
}
/// "24 days", "7 months", "2.5 years"
pub(crate) fn span(days: u32) -> String {
    match days {
        1 => "1 day".into(),
        0..=89 => format!("{days} days"),
        90..=729 => format!("{} months", (days + 15) / 30),
        _ => format!("{:.1} years", days as f32 / 365.25),
    }
}
pub(crate) fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}
/// Hundredths shown as a signed decimal: 35 -> "+0.35".
pub(crate) fn centi(value: i32) -> String {
    format!("{:+.2}", f64::from(value) / 100.0)
}
pub(crate) fn signed_money(value: i64) -> String {
    if value > 0 {
        format!("+{}", money(value))
    } else {
        money(value)
    }
}
pub(crate) fn sign_color(value: i64) -> Color32 {
    match value.signum() {
        1 => GOOD,
        -1 => BAD,
        _ => MUTED,
    }
}
pub(crate) fn war_name(content: &Content, war: &War) -> String {
    format!(
        "{}–{} War",
        name_of(content, &war.attacker.0),
        name_of(content, &war.defender.0)
    )
}
pub(crate) fn pact_icon(pact: Pact) -> (&'static str, Color32) {
    match pact {
        Pact::Alliance => ("shield", GOOD),
        Pact::Trade => ("package", BRASS_BRIGHT),
        Pact::Nonaggression => ("dove", INFO),
        Pact::Sanctions => ("prohibit", BAD),
    }
}
pub(crate) fn branch_icon(branch: Branch) -> &'static str {
    match branch {
        Branch::Army => "jeep",
        Branch::Navy => "boat",
        Branch::Air => "airplane",
    }
}
pub(crate) fn opinion_color(value: i32) -> Color32 {
    let mix = |a: Color32, b: Color32, t: f32| a.lerp_to_gamma(b, t);
    let neutral = Color32::from_rgb(178, 172, 160);
    if value < 0 {
        mix(neutral, BAD, (value.abs() as f32 / 50.0).min(1.0))
    } else {
        mix(neutral, GOOD, (value as f32 / 50.0).min(1.0))
    }
}
pub(crate) fn opinion_word(value: i32) -> &'static str {
    match value {
        ..=-60 => "Hostile",
        -59..=-25 => "Rival",
        -24..=-8 => "Cool",
        -7..=14 => "Neutral",
        15..=39 => "Cordial",
        40..=64 => "Friendly",
        _ => "Devoted",
    }
}
/// Government form and leader for any major power, from published facts only.
pub(crate) fn government(content: &Content, world: &World, id: &CountryId) -> (String, String) {
    let Some(d) = content.country(id) else {
        return (String::new(), String::new());
    };
    let regime = world
        .governing_regime(content, id)
        .map_or(d.regime.label(), Regime::label);
    let country = world.countries.get(id);
    let title = world.office_title(content, id);
    let leader = country.map_or(d.executive.as_str(), |c| c.executive.as_str());
    // Generated governments carry their office in the name already.
    let named = ["Cabinet of ", "Leadership of ", "Transitional rule of "]
        .iter()
        .any(|p| leader.starts_with(p));
    let leader = if named {
        leader.to_owned()
    } else {
        format!("{title} {leader}")
    };
    (regime.to_owned(), leader)
}

// ---- Drawing helpers -------------------------------------------------------

/// One line of text cut with an ellipsis rather than wrapped into columns.
pub(crate) fn fit(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(theme::told(text), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    painter.layout_job(job)
}
/// Paint one fitted line; returns the drawn rectangle.
pub(crate) fn line(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Rect {
    let galley = fit(painter, text, font, color, width);
    let rect = anchor.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}
/// Largest display size, down to 18, at which a title fits on one line.
pub(crate) fn shrink(painter: &Painter, text: &str, size: f32, width: f32) -> FontId {
    let natural = painter
        .layout_no_wrap(text.to_owned(), display(size), PARCHMENT)
        .size()
        .x;
    display((size * width / natural.max(1.0)).clamp(18.0, size).floor())
}
/// A font a little smaller, down to `least`, where the text would not fit otherwise.
pub(crate) fn snug(painter: &Painter, text: &str, font: FontId, least: f32, width: f32) -> FontId {
    let natural = (painter.layout_no_wrap(text.to_owned(), font.clone(), PARCHMENT))
        .size()
        .x;
    let size = (font.size * width / natural.max(1.0)).clamp(least, font.size);
    FontId { size, ..font }
}
/// Wrapped, centred text limited to `rows` lines, starting at the top centre.
pub(crate) fn centered(
    painter: &Painter,
    top: Pos2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
    rows: usize,
) -> f32 {
    let mut job = LayoutJob::simple(text.to_owned(), font, color, width);
    job.wrap.max_rows = rows;
    job.halign = Align::Center;
    let galley = painter.layout_job(job);
    let height = galley.size().y;
    painter.galley(top, galley, color);
    height
}
pub(crate) fn glyph(painter: &Painter, center: Pos2, name: &str, size: f32, color: Color32) {
    painter.text(
        center,
        Align2::CENTER_CENTER,
        icon(name),
        icon_font(size),
        color,
    );
}
/// Ground of a table line, alternating down the list and steady while it scrolls.
pub(crate) fn stripe(ui: &Ui, rect: Rect) -> Color32 {
    let pitch = rect.height() + ui.spacing().item_spacing.y;
    let line = ((rect.top() - ui.min_rect().top()) / pitch.max(1.0)).round() as i64;
    if line % 2 == 0 { ROW } else { ROW_ALT }
}
/// A clickable strip with a hover state, for tables and lists.
pub(crate) fn row(ui: &mut Ui, height: f32, label: &str, marked: bool) -> (Rect, Response) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() || response.has_focus() {
            RAISED_HOVER
        } else if marked {
            theme::CHOSEN
        } else {
            stripe(ui, rect)
        };
        let p = ui.painter();
        p.rect_filled(rect, 0.0, fill);
        p.hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(1.0_f32, Color32::from_white_alpha(9)),
        );
        if marked {
            p.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(2.0, rect.height())),
                0.0,
                BRASS,
            );
        }
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    (rect, response)
}
/// Stacked bar. Values are drawn against `total`, with a hairline between parts.
pub(crate) fn segments(painter: &Painter, rect: Rect, parts: &[(f32, Color32)], total: f32) {
    material::well(painter, rect);
    let inner = rect.shrink(1.0);
    let mut x = inner.left();
    for (value, color) in parts {
        let width = inner.width() * (value / total.max(0.001)).clamp(0.0, 1.0);
        if width < 0.5 {
            continue;
        }
        let right = (x + width).min(inner.right());
        let part = Rect::from_min_max(
            Pos2::new(x, inner.top()),
            Pos2::new((right - 1.0).max(x + 0.5), inner.bottom()),
        );
        gradient(painter, part, *color, color.lerp_to_gamma(INK, 0.38));
        x = right;
    }
}
/// A -100 to 100 track filled from its centre, with a needle.
pub(crate) fn opinion_bar(painter: &Painter, rect: Rect, value: i32) {
    material::well(painter, rect);
    let inner = rect.shrink(1.0);
    let center = inner.center().x;
    let x = center + inner.width() * 0.5 * (value as f32 / 100.0).clamp(-1.0, 1.0);
    let color = opinion_color(value);
    if value != 0 {
        gradient(
            painter,
            Rect::from_x_y_ranges(center.min(x)..=center.max(x), inner.y_range()),
            color,
            color.lerp_to_gamma(INK, 0.4),
        );
    }
    painter.vline(center, rect.y_range(), Stroke::new(1.0_f32, MUTED));
    painter.vline(
        x,
        rect.y_range().expand(1.0),
        Stroke::new(2.0_f32, PARCHMENT),
    );
}
pub(crate) fn hexagon(center: Pos2, radius: f32) -> Vec<Pos2> {
    (0..6)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_3 * i as f32 - std::f32::consts::FRAC_PI_2;
            center + radius * Vec2::new(a.cos(), a.sin())
        })
        .collect()
}
/// Small tag: a coloured edge, an icon and a few words in a sunken field.
pub(crate) fn chip(ui: &mut Ui, name: &str, text: &str, color: Color32) -> Response {
    let limit = (ui.max_rect().width() - 36.0).max(40.0);
    let galley = fit(ui.painter(), text, bold(12.5), PARCHMENT, limit);
    let icon_width = if name.is_empty() { 0.0 } else { 18.0 };
    let size = Vec2::new(galley.size().x + icon_width + 15.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(rect, 0.0, INK.lerp_to_gamma(color, 0.13));
        p.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0_f32, material::SEAM),
            StrokeKind::Inside,
        );
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(2.0, rect.height())),
            0.0,
            color,
        );
        if !name.is_empty() {
            glyph(
                p,
                Pos2::new(rect.left() + 15.0, rect.center().y),
                name,
                13.0,
                color,
            );
        }
        p.galley(
            Pos2::new(
                rect.left() + 8.0 + icon_width,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            PARCHMENT,
        );
    }
    response
}
/// Muted explanatory text.
pub(crate) fn note(ui: &mut Ui, text: impl Into<String>) {
    let text = theme::told(&text.into());
    ui.add(egui::Label::new(RichText::new(text).font(body(13.5)).color(MUTED)).wrap());
}
/// Text that can state an absence without looking broken.
pub(crate) fn empty(ui: &mut Ui, name: &str, text: &str) {
    egui::Frame::new()
        .fill(ROW)
        .stroke(Stroke::new(1.0_f32, LINE.gamma_multiply(0.6)))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(icon_text(name, 18.0, FAINT));
                note(ui, text);
            });
        });
}
/// Lay equal cells out over as many rows as needed.
pub(crate) fn grid<T>(ui: &mut Ui, items: &[T], columns: usize, mut cell: impl FnMut(&mut Ui, &T)) {
    for chunk in items.chunks(columns.max(1)) {
        ui.columns(columns.max(1), |cells| {
            for (item, ui) in chunk.iter().zip(cells) {
                cell(ui, item);
            }
        });
    }
}
/// One or two columns depending on the docked panel's width.
pub(crate) fn action_columns(ui: &Ui) -> usize {
    if ui.available_width() >= 480.0 { 2 } else { 1 }
}

// ---- Breakdowns ------------------------------------------------------------

/// Labelled signed contributions with a rule and a total.
pub(crate) fn breakdown(
    ui: &mut Ui,
    title: &str,
    total: (String, Color32),
    lines: &[(String, String, Color32)],
) {
    // Never wider than the panel, or whatever follows would leave it.
    ui.set_max_width(ui.available_width().min(300.0));
    ui.label(RichText::new(title).font(display(16.0)).color(BRASS_BRIGHT));
    if lines.is_empty() {
        note(ui, "No contributions yet.");
    }
    egui::Grid::new(("breakdown", title))
        .num_columns(2)
        .spacing([14.0, 3.0])
        .show(ui, |ui| {
            for (label, value, color) in lines {
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(theme::told(value))
                            .font(bold(14.0))
                            .color(*color),
                    );
                });
                ui.label(
                    RichText::new(theme::told(label))
                        .font(body(14.0))
                        .color(PARCHMENT),
                );
                ui.end_row();
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(&total.0).font(bold(15.0)).color(total.1));
            });
            ui.label(RichText::new("Total").font(bold(14.0)).color(BRASS_BRIGHT));
            ui.end_row();
        });
}
pub(crate) fn acceptance_ui(ui: &mut Ui, acceptance: &Acceptance) {
    let (score, accepted) = (acceptance.score(), acceptance.accepted());
    let lines: Vec<_> = acceptance
        .reasons
        .iter()
        .map(|(label, v)| {
            (
                label.clone(),
                theme::signed(i64::from(*v)),
                sign_color(i64::from(*v)),
            )
        })
        .collect();
    breakdown(
        ui,
        "Their view",
        (
            theme::signed(i64::from(score)),
            if accepted { GOOD } else { BAD },
        ),
        &lines,
    );
    ui.label(
        RichText::new(if accepted {
            "They will accept."
        } else {
            "They will refuse."
        })
        .font(bold(15.0))
        .color(if accepted { GOOD } else { BAD }),
    );
}
fn cost_line(ui: &mut Ui, quote: &Quote) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        if quote.influence != 0 {
            ui.label(icon_text(INFLUENCE_ICON, 15.0, INFLUENCE_COLOR));
            ui.label(
                RichText::new(format!("{} influence", quote.influence))
                    .font(bold(14.0))
                    .color(PARCHMENT),
            );
        }
        if quote.cash.0 != 0 {
            ui.label(icon_text("coins", 15.0, WARN));
            ui.label(
                RichText::new(money(quote.cash.0))
                    .font(bold(14.0))
                    .color(PARCHMENT),
            );
            if !crate::sums::mark().is_empty() {
                note(ui, theme::dollars(quote.cash.0));
            }
        }
        if let Some(days) = quote.days {
            ui.label(icon_text("clock", 15.0, INFO));
            ui.label(RichText::new(span(days)).font(bold(14.0)).color(PARCHMENT));
        }
    });
}
/// Everything the rules say about an order, for its tooltip.
pub(crate) fn quote_tooltip(ui: &mut Ui, label: &str, quote: &Result<Quote, String>) {
    ui.set_max_width(320.0);
    ui.label(RichText::new(label).font(display(17.0)).color(BRASS_BRIGHT));
    match quote {
        Err(reason) => {
            ui.horizontal(|ui| {
                ui.label(icon_text("lock", 15.0, BAD));
                ui.add(egui::Label::new(RichText::new(theme::told(reason)).color(BAD)).wrap());
            });
        }
        Ok(quote) => {
            if quote.influence != 0 || quote.cash.0 != 0 || quote.days.is_some() {
                cost_line(ui, quote);
            }
            for text in &quote.lines {
                ui.add(egui::Label::new(RichText::new(theme::told(text)).color(PARCHMENT)).wrap());
            }
            if let Some(acceptance) = &quote.acceptance {
                ui.add_space(4.0);
                acceptance_ui(ui, acceptance);
            }
        }
    }
}

// ---- Orders ----------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Plain,
    Danger,
    Prime,
}
fn paint_order(
    ui: &Ui,
    rect: Rect,
    response: &Response,
    label: &str,
    name: &str,
    quote: &Result<Quote, String>,
    tone: Tone,
) {
    let enabled = quote.is_ok();
    let p = ui.painter();
    let look = match tone {
        Tone::Plain => material::Tone::Plain,
        Tone::Danger => material::Tone::Grave,
        Tone::Prime => material::Tone::Prime,
    };
    let state = material::State::of(response, enabled);
    let (ink, accent) = material::button(p, rect, look, state);
    let mut left = rect.left() + 9.0;
    if !name.is_empty() {
        glyph(
            p,
            Pos2::new(left + 9.0, rect.center().y),
            name,
            16.0,
            accent,
        );
        left += 24.0;
    }
    let mut right = rect.right() - 9.0;
    match quote {
        Err(_) => {
            glyph(
                p,
                Pos2::new(right - 6.0, rect.center().y),
                "lock",
                13.0,
                FAINT,
            );
            right -= 18.0;
        }
        Ok(quote) => {
            if let Some(acceptance) = &quote.acceptance {
                let (mark, color) = if acceptance.accepted() {
                    ("check", GOOD)
                } else {
                    ("close", BAD)
                };
                glyph(
                    p,
                    Pos2::new(right - 7.0, rect.center().y),
                    mark,
                    16.0,
                    color,
                );
                right -= 21.0;
            }
            let mut cost = |text: String, name: &str, color: Color32| {
                let drawn = p.text(
                    Pos2::new(right, rect.center().y),
                    Align2::RIGHT_CENTER,
                    text,
                    bold(14.0),
                    ink,
                );
                glyph(
                    p,
                    Pos2::new(drawn.left() - 11.0, rect.center().y),
                    name,
                    13.0,
                    if tone == Tone::Prime && enabled {
                        ink
                    } else {
                        color
                    },
                );
                right = drawn.left() - 26.0;
            };
            if quote.cash.0 != 0 {
                cost(money(quote.cash.0), "coins", WARN);
            }
            if quote.influence != 0 {
                cost(quote.influence.to_string(), INFLUENCE_ICON, INFLUENCE_COLOR);
            }
        }
    }
    // A long label is set a little smaller before it is cut off; the tooltip has all of it.
    let room = right - left - 2.0;
    let font = snug(p, label, bold(14.0), 11.5, room);
    line(
        p,
        Pos2::new(left, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        ink,
        room,
    );
}
/// Full-width order button. Returns its response and whether it was pressed.
pub(crate) fn order_response(
    ui: &mut Ui,
    label: &str,
    name: &str,
    quote: &Result<Quote, String>,
    tone: Tone,
) -> Response {
    let sense = if quote.is_ok() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 29.0), sense);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, quote.is_ok(), label));
    if ui.is_rect_visible(rect) {
        paint_order(ui, rect, &response, label, name, quote, tone);
    }
    response.on_hover_ui(|ui| quote_tooltip(ui, label, quote))
}
/// The standard order button: priced, explained and disabled by the rules.
pub fn order_button(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    action: StrategyAction,
    label: &str,
    icon: &str,
) -> Option<Outcome> {
    let quote = world.strategy_quote(content, &world.player, &action);
    crate::guidance::mark_order(
        order_response(ui, label, icon, &quote, Tone::Plain),
        &action,
        quote.is_ok(),
    )
    .clicked()
    .then_some(Outcome::Order(action))
}
/// A main call to action, otherwise identical to [`order_button`].
pub fn prime_order_button(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    action: StrategyAction,
    label: &str,
    icon: &str,
) -> Option<Outcome> {
    let quote = world.strategy_quote(content, &world.player, &action);
    crate::guidance::mark_order(
        order_response(ui, label, icon, &quote, Tone::Prime),
        &action,
        quote.is_ok(),
    )
    .clicked()
    .then_some(Outcome::Order(action))
}
/// Two-step order: the first press arms it, the second one commits.
/// An armed order stands down as soon as it leaves the screen.
pub fn confirm_order_button(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    action: StrategyAction,
    label: &str,
    icon: &str,
    warning: &str,
) -> Option<Outcome> {
    let quote = world.strategy_quote(content, &world.player, &action);
    confirm(ui, action, label, icon, warning, &quote)
}
fn confirm(
    ui: &mut Ui,
    action: StrategyAction,
    label: &str,
    icon: &str,
    warning: &str,
    quote: &Result<Quote, String>,
) -> Option<Outcome> {
    let key = egui::Id::new(("armed-order", format!("{action:?}")));
    let pass = ui.ctx().cumulative_pass_nr();
    let armed = quote.is_ok()
        && ui
            .data(|d| d.get_temp::<u64>(key))
            .is_some_and(|last| pass.saturating_sub(last) <= 2);
    if !armed {
        if order_response(ui, label, icon, quote, Tone::Danger).clicked() {
            ui.data_mut(|d| d.insert_temp(key, pass));
            ui.ctx().request_repaint();
        }
        return None;
    }
    ui.data_mut(|d| d.insert_temp(key, pass));
    let mut outcome = None;
    egui::Frame::new()
        .fill(Color32::from_rgb(46, 27, 25))
        .stroke(Stroke::new(1.0_f32, BAD.gamma_multiply(0.8)))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(icon_text("warning", 17.0, WARN));
                ui.add(
                    egui::Label::new(RichText::new(warning).font(body(14.0)).color(PARCHMENT))
                        .wrap(),
                );
            });
            // A half-width box has no room to repeat the order's name.
            let confirm = if ui.available_width() < 400.0 {
                "Confirm".to_owned()
            } else {
                format!("Confirm: {label}")
            };
            ui.columns(2, |cells| {
                if order_response(&mut cells[0], &confirm, "", quote, Tone::Danger).clicked() {
                    outcome = Some(Outcome::Order(action.clone()));
                }
                if order_response(
                    &mut cells[1],
                    "Stand down",
                    "",
                    &Ok(Quote::default()),
                    Tone::Plain,
                )
                .clicked()
                    || outcome.is_some()
                {
                    cells[1].data_mut(|d| d.remove::<u64>(key));
                }
            });
        });
    outcome
}
/// Up to this many tabs stay on one line; longer lists of kinds may wrap.
const ONE_LINE: usize = 7;
/// Tabs standing on a brass rule. The front one is open to the page below it.
/// Where they would not fit on one line they close up, and then the last ones
/// move into a list at the end of the row.
pub(crate) fn tabs<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) {
    let words = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), bold(13.0), PARCHMENT)
            .size()
            .x
    };
    let widths: Vec<f32> = options.iter().map(|(_, label)| words(label)).collect();
    let more = words("More") + 34.0;
    let room = ui.available_width();
    let needs = |pad: f32| widths.iter().map(|w| w + pad + 1.0).sum::<f32>();
    let single = options.len() <= ONE_LINE;
    let pad = [22.0, 16.0, 12.0]
        .into_iter()
        .find(|pad| !single || needs(*pad) <= room)
        .unwrap_or(16.0);
    let mut front: Vec<usize> = (0..options.len()).collect();
    if single && needs(pad) > room {
        // Keep the open tab in sight whatever has to move.
        let open = options.iter().position(|(option, _)| option == value);
        let mut left = room - more;
        front.clear();
        if let Some(open) = open {
            left -= widths[open] + pad + 1.0;
            front.push(open);
        }
        for (i, width) in widths.iter().enumerate() {
            if Some(i) == open {
                continue;
            }
            left -= width + pad + 1.0;
            if left < 0.0 {
                break;
            }
            front.push(i);
        }
        front.sort_unstable();
    }
    let floor = ui
        .horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(1.0, 2.0);
            for &i in &front {
                let (option, label) = &options[i];
                let chosen = value == option;
                let response = tab(ui, label, widths[i] + pad, chosen, false);
                if !chosen {
                    crate::guidance::mark(&response, || {
                        crate::guidance::Spot::Choice((*label).to_owned())
                    });
                }
                if response.clicked() {
                    *value = *option;
                }
            }
            if front.len() < options.len() {
                let button = tab(ui, "More", more, false, true);
                for (i, (_, label)) in options.iter().enumerate() {
                    if !front.contains(&i) {
                        crate::guidance::mark(&button, || {
                            crate::guidance::Spot::Choice((*label).to_owned())
                        });
                    }
                }
                egui::Popup::menu(&button)
                    .frame(theme::window_frame().inner_margin(6))
                    .show(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (i, (option, label)) in options.iter().enumerate() {
                            if front.contains(&i) {
                                continue;
                            }
                            let (rect, response) =
                                ui.allocate_exact_size(Vec2::new(170.0, 27.0), Sense::click());
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *label)
                            });
                            let p = ui.painter();
                            let lit = response.hovered() || response.has_focus();
                            p.rect_filled(rect, 1.0, if lit { RAISED_HOVER } else { ROW });
                            line(
                                p,
                                rect.left_center() + Vec2::new(10.0, 0.0),
                                Align2::LEFT_CENTER,
                                label,
                                bold(13.0),
                                PARCHMENT,
                                rect.width() - 16.0,
                            );
                            if response.clicked() {
                                *value = *option;
                                ui.close();
                            }
                        }
                    });
            }
        })
        .response
        .rect;
    let (rule, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), Sense::hover());
    let y = floor.bottom().max(rule.top() - ui.spacing().item_spacing.y);
    material::rule(ui.painter(), rule.x_range(), y);
}
fn tab(ui: &mut Ui, label: &str, width: f32, chosen: bool, list: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, chosen, label)
    });
    let p = ui.painter();
    let hot = response.hovered() || response.has_focus();
    let ink = if chosen {
        material::header(p, rect, false);
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.0)),
            0.0,
            BRASS,
        );
        BRASS_BRIGHT
    } else {
        let face = Rect::from_min_max(rect.min + Vec2::new(0.0, 3.0), rect.max);
        p.rect_filled(face, 0.0, if hot { RAISED } else { INK });
        material::bevel(p, face, if hot { 30 } else { 12 });
        if hot { PARCHMENT } else { MUTED }
    };
    let center = rect.center() + Vec2::new(if list { -7.0 } else { 0.0 }, 1.0);
    p.text(center, Align2::CENTER_CENTER, label, bold(13.0), ink);
    if list {
        glyph(
            p,
            Pos2::new(rect.right() - 13.0, center.y),
            "caret_down",
            12.0,
            ink,
        );
    }
    response
}
/// Joined posture control whose options are priced orders; the current one is pressed in.
pub(crate) fn order_choice(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    options: Vec<(StrategyAction, &'static str, &'static str, bool)>,
) -> Option<Outcome> {
    let mut outcome = None;
    // Words sit beside their icon while they fit, otherwise under it.
    let room = ui.available_width() / options.len().max(1) as f32;
    let beside = options.iter().all(|(_, label, ..)| {
        let words = ui
            .painter()
            .layout_no_wrap((*label).to_owned(), bold(13.0), PARCHMENT);
        words.size().x + 40.0 < room
    });
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.columns(options.len(), |cells| {
            for ((action, label, name, chosen), ui) in options.into_iter().zip(cells) {
                let quote = world.strategy_quote(content, &world.player, &action);
                let live = quote.is_ok() && !chosen;
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), if beside { 30.0 } else { 44.0 }),
                    if live { Sense::click() } else { Sense::hover() },
                );
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::WidgetType::RadioButton, live, chosen, label)
                });
                let p = ui.painter();
                let state = material::State::of(&response, live).on(chosen);
                let (ink, accent) = material::button(p, rect, material::Tone::Plain, state);
                if beside {
                    let words = fit(p, label, bold(13.0), ink, rect.width() - 30.0);
                    let left = rect.center().x - (words.size().x + 21.0) / 2.0;
                    glyph(
                        p,
                        Pos2::new(left + 7.0, rect.center().y),
                        name,
                        15.0,
                        accent,
                    );
                    p.galley(
                        Pos2::new(left + 21.0, rect.center().y - words.size().y / 2.0),
                        words,
                        ink,
                    );
                } else {
                    glyph(
                        p,
                        Pos2::new(rect.center().x, rect.top() + 15.0),
                        name,
                        16.0,
                        accent,
                    );
                    line(
                        p,
                        Pos2::new(rect.center().x, rect.bottom() - 11.0),
                        Align2::CENTER_CENTER,
                        label,
                        bold(12.5),
                        ink,
                        rect.width() - 6.0,
                    );
                }
                let response = response.on_hover_ui(|ui| {
                    if chosen {
                        ui.label(RichText::new(label).font(display(17.0)).color(BRASS_BRIGHT));
                        note(ui, "Current setting.");
                    } else {
                        quote_tooltip(ui, label, &quote);
                    }
                });
                if response.clicked() {
                    outcome = Some(Outcome::Order(action));
                }
            }
        });
    });
    outcome
}

// ---- Effects ---------------------------------------------------------------

pub(crate) fn effect_icon(kind: EffectKind) -> &'static str {
    use EffectKind::*;
    match kind {
        Approval | PublicMood => "smiley",
        EliteSupport => "crown",
        LegislativeSupport => "gavel",
        Administration => "bank",
        EnergyCapacity => "lightning",
        FoodCapacity => "grains",
        Cash | Income => "coins",
        Influence | InfluenceGain => INFLUENCE_ICON,
        Prestige => "star",
        Tension => "fire",
        Readiness => "shield",
        Army => "jeep",
        Navy => "boat",
        Air => "airplane",
        Opinion => "handshake",
        RegionInfluence => "globe",
        Combat => "sword",
        Procurement => "factory",
        EnvoyEffect | EnvoySlots => "briefcase",
        Covert => "detective",
        Research => "flask",
        Production => "gear_six",
    }
}
pub(crate) fn effect_color(effect: &Effect) -> Color32 {
    let good = if effect.kind == EffectKind::Tension {
        -effect.amount
    } else {
        effect.amount
    };
    sign_color(i64::from(good))
}
