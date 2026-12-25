//! Laboratories beyond the tree: decisions, the plan, the national focus, great
//! projects, foreign partners and how the world compares.
use super::research::{branch_color, effect_look, order, points};
use super::*;

pub(super) fn lab(o: LabOrder) -> StrategyAction {
    order(IndustryOrder::Lab(o))
}
fn title(ui: &mut Ui, icon: &str, text: &str, side: &str, color: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    glyph(
        p,
        rect.left_center() + Vec2::new(11.0, 0.0),
        icon,
        18.0,
        color,
    );
    let mut room = rect.width() - 30.0;
    if !side.is_empty() {
        let end = line(
            p,
            rect.right_center(),
            Align2::RIGHT_CENTER,
            side,
            bold(13.0),
            MUTED,
            rect.width() * 0.45,
        );
        room = end.left() - rect.left() - 36.0;
    }
    line(
        p,
        rect.left_center() + Vec2::new(28.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        bold(15.0),
        PARCHMENT,
        room,
    );
    response
}

/// A decision waiting in the laboratories: every answer with its price and odds.
pub(super) fn moment(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let r = &world.national_industry(&world.player)?.research;
    let m = r.moment.as_ref()?;
    let mut outcome = None;
    theme::card(ui, |ui| {
        title(
            ui,
            m.kind.icon(),
            m.kind.label(),
            &format!("{} left", span(days_left(world, m.expires))),
            BRASS_BRIGHT,
        );
        note(
            ui,
            format!("{}. {}", World::moment_subject(m), m.kind.text()),
        );
        ui.add_space(4.0);
        for (i, o) in m.kind.options().iter().enumerate() {
            let pressed = order_button(
                ui,
                content,
                world,
                lab(LabOrder::AnswerMoment {
                    moment: m.id,
                    option: i,
                }),
                o.label,
                ["check", "coins", "question"][i.min(2)],
            );
            outcome = pressed.or(outcome.take());
            // Set in under its own button, clear of the next one.
            ui.horizontal(|ui| {
                ui.add_space(26.0);
                ui.vertical(|ui| note(ui, o.lines(world, content, &world.player).join(". ")));
            });
            ui.add_space(5.0);
        }
        note(ui, "Without an answer, the first one is taken.");
    });
    ui.add_space(6.0);
    outcome
}
/// What comes after the running work.
pub(super) fn plan(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    picked: &mut Option<&'static str>,
) -> Option<Outcome> {
    let r = &world.national_industry(&world.player)?.research;
    if r.queue.is_empty() {
        return None;
    }
    let mut outcome = None;
    let left: i64 = r
        .queue
        .iter()
        .filter_map(|k| tech(k))
        .map(|t| world.research_left(&world.player, t))
        .sum();
    let rate = world.research_rate(content, &world.player).0.max(1);
    title(
        ui,
        "list",
        &format!("Research plan: {} to come", r.queue.len()),
        &format!("about {}", span((left / rate).clamp(1, 9999) as u32)),
        BRASS,
    );
    for (i, t) in r.queue.iter().filter_map(|k| tech(k)).take(6).enumerate() {
        let (rect, response) = row(ui, 28.0, t.name, false);
        let p = ui.painter();
        line(
            p,
            rect.left_center() + Vec2::new(8.0, 0.0),
            Align2::LEFT_CENTER,
            &(i + 1).to_string(),
            bold(12.0),
            MUTED,
            20.0,
        );
        glyph(
            p,
            rect.left_center() + Vec2::new(34.0, 0.0),
            t.icon,
            15.0,
            branch_color(t.branch),
        );
        line(
            p,
            rect.left_center() + Vec2::new(50.0, 0.0),
            Align2::LEFT_CENTER,
            t.name,
            body(13.5),
            PARCHMENT,
            rect.width() - 58.0,
        );
        if response.on_hover_text("Show it in the tree.").clicked() {
            *picked = Some(t.key);
        }
    }
    if r.queue.len() > 6 {
        note(ui, format!("and {} more", r.queue.len() - 6));
    }
    outcome = order_button(
        ui,
        content,
        world,
        lab(LabOrder::ClearPlan),
        "Clear the plan",
        "x_circle",
    )
    .or(outcome);
    ui.add_space(4.0);
    outcome
}
pub(super) fn focus(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let r = &world.national_industry(&world.player)?.research;
    let mut outcome = None;
    theme::section(ui, "National focus");
    theme::card(ui, |ui| {
        title(ui, r.focus.icon(), r.focus.label(), "", BRASS_BRIGHT);
        note(ui, r.focus.text());
        for l in r.focus.lines() {
            ui.label(RichText::new(l).font(body(13.0)).color(PARCHMENT));
        }
        if let Some(since) = r.focus_since {
            let free = CampaignDay::new(since.units() + FOCUS_DAYS);
            if free > world.day {
                note(ui, format!("Can change again from {}.", short_date(free)));
            }
        }
    });
    egui::CollapsingHeader::new(RichText::new("Choose another focus").font(bold(13.5)))
        .id_salt("research-focus")
        .show(ui, |ui| {
            for f in ResearchFocus::ALL.into_iter().filter(|f| *f != r.focus) {
                let pressed = order_button(
                    ui,
                    content,
                    world,
                    lab(LabOrder::SetFocus { focus: f }),
                    f.label(),
                    f.icon(),
                );
                outcome = pressed.or(outcome.take());
                note(ui, f.lines().join(". "));
            }
        });
    outcome
}
fn effects(ui: &mut Ui, content: &Content, world: &World, p: &GreatProject) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for e in p.effects {
            let (icon, color) = effect_look(e);
            chip(
                ui,
                icon,
                &world.tech_effect_text(content, &world.player, e),
                color,
            );
        }
        if let Some(t) = p.helps.and_then(tech) {
            chip(
                ui,
                t.icon,
                &format!("{} −{PROJECT_HELP}% work", t.name),
                INFO,
            );
        }
    });
}
/// Powers that would be asked first, best friends first.
fn neighbours(world: &World) -> Vec<CountryId> {
    let Some(s) = state(world) else {
        return vec![];
    };
    let mut out: Vec<CountryId> = s
        .nations
        .keys()
        .filter(|c| **c != world.player)
        .cloned()
        .collect();
    out.sort_by_key(|c| (-s.opinion(c, &world.player), c.clone()));
    out
}
/// What a great project costs its leader each year.
pub(super) fn yearly_bill(
    world: &World,
    content: &Content,
    id: &CountryId,
    p: &GreatProject,
) -> String {
    money_text(world.gdp(content, id) * i64::from(p.yearly) / 10_000)
}
pub(super) fn projects(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    note(
        ui,
        "Great projects need several technologies, a yearly bill and years of patience. Work stops while the Treasury is empty.",
    );
    ui.add_space(4.0);
    let mut list: Vec<(u8, &GreatProject, ProjectStatus)> = PROJECTS
        .iter()
        .map(|p| {
            let s = world.project_status(me, p);
            let rank = match s {
                ProjectStatus::Running(_) => 0,
                ProjectStatus::Ready => 1,
                ProjectStatus::Locked(_) => 2,
                ProjectStatus::Built(_) => 3,
            };
            (rank, p, s)
        })
        .collect();
    list.sort_by_key(|(rank, _, _)| *rank);
    let mut last = 9;
    for (rank, p, status) in &list {
        if *rank != last {
            theme::section(
                ui,
                ["Under way", "Ready to begin", "Out of reach", "Completed"][*rank as usize],
            );
            last = *rank;
        }
        theme::card(ui, |ui| {
            let live = *rank < 2;
            let side = match status {
                ProjectStatus::Built(day) => short_date(*day),
                // The bill stands on the card, before the player presses anything.
                _ => format!(
                    "{} a year for {} years",
                    yearly_bill(world, content, me, p),
                    p.days / 365
                ),
            };
            title(
                ui,
                p.icon,
                p.name,
                &side,
                if live { BRASS_BRIGHT } else { MUTED },
            );
            note(ui, p.text);
            effects(ui, content, world, p);
            match status {
                ProjectStatus::Built(_) => {}
                ProjectStatus::Locked(why) => {
                    note(ui, why.clone());
                }
                ProjectStatus::Ready => {
                    let pressed = prime_order_button(
                        ui,
                        content,
                        world,
                        lab(LabOrder::StartProject {
                            project: p.key.into(),
                        }),
                        "Begin work",
                        p.icon,
                    );
                    outcome = pressed.or(outcome.take());
                }
                ProjectStatus::Running(lead) => {
                    outcome = running(ui, content, world, p, lead).or(outcome.take());
                }
            }
            let first = state(world).and_then(|s| s.industry.labs.first_built.get(p.key));
            if let Some(first) = first.filter(|c| *c != me) {
                note(
                    ui,
                    format!("First built by {}.", name_of(content, &first.0)),
                );
            }
        });
        ui.add_space(5.0);
    }
    outcome
}
fn running(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &GreatProject,
    lead: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let (_, run) = world.project_run(me, p.key)?;
    let pace = world.project_pace(lead);
    let label = if pace == 0 {
        "Work has stopped: the Treasury is empty".to_string()
    } else {
        format!(
            "{} left",
            span(((run.need - run.done) / pace).clamp(1, 9999) as u32)
        )
    };
    theme::meter(
        ui,
        run.done as f32 / run.need.max(1) as f32,
        if pace == 0 { BAD } else { INFO },
        &label,
    );
    let mut outcome = None;
    if lead != me {
        note(ui, format!("Led by {}.", name_of(content, &lead.0)));
        return None;
    }
    if let Some(c) = &run.partner {
        note(
            ui,
            format!(
                "Shared with {}. Each pays {PARTNER_SHARE}%.",
                name_of(content, &c.0)
            ),
        );
    } else if p.shared {
        note(ui, "Ask a friend to share the bill and the result:");
        let friends: Vec<CountryId> = neighbours(world)
            .into_iter()
            .filter(|c| {
                world
                    .strategy_terms(
                        content,
                        me,
                        &lab(LabOrder::InvitePartner {
                            project: p.key.into(),
                            target: c.clone(),
                        }),
                    )
                    .is_ok()
            })
            .take(4)
            .collect();
        let columns = action_columns(ui);
        grid(ui, &friends, columns, |ui, c| {
            let pressed = order_button(
                ui,
                content,
                world,
                lab(LabOrder::InvitePartner {
                    project: p.key.into(),
                    target: c.clone(),
                }),
                &name_of(content, &c.0),
                "handshake",
            );
            outcome = pressed.or(outcome.take());
        });
    }
    confirm_order_button(
        ui,
        content,
        world,
        lab(LabOrder::AbandonProject {
            project: p.key.into(),
        }),
        "Abandon it",
        "x_circle",
        "The work and the money are lost.",
    )
    .or(outcome)
}

