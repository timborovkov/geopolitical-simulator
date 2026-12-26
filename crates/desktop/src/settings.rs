use crate::{
    audio::{self, Cue},
    map::Comfort,
    menu, player_files,
    screens::kit::*,
    theme,
};
use eframe::egui::{self, Key};
use serde_json::{Value, json};
use std::path::Path;

const FILE: &str = "saves/ui-settings.json";
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub pause: Key,
    pub save: Key,
    pub load: Key,
    pub next_event: Key,
    pub ui_scale: f32,
    pub pause_on_focus_loss: bool,
    /// Sums in the money of the country in play, not in US dollars.
    pub own_money: bool,
    pub map: Comfort,
    pub sound: audio::Settings,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            pause: Key::Space,
            save: Key::F5,
            load: Key::F9,
            next_event: Key::N,
            ui_scale: 1.0,
            pause_on_focus_loss: true,
            own_money: true,
            map: Comfort::default(),
            sound: audio::Settings::default(),
        }
    }
}
/// Files from before the game had sound lack this part; whatever is missing keeps its default.
fn sound(value: &Value) -> audio::Settings {
    let base = audio::Settings::default();
    let volume = |name: &str, or: u8| value[name].as_u64().map_or(or, |v| v.min(100) as u8);
    let switch = |name: &str, or: bool| value[name].as_bool().unwrap_or(or);
    audio::Settings {
        master: volume("master", base.master),
        interface: volume("interface", base.interface),
        events: volume("events", base.events),
        ambience: volume("ambience", base.ambience),
        mute: switch("mute", base.mute),
        mute_in_background: switch("mute_in_background", base.mute_in_background),
    }
}
fn allowed(key: Key) -> bool {
    !matches!(
        key,
        Key::Escape
            | Key::Tab
            | Key::Enter
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
            | Key::F1
    )
}
impl Settings {
    /// Keys the player chose, so fixed shortcuts can stay out of their way.
    pub fn keys(&self) -> [Key; 4] {
        [self.pause, self.save, self.load, self.next_event]
    }
    fn validate(&self) -> Result<(), String> {
        if !self.ui_scale.is_finite() || !(0.75..=2.0).contains(&self.ui_scale) {
            return Err("UI scale must be 0.75–2.0".into());
        }
        let keys = self.keys();
        if keys.iter().any(|k| !allowed(*k)) {
            return Err("Navigation keys and F1 are reserved".into());
        }
        if keys.iter().enumerate().any(|(i, k)| keys[..i].contains(k)) {
            return Err("Each action needs a different shortcut".into());
        }
        Ok(())
    }
    fn json(&self) -> Value {
        let s = &self.sound;
        let sound = json!({"master":s.master,"interface":s.interface,"events":s.events,"ambience":s.ambience,"mute":s.mute,"mute_in_background":s.mute_in_background});
        json!({"version":1,"sound":sound,"pause":self.pause.name(),"save":self.save.name(),"load":self.load.name(),"next_event":self.next_event.name(),"ui_scale":self.ui_scale,"pause_on_focus_loss":self.pause_on_focus_loss,"own_money":self.own_money,"map":self.map.json()})
    }
    fn parse(value: &Value) -> Result<Self, String> {
        if value["version"].as_u64() != Some(1) {
            return Err("Unsupported UI settings version".into());
        }
        let key = |name: &str| {
            value[name]
                .as_str()
                .and_then(Key::from_name)
                .ok_or_else(|| format!("Invalid {name} shortcut"))
        };
        let settings = Self {
            pause: key("pause")?,
            save: key("save")?,
            load: key("load")?,
            next_event: key("next_event")?,
            ui_scale: value["ui_scale"].as_f64().ok_or("Missing UI scale")? as f32,
            pause_on_focus_loss: value["pause_on_focus_loss"]
                .as_bool()
                .ok_or("Missing focus preference")?,
            // Files from before the choice existed lack it.
            own_money: value["own_money"].as_bool().unwrap_or(true),
            map: Comfort::parse(&value["map"])?,
            sound: sound(&value["sound"]),
        };
        settings.validate()?;
        Ok(settings)
    }
    fn read(path: &Path) -> Result<Self, String> {
        if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > 65536 {
            return Err("UI settings file exceeds 64 KiB".into());
        }
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        Self::parse(&serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)
    }
    fn write(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temp = path.with_extension("tmp");
        std::fs::write(
            &temp,
            serde_json::to_vec_pretty(&self.json()).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(temp, path).map_err(|e| e.to_string())
    }
}
pub fn shortcut(ctx: &egui::Context, key: Key, keyboard_owned: bool) -> bool {
    let function_key = key
        .name()
        .strip_prefix('F')
        .is_some_and(|name| name.parse::<u8>().is_ok());
    if keyboard_owned && !function_key {
        return false;
    }
    ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key))
}
/// Setting name on the left, its control on the right.
fn row(ui: &mut egui::Ui, label: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.label(egui::RichText::new(label).color(theme::PARCHMENT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
    let y = ui.min_rect().bottom() + 1.0;
    ui.painter().hline(
        ui.max_rect().x_range(),
        y,
        egui::Stroke::new(1.0_f32, theme::LINE.gamma_multiply(0.45)),
    );
}
#[derive(Default)]
pub struct Preferences {
    pub active: Settings,
    draft: Settings,
    message: String,
    /// A cue the player asked to hear.
    pub sample: Option<Cue>,
    /// A volume is still being dragged.
    unsaved: bool,
}
impl Preferences {
    pub fn load() -> Self {
        let current = Path::new(FILE);
        // Until settings are applied here, use those of an earlier version.
        let earlier = player_files::earlier_folders()
            .iter()
            .map(|folder| folder.join("ui-settings.json"))
            .find(|path| path.exists());
        let path = match &earlier {
            Some(earlier) if !current.exists() => earlier,
            _ => current,
        };
        let (active, message) = if path.exists() {
            match Settings::read(path) {
                Ok(settings) => (settings, String::new()),
                Err(error) => (
                    Settings::default(),
                    format!(
                        "Invalid preferences: {error}. Defaults are active; the file is retained until you apply new settings."
                    ),
                ),
            }
        } else {
            (Settings::default(), String::new())
        };
        Self {
            draft: active.clone(),
            active,
            message,
            sample: None,
            unsaved: false,
        }
    }
    /// Sound settings apply while they are being changed. The file follows if `write` is set.
    pub fn keep_sound(&mut self, write: bool) {
        self.draft.sound = self.active.sound;
        if write && let Err(error) = self.active.write(Path::new(FILE)) {
            self.message = format!("The sound settings could not be saved: {error}");
        }
    }
    fn sound(&mut self, ui: &mut egui::Ui, write: bool) {
        heading(ui, "Sound");
        let before = self.active.sound;
        let s = &mut self.active.sound;
        let mut settled = true;
        for (label, volume, sample) in [
            ("Volume", &mut s.master, None),
            ("Buttons and orders", &mut s.interface, Some(Cue::Order)),
            ("News and events", &mut s.events, Some(Cue::LawPassed)),
            ("Background", &mut s.ambience, None),
        ] {
            row(ui, label, |ui| {
                let hint = if s.mute {
                    "Sound is muted"
                } else {
                    "Hear an example"
                };
                match sample {
                    Some(cue) => {
                        let test = ui.add_enabled(!s.mute, egui::Button::new("Test"));
                        if test
                            .on_hover_text(hint)
                            .on_disabled_hover_text(hint)
                            .clicked()
                        {
                            self.sample = Some(cue);
                        }
                    }
                    None => {
                        // As wide as the button on the other rows.
                        ui.allocate_space(egui::vec2(46.0, 1.0));
                    }
                }
                let slider = ui.add(egui::Slider::new(volume, 0..=100).suffix("%"));
                settled &= !slider.dragged();
            });
        }
        row(ui, "Mute all sound", |ui| {
            ui.checkbox(&mut s.mute, "");
        });
        row(ui, "Mute when you switch windows", |ui| {
            ui.checkbox(&mut s.mute_in_background, "");
        });
        let changed = before != self.active.sound;
        self.unsaved |= changed;
        if self.unsaved && settled {
            self.unsaved = false;
            self.keep_sound(write);
        }
    }
    /// `write` lets sound settings reach the disk at once.
    pub fn show(&mut self, ui: &mut egui::Ui, write: bool) {
        page(
            ui,
            "gear",
            "Settings",
            "Controls, display, sound and comfort",
        );
        heading(ui, "Keys");
        for (label, key) in [
            ("Pause / play", &mut self.draft.pause),
            ("Save", &mut self.draft.save),
            ("Load", &mut self.draft.load),
            ("Next important event", &mut self.draft.next_event),
        ] {
            row(ui, label, |ui| {
                egui::ComboBox::from_id_salt(label)
                    .selected_text(key.name())
                    .show_ui(ui, |ui| {
                        for candidate in Key::ALL.iter().filter(|k| allowed(**k)) {
                            ui.selectable_value(key, *candidate, candidate.name());
                        }
                    });
            });
        }
        for (label, key) in [
            ("Settings", "F1"),
            ("Close what is open, then the game menu", "Esc"),
            ("Back and forward", "Alt + arrows"),
            ("Map modes", "Alt + 1 to 6"),
            ("Next trouble spot", "Full stop (.)"),
            ("Only the map", "F10"),
            ("Cheat console", "Key left of 1 (`)"),
        ] {
            row(ui, label, |ui| {
                ui.label(egui::RichText::new(key).color(theme::MUTED));
            });
        }
        heading(ui, "Display");
        row(ui, "Interface scale", |ui| {
            ui.add(egui::Slider::new(&mut self.draft.ui_scale, 0.75..=2.0));
        });
        row(ui, "Pause when you switch windows", |ui| {
            ui.checkbox(&mut self.draft.pause_on_focus_loss, "");
        });
        row(ui, "Show sums in", |ui| {
            ui.selectable_value(&mut self.draft.own_money, false, "US dollars");
            ui.selectable_value(&mut self.draft.own_money, true, "Own currency")
                .on_hover_text(crate::sums::EXPLAINED);
        });
        for (label, about, on) in self.draft.map.entries() {
            row(ui, label, |ui| {
                ui.checkbox(on, "").on_hover_text(about);
            });
        }
        self.sound(ui, write);
        ui.add_space(8.0);
        let validation = self.draft.validate();
        if let Err(error) = &validation {
            callout(ui, theme::WARN, error);
        }
        ui.horizontal(|ui| {
            if theme::primary_button(ui, validation.is_ok(), "Apply settings").clicked() {
                self.active = self.draft.clone();
                ui.ctx().set_zoom_factor(self.active.ui_scale);
                self.message = match self.active.write(Path::new(FILE)) {
                    Ok(()) => "Saved. Your campaign is unchanged.".into(),
                    Err(error) => {
                        format!("Applied for now, but the settings could not be saved: {error}")
                    }
                };
            }
            if ui.button("Restore defaults").clicked() {
                self.draft = Settings::default();
                self.active.sound = self.draft.sound;
                self.keep_sound(write);
            }
        });
        if !self.message.is_empty() {
            callout(ui, theme::INFO, &self.message);
        }
        heading(ui, "Saved campaigns");
        menu::save_folder_line(ui);
        ui.fine("Charts list their exact values and map overlays carry numbers. Interface scale adds to your system's own scaling. Screen-reader support and translations are unfinished.");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_roundtrip_and_reject_conflicts_or_reserved_navigation() {
        let mut settings = Settings {
            pause: Key::P,
            save: Key::F6,
            load: Key::F8,
            ..Default::default()
        };
        assert_eq!(Settings::parse(&settings.json()).unwrap(), settings);
        settings.load = Key::F6;
        assert!(settings.validate().is_err());
        settings.load = Key::Tab;
        assert!(settings.validate().is_err());
        settings.load = Key::F8;
        settings.ui_scale = f32::NAN;
        assert!(settings.validate().is_err());
    }
    #[test]
    fn files_from_before_the_sound_settings_still_load() {
        let mut old = Settings::default().json();
        old.as_object_mut().unwrap().remove("sound");
        old.as_object_mut().unwrap().remove("own_money");
        assert_eq!(Settings::parse(&old).unwrap(), Settings::default());
        old["sound"] = json!({"master": 900, "events": "loud", "mute": true});
        let sound = Settings::parse(&old).unwrap().sound;
        let base = audio::Settings::default();
        assert_eq!((sound.master, sound.events), (100, base.events));
        assert!(sound.mute);
        let changed = Settings {
            sound,
            ..Default::default()
        };
        assert_eq!(Settings::parse(&changed.json()).unwrap(), changed);
    }
}
