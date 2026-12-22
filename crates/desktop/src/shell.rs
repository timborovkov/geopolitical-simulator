//! The frame around the map: resource bar, clock, ministry rail, docked panel,
//! outliner and notices. Panels float over one continuous world map.
use super::*;
use egui::{Align, Align2, Area, Id, Layout, Order, Pos2, Rect, Sense, pos2, vec2};
use theme::{BAD, BRASS, BRASS_BRIGHT, GOOD, LINE, MUTED, PARCHMENT, WARN};

/// Days per step and pause between steps for speeds one to five.
pub const SPEEDS: [(u32, u64); 5] = [(1, 600), (1, 260), (1, 110), (3, 90), (10, 60)];
pub const TOP: f32 = 56.0;
const PANEL_WIDTH: f32 = 636.0;
/// Gap between floating panels and the edges of the map.
const GAP: f32 = 10.0;
const OUTLINER_WIDTH: f32 = 276.0;

pub struct Shell {
    pub saves: Option<Vec<menu::SaveEntry>>,
    pub browse_saves: bool,
    pub ambition: sim_core::Ambition,
    pub difficulty: sim_core::Difficulty,
    /// Speed restored when the clock is resumed.
    pub resume: u32,
    pub outliner: bool,
    /// Headlines already shown this session, by day and text.
    pub announced: std::collections::BTreeSet<(u32, String)>,
    /// Next panel frame starts at the top.
    pub reset_scroll: bool,
    pub outliner_height: f32,
    /// An event stopped a running clock; it resumes once every card is dealt with.
    pub interrupted: bool,
    /// A strategic order given mid-step waits for the day to settle.
    pub queued: Option<sim_core::StrategyAction>,
    news_open: bool,
    /// Atlas code to glide to on the next map frame.
    pub focus: Option<String>,
    pub nation: grand::power::Nation,
    pub agendas: grand::agendas::Agendas,
    pub diplomacy: grand::diplomacy::Diplomacy,
    pub regional: grand::regional::Regional,
    pub politics: grand::politics::Politics,
    pub industry: grand::industry::Industry,
    pub research: grand::research::Research,
    pub council: grand::council::Council,
    /// Regional state shown in the Influence panel.
    pub minor: Option<String>,
    /// Strongest first; refreshed twice a month.
    pub ranking: Vec<CountryId>,
    pub ranking_key: Option<(u64, CountryId, u32)>,
    toast: String,
    toast_since: f64,
    shown_tab: Option<Tab>,
    shown_since: f64,
}
impl Default for Shell {
    fn default() -> Self {
        Self {
            saves: None,
            browse_saves: false,
            ambition: sim_core::Ambition::Prosperity,
            difficulty: sim_core::Difficulty::Standard,
            resume: 1,
            outliner: true,
            announced: Default::default(),
            reset_scroll: false,
            outliner_height: 60.0,
            interrupted: false,
            queued: None,
            news_open: false,
            focus: None,
            nation: Default::default(),
            agendas: Default::default(),
            diplomacy: Default::default(),
            regional: Default::default(),
            politics: Default::default(),
            industry: Default::default(),
            research: Default::default(),
            council: Default::default(),
            minor: None,
            ranking: Vec::new(),
            ranking_key: None,
            toast: String::new(),
            toast_since: 0.0,
            shown_tab: None,
            shown_since: 0.0,
        }
    }
}

