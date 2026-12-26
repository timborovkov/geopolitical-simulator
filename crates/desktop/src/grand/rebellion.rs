//! Uprisings and civil wars: the balance of strength, what a government can do about one,
//! and what others can do with it. Also the map mode, alerts and the province panel.
use super::lens::{QUIET, Shade};
use super::theatre::OURS;
use super::*;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

pub(crate) const REBEL: Color32 = Color32::from_rgb(214, 92, 44);
/// Anger that is worth a line in the list.
const NOTICED: i32 = 20;

fn act(order: RebelOrder) -> StrategyAction {
    StrategyAction::Rebellion(order)
}
fn stage_icon(stage: RebelStage) -> &'static str {
    match stage {
        RebelStage::Discontent => "ear",
        RebelStage::Protest => "megaphone",
        RebelStage::Bands => "crosshair",
        RebelStage::Rebellion => "fist",
        RebelStage::CivilWar => "sword",
    }
}
fn stage_color(stage: RebelStage) -> Color32 {
    match stage {
        RebelStage::Discontent => BRASS,
        RebelStage::Protest => WARN,
        RebelStage::Bands => REBEL,
        _ => BAD,
    }
}
fn stage_text(world: &World, r: &RebelRising) -> &'static str {
    if r.armed() && r.movement.is_none() && world.long_war(r) {
        return "A civil war lasts years. It goes fast only where the state falls apart.";
    }
    if r.movement.is_some() && r.armed() {
        return "A war of independence lasts years. Strength and land move slowly, and only when one side has a clear advantage.";
    }
    match r.stage {
        RebelStage::Discontent => "People grumble. Half a year of this and they march.",
        RebelStage::Protest => "People march. A year of this and some take up arms.",
        RebelStage::Bands => {
            "Small armed groups. From 30 strength they hold land; at 35 it is a rebellion."
        }
        RebelStage::Rebellion => {
            "Rebels run towns. From 55 strength, with enough land, the country divides."
        }
        RebelStage::CivilWar => "Two governments, two armies. One will win, or both will sign.",
    }
}
pub(super) fn anger_word(v: i32) -> &'static str {
    match v {
        ..=9 => "None",
        10..=24 => "Grumbling",
        25..=35 => "Resentful",
        36..=51 => "Angry",
        _ => "Ready to fight",
    }
}
/// The page of all uprisings: at home, abroad, land on its own and the chronicle.
pub(crate) fn page(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let s = &state(world)?.rebels;
    let me = &world.player.0;
    let mut outcome = None;
    theme::section(ui, "At home");
    let mut any = false;
    for r in s.against(me) {
        any = true;
        outcome = card(ui, content, world, r).or(outcome);
        ui.add_space(4.0);
    }
    if !any {
        empty(ui, "dove", "Nobody at home is organising against you.");
    }
    outcome = angry(ui, content, world).or(outcome);
    theme::section(ui, "Abroad");
    let mut abroad: Vec<&RebelRising> = s
        .risings
        .iter()
        .filter(|r| &r.country != me && r.stage >= RebelStage::Protest)
        .collect();
    abroad.sort_by_key(|r| {
        (
            !r.backers.contains_key(&world.player),
            std::cmp::Reverse(r.stage),
            std::cmp::Reverse(r.strength),
        )
    });
    if abroad.is_empty() {
        empty(ui, "globe", "No uprising that the world has heard of.");
    }
    for r in abroad {
        outcome = card(ui, content, world, r).or(outcome);
        ui.add_space(4.0);
    }
    if !s.free.is_empty() {
        theme::section(ui, "Provinces on their own");
        for (p, f) in &s.free {
            outcome = free_row(ui, content, world, p, f).or(outcome);
        }
    }
    if !s.records.is_empty() {
        theme::section(ui, "Chronicle");
        for r in s.records.iter().rev().take(14) {
            record(ui, content, world, r);
        }
    }
    outcome
}
/// Provinces at home by anger, with the way to answer it early.
fn angry(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let s = &state(world)?.rebels;
    let mut list: Vec<(i32, &str)> = state(world)?
        .provinces_of(&world.player.0)
        .filter(|(p, _)| province_profile(p).is_some())
        .map(|(p, _)| (world.province_anger(p), p))
        .filter(|(v, _)| *v >= NOTICED)
        .collect();
    if list.is_empty() {
        return None;
    }
    list.sort_by_key(|(v, p)| (-v, *p));
    let mut outcome = None;
    theme::section(ui, "Anger by province");
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (v, p) in list.into_iter().take(10) {
            let place = world.province_name(content, p);
            let (rect, response) = row(ui, 26.0, &place, false);
            let painter = ui.painter();
            let y = rect.center().y;
            glyph(
                painter,
                Pos2::new(rect.left() + 13.0, y),
                if s.home_rule.contains_key(p) {
                    "bank"
                } else {
                    "fist"
                },
                15.0,
                grade(100 - v, 45, 65),
            );
            let bar = Rect::from_min_max(
                Pos2::new(rect.right() - 128.0, y - 4.0),
                Pos2::new(rect.right() - 40.0, y + 4.0),
            );
            painter.rect_filled(bar, 1.0, INK);
            let mut fill = bar;
            fill.set_width(bar.width() * v as f32 / 100.0);
            painter.rect_filled(fill, 1.0, grade(100 - v, 45, 65));
            // Where people make themselves heard.
            let mark = bar.left() + bar.width() * ANGER_HEARD as f32 / 100.0;
            painter.vline(mark, bar.y_range(), Stroke::new(1.0_f32, PARCHMENT));
            painter.text(
                Pos2::new(rect.right() - 8.0, y),
                Align2::RIGHT_CENTER,
                v,
                bold(13.0),
                PARCHMENT,
            );
            line(
                painter,
                Pos2::new(rect.left() + 28.0, y),
                Align2::LEFT_CENTER,
                &place,
                body(13.5),
                PARCHMENT,
                bar.left() - rect.left() - 36.0,
            );
            let response = response.on_hover_ui(|ui| anger_tip(ui, content, world, p));
            if response.clicked() {
                outcome = Some(Outcome::SelectProvince(p.into()));
            }
        }
    });
    outcome
}
fn anger_tip(ui: &mut Ui, content: &Content, world: &World, province: &str) {
    let parts = world.province_anger_parts(province);
    let goal = parts.iter().map(|(_, v)| v).sum::<i32>().clamp(0, 100);
    let now = world.province_anger(province);
    breakdown(
        ui,
        &format!("Anger in {}", world.province_name(content, province)),
        (
            format!("{now}, heading for {goal}"),
            grade(100 - goal, 45, 65),
        ),
        &cost_lines(&parts),
    );
    note(
        ui,
        format!(
            "It moves about a point a month. From {ANGER_HEARD} people are heard, from {ANGER_MARCH} they march, from {ANGER_ARMS} some may take up arms."
        ),
    );
}
/// Reasons where more is worse.
fn cost_lines(parts: &[(String, i32)]) -> Vec<(String, String, Color32)> {
    parts
        .iter()
        .map(|(l, v)| {
            let v = i64::from(*v);
            (l.clone(), theme::signed(v), sign_color(-v))
        })
        .collect()
}
/// One uprising, framed: how far it has gone, who is winning and why, and the orders.
pub(crate) fn card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    r: &RebelRising,
) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.push_id(r.id, |ui| {
            outcome = head(ui, content, world, r);
            ladder(ui, world, r);
            if r.armed() {
                balance(ui, content, world, r);
                outcome = land(ui, content, world, r).or(outcome.take());
            } else if province_profile(&r.home).is_some() {
                let v = world.province_anger(&r.home);
                theme::meter(
                    ui,
                    v as f32 / 100.0,
                    grade(100 - v, 45, 65),
                    &format!("Anger {v}: {}", anger_word(v)),
                )
                .on_hover_ui(|ui| anger_tip(ui, content, world, &r.home));
            }
            if let Some(m) = r.movement
                && ui
                    .add(egui::Button::new(
                        RichText::new("Show the movement").font(bold(13.0)),
                    ))
                    .on_hover_text(
                        "What this people asks for, and what can be granted without fighting",
                    )
                    .clicked()
            {
                movements::go_to(ui, m);
                outcome = Some(Outcome::Open(crate::Tab::Provinces));
            }
            under_way(ui, world, r);
            backers(ui, content, r);
            ui.add_space(3.0);
            outcome = if r.country == world.player.0 {
                answers(ui, content, world, r)
            } else {
                abroad(ui, content, world, r)
            }
            .or(outcome.take());
        });
    });
    outcome
}
fn head(ui: &mut Ui, content: &Content, world: &World, r: &RebelRising) -> Option<Outcome> {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
    let p = ui.painter();
    let flag = Rect::from_min_size(rect.min + Vec2::new(0.0, 4.0), Vec2::new(40.0, 28.0));
    paint_flag(ui.ctx(), p, flag, &r.country);
    let title = world.rising_name(content, r);
    let left = flag.right() + 10.0;
    let room = rect.right() - left - 26.0;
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
        &format!(
            "They want: {}. Since {}.",
            lower(r.cause.label()),
            (world.rising_since(r).map(|y| y.to_string()))
                .or_else(|| world.rising_before_2000(r.id).map(str::to_owned))
                .unwrap_or_else(|| short_date(r.began))
        ),
        body(13.0),
        MUTED,
        room,
    );
    glyph(
        p,
        Pos2::new(rect.right() - 11.0, rect.center().y),
        stage_icon(r.stage),
        20.0,
        stage_color(r.stage),
    );
    let response = response
        .on_hover_text("Show on the map")
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response
        .clicked()
        .then(|| Outcome::FocusMap(r.home.clone()))
}
fn lower(text: &str) -> String {
    let mut c = text.chars();
    c.next()
        .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}
