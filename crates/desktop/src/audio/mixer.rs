//! Adds the playing sounds together. Runs on the sound card's thread and never waits.
use super::{
    cue::{Bed, Cue, Group},
    wav::{self, Clip},
};
use std::sync::Arc;

/// How loud each group is, from 0 to 1. All zero is silence.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Levels {
    pub interface: f32,
    pub events: f32,
    pub ambience: f32,
}
impl Levels {
    fn of(&self, group: Group) -> f32 {
        match group {
            Group::Interface => self.interface,
            Group::Events => self.events,
        }
    }
}
/// One request to make a sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub cue: Cue,
    pub take: usize,
    pub gain: f32,
    /// Playing speed: above 1 is higher and shorter.
    pub speed: f32,
    /// Seconds to wait first.
    pub delay: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Play(Play),
    Levels(Levels),
    Bed(Bed),
}
/// Every sound, unpacked once.
pub struct Bank {
    cues: Vec<(Cue, Vec<Arc<Clip>>)>,
    beds: Vec<(Bed, Arc<Clip>)>,
}
impl Bank {
    pub fn load(cues: &[Cue]) -> Self {
        let clip = |data| wav::read(data).map(Arc::new);
        Self {
            cues: cues
                .iter()
                .map(|cue| {
                    let takes = cue.manner().takes.iter().copied();
                    (*cue, takes.filter_map(clip).collect())
                })
                .collect(),
            beds: Bed::ALL
                .into_iter()
                .filter_map(|bed| Some((bed, clip(bed.file())?)))
                .collect(),
        }
    }
    pub fn clip(&self, cue: Cue, take: usize) -> Option<&Arc<Clip>> {
        let (_, takes) = self.cues.iter().find(|(c, _)| *c == cue)?;
        takes.get(take % takes.len().max(1))
    }
}
/// Sounds at once, beds aside.
pub const VOICES: usize = 10;
/// Seconds to fade a sound that has to make way.
const RELEASE: f32 = 0.03;
/// Seconds to follow a volume slider or the mute button.
const GLIDE: f32 = 0.06;
/// Seconds to pass from one bed to the next.
const CROSS: f32 = 5.0;
/// Share of the bed that is left while something important sounds.
const DUCK: f32 = 0.35;
/// From this level upwards the sum is rounded off so that it never clips.
const KNEE: f32 = 0.7;

