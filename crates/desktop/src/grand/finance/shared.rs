//! Leaving a shared currency, founding one with others, and answering their invitations.
use super::money::money_order;
use super::pages::pick_country;
use super::*;

/// Both ways out of a shared currency.
pub(super) fn exits(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    me: &CountryId,
    m: &CurrencyRecord,
) -> Option<Outcome> {
    let strain = world.shared_money_strain(content, me);
    fact(
        ui,
        "Strain of one rate for all",
        &format!("{strain} of 100"),
        theme::grade(-strain, -60, -25),
    )
    .on_hover_text("How badly one rate for all suits your country today.");
    let parts = world.shared_money_strain_parts(content, me);
    reasons(ui, &parts, |v| format!("+{v}"), true);
    if let Some(day) = m.leaving {
        note(
            ui,
            format!("Your own money returns on {}.", theme::long_date(day)),
        );
        return order_button(
            ui,
            content,
            world,
            money_order(MoneyOrder::StayInUnion),
            "Stay in after all",
            "handshake",
        );
    }
    let prepared = confirm_order_button(
        ui,
        content,
        world,
        money_order(MoneyOrder::PrepareExit),
        "Prepare to leave",
        "scroll",
        "Money leaves the country while you prepare.",
    );
    confirm_order_button(
        ui,
        content,
        world,
        money_order(MoneyOrder::LeaveUnion),
        "Leave overnight",
        "warning",
        "Savers will run and partners will not forgive it soon.",
    )
    .or(prepared)
}
/// Governments in the same part of the world, neighbours first, then by trade.
fn near(content: &Content, world: &World, me: &CountryId) -> Vec<CountryId> {
    let (Some(rules), Some(f)) = (&content.strategy, world.finance_state()) else {
        return vec![];
    };
    let mut all: Vec<_> = f
        .nations
        .keys()
        .filter(|c| *c != me && (rules.adjacent(me, c) || rules.neighbourhood(me, c)))
        .map(|c| {
            let trade = world.trade_value(content, me, c);
            (!rules.adjacent(me, c), -trade, c.clone())
        })
        .collect();
    all.sort();
    all.into_iter().map(|(_, _, c)| c).collect()
}
fn terms_text(content: &Content, t: &SharedMoneyTerms) -> String {
    let debt = match t.debt_limit {
        0 => "no rule on debt".to_owned(),
        v => format!("debt up to {v}% of GDP"),
    };
    format!(
        "Bank in {}, aim {}, votes {}, {debt}, entry at the {}.",
        name_of(content, &t.seat.0),
        rate_text(t.aim),
        t.votes.label().to_lowercase(),
        match t.entry {
            MoneyEntry::Market => "market rate",
            MoneyEntry::Low => "market rate less 5%",
        }
    )
}
fn answer_words(answer: &MoneyAnswer) -> (String, Color32) {
    match answer {
        MoneyAnswer::Waiting => ("has not answered".into(), MUTED),
        MoneyAnswer::Agreed => ("agrees".into(), GOOD),
        MoneyAnswer::Wants(w) => (w.text(), BRASS_BRIGHT),
        MoneyAnswer::Refused => ("refuses".into(), BAD),
    }
}
fn why(a: &Acceptance) -> String {
    let mut lines: Vec<_> = a.reasons.iter().filter(|(_, v)| *v != 0).collect();
    lines.sort_by_key(|(_, v)| -v.abs());
    let lines: Vec<_> = lines
        .iter()
        .map(|(label, v)| format!("{v:+}  {label}"))
        .collect();
    lines.join("\n")
}

