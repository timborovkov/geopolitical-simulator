//! What another government thinks and wants, the treaty table, and rivalry.
use super::super::council::{article_icon, caption, craft, two_lists};
use super::*;

pub struct Deal {
    /// Whom the draft is for; it is cleared when another power is opened.
    with: Option<CountryId>,
    draft: TreatyDraft,
    /// The last request for a counter-offer found nothing.
    stuck: bool,
}
impl Default for Deal {
    fn default() -> Self {
        Self {
            with: None,
            draft: TreatyDraft {
                years: 5,
                ..Default::default()
            },
            stuck: false,
        }
    }
}
/// Trust, favours, infamy and the reasons behind their opinion.
pub fn relationship(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    other: &CountryId,
) {
    let me = &world.player;
    let s = &state.statecraft;
    let trust = world.trust(other, me);
    let (owed, owing) = (s.esteem(me, other).favours, s.esteem(other, me).favours);
    let infamy = world.infamy(other);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        chip(
            ui,
            "handshake",
            &format!("Trust {}", theme::signed(i64::from(trust))),
            opinion_color(trust),
        )
        .on_hover_text(
            "How far they rely on your word. It grows with kept treaties and collapses when you break one.",
        );
        if owed > 0 {
            chip(ui, "star", &format!("Owes you {owed}"), GOOD).on_hover_text(
                "Favours you can call in for a treaty, a council vote or support in a crisis.",
            );
        }
        if owing > 0 {
            chip(ui, "star", &format!("You owe {owing}"), WARN)
                .on_hover_text("They can call this in when they need you.");
        }
        chip(
            ui,
            "skull",
            &format!("Infamy {infamy}"),
            if infamy >= CONTAINMENT_AT {
                BAD
            } else if infamy >= WARY_AT {
                WARN
            } else {
                MUTED
            },
        )
        .on_hover_ui(|ui| {
            ui.set_max_width(280.0);
            note(
                ui,
                format!(
                    "How far the world distrusts them. At {CONTAINMENT_AT} others form a coalition."
                ),
            );
            for n in s.infamy.get(other).into_iter().flat_map(|i| &i.notes).rev() {
                note(
                    ui,
                    format!("{}  {}", theme::signed(i64::from(n.amount)), n.reason),
                );
            }
        });
        if s.is_rival(other, me) {
            chip(ui, "fire", "Names you its rival", BAD);
        }
        if s.is_rival(me, other) {
            chip(ui, "fire", "Your declared rival", BAD);
        }
        for o in s.orgs.of(&me.0).filter(|o| o.close() && o.active(&other.0)) {
            chip(ui, "users_four", &o.short, INFO).on_hover_text(&o.name);
        }
        if let Some(c) = s.containment(other) {
            chip(
                ui,
                "users",
                &format!("Contained by {}", c.members.len()),
                WARN,
            );
        }
    });
    // The five weightiest reasons, as back-to-back bars.
    let mut parts = world.opinion_parts(content, me, other);
    parts.sort_by_key(|(label, v)| (std::cmp::Reverse(v.abs()), label.clone()));
    if parts.is_empty() {
        return;
    }
    let top = parts.iter().map(|p| p.1.abs()).max().unwrap_or(1).max(20) as f32;
    let more = parts.len().saturating_sub(5);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (label, value) in parts.iter().take(5) {
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
            let p = ui.painter();
            let y = rect.center().y;
            let half = (rect.width() * 0.17).min(90.0);
            let axis = rect.right() - half - 34.0;
            let x = axis + half * *value as f32 / top;
            let color = sign_color(i64::from(*value));
            gradient(
                p,
                Rect::from_x_y_ranges(axis.min(x)..=axis.max(x), y - 4.0..=y + 4.0),
                color,
                color.lerp_to_gamma(INK, 0.4),
            );
            p.vline(axis, rect.y_range(), Stroke::new(1.0_f32, LINE));
            p.text(
                Pos2::new(rect.right(), y),
                Align2::RIGHT_CENTER,
                theme::signed(i64::from(*value)),
                bold(13.5),
                color,
            );
            line(
                p,
                rect.left_center(),
                Align2::LEFT_CENTER,
                label,
                body(13.5),
                PARCHMENT,
                axis - half - rect.left() - 6.0,
            );
        }
        if more > 0 {
            ui.label(
                RichText::new(format!("and {more} smaller reasons"))
                    .font(body(13.0))
                    .color(FAINT),
            )
            .on_hover_ui(|ui| {
                let lines: Vec<_> = parts
                    .iter()
                    .map(|(l, v)| {
                        (
                            l.clone(),
                            theme::signed(i64::from(*v)),
                            sign_color(i64::from(*v)),
                        )
                    })
                    .collect();
                let opinion = state.opinion(me, other);
                breakdown(
                    ui,
                    "Their opinion",
                    (theme::signed(i64::from(opinion)), opinion_color(opinion)),
                    &lines,
                );
            });
        }
    });
}
/// Treaties between the two governments.
pub fn treaties(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    other: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    for t in state.statecraft.treaties_between(me, other) {
        theme::card(ui, |ui| {
            two_lists(
                ui,
                content,
                ("You receive", t.receives(me)),
                ("You give", t.gives(me)),
            );
            let left = days_left(world, t.expires);
            note(ui, format!("Runs for another {}.", span(left)));
            let renew = craft(StatecraftOrder::RenewTreaty { treaty: t.id });
            ui.columns(2, |cells| {
                outcome = order_button(&mut cells[0], content, world, renew, "Renew", "check")
                    .or(outcome.take());
                outcome = confirm_order_button(
                    &mut cells[1],
                    content,
                    world,
                    craft(StatecraftOrder::BreakTreaty { treaty: t.id }),
                    "Break it",
                    "close",
                    "Every government will hear that your word is worth less.",
                )
                .or(outcome.take());
            });
        });
    }
    outcome
}
impl Deal {
    /// Articles on both sides, their verdict, and a way to ask what would work.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        other: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        if self.with.as_ref() != Some(other) {
            *self = Self {
                with: Some(other.clone()),
                ..Default::default()
            };
        }
        let them = name_of(content, &other.0);
        let wishes = world.treaty_wishes(content, me, other);
        if !wishes.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                ui.label(RichText::new("They want").font(bold(13.0)).color(MUTED));
                for (x, value) in wishes.iter().take(3) {
                    let held = self.draft.give.contains(x);
                    if chip(
                        ui,
                        article_icon(x),
                        &article_text(content, x),
                        if held { BRASS_BRIGHT } else { GOOD },
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(format!("Worth {value} to them. Click to offer it."))
                    .clicked()
                        && !held
                    {
                        self.draft.give.push(x.clone());
                        self.stuck = false;
                    }
                }
            });
        }
        let before = self.draft.clone();
        ui.columns(2, |cells| {
            for (ui, giving) in cells.iter_mut().zip([true, false]) {
                let (list, title, color) = if giving {
                    (&mut self.draft.give, "You offer", WARN)
                } else {
                    (&mut self.draft.want, "You ask", GOOD)
                };
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(RichText::new(title).font(bold(14.0)).color(color));
                let (giver, taker) = if giving { (me, other) } else { (other, me) };
                let mut drop = None;
                for (i, x) in list.iter().enumerate() {
                    if article_row(ui, content, x, color) {
                        drop = Some(i);
                    }
                }
                if let Some(i) = drop {
                    list.remove(i);
                }
                if list.len() < MAX_ARTICLES {
                    add_article(ui, content, world, giver, taker, giving, list);
                }
            }
        });
        ui.add_space(2.0);
        tabs(
            ui,
            &mut self.draft.years,
            &[
                (2, "2 years"),
                (5, "5 years"),
                (8, "8 years"),
                (10, "10 years"),
            ],
        );
        let owed = world
            .strategy
            .as_ref()
            .map_or(0, |s| s.statecraft.esteem(me, other).favours);
        if owed > 0 {
            ui.checkbox(
                &mut self.draft.favour,
                format!("Call in a favour ({owed} owed)"),
            );
        } else {
            self.draft.favour = false;
        }
        if self.draft != before {
            self.stuck = false;
        }
        if self.draft.give.is_empty() && self.draft.want.is_empty() {
            note(ui, "Put something on the table to see how they take it.");
            return None;
        }
        let action = craft(StatecraftOrder::ProposeTreaty {
            target: other.clone(),
            draft: self.draft.clone(),
        });
        let quote = world.strategy_quote(content, me, &action);
        let acceptance = world.treaty_acceptance(content, me, other, &self.draft);
        verdict(ui, &them, &acceptance);
        let mut outcome = None;
        if let Err(reason) = &quote {
            note(ui, reason);
        }
        ui.columns(2, |cells| {
            if order_response(
                &mut cells[1],
                "What would work?",
                "question",
                &if acceptance.accepted() {
                    Err(format!("{them} already likes this deal."))
                } else {
                    Ok(Quote::default())
                },
                Tone::Plain,
            )
            .clicked()
            {
                match world.treaty_counter(content, me, other, &self.draft) {
                    Some(d) => self.draft = d,
                    None => self.stuck = true,
                }
            }
            outcome =
                prime_order_button(&mut cells[0], content, world, action, "Propose", "envelope");
        });
        if self.stuck {
            note(
                ui,
                format!(
                    "Nothing you can offer would win {them} over. Ask for less, or mend relations first."
                ),
            );
        }
        if outcome.is_some() {
            self.draft = Self::default().draft;
        }
        outcome
    }
}
/// One article on the table. Returns true when the player takes it off.
fn article_row(ui: &mut Ui, content: &Content, x: &TreatyArticle, color: Color32) -> bool {
    let label = article_text(content, x);
    let (rect, response) = row(ui, 26.0, &format!("Remove {label}"), false);
    let p = ui.painter();
    let y = rect.center().y;
    glyph(
        p,
        Pos2::new(rect.left() + 13.0, y),
        article_icon(x),
        15.0,
        color,
    );
    glyph(
        p,
        Pos2::new(rect.right() - 11.0, y),
        "close",
        12.0,
        if response.hovered() { BAD } else { FAINT },
    );
    line(
        p,
        Pos2::new(rect.left() + 27.0, y),
        Align2::LEFT_CENTER,
        &label,
        body(13.5),
        PARCHMENT,
        rect.width() - 50.0,
    );
    response.clicked()
}
fn add_article(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    giver: &CountryId,
    taker: &CountryId,
    giving: bool,
    list: &mut Vec<TreatyArticle>,
) {
    let mut picked = None;
    egui::ComboBox::from_id_salt(("article", giving))
        .width((ui.available_width() - 12.0).max(60.0))
        .height(320.0)
        .truncate()
        .selected_text(if giving {
            "Add an offer"
        } else {
            "Add a request"
        })
        .show_ui(ui, |ui| {
            let places = world
                .contested_states(giver, taker)
                .into_iter()
                .flat_map(|state| {
                    [
                        TreatyArticle::NonInterference {
                            state: state.clone(),
                        },
                        TreatyArticle::SphereRecognition { state },
                    ]
                });
            let trade = world.trade_options(content, giver, taker);
            let arms = world.nuclear_options(content, giver, taker);
            for x in TreatyArticle::GENERAL
                .into_iter()
                .chain(places)
                .chain(trade)
                .chain(arms)
            {
                if list.contains(&x) {
                    continue;
                }
                let legal = world.article_legal(content, giver, taker, &x);
                let response = ui
                    .add_enabled(
                        legal.is_ok(),
                        egui::Button::new(article_text(content, &x)).frame(false),
                    )
                    .on_hover_ui(|ui| {
                        ui.set_max_width(260.0);
                        for text in world.article_lines(content, giver, taker, &x, giving) {
                            note(ui, text);
                        }
                    });
                match legal {
                    Err(reason) => {
                        response.on_disabled_hover_text(reason);
                    }
                    Ok(()) if response.clicked() => picked = Some(x),
                    Ok(()) => {}
                }
            }
        });
    if let Some(x) = picked {
        list.push(x);
    }
}
/// Their answer as a needle between no and yes, with every reason on hover.
fn verdict(ui: &mut Ui, them: &str, a: &Acceptance) {
    let score = a.score();
    let color = if a.accepted() {
        GOOD
    } else if score >= -10 {
        WARN
    } else {
        BAD
    };
    let word = if a.accepted() {
        format!("{them} would sign ({})", theme::signed(i64::from(score)))
    } else {
        format!("{them} refuses ({})", theme::signed(i64::from(score)))
    };
    caption(ui, "Their view");
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::hover());
    let p = ui.painter();
    line(
        p,
        rect.left_top(),
        Align2::LEFT_TOP,
        &word,
        bold(15.0),
        color,
        rect.width(),
    );
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - 12.0),
        rect.right_bottom(),
    );
    opinion_bar(p, bar, (score * 2).clamp(-100, 100));
    response.on_hover_ui(|ui| acceptance_ui(ui, a));
    let mut parts = a.reasons.clone();
    parts.sort_by_key(|(label, v)| (std::cmp::Reverse(v.abs()), label.clone()));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 1.0);
        for (label, v) in parts.iter().take(4) {
            ui.label(
                RichText::new(format!("{} {label}", theme::signed(i64::from(*v))))
                    .font(body(13.0))
                    .color(sign_color(i64::from(*v))),
            );
        }
    });
}
