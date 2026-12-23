//! The home market: prices with their causes, buyers and sellers, policies, supply
//! chains, companies and jobs, and what is short.
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::grand) enum Page {
    #[default]
    Price,
    Trade,
    Rules,
}
/// Dear, ordinary or cheap.
pub(super) fn price_color(price: i32) -> Color32 {
    match price {
        12_500.. => BAD,
        10_800.. => WARN,
        9_201.. => PARCHMENT,
        _ => INFO,
    }
}
fn home(order: HomeOrder) -> StrategyAction {
    StrategyAction::Industry(IndustryOrder::Home(order))
}
/// Identity colours of the sources and buyers, the same on every bar.
fn buyer_color(buyer: HomeBuyer) -> Color32 {
    match buyer {
        HomeBuyer::Homes => Color32::from_rgb(236, 200, 92),
        HomeBuyer::Industry => Color32::from_rgb(150, 176, 206),
        HomeBuyer::State => Color32::from_rgb(124, 140, 255),
        HomeBuyer::Builders => Color32::from_rgb(222, 150, 96),
        HomeBuyer::Forces => Color32::from_rgb(150, 172, 104),
        HomeBuyer::Stocks => Color32::from_rgb(178, 144, 240),
    }
}
const STORED: Color32 = Color32::from_rgb(178, 144, 240);
const ABROAD: Color32 = Color32::from_rgb(56, 196, 158);
const UNSOLD: Color32 = Color32::from_rgb(162, 160, 150);

