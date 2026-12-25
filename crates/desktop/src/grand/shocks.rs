//! Disasters, epidemics and climate: what is happening, what protects the country and
//! what it can do for others. Also the two map modes, alerts and the lines on a province.
use super::lens::{Lens, QUIET, Shade};
use super::*;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

const ROWS: usize = 8;

fn act(order: ShockOrder) -> StrategyAction {
    StrategyAction::Shock(order)
}
fn risk_color(grade: i32) -> Color32 {
    [
        Color32::from_rgb(52, 62, 80),
        Color32::from_rgb(74, 104, 108),
        Color32::from_rgb(176, 156, 84),
        Color32::from_rgb(214, 116, 62),
        Color32::from_rgb(206, 58, 62),
    ][grade.clamp(0, 4) as usize]
}
fn size_color(size: u8) -> Color32 {
    match size {
        ..=2 => MUTED,
        3 => WARN,
        _ => BAD,
    }
}
/// A label on the left and its value on the right.
fn fact(ui: &mut Ui, label: &str, value: &str, color: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 19.0), Sense::hover());
    let p = ui.painter();
    let words = p.layout_no_wrap(value.to_owned(), bold(13.5), color);
    let width = words.size().x;
    let y = rect.center().y;
    p.galley(
        Pos2::new(rect.right() - width, y - words.size().y / 2.0),
        words,
        color,
    );
    line(
        p,
        Pos2::new(rect.left(), y),
        Align2::LEFT_CENTER,
        label,
        body(13.5),
        PARCHMENT,
        rect.width() - width - 10.0,
    );
    response
}
/// One event: icon, what and where, what it did.
fn event_row(ui: &mut Ui, icon: &str, color: Color32, title: &str, text: &str) -> Response {
    let (rect, response) = row(ui, 40.0, title, false);
    let p = ui.painter();
    glyph(
        p,
        Pos2::new(rect.left() + 16.0, rect.center().y),
        icon,
        17.0,
        color,
    );
    let left = rect.left() + 33.0;
    let room = rect.right() - left - 6.0;
    line(
        p,
        Pos2::new(left, rect.top() + 12.0),
        Align2::LEFT_CENTER,
        title,
        bold(13.5),
        PARCHMENT,
        room,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 28.0),
        Align2::LEFT_CENTER,
        text,
        body(12.5),
        MUTED,
        room,
    );
    response
}
fn toll(d: &Disaster) -> String {
    let mut parts = vec![];
    if d.hazard == Hazard::Drought {
        parts.push(format!("{}% of the harvest lost", d.loss / 10));
    } else if d.loss >= 10 {
        parts.push(format!("{} of damage", money_text(d.loss)));
    }
    if d.dead > 0 {
        parts.push(format!("{} dead", count_text(d.dead)));
    }
    if d.homeless >= 1000 {
        parts.push(format!("{} homeless", count_text(d.homeless)));
    }
    if parts.is_empty() {
        return "little damage".into();
    }
    parts.join(", ")
}
fn disaster_line(ui: &mut Ui, content: &Content, world: &World, d: &Disaster) -> Option<Outcome> {
    let title = with_articles(&format!(
        "{} in {}",
        d.hazard.label(),
        world.disaster_place(content, d)
    ));
    let when = if d.over.is_none() {
        "still going on".into()
    } else {
        short_date(d.day)
    };
    let response = event_row(
        ui,
        d.hazard.icon(),
        size_color(d.size),
        &title,
        &format!("{when}: {}", toll(d)),
    )
    .on_hover_ui(|ui| {
        ui.label(
            RichText::new(&title)
                .font(display(17.0))
                .color(BRASS_BRIGHT),
        );
        fact(ui, "Size", d.size_word(), size_color(d.size));
        fact(
            ui,
            main_safeguard(d.hazard).label(),
            &format!("{}%", d.ready / 10),
            theme::grade(d.ready, 250, 600),
        );
        if let Some(a) = d.answer {
            fact(ui, "Answer", a.label(), PARCHMENT);
        }
        if !d.helpers.is_empty() {
            let names: Vec<String> = d.helpers.iter().map(|c| name_of(content, &c.0)).collect();
            note(ui, format!("Help came from {}.", names.join(", ")));
        }
    });
    response.clicked().then(|| {
        if province_profile(&d.province).is_some() {
            Outcome::SelectProvince(d.province.clone())
        } else {
            Outcome::SelectMinor(d.province.clone())
        }
    })
}
/// The page: today, protection, epidemics, climate, abroad and the risks at home.
pub(crate) fn page(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let s = &state(world)?.shocks;
    let me = &world.player;
    let mut outcome = None;
    theme::section(ui, "At home");
    let own: Vec<&Disaster> = (world.known_disasters(me).into_iter())
        .filter(|d| d.holder == me.0 && (d.size >= 2 || d.over.is_none()))
        .take(5)
        .collect();
    let homeless = world.homeless_in(me);
    if homeless >= 1000 {
        fact(ui, "People without a home", &count_text(homeless), WARN);
    }
    let lost = world.protection(me).harvest;
    if lost >= 20 {
        fact(ui, "Harvest missing", &format!("{}%", lost / 10), BAD);
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for d in &own {
            outcome = disaster_line(ui, content, world, d).or(outcome.take());
        }
    });
    if own.is_empty() {
        empty(ui, "leaf", "No disaster at home lately.");
    }
    // An epidemic at home cannot wait below the long table of protection.
    let ill = (s.outbreaks.iter())
        .any(|o| o.over.is_none() && o.lands.get(&me.0).is_some_and(|l| l.known));
    if ill {
        outcome = epidemics(ui, content, world).or(outcome);
    }
    outcome = protection(ui, content, world).or(outcome);
    if !ill {
        outcome = epidemics(ui, content, world).or(outcome);
    }
    outcome = climate(ui, content, world).or(outcome);
    theme::section(ui, "Abroad");
    let abroad: Vec<&Disaster> = (world.known_disasters(me).into_iter())
        .filter(|d| d.holder != me.0 && d.size >= 4)
        .take(ROWS)
        .collect();
    if abroad.is_empty() {
        empty(ui, "globe", "No large disaster abroad lately.");
    }
    for d in abroad {
        outcome = disaster_line(ui, content, world, d).or(outcome);
        outcome = help(ui, content, world, d).or(outcome);
    }
    outcome = risks(ui, content, world).or(outcome);
    if s.outbreaks.is_empty() && s.disasters.is_empty() {
        note(
            ui,
            "Nothing has happened yet. Protection takes years to build.",
        );
    }
    outcome
}
/// The button for sending help, while it is wanted.
fn help(ui: &mut Ui, content: &Content, world: &World, d: &Disaster) -> Option<Outcome> {
    if d.appeal.is_none() || d.helpers.contains(&world.player) {
        return None;
    }
    let order = act(ShockOrder::SendRelief { disaster: d.id });
    world.strategy_quote(content, &world.player, &order).ok()?;
    order_button(ui, content, world, order, "Send help", "hand_heart")
}
/// Help for a smaller state, on its page.
pub(crate) fn regional(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<Outcome> {
    let known = world.known_disasters(&world.player);
    let d = known
        .into_iter()
        .find(|d| d.holder == code && d.appeal.is_some())?;
    let order = act(ShockOrder::SendRelief { disaster: d.id });
    world.strategy_quote(content, &world.player, &order).ok()?;
    theme::section(ui, d.hazard.label());
    let outcome = disaster_line(ui, content, world, d);
    help(ui, content, world, d).or(outcome)
}
fn protection(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let p = world.protection(me);
    let mut outcome = None;
    theme::section(ui, "Protection");
    note(
        ui,
        "Paid for every year and built up over many. It saves lives and money when something happens.",
    );
    let grip = world.protection_grip(me);
    fact(
        ui,
        "Delivered by the state",
        &format!("{grip}% of what is paid for"),
        theme::grade(grip, 50, 75),
    )
    .on_hover_text("Officials, courts and honesty decide how much arrives. See the constitution.");
    for s in Safeguard::ALL {
        let i = *s as usize;
        let works = world.protection_of(&me.0, *s);
        ui.add_space(5.0);
        let yearly = |level: u8| world.guard_price(content, me, *s, level);
        guard_title(ui, *s, yearly(p.level[i])).on_hover_text(s.about());
        theme::meter(
            ui,
            works as f32 / 1000.0,
            theme::grade(works, 250, 600),
            &format!("Works at {}%", works / 10),
        )
        .on_hover_text(s.about());
        note(ui, guard_words(world.guard_effect(&me.0, *s), *s));
        outcome = guard_levels(ui, content, world, *s, p.level[i]).or(outcome);
    }
    outcome
}
/// Icon and name of a protection, and what it costs a year at the right.
fn guard_title(ui: &mut Ui, what: Safeguard, yearly: i64) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    glyph(
        p,
        Pos2::new(rect.left() + 8.0, y),
        what.icon(),
        16.0,
        theme::ECONOMY,
    );
    let cost = format!("{} a year", money(yearly));
    let words = p.layout_no_wrap(cost.clone(), body(13.0), MUTED);
    let width = words.size().x;
    p.galley(
        Pos2::new(rect.right() - width, y - words.size().y / 2.0),
        words,
        MUTED,
    );
    line(
        p,
        Pos2::new(rect.left() + 24.0, y),
        Align2::LEFT_CENTER,
        what.label(),
        bold(14.0),
        PARCHMENT,
        rect.width() - width - 34.0,
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Label,
            true,
            format!("{}: {cost}", what.label()),
        )
    });
    response
}
/// What a protection does against the danger that matters most in this country.
fn guard_words((hazard, [now, full]): (Option<Hazard>, [i32; 2]), what: Safeguard) -> String {
    let rest = format!("{now}% now, up to {full}%");
    match (what, hazard) {
        (Safeguard::Clinics, _) => {
            format!("Prevents infections while patients are few: {rest}.")
        }
        (Safeguard::Stores, _) => format!("Replaces harvest lost to drought: {rest}."),
        (_, None) => "Your country has no danger that this helps against.".into(),
        (_, Some(h)) => format!(
            "Prevents deaths in {}: {rest}.",
            match h {
                Hazard::Quake => "earthquakes",
                Hazard::Wave => "tsunamis",
                Hazard::Storm => "storms",
                Hazard::Flood => "floods",
                Hazard::Heat => "heat waves",
                Hazard::Fire => "wildfires",
                Hazard::Volcano => "eruptions",
                Hazard::Drought => "droughts",
            }
        ),
    }
}
/// The levels side by side, each with its price at once and a year.
fn guard_levels(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    what: Safeguard,
    now: u8,
) -> Option<Outcome> {
    let mut outcome = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.columns(usize::from(GUARD_LEVELS) + 1, |cells| {
            for (level, ui) in (0..=GUARD_LEVELS).zip(cells) {
                let label = GUARD_WORDS[usize::from(level)];
                let action = act(ShockOrder::Protect { what, level });
                let quote = world.strategy_quote(content, &world.player, &action);
                let chosen = level == now;
                let live = quote.is_ok() && !chosen;
                // Money and influence due with the order; the influence has its own sign.
                let (once, sway) = match &quote {
                    _ if chosen => ("In force".to_string(), 0),
                    Ok(q) if q.cash.0 != 0 => (format!("{} + ", money(q.cash.0)), q.influence),
                    Ok(q) => (String::new(), q.influence),
                    Err(_) => ("Not possible".to_string(), 0),
                };
                let once = if sway > 0 {
                    format!("{once}{sway}")
                } else {
                    once
                };
                let yearly = match world.guard_price(content, &world.player, what, level) {
                    0 => "Nothing a year".to_string(),
                    v => format!("{} a year", money(v)),
                };
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 54.0),
                    if live { Sense::click() } else { Sense::hover() },
                );
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::WidgetType::RadioButton, live, chosen, label)
                });
                let p = ui.painter();
                let state = material::State::of(&response, live).on(chosen);
                let (ink, _) = material::button(p, rect, material::Tone::Plain, state);
                let soft = if chosen { ink } else { MUTED };
                for (text, y, size, color, sign) in [
                    (label, 12.0, 13.0, ink, 0.0),
                    (&once, 28.0, 11.5, soft, if sway > 0 { 14.0 } else { 0.0 }),
                    (&yearly, 42.0, 11.5, soft, 0.0),
                ] {
                    let room = rect.width() - 8.0 - sign;
                    let font = if y < 20.0 { bold(size) } else { body(size) };
                    let font = snug(p, text, font, 9.5, room);
                    let words = fit(p, text, font, color, room);
                    let left = rect.center().x - (words.size().x + sign) / 2.0;
                    let y = rect.top() + y;
                    if sign > 0.0 {
                        let at = Pos2::new(left + words.size().x + 8.0, y);
                        glyph(p, at, INFLUENCE_ICON, 11.0, INFLUENCE_COLOR);
                    }
                    p.galley(Pos2::new(left, y - words.size().y / 2.0), words, color);
                }
                let response = response.on_hover_ui(|ui| {
                    if chosen {
                        ui.label(RichText::new(label).font(display(17.0)).color(BRASS_BRIGHT));
                        note(ui, "Current setting.");
                    } else {
                        quote_tooltip(ui, label, &quote);
                    }
                });
                if response.clicked() {
                    outcome = Some(Outcome::Order(action));
                }
            }
        });
    });
    outcome
}
fn epidemics(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    theme::section(ui, "Epidemics");
    let list: Vec<&Outbreak> = (world.known_outbreaks(me).into_iter())
        .filter(|o| o.over.is_none())
        .collect();
    if list.is_empty() {
        empty(ui, "medic", "No outbreak that doctors know of.");
    }
    let mut here = false;
    for o in list {
        theme::card(ui, |ui| {
            fact(ui, &o.name, o.reach(), BRASS_BRIGHT);
            note(
                ui,
                format!(
                    "{}. {}. {}.",
                    o.catching_word(),
                    o.deadly_word(),
                    o.way.label()
                ),
            );
            fact(
                ui,
                "Countries reached",
                &o.known_in().max(1).to_string(),
                PARCHMENT,
            );
            fact(ui, "Deaths in the world", &count_text(o.dead()), PARCHMENT);
            if let Some(l) = o.lands.get(&me.0).filter(|l| l.known) {
                here = true;
                fact(
                    ui,
                    "Deaths at home",
                    &count_text(l.dead),
                    if l.dead > 0 { BAD } else { GOOD },
                );
                fact(
                    ui,
                    "Deaths last week",
                    &count_text(l.week),
                    if l.week > 0 { BAD } else { GOOD },
                );
                if l.jabs > 0 {
                    fact(ui, "Vaccinated", &format!("{}%", l.jabs / 10), GOOD);
                }
                if l.hidden {
                    let order = act(ShockOrder::Disclose { outbreak: o.id });
                    outcome =
                        order_button(ui, content, world, order, "Tell the world", "megaphone")
                            .or(outcome.take());
                }
            }
            theme::meter(
                ui,
                o.vaccine as f32 / 1000.0,
                theme::SCIENCE,
                &if o.vaccine >= 1000 {
                    "Vaccine ready".to_string()
                } else {
                    format!("Vaccine {}%", o.vaccine / 10)
                },
            );
        });
    }
    let p = world.protection(me);
    if here || p.curb != Curb::None {
        ui.label(
            RichText::new("Rules of daily life")
                .font(bold(14.0))
                .color(PARCHMENT),
        );
        outcome = order_choice(
            ui,
            content,
            world,
            [
                (Curb::None, "None", "prohibit"),
                (Curb::Advice, "Advice", "megaphone"),
                (Curb::Restrict, "Restrict", "users"),
                (Curb::Lockdown, "Lockdown", "lock"),
            ]
            .into_iter()
            .map(|(curb, label, icon)| {
                (
                    act(ShockOrder::SetCurb { curb }),
                    label,
                    icon,
                    p.curb == curb,
                )
            })
            .collect(),
        )
        .or(outcome);
        if p.curb >= Curb::Restrict {
            fact(
                ui,
                "Months under these rules",
                &p.weary.to_string(),
                theme::grade(-p.weary, -8, -4),
            );
        }
    }
    order_button(
        ui,
        content,
        world,
        act(ShockOrder::ShareVaccines { share: !p.shares }),
        if p.shares {
            "Keep vaccines for your own people"
        } else {
            "Share vaccines with every country"
        },
        "flask",
    )
    .or(outcome)
}
fn climate(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    theme::section(ui, "Climate");
    let warm = world.warming_permille();
    fact(
        ui,
        "Warming since 2000",
        &format!("{}.{:02} °C", warm / 1000, warm % 1000 / 10),
        theme::grade(-(warm as i32), -800, -250),
    )
    .on_hover_text(
        "Heat, drought, fires, floods and strong storms become more frequent as the world warms.",
    );
    let smoke = world.world_smoke() / 10;
    fact(
        ui,
        "Emissions of the world",
        &format!("{smoke}% of 2000"),
        theme::grade(-(smoke as i32), -120, -90),
    );
    let will = world.carbon_will(me);
    let sum: i32 = will.iter().map(|(_, v)| v).sum();
    let word = match sum {
        ..=0 => "Few ask for limits",
        1..=14 => "Some ask for limits",
        _ => "Many ask for limits",
    };
    fact(ui, "Mood in the country", word, PARCHMENT).on_hover_ui(|ui| {
        note(
            ui,
            "What speaks for a further step, and against it. Other governments weigh the same.",
        );
        for (label, v) in will.iter().filter(|(_, v)| *v != 0) {
            fact(ui, label, &format!("{v:+}"), theme::grade(*v, 0, 1));
        }
    });
    let level = world.carbon_level(me);
    if world.carbon_floor(me) > 0 {
        note(
            ui,
            "A climate treaty binds you to at least the first level.",
        );
    }
    order_choice(
        ui,
        content,
        world,
        [
            ("No limits", "factory"),
            ("Standards", "scroll"),
            ("Carbon price", "coins"),
            ("Strict", "leaf"),
        ]
        .into_iter()
        .zip(0..)
        .map(|((label, icon), n)| {
            (
                act(ShockOrder::Carbon { level: n }),
                label,
                icon,
                n == level,
            )
        })
        .collect(),
    )
}
/// Own provinces with the highest risks.
fn risks(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let mut list: Vec<(i32, String)> = state(world)?
        .provinces_of(&world.player.0)
        .map(|(id, _)| (worst_hazards(id).iter().map(|w| w.1 * w.1).sum(), id.into()))
        .filter(|r: &(i32, String)| r.0 > 0)
        .collect();
    list.sort_by_key(|r| (-r.0, r.1.clone()));
    if list.is_empty() {
        return None;
    }
    let mut outcome = None;
    theme::section(ui, "Risks at home");
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (_, id) in list.into_iter().take(ROWS) {
            let worst = worst_hazards(&id);
            let name = world.province_name(content, &id);
            let (rect, response) = row(ui, 26.0, &name, false);
            let p = ui.painter();
            let y = rect.center().y;
            let mut right = rect.right() - 6.0;
            for (h, grade) in worst.iter().rev() {
                let words = p.layout_no_wrap(h.label().into(), body(12.5), MUTED);
                right -= words.size().x;
                p.galley(Pos2::new(right, y - words.size().y / 2.0), words, MUTED);
                right -= 13.0;
                glyph(p, Pos2::new(right, y), h.icon(), 14.0, risk_color(*grade));
                right -= 16.0;
            }
            line(
                p,
                Pos2::new(rect.left() + 8.0, y),
                Align2::LEFT_CENTER,
                &name,
                bold(13.5),
                PARCHMENT,
                right - rect.left() - 12.0,
            );
            if response.on_hover_ui(|ui| risk_list(ui, &worst)).clicked() {
                outcome = Some(Outcome::SelectProvince(id));
            }
        }
    });
    outcome
}
fn risk_list(ui: &mut Ui, worst: &[(Hazard, i32)]) {
    for (h, grade) in worst {
        fact(
            ui,
            h.label(),
            RISK_WORDS[*grade as usize],
            risk_color(*grade),
        );
    }
}
/// Risks and unrepaired damage on the page of a province.
pub(crate) fn province(ui: &mut Ui, world: &World, id: &str) {
    let Some(state) = state(world) else {
        return;
    };
    let w = state.shocks.wound(id);
    let worst = worst_hazards(id);
    if worst.is_empty() && w.homeless == 0 && w.wreck == 0 {
        return;
    }
    theme::section(ui, "Natural risks");
    risk_list(ui, &worst);
    if w.homeless >= 100 {
        fact(ui, "Without a home", &count_text(w.homeless), WARN);
    }
    if w.wreck >= 10 {
        fact(ui, "Industry in ruins", &format!("{}%", w.wreck / 10), BAD);
    }
}
pub(crate) fn map_notes(world: &World, id: &str) -> Vec<(&'static str, String, Color32)> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let w = state.shocks.wound(id);
    let mut out = vec![];
    if w.homeless >= 5000 {
        out.push((
            "house",
            format!("{} without a home", count_text(w.homeless)),
            WARN,
        ));
    }
    if w.dry >= 100 {
        out.push((
            "grains",
            format!("Drought: {}% of the harvest", w.dry / 10),
            WARN,
        ));
    }
    out
}

