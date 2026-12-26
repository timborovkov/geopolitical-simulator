//! Public finance: what the state owes and to whom, what it pays, what lenders think of
//! it, the central bank, the wealth fund and loans to other governments.
use super::alerts::{Alert, AlertTarget};
use super::council::caption;
use super::lens::Shade;
use super::*;

mod board;
mod bubbles;
mod money;
mod pages;
mod shared;
#[cfg(test)]
mod tests;

fn finance(order: FinanceOrder) -> StrategyAction {
    StrategyAction::Finance(order)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Page {
    #[default]
    Debt,
    Bank,
    Currency,
    Prices,
    Fund,
    Lending,
}
/// Where a new bond is sold, and in whose money it is owed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Market {
    #[default]
    Home,
    Abroad,
    AbroadForeign,
}
/// What the player has set on the forms but not yet ordered.
#[derive(Clone, Debug)]
pub struct Finance {
    pub(crate) page: Page,
    /// Sizes are basis points of a year's output.
    sale: i32,
    term: BondTerm,
    market: Market,
    extra: i32,
    buy_back: i32,
    rebate: i32,
    cut: i32,
    print: i32,
    purpose: FundPurpose,
    risk: FundRisk,
    source: FundSource,
    fund_move: i32,
    debtor: Option<CountryId>,
    loan: i32,
    margin: i32,
    host: Option<CountryId>,
    stake: i32,
    /// Percent by which to move a fixed rate.
    shift: i32,
    reserve_move: i32,
    friend: Option<CountryId>,
    /// The two countries whose money is compared on the currency board.
    pair: Option<(CountryId, CountryId)>,
    /// Terms of a shared currency that the player is drafting.
    plan: Option<SharedMoneyTerms>,
    invite: Option<CountryId>,
    /// Scroll to the shared currency on the next frame.
    to_shared: bool,
}
impl Default for Finance {
    fn default() -> Self {
        Self {
            page: Page::Debt,
            sale: 200,
            term: BondTerm::Medium,
            market: Market::Home,
            extra: 0,
            buy_back: 100,
            rebate: 50,
            cut: 30,
            print: 50,
            purpose: FundPurpose::RainyDay,
            risk: FundRisk::Balanced,
            source: FundSource::Reserves,
            fund_move: 100,
            debtor: None,
            loan: 100,
            margin: 100,
            host: None,
            stake: 50,
            shift: -10,
            reserve_move: 100,
            friend: None,
            pair: None,
            plan: None,
            invite: None,
            to_shared: false,
        }
    }
}
impl Finance {
    pub fn open_prices(&mut self) {
        self.page = Page::Prices;
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let me = &world.player;
        world.public_finance(me)?;
        let mut outcome = None;
        if ui
            .horizontal(|ui| material::text_button(ui, true, "Back to the treasury", 12.5))
            .inner
            .clicked()
        {
            outcome = Some(Outcome::Open(crate::Tab::Treasury));
        }
        standing(ui, content, world, me);
        outcome = self.trouble(ui, content, world).or(outcome);
        tabs(
            ui,
            &mut self.page,
            &[
                (Page::Debt, "Debt"),
                (Page::Bank, "Central bank"),
                (Page::Currency, "Currency"),
                (Page::Prices, "Prices"),
                (Page::Fund, "Wealth fund"),
                (Page::Lending, "Lending"),
            ],
        );
        match self.page {
            Page::Debt => self.debt(ui, content, world),
            Page::Bank => self.bank(ui, content, world),
            Page::Currency => self.currency(ui, content, world),
            Page::Prices => self.prices(ui, content, world),
            Page::Fund => self.fund(ui, content, world),
            Page::Lending => self.lending(ui, content, world),
        }
        .or(outcome)
    }
}

// ---- Shared pieces -----------------------------------------------------------