/// One stacked bar with a caption and a colour key under it.
fn flow_bar(ui: &mut Ui, title: &str, parts: &[(&str, i64, Color32)], total: i64) {
    let sum: i64 = parts.iter().map(|p| p.1).sum();
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let p = ui.painter();
    line(
        p,
        rect.left_top() + Vec2::new(0.0, 8.0),
        Align2::LEFT_CENTER,
        title,
        bold(13.5),
        PARCHMENT,
        rect.width() - 80.0,
    );
    p.text(
        Pos2::new(rect.right(), rect.top() + 8.0),
        Align2::RIGHT_CENTER,
        money(sum),
        bold(13.5),
        PARCHMENT,
    );
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + 18.0),
        rect.right_bottom(),
    );
    let drawn: Vec<(f32, Color32)> = parts.iter().map(|(_, v, c)| (*v as f32, *c)).collect();
    segments(p, bar, &drawn, total.max(1) as f32);
    let shown: Vec<_> = parts.iter().filter(|(_, v, _)| *v > 0).collect();
    response.on_hover_ui(|ui| {
        let lines: Vec<_> = shown
            .iter()
            .map(|(label, v, color)| {
                (
                    label.to_string(),
                    format!("{}  {}%", money(*v), v * 100 / sum.max(1)),
                    *color,
                )
            })
            .collect();
        breakdown(ui, title, (money(sum), PARCHMENT), &lines);
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 1.0);
        for (label, v, color) in shown {
            // Slivers stay on the bar and in the tooltip.
            if v * 100 < sum * 2 {
                continue;
            }
            let words = format!("{label} {}%", v * 100 / sum.max(1));
            let galley = ui.painter().layout_no_wrap(words, body(12.5), MUTED);
            let (key, _) =
                ui.allocate_exact_size(Vec2::new(galley.size().x + 13.0, 15.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(
                Rect::from_center_size(key.left_center() + Vec2::new(4.0, 0.0), Vec2::splat(8.0)),
                0.0,
                *color,
            );
            p.galley(
                Pos2::new(key.left() + 13.0, key.center().y - galley.size().y / 2.0),
                galley,
                MUTED,
            );
        }
    });
}
/// Home and world price over the last three years on one scale.
fn price_chart(ui: &mut Ui, world: &World, good: Good) {
    let (Some(state), Some(mine)) = (state(world), world.home_market(&world.player)) else {
        return;
    };
    let k = good.index();
    let tail = |rows: &[[i32; GOODS]], now: i32| -> Vec<f32> {
        rows[rows.len().saturating_sub(36)..]
            .iter()
            .map(|h| h[k] as f32 / 100.0)
            .chain([now as f32 / 100.0])
            .collect()
    };
    let here = tail(&mine.history, mine.prices[k]);
    let there = tail(&state.industry.history, state.industry.prices[k]);
    let count = here.len().max(there.len()).max(2);
    let all = || here.iter().chain(&there).copied().chain([100.0]);
    let (low, high) = (
        all().fold(f32::MAX, f32::min),
        all().fold(f32::MIN, f32::max),
    );
    let slack = ((20.0 - (high - low)) / 2.0).max(2.0);
    let (low, high) = (low - slack, high + slack);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 84.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(8.0, 8.0),
        rect.max - Vec2::new(34.0, 8.0),
    );
    let y = |v: f32| plot.bottom() - plot.height() * (v - low) / (high - low);
    p.hline(
        plot.x_range(),
        y(100.0),
        Stroke::new(1.0_f32, LINE.gamma_multiply(0.9)),
    );
    p.text(
        Pos2::new(rect.right() - 6.0, y(100.0)),
        Align2::RIGHT_CENTER,
        "100",
        body(12.0),
        MUTED,
    );
    for (values, color, width) in [(&there, MUTED, 1.4_f32), (&here, good_color(good), 2.2)] {
        let from = count - values.len();
        let at = |i: usize, v: f32| {
            Pos2::new(
                plot.left() + plot.width() * (from + i) as f32 / (count - 1) as f32,
                y(v),
            )
        };
        let mut points: Vec<Pos2> = values.iter().enumerate().map(|(i, v)| at(i, *v)).collect();
        if points.len() == 1 {
            points.insert(0, Pos2::new(plot.left(), points[0].y));
        }
        let end = *points.last().expect("a point");
        p.add(Shape::line(points, Stroke::new(width, color)));
        p.circle_filled(end, 2.6, color);
    }
    response.on_hover_text(format!(
        "The last {} months. The bright line is your home price, the grey one the world price.",
        count - 1
    ));
}
/// Price now, why, who supplies and who buys.
pub(super) fn price_page(ui: &mut Ui, content: &Content, world: &World, good: Good) {
    let me = &world.player;
    let price = world.home_price(me, good);
    let abroad = state(world).map_or(10_000, |s| s.industry.prices[good.index()]);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
    let p = ui.painter();
    let half = rect.width() / 2.0;
    let trend = world.home_price_trend(me, good, 12);
    for (x, label, value, detail) in [
        (
            0.0,
            "At home",
            price,
            format!("{}% in a year", theme::signed(i64::from(trend))),
        ),
        (
            half,
            "World",
            abroad,
            format!(
                "{}% in a year",
                theme::signed(i64::from(
                    state(world).map_or(0, |s| s.industry.price_trend(good, 12)),
                ))
            ),
        ),
    ] {
        let left = rect.left() + x;
        let shown = p.text(
            Pos2::new(left, rect.top() + 25.0),
            Align2::LEFT_CENTER,
            index(value),
            display(28.0),
            price_color(value),
        );
        line(
            p,
            Pos2::new(shown.right() + 9.0, rect.top() + 16.0),
            Align2::LEFT_CENTER,
            label,
            bold(13.5),
            PARCHMENT,
            half - shown.width() - 14.0,
        );
        line(
            p,
            Pos2::new(shown.right() + 9.0, rect.top() + 33.0),
            Align2::LEFT_CENTER,
            &detail,
            body(12.5),
            MUTED,
            half - shown.width() - 14.0,
        );
    }
    price_chart(ui, world, good);
    small_head(ui, "Why this price");
    let mut lines = vec![("World price".to_string(), (abroad + 50) / 100, false)];
    lines.extend(
        world
            .home_price_reasons(me, good)
            .into_iter()
            .map(|(l, v)| (l, v, true)),
    );
    for (label, v, part) in &lines {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
        let p = ui.painter();
        let color = match (part, *v > 0) {
            (false, _) => PARCHMENT,
            (true, true) => WARN,
            (true, false) => INFO,
        };
        p.text(
            rect.right_center(),
            Align2::RIGHT_CENTER,
            if *part {
                theme::signed(i64::from(*v))
            } else {
                v.to_string()
            },
            bold(13.0),
            color,
        );
        line(
            p,
            rect.left_center(),
            Align2::LEFT_CENTER,
            label,
            body(13.5),
            PARCHMENT,
            rect.width() - 50.0,
        );
        if !*part {
            response.on_hover_ui(|ui| {
                let lines: Vec<_> = world
                    .price_reasons(content, good)
                    .into_iter()
                    .map(|(l, v)| {
                        (
                            l,
                            theme::signed(i64::from(v)),
                            if v > 0 { WARN } else { INFO },
                        )
                    })
                    .collect();
                breakdown(
                    ui,
                    "The world price, from 100",
                    (index(abroad), price_color(abroad)),
                    &lines,
                );
            });
        }
    }
    ui.add_space(5.0);
    let f = world.home_flows(me, good);
    let supply = [
        ("Made here", f.made - f.unsold, good_color(good)),
        ("Imports", f.imported, ABROAD),
        ("From stocks", f.stocks, STORED),
        ("Missing", f.missing, BAD),
        ("Unsold", f.unsold, UNSOLD),
    ];
    let mut demand: Vec<(&str, i64, Color32)> = HomeBuyer::ALL
        .iter()
        .map(|b| (b.label(), f.demand[*b as usize], buyer_color(*b)))
        .collect();
    demand.push(("Exports", f.exported, ABROAD));
    let sum = |parts: &[(&str, i64, Color32)]| parts.iter().map(|p| p.1).sum::<i64>();
    let total = sum(&supply).max(sum(&demand));
    flow_bar(ui, "Supply a year", &supply, total);
    ui.add_space(4.0);
    flow_bar(ui, "Demand a year", &demand, total);
    if let Some(home) = world.home_market(me)
        && good != Good::Services
    {
        let shelf = home.shelves[good.index()];
        theme::meter(
            ui,
            (shelf as f32 / 1000.0).min(1.0),
            STORED,
            &format!("Shops and factories hold {}% of usual stocks", shelf / 10),
        )
        .on_hover_text(
            "Stocks cover a gap for some weeks. When they are gone, shelves empty and prices jump.",
        );
    }
}
type Choices = Vec<(StrategyAction, &'static str, &'static str, bool)>;
/// Everything the government can decide about one good at home.
pub(super) fn rules_page(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    good: Good,
) -> Option<Outcome> {
    let market = world.home_market(&world.player)?;
    let mine = world.national_industry(&world.player)?;
    let policy = *market.policy(good);
    let k = good.index();
    let mut outcome = None;
    let choose = |ui: &mut Ui, title: &str, options: Choices, outcome: &mut Option<Outcome>| {
        small_head(ui, title);
        if let Some(o) = order_choice(ui, content, world, options) {
            *outcome = Some(o);
        }
    };
    choose(
        ui,
        "Price cap",
        [(0, "Free"), (120, "120"), (100, "100"), (85, "85")]
            .into_iter()
            .map(|(percent, label)| {
                (
                    home(HomeOrder::CapPrice { good, percent }),
                    label,
                    "scales",
                    policy.cap == percent,
                )
            })
            .collect(),
        &mut outcome,
    );
    choose(
        ui,
        "Sales tax",
        [(0, "None"), (5, "5%"), (10, "10%"), (20, "20%")]
            .into_iter()
            .map(|(percent, label)| {
                (
                    home(HomeOrder::TaxSales { good, percent }),
                    label,
                    "receipt",
                    policy.tax == percent,
                )
            })
            .collect(),
        &mut outcome,
    );
    if mine.levels[k] > 0 {
        choose(
            ui,
            "Support for makers",
            [(0, "None"), (5, "5%"), (10, "10%"), (20, "20%")]
                .into_iter()
                .map(|(percent, label)| {
                    (
                        home(HomeOrder::Subsidise { good, percent }),
                        label,
                        "coins",
                        policy.subsidy == percent,
                    )
                })
                .collect(),
            &mut outcome,
        );
    }
    choose(
        ui,
        "Licences for new plants",
        [
            (HomeLicence::Few, "Few", "lock"),
            (HomeLicence::Open, "Open", "handshake"),
            (HomeLicence::Fast, "Fast track", "caret_double_up"),
        ]
        .into_iter()
        .map(|(rule, label, icon)| {
            (
                home(HomeOrder::Licence { good, rule }),
                label,
                icon,
                policy.licence == rule,
            )
        })
        .collect(),
        &mut outcome,
    );
    small_head(ui, "Decisions");
    let mut press = |ui: &mut Ui, order: HomeOrder, label: &str, icon: &str| {
        if let Some(o) = order_button(ui, content, world, home(order), label, icon) {
            outcome = Some(o);
        }
    };
    if !matches!(good, Good::Services | Good::Arms) {
        press(
            ui,
            HomeOrder::Ration {
                good,
                on: !policy.ration,
            },
            if policy.ration {
                "End rationing"
            } else {
                "Ration households"
            },
            "users",
        );
        press(
            ui,
            HomeOrder::EmergencyContract { good },
            "Sign an emergency contract",
            "boat",
        );
    }
    if mine.stock[k] > 0 {
        press(
            ui,
            HomeOrder::ReleaseStock { good },
            "Release a month of reserves",
            "vault",
        );
    }
    if mine.levels[k] > 0 {
        press(
            ui,
            HomeOrder::Champion {
                good,
                on: !policy.champion,
            },
            if policy.champion {
                "Stop backing this industry"
            } else {
                "Back as a national champion"
            },
            "star",
        );
        note(ui, format!("The state owns {}% of it.", market.owned[k]));
        for (order, label, icon, warning) in [
            (
                HomeOrder::Nationalise { good },
                "Nationalise",
                "bank",
                "Investors everywhere in the country will notice.",
            ),
            (
                HomeOrder::Privatise { good },
                "Privatise",
                "handshake",
                "The profits go with it.",
            ),
        ] {
            if let Some(o) =
                confirm_order_button(ui, content, world, home(order), label, icon, warning)
            {
                outcome = Some(o);
            }
        }
    }
    outcome
}

