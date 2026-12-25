//! The currency and the cost of living: two pages, a map mode, alerts and chips.
use super::pages::pick_country;
use super::*;

pub(super) const DEAR: Color32 = Color32::from_rgb(86, 148, 176);
pub(super) fn money_order(order: MoneyOrder) -> StrategyAction {
    finance(FinanceOrder::Money(order))
}
/// A value where 10 000 is the start of the campaign.
fn index(v: i32) -> String {
    format!("{}", v / 100)
}
pub(super) fn signed_percent(v: i32) -> String {
    format!("{}{}", if v > 0 { "+" } else { "" }, percent(i64::from(v)))
}
fn pressure_color(v: i32) -> Color32 {
    theme::grade(-v, -45, -20)
}
fn regime_icon(r: CurrencyRegime) -> &'static str {
    match r {
        CurrencyRegime::Float => "trend_up",
        CurrencyRegime::Managed => "scales",
        CurrencyRegime::Peg => "shield",
        CurrencyRegime::Union => "handshake",
    }
}
/// Colour of a currency by how far it moved in a year.
pub(super) fn change_color(bps: i32) -> Color32 {
    let calm = Color32::from_rgb(150, 142, 120);
    if bps < 0 {
        calm.lerp_to_gamma(BAD, (-bps as f32 / 2000.0).min(1.0))
    } else {
        calm.lerp_to_gamma(DEAR, (bps as f32 / 1200.0).min(1.0))
    }
}
/// How a country's currency works, in a few words.
pub(super) fn regime_words(world: &World, id: &CountryId) -> String {
    match (world.currency_union_of(id), world.public_finance(id)) {
        (Some(u), _) => format!("Uses the {}", u.name),
        (None, Some(p)) => p.money.regime.label().to_owned(),
        _ => String::new(),
    }
}