/// The treasury's way in: rating, rate and one button. True when clicked.
pub fn doorway(ui: &mut Ui, world: &World) -> bool {
    let me = &world.player;
    let Some(p) = world.public_finance(me) else {
        return false;
    };
    ui.horizontal_wrapped(|ui| {
        chip(
            ui,
            "scales",
            &format!("Rating {}", credit_letters(p.rating)),
            grade_color(p.rating),
        );
        if let Some(f) = &p.fund {
            chip(
                ui,
                "vault",
                &format!("Wealth fund {}", money(f.value)),
                theme::INFO,
            );
        }
        ui.button("Bonds, rating, currency, prices and savings")
            .clicked()
    })
    .inner
}
/// Colour of a grade, from blood red through amber to green.
pub(crate) fn grade_color(grade: i32) -> Color32 {
    match grade {
        ..=0 => Color32::from_rgb(120, 34, 34),
        1..=9 => BAD.lerp_to_gamma(WARN, (grade - 1) as f32 / 8.0),
        _ => WARN.lerp_to_gamma(GOOD, ((grade - 9) as f32 / 8.0).min(1.0)),
    }
}
fn percent(bps: i64) -> String {
    let v = bps.abs();
    let sign = if bps < 0 { "−" } else { "" };
    if v % 100 == 0 {
        format!("{sign}{}%", v / 100)
    } else {
        format!("{sign}{}.{}%", v / 100, v % 100 / 10)
    }
}
fn size_of(world: &World, content: &Content, id: &CountryId) -> i64 {
    world.gdp(content, id)
}
fn slice(world: &World, content: &Content, id: &CountryId, bps: i32) -> Money {
    Money((size_of(world, content, id) as i128 * i128::from(bps) / 10_000) as i64)
}
/// A label with its value at the right edge.
fn fact(ui: &mut Ui, label: &str, value: &str, color: Color32) -> Response {
    let response = ui
        .horizontal(|ui| {
            let words = ui
                .painter()
                .layout_no_wrap(value.to_owned(), bold(14.0), color);
            let room = (ui.available_width() - words.size().x - 12.0).max(40.0);
            ui.allocate_ui_with_layout(
                Vec2::new(room, 18.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_width(room);
                    ui.add(
                        egui::Label::new(RichText::new(label).font(body(14.0)).color(PARCHMENT))
                            .truncate(),
                    );
                },
            );
            ui.label(RichText::new(value).font(bold(14.0)).color(color));
        })
        .response;
    theme::with_dollars(response, value)
}
/// The player's sums in the money of the settings, those of other countries in dollars.
fn sum_of(world: &World, id: &CountryId, millions: i64) -> String {
    if *id == world.player {
        money(millions)
    } else {
        theme::dollars(millions)
    }
}
/// Reasons on an open card, largest first; `higher_is_worse` for rates and prices.
fn reasons(ui: &mut Ui, lines: &[(String, i32)], show: impl Fn(i32) -> String, worse_up: bool) {
    for (label, v) in lines {
        let good = (*v > 0) != worse_up;
        fact(ui, label, &show(*v), if good { GOOD } else { BAD });
    }
}
fn signed_rate(v: i32) -> String {
    format!("{}{}", if v > 0 { "+" } else { "" }, rate_text(v))
}
/// Joined buttons that set something on a form; nothing is ordered yet.
fn choose<T: Copy + PartialEq>(ui: &mut Ui, title: &str, value: &mut T, options: &[(T, String)]) {
    caption(ui, title);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.columns(options.len().max(1), |cells| {
            for ((option, label), ui) in options.iter().zip(cells) {
                let chosen = value == option;
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, chosen, label)
                });
                let p = ui.painter();
                let state = material::State::of(&response, true).on(chosen);
                let (ink, _) = material::button(p, rect, material::Tone::Plain, state);
                line(
                    p,
                    rect.center(),
                    Align2::CENTER_CENTER,
                    label,
                    bold(12.5),
                    ink,
                    rect.width() - 6.0,
                );
                if response.on_hover_text(label).clicked() {
                    *value = *option;
                }
            }
        });
    });
}
/// Sizes as shares of output, with the sum beside the title.
fn choose_size(
    ui: &mut Ui,
    world: &World,
    content: &Content,
    of: &CountryId,
    title: &str,
    value: &mut i32,
    options: &[i32],
) {
    let title = format!("{title}: {}", money(slice(world, content, of, *value).0));
    let list: Vec<_> = options
        .iter()
        .map(|v| (*v, percent(i64::from(*v))))
        .collect();
    choose(ui, &title, value, &list);
}
/// One thin line of history in a sunken field.
fn history(ui: &mut Ui, series: &[(&[i32], Color32, &str)], show: impl Fn(i32) -> String) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 70.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let all = || series.iter().flat_map(|s| s.0.iter().copied());
    let (Some(low), Some(high)) = (all().min(), all().max()) else {
        return;
    };
    let long = series.iter().map(|s| s.0.len()).max().unwrap_or(0);
    let (low, high) = (low - 10, high + 10);
    let inner = rect.shrink2(Vec2::new(8.0, 8.0));
    for (values, color, _) in series {
        let points: Vec<Pos2> = values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                Pos2::new(
                    inner.left() + inner.width() * i as f32 / (long.max(2) - 1) as f32,
                    inner.bottom() - inner.height() * (v - low) as f32 / (high - low) as f32,
                )
            })
            .collect();
        p.add(Shape::line(points, Stroke::new(1.8_f32, *color)));
    }
    let latest: Vec<String> = series
        .iter()
        .filter_map(|(v, _, name)| Some(format!("{name}: {}", show(*v.last()?))))
        .collect();
    response.on_hover_text(format!(
        "Last {long} months.\n{}\nLowest {}, highest {}.",
        latest.join("\n"),
        show(low + 10),
        show(high - 10)
    ));
    ui.horizontal_wrapped(|ui| {
        for ((_, color, _), text) in series.iter().zip(&latest) {
            ui.label(RichText::new("—").font(bold(13.0)).color(*color));
            note(ui, text);
        }
    });
}
fn score_hover(ui: &mut Ui, content: &Content, world: &World, id: &CountryId) {
    let parts = world.credit_score_parts(content, id);
    let lines: Vec<_> = parts
        .iter()
        .map(|(l, v)| {
            (
                l.clone(),
                theme::signed(i64::from(*v)),
                sign_color(i64::from(*v)),
            )
        })
        .collect();
    let score = world.credit_score(content, id);
    breakdown(
        ui,
        "Credit score",
        (score.to_string(), grade_color(credit_grade_of(score))),
        &lines,
    );
    note(ui, "Five points make one step on the scale.");
}
fn rate_hover(ui: &mut Ui, content: &Content, world: &World, id: &CountryId, term: BondTerm) {
    let parts = world.borrowing_rate_parts(content, id, term, false);
    let lines: Vec<_> = parts
        .iter()
        .map(|(l, v)| (l.clone(), signed_rate(*v), if *v > 0 { WARN } else { GOOD }))
        .collect();
    let rate = world.borrowing_rate(content, id, term, false);
    breakdown(
        ui,
        &format!("Borrowing for {}", term.label()),
        (rate_text(rate), PARCHMENT),
        &lines,
    );
    note(
        ui,
        "Over and above ordinary inflation. Fixed on the day a bond is sold.",
    );
}
fn outlook_chip(ui: &mut Ui, p: &PublicFinance) {
    match p.outlook {
        -1 => chip(ui, "trend_down", "Outlook negative", BAD).on_hover_text(
            "A downgrade is likely within about three months unless things improve.",
        ),
        1 => chip(ui, "trend_up", "Outlook positive", GOOD)
            .on_hover_text("An upgrade is likely within about three months if this lasts."),
        _ => chip(ui, "scales", "Outlook stable", MUTED)
            .on_hover_text("No change of the rating is in sight."),
    };
}
/// The rating as a seal, with the four figures lenders look at first.
fn standing(ui: &mut Ui, content: &Content, world: &World, id: &CountryId) {
    let Some(p) = world.public_finance(id) else {
        return;
    };
    let c = &world.countries[id];
    let share = world.debt_share(content, id);
    let interest = world.yearly_interest(id);
    let rate = world.borrowing_rate(content, id, BondTerm::Medium, false);
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            let (rect, seal) = ui.allocate_exact_size(Vec2::new(86.0, 62.0), Sense::hover());
            let color = grade_color(p.rating);
            material::well(ui.painter(), rect);
            ui.painter().rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), 3.0)),
                0.0,
                color,
            );
            line(
                ui.painter(),
                rect.center() + Vec2::new(0.0, 1.0),
                Align2::CENTER_CENTER,
                credit_letters(p.rating),
                display(27.0),
                PARCHMENT,
                rect.width() - 8.0,
            );
            seal.on_hover_ui(|ui| score_hover(ui, content, world, id));
            ui.vertical(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(credit_word(p.rating))
                            .font(display(17.0))
                            .color(BRASS_BRIGHT),
                    )
                    .wrap(),
                );
                outlook_chip(ui, p);
            });
        });
        ui.add_space(4.0);
        fact(
            ui,
            "Debt",
            &format!(
                "{} · {}",
                sum_of(world, id, c.debt.0),
                percent(share / 100 * 100)
            ),
            theme::grade(-(share / 100) as i32, -110, -70),
        )
        .on_hover_text("Share of a year's output. Nobody lends beyond 150%.");
        let unsure = match (output_is_estimated(&id.0), debt_is_estimated(&id.0)) {
            (true, true) => "The output and the debt of 2000 are estimates.",
            (true, false) => "The output of 2000 is an estimate.",
            (false, true) => "The debt of 2000 is an estimate.",
            (false, false) => "",
        };
        if !unsure.is_empty() {
            caption(ui, unsure);
        }
        fact(ui, "New five-year bond", &rate_text(rate), PARCHMENT)
            .on_hover_ui(|ui| rate_hover(ui, content, world, id, BondTerm::Medium));
        fact(
            ui,
            "Interest a year",
            &format!(
                "{} · {}",
                sum_of(world, id, interest),
                percent(interest * 10_000 / size_of(world, content, id))
            ),
            PARCHMENT,
        )
        .on_hover_text(format!(
            "The debt costs {} on average.",
            rate_text(world.average_debt_rate(id))
        ));
        let balance = world.public_balance(content, id);
        fact(
            ui,
            "Balance over the last year",
            &if p.worth.len() < 3 {
                "not known yet".into()
            } else {
                percent(balance)
            },
            sign_color(balance),
        )
        .on_hover_text("How cash, savings and debt together moved, as a share of output.");
    });
}

