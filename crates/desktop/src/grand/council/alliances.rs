//! Alliances: terms, strength, strain, and who would really come.
use super::flashpoints::sum_ui;
use super::*;

#[derive(Default)]
pub struct Alliances {
    open: Option<CountryId>,
    foe: Option<CountryId>,
    attack: bool,
    guest: Option<CountryId>,
    terms: Terms,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Terms {
    #[default]
    Defence,
    Full,
    Mine,
    Theirs,
}
impl Terms {
    const ALL: [(Self, &'static str); 4] = [
        (Self::Defence, "Defence only"),
        (Self::Full, "Defence and offence"),
        (Self::Mine, "You protect them"),
        (Self::Theirs, "They protect you"),
    ];
    fn with(self, me: &CountryId, them: &CountryId) -> AllianceTerms {
        match self {
            Self::Defence => AllianceTerms::Defence,
            Self::Full => AllianceTerms::Full,
            Self::Mine => AllianceTerms::Guarantee { by: me.clone() },
            Self::Theirs => AllianceTerms::Guarantee { by: them.clone() },
        }
    }
}
fn terms_text(content: &Content, me: &CountryId, terms: &AllianceTerms) -> String {
    match terms {
        AllianceTerms::Guarantee { by } if by == me => "You protect them".into(),
        AllianceTerms::Guarantee { by } => format!("{} protects you", name_of(content, &by.0)),
        other => other.label().into(),
    }
}
fn answer_look(answer: CallAnswer) -> (&'static str, Color32) {
    match answer {
        CallAnswer::Comes => ("sword", GOOD),
        CallAnswer::Asked => ("question", BRASS),
        CallAnswer::Aid => ("coins", WARN),
        CallAnswer::StandsAside => ("close", BAD),
    }
}
/// Signed reasons in the panel itself; long ones wrap.
pub(super) fn reasons(ui: &mut Ui, parts: &[(String, i32)]) {
    ui.spacing_mut().item_spacing.y = 3.0;
    for (label, v) in parts {
        let v = i64::from(*v);
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 17.0), Sense::hover());
            ui.painter().text(
                rect.right_center(),
                Align2::RIGHT_CENTER,
                theme::signed(v),
                bold(13.5),
                sign_color(v),
            );
            note(ui, label.as_str());
        });
    }
}
/// Who would answer, one line each, with the weightiest reason beside the name.
fn answers(ui: &mut Ui, content: &Content, calls: &[AllyCall]) {
    for c in calls {
        let them = name_of(content, &c.ally.0);
        let (icon, color) = answer_look(c.answer);
        let word = c.answer.label();
        let (rect, response) = row(ui, 38.0, &format!("{them}: {word}"), false);
        let p = ui.painter();
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(
                Pos2::new(rect.left() + 24.0, rect.center().y),
                Vec2::new(28.0, 20.0),
            ),
            &c.ally.0,
        );
        glyph(
            p,
            Pos2::new(rect.right() - 18.0, rect.center().y),
            icon,
            17.0,
            color,
        );
        let left = rect.left() + 46.0;
        let room = rect.width() - 46.0 - 36.0;
        line(
            p,
            Pos2::new(left, rect.top() + 12.0),
            Align2::LEFT_CENTER,
            &format!("{them}: {}", word.to_lowercase()),
            bold(13.5),
            PARCHMENT,
            room,
        );
        // The reason that weighs most in the direction of the answer.
        let down = matches!(c.answer, CallAnswer::Aid | CallAnswer::StandsAside);
        let reason = c
            .reasons
            .reasons
            .iter()
            .max_by_key(|(_, v)| if down { -*v } else { *v });
        if let Some((why, _)) = reason {
            line(
                p,
                Pos2::new(left, rect.bottom() - 11.0),
                Align2::LEFT_CENTER,
                why,
                body(12.5),
                MUTED,
                room,
            );
        }
        response.on_hover_ui(|ui| {
            sum_ui(
                ui,
                &format!("How {them} sees it"),
                c.reasons.score(),
                &c.reasons.reasons,
            );
        });
    }
}
/// Allies on both sides who would not fight in a war the player starts, and why.
pub(in crate::grand) fn hesitant(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    me: &CountryId,
    foe: &CountryId,
) {
    let mut calls = world.allied_answers(content, me, foe, false);
    calls.extend(world.allied_answers(content, foe, me, true));
    calls.retain(|c| matches!(c.answer, CallAnswer::Aid | CallAnswer::StandsAside));
    if !calls.is_empty() {
        caption(ui, "Would not send soldiers");
        answers(ui, content, &calls);
    }
}

