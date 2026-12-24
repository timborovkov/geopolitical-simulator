//! The ladder of one smaller state, and the list of all that are tied to somebody.
use super::*;

const STEPS: [(StateStep, &str); 4] = [
    (StateStep::Associated, "Association"),
    (StateStep::Protected, "Protectorate"),
    (StateStep::Integrating, "Joining"),
    (StateStep::United, "Union"),
];

/// Four steps on one line: done, current, and what lies ahead.
fn steps(ui: &mut Ui, content: &Content, world: &World, code: &str, bond: Option<&StateBond>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
    let gap = 4.0;
    let width = (rect.width() - gap * 3.0) / 4.0;
    let now = bond.and_then(|b| b.step);
    let goal = bond.and_then(|b| b.talks.as_ref()).map(|t| t.goal);
    for (i, (step, label)) in STEPS.iter().enumerate() {
        let r = Rect::from_min_size(
            rect.min + Vec2::new(i as f32 * (width + gap), 0.0),
            Vec2::new(width, rect.height()),
        );
        let done = now >= Some(*step);
        let p = ui.painter();
        p.rect_filled(r, 2.0, if done { theme::CHOSEN } else { ROW });
        let edge = if now == Some(*step) {
            BRASS_BRIGHT
        } else if goal == Some(*step) {
            INFO
        } else {
            Color32::from_rgb(70, 67, 62)
        };
        p.rect_stroke(r, 2.0, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
        let color = if done {
            BRASS_BRIGHT
        } else if goal == Some(*step) {
            INFO
        } else {
            MUTED
        };
        glyph(
            p,
            Pos2::new(r.center().x, r.top() + 14.0),
            if done {
                "check"
            } else if goal == Some(*step) {
                "clock"
            } else {
                "lock"
            },
            15.0,
            color,
        );
        line(
            p,
            Pos2::new(r.center().x, r.bottom() - 6.0),
            Align2::CENTER_BOTTOM,
            label,
            bold(if r.width() < 90.0 { 11.0 } else { 13.0 }),
            color,
            r.width() - 4.0,
        );
        ui.interact(r, ui.id().with(("step", code, i)), Sense::hover())
            .on_hover_ui(|ui| {
                ui.set_max_width(300.0);
                ui.label(
                    RichText::new(step.label())
                        .font(display(16.0))
                        .color(BRASS_BRIGHT),
                );
                note(ui, step.about());
                if *step < StateStep::United {
                    conditions(
                        ui,
                        &world.state_conditions(content, &world.player, code, *step),
                    );
                    note(ui, format!("Talks take {}.", span(step.needs().talks)));
                } else {
                    note(ui, "Follows by itself four years after the vote.");
                }
            });
    }
}
fn talks_row(ui: &mut Ui, content: &Content, world: &World, b: &StateBond, code: &str) {
    let Some(t) = &b.talks else { return };
    let total = t.ready.units().saturating_sub(t.started.units()).max(1);
    let left = days_left(world, t.ready);
    let vote = world.state_vote(content, &b.patron, code, t.route, t.manner);
    bar(
        ui,
        1.0 - left as f32 / total as f32,
        INFO,
        &format!("{}: decision in {}", t.goal.treaty(), span(left)),
    )
    .on_hover_ui(|ui| vote_tip(ui, &vote));
    ui.horizontal_wrapped(|ui| {
        chip(ui, "scales", t.route.label(), BRASS);
        chip(
            ui,
            "hand_coins",
            t.manner.label(),
            if t.manner == UnionManner::Fair {
                GOOD
            } else {
                WARN
            },
        );
        chip(
            ui,
            "chart",
            &format!("{}% expected, {}% chance", vote.expected, vote.chance),
            if vote.chance >= 60 { GOOD } else { WARN },
        )
        .on_hover_ui(|ui| vote_tip(ui, &vote));
    });
    if !t.objections.is_empty() {
        let names: Vec<String> = t
            .objections
            .iter()
            .map(|c| name_of(content, &c.0))
            .collect();
        note(
            ui,
            format!(
                "Against it: {}. Each protest costs {OBJECTION_WEIGHT} points.",
                names.join(", ")
            ),
        );
    }
}
fn vote_tip(ui: &mut Ui, vote: &StateVote) {
    let lines: Vec<_> = vote
        .parts
        .iter()
        .map(|(l, v)| {
            (
                l.clone(),
                theme::signed(i64::from(*v)),
                sign_color(i64::from(*v)),
            )
        })
        .collect();
    breakdown(
        ui,
        "Expected result",
        (
            format!("{}%", vote.expected),
            if vote.expected >= vote.need {
                GOOD
            } else {
                BAD
            },
        ),
        &lines,
    );
    note(
        ui,
        format!(
            "{}% are needed. The result can differ by {VOTE_LUCK} points either way.",
            vote.need
        ),
    );
}
/// Statehood on the page of one smaller state.
pub(crate) fn regional(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<Outcome> {
    let me = &world.player;
    let state = state(world)?;
    let bond = world.state_bond(code);
    let held = world.holder_of(code);
    let place = name_of(content, code);
    let mut outcome = None;
    // Land under an army has its own section.
    if held.as_ref().is_some_and(|(_, annexed)| !annexed) {
        return None;
    }
    theme::section(ui, "Union and statehood");
    if let Some(f) = world.federation_of_small(code) {
        note(ui, format!("{place} is a member state of the {}.", f.title));
        return None;
    }
    if let Some(b) = bond.filter(|b| &b.patron != me) {
        let who = name_of(content, &b.patron.0);
        note(
            ui,
            match b.step {
                Some(s) => format!("Tied to {who}. {}", s.label()),
                None => format!("In talks with {who}."),
            },
        );
        talks_row(ui, content, world, b, code);
        if b.talks.is_some() {
            outcome = order_button(
                ui,
                content,
                world,
                act(UnionOrder::ObjectToTalks { state: code.into() }),
                "Object in public",
                "megaphone",
            );
        }
        return outcome;
    }
    let own_land = held.as_ref().is_some_and(|(o, a)| o == me && *a);
    if held.is_some() && !own_land {
        return None;
    }
    let united = bond.and_then(|b| b.step) == Some(StateStep::United);
    if !own_land || united {
        steps(ui, content, world, code, bond);
    }
    if let Some(b) = bond {
        let (trust, why) = world.state_trust(content, me, code);
        level(
            ui,
            "Trust of its government",
            b.trust,
            Some(trust),
            &why,
            false,
        );
        let (support, why) = world.state_support(content, me, code);
        level(
            ui,
            "Support for belonging",
            b.support,
            Some(support),
            &why,
            false,
        );
        if b.step >= Some(StateStep::Protected) {
            let (wish, why) = world.independence_target(content, code);
            level(
                ui,
                "Wish for independence",
                b.independence,
                Some(wish),
                &why,
                true,
            );
        }
        if let Some(d) = b.leaving_vote {
            let vote = world.leaving_result(content, code);
            chip(
                ui,
                "scales",
                &format!(
                    "Vote on leaving in {}: {}% expected",
                    span(days_left(world, d)),
                    vote.expected
                ),
                WARN,
            )
            .on_hover_ui(|ui| vote_tip(ui, &vote));
        }
        talks_row(ui, content, world, b, code);
    }
    let ctx = ui.ctx().clone();
    match world.next_state_step(content, me, code) {
        Ok(goal) if !own_land && bond.is_none_or(|b| b.talks.is_none()) => {
            if state.minors.get(code).and_then(|m| m.sphere.as_ref()) != Some(me) {
                note(
                    ui,
                    format!(
                        "{place} can tie itself to you once it is in your sphere of influence ({SPHERE_THRESHOLD}%)."
                    ),
                );
                return None;
            }
            ui.add_space(3.0);
            ui.label(
                RichText::new(format!("Next: {}", goal.treaty().to_lowercase()))
                    .font(bold(15.0))
                    .color(BRASS_BRIGHT),
            )
            .on_hover_text(goal.about());
            conditions(ui, &world.state_conditions(content, me, code, goal));
            let routes = world.state_routes(code);
            let mut b = board(&ctx);
            if b.state.as_deref() != Some(code) {
                b.state = Some(code.into());
                b.route = None;
                b.manner = None;
            }
            let mut route = b.route.filter(|r| routes.contains(r)).unwrap_or(routes[0]);
            let mut manner = b.manner.unwrap_or(UnionManner::Fair);
            ui.add_space(4.0);
            let options: Vec<_> = routes
                .iter()
                .map(|r| {
                    (
                        *r,
                        r.label(),
                        match r {
                            VoteRoute::Referendum => "All citizens decide. Their support counts.",
                            VoteRoute::Parliament => {
                                "Half support of the people, half trust of the government."
                            }
                            VoteRoute::Decree => {
                                "Its ruler signs alone. Quick, but the people will remember that nobody asked them."
                            }
                        },
                    )
                })
                .collect();
            choices(ui, &mut route, &options);
            let options: Vec<_> = UnionManner::ALL
                .iter()
                .map(|m| (*m, m.label(), m.about()))
                .collect();
            choices(ui, &mut manner, &options);
            b.route = Some(route);
            b.manner = Some(manner);
            keep(&ctx, b);
            let vote = world.state_vote(content, me, code, route, manner);
            bar(
                ui,
                vote.expected as f32 / 100.0,
                if vote.chance >= 60 { GOOD } else { WARN },
                &format!(
                    "{}% expected, {}% needed, {}% chance",
                    vote.expected, vote.need, vote.chance
                ),
            )
            .on_hover_ui(|ui| vote_tip(ui, &vote));
            let action = act(UnionOrder::OpenTalks {
                state: code.into(),
                route,
                manner,
            });
            let label = format!("Open talks: {}", goal.treaty().to_lowercase());
            if vote.chance < 50 {
                note(
                    ui,
                    format!(
                        "They would probably say no, and the question would rest for {}. Hover the bar to see what holds them back.",
                        span(RETRY_DAYS)
                    ),
                );
            }
            outcome = if manner == UnionManner::Fair && vote.chance < 50 {
                order_button(ui, content, world, action, &label, "handshake")
            } else if manner == UnionManner::Fair {
                prime_order_button(ui, content, world, action, &label, "handshake")
            } else {
                confirm_order_button(
                    ui,
                    content,
                    world,
                    action,
                    &label,
                    "handshake",
                    "Others will learn how you won.",
                )
            }
            .or(outcome);
        }
        _ => {}
    }
    let mut orders: Vec<(UnionOrder, &str, &str, Option<&str>)> = vec![];
    let state = code.to_string();
    if bond.is_some_and(|b| b.step.is_some()) {
        orders.push((
            UnionOrder::Programme {
                state: state.clone(),
            },
            "Fund a programme",
            "graduation",
            None,
        ));
    }
    if bond.is_some_and(|b| b.talks.is_some()) {
        orders.push((
            UnionOrder::BreakOffTalks {
                state: state.clone(),
            },
            "Break off the talks",
            "x_circle",
            Some("What was spent is lost."),
        ));
    }
    let bound = own_land || bond.is_some_and(|b| b.step >= Some(StateStep::Protected));
    if bound {
        orders.push((
            UnionOrder::HomeRule {
                state: state.clone(),
            },
            "Grant home rule",
            "bank",
            None,
        ));
        if bond.is_some() {
            orders.push((
                UnionOrder::LeavingVote {
                    state: state.clone(),
                },
                "Call a vote on leaving",
                "scales",
                Some("If they vote to go, they go."),
            ));
        }
    }
    if own_land || bond.is_some_and(|b| b.step.is_some()) {
        orders.push((
            UnionOrder::GrantIndependence { state },
            if bound {
                "Grant independence"
            } else {
                "End the agreement"
            },
            "dove",
            Some("The state goes its own way."),
        ));
    }
    let columns = action_columns(ui);
    grid(ui, &orders, columns, |ui, (order, label, icon, warning)| {
        let action = act(order.clone());
        let pressed = match warning {
            Some(w) => confirm_order_button(ui, content, world, action, label, icon, w),
            None => order_button(ui, content, world, action, label, icon),
        };
        outcome = pressed.or(outcome.take());
    });
    outcome
}
/// Every state with ties, the player's own first, and who could be next.
pub(super) fn states(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let state = state(world)?;
    let u = world.unions_state()?;
    let mut outcome = None;
    note(
        ui,
        "Sphere, association, protectorate, treaty, union. Every step takes years and ends with a decision there.",
    );
    theme::section(ui, "Tied to you");
    let own: Vec<_> = u.bonds.iter().filter(|(_, b)| &b.patron == me).collect();
    if own.is_empty() {
        empty(ui, "flag_banner", "No state is tied to you by treaty.");
    }
    for (code, b) in &own {
        outcome = bond_row(ui, content, world, code, b).or(outcome);
    }
    let mut next: Vec<(usize, String)> = state
        .sphere_members(me)
        .filter(|c| world.state_bond(c).is_none() && world.holder_of(c).is_none())
        .map(|c| {
            let met = world
                .state_conditions(content, me, c, StateStep::Associated)
                .iter()
                .filter(|c| c.met())
                .count();
            (met, c.to_string())
        })
        .collect();
    next.sort_by(|a, b| b.cmp(a));
    theme::section(ui, "In your sphere");
    if next.is_empty() {
        empty(ui, "globe", "Bring a state into your sphere first.");
    }
    for (met, code) in next.iter().take(8) {
        let total = world
            .state_conditions(content, me, code, StateStep::Associated)
            .len();
        let chance = world
            .state_routes(code)
            .into_iter()
            .map(|r| {
                world
                    .state_vote(content, me, code, r, UnionManner::Fair)
                    .chance
            })
            .max()
            .unwrap_or(0);
        let name = name_of(content, code);
        let (rect, response) = row(ui, 32.0, &name, false);
        let p = ui.painter();
        let y = rect.center().y;
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + 26.0, y), Vec2::new(30.0, 22.5)),
            code,
        );
        line(
            p,
            Pos2::new(rect.left() + 52.0, y),
            Align2::LEFT_CENTER,
            &name,
            bold(14.5),
            PARCHMENT,
            rect.width() - 220.0,
        );
        p.text(
            Pos2::new(rect.right() - 10.0, y),
            Align2::RIGHT_CENTER,
            if *met == total {
                format!("ready to talk, {chance}% chance")
            } else {
                format!("{met} of {total} conditions met")
            },
            body(13.0),
            if *met == total && chance >= 50 {
                GOOD
            } else {
                MUTED
            },
        );
        if response.clicked() {
            outcome = Some(Outcome::SelectMinor(code.clone()));
        }
    }
    let foreign: Vec<_> = u.bonds.iter().filter(|(_, b)| &b.patron != me).collect();
    if !foreign.is_empty() {
        theme::section(ui, "Tied to others");
        for (code, b) in &foreign {
            outcome = bond_row(ui, content, world, code, b).or(outcome);
        }
    }
    outcome
}
fn bond_row(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    code: &str,
    b: &StateBond,
) -> Option<Outcome> {
    let name = name_of(content, code);
    let (rect, response) = row(ui, 38.0, &name, false);
    let p = ui.painter();
    let y = rect.center().y;
    for (x, c) in [(26.0, code), (60.0, b.patron.0.as_str())] {
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + x, y), Vec2::new(28.0, 21.0)),
            c,
        );
    }
    let left = rect.left() + 84.0;
    let width = rect.width() - 84.0 - 150.0;
    line(
        p,
        Pos2::new(left, rect.top() + 4.0),
        Align2::LEFT_TOP,
        &name,
        bold(14.5),
        PARCHMENT,
        width,
    );
    let status = match (&b.talks, b.step) {
        (Some(t), _) => format!(
            "{}: decision in {}",
            t.goal.treaty(),
            span(days_left(world, t.ready))
        ),
        (None, Some(StateStep::Integrating)) => format!(
            "Joining, {} left",
            span((b.since.units() + JOINING_DAYS).saturating_sub(world.day.units()))
        ),
        (None, Some(s)) if b.home_rule => format!("{}, home rule", s.label()),
        (None, Some(s)) => s.label().to_owned(),
        (None, None) => "Talks have failed".into(),
    };
    line(
        p,
        Pos2::new(left, rect.bottom() - 4.0),
        Align2::LEFT_BOTTOM,
        &status,
        body(12.5),
        MUTED,
        width,
    );
    for (dy, label, value) in [(-8.0, "Trust", b.trust), (8.0, "Support", b.support)] {
        p.text(
            Pos2::new(rect.right() - 44.0, y + dy),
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
            if value >= 50 { GOOD } else { WARN },
        );
    }
    response
        .clicked()
        .then(|| Outcome::SelectMinor(code.to_owned()))
}
