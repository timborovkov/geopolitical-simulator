//! Four of the pages under the rating: debt, central bank, wealth fund and lending.
use super::*;

const TERMS: [(BondTerm, &str); 3] = [
    (BondTerm::Short, "1 year"),
    (BondTerm::Medium, "5 years"),
    (BondTerm::Long, "15 years"),
];
fn terms() -> Vec<(BondTerm, String)> {
    TERMS.iter().map(|(t, l)| (*t, (*l).to_owned())).collect()
}
fn labels<T: Copy>(all: &[T], label: impl Fn(&T) -> &'static str) -> Vec<(T, String)> {
    all.iter().map(|v| (*v, label(v).to_owned())).collect()
}
/// A choice of government from a list, as its name.
pub(super) fn pick_country(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    salt: &str,
    chosen: &mut Option<CountryId>,
) {
    let name = chosen
        .as_ref()
        .map_or("Choose a government".to_owned(), |c| name_of(content, &c.0));
    egui::ComboBox::from_id_salt(salt)
        .width((ui.available_width() - 12.0).max(60.0))
        .truncate()
        .selected_text(name)
        .show_ui(ui, |ui| {
            let Some(f) = world.finance_state() else {
                return;
            };
            let mut all: Vec<_> = f
                .nations
                .iter()
                .filter(|(c, _)| **c != world.player)
                .map(|(c, p)| (name_of(content, &c.0), c, p))
                .collect();
            all.sort_by(|a, b| a.0.cmp(&b.0));
            for (name, c, p) in all {
                let label = format!("{name} · {}", credit_letters(p.rating));
                ui.selectable_value(chosen, Some(c.clone()), label);
            }
        });
}
impl Finance {
    // ---- Trouble -------------------------------------------------------------

