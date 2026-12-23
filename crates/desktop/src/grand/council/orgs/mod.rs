//! International organisations: the list, one page for each, votes and founding.
mod desk;
mod page;
mod votes;

use super::emblems::{emblem, org_color, paint_emblem};
use super::*;
use crate::grand::lens::{Lens, QUIET, Shade};
use desk::Desk;
use std::sync::atomic::{AtomicU64, Ordering};
use votes::Table;

/// The organisation the map shows, 0 before the player has chosen one.
static SHOWN: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Section {
    #[default]
    Overview,
    Charter,
    Members,
    Votes,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    All,
    Security,
    Economy,
    Politics,
}
#[derive(Default)]
pub struct Orgs {
    pub(super) open: Option<u64>,
    pub(super) section: Section,
    filter: Filter,
    pub(super) founding: bool,
    desk: Desk,
    table: Table,
    guest: Option<String>,
}
/// Flag and name of any country. Pressing it leads to the country.
pub(super) fn country_link(code: &str, world: &World) -> Outcome {
    if world.countries.contains_key(&id(code)) {
        Outcome::Select(id(code))
    } else {
        Outcome::SelectMinor(code.to_owned())
    }
}
fn field_icon(field: OrgField) -> &'static str {
    match field {
        OrgField::Security => "shield",
        OrgField::Economic => "package",
        OrgField::Political => "users_three",
    }
}
/// How a country stands towards an organisation, in a word and a colour.
fn standing(world: &World, o: &Organisation, code: &str) -> Option<(String, Color32)> {
    if let Some(m) = o.member(code) {
        return Some(match m.standing {
            OrgStanding::Suspended { .. } => ("Suspended".into(), BAD),
            OrgStanding::Leaving { until, .. } => (
                format!("Leaving in {}", span(days_left(world, until))),
                WARN,
            ),
            OrgStanding::Full if o.chair.as_deref() == Some(code) => ("Chair".into(), BRASS_BRIGHT),
            OrgStanding::Full => ("Member".into(), GOOD),
        });
    }
    o.candidate(code).map(|c| match c.stage {
        OrgStage::Applied => ("Applied".into(), WARN),
        OrgStage::Talks => (format!("In talks, {}%", c.progress / 10), INFO),
        OrgStage::Ratifying => ("Ratifying".into(), GOOD),
    })
}
impl Orgs {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> (Option<Outcome>, bool) {
        let orgs = &state.statecraft.orgs;
        if self.founding {
            return (
                self.desk
                    .show(ui, content, world, state, &mut self.founding),
                false,
            );
        }
        if let Some(o) = self.open.and_then(|x| orgs.get(x)) {
            return (self.page(ui, content, world, o), false);
        }
        self.open = None;
        self.list(ui, content, world, orgs)
    }
    pub fn look_at(&mut self, org: u64, votes: bool) {
        self.founding = false;
        self.open = Some(org);
        self.section = if votes {
            Section::Votes
        } else {
            Section::Overview
        };
        SHOWN.store(org, Ordering::Relaxed);
    }
    fn list(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        orgs: &OrgState,
    ) -> (Option<Outcome>, bool) {
        let me = &world.player.0;
        let mut outcome = None;
        let waiting = world.org_player_votes();
        if !waiting.is_empty() {
            theme::section(ui, "Your vote is asked for");
            for (o, m) in waiting {
                let title = sim_core::with_articles(&m.kind.title(content));
                let (rect, response) = row(ui, 34.0, &title, false);
                let p = ui.painter();
                let y = rect.center().y;
                paint_emblem(p, Pos2::new(rect.left() + 20.0, y), 13.0, o.emblem);
                let when = line(
                    p,
                    Pos2::new(rect.right() - 8.0, y),
                    Align2::RIGHT_CENTER,
                    &span(days_left(world, m.vote_on)),
                    bold(13.0),
                    WARN,
                    90.0,
                );
                line(
                    p,
                    Pos2::new(rect.left() + 40.0, y),
                    Align2::LEFT_CENTER,
                    &format!("{}: {title}", o.short),
                    bold(14.0),
                    PARCHMENT,
                    when.left() - rect.left() - 48.0,
                );
                if response.clicked() {
                    self.look_at(o.id, true);
                }
            }
        }
        for h in orgs.home.iter().filter(|h| h.who == world.player) {
            theme::card(ui, |ui| {
                outcome = home_vote(ui, content, world, h).or(outcome.take());
            });
        }
        ui.add_space(4.0);
        tabs(
            ui,
            &mut self.filter,
            &[
                (Filter::All, "All"),
                (Filter::Security, "Security"),
                (Filter::Economy, "Economy"),
                (Filter::Politics, "Politics"),
            ],
        );
        let shown = |o: &&Organisation| match self.filter {
            Filter::All => true,
            Filter::Security => o.field == OrgField::Security,
            Filter::Economy => o.field == OrgField::Economic,
            Filter::Politics => o.field == OrgField::Political,
        };
        let (mine, others): (Vec<&Organisation>, Vec<&Organisation>) = orgs
            .list
            .iter()
            .filter(shown)
            .partition(|o| o.has_member(me) || o.candidate(me).is_some());
        let mut chosen = None;
        let mut assembly = false;
        for (title, mut list) in [("You belong to", mine), ("Other organisations", others)] {
            if list.is_empty() {
                continue;
            }
            // The ones that bind their members most come first.
            list.sort_by_key(|o| (!o.close(), std::cmp::Reverse(o.depth()), o.id));
            theme::section(ui, title);
            if title == "You belong to" && matches!(self.filter, Filter::All | Filter::Politics) {
                assembly = united_nations(ui, content);
            }
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for o in list {
                    if org_row(ui, content, world, o).clicked() {
                        chosen = Some(o.id);
                    }
                }
            });
        }
        if let Some(org) = chosen {
            self.look_at(org, false);
            self.section = Section::Overview;
        }
        ui.add_space(8.0);
        if theme::primary_button(ui, true, "Found an organisation").clicked() {
            self.founding = true;
        }
        (outcome, assembly)
    }
}
/// The one organisation every state belongs to has a page of its own.
fn united_nations(ui: &mut Ui, content: &Content) -> bool {
    let (rect, response) = row(ui, 40.0, "United Nations", false);
    let p = ui.painter();
    let left = rect.left() + 24.0;
    glyph(p, Pos2::new(left, rect.center().y), "globe", 26.0, INFO);
    line(
        p,
        Pos2::new(rect.left() + 48.0, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        "United Nations",
        bold(15.0),
        PARCHMENT,
        rect.width() - 80.0,
    );
    let permanent: Vec<String> = PERMANENT_MEMBERS
        .iter()
        .map(|c| name_of(content, c))
        .collect();
    line(
        p,
        Pos2::new(rect.left() + 48.0, rect.top() + 29.0),
        Align2::LEFT_CENTER,
        &format!("Every state. Veto: {}", permanent.join(", ")),
        body(12.5),
        MUTED,
        rect.width() - 74.0,
    );
    glyph(
        p,
        Pos2::new(rect.right() - 12.0, rect.center().y),
        "caret_right",
        13.0,
        MUTED,
    );
    response
        .on_hover_ui(|ui| note(ui, "Its resolutions are voted on in the Assembly."))
        .clicked()
}
fn org_row(ui: &mut Ui, content: &Content, world: &World, o: &Organisation) -> Response {
    let me = &world.player.0;
    let (rect, response) = row(ui, 40.0, &o.name, false);
    let p = ui.painter();
    paint_emblem(
        p,
        Pos2::new(rect.left() + 24.0, rect.center().y),
        16.0,
        o.emblem,
    );
    let mut right = rect.right() - 8.0;
    if let Some((word, color)) = standing(world, o, me) {
        right = line(
            p,
            Pos2::new(right, rect.top() + 13.0),
            Align2::RIGHT_CENTER,
            &word,
            bold(12.5),
            color,
            120.0,
        )
        .left();
    }
    let left = rect.left() + 48.0;
    line(
        p,
        Pos2::new(left, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        &o.name,
        bold(14.5),
        PARCHMENT,
        right - left - 6.0,
    );
    let mut facts = vec![format!("{} members", o.members.len())];
    if !o.candidates.is_empty() {
        facts.push(format!("{} at the door", o.candidates.len()));
    }
    if !o.motions.is_empty() {
        facts.push(match o.motions.len() {
            1 => "1 vote".into(),
            n => format!("{n} votes"),
        });
    }
    let bar = Rect::from_min_max(
        Pos2::new(rect.right() - 62.0, rect.top() + 26.0),
        Pos2::new(rect.right() - 8.0, rect.top() + 32.0),
    );
    segments(
        p,
        bar,
        &[
            (o.cohesion as f32, theme::grade(o.cohesion, 25, 50)),
            ((100 - o.cohesion) as f32, material::SEAM),
        ],
        100.0,
    );
    // What its charter holds, as small marks along the row.
    let mut x = bar.left() - 18.0;
    for c in o.charter.iter().rev() {
        if x < left + 170.0 {
            break;
        }
        p.text(
            Pos2::new(x, bar.center().y),
            Align2::CENTER_CENTER,
            theme::icon(c.article.icon()),
            theme::icon_font(13.0),
            MUTED,
        );
        x -= 18.0;
    }
    line(
        p,
        Pos2::new(left, rect.top() + 29.0),
        Align2::LEFT_CENTER,
        &facts.join(" · "),
        body(12.5),
        MUTED,
        bar.left() - left - 6.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(290.0);
        ui.label(
            RichText::new(&o.name)
                .font(display(17.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, &o.purpose);
        for c in &o.charter {
            ui.horizontal(|ui| {
                ui.label(icon_text(c.article.icon(), 14.0, org_color(o.emblem)));
                ui.label(
                    RichText::new(c.article.label())
                        .font(body(13.5))
                        .color(PARCHMENT),
                );
            });
        }
        note(
            ui,
            format!("Cohesion {}. {}", o.cohesion, chair_text(content, o)),
        );
    })
}
fn chair_text(content: &Content, o: &Organisation) -> String {
    match &o.chair {
        Some(c) => format!("{} holds the chair.", name_of(content, c)),
        None => "Nobody holds a chair.".into(),
    }
}
/// A decision at home: how it would go today, and what the government can still do.
pub(in crate::grand) fn home_vote(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    h: &OrgHomeVote,
) -> Option<Outcome> {
    let o = state(world)?.statecraft.orgs.get(h.org)?;
    let title = h.title(&o.short);
    ui.horizontal(|ui| {
        emblem(ui, 40.0, o.emblem);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(
                egui::Label::new(RichText::new(&title).font(bold(15.0)).color(PARCHMENT)).wrap(),
            );
            note(
                ui,
                format!("{} in {}.", h.route.label(), span(days_left(world, h.on))),
            );
        });
    });
    home_terms(ui, content, world, h)
}
/// The chance of a yes and the three things a government can do about it.
pub(in crate::grand) fn home_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    h: &OrgHomeVote,
) -> Option<Outcome> {
    let support = world.org_home_support(content, h);
    let chance = World::org_home_chance(&support);
    theme::meter(
        ui,
        chance as f32 / 100.0,
        theme::grade(chance, 40, 60),
        &format!("Chance of a yes: {chance}%"),
    )
    .on_hover_ui(|ui| {
        reasons_ui(
            ui,
            "What people weigh up",
            &support,
            &format!("50% and these points: {chance}%"),
            theme::grade(chance, 40, 60),
        );
    });
    let mut outcome = None;
    let routes = world.org_routes(content, &h.who);
    if routes.len() > 1 {
        caption(ui, "Who decides");
        let options = routes
            .into_iter()
            .map(|route| {
                let (label, icon) = match route {
                    OrgRoute::Government => ("Leadership", "crown"),
                    OrgRoute::Parliament => ("Parliament", "gavel"),
                    OrgRoute::Referendum => ("The people", "users"),
                };
                (
                    order(OrgOrder::HomeRoute { vote: h.id, route }),
                    label,
                    icon,
                    h.route == route,
                )
            })
            .collect();
        outcome = order_choice(ui, content, world, options);
    }
    order_button(
        ui,
        content,
        world,
        order(OrgOrder::Campaign { vote: h.id }),
        &format!("Campaign for a yes ({} of 3)", h.campaigned),
        "megaphone",
    )
    .or(outcome)
}
pub(super) fn order(o: OrgOrder) -> StrategyAction {
    craft(StatecraftOrder::Organisation(o))
}

