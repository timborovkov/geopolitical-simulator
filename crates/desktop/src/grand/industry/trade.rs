//! Market rows and one good's trade: balance, suppliers and reserves.
use super::*;

pub(super) fn market_row(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    mine: &NationIndustry,
    good: Good,
    marked: bool,
) -> bool {
    let k = good.index();
    let market = &state.industry;
    let (rect, response) = row(ui, 38.0, good.label(), marked);
    let p = ui.painter();
    let mid = rect.center().y;
    icon_disc(p, Pos2::new(rect.left() + 22.0, mid), 13.0, good);
    let price = market.national_price(mine, good);
    let abroad = market.prices[k];
    let trend = world.home_price_trend(&world.player, good, 3);
    let right = rect.right() - 10.0;
    // Own position first: it is what the player can change.
    let gap = mine.made[k] - mine.need[k];
    let (words, color) = if mine.supply[k] < 940 {
        (format!("{}% met", mine.supply[k] / 10), BAD)
    } else if gap * 20 > mine.need[k] {
        (format!("sells {}", money(mine.exported[k])), GOOD)
    } else if gap * 20 < -mine.need[k] {
        (format!("buys {}", money(mine.imported[k])), INFO)
    } else {
        ("self-sufficient".into(), MUTED)
    };
    line(
        p,
        Pos2::new(right, mid),
        Align2::RIGHT_CENTER,
        &words,
        bold(13.0),
        color,
        104.0,
    );
    let price_right = right - 112.0;
    let tint = home::price_color(price);
    let beside = p.text(
        Pos2::new(price_right, mid + 1.0),
        Align2::RIGHT_CENTER,
        format!("world {}", index(abroad)),
        body(12.0),
        MUTED,
    );
    let price_right = beside.left() - 8.0;
    let shown = p.text(
        Pos2::new(price_right, mid),
        Align2::RIGHT_CENTER,
        index(price),
        display(17.0),
        tint,
    );
    if trend.abs() >= 4 {
        glyph(
            p,
            Pos2::new(shown.left() - 11.0, mid),
            if trend > 0 { "trend_up" } else { "trend_down" },
            14.0,
            tint,
        );
    }
    let mut left = price_right - 60.0;
    if rect.width() >= 440.0 {
        let chart = Rect::from_min_max(
            Pos2::new(left - 92.0, rect.top() + 9.0),
            Pos2::new(left, rect.bottom() - 9.0),
        );
        let history = &mine.home.history;
        let from = history.len().saturating_sub(24);
        let values: Vec<f32> = history[from..]
            .iter()
            .map(|h| h[k] as f32)
            .chain([price as f32])
            .collect();
        sparkline(p, chart, &values, good_color(good), Some(10_000.0), 2_000.0);
        left = chart.left() - 8.0;
    }
    line(
        p,
        Pos2::new(rect.left() + 42.0, mid),
        Align2::LEFT_CENTER,
        good.label(),
        bold(14.0),
        PARCHMENT,
        left - rect.left() - 44.0,
    );
    response
        .on_hover_ui(|ui| {
            let mut lines = vec![("Ordinary price".to_string(), "100".to_string(), MUTED)];
            lines.extend(
                world
                    .price_reasons(content, good)
                    .into_iter()
                    .map(|(l, v)| {
                        (
                            l,
                            theme::signed(i64::from(v)),
                            if v > 0 { WARN } else { INFO },
                        )
                    }),
            );
            breakdown(
                ui,
                &format!("World price of {}", good.lower()),
                (index(abroad), home::price_color(abroad)),
                &lines,
            );
            let heading = market.targets[k] - abroad;
            if heading.abs() >= 300 {
                note(ui, format!("Heading towards {}.", index(market.targets[k])));
            }
            note(ui, format!("At home it costs {}.", index(price)));
        })
        .clicked()
}
/// Home output, imports and exports against what the country needs.
pub(super) fn balance_strip(ui: &mut Ui, mine: &NationIndustry, good: Good) {
    let k = good.index();
    let (made, need) = (mine.made[k], mine.need[k]);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let p = ui.painter();
    let total = made.max(need).max(1) as f32;
    let own = made.min(need) as f32;
    let missing = (need - made.min(need) - mine.imported[k]).max(0) as f32;
    let bar = Rect::from_min_size(
        rect.min + Vec2::new(0.0, 22.0),
        Vec2::new(rect.width(), 14.0),
    );
    segments(
        p,
        bar,
        &[
            (own, good_color(good)),
            (mine.imported[k] as f32, INFO),
            (missing, BAD),
            (mine.exported[k] as f32, GOOD),
        ],
        total,
    );
    let mark = bar.left() + bar.width() * need as f32 / total;
    p.vline(
        mark.min(bar.right() - 1.0),
        bar.y_range().expand(3.0),
        Stroke::new(2.0_f32, PARCHMENT),
    );
    line(
        p,
        rect.left_top() + Vec2::new(0.0, 9.0),
        Align2::LEFT_CENTER,
        &format!("Need {}. Make {}.", money(need), money(made)),
        bold(13.5),
        PARCHMENT,
        rect.width(),
    );
    response.on_hover_ui(|ui| {
        let mut lines = vec![("Made at home".to_string(), money(made), PARCHMENT)];
        lines.push(("Imported".into(), money(mine.imported[k]), INFO));
        lines.push(("Exported".into(), money(-mine.exported[k]), GOOD));
        breakdown(
            ui,
            &format!("{} a year", good.label()),
            (
                format!("{}% met", mine.supply[k] / 10),
                theme::grade(mine.supply[k], 850, 940),
            ),
            &lines,
        );
        note(
            ui,
            format!("The country needs {}, marked on the bar.", money(need)),
        );
    });
}
pub(super) fn source_row(ui: &mut Ui, content: &Content, world: &World, s: &Supplier) {
    let (code, label) = match &s.origin {
        Origin::Power(id) => (Some(id.clone()), name_of(content, &id.0)),
        Origin::Region(r) => (
            None,
            rules(content)
                .and_then(|x| x.regions.get(r).cloned())
                .unwrap_or_else(|| r.clone()),
        ),
    };
    let opinion = code
        .as_ref()
        .and_then(|id| Some(state(world)?.opinion(&world.player, id)));
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    let p = ui.painter();
    let flag = Rect::from_center_size(
        rect.left_center() + Vec2::new(11.0, 0.0),
        Vec2::new(20.0, 15.0),
    );
    match &code {
        Some(id) => theme::paint_flag(ui.ctx(), p, flag, &id.0),
        None => glyph(p, flag.center(), "globe", 15.0, MUTED),
    }
    let name_width = (rect.width() * 0.4).min(170.0);
    line(
        p,
        rect.left_center() + Vec2::new(28.0, 0.0),
        Align2::LEFT_CENTER,
        &label,
        body(13.5),
        PARCHMENT,
        name_width,
    );
    let bar = Rect::from_min_max(
        Pos2::new(rect.left() + 34.0 + name_width, rect.center().y - 4.0),
        Pos2::new(rect.right() - 44.0, rect.center().y + 4.0),
    );
    p.rect_filled(bar, 1.0, INK);
    let mut fill = bar;
    fill.set_width(bar.width() * s.share as f32 / 1000.0);
    p.rect_filled(fill, 1.0, opinion.map_or(MUTED, opinion_color));
    p.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        format!("{}%", s.share / 10),
        bold(13.0),
        PARCHMENT,
    );
    response.on_hover_text(match opinion {
        Some(v) => format!(
            "{label}: {}, opinion {}.",
            opinion_word(v),
            theme::signed(i64::from(v))
        ),
        None => format!("Smaller states in {label}."),
    });
}
pub(super) fn reserve(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    mine: &NationIndustry,
    good: Good,
) -> Option<Outcome> {
    let k = good.index();
    let days = mine.stock[k] * 365 / mine.need[k].max(1);
    theme::meter(
        ui,
        days as f32 / 90.0,
        good_color(good),
        &format!("{days} days in store"),
    )
    .on_hover_text("Days of ordinary need. The reserve opens by itself when supplies run short.");
    let mut outcome = order_choice(
        ui,
        content,
        world,
        [
            (0, "None"),
            (30, "30 days"),
            (60, "60 days"),
            (90, "90 days"),
        ]
        .into_iter()
        .map(|(days, label)| {
            (
                order(IndustryOrder::SetReserve { good, days }),
                label,
                "vault",
                mine.reserve_days[k] == days,
            )
        })
        .collect(),
    );
    if mine.stock[k] > 0 {
        outcome = order_button(
            ui,
            content,
            world,
            order(IndustryOrder::SellReserve { good }),
            "Sell the reserve",
            "coins",
        )
        .or(outcome);
    }
    outcome
}
