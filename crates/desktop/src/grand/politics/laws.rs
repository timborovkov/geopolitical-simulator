//! The law book: the bill's journey with its votes, fields as cards, alternatives
//! with winners and losers, the web of ties, national programmes and what still
//! threatens a law after it has passed.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Fields,
    Web,
    Programmes,
}
#[derive(Default)]
pub(super) struct LawBook {
    pub page: Page,
    pub category: Option<LawCategory>,
    pub law: Option<Statute>,
    pub bench: Option<BenchRef>,
    /// Voting body picked by hand, as a stage of the route.
    pub body: Option<usize>,
}
fn order(o: LawOrder) -> StrategyAction {
    act(PoliticsOrder::Law(o))
}
fn stage_icon(kind: StageKind) -> &'static str {
    match kind {
        StageKind::Drafting => "pen_nib",
        StageKind::Committee => "chats",
        StageKind::House => "bank",
        StageKind::Council => "users_four",
        StageKind::Ratification => "check_circle",
        StageKind::Assent => "signature",
    }
}
/// What a house can do at most when it cannot stop a bill.
fn toothless(p: &Polity, stage: &Stage) -> Option<&'static str> {
    if stage.kind != StageKind::House {
        return None;
    }
    match p.chambers.get(stage.house)?.power {
        ChamberPower::Equal => None,
        ChamberPower::Delay => Some("Can delay"),
        ChamberPower::Advisory => Some("Advises"),
    }
}
fn climate_icon(climate: PublicTemper) -> &'static str {
    match climate {
        PublicTemper::Settled => "peace",
        PublicTemper::Thrift => "coins",
        PublicTemper::Solidarity => "hand_heart",
        PublicTemper::Order => "shield",
        PublicTemper::Liberty => "dove",
        PublicTemper::Homeland => "flag",
        PublicTemper::Green => "leaf",
    }
}
fn programme_icon(programme: LawProgramme) -> &'static str {
    match programme {
        LawProgramme::OpenState => "file_text",
        LawProgramme::WelfareCompact => "heart",
        LawProgramme::EnterpriseCharter => "briefcase",
        LawProgramme::GreenSettlement => "leaf",
        LawProgramme::LandAndBread => "grains",
        LawProgramme::ManagedOpening => "door_open",
        LawProgramme::IronState => "eye",
        LawProgramme::FaithAndHearth => "church",
        LawProgramme::FortressEconomy => "castle_turret",
    }
}
fn effect(kind: EffectKind, amount: i32) -> Effect {
    Effect {
        kind,
        amount,
        days: None,
        target: None,
    }
}
fn title(ui: &mut Ui, name: &str, text: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(icon_text(name, 20.0, color));
        ui.add(
            egui::Label::new(RichText::new(text).font(display(18.0)).color(PARCHMENT)).truncate(),
        );
    });
}
impl LawBook {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let mut outcome = None;
        climate_strip(ui, world, p);
        if let Some(b) = &p.bill {
            outcome = self.bill(ui, content, world, p, b).or(outcome);
        }
        if let Some(c) = &p.challenge {
            outcome = challenge_card(ui, content, world, p, c).or(outcome);
        }
        if let Some(s) = &p.side_bill {
            outcome = side_card(ui, content, world, p, s).or(outcome);
        }
        theme::section(ui, "The statute book");
        tabs(
            ui,
            &mut self.page,
            &[
                (Page::Fields, "All fields"),
                (Page::Web, "How laws connect"),
                (Page::Programmes, "Programmes"),
            ],
        );
        ui.add_space(4.0);
        match self.page {
            Page::Fields => outcome = self.fields(ui, content, world, p).or(outcome),
            Page::Web => self.web(ui, p),
            Page::Programmes => outcome = programmes(ui, content, world, p).or(outcome),
        }
        if self.page != Page::Programmes
            && let Some(category) = self.category
        {
            outcome = self.field(ui, content, world, p, category).or(outcome);
        }
        if !p.divisions.is_empty() {
            theme::section(ui, "Recent votes");
            for d in p.divisions.iter().rev().take(5) {
                division_row(ui, d);
            }
        }
        outcome
    }

    // ---- The bill under way ------------------------------------------------------------

    fn bill(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
        b: &Bill,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        let route = world.bill_route(me, b);
        let now = usize::from(b.phase).min(route.len() - 1);
        theme::card(ui, |ui| {
            title(
                ui,
                category_icon(b.law.category()),
                b.law.label(),
                BRASS_BRIGHT,
            );
            if let Some(ahead) = world.bill_outlook(me).filter(|_| !b.decree) {
                theme::meter(
                    ui,
                    ahead.chance as f32 / 100.0,
                    grade(ahead.chance, 35, 60),
                    &format!(
                        "{}% to become law · about {}",
                        ahead.chance,
                        span(ahead.days)
                    ),
                )
                .on_hover_text("The odds of everything still ahead, if you change nothing more.");
                self.journey(ui, p, b, &route, &ahead.stages);
            } else {
                self.journey(ui, p, b, &route, &[]);
            }
            if b.decree {
                note(
                    ui,
                    format!("In force in {}.", span(days_left(world, b.next_review))),
                );
                return;
            }
            if let Some(day) = b.referendum {
                let reasons = world.referendum_reasons(me, b.law);
                let chance = world.referendum_odds(me, b.law);
                theme::meter(
                    ui,
                    chance as f32 / 100.0,
                    grade(chance, 40, 55),
                    &format!("{chance}% yes · vote in {}", span(days_left(world, day))),
                )
                .on_hover_ui(|ui| why(ui, "Referendum", chance, &reasons, true));
                supporters(ui, world, b.law);
                return;
            }
            let days = days_left(world, b.next_review);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(5.0);
                chip(ui, "clock", &format!("{} in {}", route[now].name, span(days)), INFO);
                for i in 0..MAX_STALLS {
                    let color = if i < b.stalls { BAD } else { FAINT };
                    ui.label(icon_text("x_circle", 15.0, color)).on_hover_text(format!(
                        "{} of {MAX_STALLS} setbacks. A stall is one, a lost vote is two.",
                        b.stalls
                    ));
                }
                chip(
                    ui,
                    "hourglass",
                    &format!("Floor time {} of {MAX_FLOOR_TIME}", p.floor_time),
                    if p.floor_time > 0 { GOOD } else { MUTED },
                )
                .on_hover_text("One slot returns every three months. The fast track, cutting off debate, renewals and outsiders' bills each use one.");
                for c in &b.clauses {
                    let bad = matches!(c, BillClause::PoisonPill);
                    let text = match c {
                        BillClause::Exempt(k) => format!("Exempt: {}", world.group_name(me, *k)),
                        _ => c.label().into(),
                    };
                    chip(
                        ui,
                        if bad { "skull" } else { "file_text" },
                        &text,
                        if bad { BAD } else { INFO },
                    );
                }
                for (on, icon, text) in [
                    (b.compromise, "handshake", "Compromise"),
                    (b.urgent, "lightning", "Fast track"),
                    (b.confidence, "warning", "Confidence vote"),
                    (b.returned, "swap", "Second reading"),
                ] {
                    if on {
                        chip(ui, icon, text, WARN);
                    }
                }
            });
            if b.delaying > 0 {
                note(
                    ui,
                    "Opponents are talking this bill out. Cut off debate or wait.",
                );
            }
            if matches!(route[now].kind, StageKind::Drafting | StageKind::Committee)
                && let Some(odds) = world.bill_odds(me)
            {
                odds_bar(ui, &odds);
            }
            supporters(ui, world, b.law);
            outcome = self.votes(ui, content, world, b, &route).or(outcome.take());
            outcome = bill_tools(ui, content, world, p, b).or(outcome.take());
        });
        outcome
    }
    /// The whole road as one line of stations with the odds or the result of each.
    fn journey(
        &mut self,
        ui: &mut Ui,
        p: &Polity,
        b: &Bill,
        route: &[Stage],
        odds: &[(Stage, i32)],
    ) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 80.0), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "The road to a law")
        });
        let painter = ui.painter();
        let step = rect.width() / route.len() as f32;
        let y = rect.top() + 18.0;
        let at = |i: usize| rect.left() + step * (i as f32 + 0.5);
        let now = usize::from(b.phase);
        for i in 1..route.len() {
            let color = if i <= now { BRASS_BRIGHT } else { LINE };
            painter.hline(at(i - 1)..=at(i), y, Stroke::new(3.0_f32, color));
        }
        for (i, s) in route.iter().enumerate() {
            let c = Pos2::new(at(i), y);
            let done = i < now;
            let color = if i <= now { BRASS_BRIGHT } else { MUTED };
            painter.circle_filled(c, 14.0, if done { BRASS_BRIGHT } else { INK });
            painter.circle_stroke(
                c,
                14.0,
                Stroke::new(if i == now { 3.0_f32 } else { 1.5 }, color),
            );
            let mark = if done { "check" } else { stage_icon(s.kind) };
            glyph(painter, c, mark, 14.0, if done { INK } else { color });
            let under = Pos2::new(c.x, rect.top() + 36.0);
            centered(
                painter,
                under,
                &s.name,
                body(11.5),
                if i == now { PARCHMENT } else { MUTED },
                step - 5.0,
                2,
            );
            let result = p
                .divisions
                .iter()
                .rev()
                .find(|d| d.law == b.law && d.body == s.name && d.day >= b.started);
            let (text, tone) = match (result, odds.get(i)) {
                (Some(d), _) => (
                    format!("{}–{}", d.yes, d.no),
                    if d.passed { GOOD } else { BAD },
                ),
                (None, Some(_)) if i >= now && toothless(p, s).is_some() => {
                    (toothless(p, s).unwrap_or_default().into(), MUTED)
                }
                (None, Some((_, v))) if i >= now => (format!("{v}%"), grade(*v, 35, 60)),
                _ => continue,
            };
            line(
                painter,
                Pos2::new(c.x, rect.top() + 71.0),
                Align2::CENTER_CENTER,
                &text,
                bold(12.0),
                tone,
                step - 3.0,
            );
        }
        if let Some(pos) = response
            .interact_pointer_pos()
            .filter(|_| response.clicked())
        {
            let i = ((pos.x - rect.left()) / step).max(0.0) as usize;
            if route
                .get(i)
                .is_some_and(|s| matches!(s.kind, StageKind::House | StageKind::Council))
            {
                self.body = Some(i);
                self.bench = None;
            }
        }
        response.on_hover_ui(|ui| {
            ui.set_max_width(300.0);
            for (i, s) in route.iter().enumerate() {
                let tail = odds
                    .get(i)
                    .filter(|_| i >= now)
                    .map_or(String::new(), |(_, v)| format!(": {v}%"));
                ui.label(
                    RichText::new(format!("{}{tail}", s.name))
                        .font(body(14.0))
                        .color(if i < now { MUTED } else { PARCHMENT }),
                );
            }
            note(ui, "Click a house or council to see who sits there.");
        });
    }
    /// Head count of the next body that votes, bench by bench.
    fn votes(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        b: &Bill,
        route: &[Stage],
    ) -> Option<Outcome> {
        let me = &world.player;
        let bodies: Vec<usize> = (0..route.len())
            .filter(|i| {
                *i >= usize::from(b.phase)
                    && matches!(route[*i].kind, StageKind::House | StageKind::Council)
            })
            .collect();
        let first = *bodies.first()?;
        let mut shown = self.body.filter(|i| bodies.contains(i)).unwrap_or(first);
        if bodies.len() > 1 {
            let options: Vec<(usize, &str)> = bodies
                .iter()
                .map(|i| (*i, route[*i].name.as_str()))
                .collect();
            tabs(ui, &mut shown, &options);
            self.body = Some(shown);
        }
        let count = world.head_count(me, b, &route[shown])?;
        hemicycle(ui, &count);
        let mut outcome = None;
        for x in &count.benches {
            let chosen = self.bench.as_ref() == Some(&x.bench);
            let name = world.bench_name(content, me, &x.bench);
            if bench_row(ui, &name, x, chosen)
                .on_hover_ui(|ui| {
                    why(ui, &name, x.stance, &x.reasons, true);
                    note(
                        ui,
                        "Above 0 most of the bench votes yes. Near 0 it is split.",
                    );
                })
                .clicked()
            {
                self.bench = (!chosen).then(|| x.bench.clone());
            }
            if chosen {
                let deal = order(LawOrder::Deal {
                    bench: x.bench.clone(),
                });
                outcome = order_button(ui, content, world, deal, "Offer a deal", "hand_coins")
                    .or(outcome);
            }
        }
        outcome
    }

    // ---- Fields ----------------------------------------------------------------------------

    fn fields(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        use LawCategory::*;
        for (name, fields) in [
            (
                "Power",
                &[Rule, Ballot, Speech, Courts, Regions, Integrity][..],
            ),
            ("Order", &[Policing, Privacy, Army, Migration]),
            (
                "Economy",
                &[Economy, Trade, Taxation, Money, Resources, Environment],
            ),
            (
                "People",
                &[Labour, Welfare, Health, Pensions, Schools, Land, Family],
            ),
        ] {
            ui.label(RichText::new(name).font(bold(13.0)).color(BRASS));
            let columns = ((ui.available_width() / 176.0) as usize).clamp(2, 4);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(5.0);
                grid(ui, fields, columns, |ui, category| {
                    let chosen = self.category == Some(*category);
                    if field_card(ui, content, world, p, *category, chosen).clicked() {
                        self.category = (!chosen).then_some(*category);
                        self.law = None;
                    }
                });
            });
        }
        if self.category.is_none() {
            note(ui, "Choose a field to compare its laws.");
        }
        None
    }
    fn field(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
        category: LawCategory,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        theme::section(ui, category.label());
        note(ui, category.text());
        if let Some(r) = p.rollouts.get(&category) {
            outcome = enforcement(ui, content, world, r, category);
        }
        for d in category.laws() {
            let current = p.has(d.law);
            let chosen = self.law == Some(d.law) && !current;
            let response = law_tile(ui, content, world, p, d, chosen);
            if response.clicked() && !current {
                self.law = (!chosen).then_some(d.law);
            }
            if chosen {
                outcome = law_details(ui, content, world, me, p, d).or(outcome);
            }
        }
        outcome
    }

    // ---- The web -----------------------------------------------------------------------------

    fn web(&mut self, ui: &mut Ui, p: &Polity) {
        let width = ui.available_width();
        let radius = (width * 0.5 - 24.0).clamp(120.0, 230.0);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, radius * 2.0 + 48.0), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "How laws connect")
        });
        let painter = ui.painter();
        let center = rect.center();
        let n = LawCategory::ALL.len() as f32;
        let place = |c: LawCategory| {
            let a = 2.0 * PI * c as usize as f32 / n - PI / 2.0;
            center + radius * Vec2::new(a.cos(), a.sin())
        };
        let near = response.hover_pos().and_then(|at| {
            LawCategory::ALL
                .iter()
                .copied()
                .find(|c| (place(*c) - at).length() < 17.0)
        });
        let focus = near.or(self.category);
        for t in TIES {
            for o in t.others {
                let (a, b) = (t.law.category(), o.category());
                if a == b {
                    continue;
                }
                let live = p.has(t.law) && p.has(*o);
                let blocked = t.kind == TieKind::RulesOut && (p.has(t.law) || p.has(*o));
                let near = focus.is_some_and(|f| f == a || f == b);
                if !(live || blocked || near) {
                    continue;
                }
                let color = match t.kind {
                    TieKind::Needs => INFO,
                    TieKind::RulesOut => BAD,
                    TieKind::Strengthens => GOOD,
                };
                let strength = match (near, focus.is_some()) {
                    (true, _) => 1.0,
                    (false, true) => 0.10,
                    _ => 0.45,
                };
                let color = color.gamma_multiply(strength);
                // Bend lines towards the middle so that they stay apart.
                let (from, to) = (place(a), place(b));
                let middle = center + (from.lerp(to, 0.5) - center) * 0.45;
                let points: Vec<Pos2> = (0..=14)
                    .map(|i| {
                        let k = i as f32 / 14.0;
                        from.lerp(middle, k).lerp(middle.lerp(to, k), k)
                    })
                    .collect();
                painter.add(Shape::line(
                    points,
                    Stroke::new(if live { 2.5_f32 } else { 1.3 }, color),
                ));
            }
        }
        for c in LawCategory::ALL {
            let at = place(*c);
            let hot = focus == Some(*c);
            let changed = p.rollouts.contains_key(c);
            painter.circle_filled(at, 15.0, if hot { theme::CHOSEN } else { RAISED });
            painter.circle_stroke(
                at,
                15.0,
                Stroke::new(
                    if hot { 2.5_f32 } else { 1.2 },
                    if hot || changed { BRASS } else { LINE },
                ),
            );
            glyph(painter, at, category_icon(*c), 15.0, PARCHMENT);
        }
        if let Some(c) = focus {
            let room = radius * 1.1;
            line(
                painter,
                center - Vec2::new(0.0, 10.0),
                Align2::CENTER_CENTER,
                c.label(),
                body(13.0),
                MUTED,
                room,
            );
            line(
                painter,
                center + Vec2::new(0.0, 9.0),
                Align2::CENTER_CENTER,
                p.law(c).label(),
                bold(14.5),
                PARCHMENT,
                room,
            );
        }
        if response.clicked() {
            self.category = near.filter(|c| self.category != Some(*c));
            self.law = None;
        }
        ui.horizontal_wrapped(|ui| {
            for (name, text, color) in [
                ("lock", "Needs", INFO),
                ("prohibit", "Rules out", BAD),
                ("caret_double_up", "Strengthens", GOOD),
            ] {
                chip(ui, name, text, color);
            }
        });
        let Some(category) = self.category else {
            note(
                ui,
                "Bright lines are at work today. Pick a field to see its ties.",
            );
            return;
        };
        let mut any = false;
        for t in TIES.iter().filter(|t| {
            t.law.category() == category || t.others.iter().any(|o| o.category() == category)
        }) {
            any = true;
            tie_row(ui, p, t);
        }
        if !any {
            note(ui, "Nothing depends on this field.");
        }
    }
}
/// The mood of the times, which tips undecided groups one way for some years.
fn climate_strip(ui: &mut Ui, world: &World, p: &Polity) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, ROW);
    glyph(
        painter,
        rect.left_center() + Vec2::new(17.0, 0.0),
        climate_icon(p.climate),
        16.0,
        BRASS,
    );
    line(
        painter,
        rect.left_center() + Vec2::new(34.0, 0.0),
        Align2::LEFT_CENTER,
        &format!(
            "The mood of the times: {}",
            p.climate.label().to_lowercase()
        ),
        bold(13.0),
        PARCHMENT,
        rect.width() - 42.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(290.0);
        ui.label(
            RichText::new(p.climate.label())
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, p.climate.text());
        note(
            ui,
            format!(
                "It has lasted {}. Moods change every few years.",
                span(world.day.units() - p.climate_since.units())
            ),
        );
    });
}
/// Seats as an arch: yes from the left, no from the right, undecided between.
fn hemicycle(ui: &mut Ui, count: &HeadCount) {
    let width = ui.available_width();
    let radius = (width * 0.30).clamp(90.0, 140.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, radius + 34.0), Sense::hover());
    let p = ui.painter();
    let c = Pos2::new(rect.center().x, rect.top() + radius + 8.0);
    let seats = count.seats.max(1) as f32;
    let mut angle = 0.0;
    for (n, color) in [(count.yes, GOOD), (count.undecided, WARN), (count.no, BAD)] {
        let next = angle + PI * n as f32 / seats;
        if next > angle {
            wedge(p, c, (radius * 0.62, radius), angle, next, color);
        }
        angle = next;
    }
    let need = PI * count.need as f32 / seats;
    let out = Vec2::new(-need.cos(), -need.sin());
    p.line_segment(
        [c + out * radius * 0.56, c + out * (radius + 6.0)],
        Stroke::new(2.5_f32, PARCHMENT),
    );
    p.text(
        c - Vec2::new(0.0, radius * 0.26),
        Align2::CENTER_CENTER,
        format!("{}%", count.chance),
        display(radius * 0.27),
        grade(count.chance, 35, 60),
    );
    line(
        p,
        c - Vec2::new(0.0, radius * 0.06),
        Align2::CENTER_CENTER,
        &format!("{} needed", count.need),
        bold(12.5),
        MUTED,
        radius * 1.1,
    );
    let y = rect.bottom() - 9.0;
    for (at, anchor, text, color) in [
        (
            rect.left() + 4.0,
            Align2::LEFT_CENTER,
            format!("{} yes", count.yes),
            GOOD,
        ),
        (
            c.x,
            Align2::CENTER_CENTER,
            format!("{} undecided", count.undecided),
            WARN,
        ),
        (
            rect.right() - 4.0,
            Align2::RIGHT_CENTER,
            format!("{} no", count.no),
            BAD,
        ),
    ] {
        line(
            p,
            Pos2::new(at, y),
            anchor,
            &text,
            bold(13.5),
            color,
            width * 0.33,
        );
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(280.0);
        ui.label(RichText::new(&count.name).font(display(16.0)).color(BRASS_BRIGHT));
        note(
            ui,
            format!(
                "{} members, {} votes needed. The undecided and a few strays make up their minds on the day.",
                count.seats, count.need
            ),
        );
    });
}
fn bench_row(ui: &mut Ui, name: &str, x: &BenchCount, chosen: bool) -> Response {
    let (rect, response) = row(ui, 32.0, name, chosen);
    let p = ui.painter();
    let gauge = (rect.width() * 0.36).min(190.0);
    let track = Rect::from_min_max(
        Pos2::new(rect.right() - gauge - 8.0, rect.center().y - 5.0),
        Pos2::new(rect.right() - 8.0, rect.center().y + 5.0),
    );
    segments(
        p,
        track,
        &[
            (x.yes as f32, GOOD),
            (x.undecided as f32, WARN),
            (x.no as f32, BAD),
        ],
        x.seats as f32,
    );
    let number = p.text(
        Pos2::new(track.left() - 8.0, rect.center().y),
        Align2::RIGHT_CENTER,
        x.seats,
        bold(13.0),
        MUTED,
    );
    if x.governs {
        glyph(
            p,
            rect.left_center() + Vec2::new(16.0, 0.0),
            "crown_simple",
            12.0,
            BRASS_BRIGHT,
        );
    }
    line(
        p,
        rect.left_center() + Vec2::new(28.0, 0.0),
        Align2::LEFT_CENTER,
        name,
        bold(13.0),
        PARCHMENT,
        number.left() - rect.left() - 34.0,
    );
    response
}
fn bill_tools(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    b: &Bill,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let elected = p.regime.competitive();
    let mut tools: Vec<(PoliticsOrder, &str, &str)> = vec![];
    if b.clauses.contains(&BillClause::PoisonPill) {
        tools.push((
            PoliticsOrder::Law(LawOrder::StripAmendment),
            "Strike the amendment",
            "x_circle",
        ));
    }
    if b.delaying > 0 {
        tools.push((
            PoliticsOrder::Law(LawOrder::Closure),
            if elected {
                "Cut off debate"
            } else {
                "Find the files"
            },
            "gavel",
        ));
    }
    tools.push((PoliticsOrder::Push, "Call in favours", "caret_double_up"));
    tools.push((
        PoliticsOrder::Law(LawOrder::Urgent),
        "Fast track",
        "lightning",
    ));
    if p.parliamentary() {
        tools.push((
            PoliticsOrder::Law(LawOrder::Confidence),
            "Make it a confidence vote",
            "warning",
        ));
    }
    if elected {
        tools.push((PoliticsOrder::Referendum, "Referendum", "check_circle"));
    }
    tools.push((PoliticsOrder::Withdraw, "Withdraw", "close"));
    let columns = action_columns(ui);
    grid(ui, &tools, columns, |ui, (o, label, icon)| {
        outcome = order_button(ui, content, world, act(o.clone()), label, icon).or(outcome.take());
    });
    if b.law.category() == LawCategory::Rule {
        return outcome;
    }
    ui.label(
        RichText::new("Change the wording")
            .font(bold(13.0))
            .color(BRASS),
    );
    let mut wording = vec![(
        PoliticsOrder::Compromise,
        "Compromise".to_string(),
        "handshake",
    )];
    for (clause, icon) in [
        (BillClause::Sunset, "hourglass"),
        (BillClause::Phased, "path"),
        (BillClause::Enforced, "magnifying_glass_plus"),
    ] {
        if !b.clauses.contains(&clause) {
            wording.push((
                PoliticsOrder::Law(LawOrder::Amend { clause }),
                clause.label().into(),
                icon,
            ));
        }
    }
    if !b.clauses.iter().any(|c| matches!(c, BillClause::Exempt(_))) {
        let mut foes: Vec<_> = world
            .law_leanings(me, b.law)
            .into_iter()
            .filter(|l| l.lean < 0)
            .collect();
        foes.sort_by_key(|l| std::cmp::Reverse(l.clout * -l.lean));
        for l in foes.into_iter().take(2) {
            wording.push((
                PoliticsOrder::Law(LawOrder::Amend {
                    clause: BillClause::Exempt(l.group),
                }),
                format!("Exempt {}", world.group_name(me, l.group)),
                group_icon(l.group),
            ));
        }
    }
    grid(ui, &wording, columns, |ui, (o, label, icon)| {
        outcome = order_button(ui, content, world, act(o.clone()), label, icon).or(outcome.take());
    });
    outcome
}
fn challenge_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    c: &Challenge,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let odds = world.challenge_odds(me);
    let icon = if c.kind == ChallengeKind::Court {
        "scales"
    } else {
        "door_open"
    };
    banner(ui, icon, WARN, c.kind.label(), |ui| {
        ui.label(
            RichText::new(c.law.label())
                .font(bold(15.0))
                .color(PARCHMENT),
        );
        note(
            ui,
            format!(
                "{} Behind it: {}.",
                c.kind.text(),
                world.group_name(me, c.leader)
            ),
        );
        theme::meter(
            ui,
            odds as f32 / 100.0,
            grade(odds, 40, 60),
            &format!(
                "{odds}% to survive · {} left",
                span(days_left(world, c.deadline))
            ),
        )
        .on_hover_ui(|ui| {
            why(
                ui,
                "Chance to survive",
                odds,
                &world.challenge_reasons(me),
                true,
            );
            note(
                ui,
                "If it fails, the law is cut back or falls altogether, with equal odds.",
            );
        });
        let lean = if p.regime.competitive() {
            "Send the best lawyers"
        } else {
            "Lean on them"
        };
        let columns = action_columns(ui);
        grid(
            ui,
            &[
                (ChallengeAnswer::Defend, lean, "shield"),
                (ChallengeAnswer::Settle, "Settle quietly", "hand_coins"),
            ],
            columns,
            |ui, (answer, label, icon)| {
                let o = order(LawOrder::AnswerChallenge { answer: *answer });
                outcome = order_button(ui, content, world, o, label, icon).or(outcome.take());
            },
        );
    });
    outcome
}
fn side_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    s: &SideBill,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let elected = p.regime.competitive();
    banner(
        ui,
        "users_three",
        INFO,
        if elected {
            "A bill from outside"
        } else {
            "A rival draft"
        },
        |ui| {
            ui.label(
                RichText::new(s.law.label())
                    .font(bold(15.0))
                    .color(PARCHMENT),
            );
            let left = span(days_left(world, s.next));
            note(
                ui,
                if s.passed {
                    format!(
                        "It passed with {}% of the vote and becomes law in {left} unless you veto it.",
                        s.share
                    )
                } else {
                    format!(
                        "Tabled for {}. The vote is in {left}.",
                        world.group_name(me, s.sponsor)
                    )
                },
            );
            supporters(ui, world, s.law);
            if !s.passed {
                for c in world.side_counts(me) {
                    theme::meter(
                        ui,
                        c.chance as f32 / 100.0,
                        grade(100 - c.chance, 35, 60),
                        &format!("{}% to pass: {}", c.chance, c.name),
                    );
                }
            }
            let mut answers = vec![];
            if s.passed {
                answers.push((SideAnswer::Veto, "prohibit"));
            } else {
                answers.push((SideAnswer::GiveTime, "check"));
                answers.push((SideAnswer::Block, "lock"));
            }
            let columns = action_columns(ui);
            grid(ui, &answers, columns, |ui, (answer, icon)| {
                let o = order(LawOrder::AnswerSideBill { answer: *answer });
                outcome =
                    order_button(ui, content, world, o, answer.label(), icon).or(outcome.take());
            });
        },
    );
    outcome
}
fn field_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    category: LawCategory,
    chosen: bool,
) -> Response {
    let law = p.law(category);
    let (rect, response) = row(ui, 50.0, category.label(), chosen);
    let painter = ui.painter();
    glyph(
        painter,
        rect.left_center() + Vec2::new(19.0, -3.0),
        category_icon(category),
        18.0,
        if chosen { BRASS_BRIGHT } else { BRASS },
    );
    let room = rect.width() - 40.0;
    for (y, text, font, color) in [
        (14.0, category.label(), body(12.0), MUTED),
        (30.0, law.label(), bold(12.5), PARCHMENT),
    ] {
        line(
            painter,
            Pos2::new(rect.left() + 36.0, rect.top() + y),
            Align2::LEFT_CENTER,
            text,
            crate::grand::snug(painter, text, font, 10.5, room),
            color,
            room,
        );
    }
    let wanted = p
        .movements
        .iter()
        .any(|m| !m.defending && m.law.category() == category);
    let reform = p
        .bill
        .as_ref()
        .is_some_and(|b| b.law.category() == category);
    if p.rollouts.contains_key(&category) {
        let level = p.enforced(category);
        bar(
            painter,
            Rect::from_min_max(
                Pos2::new(rect.left() + 36.0, rect.bottom() - 9.0),
                Pos2::new(rect.right() - 10.0, rect.bottom() - 6.0),
            ),
            level as f32 / 100.0,
            grade(level, 35, 60),
        );
    }
    let dot = rect.right_top() + Vec2::new(-9.0, 9.0);
    if reform {
        glyph(painter, dot, "gavel", 11.0, BRASS_BRIGHT);
    } else if wanted {
        painter.circle_filled(dot, 4.0, WARN);
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(
            RichText::new(law.label())
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, law.definition().text);
        for (kind, v) in law.definition().effects {
            let e = effect(*kind, *v);
            ui.label(
                RichText::new(world.effect_text(content, &world.player, &e))
                    .font(bold(13.5))
                    .color(effect_color(&e)),
            );
        }
        if p.rollouts.contains_key(&category) {
            note(
                ui,
                format!("Obeyed in {}% of the country.", p.enforced(category)),
            );
        }
        if wanted {
            ui.colored_label(WARN, "A movement wants this changed.");
        }
        if let Some(day) = p.phasing.get(&category) {
            note(
                ui,
                format!("Softened: full benefits from {}.", short_date(*day)),
            );
        }
    })
}
/// How far a law passed in this campaign is obeyed, and what can be done about it.
fn enforcement(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    r: &Rollout,
    category: LawCategory,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    theme::card(ui, |ui| {
        let reasons = world.enforcement_reasons(me, category);
        let tail = world
            .rollout_months(me, category)
            .map_or(String::new(), |m| {
                format!(" · settles in {}", span(m as u32 * 30))
            });
        theme::meter(
            ui,
            r.level as f32 / 100.0,
            grade(r.level, 35, 60),
            &format!("Obeyed in {}% of the country{tail}", r.level),
        )
        .on_hover_ui(|ui| {
            why(ui, "Enforcement", r.level, &reasons, true);
            note(
                ui,
                format!(
                    "Where the new law is not obeyed, people still follow the old one: {}.",
                    r.old.label()
                ),
            );
        });
        ui.horizontal_wrapped(|ui| {
            for c in &r.clauses {
                let text = match c {
                    BillClause::Exempt(k) => format!("Exempt: {}", world.group_name(me, *k)),
                    _ => c.label().into(),
                };
                chip(ui, "file_text", &text, INFO);
            }
            if let Some(day) = r.until {
                chip(
                    ui,
                    "hourglass",
                    &format!("Lapses {}", short_date(day)),
                    WARN,
                );
            }
        });
        let mut tools = vec![(
            LawOrder::Enforce { category },
            "Send inspectors",
            "magnifying_glass_plus",
        )];
        if r.until.is_some() {
            tools.push((LawOrder::Renew { category }, "Make it permanent", "seal"));
        }
        let columns = action_columns(ui);
        grid(ui, &tools, columns, |ui, (o, label, icon)| {
            outcome =
                order_button(ui, content, world, order(o.clone()), label, icon).or(outcome.take());
        });
    });
    outcome
}
/// One alternative: name, the groups it wins and loses, and the odds or the lock.
fn law_tile(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    d: &StatuteDefinition,
    chosen: bool,
) -> Response {
    let me = &world.player;
    let current = p.has(d.law);
    let open = p.law_open(d.law);
    let (rect, response) = row(ui, 54.0, d.law.label(), chosen || current);
    let painter = ui.painter();
    let right = rect.right() - 10.0;
    let edge = if current {
        painter
            .text(
                Pos2::new(right, rect.top() + 17.0),
                Align2::RIGHT_CENTER,
                "In force",
                bold(13.0),
                BRASS_BRIGHT,
            )
            .left()
    } else if open.is_err() {
        glyph(
            painter,
            Pos2::new(right - 7.0, rect.top() + 17.0),
            "lock",
            14.0,
            MUTED,
        );
        right - 20.0
    } else {
        let chance = world.law_outlook(me, d.law).chance;
        painter
            .text(
                Pos2::new(right, rect.top() + 17.0),
                Align2::RIGHT_CENTER,
                format!("{chance}%"),
                bold(16.0),
                grade(chance, 35, 60),
            )
            .left()
    };
    line(
        painter,
        Pos2::new(rect.left() + 12.0, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        d.law.label(),
        bold(14.0),
        if open.is_ok() || current {
            PARCHMENT
        } else {
            MUTED
        },
        edge - rect.left() - 22.0,
    );
    if current {
        line(
            painter,
            Pos2::new(rect.left() + 12.0, rect.top() + 38.0),
            Align2::LEFT_CENTER,
            d.text,
            body(12.5),
            MUTED,
            rect.width() - 24.0,
        );
    } else {
        // Winners then losers, strongest feeling first.
        let mut x = rect.left() + 20.0;
        let mut leanings = world.law_leanings(me, d.law);
        leanings.sort_by_key(|l| (-l.lean, std::cmp::Reverse(l.clout)));
        for (sign, name, color) in [(1, "thumbs_up", GOOD), (-1, "thumbs_down", BAD)] {
            let side: Vec<_> = leanings
                .iter()
                .filter(|l| l.lean.signum() == sign)
                .collect();
            if side.is_empty() {
                continue;
            }
            glyph(painter, Pos2::new(x, rect.top() + 38.0), name, 12.0, color);
            x += 18.0;
            for l in side {
                let size = if l.lean.abs() >= 2 { 9.5 } else { 8.0 };
                let at = Pos2::new(x, rect.top() + 38.0);
                painter.circle_filled(
                    at,
                    size,
                    color.gamma_multiply(if l.lean.abs() >= 2 { 0.55 } else { 0.25 }),
                );
                glyph(painter, at, group_icon(l.group), size + 2.0, PARCHMENT);
                x += 21.0;
            }
            x += 8.0;
        }
        let net: i32 = world
            .law_change(me, d.law)
            .iter()
            .filter(|e| e.kind == EffectKind::Income)
            .map(|e| e.amount)
            .sum();
        if net != 0 && right - x > 74.0 {
            line(
                painter,
                Pos2::new(right, rect.top() + 38.0),
                Align2::RIGHT_CENTER,
                &format!("{:+.2}% of GDP", net as f32 / 100.0).replace('-', "−"),
                bold(12.5),
                sign_color(i64::from(net)),
                right - x,
            );
        }
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(
            RichText::new(d.law.label())
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, d.text);
        for (kind, amount) in d.effects {
            let e = effect(*kind, *amount);
            ui.label(
                RichText::new(world.effect_text(content, me, &e))
                    .font(bold(13.5))
                    .color(effect_color(&e)),
            );
        }
        if let Err(reason) = open
            && !current
        {
            ui.colored_label(WARN, reason);
        }
    })
}
fn law_details(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    me: &CountryId,
    p: &Polity,
    d: &StatuteDefinition,
) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        note(ui, d.text);
        supporters(ui, world, d.law);
        let old = p.law(d.category).definition();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            for e in &world.law_change(me, d.law) {
                chip(
                    ui,
                    effect_icon(e.kind),
                    &world.effect_text(content, me, e),
                    effect_color(e),
                );
            }
            for (value, name, label) in [
                (d.legitimacy - old.legitimacy, "scales", "legitimacy"),
                (d.order - old.order, "eye", "control"),
            ] {
                if value != 0 {
                    chip(
                        ui,
                        name,
                        &format!("{} {label}", theme::signed(i64::from(value))),
                        sign_color(i64::from(value)),
                    );
                }
            }
            if p.programme
                .is_some_and(|k| k.definition().laws.contains(&d.law))
            {
                chip(ui, "star", "Part of your programme", BRASS);
            }
        });
        for t in d.law.ties() {
            tie_row(ui, p, t);
        }
        match p.law_open(d.law) {
            Err(_) => reform_path(ui, world, me, d.law),
            Ok(()) => {
                let ahead = world.law_outlook(me, d.law);
                stations(ui, p, &ahead);
            }
        }
        let propose = act(PoliticsOrder::Propose {
            law: d.law,
            decree: false,
        });
        outcome = prime_order_button(ui, content, world, propose, "Propose this law", "gavel")
            .or(outcome.take());
        let elected = p.regime.competitive();
        if d.category != LawCategory::Rule && (!elected || p.emergency() || p.executive_orders()) {
            let decree = act(PoliticsOrder::Propose {
                law: d.law,
                decree: true,
            });
            let label = if elected && !p.emergency() {
                "Sign an executive order"
            } else {
                "Rule by decree"
            };
            outcome =
                order_button(ui, content, world, decree, label, "signature").or(outcome.take());
        }
    });
    outcome
}
/// Every stage ahead of a proposal with its odds, as a row of small gauges.
fn stations(ui: &mut Ui, polity: &Polity, ahead: &Outlook) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 50.0), Sense::hover());
    let p = ui.painter();
    let step = rect.width() / ahead.stages.len().max(1) as f32;
    for (i, (s, chance)) in ahead.stages.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(rect.left() + step * i as f32 + 2.0, rect.top()),
            Vec2::new(step - 4.0, 50.0),
        );
        p.rect_filled(cell, 1.0, INK);
        let weak = toothless(polity, s);
        let color = weak.map_or(grade(*chance, 35, 60), |_| MUTED);
        glyph(
            p,
            Pos2::new(cell.center().x, cell.top() + 14.0),
            stage_icon(s.kind),
            15.0,
            color,
        );
        line(
            p,
            Pos2::new(cell.center().x, cell.top() + 33.0),
            Align2::CENTER_CENTER,
            &weak.map_or_else(|| format!("{chance}%"), str::to_owned),
            bold(12.5),
            color,
            step - 6.0,
        );
        bar(
            p,
            Rect::from_min_max(
                Pos2::new(cell.left() + 5.0, cell.bottom() - 7.0),
                Pos2::new(cell.right() - 5.0, cell.bottom() - 4.0),
            ),
            *chance as f32 / 100.0,
            color,
        );
    }
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(
            RichText::new(format!("{}% to become law", ahead.chance))
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        for (s, chance) in &ahead.stages {
            ui.label(
                RichText::new(format!("{}: {chance}%", s.name))
                    .font(body(14.0))
                    .color(PARCHMENT),
            );
        }
        note(
            ui,
            "Today's odds, before deals, amendments and favours. A bill survives two stalls or one lost vote.",
        );
    });
}
fn reform_path(ui: &mut Ui, world: &World, me: &CountryId, law: Statute) {
    ui.label(RichText::new("The way there").font(bold(13.5)).color(BRASS));
    match world.reform_path(me, law) {
        Err(reason) => note(ui, reason),
        Ok(path) => {
            for (i, step) in path.iter().enumerate() {
                let last = i + 1 == path.len();
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
                let p = ui.painter();
                let c = rect.left_center() + Vec2::new(14.0, 0.0);
                if !last {
                    p.vline(c.x, c.y..=c.y + 28.0, Stroke::new(2.0_f32, LINE));
                }
                p.circle_filled(c, 10.0, if last { BRASS } else { RAISED });
                p.text(
                    c,
                    Align2::CENTER_CENTER,
                    i + 1,
                    bold(12.0),
                    if last { theme::ON_ACCENT } else { PARCHMENT },
                );
                line(
                    p,
                    rect.left_center() + Vec2::new(32.0, 0.0),
                    Align2::LEFT_CENTER,
                    step.label(),
                    bold(13.5),
                    PARCHMENT,
                    rect.width() - 36.0,
                );
                response.on_hover_text(format!(
                    "{}: {}",
                    step.category().label(),
                    step.definition().text
                ));
            }
        }
    }
}
fn tie_row(ui: &mut Ui, p: &Polity, t: &Tie) {
    let live = t.others.iter().any(|o| p.has(*o));
    let (name, color, ok) = match t.kind {
        TieKind::Needs => ("lock", INFO, live),
        TieKind::RulesOut => ("prohibit", BAD, !live),
        TieKind::Strengthens => ("caret_double_up", GOOD, live),
    };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 25.0), Sense::hover());
    let painter = ui.painter();
    glyph(
        painter,
        rect.left_center() + Vec2::new(10.0, 0.0),
        name,
        13.0,
        color,
    );
    let mark = rect.right_center() - Vec2::new(10.0, 0.0);
    if ok {
        glyph(painter, mark, "check", 13.0, GOOD);
    } else if t.kind != TieKind::Strengthens {
        glyph(painter, mark, "close", 13.0, BAD);
    }
    let text = match t.kind {
        TieKind::Needs => format!("{} needs {}", t.law.label(), any_of(t.others)),
        TieKind::RulesOut => format!("{} rules out {}", t.law.label(), any_of(t.others)),
        TieKind::Strengthens => format!("{} works better with {}", t.law.label(), any_of(t.others)),
    };
    line(
        painter,
        rect.left_center() + Vec2::new(24.0, 0.0),
        Align2::LEFT_CENTER,
        &text,
        body(13.0),
        if p.has(t.law) { PARCHMENT } else { MUTED },
        rect.width() - 46.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(300.0);
        ui.label(RichText::new(text.as_str()).font(bold(14.0)).color(PARCHMENT));
        note(ui, t.why);
        note(
            ui,
            match t.kind {
                TieKind::Needs => "Without it the law cannot be proposed, and one already in force is obeyed 25% less.",
                TieKind::RulesOut => "The two can never be in force together.",
                TieKind::Strengthens => "Each helper in force adds 8% to enforcement.",
            },
        );
    });
}
fn programmes(ui: &mut Ui, content: &Content, world: &World, p: &Polity) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    note(
        ui,
        "Sets of laws that are worth more together. The bonus lasts while every law of the set stands.",
    );
    let elected = p.regime.competitive();
    for k in LawProgramme::ALL {
        let d = k.definition();
        let done = p.programmes_done.contains(k);
        let current = p.programme == Some(*k);
        if d.elected.is_some_and(|e| e != elected) && !done {
            continue;
        }
        theme::card(ui, |ui| {
            let color = if p.programme_active(*k) {
                GOOD
            } else if current {
                BRASS_BRIGHT
            } else {
                BRASS
            };
            title(ui, programme_icon(*k), k.label(), color);
            note(ui, d.text);
            let columns = ((ui.available_width() / 170.0) as usize).clamp(1, 4);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(4.0);
                grid(ui, d.laws, columns, |ui, law| {
                    let have = p.has(*law);
                    let level = p.enforced(law.category());
                    let (rect, response) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
                    let painter = ui.painter();
                    painter.rect_filled(rect, 1.0, INK);
                    let (name, color) = match (have, level >= 40) {
                        (true, true) => ("check_circle", GOOD),
                        (true, false) => ("hourglass", WARN),
                        _ => (category_icon(law.category()), MUTED),
                    };
                    glyph(
                        painter,
                        rect.left_center() + Vec2::new(13.0, 0.0),
                        name,
                        14.0,
                        color,
                    );
                    line(
                        painter,
                        rect.left_center() + Vec2::new(26.0, 0.0),
                        Align2::LEFT_CENTER,
                        law.label(),
                        bold(12.5),
                        if have { PARCHMENT } else { MUTED },
                        rect.width() - 30.0,
                    );
                    response.on_hover_text(match p.law_open(*law) {
                        _ if have => format!("In force and obeyed in {level}% of the country."),
                        Ok(()) => law.definition().text.into(),
                        Err(reason) => reason,
                    });
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(5.0);
                for (kind, amount) in d.bonus {
                    let e = effect(*kind, *amount);
                    chip(
                        ui,
                        effect_icon(*kind),
                        &world.effect_text(content, me, &e),
                        effect_color(&e),
                    );
                }
                if done {
                    let (text, color) = if p.programme_active(*k) {
                        ("Completed and working", GOOD)
                    } else {
                        ("Completed, but undone since", WARN)
                    };
                    chip(ui, "trophy", text, color);
                }
            });
            if done {
                return;
            }
            outcome = if current {
                order_button(
                    ui,
                    content,
                    world,
                    order(LawOrder::Programme { programme: None }),
                    "Drop the programme",
                    "close",
                )
            } else {
                order_button(
                    ui,
                    content,
                    world,
                    order(LawOrder::Programme {
                        programme: Some(*k),
                    }),
                    "Make it your programme",
                    "flag_banner",
                )
            }
            .or(outcome.take());
        });
    }
    outcome
}
fn division_row(ui: &mut Ui, d: &Division) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, ROW);
    let color = if d.passed { GOOD } else { BAD };
    let votes = p.text(
        rect.right_center() - Vec2::new(9.0, 0.0),
        Align2::RIGHT_CENTER,
        format!("{} to {}", d.yes, d.no),
        bold(13.5),
        color,
    );
    let room = votes.left() - rect.left() - 18.0;
    line(
        p,
        rect.left_top() + Vec2::new(10.0, 11.0),
        Align2::LEFT_CENTER,
        d.law.label(),
        bold(13.0),
        PARCHMENT,
        room,
    );
    line(
        p,
        rect.left_top() + Vec2::new(10.0, 25.0),
        Align2::LEFT_CENTER,
        &format!("{} · {}", short_date(d.day), d.body),
        body(12.0),
        MUTED,
        room,
    );
    response.on_hover_text(format!("{} votes were needed.", d.need));
}
