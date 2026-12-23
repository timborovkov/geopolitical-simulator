//! Turns what happens in the game into cues. Nothing here makes a sound or changes the game.
use super::cue::{Bed, Cue, Group};
use sim_core::{Event, World};
use std::collections::BTreeSet;

/// Where the telling words stand in a report.
#[derive(Clone, Copy)]
enum At {
    Start,
    Within,
    End,
}
/// Whose reports count.
#[derive(Clone, Copy, PartialEq)]
enum Reach {
    Ours,
    Anyone,
}
use At::*;
use Reach::*;
/// The strategy rules report in plain sentences. The first line that fits names the cue; a test
/// checks that every phrase still stands in the rules.
const REPORTS: &[(At, &str, Reach, Cue)] = &[
    (Start, "Nuclear catastrophe", Anyone, Cue::Nuclear),
    (Start, "Nuclear weapons used:", Anyone, Cue::Nuclear),
    (Start, "Nuclear test:", Anyone, Cue::Brink),
    (Start, "Nuclear warning:", Ours, Cue::Alarm),
    (End, "catastrophe.", Anyone, Cue::Nuclear),
    (Within, " declares war on ", Anyone, Cue::War),
    (End, " on the brink of war.", Anyone, Cue::Brink),
    (Start, "Nuclear ladder: The brink", Anyone, Cue::Brink),
    (End, ": the brink.", Anyone, Cue::Brink),
    (Start, "Nuclear ladder: ", Ours, Cue::Alarm),
    (Start, "Crisis: ", Anyone, Cue::Crisis),
    (Start, "The crisis over the demand", Ours, Cue::Crisis),
    (Within, ": white peace between ", Anyone, Cue::Peace),
    (Within, " defeats ", Anyone, Cue::Peace),
    (Within, " settle. ", Anyone, Cue::Peace),
    (End, " signs your terms.", Ours, Cue::Peace),
    (End, " accepts your peace terms.", Ours, Cue::Peace),
    (
        Within,
        " settle their crisis over ",
        Anyone,
        Cue::TreatySigned,
    ),
    (Start, "Tanks leave their barracks", Ours, Cue::Coup),
    (
        Start,
        "The square is full and will not empty",
        Ours,
        Cue::Coup,
    ),
    (Start, "The government falls", Ours, Cue::Coup),
    (
        Start,
        "The inner circle turns on the leader",
        Ours,
        Cue::Coup,
    ),
    (End, " has fallen.", Anyone, Cue::Coup),
    (Start, "Ambition fulfilled", Ours, Cue::Achievement),
    (Start, "Achievement: ", Ours, Cue::Achievement),
    (Within, " wins the presidency ", Ours, Cue::Election),
    (Within, " comes first with ", Ours, Cue::Election),
    (Start, "The regions vote. ", Ours, Cue::Election),
    (Start, "Regional elections: ", Ours, Cue::Election),
    (Start, "New law: ", Ours, Cue::LawPassed),
    (Start, "The country votes yes: ", Ours, Cue::LawPassed),
    (Start, "The country votes no: ", Ours, Cue::LawFailed),
    (
        End,
        " is dead. Its opponents outlasted it.",
        Ours,
        Cue::LawFailed,
    ),
    (
        Within,
        " breaks its treaty with ",
        Anyone,
        Cue::TreatyBroken,
    ),
    (Start, "War tears up the treaty", Ours, Cue::TreatyBroken),
    (
        Within,
        " will leave your alliance on ",
        Ours,
        Cue::TreatyBroken,
    ),
    (Within, "The alliance is over", Ours, Cue::TreatyBroken),
    (
        Within,
        " breaks off diplomatic relations ",
        Ours,
        Cue::TreatyBroken,
    ),
    (Within, " signed with ", Ours, Cue::TreatySigned),
    (End, " renewed.", Ours, Cue::TreatySigned),
    (Within, " are allied on new terms", Ours, Cue::TreatySigned),
    (
        Within,
        " accepts your invitation to the ",
        Ours,
        Cue::TreatySigned,
    ),
    (Within, " imposes sanctions on you", Ours, Cue::Alarm),
    (Start, "National crisis. ", Ours, Cue::Alarm),
    (Start, "Confidence warning ", Ours, Cue::Alarm),
    (
        Start,
        "Officers have begun to meet in private",
        Ours,
        Cue::Alarm,
    ),
    (
        Start,
        "The house brings the government down",
        Ours,
        Cue::Alarm,
    ),
    (Within, " are arrested and expelled", Ours, Cue::Spy),
    (Within, " are caught at work", Ours, Cue::Spy),
    (Within, "your agents are caught", Ours, Cue::Spy),
    (Within, "your agents are paraded", Ours, Cue::Spy),
    (Within, " convicts an official ", Ours, Cue::Spy),
    (Within, " is found and closed", Ours, Cue::Spy),
    (Within, " finds your listening post", Ours, Cue::Spy),
    (Within, " breaks up part of your network", Ours, Cue::Spy),
    (Within, " is arrested in ", Ours, Cue::Spy),
    (Within, " is in your custody. ", Ours, Cue::Spy),
    (Within, ". War score ", Ours, Cue::Battle),
    (Start, "Campaign in ", Ours, Cue::Battle),
    (Within, " occupies ", Ours, Cue::Battle),
    (Start, "The blockade is broken", Ours, Cue::Battle),
    (Start, "Attack on the garrison", Ours, Cue::Battle),
    (Within, " rises and drives out ", Ours, Cue::Battle),
    (Start, "A general strike begins. ", Ours, Cue::Protest),
    (Start, "The marches begin. ", Ours, Cue::Protest),
    (
        Start,
        "Protests spread through the cities",
        Ours,
        Cue::Protest,
    ),
    (
        Start,
        "Strikes close ports, schools and depots",
        Ours,
        Cue::Protest,
    ),
    (Within, " march the other way", Ours, Cue::Protest),
    (Start, "National focus complete: ", Ours, Cue::Agenda),
    (Start, "Research complete: ", Ours, Cue::Technology),
    (Start, "Construction complete: ", Ours, Cue::Building),
    (Start, "Decision needed: ", Ours, Cue::Decision),
];
/// What a report sounds like, and whether it concerns the player's own country.
pub fn report(text: &str) -> Option<(Cue, bool)> {
    let (ours, text) = match text.strip_prefix("World news: ") {
        Some(rest) => (false, rest),
        None => (true, text),
    };
    REPORTS
        .iter()
        .find(|(at, words, reach, _)| {
            (ours || *reach == Anyone)
                && match at {
                    Start => text.starts_with(words),
                    Within => text.contains(words),
                    End => text.ends_with(words),
                }
        })
        .map(|(.., cue)| (*cue, ours))
}
/// What the player's hand did this frame, where nothing more telling happened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Touch {
    #[default]
    None,
    Press,
    Step,
}
/// What is on the screen at the end of a frame.
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub world: Option<&'a World>,
    /// The open screen; `None` is the bare map.
    pub screen: Option<u8>,
    pub selected: &'a str,
    /// 0 while the clock stands still.
    pub speed: u32,
    /// The game itself stopped the clock.
    pub halted: bool,
    /// A window over the map: a new campaign, saved games.
    pub window: bool,
    pub touch: Touch,
}
/// A cue to play, before chance has its say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish {
    pub cue: Cue,
    pub gain: f32,
    pub speed: f32,
    pub delay: f32,
}
impl Wish {
    fn new(cue: Cue) -> Self {
        Self {
            cue,
            gain: 1.0,
            speed: 1.0,
            delay: 0.0,
        }
    }
}
/// Alerts as titles, true for the serious ones.
pub type Alerts = BTreeSet<(bool, String)>;
#[derive(Default)]
struct Seen {
    day: u32,
    last: Option<Event>,
    letters: BTreeSet<(u8, u64)>,
    alerts: Alerts,
}

