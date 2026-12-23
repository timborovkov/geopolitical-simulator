//! Embassies: the player's network at a glance, one house in detail, incidents and the map.
use super::alerts::{Alert, AlertTarget};
use super::council::{caption, craft};
use super::lens::{QUIET, Shade};
use super::*;
#[cfg(test)]
mod tests;

/// The pages behind the overview of diplomacy.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Board {
    #[default]
    Relations,
    Embassies,
    Statehood,
}
/// What the diplomacy screen remembers about embassies between frames.
#[derive(Default)]
pub struct Desk {
    network: Board,
    /// The list of candidates is open for this capital.
    choosing: Option<CountryId>,
}
fn embassy(order: EmbassyOrder) -> StrategyAction {
    craft(StatecraftOrder::Embassy(order))
}
fn level_color(level: Ties) -> Color32 {
    match level {
        Ties::Severed => Color32::from_rgb(196, 62, 56),
        Ties::Interests => Color32::from_rgb(214, 128, 62),
        Ties::Charge => Color32::from_rgb(212, 180, 86),
        Ties::Embassy => Color32::from_rgb(86, 152, 196),
        Ties::Mission => Color32::from_rgb(92, 184, 128),
    }
}
fn level_icon(level: Ties) -> &'static str {
    match level {
        Ties::Severed => "prohibit",
        Ties::Interests => "key",
        Ties::Charge => "flag",
        Ties::Embassy => "bank",
        Ties::Mission => "buildings",
    }
}
fn calling_icon(calling: Calling) -> &'static str {
    match calling {
        Calling::Career => "suitcase",
        Calling::Trader => "storefront",
        Calling::Confidant => "crown",
        Calling::Spymaster => "detective",
        Calling::General => "medal",
        Calling::Scholar => "scroll",
    }
}
/// Five steps from no relations to a large mission.
fn ladder(p: &Painter, rect: Rect, level: Ties) {
    let steps = Ties::ALL.len() as f32;
    let width = (rect.width() - 2.0 * (steps - 1.0)) / steps;
    for i in 0..Ties::ALL.len() {
        let x = rect.left() + i as f32 * (width + 2.0);
        let step = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(width, rect.height()));
        let on = i <= level as usize;
        p.rect_filled(step, 1.0, if on { level_color(level) } else { INK });
    }
}
fn title(world: &World, content: &Content, owner: &CountryId, calling: Calling) -> &'static str {
    calling_title(world.governing_regime(content, owner).ok(), calling)
}
/// Who sits in `owner`'s house in `host`, in a few words.
fn occupant(world: &World, content: &Content, owner: &CountryId, host: &CountryId) -> String {
    let ours = &world.player == owner;
    let link = state(world).and_then(|s| s.statecraft.embassies.link(owner, host));
    let Some(link) = link.filter(|l| l.level >= Ties::Embassy) else {
        return world.ties(owner, host).label().into();
    };
    let post = link.post(owner);
    match (&post.ambassador, post.recalled_until) {
        (Some(a), Some(_)) => format!("{}, called home", a.name),
        (Some(a), None) => format!(
            "{}, {}",
            a.name,
            title(world, content, owner, a.calling).to_lowercase()
        ),
        (None, _) if ours => "The ambassador's desk is empty".into(),
        (None, _) => "No ambassador at present".into(),
    }
}
/// Marks for a house that needs a look, with a sentence each.
fn marks(world: &World, host: &CountryId) -> Vec<(&'static str, Color32, String)> {
    let me = &world.player;
    let mut found = vec![];
    let Some(e) = state(world).map(|s| &s.statecraft.embassies) else {
        return found;
    };
    if e.troubles.iter().any(|t| t.involves(host)) {
        found.push(("warning", BAD, "An incident needs your decision.".into()));
    }
    if let Some(l) = e.link(me, host) {
        let post = l.post(me);
        if l.level >= Ties::Embassy && post.ambassador.is_none() {
            found.push(("user", WARN, "Nobody runs this embassy.".into()));
        }
        if let Some(day) = post.recalled_until {
            found.push((
                "exit",
                WARN,
                format!(
                    "Your ambassador is at home until {} at the latest.",
                    short_date(day)
                ),
            ));
        }
        if post.staff_lost > 0 {
            found.push((
                "users",
                BAD,
                "Expulsions have thinned out your staff.".into(),
            ));
        }
        if l.post(host).recalled_until.is_some() {
            found.push((
                "exit",
                BAD,
                "They have called their ambassador home.".into(),
            ));
        }
    }
    if let Some(r) = e.reports.get(host) {
        found.push(match &r.intention {
            Intention::Demand(_) | Intention::Hostile | Intention::Resolve { firm: true } => {
                ("envelope", BAD, "Your ambassador sends a warning.".into())
            }
            _ => ("envelope", GOOD, "Your ambassador sends good news.".into()),
        });
    }
    found
}
impl Desk {
    /// Three pages on the diplomacy screen. `Some` means this page drew itself.
    pub fn page(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Option<Outcome>> {
        if unions::asked_for(ui.ctx()) {
            self.network = Board::Statehood;
        }
        tabs(
            ui,
            &mut self.network,
            &[
                (Board::Relations, "Relations"),
                (Board::Embassies, "Embassies"),
                (Board::Statehood, "Union and statehood"),
            ],
        );
        match self.network {
            Board::Relations => None,
            Board::Embassies => Some(network(ui, content, world)),
            Board::Statehood => Some(unions::show(ui, content, world)),
        }
    }
    /// The part of another power's page that is about diplomats.
    pub fn section(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        other: &CountryId,
    ) -> Option<Outcome> {
        let state = state(world)?;
        let me = &world.player;
        let level = world.ties(me, other);
        let mut outcome = None;
        theme::section(ui, "Embassies");
        ui.horizontal(|ui| {
            ui.label(icon_text(level_icon(level), 22.0, level_color(level)));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    RichText::new(level.label())
                        .font(bold(15.0))
                        .color(PARCHMENT),
                );
                let (rect, _) = ui.allocate_exact_size(Vec2::new(120.0, 7.0), Sense::hover());
                ladder(ui.painter(), rect, level);
            });
        });
        note(ui, level.about());
        if let Some(history) =
            opening_ties_note(me, other).filter(|_| opening_ties(me, other) == level)
        {
            note(ui, format!("In January 2000: {history}"));
        }
        for t in &state.statecraft.embassies.troubles {
            if t.involves(other) {
                outcome = trouble_card(ui, content, world, t).or(outcome);
            }
        }
        if level > Ties::Severed {
            for (owner, host, heading) in
                [(me, other, "Your people there"), (other, me, "Theirs here")]
            {
                caption(ui, heading);
                let a = world.ambassador(owner, host);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(icon_text(
                        a.map_or("user", |a| calling_icon(a.calling)),
                        17.0,
                        if a.is_some() { BRASS } else { MUTED },
                    ));
                    ui.add(
                        egui::Label::new(
                            RichText::new(occupant(world, content, owner, host))
                                .font(body(14.0))
                                .color(PARCHMENT),
                        )
                        .wrap(),
                    );
                });
                if let Some(a) = a.filter(|_| owner == me) {
                    note(ui, format!("{}.", a.calling.strength()));
                    note(
                        ui,
                        format!(
                            "{}. Serves until {}.",
                            a.calling.weakness(),
                            short_date(a.until)
                        ),
                    );
                }
            }
            for (icon, color, text) in marks(world, other) {
                if icon == "envelope" {
                    continue;
                }
                bullet(ui, icon, color, &text);
            }
        }
        if let Some(r) = state.statecraft.embassies.reports.get(other) {
            bullet(
                ui,
                "envelope",
                INFO,
                &format!(
                    "Report of {}: {}",
                    short_date(r.day),
                    world.intention_text(content, other, &r.intention)
                ),
            );
        }
        caption(ui, "What your embassy does");
        for (text, good) in world.embassy_work(me, other) {
            bullet(
                ui,
                if good { "check" } else { "minus" },
                if good { GOOD } else { WARN },
                &text,
            );
        }
        ui.add_space(3.0);
        outcome = self.actions(ui, content, world, other, level).or(outcome);
        outcome
    }
    fn actions(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        other: &CountryId,
        level: Ties,
    ) -> Option<Outcome> {
        use EmbassyOrder as E;
        let me = &world.player;
        let target = || other.clone();
        let link = state(world)?.statecraft.embassies.link(me, other);
        let away = link.is_some_and(|l| l.post(me).recalled_until.is_some());
        let mut outcome = None;
        // (order, words, icon, what to ask first)
        let mut list: Vec<(E, String, &str, Option<&str>)> = vec![];
        if let Some(next) = level.raised() {
            let words = match next {
                Ties::Severed | Ties::Interests => "Open interests sections",
                Ties::Charge => "Send a chargé d'affaires",
                Ties::Embassy => "Open embassies",
                Ties::Mission => "Enlarge the mission",
            };
            list.push((E::Raise { target: target() }, words.into(), "bank", None));
        }
        if level >= Ties::Embassy {
            list.push((
                E::Visit { target: target() },
                "State visit".into(),
                "airplane",
                None,
            ));
            list.push(if away {
                (
                    E::SendBack { target: target() },
                    "Send the ambassador back".into(),
                    "suitcase",
                    None,
                )
            } else {
                (
                    E::Recall { target: target() },
                    "Call the ambassador home".into(),
                    "exit",
                    None,
                )
            });
        }
        if level >= Ties::Charge {
            list.push((
                E::Summon { target: target() },
                "Call in their ambassador".into(),
                "chats",
                None,
            ));
            let answer = world.is_answer(me, other);
            list.push((
                E::Expel { target: target() },
                if answer {
                    "Expel theirs in return"
                } else {
                    "Expel diplomats"
                }
                .into(),
                "gavel",
                (!answer).then_some("They will most likely answer in kind."),
            ));
        }
        if level >= Ties::Charge {
            list.push((
                E::Lower { target: target() },
                "Downgrade relations".into(),
                "caret_down",
                Some("Going back up takes both sides."),
            ));
        }
        if level > Ties::Severed {
            list.push((
                E::Sever { target: target() },
                "Break off relations".into(),
                "prohibit",
                Some("No treaties, no warnings, and a year before talks can resume."),
            ));
        }
        let columns = action_columns(ui);
        grid(ui, &list, columns, |ui, (order, label, icon, warning)| {
            let action = embassy(order.clone());
            let pressed = match warning {
                Some(w) => confirm_order_button(ui, content, world, action, label, icon, w),
                None => order_button(ui, content, world, action, label, icon),
            };
            outcome = pressed.or(outcome.take());
        });
        if level >= Ties::Embassy && !away {
            let open = self.choosing.as_ref() == Some(other);
            let vacant = world.ambassador(me, other).is_none();
            let label = match (open, vacant) {
                (true, _) => "Hide the candidates",
                (_, true) => "Choose an ambassador",
                _ => "Replace the ambassador",
            };
            if order_response(ui, label, "users", &Ok(Quote::default()), Tone::Plain).clicked() {
                self.choosing = (!open).then(|| other.clone());
            }
            if open {
                for c in world.ambassador_candidates(content, me, other) {
                    theme::card(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(icon_text(calling_icon(c.calling), 22.0, BRASS));
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&c.name).font(bold(15.0)).color(PARCHMENT),
                                    )
                                    .wrap(),
                                );
                                note(ui, format!("{}, for {}", c.title, span(c.days)));
                            });
                        });
                        bullet(ui, "plus", GOOD, c.calling.strength());
                        bullet(ui, "minus", WARN, c.calling.weakness());
                        let action = embassy(E::Appoint {
                            target: other.clone(),
                            calling: c.calling,
                        });
                        let pressed =
                            order_button(ui, content, world, action, "Appoint", "signature");
                        if pressed.is_some() {
                            self.choosing = None;
                        }
                        outcome = pressed.or(outcome.take());
                    });
                }
                note(
                    ui,
                    "The ministry puts forward new names every three months.",
                );
            }
        }
        outcome
    }
}
fn bullet(ui: &mut Ui, icon: &str, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(icon_text(icon, 15.0, color));
        ui.add(egui::Label::new(RichText::new(text).font(body(13.5)).color(PARCHMENT)).wrap());
    });
}
/// Every capital with its level, ambassador and trouble.
fn network(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let state = state(world)?;
    let e = &state.statecraft.embassies;
    let me = &world.player;
    let mut outcome = None;
    theme::section(ui, "Your embassies");
    note(
        ui,
        "An embassy is a house with an ambassador. It stays, reports, and makes every other deal easier or harder. Envoys are something else: they travel, and work on one country at a time.",
    );
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for level in Ties::ALL.iter().rev() {
            let n = state
                .nations
                .keys()
                .filter(|c| *c != me && world.ties(me, c) == *level)
                .count();
            if n > 0 {
                chip(
                    ui,
                    level_icon(*level),
                    &format!("{} {n}", level.label()),
                    level_color(*level),
                )
                .on_hover_text(level.about());
            }
        }
    });
    for t in &e.troubles {
        outcome = trouble_card(ui, content, world, t).or(outcome);
    }
    let mut others: Vec<&CountryId> = state.nations.keys().filter(|c| *c != me).collect();
    others.sort_by_key(|c| (world.ties(me, c), name_of(content, &c.0)));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for other in others.into_iter().rev() {
            let level = world.ties(me, other);
            let name = name_of(content, &other.0);
            let (rect, response) = row(ui, 40.0, &format!("Embassy in {name}"), false);
            let p = ui.painter();
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(
                    Pos2::new(rect.left() + 28.0, rect.center().y),
                    Vec2::new(32.0, 24.0),
                ),
                &other.0,
            );
            let left = rect.left() + 54.0;
            let steps = Rect::from_min_size(
                Pos2::new(rect.right() - 72.0, rect.top() + 10.0),
                Vec2::new(62.0, 7.0),
            );
            ladder(p, steps, level);
            let signs = marks(world, other);
            let mut x = rect.right() - 17.0;
            for (icon, color, _) in signs.iter().take(3) {
                glyph(p, Pos2::new(x, rect.bottom() - 12.0), icon, 15.0, *color);
                x -= 19.0;
            }
            line(
                p,
                Pos2::new(left, rect.top() + 4.0),
                Align2::LEFT_TOP,
                &name,
                bold(14.5),
                PARCHMENT,
                steps.left() - left - 6.0,
            );
            line(
                p,
                Pos2::new(left, rect.bottom() - 5.0),
                Align2::LEFT_BOTTOM,
                &occupant(world, content, me, other),
                body(12.5),
                MUTED,
                x + 8.0 - left,
            );
            let response = response.on_hover_ui(|ui| {
                ui.set_max_width(290.0);
                ui.label(RichText::new(&name).font(display(16.0)).color(BRASS_BRIGHT));
                ui.label(RichText::new(level.label()).color(level_color(level)));
                for (text, good) in world.embassy_work(me, other) {
                    ui.label(RichText::new(text).color(if good { GOOD } else { WARN }));
                }
                for (_, color, text) in &signs {
                    ui.label(RichText::new(text).color(*color));
                }
                note(ui, "Click to open their page.");
            });
            if response.clicked() {
                outcome = Some(Outcome::OpenDiplomacy(other.clone()));
            }
        }
    });
    let held: Vec<&RegionalEmbassy> = e.regional_of(me).collect();
    let slots = world.regional_embassy_slots(content, me);
    theme::section(ui, "Regional embassies");
    note(
        ui,
        format!(
            "Large houses in smaller states: {} of {slots} staffed. Your share there stops drifting down {REGIONAL_HOLD} points sooner, and an envoy posted there wins {REGIONAL_HELP} point a month more.",
            held.len()
        ),
    );
    if held.is_empty() {
        empty(
            ui,
            "bank",
            "None yet. Open one from the page of a smaller state.",
        );
    }
    for r in held {
        let name = name_of(content, &r.state);
        let (rect, response) = row(ui, 34.0, &format!("Regional embassy in {name}"), false);
        let p = ui.painter();
        let y = rect.center().y;
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + 26.0, y), Vec2::new(32.0, 24.0)),
            &r.state,
        );
        line(
            p,
            Pos2::new(rect.left() + 52.0, y),
            Align2::LEFT_CENTER,
            &name,
            bold(14.5),
            PARCHMENT,
            rect.width() - 110.0,
        );
        let share = state
            .minors
            .get(&r.state)
            .and_then(|m| m.influence.get(me))
            .copied()
            .unwrap_or(0);
        p.text(
            Pos2::new(rect.right() - 10.0, y),
            Align2::RIGHT_CENTER,
            format!("{share}%"),
            bold(14.5),
            PARCHMENT,
        );
        if response.clicked() {
            outcome = Some(Outcome::SelectMinor(r.state.clone()));
        }
    }
    outcome
}
/// Open or close a large house in a smaller state.
pub fn regional(ui: &mut Ui, content: &Content, world: &World, code: &str) -> Option<Outcome> {
    let me = &world.player;
    let state = code.to_owned();
    let open = world.regional_embassy(me, code);
    let others: Vec<String> = self::state(world)?
        .statecraft
        .embassies
        .regional
        .iter()
        .filter(|r| r.state == code && &r.owner != me)
        .map(|r| name_of(content, &r.owner.0))
        .collect();
    if !others.is_empty() {
        note(ui, format!("Regional embassy of {}.", others.join(", ")));
    }
    if open {
        order_button(
            ui,
            content,
            world,
            embassy(EmbassyOrder::CloseRegional { state }),
            "Close the regional embassy",
            "bank",
        )
    } else {
        order_button(
            ui,
            content,
            world,
            embassy(EmbassyOrder::OpenRegional { state }),
            "Open a regional embassy",
            "bank",
        )
    }
}

