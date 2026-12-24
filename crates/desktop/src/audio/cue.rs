//! Every sound the game can make, named by what it means, with its files and manners.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cue {
    Press,
    Tab,
    Open,
    Close,
    Order,
    Refused,
    Step,
    Country,
    Clock,
    Pause,
    Saved,
    Loaded,
    Letter,
    Decision,
    Notice,
    Alarm,
    Election,
    LawPassed,
    LawFailed,
    TreatySigned,
    TreatyBroken,
    Crisis,
    Brink,
    War,
    Battle,
    Peace,
    Coup,
    Protest,
    Technology,
    Building,
    Agenda,
    Achievement,
    Nuclear,
    Spy,
}
/// Groups with a volume of their own. The background is the third.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Interface,
    Events,
}
/// The room the player is sitting in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bed {
    Calm,
    Tense,
    War,
}
type Takes = &'static [&'static [u8]];
pub struct Manner {
    /// One is picked at random, never the same twice running.
    pub takes: Takes,
    pub group: Group,
    /// Higher speaks first and is the last to be cut short.
    pub priority: u8,
    /// Seconds before the same cue may sound again.
    pub rest: f64,
    /// Largest random change of pitch. Tuned cues stay in key with each other.
    pub sway: f32,
}
macro_rules! sound {
    ($name:literal) => {
        include_bytes!(concat!("../../assets/sounds/", $name, ".wav"))
    };
}
impl Cue {
    pub const ALL: [Self; 34] = [
        Self::Press,
        Self::Tab,
        Self::Open,
        Self::Close,
        Self::Order,
        Self::Refused,
        Self::Step,
        Self::Country,
        Self::Clock,
        Self::Pause,
        Self::Saved,
        Self::Loaded,
        Self::Letter,
        Self::Decision,
        Self::Notice,
        Self::Alarm,
        Self::Election,
        Self::LawPassed,
        Self::LawFailed,
        Self::TreatySigned,
        Self::TreatyBroken,
        Self::Crisis,
        Self::Brink,
        Self::War,
        Self::Battle,
        Self::Peace,
        Self::Coup,
        Self::Protest,
        Self::Technology,
        Self::Building,
        Self::Agenda,
        Self::Achievement,
        Self::Nuclear,
        Self::Spy,
    ];
    pub fn manner(self) -> Manner {
        let desk = |takes: Takes, priority, rest| Manner {
            takes,
            group: Group::Interface,
            priority,
            rest,
            sway: 0.035,
        };
        let world = |takes: Takes, priority, rest| Manner {
            takes,
            group: Group::Events,
            priority,
            rest,
            sway: 0.004,
        };
        match self {
            Self::Press => desk(
                &[sound!("press_1"), sound!("press_2"), sound!("press_3")],
                3,
                0.04,
            ),
            Self::Step => desk(&[sound!("step_1"), sound!("step_2")], 2, 0.07),
            Self::Country => desk(&[sound!("country")], 4, 0.05),
            Self::Open => desk(&[sound!("open")], 5, 0.1),
            Self::Close => desk(&[sound!("close")], 5, 0.1),
            Self::Tab => desk(&[sound!("tab_1"), sound!("tab_2")], 6, 0.08),
            Self::Clock => desk(&[sound!("clock")], 7, 0.05),
            Self::Pause => desk(&[sound!("pause")], 7, 0.1),
            Self::Order => desk(&[sound!("order_1"), sound!("order_2")], 9, 0.1),
            Self::Refused => desk(&[sound!("refused")], 9, 0.2),
            Self::Saved => desk(&[sound!("saved")], 9, 0.3),
            Self::Loaded => desk(&[sound!("loaded")], 9, 0.3),

            Self::Notice => world(&[sound!("notice")], 20, 20.0),
            Self::Letter => world(&[sound!("letter")], 30, 6.0),
            Self::Building => world(&[sound!("building")], 34, 10.0),
            Self::Technology => world(&[sound!("technology")], 35, 10.0),
            Self::Protest => world(&[sound!("protest")], 38, 40.0),
            Self::Battle => world(&[sound!("battle")], 40, 45.0),
            Self::Spy => world(&[sound!("spy")], 41, 12.0),
            Self::Agenda => world(&[sound!("agenda")], 42, 5.0),
            Self::LawPassed => world(&[sound!("law_passed")], 45, 5.0),
            Self::LawFailed => world(&[sound!("law_failed")], 46, 5.0),
            Self::Decision => world(&[sound!("decision")], 50, 4.0),
            Self::TreatySigned => world(&[sound!("treaty_signed")], 55, 6.0),
            Self::Alarm => world(&[sound!("alarm")], 60, 20.0),
            Self::Election => world(&[sound!("election")], 65, 10.0),
            Self::TreatyBroken => world(&[sound!("treaty_broken")], 70, 6.0),
            Self::Achievement => world(&[sound!("achievement")], 72, 6.0),
            Self::Crisis => world(&[sound!("crisis")], 75, 8.0),
            Self::Peace => world(&[sound!("peace")], 80, 8.0),
            Self::Brink => world(&[sound!("brink")], 85, 10.0),
            Self::Coup => world(&[sound!("coup")], 90, 10.0),
            Self::War => world(&[sound!("war")], 95, 8.0),
            Self::Nuclear => world(&[sound!("nuclear")], 100, 10.0),
        }
    }
}
impl Bed {
    pub const ALL: [Self; 3] = [Self::Calm, Self::Tense, Self::War];
    pub fn file(self) -> &'static [u8] {
        match self {
            Self::Calm => sound!("bed_calm"),
            Self::Tense => sound!("bed_tense"),
            Self::War => sound!("bed_war"),
        }
    }
}