/// Five steps from grumbling to civil war, the present one lit.
fn ladder(ui: &mut Ui, world: &World, r: &RebelRising) {
    let steps = RebelStage::ALL;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::hover());
    let p = ui.painter();
    let width = rect.width() / steps.len() as f32;
    for (i, s) in steps.iter().enumerate() {
        let cell = Rect::from_min_size(
            rect.min + Vec2::new(i as f32 * width, 0.0),
            Vec2::new(width - 2.0, 5.0),
        );
        let reached = *s <= r.stage;
        p.rect_filled(cell, 1.0, if reached { stage_color(r.stage) } else { LINE });
        let now = *s == r.stage;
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
    // A war older than the campaign reached its stage at some day nobody has entered.
    let since = if world.rising_since(r).is_some() && r.stage_since == r.began {
        String::new()
    } else {
        format!(" since {}", short_date(r.stage_since))
    };
    response.on_hover_text(format!(
        "{}{since}. {}",
        r.stage.label(),
        stage_text(world, r)
    ));
}
/// How fast the rebels gain or lose, and the words for the time it is counted in.
fn pace(world: &World, r: &RebelRising) -> (i32, &'static str) {
    if world.long_war(r) {
        (world.rebel_yearly(r), "a year")
    } else {
        let parts = world.rebel_balance(r);
        (parts.iter().map(|(_, v)| v).sum(), "a month")
    }
}
/// State against rebels, as two armies pushing one bar.
fn balance(ui: &mut Ui, content: &Content, world: &World, r: &RebelRising) {
    let parts = world.rebel_balance(r);
    let (total, time) = pace(world, r);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
    let p = ui.painter();
    let y = rect.top() + 9.0;
    p.text(
        Pos2::new(rect.left(), y),
        Align2::LEFT_CENTER,
        format!("Government {}", 100 - r.strength),
        bold(13.0),
        OURS,
    );
    p.text(
        Pos2::new(rect.right(), y),
        Align2::RIGHT_CENTER,
        format!("Rebels {}", r.strength),
        bold(13.0),
        REBEL,
    );
    p.text(
        Pos2::new(rect.center().x, y),
        Align2::CENTER_CENTER,
        match total {
            0 => "Neither side gains".to_string(),
            v if v > 0 => format!("Rebels +{v} {time}"),
            v => format!("Rebels −{} {time}", -v),
        },
        body(13.0),
        sign_color(-i64::from(total)),
    );
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + 20.0),
        Pos2::new(rect.right(), rect.top() + 33.0),
    );
    let split = bar.right() - bar.width() * r.strength as f32 / 100.0;
    p.rect_filled(
        Rect::from_min_max(bar.min, Pos2::new(split, bar.bottom())),
        1.0,
        OURS.gamma_multiply(0.75),
    );
    p.rect_filled(
        Rect::from_min_max(Pos2::new(split, bar.top()), bar.max),
        1.0,
        REBEL.gamma_multiply(0.85),
    );
    // Separatists leave long before anyone could march on the capital.
    let leaving = r.cause != RebelCause::Power && province_profile(&r.home).is_some();
    let (last, then) = if leaving {
        (REBELS_DIVIDE + 10, "the province may break away")
    } else {
        (REBELS_MARCH, "they march on the capital")
    };
    // Where land is held, where the country divides and where the capital is in reach.
    for at in [REBELS_HOLD, REBELS_DIVIDE, last] {
        p.vline(
            bar.right() - bar.width() * at as f32 / 100.0,
            bar.y_range(),
            Stroke::new(1.0_f32, INK),
        );
    }
    p.rect_stroke(
        bar,
        1.0,
        Stroke::new(1.0_f32, LINE),
        egui::StrokeKind::Outside,
    );
    response.on_hover_ui(|ui| {
        breakdown(
            ui,
            &world.rising_name(content, r),
            (
                format!("Rebels {} {time}", theme::signed(i64::from(total))),
                sign_color(-i64::from(total)),
            ),
            &cost_lines(&parts),
        );
        if world.long_war(r) {
            note(
                ui,
                "Advantages of 1 or less cancel out. Beyond that each point is worth about 1.5 strength a year.",
            );
        } else if state(world).is_some_and(|s| s.nations.contains_key(&id(&r.country)))
            && world.state_collapses(&id(&r.country)) {
            note(ui, "Hardly anybody defends this state any more, so strength moves by the month.");
        }
        if r.movement.is_some() {
            note(
                ui,
                format!("From {REBELS_HOLD} they hold land. From {last}, holding most of {} for more than two years, their provinces may break away.", world.province_name(content, &r.home)),
            );
            return;
        }
        note(
            ui,
            format!("From {REBELS_HOLD} they hold land, from {REBELS_DIVIDE} the country divides, from {last} {then}."),
        );
    });
}
fn land(ui: &mut Ui, content: &Content, world: &World, r: &RebelRising) -> Option<Outcome> {
    let held: Vec<_> = r
        .held
        .iter()
        .filter(|(p, _)| province_profile(p).is_some())
        .collect();
    if held.is_empty() {
        return None;
    }
    let mut outcome = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for (p, v) in held {
            let place = world.province_name(content, p);
            let response = chip(
                ui,
                if *v >= 50 { "flag_banner" } else { "crosshair" },
                &format!("{place} {v}%"),
                if *v >= 50 { REBEL } else { WARN },
            )
            .on_hover_text(format!(
                "Rebels hold {v}% of {place}. Up to 60% of the industry there stands idle."
            ))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.clicked() {
                outcome = Some(Outcome::SelectProvince(p.clone()));
            }
        }
    });
    outcome
}
/// Talks, reforms and an amnesty with the day they end.
fn under_way(ui: &mut Ui, world: &World, r: &RebelRising) {
    let left = |d: CampaignDay| span(days_left(world, d));
    let mut list = vec![];
    if let Some(d) = r.talks {
        let text = match world.talks_chance(r) {
            100.. => format!("Talks: {} left", left(d)),
            chance => format!("Talks: {} left, {chance}% chance of a peace", left(d)),
        };
        list.push(("handshake", text, GOOD));
    }
    if let Some(d) = r.reform.filter(|d| *d > world.day) {
        list.push(("scroll", format!("Reforms: {} left", left(d)), theme::INFO));
    }
    if let Some(d) = r.amnesty.filter(|d| *d > world.day) {
        list.push(("dove", format!("Amnesty: {} left", left(d)), theme::INFO));
    }
    match r.stance {
        RebelStance::Local => {}
        RebelStance::Police => list.push(("shield", "Special police".into(), WARN)),
        RebelStance::Army => list.push(("jeep", "Army in the province".into(), BAD)),
    }
    if list.is_empty() {
        return;
    }
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for (icon, text, color) in list {
            chip(ui, icon, &text, color);
        }
    });
}
/// Foreign hands that are known to be in it.
fn backers(ui: &mut Ui, content: &Content, r: &RebelRising) {
    for side in RebelSide::ALL {
        let known: Vec<String> = r
            .backers_of(*side)
            .filter(|(_, b)| b.known)
            .map(|(id, _)| name_of(content, &id.0))
            .collect();
        if known.is_empty() {
            continue;
        }
        note(
            ui,
            match side {
                RebelSide::Government => {
                    format!("Help for the government from {}.", known.join(", "))
                }
                RebelSide::Rebels => format!("Caught arming the rebels: {}.", known.join(", ")),
            },
        );
    }
}
/// Two orders side by side.
fn pair(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    left: (RebelOrder, &str, &str),
    right: (RebelOrder, &str, &str),
) -> Option<Outcome> {
    let mut outcome = None;
    ui.columns(2, |cells| {
        for (ui, (order, label, icon)) in cells.iter_mut().zip([left, right]) {
            outcome = order_button(ui, content, world, act(order), label, icon).or(outcome.take());
        }
    });
    outcome
}
fn answers(ui: &mut Ui, content: &Content, world: &World, r: &RebelRising) -> Option<Outcome> {
    let rising = r.id;
    let mut outcome = None;
    if r.talks.is_none() {
        outcome = prime_order_button(
            ui,
            content,
            world,
            act(RebelOrder::Talk { rising }),
            if r.cause == RebelCause::Power {
                "Offer a share of power"
            } else {
                "Offer home rule"
            },
            "handshake",
        );
    }
    outcome = pair(
        ui,
        content,
        world,
        (RebelOrder::Reform { rising }, "Reforms", "scroll"),
        (RebelOrder::Amnesty { rising }, "Amnesty", "dove"),
    )
    .or(outcome);
    let hand = |stance| RebelOrder::Handle { rising, stance };
    let (police, army) = (
        (hand(RebelStance::Police), "Send police", "shield"),
        (hand(RebelStance::Army), "Send the army", "jeep"),
    );
    let home = (hand(RebelStance::Local), "Pull them out", "house");
    match r.stance {
        RebelStance::Local => pair(ui, content, world, police, army),
        RebelStance::Police => pair(ui, content, world, army, home),
        RebelStance::Army => pair(ui, content, world, police, home),
    }
    .or(outcome)
}
fn abroad(ui: &mut Ui, content: &Content, world: &World, r: &RebelRising) -> Option<Outcome> {
    if !r.armed() {
        note(ui, "Nobody has taken up arms. There is nobody to help yet.");
        return None;
    }
    let rising = r.id;
    if let Some(b) = r.backers.get(&world.player) {
        ui.horizontal_wrapped(|ui| {
            chip(
                ui,
                "package",
                match b.side {
                    RebelSide::Government => "You help the government",
                    RebelSide::Rebels => "You arm the rebels",
                },
                if b.known { WARN } else { GOOD },
            );
            if b.side == RebelSide::Rebels {
                if b.known {
                    chip(ui, "eye", "The world knows", BAD);
                } else {
                    let parts = world.rebel_exposure(r, &world.player);
                    let chance = world.rebel_exposure_chance(r, &world.player);
                    chip(ui, "eye", &format!("Found out: {chance}% a month"), WARN).on_hover_ui(
                        |ui| {
                            breakdown(
                                ui,
                                "Chance of being found out",
                                (format!("{chance}% a month"), WARN),
                                &cost_lines(&parts),
                            );
                        },
                    );
                }
            }
        });
        return order_button(
            ui,
            content,
            world,
            act(RebelOrder::StopBacking { rising }),
            "Stop the shipments",
            "prohibit",
        );
    }
    let back = |side| RebelOrder::Back { rising, side };
    pair(
        ui,
        content,
        world,
        (back(RebelSide::Government), "Help the government", "bank"),
        (back(RebelSide::Rebels), "Arm the rebels", "fist"),
    )
}
fn free_row(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    province: &str,
    f: &FreeProvince,
) -> Option<Outcome> {
    let mut outcome = None;
    let place = world.province_name(content, province);
    let from = name_of(content, &f.from.0);
    let (rect, response) = row(ui, 26.0, &place, false);
    let p = ui.painter();
    glyph(
        p,
        Pos2::new(rect.left() + 13.0, rect.center().y),
        "flag_banner",
        15.0,
        REBEL,
    );
    line(
        p,
        Pos2::new(rect.left() + 28.0, rect.center().y),
        Align2::LEFT_CENTER,
        &format!(
            "{place}, from {} since {}{}",
            with_articles(&from),
            short_date(f.since),
            if f.recognised { ", recognised" } else { "" }
        ),
        body(13.5),
        PARCHMENT,
        rect.width() - 36.0,
    );
    if response
        .on_hover_text("It governs itself. After many years under a trusted government it may vote to come back.")
        .clicked()
    {
        outcome = Some(Outcome::SelectProvince(province.into()));
    }
    if f.from == world.player && !f.recognised {
        outcome = order_button(
            ui,
            content,
            world,
            act(RebelOrder::Recognise {
                province: province.into(),
            }),
            &format!("Recognise {place}"),
            "seal",
        )
        .or(outcome);
    }
    outcome
}
fn record(ui: &mut Ui, content: &Content, world: &World, r: &RebelRecord) {
    let place = if r.cause == RebelCause::Power {
        name_of(content, &r.country)
    } else {
        world.province_name(content, &r.home)
    };
    ui.horizontal_top(|ui| {
        ui.add_sized(
            [92.0, 18.0],
            egui::Label::new(
                RichText::new(short_date(r.ended))
                    .font(body(13.0))
                    .color(MUTED),
            ),
        );
        let years = match r.since {
            Some(since) => (r.ended.units() / 365).saturating_add_signed(2000 - since),
            None => (r.ended.units() - r.began.units()) / 365,
        };
        ui.add(
            egui::Label::new(
                RichText::new(format!(
                    "{} in {place}. {} after {}.",
                    r.peak.label(),
                    r.ending.label(),
                    match years {
                        0 => "some months".to_string(),
                        1 => "a year".to_string(),
                        n => format!("{n} years"),
                    }
                ))
                .color(PARCHMENT),
            )
            .wrap(),
        );
    });
}
/// Anger, home rule and any uprising, in the panel of one province.
pub(crate) fn province(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    province: &str,
) -> Option<Outcome> {
    let s = &state(world)?.rebels;
    let mut outcome = None;
    if let Some(f) = s.free.get(province) {
        theme::section(ui, "On its own");
        return free_row(ui, content, world, province, f);
    }
    if let Some(r) = s.rising_in(province) {
        theme::section(ui, r.stage.label());
        return card(ui, content, world, r);
    }
    let own = state(world)?.province_holder(province) == Some(world.player.0.as_str());
    let v = world.province_anger(province);
    if v < 10 && !s.home_rule.contains_key(province) {
        return None;
    }
    theme::section(ui, "Anger");
    theme::meter(
        ui,
        v as f32 / 100.0,
        grade(100 - v, 45, 65),
        &format!("Anger {v}: {}", anger_word(v)),
    )
    .on_hover_ui(|ui| anger_tip(ui, content, world, province));
    if let Some(d) = s.home_rule.get(province) {
        chip(
            ui,
            "bank",
            &format!("Home rule since {}", short_date(*d)),
            GOOD,
        );
    } else if own && v >= NOTICED {
        outcome = order_button(
            ui,
            content,
            world,
            act(RebelOrder::GrantHomeRule {
                province: province.into(),
            }),
            "Grant home rule",
            "bank",
        );
    }
    outcome
}
/// The uprising in a smaller state, for its page.
pub(crate) fn regional(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<Outcome> {
    let r = state(world)?.rebels.rising_in(code)?;
    theme::section(ui, r.stage.label());
    card(ui, content, world, r)
}
/// Uprisings worth a number on the tab.
pub(crate) fn count(world: &World) -> usize {
    state(world).map_or(0, |s| s.rebels.against(&world.player.0).count())
}

// ---- Alerts ------------------------------------------------------------------

pub(super) fn alerts(content: &Content, world: &World) -> Vec<alerts::Alert> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let me = &world.player;
    let mut out = vec![];
    for r in &state.rebels.risings {
        let own = r.country == me.0;
        if own && r.talks.is_none() {
            out.push(alerts::Alert {
                icon: stage_icon(r.stage),
                color: stage_color(r.stage),
                title: world.rising_name(content, r),
                text: if r.armed() {
                    let (total, time) = pace(world, r);
                    format!(
                        "Rebel strength {}, {} {time}. {}",
                        r.strength,
                        theme::signed(i64::from(total)),
                        stage_text(world, r)
                    )
                } else {
                    stage_text(world, r).into()
                },
                target: alerts::AlertTarget::Uprisings,
            });
        } else if !own
            && r.stage == RebelStage::CivilWar
            && state
                .minors
                .get(&r.country)
                .is_some_and(|m| m.sphere.as_ref() == Some(me))
            && !r.backers.contains_key(me)
        {
            out.push(alerts::Alert {
                icon: "sword",
                color: WARN,
                title: world.rising_name(content, r),
                text: "It is in your sphere. If the rebels win, most of your influence there goes."
                    .into(),
                target: alerts::AlertTarget::Minor(r.country.clone()),
            });
        }
    }
    out
}

