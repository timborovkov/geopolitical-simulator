//! World council panel: crises, the assembly, organisations and intelligence.
mod alliances;
mod assembly;
mod board;
pub(super) mod emblems;
mod flashpoints;
mod maps;
pub(crate) mod orgs;
#[cfg(test)]
mod tests;
pub(super) use alliances::{hesitant, interests};
pub(super) use board::demands;
pub(super) use maps::{hint, legend, shade};

use super::alerts::{Alert, AlertTarget};
use super::intelligence::Office;
use super::*;
use alliances::Alliances;
use assembly::Assembly;
use board::Board;
use flashpoints::Flashpoints;
use orgs::Orgs;

pub(super) const FOR: Color32 = GOOD;
pub(super) const AGAINST: Color32 = BAD;
/// Colours of the two sides of a crisis: the one demanding, the one resisting.
pub(super) const CLAIMANT: Color32 = Color32::from_rgb(236, 146, 74);
pub(super) const DEFENDER: Color32 = Color32::from_rgb(92, 164, 226);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Crises,
    Flashpoints,
    Alliances,
    Assembly,
    Organisations,
    Intelligence,
}
#[derive(Default)]
pub struct Council {
    page: Page,
    board: Board,
    flashpoints: Flashpoints,
    alliances: Alliances,
    assembly: Assembly,
    pub orgs: Orgs,
    spies: Office,
}
impl Council {
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let Some(state) = state(world) else {
            empty(ui, "gavel", "This campaign has no grand-strategy layer.");
            return None;
        };
        let s = &state.statecraft;
        let mut outcome = offers(ui, content, world, s);
        let count = |label: &str, n: usize| {
            if n == 0 {
                label.to_owned()
            } else {
                format!("{label} ({n})")
            }
        };
        let labels = [
            (Page::Crises, count("Crises", s.crises.len())),
            (
                Page::Flashpoints,
                count(
                    "Flashpoints",
                    s.flashpoints.iter().filter(|f| f.heat >= CLASH_AT).count(),
                ),
            ),
            (Page::Alliances, "Alliances".into()),
            (Page::Assembly, count("Assembly", s.docket.len())),
            (Page::Organisations, "Organisations".into()),
            (Page::Intelligence, "Intelligence".into()),
        ];
        let options: Vec<(Page, &str)> = labels.iter().map(|(p, l)| (*p, l.as_str())).collect();
        tabs(ui, &mut self.page, &options);
        ui.add_space(2.0);
        match self.page {
            Page::Crises => self.board.show(ui, content, world, state),
            Page::Flashpoints => self.flashpoints.show(ui, content, world, state),
            Page::Alliances => self.alliances.show(ui, content, world, state),
            Page::Assembly => self.assembly.show(ui, content, world, state),
            Page::Organisations => {
                let (out, assembly) = self.orgs.show(ui, content, world, state);
                if assembly {
                    self.page = Page::Assembly;
                }
                out
            }
            Page::Intelligence => self.spies.show(ui, content, world, state),
        }
        .or(outcome.take())
    }
    /// Turn to one organisation, at its votes or at its front page.
    pub fn open_organisation(&mut self, org: u64, votes: bool) {
        self.page = Page::Organisations;
        self.orgs.look_at(org, votes);
    }
    /// Turn to the secret service, at one country's file or at matters at home.
    pub fn open_intelligence(&mut self, target: Option<CountryId>) {
        self.page = Page::Intelligence;
        self.spies.look_at(target);
    }
}
pub(super) fn craft(order: StatecraftOrder) -> StrategyAction {
    StrategyAction::Statecraft(order)
}
/// Offers from other governments wait at the top of every page.
fn offers(ui: &mut Ui, content: &Content, world: &World, s: &StatecraftState) -> Option<Outcome> {
    let mut outcome = None;
    for offer in &s.offers {
        theme::card(ui, |ui| {
            outcome = offer_card(ui, content, world, s, offer).or(outcome.take());
        });
    }
    outcome
}
pub(super) fn offer_title(
    content: &Content,
    s: &StatecraftState,
    offer: &StatecraftOffer,
) -> String {
    let them = name_of(content, &offer.from.0);
    match &offer.kind {
        StatecraftOfferKind::Treaty(_) => format!("{them} proposes a treaty"),
        StatecraftOfferKind::Embassy(EmbassyOffer::Visit) => {
            format!("{them} proposes a state visit")
        }
        StatecraftOfferKind::Embassy(EmbassyOffer::Raise(level)) => {
            format!("{them} proposes {}", level.label().to_lowercase())
        }
        StatecraftOfferKind::JoinOrg { org } => format!(
            "{them} invites you to the {}",
            s.orgs.get(*org).map_or("table", |o| o.name.as_str())
        ),
        StatecraftOfferKind::Trade(appeal) => appeal_title(content, &them, appeal),
        StatecraftOfferKind::Ally(_) => ally_request_title(&them, &offer.kind),
    }
}
fn offer_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    s: &StatecraftState,
    offer: &StatecraftOffer,
) -> Option<Outcome> {
    ui.horizontal(|ui| {
        theme::flag(ui, &offer.from.0, 22.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let title = offer_title(content, s, offer);
            ui.add(egui::Label::new(RichText::new(title).font(bold(15.0)).color(PARCHMENT)).wrap());
            note(
                ui,
                format!("Answer within {}.", span(days_left(world, offer.expires))),
            );
        });
    });
    offer_terms(ui, content, world, offer)
}
/// What an offer means and the two answers to it.
pub(super) fn offer_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    offer: &StatecraftOffer,
) -> Option<Outcome> {
    let answer = |accept| {
        craft(StatecraftOrder::AnswerOffer {
            offer: offer.id,
            accept,
        })
    };
    if let StatecraftOfferKind::Treaty(draft) = &offer.kind {
        two_lists(
            ui,
            content,
            ("You receive", &draft.give),
            ("You promise", &draft.want),
        );
    }
    match world.strategy_quote(content, &world.player, &answer(true)) {
        Ok(q) => {
            for text in q
                .lines
                .iter()
                .filter(|l| !l.starts_with("You promise") && !l.starts_with("You receive"))
            {
                note(ui, text);
            }
        }
        Err(reason) => note(ui, reason),
    }
    let mut outcome = None;
    ui.columns(2, |cells| {
        outcome = prime_order_button(
            &mut cells[0],
            content,
            world,
            answer(true),
            "Accept",
            "check",
        );
        outcome = order_button(
            &mut cells[1],
            content,
            world,
            answer(false),
            "Decline",
            "close",
        )
        .or(outcome.take());
    });
    outcome
}
/// Articles of a deal side by side.
pub(super) fn two_lists(
    ui: &mut Ui,
    content: &Content,
    left: (&str, &[TreatyArticle]),
    right: (&str, &[TreatyArticle]),
) {
    ui.columns(2, |cells| {
        for (ui, ((title, list), color)) in cells.iter_mut().zip([(left, GOOD), (right, WARN)]) {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(title).font(bold(13.0)).color(color));
            if list.is_empty() {
                note(ui, "Nothing");
            }
            for x in list {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.label(icon_text(article_icon(x), 15.0, color));
                    ui.add(
                        egui::Label::new(
                            RichText::new(article_text(content, x))
                                .font(body(13.5))
                                .color(PARCHMENT),
                        )
                        .truncate(),
                    );
                });
            }
        }
    });
}
pub(super) fn article_icon(article: &TreatyArticle) -> &'static str {
    use TreatyArticle as A;
    match article {
        A::TradeAccess => "package",
        A::MilitaryTransit => "truck",
        A::BasingRights => "anchor",
        A::Investment => "factory",
        A::TechnologySharing => "cpu",
        A::ArmsSales => "crosshair",
        A::EnergySupply => "lightning",
        A::DebtRelief => "vault",
        A::NonInterference { .. } => "prohibit",
        A::SphereRecognition { .. } => "globe",
        A::JointResearch => "flask",
        A::IntelligenceSharing => "detective",
        A::Extradition => "fingerprint",
        A::PoliticalReform => "scales",
        A::CouncilSupport => "gavel",
        A::Favour => "handshake",
        A::Cash { .. } => "coins",
        A::Trade(t) => super::trade::trade_article_icon(t),
        A::Nuclear(_) => "radioactive",
    }
}
/// Names too long for their place under a flag. The hover gives them in full.
fn short_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "GBR" => "Britain",
        "ARE" => "UAE",
        "BIH" => "Bosnia",
        "CAF" => "C. Africa",
        "DOM" => "Dominican R.",
        "GNQ" => "Eq. Guinea",
        "PNG" => "Papua N. G.",
        "SLB" => "Solomon Is.",
        "STP" => "São Tomé",
        "TTO" => "Trinidad",
        _ => return None,
    })
}
/// Governments to choose one from, each by flag and name.
pub(super) fn flag_picker(
    ui: &mut Ui,
    content: &Content,
    options: &[CountryId],
    chosen: &mut Option<CountryId>,
    tip: impl Fn(&CountryId) -> Vec<String>,
) {
    if chosen.as_ref().is_some_and(|c| !options.contains(c)) {
        *chosen = None;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for code in options {
            let name = name_of(content, &code.0);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(76.0, 46.0), Sense::click());
            let marked = chosen.as_ref() == Some(code);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, marked, &name)
            });
            let p = ui.painter();
            let lit = marked || response.hovered();
            p.rect_filled(rect, 1.0, if lit { RAISED_HOVER } else { ROW });
            let flag = Rect::from_center_size(
                Pos2::new(rect.center().x, rect.top() + 16.0),
                Vec2::new(30.0, 21.0),
            );
            paint_flag(ui.ctx(), p, flag, &code.0);
            line(
                p,
                Pos2::new(rect.center().x, rect.bottom() - 9.0),
                Align2::CENTER_CENTER,
                short_name(&code.0).unwrap_or(&name),
                body(11.5),
                if lit { PARCHMENT } else { MUTED },
                rect.width() - 4.0,
            );
            if lit {
                p.rect_stroke(
                    rect,
                    1.0,
                    Stroke::new(2.0_f32, if marked { BRASS_BRIGHT } else { LINE }),
                    StrokeKind::Inside,
                );
            }
            let response = response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_ui(|ui| {
                    ui.set_max_width(260.0);
                    ui.label(RichText::new(&name).font(display(16.0)).color(BRASS_BRIGHT));
                    for text in tip(code) {
                        note(ui, text);
                    }
                });
            if response.clicked() {
                *chosen = (!marked).then(|| code.clone());
            }
        }
    });
}
/// Reasons behind a number, with a heading of the caller's choice.
pub(super) fn reasons_ui(ui: &mut Ui, title: &str, a: &Acceptance, verdict: &str, color: Color32) {
    let lines: Vec<_> = a
        .reasons
        .iter()
        .map(|(label, v)| {
            (
                label.clone(),
                theme::signed(i64::from(*v)),
                sign_color(i64::from(*v)),
            )
        })
        .collect();
    breakdown(
        ui,
        title,
        (theme::signed(i64::from(a.score())), color),
        &lines,
    );
    ui.label(RichText::new(verdict).font(bold(15.0)).color(color));
}
/// A small caption above a control.
pub(super) fn caption(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(bold(13.0)).color(MUTED));
}

