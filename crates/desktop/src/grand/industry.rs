//! Industry panel: income, construction, best investments, industries and the market.
use super::lens::{Lens, Shade};
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

mod build;
pub(crate) mod energy;
pub(super) mod home;
mod maps;
mod trade;
use build::{industry_detail, industry_tile, investment_card, queue};
pub(super) use maps::{hint, legend, shade};
use trade::{balance_strip, market_row, reserve, source_row};

/// The good the Resources map mode shows; picked in the market view.
static CHOSEN: AtomicUsize = AtomicUsize::new(0);
/// The good currently shown by the Resources map mode.
pub fn chosen_good() -> Good {
    Good::ALL[CHOSEN.load(Ordering::Relaxed) % GOODS]
}
pub fn choose_good(good: Good) {
    CHOSEN.store(good.index(), Ordering::Relaxed);
}
pub(crate) fn good_icon(good: Good) -> &'static str {
    match good {
        Good::Oil => "drop",
        Good::Gas => "fire",
        Good::Coal => "hard_hat",
        Good::Metals => "cube",
        Good::Grain => "grains",
        Good::Chemicals => "flask",
        Good::Steel => "stack",
        Good::Machinery => "gear_six",
        Good::Vehicles => "car",
        Good::Electronics => "cpu",
        Good::Pharma => "pill",
        Good::Consumer => "t_shirt",
        Good::Services => "device_mobile",
        Good::Arms => "bomb",
    }
}
/// Identity colour of a good, kept to its icon and share bars.
pub(crate) fn good_color(good: Good) -> Color32 {
    let [r, g, b] = [
        [124, 140, 255],
        [90, 196, 238],
        [160, 160, 172],
        [222, 150, 96],
        [236, 200, 92],
        [120, 214, 170],
        [150, 176, 206],
        [238, 138, 74],
        [236, 104, 112],
        [84, 204, 214],
        [226, 118, 190],
        [178, 144, 240],
        [112, 176, 255],
        [170, 188, 120],
    ][good.index()];
    Color32::from_rgb(r, g, b)
}
fn order(order: IndustryOrder) -> StrategyAction {
    StrategyAction::Industry(order)
}
fn text(ui: &mut Ui, words: impl Into<String>, font: FontId, color: Color32) -> Response {
    ui.add(egui::Label::new(RichText::new(words).font(font).color(color)).truncate())
}
/// Ring gauge: a track with an arc from the top, clockwise.
pub(super) fn ring(p: &Painter, center: Pos2, radius: f32, width: f32, share: f32, color: Color32) {
    p.circle_stroke(center, radius, Stroke::new(width, LINE.gamma_multiply(0.7)));
    let share = share.clamp(0.0, 1.0);
    if share <= 0.005 {
        return;
    }
    let steps = (share * 48.0).ceil() as usize;
    let points = (0..=steps)
        .map(|i| {
            let a = std::f32::consts::TAU * share * i as f32 / steps as f32
                - std::f32::consts::FRAC_PI_2;
            center + radius * Vec2::new(a.cos(), a.sin())
        })
        .collect();
    p.add(Shape::line(points, Stroke::new(width, color)));
}
/// Small trend line scaled to its own range, with the last value marked.
/// `least` is the smallest range shown, so that a flutter does not look like a slide.
fn sparkline(
    p: &Painter,
    rect: Rect,
    values: &[f32],
    color: Color32,
    base: Option<f32>,
    least: f32,
) {
    let Some(last) = values.last() else {
        return;
    };
    let all = || values.iter().copied().chain(base);
    let low = all().fold(f32::MAX, f32::min);
    let high = all().fold(f32::MIN, f32::max);
    let slack = (least - (high - low)).max(0.0) / 2.0;
    let (low, high) = (low - slack, high + slack);
    let at = |i: usize, v: f32| {
        Pos2::new(
            rect.left() + rect.width() * i as f32 / (values.len() - 1).max(1) as f32,
            rect.bottom() - rect.height() * (v - low) / (high - low),
        )
    };
    if let Some(base) = base {
        p.hline(
            rect.x_range(),
            at(0, base).y,
            Stroke::new(1.0_f32, LINE.gamma_multiply(0.8)),
        );
    }
    let points: Vec<Pos2> = if values.len() == 1 {
        vec![at(0, *last), Pos2::new(rect.right(), at(0, *last).y)]
    } else {
        values.iter().enumerate().map(|(i, v)| at(i, *v)).collect()
    };
    let end = *points.last().expect("a point");
    p.add(Shape::line(points, Stroke::new(1.8_f32, color)));
    p.circle_filled(end, 2.6, color);
}
fn icon_disc(p: &Painter, center: Pos2, radius: f32, good: Good) {
    let color = good_color(good);
    p.circle_filled(center, radius, color.gamma_multiply(0.18));
    glyph(p, center, good_icon(good), radius * 1.15, color);
}
fn index(price: i32) -> String {
    format!("{}", (price + 50) / 100)
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum View {
    #[default]
    Overview,
    Industries,
    Market,
    Chains,
    Trade,
    Energy,
}
#[derive(Default)]
pub struct Industry {
    pub(super) view: View,
    pub(super) open: Option<Good>,
    pub(super) customer: Option<CountryId>,
    pub(super) page: home::Page,
    pub(super) energy: energy::Energy,
}
impl Industry {
    /// Open the energy page at the thing a map mark or an alert names.
    pub fn open_route(&mut self, key: &str) -> bool {
        let found = self.energy.open(key);
        if found {
            self.view = View::Energy;
        }
        found
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let Some(mine) = world.national_industry(&world.player) else {
            empty(ui, "factory", "This campaign has no industry.");
            return None;
        };
        let state = state(world)?;
        let books = world.industry_books(content, &world.player);
        headline(ui, content, world, mine, &books);
        for event in &state.industry.events {
            warning_card(ui, content, world, event);
        }
        ui.add_space(4.0);
        tabs(
            ui,
            &mut self.view,
            &[
                (View::Overview, "Build"),
                (View::Industries, "Industries"),
                (View::Market, "Market"),
                (View::Chains, "Supply chains"),
                (View::Trade, "Trade"),
                (View::Energy, "Energy"),
            ],
        );
        match self.view {
            View::Overview => self.overview(ui, content, world, mine),
            View::Industries => self.industries(ui, content, world, mine, &books),
            View::Market => self.market(ui, content, world, state, mine),
            View::Chains => {
                if home::chain_page(ui, world, mine).is_some() {
                    self.view = View::Market;
                    self.page = home::Page::Price;
                }
                None
            }
            View::Trade => super::trade::page(ui, content, world),
            View::Energy => self.energy.show(ui, content, world, mine),
        }
    }

    // ---- Build -----------------------------------------------------------------

    fn overview(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        mine: &NationIndustry,
    ) -> Option<Outcome> {
        let mut outcome = None;
        if !world.home_warnings(content, &world.player).is_empty() {
            theme::section(ui, "What is short and what to do");
            let (look, order) = home::warnings(ui, content, world, 3);
            outcome = order;
            if let Some(good) = look {
                choose_good(good);
                self.view = View::Market;
                self.page = home::Page::Price;
            }
        }
        let troubles = dependences(content, world);
        if !troubles.is_empty() {
            theme::section(ui, "Leaning on rivals");
            for (good, title, detail, color) in troubles.into_iter().take(2) {
                let (rect, response) = row(ui, 40.0, &title, false);
                let p = ui.painter();
                icon_disc(p, rect.left_center() + Vec2::new(24.0, 0.0), 13.0, good);
                let width = rect.width() - 60.0;
                let left = rect.left() + 46.0;
                line(
                    p,
                    Pos2::new(left, rect.top() + 12.0),
                    Align2::LEFT_CENTER,
                    &title,
                    bold(14.0),
                    color,
                    width,
                );
                line(
                    p,
                    Pos2::new(left, rect.top() + 28.0),
                    Align2::LEFT_CENTER,
                    &detail,
                    body(12.5),
                    MUTED,
                    width,
                );
                if response
                    .on_hover_text(format!("{detail}\nClick to see the market for it."))
                    .clicked()
                {
                    choose_good(good);
                    self.view = View::Market;
                }
            }
        }
        theme::section(ui, "Best investments now");
        let best = world.best_investments(content, &world.player);
        if best.is_empty() {
            empty(
                ui,
                "chart",
                "Nothing pays back at today's prices. Research, or wait for the market to turn.",
            );
        }
        for (good, investment) in best.iter().take(3) {
            outcome = investment_card(ui, content, world, mine, *good, investment).or(outcome);
        }
        theme::section(ui, "Construction");
        outcome = queue(ui, content, world, mine).or(outcome);
        outcome
    }

    // ---- Industries ------------------------------------------------------------

    fn industries(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        mine: &NationIndustry,
        books: &IndustryBooks,
    ) -> Option<Outcome> {
        let mut outcome = None;
        home::companies(ui, world);
        let mut goods: Vec<Good> = Good::ALL.to_vec();
        goods.sort_by_key(|g| (-books.profit[g.index()], -mine.levels[g.index()], *g));
        let columns = if ui.available_width() >= 460.0 { 3 } else { 2 };
        ui.add_space(4.0);
        for chunk in goods.chunks(columns) {
            ui.columns(columns, |cells| {
                for (good, ui) in chunk.iter().zip(cells) {
                    if industry_tile(ui, world, mine, books, *good, self.open == Some(*good)) {
                        self.open = (self.open != Some(*good)).then_some(*good);
                    }
                }
            });
            if let Some(good) = self.open.filter(|g| chunk.contains(g)) {
                outcome = industry_detail(ui, content, world, mine, good).or(outcome);
                ui.add_space(4.0);
            }
        }
        outcome
    }

    // ---- Market ----------------------------------------------------------------

    fn market(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        mine: &NationIndustry,
    ) -> Option<Outcome> {
        let mut outcome = None;
        ui.add_space(2.0);
        note(
            ui,
            "Prices at home and in the world, where 100 is ordinary. The Market and Resources maps show the picked good.",
        );
        let chosen = chosen_good();
        ui.spacing_mut().item_spacing.y = 3.0;
        for good in Good::ALL {
            if market_row(ui, content, world, state, mine, *good, chosen == *good) {
                choose_good(*good);
                self.customer = None;
            }
            if chosen == *good {
                outcome = self
                    .good_detail(ui, content, world, mine, *good)
                    .or(outcome);
                ui.add_space(4.0);
            }
        }
        outcome
    }
    fn good_detail(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        mine: &NationIndustry,
        good: Good,
    ) -> Option<Outcome> {
        let mut outcome = None;
        let me = &world.player;
        let k = good.index();
        theme::card(ui, |ui| {
            tabs(
                ui,
                &mut self.page,
                &[
                    (home::Page::Price, "Price"),
                    (home::Page::Trade, "Trade and stocks"),
                    (home::Page::Rules, "Rules and money"),
                ],
            );
            match self.page {
                home::Page::Price => {
                    home::price_page(ui, content, world, good);
                    return;
                }
                home::Page::Rules => {
                    outcome = home::rules_page(ui, content, world, good);
                    return;
                }
                home::Page::Trade => {}
            }
            balance_strip(ui, mine, good);
            let suppliers = world.suppliers(content, me, good);
            if !suppliers.is_empty() {
                small_head(ui, "Bought from");
                for chunk in suppliers.iter().take(4).collect::<Vec<_>>().chunks(1) {
                    for s in chunk {
                        source_row(ui, content, world, s);
                    }
                }
                small_head(ui, "Import tariff");
                outcome = order_choice(
                    ui,
                    content,
                    world,
                    [(0, "None"), (10, "10%"), (20, "20%"), (35, "35%")]
                        .into_iter()
                        .map(|(percent, label)| {
                            (
                                order(IndustryOrder::SetTariff { good, percent }),
                                label,
                                "receipt",
                                mine.tariffs[k] == percent,
                            )
                        })
                        .collect(),
                )
                .or(outcome.take());
            }
            let customers = world.customers(content, me, good);
            if mine.exported[k] > 0 || mine.controls[k] != ExportControl::Open {
                small_head(ui, "Exports");
                outcome = order_choice(
                    ui,
                    content,
                    world,
                    vec![
                        (
                            order(IndustryOrder::SetExports {
                                good,
                                control: ExportControl::Open,
                            }),
                            "Free",
                            "boat",
                            mine.controls[k] == ExportControl::Open,
                        ),
                        (
                            order(IndustryOrder::SetExports {
                                good,
                                control: ExportControl::Quota,
                            }),
                            "Quota",
                            "percent",
                            mine.controls[k] == ExportControl::Quota,
                        ),
                        (
                            order(IndustryOrder::SetExports {
                                good,
                                control: ExportControl::Ban,
                            }),
                            "Ban",
                            "prohibit",
                            mine.controls[k] == ExportControl::Ban,
                        ),
                    ],
                )
                .or(outcome.take());
                if !customers.is_empty() {
                    small_head(ui, "Who depends on you");
                    ui.horizontal_wrapped(|ui| {
                        for (id, share) in &customers {
                            let picked = self.customer.as_ref() == Some(id);
                            let label = format!("{} {}%", name_of(content, &id.0), share / 10);
                            if chip(
                                ui,
                                if picked { "check" } else { "flag" },
                                &label,
                                if picked { BRASS_BRIGHT } else { INFO },
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(format!(
                                "{}% of their imports of {} come from you.",
                                share / 10,
                                good.lower()
                            ))
                            .clicked()
                            {
                                self.customer = (!picked).then(|| id.clone());
                            }
                        }
                    });
                    if let Some(target) = self
                        .customer
                        .clone()
                        .filter(|c| customers.iter().any(|(id, _)| id == c))
                    {
                        let who = name_of(content, &target.0);
                        outcome = confirm_order_button(
                            ui,
                            content,
                            world,
                            order(IndustryOrder::Embargo { target, good }),
                            &format!("Stop selling to {who}"),
                            "prohibit",
                            "They will not forget this.",
                        )
                        .or(outcome.take());
                    }
                }
            }
            for e in mine.embargoes.iter().filter(|e| e.good == good) {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    order(IndustryOrder::LiftEmbargo {
                        target: e.target.clone(),
                        good,
                    }),
                    &format!("Sell to {} again", name_of(content, &e.target.0)),
                    "handshake",
                )
                .or(outcome.take());
            }
            if good.storable() {
                small_head(ui, "Strategic reserve");
                outcome = reserve(ui, content, world, mine, good).or(outcome.take());
            }
        });
        outcome
    }
}
fn small_head(ui: &mut Ui, title: &str) {
    ui.add_space(3.0);
    text(ui, title, bold(13.0), MUTED);
}

// ---- Headline ----------------------------------------------------------------

fn headline(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    mine: &NationIndustry,
    books: &IndustryBooks,
) {
    let gdp = content
        .country(&world.player)
        .map_or(1, |c| c.gdp.units().max(1));
    let yearly = gdp * i64::from(books.income) / 10_000;
    let made: i64 = mine.made.iter().sum();
    let card = theme::card(ui, |ui| {
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), Sense::hover());
        let p = ui.painter();
        let half = rect.width() * 0.56;
        line(
            p,
            rect.left_top() + Vec2::new(0.0, 9.0),
            Align2::LEFT_CENTER,
            "Industrial income",
            body(13.0),
            MUTED,
            half,
        );
        let sum = line(
            p,
            rect.left_top() + Vec2::new(0.0, 34.0),
            Align2::LEFT_CENTER,
            &signed_money(yearly),
            display(28.0),
            sign_color(yearly),
            half,
        );
        line(
            p,
            Pos2::new(sum.right() + 6.0, sum.bottom() - 8.0),
            Align2::LEFT_CENTER,
            "a year",
            body(13.0),
            MUTED,
            (half - sum.width()).max(10.0),
        );
        // Sales taxes and support are paid apart from the income above.
        let mut facts = format!(
            "Makes {} a year; trade {}",
            money(made),
            signed_money(books.balance)
        );
        if let Some(home) = world.home_market(&world.player) {
            let (mut tax, mut support) = (0, 0);
            for (g, rule) in Good::ALL.iter().zip(&home.policy) {
                tax += world.home_tax_take(&world.player, *g, rule.tax);
                support += world.home_subsidy_bill(&world.player, *g, rule.subsidy);
            }
            if tax > 0 {
                facts += &format!("; sales tax {}", signed_money(tax));
            }
            if support > 0 {
                facts += &format!("; support {}", signed_money(-support));
            }
        }
        line(
            p,
            rect.left_bottom() + Vec2::new(0.0, -4.0),
            Align2::LEFT_CENTER,
            &facts,
            body(12.5),
            MUTED,
            half,
        );
        let chart = Rect::from_min_max(
            Pos2::new(rect.left() + half + 14.0, rect.top() + 8.0),
            rect.right_bottom() - Vec2::new(6.0, 10.0),
        );
        let values: Vec<f32> = mine.income.iter().map(|v| *v as f32).collect();
        sparkline(p, chart, &values, sign_color(yearly), Some(0.0), 20.0);
        let moods: Vec<_> = books.mood.iter().filter(|(_, v)| *v != 0).collect();
        if !moods.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for (label, v) in moods {
                    chip(
                        ui,
                        "smiley",
                        &format!("{label} {}", theme::signed(i64::from(*v))),
                        sign_color(i64::from(*v)),
                    )
                    .on_hover_text(mood_help(label));
                }
            });
        }
    });
    card.response.on_hover_ui(|ui| {
        let share = |v: i64| v * TREASURY_SHARE / 100;
        let mut goods = Good::ALL.to_vec();
        goods.sort_by_key(|g| -books.profit[g.index()].abs());
        let mut lines: Vec<(String, i64)> = goods
            .iter()
            .take(6)
            .filter(|g| books.profit[g.index()] != 0)
            .map(|g| {
                (
                    g.info().industry.to_string(),
                    share(books.profit[g.index()]),
                )
            })
            .collect();
        let rest: i64 = goods
            .iter()
            .skip(6)
            .map(|g| share(books.profit[g.index()]))
            .sum();
        lines.push(("Other industries".into(), rest));
        lines.push(("Customs duties".into(), books.tariffs));
        lines.push((
            "Already counted in ordinary taxes".into(),
            -(gdp * mine.ordinary / 1_000_000),
        ));
        let so_far: i64 = lines.iter().map(|(_, v)| v).sum();
        lines.push((
            "Crews, and windfalls companies keep".into(),
            yearly - so_far,
        ));
        let lines: Vec<_> = lines
            .into_iter()
            .filter(|(_, v)| *v != 0)
            .map(|(l, v)| (l, signed_money(v), sign_color(v)))
            .collect();
        breakdown(
            ui,
            "Treasury share of industry",
            (signed_money(yearly), sign_color(yearly)),
            &lines,
        );
        note(
            ui,
            format!("The Treasury keeps {TREASURY_SHARE}% of industrial profit."),
        );
    });
}
fn mood_help(label: &str) -> &'static str {
    match label {
        "Factory jobs" => {
            "Compared with what people are used to. The feeling fades within a couple of years."
        }
        "Smoke and dirty water" => {
            "Compared with the year 2000. Clean methods and energy research help."
        }
        "Pay packets" => "What pay buys compared with the year 2000, and how many look for work.",
        "Queues and strikes" => "Ration books, empty shelves under a price cap, and strikes.",
        "Shortages" => "Grain, fuel, medicines and consumer goods that never reached the shops.",
        _ => "What households pay for grain, fuel, medicines and consumer goods.",
    }
}
fn warning_card(ui: &mut Ui, content: &Content, world: &World, event: &MarketEvent) {
    let coming = event.starts > world.day;
    let place = event
        .region
        .as_ref()
        .and_then(|r| rules(content)?.regions.get(r))
        .map_or(String::new(), |r| format!(", {r}"));
    let color = if coming { WARN } else { BAD };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, color.gamma_multiply(0.14));
    p.rect_stroke(
        rect,
        1.0,
        Stroke::new(1.0_f32, color.gamma_multiply(0.55)),
        StrokeKind::Inside,
    );
    glyph(
        p,
        rect.left_center() + Vec2::new(20.0, 0.0),
        "warning",
        20.0,
        color,
    );
    let left = rect.left() + 40.0;
    let width = rect.width() - 50.0;
    line(
        p,
        Pos2::new(left, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        &format!("{}{place}", event.shock.label()),
        bold(14.5),
        PARCHMENT,
        width,
    );
    let when = if coming {
        format!(
            "Expected in {}. {}",
            span(days_left(world, event.starts)),
            event.shock.advice()
        )
    } else {
        format!(
            "Under way, about {} to go.",
            span(days_left(world, event.ends))
        )
    };
    line(
        p,
        Pos2::new(left, rect.top() + 29.0),
        Align2::LEFT_CENTER,
        &when,
        body(12.5),
        MUTED,
        width,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(280.0);
        ui.label(
            RichText::new(event.shock.label())
                .font(display(17.0))
                .color(color),
        );
        for (good, supply, share) in event.shock.touches() {
            let more = *share > 0;
            note(
                ui,
                match (*supply, more) {
                    (true, false) => format!("Less {} on the market", good.lower()),
                    (true, true) => format!("More {} on the market", good.lower()),
                    (false, true) => format!("More buyers for {}", good.lower()),
                    (false, false) => format!("Fewer buyers for {}", good.lower()),
                },
            );
        }
        note(ui, when.clone());
    });
}