// ---- Map mode ----------------------------------------------------------------

fn anger_color(v: i32) -> Color32 {
    const STOPS: [Color32; 4] = [
        Color32::from_rgb(58, 78, 74),
        Color32::from_rgb(150, 132, 74),
        Color32::from_rgb(196, 110, 56),
        Color32::from_rgb(170, 40, 38),
    ];
    let t = (v as f32 / 70.0).clamp(0.0, 1.0) * 3.0;
    let i = (t as usize).min(2);
    STOPS[i].lerp_to_gamma(STOPS[i + 1], t - i as f32)
}
fn rising_value(r: &RebelRising) -> i32 {
    match r.stage {
        RebelStage::Discontent => 30,
        RebelStage::Protest => 45,
        _ => 70,
    }
}
/// Colours of the provinces of the powers.
pub fn fills(world: &World) -> BTreeMap<&'static str, Color32> {
    province_profiles()
        .iter()
        .map(|p| (p.id.as_str(), anger_color(world.province_anger(&p.id))))
        .collect()
}
pub(super) fn shade(world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    if state.nations.contains_key(&id(code)) {
        let most = state
            .provinces_of(code)
            .map(|(p, _)| world.province_anger(p))
            .max()
            .unwrap_or(0);
        return Some(Shade::plain(anger_color(most)));
    }
    let r = state.rebels.rising_in(code)?;
    Some(Shade {
        fill: anger_color(rising_value(r)),
        stripe: r.armed().then_some(REBEL),
    })
}
pub(super) fn legend() -> Vec<(Color32, String)> {
    let mut out = [65, 48, 30, 15, 0]
        .map(|v| (anger_color(v), format!("{} ({v})", anger_word(v))))
        .to_vec();
    out.push((REBEL, "Stripes: in rebel hands".into()));
    out.push((QUIET, "Smaller states: quiet".into()));
    out
}
pub(super) fn hint(content: &Content, world: &World, code: &str) -> Option<String> {
    let state = state(world)?;
    if let Some(r) = state
        .rebels
        .against(code)
        .max_by_key(|r| (r.stage, r.strength))
    {
        let name = world.rising_name(content, r);
        return Some(if r.armed() {
            format!("{name}: rebel strength {}", r.strength)
        } else {
            name
        });
    }
    state
        .nations
        .contains_key(&id(code))
        .then(|| "No uprising".into())
}
/// Lines for the tooltip of one province on the map.
pub(super) fn map_notes(
    content: &Content,
    world: &World,
    id: &str,
) -> Vec<(&'static str, String, Color32)> {
    let mut out = vec![];
    let Some(state) = state(world) else {
        return out;
    };
    let v = world.province_anger(id);
    if v >= NOTICED {
        out.push((
            "fist",
            format!("Anger {v}: {}", anger_word(v)),
            grade(100 - v, 45, 65),
        ));
    }
    if let Some(r) = state.rebels.rising_in(id) {
        let held = r.held.get(id).copied().unwrap_or(0);
        out.push((
            stage_icon(r.stage),
            if held > 0 {
                format!("{}: rebels hold {held}%", world.rising_name(content, r))
            } else {
                world.rising_name(content, r)
            },
            stage_color(r.stage),
        ));
    }
    if state.rebels.home_rule.contains_key(id) {
        out.push(("bank", "Has home rule".into(), PARCHMENT));
    }
    if state.rebels.free.contains_key(id) {
        out.push(("flag_banner", "Broke away and governs itself".into(), REBEL));
    }
    out
}
