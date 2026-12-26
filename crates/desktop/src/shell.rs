//! The frame around the map: emblem and resource bar, clock, ministry rail, docked
//! panel, map desk and notices. Everything is fixed to the edges of the window and
//! the map runs on underneath.
use super::*;
use egui::{Align, Align2, Area, Id, Layout, Order, Pos2, Rect, Sense, Shape, pos2, vec2};
use material::{State, Tone};
use theme::{BAD, BRASS, BRASS_BRIGHT, GOOD, MUTED, PARCHMENT, WARN};

/// Milliseconds a day lasts at speeds one to five. A year takes about 12, 7, 4.5, 2.7 and
/// 1.5 minutes: a long game is measured in evenings, and a two-month project can be watched.
pub const SPEEDS: [u64; 5] = [2000, 1200, 750, 450, 240];
/// Height of the bar along the upper edge.
pub const TOP: f32 = 44.0;
const PANEL_WIDTH: f32 = 604.0;
const OUTLINER_WIDTH: f32 = 270.0;
/// The emblem hangs below the bar and covers the head of the rail.
const EMBLEM: Vec2 = vec2(98.0, 84.0);
const RAIL: f32 = 48.0;
const RAIL_NAMED: f32 = 158.0;
const DESK_WIDTH: f32 = 316.0;
/// Title plate and margins around the outliner's list.
pub(crate) const OUTLINER_TRIM: f32 = 42.0;

pub struct Shell {
    /// News passing by beside the map.
    pub notices: notices::Stack,
    pub saves: Option<Vec<menu::SaveEntry>>,
    pub browse_saves: bool,
    /// The game menu behind Escape.
    pub pause_menu: Option<crate::pause_menu::PauseMenu>,
    pub ambition: sim_core::Ambition,
    pub difficulty: sim_core::Difficulty,
    /// Speed restored when the clock is resumed.
    pub resume: u32,
    pub outliner: bool,
    /// Ministry names beside the icons of the rail.
    pub rail_names: bool,
    /// Height of the nation card in the main menu, from last frame.
    pub card_height: f32,
    /// What the player typed to find a country in the main menu.
    pub find: String,
    /// Ministries with something to answer, from last frame's alerts.
    pub marks: Vec<(Tab, Color32)>,
    /// Headlines already shown this session, by day and text.
    pub announced: std::collections::BTreeSet<(u32, String)>,
    /// Next panel frame starts at the top.
    pub reset_scroll: bool,
    pub outliner_height: f32,
    /// An event stopped a running clock; it resumes once every card is dealt with.
    pub interrupted: bool,
    /// A strategic order given mid-step waits for the day to settle.
    pub queued: Option<sim_core::StrategyAction>,
    pub(crate) news_open: bool,
    /// Atlas code to glide to on the next map frame.
    pub focus: Option<String>,
    pub nation: grand::power::Nation,
    pub agendas: grand::agendas::Agendas,
    pub diplomacy: grand::diplomacy::Diplomacy,
    pub regional: grand::regional::Regional,
    pub politics: grand::politics::Politics,
    pub industry: grand::industry::Industry,
    pub population: grand::population::Population,
    pub provinces: grand::provinces::Provinces,
    pub finance: grand::finance::Finance,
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
            notices: Default::default(),
            saves: None,
            browse_saves: false,
            pause_menu: None,
            ambition: sim_core::Ambition::Prosperity,
            difficulty: sim_core::Difficulty::Standard,
            resume: 1,
            outliner: true,
            rail_names: false,
            card_height: 560.0,
            find: String::new(),
            marks: Vec::new(),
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
            population: Default::default(),
            provinces: Default::default(),
            finance: Default::default(),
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

/// A readout engraved in the top bar: icon in its hue, value, small change beside it.
fn resource(
    ui: &mut egui::Ui,
    icon: (&str, Color32),
    value: String,
    change: Option<(String, Color32)>,
    color: Color32,
) -> egui::Response {
    let value = ui.painter().layout_no_wrap(value, theme::bold(15.5), color);
    let change =
        change.map(|(text, color)| ui.painter().layout_no_wrap(text, theme::body(11.5), color));
    let width = 36.0 + value.size().x + change.as_ref().map_or(0.0, |c| c.size().x + 5.0) + 12.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, TOP - 3.0), Sense::click());
    let hot = response.hovered() || response.has_focus();
    let p = ui.painter();
    if hot {
        theme::wash(
            p,
            rect,
            Color32::from_white_alpha(22),
            Color32::from_white_alpha(6),
        );
        p.rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max),
            0.0,
            icon.1,
        );
    }
    // Engraved seam between two readouts: a dark cut with a lit right lip.
    let cut = rect.shrink2(vec2(0.0, 8.0));
    p.vline(
        rect.right() - 1.5,
        cut.y_range(),
        egui::Stroke::new(1.0_f32, material::SEAM),
    );
    p.vline(
        rect.right() - 0.5,
        cut.y_range(),
        egui::Stroke::new(1.0_f32, Color32::from_white_alpha(20)),
    );
    let y = rect.center().y;
    let badge = pos2(rect.left() + 19.0, y);
    p.circle_filled(badge, 11.5, icon.1.gamma_multiply(0.14));
    p.circle_stroke(
        badge,
        11.5,
        egui::Stroke::new(
            1.0_f32,
            icon.1.gamma_multiply(if hot { 0.55 } else { 0.28 }),
        ),
    );
    for (dy, ink) in [(1.0, Color32::from_black_alpha(180)), (0.0, icon.1)] {
        p.text(
            badge + vec2(0.0, dy),
            Align2::CENTER_CENTER,
            theme::icon(icon.0),
            theme::icon_font(15.0),
            ink,
        );
    }
    let mut left = rect.left() + 35.0;
    let top = y - value.size().y / 2.0;
    let baseline = top + value.size().y;
    let wide = value.size().x;
    p.galley(pos2(left, top), value, color);
    if let Some(change) = change {
        left += wide + 5.0;
        p.galley(pos2(left, baseline - change.size().y - 1.5), change, color);
    }
    guidance::mark(&response, || guidance::Spot::Readout(icon.0.to_owned()));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn bar_button(ui: &mut egui::Ui, icon: &str, size: f32, lit: bool, hint: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, hint));
    let p = ui.painter();
    let state = State::of(&response, true).on(lit);
    let (_, ink) = material::button(p, rect, Tone::Plain, state);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        theme::icon(icon),
        theme::icon_font(size * 0.52),
        ink,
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
        &[
            Tab::Politics,
            Tab::Factions,
            Tab::Population,
            Tab::Policies,
            Tab::Society,
        ],
    ),
    (
        "Economy",
        theme::ECONOMY,
        &[
            Tab::Treasury,
            Tab::Finance,
            Tab::Industry,
            Tab::Provinces,
            Tab::Research,
        ],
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
        Tab::Agendas => "Focus tree",
        Tab::Policies => "Policies",
        Tab::Treasury => "Treasury",
        Tab::Finance => "Public finance",
        Tab::Society => "Society",
        Tab::Politics => "Government",
        Tab::Diplomacy => "Diplomacy",
        Tab::Influence => "Influence",
        Tab::Military => "Military",
        Tab::Factions => "Politics",
        Tab::Industry => "Industry",
        Tab::Provinces => "Provinces",
        Tab::Population => "Population",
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
        Tab::Finance => "vault",
        Tab::Society => "people",
        Tab::Politics => "bank",
        Tab::Diplomacy => "handshake",
        Tab::Influence => "globe",
        Tab::Military => "shield",
        Tab::Factions => "megaphone",
        Tab::Industry => "factory",
        Tab::Provinces => "map_pin",
        Tab::Population => "users_four",
        Tab::Research => "flask",
        Tab::Council => "gavel",
        Tab::Chronicle => "newspaper",
        Tab::Analysis => "chart",
        Tab::Guide => "question",
        Tab::Settings => "gear",
        Tab::Inspector => "eye",
    }
}