// ---- Incidents -------------------------------------------------------------

fn trouble_icon(kind: TroubleKind) -> &'static str {
    match kind {
        TroubleKind::Spies => "detective",
        TroubleKind::Asylum => "key",
        TroubleKind::Crowd => "megaphone",
        TroubleKind::Accident => "warning",
        TroubleKind::Microphones => "ear",
        TroubleKind::Prisoner => "lock",
        TroubleKind::QuietWord => "chats",
    }
}
pub fn trouble_title(content: &Content, world: &World, t: &Trouble) -> String {
    let place = if t.owner == world.player {
        format!("your embassy in {}", name_of(content, &t.host.0))
    } else {
        format!("the embassy of {}", name_of(content, &t.owner.0))
    };
    with_articles(&format!("{}: {place}", t.kind.label()))
}
fn trouble_card(ui: &mut Ui, content: &Content, world: &World, t: &Trouble) -> Option<Outcome> {
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(icon_text(trouble_icon(t.kind), 20.0, WARN));
            ui.add(
                egui::Label::new(
                    RichText::new(trouble_title(content, world, t))
                        .font(bold(15.0))
                        .color(PARCHMENT),
                )
                .wrap(),
            );
        });
        trouble_terms(ui, content, world, t)
    })
    .inner
}
/// The story, every answer with its price, odds and results, and what happens unanswered.
pub fn trouble_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    t: &Trouble,
) -> Option<Outcome> {
    note(ui, t.story(content, &world.player));
    let answers = t.answers(&world.player);
    let mut outcome = None;
    for (option, answer) in answers.iter().enumerate() {
        let action = embassy(EmbassyOrder::Settle {
            trouble: t.id,
            option,
        });
        let quote = world.strategy_quote(content, &world.player, &action);
        ui.add_space(3.0);
        if order_response(ui, answer.label, trouble_icon(t.kind), &quote, Tone::Plain).clicked() {
            outcome = Some(Outcome::Order(action));
        }
        match &quote {
            Ok(q) => note(ui, q.lines.join(". ") + "."),
            Err(reason) => note(ui, reason),
        }
    }
    if let Some(last) = answers.last() {
        ui.add_space(3.0);
        note(
            ui,
            format!(
                "If you do not decide by {}: {}.",
                short_date(t.expires),
                last.label.to_lowercase()
            ),
        );
    }
    outcome
}
/// Empty desks, incidents and expulsions that want an answer.
pub fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let mut found = vec![];
    let Some(state) = state(world) else {
        return found;
    };
    let e = &state.statecraft.embassies;
    let me = &world.player;
    if let Some(t) = e.troubles.iter().min_by_key(|t| (t.expires, t.id)) {
        found.push(Alert {
            icon: trouble_icon(t.kind),
            color: WARN,
            title: trouble_title(content, world, t),
            text: format!("{} left to decide.", span(days_left(world, t.expires))),
            target: AlertTarget::Decisions,
        });
    }
    let others = || state.nations.keys().filter(|c| *c != me);
    if let Some(by) = others().find(|c| world.is_answer(me, c)) {
        found.push(Alert {
            icon: "gavel",
            color: BAD,
            title: "Your diplomats were expelled".into(),
            text: with_articles(&format!(
                "{} sent part of your embassy home. Expel theirs in return, or let it pass.",
                name_of(content, &by.0)
            )),
            target: AlertTarget::Diplomacy(by.clone()),
        });
    }
    let empty: Vec<&CountryId> = others()
        .filter(|c| {
            e.link(me, c)
                .is_some_and(|l| l.level >= Ties::Embassy && l.post(me).ambassador.is_none())
        })
        .collect();
    if let Some(first) = empty.first() {
        found.push(Alert {
            icon: "suitcase",
            color: BRASS_BRIGHT,
            title: if empty.len() == 1 {
                "An embassy without an ambassador".into()
            } else {
                format!("{} embassies without an ambassador", empty.len())
            },
            text: format!(
                "{}. Choose somebody, or the ministry sends its own pick within {VACANCY_DAYS} days.",
                empty
                    .iter()
                    .map(|c| name_of(content, &c.0))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            target: AlertTarget::Diplomacy((*first).clone()),
        });
    }
    found
}