/// A figure in the top bar: icon in its hue, value, small change beside it.
fn resource(
    ui: &mut egui::Ui,
    icon: (&str, Color32),
    value: String,
    change: Option<(String, Color32)>,
    color: Color32,
) -> egui::Response {
    let value = ui.painter().layout_no_wrap(value, theme::bold(15.0), color);
    let change =
        change.map(|(text, color)| ui.painter().layout_no_wrap(text, theme::bold(11.0), color));
    let width = 34.0 + value.size().x + change.as_ref().map_or(0.0, |c| c.size().x + 6.0) + 11.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let hot = response.hovered() || response.has_focus();
    let p = ui.painter();
    theme::tile(p, rect, 10.0);
    if hot {
        p.rect(
            rect,
            10.0,
            icon.1.gamma_multiply(0.14),
            Stroke::new(1.0_f32, icon.1.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
    }
    p.text(
        pos2(rect.left() + 18.0, rect.center().y),
        Align2::CENTER_CENTER,
        theme::icon(icon.0),
        theme::icon_font(17.0),
        icon.1,
    );
    let mut left = rect.left() + 34.0;
    let y = rect.center().y - value.size().y / 2.0;
    let baseline = y + value.size().y;
    let wide = value.size().x;
    p.galley(pos2(left, y), value, color);
    if let Some(change) = change {
        left += wide + 6.0;
        p.galley(pos2(left, baseline - change.size().y - 1.0), change, color);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn bar_button(ui: &mut egui::Ui, icon: &str, size: f32, lit: bool, hint: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, hint));
    let hot = response.hovered() || response.has_focus();
    let p = ui.painter();
    if lit {
        theme::rounded(p, rect, size * 0.32, BRASS, theme::EMBER);
    } else if hot {
        p.rect_filled(rect, size * 0.32, theme::RAISED_HOVER);
    } else {
        p.rect_filled(rect, size * 0.32, Color32::from_white_alpha(12));
    }
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        theme::icon(icon),
        theme::icon_font(size * 0.5),
        if lit {
            theme::ON_ACCENT
        } else if hot {
            Color32::WHITE
        } else {
            PARCHMENT
        },
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(hint)
        .clicked()
}
/// Areas of government, in the order they appear in the sidebar.
const AREAS: [(&str, Color32, &[Tab]); 6] = [
    ("", PARCHMENT, &[Tab::Overview]),
    (
        "Nation",
        theme::NATION,
        &[Tab::Country, Tab::Standing, Tab::Agendas],
    ),
    (
        "Home affairs",
        theme::POLITICS,
        &[Tab::Politics, Tab::Factions, Tab::Policies, Tab::Society],
    ),
    (
        "Economy",
        theme::ECONOMY,
        &[Tab::Treasury, Tab::Industry, Tab::Research],
    ),
    (
        "Abroad",
        theme::DIPLOMACY,
        &[Tab::Diplomacy, Tab::Influence, Tab::Council, Tab::Military],
    ),
    (
        "Records",
        MUTED,
        &[Tab::Chronicle, Tab::Analysis, Tab::Guide],
    ),
];
fn tab_color(tab: Tab) -> Color32 {
    match tab {
        Tab::Military => theme::MILITARY,
        Tab::Research => theme::SCIENCE,
        _ => AREAS
            .iter()
            .find(|area| area.2.contains(&tab))
            .map_or(BRASS, |area| area.1),
    }
}
/// Panel title for a tab; the world map has none.
pub fn tab_title(tab: Tab) -> &'static str {
    match tab {
        Tab::Overview => "World",
        Tab::Country => "Country",
        Tab::Standing => "Standing",
        Tab::Agendas => "Agendas",
        Tab::Policies => "Policies",
        Tab::Treasury => "Treasury",
        Tab::Society => "Society",
        Tab::Politics => "Government",
        Tab::Diplomacy => "Diplomacy",
        Tab::Influence => "Influence",
        Tab::Military => "Military",
        Tab::Factions => "Politics",
        Tab::Industry => "Industry",
        Tab::Research => "Research",
        Tab::Council => "World council",
        Tab::Chronicle => "Chronicle",
        Tab::Analysis => "Analysis",
        Tab::Guide => "Guide",
        Tab::Settings => "Settings",
        Tab::Inspector => "Developer inspector",
    }
}
fn tab_icon(tab: Tab) -> &'static str {
    match tab {
        Tab::Overview => "map",
        Tab::Country => "house",
        Tab::Standing => "trophy",
        Tab::Agendas => "target",
        Tab::Policies => "scroll",
        Tab::Treasury => "coins",
        Tab::Society => "people",
        Tab::Politics => "bank",
        Tab::Diplomacy => "handshake",
        Tab::Influence => "globe",
        Tab::Military => "shield",
        Tab::Factions => "megaphone",
        Tab::Industry => "factory",
        Tab::Research => "flask",
        Tab::Council => "gavel",
        Tab::Chronicle => "newspaper",
        Tab::Analysis => "chart",
        Tab::Guide => "question",
        Tab::Settings => "gear",
        Tab::Inspector => "eye",
    }
}

impl Shell {
    /// Panel choices and headlines belong to one campaign.
    pub fn forget_campaign(&mut self) {
        self.nation = Default::default();
        self.agendas = Default::default();
        self.diplomacy = Default::default();
        self.regional = Default::default();
        self.politics = Default::default();
        self.industry = Default::default();
        self.research = Default::default();
        self.council = Default::default();
        self.minor = None;
        self.announced.clear();
        self.ranking.clear();
        self.ranking_key = Default::default();
        self.interrupted = false;
        self.queued = None;
    }
}

