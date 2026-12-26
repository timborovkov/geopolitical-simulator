//! The guided first campaign: one sentence at a time beside the real controls.
//!
//! A step ends when the player has done the thing, in whatever way they liked. The
//! guide never takes the pointer, stops the clock or gives an order by itself.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Map,
    Numbers,
    Focus,
    Envoy,
    Law,
    Build,
    Research,
    Deal,
    Clock,
    Letter,
    Power,
    Trouble,
    Farewell,
}
impl Step {
    pub const ALL: [Self; 13] = [
        Self::Map,
        Self::Numbers,
        Self::Focus,
        Self::Envoy,
        Self::Law,
        Self::Build,
        Self::Research,
        Self::Deal,
        Self::Clock,
        Self::Letter,
        Self::Power,
        Self::Trouble,
        Self::Farewell,
    ];
    /// Written to the progress file.
    fn key(self) -> &'static str {
        match self {
            Self::Map => "map",
            Self::Numbers => "numbers",
            Self::Focus => "agenda",
            Self::Envoy => "envoy",
            Self::Law => "law",
            Self::Build => "build",
            Self::Research => "research",
            Self::Deal => "deal",
            Self::Clock => "clock",
            Self::Letter => "letter",
            Self::Power => "power",
            Self::Trouble => "trouble",
            Self::Farewell => "farewell",
        }
    }
    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|step| step.key() == key)
    }
    fn place(self) -> usize {
        self as usize
    }
    fn next(self) -> Option<Self> {
        Self::ALL.get(self.place() + 1).copied()
    }
    /// Orders given before the guide got here count as done.
    fn task(self) -> Option<Task> {
        Some(match self {
            Self::Focus => Task::Focus,
            Self::Envoy => Task::Envoy,
            Self::Law => Task::Law,
            Self::Build => Task::Build,
            Self::Research => Task::Research,
            Self::Deal => Task::Deal,
            Self::Letter => Task::Letter,
            _ => return None,
        })
    }
    /// Ministry in which the step happens.
    fn tab(self) -> Option<Tab> {
        Some(match self {
            Self::Focus => Tab::Agendas,
            Self::Envoy => Tab::Influence,
            Self::Law | Self::Power => Tab::Factions,
            Self::Build => Tab::Industry,
            Self::Research => Tab::Research,
            Self::Deal => Tab::Diplomacy,
            _ => return None,
        })
    }
}

