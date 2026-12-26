//! Modal moments: decision events, foreign proposals and announcements.
use super::scenes::Scene;
use super::*;

const WIDTH: f32 = 580.0;

/// A decision set aside this session. It still expires on its own date.
type Shelved = std::collections::BTreeSet<(u64, u64)>;
fn shelf() -> egui::Id {
    egui::Id::new("shelved-decisions")
}
pub(super) fn shelved(ctx: &egui::Context, world: &World, id: u64) -> bool {
    ctx.data(|d| d.get_temp::<Shelved>(shelf()))
        .is_some_and(|s| s.contains(&(world.seed, id)))
}
fn shelve(ctx: &egui::Context, world: &World, id: u64) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Shelved>(shelf())
            .insert((world.seed, id));
    });
}
/// Bring back everything the player set aside, for alerts and the outliner.
pub fn reopen(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<Shelved>(shelf()));
    ctx.request_repaint();
}
/// True while a decision card is open; offers wait behind it.
pub fn deciding(ctx: &egui::Context, content: &Content, world: &World) -> bool {
    state(world).is_some_and(|s| next_decision(ctx, content, world, s).is_some())
}
/// True while a decision or proposal would cover the screen.
pub fn blocking(ctx: &egui::Context, content: &Content, world: &World) -> bool {
    state(world).is_some_and(|s| {
        nuclear::matter_waiting(ctx, world)
            || nuclear::launch_open(ctx, world)
            || unions::matter_waiting(ctx, world)
            || next_decision(ctx, content, world, s).is_some()
            || next_proposal(ctx, world, s).is_some()
            || next_letter(ctx, world, s).is_some()
    })
}
fn next_decision<'a>(
    ctx: &egui::Context,
    content: &Content,
    world: &World,
    state: &'a StrategyState,
) -> Option<(&'a PendingDecision, StoryCard)> {
    state
        .decisions
        .iter()
        .filter(|d| !shelved(ctx, world, d.id))
        .find_map(|d| Some((d, world.decision_card(content, d)?)))
}
fn next_proposal<'a>(
    ctx: &egui::Context,
    world: &World,
    state: &'a StrategyState,
) -> Option<&'a Proposal> {
    // War and peace come before trade and treaties.
    state
        .proposals
        .iter()
        .filter(|p| !shelved(ctx, world, p.id))
        .min_by_key(|p| {
            (
                matches!(p.kind, ProposalKind::Pact(_)),
                p.expires.units(),
                p.id,
            )
        })
}
/// A foreign government's written offer: peace terms, a treaty or an invitation.
enum Letter<'a> {
    Peace(&'a Settlement),
    Offer(&'a StatecraftOffer),
    Trouble(&'a Trouble),
    Clash(&'a Skirmish),
    Dilemma(&'a Dilemma),
    Loan(&'a LoanRequest),
    Rescue(&'a RescueOffer),
    /// A vote in an organisation the country is close to.
    Vote(&'a Organisation, &'a OrgMotion),
    /// A decision at home about an organisation.
    Home(&'a Organisation, &'a OrgHomeVote),
}
fn next_letter<'a>(
    ctx: &egui::Context,
    world: &'a World,
    state: &'a StrategyState,
) -> Option<Letter<'a>> {
    let peace = state.theatre.offers.iter();
    let offers = state.statecraft.offers.iter();
    let clashes = state.theatre.skirmishes.iter();
    clashes
        .filter(|c| !shelved(ctx, world, c.id))
        .map(Letter::Clash)
        .next()
        .or_else(|| {
            peace
                .filter(|o| !shelved(ctx, world, o.id))
                .map(Letter::Peace)
                .next()
        })
        .or_else(|| {
            offers
                .filter(|o| !shelved(ctx, world, o.id))
                .min_by_key(|o| (o.expires, o.id))
                .map(Letter::Offer)
        })
        .or_else(|| {
            let troubles = state.statecraft.embassies.troubles.iter();
            troubles
                .filter(|t| !shelved(ctx, world, t.id))
                .map(Letter::Trouble)
                .next()
        })
        .or_else(|| {
            let matters = state.statecraft.espionage.dilemmas.iter();
            matters
                .filter(|d| !shelved(ctx, world, d.id))
                .map(Letter::Dilemma)
                .next()
        })
        .or_else(|| {
            let offer = world.public_finance(&world.player)?.offer.as_ref();
            offer
                .filter(|o| !shelved(ctx, world, rescue_letter(o)))
                .map(Letter::Rescue)
        })
        .or_else(|| {
            let asked = state.finance.requests.iter();
            asked
                .filter(|r| !shelved(ctx, world, r.id))
                .map(Letter::Loan)
                .next()
        })
        .or_else(|| {
            (world.org_player_votes().into_iter())
                .filter(|(o, m)| o.close() && !shelved(ctx, world, m.id))
                .min_by_key(|(_, m)| (m.vote_on, m.id))
                .map(|(o, m)| Letter::Vote(o, m))
        })
        .or_else(|| {
            let orgs = &state.statecraft.orgs;
            (orgs.home.iter())
                .filter(|h| h.who == world.player && !shelved(ctx, world, h.id))
                // Whoever starts a farewell knows about it.
                .filter(|h| h.matter != OrgHomeMatter::Leave)
                .find_map(|h| Some(Letter::Home(orgs.get(h.org)?, h)))
        })
}
/// A rescue offer has no number of its own; its last day tells it apart.
fn rescue_letter(o: &RescueOffer) -> u64 {
    u64::MAX - u64::from(o.expires.units())
}
pub(super) fn modal<R>(ctx: &egui::Context, id: &str, body: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Modal::new(egui::Id::new(id))
        .frame(theme::window_frame().inner_margin(0))
        .backdrop_color(Color32::from_black_alpha(150))
        .show(ctx, |ui| {
            ui.set_width(WIDTH.min(ctx.content_rect().width() - 40.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            // A long letter on a low screen scrolls instead of leaving the screen.
            let room = ctx.content_rect().height() - 24.0;
            theme::on_material(ui, Vec2::ZERO, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(id)
                    .max_height(room)
                    .min_scrolled_height(room)
                    .auto_shrink([false, true])
                    .show(ui, body)
                    .inner
            })
        })
        .inner
}
pub(super) fn banner(ui: &mut Ui, scene: Scene, title: &str, caption: &str) -> Rect {
    let width = ui.available_width();
    // The picture gives way first when the screen is low.
    let low = (ui.ctx().content_rect().height() * 0.26).max(92.0);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(width, (width * 0.36).min(low)), Sense::hover());
    scenes::paint(ui.painter(), rect, scene);
    let p = ui.painter();
    // Atmospheric vignette + dark footing keep the title crisp over any scene.
    gradient(
        p,
        Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + 34.0)),
        Color32::from_black_alpha(120),
        Color32::TRANSPARENT,
    );
    gradient(
        p,
        Rect::from_min_max(
            Pos2::new(rect.left(), rect.bottom() - 116.0),
            rect.right_bottom() - Vec2::new(0.0, 2.0),
        ),
        Color32::TRANSPARENT,
        Color32::from_black_alpha(232),
    );
    let foot = Pos2::new(rect.left() + 22.0, rect.bottom() - 14.0);
    for (offset, color) in [
        (Vec2::new(0.0, 1.5), Color32::BLACK),
        (Vec2::ZERO, PARCHMENT),
    ] {
        line(
            p,
            foot + offset,
            Align2::LEFT_BOTTOM,
            title,
            shrink(p, title, 30.0, rect.width() - 44.0),
            color,
            rect.width() - 44.0,
        );
    }
    if !caption.is_empty() {
        let cap = fit(p, caption, bold(12.0), BRASS_BRIGHT, rect.width() - 60.0);
        let pill = Rect::from_min_size(
            Pos2::new(foot.x, foot.y - 42.0 - cap.size().y),
            cap.size() + Vec2::new(14.0, 6.0),
        );
        p.rect_filled(pill, 3.0, theme::INK.gamma_multiply(0.84));
        p.rect_stroke(
            pill,
            3.0,
            Stroke::new(1.0_f32, BRASS.gamma_multiply(0.65)),
            StrokeKind::Inside,
        );
        p.galley(pill.min + Vec2::new(7.0, 3.0), cap, BRASS_BRIGHT);
    }
    material::moulding(p, rect, rect.bottom() - 3.0);
    rect
}
pub(super) fn body_frame<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 22,
            right: 22,
            top: 16,
            bottom: 18,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            add(ui)
        })
        .inner
}
pub(super) fn story(ui: &mut Ui, text: &str) {
    ui.add(
        egui::Label::new(
            RichText::new(theme::told(text))
                .font(body(15.5))
                .line_height(Some(22.5))
                .color(PARCHMENT),
        )
        .wrap(),
    );
}
pub(super) fn later(ui: &mut Ui, world: &World, expires: CampaignDay, id: u64) {
    ui.horizontal(|ui| {
        ui.label(icon_text("hourglass", 14.0, MUTED));
        ui.label(
            RichText::new(format!(
                "{} left to respond",
                span(days_left(world, expires))
            ))
            .font(body(13.5))
            .color(MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            // Escape sets the open card aside, one card per press.
            let escape = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            if ui
                .add(
                    egui::Button::new(RichText::new("Decide later").font(bold(13.5)).color(MUTED))
                        .frame(false),
                )
                .on_hover_text("Minimise for now. The alert bar keeps it accessible.")
                .clicked()
                || escape
            {
                shelve(ui.ctx(), world, id);
            }
        });
    });
}
fn tone_color(tone: i32) -> Color32 {
    match tone.signum() {
        1 => GOOD,
        -1 => BAD,
        _ => MUTED,
    }
}
/// One element of an option before it is painted.
struct Piece<'a> {
    at: Vec2,
    galley: std::sync::Arc<egui::Galley>,
    icon: Option<&'a str>,
    color: Color32,
    pill: bool,
}
/// Lays out an option's words from top to bottom so the button can grow to fit them.
struct Sheet<'a> {
    pieces: Vec<Piece<'a>>,
    odds_bar: Option<(f32, i32)>,
    room: f32,
    y: f32,
}
impl<'a> Sheet<'a> {
    fn text(&mut self, p: &Painter, text: String, font: FontId, color: Color32) {
        let galley = p.layout(theme::told(&text), font, color, self.room);
        let height = galley.size().y;
        self.pieces.push(Piece {
            at: Vec2::new(0.0, self.y),
            galley,
            icon: None,
            color,
            pill: false,
        });
        self.y += height + 3.0;
    }
    fn tags(&mut self, p: &Painter, tags: &'a [StoryTag], indent: f32) {
        let mut x = indent;
        for tag in tags {
            let color = tone_color(tag.tone);
            let room = self.room - indent - 30.0;
            let galley = fit(p, &tag.text, bold(12.5), color, room);
            let wide = galley.size().x + 28.0;
            if x > indent && x + wide > self.room {
                (x, self.y) = (indent, self.y + 24.0);
            }
            self.pieces.push(Piece {
                at: Vec2::new(x, self.y),
                galley,
                icon: Some(tag.icon),
                color,
                pill: true,
            });
            x += wide + 8.0;
        }
        if !tags.is_empty() {
            self.y += 26.0;
        }
    }
}
/// Height-measured option: label, flavour, what it does and what might go wrong.
fn option_button(ui: &mut Ui, option: &StoryOption, quote: &Result<Quote, String>) -> Response {
    let enabled = quote.is_ok();
    let width = ui.available_width();
    let mut sheet = Sheet {
        pieces: vec![],
        odds_bar: None,
        room: width - 32.0,
        y: 28.0,
    };
    let p = ui.painter().clone();
    sheet.text(&p, option.text.clone(), body(13.5), MUTED);
    sheet.y += 2.0;
    sheet.tags(&p, &option.tags, 0.0);
    if let Some(odds) = &option.odds {
        sheet.odds_bar = Some((sheet.y + 2.0, odds.percent));
        sheet.y += 12.0;
        for (percent, word, tags, color) in [
            (odds.percent, "success", &odds.good, GOOD),
            (100 - odds.percent, "failure", &odds.bad, BAD),
        ] {
            sheet.text(&p, format!("{percent}% {word}:"), bold(12.5), color);
            if tags.is_empty() {
                sheet.y -= 2.0;
            }
            sheet.tags(&p, tags, 12.0);
        }
        if !odds.reasons.is_empty() {
            let why = format!("Modifiers: {}.", odds.reasons.join(", "));
            sheet.text(&p, why, body(12.0), MUTED);
        }
    }
    let mut notes = vec![];
    if option.silent {
        notes.push("Default if unanswered.");
    }
    if option.returns {
        notes.push("Triggers follow-up.");
    }
    if !notes.is_empty() {
        sheet.text(&p, notes.join(" "), body(12.0), BRASS);
    }
    let height = sheet.y + 8.0;
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(width, height),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &option.label)
    });
    let state = material::State::of(&response, enabled);
    let p = ui.painter();
    let (ink, _) = material::button(p, rect, material::Tone::Plain, state);
    // A brass edge marks the option under the pointer.
    p.rect_filled(
        Rect::from_min_size(rect.min + Vec2::splat(1.0), Vec2::new(3.5, height - 2.0)),
        0.0,
        if state.hot { BRASS_BRIGHT } else { BRASS_DIM },
    );
    let corner = rect.min + Vec2::new(16.0, 0.0);
    line(
        p,
        corner + Vec2::new(0.0, 7.0),
        Align2::LEFT_TOP,
        &option.label,
        bold(16.0),
        ink,
        width - 32.0,
    );
    if let Some((y, percent)) = sheet.odds_bar {
        let bar = Rect::from_min_size(corner + Vec2::new(0.0, y), Vec2::new(width - 34.0, 5.0));
        p.rect_filled(bar, 2.0, BAD.gamma_multiply(0.55));
        let mut good = bar;
        good.set_width(bar.width() * (percent as f32 / 100.0).clamp(0.0, 1.0));
        p.rect_filled(good, 2.0, GOOD);
    }
    for piece in sheet.pieces {
        let at = corner + piece.at;
        if piece.pill {
            let wide = piece.galley.size().x + if piece.icon.is_some() { 26.0 } else { 12.0 };
            let pill = Rect::from_min_size(at, Vec2::new(wide, 21.0));
            p.rect_filled(pill, 3.0, piece.color.gamma_multiply(0.13));
            p.rect_stroke(
                pill,
                3.0,
                Stroke::new(1.0_f32, piece.color.gamma_multiply(0.38)),
                StrokeKind::Inside,
            );
            let mut text_x = pill.left() + 6.0;
            if let Some(name) = piece.icon {
                glyph(
                    p,
                    Pos2::new(pill.left() + 12.0, pill.center().y),
                    name,
                    13.0,
                    piece.color,
                );
                text_x = pill.left() + 21.0;
            }
            let text_y = pill.center().y - piece.galley.size().y / 2.0;
            p.galley(Pos2::new(text_x, text_y), piece.galley, piece.color);
        } else {
            let indent = if let Some(name) = piece.icon {
                let middle = at + Vec2::new(7.0, piece.galley.size().y / 2.0);
                glyph(p, middle, name, 14.0, piece.color);
                19.0
            } else {
                0.0
            };
            p.galley(at + Vec2::new(indent, 0.0), piece.galley, piece.color);
        }
    }
    response.on_hover_ui(|ui| quote_tooltip(ui, &option.label, quote))
}
/// The first decision waiting for the player, as an illustrated modal.
pub fn popup(ctx: &egui::Context, content: &Content, world: &World) -> Option<Outcome> {
    let state = state(world)?;
    let (pending, card) = next_decision(ctx, content, world, state)?;
    let waiting = state.decisions.len();
    let position = state.decisions.iter().position(|d| d.id == pending.id)? + 1;
    modal(ctx, "decision-popup", |ui| {
        let mut caption = theme::long_date(pending.day);
        if !card.caption.is_empty() {
            caption = format!("{}  ·  {caption}", card.caption);
        }
        if waiting > 1 {
            caption.push_str(&format!("  ·  {position} of {waiting}"));
        }
        banner(
            ui,
            scene_for(&pending.event, &card.icon),
            &card.title,
            &caption,
        );
        body_frame(ui, |ui| {
            // Long cards scroll on small screens; the answers stay within reach.
            let room = (ui.ctx().content_rect().height() - 340.0).max(220.0);
            let mut outcome = None;
            egui::ScrollArea::vertical()
                .max_height(room)
                .show(ui, |ui| {
                    story(ui, &card.text);
                    ui.add_space(2.0);
                    for option in &card.options {
                        let action = StrategyAction::ResolveDecision {
                            decision: pending.id,
                            option: option.index,
                        };
                        let quote = world.strategy_quote(content, &world.player, &action);
                        if option_button(ui, option, &quote).clicked() {
                            outcome = Some(Outcome::Order(action));
                        }
                    }
                });
            later(ui, world, pending.expires, pending.id);
            outcome
        })
    })
}
fn scene_for(event: &str, icon: &str) -> Scene {
    // A few stories deserve a setting their icon does not suggest.
    match event {
        "whales" => Scene::Harbour,
        "border_incident" => Scene::Mountains,
        "arms_fair" => Scene::Launch,
        "story:any_river:dyke" | "story:any_river:mud" | "story:irn_lake:river" => Scene::River,
        "story:gbr_rail:north"
        | "story:gbr_rail:cracks"
        | "story:gbr_rail:bill"
        | "story:world_exodus:road"
        | "story:chn_floating:station"
        | "story:deu_cradle:border" => Scene::Rails,
        "story:closed_joke:stage" | "story:vote_outsider:debate" => Scene::Stage,
        "story:closed_joke:square" => Scene::Square,
        "story:world_exodus:camp" | "story:sau_guests:tents" | "story:ind_cities:tap" => {
            Scene::Road
        }
        "story:ind_monsoon:cloud" => Scene::Storm,
        "story:zaf_grid:sunroof" | "story:jpn_cradle:dolls" => Scene::Fields,
        "story:deu_east:letter" => Scene::Desk,
        "story:junta_barracks:cadet" => Scene::Parade,
        "story:gbr_pound:club"
        | "story:clergy_scholars:friday"
        | "story:party_congress:hall"
        | "story:party_congress:theses"
        | "story:fra_hours:century"
        | "story:cub_two:table"
        | "story:closed_list:mothers" => Scene::Hall,
        _ if event.starts_with("shock:") => match icon {
            "wind" => Scene::Storm,
            "warning" => Scene::NightCity,
            _ => Scene::for_icon(icon),
        },
        _ => Scene::for_icon(icon),
    }
}
/// Title, explanation and scene for a foreign government's offer.
fn proposal_text(
    content: &Content,
    world: &World,
    state: &StrategyState,
    proposal: &Proposal,
) -> (String, String, Scene) {
    let from = name_of(content, &proposal.from.0);
    match &proposal.kind {
        ProposalKind::Pact(pact) => {
            let terms = match pact {
                Pact::Alliance => {
                    "Each side promises to answer when the other is attacked. Refuse a call to arms and the promise is worth nothing."
                }
                Pact::Trade => {
                    "Lower barriers and shared customs rules. Both economies earn from it every year."
                }
                Pact::Nonaggression => {
                    "Neither government will declare war on the other while the pact holds."
                }
                Pact::Sanctions => "They want trade between you to stop.",
            };
            (
                match pact {
                    Pact::Alliance => format!("{from} offers an alliance"),
                    Pact::Trade => format!("{from} offers a trade agreement"),
                    Pact::Nonaggression => format!("{from} offers a non-aggression pact"),
                    Pact::Sanctions => format!("{from} threatens sanctions"),
                },
                terms.into(),
                Scene::Hall,
            )
        }
        ProposalKind::CallToArms { war } => {
            let enemy = state.war(*war).map(|w| {
                let foes = if w.side(&proposal.from) == Some(true) {
                    &w.defender
                } else {
                    &w.attacker
                };
                name_of(content, &foes.0)
            });
            (
                format!("{from} calls you to war"),
                match enemy {
                    Some(enemy) => format!(
                        "Your ally is fighting {enemy} and asks you to honour the alliance. If you refuse, the alliance suffers."
                    ),
                    None => "Your ally asks you to honour the alliance.".into(),
                },
                Scene::War,
            )
        }
        ProposalKind::Peace { war, terms } => {
            let goal = state.war(*war).map_or_else(
                || "their war goal".to_string(),
                |w| world.war_aim(w, w.attacker == proposal.from),
            );
            (
                match terms {
                    PeaceTerms::Enforce => format!("{from} demands your surrender"),
                    PeaceTerms::White => format!("{from} offers a white peace"),
                    PeaceTerms::Concede => format!("{from} concedes defeat"),
                },
                match terms {
                    PeaceTerms::Enforce => {
                        format!(
                            "Their terms are simple: {}. Accept and the war ends today.",
                            goal.to_lowercase()
                        )
                    }
                    PeaceTerms::White => {
                        "Both armies go home. Nobody wins, and nobody pays.".into()
                    }
                    PeaceTerms::Concede => {
                        "They will accept your terms in full if the guns stop now.".into()
                    }
                },
                Scene::Parade,
            )
        }
    }
}
/// The first offer from another government, as a modal with its terms.
pub fn proposal_popup(ctx: &egui::Context, content: &Content, world: &World) -> Option<Outcome> {
    let state = state(world)?;
    let proposal = next_proposal(ctx, world, state)?;
    let (title, terms, scene) = proposal_text(content, world, state, proposal);
    modal(ctx, "proposal-popup", |ui| {
        let rect = banner(ui, scene, &title, "Diplomatic message");
        paint_flag(
            ui.ctx(),
            ui.painter(),
            Rect::from_min_size(rect.min + Vec2::new(22.0, 20.0), Vec2::new(80.0, 60.0)),
            &proposal.from.0,
        );
        body_frame(ui, |ui| {
            story(ui, &terms);
            sender(ui, content, world, state, &proposal.from);
            let answer = |accept| StrategyAction::Respond {
                proposal: proposal.id,
                accept,
            };
            let mut outcome = None;
            if let Ok(quote) = world.strategy_quote(content, &world.player, &answer(true)) {
                for text in &quote.lines {
                    note(ui, text);
                }
            }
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
            if matches!(proposal.kind, ProposalKind::CallToArms { .. }) {
                let aid = StrategyAction::Statecraft(StatecraftOrder::AnswerCallWithAid {
                    proposal: proposal.id,
                });
                outcome = order_button(ui, content, world, aid, "Send aid only", "coins")
                    .or(outcome.take());
            }
            later(ui, world, proposal.expires, proposal.id);
            outcome
        })
    })
}
/// The first treaty draft, invitation or set of peace terms, in full.
pub fn letter_popup(ctx: &egui::Context, content: &Content, world: &World) -> Option<Outcome> {
    let state = state(world)?;
    let letter = next_letter(ctx, world, state)?;
    let (id, from, expires, title, scene) = match &letter {
        Letter::Peace(o) => (
            o.id,
            &o.from,
            o.expires,
            theatre::letter_title(content, o),
            Scene::Parade,
        ),
        Letter::Offer(o) => (
            o.id,
            &o.from,
            o.expires,
            council::offer_title(content, &state.statecraft, o),
            Scene::Hall,
        ),
        Letter::Trouble(t) => (
            t.id,
            t.other(&world.player),
            t.expires,
            embassies::trouble_title(content, world, t),
            Scene::Hall,
        ),
        Letter::Clash(c) => (
            c.id,
            c.other(&world.player),
            c.expires,
            casus::clash_title(content, world, c),
            Scene::Mountains,
        ),
        Letter::Dilemma(d) => (
            d.id,
            intelligence::dilemma_flag(world, d),
            d.expires,
            d.title().to_owned(),
            Scene::Hall,
        ),
        Letter::Loan(r) => (
            r.id,
            &r.from,
            r.expires,
            format!("{} asks for a loan", name_of(content, &r.from.0)),
            Scene::Hall,
        ),
        Letter::Rescue(o) => (
            rescue_letter(o),
            &world.player,
            o.expires,
            "The international lender's terms".to_owned(),
            Scene::Hall,
        ),
        Letter::Vote(_, m) => (
            m.id,
            &world.player,
            m.vote_on,
            sim_core::with_articles(&m.kind.title(content)),
            Scene::Hall,
        ),
        Letter::Home(o, h) => (h.id, &world.player, h.on, h.title(&o.short), Scene::Hall),
    };
    let caption = match &letter {
        Letter::Dilemma(_) => "For your eyes only",
        Letter::Vote(o, _) | Letter::Home(o, _) => o.name.as_str(),
        _ => "Diplomatic message",
    };
    modal(ctx, "letter-popup", |ui| {
        let rect = banner(ui, scene, &title, caption);
        let place = Rect::from_min_size(rect.min + Vec2::new(22.0, 20.0), Vec2::new(80.0, 60.0));
        if let Letter::Vote(o, _) | Letter::Home(o, _) = &letter {
            council::emblems::paint_emblem(ui.painter(), place.center(), 32.0, o.emblem);
        } else {
            paint_flag(ui.ctx(), ui.painter(), place, &from.0);
        }
        body_frame(ui, |ui| {
            if !matches!(
                letter,
                Letter::Dilemma(_) | Letter::Rescue(_) | Letter::Vote(..) | Letter::Home(..)
            ) {
                sender(ui, content, world, state, from);
            }
            let outcome = match &letter {
                Letter::Peace(o) => theatre::settlement_terms(ui, content, world, o),
                Letter::Offer(o) => council::offer_terms(ui, content, world, o),
                Letter::Trouble(t) => embassies::trouble_terms(ui, content, world, t),
                Letter::Clash(c) => casus::clash_terms(ui, content, world, c),
                Letter::Dilemma(d) => intelligence::dilemma_terms(ui, content, world, d),
                Letter::Loan(r) => finance::request_terms(ui, content, world, r),
                Letter::Rescue(o) => finance::rescue_terms(ui, content, world, o),
                Letter::Vote(o, m) => council::orgs::vote_terms(ui, content, world, o, m),
                Letter::Home(_, h) => council::orgs::home_terms(ui, content, world, h),
            };
            later(ui, world, expires, id);
            outcome
        })
    })
}
/// Who is writing, and how the two governments stand.
fn sender(ui: &mut Ui, content: &Content, world: &World, state: &StrategyState, from: &CountryId) {
    let opinion = state.opinion(&world.player, from);
    let (_, leader) = government(content, world, from);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        chip(ui, "user", &leader, MUTED);
        chip(
            ui,
            "handshake",
            &format!(
                "{} {}",
                opinion_word(opinion),
                theme::signed(i64::from(opinion))
            ),
            opinion_color(opinion),
        );
    });
}
/// A single-button card for war, peace and ambition news. `code` picks the flag.
/// `link` adds a second button that leads to the matter at hand.
pub fn announcement(
    ctx: &egui::Context,
    title: &str,
    caption: &str,
    text: &str,
    (icon, code): (&str, &str),
    link: Option<&str>,
) -> Answer {
    modal(ctx, "announcement", |ui| {
        let rect = banner(ui, Scene::for_icon(icon), title, caption);
        let flag = Rect::from_min_size(rect.min + Vec2::new(22.0, 20.0), Vec2::new(80.0, 60.0));
        if !code.is_empty() {
            paint_flag(ui.ctx(), ui.painter(), flag, code);
        }
        let seal = rect.right_top() + Vec2::new(-50.0, 50.0);
        ui.painter().add(Shape::convex_polygon(
            hexagon(seal, 28.0),
            theme::CHOSEN,
            Stroke::new(1.5_f32, BRASS_BRIGHT),
        ));
        glyph(ui.painter(), seal, icon, 28.0, BRASS_BRIGHT);
        body_frame(ui, |ui| {
            story(ui, text);
            let enter = ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                    || i.key_pressed(egui::Key::Enter)
            });
            let mut answer = if enter { Answer::Closed } else { Answer::Open };
            if let Some(label) = link {
                ui.horizontal(|ui| {
                    if theme::primary_button(ui, true, label).clicked() {
                        answer = Answer::Followed;
                    }
                    ui.add_space(4.0);
                    if material::text_button(ui, true, "Continue", 14.0).clicked() {
                        answer = Answer::Closed;
                    }
                });
            } else {
                ui.vertical_centered(|ui| {
                    if theme::primary_button(ui, true, "Continue").clicked() {
                        answer = Answer::Closed;
                    }
                });
            }
            answer
        })
    })
}
/// What the player did with an announcement this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Open,
    Closed,
    Followed,
}