// ---- Troubles ------------------------------------------------------------------

/// Goods bought from unfriendly powers, the largest dependence first.
fn dependences(content: &Content, world: &World) -> Vec<(Good, String, String, Color32)> {
    let mut found = vec![];
    for good in Good::ALL {
        let (share, rival) = world.rival_dependence(content, &world.player, *good);
        if share >= 120
            && let Some(rival) = rival
        {
            let loss = world.home_supplier_loss(content, &world.player, &rival, *good);
            found.push((
                share,
                *good,
                format!("{}% of your {}", share / 10, good.lower()),
                format!(
                    "Without {}: {}% of needs met, price near {}",
                    name_of(content, &rival.0),
                    loss.supply_then / 10,
                    index(loss.price_then)
                ),
                WARN,
            ));
        }
    }
    found.sort_by_key(|f| -f.0);
    found
        .into_iter()
        .map(|(_, g, t, d, c)| (g, t, d, c))
        .collect()
}

// ---- Alerts ----------------------------------------------------------------------

/// Icon, colour, title and text of what needs the player in industry and trade.
pub fn alerts(content: &Content, world: &World) -> Vec<(&'static str, Color32, String, String)> {
    let mut found = vec![];
    let (Some(state), Some(mine)) = (state(world), world.national_industry(&world.player)) else {
        return found;
    };
    if let Some(event) = state.industry.events.iter().find(|e| e.starts > world.day) {
        found.push((
            "warning",
            WARN,
            format!("{} coming", event.shock.label()),
            format!(
                "Expected in {}. {}",
                span(days_left(world, event.starts)),
                event.shock.advice()
            ),
        ));
    }
    if let Some(w) = world
        .home_warnings(content, &world.player)
        .into_iter()
        .find(|w| w.weight >= 30)
    {
        found.push((good_icon(w.good), BAD, w.text, w.advice));
    }
    if mine.works.is_empty() {
        let affordable = world
            .best_investments(content, &world.player)
            .first()
            .is_some_and(|(_, i)| i.cost <= world.player_country().available_cash().0);
        if affordable {
            found.push((
                "hard_hat",
                BRASS_BRIGHT,
                "Construction crews are idle".into(),
                "Something would pay back at today's prices.".into(),
            ));
        }
    }
    found
}
