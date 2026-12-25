//! Votes inside an organisation: who stands where, why, and what can be put forward.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Kind {
    #[default]
    Applicants,
    Suspend,
    Sanctions,
    Money,
    Quota,
    Chair,
    Rules,
    End,
}
/// What the player is about to put to the vote.
#[derive(Default)]
pub(super) struct Table {
    kind: Kind,
    code: Option<String>,
    target: Option<CountryId>,
    matter: Option<OrgMatter>,
    rule: Option<OrgRule>,
}
fn ballot_color(b: Ballot) -> Color32 {
    match b {
        Ballot::Yes => FOR,
        Ballot::No => AGAINST,
        Ballot::Abstain => FAINT,
    }
}
fn seat_tip(ui: &mut Ui, content: &Content, s: &OrgSeat, total: i32) {
    reasons_ui(
        ui,
        &name_of(content, &s.code),
        &s.reasons,
        &format!(
            "{}, {}% of the weight",
            s.ballot.label(),
            (s.weight * 100 / total.max(1)).max(1)
        ),
        ballot_color(s.ballot),
    );
}
/// The count so far: a bar, the rule, and every member's flag under its side.
pub(super) fn count(ui: &mut Ui, content: &Content, t: &OrgTally) -> Option<String> {
    let weighty = matches!(t.rule, OrgRule::Weighted | OrgRule::Qualified);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    let p = ui.painter();
    let bar = Rect::from_min_max(
        rect.left_top() + Vec2::new(0.0, 5.0),
        rect.right_bottom() - Vec2::new(0.0, 5.0),
    );
    let parts = if weighty {
        [
            (t.yes_weight as f32, FOR),
            ((100 - t.yes_weight - t.no_weight) as f32, FAINT),
            (t.no_weight as f32, AGAINST),
        ]
    } else {
        [
            (t.yes as f32, FOR),
            (t.abstain as f32, FAINT),
            (t.no as f32, AGAINST),
        ]
    };
    let sum: f32 = parts.iter().map(|x| x.0).sum();
    segments(p, bar, &parts, sum.max(1.0));
    response.on_hover_ui(|ui| {
        ui.set_max_width(260.0);
        ui.label(
            RichText::new(t.rule.label())
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, t.rule.text());
        note(
            ui,
            format!("For: {} members, {}% of the weight", t.yes, t.yes_weight),
        );
        note(
            ui,
            format!("Against: {} members, {}% of the weight", t.no, t.no_weight),
        );
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        for (n, word, color) in [
            (t.yes, "for", FOR),
            (t.abstain, "undecided", MUTED),
            (t.no, "against", AGAINST),
        ] {
            ui.label(
                RichText::new(format!("{n} {word}"))
                    .font(bold(13.5))
                    .color(color),
            );
        }
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let (word, color) = if t.passes {
                ("Would pass", GOOD)
            } else {
                ("Would fail", WARN)
            };
            ui.label(RichText::new(word).font(bold(14.0)).color(color));
        });
    });
    let total: i32 = t.seats.iter().map(|s| s.weight).sum();
    let mut chosen = None;
    // A hundred flags would bury the page; the heaviest and the doubtful tell the story.
    let mut seats: Vec<&OrgSeat> = t.seats.iter().collect();
    let many = seats.len() > 32;
    if many {
        seats.sort_by_key(|s| {
            (
                s.ballot != Ballot::No,
                std::cmp::Reverse(s.weight),
                s.code.clone(),
            )
        });
        seats.truncate(32);
    }
    let side = |b: Ballot| match b {
        Ballot::Yes => 0,
        Ballot::Abstain => 1,
        Ballot::No => 2,
    };
    seats.sort_by_key(|s| (side(s.ballot), std::cmp::Reverse(s.weight), s.code.clone()));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for s in seats {
            let (rect, response) = ui.allocate_exact_size(Vec2::new(27.0, 24.0), Sense::click());
            let flag = Rect::from_min_size(rect.min, Vec2::new(27.0, 18.0));
            paint_flag(ui.ctx(), ui.painter(), flag, &s.code);
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(rect.left(), rect.bottom() - 4.0),
                    rect.right_bottom(),
                ),
                0.0,
                ballot_color(s.ballot),
            );
            if response
                .on_hover_ui(|ui| seat_tip(ui, content, s, total))
                .clicked()
            {
                chosen = Some(s.code.clone());
            }
        }
    });
    if many {
        note(
            ui,
            format!("And {} more, none of them against.", t.seats.len() - 32),
        );
    }
    chosen
}
fn heading(ui: &mut Ui, content: &Content, world: &World, o: &Organisation, m: &OrgMotion) {
    let title = sim_core::with_articles(&m.kind.title(content));
    ui.horizontal(|ui| {
        match m.kind.subject() {
            Some(code) => {
                theme::flag(ui, code, 24.0);
            }
            None => {
                ui.label(icon_text(m.kind.icon(), 22.0, org_color(o.emblem)));
            }
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(
                egui::Label::new(RichText::new(&title).font(bold(15.5)).color(PARCHMENT)).wrap(),
            );
            let from = m.sponsor.as_ref().map_or_else(String::new, |s| {
                sim_core::with_articles(&format!("Put forward by {}. ", name_of(content, s)))
            });
            note(
                ui,
                format!("{from}Vote in {}.", span(days_left(world, m.vote_on))),
            );
        });
    });
}
/// One vote in full, for its card on the page and for the letter that announces it.
pub(in crate::grand) fn vote_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    o: &Organisation,
    m: &OrgMotion,
) -> Option<Outcome> {
    let me = &world.player.0;
    let mut outcome = None;
    let t = world.org_tally(content, o, m);
    let rule = lower(t.rule.label());
    for text in world.org_motion_lines(content, o, &m.kind) {
        note(ui, format!("· {text}"));
    }
    note(ui, format!("· Decided by {rule}"));
    if let Some(code) = count(ui, content, &t) {
        outcome = Some(country_link(&code, world));
    }
    let votes = t.seats.iter().any(|s| &s.code == me);
    if m.sponsor.as_ref() == Some(me) {
        note(ui, "Your own proposal. Win over the undecided.");
    } else if votes {
        caption(ui, "Your delegation");
        let choice = order_choice(
            ui,
            content,
            world,
            [
                (Ballot::Yes, "For", "check"),
                (Ballot::Abstain, "Abstain", "minus"),
                (Ballot::No, "Against", "close"),
            ]
            .into_iter()
            .map(|(ballot, label, icon)| {
                (
                    order(OrgOrder::Vote {
                        org: o.id,
                        motion: m.id,
                        ballot,
                    }),
                    label,
                    icon,
                    m.ballot == Some(ballot),
                )
            })
            .collect(),
        );
        outcome = choice.or(outcome);
    } else if m.kind.subject() == Some(me) {
        note(
            ui,
            "This vote is about you. Speak to the governments below.",
        );
    }
    outcome
}
/// Members whose vote can still be moved, with an argument for each side.
fn swing(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    o: &Organisation,
    m: &OrgMotion,
) -> Option<Outcome> {
    let mut outcome = None;
    let t = world.org_tally(content, o, m);
    let total: i32 = t.seats.iter().map(|s| s.weight).sum();
    let mut seats: Vec<&OrgSeat> = t
        .seats
        .iter()
        .filter(|s| s.code != world.player.0)
        .collect();
    let veto = t.rule == OrgRule::Unanimity;
    seats.sort_by_key(|s| {
        (
            !(veto && s.ballot == Ballot::No),
            s.reasons.score().abs() - s.weight,
            s.code.clone(),
        )
    });
    caption(ui, "Closest to changing sides");
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for s in seats.into_iter().take(5) {
            let width = ui.available_width();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(width - 80.0, 28.0), Sense::hover());
                let p = ui.painter();
                let color = ballot_color(s.ballot);
                p.rect_filled(rect, 1.0, ROW);
                p.rect_filled(
                    Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
                    0.0,
                    color,
                );
                let y = rect.center().y;
                paint_flag(
                    ui.ctx(),
                    p,
                    Rect::from_center_size(Pos2::new(rect.left() + 20.0, y), Vec2::new(22.0, 16.0)),
                    &s.code,
                );
                let tag = line(
                    p,
                    Pos2::new(rect.right() - 6.0, y),
                    Align2::RIGHT_CENTER,
                    &format!(
                        "{} {}",
                        s.ballot.label(),
                        theme::signed(i64::from(s.reasons.score()))
                    ),
                    bold(13.0),
                    color,
                    110.0,
                );
                line(
                    p,
                    Pos2::new(rect.left() + 38.0, y),
                    Align2::LEFT_CENTER,
                    &name_of(content, &s.code),
                    body(13.5),
                    PARCHMENT,
                    tag.left() - rect.left() - 44.0,
                );
                response.on_hover_ui(|ui| seat_tip(ui, content, s, total));
                for (support, icon, color) in
                    [(true, "caret_up", FOR), (false, "caret_down", AGAINST)]
                {
                    let action = order(OrgOrder::Lobby {
                        org: o.id,
                        motion: m.id,
                        voter: s.code.clone(),
                        support,
                    });
                    let quote = world.strategy_quote(content, &world.player, &action);
                    let label = format!(
                        "Lobby {} {}",
                        name_of(content, &s.code),
                        if support { "for" } else { "against" }
                    );
                    if crate::grand::council::assembly::small_button(
                        ui, icon, color, &label, &quote,
                    )
                    .clicked()
                    {
                        outcome = Some(Outcome::Order(action));
                    }
                }
            });
        }
    });
    outcome
}
fn lower(text: &str) -> String {
    let mut c = text.chars();
    c.next()
        .map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}