struct Voice {
    clip: Arc<Clip>,
    group: Group,
    priority: u8,
    at: f64,
    step: f64,
    gain: f32,
    /// Frames still to wait.
    wait: u32,
    /// Falls from 1 to 0 once the voice has been told to go.
    left: f32,
    leaving: bool,
}
struct Loop {
    bed: Bed,
    clip: Arc<Clip>,
    at: f64,
    gain: f32,
}
pub struct Mixer {
    bank: Arc<Bank>,
    rate: f32,
    voices: Vec<Voice>,
    beds: Vec<Loop>,
    bed: Option<Bed>,
    wanted: Levels,
    now: Levels,
    duck: f32,
}
impl Mixer {
    pub fn new(bank: Arc<Bank>, rate: u32) -> Self {
        Self {
            bank,
            rate: rate.max(8_000) as f32,
            voices: Vec::with_capacity(VOICES * 2),
            beds: Vec::with_capacity(Bed::ALL.len()),
            bed: None,
            wanted: Levels::default(),
            now: Levels::default(),
            duck: 1.0,
        }
    }
    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Levels(levels) => self.wanted = levels,
            Command::Bed(bed) => {
                self.bed = Some(bed);
                if self.beds.iter().all(|l| l.bed != bed)
                    && let Some((_, clip)) = self.bank.beds.iter().find(|(b, _)| *b == bed)
                {
                    let (clip, at, gain) = (clip.clone(), 0.0, 0.0);
                    self.beds.push(Loop {
                        bed,
                        clip,
                        at,
                        gain,
                    });
                }
            }
            Command::Play(play) => self.play(play),
        }
    }
    fn play(&mut self, play: Play) {
        let Some(clip) = self.bank.clip(play.cue, play.take).cloned() else {
            return;
        };
        let manner = play.cue.manner();
        // Nobody would hear it, and it must not start halfway when the sound comes back.
        if self.wanted.of(manner.group) <= 0.0 {
            return;
        }
        if self.sounding() >= VOICES {
            let weakest = self
                .voices
                .iter_mut()
                .filter(|v| !v.leaving)
                .min_by_key(|v| v.priority)
                .expect("the voices are full");
            if weakest.priority > manner.priority {
                return;
            }
            weakest.leaving = true;
        }
        // Voices that are already fading may overlap, but not without end.
        if self.voices.len() >= VOICES * 2 {
            return;
        }
        self.voices.push(Voice {
            step: f64::from(clip.rate) / f64::from(self.rate) * f64::from(play.speed),
            clip,
            group: manner.group,
            priority: manner.priority,
            at: 0.0,
            gain: play.gain,
            wait: (play.delay.max(0.0) * self.rate) as u32,
            left: 1.0,
            leaving: false,
        });
    }
    /// Sounds that have not been told to go.
    pub fn sounding(&self) -> usize {
        self.voices.iter().filter(|v| !v.leaving).count()
    }
    /// The next stretch of sound, as frames of left and right.
    pub fn frame(&mut self) -> [f32; 2] {
        let glide = 1.0 / (GLIDE * self.rate);
        for (now, wanted) in [
            (&mut self.now.interface, self.wanted.interface),
            (&mut self.now.events, self.wanted.events),
            (&mut self.now.ambience, self.wanted.ambience),
        ] {
            *now += (wanted - *now).clamp(-glide, glide);
        }
        let mut sum = [0.0_f32; 2];
        let mut important = false;
        let release = 1.0 / (RELEASE * self.rate);
        for v in &mut self.voices {
            if v.wait > 0 {
                v.wait -= 1;
                if v.leaving {
                    v.left = 0.0;
                }
                continue;
            }
            important |= v.group == Group::Events;
            if v.leaving {
                v.left -= release;
            }
            let gain = v.gain * v.left.max(0.0) * self.now.of(v.group);
            let frame = between(&v.clip, v.at, false);
            sum[0] += frame[0] * gain;
            sum[1] += frame[1] * gain;
            v.at += v.step;
        }
        self.voices
            .retain(|v| v.left > 0.0 && v.at < v.clip.frames() as f64);
        let target = if important { DUCK } else { 1.0 };
        let pace = 1.0 / (0.6 * self.rate);
        self.duck += (target - self.duck).clamp(-pace, pace);
        let cross = 1.0 / (CROSS * self.rate);
        for l in &mut self.beds {
            let target = if self.bed == Some(l.bed) { 1.0 } else { 0.0 };
            l.gain += (target - l.gain).clamp(-cross, cross);
            // Equal power, so that the room does not dip halfway.
            let gain = (l.gain * std::f32::consts::FRAC_PI_2).sin() * self.now.ambience * self.duck;
            let frame = between(&l.clip, l.at, true);
            sum[0] += frame[0] * gain;
            sum[1] += frame[1] * gain;
            l.at = (l.at + f64::from(l.clip.rate) / f64::from(self.rate))
                % l.clip.frames().max(1) as f64;
        }
        let bed = self.bed;
        self.beds.retain(|l| l.gain > 0.0 || bed == Some(l.bed));
        sum.map(soften)
    }
}
fn soften(x: f32) -> f32 {
    if x.abs() <= KNEE {
        x
    } else {
        let over = (x.abs() - KNEE) / (1.0 - KNEE);
        (KNEE + (1.0 - KNEE) * over.tanh()).copysign(x)
    }
}
/// The clip between two of its frames, on a smooth curve through four.
fn between(clip: &Clip, at: f64, round: bool) -> [f32; 2] {
    let whole = at as usize;
    let t = (at - whole as f64) as f32;
    let n = clip.frames();
    let get = |ahead: usize| {
        // One frame back, so that the curve has a point before it.
        let i = whole + ahead;
        match (i.checked_sub(1), round) {
            (Some(i), true) => clip.frame(i % n.max(1)),
            (Some(i), false) => clip.frame(i),
            (None, true) => clip.frame(n.saturating_sub(1)),
            (None, false) => [0.0; 2],
        }
    };
    let (a, b, c, d) = (get(0), get(1), get(2), get(3));
    std::array::from_fn(|s| {
        let (a, b, c, d) = (a[s], b[s], c[s], d[s]);
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    })
}