/// What one step says and where it leads in the present state.
#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub title: String,
    pub text: String,
    /// Label and destination of the "take me there" button.
    pub go: Option<(String, Go)>,
    /// The first of these on screen is framed.
    pub spots: Vec<Spot>,
}
fn elected(world: &World) -> bool {
    world
        .politics_of(&world.player)
        .is_some_and(|p| p.regime.competitive())
}
/// None when the step makes no sense today, such as a law while a bill is pending.
pub fn lesson(step: Step, content: &Content, world: &World, keys: &str) -> Option<Lesson> {
    let me = &world.player;
    let plain = |title: &str, text: String, spots: Vec<Spot>| Lesson {
        title: title.into(),
        text,
        go: None,
        spots,
    };
    let led = |title: &str, text: String, label: String, go: Go, spots: Vec<Spot>| Lesson {
        title: title.into(),
        text,
        go: Some((label, go)),
        spots,
    };
    Some(match step {
        Step::Map => plain(
            "Look around",
            "Drag the map to move it and scroll to zoom in until the provinces show. Then click a country to see where it stands.".into(),
            vec![],
        ),
        Step::Numbers => plain(
            "Read your numbers",
            "Rest the pointer on your free cash. Every number up here tells you what it is made of.".into(),
            vec![Spot::Readout("coins".into())],
        ),
        Step::Focus => {
            let focus = suggest::focus(content, world)?;
            led(
                "Choose a national focus",
                format!(
                    "Your government follows one step of its national plan at a time. {} is a good first one.",
                    focus.name
                ),
                "Open the focus tree".into(),
                Go::Focus(focus.id),
                vec![Spot::Order(Task::Focus), Spot::Ministry(Tab::Agendas)],
            )
        }
        Step::Envoy => {
            let idle = world.envoy_slots(content, me)
                > world.strategy.as_ref()?.nations.get(me)?.envoys.len() as i32;
            let suggest::Posting { code, follows } =
                suggest::posting(content, world).filter(|_| idle)?;
            let name = grand::name_of(content, &code);
            led(
                "Send an envoy",
                match follows {
                    Some(months) => format!(
                        "Envoys win smaller states over, week by week. {name} could follow your lead in about {}.",
                        if months <= 1 { "a month".into() } else { format!("{months} months") }
                    ),
                    None => format!(
                        "Envoys build influence, week by week. {name} is a good place to begin."
                    ),
                },
                format!("Go to {name}"),
                Go::Posting(code),
                vec![Spot::Order(Task::Envoy), Spot::Ministry(Tab::Influence)],
            )
        }
        Step::Law => {
            let (law, odds) = suggest::law(content, world)?;
            let who = if elected(world) {
                "Parties and interest groups"
            } else {
                "The groups around the leadership"
            };
            led(
                "Propose a law",
                format!(
                    "{who} decide whether a law gets through. {} has a {odds}% chance.",
                    law.label()
                ),
                "Show me this law".into(),
                Go::Law(law),
                vec![
                    Spot::Order(Task::Law),
                    Spot::Choice("Laws".into()),
                    Spot::Ministry(Tab::Factions),
                ],
            )
        }
        Step::Build => {
            let (good, plan) = suggest::factory(content, world)?;
            led(
                "Build something",
                format!(
                    "New works bring jobs, goods and tax. {} costs {} and brings about {} a year.",
                    good.label(),
                    theme::money(plan.cost),
                    theme::money(plan.gain)
                ),
                "Open industry".into(),
                Go::Open(Tab::Industry),
                vec![
                    Spot::Order(Task::Build),
                    Spot::Choice("Build".into()),
                    Spot::Ministry(Tab::Industry),
                ],
            )
        }
        Step::Research => {
            let tech = suggest::study(content, world)?;
            led(
                "Start research",
                format!(
                    "Your laboratories work on what you choose. {} is quick and useful.",
                    tech.name
                ),
                "Open research".into(),
                Go::Open(Tab::Research),
                vec![
                    Spot::Order(Task::Research),
                    Spot::Choice("Laboratories".into()),
                    Spot::Ministry(Tab::Research),
                ],
            )
        }
        Step::Deal => {
            let found = [
                (sim_core::Pact::Trade, "a trade agreement"),
                (sim_core::Pact::Nonaggression, "a promise not to attack"),
            ]
            .into_iter()
            .find_map(|(pact, words)| {
                let (other, _) = suggest::partner(content, world, pact)?;
                Some((other, words))
            });
            let spots = vec![Spot::Order(Task::Deal), Spot::Ministry(Tab::Diplomacy)];
            if let Some((other, words)) = found {
                let name = grand::name_of(content, &other.0);
                led(
                    "Sign a deal",
                    format!(
                        "{name} would accept {words} today. A tick on the button means yes."
                    ),
                    format!("Go to {name}"),
                    Go::Country(other),
                    spots,
                )
            } else {
                led(
                    "Sign a deal",
                    "No power would sign with you today. Open the ones who like you best, and hover an offer to see what holds them back.".into(),
                    "Open diplomacy".into(),
                    Go::Open(Tab::Diplomacy),
                    spots,
                )
            }
        }
        Step::Clock => plain(
            "Let time run",
            format!("{keys} starts and stops the clock, and 1 to 5 set the speed. Let a few days pass."),
            vec![Spot::Clock],
        ),
        Step::Letter => {
            let state = world.strategy.as_ref()?;
            let waiting = !(state.decisions.is_empty()
                && state.proposals.is_empty()
                && state.statecraft.offers.is_empty());
            let text = "Sooner or later a letter stops the clock. Hover an answer to see what it does, then choose.";
            if waiting {
                led(
                    "Answer a letter",
                    text.into(),
                    "Open the letter".into(),
                    Go::Alert(AlertTarget::Decisions),
                    vec![Spot::Alerts],
                )
            } else {
                plain(
                    "Answer a letter",
                    format!("{text} Let time run until one comes."),
                    vec![Spot::Clock],
                )
            }
        }
        Step::Power => {
            let polity = world.politics_of(me)?;
            let text = if elected(world) {
                match suggest::next_vote(polity) {
                    Some(day) => format!(
                        "Voters decide whether you stay. The next election is on {}, so watch your approval.",
                        theme::long_date(day)
                    ),
                    None => "Voters decide whether you stay, so watch your approval.".into(),
                }
            } else {
                format!(
                    "Nobody votes you out here. Your inner circle can: its loyalty is {} of 100 and must stay above 35.",
                    polity.loyalty
                )
            };
            led(
                "Stay in power",
                text,
                "Open politics".into(),
                Go::Open(Tab::Factions),
                vec![Spot::Ministry(Tab::Factions)],
            )
        }
        Step::Trouble => {
            let first = grand::alerts::alerts(content, world).into_iter().next();
            let text = "Flags under the top bar warn you of trouble, and the red ones cannot wait. Click one to deal with it.";
            match first {
                Some(alert) => led(
                    "React to trouble",
                    text.into(),
                    alert.title,
                    Go::Alert(alert.target),
                    vec![Spot::Alerts],
                ),
                None => plain("React to trouble", text.into(), vec![]),
            }
        }
        Step::Farewell => plain(
            "The country is yours",
            "From now on, \"What now?\" lists the most useful next steps. The Guide explains every word, and there is no rush.".into(),
            vec![Spot::Ministry(Tab::Guide)],
        ),
    })
}

