//! Investment cards, the construction queue and the industry tiles.
use super::*;

pub(super) fn investment_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    mine: &NationIndustry,
    good: Good,
    investment: &Investment,
) -> Option<Outcome> {
    let k = good.index();
    let mut outcome = None;
    theme::card(ui, |ui| {
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
        let p = ui.painter();
        icon_disc(p, rect.left_center() + Vec2::new(19.0, 0.0), 18.0, good);
        let left = rect.left() + 48.0;
        let years = investment.payback.unwrap_or(999) as f32 / 10.0;
        let color = theme::grade(-(years * 10.0) as i32, -80, -50);
        let pays = p.text(
            Pos2::new(rect.right(), rect.top() + 12.0),
            Align2::RIGHT_CENTER,
            format!("{years:.1} years"),
            display(18.0),
            color,
        );
        p.text(
            Pos2::new(rect.right(), rect.top() + 32.0),
            Align2::RIGHT_CENTER,
            "to pay back",
            body(12.0),
            MUTED,
        );
        let width = pays.left().min(rect.right() - 64.0) - left - 8.0;
        line(
            p,
            Pos2::new(left, rect.top() + 12.0),
            Align2::LEFT_CENTER,
            good.info().industry,
            bold(16.0),
            PARCHMENT,
            width,
        );
        let price = state(world).map_or(10_000, |s| s.industry.prices[k]);
        let why = if mine.supply[k] < 940 {
            format!("You lack {}", good.lower())
        } else if price >= 11_000 {
            format!("Price is high at {}", index(price))
        } else if mine.need[k] > mine.made[k] * 11 / 10 {
            "Replaces imports".into()
        } else {
            "Steady seller".to_string()
        };
        line(
            p,
            Pos2::new(left, rect.top() + 32.0),
            Align2::LEFT_CENTER,
            &match provinces::first_site(content, world, good) {
                Some(place) => format!(
                    "{why}. {} a year. In {place}.",
                    signed_money(investment.gain)
                ),
                None => format!("{why}. {} a year.", signed_money(investment.gain)),
            },
            body(13.0),
            MUTED,
            width,
        );
        outcome = prime_order_button(
            ui,
            content,
            world,
            order(IndustryOrder::Expand { good }),
            "Build",
            "hammer",
        );
    });
    outcome
}
pub(super) fn queue(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    mine: &NationIndustry,
) -> Option<Outcome> {
    let mut outcome = None;
    let busy = mine.works.len().min(mine.crews as usize);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let p = ui.painter();
    for i in 0..mine.crews as usize {
        glyph(
            p,
            Pos2::new(rect.left() + 11.0 + 23.0 * i as f32, rect.center().y),
            "hard_hat",
            19.0,
            if i < busy {
                WARN
            } else {
                MUTED.gamma_multiply(0.6)
            },
        );
    }
    let from = rect.left() + 23.0 * mine.crews as f32 + 8.0;
    line(
        p,
        Pos2::new(from, rect.center().y),
        Align2::LEFT_CENTER,
        &format!("{busy} of {} crews working", mine.crews),
        body(13.5),
        MUTED,
        rect.right() - from,
    );
    response.on_hover_text("Each crew moves one project. The projects at the top go first.");
    if mine.works.is_empty() {
        empty(ui, "hard_hat", "Your crews are idle. Pick something above.");
    }
    for (i, works) in mine.works.iter().enumerate() {
        let active = i < mine.crews as usize;
        let title = match provinces::works_site(content, world, works.id) {
            Some(place) => format!("{} in {place}", works.kind.title()),
            None => works.kind.title(),
        };
        let left = works.days - works.done;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(rect, 1.0, if active { RAISED } else { ROW });
        let (name, color) = match works.kind {
            WorksKind::Expand { good } => (good_icon(good), good_color(good)),
            WorksKind::Modernise { good, .. } => ("wrench", good_color(good)),
            WorksKind::Crew => ("hard_hat", WARN),
        };
        glyph(
            &p,
            rect.left_center() + Vec2::new(18.0, -1.0),
            name,
            18.0,
            if active {
                color
            } else {
                color.gamma_multiply(0.6)
            },
        );
        let when = if active {
            format!("{} left", span(left))
        } else {
            "waiting".into()
        };
        let when = p.text(
            Pos2::new(rect.right() - 62.0, rect.center().y - 1.0),
            Align2::RIGHT_CENTER,
            when,
            body(13.0),
            MUTED,
        );
        line(
            &p,
            rect.left_center() + Vec2::new(36.0, -1.0),
            Align2::LEFT_CENTER,
            &title,
            bold(14.0),
            if active { PARCHMENT } else { MUTED },
            when.left() - rect.left() - 44.0,
        );
        let track = Rect::from_min_max(
            Pos2::new(rect.left() + 6.0, rect.bottom() - 4.0),
            Pos2::new(rect.right() - 6.0, rect.bottom() - 2.0),
        );
        p.rect_filled(track, 1.0, INK);
        let mut fill = track;
        fill.set_width(track.width() * works.done as f32 / works.days.max(1) as f32);
        p.rect_filled(fill, 1.0, color);
        response.on_hover_text(format!("{title}. Paid {}.", money(works.paid)));
        for (slot, name, label, action) in [
            (
                0.0,
                "caret_double_up",
                "Move to the front",
                IndustryOrder::Prioritise { works: works.id },
            ),
            (
                1.0,
                "close",
                "Cancel",
                IndustryOrder::Cancel { works: works.id },
            ),
        ] {
            let at = Rect::from_center_size(
                Pos2::new(rect.right() - 42.0 + slot * 26.0, rect.center().y - 1.0),
                Vec2::splat(24.0),
            );
            let action = order(action);
            let quote = world.strategy_quote(content, &world.player, &action);
            let hit = ui.interact(
                at,
                ui.id().with((works.id, name)),
                if quote.is_ok() {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            hit.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, quote.is_ok(), label)
            });
            if hit.hovered() && quote.is_ok() {
                p.rect_filled(at, 1.0, RAISED_HOVER);
            }
            glyph(
                &p,
                at.center(),
                name,
                14.0,
                if quote.is_ok() { PARCHMENT } else { FAINT },
            );
            if hit
                .on_hover_ui(|ui| quote_tooltip(ui, label, &quote))
                .clicked()
            {
                outcome = Some(Outcome::Order(action));
            }
        }
    }
    order_button(
        ui,
        content,
        world,
        order(IndustryOrder::TrainCrew),
        "Train another crew",
        "hard_hat",
    )
    .or(outcome)
}

