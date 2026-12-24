//! Fronts, formations, stores, regional campaigns and the peace table, with the
//! map modes and alerts that belong to them.
use super::lens::{Lens, QUIET, Shade};
use super::*;

mod axis;
mod campaigns;
mod command;
mod fronts;
mod peace;
#[cfg(test)]
mod tests;

pub(super) use axis::{held, objective, resistance_tip};
pub(super) use campaigns::{campaign_card, campaigns};
pub(super) use command::{formations, stores};
pub(super) use fronts::{ladder, war_fronts};
pub(super) use peace::{ceasefire, letter_title, settlement_terms, table};

/// Friend and enemy everywhere in the military view and on the map.
pub(crate) const OURS: Color32 = INFO;
pub(crate) const THEIRS: Color32 = BAD;

fn act(order: TheatreOrder) -> StrategyAction {
    StrategyAction::Theatre(order)
}
pub(crate) fn order_icon(order: FrontOrder) -> &'static str {
    match order {
        FrontOrder::FallBack => "caret_down",
        FrontOrder::Hold => "shield",
        FrontOrder::Probe => "binoculars",
        FrontOrder::Push => "sword",
        FrontOrder::AllOut => "fire",
    }
}
pub(crate) fn kind_icon(kind: FormationKind) -> &'static str {
    match kind {
        FormationKind::Infantry => "users",
        FormationKind::Armoured => "jeep",
        FormationKind::Expeditionary => "parachute",
        FormationKind::Special => "crosshair",
        FormationKind::Carrier => "airplane",
        FormationKind::Escort => "boat",
        FormationKind::Submarine => "waves",
        FormationKind::Fighter => "shield_star",
        FormationKind::Strike => "rocket",
    }
}
fn terrain_icon(terrain: Terrain) -> &'static str {
    match terrain {
        Terrain::Plains => "grains",
        Terrain::Mountains => "mountains",
        Terrain::Jungle => "tree",
        Terrain::Steppe => "wind",
        Terrain::Coast => "anchor",
        Terrain::Desert => "compass",
    }
}
/// Chance or level as a dial, for the one number a card is about.
fn dial(painter: &Painter, center: Pos2, radius: f32, percent: i32, color: Color32) {
    let arc = |from: f32, to: f32| -> Vec<Pos2> {
        let steps = 28;
        (0..=steps)
            .map(|i| {
                let t = from + (to - from) * i as f32 / steps as f32;
                let a = std::f32::consts::PI * (0.75 + 1.5 * t);
                center + radius * Vec2::new(a.cos(), a.sin())
            })
            .collect()
    };
    painter.add(Shape::line(arc(0.0, 1.0), Stroke::new(5.0_f32, INK)));
    let t = (percent as f32 / 100.0).clamp(0.02, 1.0);
    painter.add(Shape::line(arc(0.0, t), Stroke::new(5.0_f32, color)));
    painter.text(
        center,
        Align2::CENTER_CENTER,
        format!("{percent}%"),
        bold(radius * 0.62),
        PARCHMENT,
    );
}
/// Signed reasons as breakdown rows.
fn reason_lines(reasons: &[(String, i32)], suffix: &str) -> Vec<(String, String, Color32)> {
    reasons
        .iter()
        .map(|(label, v)| {
            (
                label.clone(),
                format!("{}{suffix}", theme::signed(i64::from(*v))),
                sign_color(i64::from(*v)),
            )
        })
        .collect()
}
/// A small labelled bar with its value on the right.
fn gauge(ui: &mut Ui, icon: &str, label: &str, value: i32, color: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
    let p = ui.painter();
    glyph(
        p,
        Pos2::new(rect.left() + 8.0, rect.top() + 9.0),
        icon,
        14.0,
        color,
    );
    let number = p.text(
        Pos2::new(rect.right(), rect.top() + 9.0),
        Align2::RIGHT_CENTER,
        value,
        bold(13.5),
        PARCHMENT,
    );
    line(
        p,
        Pos2::new(rect.left() + 20.0, rect.top() + 9.0),
        Align2::LEFT_CENTER,
        label,
        body(13.0),
        MUTED,
        number.left() - rect.left() - 24.0,
    );
    let track = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - 9.0),
        Pos2::new(rect.right(), rect.bottom() - 4.0),
    );
    p.rect_filled(track, 1.0, INK);
    let mut fill = track;
    fill.set_width(track.width() * (value as f32 / 100.0).clamp(0.0, 1.0));
    p.rect_filled(fill, 1.0, color);
    response
}

