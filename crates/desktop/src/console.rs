//! The cheat console: a terminal that drops down over the map on the key left of 1.
//!
//! It only reads lines and shows answers. What a line means and what it changes is
//! decided by `World::read_cheat` and the ordinary command journal.
use crate::theme::{self, BRASS, MUTED, PARCHMENT};
use crate::{GameApp, material};
use eframe::egui::{self, Color32, FontId, Key, Modifiers, RichText, Vec2};
use sim_core::{Action, CHEATS, CheatInput, StrategyAction};

/// Lines kept on the screen and commands kept for the arrow keys.
const LINES: usize = 400;
const PAST: usize = 100;
const KEY: Key = Key::Backtick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Typed,
    Said,
    Done,
    Wrong,
}
impl Tone {
    fn color(self) -> Color32 {
        match self {
            Self::Typed => BRASS,
            Self::Said => PARCHMENT,
            Self::Done => theme::GOOD,
            Self::Wrong => theme::BAD,
        }
    }
}
#[derive(Debug, Default)]
pub struct Console {
    open: bool,
    /// Whether time was running when it opened.
    running: bool,
    input: String,
    lines: Vec<(Tone, String)>,
    past: Vec<String>,
    /// Which earlier command the arrow keys show.
    recalled: Option<usize>,
    /// Keys taken at the start of this frame, before anything behind the console saw them.
    keys: Vec<Key>,
    /// A line entered while a day was still being worked out.
    waiting: Option<String>,
}
impl Console {
    fn print(&mut self, tone: Tone, text: impl Into<String>) {
        self.lines.push((tone, text.into()));
        let extra = self.lines.len().saturating_sub(LINES);
        self.lines.drain(..extra);
    }
    /// Up and down walk through earlier commands; past the newest the line is empty.
    fn recall(&mut self, back: bool) {
        let at = self.recalled.unwrap_or(self.past.len());
        let at = if back {
            at.saturating_sub(1)
        } else {
            (at + 1).min(self.past.len())
        };
        self.recalled = (at < self.past.len()).then_some(at);
        self.input = self.past.get(at).cloned().unwrap_or_default();
    }
    /// Finish the command name, or list the ones that begin this way.
    fn complete(&mut self) {
        let typed = self.input.trim_start().to_lowercase();
        if typed.is_empty() || typed.contains(' ') {
            return;
        }
        let fits: Vec<&str> = (CHEATS.iter().map(|c| c.name))
            .chain(["clear", "exit"])
            .filter(|n| n.starts_with(&typed))
            .collect();
        match fits.as_slice() {
            [] => {}
            [one] => self.input = format!("{one} "),
            many => self.print(Tone::Said, many.join("  ")),
        }
    }
}