// ---- Alerts ----------------------------------------------------------------

pub(super) fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let mut found = vec![];
    let Some(state) = state(world) else {
        return found;
    };
    let me = &world.player;
    if let Some((o, m)) =
        (world.org_player_votes().into_iter()).min_by_key(|(_, m)| (m.vote_on, m.id))
    {
        found.push(Alert {
            icon: "gavel",
            color: BRASS_BRIGHT,
            title: format!("{} votes", o.short),
            text: format!(
                "{}. Your delegation needs instructions within {}.",
                sim_core::with_articles(&m.kind.title(content)),
                span(days_left(world, m.vote_on))
            ),
            target: AlertTarget::Organisation(o.id, true),
        });
    }
    for h in state.statecraft.orgs.home.iter().filter(|h| &h.who == me) {
        if let Some(o) = state.statecraft.orgs.get(h.org) {
            let chance = World::org_home_chance(&world.org_home_support(content, h));
            found.push(Alert {
                icon: "scroll",
                color: if chance < 50 { WARN } else { BRASS_BRIGHT },
                title: h.title(&o.short),
                text: format!(
                    "{} in {}. Chance of a yes: {chance}%.",
                    h.route.label(),
                    span(days_left(world, h.on))
                ),
                target: AlertTarget::Organisation(o.id, false),
            });
        }
    }
    for o in state.statecraft.orgs.of(&me.0) {
        if let Some(OrgStanding::Suspended { .. }) = o.member(&me.0).map(|m| &m.standing) {
            found.push(Alert {
                icon: "x_circle",
                color: BAD,
                title: format!("Suspended from the {}", o.short),
                text: "No vote and no benefits until the members give the seat back.".into(),
                target: AlertTarget::Organisation(o.id, false),
            });
        }
    }
    found
}

