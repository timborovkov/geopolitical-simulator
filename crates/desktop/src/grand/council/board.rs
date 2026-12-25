//! Crises as a face-off: two leaders, their friends, the undecided and the clock.
use super::*;

#[derive(Default)]
pub struct Board {
    /// The power being won over, and what is promised to it.
    sway: Option<CountryId>,
    promise: Option<TreatyArticle>,
    favour: bool,
    /// The power about to receive a demand.
    target: Option<CountryId>,
}
fn yield_word(score: i32) -> (&'static str, Color32) {
    match score {
        0.. => ("Ready to give way", GOOD),
        -12..=-1 => ("Wavering", WARN),
        -30..=-13 => ("Firm", CLAIMANT),
        _ => ("Unmoved", BAD),
    }
}
impl Board {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let s = &state.statecraft;
        let mut outcome = None;
        let mut crises: Vec<&Crisis> = s.crises.iter().collect();
        crises.sort_by_key(|c| (c.leads(me).is_none(), std::cmp::Reverse(c.escalation), c.id));
        for c in &crises {
            theme::card(ui, |ui| {
                outcome = self.crisis(ui, content, world, c).or(outcome.take());
            });
            ui.add_space(4.0);
        }
        if crises.is_empty() {
            empty(
                ui,
                "dove",
                "No crisis today. A demand backed by friends can win without a shot.",
            );
        }
        if !crises.iter().any(|c| c.leads(me).is_some()) {
            theme::section(ui, "Press a demand");
            let mut targets: Vec<CountryId> =
                state.nations.keys().filter(|c| *c != me).cloned().collect();
            targets.sort_by_key(|c| {
                let near = (content.strategy.as_ref()).is_some_and(|r| r.adjacent(me, c));
                (state.opinion(me, c), !near, name_of(content, &c.0))
            });
            flag_picker(ui, content, &targets, &mut self.target, |c| {
                vec![format!(
                    "{} ({})",
                    opinion_word(state.opinion(me, c)),
                    theme::signed(i64::from(state.opinion(me, c)))
                )]
            });
            match &self.target {
                Some(t) => outcome = demands(ui, content, world, t).or(outcome),
                None => note(ui, "Choose a government to confront."),
            }
        }
        if !s.settled_crises.is_empty() {
            theme::section(ui, "Settled crises");
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                for c in s.settled_crises.iter().rev().take(6) {
                    settled(ui, content, c);
                }
            });
        }
        outcome
    }
    fn crisis(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        c: &Crisis,
    ) -> Option<Outcome> {
        let me = &world.player;
        face_off(ui, content, world, c);
        clock(ui, world, c);
        ui.add_space(2.0);
        nerves(ui, content, world, c);
        leanings(ui, content, world, c);
        let mv = |action| {
            craft(StatecraftOrder::Crisis {
                crisis: c.id,
                action,
            })
        };
        let mut outcome = None;
        if let Some(claimant) = c.leads(me) {
            if c.compromise.as_ref() == Some(c.leader(!claimant)) {
                caption(ui, "Their compromise");
                note(
                    ui,
                    format!(
                        "They would settle for: {}.",
                        world.demand_result(content, &c.claimant, &c.target, &c.demand, false)
                    ),
                );
                outcome = prime_order_button(
                    ui,
                    content,
                    world,
                    mv(CrisisMove::AcceptCompromise),
                    "Accept the compromise",
                    "handshake",
                );
            }
            caption(ui, "Your move");
            let moves = [
                (CrisisMove::Mobilise, "Mobilise", "shield"),
                (
                    CrisisMove::ThreatenSanctions,
                    "Threaten sanctions",
                    "prohibit",
                ),
                (CrisisMove::RallyCouncil, "Rally the council", "megaphone"),
                (CrisisMove::BackChannel, "Open a back channel", "chats"),
                (
                    CrisisMove::OfferCompromise,
                    "Offer a compromise",
                    "handshake",
                ),
            ];
            grid(
                ui,
                &moves,
                action_columns(ui),
                |ui, (action, label, icon)| {
                    outcome = order_button(ui, content, world, mv(action.clone()), label, icon)
                        .or(outcome.take());
                },
            );
            outcome = self.sway(ui, content, world, c, claimant).or(outcome);
            outcome = super::super::nuclear::standoff(ui, content, world, c.leader(!claimant))
                .or(outcome.take());
            ui.add_space(4.0);
            ui.columns(if claimant { 2 } else { 1 }, |cells| {
                outcome = confirm_order_button(
                    &mut cells[0],
                    content,
                    world,
                    mv(CrisisMove::GiveWay),
                    if claimant {
                        "Drop the demand"
                    } else {
                        "Give in"
                    },
                    "flag",
                    "Everyone will see you back down.",
                )
                .or(outcome.take());
                if claimant {
                    outcome = confirm_order_button(
                        &mut cells[1],
                        content,
                        world,
                        mv(CrisisMove::GoToWar),
                        "Go to war",
                        "sword",
                        "There is no way back from this.",
                    )
                    .or(outcome.take());
                }
            });
        } else if c.side(me).is_none() {
            caption(ui, "Where do you stand?");
            let options = [
                (
                    CrisisMove::Back { claimant: true },
                    with_articles(&format!("Back {}", name_of(content, &c.claimant.0))),
                    "caret_left",
                ),
                (
                    CrisisMove::Back { claimant: false },
                    with_articles(&format!("Back {}", name_of(content, &c.target.0))),
                    "caret_right",
                ),
                (CrisisMove::Mediate, "Mediate".into(), "dove"),
            ];
            grid(
                ui,
                &options,
                action_columns(ui),
                |ui, (action, label, icon)| {
                    outcome = order_button(ui, content, world, mv(action.clone()), label, icon)
                        .or(outcome.take());
                },
            );
        } else {
            note(
                ui,
                "You have promised to fight on this side if it comes to war.",
            );
        }
        log(ui, c);
        outcome
    }
    /// Win over an undecided power with something it wants.
    fn sway(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        c: &Crisis,
        claimant: bool,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut undecided: Vec<(i32, CountryId)> = world
            .countries
            .keys()
            .filter(|p| c.side(p).is_none())
            .map(|p| {
                let lean = world.crisis_leaning(content, c, p).score();
                (if claimant { -lean } else { lean }, p.clone())
            })
            .collect();
        undecided.sort();
        let options: Vec<CountryId> = undecided.into_iter().map(|(_, p)| p).collect();
        if options.is_empty() {
            return None;
        }
        caption(ui, "Win over");
        flag_picker(ui, content, &options, &mut self.sway, |p| {
            let lean = world.crisis_leaning(content, c, p).score();
            vec![lean_text(content, c, lean)]
        });
        let power = self.sway.clone()?;
        let sway = |promise: &TreatyArticle, favour| {
            craft(StatecraftOrder::Crisis {
                crisis: c.id,
                action: CrisisMove::Sway {
                    power: power.clone(),
                    promise: promise.clone(),
                    favour,
                },
            })
        };
        let owed = world
            .strategy
            .as_ref()
            .map_or(0, |s| s.statecraft.esteem(me, &power).favours);
        self.favour &= owed > 0;
        let promises: Vec<TreatyArticle> = TreatyArticle::GENERAL
            .into_iter()
            .filter(|x| {
                world.article_legal(content, me, &power, x).is_ok()
                    && world.article_points(content, me, &power, x, false) > 0
            })
            .collect();
        if promises.is_empty() {
            note(ui, "You have nothing they want.");
            return None;
        }
        if self.promise.as_ref().is_none_or(|p| !promises.contains(p)) {
            self.promise = promises.first().cloned();
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            for x in &promises {
                let chosen = self.promise.as_ref() == Some(x);
                let value = world.article_points(content, me, &power, x, false);
                if chip(
                    ui,
                    article_icon(x),
                    x.label(),
                    if chosen { BRASS_BRIGHT } else { FAINT },
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("Worth {value} to them"))
                .clicked()
                {
                    self.promise = Some(x.clone());
                }
            }
        });
        if owed > 0 {
            ui.checkbox(&mut self.favour, format!("Call in a favour ({owed} owed)"));
        }
        let promise = self.promise.clone()?;
        order_button(
            ui,
            content,
            world,
            sway(&promise, self.favour),
            &format!(
                "Promise {} to {}",
                promise.label().to_lowercase(),
                name_of(content, &power.0)
            ),
            "handshake",
        )
    }
}
fn lean_text(content: &Content, c: &Crisis, lean: i32) -> String {
    if lean.abs() < 10 {
        "Undecided".into()
    } else {
        format!(
            "Leans {} to {}; commits at {COMMIT_AT}",
            lean.abs(),
            name_of(content, &c.leader(lean > 0).0)
        )
    }
}
/// Possible demands on one government, each with its price and odds.
pub(in crate::grand) fn demands(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    target: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let options = world.possible_demands(content, me, target);
    if options.is_empty() {
        note(
            ui,
            format!(
                "You have no quarrel with {} that others would take seriously.",
                name_of(content, &target.0)
            ),
        );
    }
    let mut outcome = None;
    grid(ui, &options, 1, |ui, demand| {
        let draft = world.draft_crisis(content, me, target, demand);
        let odds = world.crisis_give_way(content, &draft, false, false);
        let action = craft(StatecraftOrder::StartCrisis {
            target: target.clone(),
            demand: demand.clone(),
        });
        let quote = world.strategy_quote(content, me, &action);
        let label = format!("Demand: “{}”", demand_text(content, demand));
        let (word, color) = yield_word(odds.score());
        let pressed = confirm_order_button(
            ui,
            content,
            world,
            action,
            &label,
            "warning",
            "The world will watch. Backing down later costs prestige.",
        );
        outcome = pressed.or(outcome.take());
        if quote.is_ok() {
            ui.horizontal(|ui| {
                note(ui, "Their mood today:");
                ui.label(RichText::new(word).font(bold(13.5)).color(color))
                    .on_hover_ui(|ui| {
                        reasons_ui(ui, "Would they give way?", &odds, word, color);
                    });
            });
        }
    });
    outcome
}
/// Both leaders, their backers and the demand between them.
fn face_off(ui: &mut Ui, content: &Content, world: &World, c: &Crisis) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 118.0), Sense::hover());
    let p = ui.painter();
    let mid = rect.center().x;
    // Each side glows in its own colour, and the glow grows with the tension.
    let heat = 0.10 + c.escalation as f32 / 320.0;
    for (side, color) in [
        (
            Rect::from_min_max(rect.min, Pos2::new(mid, rect.bottom())),
            CLAIMANT,
        ),
        (
            Rect::from_min_max(Pos2::new(mid, rect.top()), rect.max),
            DEFENDER,
        ),
    ] {
        gradient(
            p,
            side,
            color.gamma_multiply(heat),
            color.gamma_multiply(0.03),
        );
    }
    let flag = Vec2::new(60.0, 45.0);
    let third = rect.width() / 3.0;
    for claimant in [true, false] {
        let leader = c.leader(claimant);
        let color = if claimant { CLAIMANT } else { DEFENDER };
        let x = if claimant {
            rect.left() + 10.0 + flag.x / 2.0
        } else {
            rect.right() - 10.0 - flag.x / 2.0
        };
        let at = Rect::from_center_size(Pos2::new(x, rect.top() + 32.0), flag);
        p.rect_filled(at.expand(2.5), 1.0, color);
        paint_flag(ui.ctx(), p, at, &leader.0);
        let (edge, anchor) = if claimant {
            (rect.left() + 8.0, Align2::LEFT_TOP)
        } else {
            (rect.right() - 8.0, Align2::RIGHT_TOP)
        };
        line(
            p,
            Pos2::new(edge, rect.top() + 62.0),
            anchor,
            &name_of(content, &leader.0),
            bold(15.0),
            PARCHMENT,
            third - 10.0,
        );
        for (i, b) in c.backers(claimant).iter().take(7).enumerate() {
            let step = 25.0 * i as f32 + 12.0;
            let x = if claimant { edge + step } else { edge - step };
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(Pos2::new(x, rect.bottom() - 16.0), Vec2::new(22.0, 16.0)),
                &b.0,
            );
        }
        if c.backers(claimant).is_empty() {
            line(
                p,
                Pos2::new(edge, rect.bottom() - 26.0),
                anchor,
                "Alone",
                body(13.0),
                FAINT,
                third,
            );
        }
    }
    let inner = (rect.width() - 2.0 * (flag.x + 26.0)).max(80.0);
    centered(
        p,
        Pos2::new(mid, rect.top() + 6.0),
        &sim_core::with_articles(&demand_text(content, &c.demand)),
        display(17.0),
        PARCHMENT,
        inner,
        2,
    );
    let seen = |claimant| world.crisis_strength_seen(content, c, claimant, &world.player);
    let (own, other) = (seen(true), seen(false));
    line(
        p,
        Pos2::new(mid, rect.bottom() - 42.0),
        Align2::CENTER_CENTER,
        &format!("{} vs {}", own.text(), other.text()),
        bold(15.0),
        BRASS_BRIGHT,
        third,
    );
    let bar = Rect::from_center_size(
        Pos2::new(mid, rect.bottom() - 24.0),
        Vec2::new((third - 12.0).max(60.0), 9.0),
    );
    segments(
        p,
        bar,
        &[
            (own.believed as f32, CLAIMANT),
            (other.believed as f32, DEFENDER),
        ],
        (own.believed + other.believed) as f32,
    );
}
/// Escalation, and how long the current phase still lasts.
fn clock(ui: &mut Ui, world: &World, c: &Crisis) {
    let left = days_left(world, c.phase_ends);
    let brink = c.phase == CrisisPhase::Brink;
    let color = if brink {
        BAD
    } else if c.escalation >= 40 {
        WARN
    } else {
        INFO
    };
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(c.phase.label())
                .font(display(17.0))
                .color(color),
        );
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let urgent = brink && left <= 7;
            ui.label(RichText::new(span(left)).font(bold(15.0)).color(if urgent {
                BAD
            } else {
                PARCHMENT
            }));
            ui.label(icon_text(
                "hourglass",
                15.0,
                if urgent { BAD } else { MUTED },
            ));
        });
    });
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    let p = ui.painter();
    paint_meter(
        p,
        rect,
        c.escalation as f32 / 100.0,
        color,
        &format!("Escalation {}", c.escalation),
    );
    if !brink {
        let x = rect.left() + rect.width() * BRINK_AT as f32 / 100.0;
        p.vline(x, rect.y_range().expand(2.0), Stroke::new(2.0_f32, BAD));
    }
    response.on_hover_text(if brink {
        "When the clock runs out, the side that made the demand must fight or back down.".into()
    } else {
        format!("At {BRINK_AT} the crisis jumps to the brink at once.")
    });
}
/// How ready each side is to give way, as far as the player can tell.
fn nerves(ui: &mut Ui, content: &Content, world: &World, c: &Crisis) {
    let me = &world.player;
    ui.columns(2, |cells| {
        for (ui, claimant) in cells.iter_mut().zip([true, false]) {
            let who = c.leader(claimant);
            let certain = world.has_insight(me, who);
            let a = world.crisis_give_way(content, c, claimant, certain);
            let score = a.score();
            let (word, color) = yield_word(score);
            let resolve = (50 - score).clamp(0, 100) as f32 / 100.0;
            ui.spacing_mut().item_spacing.y = 2.0;
            caption(
                ui,
                &if who == me {
                    "Your resolve".to_owned()
                } else {
                    format!("{}: resolve", name_of(content, &who.0))
                },
            );
            theme::meter(
                ui,
                resolve,
                if claimant { CLAIMANT } else { DEFENDER },
                word,
            )
            .on_hover_ui(|ui| {
                reasons_ui(
                    ui,
                    &format!("Will {} give way?", name_of(content, &who.0)),
                    &a,
                    word,
                    color,
                );
                note(
                    ui,
                    if certain {
                        "Confirmed by your agents."
                    } else {
                        "An estimate, up to 12 points off. A strong network there would settle it."
                    },
                );
            });
        }
    });
}
/// Rows of flags between the two sides of a crisis.
const LEANING_LANES: usize = 4;
/// Undecided governments between the two sides, placed by how they lean.
fn leanings(ui: &mut Ui, content: &Content, world: &World, c: &Crisis) {
    let mut list: Vec<(i32, CountryId, Acceptance)> = world
        .countries
        .keys()
        .filter(|p| c.side(p).is_none() && **p != world.player)
        .map(|p| {
            let a = world.crisis_leaning(content, c, p);
            (a.score(), p.clone(), a)
        })
        .collect();
    if list.is_empty() {
        return;
    }
    // The governments closest to a decision are drawn first; most of the world has no part in it.
    list.sort_by_key(|(lean, p, _)| (std::cmp::Reverse(lean.abs()), p.clone()));
    // Flags that would overlap move to the next lane down.
    let width = ui.available_width();
    let (margin, size) = (14.0, Vec2::new(24.0, 18.0));
    let place = |lean: i32| {
        let t = 0.5 - (lean as f32 / (2.0 * COMMIT_AT as f32)).clamp(-0.5, 0.5);
        margin + t * (width - 2.0 * margin)
    };
    let mut lanes: Vec<Vec<f32>> = vec![];
    let mut spots: Vec<(f32, usize)> = vec![];
    let total = list.len();
    list.retain(|(lean, _, _)| {
        let x = place(*lean);
        let free = (lanes.iter())
            .position(|taken| taken.iter().all(|other| (x - other).abs() >= size.x + 2.0));
        let lane = match free {
            Some(lane) => lane,
            None if lanes.len() < LEANING_LANES => {
                lanes.push(vec![]);
                lanes.len() - 1
            }
            None => return false,
        };
        lanes[lane].push(x);
        spots.push((x, lane));
        true
    });
    let hidden = total - list.len();
    caption(ui, "Undecided");
    let height = 10.0 + lanes.len() as f32 * (size.y + 4.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter().clone();
    gradient(&p, rect, INK, PANEL);
    for (x, color) in [(rect.left(), CLAIMANT), (rect.right() - 3.0, DEFENDER)] {
        p.rect_filled(
            Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(3.0, height)),
            0.0,
            color,
        );
    }
    p.vline(rect.center().x, rect.y_range(), Stroke::new(1.0_f32, LINE));
    for ((lean, power, reasons), (x, lane)) in list.iter().zip(spots) {
        let at = Rect::from_center_size(
            Pos2::new(
                rect.left() + x,
                rect.top() + 5.0 + size.y / 2.0 + lane as f32 * (size.y + 4.0),
            ),
            size,
        );
        paint_flag(ui.ctx(), &p, at, &power.0);
        ui.interact(at, ui.id().with(("lean", c.id, &power.0)), Sense::hover())
            .on_hover_ui(|ui| {
                let color = if *lean > 0 { CLAIMANT } else { DEFENDER };
                reasons_ui(
                    ui,
                    &name_of(content, &power.0),
                    reasons,
                    &lean_text(content, c, *lean),
                    color,
                );
            });
    }
    if hidden > 0 {
        caption(
            ui,
            &format!("{hidden} more governments are undecided and further from a decision."),
        );
    }
}
fn log(ui: &mut Ui, c: &Crisis) {
    ui.add_space(3.0);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for e in c.log.iter().rev().take(4) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                theme::flag(ui, &e.by.0, 12.0);
                if e.escalation != 0 {
                    ui.label(
                        RichText::new(theme::signed(i64::from(e.escalation)))
                            .font(bold(13.0))
                            .color(sign_color(-i64::from(e.escalation))),
                    )
                    .on_hover_text("Escalation");
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("{}  {}", short_date(e.day), e.text))
                            .font(body(13.0))
                            .color(MUTED),
                    )
                    .truncate(),
                );
            });
        }
    });
}
fn settled(ui: &mut Ui, content: &Content, c: &SettledCrisis) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, ROW);
    let y = rect.center().y;
    for (x, code) in [(18.0, &c.claimant), (62.0, &c.target)] {
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + x, y), Vec2::new(24.0, 18.0)),
            &code.0,
        );
    }
    glyph(
        p,
        Pos2::new(rect.left() + 40.0, y),
        "caret_right",
        12.0,
        MUTED,
    );
    let (word, color) = match c.end {
        CrisisEnd::Conceded => ("Gave way", CLAIMANT),
        CrisisEnd::StoodDown => ("Backed down", DEFENDER),
        CrisisEnd::Compromise => ("Settled", GOOD),
        CrisisEnd::War => ("War", BAD),
    };
    let end = line(
        p,
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        word,
        bold(13.0),
        color,
        90.0,
    );
    line(
        p,
        Pos2::new(rect.left() + 82.0, y),
        Align2::LEFT_CENTER,
        &sim_core::with_articles(&demand_text(content, &c.demand)),
        body(13.5),
        PARCHMENT,
        end.left() - rect.left() - 90.0,
    );
    response.on_hover_text(format!(
        "{} confronted {} in {}. {}.",
        name_of(content, &c.claimant.0),
        name_of(content, &c.target.0),
        short_date(c.started),
        c.end.label()
    ));
}
