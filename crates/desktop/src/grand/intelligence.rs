//! The secret service: what it knows, who works where, what is planned and what
//! threatens the country at home.
mod abroad;
mod home;
mod reports;
mod service;
#[cfg(test)]
mod tests;
pub(super) use reports::range;
pub use reports::section;

use super::alerts::{Alert, AlertTarget};
use super::council::{caption, craft};
use super::lens::{QUIET, Shade};
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Abroad,
    Reports,
    Home,
    Service,
}
/// What the intelligence screen remembers between frames.
#[derive(Default)]
pub struct Office {
    page: Page,
    /// The country under the lamp on the page about networks.
    target: Option<CountryId>,
    operation: Option<OperationKind>,
    approach: Option<SpyApproach>,
    /// The officer whose posting is being chosen.
    officer: Option<u64>,
    cover: Option<Cover>,
    candidates: bool,
}
impl Office {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let e = &state.statecraft.espionage;
        let matters = if e.dilemmas.is_empty() {
            "At home".to_owned()
        } else {
            format!("At home ({})", e.dilemmas.len())
        };
        tabs(
            ui,
            &mut self.page,
            &[
                (Page::Abroad, "Abroad"),
                (Page::Reports, "Reports"),
                (Page::Home, matters.as_str()),
                (Page::Service, "The service"),
            ],
        );
        match self.page {
            Page::Abroad => self.abroad(ui, content, world, state),
            Page::Reports => self.reports(ui, content, world, state),
            Page::Home => home::show(ui, content, world, state),
            Page::Service => self.service(ui, content, world, state),
        }
    }
    /// Go straight to one country's page.
    pub fn look_at(&mut self, target: Option<CountryId>) {
        self.page = if target.is_some() {
            Page::Abroad
        } else {
            Page::Home
        };
        self.target = target;
        self.operation = None;
    }
}
fn intel(order: IntelligenceOrder) -> StrategyAction {
    craft(StatecraftOrder::Intelligence(order))
}
pub(super) fn coverage_color(coverage: i32) -> Color32 {
    match coverage {
        ..25 => Color32::from_rgb(128, 70, 74),
        25..45 => Color32::from_rgb(196, 124, 64),
        45..65 => Color32::from_rgb(204, 176, 82),
        65..85 => Color32::from_rgb(98, 158, 132),
        _ => Color32::from_rgb(92, 184, 208),
    }
}
/// Reasons as fitted lines, for panels that may be narrow.
fn reasons(ui: &mut Ui, title: &str, total: &str, color: Color32, parts: &[(String, i32)]) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        let mut row = |left: &str, right: &str, font: FontId, ink: Color32, end: Color32| {
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
            let p = ui.painter();
            let y = rect.center().y;
            let at = p.text(
                Pos2::new(rect.right(), y),
                Align2::RIGHT_CENTER,
                right,
                bold(13.5),
                end,
            );
            line(
                p,
                Pos2::new(rect.left(), y),
                Align2::LEFT_CENTER,
                left,
                font,
                ink,
                at.left() - rect.left() - 8.0,
            );
        };
        row(title, total, bold(13.5), PARCHMENT, color);
        for (label, v) in parts {
            row(
                label,
                &theme::signed(i64::from(*v)),
                body(13.0),
                MUTED,
                MUTED,
            );
        }
    });
}
fn bullet(ui: &mut Ui, icon: &str, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(icon_text(icon, 15.0, color));
        ui.add(egui::Label::new(RichText::new(text).font(body(13.5)).color(PARCHMENT)).wrap());
    });
}
/// A name with a flag in front, as the heading of a card.
fn heading(ui: &mut Ui, content: &Content, code: &CountryId) {
    ui.horizontal(|ui| {
        theme::flag(ui, &code.0, 20.0);
        ui.label(
            RichText::new(name_of(content, &code.0))
                .font(display(17.0))
                .color(PARCHMENT),
        );
    });
}
fn dilemma_icon(kind: &DilemmaKind) -> &'static str {
    match kind {
        DilemmaKind::Complication { .. } => "path",
        DilemmaKind::Suspect { .. } => "fingerprint",
        DilemmaKind::Scandal => "newspaper",
        DilemmaKind::ProudChief => "crown",
        DilemmaKind::WalkIn { .. } => "suitcase",
    }
}
/// The country a matter is about, or the player's own.
pub fn dilemma_flag<'a>(world: &'a World, d: &'a Dilemma) -> &'a CountryId {
    match &d.kind {
        DilemmaKind::Complication { target, .. } | DilemmaKind::WalkIn { target, .. } => target,
        _ => &world.player,
    }
}
/// The story and every answer with its price and results.
pub fn dilemma_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    d: &Dilemma,
) -> Option<Outcome> {
    note(ui, d.story(content, world));
    let answers = d.answers();
    let mut outcome = None;
    for (option, a) in answers.iter().enumerate() {
        let action = intel(IntelligenceOrder::Settle {
            dilemma: d.id,
            option,
        });
        let quote = world.strategy_quote(content, &world.player, &action);
        ui.add_space(3.0);
        if order_response(ui, a.label, dilemma_icon(&d.kind), &quote, Tone::Plain).clicked() {
            outcome = Some(Outcome::Order(action));
        }
        if let Err(reason) = &quote {
            note(ui, reason);
        }
        note(ui, a.lines.join(". ") + ".");
    }
    if let Some(last) = answers.last() {
        note(
            ui,
            format!(
                "If you do not decide by {}: {}.",
                short_date(d.expires),
                last.label.to_lowercase()
            ),
        );
    }
    outcome
}
/// Matters on the desk, prisoners and work under way that need a look.
pub fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let mut found = vec![];
    let Some(state) = state(world) else {
        return found;
    };
    let e = &state.statecraft.espionage;
    let me = &world.player;
    if let Some(d) = e.dilemmas.iter().min_by_key(|d| (d.expires, d.id)) {
        found.push(Alert {
            icon: dilemma_icon(&d.kind),
            color: WARN,
            title: d.title().into(),
            text: format!("{} left to decide.", span(days_left(world, d.expires))),
            target: AlertTarget::Decisions,
        });
    }
    if let Some(o) = e
        .officers
        .iter()
        .find(|o| &o.owner == me && o.held_by.is_some())
        && let Some(holder) = &o.held_by
    {
        found.push(Alert {
            icon: "lock",
            color: BRASS_BRIGHT,
            title: "One of ours is in prison".into(),
            text: format!(
                "{} is held in {}. Offer an exchange or a payment.",
                o.name,
                name_of(content, &holder.0)
            ),
            target: AlertTarget::Intelligence(None),
        });
    }
    if let Some(p) = world.odd_questions(me).first()
        && world.service(me).is_some_and(|s| s.protected != Some(*p))
    {
        found.push(Alert {
            icon: "eye",
            color: WARN,
            title: "Somebody is asking odd questions".into(),
            text: format!(
                "They are about this: {}. You can put a guard on it.",
                p.label().to_lowercase()
            ),
            target: AlertTarget::Intelligence(None),
        });
    }
    found
}

