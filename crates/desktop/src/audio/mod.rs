//! Sound. The game names what happened with a [`Cue`]; this module decides whether it is heard and
//! mixes it. It reads the world and never changes it, and nothing of it is saved in a campaign.
//!
//! `cue` lists the sounds, `listen` turns happenings into cues, `mixer` adds them together and
//! `output` hands the result to the sound card. Until [`Sound::start`] is called, and wherever
//! there is no sound card, all of it runs in silence.
mod cue;
mod listen;
mod mixer;
mod output;
#[cfg(test)]
mod tests;
mod wav;

pub use cue::Cue;
use cue::{Bed, Group};
use eframe::egui;
use listen::{Listener, Scene, Touch};
use mixer::{Command, Levels, Play};

/// The player's choices. Volumes are percentages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub master: u8,
    pub interface: u8,
    pub events: u8,
    pub ambience: u8,
    pub mute: bool,
    pub mute_in_background: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            master: 80,
            interface: 70,
            events: 80,
            ambience: 50,
            mute: false,
            mute_in_background: true,
        }
    }
}
impl Settings {
    fn levels(&self, focused: bool) -> Levels {
        if self.mute || (self.mute_in_background && !focused) {
            return Levels::default();
        }
        // The ear hears ratios, so half a slider has to be a quarter of the signal.
        let gain = |own: u8| {
            let part = f32::from(own.min(100)) * f32::from(self.master.min(100)) / 10_000.0;
            part * part
        };
        Levels {
            interface: gain(self.interface),
            events: gain(self.events),
            ambience: gain(self.ambience),
        }
    }
}
/// The game's voice.
#[derive(Default)]
pub struct Sound {
    output: Option<output::Output>,
    listener: Listener,
    /// Cues the game named since the last frame.
    asked: Vec<Cue>,
    levels: Option<Levels>,
    bed: Option<Bed>,
    chance: u64,
    /// The take each cue used last.
    takes: Vec<(Cue, usize)>,
    #[cfg(test)]
    pub played: Vec<Cue>,
}
impl Sound {
    /// Begin to look for a sound card, on a thread of its own.
    pub fn start(&mut self) {
        self.output = output::Output::start();
    }
    pub fn started(&self) -> bool {
        self.output.is_some()
    }
    /// Name something that happened under the player's hand.
    pub fn say(&mut self, cue: Cue) {
        self.asked.push(cue);
    }
    /// `done` if it went well, the dull knock if not.
    pub fn answer(&mut self, done: Cue, well: bool) {
        self.say(if well { done } else { Cue::Refused });
    }
    /// A campaign was begun or loaded.
    pub fn campaign_opened(&mut self) {
        self.listener.forget();
        self.say(Cue::Loaded);
    }
    fn dice(&mut self) -> f32 {
        // A small xorshift; good enough to keep two clicks from sounding the same.
        let mut x = match self.chance {
            0 => 0x9E37_79B9_7F4A_7C15,
            x => x,
        };
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.chance = x;
        (x >> 40) as f32 / (1_u32 << 24) as f32
    }
    fn send(&self, command: Command) {
        if let Some(output) = &self.output {
            output.send(command);
        }
    }
    fn play(&mut self, wish: listen::Wish) {
        let manner = wish.cue.manner();
        let count = manner.takes.len();
        let last = self.takes.iter().position(|(cue, _)| *cue == wish.cue);
        let mut take = (self.dice() * count as f32) as usize % count;
        if let Some(at) = last
            && self.takes.remove(at).1 == take
        {
            take = (take + 1) % count;
        }
        self.takes.push((wish.cue, take));
        let speed = wish.speed * (1.0 + manner.sway * (self.dice() * 2.0 - 1.0));
        // Up to one and a half decibels either way for the small sounds.
        let level = if manner.group == Group::Interface {
            10_f32.powf((self.dice() * 2.0 - 1.0) * 1.5 / 20.0)
        } else {
            1.0
        };
        #[cfg(test)]
        self.played.push(wish.cue);
        self.send(Command::Play(Play {
            cue: wish.cue,
            take,
            gain: wish.gain * level,
            speed,
            delay: wish.delay,
        }));
    }
    fn set_levels(&mut self, levels: Levels) {
        if self.levels != Some(levels) {
            self.levels = Some(levels);
            self.send(Command::Levels(levels));
        }
    }
}
/// What was touched this frame: anything that reports itself, and any painted button that does not.
fn touch(ctx: &egui::Context) -> Touch {
    use egui::{WidgetType, output::OutputEvent};
    let told = ctx.output(|o| {
        o.events.iter().find_map(|event| match event {
            OutputEvent::Clicked(info) if info.typ != WidgetType::TextEdit => Some(Touch::Press),
            OutputEvent::ValueChanged(info)
                if matches!(info.typ, WidgetType::Slider | WidgetType::DragValue) =>
            {
                Some(Touch::Step)
            }
            _ => None,
        })
    });
    told.unwrap_or_else(|| {
        let screen = ctx.content_rect().area();
        let small = ctx
            .interaction_snapshot(|s| s.clicked)
            .and_then(|id| ctx.read_response(id))
            // The map, a window's ground and text under the pointer are not buttons.
            .is_some_and(|r| r.sense.senses_click() && r.rect.area() < screen * 0.06);
        let typing = ctx.wants_keyboard_input();
        if small && !typing {
            Touch::Press
        } else {
            Touch::None
        }
    })
}
impl crate::GameApp {
    /// Look at the finished frame and let it be heard.
    pub(crate) fn sound(&mut self, ctx: &egui::Context) {
        let (now, focused) = ctx.input(|i| (i.time, i.focused));
        let levels = self.preferences.active.sound.levels(focused);
        self.audio.set_levels(levels);
        let bed = listen::bed(self.world.as_ref());
        if self.audio.bed != Some(bed) {
            self.audio.bed = Some(bed);
            self.audio.send(Command::Bed(bed));
        }
        if let Some(cue) = self.preferences.sample.take() {
            self.audio.say(cue);
        }
        let scene = Scene {
            world: self.world.as_ref(),
            screen: (self.tab != crate::Tab::Overview).then_some(self.tab as u8),
            selected: &self.selected.0,
            speed: self.speed,
            halted: self.shell.interrupted || !focused,
            window: self.new_setup.is_some()
                || self.shell.browse_saves
                || !self.recovery.is_empty(),
            touch: touch(ctx),
        };
        let content = &self.content;
        let alerts = |world: &sim_core::World| {
            use crate::theme::{BAD, WARN};
            crate::grand::alerts::alerts(content, world)
                .into_iter()
                .filter(|a| a.color == BAD || a.color == WARN)
                // A figure that moves is not a new alert.
                .map(|a| (a.color == BAD, a.title.replace(char::is_numeric, "")))
                .collect()
        };
        let asked = std::mem::take(&mut self.audio.asked);
        for wish in self.audio.listener.hear(scene, &asked, alerts, now) {
            self.audio.play(wish);
        }
    }
    pub(crate) fn toggle_mute(&mut self) {
        let sound = &mut self.preferences.active.sound;
        sound.mute = !sound.mute;
        self.preferences.keep_sound(self.audio.started());
    }
}