/// A fixed region over the map in the same layer. Later widgets in a layer win
/// the pointer, so the ground also shields the map from clicks, drags and wheel.
pub(crate) fn ground(
    ctx: &egui::Context,
    id: &str,
    rect: Rect,
    content: impl FnOnce(&mut egui::Ui),
) {
    let mut ui = egui::Ui::new(
        ctx.clone(),
        Id::new(id),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(rect),
    );
    // Room for the soft shadow around the panel.
    ui.set_clip_rect(rect.expand(40.0));
    ui.interact(rect, Id::new((id, "ground")), Sense::click_and_drag());
    content(&mut ui);
}

impl GameApp {
    pub(crate) fn resume_clock(&mut self) {
        self.shell.interrupted = false;
        self.speed = self.shell.resume.clamp(1, 5);
        self.last_tick = Instant::now();
    }
    pub(crate) fn set_speed(&mut self, speed: u32) {
        self.shell.resume = speed.clamp(1, 5);
        self.resume_clock();
    }
    pub(crate) fn tick(&mut self) {
        if self.speed == 0 || self.pending.is_some() {
            return;
        }
        let (days, wait) = SPEEDS[(self.speed.clamp(1, 5) - 1) as usize];
        if self.last_tick.elapsed() >= Duration::from_millis(wait) {
            self.last_tick = Instant::now();
            self.advance(DaySpan::new(days));
        }
    }

