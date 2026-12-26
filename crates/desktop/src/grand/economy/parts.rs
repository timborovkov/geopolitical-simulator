//! Pieces that the pages of the economy share.
use super::*;

/// Dollars in words, with a proper minus.
pub(super) fn dollars(v: i64) -> String {
    let text = eco_money(v.abs());
    if v < 0 { format!("−{text}") } else { text }
}
/// Thousandths as a signed percentage with one digit.
pub(super) fn permille_change(v: i64) -> String {
    let sign = if v < 0 { "−" } else { "+" };
    format!("{sign}{}.{}%", v.abs() / 10, v.abs() % 10)
}
/// Ten-thousandths as a percentage with one digit.
pub(super) fn yearly(v: i64) -> String {
    let sign = if v < 0 { "−" } else { "" };
    format!("{sign}{}.{}%", v.abs() / 100, v.abs() % 100 / 10)
}
/// A price where 100 is the usual one.
pub(super) fn price_text(v: i64) -> String {
    ((v + 50) / 100).to_string()
}
/// Cheap is blue, usual is plain and dear is red.
pub(super) fn price_color(v: i64) -> Color32 {
    let off = ((v - ECO_ONE) as f32 / 4000.0).clamp(-1.0, 1.0);
    PARCHMENT.lerp_to_gamma(if off < 0.0 { INFO } else { BAD }, off.abs())
}
/// Hundredths of a level.
pub(super) fn levels(v: i64) -> String {
    match v {
        ..=0 => "0".into(),
        1..=994 => format!("{}.{}", (v + 5) / 100, (v + 5) % 100 / 10),
        _ => grouped((v + 50) / 100),
    }
}
/// A weekly amount at base prices as real units a year.
pub(super) fn amount(good: usize, weekly: i64) -> String {
    let Some(g) = eco_table().goods.get(good) else {
        return dollars(weekly * ECO_WEEKS);
    };
    if g.unit == "thousand dollars" {
        return dollars(weekly * ECO_WEEKS);
    }
    let (many, unit) = match g.unit.strip_prefix("thousand ") {
        Some(rest) if rest != "cubic metres" => (1000, rest.to_string()),
        _ => match g.unit.strip_prefix("million ") {
            Some(rest) => (1_000_000, rest.to_string()),
            None if g.unit == "thousand cubic metres" => (1000, "cubic metres".into()),
            None => (1, plural(&g.unit)),
        },
    };
    let n = weekly * ECO_WEEKS * many / g.price.max(1);
    format!("{} {unit}", large(n))
}
fn plural(unit: &str) -> String {
    match unit {
        "cubic metre" => "cubic metres".into(),
        "megawatt hour" => "megawatt hours".into(),
        other => format!("{other}s"),
    }
}
/// "3.4 million"
fn large(n: i64) -> String {
    for (size, word) in [(1_000_000_000, "billion"), (1_000_000, "million")] {
        if n >= size {
            let tenths = n / (size / 10);
            return if tenths >= 1000 {
                format!("{} {word}", grouped(tenths / 10))
            } else {
                format!("{}.{} {word}", tenths / 10, tenths % 10)
            };
        }
    }
    // Three digits say enough.
    let mut step = 1;
    while n / step >= 1000 {
        step *= 10;
    }
    grouped((n + step / 2) / step * step)
}
pub(super) fn good_name(good: usize) -> &'static str {
    let goods = &eco_table().goods;
    goods.get(good).map_or("Building work", |g| g.name.as_str())
}
pub(super) fn good_look(good: usize) -> (&'static str, Color32) {
    let Some(g) = eco_table().goods.get(good) else {
        return ("hammer", theme::INFO);
    };
    let name = match g.id.as_str() {
        "meat" => "heart",
        "fish" => "waves",
        "produce" => "plant",
        "groceries" => "storefront",
        "timber" => "tree",
        "furniture" => "house",
        "coffee" | "sugar" | "tobacco" | "fibres" => "leaf",
        "electricity" => "lightning",
        "fuel" => "gas_pump",
        "transport" => "train",
        "housing" => "buildings",
        "telecom" => "broadcast",
        "health" => "first_aid",
        "schooling" => "student",
        "shipping" | "ships" => "boat",
        "business" => "briefcase",
        "services" => "storefront",
        "software" => "terminal",
        "aircraft" => "airplane",
        "missiles" => "rocket",
        "heavy_weapons" => "jeep",
        "cement" | "glass" => "stack",
        "engines" => "engine",
        "appliances" => "television",
        "luxuries" | "gold" => "crown_simple",
        "uranium" => "radioactive",
        "paper" => "file_text",
        _ => good_icon(eco_coarse_good(&g.id)),
    };
    (name, good_color(eco_coarse_good(&g.id)))
}
pub(super) fn kind_look(kind: usize) -> (&'static str, Color32) {
    let k = &eco_table().kinds[kind];
    if k.main < ECO_GOODS {
        return good_look(k.main);
    }
    let name = match k.id.as_str() {
        "construction" => "hammer",
        "trade_centre" => "swap",
        "administration" => "bank",
        "barracks" => "jeep",
        "naval_base" => "anchor",
        "air_base" => "airplane",
        _ => "buildings",
    };
    (name, theme::INFO)
}
/// What holds a building back, in a few words.
pub(super) fn brake_text(b: &EcoBrake) -> String {
    match b {
        EcoBrake::Staff(v) => format!("{}% staffed", v / 10),
        EcoBrake::Inputs(v, g) => format!("{} scarce, {}% arrives", good_name(*g), v / 10),
        EcoBrake::Buyers(v) => format!("{}% sold", v / 10),
        EcoBrake::Roads(v) => format!("roads carry {}%", v / 10),
        EcoBrake::Losses => "loses money".into(),
    }
}
/// A table line: icon, name with a line below it, and up to three values from the right.
pub(super) struct Entry<'a> {
    pub icon: (&'a str, Color32),
    pub name: &'a str,
    pub below: String,
    pub below_color: Color32,
    /// Value, colour and width of the column.
    pub values: &'a [(String, Color32, f32)],
    pub marked: bool,
}
pub(super) fn entry(ui: &mut Ui, e: &Entry) -> Response {
    let (rect, response) = row(ui, 36.0, e.name, e.marked);
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let p = ui.painter();
    glyph(
        p,
        rect.left_center() + Vec2::new(17.0, 0.0),
        e.icon.0,
        17.0,
        e.icon.1,
    );
    let mut right = rect.right() - 8.0;
    for (value, color, width) in e.values.iter().rev() {
        line(
            p,
            Pos2::new(right, rect.center().y),
            Align2::RIGHT_CENTER,
            value,
            bold(13.5),
            *color,
            width - 6.0,
        );
        right -= width;
    }
    let left = rect.left() + 34.0;
    let width = right - left - 4.0;
    let middle = if e.below.is_empty() { 18.0 } else { 11.0 };
    line(
        p,
        Pos2::new(left, rect.top() + middle),
        Align2::LEFT_CENTER,
        e.name,
        bold(14.0),
        PARCHMENT,
        width,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 26.0),
        Align2::LEFT_CENTER,
        &e.below,
        body(12.0),
        e.below_color,
        width,
    );
    response
}
/// Names of the columns above a table, with the widths of its lines.
pub(super) fn columns(ui: &mut Ui, first: &str, rest: &[(&str, f32)]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    let p = ui.painter();
    let mut right = rect.right() - 8.0;
    for (name, width) in rest.iter().rev() {
        line(
            p,
            Pos2::new(right, rect.center().y),
            Align2::RIGHT_CENTER,
            name,
            body(12.0),
            MUTED,
            width - 6.0,
        );
        right -= width;
    }
    line(
        p,
        Pos2::new(rect.left() + 34.0, rect.center().y),
        Align2::LEFT_CENTER,
        first,
        body(12.0),
        MUTED,
        right - rect.left() - 38.0,
    );
}
/// A label with its value at the right edge.
pub(super) fn fact(ui: &mut Ui, label: &str, value: &str, color: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 19.0), Sense::hover());
    let p = ui.painter();
    let drawn = line(
        p,
        rect.right_center() - Vec2::new(4.0, 0.0),
        Align2::RIGHT_CENTER,
        value,
        bold(14.0),
        color,
        rect.width() * 0.6,
    );
    line(
        p,
        rect.left_center() + Vec2::new(4.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        body(14.0),
        PARCHMENT,
        drawn.left() - rect.left() - 14.0,
    );
    response
}
/// Lines over the last four years on one scale, the first in front. `base` is always in sight.
pub(super) fn chart(ui: &mut Ui, lines: &[(Vec<f32>, Color32)], base: Option<f32>, least: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 84.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let count = lines.iter().map(|l| l.0.len()).max().unwrap_or(0).max(2);
    let all = || lines.iter().flat_map(|l| l.0.iter().copied()).chain(base);
    let (low, high) = (
        all().fold(f32::MAX, f32::min),
        all().fold(f32::MIN, f32::max),
    );
    if low > high {
        return;
    }
    let slack = ((least - (high - low)) / 2.0)
        .max((high - low) * 0.06)
        .max(0.01);
    let (low, high) = (low - slack, high + slack);
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(8.0, 8.0),
        rect.max - Vec2::new(40.0, 8.0),
    );
    let y = |v: f32| plot.bottom() - plot.height() * (v - low) / (high - low);
    if let Some(base) = base {
        p.hline(
            plot.x_range(),
            y(base),
            Stroke::new(1.0_f32, LINE.gamma_multiply(0.9)),
        );
    }
    // The figures at the right edge keep clear of each other.
    let mut taken: Option<f32> = None;
    for (values, color) in lines.iter().rev() {
        let Some(last) = values.last() else {
            continue;
        };
        let from = count - values.len();
        let at = |i: usize, v: f32| {
            let x = (from + i) as f32 / (count - 1) as f32;
            Pos2::new(plot.left() + plot.width() * x, y(v))
        };
        let mut points: Vec<Pos2> = values.iter().enumerate().map(|(i, v)| at(i, *v)).collect();
        if points.len() == 1 {
            points.insert(0, Pos2::new(plot.left(), points[0].y));
        }
        let end = *points.last().expect("a point");
        p.add(Shape::line(points, Stroke::new(2.0_f32, *color)));
        p.circle_filled(end, 2.6, *color);
        let at = match taken {
            Some(y) if (end.y - y).abs() < 13.0 => {
                let down = end.y > y || y - 13.0 < rect.top() + 6.0;
                if down { y + 13.0 } else { y - 13.0 }
            }
            _ => end.y,
        };
        taken = Some(at);
        p.text(
            Pos2::new(rect.right() - 6.0, at),
            Align2::RIGHT_CENTER,
            format!("{last:.0}"),
            body(12.0),
            *color,
        );
    }
}
/// A dot with a word for each line of a chart.
pub(super) fn key(ui: &mut Ui, items: &[(&str, Color32)]) {
    ui.horizontal(|ui| {
        for (word, color) in items {
            let (dot, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 3.5, *color);
            ui.label(RichText::new(*word).font(body(12.5)).color(MUTED));
        }
    });
}
/// A way back to the list above.
pub(super) fn back(ui: &mut Ui, label: &str) -> bool {
    material::text_button(ui, true, label, 12.5).clicked()
}
/// Digits in groups of three.
pub(super) fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::from(if n < 0 { "−" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