/// One line on what a ministry is for, shown beside its icon.
fn tab_about(tab: Tab) -> &'static str {
    match tab {
        Tab::Overview => "Close the open panel and look at the map.",
        Tab::Country => "Your country at a glance, and what needs doing.",
        Tab::Standing => "World ranking, your ambition and achievements.",
        Tab::Agendas => "The national plan: choices, missions and letters.",
        Tab::Policies => "Spending, services and public programmes.",
        Tab::Treasury => "Cash, taxes, budgets and debt.",
        Tab::Finance => "Bonds, rating, currency, prices and savings.",
        Tab::Society => "Households, incomes and daily needs.",
        Tab::Politics => "Institutions, offices and how decisions pass.",
        Tab::Diplomacy => "Relations, treaties and offers.",
        Tab::Influence => "Envoys and the smaller states.",
        Tab::Military => "Wars, forces, stores and doctrine.",
        Tab::Factions => "Groups, laws and unrest.",
        Tab::Industry => "Factories, goods and trade routes.",
        Tab::Population => "Peoples, classes, work, migration, borders and pensions.",
        Tab::Provinces => "Where things stand: roads, ports, sites and local mood.",
        Tab::Research => "Technology under study and next steps.",
        Tab::Council => "Organisations, votes, crises and spies.",
        Tab::Chronicle => "Everything that has happened so far.",
        Tab::Analysis => "Tables and charts over time.",
        Tab::Guide => "How the game works.",
        Tab::Settings => "Keys, display, sound and comfort.",
        Tab::Inspector => "Developer view.",
    }
}
/// Turns the sound off and on: V for volume.
const MUTE: egui::Key = egui::Key::V;
/// Letter that opens a ministry. A key the player has given another job keeps that job.
fn tab_key(tab: Tab) -> Option<egui::Key> {
    use egui::Key;
    Some(match tab {
        Tab::Country => Key::C,
        Tab::Standing => Key::K,
        Tab::Agendas => Key::A,
        Tab::Politics => Key::G,
        Tab::Factions => Key::P,
        Tab::Policies => Key::L,
        Tab::Society => Key::S,
        Tab::Treasury => Key::T,
        Tab::Finance => Key::B,
        Tab::Industry => Key::I,
        Tab::Provinces => Key::O,
        Tab::Population => Key::W,
        Tab::Research => Key::R,
        Tab::Diplomacy => Key::D,
        Tab::Influence => Key::E,
        Tab::Council => Key::U,
        Tab::Military => Key::M,
        Tab::Chronicle => Key::J,
        Tab::Analysis => Key::Y,
        Tab::Guide => Key::H,
        Tab::Overview | Tab::Settings | Tab::Inspector => return None,
    })
}
/// Only strategic campaigns have these ministries.
fn strategic_only(tab: Tab) -> bool {
    matches!(
        tab,
        Tab::Standing
            | Tab::Agendas
            | Tab::Influence
            | Tab::Military
            | Tab::Factions
            | Tab::Finance
            | Tab::Industry
            | Tab::Population
            | Tab::Provinces
            | Tab::Research
            | Tab::Council
    )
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
        self.population = Default::default();
        self.provinces = Default::default();
        self.finance = Default::default();
        self.research = Default::default();
        self.council = Default::default();
        self.minor = None;
        self.announced.clear();
        self.notices = Default::default();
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

/// Header plate of a panel, with the ministry's sign struck into its right half.
pub(crate) fn panel_header(ui: &egui::Ui, rect: Rect, icon: &str, color: Color32) {
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    // Gold laid over slate turns brown, so national headers tint only their sign.
    let tint = if color == theme::NATION { 0.0 } else { 1.0 };
    theme::wash(
        &p,
        rect,
        material::PLATE.0.lerp_to_gamma(color, 0.10 * tint),
        material::PLATE.1.lerp_to_gamma(color, 0.03 * tint),
    );
    material::fade(
        &p,
        Rect::from_min_max(pos2(rect.center().x - 40.0, rect.top()), rect.max),
        true,
        color.gamma_multiply(0.13 * tint),
    );
    if rect.width() > 300.0 {
        p.text(
            pos2(
                rect.right() - 160.0 - rect.height() * 0.8,
                rect.center().y - 1.0,
            ),
            Align2::CENTER_CENTER,
            theme::icon(icon),
            theme::icon_font(rect.height() * 1.3),
            color.gamma_multiply(0.13),
        );
    }
    material::grained(&p, rect, 1.0);
    p.hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0_f32, Color32::from_white_alpha(40)),
    );
    material::moulding(&p, rect, rect.bottom() - 3.0);
}
/// Where the row of alert pennants starts: clear of the emblem and of any panel.
pub(crate) fn alerts_origin(ctx: &egui::Context, map: Rect) -> Pos2 {
    let emblem = ctx.content_rect().left() + EMBLEM.x;
    pos2((map.left() + 10.0).max(emblem + 10.0), map.top())
}
/// The clock hangs below the bar where the window is wide enough for it.
fn clock_size(ctx: &egui::Context) -> Vec2 {
    if ctx.content_rect().width() < 1100.0 {
        vec2(374.0, TOP - 3.0)
    } else {
        vec2(302.0, 70.0)
    }
}
/// A key as printed on a keyboard.
pub(crate) fn key_cap(ui: &mut egui::Ui, key: &str) {
    let galley = ui
        .painter()
        .layout_no_wrap(key.to_owned(), theme::bold(11.5), PARCHMENT);
    let (rect, _) = ui.allocate_exact_size(
        vec2((galley.size().x + 10.0).max(18.0), 18.0),
        Sense::hover(),
    );
    theme::tile(ui.painter(), rect, 0.0);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, PARCHMENT);
}
/// A small button in the frame that opens a menu and keeps it open while it is used.
pub(crate) fn frame_menu(ui: &mut egui::Ui, label: &str, content: impl FnOnce(&mut egui::Ui)) {
    let response = material::text_button(ui, true, label, 12.5);
    // The trigger must not keep Enter while an editor in the menu confirms input.
    if response.clicked() {
        response.surrender_focus();
    }
    egui::Popup::from_toggle_button_response(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(content);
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
        let wait = SPEEDS[(self.speed.clamp(1, 5) - 1) as usize];
        if self.last_tick.elapsed() >= Duration::from_millis(wait) {
            self.last_tick = Instant::now();
            self.advance(DaySpan::new(1));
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
                theme::wash(ui.painter(), rect, material::PLATE.0, material::BODY.1);
                material::grained(ui.painter(), rect, 1.0);
                ui.painter().hline(
                    rect.x_range(),
                    rect.top() + 0.5,
                    Stroke::new(1.0_f32, Color32::from_white_alpha(46)),
                );
                material::moulding(ui.painter(), rect, rect.bottom() - 3.0);
                let clock = clock_size(ctx).x;
                let inner = Rect::from_min_max(
                    rect.min + vec2(EMBLEM.x + 8.0, 0.0),
                    rect.max - vec2(clock + 4.0, 3.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                    ui.set_clip_rect(inner.intersect(ui.clip_rect()));
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        self.resources(ui);
                    });
                });
            });
    }
    /// Emblem and clock: the two corner pieces that hang below the bar and lie over
    /// the rail, the docked panel and the map.
    pub(crate) fn corners(&mut self, ctx: &egui::Context) {
        let Some(world) = &self.world else {
            return;
        };
        let player = world.player.clone();
        let name = self
            .content
            .country(&player)
            .map_or_else(String::new, |c| c.name.clone());
        let screen = ctx.content_rect();
        let rect = Rect::from_min_size(screen.min, EMBLEM);
        let mut open = false;
        ground(ctx, "emblem", rect, |ui| {
            let p = ui.painter();
            let waist = rect.top() + EMBLEM.y * 0.74;
            let shield = [
                rect.left_top(),
                rect.right_top(),
                pos2(rect.right(), waist),
                pos2(rect.center().x + 13.0, rect.bottom()),
                pos2(rect.center().x - 13.0, rect.bottom()),
                pos2(rect.left(), waist),
            ];
            p.add(Shape::convex_polygon(
                shield.iter().map(|p| *p + vec2(2.0, 4.0)).collect(),
                Color32::from_black_alpha(110),
                Stroke::NONE,
            ));
            let hot = ui
                .interact(rect, Id::new("emblem-flag"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_ui(|ui| {
                    guidance::explain::sheet(ui, &name, tab_about(Tab::Country), &[], &[])
                });
            hot.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Open your country")
            });
            open = hot.clicked();
            let light = if hot.hovered() { 0.10 } else { 0.0 };
            material::shaped(
                p,
                &shield,
                material::PLATE.0.lerp_to_gamma(Color32::WHITE, light),
                material::BODY.1,
                BRASS,
            );
            let flag =
                Rect::from_center_size(pos2(rect.center().x, rect.top() + 32.0), vec2(60.0, 45.0));
            p.rect_filled(flag.expand(4.0), 0.0, material::SEAM);
            p.rect_stroke(
                flag.expand(3.0),
                0.0,
                Stroke::new(1.0_f32, BRASS),
                egui::StrokeKind::Inside,
            );
            theme::paint_flag(ui.ctx(), p, flag, &player.0);
            // Silk sheen across the cloth.
            theme::wash(
                p,
                Rect::from_min_max(flag.min, pos2(flag.right(), flag.center().y)),
                Color32::from_white_alpha(38),
                Color32::TRANSPARENT,
            );
            for (x, size) in [(0.0, 9.0), (-13.0, 6.5), (13.0, 6.5)] {
                p.text(
                    pos2(rect.center().x + x, rect.bottom() - 14.0),
                    Align2::CENTER_CENTER,
                    theme::icon("star"),
                    theme::icon_font(size),
                    BRASS,
                );
            }
        });
        if open {
            self.selected = player;
            self.tab = Tab::Country;
        }
        let size = clock_size(ctx);
        let rect = Rect::from_min_max(
            pos2(screen.right() - size.x, screen.top()),
            pos2(screen.right(), screen.top() + size.y),
        );
        ground(ctx, "clock", rect, |ui| {
            if size.y > TOP {
                let shape = material::cut(rect, [0.0, 0.0, 0.0, 16.0]);
                ui.painter().add(Shape::convex_polygon(
                    shape.iter().map(|p| *p + vec2(-2.0, 4.0)).collect(),
                    Color32::from_black_alpha(110),
                    Stroke::NONE,
                ));
                material::shaped(
                    ui.painter(),
                    &shape,
                    material::PLATE.0,
                    material::BODY.1,
                    material::PLATE.0,
                );
                material::moulding(
                    ui.painter(),
                    Rect::from_min_max(pos2(rect.left() + 17.0, rect.top()), rect.max),
                    rect.bottom() - 3.0,
                );
            }
            self.clock(ui, rect);
        });
    }

    fn resources(&mut self, ui: &mut egui::Ui) {
        let Some(world) = &self.world else {
            return;
        };
        let player = world.player.clone();
        let definition = self.content.country(&player).expect("player definition");
        let c = world.player_country();
        let roomy = ui.available_width() > 800.0;
        let mut open = None;
        if ui.available_width() > 600.0 {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(3.0);
                ui.label(
                    RichText::new(&definition.name)
                        .font(theme::display(17.0))
                        .color(BRASS_BRIGHT),
                );
                // A generated government's long name must not push the date off the bar.
                ui.set_max_width(if roomy { 240.0 } else { 150.0 });
                ui.add(
                    egui::Label::new(
                        RichText::new(&c.executive)
                            .font(theme::body(11.5))
                            .color(theme::MUTED),
                    )
                    .truncate(),
                );
            });
            ui.add_space(12.0);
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
                    // Most tax has yet to come in during the first weeks.
                    match flow {
                        0.. => GOOD,
                        _ if guidance::explain::first_month(&self.content, world) => MUTED,
                        _ => BAD,
                    },
                )
            }),
            if cash <= 0 { BAD } else { PARCHMENT },
        )
        .on_hover_ui(|ui| guidance::explain::cash(ui, &self.content, world));
        if response.clicked() {
            open = Some(Tab::Treasury);
        }
        if let Some(state) = &world.strategy
            && let Some(nation) = state.nations.get(&player)
        {
            let (rate, _) = world.influence_rate(&self.content, &player);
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
            .on_hover_ui(|ui| guidance::explain::influence(ui, &self.content, world));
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
        .on_hover_ui(|ui| guidance::explain::approval(ui, &self.content, world));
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
            .on_hover_ui(|ui| guidance::explain::needs(ui, world));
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
                .on_hover_ui(|ui| guidance::explain::rank(ui, &self.content, world));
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
                .on_hover_ui(|ui| guidance::explain::forces(ui, world));
                if response.clicked() {
                    open = Some(Tab::Military);
                }
            }
        }
        if let Some((text, color)) = grand::finance::price_reading(world)
            && ui.available_width() > 78.0
        {
            let response = resource(ui, ("trend_up", theme::ECONOMY), text, None, color)
                .on_hover_ui(|ui| guidance::explain::prices(ui, &self.content, world));
            if response.clicked() {
                self.shell.finance.open_prices();
                open = Some(Tab::Finance);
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

    /// Date, speed and the clock's key, with the less used commands under them.
    fn clock(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let Some(day) = self.world.as_ref().map(|w| w.day) else {
            return;
        };
        let tall = rect.height() > TOP;
        let upper = Rect::from_min_size(
            rect.min + vec2(if tall { 16.0 } else { 6.0 }, 0.0),
            vec2(rect.width() - if tall { 24.0 } else { 10.0 }, TOP - 2.0),
        );
        guidance::mark_at(ui.ctx(), rect.shrink(4.0), || guidance::Spot::Clock);
        let running = self.speed > 0 || self.pending.is_some();
        let label = if self.speed > 0 {
            format!("Speed {}", self.speed)
        } else {
            self.playback_label()
        };
        ui.scope_builder(egui::UiBuilder::new().max_rect(upper), |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if !tall {
                    self.clock_menus(ui);
                }
                if bar_button(
                    ui,
                    if running { "pause" } else { "play" },
                    30.0,
                    running,
                    if running { "Pause" } else { "Play" },
                ) {
                    if running {
                        self.pause();
                    } else {
                        self.resume_clock();
                    }
                }
                self.speed_lamps(ui, running);
                let (date, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                let text = theme::long_date(day);
                let font = grand::shrink(ui.painter(), &text, 18.0, date.width() - 2.0);
                let anchor = if tall {
                    (date.left_center(), Align2::LEFT_CENTER)
                } else {
                    (date.right_center(), Align2::RIGHT_CENTER)
                };
                ui.painter()
                    .text(anchor.0, anchor.1, text, font, BRASS_BRIGHT);
                response.on_hover_text(&label);
            });
        });
        if !tall {
            return;
        }
        let lower = Rect::from_min_max(
            pos2(upper.left(), rect.top() + TOP - 4.0),
            pos2(upper.right(), rect.bottom() - 6.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(lower), |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                self.clock_menus(ui);
                ui.add_space(4.0);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(label)
                                .font(theme::body(12.5))
                                .color(if running { GOOD } else { MUTED }),
                        )
                        .truncate(),
                    );
                });
            });
        });
    }
    fn clock_menus(&mut self, ui: &mut egui::Ui) {
        let muted = self.preferences.active.sound.mute;
        let (icon, hint) = if muted {
            ("speaker-off", "Sound on")
        } else {
            ("speaker", "Mute")
        };
        let key = self
            .mute_key()
            .map_or_else(String::new, |k| format!(" ({})", k.name()));
        if bar_button(ui, icon, 24.0, false, &format!("{hint}{key}")) {
            self.toggle_mute();
        }
        frame_menu(ui, "Campaign", |ui| self.campaign_menu(ui));
        self.advance_menu(ui);
    }
    /// Five lamps in a sunken slot; click one to set that speed.
    fn speed_lamps(&mut self, ui: &mut egui::Ui, running: bool) {
        const STEP: f32 = 13.0;
        let (rect, response) = ui.allocate_exact_size(vec2(5.0 * STEP + 6.0, 24.0), Sense::click());
        let level = if self.speed > 0 {
            self.speed
        } else {
            self.shell.resume
        };
        let p = ui.painter();
        material::well(p, rect);
        for i in 0..5u32 {
            let left = rect.left() + 4.0 + i as f32 * STEP;
            let lamp = Rect::from_min_max(
                pos2(left, rect.top() + 4.0),
                pos2(left + STEP - 2.0, rect.bottom() - 4.0),
            );
            let hovered = response
                .hover_pos()
                .is_some_and(|p| p.x >= lamp.left() - 1.0 && p.x < lamp.right() + 1.0);
            let color = if hovered {
                BRASS_BRIGHT
            } else if i >= level {
                theme::RAISED
            } else if running {
                GOOD.lerp_to_gamma(BRASS, 0.35)
            } else {
                theme::BRASS_DIM
            };
            // Slanted like the marks on a chronometer.
            p.add(Shape::convex_polygon(
                vec![
                    lamp.left_top() + vec2(3.0, 0.0),
                    lamp.right_top() + vec2(1.0, 0.0),
                    lamp.right_bottom() - vec2(3.0, 0.0),
                    lamp.left_bottom() - vec2(1.0, 0.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, format!("Speed {level}"))
        });
        let response = response.on_hover_text("Speed 1–5. Number keys work too.\nA year takes about 12 minutes at speed 1 and a minute and a half at speed 5.");
        if response.clicked()
            && let Some(p) = response.interact_pointer_pos()
        {
            self.set_speed((((p.x - rect.left() - 3.0) / STEP) as u32 + 1).min(5));
        }
    }

    fn advance_menu(&mut self, ui: &mut egui::Ui) {
        frame_menu(ui, "Advance", |ui| {
            ui.set_width(190.0);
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
            ui.add(egui::TextEdit::singleline(&mut self.target_date).hint_text("Year-month-day"))
                .on_hover_text("Write the date as year-month-day, for example 2001-05-31.");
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

    pub(crate) fn rail_width(&self, _ctx: &egui::Context) -> f32 {
        if self.world.is_none() {
            0.0
        } else if self.shell.rail_names {
            RAIL_NAMED
        } else {
            RAIL
        }
    }
    /// Where people are followed by profession, their pages take the place of the Society page.
    fn follows_pops(&self) -> bool {
        let state = self.world.as_ref().and_then(|w| w.strategy.as_ref());
        state.is_some_and(|s| !s.economy.is_empty())
    }
    fn redirect_tab(&mut self) {
        if self.tab == Tab::Society && self.follows_pops() {
            self.tab = Tab::Population;
            self.shell.population.show_needs();
        }
    }
    fn tab_offered(&self, tab: Tab) -> bool {
        (self.content.strategy.is_some() || !strategic_only(tab))
            && (tab != Tab::Society || !self.follows_pops())
    }
    /// The key as printed in tooltips; nothing if the player uses it for something else.
    fn tab_letter(&self, tab: Tab) -> Option<egui::Key> {
        let keys = &self.preferences.active;
        tab_key(tab)
            .filter(|key| ![keys.pause, keys.save, keys.load, keys.next_event].contains(key))
    }
    /// Letters in use, for the list of keys.
    pub(crate) fn ministry_keys(&self) -> Vec<(String, String)> {
        AREAS
            .iter()
            .flat_map(|area| area.2)
            .filter(|tab| self.tab_offered(**tab))
            .filter_map(|tab| Some((self.tab_letter(*tab)?.name().into(), tab_title(*tab).into())))
            .collect()
    }
    fn mute_key(&self) -> Option<egui::Key> {
        let keys = &self.preferences.active;
        let taken = [keys.pause, keys.save, keys.load, keys.next_event].contains(&MUTE);
        (!taken).then_some(MUTE)
    }
    /// Opens a ministry, or closes it when it is already open. Pages about a government
    /// show your own, even when the map last showed another country.
    fn open_ministry(&mut self, tab: Tab) {
        let own = matches!(
            tab,
            Tab::Country
                | Tab::Politics
                | Tab::Policies
                | Tab::Society
                | Tab::Chronicle
                | Tab::Treasury
                | Tab::Guide
        );
        let player = self.world.as_ref().map(|world| world.player.clone());
        let elsewhere = own && player.as_ref().is_some_and(|p| *p != self.selected);
        if let Some(player) = player.filter(|_| elsewhere) {
            self.selected = player;
        }
        self.tab = if self.tab == tab && !elsewhere {
            Tab::Overview
        } else {
            tab
        };
    }
    /// Letters open their ministry, and close it when it is already open.
    pub(crate) fn tab_shortcuts(&mut self, ctx: &egui::Context) {
        if let Some(key) = self.mute_key()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key))
        {
            self.toggle_mute();
        }
        for tab in AREAS.iter().flat_map(|area| area.2) {
            if self.tab_offered(*tab)
                && let Some(key) = self.tab_letter(*tab)
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key))
            {
                self.open_ministry(*tab);
            }
        }
    }

    /// The rail: every ministry one click away, grouped by area of government.
    pub(crate) fn rail(&mut self, ctx: &egui::Context) {
        if self.world.is_none() {
            return;
        }
        let areas: Vec<(Color32, Vec<Tab>)> = AREAS
            .iter()
            .map(|(_, color, tabs)| {
                let tabs = tabs.iter().copied().filter(|tab| self.tab_offered(*tab));
                (*color, tabs.collect())
            })
            .collect();
        let rows: usize = areas.iter().map(|a| a.1.len()).sum();
        let area = ctx.available_rect();
        let rect = Rect::from_min_size(area.min, vec2(self.rail_width(ctx), area.height()));
        // Under the emblem, above the switch at the foot.
        let head = EMBLEM.y - TOP + 4.0;
        let foot = 28.0;
        let gap = if area.height() < 620.0 { 5.0 } else { 11.0 };
        let row = ((area.height() - head - foot - 5.0 * gap) / rows as f32).clamp(18.0, 40.0);
        ground(ctx, "ministry_rail", rect, |ui| {
            let p = ui.painter();
            material::cast(p, rect);
            theme::wash(p, rect, material::PLATE.1, material::BODY.1);
            material::grained(p, rect, 1.0);
            material::fade(
                p,
                Rect::from_min_max(pos2(rect.right() - 12.0, rect.top()), rect.max),
                true,
                Color32::from_black_alpha(90),
            );
            p.vline(
                rect.right() - 0.5,
                rect.y_range(),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(148, 163, 184, 42)),
            );
            let inner = Rect::from_min_max(
                rect.min + vec2(0.0, head),
                pos2(rect.right() - 3.0, rect.bottom() - foot),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (index, (color, tabs)) in areas.into_iter().enumerate() {
                    if index > 0 {
                        let (space, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), gap), Sense::hover());
                        let y = space.center().y.round();
                        let line = space.shrink2(vec2(9.0, 0.0)).x_range();
                        ui.painter()
                            .hline(line, y - 0.5, Stroke::new(1.0_f32, material::SEAM));
                        ui.painter().hline(
                            line,
                            y + 0.5,
                            Stroke::new(1.0_f32, color.gamma_multiply(0.45)),
                        );
                    }
                    for tab in tabs {
                        if self.rail_row(ui, tab, row) {
                            self.open_ministry(tab);
                        }
                    }
                }
            });
            let switch = Rect::from_min_max(
                pos2(rect.left(), rect.bottom() - foot),
                pos2(rect.right() - 3.0, rect.bottom()),
            );
            let named = self.shell.rail_names;
            let response = ui.interact(switch, Id::new("rail-names"), Sense::click());
            let hint = if named { "Icons only" } else { "Show names" };
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, hint));
            let hot = response.hovered() || response.has_focus();
            ui.painter().text(
                switch.center(),
                Align2::CENTER_CENTER,
                theme::icon(if named { "caret_left" } else { "caret_right" }),
                theme::icon_font(13.0),
                if hot { BRASS_BRIGHT } else { MUTED },
            );
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(hint)
                .clicked()
            {
                self.shell.rail_names = !named;
            }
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
        guidance::mark(&response, || guidance::Spot::Ministry(tab));
        let color = tab_color(tab);
        let hot = response.hovered() || response.has_focus();
        let lit = ui
            .ctx()
            .animate_bool_with_time(response.id.with("lit"), selected || hot, 0.10);
        let p = ui.painter();
        if selected {
            // The open ministry is pressed in with a subtle domain tint and glowing left bar.
            theme::wash(
                p,
                rect,
                color.lerp_to_gamma(theme::PANEL, 0.78),
                color.lerp_to_gamma(theme::INK, 0.84),
            );
            material::grained(p, rect, 0.25);
            for (y, ink) in [
                (rect.top() + 0.5, material::SEAM),
                (rect.bottom() - 0.5, color.gamma_multiply(0.5)),
            ] {
                p.hline(rect.x_range(), y, Stroke::new(1.0_f32, ink));
            }
            p.rect_filled(
                Rect::from_min_size(rect.min, vec2(3.5, rect.height())),
                0.0,
                color,
            );
        } else if lit > 0.0 {
            p.rect_filled(rect, 0.0, color.gamma_multiply(lit * 0.14));
        }
        let at = pos2(rect.left() + (RAIL - 3.0) / 2.0 + 1.0, rect.center().y);
        let ink = color
            .lerp_to_gamma(MUTED, 0.45)
            .lerp_to_gamma(BRASS_BRIGHT, lit);
        let size = (height * 0.58).clamp(13.0, 20.0);
        for (dy, ink) in [(1.0, Color32::from_black_alpha(200)), (0.0, ink)] {
            p.text(
                at + vec2(0.0, dy),
                Align2::CENTER_CENTER,
                theme::icon(tab_icon(tab)),
                theme::icon_font(size),
                ink,
            );
        }
        if self.shell.rail_names {
            p.text(
                pos2(rect.left() + RAIL - 4.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                theme::bold((height * 0.5).clamp(11.5, 13.5)),
                PARCHMENT.lerp_to_gamma(BRASS_BRIGHT, lit),
            );
        }
        // A pennant marks a ministry that needs an answer.
        if let Some((_, color)) = self.shell.marks.iter().find(|(t, _)| *t == tab) {
            let tip = pos2(at.x + 13.0, at.y - size * 0.5);
            p.add(Shape::convex_polygon(
                vec![
                    tip + vec2(0.0, -4.5),
                    tip + vec2(4.5, 0.0),
                    tip + vec2(0.0, 4.5),
                    tip + vec2(-4.5, 0.0),
                ],
                *color,
                Stroke::new(1.0_f32, material::SEAM),
            ));
        }
        if response.hovered() {
            let key = if tab == Tab::Overview {
                Some("Esc")
            } else {
                self.tab_letter(tab).map(egui::Key::name)
            };
            let mut tip = egui::Tooltip::always_open(
                ui.ctx().clone(),
                ui.layer_id(),
                Id::new("rail-tip"),
                rect,
            )
            .gap(6.0);
            tip.popup = tip.popup.align(egui::RectAlign::RIGHT);
            tip.show(|ui| {
                ui.set_max_width(250.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(label)
                            .font(theme::display(17.0))
                            .color(BRASS_BRIGHT),
                    );
                    if let Some(key) = key {
                        key_cap(ui, key);
                    }
                });
                ui.add(egui::Label::new(RichText::new(tab_about(tab)).color(MUTED)).wrap());
            });
        }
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
    /// The docked ministry panel. Its scroll position is kept per tab and country.
    pub(crate) fn docked_panel(&mut self, ctx: &egui::Context, reset_scroll: bool) {
        self.redirect_tab();
        let menu = self.world.is_none();
        if self.tab == Tab::Overview || (menu && self.tab == Tab::Country) {
            self.shell.shown_tab = None;
            return;
        }
        let area = ctx.available_rect();
        let left = if menu {
            (area.right() - PANEL_WIDTH).max(area.left() + 8.0)
        } else {
            area.left() + self.rail_width(ctx)
        };
        let width = PANEL_WIDTH.min(area.right() - left);
        // A new screen settles in from the sidebar instead of blinking into place.
        let now = ctx.input(|i| i.time);
        if self.shell.shown_tab != Some(self.tab) {
            self.shell.shown_tab = Some(self.tab);
            self.shell.shown_since = now;
        }
        let age = if cfg!(test) {
            1.0
        } else {
            ((now - self.shell.shown_since) as f32 / 0.14).clamp(0.0, 1.0)
        };
        if age < 1.0 {
            ctx.request_repaint();
        }
        let slide = -14.0 * (1.0 - age).powi(3);
        let color = tab_color(self.tab);
        let rect = Rect::from_min_size(pos2(left + slide, area.top()), vec2(width, area.height()));
        let indent = if menu {
            16.0
        } else {
            (EMBLEM.x - self.rail_width(ctx)).max(0.0) + 12.0
        };
        ground(ctx, "ministry_panel", rect, |ui| {
            // It slides out from under the rail.
            let mut open = rect.expand(30.0);
            open.min.x = left;
            ui.set_clip_rect(open.intersect(ui.clip_rect()));
            theme::glass(ui.painter(), rect, theme::R_PANEL);
            let header = Rect::from_min_size(rect.min, vec2(width, 48.0));
            panel_header(
                ui,
                header.shrink2(vec2(1.0, 1.0)),
                tab_icon(self.tab),
                color,
            );
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(Rect::from_min_max(
                    header.min + vec2(indent, 6.0),
                    header.max - vec2(10.0, 8.0),
                )),
                |ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if bar_button(ui, "close", 24.0, false, "Close panel") {
                            self.tab = Tab::Overview;
                        }
                        if !menu {
                            self.history_buttons(ui);
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.label(theme::icon_text(tab_icon(self.tab), 21.0, color));
                            ui.label(
                                RichText::new(tab_title(self.tab))
                                    .font(theme::display(25.0))
                                    .color(BRASS_BRIGHT),
                            );
                        });
                    });
                },
            );
            let body = Rect::from_min_max(
                pos2(rect.left() + 14.0, header.bottom() + 6.0),
                rect.right_bottom() - vec2(5.0, 4.0),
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
                    ui.set_max_width(body.width() - 15.0);
                    self.tab_body(ui);
                    ui.add_space(20.0);
                });
            });
        });
    }
    fn history_buttons(&mut self, ui: &mut egui::Ui) {
        let free = self.new_setup.is_none() && self.recovery.is_empty();
        let forward = self.navigation.can_forward() && free;
        if material::text_button(ui, forward, "Forward", 12.5).clicked() {
            self.navigate_history(true);
        }
        // A page inside the ministry of industry goes back to its own list first.
        let inside = self.tab == Tab::Industry && self.shell.industry.inside();
        let back = (self.navigation.can_back() || inside) && free;
        if material::text_button(ui, back, "Back", 12.5).clicked() {
            if inside {
                self.shell.industry.leave();
            } else {
                self.navigate_history(false);
            }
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
            | Tab::Finance
            | Tab::Industry
            | Tab::Population
            | Tab::Provinces
            | Tab::Research
            | Tab::Council => {
                self.strategy_panel(ui);
            }
            Tab::Chronicle => self.chronicle(ui),
            Tab::Guide => self.guide(ui),
            Tab::Settings => self.preferences.show(ui, self.audio.started()),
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

    /// Where the map desk stands: the lower right corner, with the small world map
    /// while the window is tall enough for it.
    pub(crate) fn desk_rect(&self, ctx: &egui::Context) -> Option<(Rect, bool)> {
        let area = self.map_window(ctx);
        if self.world.is_none() || area.width() < DESK_WIDTH + 20.0 {
            return None;
        }
        let chart = area.height() > 640.0 && self.map.has_miniature();
        let history = if self.tab == Tab::Overview { 26.0 } else { 0.0 };
        let height = 107.0
            + history
            + if chart {
                map::MINIATURE_HEIGHT + 5.0
            } else {
                0.0
            };
        let size = vec2(DESK_WIDTH, height);
        Some((Rect::from_min_size(area.max - size, size), chart))
    }

    /// Map desk: small world map, modes, search, and history while no panel is open.
    pub(crate) fn map_strip(&mut self, ctx: &egui::Context) {
        let Some((rect, chart)) = self.desk_rect(ctx) else {
            return;
        };
        let history = self.tab == Tab::Overview;
        ground(ctx, "map_strip", rect, |ui| {
            theme::glass(ui.painter(), rect, 0.0);
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rect.shrink2(vec2(8.0, 8.0))),
                |ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 5.0);
                    if chart {
                        self.map.miniature(ui);
                    }
                    self.map_modes(ui);
                    self.map_tools(ui);
                    if history {
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            self.history_buttons(ui);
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
        let mut area = if area.width() < 320.0 {
            ctx.available_rect()
        } else {
            area
        };
        // Below the guided tour where the two would meet.
        if let Some(tour) = self.tour_rect(ctx)
            && tour.right() + 10.0 > area.center().x - 240.0
        {
            area.min.y = area.min.y.max(tour.bottom() + 10.0 - 58.0);
        }
        let outliner = self
            .world
            .as_ref()
            .filter(|w| w.strategy.is_some())
            .and_then(|_| self.outliner_rect(ctx))
            .map(|mut rect| {
                rect.set_height((self.shell.outliner_height + OUTLINER_TRIM).min(rect.height()));
                rect
            });
        if let Some(world) = &self.world
            && self.briefing.show(
                ctx,
                &self.content,
                world,
                self.guidance.saved.stops,
                area,
                outliner,
            )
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
        let mut area = self.map_window(ctx);
        if let Some((desk, _)) = self.desk_rect(ctx)
            && desk.left() - area.left() > 320.0
        {
            area.max.x = desk.left();
        }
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
                // Clear of the row of flags in the main menu.
                area.bottom() - if self.world.is_some() { 26.0 } else { 110.0 },
            ))
            .pivot(Align2::CENTER_BOTTOM)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .stroke(Stroke::new(
                        1.0_f32,
                        if bad { BAD } else { theme::BRASS_DIM },
                    ))
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.set_max_width((area.width() - 60.0).clamp(200.0, 560.0));
                        ui.label(
                            RichText::new(crate::screens::kit::plain_rules(&self.status))
                                .color(if bad { BAD } else { PARCHMENT }),
                        );
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    pub(crate) fn outliner_rect(&self, ctx: &egui::Context) -> Option<Rect> {
        let area = self.map_window(ctx);
        let top = ctx.content_rect().top() + clock_size(ctx).y.max(TOP) + 8.0;
        let bottom = self
            .desk_rect(ctx)
            .map_or(area.bottom(), |(desk, _)| desk.top())
            - 8.0;
        (self.shell.outliner && self.world.is_some() && area.width() > OUTLINER_WIDTH + 90.0).then(
            || {
                Rect::from_min_max(
                    pos2(area.right() - OUTLINER_WIDTH, top),
                    pos2(area.right(), bottom.max(top + 80.0)),
                )
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_people_themselves_take_the_place_of_the_society_page() {
        let content = Content::grand_strategy_bundled().unwrap();
        let ctx = egui::Context::default();
        let prefs = crate::settings::Preferences::default();
        let mut app = GameApp::from_context(&ctx, content.clone(), prefs);
        assert!(app.tab_offered(Tab::Society));
        let world = World::new(&content, CountryId("ITA".into()), 2000).unwrap();
        app.world = Some(world);
        assert!(!app.tab_offered(Tab::Society) && app.tab_offered(Tab::Population));
        // Links from advice and the glossary still lead somewhere.
        app.tab = Tab::Society;
        app.redirect_tab();
        assert!(app.tab == Tab::Population);
    }
    #[test]
    fn every_ministry_has_its_own_letter() {
        let tabs = [
            Tab::Country,
            Tab::Standing,
            Tab::Agendas,
            Tab::Politics,
            Tab::Factions,
            Tab::Policies,
            Tab::Society,
            Tab::Treasury,
            Tab::Finance,
            Tab::Industry,
            Tab::Provinces,
            Tab::Population,
            Tab::Research,
            Tab::Diplomacy,
            Tab::Influence,
            Tab::Council,
            Tab::Military,
            Tab::Chronicle,
            Tab::Analysis,
            Tab::Guide,
        ];
        let mut keys: Vec<_> = tabs.iter().map(|tab| tab_key(*tab).unwrap()).collect();
        // N steps to the next event.
        keys.push(egui::Key::N);
        keys.push(MUTE);
        for (i, key) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(key), "{key:?} is used twice");
        }
    }

    #[test]
    fn a_ministry_opens_on_your_own_government() {
        let content = sim_core::Content::bundled().unwrap();
        let player = sim_core::CountryId("DEU".into());
        let world = sim_core::World::new(&content, player.clone(), 1).unwrap();
        let ctx = egui::Context::default();
        let mut app = GameApp::from_context(&ctx, content, crate::settings::Preferences::default());
        app.world = Some(world);
        let foreign = sim_core::CountryId("FRA".into());
        app.selected = foreign.clone();
        app.tab = Tab::Overview;
        app.open_ministry(Tab::Diplomacy);
        assert!(app.tab == Tab::Diplomacy && app.selected == foreign);
        app.open_ministry(Tab::Treasury);
        assert!(app.tab == Tab::Treasury && app.selected == player);
        app.open_ministry(Tab::Treasury);
        assert!(app.tab == Tab::Overview);
        // An open page about another country turns to your own before it closes.
        app.tab = Tab::Treasury;
        app.selected = foreign;
        app.open_ministry(Tab::Treasury);
        assert!(app.tab == Tab::Treasury && app.selected == player);
    }
}