impl Finance {
    pub(super) fn shared_money(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        for t in world.money_talks_of(me).filter(|t| t.host != *me) {
            outcome = invitation(ui, content, world, t).or(outcome);
        }
        let mine = world.money_talks_of(me).find(|t| t.host == *me);
        if let Some(t) = mine {
            outcome = self.my_talks(ui, content, world, t).or(outcome);
            if t.starts.is_some() || t.terms.into.is_some() {
                return outcome;
            }
        }
        theme::section(
            ui,
            if mine.is_some() {
                "Change the terms"
            } else {
                "Found a shared currency"
            },
        );
        // Changes start from what is on the table.
        if self.plan.is_none() {
            self.plan = mine.map(|t| t.terms.clone());
        }
        self.draft(ui, content, world).or(outcome)
    }
    fn my_talks(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        t: &SharedMoneyTalks,
    ) -> Option<Outcome> {
        theme::section(ui, &format!("Talks on the {}", t.terms.name));
        note(ui, terms_text(content, &t.terms));
        let mut asked = None;
        for (c, answer) in &t.answers {
            let (words, color) = answer_words(answer);
            let a = world.shared_money_welcome(content, &t.host, &t.terms, c);
            fact(ui, &name_of(content, &c.0), &words, color).on_hover_text(why(&a));
            if let MoneyAnswer::Wants(w) = answer {
                asked.get_or_insert((c, *w));
            }
        }
        let mut outcome = None;
        if let Some(day) = t.starts {
            note(
                ui,
                format!("Signed. The money starts on {}.", theme::long_date(day)),
            );
        } else {
            if let Some((c, wish)) = asked {
                let mut terms = t.terms.clone();
                wish.apply(&mut terms, c);
                let label = format!("Accept the change of {}", name_of(content, &c.0));
                let order = money_order(MoneyOrder::ProposeUnion {
                    terms: terms.clone(),
                });
                let sent = order_button(ui, content, world, order, &label, "scroll");
                if sent.is_some() {
                    self.plan = Some(terms);
                }
                outcome = sent.or(outcome);
            }
            outcome = confirm_order_button(
                ui,
                content,
                world,
                money_order(MoneyOrder::SignUnion),
                "Sign with those who agree",
                "handshake",
                "Nobody can set a rate of their own afterwards.",
            )
            .or(outcome);
        }
        order_button(
            ui,
            content,
            world,
            money_order(MoneyOrder::LeaveTalks),
            "End the talks",
            "warning",
        )
        .or(outcome)
    }
    fn draft(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let me = &world.player;
        let plan = self.plan.get_or_insert_with(|| SharedMoneyTerms {
            name: "Crown".into(),
            partners: vec![],
            seat: me.clone(),
            aim: 200,
            votes: MoneyVotes::BySize,
            debt_limit: 60,
            entry: MoneyEntry::Market,
            into: None,
        });
        caption(ui, "Name of the money");
        ui.add(
            egui::TextEdit::singleline(&mut plan.name)
                .char_limit(30)
                .desired_width(ui.available_width() - 12.0),
        );
        caption(ui, "Countries to invite");
        pick_country(ui, content, world, "money-partner", &mut self.invite);
        let close = near(content, world, me);
        let offered: Vec<_> = close
            .iter()
            .filter(|c| !plan.partners.contains(c))
            .take(8)
            .collect();
        if !offered.is_empty() {
            caption(ui, "Near you");
            ui.horizontal_wrapped(|ui| {
                for c in offered {
                    if material::text_button(ui, true, &name_of(content, &c.0), 12.5).clicked() {
                        self.invite = Some(c.clone());
                    }
                }
            });
        }
        if let Some(c) = self.invite.take()
            && !plan.partners.contains(&c)
        {
            plan.partners.push(c);
        }
        let mut dropped = None;
        for c in &plan.partners {
            let a = world.shared_money_welcome(content, me, plan, c);
            let (words, color) = match a.score() {
                0.. => ("would agree", GOOD),
                -15..0 => ("hesitates", BRASS_BRIGHT),
                _ => ("would refuse", BAD),
            };
            ui.horizontal(|ui| {
                if material::text_button(ui, true, "Remove", 12.0).clicked() {
                    dropped = Some(c.clone());
                }
                fact(ui, &name_of(content, &c.0), words, color).on_hover_text(why(&a));
            });
        }
        if let Some(c) = dropped {
            plan.partners.retain(|p| *p != c);
        }
        if plan.partners.is_empty() {
            note(
                ui,
                "Neighbours that trade much and earn alike are the likeliest partners.",
            );
        } else {
            let a = world.shared_money_welcome(content, me, plan, me);
            fact(
                ui,
                "What it means for you",
                &format!("{:+}", a.score()),
                if a.accepted() { GOOD } else { BAD },
            )
            .on_hover_text(why(&a));
        }
        caption(ui, "Seat of the common bank");
        if plan.seat != *me && !plan.partners.contains(&plan.seat) {
            plan.seat = me.clone();
        }
        egui::ComboBox::from_id_salt("money-seat")
            .width((ui.available_width() - 12.0).max(60.0))
            .selected_text(name_of(content, &plan.seat.0))
            .show_ui(ui, |ui| {
                for c in std::iter::once(me).chain(&plan.partners) {
                    ui.selectable_value(&mut plan.seat, c.clone(), name_of(content, &c.0));
                }
            });
        choose(
            ui,
            "Yearly rise of prices the bank aims for",
            &mut plan.aim,
            &[100, 200, 300, 400].map(|v| (v, rate_text(v))),
        );
        let labels = |all: &[MoneyVotes]| -> Vec<_> {
            all.iter().map(|v| (*v, v.label().to_owned())).collect()
        };
        choose(
            ui,
            "Votes in the bank",
            &mut plan.votes,
            &labels(MoneyVotes::ALL),
        );
        choose(
            ui,
            "Most debt a member may owe, of GDP",
            &mut plan.debt_limit,
            &[0, 60, 80, 100].map(|v| match v {
                0 => (0, "No rule".to_owned()),
                v => (v, format!("{v}%")),
            }),
        );
        let entries: Vec<_> = MoneyEntry::ALL
            .iter()
            .map(|v| (*v, v.label().to_owned()))
            .collect();
        choose(ui, "Rate at entry", &mut plan.entry, &entries);
        let mut outcome = order_button(
            ui,
            content,
            world,
            money_order(MoneyOrder::ProposeUnion {
                terms: plan.clone(),
            }),
            "Propose these terms",
            "scroll",
        );
        let others = world
            .finance_state()
            .map_or(&[][..], |f| &f.currency_unions);
        // Asked for only where some member is close by.
        for u in others.iter().filter(|u| {
            u.code != EURO && !u.members.contains(me) && u.members.iter().any(|m| close.contains(m))
        }) {
            let terms = SharedMoneyTerms {
                into: Some(u.code.clone()),
                ..plan.clone()
            };
            outcome = order_button(
                ui,
                content,
                world,
                money_order(MoneyOrder::ProposeUnion { terms }),
                &format!("Ask to join the {}", u.name),
                "handshake",
            )
            .or(outcome);
        }
        outcome
    }
}
/// Another government asks; the player answers.
fn invitation(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    t: &SharedMoneyTalks,
) -> Option<Outcome> {
    let me = &world.player;
    let host = name_of(content, &t.host.0);
    theme::section(ui, &format!("{host}: {}", t.terms.name));
    if t.terms.into.is_some() {
        note(ui, format!("{host} asks to share your currency."));
    } else {
        note(ui, terms_text(content, &t.terms));
        for (c, answer) in t.answers.iter().filter(|(c, _)| *c != me) {
            let (words, color) = answer_words(answer);
            fact(ui, &name_of(content, &c.0), &words, color);
        }
    }
    let a = world.shared_money_welcome(content, &t.host, &t.terms, me);
    fact(
        ui,
        "What it means for you",
        &format!("{:+}", a.score()),
        if a.accepted() { GOOD } else { BAD },
    )
    .on_hover_text(why(&a));
    if let Some(day) = t.starts {
        note(
            ui,
            format!("Signed. The money starts on {}.", theme::long_date(day)),
        );
    }
    let agreed = t.answers.get(me) == Some(&MoneyAnswer::Agreed);
    let order = |yes| {
        money_order(MoneyOrder::AnswerUnion {
            host: t.host.clone(),
            yes,
        })
    };
    let mut outcome = None;
    if !agreed && t.starts.is_none() {
        outcome = order_button(ui, content, world, order(true), "Agree", "handshake");
    }
    if t.answers.get(me) != Some(&MoneyAnswer::Refused) {
        let label = if agreed { "Drop out" } else { "Refuse" };
        outcome = order_button(ui, content, world, order(false), label, "warning").or(outcome);
    }
    outcome
}
