//! The currency board: what one's money buys of any other, and how that moved.
use super::*;

/// The four that the world counts and saves in.
const MAIN: [&str; 4] = ["USD", EURO, "JPY", "GBP"];

/// Name of the money a country uses now.
pub(super) fn money_name(world: &World, id: &CountryId) -> String {
    let unit = world.money_unit(id);
    let mut letters = unit.name.chars();
    letters
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(letters).collect())
}
/// "1.9558 KM" for one unit of the other money.
fn rate_words(world: &World, one: &CountryId, other: &CountryId) -> String {
    let rate = world.exchange_rate(one, other);
    format!("{} {}", rate.text(), world.money_code(one))
}
/// One country for each foreign currency: the main ones first, then those of neighbours.
fn rows(content: &Content, world: &World) -> Vec<CountryId> {
    let me = &world.player;
    let mut codes = vec![world.money_code(me)];
    let mut found = vec![];
    let mut add = |id: &CountryId| {
        let code = world.money_code(id);
        if !codes.contains(&code) {
            codes.push(code);
            found.push(id.clone());
        }
    };
    let all: Vec<&CountryId> = world.countries.keys().collect();
    for code in MAIN {
        // The issuer stands for its money: a dollar row shows the flag of the United States.
        let issuer = match code {
            "USD" => Some("USA"),
            "JPY" => Some("JPN"),
            "GBP" => Some("GBR"),
            _ => Some("DEU"),
        }
        .map(id)
        .filter(|c| world.countries.contains_key(c) && world.money_code(c) == code);
        let user = || {
            let mut users = all.iter().filter(|c| world.money_code(c) == code);
            users.next().map(|c| (*c).clone())
        };
        if let Some(c) = issuer.or_else(user) {
            add(&c);
        }
    }
    if let Some(rules) = &content.strategy {
        for c in all.iter().filter(|c| rules.adjacent(me, c)) {
            add(c);
        }
    }
    found
}
/// A shared currency belongs to no one country, so it has its sign for a flag.
fn emblem(p: &Painter, rect: Rect, code: &str) {
    p.rect_filled(rect, 1.0, Color32::from_rgb(28, 62, 140));
    let sign = world_currency(code).map_or(code, |c| &c.sign);
    let size = if sign.chars().count() > 1 { 9.5 } else { 14.0 };
    line(
        p,
        rect.center(),
        Align2::CENTER_CENTER,
        sign,
        bold(size),
        BRASS_BRIGHT,
        rect.width(),
    );
}
fn row(ui: &mut Ui, content: &Content, world: &World, other: &CountryId, on: bool) -> Response {
    let me = &world.player;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::click());
    let name = money_name(world, other);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &name)
    });
    // In the first year, since the start of the campaign.
    let months = world.exchange_rate_history(me, other).len().clamp(1, 13) - 1;
    let year = world.exchange_rate_change(me, other, months);
    let since = match months {
        12 => "a year ago".to_owned(),
        _ => "at the start of the campaign".to_owned(),
    };
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let fill = if on || response.hovered() {
            RAISED
        } else {
            ROW
        };
        p.rect_filled(rect.shrink2(Vec2::new(0.0, 1.0)), 1.0, fill);
        if on {
            let mark = Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()));
            p.rect_filled(mark, 0.0, BRASS);
        }
        let flag = Rect::from_center_size(
            Pos2::new(rect.left() + 22.0, rect.center().y),
            Vec2::new(24.0, 16.0),
        );
        match world.currency_union_of(other) {
            Some(u) => emblem(p, flag, &u.code),
            None => theme::paint_flag(ui.ctx(), p, flag, &other.0),
        }
        let (text, color) = match year {
            Some(v) => (signed_change(v), money::change_color(v)),
            None => ("—".into(), FAINT),
        };
        let y = rect.center().y;
        let change = line(
            p,
            Pos2::new(rect.right() - 8.0, y),
            Align2::RIGHT_CENTER,
            &text,
            bold(13.5),
            color,
            62.0,
        );
        let edge = change.left().min(rect.right() - 62.0) - 10.0;
        let rate = line(
            p,
            Pos2::new(edge, y),
            Align2::RIGHT_CENTER,
            &world.exchange_rate(me, other).text(),
            bold(14.0),
            PARCHMENT,
            110.0,
        );
        line(
            p,
            Pos2::new(rect.left() + 42.0, y),
            Align2::LEFT_CENTER,
            &name,
            body(14.0),
            PARCHMENT,
            rate.left() - rect.left() - 50.0,
        );
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(RichText::new(name).font(display(16.0)).color(BRASS_BRIGHT));
        let theirs = world.money_code(other);
        note(
            ui,
            format!("1 {theirs} costs {}.", rate_words(world, me, other)),
        );
        let ours = world.money_code(me);
        note(
            ui,
            format!("1 {ours} buys {}.", rate_words(world, other, me)),
        );
        if let Some(v) = year {
            let how = match v {
                ..=-1 => format!(
                    "Your money buys {} less of it than {since}.",
                    change_size(v)
                ),
                0 => format!("The rate is where it was {since}."),
                _ => format!(
                    "Your money buys {} more of it than {since}.",
                    change_size(v)
                ),
            };
            note(ui, how);
        }
        let whose = name_of(content, &other.0);
        note(
            ui,
            format!("{whose}: {}.", money::regime_words(world, other)),
        );
        note(ui, "Click to see the rate over time.");
    })
}
fn change_size(bps: i32) -> String {
    format!("{}.{}%", bps.abs() / 100, bps.abs() % 100 / 10)
}
fn signed_change(bps: i32) -> String {
    let sign = match bps {
        ..=-10 => "−",
        10.. => "+",
        _ => "",
    };
    format!("{sign}{}", change_size(bps))
}
/// One pair over time: units of the first money for one unit of the second.
fn rate_over_time(ui: &mut Ui, world: &World, one: &CountryId, other: &CountryId) {
    let rates = world.exchange_rate_history(one, other);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 96.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let (ours, theirs) = (world.money_code(one), world.money_code(other));
    if rates.len() < 2 || ours == theirs {
        let why = if ours == theirs {
            "Both use the same money."
        } else {
            "The rate over time is drawn from the second month on."
        };
        line(
            p,
            rect.center(),
            Align2::CENTER_CENTER,
            why,
            body(13.0),
            MUTED,
            rect.width() - 12.0,
        );
        return;
    }
    let values: Vec<f64> = rates
        .iter()
        .map(|r| r.units as f64 / r.per as f64)
        .collect();
    let low = values.iter().copied().fold(f64::MAX, f64::min);
    let high = values.iter().copied().fold(f64::MIN, f64::max);
    // A rate that hardly moves is drawn as the flat line it is.
    let middle = (low + high) / 2.0;
    let half = ((high - low) / 2.0).max(middle * 0.02) * 1.1;
    let inner = rect.shrink2(Vec2::new(8.0, 10.0));
    let at = |i: usize| {
        let x = inner.left() + inner.width() * i as f32 / (values.len() - 1) as f32;
        let up = ((values[i] - (middle - half)) / (2.0 * half)) as f32;
        Pos2::new(x, inner.bottom() - inner.height() * up)
    };
    let points: Vec<Pos2> = (0..values.len()).map(at).collect();
    p.add(Shape::line(points, Stroke::new(1.8_f32, BRASS_BRIGHT)));
    let best = |target: f64| values.iter().position(|v| *v == target).unwrap_or(0);
    for (i, anchor, y) in [
        (best(high), Align2::RIGHT_TOP, rect.top() + 3.0),
        (best(low), Align2::RIGHT_BOTTOM, rect.bottom() - 3.0),
    ] {
        line(
            p,
            Pos2::new(rect.right() - 6.0, y),
            anchor,
            &rates[i].text(),
            body(11.5),
            MUTED,
            120.0,
        );
    }
    if let Some(pointer) = response.hover_pos() {
        let share = ((pointer.x - inner.left()) / inner.width()).clamp(0.0, 1.0);
        let i = (share * (values.len() - 1) as f32).round() as usize;
        p.circle_filled(at(i), 3.5, BRASS_BRIGHT);
        let ago = values.len() - 1 - i;
        let when = match ago {
            0 => "At the last month's end".to_owned(),
            1 => "A month before".to_owned(),
            n => format!("{n} months before"),
        };
        response.on_hover_text(format!("{when}: 1 {theirs} = {} {ours}", rates[i].text()));
    }
}
/// Any currency of the world, each once, by the country that stands for it.
fn pick(ui: &mut Ui, content: &Content, world: &World, salt: &str, chosen: &mut CountryId) {
    egui::ComboBox::from_id_salt(salt)
        .width((ui.available_width() - 12.0).max(60.0))
        .truncate()
        .selected_text(name_of(content, &chosen.0))
        .show_ui(ui, |ui| {
            let mut all: Vec<_> = world
                .countries
                .keys()
                .map(|c| (name_of(content, &c.0), c))
                .collect();
            all.sort();
            for (name, c) in all {
                let label = format!("{name} · {}", world.money_code(c));
                ui.selectable_value(chosen, c.clone(), label);
            }
        });
}
impl Finance {
    pub(super) fn board(&mut self, ui: &mut Ui, content: &Content, world: &World) {
        let me = &world.player;
        let unit = world.money_unit(me);
        let rows = rows(content, world);
        theme::section(ui, "Exchange rates");
        note(
            ui,
            format!(
                "What one unit of each currency costs in {}, and how much more or less your money buys of it than a year ago (in the first year: than at the start).",
                unit.many
            ),
        );
        let (mut one, mut other) = self.pair.clone().unwrap_or_else(|| {
            let first = rows.first().cloned();
            (me.clone(), first.unwrap_or_else(|| me.clone()))
        });
        for c in &rows {
            let on = one == *me && other == *c;
            if row(ui, content, world, c, on).clicked() {
                (one, other) = (me.clone(), c.clone());
            }
        }
        ui.add_space(4.0);
        caption(ui, "Rate of any two currencies");
        ui.columns(2, |cells| {
            pick(&mut cells[0], content, world, "rate-one", &mut one);
            pick(&mut cells[1], content, world, "rate-other", &mut other);
        });
        let (ours, theirs) = (world.money_code(&one), world.money_code(&other));
        let today = world.exchange_rate(&one, &other).text();
        fact(
            ui,
            &format!("1 {theirs}, {}", money_name(world, &other)),
            &format!("{today} {ours}"),
            PARCHMENT,
        );
        rate_over_time(ui, world, &one, &other);
        self.pair = Some((one, other));
        note(ui, crate::sums::EXPLAINED);
    }
}