// ---- Other countries ---------------------------------------------------------

/// Rating, rate and debts between the two governments, for a country's panel.
pub(super) fn credit_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
) -> Option<Outcome> {
    let p = world.public_finance(other)?;
    theme::section(ui, "Public finance");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        chip(
            ui,
            "scales",
            &format!("Rating {}", credit_letters(p.rating)),
            grade_color(p.rating),
        )
        .on_hover_ui(|ui| score_hover(ui, content, world, other));
        outlook_chip(ui, p);
        chip(
            ui,
            "percent",
            &format!(
                "Borrows at {}",
                rate_text(world.borrowing_rate(content, other, BondTerm::Medium, false))
            ),
            BRASS_BRIGHT,
        )
        .on_hover_ui(|ui| rate_hover(ui, content, world, other, BondTerm::Medium));
        chip(
            ui,
            "vault",
            &format!("Debt {}% of GDP", world.debt_share(content, other) / 100),
            MUTED,
        );
        chip(
            ui,
            "trend_up",
            &format!("Prices {}", signed_rate(p.inflation)),
            if p.inflation > 600 { WARN } else { MUTED },
        );
        money::currency_chip(ui, content, world, other);
        if p.rescue.is_some() {
            chip(ui, "handshake", "Rescue programme", WARN)
                .on_hover_text("Lives on loans from the international lender, and on its terms.");
        }
        if let Some(f) = &p.fund {
            chip(
                ui,
                "vault",
                &format!("Wealth fund {}", theme::dollars(f.value)),
                GOOD,
            )
            .on_hover_text(f.purpose.text());
        }
    });
    let me = &world.player;
    for (owed, text) in [
        (world.owed_between(me, other), "They owe you"),
        (world.owed_between(other, me), "You owe them"),
    ] {
        if owed > 0 {
            fact(ui, text, &money(owed), PARCHMENT)
                .on_hover_text("A debtor listens to its lender in every negotiation.");
        }
    }
    let ready = Ok(Quote::default());
    order_response(ui, "Lend them money", "vault", &ready, Tone::Plain)
        .clicked()
        .then_some(Outcome::Open(crate::Tab::Finance))
}