// ---- What is short ---------------------------------------------------------------

/// Troubles at home with their cause and a remedy one click away.
pub(super) fn warnings(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    most: usize,
) -> (Option<Good>, Option<Outcome>) {
    let found = world.home_warnings(content, &world.player);
    let (mut look, mut outcome) = (None, None);
    for w in found.iter().take(most) {
        let color = if w.weight >= 30 { BAD } else { WARN };
        let (rect, response) = row(ui, 40.0, &w.text, false);
        let p = ui.painter();
        icon_disc(p, rect.left_center() + Vec2::new(24.0, 0.0), 13.0, w.good);
        let left = rect.left() + 46.0;
        let width = rect.width() - 56.0;
        line(
            p,
            Pos2::new(left, rect.top() + 12.0),
            Align2::LEFT_CENTER,
            &w.text,
            bold(14.0),
            color,
            width,
        );
        line(
            p,
            Pos2::new(left, rect.top() + 28.0),
            Align2::LEFT_CENTER,
            &w.advice,
            body(12.5),
            MUTED,
            width,
        );
        if response
            .on_hover_text(format!("{}.\nClick to see its market.", w.advice))
            .clicked()
        {
            look = Some(w.good);
        }
        if let Some(remedy) = &w.remedy {
            let (label, icon) = remedy_label(remedy);
            outcome =
                order_button(ui, content, world, order(remedy.clone()), &label, icon).or(outcome);
        }
    }
    if found.len() > most {
        note(ui, format!("And {} smaller worries.", found.len() - most));
    }
    (look, outcome)
}
fn remedy_label(remedy: &IndustryOrder) -> (String, &'static str) {
    match remedy {
        IndustryOrder::Expand { good } => (
            format!("Expand {}", good.info().industry.to_lowercase()),
            "hard_hat",
        ),
        IndustryOrder::SetTariff { good, .. } => {
            (format!("Drop the {} tariff", good.lower()), "receipt")
        }
        IndustryOrder::SetReserve { days, .. } => {
            (format!("Build a reserve of {days} days"), "vault")
        }
        IndustryOrder::Home(home) => match home {
            HomeOrder::SettleStrike => ("Settle the strike".into(), "handshake"),
            HomeOrder::CapPrice { .. } => ("Lift the price cap".into(), "scales"),
            HomeOrder::ReleaseStock { .. } => ("Release a month of reserves".into(), "vault"),
            HomeOrder::EmergencyContract { .. } => ("Sign an emergency contract".into(), "boat"),
            HomeOrder::Subsidise { percent, .. } => {
                (format!("Support the makers with {percent}%"), "coins")
            }
            _ => ("Act".into(), "check"),
        },
        _ => ("Act".into(), "check"),
    }
}

