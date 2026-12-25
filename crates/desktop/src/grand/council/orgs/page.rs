//! One organisation: what it means for the country, its charter, members and history.
use super::votes::{country_box, proposal};
use super::*;

/// The steps from a free trade area to one state, in short words.
const SHORT_STEPS: [&str; 8] = [
    "Trade", "Customs", "Market", "Currency", "Taxes", "Foreign", "Army", "State",
];
const STEPS: [&str; 8] = [
    "Free trade",
    "Customs union",
    "Single market",
    "Currency",
    "Taxes and debt",
    "Foreign policy",
    "Armed forces",
    "Federation",
];
fn signed_lines(parts: &[(String, i32)]) -> Vec<(String, String, Color32)> {
    parts
        .iter()
        .map(|(l, v)| {
            let v = i64::from(*v);
            (l.clone(), theme::signed(v), sign_color(v))
        })
        .collect()
}
impl Orgs {
    pub(super) fn page(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        o: &Organisation,
    ) -> Option<Outcome> {
        let me = &world.player.0;
        let mut outcome = None;
        let mut back = false;
        ui.horizontal(|ui| {
            back = material::text_button(ui, true, "All organisations", 13.5).clicked();
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if material::text_button(ui, true, "Show on map", 13.5).clicked() {
                    SHOWN.store(o.id, Ordering::Relaxed);
                    outcome = Some(Outcome::MapMode(Lens::Orgs));
                }
            });
        });
        ui.horizontal(|ui| {
            emblem(ui, 58.0, o.emblem);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(
                    egui::Label::new(
                        RichText::new(&o.name)
                            .font(display(19.0))
                            .color(BRASS_BRIGHT),
                    )
                    .wrap(),
                );
                note(ui, &o.purpose);
            });
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            if let Some((word, color)) = standing(world, o, me) {
                chip(ui, "user", &format!("You: {}", word.to_lowercase()), color);
            }
            chip(
                ui,
                field_icon(o.field),
                o.field.label(),
                org_color(o.emblem),
            );
            chip(ui, "calendar", &format!("Since {}", o.year), MUTED);
            chip(ui, "users", &format!("{} members", o.members.len()), MUTED);
            if let Some(c) = &o.chair {
                let text = o.chair_until.map_or_else(
                    || format!("{} holds the chair", name_of(content, c)),
                    |d| {
                        format!(
                            "{} holds the chair until {}",
                            name_of(content, c),
                            theme::long_date(d)
                        )
                    },
                );
                chip(ui, "crown", &name_of(content, c), BRASS_BRIGHT).on_hover_text(text);
            }
        });
        if back {
            self.open = None;
            return outcome;
        }
        let votes = format!("Votes ({})", o.motions.len());
        let members = if o.candidates.is_empty() {
            "Members".to_string()
        } else {
            format!("Members (+{})", o.candidates.len())
        };
        tabs(
            ui,
            &mut self.section,
            &[
                (Section::Overview, "Overview"),
                (Section::Charter, "Charter"),
                (Section::Members, &members),
                (
                    Section::Votes,
                    if o.motions.is_empty() {
                        "Votes"
                    } else {
                        &votes
                    },
                ),
            ],
        );
        match self.section {
            Section::Overview => overview(ui, content, world, o),
            Section::Charter => charter(ui, content, world, o),
            Section::Members => self.members(ui, content, world, o),
            Section::Votes => self.votes(ui, content, world, o),
        }
        .or(outcome)
    }
    fn members(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        o: &Organisation,
    ) -> Option<Outcome> {
        let me = &world.player.0;
        let mut outcome = None;
        if !o.candidates.is_empty() {
            theme::section(ui, "At the door");
        }
        for c in &o.candidates {
            outcome = candidate(ui, content, world, o, c).or(outcome.take());
        }
        theme::section(ui, "Members");
        let mut list: Vec<&OrgMember> = o.members.iter().collect();
        list.sort_by_cached_key(|m| {
            (
                std::cmp::Reverse(world.org_weight(content, &m.code)),
                m.code.clone(),
            )
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            for m in list {
                if member_cell(ui, content, world, o, m).clicked() && &m.code != me {
                    outcome = Some(country_link(&m.code, world));
                }
            }
        });
        if o.member(me).is_some_and(OrgMember::full) {
            theme::section(ui, "Invite a country");
            let mut options: Vec<String> = world
                .countries
                .keys()
                .map(|c| c.0.clone())
                .chain(
                    state(world)
                        .into_iter()
                        .flat_map(|s| s.minors.keys().cloned()),
                )
                .filter(|c| !o.has_member(c) && o.candidate(c).is_none())
                .filter(|c| World::org_scope_covers(content, o, c))
                .collect();
            options.sort();
            // Full nations with an entry among the smaller states are there twice.
            options.dedup();
            if options.is_empty() {
                note(
                    ui,
                    format!(
                        "Everybody it is meant for is in: {}.",
                        lower(o.scope.label())
                    ),
                );
            } else if let Some(code) =
                country_box(ui, content, &options, &mut self.guest, "org-guest")
            {
                let label = format!("Invite {}", name_of(content, &code));
                outcome = order_button(
                    ui,
                    content,
                    world,
                    order(OrgOrder::Invite { org: o.id, code }),
                    &label,
                    "envelope",
                )
                .or(outcome);
            }
        }
        outcome
    }
}
fn lower(text: &str) -> String {
    let mut c = text.chars();
    c.next()
        .map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}