impl Orgs {
    pub(super) fn votes(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        o: &Organisation,
    ) -> Option<Outcome> {
        let mut outcome = None;
        if o.motions.is_empty() {
            empty(ui, "gavel", "Nothing is being voted on.");
        }
        for m in &o.motions {
            theme::card(ui, |ui| {
                heading(ui, content, world, o, m);
                outcome = vote_terms(ui, content, world, o, m).or(outcome.take());
                outcome = swing(ui, content, world, o, m).or(outcome.take());
            });
        }
        if o.member(&world.player.0).is_some_and(OrgMember::full) {
            theme::section(ui, "Put to the vote");
            outcome = self.propose(ui, content, world, o).or(outcome);
        }
        outcome
    }
    fn propose(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        o: &Organisation,
    ) -> Option<Outcome> {
        let t = &mut self.table;
        let mut kinds = vec![(Kind::Applicants, "Applicants")];
        if o.has(OrgArticle::Consultation) {
            kinds.push((Kind::Sanctions, "Sanctions"));
        }
        kinds.push((Kind::Money, "Budget"));
        if o.has(OrgArticle::ProductionQuotas) {
            kinds.push((Kind::Quota, "Oil"));
        }
        kinds.extend([
            (Kind::Chair, "Chair"),
            (Kind::Rules, "Voting rules"),
            (Kind::Suspend, "Suspend"),
            (Kind::End, "Dissolve"),
        ]);
        if !kinds.iter().any(|k| k.0 == t.kind) {
            t.kind = Kind::Applicants;
        }
        tabs(ui, &mut t.kind, &kinds);
        let pick =
            |ui: &mut Ui, options: Vec<String>, chosen: &mut Option<String>| -> Option<String> {
                country_box(ui, content, &options, chosen, "motion-country")
            };
        let kind = match t.kind {
            Kind::Applicants => {
                let list: Vec<String> = o.candidates.iter().map(|c| c.code.clone()).collect();
                if list.is_empty() {
                    note(ui, "No applications at the moment.");
                    return None;
                }
                let code = pick(ui, list, &mut t.code)?;
                if o.light() || o.candidate(&code)?.stage != OrgStage::Applied {
                    OrgMotionKind::Admit { code }
                } else {
                    OrgMotionKind::OpenTalks { code }
                }
            }
            Kind::Suspend => {
                let list: Vec<String> = o
                    .members
                    .iter()
                    .map(|m| m.code.clone())
                    .filter(|c| *c != world.player.0)
                    .collect();
                let code = pick(ui, list, &mut t.code)?;
                match o.member(&code)?.standing {
                    OrgStanding::Suspended { .. } => {
                        let expel = order(OrgOrder::Propose {
                            org: o.id,
                            motion: OrgMotionKind::Expel { code: code.clone() },
                        });
                        let pressed =
                            order_button(ui, content, world, expel, "Expel for good", "x_circle");
                        if pressed.is_some() {
                            return pressed;
                        }
                        OrgMotionKind::Restore { code }
                    }
                    _ => OrgMotionKind::Suspend { code },
                }
            }
            Kind::Sanctions => {
                let mut list: Vec<CountryId> = (world.countries.keys())
                    .filter(|c| !o.has_member(&c.0))
                    .cloned()
                    .collect();
                list.sort_by_key(|c| (std::cmp::Reverse(world.infamy(c)), c.clone()));
                flag_picker(ui, content, &list, &mut t.target, |c| {
                    vec![format!("Infamy {}", world.infamy(c))]
                });
                OrgMotionKind::Sanction {
                    target: t.target.clone()?,
                }
            }
            Kind::Money => {
                note(
                    ui,
                    format!(
                        "Contributions today: {}.",
                        org_dues_text(o.dues).to_lowercase()
                    ),
                );
                return levels(
                    ui,
                    content,
                    world,
                    o,
                    |level| OrgMotionKind::Dues { level },
                    org_dues_text,
                    o.dues,
                );
            }
            Kind::Quota => {
                note(ui, format!("Today: {}.", org_quota_text(o.quota)));
                return levels(
                    ui,
                    content,
                    world,
                    o,
                    |cut| OrgMotionKind::Quota { cut },
                    org_quota_text,
                    o.quota,
                );
            }
            Kind::Chair => {
                let list: Vec<String> = o
                    .members
                    .iter()
                    .filter(|m| m.full())
                    .map(|m| m.code.clone())
                    .collect();
                OrgMotionKind::Chair {
                    code: pick(ui, list, &mut t.code)?,
                }
            }
            Kind::Rules => {
                let matter = t.matter.get_or_insert(OrgMatter::Admission);
                let matters: Vec<_> = OrgMatter::ALL.iter().map(|m| (*m, m.label())).collect();
                tabs(ui, matter, &matters);
                let now = o.rule(*matter);
                note(ui, format!("Today: {}. {}", lower(now.label()), now.text()));
                let rules: Vec<_> = OrgRule::ALL
                    .iter()
                    .filter(|r| **r != now)
                    .map(|r| (*r, r.label()))
                    .collect();
                let rule = t.rule.get_or_insert(rules[0].0);
                if *rule == now {
                    *rule = rules[0].0;
                }
                tabs(ui, rule, &rules);
                OrgMotionKind::SetRule {
                    matter: *matter,
                    rule: *rule,
                }
            }
            Kind::End => OrgMotionKind::Dissolve,
        };
        proposal(ui, content, world, o, kind)
    }
}
fn levels(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    o: &Organisation,
    kind: impl Fn(i32) -> OrgMotionKind,
    text: fn(i32) -> &'static str,
    now: i32,
) -> Option<Outcome> {
    let mut outcome = None;
    let list: Vec<i32> = (0..=3).filter(|l| *l != now).collect();
    grid(ui, &list, action_columns(ui), |ui, level| {
        let action = order(OrgOrder::Propose {
            org: o.id,
            motion: kind(*level),
        });
        let mut label = text(*level).to_string();
        label[..1].make_ascii_uppercase();
        outcome = order_button(
            ui,
            content,
            world,
            action,
            &label,
            if *level > now {
                "arrow_up"
            } else {
                "arrow_down"
            },
        )
        .or(outcome.take());
    });
    outcome
}
/// A motion on the drawing board: how the members stand, and the button that tables it.
pub(super) fn proposal(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    o: &Organisation,
    kind: OrgMotionKind,
) -> Option<Outcome> {
    let action = order(OrgOrder::Propose {
        org: o.id,
        motion: kind.clone(),
    });
    let mut outcome = None;
    if let Err(why) = world.strategy_quote(content, &world.player, &action) {
        note(ui, why);
    } else {
        let t = world.org_trial_tally(content, o, kind.clone(), Some(world.player.0.clone()));
        if let Some(code) = count(ui, content, &t) {
            outcome = Some(country_link(&code, world));
        }
        for text in world.org_motion_lines(content, o, &kind) {
            note(ui, format!("· {text}"));
        }
    }
    let label = sim_core::with_articles(&kind.title(content));
    prime_order_button(ui, content, world, action, &label, kind.icon()).or(outcome)
}
/// Any number of countries in a drop-down list, sorted by name.
pub(super) fn country_box(
    ui: &mut Ui,
    content: &Content,
    options: &[String],
    chosen: &mut Option<String>,
    salt: &str,
) -> Option<String> {
    let mut named: Vec<(String, &String)> =
        options.iter().map(|c| (name_of(content, c), c)).collect();
    named.sort();
    if !chosen.as_ref().is_some_and(|c| options.contains(c)) {
        *chosen = Some(named.first()?.1.clone());
    }
    let now = chosen.clone()?;
    ui.horizontal(|ui| {
        theme::flag(ui, &now, 22.0);
        egui::ComboBox::from_id_salt(salt)
            .width((ui.available_width() - 14.0).min(260.0))
            .selected_text(name_of(content, &now))
            .show_ui(ui, |ui| {
                for (label, code) in &named {
                    ui.selectable_value(chosen, Some((*code).clone()), label);
                }
            });
    });
    chosen.clone()
}
