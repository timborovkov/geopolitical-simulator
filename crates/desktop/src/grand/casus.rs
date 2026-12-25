//! Reasons for war, who is afraid of whom, old peace terms, and clashes below war.
use super::alerts::{Alert, AlertTarget};
use super::lens::{QUIET, Shade};
use super::military::thousands;
use super::*;

fn act(order: TheatreOrder) -> StrategyAction {
    StrategyAction::Theatre(order)
}
fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn ground_icon(kind: GroundKind) -> &'static str {
    match kind {
        GroundKind::AllyAttacked => "handshake",
        GroundKind::BrokenTreaty | GroundKind::BrokenPeace => "seal",
        GroundKind::BrokenCeasefire | GroundKind::FrozenConflict => "hourglass",
        GroundKind::BorderIncident => "crosshair",
        GroundKind::ExposedOperation => "detective",
        GroundKind::ForgedEvidence => "scroll",
        GroundKind::EmbassyAffair => "suitcase",
        GroundKind::RefusedDemand => "megaphone",
        GroundKind::ContestedState => "swap",
        GroundKind::CouncilMandate => "gavel",
        GroundKind::ClientRebellion => "crown",
        GroundKind::Liberation => "key",
        GroundKind::LostProvince => "map",
        GroundKind::ClosedStrait => "anchor",
        GroundKind::PreparedCase => "briefcase",
        GroundKind::WeaponsProgramme | GroundKind::NuclearUse => "radioactive",
    }
}
fn weight_word(weight: i32) -> (&'static str, Color32) {
    if weight >= SOUND_CASE {
        ("A sound case", GOOD)
    } else if weight >= THIN_CASE {
        ("An arguable case", WARN)
    } else if weight > 0 {
        ("A thin case", BAD)
    } else {
        ("No case at all", BAD)
    }
}
/// Every reason one government holds against another, with what it allows.
pub fn grounds(ui: &mut Ui, content: &Content, world: &World, other: &CountryId, goal: WarGoal) {
    let me = &world.player;
    let them = name_of(content, &other.0);
    let list = world.war_grounds(content, me, other);
    let case = world.war_case(content, me, other, goal);
    ui.label(
        RichText::new("Grounds for war")
            .font(display(16.0))
            .color(BRASS_BRIGHT),
    );
    let (word, color) = weight_word(case.weight);
    theme::meter(
        ui,
        case.weight as f32 / HEAVIEST_CASE as f32,
        color,
        &format!("{word}: {} of {HEAVIEST_CASE}", case.weight),
    )
    .on_hover_text(
        "The best reason counts in full, every other by half. A sound case lowers infamy, wins allies and keeps the country behind you.",
    );
    for g in &list {
        let fits = g.kind.permits().contains(&goal);
        ground_row(ui, world, g, fits);
    }
    if list.is_empty() {
        note(
            ui,
            format!(
                "Nothing {them} has done would convince anybody. War is still possible, at a price."
            ),
        );
    } else if !case.covers {
        note(ui, "None of these supports the goal you have chosen.");
    }
    let theirs = world.war_grounds(content, other, me);
    if let Some(best) = theirs.first() {
        note(
            ui,
            format!(
                "{them} holds {} against you. Strongest: {} ({}).",
                if theirs.len() == 1 {
                    "one reason".to_string()
                } else {
                    format!("{} reasons", theirs.len())
                },
                best.title,
                best.strength
            ),
        );
    }
}
fn ground_row(ui: &mut Ui, world: &World, g: &WarGround, fits: bool) {
    let (rect, response) = row(ui, 26.0, &g.title, false);
    let p = ui.painter();
    let y = rect.center().y;
    let color = if fits { BRASS_BRIGHT } else { MUTED };
    glyph(
        p,
        Pos2::new(rect.left() + 14.0, y),
        ground_icon(g.kind),
        15.0,
        color,
    );
    let value = p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        g.strength,
        bold(13.0),
        color,
    );
    line(
        p,
        Pos2::new(rect.left() + 28.0, y),
        Align2::LEFT_CENTER,
        &g.title,
        body(13.5),
        PARCHMENT,
        value.left() - rect.left() - 34.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(
            RichText::new(&g.title)
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, g.kind.about());
        let goals: Vec<_> = g.kind.permits().iter().map(|x| x.label()).collect();
        note(ui, format!("Supports: {}.", goals.join(", ")));
        note(
            ui,
            match g.until {
                Some(until) => format!(
                    "Fades with time and is forgotten in {}.",
                    span(days_left(world, until))
                ),
                None => "Lasts as long as the situation does.".into(),
            },
        );
    });
}
/// Who is afraid of a power, and what an attack would add.
pub fn alarm_forecast(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
    goal: WarGoal,
) {
    let me = &world.player;
    let case = world.war_case(content, me, other, goal);
    let mut shares = world.attack_alarm_forecast(content, me, other, &case);
    shares.retain(|s| s.observer != *other && s.rise > 0);
    shares.sort_by_key(|s| (-(s.now + s.rise), s.observer.clone()));
    if shares.is_empty() {
        return;
    }
    ui.label(
        RichText::new("Who this would alarm")
            .font(display(16.0))
            .color(BRASS_BRIGHT),
    );
    for s in shares.iter().take(5) {
        alarm_row(ui, content, &s.observer, s.now, s.rise, &s.reasons);
    }
    note(
        ui,
        format!("From {ALARM_ACTS} a government looks for partners against you."),
    );
}
fn alarm_row(
    ui: &mut Ui,
    content: &Content,
    observer: &CountryId,
    now: i32,
    rise: i32,
    reasons: &[(String, i32)],
) {
    let name = name_of(content, &observer.0);
    let (rect, response) = row(ui, 24.0, &name, false);
    let p = ui.painter();
    let y = rect.center().y;
    paint_flag(
        ui.ctx(),
        p,
        Rect::from_center_size(Pos2::new(rect.left() + 16.0, y), Vec2::new(20.0, 15.0)),
        &observer.0,
    );
    let after = (now + rise).min(100);
    let text = if rise > 0 {
        format!("{now} → {after}")
    } else {
        now.to_string()
    };
    let value = p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        text,
        bold(13.0),
        alarm_color(after),
    );
    line(
        p,
        Pos2::new(rect.left() + 32.0, y),
        Align2::LEFT_CENTER,
        &name,
        body(13.5),
        PARCHMENT,
        value.left() - rect.left() - 38.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(RichText::new(&name).font(display(16.0)).color(BRASS_BRIGHT));
        for (label, v) in reasons {
            note(ui, format!("{label}: {}", theme::signed(i64::from(*v))));
        }
    });
}
/// How the two governments fear each other today.
pub fn standing_alarm(ui: &mut Ui, content: &Content, world: &World, other: &CountryId) {
    let me = &world.player;
    let them = name_of(content, &other.0);
    for (observer, subject, text) in [
        (other, me, format!("{them} is alarmed by you")),
        (me, other, format!("Your country is alarmed by {them}")),
    ] {
        let Some(a) = world
            .alarm_record(observer, subject)
            .filter(|a| a.level >= ALARM_NOTED)
        else {
            continue;
        };
        chip(
            ui,
            "warning",
            &format!("{text}: {}", a.level),
            alarm_color(a.level),
        )
        .on_hover_ui(|ui| {
            for n in &a.notes {
                note(
                    ui,
                    format!("{}: {}", n.reason, theme::signed(i64::from(n.amount))),
                );
            }
            note(ui, "Fades slowly while nothing more is taken.");
        });
    }
}
/// Old peace terms and an unfinished war between the player and another power.
pub fn old_peace(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    if let Some(f) = world.frozen_between(me, other) {
        note(
            ui,
            format!(
                "The war of {} never ended in a peace. Clashes along the line are common, and either side may say the war simply goes on.",
                theme::long_date(f.since)
            ),
        );
        outcome = order_button(
            ui,
            content,
            world,
            act(TheatreOrder::SignPeace {
                with: other.clone(),
            }),
            "Sign a final peace",
            "signature",
        );
    }
    for c in world
        .clauses_of(me)
        .filter(|c| &c.holder == other || &c.bound == other)
    {
        let ours = &c.bound == me;
        note(
            ui,
            format!(
                "{}: {} until {}.",
                world.clause_name(content, c),
                if ours {
                    "you are bound"
                } else {
                    "they are bound"
                },
                theme::long_date(c.until)
            ),
        );
        if ours {
            outcome = confirm_order_button(
                ui,
                content,
                world,
                act(TheatreOrder::BreakClause { clause: c.id }),
                "Stop keeping it",
                "close",
                "They gain strong grounds for war, and others will trust you less.",
            )
            .or(outcome);
        }
    }
    outcome
}
/// A blow without a declaration of war.
pub fn strikes(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
) -> Option<Outcome> {
    let risk = world.clash_risk(content, &world.player, other);
    let total: i32 = risk.iter().map(|r| r.1).sum();
    if total > 0 {
        chip(
            ui,
            "crosshair",
            &format!("Chance of a clash: {}% a month", tenths(total.min(80))),
            WARN,
        )
        .on_hover_ui(|ui| {
            for (label, v) in &risk {
                note(
                    ui,
                    format!(
                        "{label}: {}{}%",
                        if *v < 0 { "−" } else { "+" },
                        tenths(v.abs())
                    ),
                );
            }
        });
    }
    let mut outcome = None;
    let kinds = [
        (ClashKind::Border, "Raid the border", "crosshair"),
        (ClashKind::Air, "Strike from the air", "airplane"),
        (ClashKind::Sea, "Attack at sea", "anchor"),
    ];
    let columns = action_columns(ui);
    grid(ui, &kinds, columns, |ui, (kind, label, icon)| {
        let pressed = confirm_order_button(
            ui,
            content,
            world,
            act(TheatreOrder::Strike {
                target: other.clone(),
                kind: *kind,
            }),
            label,
            icon,
            "Shots will be fired and people will die. It can grow into a war.",
        );
        outcome = pressed.or(outcome.take());
    });
    outcome
}
/// Thousandths as a percentage with one decimal.
fn tenths(v: i32) -> String {
    format!("{}.{}", v / 10, v % 10)
}