// ---- Industry tiles --------------------------------------------------------------

fn margin_word(margin: i64) -> (&'static str, Color32) {
    match margin {
        ..0 => ("Losing money", BAD),
        0..100 => ("Thin profit", WARN),
        100..260 => ("Healthy profit", GOOD),
        _ => ("Booming", GOOD),
    }
}
/// A square card for one industry; true when clicked.
pub(super) fn industry_tile(
    ui: &mut Ui,
    world: &World,
    mine: &NationIndustry,
    books: &IndustryBooks,
    good: Good,
    open: bool,
) -> bool {
    let k = good.index();
    let level = mine.levels[k];
    let (rect, response) = row(ui, 92.0, good.info().industry, open);
    let p = ui.painter();
    let margin = world.industry_margin(&world.player, good);
    let (word, color) = margin_word(margin);
    let center = rect.left_top() + Vec2::new(29.0, 30.0);
    ring(
        p,
        center,
        20.0,
        3.0,
        if level > 0 {
            margin.max(0) as f32 / 400.0
        } else {
            0.0
        },
        color,
    );
    glyph(
        p,
        center,
        good_icon(good),
        20.0,
        if level > 0 { good_color(good) } else { FAINT },
    );
    p.text(
        Pos2::new(rect.right() - 9.0, rect.top() + 22.0),
        Align2::RIGHT_CENTER,
        if level > 0 {
            level.to_string()
        } else {
            "–".into()
        },
        display(24.0),
        if level > 0 { PARCHMENT } else { FAINT },
    );
    let building = mine.planned(good) - level;
    if building > 0 {
        p.text(
            Pos2::new(rect.right() - 9.0, rect.top() + 42.0),
            Align2::RIGHT_CENTER,
            format!("+{building}"),
            bold(12.5),
            WARN,
        );
    }
    let width = rect.width() - 18.0;
    line(
        p,
        Pos2::new(rect.left() + 9.0, rect.top() + 63.0),
        Align2::LEFT_CENTER,
        good.info().industry,
        bold(13.5),
        PARCHMENT,
        width,
    );
    let bottleneck = world
        .industry_bottleneck(&world.player, good)
        .filter(|(_, at)| level > 0 && *at < 97);
    let (words, color) = match bottleneck {
        _ if level == 0 => ("None yet".to_string(), FAINT),
        Some((g, at)) => (format!("{at}%: short of {}", g.lower()), WARN),
        None => (format!("{} a year", signed_money(books.profit[k])), color),
    };
    line(
        p,
        Pos2::new(rect.left() + 9.0, rect.top() + 80.0),
        Align2::LEFT_CENTER,
        &words,
        body(12.5),
        color,
        width,
    );
    response
        .on_hover_ui(|ui| {
            if level == 0 {
                note(ui, format!("You make no {}.", good.lower()));
                return;
            }
            let lines: Vec<_> = world
                .industry_profit_lines(&world.player, good)
                .into_iter()
                .map(|(l, v)| (l, signed_money(v), sign_color(v)))
                .collect();
            breakdown(ui, word, (signed_money(books.profit[k]), color), &lines);
        })
        .clicked()
}
pub(super) fn industry_detail(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    mine: &NationIndustry,
    good: Good,
) -> Option<Outcome> {
    let k = good.index();
    let mut outcome = None;
    theme::card(ui, |ui| {
        text(
            ui,
            format!("{}, level {}", good.info().industry, mine.levels[k]),
            display(18.0),
            BRASS_BRIGHT,
        );
        // What goes in, what comes out.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for (input, _) in good.info().inputs {
                let met = mine.supply[input.index()] / 10;
                chip(
                    ui,
                    good_icon(*input),
                    &format!("{} {met}%", input.label()),
                    if met >= 97 { good_color(*input) } else { BAD },
                )
                .on_hover_text(format!("{met}% of the {} you need arrives.", input.lower()));
            }
            ui.label(icon_text("arrow_right", 14.0, MUTED));
            chip(ui, good_icon(good), good.label(), good_color(good));
        });
        if good.info().extracted {
            let cap = world.industry_cap(&world.player, good);
            let share = mine.levels[k] as f32 / cap.max(1) as f32;
            theme::meter(
                ui,
                share,
                good_color(good),
                &format!("Deposits in use: {} of {cap}", mine.levels[k]),
            )
            .on_hover_text("Energy research opens deposits that are out of reach today.");
        }
        outcome = prime_order_button(
            ui,
            content,
            world,
            order(IndustryOrder::Expand { good }),
            "Build a level",
            "hammer",
        );
        small_head(ui, "Or choose the province");
        outcome = provinces::site_choice(ui, content, world, good).or(outcome.take());
        if mine.levels[k] > 0 {
            small_head(ui, "How it is run");
            let method = |m: PlantMethod| {
                let (label, icon) = match m {
                    PlantMethod::Standard => ("Standard", "factory"),
                    PlantMethod::Labour => ("Jobs first", "users"),
                    PlantMethod::Clean => ("Clean", "leaf"),
                    PlantMethod::Automated => ("Robots", "robot"),
                    PlantMethod::Smart => ("Self-run", "brain"),
                };
                (
                    order(IndustryOrder::Modernise { good, method: m }),
                    label,
                    icon,
                    mine.methods[k] == m,
                )
            };
            outcome = order_choice(
                ui,
                content,
                world,
                PlantMethod::ALL.into_iter().map(method).collect(),
            )
            .or(outcome.take());
        }
    });
    outcome
}