    pub(crate) fn resource_bar_if_active(&mut self, ctx: &egui::Context) {
        if self.world.is_none() {
            return;
        }
        egui::TopBottomPanel::top("command_bar")
            .exact_height(TOP)
            .frame(egui::Frame::new())
            .show_separator_line(false)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                theme::wash(
                    ui.painter(),
                    rect,
                    Color32::from_rgb(24, 30, 41),
                    Color32::from_rgb(13, 17, 24),
                );
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    Stroke::new(1.0_f32, Color32::from_white_alpha(22)),
                );
                let inner = rect.shrink2(vec2(12.0, 8.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        self.clock(ui);
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            self.resources(ui);
                        });
                    });
                });
            });
    }

    fn resources(&mut self, ui: &mut egui::Ui) {
        let Some(world) = &self.world else {
            return;
        };
        let player = world.player.clone();
        let definition = self.content.country(&player).expect("player definition");
        let c = world.player_country();
        let roomy = ui.available_width() > 700.0;
        let mut open = None;
        if theme::flag(ui, &player.0, 32.0)
            .on_hover_text("Open your country")
            .clicked()
        {
            open = Some(Tab::Country);
        }
        if ui.available_width() > 520.0 {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(3.0);
                ui.label(
                    RichText::new(&definition.name)
                        .font(theme::display(15.5))
                        .color(BRASS_BRIGHT),
                );
                // A generated government's long name must not push the date off the bar.
                ui.set_max_width(if roomy { 240.0 } else { 140.0 });
                ui.add(
                    egui::Label::new(
                        RichText::new(&c.executive)
                            .font(theme::body(12.0))
                            .color(theme::MUTED),
                    )
                    .truncate(),
                );
            });
            ui.add_space(6.0);
        }
        let report = &c.report;
        let started = world.day.units() > self.content.start_day().map_or(0, CampaignDay::units);
        let flow = world.average_daily_balance(&self.content);
        let cash = c.available_cash().0;
        let response = resource(
            ui,
            ("coins", theme::WARN),
            theme::money(cash),
            started.then(|| {
                (
                    format!(
                        "{}{}/day",
                        if flow > 0 { "+" } else { "" },
                        theme::money(flow)
                    ),
                    if flow < 0 { BAD } else { GOOD },
                )
            }),
            if cash <= 0 { BAD } else { PARCHMENT },
        )
        .on_hover_text(format!(
            "Free cash {}. The daily figure averages the last month and leaves out one-off costs.\nTreasury {}\nDebt {} ({}% of opening GDP)\nUnpaid bills {}",
            theme::money(cash),
            theme::money(c.accounts.treasury.0),
            theme::money(c.debt.0),
            c.debt.0 * 100 / definition.gdp.units().max(1),
            theme::money(c.arrears.0)
        ));
        if response.clicked() {
            open = Some(Tab::Treasury);
        }
        if let Some(state) = &world.strategy
            && let Some(nation) = state.nations.get(&player)
        {
            let (rate, parts) = world.influence_rate(&self.content, &player);
            let response = resource(
                ui,
                (grand::INFLUENCE_ICON, theme::SCIENCE),
                (nation.influence / 100).to_string(),
                Some((
                    format!(
                        "{}{:.1}/day",
                        if rate > 0 { "+" } else { "" },
                        rate as f32 / 100.0
                    ),
                    if rate < 0 { BAD } else { GOOD },
                )),
                PARCHMENT,
            )
            .on_hover_ui(|ui| {
                ui.strong("Influence");
                ui.label("Spent on treaties, pressure, war and other strategic orders.");
                for (label, value) in &parts {
                    ui.colored_label(
                        if *value < 0 { BAD } else { GOOD },
                        format!("{:+.2}  {label}", *value as f32 / 100.0),
                    );
                }
            });
            if response.clicked() {
                open = Some(Tab::Influence);
            }
        }
        let response = resource(
            ui,
            ("smiley", theme::POLITICS),
            format!("{}%", c.approval),
            None,
            theme::grade(c.approval, 40, 55),
        )
        .on_hover_text("Public approval");
        if response.clicked() {
            open = Some(Tab::Politics);
        }
        if started {
            let needs = report.energy_coverage.min(report.food_coverage);
            let response = resource(
                ui,
                ("heart", theme::ECONOMY),
                format!("{needs}%"),
                None,
                theme::grade(needs, 80, 92),
            )
            .on_hover_text(format!(
                "Needs met\nEnergy {}% · food {}%",
                report.energy_coverage, report.food_coverage
            ));
            if response.clicked() {
                open = Some(Tab::Society);
            }
        }
        if let Some(state) = &world.strategy
            && let Some(nation) = state.nations.get(&player)
        {
            let ranking = &self.shell.ranking;
            if ui.available_width() > 78.0 {
                let rank = ranking.iter().position(|id| *id == player);
                let response = resource(
                    ui,
                    ("trophy", theme::NATION),
                    rank.map_or("–".into(), |i| format!("#{}", i + 1)),
                    None,
                    PARCHMENT,
                )
                .on_hover_text(format!(
                    "World ranking\nPrestige {}\nWorld tension {}",
                    nation.prestige, state.tension
                ));
                if response.clicked() {
                    open = Some(Tab::Standing);
                }
            }
            if ui.available_width() > 78.0 {
                let response = resource(
                    ui,
                    ("shield", theme::MILITARY),
                    (nation.army + nation.navy + nation.air).to_string(),
                    None,
                    if state.wars.iter().any(|w| w.side(&player).is_some()) {
                        WARN
                    } else {
                        PARCHMENT
                    },
                )
                .on_hover_text(format!(
                    "Forces\nArmy {} · navy {} · air {}\nReadiness {}%",
                    nation.army, nation.navy, nation.air, nation.readiness
                ));
                if response.clicked() {
                    open = Some(Tab::Military);
                }
            }
        }
        if world.is_developer_modified() {
            ui.colored_label(WARN, "DEVELOPER-MODIFIED");
        } else if self.developer_mode {
            ui.colored_label(WARN, "Developer mode");
        }
        if let Some(tab) = open {
            self.tab = tab;
            self.selected = player;
        }
    }

    /// Right-to-left: menu, speed pips, play button, date plate.
    fn clock(&mut self, ui: &mut egui::Ui) {
        let Some(day) = self.world.as_ref().map(|w| w.day) else {
            return;
        };
        self.advance_menu(ui);
        let running = self.speed > 0 || self.pending.is_some();
        let (rect, response) = ui.allocate_exact_size(vec2(72.0, 34.0), Sense::click());
        let level = if self.speed > 0 {
            self.speed
        } else {
            self.shell.resume
        };
        let pulse = if running {
            let t = ui.input(|i| i.time) as f32;
            0.82 + 0.18 * (t * 3.2).sin()
        } else {
            1.0
        };
        for i in 0..5u32 {
            let height = 8.0 + i as f32 * 4.0;
            let left = rect.left() + i as f32 * 14.0 + 3.0;
            let bar = Rect::from_min_max(
                pos2(left, rect.bottom() - 5.0 - height),
                pos2(left + 8.0, rect.bottom() - 5.0),
            );
            let hovered = response
                .hover_pos()
                .is_some_and(|p| p.x >= bar.left() - 3.0 && p.x < bar.right() + 3.0);
            let color = if hovered {
                Color32::WHITE
            } else if i >= level {
                LINE
            } else if running {
                BRASS.gamma_multiply(if i + 1 == level { pulse } else { 1.0 })
            } else {
                MUTED
            };
            ui.painter().rect_filled(bar, 3.0, color);
        }
        let response = response.on_hover_text("Speed 1–5. Number keys work too.");
        if response.clicked()
            && let Some(p) = response.interact_pointer_pos()
        {
            self.set_speed(((p.x - rect.left()) / 14.0) as u32 + 1);
        }
        if bar_button(
            ui,
            if running { "pause" } else { "play" },
            34.0,
            running,
            if running { "Pause" } else { "Play" },
        ) {
            if running {
                self.pause();
            } else {
                self.resume_clock();
            }
        }
        let (rect, _) = ui.allocate_exact_size(vec2(158.0, 40.0), Sense::hover());
        ui.painter().text(
            pos2(rect.right() - 4.0, rect.top() + 12.0),
            Align2::RIGHT_CENTER,
            theme::long_date(day),
            theme::display(15.0),
            BRASS_BRIGHT,
        );
        let label = if self.speed > 0 {
            format!("Speed {}", self.speed)
        } else {
            self.playback_label()
        };
        let mut job = egui::text::LayoutJob::simple_singleline(
            label,
            theme::body(11.5),
            if running { GOOD } else { MUTED },
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 10.0);
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(
            pos2(rect.right() - 4.0 - galley.size().x, rect.bottom() - 17.0),
            galley,
            PARCHMENT,
        );
    }

    fn advance_menu(&mut self, ui: &mut egui::Ui) {
        persistent_menu(ui, "Advance", |ui| {
            for (days, label) in [(1, "+1 day"), (30, "+30 days")] {
                if ui
                    .add_enabled(self.pending.is_none(), egui::Button::new(label))
                    .clicked()
                {
                    self.speed = 0;
                    self.advance(DaySpan::new(days));
                    ui.close();
                }
            }
            if ui
                .add_enabled(self.pending.is_none(), egui::Button::new("Next event"))
                .clicked()
            {
                self.next_event();
                ui.close();
            }
            ui.text_edit_singleline(&mut self.target_date);
            if ui
                .add_enabled(self.pending.is_none(), egui::Button::new("Advance to date"))
                .clicked()
            {
                match parse_date(&self.target_date) {
                    Ok(day) => {
                        let current = self.world.as_ref().expect("active campaign").day;
                        if day < current {
                            self.status = "Choose a future date.".into();
                        } else {
                            self.speed = 0;
                            self.advance(DaySpan::new(day.units() - current.units()));
                        }
                    }
                    Err(e) => self.status = e,
                }
            }
        });
    }

    pub(crate) fn rail_width(&self, ctx: &egui::Context) -> f32 {
        if self.world.is_none() {
            0.0
        } else if ctx.content_rect().height() < 700.0 {
            138.0
        } else {
            162.0
        }
    }

    /// The sidebar: every screen one click away, grouped by area of government.
    pub(crate) fn rail(&mut self, ctx: &egui::Context) {
        if self.world.is_none() {
            return;
        }
        let strategic = self.content.strategy.is_some();
        let areas: Vec<(&str, Color32, Vec<Tab>)> = AREAS
            .iter()
            .map(|(name, color, tabs)| {
                let tabs = tabs.iter().copied().filter(|tab| {
                    strategic
                        || !matches!(
                            tab,
                            Tab::Standing
                                | Tab::Agendas
                                | Tab::Influence
                                | Tab::Military
                                | Tab::Factions
                                | Tab::Industry
                                | Tab::Research
                                | Tab::Council
                        )
                });
                (*name, *color, tabs.collect())
            })
            .collect();
        let rows: usize = areas.iter().map(|a| a.2.len()).sum();
        let area = ctx.available_rect();
        let room = area.height() - 2.0 * GAP - 52.0;
        // Group names give way first when the window is short.
        let named = room >= rows as f32 * 27.0 + 5.0 * 22.0;
        let gap = if named { 22.0 } else { 5.0 };
        let row = ((room - 5.0 * gap) / rows as f32).clamp(20.0, 34.0);
        let width = self.rail_width(ctx) - GAP;
        let rect = Rect::from_min_size(
            area.left_top() + vec2(GAP, GAP),
            vec2(
                width,
                (rows as f32 * row + 5.0 * gap + 52.0).min(area.height() - 2.0 * GAP),
            ),
        );
        ground(ctx, "ministry_rail", rect, |ui| {
            theme::glass(ui.painter(), rect, theme::R_PANEL);
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rect.shrink2(vec2(7.0, 8.0))),
                |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    for (index, (name, color, tabs)) in areas.into_iter().enumerate() {
                        if index > 0 {
                            let (space, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), gap),
                                Sense::hover(),
                            );
                            if named {
                                ui.painter().text(
                                    pos2(space.left() + 9.0, space.bottom() - 7.0),
                                    Align2::LEFT_CENTER,
                                    name,
                                    theme::bold(11.0),
                                    color.lerp_to_gamma(MUTED, 0.55),
                                );
                            }
                        }
                        for tab in tabs {
                            if self.rail_row(ui, tab, row) {
                                self.tab = if self.tab == tab { Tab::Overview } else { tab };
                            }
                        }
                    }
                    ui.add_space(7.0);
                    ui.horizontal(|ui| {
                        ui.add_space(4.0);
                        persistent_menu(ui, "Campaign", |ui| self.campaign_menu(ui));
                    });
                },
            );
        });
    }
    fn rail_row(&self, ui: &mut egui::Ui, tab: Tab, height: f32) -> bool {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
        let label = tab_title(tab);
        let selected = self.tab == tab;
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label)
        });
        let color = tab_color(tab);
        let hot = response.hovered() || response.has_focus();
        let lit = ui
            .ctx()
            .animate_bool_with_time(response.id.with("lit"), selected || hot, 0.12);
        let pill = rect.shrink2(vec2(0.0, 1.0));
        let p = ui.painter();
        if lit > 0.0 {
            let strength = lit * if selected { 0.26 } else { 0.10 };
            theme::rounded(
                p,
                pill,
                9.0,
                color.gamma_multiply(strength),
                color.gamma_multiply(strength * 0.55),
            );
        }
        if selected {
            p.rect_stroke(
                pill,
                9.0,
                Stroke::new(1.0_f32, color.gamma_multiply(0.45)),
                egui::StrokeKind::Inside,
            );
        }
        p.text(
            pos2(rect.left() + 17.0, rect.center().y),
            Align2::CENTER_CENTER,
            theme::icon(tab_icon(tab)),
            theme::icon_font((height * 0.54).clamp(13.0, 18.0)),
            color.lerp_to_gamma(Color32::WHITE, 0.25 * lit),
        );
        p.text(
            pos2(rect.left() + 33.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::bold((height * 0.44).clamp(11.5, 13.5)),
            PARCHMENT.lerp_to_gamma(Color32::WHITE, lit),
        );
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    }

    fn campaign_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_width(268.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        if theme::menu_row(ui, "globe", "New campaign").clicked() {
            self.open_new_campaign();
            ui.close();
        }
        if theme::menu_row(ui, "folder", "Browse saves").clicked() {
            self.pause();
            self.shell.saves = None;
            self.shell.browse_saves = true;
            ui.close();
        }
        self.campaign_file_controls(ui);
        if theme::menu_row(ui, "gear", "Settings [F1]").clicked() {
            self.pause();
            self.tab = Tab::Settings;
            ui.close();
        }
        if self.developer_mode && theme::menu_row(ui, "search", "Developer inspector").clicked() {
            self.pause();
            self.tab = Tab::Inspector;
            ui.close();
        }
        let quit = ui.add_enabled_ui(self.pending.is_none(), |ui| {
            theme::menu_row(ui, "exit", "Quit to main menu").on_hover_text("Saves first")
        });
        if quit.inner.clicked() {
            self.quit_to_menu();
            ui.close();
        }
    }
    /// The campaign closes only after its manual save succeeds.
    pub(crate) fn quit_to_menu(&mut self) {
        self.save();
        let saved = self.world.as_ref().is_some_and(|world| {
            if self.bundled_catalog {
                persistence::load_bundled(std::path::Path::new(&self.save_path))
                    .is_ok_and(|(_, stored)| stored.hash() == world.hash())
            } else {
                persistence::load(std::path::Path::new(&self.save_path), &self.content)
                    .is_ok_and(|stored| stored.hash() == world.hash())
            }
        });
        if saved {
            self.world = None;
            self.tab = Tab::Overview;
            self.shell.saves = None;
            self.navigation = navigation::History::default();
        }
    }

    /// The docked ministry panel. Its scroll position is kept per tab and country.
    pub(crate) fn docked_panel(&mut self, ctx: &egui::Context, reset_scroll: bool) {
        let menu = self.world.is_none();
        if self.tab == Tab::Overview || (menu && self.tab == Tab::Country) {
            self.shell.shown_tab = None;
            return;
        }
        let area = ctx.available_rect();
        let left = if menu {
            area.left() + (area.width() - PANEL_WIDTH - 24.0).max(8.0)
        } else {
            area.left() + self.rail_width(ctx) + GAP
        };
        let width = (PANEL_WIDTH - 2.0 * GAP).min(area.right() - left - 8.0);
        // A new screen settles in from the sidebar instead of blinking into place.
        let now = ctx.input(|i| i.time);
        if self.shell.shown_tab != Some(self.tab) {
            self.shell.shown_tab = Some(self.tab);
            self.shell.shown_since = now;
        }
        let age = if cfg!(test) {
            1.0
        } else {
            ((now - self.shell.shown_since) as f32 / 0.18).clamp(0.0, 1.0)
        };
        if age < 1.0 {
            ctx.request_repaint();
        }
        let slide = -18.0 * (1.0 - age).powi(3);
        let color = tab_color(self.tab);
        let rect = Rect::from_min_size(
            pos2(left + slide, area.top() + GAP),
            vec2(width, area.height() - 2.0 * GAP),
        );
        ground(ctx, "ministry_panel", rect, |ui| {
            ui.set_opacity(0.4 + 0.6 * age);
            theme::glass(ui.painter(), rect, theme::R_PANEL);
            let header = Rect::from_min_size(rect.min, vec2(width, 52.0));
            theme::glow(
                ui.painter(),
                Rect::from_min_max(
                    rect.min + vec2(theme::R_PANEL, 1.0),
                    pos2(rect.right() - theme::R_PANEL, rect.top() + 130.0),
                ),
                color,
                0.17,
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(header.shrink2(vec2(18.0, 8.0))),
                |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if bar_button(ui, "close", 28.0, false, "Close panel") {
                            self.tab = Tab::Overview;
                        }
                        if !menu {
                            self.history_buttons(ui);
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.label(theme::icon_text(tab_icon(self.tab), 22.0, color));
                            ui.label(
                                RichText::new(tab_title(self.tab))
                                    .font(theme::display(21.0))
                                    .color(BRASS_BRIGHT),
                            );
                        });
                    });
                },
            );
            let body = Rect::from_min_max(
                pos2(rect.left() + 16.0, header.bottom() + 2.0),
                rect.right_bottom() - vec2(8.0, 10.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                ui.set_clip_rect(body.expand(3.0).intersect(ui.clip_rect()));
                let mut scroll = egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .id_salt(("main_scroll", self.tab, self.selected.0.as_str()));
                if reset_scroll {
                    scroll = scroll.vertical_scroll_offset(0.0);
                }
                scroll.show(ui, |ui| {
                    ui.set_max_width(body.width() - 14.0);
                    self.tab_body(ui);
                    ui.add_space(20.0);
                });
            });
        });
    }
    fn history_buttons(&mut self, ui: &mut egui::Ui) {
        let free = self.new_setup.is_none() && self.recovery.is_empty();
        if ui
            .add_enabled(
                self.navigation.can_forward() && free,
                egui::Button::new("Forward").small(),
            )
            .clicked()
        {
            self.navigate_history(true);
        }
        if ui
            .add_enabled(
                self.navigation.can_back() && free,
                egui::Button::new("Back").small(),
            )
            .clicked()
        {
            self.navigate_history(false);
        }
    }

    fn tab_body(&mut self, ui: &mut egui::Ui) {
        match self.tab {
            Tab::Overview | Tab::Country => self.overview(ui),
            Tab::Policies => self.policies(ui),
            Tab::Treasury => self.treasury(ui),
            Tab::Society => self.society(ui),
            Tab::Analysis => {
                self.analysis
                    .show(ui, &self.content, self.world.as_ref(), &mut self.selected);
            }
            Tab::Politics => self.politics(ui),
            Tab::Diplomacy if self.content.strategy.is_none() => {
                if let Some(action) = self.diplomacy_panel.show(
                    ui,
                    &self.content,
                    self.world.as_ref(),
                    &self.selected,
                ) {
                    self.issue(action);
                }
            }
            Tab::Standing
            | Tab::Agendas
            | Tab::Diplomacy
            | Tab::Influence
            | Tab::Military
            | Tab::Factions
            | Tab::Industry
            | Tab::Research
            | Tab::Council => {
                self.strategy_panel(ui);
            }
            Tab::Chronicle => self.chronicle(ui),
            Tab::Guide => self.guide(ui),
            Tab::Settings => self.preferences.show(ui),
            Tab::Inspector => self.developer_inspector(ui),
        }
    }

    /// Free space for map controls and notices, right of rail and panel.
    pub(crate) fn map_window(&self, ctx: &egui::Context) -> Rect {
        let mut rect = ctx.available_rect();
        rect.min.x += self.rail_width(ctx);
        if self.tab != Tab::Overview && self.world.is_some() {
            rect.min.x += PANEL_WIDTH.min(rect.width() - 8.0);
        }
        rect
    }

    /// Bottom strip over the map: modes, search, and history while no panel is open.
    pub(crate) fn map_strip(&mut self, ctx: &egui::Context) {
        let area = self.map_window(ctx);
        if self.world.is_none() || area.width() < 480.0 {
            return;
        }
        let history = self.tab == Tab::Overview
            && (self.navigation.can_back() || self.navigation.can_forward());
        let rows = if area.width() < 1190.0 { 2.0 } else { 1.0 };
        let width = (area.width() - 20.0).min(match (rows > 1.0, history) {
            (true, _) => 640.0,
            (false, true) => 1130.0,
            (false, false) => 1000.0,
        });
        let rect = Rect::from_min_size(
            pos2(
                area.center().x - width / 2.0,
                area.bottom() - 10.0 - (rows * 40.0 + 8.0),
            ),
            vec2(width, rows * 40.0 + 8.0),
        );
        ground(ctx, "map_strip", rect, |ui| {
            theme::glass(ui.painter(), rect, 14.0);
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rect.shrink2(vec2(8.0, 7.0))),
                |ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 6.0);
                    if rows > 1.0 {
                        ui.horizontal(|ui| self.map_modes(ui));
                        ui.horizontal(|ui| {
                            self.map_tools(ui);
                            if history {
                                self.history_buttons(ui);
                            }
                        });
                    } else {
                        ui.horizontal(|ui| {
                            self.map_modes(ui);
                            self.map_tools(ui);
                            if history {
                                self.history_buttons(ui);
                            }
                        });
                    }
                },
            );
        });
    }

    /// Important news waits as a card until dismissed or read in the chronicle.
    pub(crate) fn news(&mut self, ctx: &egui::Context) {
        self.shell.news_open = false;
        if self.pending.is_some()
            || self.speed > 0
            || self.new_setup.is_some()
            || self.shell.browse_saves
        {
            return;
        }
        if self.headline(ctx) {
            self.shell.news_open = true;
            return;
        }
        let area = self.map_window(ctx);
        let area = if area.width() < 320.0 {
            ctx.available_rect()
        } else {
            area
        };
        let outliner = self
            .world
            .as_ref()
            .filter(|w| w.strategy.is_some())
            .and_then(|_| self.outliner_rect(ctx))
            .map(|mut rect| {
                rect.set_height((self.shell.outliner_height + 18.0).min(rect.height()));
                rect
            });
        if let Some(world) = &self.world
            && self.briefing.show(ctx, world, area, outliner)
        {
            self.selected = world.player.clone();
            self.tab = Tab::Chronicle;
            self.shell.reset_scroll = true;
            self.shell.interrupted = false;
        }
        self.shell.news_open = self.briefing.shown;
    }

    /// Restart a clock that an event stopped, once nothing needs an answer.
    pub(crate) fn resume_after_event(&mut self, ctx: &egui::Context) {
        if !self.shell.interrupted
            || self.shell.news_open
            || self.pending.is_some()
            || self.new_setup.is_some()
            || self.shell.browse_saves
            || !self.recovery.is_empty()
        {
            return;
        }
        let Some(world) = &self.world else {
            return;
        };
        if world.strategy.is_some() && crate::grand::decisions::blocking(ctx, &self.content, world)
        {
            return;
        }
        self.shell.interrupted = false;
        self.speed = self.shell.resume.clamp(1, 5);
        ctx.request_repaint();
    }

    /// Newest result of an order, shown briefly over the map.
    pub(crate) fn toast(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        // Routine clock messages belong to the date plate, not a notice.
        if self.status.starts_with("Advanc") {
            self.shell.toast.clear();
            return;
        }
        if self.shell.toast != self.status {
            self.shell.toast.clone_from(&self.status);
            self.shell.toast_since = now;
        }
        let shown = now - self.shell.toast_since;
        if self.shell.toast.is_empty() || shown > 7.0 {
            return;
        }
        let area = self.map_window(ctx);
        let area = if area.width() < 260.0 {
            ctx.available_rect()
        } else {
            area
        };
        let bad = self.status.starts_with("Rejected") || self.status.contains("failed");
        Area::new(Id::new("status_toast"))
            .order(Order::Foreground)
            .interactable(false)
            .fixed_pos(Pos2::new(
                area.center().x,
                area.bottom() - if area.width() < 1190.0 { 116.0 } else { 66.0 },
            ))
            .pivot(Align2::CENTER_BOTTOM)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(20, 26, 36, 246))
                    .stroke(Stroke::new(
                        1.0_f32,
                        if bad {
                            BAD
                        } else {
                            Color32::from_white_alpha(30)
                        },
                    ))
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.set_max_width((area.width() - 60.0).clamp(200.0, 560.0));
                        ui.label(RichText::new(&self.status).color(if bad {
                            BAD
                        } else {
                            PARCHMENT
                        }));
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    pub(crate) fn outliner_rect(&self, ctx: &egui::Context) -> Option<Rect> {
        let area = self.map_window(ctx);
        (self.shell.outliner && self.world.is_some() && area.width() > OUTLINER_WIDTH + 90.0).then(
            || {
                Rect::from_min_max(
                    pos2(area.right() - OUTLINER_WIDTH - 10.0, area.top() + 10.0),
                    pos2(area.right() - 10.0, area.bottom() - 70.0),
                )
            },
        )
    }
}