// ---- Clashes waiting for an answer -------------------------------------------

pub fn clash_title(content: &Content, world: &World, c: &Skirmish) -> String {
    sim_core::with_articles(&format!(
        "{} with {}",
        c.kind.label(),
        name_of(content, &c.other(&world.player).0)
    ))
}
/// The story, every answer with its odds, and what silence means.
pub fn clash_terms(ui: &mut Ui, content: &Content, world: &World, c: &Skirmish) -> Option<Outcome> {
    let them = name_of(content, &c.other(&world.player).0);
    let dead: i64 = c.losses.iter().sum();
    let place = name_of(content, &c.place);
    note(
        ui,
        sim_core::with_articles(&if c.round > 1 {
            format!(
                "{them} has struck again near {place}. {} dead so far, and the generals want an answer.",
                thousands(dead)
            )
        } else if c.began == world.player {
            format!("Our forces fired first near {place}, and {them} has answered. {dead} dead.")
        } else {
            format!("Forces of {them} opened fire near {place}. {dead} dead. What now?")
        }),
    );
    let mut outcome = None;
    for (answer, icon) in [
        (ClashAnswer::StrikeBack, "fire"),
        (ClashAnswer::Hold, "shield"),
        (ClashAnswer::Hotline, "megaphone"),
    ] {
        let action = act(TheatreOrder::AnswerClash {
            clash: c.id,
            answer,
        });
        let quote = world.strategy_quote(content, &world.player, &action);
        ui.add_space(3.0);
        if order_response(ui, answer.label(), icon, &quote, Tone::Plain).clicked() {
            outcome = Some(Outcome::Order(action));
        }
        match &quote {
            Ok(q) => note(ui, q.lines.join(". ") + "."),
            Err(reason) => note(ui, reason),
        }
    }
    ui.add_space(3.0);
    note(
        ui,
        format!(
            "If you do not decide by {}, your forces hold the line.",
            short_date(c.expires)
        ),
    );
    outcome
}

