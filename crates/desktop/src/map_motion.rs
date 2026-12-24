//! How the map moves: throwing, slow ambient motion, and the
//! player's comfort choices. Nothing here is saved with a campaign.
use super::canvas::Frame;
use eframe::egui::{self, Vec2};
use serde_json::{Value, json};
use std::time::Duration;

/// Seconds after which every ambient movement repeats, so the clock can wrap unseen.
pub(super) const PERIOD: f64 = 1200.0;
/// Pause between frames that only move the sea or a pulse.
const AMBIENT: Duration = Duration::from_millis(50);
/// A frame this slow, several times in a row, means the machine has better things to do.
const TIRED: f32 = 0.120;
/// Seconds to wait before trying again.
const REST: f64 = 120.0;

/// Map comfort settings. All off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Comfort {
    /// No drifting sea, pulses, throwing or gliding.
    pub still: bool,
    /// Skips fine relief and waves for weak graphics chips.
    pub light: bool,
    /// Colours that stay apart without red and green.
    pub distinct: bool,
}
impl Comfort {
    pub fn json(&self) -> Value {
        json!({"reduced_motion":self.still,"lower_detail":self.light,"distinct_colours":self.distinct})
    }
    /// Settings written before these choices existed keep the defaults.
    pub fn parse(value: &Value) -> Result<Self, String> {
        let read = |name: &str| match &value[name] {
            Value::Null => Ok(false),
            Value::Bool(on) => Ok(*on),
            _ => Err(format!("Invalid map setting {name}")),
        };
        Ok(Self {
            still: read("reduced_motion")?,
            light: read("lower_detail")?,
            distinct: read("distinct_colours")?,
        })
    }
    /// Label, explanation and value of each choice, for the settings page.
    pub fn entries(&mut self) -> [(&'static str, &'static str, &mut bool); 3] {
        [
            (
                "Reduced map motion",
                "Stills the sea and the pulsing marks, and moves the camera without gliding.",
                &mut self.still,
            ),
            (
                "Lower map detail",
                "Skips fine relief, waves and shore light. Helps on weak graphics chips.",
                &mut self.light,
            ),
            (
                "Colour-blind safe map",
                "Map modes run from orange to blue instead of red to green.",
                &mut self.distinct,
            ),
        ]
    }
}

/// Camera movement that outlasts the hand.
#[derive(Clone, Copy, Default)]
pub(super) struct Motion {
    /// Points per second.
    glide: Vec2,
}
impl Motion {
    pub fn stop(&mut self) {
        *self = Self::default();
    }
    pub fn throw(&mut self, velocity: Vec2) {
        // A slow release is a placement, not a throw.
        self.glide = if velocity.length() < 140.0 {
            Vec2::ZERO
        } else {
            velocity.normalized() * velocity.length().min(2600.0)
        };
    }
    /// The next frame of any movement under way; `None` leaves the camera untouched.
    pub fn step(&mut self, frame: Frame, dt: f32) -> Option<Frame> {
        if self.glide == Vec2::ZERO {
            return None;
        }
        let dt = dt.min(0.05);
        let d = self.glide * dt / frame.scale;
        let mut next = frame;
        next.center = [frame.center[0] - d.x, frame.center[1] + d.y];
        self.glide *= (-dt * 4.2).exp();
        if self.glide.length() < 14.0 {
            self.glide = Vec2::ZERO;
        }
        Some(next)
    }
}

/// The clock of slow things. It rests on a machine that cannot keep up.
#[derive(Clone, Copy, Default)]
pub(super) struct Ambience {
    time: f64,
    slow: u8,
    tired_until: f64,
    was: Option<Comfort>,
}
impl Ambience {
    /// Seconds for this frame, and a request for the next one. `lively` keeps pulses going
    /// where the sea itself is not drawn by the graphics chip.
    pub fn tick(&mut self, ctx: &egui::Context, comfort: Comfort, lively: bool) -> f32 {
        if self.was != Some(comfort) {
            (self.was, self.slow, self.tired_until) = (Some(comfort), 0, 0.0);
        }
        let (now, dt, focused) = ctx.input(|i| (i.time, i.unstable_dt, i.focused));
        if comfort.still || now < self.tired_until || !focused || !lively {
            return self.time as f32;
        }
        self.slow = if dt > TIRED && dt < 1.0 {
            self.slow + 1
        } else {
            self.slow.saturating_sub(2)
        };
        if self.slow > 40 {
            (self.slow, self.tired_until) = (0, now + REST);
        }
        self.time = now % PERIOD;
        ctx.request_repaint_after(AMBIENT);
        self.time as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Camera;
    use eframe::egui::{Pos2, Rect};

    fn frame() -> Frame {
        Frame::new(
            Camera {
                longitude: 10.0,
                latitude: 40.0,
                zoom: 4.0,
            },
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 1000.0)),
        )
    }
    #[test]
    fn thrown_maps_come_to_rest_and_still_ones_are_left_alone() {
        let mut motion = Motion::default();
        assert!(motion.step(frame(), 0.016).is_none());
        motion.throw(Vec2::new(60.0, 0.0));
        assert!(motion.step(frame(), 0.016).is_none(), "a slow release");
        motion.throw(Vec2::new(900.0, 0.0));
        let mut at = frame();
        let mut steps = 0;
        while let Some(next) = motion.step(at, 0.016) {
            assert!(next.center[0] < at.center[0]);
            at = next;
            steps += 1;
            assert!(steps < 400, "a throw must end");
        }
        assert!(steps > 10);
    }
    #[test]
    fn comfort_choices_roundtrip_and_older_files_keep_defaults() {
        let choice = Comfort {
            still: true,
            light: false,
            distinct: true,
        };
        assert_eq!(Comfort::parse(&choice.json()).unwrap(), choice);
        assert_eq!(Comfort::parse(&Value::Null).unwrap(), Comfort::default());
        assert!(Comfort::parse(&json!({"reduced_motion":"yes"})).is_err());
    }
}