#[derive(Default)]
pub struct Listener {
    screen: Option<u8>,
    selected: String,
    speed: u32,
    window: bool,
    seen: Option<Seen>,
    /// When each cue was last heard.
    heard: Vec<(Cue, f64)>,
    /// Until when the last report holds the floor, and how much it matters.
    floor: (f64, u8),
}
/// The second report of a day has to matter at least this much.
const SECOND: u8 = 50;
/// Seconds between the two.
const GAP: f32 = 1.8;

impl Listener {
    /// Another campaign is on the desk; its past makes no noise.
    pub fn forget(&mut self) {
        self.seen = None;
        self.floor = (0.0, 0);
    }
    /// The cues for this frame. `asked` are cues the game named itself, such as an order given.
    pub fn hear(
        &mut self,
        scene: Scene<'_>,
        asked: &[Cue],
        alerts: impl FnOnce(&World) -> Alerts,
        now: f64,
    ) -> Vec<Wish> {
        let mut wishes = vec![];
        if let Some(wish) = self.desk(scene, asked)
            && self.rested(wish.cue, now)
        {
            wishes.push(wish);
        }
        let news = self.news(scene.world, alerts);
        wishes.extend(self.choose(news, scene.speed, now));
        for wish in &wishes {
            self.heard.retain(|(cue, _)| *cue != wish.cue);
            self.heard.push((wish.cue, now));
        }
        wishes
    }
    fn rested(&self, cue: Cue, now: f64) -> bool {
        let rest = cue.manner().rest;
        !self
            .heard
            .iter()
            .any(|(c, at)| *c == cue && now - at < rest)
    }
    /// One sound for the player's own hand, the most telling there is.
    fn desk(&mut self, scene: Scene<'_>, asked: &[Cue]) -> Option<Wish> {
        let mut found = asked.first().map(|cue| Wish::new(*cue));
        let mut offer = |wish: Wish| {
            found.get_or_insert(wish);
        };
        if scene.speed != self.speed {
            if scene.speed > 0 {
                let speed = 0.88 + 0.09 * (scene.speed.min(5) - 1) as f32;
                offer(Wish {
                    speed,
                    ..Wish::new(Cue::Clock)
                });
            } else if !scene.halted {
                offer(Wish::new(Cue::Pause));
            }
        }
        if scene.window != self.window {
            offer(Wish::new(if scene.window { Cue::Open } else { Cue::Close }));
        }
        if scene.screen != self.screen {
            offer(Wish::new(match (self.screen, scene.screen) {
                (None, _) => Cue::Open,
                (_, None) => Cue::Close,
                _ => Cue::Tab,
            }));
        }
        if scene.selected != self.selected && !self.selected.is_empty() {
            offer(Wish::new(Cue::Country));
        }
        match scene.touch {
            Touch::None => {}
            Touch::Press => offer(Wish::new(Cue::Press)),
            Touch::Step => offer(Wish::new(Cue::Step)),
        }
        self.screen = scene.screen;
        self.speed = scene.speed;
        self.window = scene.window;
        if scene.selected != self.selected {
            scene.selected.clone_into(&mut self.selected);
        }
        found
    }
    /// Everything reported since the last look.
    fn news(
        &mut self,
        world: Option<&World>,
        alerts: impl FnOnce(&World) -> Alerts,
    ) -> Vec<(Cue, bool)> {
        let Some(world) = world else {
            self.seen = None;
            return vec![];
        };
        let last = world.events.last();
        if let Some(seen) = &self.seen
            && seen.day == world.day.units()
            && seen.last.as_ref() == last
        {
            return vec![];
        }
        let now = Seen {
            day: world.day.units(),
            last: last.cloned(),
            letters: letters(world),
            alerts: alerts(world),
        };
        let Some(before) = self.seen.replace(now) else {
            return vec![];
        };
        let now = self.seen.as_ref().expect("just set");
        // Old reports fall off the front of the list, so look for the last known one from the end.
        let known = before
            .last
            .and_then(|event| world.events.iter().rposition(|e| *e == event));
        let fresh = match known {
            Some(at) => &world.events[at + 1..],
            None => {
                let from = world
                    .events
                    .partition_point(|e| e.day.units() <= before.day);
                &world.events[from..]
            }
        };
        let mut found: Vec<_> = fresh
            .iter()
            .filter(|event| event.country == world.player)
            .filter_map(|event| report(&event.text))
            .collect();
        for (kind, _) in now.letters.difference(&before.letters) {
            found.push((
                if *kind == 0 {
                    Cue::Decision
                } else {
                    Cue::Letter
                },
                true,
            ));
        }
        for (serious, _) in now.alerts.difference(&before.alerts) {
            found.push((if *serious { Cue::Alarm } else { Cue::Notice }, true));
        }
        found
    }
    /// Many things can happen on one day, and at full speed days fly past. Only the weightiest
    /// report is heard, with at most one more behind it.
    fn choose(&mut self, news: Vec<(Cue, bool)>, speed: u32, now: f64) -> Vec<Wish> {
        // News from elsewhere matters less than the same news about us.
        let weight = |(cue, ours): (Cue, bool)| {
            let full = cue.manner().priority;
            if ours { full } else { full / 2 }
        };
        let mut news: Vec<_> = news
            .into_iter()
            .filter(|(cue, _)| self.rested(*cue, now))
            .collect();
        news.sort_by_key(|item| std::cmp::Reverse((weight(*item), item.0)));
        news.dedup_by_key(|item| item.0);
        let Some(first) = news.first().copied() else {
            return vec![];
        };
        if now < self.floor.0 && weight(first) <= self.floor.1 {
            return vec![];
        }
        let hold = if speed >= 4 { 5.0 } else { 3.0 };
        self.floor = (now + hold, weight(first));
        let mut wishes = vec![];
        for (item, delay) in news.iter().zip([0.0, GAP]) {
            if delay > 0.0 {
                if weight(*item) < SECOND {
                    break;
                }
                self.floor.0 += f64::from(delay);
            }
            wishes.push(Wish {
                gain: if item.1 { 1.0 } else { 0.5 },
                delay,
                ..Wish::new(item.0)
            });
        }
        debug_assert!(wishes.iter().all(|w| w.cue.manner().group == Group::Events));
        wishes
    }
}
/// Letters and decisions waiting for an answer; decisions are kind 0.
fn letters(world: &World) -> BTreeSet<(u8, u64)> {
    let Some(state) = &world.strategy else {
        return BTreeSet::new();
    };
    let (craft, mut all) = (&state.statecraft, BTreeSet::new());
    all.extend(state.decisions.iter().map(|d| (0, d.id)));
    all.extend(state.proposals.iter().map(|p| (1, p.id)));
    all.extend(state.theatre.offers.iter().map(|o| (2, o.id)));
    all.extend(craft.offers.iter().map(|o| (3, o.id)));
    all.extend(craft.embassies.troubles.iter().map(|t| (4, t.id)));
    all.extend(craft.espionage.dilemmas.iter().map(|d| (5, d.id)));
    all
}
/// The mood of the room.
pub fn bed(world: Option<&World>) -> Bed {
    let Some((world, state)) = world.and_then(|w| Some((w, w.strategy.as_ref()?))) else {
        return Bed::Calm;
    };
    let me = &world.player;
    if state.wars.iter().any(|w| w.side(me).is_some()) {
        Bed::War
    } else if state.statecraft.crises.iter().any(|c| c.side(me).is_some()) {
        Bed::Tense
    } else {
        Bed::Calm
    }
}
#[cfg(test)]
pub fn phrases() -> impl Iterator<Item = &'static str> {
    REPORTS.iter().map(|(_, words, ..)| *words)
}
