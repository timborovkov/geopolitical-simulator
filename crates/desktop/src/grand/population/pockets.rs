//! The page about classes and professions: what people earn, own and buy.
use super::super::politics::party_color;
use super::*;

pub(super) const CLASS_LOOK: [Color32; WEALTH_CLASSES] = [
    Color32::from_rgb(150, 92, 72),
    Color32::from_rgb(88, 142, 168),
    Color32::from_rgb(204, 172, 92),
];
fn dollars(v: i64) -> String {
    let a = v.abs();
    let text = match a {
        0..=9_999 => format!("{a}"),
        10_000..=999_999 => format!("{}k", a / 1000),
        1_000_000..=999_999_999 => format!("{}.{}m", a / 1_000_000, a / 100_000 % 10),
        _ => format!("{}.{}bn", a / 1_000_000_000, a / 100_000_000 % 10),
    };
    format!("{}${text}", if v < 0 { "−" } else { "" })
}
/// One column for the start and every year since, the lower class at the bottom.
fn history(ui: &mut Ui, rows: &[[i32; WEALTH_CLASSES]]) {
    let shown = &rows[rows.len().saturating_sub(30)..];
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 84.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let area = rect.shrink(5.0);
    let step = (area.width() / shown.len().max(1) as f32).min(36.0);
    let gap = if step > 6.0 { 1.0 } else { 0.0 };
    for (i, row) in shown.iter().enumerate() {
        let left = area.left() + i as f32 * step;
        let mut y = area.bottom();
        for (v, color) in row.iter().zip(CLASS_LOOK) {
            let height = area.height() * *v as f32 / 1000.0;
            p.rect_filled(
                Rect::from_min_max(Pos2::new(left, y - height), Pos2::new(left + step - gap, y)),
                0.0,
                color,
            );
            y -= height;
        }
    }
    let at = response
        .hover_pos()
        .map(|pos| (((pos.x - area.left()) / step).max(0.0) as usize).min(shown.len() - 1));
    response.on_hover_ui(|ui| {
        let Some(at) = at else {
            return;
        };
        let year = rows.len() - shown.len() + at;
        let title = if at + 1 == shown.len() {
            "Today".to_string()
        } else {
            format!("1 January {}", 2000 + year)
        };
        let lines: Vec<_> = WealthClass::ALL
            .iter()
            .zip(shown[at])
            .map(|(c, v)| {
                (
                    c.label().to_string(),
                    format!("{}.{}%", v / 10, v % 10),
                    CLASS_LOOK[*c as usize],
                )
            })
            .collect();
        breakdown(ui, "Classes", (title, PARCHMENT), &lines);
    });
}
/// Part of a row that each of its three figures takes.
const COLUMN: f32 = 0.17;
fn trade_column(row: Rect, i: usize) -> f32 {
    row.right() - 6.0 - row.width() * COLUMN * (2 - i) as f32
}
fn trade_head(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
    for (i, text) in ["People", "Wealth", "Income a head"].iter().enumerate() {
        line(
            ui.painter(),
            Pos2::new(trade_column(rect, i), rect.center().y),
            Align2::RIGHT_CENTER,
            text,
            body(11.0),
            MUTED,
            rect.width() * COLUMN - 2.0,
        );
    }
}
/// How a profession would vote, where people choose between parties.
fn votes(ui: &mut Ui, world: &World, t: &TradeView) {
    let me = &world.player;
    let votes = world.profession_vote(me, t.job);
    let Some(p) = world.politics_of(me).filter(|_| !votes.is_empty()) else {
        return;
    };
    theme::section(
        ui,
        &format!("{}: how they would vote", eco_table().jobs[t.job].name),
    );
    for (id, share) in votes.iter().filter(|(_, v)| *v >= 10).take(6) {
        let Some(party) = p.party(id) else {
            continue;
        };
        let (rect, response) = row(ui, 20.0, &party.name, false);
        let painter = ui.painter();
        let y = rect.center().y;
        painter.circle_filled(Pos2::new(rect.left() + 9.0, y), 4.0, party_color(p, id));
        line(
            painter,
            Pos2::new(rect.left() + 20.0, y),
            Align2::LEFT_CENTER,
            &party.name,
            body(12.0),
            PARCHMENT,
            rect.width() * 0.7,
        );
        line(
            painter,
            Pos2::new(rect.right() - 8.0, y),
            Align2::RIGHT_CENTER,
            &format!("{}.{}%", share / 10, share % 10),
            body(12.0),
            PARCHMENT,
            rect.width() * 0.2,
        );
        response.on_hover_text(format!(
            "{} has {}.{}% among all voters today.",
            party.name,
            party.support / 10,
            party.support % 10
        ));
    }
}
fn trade_row(ui: &mut Ui, t: &TradeView, on: bool) -> Response {
    let name = &eco_table().jobs[t.job].name;
    let (rect, response) = row(ui, 24.0, name, on);
    let p = ui.painter();
    p.rect_filled(
        Rect::from_center_size(rect.left_center() + Vec2::new(9.0, 0.0), Vec2::splat(8.0)),
        1.0,
        CLASS_LOOK[t.class as usize],
    );
    line(
        p,
        rect.left_center() + Vec2::new(20.0, 0.0),
        Align2::LEFT_CENTER,
        name,
        bold(13.0),
        PARCHMENT,
        rect.width() * 0.44,
    );
    let gap = t.wealth - t.hopes;
    let cells = [
        (count_text(t.people), MUTED),
        (format!("{}", t.wealth / 100), PARCHMENT),
        (
            dollars(t.each(t.income)),
            if gap < -200 {
                BAD
            } else if gap > 200 {
                GOOD
            } else {
                PARCHMENT
            },
        ),
    ];
    for (i, (text, color)) in cells.iter().enumerate() {
        line(
            p,
            Pos2::new(trade_column(rect, i), rect.center().y),
            Align2::RIGHT_CENTER,
            text,
            body(12.5),
            *color,
            rect.width() * COLUMN - 4.0,
        );
    }
    response
}
fn purchases(ui: &mut Ui, t: &TradeView) {
    let spent: i64 = t.wants.iter().sum();
    let most = t.wants.iter().copied().max().unwrap_or(1).max(1);
    let mut rows: Vec<usize> = (0..ECO_NEEDS).filter(|n| t.wants[*n] > 0).collect();
    rows.sort_by_key(|n| (-t.wants[*n], *n));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for n in rows {
            let need = &eco_table().needs[n];
            let (want, met) = (t.wants[n], t.met[n]);
            let (rect, response) = row(ui, 21.0, &need.name, false);
            let p = ui.painter();
            line(
                p,
                rect.left_center() + Vec2::new(8.0, 0.0),
                Align2::LEFT_CENTER,
                &need.name,
                body(13.0),
                PARCHMENT,
                rect.width() * 0.42,
            );
            let bar = Rect::from_min_max(
                Pos2::new(rect.left() + rect.width() * 0.46, rect.top() + 6.0),
                Pos2::new(rect.right() - 116.0, rect.bottom() - 6.0),
            );
            let got = want as f32 * met as f32 / 1000.0;
            segments(
                p,
                bar,
                &[(got, GOOD), (want as f32 - got, BAD)],
                most as f32,
            );
            let share = want * 1000 / spent.max(1);
            for (right, text, color) in [
                (62.0, dollars(t.each(want)), PARCHMENT),
                (6.0, format!("{}.{}%", share / 10, share % 10), MUTED),
            ] {
                line(
                    p,
                    Pos2::new(rect.right() - right, rect.center().y),
                    Align2::RIGHT_CENTER,
                    &text,
                    body(12.5),
                    color,
                    52.0,
                );
            }
            response.on_hover_ui(|ui| {
                ui.label(format!(
                    "{} a year for one person, {}.{}% of what they spend.",
                    dollars(t.each(want)),
                    share / 10,
                    share % 10
                ));
                ui.label(format!(
                    "The shops can deliver {}.{}% of it.",
                    met / 10,
                    met % 10
                ));
                let goods: Vec<&str> = need
                    .goods
                    .iter()
                    .map(|(g, _)| eco_table().goods[*g].name.as_str())
                    .collect();
                note(ui, format!("Met by: {}.", goods.join(", ").to_lowercase()));
            });
        }
    });
}
impl Population {
    pub(super) fn classes(&mut self, ui: &mut Ui, world: &World) {
        let code = &world.player.0;
        let past = world.class_history(code);
        let trades = world.trades_in(code);
        let (Some(now), false) = (past.last(), trades.is_empty()) else {
            empty(ui, "users", "This campaign does not follow incomes.");
            return;
        };
        let first = past[0];
        ui.columns(WEALTH_CLASSES, |cells| {
            for (c, cell) in WealthClass::ALL.iter().zip(cells) {
                let i = *c as usize;
                let change = now[i] - first[i];
                let value = format!("{}.{}%", now[i] / 10, now[i] % 10);
                page::figure(cell, "coins", CLASS_LOOK[i], &value, c.label()).on_hover_text(
                    format!(
                        "{}{}.{} points since 1 January 2000. {}",
                        if change < 0 { "−" } else { "+" },
                        change.abs() / 10,
                        change.abs() % 10,
                        c.rule(),
                    ),
                );
            }
        });
        ui.add_space(4.0);
        history(ui, &past);
        theme::section(ui, "Professions");
        let job = self
            .trade
            .filter(|j| trades.iter().any(|t| t.job == *j))
            .unwrap_or(eco_job::LABOURER);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            trade_head(ui);
            for t in &trades {
                let response = trade_row(ui, t, t.job == job).on_hover_text(format!(
                    "{} workers and their families, {}. Income is after tax, for one person a year: \
                     {}% of the national median. They think they are owed a wealth of {}.",
                    count_text(t.workers),
                    t.class.label().to_lowercase(),
                    t.of_median,
                    t.hopes / 100
                ));
                if response.clicked() {
                    self.trade = Some(t.job);
                }
            }
        });
        let Some(t) = trades.iter().find(|t| t.job == job) else {
            return;
        };
        theme::section(
            ui,
            &format!("{}: what they buy", eco_table().jobs[job].name),
        );
        let spent: i64 = t.wants.iter().sum();
        ui.columns(3, |cells| {
            for (cell, (icon, value, caption, about)) in cells.iter_mut().zip([
                (
                    "coins",
                    t.each(t.income),
                    "income a head",
                    "Wages, profits, pensions and benefits after tax, a year.",
                ),
                (
                    "storefront",
                    t.each(spent),
                    "spending a head",
                    "What they want to buy in a year at today's prices.",
                ),
                (
                    "bank",
                    t.each(t.savings),
                    "savings a head",
                    "Families like to keep eight weeks of income.",
                ),
            ]) {
                page::figure(cell, icon, BRASS_BRIGHT, &dollars(value), caption)
                    .on_hover_text(about);
            }
        });
        ui.add_space(4.0);
        purchases(ui, t);
        note(
            ui,
            "Dollars of 2000. Red marks what the shops cannot deliver. Point at a line to see \
             which goods meet the need.",
        );
        votes(ui, world, t);
    }
}
