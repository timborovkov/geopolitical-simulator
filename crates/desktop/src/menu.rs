//! Main menu: choose a government over the live world map, resume or load.
use super::*;
use theme::{BRASS, BRASS_BRIGHT, GOOD, PARCHMENT, WARN};

/// A campaign file found beside the current save path.
#[derive(Clone)]
pub struct SaveEntry {
    pub path: PathBuf,
    pub modified: std::time::SystemTime,
}

/// Newest first. Only names and dates are read; loading validates the file.
pub fn saves(folder: &std::path::Path) -> Vec<SaveEntry> {
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if !name.ends_with(".json") || name == "ui-settings.json" {
                return None;
            }
            Some(SaveEntry {
                modified: entry.metadata().ok()?.modified().ok()?,
                path,
            })
        })
        .collect();
    found.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
    found
}

/// Campaigns in the save folder and in folders of earlier versions, newest first. Other
/// programs also have `saves` folders, so an earlier one lists only this game's files.
fn every_save() -> Vec<SaveEntry> {
    let mut found = saves(std::path::Path::new(player_files::SAVES));
    for folder in player_files::earlier_folders() {
        found.extend(
            saves(folder)
                .into_iter()
                .filter(|entry| is_campaign(&entry.path)),
        );
    }
    found.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
    found
}

fn is_campaign(path: &std::path::Path) -> bool {
    use std::io::Read;
    const OPENING: &[u8] = b"{\"schema\":";
    let mut start = [0; OPENING.len()];
    std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut start))
        .is_ok_and(|()| start == OPENING)
}

fn age(entry: &SaveEntry) -> String {
    let minutes = entry
        .modified
        .elapsed()
        .map_or(0, |elapsed| elapsed.as_secs() / 60);
    match minutes {
        0 => "just now".into(),
        1..60 => format!("{minutes} min ago"),
        60..1440 => format!("{} h ago", minutes / 60),
        1440..2880 => "1 day ago".into(),
        _ => format!("{} days ago", minutes / 1440),
    }
}

/// "autosave-GBR-00..-v43" reads as "Autosave · GBR"; other names stay as typed.
fn title(entry: &SaveEntry) -> String {
    let stem = entry
        .path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    stem.strip_prefix("autosave-").map_or(stem.clone(), |rest| {
        format!("Autosave · {}", rest.split('-').next().unwrap_or(rest))
    })
}

/// How a save came to be, for the list.
fn kind(entry: &SaveEntry) -> &'static str {
    if title(entry).starts_with("Autosave") {
        "autosave"
    } else {
        "saved by you"
    }
}

pub fn difficulty_text(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Relaxed => "More influence, calmer rivals",
        Difficulty::Standard => "Even terms for everyone",
        Difficulty::Ruthless => "Less influence, sharper rivals",
    }
}
pub fn ambition_text(ambition: Ambition) -> &'static str {
    match ambition {
        Ambition::Prosperity => "Raise a well-fed, solvent and contented nation",
        Ambition::Concert => "Bind the world together with treaties and influence",
        Ambition::Hegemony => "Make yours the leading power, by wealth, reach and arms",
    }
}
pub fn ambition_icon(ambition: Ambition) -> &'static str {
    match ambition {
        Ambition::Prosperity => "heart",
        Ambition::Concert => "dove",
        Ambition::Hegemony => "crown",
    }
}

/// A plate of the main menu. The first one is the way on and carries brass.
pub(crate) fn entry(ui: &mut egui::Ui, icon: &str, label: &str, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 40.0),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let p = ui.painter();
    let state = material::State::of(&response, enabled);
    let tone = if icon == "play" {
        material::Tone::Prime
    } else {
        material::Tone::Plain
    };
    let (ink, accent) = material::button(p, rect, tone, state);
    p.text(
        rect.left_center() + Vec2::new(24.0, 0.0),
        egui::Align2::CENTER_CENTER,
        theme::icon(icon),
        theme::icon_font(17.0),
        accent,
    );
    p.text(
        rect.left_center() + Vec2::new(46.0, -1.0),
        egui::Align2::LEFT_CENTER,
        label,
        theme::display(18.0),
        ink,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn fact(ui: &mut egui::Ui, icon: &str, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(theme::icon_text(icon, 17.0, BRASS));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new(value)
                    .font(theme::bold(15.0))
                    .color(PARCHMENT),
            );
            ui.label(
                RichText::new(label)
                    .font(theme::body(11.5))
                    .color(theme::MUTED),
            );
        });
    });
}

