//! Union and statehood: smaller states that draw closer or leave, unions of powers and
//! the federation the player belongs to.
use super::alerts::{Alert, AlertTarget};
use super::lens::Shade;
use super::*;

mod ladder;
mod matters;
mod powers;
#[cfg(test)]
mod tests;
pub(crate) use ladder::regional;
pub(crate) use matters::{matter_popup, matter_waiting};
pub(crate) use powers::between;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Page {
    #[default]
    States,
    Powers,
    Union,
    Records,
}
/// What the player is preparing on these pages; kept between frames, never saved.
#[derive(Clone, Default)]
struct Board {
    page: Page,
    state: Option<String>,
    route: Option<VoteRoute>,
    manner: Option<UnionManner>,
    partners: Vec<CountryId>,
    terms: Option<UnionTerms>,
    budget: Option<i32>,
}
fn slot() -> egui::Id {
    egui::Id::new("statehood-board")
}
fn board(ctx: &egui::Context) -> Board {
    ctx.data(|d| d.get_temp(slot())).unwrap_or_default()
}
fn keep(ctx: &egui::Context, board: Board) {
    ctx.data_mut(|d| d.insert_temp(slot(), board));
}
/// Ask the diplomacy screen to show these pages.
pub(crate) fn open_page(ctx: &egui::Context, page: Page) {
    let mut b = board(ctx);
    b.page = page;
    keep(ctx, b);
    ctx.data_mut(|d| d.insert_temp(slot().with("open"), true));
}
pub(crate) fn open_with(ctx: &egui::Context, partner: &CountryId) {
    let mut b = board(ctx);
    if !b.partners.contains(partner) {
        b.partners = vec![partner.clone()];
        b.terms = None;
    }
    keep(ctx, b);
    open_page(ctx, Page::Powers);
}
pub(crate) fn asked_for(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.remove_temp::<bool>(slot().with("open")))
        .unwrap_or(false)
}
pub(super) fn act(order: UnionOrder) -> StrategyAction {
    StrategyAction::Union(order)
}
pub(crate) fn show(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let ctx = ui.ctx().clone();
    let mut b = board(&ctx);
    let member = world.federation_of(&world.player).is_some();
    let mut pages = vec![(Page::States, "Smaller states"), (Page::Powers, "Powers")];
    if member || !world.federations().is_empty() {
        pages.push((Page::Union, if member { "Your union" } else { "Unions" }));
    }
    pages.push((Page::Records, "Chronicle"));
    if !pages.iter().any(|(p, _)| *p == b.page) {
        b.page = Page::States;
    }
    tabs(ui, &mut b.page, &pages);
    let outcome = match b.page {
        Page::States => ladder::states(ui, content, world),
        Page::Powers => powers::desk(ui, content, world, &mut b),
        Page::Union => powers::unions(ui, content, world, &mut b),
        Page::Records => {
            records(ui, world);
            None
        }
    };
    keep(&ctx, b);
    outcome
}
fn records(ui: &mut Ui, world: &World) {
    let Some(u) = world.unions_state() else {
        return;
    };
    if u.records.is_empty() {
        empty(ui, "scroll", "No state has joined another or left it yet.");
    }
    for r in u.records.iter().rev().take(30) {
        ui.horizontal_top(|ui| {
            ui.add_sized(
                [92.0, 18.0],
                egui::Label::new(
                    RichText::new(short_date(r.day))
                        .font(body(13.0))
                        .color(MUTED),
                ),
            );
            ui.add(egui::Label::new(RichText::new(&r.text).color(PARCHMENT)).wrap());
        });
    }
}
/// One requirement: met or not, its number against the need, and the reason on hover.
fn condition(ui: &mut Ui, index: usize, c: &UnionCondition) {
    let met = c.met();
    let color = if met { GOOD } else { BAD };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(
        rect,
        1.0,
        if index.is_multiple_of(2) {
            ROW
        } else {
            ROW_ALT
        },
    );
    let y = rect.center().y;
    glyph(
        p,
        Pos2::new(rect.left() + 13.0, y),
        if met { "check" } else { "x_circle" },
        15.0,
        color,
    );
    let figure = if c.plain() {
        if met { "Yes" } else { "No" }.to_owned()
    } else if c.at_most {
        format!("{} · at most {}", c.have, c.need)
    } else {
        format!("{} of {}", c.have, c.need)
    };
    let bar = (!c.plain() && rect.width() > 330.0)
        .then(|| Rect::from_center_size(Pos2::new(rect.right() - 158.0, y), Vec2::new(70.0, 7.0)));
    line(
        p,
        Pos2::new(rect.left() + 28.0, y),
        Align2::LEFT_CENTER,
        &c.label,
        body(14.0),
        PARCHMENT,
        rect.width() - if bar.is_some() { 232.0 } else { 140.0 },
    );
    if let Some(bar) = bar {
        let most = c.need.max(c.have).max(1) as f32;
        segments(p, bar, &[(c.have.max(0) as f32, color)], most);
        let x = bar.left() + bar.width() * c.need as f32 / most;
        p.line_segment(
            [
                Pos2::new(x, bar.top() - 2.0),
                Pos2::new(x, bar.bottom() + 2.0),
            ],
            Stroke::new(1.5_f32, PARCHMENT),
        );
    }
    p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        figure,
        bold(13.5),
        color,
    );
    response.on_hover_text(&c.note);
}
fn conditions(ui: &mut Ui, list: &[UnionCondition]) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (i, c) in list.iter().enumerate() {
            condition(ui, i, c);
        }
    });
}
/// A meter whose words stand above it where the column is too narrow for them.
fn bar(ui: &mut Ui, fraction: f32, color: Color32, text: &str) -> Response {
    let words = ui
        .painter()
        .layout_no_wrap(text.to_owned(), bold(12.5), PARCHMENT)
        .size()
        .x;
    if words + 14.0 <= ui.available_width() {
        return theme::meter(ui, fraction, color, text);
    }
    ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(PARCHMENT)).wrap());
    theme::meter(ui, fraction, color, "")
}
/// A percentage on a bar with every reason behind it.
fn level(ui: &mut Ui, label: &str, now: i32, target: Option<i32>, reasons: &Reasons, bad: bool) {
    let good = if bad { now < 40 } else { now >= 50 };
    let color = if good {
        GOOD
    } else if bad && now >= 60 || !bad && now < 30 {
        BAD
    } else {
        WARN
    };
    let text = match target {
        Some(t) if t != now => format!("{label}: {now}, heading for {t}"),
        _ => format!("{label}: {now}"),
    };
    bar(ui, now as f32 / 100.0, color, &text).on_hover_ui(|ui| {
        let lines: Vec<_> = reasons
            .iter()
            .map(|(l, v)| {
                (
                    l.clone(),
                    theme::signed(i64::from(*v)),
                    if bad {
                        sign_color(-i64::from(*v))
                    } else {
                        sign_color(i64::from(*v))
                    },
                )
            })
            .collect();
        breakdown(
            ui,
            label,
            (target.unwrap_or(now).to_string(), color),
            &lines,
        );
    });
}
/// A row of choices with one chosen; hovering tells what each one means.
fn choices<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, options: &[(T, &str, &str)]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for (option, label, about) in options {
            let chosen = value == option;
            let response = ui
                .selectable_label(chosen, RichText::new(*label).font(bold(13.5)))
                .on_hover_text(*about);
            if response.clicked() {
                *value = *option;
            }
        }
    });
}