/// Letters, joint programmes, licences and closed doors, one foreign power at a time.
pub(super) fn partners(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    chosen: &mut Option<CountryId>,
) -> Option<Outcome> {
    let s = state(world)?;
    let me = &world.player;
    let labs = &s.industry.labs;
    let mut outcome = None;
    for o in &labs.offers {
        theme::card(ui, |ui| {
            let them = name_of(content, &o.from.0);
            let name = |k: &str| tech(k).map_or("", |t| t.name);
            let text = match &o.kind {
                LabOfferKind::Joint { tech } => {
                    format!("{them} offers to study {} with you.", name(tech))
                }
                LabOfferKind::Sell { tech } => {
                    format!("{them} offers you a licence for {}.", name(tech))
                }
                LabOfferKind::Buy { tech } => {
                    format!("{them} would like to buy a licence for {}.", name(tech))
                }
                LabOfferKind::Project { project: k } => format!(
                    "{them} asks you to share the {}.",
                    project(k).map_or("", |p| p.name)
                ),
            };
            title(
                ui,
                "envelope",
                &them,
                &format!("{} left", span(days_left(world, o.expires))),
                BRASS_BRIGHT,
            );
            note(ui, text);
            grid(ui, &[true, false], 2, |ui, accept| {
                let pressed = order_button(
                    ui,
                    content,
                    world,
                    lab(LabOrder::AnswerOffer {
                        offer: o.id,
                        accept: *accept,
                    }),
                    if *accept { "Accept" } else { "Decline" },
                    if *accept { "check" } else { "x_circle" },
                );
                outcome = pressed.or(outcome.take());
            });
        });
        ui.add_space(5.0);
    }
    let mine: Vec<&JointProgramme> = labs
        .joint
        .iter()
        .filter(|j| j.partner(me).is_some())
        .collect();
    if !mine.is_empty() {
        theme::section(ui, "Joint programmes");
        for j in mine {
            let (Some(t), Some(other)) = (tech(&j.tech), j.partner(me)) else {
                continue;
            };
            theme::card(ui, |ui| {
                title(
                    ui,
                    t.icon,
                    t.name,
                    &format!("with {}", name_of(content, &other.0)),
                    branch_color(t.branch),
                );
                note(
                    ui,
                    format!(
                        "−{JOINT_DISCOUNT}% of the work for both. The first to finish hands over 30% of it."
                    ),
                );
                let pressed = confirm_order_button(
                    ui,
                    content,
                    world,
                    lab(LabOrder::EndJoint {
                        target: other.clone(),
                        tech: j.tech.clone(),
                    }),
                    "End it",
                    "x_circle",
                    "They will remember it.",
                );
                outcome = pressed.or(outcome.take());
            });
        }
    }
    theme::section(ui, "Foreign laboratories");
    for c in neighbours(world) {
        let (Some(theirs), Some(ours)) = (world.national_industry(&c), world.national_industry(me))
        else {
            continue;
        };
        let open = chosen.as_ref() == Some(&c);
        let (rect, response) = row(ui, 40.0, &name_of(content, &c.0), open);
        let p = ui.painter();
        let opinion = s.opinion(&c, me);
        let flag = Rect::from_center_size(
            rect.left_center() + Vec2::new(24.0, 0.0),
            Vec2::new(32.0, 22.0),
        );
        theme::paint_flag(ui.ctx(), p, flag, &c.0);
        let ahead = theirs
            .research
            .known
            .difference(&ours.research.known)
            .count();
        let closed = labs.controls(me, &c) || labs.controls(&c, me);
        let side = line(
            p,
            rect.right_center() - Vec2::new(10.0, 0.0),
            Align2::RIGHT_CENTER,
            &if closed {
                "Doors closed".to_string()
            } else {
                match ahead {
                    0 => "Nothing new to learn".to_string(),
                    1 => "1 discovery ahead".to_string(),
                    n => format!("{n} discoveries ahead"),
                }
            },
            body(12.5),
            if closed { BAD } else { MUTED },
            rect.width() * 0.45,
        );
        let width = side.left() - rect.left() - 54.0;
        line(
            p,
            rect.left_top() + Vec2::new(48.0, 13.0),
            Align2::LEFT_CENTER,
            &name_of(content, &c.0),
            bold(14.0),
            PARCHMENT,
            width,
        );
        line(
            p,
            rect.left_top() + Vec2::new(48.0, 29.0),
            Align2::LEFT_CENTER,
            opinion_word(opinion),
            body(12.0),
            opinion_color(opinion),
            width,
        );
        if response.clicked() {
            *chosen = (!open).then_some(c.clone());
        }
        if open {
            outcome = dealings(ui, content, world, &c).or(outcome.take());
        }
    }
    outcome
}
fn dealings(ui: &mut Ui, content: &Content, world: &World, c: &CountryId) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let legal = |o: LabOrder| world.strategy_terms(content, me, &lab(o)).is_ok();
    ui.indent(("lab", &c.0), |ui| {
        let mut list = |ui: &mut Ui,
                        heading: &str,
                        icon: &str,
                        nothing: &str,
                        make: &dyn Fn(&'static Tech) -> LabOrder| {
            ui.label(RichText::new(heading).font(bold(13.5)).color(BRASS));
            let mut open: Vec<&'static Tech> = TECHS.iter().filter(|t| legal(make(t))).collect();
            open.sort_by_key(|t| std::cmp::Reverse((t.cost(), t.key)));
            open.truncate(4);
            if open.is_empty() {
                note(ui, nothing);
            }
            for t in open {
                let pressed = order_button(ui, content, world, lab(make(t)), t.name, icon);
                outcome = pressed.or(outcome.take());
            }
        };
        let target = c.clone();
        list(
            ui,
            "Study together",
            "handshake",
            "Nothing both of you could study now.",
            &|t| LabOrder::ProposeJoint {
                target: target.clone(),
                tech: t.key.into(),
            },
        );
        list(
            ui,
            "Buy a licence",
            "hand_coins",
            "Nothing they could sell you now.",
            &|t| LabOrder::BuyLicence {
                target: target.clone(),
                tech: t.key.into(),
            },
        );
        list(
            ui,
            "Sell a licence",
            "coins",
            "Nothing they could use now.",
            &|t| LabOrder::SellLicence {
                target: target.clone(),
                tech: t.key.into(),
            },
        );
        let on = state(world).is_some_and(|s| s.industry.labs.controls(me, c));
        let set = lab(LabOrder::SetControl {
            target: c.clone(),
            on: !on,
        });
        let pressed = if on {
            order_button(
                ui,
                content,
                world,
                set,
                "Open the laboratories again",
                "door_open",
            )
        } else {
            confirm_order_button(
                ui,
                content,
                world,
                set,
                "Keep technology from them",
                "lock",
                "They will take it badly.",
            )
        };
        outcome = pressed.or(outcome.take());
    });
    outcome
}