/// Where campaigns are kept, with a warning when they cannot be.
pub fn save_folder_line(ui: &mut egui::Ui) {
    let folder = player_files::save_folder();
    ui.label(
        RichText::new(format!("Save folder: {}", folder.display()))
            .font(theme::body(12.5))
            .color(theme::MUTED),
    );
    for earlier in player_files::earlier_folders() {
        ui.label(
            RichText::new(format!("Also listed: {}", earlier.display()))
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
    }
    if let Some(problem) = player_files::problem() {
        ui.label(RichText::new(problem).color(WARN));
    }
    if ui
        .add_enabled(folder.is_dir(), egui::Button::new("Open save folder"))
        .clicked()
    {
        player_files::open(&folder);
    }
    ui.add_space(6.0);
}

/// Width of the board on the left and height of the row of nations.
const MENU_WIDTH: f32 = 312.0;
const STRIP_HEIGHT: f32 = 90.0;

impl GameApp {
    /// Drawn over the map while no campaign is active.
    pub(crate) fn main_menu(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let board = egui::Rect::from_min_size(screen.min, Vec2::new(MENU_WIDTH, screen.height()));
        shell::ground(ctx, "menu_title", board, |ui| {
            let p = ui.painter();
            theme::glass(p, board, 0.0);
            p.with_clip_rect(board.shrink(3.0)).text(
                egui::pos2(board.center().x, board.bottom() - 60.0),
                egui::Align2::CENTER_CENTER,
                theme::icon("globe"),
                theme::icon_font(420.0),
                BRASS.gamma_multiply(0.05),
            );
            // The title stands on a tall plate struck with a faint globe.
            let head = egui::Rect::from_min_size(
                board.min + Vec2::splat(1.0),
                Vec2::new(board.width() - 2.0, 132.0),
            );
            shell::panel_header(ui, head, "globe", theme::NATION);
            let p = ui.painter();
            let at = head.left_top() + Vec2::new(24.0, 56.0);
            for (drop, color) in [(2.0, Color32::from_black_alpha(200)), (0.0, BRASS_BRIGHT)] {
                p.text(
                    at + Vec2::new(0.0, drop),
                    egui::Align2::LEFT_CENTER,
                    "Statecraft",
                    theme::display(50.0),
                    color,
                );
            }
            p.text(
                head.left_top() + Vec2::new(26.0, 99.0),
                egui::Align2::LEFT_CENTER,
                "A New Century",
                theme::bold(15.0),
                BRASS,
            );
            let list = egui::Rect::from_min_max(
                egui::pos2(board.left() + 24.0, head.bottom() + 22.0),
                board.max - Vec2::splat(24.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                if self.shell.saves.is_none() {
                    self.shell.saves = Some(every_save());
                }
                let newest = self
                    .shell
                    .saves
                    .as_ref()
                    .and_then(|saves| saves.first())
                    .cloned();
                let standing = newest.as_ref().and_then(|save| {
                    let about = self.guidance.comfort.describe(&self.content, save)?;
                    Some(format!("{about} · saved {}", age(save)))
                });
                if entry(ui, "play", "Continue", newest.is_some())
                    && let Some(save) = newest
                {
                    self.load_file(save.path);
                }
                if let Some(text) = &standing {
                    ui.label(
                        RichText::new(text)
                            .font(theme::body(12.5))
                            .color(theme::MUTED),
                    );
                }
                if entry(ui, "folder", "Load campaign", true) {
                    self.shell.browse_saves = true;
                    self.shell.saves = None;
                }
                if entry(ui, "scroll", "Campaign setup", true) {
                    self.open_new_campaign();
                }
                if entry(ui, "question", "How to play", true) {
                    self.tab = Tab::Guide;
                }
                if entry(ui, "gear", "Settings", true) {
                    self.tab = Tab::Settings;
                }
                if entry(ui, "exit", "Quit", true) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if let Some(problem) = player_files::problem() {
                    ui.label(RichText::new(problem).color(WARN));
                }
            });
        });
        if !matches!(self.tab, Tab::Overview | Tab::Country) {
            return;
        }
        self.nation_strip(ctx);
        self.nation_card(ctx);
        let card = (screen.width() * 0.32).clamp(300.0, 372.0);
        self.country_brief(
            ctx,
            screen.left() + MENU_WIDTH,
            screen.right() - card,
            screen.bottom() - STRIP_HEIGHT,
        );
    }

    fn nation_strip(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let mut countries: Vec<_> = self
            .content
            .countries
            .iter()
            .map(|c| (c.id.clone(), c.name.clone(), c.gdp.units()))
            .collect();
        countries.sort_by_key(|(_, _, gdp)| std::cmp::Reverse(*gdp));
        // A long list gets a field to search it; the richest countries come first.
        let long = countries.len() > 30;
        let wanted = self.shell.find.trim().to_lowercase();
        if long && !wanted.is_empty() {
            countries.retain(|(id, name, _)| {
                name.to_lowercase().contains(&wanted) || id.0.to_lowercase() == wanted
            });
        }
        let field = if long { 168.0 } else { 0.0 };
        let count = countries.len().max(1) as f32;
        let strip = egui::Rect::from_min_max(
            egui::pos2(screen.left() + MENU_WIDTH, screen.bottom() - STRIP_HEIGHT),
            screen.max,
        );
        let least = if long { 72.0 } else { 44.0 };
        let cell = ((strip.width() - field - 16.0) / count).clamp(least, 96.0);
        let flag = (cell * 0.54).min(40.0);
        shell::ground(ctx, "menu_nations", strip, |ui| {
            theme::glass(ui.painter(), strip, 0.0);
            if long {
                let place = egui::Rect::from_center_size(
                    egui::pos2(strip.left() + 12.0 + (field - 16.0) / 2.0, strip.center().y),
                    Vec2::new(field - 16.0, 28.0),
                );
                ui.put(
                    place,
                    egui::TextEdit::singleline(&mut self.shell.find).hint_text("Find a country"),
                );
            }
            let row = egui::Rect::from_center_size(
                strip.center() + Vec2::new(field / 2.0, 0.0),
                Vec2::new(
                    (cell * count).min(strip.width() - field - 12.0),
                    strip.height() - 12.0,
                ),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(row), |ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for (id, name, _) in countries {
                            let selected = id == self.selected;
                            let (rect, response) = ui.allocate_exact_size(
                                Vec2::new(cell, strip.height() - 14.0),
                                egui::Sense::click(),
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::Button,
                                    true,
                                    selected,
                                    &name,
                                )
                            });
                            if !ui.is_rect_visible(rect) {
                                continue;
                            }
                            let lift = if selected || response.hovered() {
                                2.0
                            } else {
                                0.0
                            };
                            let flag_rect = egui::Rect::from_center_size(
                                egui::pos2(rect.center().x, rect.top() + 11.0 + flag / 2.0 - lift),
                                Vec2::new(flag * 4.0 / 3.0, flag),
                            );
                            theme::paint_flag(ui.ctx(), ui.painter(), flag_rect, &id.0);
                            if selected {
                                // Framed like the emblem in the corner of the game.
                                for (grow, width, color) in
                                    [(4.0, 3.0_f32, BRASS), (2.0, 1.0, material::SEAM)]
                                {
                                    ui.painter().rect_stroke(
                                        flag_rect.expand(grow),
                                        0.0,
                                        Stroke::new(width, color),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                            }
                            let short = match name.as_str() {
                                "United States" => "USA",
                                "United Kingdom" => "Britain",
                                "Saudi Arabia" => "Saudi",
                                "South Africa" => "S. Africa",
                                "South Korea" => "S. Korea",
                                other => other,
                            };
                            let size = ui.painter().layout_no_wrap(
                                short.into(),
                                theme::bold(12.5),
                                PARCHMENT,
                            );
                            let short = if long && size.size().x > cell - 4.0 {
                                &id.0
                            } else {
                                short
                            };
                            ui.painter().text(
                                egui::pos2(rect.center().x, rect.bottom() - 8.0),
                                egui::Align2::CENTER_CENTER,
                                if cell < 60.0 { &id.0 } else { short },
                                theme::bold(12.5),
                                if selected { BRASS_BRIGHT } else { PARCHMENT },
                            );
                            if response
                                .on_hover_text(guidance::briefs::hint(&id, &name))
                                .clicked()
                            {
                                if let Some(c) = self.content.country(&id) {
                                    // Aim left of the country so the card does not cover it.
                                    self.map.focus(
                                        c.longitude as f32 + 10.0,
                                        c.latitude as f32,
                                        2.6,
                                    );
                                }
                                self.selected = id;
                                self.map.select_country(&self.selected);
                            }
                        }
                    });
                });
            });
        });
    }

    fn nation_card(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let d = self
            .content
            .country(&self.selected)
            .expect("selection")
            .clone();
        let profile = self
            .content
            .strategy
            .as_ref()
            .and_then(|rules| rules.nations.iter().find(|n| n.country == d.id))
            .cloned();
        let width = (screen.width() * 0.32).clamp(300.0, 372.0);
        let tallest = screen.height() - STRIP_HEIGHT - 14.0;
        let height = tallest.min(self.shell.card_height.max(300.0));
        let card = egui::Rect::from_min_size(
            egui::pos2(screen.right() - width, screen.top()),
            Vec2::new(width, height),
        );
        let mut used = height;
        shell::ground(ctx, "menu_nation", card, |ui| {
            theme::glass(ui.painter(), card, 0.0);
            let head = egui::Rect::from_min_size(
                card.min + Vec2::splat(1.0),
                Vec2::new(card.width() - 2.0, 84.0),
            );
            shell::panel_header(ui, head, "flag", theme::NATION);
            let cloth =
                egui::Rect::from_min_size(head.min + Vec2::new(15.0, 15.0), Vec2::new(66.0, 49.5));
            ui.painter().rect_stroke(
                cloth.expand(3.0),
                0.0,
                Stroke::new(1.0_f32, BRASS),
                egui::StrokeKind::Inside,
            );
            theme::paint_flag(ui.ctx(), ui.painter(), cloth, &d.id.0);
            let beside = cloth.right_top() + Vec2::new(14.0, 0.0);
            let room = head.right() - beside.x - 8.0;
            let font = grand::shrink(ui.painter(), &d.name, 25.0, room);
            ui.painter().text(
                beside + Vec2::new(0.0, 14.0),
                egui::Align2::LEFT_CENTER,
                &d.name,
                font,
                BRASS_BRIGHT,
            );
            ui.painter().text(
                beside + Vec2::new(0.0, 39.0),
                egui::Align2::LEFT_CENTER,
                format!("{} {}", d.office, d.executive),
                theme::body(13.5),
                PARCHMENT,
            );
            let inner = egui::Rect::from_min_max(
                egui::pos2(card.left() + 15.0, head.bottom() + 10.0),
                card.max - Vec2::new(15.0, 12.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.label(
                    RichText::new(format!("{} · {}", d.regime.label(), d.capital))
                        .font(theme::body(13.0))
                        .color(theme::MUTED),
                );
                let footer = 40.0;
                egui::ScrollArea::vertical()
                    .id_salt("menu_nation_scroll")
                    .max_height(tallest - 145.0 - footer)
                    .show(ui, |ui| {
                        egui::Grid::new("menu_facts")
                            .num_columns(2)
                            .min_col_width((width - 44.0) / 2.0)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                fact(
                                    ui,
                                    "people",
                                    "Population",
                                    format!("{:.1} million", d.population.0 as f64 / 1e6),
                                );
                                fact(
                                    ui,
                                    "coins",
                                    if output_is_estimated(&d.id.0) {
                                        "Economy a year, estimated"
                                    } else {
                                        "Economy a year"
                                    },
                                    format!("${}", theme::money(d.gdp.units())),
                                );
                                ui.end_row();
                                fact(
                                    ui,
                                    "lightning",
                                    "Own energy / food",
                                    format!("{}% / {}%", d.energy, d.food),
                                );
                                fact(
                                    ui,
                                    "briefcase",
                                    "Tax administration",
                                    format!("{}%", d.capacity),
                                );
                                ui.end_row();
                                if let Some(p) = &profile {
                                    fact(
                                        ui,
                                        "shield",
                                        "Army / navy / air",
                                        format!("{} / {} / {}", p.army, p.navy, p.air),
                                    );
                                    fact(
                                        ui,
                                        "envelope",
                                        "Envoys / prestige",
                                        format!("{} / {}", p.envoys, p.prestige),
                                    );
                                    ui.end_row();
                                }
                            });
                        if let Some(p) = &profile {
                            theme::card(ui, |ui| {
                                ui.label(
                                    RichText::new(&p.trait_name)
                                        .font(theme::display(16.0))
                                        .color(BRASS_BRIGHT),
                                );
                                ui.label(RichText::new(&p.trait_text).font(theme::body(13.5)));
                            });
                            self.mandate_choices(ui);
                        }
                    });
                ui.add_space(2.0);
                if theme::primary_button_sized(
                    ui,
                    true,
                    &sim_core::with_articles(&format!("Begin as {}", d.name)),
                    width - 32.0,
                )
                .clicked()
                {
                    self.begin_from_menu();
                }
                used = ui.min_rect().bottom() - card.top() + 13.0;
            });
        });
        if (used - self.shell.card_height).abs() > 0.5 {
            self.shell.card_height = used;
            ctx.request_repaint();
        }
    }

    /// Ambition and difficulty are fixed by the opening-day order.
    fn mandate_choices(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Your ambition")
                .font(theme::display(16.0))
                .color(BRASS_BRIGHT),
        );
        ui.label(
            RichText::new("A direction for decades, not a race. Nothing ends when you get there.")
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
        for ambition in Ambition::ALL.iter().copied() {
            let selected = self.shell.ambition == ambition;
            let response = egui::Frame::new()
                .fill(if selected {
                    theme::CHOSEN
                } else {
                    theme::RAISED
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected { BRASS } else { theme::LINE },
                ))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(theme::icon_text(ambition_icon(ambition), 20.0, BRASS));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(
                                RichText::new(ambition.label())
                                    .font(theme::bold(14.5))
                                    .color(PARCHMENT),
                            );
                            ui.label(
                                RichText::new(ambition_text(ambition))
                                    .font(theme::body(12.5))
                                    .color(theme::MUTED),
                            );
                        });
                    });
                })
                .response
                .interact(egui::Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    true,
                    selected,
                    ambition.label(),
                )
            });
            if response.clicked() {
                self.shell.ambition = ambition;
            }
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for difficulty in Difficulty::ALL.iter().copied() {
                let color = match difficulty {
                    Difficulty::Relaxed => GOOD,
                    Difficulty::Standard => PARCHMENT,
                    Difficulty::Ruthless => WARN,
                };
                ui.selectable_value(
                    &mut self.shell.difficulty,
                    difficulty,
                    RichText::new(difficulty.label()).color(color),
                )
                .on_hover_text(difficulty_text(difficulty));
            }
        });
        ui.label(
            RichText::new(difficulty_text(self.shell.difficulty))
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
    }

    pub(crate) fn begin_from_menu(&mut self) {
        let result = new_game::Setup::pinned(&self.content, &self.selected, self.seed)
            .map(|mut setup| {
                setup.scenario = self.scenario;
                setup
            })
            .and_then(|setup| self.begin_new_campaign(&setup, false));
        if let Err(error) = result {
            self.status = error;
        } else if let Some(c) = self.content.country(&self.selected) {
            self.map.focus(c.longitude as f32, c.latitude as f32, 2.4);
        }
    }

    pub(crate) fn load_file(&mut self, path: PathBuf) {
        self.save_path = path.display().to_string();
        self.load();
        if self.world.is_some() && self.recovery.is_empty() {
            self.shell.browse_saves = false;
            self.tab = Tab::Overview;
        }
    }

    /// Lists campaign files; loading still goes through full validation.
    pub(crate) fn save_browser(&mut self, ctx: &egui::Context) {
        if !self.shell.browse_saves {
            return;
        }
        if self.shell.saves.is_none() {
            self.shell.saves = Some(every_save());
        }
        let entries = self.shell.saves.clone().unwrap_or_default();
        let mut open = true;
        let mut chosen = None;
        let modal = egui::Modal::new(egui::Id::new("save_browser"))
            .frame(theme::window_frame())
            .show(ctx, |ui| {
                ui.set_width(460.0);
                theme::on_material(ui, Vec2::splat(14.0), |ui| {
                    theme::section(ui, "Load campaign");
                    if entries.is_empty() {
                        ui.label("No saved campaigns yet. Autosaves appear here every month.");
                    }
                    egui::ScrollArea::vertical()
                        .max_height(330.0)
                        .show(ui, |ui| {
                            for entry in entries.iter().take(40) {
                                let response = egui::Frame::new()
                                    .fill(theme::RAISED)
                                    .stroke(Stroke::new(1.0_f32, material::SEAM))
                                    .inner_margin(egui::Margin::symmetric(12, 7))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(theme::icon_text("save", 18.0, BRASS));
                                            ui.label(
                                                RichText::new(
                                                    self.guidance
                                                        .comfort
                                                        .describe(&self.content, entry)
                                                        .map_or_else(
                                                            || title(entry),
                                                            |about| {
                                                                format!("{about} · {}", kind(entry))
                                                            },
                                                        ),
                                                )
                                                .font(theme::bold(15.0))
                                                .color(PARCHMENT),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(age(entry))
                                                            .color(theme::MUTED),
                                                    )
                                                },
                                            );
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click())
                                    .on_hover_text(entry.path.display().to_string());
                                if response.clicked() {
                                    chosen = Some(entry.path.clone());
                                }
                            }
                        });
                    ui.add_space(6.0);
                    save_folder_line(ui);
                    if material::text_button(ui, true, "Close", 14.0).clicked() {
                        open = false;
                    }
                });
            });
        if modal.should_close() {
            open = false;
        }
        if let Some(path) = chosen {
            self.request_load(path);
            open = false;
        }
        self.shell.browse_saves = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_listing_ignores_preferences_backups_and_orders_newest_first() {
        let folder = std::env::temp_dir().join(format!("geosim-menu-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for name in [
            "autosave-GBR-1-2-3-v43.json",
            "ui-settings.json",
            "campaign.json.bak",
        ] {
            std::fs::write(folder.join(name), "{}").unwrap();
        }
        let found = saves(&folder);
        assert_eq!(found.len(), 1);
        assert_eq!(title(&found[0]), "Autosave · GBR");
        assert!(!is_campaign(&found[0].path));
        std::fs::write(&found[0].path, "{\"schema\":43,\"checksum\":0}").unwrap();
        assert!(is_campaign(&found[0].path));
        assert!(saves(&folder.join("missing")).is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