pub fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let mut found = vec![];
    let Some(u) = world.unions_state() else {
        return found;
    };
    let me = &world.player;
    if let Some(m) = u.matters.iter().min_by_key(|m| (m.expires, m.id)) {
        found.push(Alert {
            icon: "scroll",
            color: WARN,
            title: matters::title(content, world, m),
            text: format!("{} left to answer.", span(days_left(world, m.expires))),
            target: AlertTarget::Decisions,
        });
    }
    if let Some(p) = u
        .projects
        .iter()
        .find(|p| p.members.contains_key(me) && p.stage == ProjectStage::Ratifying)
    {
        let chance = world.ratification_chance(p, me);
        if chance < 60 {
            found.push(Alert {
                icon: "scales",
                color: WARN,
                title: format!("Treaty at risk: {}", p.terms.title),
                text: format!(
                    "Chance of ratification at home: {chance}%. The vote is in {}.",
                    span(days_left(world, p.ends))
                ),
                target: AlertTarget::Statehood,
            });
        }
    }
    if let Some((code, b)) = u
        .bonds
        .iter()
        .filter(|(_, b)| &b.patron == me && b.step >= Some(StateStep::Protected))
        .max_by_key(|(_, b)| b.independence)
        .filter(|(_, b)| b.independence >= INDEPENDENCE_ASKS - 10)
    {
        found.push(Alert {
            icon: "fist",
            color: WARN,
            title: format!("Unrest over statehood in {}", name_of(content, code)),
            text: format!("The wish for independence stands at {}.", b.independence),
            target: AlertTarget::Minor(code.clone()),
        });
    }
    if let Some(f) = world.federation_of(me)
        && f.cohesion < 35
    {
        found.push(Alert {
            icon: "warning",
            color: if f.cohesion < 20 { BAD } else { WARN },
            title: format!("The {} is coming apart", f.title),
            text: format!("Cohesion is {}.", f.cohesion),
            target: AlertTarget::Statehood,
        });
    }
    found
}