// ---- Alerts ------------------------------------------------------------------

pub(super) fn alerts(content: &Content, world: &World) -> Vec<alerts::Alert> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let me = &world.player;
    let mut out = vec![];
    let mut add = |icon, color, title, text| {
        out.push(alerts::Alert {
            icon,
            color,
            title,
            text,
            target: alerts::AlertTarget::Shocks,
        });
    };
    for o in state.shocks.outbreaks.iter().filter(|o| o.over.is_none()) {
        if let Some(l) = o.lands.get(&me.0).filter(|l| l.known && l.week > 0) {
            add(
                "medic",
                BAD,
                format!("Epidemic: {}", o.name),
                format!(
                    "{} people died last week, {} so far.",
                    count_text(l.week),
                    count_text(l.dead)
                ),
            );
        }
    }
    let lost = world.protection(me).harvest;
    if lost >= 80 {
        add(
            "grains",
            WARN,
            "Drought".into(),
            format!(
                "{}% of the harvest is missing. Stores and imports fill the gap.",
                lost / 10
            ),
        );
    }
    // Friends in need: large, recent, and known well enough to matter.
    let friend = state.shocks.disasters.iter().rev().find(|d| {
        let to = id(&d.holder);
        d.appeal.is_some()
            && d.size >= 4
            && !d.helpers.contains(me)
            && world.day.units() - d.day.units() <= 60
            && if state.nations.contains_key(&to) {
                state.opinion(me, &to) >= 30
            } else {
                (state.minors.get(&d.holder)).is_some_and(|m| m.sphere.as_ref() == Some(me))
            }
    });
    if let Some(d) = friend {
        add(
            "hand_heart",
            INFO,
            format!("{} asks for help", name_of(content, &d.holder)),
            format!("{}: {}.", d.hazard.label(), toll(d)),
        );
    }
    out
}

