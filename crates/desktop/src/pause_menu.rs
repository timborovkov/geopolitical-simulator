//! The game menu behind Escape: save, load, change country, settings and the way out.
//!
//! Escape first closes what is open. On the bare map it opens this menu, and a second
//! press goes back to the game with the clock as it was.
use crate::theme::{self, BRASS_BRIGHT, MUTED, PARCHMENT};
use crate::{GameApp, Tab, grand, material, menu, persistence, player_files};
use eframe::egui::{self, RichText, Vec2};
use sim_core::{Action, CountryId, StrategyAction};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Main,
    /// Name of the file being written, without folder or ending.
    Save(String),
    Country {
        search: String,
        chosen: Option<CountryId>,
    },
}
/// The open menu, and whether time was running when it opened.
#[derive(Clone, Debug, Default)]
pub struct PauseMenu {
    pub page: Page,
    running: bool,
}
impl PauseMenu {
    pub fn was_running(&self) -> bool {
        self.running
    }
}

/// A file name every system accepts, or why the typed one will not do.
fn file_name(typed: &str) -> Result<String, &'static str> {
    let name = typed.trim();
    if name.is_empty() {
        return Err("Give the save a name.");
    }
    if name.chars().count() > 60 {
        return Err("Use at most 60 characters.");
    }
    if name.starts_with(['.', ' ']) || name.ends_with('.') {
        return Err("A name cannot begin or end with a dot.");
    }
    if name
        .chars()
        .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
    {
        return Err("Leave out / \\ : * ? \" < > and |.");
    }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    // These belong to the game: old autosaves are cleared, and settings are no campaign.
    if reserved || stem.starts_with("AUTOSAVE-") || stem == "UI-SETTINGS" {
        return Err("The game or your system uses that name. Choose another.");
    }
    Ok(name.to_owned())
}
fn save_file(name: &str) -> PathBuf {
    Path::new(player_files::SAVES).join(format!("{name}.json"))
}

enum Choice {
    Stay,
    Resume,
    Save,
    Load,
    Settings,
    Guide,
    Console,
    NewCampaign,
    MainMenu,
    Quit,
    Turn(Page),
    WriteTo(String),
    Lead(CountryId),
}