// ---- Map mode ----------------------------------------------------------------

pub use money::price_reading;
pub(super) use money::{currency_hint, currency_legend, currency_shade};

pub(super) fn shade(world: &World, code: &str) -> Option<Shade> {
    let p = world.public_finance(&id(code))?;
    let fill = grade_color(p.rating).lerp_to_gamma(Color32::from_rgb(52, 54, 58), 0.18);
    Some(Shade {
        fill,
        stripe: p.rescue.is_some().then_some(BRASS),
    })
}
pub(super) fn legend() -> Vec<(Color32, String)> {
    [
        (19, "AAA to AA−: very safe"),
        (14, "A+ to A−: good"),
        (11, "BBB+ to BBB−: adequate"),
        (7, "BB+ to B−: risky"),
        (2, "CCC to C: close to default"),
        (0, "D: in default"),
    ]
    .into_iter()
    .map(|(g, text)| (grade_color(g), text.to_owned()))
    .chain([(BRASS, "Striped: rescue programme".to_owned())])
    .collect()
}
pub(super) fn hint(content: &Content, world: &World, code: &str) -> Option<String> {
    let who = id(code);
    let p = world.public_finance(&who)?;
    Some(format!(
        "Rating {} · borrows at {} · debt {}% of GDP",
        credit_letters(p.rating),
        rate_text(world.borrowing_rate(content, &who, BondTerm::Medium, false)),
        world.debt_share(content, &who) / 100
    ))
}

// ---- Alerts and letters ------------------------------------------------------