// ---- Map ---------------------------------------------------------------------

/// The outbreak a map can show: known, still running and with most deaths.
fn shown(world: &World) -> Option<&Outbreak> {
    (world.known_outbreaks(&world.player).into_iter())
        .filter(|o| o.over.is_none())
        .max_by_key(|o| (o.dead(), o.id))
}
fn highest(id: &str) -> i32 {
    worst_hazards(id).first().map_or(0, |w| w.1)
}
/// Thousand-millionths who fell ill this week as a step of the scale.
fn ill_grade(now: i64) -> i32 {
    match now {
        ..=0 => 0,
        1..=20_000 => 1,
        20_001..=300_000 => 2,
        300_001..=3_000_000 => 3,
        _ => 4,
    }
}
fn sick_color(o: &Outbreak, holder: &str, id: &str) -> Color32 {
    // Nobody can map what a government does not know or hides.
    if !o.lands.get(holder).is_some_and(|l| l.known && !l.hidden) {
        return QUIET;
    }
    risk_color(ill_grade(o.sick.get(id).map_or(0, |s| s.now)))
}
pub(super) fn fills(lens: Lens, world: &World) -> BTreeMap<&'static str, Color32> {
    let Some(state) = state(world) else {
        return BTreeMap::new();
    };
    let worst = shown(world);
    province_profiles()
        .iter()
        .filter_map(|p| {
            let color = if lens == Lens::Hazards {
                risk_color(highest(&p.id))
            } else {
                sick_color(worst?, state.province_holder(&p.id)?, &p.id)
            };
            Some((p.id.as_str(), color))
        })
        .collect()
}
pub(super) fn shade(lens: Lens, world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    if lens == Lens::Hazards {
        let grade = if state.nations.contains_key(&id(code)) {
            // Provinces are painted on top.
            state.provinces_of(code).map(|(p, _)| highest(p)).max()?
        } else {
            highest(code)
        };
        return Some(Shade::plain(risk_color(grade)));
    }
    let o = shown(world)?;
    if state.nations.contains_key(&id(code)) {
        o.lands.get(code).filter(|l| l.known && !l.hidden)?;
        return Some(Shade::plain(risk_color(ill_grade(
            world.sick_share(o, code),
        ))));
    }
    let color = sick_color(o, code, code);
    (color != QUIET).then(|| Shade::plain(color))
}
pub(super) fn legend(lens: Lens) -> Vec<(Color32, String)> {
    let words = if lens == Lens::Hazards {
        ["No risk", "Low", "Medium", "High", "Very high"]
    } else {
        [
            "Over, or nobody ill",
            "A few ill",
            "Over 1 in 50,000 a week",
            "Over 1 in 3,000 a week",
            "Over 1 in 300 a week",
        ]
    };
    let mut out: Vec<(Color32, String)> = (0..5)
        .rev()
        .map(|i| (risk_color(i), words[i as usize].to_string()))
        .collect();
    if lens == Lens::Outbreak {
        out.push((QUIET, "Not reported".into()));
    }
    out
}
pub(super) fn hint(lens: Lens, world: &World, code: &str) -> Option<String> {
    let state = state(world)?;
    if lens == Lens::Hazards {
        if state.nations.contains_key(&id(code)) && state.province(code).is_none() {
            return None;
        }
        let worst = worst_hazards(code);
        if worst.is_empty() {
            return Some("No large natural risk".into());
        }
        let words: Vec<String> = (worst.iter())
            .map(|(h, g)| format!("{}: {}", h.label(), RISK_WORDS[*g as usize].to_lowercase()))
            .collect();
        return Some(words.join(", "));
    }
    let o = shown(world)?;
    let holder = state.province_holder(code).unwrap_or(code);
    let l = o.lands.get(holder).filter(|l| l.known && !l.hidden)?;
    Some(format!(
        "{}: {} dead in the whole country",
        o.name,
        count_text(l.dead)
    ))
}