// ---- Map mode --------------------------------------------------------------

pub fn shade(world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    let who = id(code);
    let me = &world.player;
    if &who == me {
        return Some(Shade::plain(PARCHMENT.gamma_multiply(0.85)));
    }
    state.nations.contains_key(&who).then(|| Shade {
        fill: coverage_color(world.coverage(me, &who)),
        stripe: world.network(me, &who).map(|_| PARCHMENT),
    })
}
pub fn legend() -> Vec<(Color32, String)> {
    [90, 70, 50, 30, 10]
        .into_iter()
        .map(|c| {
            (
                coverage_color(c),
                format!("What you know is {}", confidence_word(c)),
            )
        })
        .chain([
            (PARCHMENT, "Striped: you run a network there".into()),
            (QUIET, "Not watched".into()),
        ])
        .collect()
}
pub fn hint(world: &World, code: &str) -> Option<String> {
    let who = id(code);
    let me = &world.player;
    if &who == me || !state(world)?.nations.contains_key(&who) {
        return None;
    }
    let c = world.coverage(me, &who);
    Some(match world.network(me, &who) {
        Some(n) => format!(
            "You see {c}% of what goes on. Network strength {}",
            n.strength
        ),
        None => format!("You see {c}% of what goes on. No network"),
    })
}