// ---- Supply chains ----------------------------------------------------------------

/// What goes into a good and what it goes into, with the weak link marked.
pub(super) fn chain_page(ui: &mut Ui, world: &World, mine: &NationIndustry) -> Option<Good> {
    let mut look = None;
    note(
        ui,
        "Click a good to follow it up or down the chain. Red links are short.",
    );
    ui.add_space(3.0);
    // Goods in the order they are made: ground, materials, parts, finished.
    let tiers: [(&str, &[Good]); 4] = [
        (
            "From the ground",
            &[Good::Oil, Good::Gas, Good::Coal, Good::Metals, Good::Grain],
        ),
        ("Materials", &[Good::Chemicals, Good::Steel]),
        (
            "Machines and parts",
            &[Good::Machinery, Good::Electronics, Good::Services],
        ),
        (
            "Finished goods",
            &[Good::Consumer, Good::Vehicles, Good::Pharma, Good::Arms],
        ),
    ];
    let chosen = chosen_good();
    let feeds = |from: Good, to: Good| {
        to.info().inputs.iter().any(|(g, _)| *g == from) && mine.levels[to.index()] > 0
    };
    let size = Vec2::new(ui.available_width(), 4.0 * 74.0);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let mut boxes = vec![];
    for (t, (title, goods)) in tiers.iter().enumerate() {
        let top = area.top() + t as f32 * 74.0;
        line(
            ui.painter(),
            Pos2::new(area.left(), top + 8.0),
            Align2::LEFT_CENTER,
            title,
            body(12.5),
            MUTED,
            area.width(),
        );
        let gap = 5.0;
        let width = (area.width() - gap * (goods.len() - 1) as f32) / goods.len() as f32;
        for (i, good) in goods.iter().enumerate() {
            let left = area.left() + i as f32 * (width + gap);
            boxes.push((
                *good,
                Rect::from_min_size(Pos2::new(left, top + 17.0), Vec2::new(width, 38.0)),
            ));
        }
    }
    let place = |good: Good| {
        boxes
            .iter()
            .find(|(g, _)| *g == good)
            .map(|(_, r)| *r)
            .expect("every good has a place")
    };
    for (to, _) in &boxes {
        for (from, _) in to.info().inputs {
            let touches = *to == chosen || *from == chosen;
            if !feeds(*from, *to) || !touches {
                continue;
            }
            let short = mine.supply[from.index()] < 930;
            let (a, b) = (place(*from), place(*to));
            let color = if short { BAD } else { good_color(*from) };
            let stroke = Stroke::new(
                if short { 2.6_f32 } else { 1.8 },
                color.gamma_multiply(0.85),
            );
            let path = if a.top() < b.top() {
                vec![a.center_bottom(), b.center_top()]
            } else if a.top() > b.top() {
                vec![a.center_top(), b.center_bottom()]
            } else {
                // Neighbours in one row are joined underneath.
                let low = Vec2::new(0.0, 7.0);
                vec![
                    a.center_bottom(),
                    a.center_bottom() + low,
                    b.center_bottom() + low,
                    b.center_bottom(),
                ]
            };
            ui.painter().add(Shape::line(path, stroke));
        }
    }
    for (good, rect) in &boxes {
        let k = good.index();
        let linked = *good == chosen || feeds(*good, chosen) || feeds(chosen, *good);
        let response = ui.interact(*rect, ui.id().with(("chain", k)), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, good.label())
        });
        let p = ui.painter();
        let fill = if response.hovered() {
            RAISED_HOVER
        } else if *good == chosen {
            theme::CHOSEN
        } else {
            RAISED
        };
        p.rect_filled(*rect, 0.0, fill);
        let short = mine.supply[k] < 930 && mine.need[k] > 0;
        p.rect_stroke(
            *rect,
            0.0,
            Stroke::new(
                1.0_f32,
                if short {
                    BAD
                } else if linked {
                    good_color(*good)
                } else {
                    LINE
                },
            ),
            StrokeKind::Inside,
        );
        let ink = if linked { PARCHMENT } else { MUTED };
        glyph(
            p,
            rect.left_center() + Vec2::new(14.0, 0.0),
            good_icon(*good),
            16.0,
            good_color(*good),
        );
        let room = rect.width() - 32.0;
        line(
            p,
            Pos2::new(rect.left() + 27.0, rect.top() + 12.0),
            Align2::LEFT_CENTER,
            good.label(),
            bold(12.5),
            ink,
            room,
        );
        line(
            p,
            Pos2::new(rect.left() + 27.0, rect.top() + 27.0),
            Align2::LEFT_CENTER,
            &format!("{}% met", mine.supply[k] / 10),
            body(12.0),
            if short { BAD } else { MUTED },
            room,
        );
        if response
            .on_hover_text(format!(
                "{}: {}% of needs met, home price {}.",
                good.label(),
                mine.supply[k] / 10,
                index(world.home_price(&world.player, *good))
            ))
            .clicked()
        {
            choose_good(*good);
        }
    }
    theme::section(ui, chosen.info().industry);
    let list = |ui: &mut Ui, title: &str, rows: Vec<(Good, i32)>| {
        if rows.is_empty() {
            return;
        }
        small_head(ui, title);
        ui.horizontal_wrapped(|ui| {
            for (good, share) in rows {
                let met = mine.supply[good.index()];
                chip(
                    ui,
                    good_icon(good),
                    &format!("{} {}%", good.label(), share / 10),
                    if met < 930 { BAD } else { good_color(good) },
                )
                .on_hover_text(format!(
                    "{}% of the value of the output. {}% of your need for {} is met.",
                    share / 10,
                    met / 10,
                    good.lower()
                ));
            }
        });
    };
    list(ui, "Needs", chosen.info().inputs.to_vec());
    list(
        ui,
        "Goes into",
        Good::ALL
            .iter()
            .filter(|g| feeds(chosen, **g))
            .map(|g| {
                let share = g.info().inputs.iter().find(|(i, _)| *i == chosen);
                (*g, share.map_or(0, |(_, v)| *v))
            })
            .collect(),
    );
    if let Some((input, at)) = world.industry_bottleneck(&world.player, chosen)
        && mine.levels[chosen.index()] > 0
        && at < 99
    {
        note(
            ui,
            format!(
                "Runs at {at}% because {} is short. Fix that first.",
                input.lower()
            ),
        );
    }
    if ui
        .add(egui::Button::new(format!(
            "Open the {} market",
            chosen.lower()
        )))
        .clicked()
    {
        look = Some(chosen);
    }
    look
}