impl Finance {
    pub(super) fn currency(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let p = world.public_finance(me)?;
        let m = &p.money;
        let size = size_of(world, content, me);
        let shared = world.currency_union_of(me);
        let mut outcome = None;
        theme::section(ui, &format!("Your currency: {}", world.money_unit(me).name));
        theme::card(ui, |ui| {
            fact(
                ui,
                "How its rate is set",
                &regime_words(world, me),
                BRASS_BRIGHT,
            )
            .on_hover_text(m.regime.text());
            if shared.is_some() {
                self.to_shared |= ui
                    .horizontal(|ui| {
                        material::text_button(ui, true, "Who shares it, and how to leave", 12.5)
                    })
                    .inner
                    .clicked();
            }
            let year = world.currency_quote_change(me, 12);
            fact(
                ui,
                "Exchange rate, last twelve months",
                &signed_percent(year),
                theme::grade(year, -800, -200),
            )
            .on_hover_text("Against the average of the world's currencies.");
            fact(
                ui,
                "Real value (100 at the start)",
                &index(p.currency),
                theme::grade(p.currency, 7500, 9300),
            )
            .on_hover_text(
                "What the currency buys abroad once price rises are taken out. High: cheap imports, weak exports. Low: the reverse, and debt in foreign money weighs more.",
            );
            fact(
                ui,
                "Reserves abroad",
                &format!("{} · {} of GDP", money(m.reserves), percent(m.reserves * 10_000 / size)),
                theme::grade((world.currency_cover(content, me)) as i32, 150, 400),
            )
            .on_hover_text("Gold and foreign money of the central bank. This is not cash: it is there to hold the rate and to reassure lenders.");
            if let Some(s) = &m.swap {
                fact(
                    ui,
                    &format!("Promised by {}", name_of(content, &s.from.0)),
                    &money(s.amount),
                    GOOD,
                );
            }
            if world.currency_trusted(me) {
                note(
                    ui,
                    "This is a reserve currency: other countries keep their savings in it. In a world crisis it gains value, and you need few reserves of your own.",
                );
            }
            if m.controls {
                note(ui, "Money may leave the country only with a permit.");
            }
            if let Some(day) = m.defended_until {
                note(
                    ui,
                    format!(
                        "The bank defends the rate for another {}.",
                        span(days_left(world, day))
                    ),
                );
            }
            if let Some(day) = m.joining {
                note(
                    ui,
                    format!(
                        "Entry to the shared currency in {}.",
                        span(days_left(world, day))
                    ),
                );
            }
            if shared.is_none() {
                theme::meter(
                    ui,
                    m.pressure as f32 / 100.0,
                    pressure_color(m.pressure),
                    &format!("Pressure on the currency {}", m.pressure),
                )
                .on_hover_text("Above 55 savers run. A fixed or managed rate falls when the reserves are gone.");
                let why = world.currency_pressure_parts(content, me);
                reasons(ui, &why, |v| format!("{v:+}"), true);
            }
        });
        if m.quote_history.len() > 1 {
            history(
                ui,
                &[
                    (&m.quote_history, BRASS, "Exchange rate"),
                    (&m.real_history, DEAR, "Real value"),
                ],
                index,
            );
        }
        self.board(ui, content, world);
        let fair = world.currency_fair_value(content, me);
        theme::section(ui, "What moves it");
        note(
            ui,
            format!(
                "{} The market thinks it is worth {}.",
                match fair - p.currency {
                    ..=-300 => "It is too dear and wants to fall.",
                    300.. => "It is cheap and wants to rise.",
                    _ => "It is about where it belongs.",
                },
                index(fair)
            ),
        );
        let parts: Vec<_> = world
            .currency_value_parts(content, me)
            .into_iter()
            .filter(|(_, v)| v.abs() >= 10)
            .collect();
        reasons(ui, &parts, signed_percent, false);

        if let Some(u) = shared {
            if std::mem::take(&mut self.to_shared) {
                ui.scroll_to_cursor(Some(egui::Align::TOP));
            }
            theme::section(ui, "The shared currency");
            let others: Vec<_> = u
                .members
                .iter()
                .filter(|c| *c != me)
                .map(|c| name_of(content, &c.0))
                .collect();
            fact(ui, "Who decides on interest", &u.bank, BRASS_BRIGHT);
            if let Some((code, title, units)) = currency_use(&me.0)
                .and_then(|c| c.old.as_ref())
                .filter(|_| u.code == EURO)
            {
                fact(ui, "Your old money", title, PARCHMENT);
                note(
                    ui,
                    format!("Given up at {units} {code} for 1 EUR. It returns if you leave."),
                );
            }
            note(ui, format!("Shared with {}.", others.join(", ")));
            outcome = shared::exits(ui, content, world, me, m).or(outcome);
            return self.shared_money(ui, content, world).or(outcome);
        }

        theme::section(ui, "How should the rate be set?");
        let options = [
            (CurrencyRegime::Float, "Float"),
            (CurrencyRegime::Managed, "Managed"),
            (CurrencyRegime::Peg, "Fixed"),
        ]
        .into_iter()
        .map(|(regime, label)| {
            (
                money_order(MoneyOrder::SetRegime { regime }),
                label,
                regime_icon(regime),
                regime == m.regime,
            )
        })
        .collect();
        outcome = order_choice(ui, content, world, options).or(outcome);
        note(ui, m.regime.text());
        if m.regime != CurrencyRegime::Float {
            choose(
                ui,
                "Move the rate",
                &mut self.shift,
                &[-20, -10, -5, 5]
                    .map(|v: i32| (v, format!("{}{}%", if v > 0 { "+" } else { "−" }, v.abs()))),
            );
            let label = if self.shift < 0 { "Devalue" } else { "Revalue" };
            outcome = confirm_order_button(
                ui,
                content,
                world,
                money_order(MoneyOrder::MoveRate {
                    percent: self.shift,
                }),
                label,
                "percent",
                "The whole world will notice.",
            )
            .or(outcome);
        }
        outcome = order_button(
            ui,
            content,
            world,
            money_order(MoneyOrder::DefendCurrency),
            "Defend it with a higher bank rate",
            "shield",
        )
        .or(outcome);
        outcome = order_button(
            ui,
            content,
            world,
            money_order(MoneyOrder::MoneyControls { on: !m.controls }),
            if m.controls {
                "Let money move freely"
            } else {
                "Limit money leaving the country"
            },
            "lock",
        )
        .or(outcome);

        theme::section(ui, "Reserves");
        choose_size(
            ui,
            world,
            content,
            me,
            "Amount",
            &mut self.reserve_move,
            &[50, 100, 200, 500],
        );
        let amount = slice(world, content, me, self.reserve_move);
        ui.columns(2, |cells| {
            outcome = order_button(
                &mut cells[0],
                content,
                world,
                money_order(MoneyOrder::BuyReserves { amount }),
                "Buy",
                "coins",
            )
            .or(outcome.take());
            outcome = order_button(
                &mut cells[1],
                content,
                world,
                money_order(MoneyOrder::SellReserves { amount }),
                "Sell",
                "vault",
            )
            .or(outcome.take());
        });
        if m.swap.is_none() {
            caption(ui, "Ask a friend to stand behind the currency");
            pick_country(ui, content, world, "swap-friend", &mut self.friend);
            if let Some(friend) = self.friend.clone() {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    money_order(MoneyOrder::AskSwapLine { friend }),
                    "Ask for support",
                    "handshake",
                )
                .or(outcome);
            }
        }
        let euro = world
            .finance_state()
            .and_then(|f| f.currency_unions.iter().find(|u| u.code == EURO));
        if let Some(u) = euro {
            theme::section(ui, &format!("Join the {}", u.name));
            let bars = world.union_entry_bars(content, me);
            if bars.is_empty() {
                note(ui, "You meet every condition.");
            }
            for bar in bars {
                note(ui, format!("Not yet: {bar}"));
            }
            if world.euro_opt_out(me) {
                outcome = confirm_order_button(
                    ui,
                    content,
                    world,
                    money_order(MoneyOrder::EndOptOut),
                    "Give up the opt-out",
                    "scroll",
                    "The treaty right to stay out does not come back.",
                )
                .or(outcome);
            }
            outcome = confirm_order_button(
                ui,
                content,
                world,
                money_order(MoneyOrder::JoinUnion),
                "Prepare to join",
                "handshake",
                "Coming back out is far harder than going in.",
            )
            .or(outcome);
        }
        self.shared_money(ui, content, world).or(outcome)
    }

    pub(super) fn prices(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let p = world.public_finance(me)?;
        let m = &p.money;
        let mut outcome = None;
        let heading = world.inflation_heading(content, me);
        theme::section(ui, "The cost of living");
        theme::card(ui, |ui| {
            fact(
                ui,
                "Prices rise",
                &format!("{} a year", rate_text(p.inflation)),
                price_color(p.inflation),
            );
            fact(ui, "Heading for", &rate_text(heading), price_color(heading))
                .on_hover_text("Where the forces below would take prices in about half a year.");
            fact(
                ui,
                "People expect",
                &rate_text(p.expected_inflation),
                PARCHMENT,
            )
            .on_hover_text(
                "Fear of rising prices makes them rise. It builds slowly and fades slowly.",
            );
            fact(
                ui,
                "Wages rise",
                &format!("{} a year", rate_text(m.wages)),
                PARCHMENT,
            );
            fact(
                ui,
                "What a wage buys (100 at the start)",
                &index(m.real_pay),
                theme::grade(m.real_pay, 9400, 9850),
            )
            .on_hover_text("When it falls, workers grow angry and may strike.");
            if m.held_back > 0 {
                fact(
                    ui,
                    "Held back by price controls",
                    &rate_text(m.held_back),
                    WARN,
                )
                .on_hover_text("This comes through once controls end. Until then shelves empty.");
            }
        });
        if m.price_history.len() > 1 {
            history(ui, &[(&m.price_history, WARN, "Prices rise")], |v| {
                format!("{} a year", rate_text(v))
            });
        }
        theme::section(ui, "Why prices rise");
        reasons(ui, &world.inflation_parts(content, me), signed_rate, true);
        note(
            ui,
            "Prices move towards the sum of these over about half a year.",
        );
        theme::section(ui, "Who feels it");
        note(
            ui,
            match p.inflation {
                ..0 => "Shoppers wait for better prices. Tax income sags and old debt weighs more.",
                0..400 => "Hardly anyone talks about prices.",
                400..900 => {
                    "Households feel poorer. Savers lose if the bank's rate is lower than this."
                }
                900..3000 => {
                    "Savings melt, business cannot plan and taxes arrive worth less. The debt shrinks."
                }
                _ => {
                    "The currency is losing its value. Savings are gone and the treasury can barely plan ahead."
                }
            },
        );

        if world.currency_union_of(me).is_none() {
            theme::section(ui, "The bank's aim");
            let options = [(200, "2%"), (400, "4%"), (600, "6%")]
                .into_iter()
                .map(|(target, l)| {
                    (
                        money_order(MoneyOrder::SetPriceAim { target }),
                        l,
                        "trend_up",
                        target == m.target,
                    )
                })
                .collect();
            outcome = order_choice(ui, content, world, options).or(outcome);
        }
        theme::section(ui, "What you can do");
        note(
            ui,
            "The surest cures are a higher bank rate and a balanced budget. These buy time.",
        );
        for (order, label, icon) in [
            (
                MoneyOrder::WagePact,
                "Ask the unions for a wage pact",
                "handshake",
            ),
            (
                MoneyOrder::Subsidies { on: !m.subsidies },
                if m.subsidies {
                    "End subsidies on food and fuel"
                } else {
                    "Subsidise food and fuel"
                },
                "coins",
            ),
            (
                MoneyOrder::PriceControls {
                    on: !m.price_controls,
                },
                if m.price_controls {
                    "End price controls"
                } else {
                    "Fix prices by law"
                },
                "lock",
            ),
        ] {
            outcome = order_button(ui, content, world, money_order(order), label, icon).or(outcome);
        }
        if let Some(day) = m.wage_pact {
            note(
                ui,
                format!(
                    "The wage pact holds for another {}.",
                    span(days_left(world, day))
                ),
            );
        }
        if p.inflation >= 1500 {
            outcome = confirm_order_button(
                ui,
                content,
                world,
                money_order(MoneyOrder::ReformCurrency),
                "Bring in new money",
                "coins",
                "It works once, and only if the presses stay still.",
            )
            .or(outcome);
        }
        outcome
    }
}
/// Yearly rise of prices for the bar at the top.
pub fn price_reading(world: &World) -> Option<(String, Color32)> {
    let p = world.public_finance(&world.player)?;
    Some((percent(i64::from(p.inflation)), price_color(p.inflation)))
}
pub(super) fn price_color(v: i32) -> Color32 {
    if v < 0 {
        WARN
    } else {
        theme::grade(-v, -900, -400)
    }
}