impl Alliances {
    #[cfg(test)]
    pub fn chosen(ally: &str, foe: &str, guest: &str) -> Self {
        Self {
            open: Some(id(ally)),
            foe: Some(id(foe)),
            guest: Some(id(guest)),
            ..Default::default()
        }
    }
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        let mut allies = state.partners(me, Pact::Alliance);
        allies.sort_by_key(|a| {
            (
                std::cmp::Reverse(world.alliance_strength(content, me, a)),
                a.clone(),
            )
        });
        if allies.is_empty() {
            empty(
                ui,
                "shield",
                "You have no allies. In a war you would fight alone.",
            );
        }
        for ally in &allies {
            theme::card(ui, |ui| {
                outcome = self
                    .alliance(ui, content, world, state, ally)
                    .or(outcome.take());
            });
        }
        theme::section(ui, "If war comes");
        let mut foes: Vec<CountryId> = state
            .nations
            .keys()
            .filter(|c| *c != me && !allies.contains(c))
            .cloned()
            .collect();
        foes.sort_by_key(|c| {
            let near = (content.strategy.as_ref()).is_some_and(|r| r.adjacent(me, c));
            (state.opinion(me, c), !near, name_of(content, &c.0))
        });
        tabs(
            ui,
            &mut self.attack,
            &[(false, "They attack you"), (true, "You attack them")],
        );
        flag_picker(ui, content, &foes, &mut self.foe, |c| {
            vec![format!(
                "Opinion {}",
                theme::signed(i64::from(state.opinion(me, c)))
            )]
        });
        if let Some(foe) = &self.foe {
            let them = name_of(content, &foe.0);
            let ours = world.allied_answers(content, me, foe, !self.attack);
            let theirs = world.allied_answers(content, foe, me, self.attack);
            for (title, calls) in [
                ("On your side".to_string(), ours),
                (format!("With {them}"), theirs),
            ] {
                caption(ui, &title);
                if calls.is_empty() {
                    note(ui, "No other country is bound to help.");
                } else {
                    answers(ui, content, &calls);
                }
            }
        } else {
            note(
                ui,
                "Choose a government to see who would come, who would not, and why.",
            );
        }
        outcome = self.offer(ui, content, world, state).or(outcome);
        theme::section(ui, "What your country wants");
        interests(ui, content, world, me);
        theme::section(ui, "Other alliances");
        for b in &state.statecraft.alliances {
            if b.joins(me) {
                continue;
            }
            outcome = pair(ui, content, world, b).or(outcome);
        }
        outcome
    }
    fn alliance(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        ally: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        let bond = state.statecraft.bond(me, ally);
        let defence = AllianceTerms::Defence;
        let terms = bond.map_or(&defence, |b| &b.terms);
        let mut outcome = None;
        ui.horizontal(|ui| {
            if theme::flag(ui, &ally.0, 26.0)
                .on_hover_text("Open relations")
                .clicked()
            {
                outcome = Some(Outcome::OpenDiplomacy(ally.clone()));
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new(name_of(content, &ally.0))
                        .font(display(17.0))
                        .color(PARCHMENT),
                );
                note(ui, terms_text(content, me, terms));
            });
        });
        let parts = world.alliance_parts(content, me, ally);
        let strength = world.alliance_strength(content, me, ally);
        theme::meter(
            ui,
            strength as f32 / 100.0,
            theme::grade(strength, 25, 50),
            &format!("Strength {strength}"),
        )
        .on_hover_ui(|ui| sum_ui(ui, "What holds it together", strength, &parts));
        let strain = bond.map_or(0, |b| b.strain);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            chip(
                ui,
                "warning",
                &format!("Strain {strain}"),
                if strain >= 40 {
                    BAD
                } else if strain >= 15 {
                    WARN
                } else {
                    GOOD
                },
            )
            .on_hover_ui(|ui| {
                ui.set_max_width(280.0);
                let notes = bond.map_or(&[][..], |b| &b.notes);
                if notes.is_empty() {
                    note(ui, "No disappointments on record.");
                }
                for n in notes.iter().rev() {
                    note(
                        ui,
                        format!(
                            "{}: {} ({})",
                            short_date(n.day),
                            n.text,
                            theme::signed(i64::from(n.strain))
                        ),
                    );
                }
            });
            for guest in bond.map_or(&[][..], |b| &b.bases) {
                chip(
                    ui,
                    "anchor",
                    if guest == me {
                        "Your bases there"
                    } else {
                        "Their bases here"
                    },
                    INFO,
                );
            }
            if let Some(n) = bond.and_then(|b| b.notice.as_ref()) {
                chip(
                    ui,
                    "hourglass",
                    &format!("Ends in {}", span(days_left(world, n.ends))),
                    BAD,
                )
                .on_hover_text(if &n.by == me {
                    "You have given notice"
                } else {
                    "They have given notice"
                });
            }
        });
        let give = |action| {
            craft(StatecraftOrder::Alliance {
                target: ally.clone(),
                action,
            })
        };
        // An ally missing from a war of yours can be asked in person.
        for w in state
            .wars
            .iter()
            .filter(|w| w.leads(me) && w.side(ally).is_none())
        {
            let action = give(AllianceMove::CallToWar { war: w.id });
            outcome = prime_order_button(ui, content, world, action, "Ask them to fight", "sword")
                .or(outcome.take());
        }
        let open = self.open.as_ref() == Some(ally);
        if theme::menu_row(
            ui,
            "gear",
            if open {
                "Less"
            } else {
                "Work on this alliance"
            },
        )
        .clicked()
        {
            self.open = (!open).then(|| ally.clone());
        }
        if !open {
            return outcome;
        }
        let based = bond.is_some_and(|b| b.bases.contains(me));
        let hosting = bond.is_some_and(|b| !b.bases.is_empty());
        let leaving = bond
            .and_then(|b| b.notice.as_ref())
            .is_some_and(|n| &n.by == me);
        let mut actions = vec![
            (AllianceMove::Exercise, "Joint exercises", "target"),
            (AllianceMove::ShareCosts, "Ask them to pay more", "coins"),
        ];
        if !based {
            actions.push((AllianceMove::RequestBases, "Ask for bases", "anchor"));
        }
        if hosting {
            actions.push((AllianceMove::CloseBases, "Close the bases", "close"));
        }
        actions.push(if leaving {
            (AllianceMove::WithdrawNotice, "Stay after all", "handshake")
        } else {
            (AllianceMove::GiveNotice, "Give notice", "hourglass")
        });
        grid(ui, &actions, action_columns(ui), |ui, (m, label, icon)| {
            let pressed = if *m == AllianceMove::GiveNotice {
                {
                    let warning = "The alliance ends in 180 days.";
                    confirm_order_button(ui, content, world, give(m.clone()), label, icon, warning)
                }
            } else {
                order_button(ui, content, world, give(m.clone()), label, icon)
            };
            outcome = pressed.or(outcome.take());
        });
        caption(ui, "Other terms");
        let others: Vec<(AllianceTerms, &str)> = Terms::ALL
            .iter()
            .map(|(t, label)| (t.with(me, ally), *label))
            .filter(|(t, _)| t != terms)
            .collect();
        grid(ui, &others, action_columns(ui), |ui, (t, label)| {
            let action = give(AllianceMove::Propose { terms: t.clone() });
            outcome = order_button(ui, content, world, action, label, "scroll").or(outcome.take());
        });
        outcome
    }
    fn offer(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        theme::section(ui, "Offer an alliance");
        let mut options: Vec<CountryId> = state
            .nations
            .keys()
            .filter(|c| *c != me && !state.has_pact(me, c, Pact::Alliance))
            .cloned()
            .collect();
        options.sort_by_key(|c| (std::cmp::Reverse(state.opinion(me, c)), c.clone()));
        flag_picker(ui, content, &options, &mut self.guest, |c| {
            vec![format!(
                "Opinion {}",
                theme::signed(i64::from(state.opinion(me, c)))
            )]
        });
        let target = self.guest.clone()?;
        tabs(ui, &mut self.terms, &Terms::ALL);
        let action = craft(StatecraftOrder::Alliance {
            target: target.clone(),
            action: AllianceMove::Propose {
                terms: self.terms.with(me, &target),
            },
        });
        match world.strategy_quote(content, me, &action) {
            Ok(Quote {
                acceptance: Some(a),
                ..
            }) => {
                caption(ui, "Their view");
                reasons(ui, &a.reasons);
            }
            Err(why) => note(ui, why),
            Ok(_) => {}
        }
        prime_order_button(
            ui,
            content,
            world,
            action,
            &format!("Send to {}", name_of(content, &target.0)),
            "shield",
        )
    }
}
fn pair(ui: &mut Ui, content: &Content, world: &World, b: &AllianceBond) -> Option<Outcome> {
    let (x, y) = (name_of(content, &b.a.0), name_of(content, &b.b.0));
    let strength = world.alliance_strength(content, &b.a, &b.b);
    let (rect, response) = row(
        ui,
        30.0,
        &format!("{x} and {y}, strength {strength}"),
        false,
    );
    let p = ui.painter();
    for (i, c) in [&b.a, &b.b].into_iter().enumerate() {
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(
                Pos2::new(rect.left() + 18.0 + 28.0 * i as f32, rect.center().y),
                Vec2::new(23.0, 17.0),
            ),
            &c.0,
        );
    }
    let bar = Rect::from_center_size(
        Pos2::new(rect.right() - 34.0, rect.center().y),
        Vec2::new(48.0, 8.0),
    );
    p.rect_filled(bar, 1.0, INK);
    let mut filled = bar;
    filled.set_width(bar.width() * strength.max(3) as f32 / 100.0);
    p.rect_filled(filled, 1.0, theme::grade(strength, 25, 50));
    let left = rect.left() + 64.0;
    line(
        p,
        Pos2::new(left, rect.center().y),
        Align2::LEFT_CENTER,
        &format!("{x} and {y}"),
        body(13.5),
        PARCHMENT,
        bar.left() - left - 8.0,
    );
    let clicked = response.clicked();
    response.on_hover_ui(|ui| {
        note(ui, b.terms.label());
        sum_ui(
            ui,
            "What holds it together",
            strength,
            &world.alliance_parts(content, &b.a, &b.b),
        );
    });
    clicked.then(|| Outcome::OpenDiplomacy(b.a.clone()))
}
fn kind_icon(kind: InterestKind) -> &'static str {
    match kind {
        InterestKind::SecurityZone => "shield",
        InterestKind::Rival => "sword",
        InterestKind::Lifeline => "drop",
        InterestKind::Partner => "handshake",
        InterestKind::Ambition => "flag_banner",
    }
}
/// A government's interests and where each stands today.
pub(in crate::grand) fn interests(ui: &mut Ui, content: &Content, world: &World, who: &CountryId) {
    for i in interests_of(who) {
        let (standing, why) = world.interest_standing(content, i);
        let why = with_articles(&why);
        let status = if standing == InterestStanding::Open {
            "Not secured"
        } else {
            standing.label()
        };
        let color = match standing {
            InterestStanding::Safe => GOOD,
            InterestStanding::Open => WARN,
            InterestStanding::Pressed => BAD,
        };
        let weight = match i.weight {
            3 => "vital",
            2 => "important",
            _ => "wished for",
        };
        let (rect, response) = row(ui, 38.0, &format!("{}: {status}", i.title), false);
        let p = ui.painter();
        glyph(
            p,
            Pos2::new(rect.left() + 20.0, rect.center().y),
            kind_icon(i.kind),
            17.0,
            color,
        );
        let left = rect.left() + 40.0;
        let word = p.text(
            Pos2::new(rect.right() - 10.0, rect.top() + 12.0),
            Align2::RIGHT_CENTER,
            status,
            bold(12.5),
            color,
        );
        line(
            p,
            Pos2::new(left, rect.top() + 12.0),
            Align2::LEFT_CENTER,
            i.title,
            bold(13.5),
            PARCHMENT,
            word.left() - left - 6.0,
        );
        line(
            p,
            Pos2::new(left, rect.bottom() - 11.0),
            Align2::LEFT_CENTER,
            &why,
            body(12.5),
            MUTED,
            rect.right() - left - 10.0,
        );
        response.on_hover_ui(|ui| {
            ui.set_max_width(280.0);
            ui.label(
                RichText::new(i.title)
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
            );
            note(ui, format!("{}, {weight}", i.kind.label()));
            note(ui, i.why);
            let places: Vec<String> = i.places.iter().map(|c| name_of(content, c)).collect();
            note(ui, places.join(", "));
        });
    }
}