// ---- Companies and jobs --------------------------------------------------------------

fn figure(ui: &mut Ui, label: &str, value: &str, color: Color32, help: &str) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
    let p = ui.painter();
    line(
        p,
        rect.left_top() + Vec2::new(0.0, 8.0),
        Align2::LEFT_CENTER,
        label,
        body(12.5),
        MUTED,
        rect.width(),
    );
    line(
        p,
        rect.left_top() + Vec2::new(0.0, 27.0),
        Align2::LEFT_CENTER,
        value,
        display(20.0),
        color,
        rect.width(),
    );
    response.on_hover_text(help);
}
/// Unemployment, pay, confidence and what companies build by themselves.
pub(super) fn companies(ui: &mut Ui, world: &World) {
    let me = &world.player;
    let Some(home) = world.home_market(me).filter(|h| h.is_open()) else {
        return;
    };
    theme::card(ui, |ui| {
        let jobless = world.home_jobless(me);
        let growth = world.home_wage_growth(me, 12);
        let basket = world.home_price_change(me, 12);
        let tenth = |v: i32| {
            format!(
                "{}{}.{}%",
                if v < 0 { "−" } else { "" },
                v.abs() / 10,
                v.abs() % 10
            )
        };
        ui.columns(4, |cells| {
            figure(
                &mut cells[0],
                "Out of work",
                &tenth(jobless),
                theme::grade(200 - jobless, 80, 105),
                "Everyone the household economy counts as jobless, plus or minus what booms and slumps in industry have done.",
            );
            figure(
                &mut cells[1],
                "Pay in a year",
                &tenth(growth / 10),
                sign_color(i64::from(growth / 10)),
                "Pay on top of rising productivity. It climbs when hands are scarce and falls when many look for work.",
            );
            figure(
                &mut cells[2],
                "Prices in a year",
                &tenth(basket / 10),
                sign_color(i64::from(-basket / 10)),
                "Food, fuel, medicines and everyday goods in your shops.",
            );
            figure(
                &mut cells[3],
                "Investors",
                match home.confidence {
                    ..25 => "Fearful",
                    25..42 => "Wary",
                    42..60 => "Calm",
                    60..78 => "Bold",
                    _ => "Euphoric",
                },
                theme::grade(home.confidence, 25, 42),
                "They follow profits, one another and the news. Bold investors build by themselves, sometimes too much.",
            );
        });
        if !home.sites.is_empty() {
            small_head(ui, "Going up without your orders");
            ui.horizontal_wrapped(|ui| {
                for s in &home.sites {
                    chip(
                        ui,
                        good_icon(s.good),
                        &format!(
                            "{}, {} left",
                            s.good.info().industry,
                            span(s.days.saturating_sub(s.done))
                        ),
                        good_color(s.good),
                    )
                    .on_hover_text(if s.state {
                        "Ordered by the planners."
                    } else {
                        "Paid by private companies out of their profits."
                    });
                }
            });
        }
        if let Some(strike) = &home.strike {
            note(
                ui,
                format!(
                    "Strike in {}: about {} to go unless you settle it.",
                    strike.good.info().industry.to_lowercase(),
                    span(days_left(world, strike.until))
                ),
            );
        }
    });
}