fn member_cell(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    o: &Organisation,
    m: &OrgMember,
) -> Response {
    let many = o.members.len() > 30;
    let size = if many {
        Vec2::new(28.0, 22.0)
    } else {
        Vec2::new(62.0, 42.0)
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let mark = if o.chair.as_ref() == Some(&m.code) {
        BRASS_BRIGHT
    } else if m.full() {
        org_color(o.emblem)
    } else {
        BAD
    };
    if many {
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_min_size(rect.min, Vec2::new(28.0, 18.0)),
            &m.code,
        );
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - 3.0),
                rect.right_bottom(),
            ),
            0.0,
            mark,
        );
    } else {
        p.rect_filled(
            rect,
            1.0,
            if response.hovered() {
                RAISED_HOVER
            } else {
                ROW
            },
        );
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(
                Pos2::new(rect.center().x, rect.top() + 14.0),
                Vec2::new(28.0, 19.0),
            ),
            &m.code,
        );
        line(
            p,
            Pos2::new(rect.center().x, rect.bottom() - 10.0),
            Align2::CENTER_CENTER,
            &name_of(content, &m.code),
            body(11.0),
            PARCHMENT,
            rect.width() - 4.0,
        );
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - 2.0),
                rect.right_bottom(),
            ),
            0.0,
            mark,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_ui(|ui| {
            ui.set_max_width(260.0);
            ui.label(
                RichText::new(name_of(content, &m.code))
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
            );
            if let Some((word, color)) = standing(world, o, &m.code) {
                ui.label(RichText::new(word).font(bold(13.5)).color(color));
            }
            if let Some(d) = m.joined {
                note(ui, format!("Joined on {}.", theme::long_date(d)));
            }
            note(
                ui,
                format!("Voting weight {}.", world.org_weight(content, &m.code)),
            );
            if !m.opt_outs.is_empty() {
                let out: Vec<String> = m.opt_outs.iter().map(|a| lower(a.label())).collect();
                note(ui, format!("Stays out of: {}.", out.join(", ")));
            }
        })
}
/// An applicant: how far it has come, what holds it up, and whether you help or hinder.
fn candidate(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    o: &Organisation,
    c: &OrgCandidate,
) -> Option<Outcome> {
    let mut outcome = None;
    let name = name_of(content, &c.code);
    let width = ui.available_width();
    let own = c.code == world.player.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let room = if own { width } else { width - 80.0 };
        let (rect, response) = ui.allocate_exact_size(Vec2::new(room, 30.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(
            rect,
            1.0,
            if response.hovered() {
                RAISED_HOVER
            } else {
                ROW
            },
        );
        let y = rect.center().y;
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + 20.0, y), Vec2::new(25.0, 18.0)),
            &c.code,
        );
        let bar = Rect::from_min_max(
            Pos2::new(rect.right() - 104.0, y - 8.0),
            Pos2::new(rect.right() - 6.0, y + 8.0),
        );
        match c.stage {
            OrgStage::Applied => {
                line(
                    p,
                    bar.right_center(),
                    Align2::RIGHT_CENTER,
                    "Applied",
                    bold(13.0),
                    WARN,
                    98.0,
                );
            }
            OrgStage::Talks => {
                theme::paint_meter(
                    p,
                    bar,
                    c.progress as f32 / 1000.0,
                    INFO,
                    &format!("{}%", c.progress / 10),
                );
            }
            OrgStage::Ratifying => {
                line(
                    p,
                    bar.right_center(),
                    Align2::RIGHT_CENTER,
                    "Ratifying",
                    bold(13.0),
                    GOOD,
                    98.0,
                );
            }
        }
        line(
            p,
            Pos2::new(rect.left() + 40.0, y),
            Align2::LEFT_CENTER,
            &name,
            bold(13.5),
            PARCHMENT,
            bar.left() - rect.left() - 46.0,
        );
        let pressed = response.on_hover_ui(|ui| {
            let pace = world.org_talk_pace(content, o, c);
            let sum: i32 = pace.iter().map(|p| p.1).sum();
            breakdown(
                ui,
                "Speed of the entry talks",
                (format!("{sum}%"), theme::grade(sum, 60, 95)),
                &signed_lines(&pace),
            );
            let left = (1000 - c.progress) * o.talk_months() / 10 / sum.max(10);
            if c.stage == OrgStage::Talks {
                note(
                    ui,
                    format!("About {} to go at this speed.", org_years(left)),
                );
            }
            for (list, word) in [(&c.backers, "Pushed by"), (&c.opponents, "Hindered by")] {
                if !list.is_empty() {
                    let names: Vec<String> = list.iter().map(|x| name_of(content, &x.0)).collect();
                    note(ui, format!("{word} {}.", names.join(", ")));
                }
            }
        });
        if pressed.clicked() && !own {
            outcome = Some(country_link(&c.code, world));
        }
        if !own {
            for (support, icon, color) in [(true, "thumbs_up", GOOD), (false, "thumbs_down", BAD)] {
                let action = order(OrgOrder::Speak {
                    org: o.id,
                    code: c.code.clone(),
                    support,
                });
                let quote = world.strategy_quote(content, &world.player, &action);
                let label = format!("Speak {} {name}", if support { "for" } else { "against" });
                if crate::grand::council::assembly::small_button(ui, icon, color, &label, &quote)
                    .clicked()
                {
                    outcome = Some(Outcome::Order(action));
                }
            }
        }
    });
    outcome
}
fn overview(ui: &mut Ui, content: &Content, world: &World, o: &Organisation) -> Option<Outcome> {
    let me = &world.player.0;
    let mut outcome = None;
    if let Some(d) = o.starts {
        note(
            ui,
            format!("The charter takes effect on {}.", theme::long_date(d)),
        );
    }
    meaning(ui, content, world, o);
    let parts = world.org_cohesion_parts(content, o);
    let goal = parts.iter().map(|p| p.1).sum::<i32>().clamp(5, 95);
    let trend = match goal - o.cohesion {
        0 => "steady".to_string(),
        d if d > 0 => format!("rising to {goal}"),
        _ => format!("falling to {goal}"),
    };
    theme::meter(
        ui,
        o.cohesion as f32 / 100.0,
        theme::grade(o.cohesion, 25, 50),
        &format!("Cohesion {}, {trend}", o.cohesion),
    )
    .on_hover_ui(|ui| {
        breakdown(
            ui,
            "Cohesion settles at",
            (goal.to_string(), BRASS_BRIGHT),
            &signed_lines(&parts),
        );
    });
    if o.integration() > 0 {
        ladder(ui, content, world, o);
    }
    if let Some(t) = &o.treaty {
        treaty(ui, content, world, o, t);
    }
    for h in state(world)?
        .statecraft
        .orgs
        .home
        .iter()
        .filter(|h| h.org == o.id && h.who == world.player)
    {
        theme::card(ui, |ui| {
            outcome = home_vote(ui, content, world, h).or(outcome.take());
        });
    }
    // What you can do about your own place.
    theme::section(ui, "Your options");
    let mut actions: Vec<(OrgOrder, String, &str, Option<&str>)> = vec![];
    match o.member(me) {
        None if o.candidate(me).is_some() => actions.push((
            OrgOrder::Withdraw { org: o.id },
            "Withdraw the application".into(),
            "exit",
            Some("All progress in the talks is lost."),
        )),
        None => actions.push((
            OrgOrder::Apply { org: o.id },
            "Apply to join".into(),
            "plus",
            None,
        )),
        Some(m) => {
            if m.full() {
                actions.push((
                    OrgOrder::Summit { org: o.id },
                    "Call a summit".into(),
                    "people",
                    None,
                ));
            }
            if matches!(m.standing, OrgStanding::Leaving { .. }) {
                actions.push((
                    OrgOrder::ExitTalks { org: o.id },
                    "Hold exit talks".into(),
                    "chats",
                    None,
                ));
                actions.push((
                    OrgOrder::Stay { org: o.id },
                    "Stay after all".into(),
                    "check",
                    None,
                ));
            } else {
                for route in world.org_routes(content, &world.player) {
                    let how = match route {
                        OrgRoute::Government => "Leave",
                        OrgRoute::Parliament => "Leave, by parliament",
                        OrgRoute::Referendum => "Leave, by referendum",
                    };
                    actions.push((
                        OrgOrder::Leave { org: o.id, route },
                        how.into(),
                        "exit",
                        Some("What you built together ends."),
                    ));
                    if o.light() {
                        break;
                    }
                }
            }
        }
    }
    grid(
        ui,
        &actions,
        action_columns(ui),
        |ui, (what, label, icon, warning)| {
            let action = order(what.clone());
            outcome = match warning {
                Some(w) => confirm_order_button(ui, content, world, action, label, icon, w),
                None => order_button(ui, content, world, action, label, icon),
            }
            .or(outcome.take());
        },
    );
    if !o.log.is_empty() {
        theme::section(ui, "What happened");
        for n in o.log.iter().rev().take(8) {
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(78.0, 16.0),
                    egui::Label::new(
                        RichText::new(short_date(n.day))
                            .font(body(12.5))
                            .color(MUTED),
                    ),
                );
                ui.add(
                    egui::Label::new(RichText::new(&n.text).font(body(13.5)).color(PARCHMENT))
                        .wrap(),
                );
            });
        }
    }
    outcome
}
/// What membership brings and costs, line by line with today's share of it.
fn meaning(ui: &mut Ui, content: &Content, world: &World, o: &Organisation) {
    let me = &world.player;
    let member = o.has_member(&me.0);
    theme::section(
        ui,
        if member {
            "What it means for you"
        } else {
            "What it would mean for you"
        },
    );
    let lines = world.org_meaning(content, o, &me.0);
    for m in &lines {
        let now = if m.full < 0 || !member {
            m.full
        } else {
            m.full * m.settled / 100
        };
        let effect = |amount| Effect {
            kind: m.kind,
            amount,
            days: None,
            target: None,
        };
        let color = effect_color(&effect(m.full));
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
        let p = ui.painter();
        let y = rect.center().y;
        glyph(
            p,
            Pos2::new(rect.left() + 9.0, y),
            m.article.icon(),
            15.0,
            org_color(o.emblem),
        );
        let tag = line(
            p,
            Pos2::new(rect.right(), y),
            Align2::RIGHT_CENTER,
            &world.effect_text(content, me, &effect(now)),
            bold(13.0),
            color,
            rect.width() * 0.56,
        );
        line(
            p,
            Pos2::new(rect.left() + 24.0, y),
            Align2::LEFT_CENTER,
            m.article.label(),
            body(13.5),
            PARCHMENT,
            tag.left() - rect.left() - 30.0,
        );
        response.on_hover_ui(|ui| {
            ui.set_max_width(280.0);
            ui.label(
                RichText::new(m.article.label())
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
            );
            note(ui, m.article.effect());
            note(ui, format!("In return: {}", lower(m.article.duty())));
            if m.settled < 100 {
                note(
                    ui,
                    format!(
                        "Works at {}% today. In full: {}.",
                        m.settled,
                        world.effect_text(content, me, &effect(m.full))
                    ),
                );
            }
        });
    }
    if lines.is_empty() {
        note(
            ui,
            "No money and no troops: a seat at the table, and friends who remember it.",
        );
    }
    if o.binds(&me.0, OrgArticle::DefenceClause) {
        note(
            ui,
            "An attack on any member is an attack on you, and the other way round.",
        );
    }
    if !member {
        for (c, met) in world.org_conditions(content, o, &me.0) {
            ui.horizontal(|ui| {
                let (icon, color) = if met {
                    ("check_circle", GOOD)
                } else {
                    ("x_circle", BAD)
                };
                ui.label(icon_text(icon, 15.0, color));
                ui.label(RichText::new(c.label()).font(body(13.5)).color(PARCHMENT));
            });
        }
    }
}
/// How far the members have grown together, step by step.
fn ladder(ui: &mut Ui, content: &Content, world: &World, o: &Organisation) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::hover());
    let p = ui.painter();
    let n = STEPS.len();
    let gap = 3.0;
    let w = (rect.width() - gap * (n - 1) as f32) / n as f32;
    let color = org_color(o.emblem);
    let (next, bar) = world.org_next_step(content, o);
    for (i, word) in SHORT_STEPS.iter().enumerate() {
        let done = ORG_LADDER.get(i).map_or(o.federal.is_some(), |a| o.has(*a));
        let cell = Rect::from_min_size(
            Pos2::new(rect.left() + i as f32 * (w + gap), rect.top() + 18.0),
            Vec2::new(w, 20.0),
        );
        p.rect_filled(cell, 0.0, if done { color } else { ROW_ALT });
        let up = ORG_LADDER.get(i).copied() == next && !done;
        p.rect_stroke(
            cell,
            0.0,
            Stroke::new(1.0_f32, if up { BRASS_BRIGHT } else { material::SEAM }),
            StrokeKind::Inside,
        );
        line(
            p,
            cell.center(),
            Align2::CENTER_CENTER,
            word,
            bold(11.5),
            if done || up { PARCHMENT } else { MUTED },
            w - 6.0,
        );
    }
    line(
        p,
        Pos2::new(rect.left(), rect.top() + 7.0),
        Align2::LEFT_CENTER,
        &format!("Integration: {} of {n} steps", o.integration()),
        bold(13.5),
        PARCHMENT,
        rect.width(),
    );
    let what = next.map_or("one federation".to_string(), |a| lower(a.label()));
    let coming = match bar {
        Ok(()) => format!("Next: {what}. The members can be asked now."),
        Err(why) => format!("Next: {what}. {why}"),
    };
    response.on_hover_ui(|ui| {
        ui.set_max_width(290.0);
        ui.label(RichText::new("From market to state").font(display(16.0)).color(BRASS_BRIGHT));
        for (i, step) in STEPS.iter().enumerate() {
            let done = ORG_LADDER.get(i).map_or(o.federal.is_some(), |a| o.has(*a));
            ui.horizontal(|ui| {
                ui.label(icon_text(if done { "check_circle" } else { "hexagon" }, 13.0, if done { GOOD } else { MUTED }));
                ui.label(RichText::new(*step).font(body(13.5)).color(if done { PARCHMENT } else { MUTED }));
            });
        }
        note(ui, "Each big step is a treaty that every member ratifies at home, five years after the last.");
    });
    if o.federal.is_none() {
        note(ui, coming);
    }
}
fn treaty(ui: &mut Ui, content: &Content, world: &World, o: &Organisation, t: &OrgTreaty) {
    theme::card(ui, |ui| {
        let title = t.article.map_or("Treaty of federation".to_string(), |a| {
            format!("Treaty: {}", lower(a.label()))
        });
        ui.horizontal(|ui| {
            ui.label(icon_text("signature", 18.0, BRASS_BRIGHT));
            ui.label(RichText::new(title).font(bold(15.0)).color(PARCHMENT));
        });
        let all = o.members.iter().filter(|m| m.active()).count();
        theme::meter(
            ui,
            t.ratified.len() as f32 / all.max(1) as f32,
            if t.refused.is_empty() { GOOD } else { WARN },
            &format!("{} of {all} have ratified", t.ratified.len()),
        );
        note(
            ui,
            format!(
                "{} left. After that a missing answer counts as a no.",
                span(days_left(world, t.until))
            ),
        );
        if !t.refused.is_empty() {
            let names: Vec<String> = t.refused.iter().map(|c| name_of(content, c)).collect();
            note(ui, format!("Said no: {}.", names.join(", ")));
        }
    });
}
fn charter(ui: &mut Ui, content: &Content, world: &World, o: &Organisation) -> Option<Outcome> {
    let me = &world.player.0;
    let member = o.member(me);
    let mut outcome = None;
    theme::section(ui, "Articles");
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for c in &o.charter {
            let a = c.article;
            let out = member.is_some_and(|m| m.opt_outs.contains(&a));
            article_row(
                ui,
                a,
                org_color(o.emblem),
                out.then_some("You stay out"),
                c.since,
            );
            if out && a != OrgArticle::CommonCurrency {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    order(OrgOrder::OptIn {
                        org: o.id,
                        article: a,
                    }),
                    "Take part after all",
                    "check",
                )
                .or(outcome.take());
            }
        }
    });
    theme::section(ui, "How members decide");
    egui::Grid::new("org-rules")
        .num_columns(2)
        .spacing([14.0, 4.0])
        .show(ui, |ui| {
            for m in OrgMatter::ALL {
                let r = o.rule(*m);
                ui.label(RichText::new(m.label()).font(body(13.5)).color(PARCHMENT));
                ui.label(
                    RichText::new(r.label())
                        .font(bold(13.5))
                        .color(BRASS_BRIGHT),
                )
                .on_hover_text(r.text());
                ui.end_row();
            }
            for (label, value) in [
                ("Open to", o.scope.label().to_string()),
                ("Contributions", org_dues_text(o.dues).to_string()),
                ("Notice before leaving", span(o.notice_days)),
            ] {
                ui.label(RichText::new(label).font(body(13.5)).color(PARCHMENT));
                ui.add(egui::Label::new(RichText::new(value).font(bold(13.5)).color(MUTED)).wrap());
                ui.end_row();
            }
        });
    if !o.conditions.is_empty() {
        let list: Vec<String> = o.conditions.iter().map(|c| lower(c.label())).collect();
        note(ui, format!("Applicants need: {}.", list.join(", ")));
    }
    if !member.is_some_and(OrgMember::full) {
        return outcome;
    }
    theme::section(ui, "Change the charter");
    let key = egui::Id::new(("org-amend", o.id));
    let mut pick: Option<OrgMotionKind> = ui.data(|d| d.get_temp(key)).flatten();
    let label = pick
        .as_ref()
        .map_or("Choose a change".into(), |k| k.title(content));
    egui::ComboBox::from_id_salt("org-change")
        .width(ui.available_width() - 14.0)
        .selected_text(label)
        .show_ui(ui, |ui| {
            for a in OrgArticle::ALL.iter().filter(|a| !o.has(**a)) {
                let k = OrgMotionKind::AddArticle { article: *a };
                let label = k.title(content);
                ui.selectable_value(&mut pick, Some(k), label);
            }
            for c in &o.charter {
                let k = OrgMotionKind::DropArticle { article: c.article };
                let label = k.title(content);
                ui.selectable_value(&mut pick, Some(k), label);
            }
            if o.integration() >= 5 {
                let k = OrgMotionKind::Federate;
                let label = k.title(content);
                ui.selectable_value(&mut pick, Some(k), label);
            }
        });
    ui.data_mut(|d| d.insert_temp(key, pick.clone()));
    if let Some(kind) = pick {
        let gone = match &kind {
            OrgMotionKind::AddArticle { article } => o.has(*article),
            OrgMotionKind::DropArticle { article } => !o.has(*article),
            _ => false,
        };
        if gone {
            ui.data_mut(|d| d.insert_temp::<Option<OrgMotionKind>>(key, None));
        } else {
            outcome = proposal(ui, content, world, o, kind).or(outcome);
        }
    }
    outcome
}
/// One article: its name, what it gives, and on hover what it asks.
pub(super) fn article_row(
    ui: &mut Ui,
    a: OrgArticle,
    color: Color32,
    mark: Option<&str>,
    since: Option<CampaignDay>,
) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, if response.hovered() { ROW_ALT } else { ROW });
    glyph(
        p,
        Pos2::new(rect.left() + 17.0, rect.center().y),
        a.icon(),
        18.0,
        color,
    );
    let left = rect.left() + 36.0;
    let mut right = rect.right() - 6.0;
    if let Some(m) = mark {
        right = line(
            p,
            Pos2::new(right, rect.top() + 12.0),
            Align2::RIGHT_CENTER,
            m,
            bold(12.5),
            WARN,
            110.0,
        )
        .left();
    }
    line(
        p,
        Pos2::new(left, rect.top() + 12.0),
        Align2::LEFT_CENTER,
        a.label(),
        bold(14.0),
        PARCHMENT,
        right - left - 6.0,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 28.0),
        Align2::LEFT_CENTER,
        a.effect(),
        body(12.5),
        MUTED,
        rect.right() - left - 6.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(290.0);
        ui.label(
            RichText::new(a.label())
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, a.effect());
        note(ui, format!("In return: {}", lower(a.duty())));
        if let Some(d) = since {
            note(ui, format!("In force since {}.", theme::long_date(d)));
        }
        if a.may_opt_out() {
            note(ui, "A member may stay out of it.");
        }
    });
}