// ---- The map ----------------------------------------------------------------------

fn union_at<'a>(world: &'a World, code: &str) -> Option<&'a Federation> {
    world
        .federation_of(&id(code))
        .or_else(|| world.federation_of_small(code))
        .or_else(|| world.federation_of(&world.holder_of(code).filter(|h| h.1)?.0))
}
/// The power whose colour a country carries because they share one foreign policy.
pub(crate) fn map_seat(world: &World, code: &str) -> Option<CountryId> {
    union_at(world, code)
        .filter(|f| f.speaks_as_one(world.day))
        .map(|f| f.seat.clone())
}
/// The name that stands on the map in place of the country that holds the seat.
pub(crate) fn map_title<'a>(world: &'a World, code: &str) -> Option<&'a str> {
    world
        .federations()
        .iter()
        .find(|f| f.seat.0 == code && f.speaks_as_one(world.day))
        .map(|f| f.title.as_str())
}
pub(crate) fn shade(content: &Content, world: &World, code: &str) -> Option<Shade> {
    if let Some(f) = union_at(world, code) {
        return Some(Shade::plain(nation_color(content, &f.seat)));
    }
    if world.countries.contains_key(&id(code)) {
        return Some(Shade::plain(
            nation_color(content, &id(code)).lerp_to_gamma(lens::QUIET, 0.55),
        ));
    }
    let b = world.state_bond(code)?;
    let own = nation_color(content, &b.patron);
    Some(match b.step {
        Some(StateStep::United) => Shade::plain(own),
        Some(StateStep::Integrating) => Shade {
            fill: own.lerp_to_gamma(lens::QUIET, 0.35),
            stripe: Some(own),
        },
        Some(StateStep::Protected) => Shade {
            fill: lens::QUIET,
            stripe: Some(own),
        },
        Some(StateStep::Associated) => Shade::plain(own.lerp_to_gamma(lens::QUIET, 0.50)),
        None => return None,
    })
}
pub(crate) fn legend(content: &Content, world: &World) -> Vec<(Color32, String)> {
    let mut list: Vec<(Color32, String)> = world
        .federations()
        .iter()
        .map(|f| (nation_color(content, &f.seat), f.title.clone()))
        .collect();
    let Some(u) = world.unions_state() else {
        return list;
    };
    let mut patrons: Vec<&CountryId> = u
        .bonds
        .values()
        .filter(|b| b.step.is_some())
        .map(|b| &b.patron)
        .collect();
    patrons.sort();
    patrons.dedup();
    list.extend(patrons.into_iter().map(|p| {
        (
            nation_color(content, p),
            format!("Tied to {}", name_of(content, &p.0)),
        )
    }));
    list.push((lens::QUIET, "No ties of statehood".into()));
    list
}
pub(crate) fn hint(content: &Content, world: &World, code: &str) -> Option<String> {
    if let Some(f) = union_at(world, code) {
        return Some(format!(
            "{} · {} · cohesion {}",
            f.title,
            f.form.label(),
            f.cohesion
        ));
    }
    let b = world.state_bond(code)?;
    let who = name_of(content, &b.patron.0);
    Some(match (&b.talks, b.step) {
        (Some(t), _) => format!(
            "{} with {who}, decision in {}",
            t.goal.treaty(),
            span(days_left(world, t.ready))
        ),
        (None, Some(step)) => format!("{}: {who}", step.label()),
        (None, None) => return None,
    })
}