#[derive(Default)]
pub struct Tour {
    /// Step and state the cached lesson belongs to.
    key: Option<(Step, u32, usize)>,
    lesson: Option<Lesson>,
    /// Step the fields below were noted for.
    since: Option<Step>,
    from_day: u32,
    from_country: Option<CountryId>,
    from_tab: Option<Tab>,
    /// Since when the pointer has rested on a number, and whether that was enough.
    reading: Option<f64>,
    read: bool,
    /// "Done" shown above the next card until this time.
    praise: Option<(f64, &'static str)>,
    height: f32,
}

/// A pulsing brass frame with a pointer, drawn over the panels but never in the way.
fn frame(ctx: &egui::Context, target: Rect, pointer: bool) {
    let screen = ctx.content_rect();
    let time = ctx.input(|i| i.time);
    let pulse = (0.5 + 0.5 * (time * 3.2).sin()) as f32;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        Id::new("tour_frame"),
    ));
    let rect = target
        .expand(3.0 + 2.0 * pulse)
        .intersect(screen.shrink(1.0));
    for (grow, width, color) in [
        (3.0, 5.0_f32, BRASS.gamma_multiply(0.18 + 0.22 * pulse)),
        (0.0, 2.0, BRASS_BRIGHT),
    ] {
        painter.rect_stroke(
            rect.expand(grow),
            1.0,
            Stroke::new(width, color),
            egui::StrokeKind::Outside,
        );
    }
    // The pointer would only cover the neighbours of a wide button or a number.
    if !pointer || (150.0..400.0).contains(&target.width()) || rect.top() < 30.0 {
        ctx.request_repaint_after(Duration::from_millis(33));
        return;
    }
    // The pointer stands on whichever side has room.
    let reach = 13.0 + 5.0 * pulse;
    let (tip, out) = if rect.right() + 40.0 < screen.right() {
        (rect.right_center(), vec2(1.0, 0.0))
    } else if rect.bottom() + 40.0 < screen.bottom() {
        (rect.center_bottom(), vec2(0.0, 1.0))
    } else {
        (rect.left_center(), vec2(-1.0, 0.0))
    };
    let tip = tip + out * reach;
    let side = vec2(-out.y, out.x) * 9.0;
    painter.add(egui::Shape::convex_polygon(
        vec![tip, tip + out * 14.0 + side, tip + out * 14.0 - side],
        BRASS_BRIGHT,
        Stroke::new(1.0_f32, material::SEAM),
    ));
    ctx.request_repaint_after(Duration::from_millis(33));
}