/// Crises, council votes and offers that want the player's attention.
pub(super) fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let mut found = vec![];
    let Some(state) = state(world) else {
        return found;
    };
    let s = &state.statecraft;
    let me = &world.player;
    let mut add = |icon, color, title: String, text: String| {
        found.push(Alert {
            icon,
            color,
            title,
            text,
            target: AlertTarget::Council,
        });
    };
    for f in &s.flashpoints {
        let d = f.id.info();
        if f.heat >= CLASH_AT && d.stake(me).is_some_and(|x| x.weight >= 2) {
            add(
                "fire",
                BAD,
                format!("{} is on the edge", d.name),
                format!("Heat {} of 100: fighting can begin in any month.", f.heat),
            );
        }
    }
    for b in s.alliances.iter().filter(|b| b.joins(me)) {
        if let Some(n) = b.notice.as_ref().filter(|n| &n.by != me) {
            add(
                "hourglass",
                WARN,
                format!("{} leaves your alliance", name_of(content, &n.by.0)),
                format!("It ends in {}.", span(days_left(world, n.ends))),
            );
        }
    }
    for c in &s.crises {
        let left = span(days_left(world, c.phase_ends));
        if let Some(claimant) = c.leads(me) {
            let them = name_of(content, &c.leader(!claimant).0);
            let brink = c.phase == CrisisPhase::Brink;
            add(
                "warning",
                if brink { BAD } else { WARN },
                format!("Crisis with {them}"),
                match (claimant, brink) {
                    (true, true) => {
                        format!("{left} left to go to war, settle or back down.")
                    }
                    (false, true) => format!("On the brink. {them} decides within {left}."),
                    _ => format!("{}: {left} left in this phase.", c.phase.label()),
                },
            );
        }
    }
    if let Some(o) = s.offers.iter().min_by_key(|o| o.expires) {
        add(
            "envelope",
            BRASS_BRIGHT,
            format!("Proposal from {}", name_of(content, &o.from.0)),
            format!("{} left to answer.", span(days_left(world, o.expires))),
        );
    }
    let mine = |m: &&CouncilMotion| m.motion.target() == Some(me);
    if let Some(m) = s.docket.iter().find(mine) {
        add(
            "gavel",
            BAD,
            "The council debates us".into(),
            format!(
                "\"{}\" is voted on in {}. Lobby against it.",
                sim_core::with_articles(&motion_text(content, &m.motion)),
                span(days_left(world, m.vote_on))
            ),
        );
    } else if let Some(m) = s
        .docket
        .iter()
        .find(|m| !m.ballots.contains_key(me) && m.sponsor.as_ref() != Some(me))
        && days_left(world, m.vote_on) <= 30
    {
        add(
            "gavel",
            BRASS_BRIGHT,
            "A council vote is near".into(),
            format!(
                "Your delegation has no instructions on \"{}\".",
                sim_core::with_articles(&motion_text(content, &m.motion))
            ),
        );
    }
    let infamy = world.infamy(me);
    if let Some(c) = s.containment(me) {
        add(
            "skull",
            BAD,
            "A coalition contains you".into(),
            format!(
                "{} governments work together against you. It dissolves once infamy falls below {}.",
                c.members.len(),
                CONTAINMENT_AT - 15
            ),
        );
    } else if infamy >= CONTAINMENT_AT - 12 {
        add(
            "skull",
            WARN,
            "The world grows alarmed".into(),
            format!("Infamy is {infamy}. At {CONTAINMENT_AT} others unite against you."),
        );
    }
    found.extend(orgs::alerts(content, world));
    found
}
