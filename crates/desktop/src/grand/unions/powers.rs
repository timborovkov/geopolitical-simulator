//! The treaty desk between powers, ratification, and the federation at work.
use super::*;

fn flag(ui: &mut Ui, code: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(32.0, 24.0), Sense::hover());
    paint_flag(ui.ctx(), ui.painter(), rect, code);
}
fn flags(ui: &mut Ui, codes: impl Iterator<Item = String>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for code in codes {
            flag(ui, &code);
        }
    });
}
pub(super) fn desk(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    b: &mut Board,
) -> Option<Outcome> {
    let me = &world.player;
    if let Some(p) = world.union_projects_of(me).next() {
        return progress(ui, content, world, p);
    }
    let home = world.federation_of(me);
    note(
        ui,
        "Ask an ally to join you in a union. Governments must agree, then both countries ratify, then power moves step by step.",
    );
    theme::section(ui, "Partners");
    let state = state(world)?;
    let mut others: Vec<&CountryId> = state
        .nations
        .keys()
        .filter(|c| {
            *c != me
                && state.has_pact(me, c, Pact::Alliance)
                && home.is_none_or(|f| !f.members.contains_key(*c))
        })
        .collect();
    others.extend(b.partners.iter().filter(|p| {
        *p != me
            && state.nations.contains_key(*p)
            && !state.has_pact(me, p, Pact::Alliance)
            && home.is_none_or(|f| !f.members.contains_key(*p))
    }));
    others.sort_by_key(|c| (std::cmp::Reverse(state.opinion(me, c)), (*c).clone()));
    if others.is_empty() {
        empty(
            ui,
            "handshake",
            "No ally is free to join you. A union begins with an alliance.",
        );
        return None;
    }
    let mut partners = b.partners.clone();
    partners.retain(|p| others.contains(&p));
    for other in &others {
        let chosen = partners.contains(other);
        let name = name_of(content, &other.0);
        let (rect, response) = row(ui, 32.0, &name, chosen);
        let p = ui.painter();
        let y = rect.center().y;
        glyph(
            p,
            Pos2::new(rect.left() + 14.0, y),
            if chosen { "check_circle" } else { "plus" },
            17.0,
            if chosen { GOOD } else { MUTED },
        );
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + 42.0, y), Vec2::new(28.0, 21.0)),
            &other.0,
        );
        line(
            p,
            Pos2::new(rect.left() + 64.0, y),
            Align2::LEFT_CENTER,
            &name,
            bold(14.5),
            PARCHMENT,
            rect.width() - 260.0,
        );
        p.text(
            Pos2::new(rect.right() - 10.0, y),
            Align2::RIGHT_CENTER,
            format!(
                "Opinion {} · trust {} · {} years allied",
                theme::signed(i64::from(state.opinion(me, other))),
                world.trust(other, me),
                world.allied_years(me, other)
            ),
            body(12.5),
            MUTED,
        );
        if response.clicked() {
            if chosen {
                partners.retain(|p| p != *other);
            } else {
                if home.is_some() {
                    partners.clear();
                }
                partners.push((*other).clone());
            }
        }
    }
    b.partners = partners;
    if b.partners.is_empty() {
        note(ui, "Choose at least one partner.");
        return None;
    }
    let mut ids = vec![me.clone()];
    ids.extend(b.partners.iter().cloned());
    let terms = match home {
        Some(f) => {
            note(ui, format!("They would join the {} on its terms.", f.title));
            f.as_terms()
        }
        None => {
            let mut terms = b
                .terms
                .take()
                .unwrap_or_else(|| UnionTerms::draft(UnionForm::Political, me, "New Union"));
            if !ids.contains(&terms.seat) {
                terms.seat = me.clone();
            }
            build(ui, content, world, &ids, &mut terms);
            b.terms = Some(terms.clone());
            // An unfinished name should not hide the numbers below.
            let title = terms.title.clone();
            let mut tidy = terms.tidy();
            tidy.title = title.trim().to_owned();
            tidy
        }
    };
    theme::section(ui, "What it needs");
    conditions(ui, &world.union_conditions(content, &ids, &terms));
    theme::section(ui, "What people think");
    for id in &ids {
        let (now, why) = world.union_support(content, id, &ids, &terms);
        level(ui, &name_of(content, &id.0), now, None, &why, false);
    }
    theme::section(ui, "What their governments say");
    for id in &b.partners {
        let answer = world.union_answer(content, id, &ids, me, &terms);
        let score = answer.score();
        bar(
            ui,
            (score + 100).clamp(0, 200) as f32 / 200.0,
            if answer.accepted() { GOOD } else { BAD },
            &format!(
                "{}: {} ({})",
                name_of(content, &id.0),
                if answer.accepted() {
                    "would sign"
                } else {
                    "would refuse"
                },
                theme::signed(i64::from(score))
            ),
        )
        .on_hover_ui(|ui| acceptance_ui(ui, &answer));
    }
    ui.add_space(5.0);
    prime_order_button(
        ui,
        content,
        world,
        act(UnionOrder::ProposeUnion {
            partners: b.partners.clone(),
            terms,
        }),
        "Propose the treaty",
        "scroll",
    )
}
/// A share of output, set in steps of a tenth of a percent.
fn budget_slider(ui: &mut Ui, label: &str, value: &mut i32) {
    ui.label(
        RichText::new(format!(
            "{label}: {:.1}% of output",
            f64::from(*value) / 100.0
        ))
        .color(PARCHMENT),
    );
    ui.spacing_mut().slider_width = (ui.available_width() - 16.0).clamp(120.0, 260.0);
    ui.add(
        egui::Slider::new(value, 20..=MAX_FEDERAL_BUDGET)
            .step_by(10.0)
            .show_value(false),
    );
}
fn build(ui: &mut Ui, content: &Content, world: &World, ids: &[CountryId], terms: &mut UnionTerms) {
    theme::section(ui, "Terms");
    let label = |ui: &mut Ui, text: &str| {
        ui.label(RichText::new(text).font(body(13.0)).color(MUTED));
    };
    label(ui, "Name");
    ui.add(
        egui::TextEdit::singleline(&mut terms.title)
            .char_limit(40)
            .desired_width(ui.available_width().min(320.0)),
    );
    label(ui, "Form");
    let before = terms.form;
    let options: Vec<_> = UnionForm::ALL
        .iter()
        .map(|f| (*f, f.label(), f.about()))
        .collect();
    choices(ui, &mut terms.form, &options);
    if before != terms.form {
        let fresh = UnionTerms::draft(terms.form, &terms.seat, "");
        terms.powers = fresh.powers;
        terms.budget = fresh.budget;
        terms.exit_right = fresh.exit_right;
    }
    note(ui, terms.form.about());
    label(ui, "Seat");
    let names: Vec<String> = ids.iter().map(|i| name_of(content, &i.0)).collect();
    let mut seat = ids.iter().position(|i| *i == terms.seat).unwrap_or(0);
    let options: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (i, n.as_str(), "Its government leads first."))
        .collect();
    choices(ui, &mut seat, &options);
    terms.seat = ids[seat].clone();
    label(ui, "Who leads");
    let options: Vec<_> = FederalRule::ALL
        .iter()
        .map(|r| (*r, r.label(), r.about()))
        .collect();
    choices(ui, &mut terms.rule, &options);
    label(ui, "Votes in the council");
    let options: Vec<_> = PowerShare::ALL
        .iter()
        .map(|r| (*r, r.label(), "How the votes of the members are counted."))
        .collect();
    choices(ui, &mut terms.share, &options);
    label(ui, "Common powers");
    let needed = terms.form.powers();
    for p in FederalPower::ALL {
        let forced = needed.contains(p);
        let possible = *p != FederalPower::Currency
            || world
                .union_conditions(content, ids, &{
                    let mut t = terms.clone();
                    t.powers = vec![FederalPower::Currency];
                    t
                })
                .iter()
                .all(|c| c.label != "One money for all" || c.met());
        let mut on = forced || terms.has(*p);
        let response = ui
            .add_enabled(
                !forced && (possible || on),
                egui::Checkbox::new(&mut on, p.label()),
            )
            .on_hover_text(p.about())
            .on_disabled_hover_text(if forced {
                format!(
                    "{} A {} cannot do without it.",
                    p.about(),
                    terms.form.label().to_lowercase()
                )
            } else {
                "Only one shared currency can exist, and it must already be used by a member."
                    .into()
            });
        if response.changed() {
            if on {
                terms.powers.push(*p);
                terms.powers.sort();
            } else {
                terms.powers.retain(|x| x != p);
            }
        }
    }
    if terms.has(FederalPower::Budget) || needed.contains(&FederalPower::Budget) {
        terms.budget = terms.budget.clamp(20, MAX_FEDERAL_BUDGET);
        budget_slider(ui, "Paid in by every member", &mut terms.budget);
    }
    ui.checkbox(&mut terms.shared_debt, "Stand behind each other's debts");
    ui.checkbox(&mut terms.exit_right, "A member may leave again")
        .on_hover_text("Without it, leaving needs consent. Refusal can end in war.");
}
fn progress(ui: &mut Ui, content: &Content, world: &World, p: &UnionProject) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    ui.label(
        RichText::new(&p.terms.title)
            .font(display(20.0))
            .color(BRASS_BRIGHT),
    );
    flags(ui, p.members.keys().map(|c| c.0.clone()));
    ui.add_space(3.0);
    let stages = [ProjectStage::Talks, ProjectStage::Ratifying];
    let left = days_left(world, p.ends);
    let total = match p.stage {
        ProjectStage::Invited => 60,
        ProjectStage::Talks => p.terms.form.needs().talks,
        ProjectStage::Ratifying => RATIFICATION_DAYS,
    };
    let step = stages.iter().position(|s| *s == p.stage).unwrap_or(0) + 1;
    bar(
        ui,
        1.0 - left as f32 / total as f32,
        INFO,
        &format!(
            "Stage {step} of 2: {}, {} left",
            p.stage.label().to_lowercase(),
            span(left)
        ),
    );
    ui.horizontal_wrapped(|ui| {
        chip(ui, "scroll", p.terms.form.label(), BRASS).on_hover_text(p.terms.form.about());
        chip(ui, "bank", p.terms.rule.label(), BRASS).on_hover_text(p.terms.rule.about());
        for x in &p.terms.powers {
            chip(ui, "check", x.label(), INFO).on_hover_text(x.about());
        }
    });
    theme::section(ui, "Ratification");
    for (id, m) in &p.members {
        let chance = world.ratification_chance(p, id);
        ui.horizontal_wrapped(|ui| {
            flag(ui, &id.0);
            ui.label(
                RichText::new(name_of(content, &id.0))
                    .font(bold(15.0))
                    .color(PARCHMENT),
            );
            ui.label(RichText::new(m.route.label()).color(MUTED));
            ui.label(
                RichText::new(format!("{chance}% chance"))
                    .font(bold(14.0))
                    .color(if chance >= 60 { GOOD } else { WARN }),
            );
        });
        let ids = p.ids();
        let (target, mut why) = world.union_support(content, id, &ids, &p.terms);
        if m.campaign > 0 {
            why.push(("Campaigns".into(), m.campaign));
        }
        level(
            ui,
            "Support",
            m.support,
            Some((target + m.campaign).min(100)),
            &why,
            false,
        );
        for c in world.treaty_counts(id, m.support, m.route, p.terms.form.majority(), 0) {
            let unit = if c.of == 100 { "%" } else { "" };
            bar(
                ui,
                c.yes as f32 / c.of.max(1) as f32,
                if c.passes() { GOOD } else { BAD },
                &format!(
                    "{}: {}{unit} of {} expected, {} needed",
                    c.body, c.yes, c.of, c.need
                ),
            );
        }
        ui.add_space(5.0);
    }
    theme::section(ui, "At home");
    let columns = action_columns(ui);
    let mut orders: Vec<(StrategyAction, String, &str)> = vec![(
        act(UnionOrder::CampaignForUnion { project: p.id }),
        "Campaign for it".into(),
        "megaphone",
    )];
    for route in world.treaty_routes(content, me) {
        if p.members[me].route != route {
            orders.push((
                act(UnionOrder::ChooseRoute {
                    project: p.id,
                    route,
                }),
                format!("Decide by: {}", route.label().to_lowercase()),
                "scales",
            ));
        }
    }
    grid(ui, &orders, columns, |ui, (action, label, icon)| {
        outcome = order_button(ui, content, world, action.clone(), label, icon).or(outcome.take());
    });
    confirm_order_button(
        ui,
        content,
        world,
        act(UnionOrder::AbandonUnion { project: p.id }),
        "Abandon the plan",
        "x_circle",
        "Your partners will remember it.",
    )
    .or(outcome)
}
pub(super) fn unions(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    b: &mut Board,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let own = world.federation_of(me);
    if let Some(f) = own {
        outcome = federation(ui, content, world, f, b);
    }
    for f in world
        .federations()
        .iter()
        .filter(|f| own.is_none_or(|o| o.id != f.id))
    {
        outcome = federation(ui, content, world, f, b).or(outcome);
    }
    outcome
}
fn federation(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    f: &Federation,
    b: &mut Board,
) -> Option<Outcome> {
    let me = &world.player;
    let member = f.members.contains_key(me);
    let mut outcome = None;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(56.0, 42.0), Sense::hover());
        paint_flag(ui.ctx(), ui.painter(), rect, &f.seat.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(&f.title)
                    .font(display(20.0))
                    .color(BRASS_BRIGHT),
            );
            ui.label(
                RichText::new(format!(
                    "{} since {} · seat in {}",
                    if f.merged {
                        "One country"
                    } else {
                        f.form.label()
                    },
                    short_date(f.founded),
                    name_of(content, &f.seat.0)
                ))
                .color(MUTED),
            );
        });
    });
    ui.add_space(3.0);
    let (target, why) = world.cohesion_target(content, f);
    level(ui, "Cohesion", f.cohesion, Some(target), &why, false);
    if let Some(d) = f.merges {
        note(
            ui,
            format!(
                "One army and one treasury in {}.",
                span(days_left(world, d))
            ),
        );
    }
    theme::section(ui, "Government");
    ui.horizontal_wrapped(|ui| {
        flag(ui, &f.leader.0);
        ui.label(
            RichText::new(&f.leader_name)
                .font(bold(15.0))
                .color(PARCHMENT),
        );
        ui.label(
            RichText::new(format!(
                "of {}, since {}",
                name_of(content, &f.leader.0),
                short_date(f.leader_since)
            ))
            .color(MUTED),
        );
        chip(ui, "bank", f.rule.label(), BRASS).on_hover_text(f.rule.about());
    });
    if &f.leader == me && f.speaks_as_one(world.day) {
        note(
            ui,
            "You decide over war, treaties and council votes for all members.",
        );
    } else if member && f.speaks_as_one(world.day) {
        note(
            ui,
            format!(
                "{} decides over war and treaties. Your country keeps its own laws, budget and economy.",
                name_of(content, &f.leader.0)
            ),
        );
    }
    if let Some(d) = f.term_until {
        note(
            ui,
            format!(
                "Next election in {}. Standing today:",
                span(days_left(world, d))
            ),
        );
        let race = world.federal_race(content, f);
        for (id, share) in &race {
            bar(
                ui,
                *share as f32 / 100.0,
                nation_color(content, id),
                &format!("{}: {share}%", name_of(content, &id.0)),
            );
        }
        if member {
            outcome = order_button(
                ui,
                content,
                world,
                act(UnionOrder::RunForLeadership),
                "Campaign for the leadership",
                "megaphone",
            )
            .or(outcome);
        }
    }
    theme::section(ui, "Members");
    let weights = world.federal_weights(content, f);
    for (id, m) in &f.members {
        let name = name_of(content, &id.0);
        let (rect, response) = row(ui, 40.0, &name, id == me);
        let p = ui.painter();
        let y = rect.center().y;
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + 26.0, y), Vec2::new(32.0, 24.0)),
            &id.0,
        );
        line(
            p,
            Pos2::new(rect.left() + 52.0, rect.top() + 5.0),
            Align2::LEFT_TOP,
            &name,
            bold(14.5),
            PARCHMENT,
            rect.width() - 230.0,
        );
        let status = match m.leaves {
            Some(d) => format!("Leaves in {}", span(days_left(world, d))),
            None => format!(
                "{}% of the votes{}",
                (weights.get(&id.0).copied().unwrap_or(0) + 5) / 10,
                match world.federal_balance(content, f, id) {
                    0 => String::new(),
                    v if v > 0 => format!(", receives {:.1}% of output", f64::from(v) / 100.0),
                    v => format!(", pays {:.1}% of output", f64::from(-v) / 100.0),
                }
            ),
        };
        line(
            p,
            Pos2::new(rect.left() + 52.0, rect.bottom() - 5.0),
            Align2::LEFT_BOTTOM,
            &status,
            body(12.5),
            if m.leaves.is_some() { BAD } else { MUTED },
            rect.width() - 200.0,
        );
        for (dy, label, value, good) in [
            (-9.0, "Support", m.support, m.support >= 50),
            (9.0, "Discontent", m.discontent, m.discontent < 45),
        ] {
            p.text(
                Pos2::new(rect.right() - 42.0, y + dy),
                Align2::RIGHT_CENTER,
                label,
                body(12.0),
                MUTED,
            );
            p.text(
                Pos2::new(rect.right() - 10.0, y + dy),
                Align2::RIGHT_CENTER,
                value.to_string(),
                bold(13.0),
                if good {
                    GOOD
                } else if value >= LEAVES_AT {
                    BAD
                } else {
                    WARN
                },
            );
        }
        let response = response.on_hover_ui(|ui| {
            let (total, why) = world.discontent_target(content, f, id);
            let lines: Vec<_> = why
                .iter()
                .map(|(l, v)| {
                    (
                        l.clone(),
                        theme::signed(i64::from(*v)),
                        sign_color(-i64::from(*v)),
                    )
                })
                .collect();
            breakdown(
                ui,
                "Discontent is heading for",
                (total.to_string(), if total >= 45 { BAD } else { GOOD }),
                &lines,
            );
            note(
                ui,
                format!("At {LEAVES_AT} a government begins to think about leaving."),
            );
        });
        if response.clicked() && id != me {
            outcome = Some(Outcome::OpenDiplomacy(id.clone()));
        }
    }
    if !f.small.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for (code, m) in &f.small {
                chip(
                    ui,
                    "flag_banner",
                    &format!("{} {}%", name_of(content, code), m.support),
                    BRASS,
                )
                .on_hover_text(
                    "A smaller member state, and how many of its people support the union.",
                );
            }
        });
    }
    theme::section(ui, "Common powers");
    for p in FederalPower::ALL {
        let (icon, color, text) = match f.powers.get(p) {
            Some(d) if *d <= world.day => ("check_circle", GOOD, "in force".to_owned()),
            Some(d) => ("clock", INFO, format!("in {}", span(days_left(world, *d)))),
            None => ("minus", MUTED, "with the members".to_owned()),
        };
        ui.horizontal(|ui| {
            ui.label(icon_text(icon, 16.0, color));
            ui.label(RichText::new(p.label()).font(bold(14.0)).color(PARCHMENT));
            ui.label(RichText::new(text).color(color));
        })
        .response
        .on_hover_text(p.about());
    }
    if f.powers.contains_key(&FederalPower::Budget) {
        note(
            ui,
            format!(
                "Every member pays in {:.1}% of its output. A fifth pays for common offices. The rest goes back by population.",
                f64::from(f.budget) / 100.0
            ),
        );
    }
    if let Some(v) = &f.vote {
        theme::section(ui, "Before the council");
        let (yes, no) = world.federal_count(content, f, v);
        bar(
            ui,
            yes as f32 / (yes + no).max(1) as f32,
            if yes * 100 > v.motion.need() * (yes + no) {
                GOOD
            } else {
                BAD
            },
            &format!(
                "{}: {}% in favour, more than {}% needed, {} left",
                v.motion.title(content),
                yes * 100 / (yes + no).max(1),
                v.motion.need(),
                span(days_left(world, v.ends))
            ),
        );
    }
    if member {
        outcome = motions(ui, content, world, f, b).or(outcome);
    }
    outcome
}
fn motions(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    f: &Federation,
    b: &mut Board,
) -> Option<Outcome> {
    let mut outcome = None;
    theme::section(ui, "Put a motion to the council");
    if f.powers.contains_key(&FederalPower::Budget) {
        let mut budget = b.budget.unwrap_or(f.budget);
        budget_slider(ui, "Common budget", &mut budget);
        b.budget = Some(budget);
    }
    let mut list: Vec<(FederalMotion, String, &str)> = vec![];
    for p in FederalPower::ALL {
        if f.powers.contains_key(p) {
            if *p != FederalPower::Currency {
                list.push((
                    FederalMotion::Return(*p),
                    format!("Return: {}", p.label().to_lowercase()),
                    "x_circle",
                ));
            }
        } else {
            list.push((
                FederalMotion::Share(*p),
                format!("Share: {}", p.label().to_lowercase()),
                "plus",
            ));
        }
    }
    if let Some(v) = b.budget.filter(|v| *v != f.budget) {
        list.push((
            FederalMotion::Budget(v),
            format!("Budget of {:.1}%", f64::from(v) / 100.0),
            "coins",
        ));
    }
    for r in FederalRule::ALL.iter().filter(|r| **r != f.rule) {
        list.push((FederalMotion::Rule(*r), r.label().to_owned(), "bank"));
    }
    let mut waiting: Vec<_> = world
        .unions_state()
        .into_iter()
        .flat_map(|u| &u.bonds)
        .filter(|(_, x)| x.step.is_some() && f.members.contains_key(&x.patron))
        .collect();
    waiting.sort_by_key(|(c, x)| (std::cmp::Reverse(x.support), (*c).clone()));
    for (code, _) in waiting.into_iter().take(4) {
        list.push((
            FederalMotion::Admit(code.clone()),
            format!("Admit {}", name_of(content, code)),
            "flag_banner",
        ));
    }
    if f.form != UnionForm::Merger {
        list.push((FederalMotion::Merge, "Become one country".into(), "crown"));
    }
    let columns = action_columns(ui);
    grid(ui, &list, columns, |ui, (motion, label, icon)| {
        outcome = order_button(
            ui,
            content,
            world,
            act(UnionOrder::FederalMotion {
                motion: motion.clone(),
            }),
            label,
            icon,
        )
        .or(outcome.take());
    });
    theme::section(ui, "The way out");
    let ways = [
        (
            UnionOrder::LeaveUnion,
            "Leave the union",
            "The members will not forget it.",
        ),
        (
            UnionOrder::FederalMotion {
                motion: FederalMotion::Dissolve,
            },
            "Move to dissolve it",
            "Two thirds of the votes end the union.",
        ),
    ];
    grid(ui, &ways, columns, |ui, (order, label, warning)| {
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(order.clone()),
            label,
            "warning",
            warning,
        )
        .or(outcome.take());
    });
    outcome
}
/// One line on the page of another power that leads to the treaty desk.
pub(crate) fn between(ui: &mut Ui, world: &World, other: &CountryId) -> Option<Outcome> {
    theme::section(ui, "Union");
    let me = &world.player;
    if let Some(f) = world
        .federation_of(me)
        .filter(|f| f.members.contains_key(other))
    {
        note(ui, format!("You both belong to the {}.", f.title));
    }
    if order_response(
        ui,
        "Union and statehood",
        "flag_banner",
        &Ok(Quote::default()),
        Tone::Plain,
    )
    .clicked()
    {
        open_with(ui.ctx(), other);
        return Some(Outcome::OpenDiplomacy(me.clone()));
    }
    None
}
