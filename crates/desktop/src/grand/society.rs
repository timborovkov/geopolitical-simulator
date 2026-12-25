//! Society: how people live, what they want, and the agitators who speak for them.
//! A child of the politics panel, which lends its portraits, gauges and reason lists.
use super::*;

#[derive(Default)]
pub(super) struct People {
    pub(super) group: Option<SocialGroup>,
    pub(super) agitator: Option<u64>,
}
fn order(order: SocietyOrder) -> StrategyAction {
    act(PoliticsOrder::Society(order))
}
fn social_icon(kind: SocialGroup) -> &'static str {
    match kind {
        SocialGroup::Workers => "hard_hat",
        SocialGroup::Farmers => "tractor",
        SocialGroup::Clerks => "buildings",
        SocialGroup::Professionals => "graduation",
        SocialGroup::Owners => "briefcase",
        SocialGroup::StateEmployees => "bank",
        SocialGroup::Students => "student",
        SocialGroup::Pensioners => "hourglass",
        SocialGroup::Veterans => "medal",
        SocialGroup::Precarious => "door_open",
        SocialGroup::Believers => "hand_heart",
        SocialGroup::Minorities => "chats",
    }
}
fn calling_icon(calling: AgitatorCalling) -> &'static str {
    match calling {
        AgitatorCalling::Journalist => "newspaper",
        AgitatorCalling::UnionOrganiser => "hard_hat",
        AgitatorCalling::Preacher => "hand_heart",
        AgitatorCalling::RetiredGeneral => "medal",
        AgitatorCalling::Poet => "pen_nib",
        AgitatorCalling::StudentLeader => "student",
        AgitatorCalling::Broadcaster => "broadcast",
        AgitatorCalling::Billionaire => "coins",
        AgitatorCalling::Lawyer => "scales",
        AgitatorCalling::FarmLeader => "tractor",
        AgitatorCalling::Doctor => "first_aid",
        AgitatorCalling::Mayor => "buildings",
    }
}
fn quality_icon(quality: AgitatorTrait) -> &'static str {
    match quality {
        AgitatorTrait::Incendiary => "fire",
        AgitatorTrait::Conciliator => "handshake",
        AgitatorTrait::Ambitious => "trend_up",
        AgitatorTrait::Incorruptible => "seal",
        AgitatorTrait::Showman => "star",
        AgitatorTrait::Strategist => "strategy",
    }
}
fn cause_icon(cause: Cause) -> &'static str {
    match cause {
        Cause::Wages => "coins",
        Cause::Prices => "storefront",
        Cause::Land => "tractor",
        Cause::Care => "first_aid",
        Cause::Schooling => "graduation",
        Cause::Freedoms => "newspaper",
        Cause::CleanHands => "scales",
        Cause::Faith => "hand_heart",
        Cause::Nation => "flag_banner",
        Cause::Order => "shield",
        Cause::Peace => "dove",
        Cause::Nature => "leaf",
        Cause::Belonging => "chats",
        Cause::Enterprise => "briefcase",
    }
}
fn approach_icon(approach: Approach) -> &'static str {
    match approach {
        Approach::Meet => "chats",
        Approach::CoOpt => "briefcase",
        Approach::Debate => "television",
        Approach::Protect => "shield",
        Approach::Discredit => "file_text",
        Approach::Arrest => "lock",
        Approach::Release => "key",
        Approach::Exile => "airplane",
        Approach::Recall => "house",
        Approach::Shelter => "house",
        Approach::HandOver => "arrows_left_right",
        Approach::Fund => "hand_coins",
    }
}
pub(super) fn step_icon(step: MovementStep) -> &'static str {
    match step {
        MovementStep::Petition => "signature",
        MovementStep::Organising => "users_three",
        MovementStep::Marches => "megaphone",
        MovementStep::GeneralStrike => "hand_fist",
        MovementStep::Underground => "eye_slash",
    }
}
fn place_name(content: &Content, id: &CountryId) -> String {
    name_of(content, &id.0)
}
fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(bold(13.0)).color(MUTED));
}
/// Net temper on the same red to green scale as every other mood.
fn temper_color(s: &Stratum) -> Color32 {
    mood_color(50 + 2 * (s.loyal - s.radical))
}
fn law_chips(ui: &mut Ui, title: &str, laws: &[Statute], none: &str) {
    heading(ui, title);
    if laws.is_empty() {
        note(ui, none);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(5.0);
        for s in laws {
            chip(ui, category_icon(s.category()), s.label(), INFO)
                .on_hover_text(s.definition().text);
        }
    });
}