    /// Shown above every page while something is wrong; otherwise nothing.
    pub(super) fn trouble(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let p = world.public_finance(me)?;
        let mut outcome = None;
        if let Some(o) = &p.offer {
            theme::section(ui, "The international lender's offer");
            theme::card(ui, |ui| {
                outcome = rescue_terms(ui, content, world, o);
                note(
                    ui,
                    format!("Stands for another {}.", span(days_left(world, o.expires))),
                );
            });
        }
        if let Some(r) = &p.rescue {
            theme::section(ui, "Rescue programme");
            theme::card(ui, |ui| {
                fact(ui, "Ends in", &span(days_left(world, r.until)), PARCHMENT);
                fact(
                    ui,
                    "Next review in",
                    &span(days_left(world, r.next_review)),
                    PARCHMENT,
                );
                fact(
                    ui,
                    "Still to come",
                    &money(r.tranche.0 * i64::from(r.left)),
                    GOOD,
                );
                fact(
                    ui,
                    "Cuts",
                    &format!("{} a year", percent(i64::from(r.cuts))),
                    BAD,
                );
                match world.rescue_breach(content, me) {
                    Some(why) => note(ui, format!("The lender will object: {why}.")),
                    None => note(ui, "You are keeping your word."),
                }
                outcome = confirm_order_button(
                    ui,
                    content,
                    world,
                    finance(FinanceOrder::LeaveRescue),
                    "Walk out",
                    "warning",
                    "The money stops and the rating falls.",
                )
                .or(outcome.take());
            });
        }
        let Some(why) = world.debt_trouble(content, me) else {
            return outcome;
        };
        theme::section(ui, "Debt trouble");
        theme::card(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(why).font(bold(14.5)).color(BAD)).wrap());
            note(
                ui,
                "You can sell bonds or part of the wealth fund, ask for a rescue, talk to the holders, or stop paying.",
            );
            if p.offer.is_none() && p.rescue.is_none() {
                outcome = prime_order_button(
                    ui,
                    content,
                    world,
                    finance(FinanceOrder::AskRescue),
                    "Ask for a rescue",
                    "handshake",
                )
                .or(outcome.take());
            }
            choose(
                ui,
                "Ask the holders to give up",
                &mut self.cut,
                &[15, 30, 45, 60].map(|v| (v, format!("{v}%"))),
            );
            outcome = confirm_order_button(
                ui,
                content,
                world,
                finance(FinanceOrder::Settle { cut: self.cut }),
                "Offer a settlement",
                "scales",
                "Lenders will remember it.",
            )
            .or(outcome.take());
            if !world.in_default(me) {
                for (scope, label) in [
                    (DefaultScope::ForeignOnly, "Stop paying foreign holders"),
                    (DefaultScope::Everyone, "Stop paying everyone"),
                ] {
                    outcome = confirm_order_button(
                        ui,
                        content,
                        world,
                        finance(FinanceOrder::Default { scope }),
                        label,
                        "prohibit",
                        "This is a default. It is remembered for fifteen years.",
                    )
                    .or(outcome.take());
                }
            }
        });
        outcome
    }

    // ---- Debt ----------------------------------------------------------------

    pub(super) fn debt(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let p = world.public_finance(me)?;
        let mut outcome = self.bond_sale(ui, content, world, p);

        theme::section(ui, "Repayment calendar");
        let years = world.bond_calendar(me);
        let most = years.iter().map(|y| y.principal).max().unwrap_or(1).max(1);
        if years.is_empty() {
            note(ui, "Nothing is owed.");
        }
        for y in years.iter().take(12) {
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, 0.0, stripe(ui, rect));
            let at = |x: f32| Pos2::new(x, rect.center().y);
            line(
                painter,
                at(rect.left() + 6.0),
                Align2::LEFT_CENTER,
                &y.year.to_string(),
                bold(13.0),
                PARCHMENT,
                44.0,
            );
            let field = Rect::from_min_max(
                Pos2::new(rect.left() + 52.0, rect.top() + 4.0),
                Pos2::new(rect.right() - 82.0, rect.bottom() - 4.0),
            );
            segments(
                painter,
                field,
                &[
                    ((y.principal - y.foreign_money) as f32, BRASS),
                    (y.foreign_money as f32, WARN),
                ],
                most as f32,
            );
            line(
                painter,
                at(rect.right() - 6.0),
                Align2::RIGHT_CENTER,
                &money(y.principal),
                bold(13.0),
                PARCHMENT,
                72.0,
            );
            response.on_hover_text(format!(
                "{} falls due in {}, at {} on average.\nOwed in foreign money: {}.",
                money(y.principal),
                y.year,
                rate_text(y.rate),
                money(y.foreign_money)
            ));
        }
        if years.iter().any(|y| y.foreign_money > 0) {
            note(
                ui,
                "Orange: owed in foreign money. It grows when the currency weakens.",
            );
        }
        if years.len() > 12 {
            let rest: i64 = years.iter().skip(12).map(|y| y.principal).sum();
            note(ui, format!("{} more falls due later.", money(rest)));
        }
        let share = world.refinancing_share(me);
        note(
            ui,
            format!("Lenders would swap about {share}% of what falls due for new bonds today."),
        );

        theme::section(ui, "Who holds the debt");
        for h in world.bond_holdings(me) {
            let (who, about) = match &h.holder {
                CreditHolder::Domestic => (
                    "Savers and banks at home".to_owned(),
                    "Their interest stays in the country.",
                ),
                CreditHolder::Foreign => (
                    "Holders abroad".to_owned(),
                    "They sell first when they are afraid.",
                ),
                CreditHolder::State(c) => (
                    name_of(content, &c.0),
                    "Another government. It has a hold over you.",
                ),
                CreditHolder::Lender => (
                    "The international lender".to_owned(),
                    "Always paid first; no default touches it.",
                ),
            };
            fact(
                ui,
                &who,
                &format!(
                    "{} · {}%",
                    money(h.amount),
                    (h.amount * 200 / world.countries[me].debt.0.max(1) + 1) / 2
                ),
                PARCHMENT,
            )
            .on_hover_text(about);
        }

        theme::section(ui, "Standing orders");
        outcome = self.debt_office(ui, content, world, p).or(outcome);

        theme::section(ui, "Why this rating");
        reasons(
            ui,
            &world.credit_score_parts(content, me),
            |v| theme::signed(i64::from(v)),
            false,
        );
        let score = world.credit_score(content, me);
        fact(
            ui,
            "Score out of 100",
            &score.to_string(),
            grade_color(credit_grade_of(score)),
        )
        .on_hover_text("Five points make one step on the scale.");
        let (up, down) = world.credit_advice(content, me);
        for (title, list) in [("What would raise it", up), ("What would lower it", down)] {
            caption(ui, title);
            for text in list {
                note(ui, format!("· {text}"));
            }
        }

        theme::section(ui, "What borrowing costs");
        choose(ui, "For a bond of", &mut self.term, &terms());
        reasons(
            ui,
            &world.borrowing_rate_parts(content, me, self.term, false),
            signed_rate,
            true,
        );
        fact(
            ui,
            "Together",
            &rate_text(world.borrowing_rate(content, me, self.term, false)),
            BRASS_BRIGHT,
        );
        if p.rate_history.len() > 1
            && let Some(f) = world.finance_state()
        {
            history(
                ui,
                &[
                    (&f.world_history, MUTED, "World rate"),
                    (&p.rate_history, BRASS_BRIGHT, "Your five-year rate"),
                ],
                rate_text,
            );
        }
        note(
            ui,
            "All sums are in constant prices, so these rates come on top of ordinary inflation.",
        );
        outcome
    }
    fn plan(&self, world: &World, content: &Content, me: &CountryId) -> BondPlan {
        BondPlan {
            amount: slice(world, content, me, self.sale),
            term: self.term,
            foreign: self.market != Market::Home,
            foreign_money: self.market == Market::AbroadForeign,
            extra: self.extra,
        }
    }
    fn bond_sale(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &PublicFinance,
    ) -> Option<Outcome> {
        let me = &world.player;
        theme::section(ui, "Sell bonds");
        let mut outcome = None;
        theme::card(ui, |ui| {
            if let Some(s) = &p.sale {
                fact(
                    ui,
                    &format!("{} for {}", money(s.plan.amount.0), s.plan.term.label()),
                    &format!("on {}", short_date(s.sale_day)),
                    PARCHMENT,
                );
                note(ui, "Rate and demand are settled on the day.");
                outcome = order_button(
                    ui,
                    content,
                    world,
                    finance(FinanceOrder::CancelSale),
                    "Call it off",
                    "prohibit",
                );
                return;
            }
            choose_size(
                ui,
                world,
                content,
                me,
                "Amount",
                &mut self.sale,
                &[100, 200, 500, 1000],
            );
            choose(ui, "To be repaid after", &mut self.term, &terms());
            choose(
                ui,
                "Sold",
                &mut self.market,
                &[
                    (Market::Home, "At home".to_owned()),
                    (Market::Abroad, "Abroad".to_owned()),
                    (Market::AbroadForeign, "Foreign money".to_owned()),
                ],
            );
            choose(
                ui,
                "Extra interest to draw buyers",
                &mut self.extra,
                &[0, 50, 100, 200].map(|v| {
                    (
                        v,
                        if v == 0 {
                            "None".to_owned()
                        } else {
                            format!("+{}", rate_text(v))
                        },
                    )
                }),
            );
            let plan = self.plan(world, content, me);
            let demand = world.expected_demand(content, me, &plan);
            let rate =
                world.borrowing_rate(content, me, plan.term, plan.foreign_money) + plan.extra;
            let raised = plan.amount.0 * i64::from(demand) / 100;
            ui.add_space(4.0);
            theme::meter(
                ui,
                demand as f32 / 100.0,
                theme::grade(demand, 25, 80),
                &format!("Buyers for about {demand}%"),
            )
            .on_hover_ui(|ui| {
                let parts = world.bond_demand(content, me, &plan);
                let lines: Vec<_> = parts
                    .iter()
                    .map(|(l, v)| (l.clone(), format!("{v:+}"), sign_color(i64::from(*v))))
                    .collect();
                breakdown(
                    ui,
                    "Demand for this bond",
                    (format!("{demand}%"), PARCHMENT),
                    &lines,
                );
                note(ui, "Below 25% the sale fails and lenders take fright.");
            });
            fact(ui, "Expected rate", &rate_text(rate), PARCHMENT);
            fact(ui, "Expected cash", &money(raised), GOOD);
            fact(
                ui,
                "Interest each year",
                &money(raised * i64::from(rate) / 10_000),
                BAD,
            );
            outcome = prime_order_button(
                ui,
                content,
                world,
                finance(FinanceOrder::SellBonds { plan }),
                "Prepare the sale",
                "vault",
            );
        });
        outcome
    }
    fn debt_office(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &PublicFinance,
    ) -> Option<Outcome> {
        let me = &world.player;
        let o = &p.office;
        let instruct = |refinance, term, paydown| {
            finance(FinanceOrder::Instruct {
                refinance,
                term,
                paydown,
            })
        };
        caption(ui, "When bonds and bills fall due");
        let mut outcome = order_choice(
            ui,
            content,
            world,
            vec![
                (
                    instruct(true, o.term, o.paydown),
                    "Borrow anew",
                    "calendar",
                    o.refinance,
                ),
                (
                    instruct(false, o.term, o.paydown),
                    "Pay in cash",
                    "coins",
                    !o.refinance,
                ),
            ],
        );
        if o.refinance {
            note(
                ui,
                "The debt office swaps old bonds for new ones and sells bonds for bills it cannot pay, while lenders lend.",
            );
            caption(ui, "Into new bonds of");
            let options = TERMS
                .iter()
                .map(|(t, l)| (instruct(true, *t, o.paydown), *l, "scroll", *t == o.term))
                .collect();
            outcome = order_choice(ui, content, world, options).or(outcome);
        }
        caption(ui, "Pay down the debt every year by");
        let options = [(0, "Nothing"), (50, "0.5%"), (100, "1%"), (200, "2%")]
            .into_iter()
            .map(|(v, l)| {
                (
                    instruct(o.refinance, o.term, v),
                    l,
                    "trend_down",
                    v == o.paydown,
                )
            })
            .collect();
        outcome = order_choice(ui, content, world, options).or(outcome);
        note(
            ui,
            "Share of a year's output, taken only while cash stays above 2%.",
        );
        choose_size(
            ui,
            world,
            content,
            me,
            "Buy back bonds now",
            &mut self.buy_back,
            &[50, 100, 200, 500],
        );
        outcome = order_button(
            ui,
            content,
            world,
            finance(FinanceOrder::BuyBack {
                amount: slice(world, content, me, self.buy_back),
            }),
            "Buy back",
            "coins",
        )
        .or(outcome);
        choose_size(
            ui,
            world,
            content,
            me,
            "Give money back to the people",
            &mut self.rebate,
            &[25, 50, 100, 200],
        );
        outcome = order_button(
            ui,
            content,
            world,
            finance(FinanceOrder::GiveBack {
                amount: slice(world, content, me, self.rebate),
            }),
            "Pay a tax rebate",
            "hand_coins",
        )
        .or(outcome);
        let (rule, label, about) = match o.rule {
            BudgetRule::Free => (
                BudgetRule::Brake,
                "Pass a debt brake",
                "A law that limits new borrowing. Lenders welcome it, but voters dislike the cuts.",
            ),
            BudgetRule::Brake => (
                BudgetRule::Free,
                "Lift the debt brake",
                "The debt brake is in force: new bonds are hard to get approved.",
            ),
        };
        caption(ui, "Debt brake");
        note(ui, about);
        order_button(
            ui,
            content,
            world,
            finance(FinanceOrder::SetBudgetRule { rule }),
            label,
            "scales",
        )
        .or(outcome)
    }

    // ---- Central bank --------------------------------------------------------

    pub(super) fn bank(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let p = world.public_finance(me)?;
        let f = world.finance_state()?;
        let mut outcome = None;
        theme::section(ui, "The central bank");
        theme::card(ui, |ui| {
            fact(ui, "Standing", p.bank.mandate.label(), BRASS_BRIGHT);
            fact(ui, "Central bank rate", &rate_text(p.bank.rate), PARCHMENT)
                .on_hover_text("High rates slow prices and the economy; low rates do the reverse.");
            fact(
                ui,
                "Prices rise",
                &format!("{} a year", rate_text(p.inflation)),
                money::price_color(p.inflation),
            );
            if world.currency_union_of(me).is_some() {
                note(ui, "One bank and one rate for all who share the currency.");
            }
            if let Some(day) = p.bank.pressed_until {
                note(
                    ui,
                    format!(
                        "The bank gives way to pressure for another {}.",
                        span(days_left(world, day))
                    ),
                );
            }
        });
        theme::section(ui, "Who decides the rate");
        outcome = order_choice(
            ui,
            content,
            world,
            [
                (BankMandate::Independent, "Independent", "bank"),
                (BankMandate::Guided, "Guided", "handshake"),
                (BankMandate::Controlled, "Under orders", "crown"),
            ]
            .into_iter()
            .map(|(m, l, i)| {
                (
                    finance(FinanceOrder::SetMandate { mandate: m }),
                    l,
                    i,
                    m == p.bank.mandate,
                )
            })
            .collect(),
        )
        .or(outcome);
        if p.bank.mandate == BankMandate::Controlled {
            caption(
                ui,
                &format!("Your order to the bank: {}", rate_text(p.bank.ordered)),
            );
            let options = [
                (0, "0%"),
                (200, "2%"),
                (400, "4%"),
                (800, "8%"),
                (1500, "15%"),
            ]
            .into_iter()
            .map(|(rate, l)| {
                (
                    finance(FinanceOrder::OrderRate { rate }),
                    l,
                    "percent",
                    rate == p.bank.ordered,
                )
            })
            .collect();
            outcome = order_choice(ui, content, world, options).or(outcome);
        } else {
            outcome = order_button(
                ui,
                content,
                world,
                finance(FinanceOrder::LeanOnBank),
                "Lean on the bank to cut its rate",
                "megaphone",
            )
            .or(outcome);
        }
        outcome = bubbles::show(ui, content, world).or(outcome);
        theme::section(ui, "Print money");
        note(
            ui,
            "New money does not create new goods. The treasury gains cash while savings lose value and prices rise.",
        );
        choose_size(
            ui,
            world,
            content,
            me,
            "Amount",
            &mut self.print,
            &[25, 50, 100, 250],
        );
        outcome = confirm_order_button(
            ui,
            content,
            world,
            finance(FinanceOrder::PrintMoney {
                amount: slice(world, content, me, self.print),
            }),
            "Run the presses",
            "coins",
            "Savers and lenders will notice.",
        )
        .or(outcome);
        theme::section(ui, "Money in the world");
        fact(ui, f.climate.label(), &rate_text(f.world_rate), PARCHMENT)
            .on_hover_text("What the safest borrower pays.");
        theme::meter(
            ui,
            f.panic as f32 / 100.0,
            theme::grade(-f.panic, -40, -15),
            &format!("Fear among lenders {}", f.panic),
        )
        .on_hover_text("Defaults and failed sales spread fear. Weak borrowers feel it first.");
        outcome
    }

    // ---- Wealth fund ---------------------------------------------------------

    pub(super) fn fund(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let p = world.public_finance(me)?;
        let Some(f) = &p.fund else {
            return self.found(ui, content, world);
        };
        let mut outcome = None;
        let (frozen, by) = world.fund_frozen(me);
        theme::section(ui, "The national wealth fund");
        theme::card(ui, |ui| {
            fact(ui, "Worth", &money(f.value), GOOD)
                .on_hover_text("What the assets would fetch. This is not cash.");
            fact(ui, "Purpose", f.purpose.label(), BRASS_BRIGHT).on_hover_text(f.purpose.text());
            fact(ui, "Paid in so far", &money(f.paid_in), PARCHMENT);
            fact(ui, "Paid out so far", &money(f.paid_out), PARCHMENT);
            let year: i32 = f.returns.iter().sum();
            fact(
                ui,
                "Return, last twelve months",
                &signed_rate(year),
                sign_color(i64::from(year)),
            );
            if f.on_its_way() > 0 {
                fact(ui, "On its way to you", &money(f.on_its_way()), GOOD);
            }
            if frozen > 0 {
                fact(ui, "Frozen abroad", &money(frozen), BAD);
                let names: Vec<_> = by.iter().map(|c| name_of(content, &c.0)).collect();
                note(
                    ui,
                    format!("Locked by the sanctions of {}.", names.join(", ")),
                );
            }
        });
        if f.history.len() > 1 {
            // Values are drawn in ten-thousandths of the largest one.
            let most = f.history.iter().copied().max().unwrap_or(1).max(1);
            let line: Vec<i32> = f
                .history
                .iter()
                .map(|v| (*v as i128 * 10_000 / i128::from(most)) as i32)
                .collect();
            history(ui, &[(&line, GOOD, "Worth")], |v| {
                money((i128::from(v) * i128::from(most) / 10_000) as i64)
            });
        }
        let run = |risk, source, payout| {
            finance(FinanceOrder::RunFund {
                risk,
                source,
                payout,
            })
        };
        theme::section(ui, "How it is run");
        caption(ui, "Risk");
        outcome = order_choice(
            ui,
            content,
            world,
            [
                (FundRisk::Careful, "shield"),
                (FundRisk::Balanced, "scales"),
                (FundRisk::Bold, "trend_up"),
            ]
            .into_iter()
            .map(|(r, i)| (run(r, f.source, f.payout), r.label(), i, r == f.risk))
            .collect(),
        )
        .or(outcome);
        caption(ui, "Regular savings");
        outcome = order_choice(
            ui,
            content,
            world,
            [
                (FundSource::Reserves, "None", "prohibit"),
                (FundSource::Surplus, "Spare cash", "coins"),
                (FundSource::Exports, "Energy exports", "drop"),
            ]
            .into_iter()
            .map(|(s, l, i)| (run(f.risk, s, f.payout), l, i, s == f.source))
            .collect(),
        )
        .or(outcome);
        note(
            ui,
            format!(
                "Spare cash: a slice of what the treasury holds above 5% of output. Energy exports: a tenth of what they bring, now {} a year.",
                money(world.energy_exports(me) / 10)
            ),
        );
        caption(ui, "Paid to the treasury each year");
        outcome = order_choice(
            ui,
            content,
            world,
            [(0, "Nothing"), (200, "2%"), (300, "3%"), (500, "5%")]
                .into_iter()
                .map(|(v, l)| (run(f.risk, f.source, v), l, "coins", v == f.payout))
                .collect(),
        )
        .or(outcome);
        theme::section(ui, "Pay in or take out");
        choose_size(
            ui,
            world,
            content,
            me,
            "Amount",
            &mut self.fund_move,
            &[50, 100, 200, 500],
        );
        let amount = slice(world, content, me, self.fund_move);
        outcome = order_button(
            ui,
            content,
            world,
            finance(FinanceOrder::PayIntoFund { amount }),
            "Pay in",
            "vault",
        )
        .or(outcome);
        let take = finance(FinanceOrder::TakeFromFund { amount });
        outcome = if f.purpose == FundPurpose::FutureGenerations {
            confirm_order_button(
                ui,
                content,
                world,
                take,
                "Raid the fund",
                "coins",
                "You spend money that was saved for future generations.",
            )
        } else {
            order_button(ui, content, world, take, "Take out", "coins")
        }
        .or(outcome);
        if f.purpose == FundPurpose::Stakes {
            outcome = self.stakes(ui, content, world, f).or(outcome);
        }
        outcome
    }
    fn found(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let me = &world.player;
        theme::section(ui, "Found a wealth fund");
        note(
            ui,
            "Savings that the state owns but does not hold as cash. Their value can rise or fall.",
        );
        for purpose in FundPurpose::ALL {
            let chosen = self.purpose == *purpose;
            let (rect, response) = row(ui, 26.0, purpose.label(), chosen);
            line(
                ui.painter(),
                rect.left_center() + Vec2::new(10.0, 0.0),
                Align2::LEFT_CENTER,
                purpose.label(),
                bold(14.0),
                if chosen { BRASS_BRIGHT } else { PARCHMENT },
                rect.width() - 20.0,
            );
            if response.on_hover_text(purpose.text()).clicked() {
                self.purpose = *purpose;
            }
        }
        note(ui, self.purpose.text());
        choose(
            ui,
            "Risk",
            &mut self.risk,
            &labels(FundRisk::ALL, |r| r.label()),
        );
        let (gain, swing) = World::fund_prospects(self.purpose, self.risk);
        note(
            ui,
            format!(
                "About {} a year on average. A bad year can cost {} or more.",
                rate_text(gain),
                rate_text(swing)
            ),
        );
        choose(
            ui,
            "Regular savings",
            &mut self.source,
            &[
                (FundSource::Reserves, "None".to_owned()),
                (FundSource::Surplus, "Spare cash".to_owned()),
                (FundSource::Exports, "Energy exports".to_owned()),
            ],
        );
        choose_size(
            ui,
            world,
            content,
            me,
            "First payment",
            &mut self.fund_move,
            &[50, 100, 200, 500],
        );
        prime_order_button(
            ui,
            content,
            world,
            finance(FinanceOrder::FoundFund {
                purpose: self.purpose,
                risk: self.risk,
                source: self.source,
                amount: slice(world, content, me, self.fund_move),
            }),
            "Found the fund",
            "vault",
        )
    }
    fn stakes(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        f: &WealthFund,
    ) -> Option<Outcome> {
        let mut outcome = None;
        theme::section(ui, "Stakes abroad");
        if f.stakes.is_empty() {
            note(
                ui,
                "The fund owns nothing in other countries' industry yet.",
            );
        }
        for (host, value) in &f.stakes {
            fact(ui, &name_of(content, &host.0), &money(*value), PARCHMENT);
            outcome = order_button(
                ui,
                content,
                world,
                finance(FinanceOrder::SellStake {
                    target: host.clone(),
                }),
                "Sell",
                "coins",
            )
            .or(outcome);
        }
        pick_country(ui, content, world, "stake-host", &mut self.host);
        if let Some(target) = self.host.clone() {
            choose_size(
                ui,
                world,
                content,
                &target,
                "Share of their economy",
                &mut self.stake,
                &[25, 50, 100, 200],
            );
            let amount = slice(world, content, &target, self.stake);
            outcome = order_button(
                ui,
                content,
                world,
                finance(FinanceOrder::BuyStake { target, amount }),
                "Buy in",
                "factory",
            )
            .or(outcome);
        }
        outcome
    }

    // ---- Lending -------------------------------------------------------------

    pub(super) fn lending(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let f = world.finance_state()?;
        let mut outcome = None;
        if !f.requests.is_empty() {
            theme::section(ui, "Requests");
        }
        for r in &f.requests {
            theme::card(ui, |ui| {
                outcome = request_terms(ui, content, world, r).or(outcome.take());
            });
        }
        theme::section(ui, "Money lent to others");
        let lent = world.lent_out(me);
        if lent.is_empty() {
            note(ui, "No government owes you anything.");
        }
        for (debtor, owed) in &lent {
            theme::card(ui, |ui| {
                fact(ui, &name_of(content, &debtor.0), &money(*owed), PARCHMENT);
                if world.in_default(debtor) {
                    note(ui, "In default. You are not being paid.");
                }
                outcome = confirm_order_button(
                    ui,
                    content,
                    world,
                    finance(FinanceOrder::ForgiveLoans {
                        target: debtor.clone(),
                    }),
                    "Forgive the debt",
                    "handshake",
                    "The loan is lost, and so is your influence over the borrower.",
                )
                .or(outcome.take());
            });
        }
        theme::section(ui, "Offer a loan");
        pick_country(ui, content, world, "loan-debtor", &mut self.debtor);
        if let Some(target) = self.debtor.clone() {
            choose_size(
                ui,
                world,
                content,
                &target,
                "Share of their economy",
                &mut self.loan,
                &[50, 100, 200, 500],
            );
            choose(
                ui,
                "Rate above the world rate",
                &mut self.margin,
                &[0, 100, 200, 400].map(|v| (v, format!("+{}", rate_text(v)))),
            );
            let amount = slice(world, content, &target, self.loan);
            outcome = prime_order_button(
                ui,
                content,
                world,
                finance(FinanceOrder::Lend {
                    target,
                    amount,
                    extra: self.margin,
                }),
                "Offer the loan",
                "vault",
            )
            .or(outcome);
        }
        theme::section(ui, "How others stand");
        let mut list: Vec<_> = f.nations.iter().collect();
        list.sort_by_key(|(c, p)| (std::cmp::Reverse(p.rating), (*c).clone()));
        for (c, p) in list {
            let label = name_of(content, &c.0);
            let (rect, response) = row(ui, 24.0, &label, c == me);
            let painter = ui.painter();
            theme::paint_flag(
                ui.ctx(),
                painter,
                Rect::from_center_size(
                    rect.left_center() + Vec2::new(18.0, 0.0),
                    Vec2::new(20.0, 15.0),
                ),
                &c.0,
            );
            line(
                painter,
                rect.left_center() + Vec2::new(34.0, 0.0),
                Align2::LEFT_CENTER,
                &label,
                body(14.0),
                PARCHMENT,
                rect.width() - 150.0,
            );
            line(
                painter,
                rect.right_center() - Vec2::new(62.0, 0.0),
                Align2::RIGHT_CENTER,
                credit_letters(p.rating),
                bold(13.5),
                grade_color(p.rating),
                50.0,
            );
            line(
                painter,
                rect.right_center() - Vec2::new(8.0, 0.0),
                Align2::RIGHT_CENTER,
                &rate_text(world.borrowing_rate(content, c, BondTerm::Medium, false)),
                bold(13.0),
                PARCHMENT,
                50.0,
            );
            let clicked = response
                .on_hover_ui(|ui| score_hover(ui, content, world, c))
                .clicked();
            if clicked && c != me {
                outcome = Some(Outcome::OpenDiplomacy(c.clone()));
            }
        }
        outcome
    }
}
