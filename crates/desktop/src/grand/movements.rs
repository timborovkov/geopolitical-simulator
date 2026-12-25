//! Movements for self-rule: whom they speak for, what they claim, why people support them
//! and every answer a government has. Also the map mode, alerts and the province panel.
use super::lens::{QUIET, Shade};
use super::*;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

fn act(order: SelfRuleOrder) -> StrategyAction {
    StrategyAction::SelfRule(order)
}
fn aim_icon(aim: SelfRuleAim) -> &'static str {
    match aim {
        SelfRuleAim::Rights => "chats",
        SelfRuleAim::Autonomy => "bank",
        SelfRuleAim::Federation => "tree_structure",
        SelfRuleAim::Independence => "flag_banner",
    }
}
fn aim_color(aim: SelfRuleAim) -> Color32 {
    match aim {
        SelfRuleAim::Rights => MUTED,
        SelfRuleAim::Autonomy => BRASS,
        SelfRuleAim::Federation => WARN,
        SelfRuleAim::Independence => BAD,
    }
}
fn aim_text(aim: SelfRuleAim) -> &'static str {
    match aim {
        SelfRuleAim::Rights => "Schools, offices and courts in their own language.",
        SelfRuleAim::Autonomy => "A parliament that decides on matters of their provinces.",
        SelfRuleAim::Federation => "A constitution that shares power between the regions.",
        SelfRuleAim::Independence => "A state of their own.",
    }
}
fn strength_word(v: i32) -> &'static str {
    match v {
        ..=9 => "Marginal",
        10..=21 => "Noticeable",
        22..=33 => "Strong",
        _ => "Strong enough to make demands",
    }
}
/// Movements in the list of the strongest.
const SHOWN: usize = 12;
/// What the list of movements abroad can show.
const ABROAD: [(&str, &str); 3] = [
    ("Strongest", "The twelve strongest movements abroad"),
    ("Neighbours", "Movements in the countries next to yours"),
    ("All", "Every movement abroad"),
];
fn next_door(content: &Content, me: &CountryId, other: &CountryId) -> bool {
    (content.strategy.as_ref()).is_some_and(|d| d.adjacent(me, other) || d.adjacent(other, me))
}
/// The page: demands and movements at home, movements abroad, history.
fn wanted() -> egui::Id {
    egui::Id::new("movement-wanted")
}
/// Ask for the page to open at one movement.
pub(super) fn go_to(ui: &Ui, movement: u64) {
    ui.data_mut(|d| d.insert_temp(wanted(), movement));
}
pub(super) fn asked_for(ui: &Ui) -> Option<u64> {
    ui.data(|d| d.get_temp(wanted()))
}
pub(crate) fn page(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let s = &state(world)?.independence;
    let me = &world.player;
    let mut outcome = None;
    let goal = asked_for(ui);
    ui.data_mut(|d| d.remove::<u64>(wanted()));
    theme::section(ui, "At home");
    let mut mine: Vec<&SelfRuleMovement> = s.within(me).collect();
    mine.sort_by_key(|m| (!waits(m), -world.self_rule_strength(m), m.people.id()));
    if mine.is_empty() {
        empty(
            ui,
            "dove",
            "No people in your country has a movement for self-rule.",
        );
    }
    for m in mine {
        let top = ui.cursor().min;
        outcome = card(ui, content, world, m).or(outcome);
        if goal == Some(m.id) {
            let at = Rect::from_min_size(top, Vec2::new(1.0, 1.0));
            ui.scroll_to_rect(at, Some(egui::Align::TOP));
        }
        ui.add_space(4.0);
    }
    let mut abroad: Vec<&SelfRuleMovement> =
        s.movements.iter().filter(|m| &m.country != me).collect();
    abroad.sort_by_key(|m| {
        (
            -world.self_rule_strength(m),
            m.country.clone(),
            m.people.id(),
        )
    });
    if !abroad.is_empty() {
        theme::section(ui, "Abroad, by strength");
        let key = egui::Id::new("movements-abroad");
        let mut choice: usize = ui.data(|d| d.get_temp(key)).unwrap_or(0);
        if abroad.iter().any(|m| goal == Some(m.id)) {
            choice = ABROAD.len() - 1;
            ui.data_mut(|d| d.insert_temp(key, choice));
        }
        ui.horizontal(|ui| {
            for (i, (label, about)) in ABROAD.iter().enumerate() {
                let text = RichText::new(*label).font(bold(13.0));
                if ui
                    .selectable_label(choice == i, text)
                    .on_hover_text(*about)
                    .clicked()
                {
                    choice = i;
                    ui.data_mut(|d| d.insert_temp(key, i));
                }
            }
        });
        match choice {
            0 => abroad.truncate(SHOWN),
            1 => abroad.retain(|m| next_door(content, me, &m.country)),
            _ => {}
        }
        if abroad.is_empty() {
            empty(ui, "dove", "No people next door has a movement.");
        }
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let open_key = egui::Id::new("movement-open");
            let mut open: Option<u64> = ui.data(|d| d.get_temp(open_key));
            if abroad.iter().any(|m| goal == Some(m.id)) {
                open = goal;
            }
            for m in abroad {
                if goal == Some(m.id) {
                    let at = Rect::from_min_size(ui.cursor().min, Vec2::new(1.0, 1.0));
                    ui.scroll_to_rect(at, Some(egui::Align::TOP));
                }
                if abroad_row(ui, content, world, m, open == Some(m.id)) {
                    open = (open != Some(m.id)).then_some(m.id);
                }
                if open == Some(m.id) {
                    outcome = help(ui, content, world, m).or(outcome.take());
                }
            }
            ui.data_mut(|d| match open {
                Some(id) => d.insert_temp(open_key, id),
                None => d.remove::<u64>(open_key),
            });
        });
    }
    if !s.records.is_empty() {
        theme::section(ui, "History");
        for r in s.records.iter().rev().take(16) {
            ui.horizontal_top(|ui| {
                paint_small_flag(ui, &r.country.0);
                ui.add_sized(
                    [82.0, 18.0],
                    egui::Label::new(
                        RichText::new(short_date(r.day))
                            .font(body(13.0))
                            .color(FAINT),
                    ),
                );
                note(ui, r.text.clone());
            });
        }
    }
    outcome
}
fn paint_small_flag(ui: &mut Ui, code: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(24.0, 18.0), Sense::hover());
    paint_flag(ui.ctx(), ui.painter(), rect, code);
}
fn abroad_row(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    m: &SelfRuleMovement,
    open: bool,
) -> bool {
    let title = m.title();
    let (rect, response) = row(ui, 26.0, &title, open);
    let p = ui.painter();
    let y = rect.center().y;
    let flag = Rect::from_min_size(Pos2::new(rect.left() + 6.0, y - 8.0), Vec2::new(24.0, 16.0));
    paint_flag(ui.ctx(), p, flag, &m.country.0);
    glyph(
        p,
        Pos2::new(rect.left() + 44.0, y),
        aim_icon(m.aim),
        15.0,
        aim_color(m.aim),
    );
    let v = world.self_rule_strength(m);
    p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        v,
        bold(13.0),
        PARCHMENT,
    );
    line(
        p,
        Pos2::new(rect.left() + 58.0, y),
        Align2::LEFT_CENTER,
        &title,
        body(13.5),
        PARCHMENT,
        rect.width() * 0.62 - 58.0,
    );
    line(
        p,
        Pos2::new(rect.left() + rect.width() * 0.62 + 8.0, y),
        Align2::LEFT_CENTER,
        &name_of(content, &m.country.0),
        body(13.0),
        FAINT,
        rect.width() * 0.38 - 50.0,
    );
    let response = response.on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        ui.label(
            RichText::new(format!("{title} in {}", name_of(content, &m.country.0)))
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(
            ui,
            format!(
                "Aim: {}. {}% support, strength {v}: {}. {}. {}.",
                m.aim.label().to_lowercase(),
                world.self_rule_support(m),
                strength_word(v).to_lowercase(),
                world.self_rule_status(m).label(),
                m.policy.state()
            ),
        );
        background(ui, m);
        note(ui, "Click to see more and to help them.");
    });
    response.clicked()
}
/// What was known on the first day, from the sourced table.
fn background(ui: &mut Ui, m: &SelfRuleMovement) {
    let Some(r) = movement_row(&m.country, m.people).filter(|r| !r.facts.is_empty()) else {
        return;
    };
    ui.add_space(2.0);
    ui.label(
        RichText::new("At the start of 2000")
            .font(bold(13.0))
            .color(BRASS),
    );
    for f in &r.facts {
        note(ui, f.text.clone());
    }
}
/// One movement at home with its answers.
fn card(ui: &mut Ui, content: &Content, world: &World, m: &SelfRuleMovement) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.push_id(m.id, |ui| {
            outcome = head(ui, world, m);
            ladder(ui, m);
            measures(ui, content, world, m);
            outcome = desk(ui, content, world, m).or(outcome.take());
            outcome = ballot(ui, content, world, m).or(outcome.take());
            outcome = claims(ui, content, world, m).or(outcome.take());
            outcome = decisions(ui, content, world, m).or(outcome.take());
        });
    });
    outcome
}
fn head(ui: &mut Ui, world: &World, m: &SelfRuleMovement) -> Option<Outcome> {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
    let p = ui.painter();
    glyph(
        p,
        Pos2::new(rect.left() + 14.0, rect.center().y),
        aim_icon(m.aim),
        22.0,
        aim_color(m.aim),
    );
    let left = rect.left() + 34.0;
    let room = rect.right() - left - 4.0;
    let title = m.title();
    line(
        p,
        Pos2::new(left, rect.top() + 11.0),
        Align2::LEFT_CENTER,
        &title,
        shrink(p, &title, 18.0, room),
        PARCHMENT,
        room,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 28.0),
        Align2::LEFT_CENTER,
        &format!("Asks for {}", m.aim.demand()),
        body(13.0),
        MUTED,
        room,
    );
    let place = world.self_rule_claims(m).first()?.province.clone();
    response
        .on_hover_ui(|ui| {
            ui.set_max_width(320.0);
            note(ui, "Click to show their provinces on the map.");
            background(ui, m);
        })
        .clicked()
        .then_some(Outcome::FocusMap(place))
}
/// Four aims from rights to independence, the present one lit.
fn ladder(ui: &mut Ui, m: &SelfRuleMovement) {
    let steps = SelfRuleAim::ALL;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::hover());
    let p = ui.painter();
    let width = rect.width() / steps.len() as f32;
    for (i, s) in steps.iter().enumerate() {
        let cell = Rect::from_min_size(
            rect.min + Vec2::new(i as f32 * width, 0.0),
            Vec2::new(width - 2.0, 5.0),
        );
        let color = if *s <= m.aim { aim_color(m.aim) } else { LINE };
        p.rect_filled(cell, 1.0, color);
        let now = *s == m.aim;
        line(
            p,
            Pos2::new(cell.center().x, rect.bottom() - 8.0),
            Align2::CENTER_CENTER,
            s.label(),
            if now { bold(12.0) } else { body(12.0) },
            if now { PARCHMENT } else { FAINT },
            width - 4.0,
        );
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        note(ui, aim_text(m.aim));
        note(
            ui,
            "Refusals raise the aim: one with uncompromising leaders, three with patient ones. A weak movement lowers it again after some years.",
        );
    });
}
fn measures(ui: &mut Ui, content: &Content, world: &World, m: &SelfRuleMovement) {
    let v = world.self_rule_strength(m);
    let support = world.self_rule_support(m);
    let bad = |v: i32| grade(100 - v, 45, 70);
    theme::meter(
        ui,
        v as f32 / 100.0,
        bad(v * 3 / 2),
        &format!("Strength {v}: {}", strength_word(v)),
    )
    .on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        note(
            ui,
            format!(
                "{support}% support × {}% for how well it is organised.",
                40 + m.organisation * 6 / 10
            ),
        );
        note(
            ui,
            format!("From {SELF_RULE_ASKS} the movement puts demands to the government."),
        );
    });
    ui.horizontal_wrapped(|ui| {
        let main = world.self_rule_claims(m).first().map(|c| c.province.clone());
        chip(ui, "users", &format!("Support {support}%"), bad(support)).on_hover_ui(|ui| {
            if let Some(p) = &main {
                parts_tip(ui, content, world, m, p);
            }
        });
        chip(
            ui,
            "users_four",
            &format!("Organised {}", m.organisation),
            BRASS,
        )
        .on_hover_text(
            "Members, money, papers and leaders. It grows with support and falls under arrests.",
        );
        chip(
            ui,
            "hourglass",
            &format!("Wrongs {}", m.memory),
            bad(m.memory),
        )
        .on_hover_text(
            "Refusals, arrests and broken promises. Every 5 points add 1 point of support. They fade by about 2 a year when nobody is arrested.",
        );
        chip(
            ui,
            "user",
            m.temper.label(),
            match m.temper {
                SelfRuleTemper::Patient => GOOD,
                SelfRuleTemper::Bargaining => PARCHMENT,
                SelfRuleTemper::Uncompromising => BAD,
            },
        )
        .on_hover_ui(|ui| {
            ui.set_max_width(300.0);
            note(
                ui,
                format!(
                    "Leaders change every four to eleven years. These put demands to the government from strength {}, and some of them turn to arms from {} once every lawful way is closed.",
                    m.temper.asks_from(),
                    m.temper.arms_from()
                ),
            );
            let line = world.self_rule_line(content, &m.country);
            let total: i32 = line.iter().map(|(_, v)| v).sum();
            let lines: Vec<(String, String, Color32)> = line
                .into_iter()
                .map(|(l, v)| (l, theme::signed(i64::from(v)), sign_color(i64::from(-v))))
                .collect();
            if m.country != world.player {
                breakdown(
                    ui,
                    "How hard their government is",
                    (theme::signed(i64::from(total)), MUTED),
                    &lines,
                );
            }
        });
        chip(
            ui,
            "chats",
            &format!("Language: {}", m.language.label().to_lowercase()),
            PARCHMENT,
        );
        let status = world.self_rule_status(m);
        chip(
            ui,
            "bank",
            status.label(),
            if status == SelfRuleStatus::Real {
                GOOD
            } else if status == SelfRuleStatus::Separate {
                BAD
            } else {
                PARCHMENT
            },
        );
    });
}
/// Why people in one province support the movement.
fn parts_tip(ui: &mut Ui, content: &Content, world: &World, m: &SelfRuleMovement, province: &str) {
    let parts = world.self_rule_parts(m, province);
    let goal = parts.iter().map(|(_, v)| v).sum::<i32>().clamp(0, 100);
    let now = m.support.get(province).copied().unwrap_or(0) / 10;
    let lines: Vec<(String, String, Color32)> = parts
        .iter()
        .map(|(l, v)| {
            let v = i64::from(*v);
            (l.clone(), theme::signed(v), sign_color(-v))
        })
        .collect();
    breakdown(
        ui,
        &format!("Support in {}", world.province_name(content, province)),
        (
            format!("{now}%, heading for {goal}%"),
            grade(100 - goal, 45, 65),
        ),
        &lines,
    );
}
/// The demand on the desk, with its three answers.
fn desk(ui: &mut Ui, content: &Content, world: &World, m: &SelfRuleMovement) -> Option<Outcome> {
    let d = m.demand.as_ref()?;
    let mut outcome = None;
    ui.add_space(3.0);
    ui.label(
        RichText::new(format!(
            "They demand {}. Answer by {}.",
            d.aim.demand(),
            short_date(d.expires)
        ))
        .font(bold(14.0))
        .color(WARN),
    );
    let movement = m.id;
    ui.horizontal_wrapped(|ui| {
        for (answer, icon) in [
            (SelfRuleAnswer::Grant, "check"),
            (SelfRuleAnswer::Promise, "hourglass"),
            (SelfRuleAnswer::Refuse, "lock"),
        ] {
            let vote = answer == SelfRuleAnswer::Grant && d.aim == SelfRuleAim::Independence;
            let label = if vote {
                "Agree to a vote"
            } else {
                answer.label()
            };
            let order = act(SelfRuleOrder::Answer { movement, answer });
            outcome = order_button(ui, content, world, order, label, icon).or(outcome.take());
        }
    });
    outcome
}
fn percent(tenths: i32) -> String {
    format!("{}%", (tenths + 5) / 10)
}
/// A vote ahead, the last result and a declaration, with what can be done about them.
fn ballot(ui: &mut Ui, content: &Content, world: &World, m: &SelfRuleMovement) -> Option<Outcome> {
    let mut outcome = None;
    let movement = m.id;
    let title = |ui: &mut Ui, text: String, color: Color32| {
        ui.add_space(3.0);
        ui.label(RichText::new(text).font(bold(14.0)).color(color));
    };
    if let Some(v) = &m.vote {
        let how = if v.agreed {
            "with your agreement"
        } else {
            "without your agreement"
        };
        title(
            ui,
            format!("Vote on independence on {}, {how}", short_date(v.day)),
            WARN,
        );
        let (low, high) = world.vote_outlook(m, v.agreed);
        let now = world.vote_count(m, v.agreed, 0);
        note(
            ui,
            format!(
                "Held today, {low}% to {high}% would vote to leave, with a turnout of {}.",
                percent(now.all.turnout)
            ),
        );
        if !v.agreed && m.country == world.player {
            note(
                ui,
                format!(
                    "Below {OWN_VOTE_TURNOUT}% turnout nobody abroad takes it seriously. Opponents mostly stay at home."
                ),
            );
            ui.horizontal_wrapped(|ui| {
                for (order, label, icon) in [
                    (SelfRuleOrder::Vote { movement }, "Agree to it", "check"),
                    (
                        SelfRuleOrder::StopVote { movement },
                        "Stop the vote",
                        "lock",
                    ),
                ] {
                    outcome = order_button(ui, content, world, act(order), label, icon)
                        .or(outcome.take());
                }
            });
        }
    }
    if let Some(since) = m.declared {
        let until = CampaignDay::new(since.units() + DECLARED_WAIT);
        title(
            ui,
            format!("Independence declared on {}", short_date(since)),
            BAD,
        );
        note(
            ui,
            format!(
                "Without a decision by {} a strong movement with a parliament takes over its provinces; a weak one gives up.",
                short_date(until)
            ),
        );
        if m.country == world.player {
            ui.horizontal_wrapped(|ui| {
                for (order, label, icon) in [
                    (SelfRuleOrder::LetGo { movement }, "Let them go", "check"),
                    (
                        SelfRuleOrder::Suspend { movement },
                        "Take over their offices",
                        "fist",
                    ),
                ] {
                    outcome = order_button(ui, content, world, act(order), label, icon)
                        .or(outcome.take());
                }
            });
        }
    }
    if let Some(r) = &m.result {
        let text = format!(
            "Vote of {}: {} to leave, turnout {}",
            short_date(r.day),
            percent(r.all.yes),
            percent(r.all.turnout)
        );
        chip(ui, "check", &text, if r.won() { BAD } else { GOOD }).on_hover_ui(|ui| {
            let lines: Vec<(String, String, Color32)> = r
                .provinces
                .iter()
                .map(|(p, c)| {
                    (
                        world.province_name(content, p),
                        format!("{}, turnout {}", percent(c.yes), percent(c.turnout)),
                        if c.yes > 500 { BAD } else { GOOD },
                    )
                })
                .collect();
            let how = if r.agreed {
                "Agreed by both sides"
            } else {
                "Not agreed"
            };
            breakdown(ui, "Votes to leave", (how.into(), MUTED), &lines);
        });
    }
    let known: Vec<String> = m
        .friends
        .iter()
        .filter(|(who, f)| f.known || **who == world.player)
        .map(|(who, f)| {
            let how = match f.help {
                SelfRuleHelp::Voice => "speaks up for them",
                SelfRuleHelp::Money => "pays them",
            };
            format!("{} {how}", name_of(content, &who.0))
        })
        .collect();
    if !known.is_empty() {
        note(ui, format!("Help from abroad: {}.", known.join(", ")));
    }
    outcome
}
/// What the player can do for a movement in another country.
fn help(ui: &mut Ui, content: &Content, world: &World, m: &SelfRuleMovement) -> Option<Outcome> {
    let mut outcome = None;
    let movement = m.id;
    theme::card(ui, |ui| {
        ui.push_id(m.id, |ui| {
            outcome = head(ui, world, m);
            measures(ui, content, world, m);
            outcome = ballot(ui, content, world, m).or(outcome.take());
            outcome = claims(ui, content, world, m).or(outcome.take());
            ui.horizontal_wrapped(|ui| {
                if m.friends.contains_key(&world.player) {
                    let order = act(SelfRuleOrder::Unfriend { movement });
                    outcome = order_button(ui, content, world, order, "Stop helping them", "lock")
                        .or(outcome.take());
                    return;
                }
                for (help, icon) in [
                    (SelfRuleHelp::Voice, "megaphone"),
                    (SelfRuleHelp::Money, "coins"),
                ] {
                    let order = act(SelfRuleOrder::Befriend { movement, help });
                    outcome = order_button(ui, content, world, order, help.label(), icon)
                        .or(outcome.take());
                }
            });
            note(
                ui,
                "Weapons go to fighters and not to a movement: see the uprising, once there is one.",
            );
        });
    });
    outcome
}
fn standing_color(s: ClaimStanding) -> Color32 {
    match s {
        ClaimStanding::Core => BRASS_BRIGHT,
        ClaimStanding::Disputed => WARN,
        ClaimStanding::Homeland => MUTED,
    }
}
fn claims(ui: &mut Ui, content: &Content, world: &World, m: &SelfRuleMovement) -> Option<Outcome> {
    let mut outcome = None;
    ui.add_space(3.0);
    ui.label(
        RichText::new("Provinces they claim")
            .font(bold(13.0))
            .color(BRASS),
    );
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for c in world.self_rule_claims(m) {
            let place = world.province_name(content, &c.province);
            let (rect, response) = row(ui, 24.0, &place, false);
            let p = ui.painter();
            let y = rect.center().y;
            let share = format!("{}% of the people", (c.share + 5) / 10);
            let text = format!("{share}, support {}%", c.support / 10);
            let end = Pos2::new(rect.right() - 8.0, y);
            p.text(
                end,
                Align2::RIGHT_CENTER,
                &text,
                bold(12.5),
                standing_color(c.standing),
            );
            line(
                p,
                Pos2::new(rect.left() + 8.0, y),
                Align2::LEFT_CENTER,
                &place,
                body(13.5),
                PARCHMENT,
                rect.width() - 220.0,
            );
            let response = response.on_hover_ui(|ui| {
                parts_tip(ui, content, world, m, &c.province);
                note(
                    ui,
                    format!(
                        "{} {} live here, {}. {}.",
                        count_text(c.count),
                        m.group(),
                        share,
                        c.standing.label()
                    ),
                );
            });
            if response.clicked() {
                outcome = Some(Outcome::SelectProvince(c.province.clone()));
            }
        }
    });
    outcome
}
/// What the government can do of its own accord.
fn decisions(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    m: &SelfRuleMovement,
) -> Option<Outcome> {
    let mut outcome = None;
    let movement = m.id;
    ui.add_space(3.0);
    if m.self_rule == SelfRuleStatus::Separate {
        note(
            ui,
            "Your government does not control these provinces. Bans, language rights and a parliament of your making would have no effect there.",
        );
        return None;
    }
    ui.label(
        RichText::new(format!(
            "How it is treated: {}",
            m.policy.state().to_lowercase()
        ))
        .font(bold(13.0))
        .color(BRASS),
    );
    ui.horizontal_wrapped(|ui| {
        let mut add = |ui: &mut Ui, order: SelfRuleOrder, label: &str, icon: &str| {
            outcome = order_button(ui, content, world, act(order), label, icon).or(outcome.take());
        };
        for (policy, icon) in [
            (SelfRulePolicy::Lawful, "dove"),
            (SelfRulePolicy::Watched, "eye"),
            (SelfRulePolicy::Suppressed, "fist"),
        ] {
            if policy != m.policy {
                add(
                    ui,
                    SelfRuleOrder::Treat { movement, policy },
                    policy.label(),
                    icon,
                );
            }
        }
        if m.aim == SelfRuleAim::Independence && m.vote.is_none() && m.demand.is_none() {
            add(
                ui,
                SelfRuleOrder::Vote { movement },
                "Offer a vote",
                "check",
            );
        }
        if m.language < LanguageStatus::Official {
            add(
                ui,
                SelfRuleOrder::Language { movement },
                "Raise their language",
                "chats",
            );
        }
        if world.self_rule_status(m) == SelfRuleStatus::Real {
            add(
                ui,
                SelfRuleOrder::Revoke { movement },
                "Close their parliament",
                "lock",
            );
        } else {
            add(
                ui,
                SelfRuleOrder::Autonomy { movement },
                "Grant autonomy",
                "bank",
            );
        }
    });
    outcome
}
/// Movements that claim a province, for its panel.
pub(crate) fn province(ui: &mut Ui, content: &Content, world: &World, province: &str) {
    let list = claiming(world, province);
    if list.is_empty() {
        return;
    }
    theme::section(ui, "Movements for self-rule");
    ui.horizontal_wrapped(|ui| {
        for (m, c) in list {
            chip(
                ui,
                aim_icon(m.aim),
                &format!("{}: {}%", m.group(), c.support / 10),
                aim_color(m.aim),
            )
            .on_hover_ui(|ui| parts_tip(ui, content, world, m, province));
        }
    });
}
fn claiming<'a>(world: &'a World, province: &str) -> Vec<(&'a SelfRuleMovement, SelfRuleClaim)> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let Some(holder) = state.province_holder(province).map(id) else {
        return vec![];
    };
    state
        .independence
        .movements
        .iter()
        .filter(|m| m.country == holder)
        .filter_map(|m| {
            let claims = world.self_rule_claims(m);
            Some((m, claims.into_iter().find(|c| c.province == province)?))
        })
        .collect()
}
/// Whether a movement waits for a decision of its government.
fn waits(m: &SelfRuleMovement) -> bool {
    m.demand.is_some() || m.declared.is_some() || m.vote.as_ref().is_some_and(|v| !v.agreed)
}
/// Demands, votes and declarations that wait for the player.
pub(crate) fn count(world: &World) -> usize {
    state(world).map_or(0, |s| {
        s.independence
            .within(&world.player)
            .filter(|m| waits(m))
            .count()
    })
}
pub(super) fn alerts(world: &World) -> Vec<alerts::Alert> {
    let Some(state) = state(world) else {
        return vec![];
    };
    state
        .independence
        .within(&world.player)
        .filter_map(|m| {
            if let Some(since) = m.declared {
                return Some(alerts::Alert {
                    icon: "flag_banner",
                    color: BAD,
                    title: format!("Independence declared: {}", m.group()),
                    text: format!(
                        "Decide by {}, or a strong movement takes over its provinces.",
                        short_date(CampaignDay::new(since.units() + DECLARED_WAIT))
                    ),
                    target: alerts::AlertTarget::Movements,
                });
            }
            if let Some(v) = m.vote.as_ref().filter(|v| !v.agreed) {
                return Some(alerts::Alert {
                    icon: "flag_banner",
                    color: WARN,
                    title: format!("Vote without agreement: {}", m.group()),
                    text: format!("They vote on independence on {}.", short_date(v.day)),
                    target: alerts::AlertTarget::Movements,
                });
            }
            let d = m.demand.as_ref()?;
            Some(alerts::Alert {
                icon: aim_icon(d.aim),
                color: WARN,
                title: format!("Demand: {}", m.group()),
                text: format!(
                    "They want {}. Without an answer by {} it counts as a refusal.",
                    d.aim.demand(),
                    short_date(d.expires)
                ),
                target: alerts::AlertTarget::Movements,
            })
        })
        .collect()
}