impl People {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let mut outcome = None;
        theme::section(ui, "How people live");
        self.skyline(ui, content, world, p);
        for s in &p.society.strata {
            if s.kind == SocialGroup::Believers {
                heading(ui, "Found in every walk of life");
            }
            self.stratum(ui, content, world, p, s);
        }
        theme::section(ui, "Causes of the day");
        if p.society.currents.is_empty() {
            empty(ui, "wind", "No cause has caught the public mood just now.");
        }
        for c in &p.society.currents {
            cause_row(ui, world, c);
        }
        theme::section(ui, "Agitators");
        let mine = &world.player;
        if p.society.agitators.is_empty() {
            empty(
                ui,
                "megaphone",
                "No public figure speaks for this group at the moment.",
            );
        }
        for a in &p.society.agitators {
            outcome = self.agitator(ui, content, world, mine, a).or(outcome);
        }
        let foreign = world.agitators_abroad(mine);
        if !foreign.is_empty() {
            theme::section(ui, "Other countries' agitators");
            for (home, a) in foreign {
                outcome = self.agitator(ui, content, world, &home, a).or(outcome);
            }
        }
        outcome
    }

    /// One block per group: as wide as its share, as tall as its standard of living.
    fn skyline(&mut self, ui: &mut Ui, content: &Content, world: &World, p: &Polity) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 148.0), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Social groups")
        });
        let strata = &p.society.strata[..STRATA];
        let floor = rect.bottom() - 8.0;
        let tall = rect.height() - 20.0;
        let inner = rect.shrink2(Vec2::new(8.0, 0.0));
        let y = |v: i32| floor - tall * v as f32 / 100.0;
        let mut x = inner.left();
        let mut hovered = None;
        let blocks: Vec<(&Stratum, Rect)> = strata
            .iter()
            .map(|s| {
                let width = inner.width() * s.share as f32 / WHOLE as f32;
                let block =
                    Rect::from_min_max(Pos2::new(x, y(s.living)), Pos2::new(x + width, floor));
                x += width;
                (s, block)
            })
            .collect();
        if let Some(at) = response.hover_pos() {
            hovered = blocks
                .iter()
                .find(|(_, b)| b.x_range().contains(at.x))
                .map(|(s, _)| s.kind);
        }
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            painter.rect_filled(rect, 1.0, ROW);
            for v in [25, 50, 75] {
                painter.hline(inner.x_range(), y(v), Stroke::new(1.0_f32, LINE));
            }
            for (s, block) in &blocks {
                let lit = hovered == Some(s.kind) || self.group == Some(s.kind);
                let color = temper_color(s);
                let gap = 1.0_f32.min(block.width() * 0.2);
                let body = block.shrink2(Vec2::new(gap, 0.0));
                let top = egui::CornerRadius {
                    nw: 4,
                    ne: 4,
                    sw: 0,
                    se: 0,
                };
                painter.rect_filled(
                    body,
                    top,
                    if lit {
                        color
                    } else {
                        color.lerp_to_gamma(INK, 0.22)
                    },
                );
                // The dashed hope above the roof.
                painter.hline(
                    body.x_range(),
                    y(s.expects),
                    Stroke::new(2.0_f32, PARCHMENT),
                );
                if body.width() > 15.0 {
                    glyph(
                        painter,
                        Pos2::new(body.center().x, floor - 13.0),
                        social_icon(s.kind),
                        (body.width() - 4.0).min(17.0),
                        INK,
                    );
                }
            }
        }
        if let Some(kind) = hovered {
            if response.clicked() {
                self.group = (self.group != Some(kind)).then_some(kind);
            }
            response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_ui_at_pointer(|ui| stratum_tip(ui, content, world, p, kind));
        }
        note(
            ui,
            "Width is their number, height how well they live. The pale line is what they expect.",
        );
    }

    fn stratum(&mut self, ui: &mut Ui, content: &Content, world: &World, p: &Polity, s: &Stratum) {
        let chosen = self.group == Some(s.kind);
        let (rect, response) = row(ui, 44.0, s.kind.label(), chosen);
        let painter = ui.painter();
        let color = temper_color(s);
        glyph(
            painter,
            rect.left_center() + Vec2::new(20.0, 0.0),
            social_icon(s.kind),
            18.0,
            color,
        );
        let gauge = if rect.width() > 430.0 { 180.0 } else { 136.0 };
        let left = rect.left() + 40.0;
        let right = rect.right() - 10.0;
        let room = rect.width() - 40.0 - gauge - 20.0;
        line(
            painter,
            Pos2::new(left, rect.top() + 14.0),
            Align2::LEFT_CENTER,
            s.kind.label(),
            bold(14.0),
            PARCHMENT,
            room,
        );
        line(
            painter,
            Pos2::new(left, rect.top() + 31.0),
            Align2::LEFT_CENTER,
            &format!(
                "{}% of people · living standard {}",
                (s.share + 5) / 10,
                s.living
            ),
            body(12.5),
            MUTED,
            room,
        );
        // Radicals pull to the left, loyalists to the right.
        let middle = right - gauge / 2.0;
        let y = rect.top() + 32.0;
        let scale = (gauge / 2.0) / 60.0;
        for (value, sign, ink) in [(s.radical, -1.0, BAD), (s.loyal, 1.0, GOOD)] {
            let end = middle + sign * value as f32 * scale;
            let bar = Rect::from_x_y_ranges(middle.min(end)..=middle.max(end), y - 3.0..=y + 3.0);
            painter.rect_filled(bar, 1.0, ink);
        }
        painter.vline(middle, y - 6.0..=y + 6.0, Stroke::new(1.0_f32, PARCHMENT));
        painter.text(
            Pos2::new(right - gauge, rect.top() + 14.0),
            Align2::LEFT_CENTER,
            format!("{}% angry", s.radical),
            bold(13.0),
            BAD,
        );
        painter.text(
            Pos2::new(right, rect.top() + 14.0),
            Align2::RIGHT_CENTER,
            format!("{}% loyal", s.loyal),
            bold(13.0),
            GOOD,
        );
        if response
            .on_hover_ui(|ui| stratum_tip(ui, content, world, p, s.kind))
            .clicked()
        {
            self.group = (!chosen).then_some(s.kind);
        }
        if chosen {
            stratum_card(ui, content, world, s);
        }
    }

    fn agitator(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        home: &CountryId,
        a: &Agitator,
    ) -> Option<Outcome> {
        let own = home == &world.player;
        let chosen = self.agitator == Some(a.id);
        let (rect, response) = row(ui, 54.0, &a.name, chosen);
        let painter = ui.painter();
        let color = match a.place {
            Place::Home => WARN,
            Place::Prison { .. } => BAD,
            Place::Office { .. } => GOOD,
            _ => INFO,
        };
        let face =
            Rect::from_center_size(rect.left_center() + Vec2::new(28.0, 0.0), Vec2::splat(40.0));
        portrait(painter, face, &a.name, color);
        let badge = face.right_bottom() - Vec2::new(5.0, 5.0);
        painter.circle_filled(badge, 9.0, INK);
        glyph(painter, badge, calling_icon(a.calling), 11.0, BRASS_BRIGHT);
        let gauge = if rect.width() > 430.0 { 140.0 } else { 104.0 };
        let left = rect.left() + 58.0;
        let right = rect.right() - 10.0;
        let room = rect.width() - 58.0 - gauge - 20.0;
        line(
            painter,
            Pos2::new(left, rect.top() + 17.0),
            Align2::LEFT_CENTER,
            &a.name,
            bold(14.0),
            PARCHMENT,
            room,
        );
        let below = if own {
            format!("{} · {}", a.calling.label(), a.cause.label())
        } else {
            format!("{} · {}", place_name(content, home), a.calling.label())
        };
        line(
            painter,
            Pos2::new(left, rect.top() + 37.0),
            Align2::LEFT_CENTER,
            &below,
            body(13.0),
            MUTED,
            room,
        );
        line(
            painter,
            Pos2::new(right - gauge, rect.top() + 17.0),
            Align2::LEFT_CENTER,
            &whereabouts(content, world, a),
            bold(13.0),
            color,
            gauge,
        );
        bar(
            painter,
            Rect::from_min_max(
                Pos2::new(right - gauge, rect.top() + 32.0),
                Pos2::new(right, rect.top() + 38.0),
            ),
            a.popularity as f32 / 100.0,
            color,
        );
        if response
            .on_hover_text(format!(
                "{}: {} of 100 popularity.",
                fame_word(a.popularity),
                a.popularity
            ))
            .clicked()
        {
            self.agitator = (!chosen).then_some(a.id);
        }
        if chosen {
            agitator_card(ui, content, world, home, a)
        } else {
            None
        }
    }
}
fn whereabouts(content: &Content, world: &World, a: &Agitator) -> String {
    match &a.place {
        Place::Home if a.protected => "Protected".into(),
        Place::Home => "At large".into(),
        Place::Prison { until } => format!("Out in {}", span(days_left(world, *until))),
        Place::Transit { .. } => "Seeks refuge".into(),
        Place::Abroad { host, .. } => format!("In {}", place_name(content, host)),
        Place::Office { .. } => "Holds a post".into(),
    }
}
fn stratum_tip(ui: &mut Ui, content: &Content, world: &World, p: &Polity, kind: SocialGroup) {
    let me = &world.player;
    let s = p.society.stratum(kind);
    ui.set_max_width(300.0);
    ui.label(
        RichText::new(kind.label())
            .font(display(17.0))
            .color(BRASS_BRIGHT),
    );
    note(
        ui,
        format!(
            "{} of 100 people. {}% radical, {}% loyal.",
            (s.share + 5) / 10,
            s.radical,
            s.loyal
        ),
    );
    why(
        ui,
        "Standard of living",
        s.living,
        &world.living_reasons(content, me, kind),
        true,
    );
}
fn stratum_card(ui: &mut Ui, content: &Content, world: &World, s: &Stratum) {
    let me = &world.player;
    theme::card(ui, |ui| {
        note(ui, s.kind.text());
        let living = world.living_reasons(content, me, s.kind);
        theme::meter(
            ui,
            s.living as f32 / 100.0,
            grade(s.living, s.expects - 6, s.expects),
            &format!("Living {} of 100, expects {}", s.living, s.expects),
        )
        .on_hover_ui(|ui| why(ui, "Standard of living", s.living, &living, true));
        let temper = world.temper_reasons(me, s.kind);
        heading(ui, "Why they side with you or against you");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            for (label, v) in &temper {
                let v = i64::from(*v);
                chip(
                    ui,
                    "",
                    &format!("{} {label}", theme::signed(v)),
                    sign_color(v),
                );
            }
        });
        law_chips(
            ui,
            "Laws they would like",
            &world.social_wants(me, s.kind),
            "The laws suit them well enough.",
        );
        let (strength, laws) = world.social_strength(me, s.kind);
        if !s.kind.shared() {
            let text = format!("{strength}% of political strength");
            chip(ui, "gavel", &text, BRASS).on_hover_ui(|ui| {
                ui.set_max_width(280.0);
                note(
                    ui,
                    "Numbers count, and so do money, schooling and organisation. Laws change it:",
                );
                if laws.is_empty() {
                    note(ui, "No law holds them back or lifts them up.");
                }
                for (label, v) in &laws {
                    ui.label(
                        RichText::new(format!("{}% {label}", theme::signed(i64::from(*v))))
                            .font(bold(13.5))
                            .color(sign_color(i64::from(*v))),
                    );
                }
            });
        }
        heading(ui, "Who speaks for them");
        let backing = world.social_backing(me, s.kind);
        let mut order: Vec<GroupKind> = GroupKind::ALL.to_vec();
        order.sort_by_key(|k| std::cmp::Reverse(backing[*k as usize]));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            for k in order.into_iter().take(4) {
                let text = format!("{}% {}", backing[k as usize], world.group_name(me, k));
                chip(ui, group_icon(k), &text, INFO);
            }
        });
    });
}
fn cause_row(ui: &mut Ui, world: &World, c: &Current) {
    let strength = c.strength(world.day);
    let (rect, response) = row(ui, 40.0, c.cause.label(), false);
    let painter = ui.painter();
    glyph(
        painter,
        rect.left_center() + Vec2::new(20.0, 0.0),
        cause_icon(c.cause),
        18.0,
        WARN,
    );
    let gauge = 100.0;
    let room = rect.width() - 40.0 - gauge - 20.0;
    line(
        painter,
        Pos2::new(rect.left() + 40.0, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        c.cause.label(),
        bold(14.0),
        PARCHMENT,
        room,
    );
    let who: Vec<&str> = c.cause.felt_by().iter().map(|g| g.label()).collect();
    line(
        painter,
        Pos2::new(rect.left() + 40.0, rect.top() + 29.0),
        Align2::LEFT_CENTER,
        &who.join(", "),
        body(12.5),
        MUTED,
        room,
    );
    bar(
        painter,
        Rect::from_min_max(
            Pos2::new(rect.right() - 10.0 - gauge, rect.center().y - 3.0),
            Pos2::new(rect.right() - 10.0, rect.center().y + 3.0),
        ),
        strength as f32 / 10.0,
        WARN,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(280.0);
        note(ui, "A cause moves people for a few years, then rests for most of a decade. Passing a law that answers it ends it early:");
        for s in c.cause.laws() {
            ui.label(RichText::new(s.label()).font(bold(13.5)).color(PARCHMENT));
        }
    });
}
fn agitator_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    home: &CountryId,
    a: &Agitator,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    theme::card(ui, |ui| {
        note(ui, a.calling.text());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            chip(ui, quality_icon(a.quality), a.quality.label(), INFO)
                .on_hover_text(a.quality.text());
            chip(ui, cause_icon(a.cause), a.cause.label(), WARN);
            chip(ui, social_icon(a.base), a.base.label(), BRASS)
                .on_hover_text("The people they speak for.");
            let backed_by_me = a.backer.as_ref() == Some(me);
            if let Some(b) = a.backer.as_ref().filter(|_| a.exposed || backed_by_me) {
                let text = if backed_by_me {
                    "Paid by you".to_string()
                } else {
                    format!("Paid by {}", place_name(content, b))
                };
                chip(ui, "hand_coins", &text, BAD);
            }
        });
        if let Some(m) = world
            .politics_of(home)
            .and_then(|p| p.movements.iter().find(|m| Some(m.id) == a.movement))
        {
            note(
                ui,
                format!("Speaks for the movement: {}.", movement_title(m)),
            );
        }
        if let Some(mentor) = &a.mentor {
            note(ui, format!("Learned the trade from {mentor}."));
        }
        let approaches = world.approaches(me, home, a);
        if approaches.is_empty() {
            note(ui, "Inside the government for now, and mostly quiet.");
        }
        let columns = action_columns(ui);
        grid(ui, &approaches, columns, |ui, approach| {
            let action = order(SocietyOrder::Approach {
                home: home.clone(),
                agitator: a.id,
                approach: *approach,
            });
            let icon = approach_icon(*approach);
            let warning = match approach {
                Approach::Arrest => Some("Prison can make a critic more popular."),
                Approach::Exile => Some("Exiles can continue to criticise you from abroad."),
                Approach::HandOver => Some("They came to you for protection."),
                _ => None,
            };
            let done = ui
                .scope(|ui| match warning {
                    Some(text) => confirm_order_button(
                        ui,
                        content,
                        world,
                        action,
                        approach.label(),
                        icon,
                        text,
                    ),
                    None => order_button(ui, content, world, action, approach.label(), icon),
                })
                .inner;
            let odds = world.approach_odds(me, home, a, *approach);
            if odds < 100 {
                let text = RichText::new(format!("{odds}% chance"))
                    .font(bold(12.5))
                    .color(grade(odds, 40, 60));
                ui.label(text).on_hover_ui(|ui| {
                    let reasons = world.approach_reasons(me, home, a, *approach);
                    why(ui, approach.label(), odds, &reasons, true);
                });
            }
            outcome = done.or(outcome.take());
        });
    });
    outcome
}