// ---- Alerts ------------------------------------------------------------------

/// Military matters that need the player today.
pub fn alerts(content: &Content, world: &World) -> Vec<alerts::Alert> {
    let mut found = vec![];
    let Some(state) = state(world) else {
        return found;
    };
    let me = &world.player;
    let theatre = &state.theatre;
    let Some(command) = theatre.commands.get(me) else {
        return found;
    };
    let mut add = |icon, color, title: &str, text: String| {
        found.push(alerts::Alert {
            icon,
            color,
            title: title.into(),
            text,
            target: alerts::AlertTarget::Military,
        });
    };
    for war in state.wars_of(me).filter(|w| w.leads(me)) {
        if let Some(room) = theatre.rooms.get(&war.id).filter(|r| r.ladder >= 3) {
            add(
                "radioactive",
                if room.ladder >= 4 { BAD } else { WARN },
                if room.ladder >= 4 {
                    "At the nuclear brink"
                } else {
                    "Nuclear alert"
                },
                ladder_text(room.ladder).into(),
            );
        }
    }
    if let Some(offer) = theatre.offers.first() {
        add(
            "signature",
            BRASS_BRIGHT,
            match offer.kind {
                SettlementKind::Peace => "Peace terms on the table",
                SettlementKind::Separate => "A separate peace on offer",
                SettlementKind::Ceasefire => "A ceasefire on offer",
            },
            format!(
                "{} waits for an answer: {} left.",
                name_of(content, &offer.from.0),
                span(days_left(world, offer.expires))
            ),
        );
    }
    let busy =
        state.wars_of(me).next().is_some() || theatre.campaigns.iter().any(|c| &c.actor == me);
    let low = command.equipment.min(command.fuel);
    if busy && low < 30 {
        add(
            "truck",
            WARN,
            "Stores are running out",
            format!("Down to {low}%. Raise production or ease off the attack."),
        );
    }
    for (code, holding) in theatre.held_by(me).filter(|(_, h)| h.resistance >= 60) {
        add(
            "fist",
            if holding.resistance >= 80 { BAD } else { WARN },
            "Resistance is rising",
            format!(
                "{} is at {}%. Above 80 it may throw you out.",
                name_of(content, code),
                holding.resistance
            ),
        );
    }
    let lost: Vec<String> = theatre
        .ground
        .keys()
        .filter(|id| state.province_holder(id) == Some(me.0.as_str()))
        .map(|id| world.province_name(content, id))
        .collect();
    if !lost.is_empty() {
        add(
            "flag",
            BAD,
            "Enemy troops on your soil",
            format!("They hold {}.", list_names(&lost)),
        );
    }
    let restless: Vec<String> = theatre
        .ground
        .iter()
        .filter(|(_, h)| &h.by == me && h.resistance >= PARTISAN_LEVEL)
        .map(|(id, _)| world.province_name(content, id))
        .collect();
    if !restless.is_empty() {
        add(
            "fist",
            WARN,
            "Partisans behind your lines",
            format!(
                "{}: each month the garrison may be driven out.",
                list_names(&restless)
            ),
        );
    }
    found
}
/// "Saxony, Hesse and 3 more"
fn list_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [one, two] => format!("{one} and {two}"),
        [one, two, rest @ ..] => format!("{one}, {two} and {} more", rest.len()),
    }
}

// ---- Map modes ---------------------------------------------------------------

