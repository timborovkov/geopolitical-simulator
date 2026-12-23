//! The assembly: motions, the projected vote as a hemicycle, lobbying, resolutions.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Kind {
    #[default]
    Condemn,
    Sanctions,
    Ceasefire,
    Peacekeepers,
    Aid,
    Arms,
    Climate,
    Trade,
    Recognition,
    Inspection,
    TestBan,
    Disarmament,
}
#[derive(Default)]
pub struct Assembly {
    open: Option<u64>,
    kind: Kind,
    target: Option<CountryId>,
    place: String,
}
fn vote_color(b: Ballot) -> Color32 {
    match b {
        Ballot::Yes => FOR,
        Ballot::No => AGAINST,
        Ballot::Abstain => FAINT,
    }
}
impl Assembly {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let s = &state.statecraft;
        let mut outcome = None;
        let mut docket: Vec<&CouncilMotion> = s.docket.iter().collect();
        docket.sort_by_key(|m| (m.vote_on, m.id));
        if docket.is_empty() {
            empty(
                ui,
                "gavel",
                &format!(
                    "The agenda is empty. The next vote is on {}.",
                    theme::long_date(next_vote(world.day))
                ),
            );
        }
        if docket.iter().all(|m| Some(m.id) != self.open) {
            self.open = docket.first().map(|m| m.id);
        }
        for m in docket {
            if self.open == Some(m.id) {
                theme::card(ui, |ui| {
                    outcome = motion(ui, content, world, m).or(outcome.take());
                });
            } else {
                let title = sim_core::with_articles(&motion_text(content, &m.motion));
                let (rect, response) = row(ui, 32.0, &title, false);
                heading(ui, rect, content, world, m, &title);
                if response.clicked() {
                    self.open = Some(m.id);
                }
            }
        }
        theme::section(ui, "Table a motion");
        outcome = self.table(ui, content, world, state).or(outcome);
        theme::section(ui, "In force");
        if s.resolutions.is_empty() {
            note(ui, "No resolutions in force.");
        }
        for r in &s.resolutions {
            ui.horizontal(|ui| {
                ui.label(icon_text("seal", 15.0, BRASS_BRIGHT));
                ui.add(
                    egui::Label::new(
                        RichText::new(sim_core::with_articles(&motion_text(content, &r.motion)))
                            .font(bold(13.5))
                            .color(PARCHMENT),
                    )
                    .truncate(),
                )
                .on_hover_ui(|ui| {
                    ui.set_max_width(280.0);
                    for text in world.motion_effects(content, &r.motion) {
                        note(ui, text);
                    }
                    let names: Vec<_> = r
                        .supporters
                        .iter()
                        .map(|c| name_of(content, &c.0))
                        .collect();
                    note(ui, format!("Carried out by {}.", names.join(", ")));
                });
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    note(ui, span(days_left(world, r.until)));
                });
            });
        }
        if !s.votes.is_empty() {
            theme::section(ui, "Past votes");
        }
        for v in s.votes.iter().rev().take(6) {
            past(ui, content, v);
        }
        outcome
    }
    fn table(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        tabs(
            ui,
            &mut self.kind,
            &[
                (Kind::Condemn, "Condemn"),
                (Kind::Sanctions, "Sanctions"),
                (Kind::Ceasefire, "Ceasefire"),
                (Kind::Peacekeepers, "Peacekeepers"),
                (Kind::Aid, "Aid"),
                (Kind::Arms, "Arms limits"),
                (Kind::Climate, "Climate"),
                (Kind::Trade, "Trade round"),
                (Kind::Recognition, "Recognition"),
                (Kind::Inspection, "Nuclear inspection"),
                (Kind::TestBan, "Test ban"),
                (Kind::Disarmament, "Disarmament"),
            ],
        );
        let mut places = |ui: &mut Ui, options: Vec<(String, String)>| -> Option<String> {
            if options.is_empty() {
                return None;
            }
            if !options.iter().any(|o| o.0 == self.place) {
                self.place = options[0].0.clone();
            }
            let shown = options
                .iter()
                .find(|o| o.0 == self.place)
                .map_or("", |o| o.1.as_str());
            egui::ComboBox::from_id_salt("motion-place")
                .width(ui.available_width().min(260.0) - 12.0)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (code, label) in &options {
                        ui.selectable_value(&mut self.place, code.clone(), label);
                    }
                });
            Some(self.place.clone())
        };
        let motion = match self.kind {
            Kind::Condemn | Kind::Sanctions | Kind::Inspection => {
                let mut options: Vec<CountryId> =
                    state.nations.keys().filter(|c| *c != me).cloned().collect();
                options.sort_by_key(|c| (std::cmp::Reverse(world.infamy(c)), c.clone()));
                flag_picker(ui, content, &options, &mut self.target, |c| {
                    let mut tips = vec![format!("Infamy {}", world.infamy(c))];
                    if let Some(o) = world.worst_offence(c) {
                        tips.push(format!("Nuclear: {}", o.kind.label().to_lowercase()));
                    }
                    tips
                });
                let Some(target) = self.target.clone() else {
                    note(ui, "Choose the government to accuse, most infamous first.");
                    return None;
                };
                if self.kind == Kind::Condemn {
                    Motion::Condemn { target }
                } else if self.kind == Kind::Inspection {
                    Motion::NuclearInspection { target }
                } else {
                    Motion::Sanctions { target }
                }
            }
            Kind::Ceasefire => {
                let wars = state
                    .wars
                    .iter()
                    .map(|w| (w.id.to_string(), war_name(content, w)))
                    .collect();
                let Some(war) = places(ui, wars).and_then(|w| w.parse().ok()) else {
                    note(ui, "The powers are at peace.");
                    return None;
                };
                Motion::Ceasefire { war }
            }
            Kind::Peacekeepers | Kind::Recognition => {
                let peace = self.kind == Kind::Peacekeepers;
                let mut options: Vec<(i32, String, String)> = state
                    .minors
                    .iter()
                    .filter(|(_, m)| {
                        if peace {
                            m.stability < 60
                        } else {
                            m.sphere.as_ref() == Some(me)
                        }
                    })
                    .map(|(code, m)| {
                        let name = name_of(content, code);
                        let label = if peace {
                            format!("{name} (stability {})", m.stability)
                        } else {
                            name
                        };
                        (m.stability, code.clone(), label)
                    })
                    .collect();
                options.sort();
                let options = options.into_iter().map(|(_, c, l)| (c, l)).collect();
                let Some(state) = places(ui, options) else {
                    note(
                        ui,
                        if peace {
                            "No state needs a mission."
                        } else {
                            "You hold no spheres to have recognised."
                        },
                    );
                    return None;
                };
                if peace {
                    Motion::Peacekeepers { state }
                } else {
                    Motion::Recognition { state }
                }
            }
            Kind::Aid => {
                let regions = rules(content)
                    .iter()
                    .flat_map(|r| r.regions.iter())
                    .map(|(code, name)| (code.clone(), name.clone()))
                    .collect();
                let region = places(ui, regions)?;
                Motion::AidProgramme { region }
            }
            Kind::Arms => Motion::ArmsLimits,
            Kind::TestBan => Motion::TestBanAppeal,
            Kind::Disarmament => Motion::DisarmamentConference,
            Kind::Climate => Motion::ClimateCompact,
            Kind::Trade => Motion::TradeRound,
        };
        let action = craft(StatecraftOrder::TableMotion {
            motion: motion.clone(),
        });
        let quote = world.strategy_quote(content, me, &action);
        match &quote {
            Ok(_) => {
                let p = world.council_projection(content, &world.draft_motion(me, &motion));
                hemicycle(ui, content, world, &p, 74.0);
                for text in world.motion_effects(content, &motion) {
                    note(ui, format!("· {text}"));
                }
            }
            Err(reason) => note(ui, reason),
        }
        prime_order_button(
            ui,
            content,
            world,
            action,
            &sim_core::with_articles(&motion_text(content, &motion)),
            "gavel",
        )
    }
}
fn heading(ui: &Ui, rect: Rect, content: &Content, world: &World, m: &CouncilMotion, title: &str) {
    let p = ui.painter();
    let y = rect.center().y;
    let left = rect.left() + 8.0;
    let mark = Rect::from_center_size(Pos2::new(left + 13.0, y), Vec2::new(26.0, 19.0));
    match &m.sponsor {
        Some(s) => paint_flag(ui.ctx(), p, mark, &s.0),
        None => glyph(p, mark.center(), "gavel", 18.0, BRASS),
    }
    let when = line(
        p,
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        &span(days_left(world, m.vote_on)),
        bold(13.5),
        MUTED,
        90.0,
    );
    line(
        p,
        Pos2::new(left + 34.0, y),
        Align2::LEFT_CENTER,
        title,
        bold(15.0),
        if m.motion.target() == Some(&world.player) {
            BAD
        } else {
            PARCHMENT
        },
        when.left() - left - 42.0,
    );
    let _ = content;
}
/// One motion with its projected vote and everything the player can do about it.
fn motion(ui: &mut Ui, content: &Content, world: &World, m: &CouncilMotion) -> Option<Outcome> {
    let me = &world.player;
    let title = sim_core::with_articles(&motion_text(content, &m.motion));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
    heading(ui, rect, content, world, m, &title);
    let p = world.council_projection(content, m);
    hemicycle(ui, content, world, &p, 104.0);
    for text in world.motion_effects(content, &m.motion) {
        note(ui, format!("· {text}"));
    }
    let mut outcome = None;
    let mine = p.delegations.iter().find(|d| d.voter == me.0)?;
    if m.sponsor.as_ref() == Some(me) {
        note(ui, "Your own motion. Win over the undecided.");
    } else {
        caption(ui, "Your delegation");
        outcome = order_choice(
            ui,
            content,
            world,
            [
                (Ballot::Yes, "For", "check"),
                (Ballot::Abstain, "Abstain", "minus"),
                (Ballot::No, "Against", "close"),
            ]
            .into_iter()
            .map(|(ballot, label, name)| {
                (
                    craft(StatecraftOrder::CastVote {
                        motion: m.id,
                        ballot,
                    }),
                    label,
                    name,
                    mine.ballot == ballot,
                )
            })
            .collect(),
        );
    }
    caption(ui, "Closest to changing sides");
    let mut swing: Vec<&Delegation> = p.delegations.iter().filter(|d| d.voter != me.0).collect();
    swing.sort_by_key(|d| {
        (
            // A veto on the horizon matters more than any count.
            !(d.veto || d.reasons.score() < -14 && m.motion.binding() && is_permanent(&d.voter)),
            d.reasons.score().abs() - d.votes,
            d.voter.clone(),
        )
    });
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for d in swing.into_iter().take(6) {
            outcome = lobby(ui, content, world, m, d).or(outcome.take());
        }
    });
    outcome
}
fn is_permanent(voter: &str) -> bool {
    PERMANENT_MEMBERS.contains(&voter)
}
/// One delegation: where it stands, why, and two ways to push it.
fn lobby(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    m: &CouncilMotion,
    d: &Delegation,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let name = world.voter_name(content, &d.voter);
    let owed = world
        .strategy
        .as_ref()
        .map_or(0, |s| s.statecraft.esteem(me, &id(&d.voter)).favours);
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width - 84.0, 28.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 1.0, ROW);
        let y = rect.center().y;
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            0.0,
            vote_color(d.ballot),
        );
        let mark = Pos2::new(rect.left() + 20.0, y);
        if world.countries.contains_key(&id(&d.voter)) {
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(mark, Vec2::new(22.0, 16.0)),
                &d.voter,
            );
        } else {
            glyph(p, mark, "globe", 15.0, MUTED);
        }
        let score = d.reasons.score();
        let word = if d.veto {
            "Veto".to_owned()
        } else {
            format!("{} {}", d.ballot.label(), theme::signed(i64::from(score)))
        };
        let tag = line(
            p,
            Pos2::new(rect.right() - 6.0, y),
            Align2::RIGHT_CENTER,
            &word,
            bold(13.0),
            if d.veto { BAD } else { vote_color(d.ballot) },
            110.0,
        );
        line(
            p,
            Pos2::new(rect.left() + 38.0, y),
            Align2::LEFT_CENTER,
            &format!("{name} ({})", d.votes),
            body(13.5),
            PARCHMENT,
            tag.left() - rect.left() - 44.0,
        );
        response.on_hover_ui(|ui| {
            reasons_ui(
                ui,
                &name,
                &d.reasons,
                &format!("{}, {} votes", d.ballot.label(), d.votes),
                vote_color(d.ballot),
            );
        });
        for (support, icon, color) in [(true, "caret_up", FOR), (false, "caret_down", AGAINST)] {
            let order = |favour| {
                craft(StatecraftOrder::Lobby {
                    motion: m.id,
                    voter: d.voter.clone(),
                    support,
                    favour,
                })
            };
            // A favour is the stronger argument, but only after an ordinary plea.
            let plain = world.strategy_quote(content, me, &order(false));
            let (action, quote) = if plain.is_err() && owed > 0 {
                let action = order(true);
                let quote = world.strategy_quote(content, me, &action);
                (action, quote)
            } else {
                (order(false), plain)
            };
            let label = format!("Lobby {name} {}", if support { "for" } else { "against" });
            if small_button(ui, icon, color, &label, &quote).clicked() {
                outcome = Some(Outcome::Order(action));
            }
        }
    });
    outcome
}
/// A square icon button that carries an order's tooltip.
pub(super) fn small_button(
    ui: &mut Ui,
    name: &str,
    color: Color32,
    label: &str,
    quote: &Result<Quote, String>,
) -> Response {
    let live = quote.is_ok();
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(36.0, 28.0),
        if live { Sense::click() } else { Sense::hover() },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, live, label));
    let p = ui.painter();
    p.rect_filled(
        rect,
        1.0,
        if live && response.hovered() {
            RAISED_HOVER
        } else if live {
            RAISED
        } else {
            ROW
        },
    );
    if live {
        p.rect_stroke(rect, 1.0, Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
    }
    glyph(
        p,
        rect.center(),
        name,
        15.0,
        if live { color } else { FAINT },
    );
    response.on_hover_ui(|ui| quote_tooltip(ui, label, quote))
}
/// Every vote as one seat, coloured by how it would fall today.
fn hemicycle(ui: &mut Ui, content: &Content, world: &World, p: &VoteProjection, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height + 34.0), Sense::hover());
    let painter = ui.painter().clone();
    let radius = height.min(width * 0.32);
    let center = Pos2::new(rect.center().x, rect.top() + radius + 8.0);
    // For on the left, against on the right, the silent in between.
    let mut seats: Vec<(&Delegation, i32)> = vec![];
    for b in [Ballot::Yes, Ballot::Abstain, Ballot::No] {
        let mut group: Vec<&Delegation> = p.delegations.iter().filter(|d| d.ballot == b).collect();
        group.sort_by_key(|d| (std::cmp::Reverse(d.reasons.score()), d.voter.clone()));
        for d in group {
            seats.extend((0..d.votes).map(|i| (d, i)));
        }
    }
    let rows = 5usize;
    let radii: Vec<f32> = (0..rows)
        .map(|r| radius * (0.42 + 0.58 * r as f32 / (rows - 1) as f32))
        .collect();
    let sum: f32 = radii.iter().sum();
    let total = seats.len();
    let mut spots: Vec<(f32, f32)> = vec![];
    let mut left = total;
    for (i, r) in radii.iter().enumerate() {
        let n = if i + 1 == rows {
            left
        } else {
            ((total as f32 * r / sum).round() as usize).min(left)
        };
        left -= n;
        for k in 0..n {
            let t = if n == 1 {
                0.5
            } else {
                k as f32 / (n - 1) as f32
            };
            spots.push((std::f32::consts::PI * (1.0 - t), *r));
        }
    }
    spots.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
    let dot = (radius * 0.052).clamp(2.6, 5.4);
    let pointer = ui.ctx().pointer_hover_pos();
    let mut hovered: Option<&Delegation> = None;
    let at = |(angle, r): (f32, f32)| center + Vec2::new(angle.cos() * r, -angle.sin() * r);
    for ((d, _), spot) in seats.iter().zip(&spots) {
        if pointer.is_some_and(|m| m.distance(at(*spot)) <= dot + 2.0) {
            hovered = Some(d);
        }
    }
    for ((d, _), spot) in seats.iter().zip(&spots) {
        let pos = at(*spot);
        let color = vote_color(d.ballot);
        painter.circle_filled(pos, dot, color);
        if d.voter == world.player.0 {
            painter.circle_stroke(pos, dot + 1.2, Stroke::new(1.6_f32, PARCHMENT));
        } else if d.veto {
            painter.circle_stroke(pos, dot + 1.2, Stroke::new(1.6_f32, BAD));
        } else if hovered.is_some_and(|h| h.voter == d.voter) {
            painter.circle_stroke(pos, dot + 1.2, Stroke::new(1.4_f32, BRASS_BRIGHT));
        }
    }
    let y = center.y + 18.0;
    for (x, n, label, color) in [
        (center.x - radius - 6.0, p.yes, "for", FOR),
        (center.x + radius + 6.0, p.no, "against", AGAINST),
    ] {
        let x = x.clamp(rect.left() + 44.0, rect.right() - 44.0);
        painter.text(
            Pos2::new(x, y),
            Align2::CENTER_CENTER,
            format!("{n} {label}"),
            bold(14.5),
            color,
        );
    }
    let (word, color) = if !p.vetoes.is_empty() {
        ("Vetoed", BAD)
    } else if p.passes {
        ("Passes", GOOD)
    } else {
        ("Fails", WARN)
    };
    painter.text(
        Pos2::new(center.x, center.y - radius * 0.12),
        Align2::CENTER_CENTER,
        word,
        display(18.0),
        color,
    );
    if !p.vetoes.is_empty() {
        let names: Vec<_> = p.vetoes.iter().map(|v| name_of(content, &v.0)).collect();
        line(
            &painter,
            Pos2::new(center.x, y),
            Align2::CENTER_CENTER,
            &format!("by {}", names.join(", ")),
            body(13.0),
            BAD,
            (2.0 * radius - 60.0).max(60.0),
        );
    }
    if let Some(d) = hovered {
        ui.interact(rect, ui.id().with("hemicycle"), Sense::hover())
            .on_hover_ui_at_pointer(|ui| {
                reasons_ui(
                    ui,
                    &world.voter_name(content, &d.voter),
                    &d.reasons,
                    &format!("{}, {} votes", d.ballot.label(), d.votes),
                    vote_color(d.ballot),
                );
            });
    }
}
fn past(ui: &mut Ui, content: &Content, v: &VoteRecord) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, ROW);
    let y = rect.center().y;
    glyph(
        p,
        Pos2::new(rect.left() + 13.0, y),
        if v.passed { "check" } else { "close" },
        14.0,
        if v.passed { GOOD } else { BAD },
    );
    let bar = Rect::from_center_size(Pos2::new(rect.right() - 50.0, y), Vec2::new(84.0, 9.0));
    segments(
        p,
        bar,
        &[
            (v.yes as f32, FOR),
            (v.abstain as f32, FAINT),
            (v.no as f32, AGAINST),
        ],
        (v.yes + v.no + v.abstain) as f32,
    );
    line(
        p,
        Pos2::new(rect.left() + 28.0, y),
        Align2::LEFT_CENTER,
        &sim_core::with_articles(&motion_text(content, &v.motion)),
        body(13.5),
        PARCHMENT,
        bar.left() - rect.left() - 36.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(260.0);
        note(
            ui,
            format!(
                "{}: {} for, {} against, {} abstained.",
                short_date(v.day),
                v.yes,
                v.no,
                v.abstain
            ),
        );
        for c in &v.vetoes {
            note(ui, format!("Vetoed by {}.", name_of(content, &c.0)));
        }
    });
}