// ---- Additions to the other views -------------------------------------------

/// A group is waiting for an answer.
pub(super) fn demand_banner(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
) -> Option<Outcome> {
    let me = &world.player;
    let d = p.society.demand.as_ref()?;
    let mut outcome = None;
    let title = world.group_name(me, d.group);
    banner(ui, "envelope", WARN, title, |ui| {
        ui.label(
            RichText::new(world.demand_title(d))
                .font(bold(14.5))
                .color(PARCHMENT),
        );
        note(
            ui,
            format!(
                "They will wait {}{}.",
                span(days_left(world, d.deadline)),
                if d.promised {
                    ". You have given your word"
                } else {
                    ""
                }
            ),
        );
        let mut options = vec![match d.kind {
            DemandKind::Law(law) => (
                act(PoliticsOrder::Propose { law, decree: false }),
                "Propose the law",
                "gavel",
            ),
            DemandKind::Seat => (
                act(PoliticsOrder::Include { group: d.group }),
                "Bring into government",
                "plus",
            ),
            DemandKind::Funds => (
                order(SocietyOrder::Demand {
                    answer: DemandAnswer::Grant,
                }),
                "Pay",
                "hand_coins",
            ),
        }];
        if d.kind != DemandKind::Funds && !d.promised {
            options.push((
                order(SocietyOrder::Demand {
                    answer: DemandAnswer::Promise,
                }),
                "Promise",
                "handshake",
            ));
        }
        options.push((
            order(SocietyOrder::Demand {
                answer: DemandAnswer::Refuse,
            }),
            "Refuse",
            "close",
        ));
        let columns = action_columns(ui);
        grid(ui, &options, columns, |ui, (action, label, icon)| {
            outcome =
                order_button(ui, content, world, action.clone(), label, icon).or(outcome.take());
        });
    });
    outcome
}
/// Beliefs, followers, friends and the challenger inside one interest group.
pub(super) fn group_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    kind: GroupKind,
) -> Option<Outcome> {
    let me = &world.player;
    for text in group_creed(kind) {
        note(ui, text);
    }
    law_chips(
        ui,
        "Laws they campaign for",
        &world.group_wants(me, kind),
        "The laws they campaigned for are in force.",
    );
    heading(ui, "What they do");
    for ((icon, color), text) in [("smiley", GOOD), ("sad", BAD), ("megaphone", MUTED)]
        .into_iter()
        .zip(group_conduct(kind))
    {
        ui.horizontal(|ui| {
            ui.label(icon_text(icon, 15.0, color));
            note(ui, text);
        });
    }
    heading(ui, "Followers");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(5.0);
        for (g, share) in world.group_followers(me, kind).into_iter().take(4) {
            chip(ui, social_icon(g), &format!("{share}% {}", g.label()), INFO);
        }
    });
    if let Some(party) = world.group_party(me, kind) {
        heading(ui, "Backs at elections");
        let color = if world.player_country().ruling_party == party.id {
            GOOD
        } else {
            WARN
        };
        ui.horizontal_wrapped(|ui| {
            chip(ui, "megaphone", &party.name, color).on_hover_text(
                "The largest party that speaks for them. An angry group leaves a governing party.",
            );
        });
    }
    heading(ui, "At the same table");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(5.0);
        let mut bonds: Vec<(i32, GroupKind)> = GroupKind::ALL
            .iter()
            .filter(|k| **k != kind)
            .map(|k| (affinity(kind, *k), *k))
            .filter(|(v, _)| v.abs() >= 2)
            .collect();
        bonds.sort_by_key(|(v, k)| (-v, *k));
        for (v, k) in bonds {
            let text = format!(
                "{} {}",
                theme::signed(i64::from(v)),
                world.group_name(me, k)
            );
            chip(ui, group_icon(k), &text, sign_color(i64::from(v)))
                .on_hover_text("Legitimacy gained or lost when both sit in government.");
        }
    });
    let r = &p.society.rivals[kind as usize];
    heading(ui, "Challenger for the leadership");
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        portrait(ui.painter(), rect, &r.name, INFO);
        ui.vertical(|ui| {
            ui.add(
                egui::Label::new(RichText::new(&r.name).font(bold(14.0)).color(PARCHMENT))
                    .truncate(),
            );
            note(ui, format!("{}. {}", r.quality.label(), r.quality.text()));
        });
    });
    theme::meter(
        ui,
        r.strength as f32 / 100.0,
        INFO,
        &format!("{} of 100 needed to take over", r.strength),
    );
    let back = order(SocietyOrder::BackRival { group: kind });
    order_button(
        ui,
        content,
        world,
        back,
        "Back the challenger",
        "users_three",
    )
}
/// Stage, sides and smaller answers of one movement.
pub(super) fn movement_people(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    m: &PopularMovement,
) -> Option<Outcome> {
    let me = &world.player;
    let p = world.politics_of(me)?;
    let mut outcome = None;
    let step = world.movement_step(me, m.id);
    let (friends, foes) = world.movement_sides(me, m);
    let counter = p.society.life(m.id).map_or(0, |l| l.counter);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(5.0);
        chip(ui, step_icon(step), step.label(), WARN).on_hover_ui(|ui| {
            ui.set_max_width(280.0);
            note(ui, step.text());
            note(ui, step.next());
        });
        for g in friends.iter().take(2) {
            chip(ui, social_icon(*g), g.label(), GOOD).on_hover_text("They march with it.");
        }
        for g in foes.iter().take(1) {
            let text = if counter >= 10 {
                format!("{}: {counter}% march back", g.label())
            } else {
                g.label().to_string()
            };
            chip(ui, social_icon(*g), &text, BAD)
                .on_hover_text("They want things as they are. Counter-marches wear support down.");
        }
        for a in p
            .society
            .agitators
            .iter()
            .filter(|a| a.movement == Some(m.id))
        {
            chip(ui, calling_icon(a.calling), &a.name, INFO)
                .on_hover_text("Speaks for the movement. Deal with them under People.");
        }
    });
    let mut options = vec![];
    for (ask, icon) in [
        (MovementAsk::Relief, "hand_coins"),
        (MovementAsk::Amnesty, "key"),
        (MovementAsk::Hearing, "chats"),
    ] {
        let movement = m.id;
        options.push((
            order(SocietyOrder::Settle { movement, ask }),
            ask.label(),
            icon,
        ));
    }
    if !foes.is_empty() {
        let rally = SocietyOrder::Rally { movement: m.id };
        options.push((order(rally), "Counter-march", "users_four"));
    }
    let columns = action_columns(ui);
    grid(ui, &options, columns, |ui, (action, label, icon)| {
        outcome = order_button(ui, content, world, action.clone(), label, icon).or(outcome.take());
    });
    outcome
}
/// People who need a decision, for the alert bar: icon, title and text.
pub(super) fn society_alerts(
    content: &Content,
    world: &World,
    p: &Polity,
) -> Vec<(&'static str, String, String)> {
    let me = &world.player;
    let mut found = vec![];
    if let Some(d) = p.society.demand.as_ref().filter(|d| !d.promised) {
        found.push((
            "envelope",
            format!("{} want an answer", world.group_name(me, d.group)),
            format!(
                "{}. {} left.",
                world.demand_title(d),
                span(days_left(world, d.deadline))
            ),
        ));
    }
    if let Some((home, a)) = world
        .agitators_abroad(me)
        .into_iter()
        .find(|(_, a)| matches!(a.place, Place::Transit { .. }))
    {
        found.push((
            "suitcase",
            "Somebody seeks refuge".into(),
            format!(
                "{}, driven out of {}. You can take them in.",
                a.name,
                place_name(content, &home)
            ),
        ));
    }
    found
}