// ---- Map mode --------------------------------------------------------------

const REGIONAL: Color32 = Color32::from_rgb(226, 196, 110);
const FOREIGN: Color32 = Color32::from_rgb(118, 112, 132);

pub fn shade(world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    let me = &world.player;
    let who = id(code);
    if &who == me {
        return Some(Shade::plain(PARCHMENT.gamma_multiply(0.85)));
    }
    if state.nations.contains_key(&who) {
        let trouble = state
            .statecraft
            .embassies
            .troubles
            .iter()
            .any(|t| t.involves(&who));
        return Some(Shade {
            fill: level_color(world.ties(me, &who)),
            stripe: trouble.then_some(BAD),
        });
    }
    if world.regional_embassy(me, code) {
        return Some(Shade::plain(REGIONAL));
    }
    state
        .statecraft
        .embassies
        .regional
        .iter()
        .any(|r| r.state == code)
        .then(|| Shade::plain(FOREIGN))
}
pub fn legend() -> Vec<(Color32, String)> {
    Ties::ALL
        .iter()
        .rev()
        .map(|l| (level_color(*l), l.label().to_owned()))
        .chain([
            (REGIONAL, "Your regional embassies".into()),
            (FOREIGN, "Regional embassies of others".into()),
            (QUIET, "Ordinary contacts only".into()),
        ])
        .collect()
}
pub fn hint(content: &Content, world: &World, code: &str) -> Option<String> {
    let state = state(world)?;
    let who = id(code);
    if who == world.player {
        return None;
    }
    if state.nations.contains_key(&who) {
        return Some(format!(
            "{}. {}",
            world.ties(&world.player, &who).label(),
            occupant(world, content, &world.player, &who)
        ));
    }
    let houses: Vec<String> = state
        .statecraft
        .embassies
        .regional
        .iter()
        .filter(|r| r.state == code)
        .map(|r| name_of(content, &r.owner.0))
        .collect();
    (!houses.is_empty()).then(|| format!("Regional embassy of {}", houses.join(", ")))
}