/// Every power against the others, branch by branch.
pub(super) fn world_table(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let s = state(world)?;
    let mut rows: Vec<(usize, &CountryId, &NationIndustry)> = s
        .industry
        .nations
        .iter()
        .map(|(c, n)| (n.research.known.len(), c, n))
        .collect();
    rows.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    note(
        ui,
        "Technologies mastered. Each bar is one branch; a tall bar is a branch well explored.",
    );
    ui.add_space(4.0);
    let mut outcome = None;
    for (i, (known, c, n)) in rows.iter().enumerate() {
        let (rect, response) = row(ui, 44.0, &name_of(content, &c.0), **c == world.player);
        let p = ui.painter();
        line(
            p,
            rect.left_center() + Vec2::new(8.0, 0.0),
            Align2::LEFT_CENTER,
            &(i + 1).to_string(),
            bold(13.0),
            MUTED,
            22.0,
        );
        let bars = 11.0 * TechBranch::ALL.len() as f32;
        let left = rect.right() - bars - 46.0;
        line(
            p,
            Pos2::new(rect.left() + 32.0, rect.top() + 15.0),
            Align2::LEFT_CENTER,
            &name_of(content, &c.0),
            bold(14.0),
            PARCHMENT,
            left - rect.left() - 38.0,
        );
        line(
            p,
            Pos2::new(rect.left() + 32.0, rect.top() + 32.0),
            Align2::LEFT_CENTER,
            &format!(
                "{} a day, {}",
                points(world.research_rate(content, c).0),
                n.research.focus.label().to_lowercase()
            ),
            body(12.0),
            MUTED,
            left - rect.left() - 38.0,
        );
        for (b, branch) in TechBranch::ALL.iter().copied().enumerate() {
            let all = TECHS.iter().filter(|t| t.branch == branch);
            let total = all.clone().count().max(1);
            let have = all.filter(|t| n.research.known.contains(t.key)).count();
            let slot = Rect::from_min_size(
                Pos2::new(left + b as f32 * 11.0, rect.top() + 8.0),
                Vec2::new(8.0, 28.0),
            );
            p.rect_filled(slot, 1.0, LINE.gamma_multiply(0.5));
            let mut fill = slot;
            fill.set_top(slot.bottom() - slot.height() * have as f32 / total as f32);
            p.rect_filled(fill, 1.0, branch_color(branch));
        }
        line(
            p,
            rect.right_center() - Vec2::new(8.0, 0.0),
            Align2::RIGHT_CENTER,
            &known.to_string(),
            bold(16.0),
            PARCHMENT,
            34.0,
        );
        let response = response.on_hover_ui(|ui| {
            let lines: Vec<_> = TechBranch::ALL
                .iter()
                .copied()
                .map(|b| {
                    let all = TECHS.iter().filter(|t| t.branch == b);
                    let total = all.clone().count();
                    let have = all.filter(|t| n.research.known.contains(t.key)).count();
                    (
                        b.label().to_string(),
                        format!("{have} of {total}"),
                        branch_color(b),
                    )
                })
                .collect();
            breakdown(
                ui,
                &name_of(content, &c.0),
                (known.to_string(), PARCHMENT),
                &lines,
            );
        });
        if response.clicked() && **c != world.player {
            outcome = Some(Outcome::OpenDiplomacy((*c).clone()));
        }
    }
    outcome
}