impl GameApp {
    pub(crate) fn console_open(&self) -> bool {
        self.console.open
    }
    pub(crate) fn open_console(&mut self) {
        // The game menu has already stopped the clock and knows whether it ran.
        let running = match self.shell.pause_menu.take() {
            Some(menu) => menu.was_running(),
            None => self.speed > 0,
        };
        self.pause();
        self.console.open = true;
        self.console.running = running;
        self.console.recalled = None;
        if self.console.lines.is_empty() {
            self.console.print(
                Tone::Said,
                "Cheat console. Type help for the list of commands.",
            );
        }
    }
    fn close_console(&mut self) {
        self.console.open = false;
        self.console.waiting = None;
        if self.console.running {
            self.resume_clock();
        }
    }
    /// The key opens and closes the console, unless the player gave it another meaning or
    /// is writing in some other field.
    pub(crate) fn console_key(&mut self, ctx: &egui::Context) {
        if self.world.is_none() {
            self.console.open = false;
            return;
        }
        self.console.keys.clear();
        if self.console.open {
            // Taken now: a letter behind the console would close on the same Enter.
            self.console.keys = ctx.input_mut(|i| {
                [
                    Key::Escape,
                    Key::Enter,
                    Key::ArrowUp,
                    Key::ArrowDown,
                    Key::Tab,
                ]
                .into_iter()
                .filter(|key| i.consume_key(Modifiers::NONE, *key))
                .collect()
            });
            if self.console.keys.contains(&Key::Escape) {
                self.close_console();
                return;
            }
        }
        if self.preferences.active.keys().contains(&KEY)
            || !self.console.open
                && (self.typing(ctx)
                    || self.map.is_clean()
                    || self.new_setup.is_some()
                    || self.shell.browse_saves)
        {
            return;
        }
        // By position too: many keyboards have another sign on that key.
        let pressed = ctx.input_mut(|i| {
            let mut hit = false;
            i.events.retain(|e| match e {
                egui::Event::Key {
                    key,
                    physical_key,
                    pressed,
                    repeat,
                    modifiers,
                } if (*key == KEY || *physical_key == Some(KEY))
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.command =>
                {
                    hit |= *pressed && !*repeat;
                    false
                }
                _ => true,
            });
            if hit {
                // The sign itself must not land in the line.
                i.events.retain(|e| !matches!(e, egui::Event::Text(_)));
            }
            hit
        });
        if pressed && self.console.open {
            self.close_console();
        } else if pressed {
            self.open_console();
        }
    }
    pub(crate) fn show_console(&mut self, ctx: &egui::Context) {
        if !self.console.open {
            return;
        }
        if self.pending.is_none()
            && let Some(line) = self.console.waiting.take()
        {
            self.run_cheat(&line);
            if !self.console.open {
                return;
            }
        }
        let screen = ctx.content_rect();
        let height = (screen.height() * 0.45).clamp(200.0, 460.0);
        let id = egui::Id::new("cheat_console");
        let field_id = id.with("line");
        let before = self.console.input.clone();
        let mut enter = false;
        if self.console.waiting.is_none() {
            for key in std::mem::take(&mut self.console.keys) {
                match key {
                    Key::ArrowUp => self.console.recall(true),
                    Key::ArrowDown => self.console.recall(false),
                    Key::Tab => self.console.complete(),
                    Key::Enter => enter = true,
                    _ => {}
                }
            }
        }
        if self.console.input != before {
            cursor_to_end(ctx, field_id, &self.console.input);
        }
        let area = egui::Modal::default_area(id).anchor(egui::Align2::CENTER_TOP, Vec2::ZERO);
        let modal = egui::Modal::new(id)
            .area(area)
            .backdrop_color(Color32::from_black_alpha(50))
            .frame(egui::Frame::new())
            .show(ctx, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(screen.width(), height), egui::Sense::hover());
                ui.painter()
                    .rect_filled(rect, 0.0, theme::INK.gamma_multiply(0.95));
                material::rule(ui.painter(), rect.x_range(), rect.bottom() - 1.0);
                let mut ui = ui.new_child(
                    egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(18.0, 12.0))),
                );
                self.console_body(&mut ui, field_id);
            });
        let left = modal.should_close();
        // Read after the field, so that letters typed in the same frame count.
        let line = self.console.input.trim().to_owned();
        if enter && !line.is_empty() {
            self.console.input.clear();
            self.console.print(Tone::Typed, format!("> {line}"));
            self.console.recalled = None;
            if self.console.past.last() != Some(&line) {
                self.console.past.push(line.clone());
                let extra = self.console.past.len().saturating_sub(PAST);
                self.console.past.drain(..extra);
            }
            if self.pending.is_some() {
                self.console.waiting = Some(line);
            } else {
                self.run_cheat(&line);
            }
        } else if left {
            self.close_console();
        }
    }
    fn console_body(&mut self, ui: &mut egui::Ui, field_id: egui::Id) {
        let font = FontId::monospace(14.0);
        let busy = self.console.waiting.is_some();
        let room = ui.available_height() - 40.0;
        egui::ScrollArea::vertical()
            .id_salt("console_lines")
            .max_height(room)
            .min_scrolled_height(room)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                for (tone, line) in &self.console.lines {
                    ui.label(RichText::new(line).font(font.clone()).color(tone.color()));
                }
            });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(">").font(font.clone()).color(BRASS));
            let field = ui.add_enabled(
                !busy,
                egui::TextEdit::singleline(&mut self.console.input)
                    .id(field_id)
                    .font(font.clone())
                    .lock_focus(true)
                    .char_limit(200)
                    .hint_text(RichText::new("help").color(MUTED))
                    .desired_width(f32::INFINITY),
            );
            // Signs of the console's own key on various keyboards mean nothing here.
            (self.console.input).retain(|c| !matches!(c, '`' | '~' | '^' | '§' | '°' | '½'));
            if !field.has_focus() && !busy {
                field.request_focus();
            }
        });
    }
    /// Carry out one line and print the answer.
    fn run_cheat(&mut self, line: &str) {
        match line.to_lowercase().as_str() {
            "clear" => return self.console.lines.clear(),
            "exit" | "close" | "quit" => return self.close_console(),
            _ => {}
        }
        let Some(world) = &self.world else {
            return;
        };
        match world.read_cheat(&self.content, line) {
            Ok(CheatInput::Say(lines)) => {
                let list = line.trim().eq_ignore_ascii_case("help");
                for text in lines {
                    self.console.print(Tone::Said, text);
                }
                if list {
                    self.console.print(
                        Tone::Said,
                        "clear empties this screen; exit, Esc or the console key closes it.",
                    );
                }
            }
            Ok(CheatInput::Order(action)) => {
                if let StrategyAction::TakeOver { country } = &action {
                    self.lead(country.clone());
                } else {
                    self.issue(Action::Strategy { action });
                }
                // The answer belongs here and not in a notice over the map.
                let answer = std::mem::take(&mut self.status);
                match answer.strip_prefix("Rejected: ") {
                    Some(why) => self.console.print(Tone::Wrong, why),
                    None => self.console.print(Tone::Done, answer),
                }
            }
            Err(why) => self.console.print(Tone::Wrong, why),
        }
    }
}
fn cursor_to_end(ctx: &egui::Context, field: egui::Id, text: &str) {
    let mut state = egui::TextEdit::load_state(ctx, field).unwrap_or_default();
    let end = egui::text::CCursor::new(text.chars().count());
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(end)));
    state.store(ctx, field);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Tab, settings};
    use sim_core::{Content, CountryId, World};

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
    fn press(key: Key, physical: Option<Key>) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: physical,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }
    fn toggle(app: &mut GameApp, ctx: &egui::Context) {
        let events = vec![press(KEY, Some(KEY)), egui::Event::Text("`".into())];
        frame(app, ctx, events);
        frame(app, ctx, vec![]);
    }
    fn enter(app: &mut GameApp, ctx: &egui::Context, line: &str) -> Vec<String> {
        frame(app, ctx, vec![egui::Event::Text(line.into())]);
        assert_eq!(app.console.input, line);
        frame(app, ctx, vec![press(Key::Enter, None)]);
        frame(app, ctx, vec![]);
        frame(app, ctx, vec![])
    }

    #[test]
    fn the_console_opens_over_everything_and_answers_typed_lines() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        // The opening letter is still on the desk; the console opens in front of it.
        frame(&mut app, &ctx, vec![]);
        toggle(&mut app, &ctx);
        assert!(app.console.open && app.console.input.is_empty());
        let words = enter(&mut app, &ctx, "help");
        assert!(words.iter().any(|w| w.starts_with("yesmen")), "{words:?}");
        let cash = |app: &GameApp| {
            let world = app.world.as_ref().unwrap();
            world.player_country().available_cash().0
        };
        let before = cash(&app);
        let words = enter(&mut app, &ctx, "money 50");
        assert_eq!(cash(&app), before + 50_000);
        assert!(
            words.iter().any(|w| w.starts_with("Cheat: $50B")),
            "{words:?}"
        );
        // The letter behind the console did not close on the same Enter.
        assert!(app.shell.announced.is_empty());
        // Letters are text here, never shortcuts.
        assert!(app.tab == Tab::Overview && app.speed == 0);
        let words = enter(&mut app, &ctx, "moeny 50");
        assert!(words.iter().any(|w| w.contains("Unknown command")));
        frame(&mut app, &ctx, vec![press(Key::ArrowUp, None)]);
        frame(&mut app, &ctx, vec![press(Key::ArrowUp, None)]);
        assert_eq!(app.console.input, "money 50");
        frame(&mut app, &ctx, vec![press(Key::ArrowDown, None)]);
        frame(&mut app, &ctx, vec![press(Key::ArrowDown, None)]);
        assert!(app.console.input.is_empty());
        frame(&mut app, &ctx, vec![egui::Event::Text("infl".into())]);
        frame(&mut app, &ctx, vec![press(Key::Tab, None)]);
        assert_eq!(app.console.input, "influence ");
        frame(&mut app, &ctx, vec![egui::Event::Text("5".into())]);
        assert_eq!(app.console.input, "influence 5");
        // A keyboard with another sign on that key closes it by position.
        frame(&mut app, &ctx, vec![press(Key::Quote, Some(KEY))]);
        assert!(!app.console.open);
        app.world
            .as_ref()
            .unwrap()
            .validate(&app.content.clone())
            .unwrap();
    }

    #[test]
    fn escape_closes_only_the_console_and_the_clock_goes_on() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        frame(&mut app, &ctx, vec![]);
        app.tab = Tab::Treasury;
        app.shell.resume = 3;
        app.speed = 3;
        app.open_console();
        assert_eq!(app.speed, 0);
        app.pending = None;
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![press(Key::Escape, None)]);
        assert!(!app.console.open && app.tab == Tab::Treasury);
        assert!(app.shell.pause_menu.is_none());
        assert_eq!(app.shell.resume, 3);
        assert_eq!(app.speed, 3);
        // From the game menu, which the console replaces.
        app.pause();
        app.pending = None;
        app.open_pause_menu();
        app.open_console();
        assert!(app.shell.pause_menu.is_none() && !app.console.running);
    }

    #[test]
    fn a_line_entered_mid_day_waits_and_tag_moves_every_panel() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.advance(sim_core::DaySpan::new(1));
        assert!(app.pending.is_some());
        app.open_console();
        app.console.waiting = Some("tag Poland".into());
        let start = std::time::Instant::now();
        while app.console.waiting.is_some() {
            assert!(start.elapsed().as_secs() < 60, "the line never ran");
            frame(&mut app, &ctx, vec![]);
        }
        assert_eq!(app.world.as_ref().unwrap().player.0, "POL");
        assert_eq!(app.selected.0, "POL");
        assert!(app.console.open);
        app.world = None;
        app.console_key(&ctx);
        assert!(!app.console.open);
    }
}