/// Side a power takes in the wars shown on the front map.
fn stance_color(state: &StrategyState, me: &CountryId, id: &CountryId) -> Option<Color32> {
    if id == me {
        return Some(OURS);
    }
    if state.at_war(me, id) {
        return Some(THEIRS);
    }
    let beside = state
        .wars_of(me)
        .any(|w| w.side(id).is_some() && w.side(id) == w.side(me));
    if beside {
        return Some(OURS.lerp_to_gamma(QUIET, 0.35));
    }
    state.wars_of(id).next().map(|w| {
        if w.side(id) == Some(true) {
            WARN
        } else {
            VIOLET
        }
    })
}
fn stores_color(value: i32) -> Color32 {
    let t = (value as f32 / 100.0).clamp(0.0, 1.0);
    if t < 0.5 {
        BAD.lerp_to_gamma(WARN, t * 2.0)
    } else {
        WARN.lerp_to_gamma(GOOD, t * 2.0 - 1.0)
    }
}
fn supply_level(state: &StrategyState, id: &CountryId) -> Option<i32> {
    let c = state.theatre.commands.get(id)?;
    Some((c.equipment * 4 + c.fuel * 3) / 7)
}
pub(super) fn shade(lens: Lens, content: &Content, world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    let (me, major) = (&world.player, id(code));
    if lens == Lens::Supply {
        if state.nations.contains_key(&major) {
            let fill = stores_color(supply_level(state, &major)?);
            return Some(Shade {
                fill: fill.lerp_to_gamma(QUIET, 0.15),
                stripe: world.blockaded(&major).map(|_| INK),
            });
        }
        let holding = state.theatre.holdings.get(code)?;
        return Some(Shade {
            fill: stores_color(100 - holding.resistance).lerp_to_gamma(QUIET, 0.35),
            stripe: Some(nation_color(content, &holding.owner)),
        });
    }
    if state.nations.contains_key(&major) {
        return stance_color(state, me, &major).map(Shade::plain);
    }
    if let Some(c) = state.theatre.campaigns.iter().find(|c| c.target == code) {
        return Some(Shade {
            fill: if &c.actor == me { WARN } else { QUIET },
            stripe: Some(nation_color(content, &c.actor)),
        });
    }
    if let Some(h) = state.theatre.holdings.get(code) {
        let color = nation_color(content, &h.owner);
        return Some(Shade {
            fill: if h.annexed {
                color
            } else {
                color.lerp_to_gamma(QUIET, 0.4)
            },
            stripe: (!h.annexed).then_some(THEIRS.lerp_to_gamma(QUIET, 0.3)),
        });
    }
    state
        .theatre
        .fronts
        .iter()
        .find(|f| f.kind == FrontKind::Proxy && f.place == code)
        .map(|_| Shade {
            fill: WARN.lerp_to_gamma(QUIET, 0.4),
            stripe: Some(THEIRS),
        })
}
pub(super) fn legend(lens: Lens, _content: &Content, world: &World) -> Vec<(Color32, String)> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let row = |c, t: &str| (c, t.to_string());
    if lens == Lens::Supply {
        return vec![
            row(stores_color(100), "Stores full"),
            row(stores_color(50), "Half empty"),
            row(stores_color(0), "Empty"),
            row(INK, "Stripes: blockaded or occupied"),
        ];
    }
    let mut rows = vec![row(OURS, "You and your side")];
    if state.wars_of(&world.player).next().is_some() {
        rows.push(row(THEIRS, "Your enemies"));
    }
    rows.push(row(WARN, "Attackers in other wars"));
    rows.push(row(VIOLET, "Defenders in other wars"));
    if !state.theatre.holdings.is_empty() || !state.theatre.campaigns.is_empty() {
        rows.push(row(QUIET, "Stripes: fighting or occupied"));
    }
    rows
}
pub(super) fn hint(lens: Lens, content: &Content, world: &World, code: &str) -> Option<String> {
    let state = state(world)?;
    let major = id(code);
    if let Some(h) = state.theatre.holdings.get(code) {
        let owner = name_of(content, &h.owner.0);
        return Some(if h.annexed {
            format!("Annexed by {owner}, resistance {}%", h.resistance)
        } else {
            format!("Occupied by {owner}, resistance {}%", h.resistance)
        });
    }
    if let Some(c) = state.theatre.campaigns.iter().find(|c| c.target == code) {
        return Some(format!(
            "{} is invading: {}%",
            name_of(content, &c.actor.0),
            c.progress
        ));
    }
    if lens == Lens::Supply {
        let c = state.theatre.commands.get(&major)?;
        let blocked = if world.blockaded(&major).is_some() {
            ", blockaded"
        } else {
            ""
        };
        return Some(format!(
            "Equipment {}%, fuel {}%{blocked}",
            c.equipment, c.fuel
        ));
    }
    if let Some(war) = state.wars_of(&major).next() {
        return Some(format!(
            "{}: {}",
            war_name(content, war),
            theme::signed(i64::from(war.score_for(&major)))
        ));
    }
    state
        .theatre
        .fronts
        .iter()
        .find(|f| f.kind == FrontKind::Proxy && f.place == code)
        .map(|f| f.name.clone())
}
