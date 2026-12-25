//! My Party: the people who put the government there and could take it away.
//! In closed systems the same view shows the committee, family, council or inner circle.
use super::elections::{circle, odds_tip, party_color, plate, wing_color};
use super::*;

#[derive(Default)]
pub(super) struct MyParty {
    pub(super) wing: Option<Wing>,
    pub(super) founder: super::founding::Founder,
}
fn wing_icon(wing: Wing) -> &'static str {
    match wing {
        Wing::Reform => "lightbulb",
        Wing::Centre => "scales",
        Wing::OldGuard => "castle_turret",
    }
}
impl MyParty {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let me = &world.player;
        let Some(x) = world.own_party(me) else {
            empty(
                ui,
                "users_three",
                "No organisation stands behind this government.",
            );
            return None;
        };
        let elected = p.regime.competitive();
        let mut outcome = None;
        head(ui, content, world, p, x);
        outcome = challenge(ui, content, world, p).or(outcome);
        ui.columns(2, |cells| {
            gauge(
                &mut cells[0],
                "handshake",
                "Unity",
                x.cohesion,
                grade(x.cohesion, 35, 55),
            )
            .on_hover_ui(|ui| {
                why(
                    ui,
                    "Unity",
                    x.cohesion,
                    &world.cohesion_reasons(me, &x.id),
                    true,
                );
                note(ui, "A divided organisation votes against its own ministers, loses elections and, in the end, splits.");
            });
            gauge(
                &mut cells[1],
                "users_three",
                "Organisation",
                x.organisation,
                grade(x.organisation, 30, 55),
            )
            .on_hover_ui(|ui| {
                ui.set_max_width(280.0);
                note(ui, "Members, offices and volunteers. It brings in dues, wins campaign weeks and gets voters to the polls. It rusts slowly in office.");
            });
        });
        if !elected {
            circle(ui, p, x);
        }
        theme::section(
            ui,
            if elected {
                "Wings of the party"
            } else {
                "Who sits at the table"
            },
        );
        for f in &x.factions {
            let chosen = self.wing == Some(f.wing);
            if wing_row(ui, p, f, chosen).clicked() {
                self.wing = (!chosen).then_some(f.wing);
            }
            if chosen {
                outcome = wing_card(ui, content, world, p, f).or(outcome);
            }
        }
        if self.wing.is_none() {
            note(ui, "Choose a wing to deal with it.");
        }
        if !x.pledges.is_empty() {
            theme::section(ui, "Promises to keep");
            for g in &x.pledges {
                let (text, color) = match g.due {
                    Some(day) => {
                        let left = days_left(world, day);
                        (
                            format!("{} left", span(left)),
                            if left < 365 { WARN } else { GOOD },
                        )
                    }
                    None => ("If you win".into(), MUTED),
                };
                ui.horizontal_wrapped(|ui| {
                    chip(ui, category_icon(g.law.category()), g.law.label(), color)
                        .on_hover_text(g.law.definition().text);
                    ui.label(RichText::new(text).font(bold(13.0)).color(color));
                });
            }
            note(
                ui,
                "Kept: 5 legitimacy and 1.2% support. Broken: 7 legitimacy for two years and 1.8% support.",
            );
        }
        theme::section(ui, "Organisation and funds");
        let mut tools = vec![
            (PartyOrder::Recruit, "Open new branches", "plus"),
            (PartyOrder::Fundraise, "Raise party funds", "hand_coins"),
        ];
        if !elected {
            tools.truncate(1);
        }
        outcome = super::elections::buttons(ui, content, world, &tools).or(outcome);
        if elected {
            note(
                ui,
                format!(
                    "Independent of the treasury: {} in the party account.",
                    world.campaign_money(content, me, x.funds)
                ),
            );
            theme::section(ui, "Where everyone stands");
            compass(ui, world, p);
            note(
                ui,
                "The white ring is where voters lean today. Support is the average of the last three polls.",
            );
        } else if p.parties.len() > 1 {
            theme::section(ui, "Other parties");
        }
        if elected || p.parties.len() > 1 {
            outcome = self.parties(ui, content, world, p, x).or(outcome);
        }
        self.founder.form(ui, content, world, p, x).or(outcome)
    }
}
fn head(ui: &mut Ui, content: &Content, world: &World, p: &Polity, x: &Party) {
    let me = &world.player;
    let elected = p.regime.competitive();
    let color = party_color(p, &x.id);
    theme::card(ui, |ui| {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::hover());
            portrait(ui.painter(), rect, &x.chair, color);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(
                    egui::Label::new(
                        RichText::new(&x.name)
                            .font(display(19.0))
                            .color(BRASS_BRIGHT),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{} {}{}",
                            if elected { "Party chair" } else { "Secretary" },
                            x.chair,
                            // Terms that began before the campaign have no recorded date.
                            if x.chair_since.units() == 0 {
                                String::new()
                            } else {
                                format!(" since {}", short_date(x.chair_since))
                            }
                        ))
                        .font(body(13.5))
                        .color(PARCHMENT),
                    )
                    .wrap(),
                )
                .on_hover_text("An invented figure who runs the organisation. The head of government is somebody else.");
            });
        });
        ui.add_space(6.0);
        ui.columns(3, |cells| {
            let years = world.years_in_power(me);
            plate(
                &mut cells[0],
                "In power",
                &match years {
                    0 => "First year".into(),
                    1 => "1 year".into(),
                    n => format!("{n} years"),
                },
                if elected && years >= 8 { WARN } else { PARCHMENT },
            )
            .on_hover_text("Voters tire of every government. The longer it lasts, the more support drains away.");
            plate(
                &mut cells[1],
                "Chair's appeal",
                &x.appeal.to_string(),
                grade(x.appeal, 40, 55),
            );
            if elected {
                plate(
                    &mut cells[2],
                    "Funds",
                    &world.campaign_money(content, me, x.funds),
                    PARCHMENT,
                );
            } else {
                plate(
                    &mut cells[2],
                    "Loyalty",
                    &p.loyalty.to_string(),
                    grade(p.loyalty, 35, 50),
                );
            }
        });
    });
}
fn challenge(ui: &mut Ui, content: &Content, world: &World, p: &Polity) -> Option<Outcome> {
    let me = &world.player;
    let c = p.elections.challenge.as_ref()?;
    let mut outcome = None;
    let odds = world.chair_odds(me);
    banner(ui, "users_three", WARN, "The chair is challenged", |ui| {
        note(
            ui,
            format!(
                "{} of the {} wants the job. Members vote in {}.",
                c.challenger,
                wing_name(&p.regime, c.wing).to_lowercase(),
                span(days_left(world, c.deadline))
            ),
        );
        theme::meter(
            ui,
            odds as f32 / 100.0,
            grade(odds, 40, 60),
            &format!("{odds}% chance the chair survives"),
        )
        .on_hover_ui(|ui| odds_tip(ui, "The chair survives", odds, &world.chair_reasons(me)));
        if c.fighting {
            note(ui, "The chair is fighting for every vote.");
        }
        let list: Vec<_> = ChairAnswer::ALL
            .iter()
            .map(|a| {
                (
                    PartyOrder::AnswerChallenge { answer: *a },
                    a.label(),
                    match a {
                        ChairAnswer::Fight => "hand_fist",
                        ChairAnswer::Deal => "handshake",
                        ChairAnswer::StandDown => "door_open",
                    },
                )
            })
            .collect();
        outcome = super::elections::buttons(ui, content, world, &list);
    });
    outcome
}
fn wing_row(ui: &mut Ui, p: &Polity, f: &Faction, chosen: bool) -> Response {
    let name = wing_name(&p.regime, f.wing);
    let (rect, response) = row(ui, 58.0, name, chosen);
    let painter = ui.painter();
    let face = Rect::from_center_size(rect.left_center() + Vec2::new(28.0, 0.0), Vec2::splat(40.0));
    portrait(painter, face, &f.leader, wing_color(f.wing));
    let left = rect.left() + 56.0;
    let number = painter.text(
        Pos2::new(rect.right() - 10.0, rect.top() + 16.0),
        Align2::RIGHT_CENTER,
        format!("weight {}%", f.weight),
        bold(13.0),
        PARCHMENT,
    );
    line(
        painter,
        Pos2::new(left, rect.top() + 15.0),
        Align2::LEFT_CENTER,
        name,
        bold(14.0),
        PARCHMENT,
        number.left() - left - 6.0,
    );
    line(
        painter,
        Pos2::new(left, rect.top() + 31.0),
        Align2::LEFT_CENTER,
        &format!("{} wants {}", f.leader, f.wants.label().to_lowercase()),
        body(12.5),
        MUTED,
        rect.right() - left - 10.0,
    );
    let word = painter.text(
        Pos2::new(rect.right() - 10.0, rect.bottom() - 10.5),
        Align2::RIGHT_CENTER,
        format!("mood {}", f.mood),
        body(12.0),
        mood_color(f.mood),
    );
    bar(
        painter,
        Rect::from_min_max(
            Pos2::new(left, rect.bottom() - 13.0),
            Pos2::new(word.left() - 8.0, rect.bottom() - 8.0),
        ),
        f.mood as f32 / 100.0,
        mood_color(f.mood),
    );
    response.on_hover_text(format!(
        "Mood {}, weight {}%. Pass the law this wing wants and its mood rises; pass the opposite and it falls.",
        f.mood, f.weight
    ))
}
fn wing_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    f: &Faction,
) -> Option<Outcome> {
    let mut outcome = None;
    let wing = f.wing;
    theme::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            chip(ui, wing_icon(wing), f.wants.label(), INFO)
                .on_hover_text(f.wants.definition().text);
        });
        let mut list = vec![
            (PartyOrder::Heed { wing }, "Give way", "thumbs_up"),
            (
                PartyOrder::Discipline { wing },
                "Call to order",
                "megaphone",
            ),
            (PartyOrder::NewChair { wing }, "New chair from here", "user"),
        ];
        if p.regime.competitive() {
            list.push((
                PartyOrder::Congress { wing },
                "Congress on their platform",
                "users_four",
            ));
        }
        outcome = super::elections::buttons(ui, content, world, &list);
    });
    outcome
}
/// Support in tenths of a percent as the polls see it, so this page agrees with
/// the poll chart. Without polls it is the party's own count.
fn polled(world: &World, x: &Party) -> i32 {
    world
        .poll_average(&world.player)
        .into_iter()
        .find(|(party, _)| *party == x.id)
        .map_or(x.support, |(_, share)| share)
}
/// Parties on two axes, with the mood of the voters as a ring.
fn compass(ui: &mut Ui, world: &World, p: &Polity) {
    let side = ui.available_width().min(300.0);
    let (outer, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), side * 0.78), Sense::hover());
    let rect = Rect::from_center_size(outer.center(), Vec2::new(side, side * 0.78));
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, ROW);
    painter.hline(rect.x_range(), rect.center().y, Stroke::new(1.0_f32, LINE));
    painter.vline(rect.center().x, rect.y_range(), Stroke::new(1.0_f32, LINE));
    let field = rect.shrink(20.0);
    let at = |economy: i32, society: i32| {
        field.center()
            + Vec2::new(
                field.width() / 2.0 * economy as f32 / 100.0,
                -field.height() / 2.0 * society as f32 / 100.0,
            )
    };
    for (pos, anchor, text) in [
        (
            rect.left_center() + Vec2::new(5.0, -8.0),
            Align2::LEFT_CENTER,
            "Left",
        ),
        (
            rect.right_center() + Vec2::new(-5.0, -8.0),
            Align2::RIGHT_CENTER,
            "Right",
        ),
        (
            rect.center_top() + Vec2::new(0.0, 9.0),
            Align2::CENTER_CENTER,
            "Traditional",
        ),
        (
            rect.center_bottom() - Vec2::new(0.0, 9.0),
            Align2::CENTER_CENTER,
            "Liberal",
        ),
    ] {
        painter.text(pos, anchor, text, body(11.5), MUTED);
    }
    let e = &p.elections;
    painter.circle_stroke(
        at(e.mood_economy, e.mood_society),
        17.0,
        Stroke::new(1.5_f32, PARCHMENT),
    );
    let own = &world.player_country().ruling_party;
    let mut hovered = None;
    for x in &p.parties {
        let center = at(x.economy, x.society);
        let r = 4.0 + (polled(world, x).max(0) as f32).sqrt() * 0.42;
        painter.circle_filled(center, r, party_color(p, &x.id));
        if x.id == *own {
            painter.circle_stroke(center, r + 2.0, Stroke::new(2.0_f32, BRASS_BRIGHT));
        }
        if response
            .hover_pos()
            .is_some_and(|q| q.distance(center) < r + 3.0)
        {
            hovered = Some(x);
        }
    }
    response.on_hover_text(hovered.map_or_else(
        || {
            "The white ring is where voters lean today. It moves against whoever governs."
                .to_string()
        },
        |x| format!("{}: {:.1}% support", x.name, polled(world, x) as f32 / 10.0),
    ));
}
impl MyParty {
    fn parties(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
        own: &Party,
    ) -> Option<Outcome> {
        let mut outcome = None;
        let c = world.player_country();
        let mut list: Vec<&Party> = p.parties.iter().collect();
        list.sort_by_key(|x| std::cmp::Reverse(polled(world, x)));
        for x in list {
            let (rect, response) = row(
                ui,
                34.0,
                &x.name,
                x.id == c.ruling_party || self.founder.partner.as_ref() == Some(&x.id),
            );
            let painter = ui.painter();
            painter.circle_filled(
                rect.left_center() + Vec2::new(14.0, 0.0),
                6.0,
                party_color(p, &x.id),
            );
            let number = painter.text(
                rect.right_center() - Vec2::new(10.0, 0.0),
                Align2::RIGHT_CENTER,
                format!("{:.1}%", polled(world, x) as f32 / 10.0),
                bold(14.0),
                PARCHMENT,
            );
            line(
                painter,
                rect.left_center() + Vec2::new(28.0, -7.0),
                Align2::LEFT_CENTER,
                &x.name,
                bold(13.5),
                PARCHMENT,
                number.left() - rect.left() - 36.0,
            );
            let role = if x.standing != PartyStanding::Open {
                x.standing.label().to_string()
            } else if x.id == c.ruling_party {
                "Leads the government".to_string()
            } else if c.coalition.contains(&x.id) {
                "In the coalition".to_string()
            } else if x.founded.units() > 30 {
                format!("Founded {}", short_date(x.founded))
            } else {
                "Opposition".to_string()
            };
            line(
                painter,
                rect.left_center() + Vec2::new(28.0, 8.0),
                Align2::LEFT_CENTER,
                &role,
                body(12.0),
                MUTED,
                number.left() - rect.left() - 36.0,
            );
            let response = response.on_hover_ui(|ui| {
                ui.set_max_width(280.0);
                ui.label(
                    RichText::new(&x.name)
                        .font(display(16.0))
                        .color(BRASS_BRIGHT),
                );
                note(
                    ui,
                    format!(
                        "Chair {} · appeal {} · unity {} · organisation {}",
                        x.chair, x.appeal, x.cohesion, x.organisation
                    ),
                );
                if let Some(g) = x.pledges.first() {
                    note(ui, format!("Promises: {}", g.law.label().to_lowercase()));
                }
            });
            let chosen = self.founder.partner.as_ref() == Some(&x.id);
            if response.clicked() && x.id != own.id {
                self.founder.partner = (!chosen).then(|| x.id.clone());
            }
            if chosen && x.id != own.id {
                outcome = self
                    .founder
                    .dealings(ui, content, world, own, x)
                    .or(outcome);
            }
        }
        if self.founder.partner.is_none() && p.parties.len() > 1 {
            note(ui, "Choose a party to deal with it.");
        }
        outcome
    }
}