impl GameApp {
    pub(crate) fn tour_start(&mut self, from_beginning: bool) {
        let saved = &mut self.guidance.saved;
        if from_beginning || saved.step.is_none() {
            saved.step = Some(Step::Map.key().into());
        }
        saved.running = true;
        saved.finished = false;
        self.guidance.tour = Tour::default();
    }
    fn tour_step(&self) -> Step {
        let key = self.guidance.saved.step.as_deref();
        key.and_then(Step::from_key).unwrap_or(Step::Map)
    }
    fn tour_go_on(&mut self) {
        let saved = &mut self.guidance.saved;
        let step = saved.step.as_deref().and_then(Step::from_key);
        match step.unwrap_or(Step::Map).next() {
            Some(next) => saved.step = Some(next.key().into()),
            None => {
                saved.running = false;
                saved.finished = true;
                saved.step = None;
            }
        }
    }
    fn tour_done(&mut self, ctx: &egui::Context, step: Step, marks: &[(Spot, Rect)]) -> bool {
        let Some(world) = &self.world else {
            return false;
        };
        let day = world.day.units();
        let tour = &mut self.guidance.tour;
        if tour.since != Some(step) {
            *tour = Tour {
                since: Some(step),
                from_day: day,
                from_country: Some(self.selected.clone()),
                from_tab: Some(self.tab),
                praise: tour.praise,
                height: tour.height,
                ..Default::default()
            };
        }
        if let Some(task) = step.task() {
            return suggest::ever(world, task);
        }
        match step {
            Step::Map => {
                // Powers and smaller states open in different places.
                tour.from_country.as_ref() != Some(&self.selected)
                    || (self.tab == Tab::Influence
                        && self.shell.minor.is_some()
                        && tour.from_tab != Some(Tab::Influence))
            }
            Step::Numbers => {
                let over = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|at| {
                    marks
                        .iter()
                        .any(|(spot, rect)| matches!(spot, Spot::Readout(_)) && rect.contains(at))
                });
                let now = ctx.input(|i| i.time);
                if over {
                    // A second is enough to read a line, and the player reads on at will.
                    let from = *tour.reading.get_or_insert(now);
                    tour.read |= now - from > 1.0;
                } else {
                    tour.reading = None;
                }
                tour.read && !over
            }
            Step::Clock => day >= tour.from_day + 3,
            Step::Power => self.tab == Tab::Factions && tour.from_tab != Some(Tab::Factions),
            Step::Trouble => {
                self.tab != Tab::Overview && tour.from_tab.is_some_and(|from| from != self.tab)
            }
            _ => false,
        }
    }
    /// Where the card of a running tour stands.
    pub(crate) fn tour_rect(&self, ctx: &egui::Context) -> Option<Rect> {
        let strategic = self.world.as_ref().is_some_and(|w| w.strategy.is_some());
        if !strategic || !self.guidance.saved.running {
            return None;
        }
        let slot = self.guide_slot(ctx)?;
        let height = self.guidance.tour.height.clamp(80.0, slot.height());
        Some(Rect::from_min_size(slot.min, vec2(slot.width(), height)))
    }
    pub(super) fn tour_card(&mut self, ctx: &egui::Context, marks: &[(Spot, Rect)]) {
        let now = ctx.input(|i| i.time);
        let mut step = self.tour_step();
        if self.tour_done(ctx, step, marks) {
            self.guidance.tour.praise = Some((now + 6.0, "Well done."));
            self.tour_go_on();
            step = self.tour_step();
        }
        // Steps that make no sense today are passed over.
        let keys = self.preferences.active.pause.name().to_owned();
        let lesson = loop {
            let Some(world) = &self.world else {
                return;
            };
            let key = (step, world.day.units(), world.journal.len());
            // Advice that shifts with every passing day would be unreadable.
            let stale = self
                .guidance
                .tour
                .key
                .is_none_or(|(s, day, len)| s != step || len != key.2 || key.1 >= day + 10);
            if stale {
                self.guidance.tour.lesson = lesson(step, &self.content, world, &keys);
                self.guidance.tour.key = Some(key);
            }
            if let Some(lesson) = &self.guidance.tour.lesson {
                break lesson.clone();
            }
            self.tour_go_on();
            step = self.tour_step();
        };
        let Some(slot) = self.guide_slot(ctx) else {
            return;
        };
        // A panel that is already open needs no pointer to its sign.
        let open = step.tab() == Some(self.tab);
        let spot = lesson
            .spots
            .iter()
            .filter(|spot| !(open && matches!(spot, Spot::Ministry(_))))
            .find_map(|spot| marks.iter().find(|(found, _)| found == spot));
        if let Some((_, rect)) = spot {
            // Beside an open page the pointer would stand on its text.
            let beside_page = rect.width() < 60.0 && self.tab != Tab::Overview;
            frame(ctx, *rect, !beside_page);
        }
        let ordering = spot.is_some_and(|(spot, _)| matches!(spot, Spot::Order(_)));
        let height = self.guidance.tour.height.clamp(80.0, slot.height());
        let rect = Rect::from_min_size(slot.min, vec2(slot.width(), height));
        let mut go = None;
        let (mut next, mut end) = (false, false);
        let praise = self
            .guidance
            .tour
            .praise
            .filter(|(until, _)| *until > now)
            .map(|(_, text)| text);
        let last = step.next().is_none();
        let used = board(ctx, "tour", rect, ("compass", &lesson.title), |ui| {
            ui.spacing_mut().item_spacing.y = 7.0;
            // Progress as a divided strip along the foot, clear of any title.
            let count = Step::ALL.len();
            let share = (rect.width() - 20.0) / count as f32;
            for index in 0..count {
                let left = rect.left() + 10.0 + index as f32 * share;
                let color = if index <= step.place() {
                    BRASS_BRIGHT
                } else {
                    BRASS.gamma_multiply(0.3)
                };
                ui.painter().hline(
                    left..=left + share - 3.0,
                    rect.bottom() - 5.0,
                    Stroke::new(2.0_f32, color),
                );
            }
            if let Some(praise) = praise {
                ui.horizontal(|ui| {
                    ui.label(theme::icon_text("check_circle", 15.0, theme::GOOD));
                    ui.label(
                        RichText::new(praise)
                            .font(theme::bold(13.5))
                            .color(theme::GOOD),
                    );
                });
            }
            ui.add(
                egui::Label::new(
                    RichText::new(&lesson.text)
                        .font(theme::body(14.5))
                        .color(PARCHMENT),
                )
                .wrap(),
            );
            if ordering {
                ui.label(
                    RichText::new("Press the framed button. Hover it first to see the price.")
                        .font(theme::body(13.0))
                        .color(BRASS),
                );
            }
            if let Some((label, target)) = &lesson.go
                && !ordering
                && theme::primary_button_sized(ui, true, label, ui.available_width()).clicked()
            {
                go = Some(target.clone());
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let label = if last { "Start governing" } else { "Next" };
                if material::text_button(ui, true, label, 13.0).clicked() {
                    next = true;
                }
                if !last
                    && material::text_button(ui, true, "End the tour", 13.0)
                        .on_hover_text("You can pick it up again from the Guide.")
                        .clicked()
                {
                    end = true;
                }
            });
            ui.add_space(4.0);
        });
        if (used - self.guidance.tour.height).abs() > 0.5 {
            self.guidance.tour.height = used;
            ctx.request_repaint();
        }
        if next {
            self.guidance.tour.praise = None;
            self.tour_go_on();
        } else if end {
            self.guidance.saved.running = false;
        } else if let Some(go) = go {
            self.follow(ctx, go);
        }
    }

    /// The start of the Guide page: the tour, the keys and what to do now.
    pub(crate) fn guide_intro(&mut self, ui: &mut egui::Ui) {
        use screens::kit::*;
        if self.world.as_ref().is_some_and(|w| w.strategy.is_some()) {
            let saved = &self.guidance.saved;
            let (title, text, labels): (_, _, &[&str]) = if saved.running {
                (
                    "The guided tour is running",
                    "Its card stands on the map, under the row of flags.",
                    &["End the tour"],
                )
            } else if saved.step.is_some() && !saved.finished {
                (
                    "Pick up the guided tour",
                    "It waits where you left it. Things you have done since then count.",
                    &["Go on", "Start again"],
                )
            } else {
                (
                    "Guided tour",
                    "Thirteen short steps on the real screens, from reading the map to handling trouble. You can leave at any time.",
                    &["Show me around"],
                )
            };
            match (
                saved.running,
                advice(ui, BRASS, "compass", title, text, labels),
            ) {
                (true, Some(0)) => self.guidance.saved.running = false,
                (false, Some(index)) => {
                    self.tour_start(index == 1);
                    self.tab = Tab::Overview;
                }
                _ => {}
            }
        }
        Drawer::new("Keys")
            .icon("list")
            .show(ui, |ui| self.key_list(ui));
    }
    fn key_list(&self, ui: &mut egui::Ui) {
        let keys = &self.preferences.active;
        let mut rows: Vec<(String, String)> = vec![
            (keys.pause.name().into(), "Start or stop the clock".into()),
            ("1 to 5".into(), "Speed of the clock".into()),
            (
                keys.next_event.name().into(),
                "Run to the next important event".into(),
            ),
            (keys.save.name().into(), "Save".into()),
            (keys.load.name().into(), "Load the current save file".into()),
            (
                "F1".into(),
                "Settings, where you can change these keys".into(),
            ),
            (
                "Esc".into(),
                "Close the open panel and stop the clock".into(),
            ),
            (
                "Alt + Left / Right".into(),
                "Back and forward through the screens you visited".into(),
            ),
        ];
        rows.extend(self.ministry_keys());
        egui::Grid::new("key_list")
            .num_columns(2)
            .spacing([18.0, 5.0])
            .show(ui, |ui| {
                for (key, what) in rows {
                    shell::key_cap(ui, &key);
                    ui.label(RichText::new(what).color(PARCHMENT));
                    ui.end_row();
                }
            });
    }
}