impl GameApp {
    /// Something in front of the map that answers Escape itself.
    pub(crate) fn dialog_open(&self, ctx: &egui::Context) -> bool {
        self.console_open()
            || self.shell.pause_menu.is_some()
            || self.shell.browse_saves
            || self.new_setup.is_some()
            || self.guidance.comfort.asking()
            || egui::Popup::is_any_open(ctx)
            || ctx.memory(|memory| memory.top_modal_layer().is_some())
    }
    pub(crate) fn open_pause_menu(&mut self) {
        let running = self.speed > 0;
        self.pause();
        self.shell.pause_menu = Some(PauseMenu {
            page: Page::Main,
            running,
        });
    }
    fn suggested_name(&self) -> String {
        let current = Path::new(&self.save_path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let ours = Path::new(&self.save_path).parent() == Some(Path::new(player_files::SAVES));
        // A campaign saved under a name keeps it. The common first file is no name.
        if ours && !current.starts_with("campaign") && file_name(&current).is_ok() {
            return current;
        }
        self.world.as_ref().map_or_else(String::new, |world| {
            format!(
                "{} {}",
                grand::name_of(&self.content, &world.player.0),
                sim_core::date(world.day)
            )
        })
    }
    pub(crate) fn pause_menu(&mut self, ctx: &egui::Context) {
        let Some(open) = self.shell.pause_menu.clone() else {
            return;
        };
        let Some(world) = &self.world else {
            self.shell.pause_menu = None;
            return;
        };
        let about = format!(
            "{} · {}",
            grand::name_of(&self.content, &world.player.0),
            theme::long_date(world.day)
        );
        let settled = self.pending.is_none();
        let mut page = open.page.clone();
        let mut choice = Choice::Stay;
        let modal = egui::Modal::new(egui::Id::new("pause_menu"))
            .frame(theme::window_frame())
            .show(ctx, |ui| {
                ui.set_width(if matches!(page, Page::Country { .. }) {
                    560.0_f32.min(ctx.content_rect().width() - 60.0)
                } else {
                    300.0
                });
                theme::on_material(ui, Vec2::splat(16.0), |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    choice = match &mut page {
                        Page::Main => self.pause_page(ui, &about, settled),
                        Page::Save(name) => save_page(ui, name, settled),
                        Page::Country { search, chosen } => {
                            self.country_page(ui, search, chosen, settled)
                        }
                    };
                    if !settled {
                        ui.label(
                            RichText::new("Finishing the current day...")
                                .font(theme::body(12.5))
                                .color(MUTED),
                        );
                    }
                });
            });
        if let Some(menu) = &mut self.shell.pause_menu {
            menu.page = page;
        }
        if modal.should_close() && matches!(choice, Choice::Stay) {
            // Escape steps back from a page, then out of the menu.
            choice = if open.page == Page::Main {
                Choice::Resume
            } else {
                Choice::Turn(Page::Main)
            };
        }
        self.settle_choice(ctx, choice, open.running);
    }
    fn settle_choice(&mut self, ctx: &egui::Context, choice: Choice, running: bool) {
        match choice {
            Choice::Stay => return,
            Choice::Turn(page) => {
                if let Some(menu) = &mut self.shell.pause_menu {
                    menu.page = page;
                }
                return;
            }
            Choice::Resume => {
                if running {
                    self.resume_clock();
                }
            }
            Choice::Save => {
                let name = self.suggested_name();
                return self.settle_choice(ctx, Choice::Turn(Page::Save(name)), running);
            }
            Choice::WriteTo(name) => {
                self.save_path = save_file(&name).display().to_string();
                self.save();
                self.shell.saves = None;
            }
            Choice::Load => {
                self.shell.saves = None;
                self.shell.browse_saves = true;
            }
            Choice::Settings => self.tab = Tab::Settings,
            Choice::Guide => self.tab = Tab::Guide,
            Choice::Console => return self.open_console(),
            Choice::NewCampaign => self.open_new_campaign(),
            Choice::MainMenu => self.quit_to_menu(),
            Choice::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Choice::Lead(country) => self.lead(country),
        }
        self.shell.pause_menu = None;
    }
    fn pause_page(&self, ui: &mut egui::Ui, about: &str, settled: bool) -> Choice {
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("Game paused")
                    .font(theme::display(26.0))
                    .color(BRASS_BRIGHT),
            );
            ui.label(RichText::new(about).font(theme::body(13.5)).color(MUTED));
        });
        ui.add_space(6.0);
        let mut choice = Choice::Stay;
        let mut row = |ui: &mut egui::Ui, icon, label, enabled, then| {
            if menu::entry(ui, icon, label, enabled) {
                choice = then;
            }
        };
        row(ui, "play", "Resume", true, Choice::Resume);
        ui.add_space(4.0);
        row(ui, "save", "Save game", settled, Choice::Save);
        row(ui, "folder", "Load game", settled, Choice::Load);
        if self.content.strategy.is_some() {
            let page = Page::Country {
                search: String::new(),
                chosen: None,
            };
            row(ui, "flag", "Switch country", settled, Choice::Turn(page));
        }
        row(ui, "scroll", "New campaign", settled, Choice::NewCampaign);
        ui.add_space(4.0);
        row(ui, "gear", "Settings", true, Choice::Settings);
        row(ui, "question", "How to play", true, Choice::Guide);
        if self.content.strategy.is_some() {
            row(ui, "terminal", "Cheat console", true, Choice::Console);
        }
        ui.add_space(4.0);
        row(
            ui,
            "globe",
            "Save and go to main menu",
            settled,
            Choice::MainMenu,
        );
        row(ui, "exit", "Quit game", settled, Choice::Quit);
        choice
    }
    fn country_page(
        &self,
        ui: &mut egui::Ui,
        search: &mut String,
        chosen: &mut Option<CountryId>,
        settled: bool,
    ) -> Choice {
        let Some(world) = &self.world else {
            return Choice::Stay;
        };
        theme::section(ui, "Switch country");
        ui.label(
            RichText::new("Same world, same day. The computer runs the country you leave.")
                .font(theme::body(13.5))
                .color(MUTED),
        );
        ui.add(
            egui::TextEdit::singleline(search)
                .hint_text("Find a country")
                .margin(egui::vec2(8.0, 6.0))
                .desired_width(f32::INFINITY),
        );
        let wanted = search.trim().to_lowercase();
        let mut countries: Vec<_> = self
            .content
            .countries
            .iter()
            .filter(|c| c.id != world.player)
            .filter(|c| wanted.is_empty() || c.name.to_lowercase().contains(&wanted))
            .collect();
        countries.sort_by(|a, b| a.name.cmp(&b.name));
        if countries.is_empty() {
            ui.label("No playable country has that name.");
        }
        let room = (ui.ctx().content_rect().height() - 380.0).clamp(130.0, 340.0);
        egui::ScrollArea::vertical()
            .max_height(room)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                const GAP: f32 = 4.0;
                ui.spacing_mut().item_spacing = Vec2::splat(GAP);
                let columns = ((ui.available_width() + GAP) / 176.0).floor().max(1.0);
                let width = (ui.available_width() + GAP) / columns - GAP;
                for row in countries.chunks(columns as usize) {
                    ui.horizontal(|ui| {
                        for c in row {
                            let picked = chosen.as_ref() == Some(&c.id);
                            if country_tile(ui, width, &c.id, &c.name, picked) {
                                *chosen = Some(c.id.clone());
                            }
                        }
                    });
                }
            });
        let mut choice = Choice::Stay;
        let mut ready = None;
        // The space for the terms is there from the start, so the buttons stay put.
        let terms = ui.next_widget_position().y + 68.0;
        if let Some(country) = chosen.clone() {
            ui.add_space(4.0);
            let action = StrategyAction::TakeOver {
                country: country.clone(),
            };
            match world.strategy_quote(&self.content, &world.player, &action) {
                Ok(quote) => {
                    for line in &quote.lines {
                        ui.label(RichText::new(line).font(theme::body(13.5)).color(PARCHMENT));
                    }
                    ready = Some(country);
                }
                Err(reason) => {
                    ui.label(RichText::new(reason).color(theme::WARN));
                }
            }
        }
        ui.add_space((terms - ui.next_widget_position().y).max(0.0) + 6.0);
        ui.horizontal(|ui| {
            let label = ready.as_ref().map_or_else(
                || "Choose a country".to_owned(),
                |c| format!("Lead {}", grand::name_of(&self.content, &c.0)),
            );
            if theme::primary_button(ui, settled && ready.is_some(), &label).clicked()
                && let Some(country) = ready
            {
                choice = Choice::Lead(country);
            }
            if material::text_button(ui, true, "Back", 14.0).clicked() {
                choice = Choice::Turn(Page::Main);
            }
        });
        choice
    }
    pub(crate) fn lead(&mut self, country: CountryId) {
        self.issue(Action::Strategy {
            action: StrategyAction::TakeOver {
                country: country.clone(),
            },
        });
        let Some(world) = self.world.as_ref().filter(|w| w.player == country) else {
            return;
        };
        self.selected = world.player.clone();
        self.open_desk();
        self.tab = Tab::Overview;
        self.map.select_country(&self.selected);
        if let Some(c) = self.content.country(&self.selected) {
            self.map.focus(c.longitude as f32, c.latitude as f32, 2.4);
        }
    }
    /// The campaign closes only after its manual save succeeds.
    pub(crate) fn quit_to_menu(&mut self) {
        self.save();
        let saved = self.world.as_ref().is_some_and(|world| {
            if self.bundled_catalog {
                persistence::load_bundled(Path::new(&self.save_path))
                    .is_ok_and(|(_, stored)| stored.hash() == world.hash())
            } else {
                persistence::load(Path::new(&self.save_path), &self.content)
                    .is_ok_and(|stored| stored.hash() == world.hash())
            }
        });
        if saved {
            self.world = None;
            self.tab = Tab::Overview;
            self.shell.saves = None;
            self.navigation = crate::navigation::History::default();
        }
    }
}