// ---- Other countries, map and alerts -----------------------------------------

pub(super) fn currency_chip(ui: &mut Ui, content: &Content, world: &World, id: &CountryId) {
    let Some(p) = world.public_finance(id) else {
        return;
    };
    let year = world.currency_quote_change(id, 12);
    chip(
        ui,
        "coins",
        &format!("Currency {} in a year", signed_percent(year)),
        change_color(year),
    )
    .on_hover_ui(|ui| {
        let lines: Vec<_> = world
            .currency_value_parts(content, id)
            .iter()
            .map(|(l, v)| (l.clone(), signed_percent(*v), sign_color(i64::from(*v))))
            .collect();
        breakdown(
            ui,
            &regime_words(world, id),
            (index(p.currency), PARCHMENT),
            &lines,
        );
        note(
            ui,
            format!(
                "Real value, 100 at the start. Reserves {} of GDP.",
                percent(p.money.reserves * 10_000 / size_of(world, content, id))
            ),
        );
    });
}
pub(in crate::grand) fn currency_shade(world: &World, code: &str) -> Option<Shade> {
    let who = id(code);
    let p = world.public_finance(&who)?;
    Some(Shade {
        fill: change_color(world.currency_quote_change(&who, 12))
            .lerp_to_gamma(Color32::from_rgb(52, 54, 58), 0.18),
        stripe: (p.money.pressure >= 45).then_some(BRASS_BRIGHT),
    })
}
pub(in crate::grand) fn currency_legend() -> Vec<(Color32, String)> {
    vec![
        (change_color(1200), "Gained 12% or more in a year".into()),
        (change_color(0), "Hardly moved".into()),
        (change_color(-800), "Lost 8%".into()),
        (change_color(-2000), "Lost 20% or more".into()),
        (BRASS_BRIGHT, "Striped: under attack".into()),
    ]
}
pub(in crate::grand) fn currency_hint(world: &World, code: &str) -> Option<String> {
    let who = id(code);
    let p = world.public_finance(&who)?;
    Some(format!(
        "{} · {} in a year · prices rise {}",
        regime_words(world, &who),
        signed_percent(world.currency_quote_change(&who, 12)),
        rate_text(p.inflation)
    ))
}
pub(super) fn money_alerts(
    content: &Content,
    world: &World,
    add: &mut dyn FnMut(&'static str, Color32, &str, String),
) {
    let me = &world.player;
    let Some(p) = world.public_finance(me) else {
        return;
    };
    let m = &p.money;
    let held = matches!(m.regime, CurrencyRegime::Peg | CurrencyRegime::Managed);
    let cover = world.currency_cover(content, me);
    if held && m.pressure >= 45 {
        add(
            "warning",
            BAD,
            "The currency is under attack",
            format!(
                "Reserves are down to {} of GDP. Defend the rate, devalue or let it float.",
                percent(cover)
            ),
        );
    } else if held && cover < 150 {
        add(
            "vault",
            WARN,
            "Reserves run low",
            format!(
                "{} of GDP is left to hold the exchange rate.",
                percent(cover)
            ),
        );
    }
    if m.crises
        .last()
        .is_some_and(|c| world.day.units() - c.day.units() < 60)
    {
        add(
            "trend_down",
            BAD,
            "The currency crashed",
            "Imports and foreign debt cost far more. The rate now floats.".into(),
        );
    }
    if p.inflation > 900 {
        add(
            "trend_up",
            WARN,
            "Prices run away",
            format!(
                "Prices rise {} a year. People feel poorer.",
                percent(i64::from(p.inflation))
            ),
        );
    } else if p.inflation < 0 && p.expected_inflation < 0 {
        add(
            "trend_down",
            WARN,
            "Prices are falling",
            "Shoppers wait and debts weigh more. A lower bank rate would help.".into(),
        );
    }
    if m.held_back > 400 {
        add(
            "warning",
            WARN,
            "Shelves are emptying",
            "Price controls have held back too much. The longer they stay, the harder the end."
                .into(),
        );
    }
}