// ---- Map -------------------------------------------------------------------

/// The organisation on the map: the chosen one, else the closest the player belongs to.
fn on_map(world: &World) -> Option<&Organisation> {
    let orgs = &state(world)?.statecraft.orgs;
    orgs.get(SHOWN.load(Ordering::Relaxed)).or_else(|| {
        orgs.list
            .iter()
            .filter(|o| o.has_member(&world.player.0))
            .max_by_key(|o| (o.close(), o.depth(), std::cmp::Reverse(o.id)))
            .or_else(|| orgs.find("eu"))
    })
}
const TALKS: Color32 = Color32::from_rgb(222, 196, 110);
const ASKING: Color32 = Color32::from_rgb(158, 118, 150);
pub(super) fn map_shade(world: &World, code: &str) -> Option<Shade> {
    let o = on_map(world)?;
    let color = org_color(o.emblem);
    if let Some(m) = o.member(code) {
        return Some(match m.standing {
            _ if o.chair.as_deref() == Some(code) => {
                Shade::plain(color.lerp_to_gamma(Color32::WHITE, 0.28))
            }
            OrgStanding::Full => Shade::plain(color),
            _ => Shade {
                fill: color.lerp_to_gamma(QUIET, 0.55),
                stripe: Some(BAD),
            },
        });
    }
    o.candidate(code).map(|c| match c.stage {
        OrgStage::Applied => Shade::plain(ASKING),
        _ => Shade {
            fill: QUIET.lerp_to_gamma(TALKS, 0.35 + c.progress as f32 / 2200.0),
            stripe: None,
        },
    })
}
pub(super) fn map_legend(world: &World) -> Vec<(Color32, String)> {
    let Some(o) = on_map(world) else {
        return vec![];
    };
    let color = org_color(o.emblem);
    let mut rows = vec![(color, format!("{}: member", o.short))];
    if o.chair.is_some() {
        rows.push((
            color.lerp_to_gamma(Color32::WHITE, 0.28),
            "Holds the chair".into(),
        ));
    }
    let any = |f: &dyn Fn(&OrgCandidate) -> bool| o.candidates.iter().any(f);
    if any(&|c| c.stage != OrgStage::Applied) {
        rows.push((TALKS, "In entry talks".into()));
    }
    if any(&|c| c.stage == OrgStage::Applied) {
        rows.push((ASKING, "Has applied".into()));
    }
    if o.members.iter().any(|m| !m.full()) {
        rows.push((BAD, "Suspended or leaving".into()));
    }
    rows.push((QUIET, "Outside".into()));
    rows
}
pub(super) fn map_hint(world: &World, code: &str) -> Option<String> {
    let o = on_map(world)?;
    let (word, _) = standing(world, o, code)?;
    Some(format!("{}: {}", o.short, word.to_lowercase()))
}
/// Pick the organisation on the map from a list under the legend.
pub(crate) fn map_choice(ui: &mut Ui, world: &World) {
    let Some(state) = state(world) else {
        return;
    };
    let Some(now) = on_map(world) else {
        return;
    };
    let mut chosen = now.id;
    egui::ComboBox::from_id_salt("map-organisation")
        .width(160.0)
        .selected_text(RichText::new(&now.short).font(bold(13.5)))
        .show_ui(ui, |ui| {
            for o in &state.statecraft.orgs.list {
                ui.selectable_value(&mut chosen, o.id, &o.short)
                    .on_hover_text(&o.name);
            }
        });
    if chosen != now.id {
        SHOWN.store(chosen, Ordering::Relaxed);
    }
}
pub(in crate::grand) use votes::vote_terms;