fn save_page(ui: &mut egui::Ui, name: &mut String, settled: bool) -> Choice {
    theme::section(ui, "Save game");
    let field = ui.add(
        egui::TextEdit::singleline(name)
            .id(egui::Id::new("pause_save_name"))
            .margin(egui::vec2(8.0, 6.0))
            .desired_width(f32::INFINITY),
    );
    let checked = file_name(name);
    match &checked {
        Err(reason) => {
            ui.label(RichText::new(*reason).color(theme::WARN));
        }
        Ok(name) if save_file(name).exists() => {
            ui.label(
                RichText::new("This replaces the save with the same name.")
                    .font(theme::body(13.0))
                    .color(MUTED),
            );
        }
        Ok(_) => {}
    }
    let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let mut choice = Choice::Stay;
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let clicked = theme::primary_button(ui, settled && checked.is_ok(), "Save").clicked();
        if (clicked || entered && settled)
            && let Ok(name) = checked
        {
            choice = Choice::WriteTo(name);
        }
        if material::text_button(ui, true, "Back", 14.0).clicked() {
            choice = Choice::Turn(Page::Main);
        }
    });
    choice
}

fn country_tile(ui: &mut egui::Ui, width: f32, id: &CountryId, name: &str, picked: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, picked, name)
    });
    let p = ui.painter();
    let lit = response.hovered() || response.has_focus();
    p.rect(
        rect,
        0.0,
        if picked { theme::CHOSEN } else { theme::RAISED },
        egui::Stroke::new(
            1.0_f32,
            if picked || lit {
                theme::BRASS
            } else {
                theme::LINE
            },
        ),
        egui::StrokeKind::Inside,
    );
    let cloth = egui::Rect::from_min_size(rect.min + Vec2::new(7.0, 7.0), Vec2::new(26.7, 20.0));
    theme::paint_flag(ui.ctx(), p, cloth, &id.0);
    let font = theme::bold(13.5);
    p.with_clip_rect(rect.shrink(3.0)).text(
        egui::pos2(cloth.right() + 9.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        font,
        if picked { BRASS_BRIGHT } else { PARCHMENT },
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings;
    use sim_core::{Content, DaySpan, World};

    #[test]
    fn save_names_work_on_every_system() {
        for good in ["Poland 2004-05-01", "Zweite Runde", "Łódź", "v1.2"] {
            assert_eq!(file_name(good).unwrap(), good);
        }
        assert_eq!(file_name("  spare  ").unwrap(), "spare");
        for bad in [
            "",
            "   ",
            "../up",
            "a\\b",
            "c:d",
            "what?",
            ".hidden",
            "end.",
            "nul",
            "COM1",
            "con.old",
            "autosave-GBR",
            "ui-settings",
        ] {
            assert!(file_name(bad).is_err(), "{bad}");
        }
        assert!(file_name(&"x".repeat(61)).is_err());
    }

    fn app(ctx: &egui::Context) -> GameApp {
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let mut app = GameApp::from_context(ctx, content, settings::Preferences::default());
        app.selected = world.player.clone();
        app.world = Some(world);
        app
    }
    fn frame(app: &mut GameApp, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<String> {
        let input = egui::RawInput {
            focused: true,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.render(ctx));
        output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }
    fn escape() -> Vec<egui::Event> {
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    }

    #[test]
    fn escape_closes_panels_first_and_then_opens_and_shuts_the_menu() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.tab = Tab::Treasury;
        frame(&mut app, &ctx, vec![]);
        // The opening letter lies in front of everything, so Escape sets it aside first.
        let mut presses = 0;
        while app.dialog_open(&ctx) {
            assert!(presses < 5, "Escape leaves a dialog open");
            frame(&mut app, &ctx, escape());
            frame(&mut app, &ctx, vec![]);
            presses += 1;
        }
        assert!(presses > 0 && app.tab == Tab::Treasury);
        frame(&mut app, &ctx, escape());
        assert!(app.tab == Tab::Overview && app.shell.pause_menu.is_none());
        frame(&mut app, &ctx, escape());
        assert!(app.shell.pause_menu.is_some());
        frame(&mut app, &ctx, vec![]);
        let words = frame(&mut app, &ctx, vec![]);
        for label in [
            "Resume",
            "Save game",
            "Load game",
            "Switch country",
            "New campaign",
            "Settings",
            "How to play",
            "Cheat console",
            "Save and go to main menu",
            "Quit game",
        ] {
            assert!(words.iter().any(|w| w == label), "{label}: {words:?}");
        }
        app.shell.pause_menu.as_mut().unwrap().page = Page::Save("x".into());
        frame(&mut app, &ctx, escape());
        assert_eq!(app.shell.pause_menu.as_ref().unwrap().page, Page::Main);
        frame(&mut app, &ctx, escape());
        assert!(app.shell.pause_menu.is_none());
        frame(&mut app, &ctx, vec![]);
        assert!(app.shell.pause_menu.is_none() && app.speed == 0);
    }

    #[test]
    fn the_clock_runs_on_after_the_menu_only_if_it_ran_before() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.shell.resume = 3;
        app.speed = 3;
        app.open_pause_menu();
        assert_eq!(app.speed, 0);
        app.settle_choice(&ctx, Choice::Resume, true);
        assert_eq!(app.speed, 3);
        app.pause();
        app.open_pause_menu();
        app.settle_choice(&ctx, Choice::Resume, false);
        assert_eq!(app.speed, 0);
    }

    #[test]
    fn switching_country_moves_the_player_and_every_panel() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let content = app.content.clone();
        app.world
            .as_mut()
            .unwrap()
            .advance(&content, DaySpan::new(3))
            .unwrap();
        app.open_pause_menu();
        app.shell.pause_menu.as_mut().unwrap().page = Page::Country {
            search: "pol".into(),
            chosen: Some(CountryId("POL".into())),
        };
        frame(&mut app, &ctx, vec![]);
        let words = frame(&mut app, &ctx, vec![]);
        assert!(words.iter().any(|w| w == "Lead Poland"), "{words:?}");
        app.settle_choice(&ctx, Choice::Lead(CountryId("POL".into())), false);
        assert_eq!(app.world.as_ref().unwrap().player.0, "POL");
        assert_eq!(app.selected.0, "POL");
        assert!(app.shell.pause_menu.is_none());
        frame(&mut app, &ctx, vec![]);
        app.world.as_ref().unwrap().validate(&content).unwrap();
    }
}