// ---- Alerts --------------------------------------------------------------------

pub fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let mut found = vec![];
    let Some(state) = state(world) else {
        return found;
    };
    let me = &world.player;
    if let Some(c) = state.theatre.skirmishes.first() {
        found.push(Alert {
            icon: "crosshair",
            color: BAD,
            title: clash_title(content, world, c),
            text: format!("{} left to answer.", span(days_left(world, c.expires))),
            target: AlertTarget::Decisions,
        });
    }
    for war in state.wars_of(me).filter(|w| w.leads(me)) {
        if let Some(c) = world.ceasefire(war.id)
            && days_left(world, c.until) <= RENEWAL_NOTICE + 10
        {
            found.push(Alert {
                icon: "hourglass",
                color: WARN,
                title: "A ceasefire is running out".into(),
                text: format!(
                    "{}: {} left. Renew it, make peace, or be ready.",
                    war_name(content, war),
                    span(days_left(world, c.until))
                ),
                target: AlertTarget::Military,
            });
        }
    }
    found
}

// ---- Map mode ------------------------------------------------------------------

fn alarm_color(level: i32) -> Color32 {
    let t = level as f32 / 60.0;
    if t < 0.5 {
        GOOD.lerp_to_gamma(WARN, t.max(0.0) * 2.0)
    } else {
        WARN.lerp_to_gamma(BAD, (t * 2.0 - 1.0).min(1.0))
    }
}
/// The map shows who fears the player's own government.
pub fn shade(world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    let who = id(code);
    if who == world.player {
        return Some(Shade::plain(INFO));
    }
    if !state.nations.contains_key(&who) {
        return None;
    }
    let fill = alarm_color(world.alarm(&who, &world.player)).lerp_to_gamma(QUIET, 0.2);
    Some(Shade::plain(fill))
}
pub fn legend() -> Vec<(Color32, String)> {
    vec![
        (INFO, "You".into()),
        (alarm_color(0), "Not alarmed by you".into()),
        (alarm_color(20), "Uneasy (20)".into()),
        (
            alarm_color(ALARM_ACTS),
            format!("Looks for partners ({ALARM_ACTS})"),
        ),
        (alarm_color(60), "Afraid (60)".into()),
    ]
}
pub fn hint(world: &World, code: &str) -> Option<String> {
    let who = id(code);
    state(world)?.nations.get(&who)?;
    if who == world.player {
        return None;
    }
    let level = world.alarm(&who, &world.player);
    let last = world
        .alarm_record(&who, &world.player)
        .and_then(|a| a.notes.last())
        .map(|n| format!(". {}", n.reason))
        .unwrap_or_default();
    Some(format!("Alarm at your conduct {level}{last}"))
}
#[cfg(test)]
mod tests;