// ---- Map mode ----------------------------------------------------------------

/// Support among everybody who lives in a province: a small minority does not colour it.
fn local_weight(c: &SelfRuleClaim) -> i32 {
    c.support * c.share / 10_000
}
fn shade_of(v: i32) -> Color32 {
    const STOPS: [Color32; 4] = [
        Color32::from_rgb(70, 100, 150),
        Color32::from_rgb(112, 104, 166),
        Color32::from_rgb(158, 104, 156),
        Color32::from_rgb(196, 86, 130),
    ];
    let t = (v as f32 / 60.0).clamp(0.0, 1.0) * 3.0;
    let i = (t as usize).min(2);
    STOPS[i].lerp_to_gamma(STOPS[i + 1], t - i as f32)
}
/// The strongest claim on every province of the powers, by province.
fn weights(world: &World) -> BTreeMap<String, i32> {
    let mut out: BTreeMap<String, i32> = BTreeMap::new();
    if let Some(state) = state(world) {
        for m in &state.independence.movements {
            for c in world.self_rule_claims(m) {
                let v = local_weight(&c).max(1);
                let slot = out.entry(c.province).or_default();
                *slot = (*slot).max(v);
            }
        }
    }
    out
}
pub fn fills(world: &World) -> BTreeMap<&'static str, Color32> {
    let found = weights(world);
    province_profiles()
        .iter()
        .map(|p| {
            let fill = found.get(&p.id).map_or(QUIET, |v| shade_of(*v));
            (p.id.as_str(), fill)
        })
        .collect()
}
pub(super) fn shade(world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    let most = state
        .independence
        .within(&id(code))
        .flat_map(|m| world.self_rule_claims(m))
        .map(|c| local_weight(&c).max(1))
        .max()?;
    Some(Shade::plain(shade_of(most)))
}
pub(super) fn legend() -> Vec<(Color32, String)> {
    let mut out = [50, 30, 15, 1]
        .map(|v| {
            (
                shade_of(v),
                if v == 1 {
                    "Claimed, few supporters".to_string()
                } else {
                    format!("About {v}% of everybody there supports it")
                },
            )
        })
        .to_vec();
    out.push((QUIET, "No movement".into()));
    out
}
pub(super) fn hint(world: &World, code: &str) -> Option<String> {
    let state = state(world)?;
    let list: Vec<String> = state
        .independence
        .within(&id(code))
        .map(|m| format!("{} ({})", m.group(), world.self_rule_strength(m)))
        .collect();
    Some(if list.is_empty() {
        "No movement for self-rule".into()
    } else {
        format!("Movements by strength: {}", list.join(", "))
    })
}
pub(super) fn map_notes(world: &World, province: &str) -> Vec<(&'static str, String, Color32)> {
    claiming(world, province)
        .into_iter()
        .map(|(m, c)| {
            (
                aim_icon(m.aim),
                format!(
                    "{}, {}% of the people: {}% of them want {}",
                    m.group(),
                    (c.share + 5) / 10,
                    c.support / 10,
                    m.aim.label().to_lowercase()
                ),
                aim_color(m.aim),
            )
        })
        .collect()
}