pub(super) fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let me = &world.player;
    let Some(p) = world.public_finance(me) else {
        return vec![];
    };
    let mut out = bubbles::alerts(world);
    let mut add = |icon, color, title: &str, text: String| {
        out.push(Alert {
            icon,
            color,
            title: title.into(),
            text,
            target: AlertTarget::Finance,
        });
    };
    let cash = world.countries[me].available_cash().0;
    let ahead = |days: u32| {
        world.principal_in_cash(me, CampaignDay::new(world.day.units().saturating_add(days)))
    };
    if world.in_default(me) {
        add(
            "vault",
            BAD,
            "In default",
            "Nobody lends to you. Offer the holders a settlement.".into(),
        );
    } else if let Some(since) = p.missed_since {
        let left = MISSED_LIMIT_DAYS.saturating_sub(world.day.units() - since.units());
        add(
            "vault",
            BAD,
            "Payments missed",
            format!(
                "Pay what is overdue within {}, or it counts as a default.",
                span(left)
            ),
        );
    } else if ahead(90) > cash {
        add(
            "vault",
            BAD,
            "Debt falls due",
            format!(
                "The treasury must find {} within 90 days and has {}.",
                money(ahead(90)),
                money(cash)
            ),
        );
    }
    if let Some(o) = &p.offer {
        add(
            "handshake",
            WARN,
            "Rescue on offer",
            format!(
                "The international lender waits {} for your answer.",
                span(days_left(world, o.expires))
            ),
        );
    }
    if let Some(why) = world.rescue_breach(content, me) {
        add(
            "warning",
            WARN,
            "Rescue in danger",
            format!("The lender will object at its next review: {why}."),
        );
    }
    if p.outlook < 0 {
        add(
            "trend_down",
            WARN,
            "Downgrade ahead",
            format!(
                "Your {} rating may fall soon, and new debt will cost more.",
                credit_letters(p.rating)
            ),
        );
    }
    money::money_alerts(content, world, &mut add);
    if let Some(r) = world.finance_state().and_then(|f| f.requests.first()) {
        add(
            "envelope",
            BRASS_BRIGHT,
            "A government asks for a loan",
            format!(
                "{} wants {}. Answer within {}.",
                name_of(content, &r.from.0),
                money(r.amount.0),
                span(days_left(world, r.expires))
            ),
        );
    }
    out
}
/// Yes or no to a government that asks for money.
pub(super) fn request_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    r: &LoanRequest,
) -> Option<Outcome> {
    let p = world.public_finance(&r.from)?;
    ui.add(
        egui::Label::new(
            RichText::new(format!(
                "{} asks for a loan of {} for five years at {}.",
                name_of(content, &r.from.0),
                money(r.amount.0),
                rate_text(r.rate)
            ))
            .font(body(15.0))
            .color(PARCHMENT),
        )
        .wrap(),
    );
    note(
        ui,
        format!(
            "Its rating is {} ({}). If it defaults, you may never see the money again.",
            credit_letters(p.rating),
            credit_word(p.rating).to_lowercase()
        ),
    );
    let answer = |accept| {
        finance(FinanceOrder::AnswerLoan {
            request: r.id,
            accept,
        })
    };
    let yes = prime_order_button(ui, content, world, answer(true), "Lend the money", "check");
    order_button(ui, content, world, answer(false), "Decline", "close").or(yes)
}
/// The international lender's terms and the three answers.
pub(super) fn rescue_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    o: &RescueOffer,
) -> Option<Outcome> {
    let me = &world.player;
    fact(ui, "Loan in four parts", &money(o.amount.0), GOOD);
    fact(ui, "Rate", &rate_text(o.rate), PARCHMENT);
    fact(
        ui,
        "Cuts for three years",
        &format!("{} a year", money(slice(world, content, me, o.cuts).0)),
        BAD,
    )
    .on_hover_text("Services and wages take the blow. Workers and officials will be angry.");
    note(
        ui,
        "No printing of money and no central bank under orders. The lender checks every four months and stops paying if you break your word.",
    );
    let answer = |answer| finance(FinanceOrder::AnswerRescue { answer });
    let mut outcome = prime_order_button(
        ui,
        content,
        world,
        answer(RescueAnswer::Accept),
        "Accept the terms",
        "check",
    );
    ui.columns(2, |cells| {
        outcome = order_button(
            &mut cells[0],
            content,
            world,
            answer(RescueAnswer::Bargain),
            "Bargain",
            "scales",
        )
        .or(outcome.take());
        outcome = order_button(
            &mut cells[1],
            content,
            world,
            answer(RescueAnswer::Refuse),
            "Refuse",
            "close",
        )
        .or(outcome.take());
    });
    outcome
}
