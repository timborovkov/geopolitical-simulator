//! Long-running disputes: where they stand, why, and what governments can do.
//!
//! The disputes are real and well known. Everything numeric is an AUTHORED GAME VALUE,
//! including opening heat, sides and stakes. Texts name each claim and take no side.
use super::super::views::{bps, name, target_name};
use super::*;

simple_enum!(FlashpointId {
    Korea => "Korean Peninsula",
    Taiwan => "Taiwan Strait",
    Kashmir => "Kashmir",
    Gulf => "Persian Gulf",
    Levant => "Levant",
    Balkans => "Western Balkans",
    Horn => "Horn of Africa",
    SouthChinaSea => "South China Sea",
    Caucasus => "South Caucasus",
    GreatLakes => "African Great Lakes",
    Andes => "Northern Andes",
});
/// Where a power stands in a dispute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlashpointStake {
    pub power: &'static str,
    /// Side 0 or 1; `None` stands between them.
    pub side: Option<usize>,
    /// 1 watches, 2 is involved, 3 is a party to the dispute.
    pub weight: i32,
}
const fn on(power: &'static str, side: usize, weight: i32) -> FlashpointStake {
    FlashpointStake {
        power,
        side: Some(side),
        weight,
    }
}
const fn between(power: &'static str, weight: i32) -> FlashpointStake {
    FlashpointStake {
        power,
        side: None,
        weight,
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct FlashpointDefinition {
    pub id: FlashpointId,
    pub name: &'static str,
    pub icon: &'static str,
    /// What the dispute is about, in words both sides could read.
    pub text: &'static str,
    pub sides: [&'static str; 2],
    /// Smaller states where it is played out and the side each is on.
    pub places: &'static [(&'static str, Option<usize>)],
    pub powers: &'static [FlashpointStake],
    /// Where heat settles when nobody does anything.
    pub base: i32,
    pub opening: i32,
}
static FLASHPOINTS: [FlashpointDefinition; 11] = [
    FlashpointDefinition {
        id: FlashpointId::Korea,
        name: "Korean Peninsula",
        icon: "shield",
        text: "The war of 1950 ended in an armistice, never in a peace. Pyongyang and Seoul each claim to speak for the whole nation.",
        sides: ["Seoul", "Pyongyang"],
        places: &[("KOR", Some(0))],
        powers: &[
            on("PRK", 1, 3),
            on("USA", 0, 3),
            on("JPN", 0, 2),
            on("CHN", 1, 2),
            between("RUS", 1),
        ],
        base: 44,
        opening: 50,
    },
    FlashpointDefinition {
        id: FlashpointId::Taiwan,
        name: "Taiwan Strait",
        icon: "boat",
        text: "Beijing claims the island. The authorities in Taipei govern it. Who may speak for it is disputed, and both shores hold exercises.",
        sides: ["Taipei", "Beijing"],
        places: &[("TWN", Some(0))],
        powers: &[on("CHN", 1, 3), on("USA", 0, 2), on("JPN", 0, 1)],
        base: 38,
        opening: 46,
    },
    FlashpointDefinition {
        id: FlashpointId::Kashmir,
        name: "Kashmir",
        icon: "map",
        text: "Claimed by both India and Pakistan and divided by a line of control, with a part held by China. Soldiers fought here in 1999.",
        sides: ["New Delhi", "Islamabad"],
        places: &[("PAK", Some(1))],
        powers: &[
            on("IND", 0, 3),
            on("CHN", 1, 2),
            on("RUS", 0, 1),
            on("SAU", 1, 1),
            between("USA", 1),
            between("GBR", 1),
        ],
        base: 46,
        opening: 56,
    },
    FlashpointDefinition {
        id: FlashpointId::Gulf,
        name: "Persian Gulf",
        icon: "drop",
        text: "A fifth of the world's oil sails past islands, borders and coasts that neighbours dispute, under the eyes of foreign fleets.",
        sides: ["The Gulf monarchies", "Tehran"],
        places: &[
            ("KWT", Some(0)),
            ("BHR", Some(0)),
            ("ARE", Some(0)),
            ("QAT", Some(0)),
            ("IRQ", None),
        ],
        powers: &[
            on("SAU", 0, 3),
            on("IRN", 1, 3),
            on("USA", 0, 3),
            on("GBR", 0, 2),
            on("FRA", 0, 1),
            between("JPN", 1),
            between("CHN", 1),
        ],
        base: 38,
        opening: 44,
    },
    FlashpointDefinition {
        id: FlashpointId::Levant,
        name: "Levant",
        icon: "fire",
        text: "Israelis, Palestinians and the states around them dispute land, borders and recognition. Every truce has been a pause so far.",
        sides: ["Israel", "Damascus and Beirut"],
        places: &[
            ("ISR", Some(0)),
            ("SYR", Some(1)),
            ("LBN", Some(1)),
            ("JOR", None),
        ],
        powers: &[
            on("USA", 0, 2),
            on("IRN", 1, 3),
            on("RUS", 1, 1),
            between("FRA", 2),
            between("SAU", 1),
            between("GBR", 1),
        ],
        base: 44,
        opening: 48,
    },
    FlashpointDefinition {
        id: FlashpointId::Balkans,
        name: "Western Balkans",
        icon: "map",
        text: "The wars of the 1990s are over; their questions are not. Borders, minorities and the status of Kosovo remain in dispute.",
        sides: ["Belgrade", "Its neighbours"],
        places: &[
            ("SRB", Some(0)),
            ("BIH", Some(1)),
            ("HRV", Some(1)),
            ("ALB", Some(1)),
            ("MKD", None),
        ],
        powers: &[
            on("RUS", 0, 2),
            on("USA", 1, 2),
            on("DEU", 1, 2),
            on("GBR", 1, 1),
            between("FRA", 2),
        ],
        base: 26,
        opening: 44,
    },
    FlashpointDefinition {
        id: FlashpointId::Horn,
        name: "Horn of Africa",
        icon: "tree",
        text: "Ethiopia and Eritrea are fighting over their border, and Somalia has had no working government since 1991.",
        sides: ["Addis Ababa", "Asmara"],
        places: &[
            ("ETH", Some(0)),
            ("ERI", Some(1)),
            ("SOM", None),
            ("DJI", None),
            ("SDN", None),
        ],
        powers: &[
            on("USA", 0, 1),
            on("SAU", 1, 1),
            between("FRA", 2),
            between("ZAF", 1),
            between("CHN", 1),
        ],
        base: 36,
        opening: 54,
    },
    FlashpointDefinition {
        id: FlashpointId::SouthChinaSea,
        name: "South China Sea",
        icon: "anchor",
        text: "Reefs, fishing grounds and shipping lanes claimed in whole or in part by several governments at once.",
        sides: ["The southern shores", "Beijing"],
        places: &[
            ("VNM", Some(0)),
            ("PHL", Some(0)),
            ("MYS", Some(0)),
            ("BRN", Some(0)),
        ],
        powers: &[
            on("CHN", 1, 3),
            on("USA", 0, 2),
            on("JPN", 0, 2),
            between("GBR", 1),
            between("IND", 1),
        ],
        base: 32,
        opening: 28,
    },
    FlashpointDefinition {
        id: FlashpointId::Caucasus,
        name: "South Caucasus",
        icon: "map",
        text: "Ceasefires from the early 1990s hold on paper. Several regions are claimed both by the states around them and by those who live there.",
        sides: ["Tbilisi and Baku", "Yerevan and the breakaway regions"],
        places: &[("GEO", Some(0)), ("AZE", Some(0)), ("ARM", Some(1))],
        powers: &[
            on("RUS", 1, 3),
            on("USA", 0, 2),
            on("GBR", 0, 1),
            on("IRN", 1, 1),
            between("DEU", 1),
            between("FRA", 1),
        ],
        base: 34,
        opening: 36,
    },
    FlashpointDefinition {
        id: FlashpointId::GreatLakes,
        name: "African Great Lakes",
        icon: "compass",
        text: "Armies from half a dozen states are fighting in the Congo, over security, over mines and over who should govern.",
        sides: ["Kinshasa", "Kigali and Kampala"],
        places: &[
            ("COD", Some(0)),
            ("RWA", Some(1)),
            ("UGA", Some(1)),
            ("BDI", None),
        ],
        powers: &[
            between("ZAF", 2),
            on("FRA", 0, 1),
            on("USA", 1, 1),
            between("GBR", 1),
        ],
        base: 38,
        opening: 58,
    },
    FlashpointDefinition {
        id: FlashpointId::Andes,
        name: "Northern Andes",
        icon: "fist",
        text: "A long civil war, paid for in part by the drug trade, with borders that no side controls.",
        sides: ["Bogota", "The armed movements"],
        places: &[("COL", Some(0)), ("VEN", None)],
        powers: &[on("USA", 0, 2), between("BRA", 2), between("CUB", 2)],
        base: 34,
        opening: 40,
    },
];
pub fn flashpoint_catalogue() -> &'static [FlashpointDefinition] {
    &FLASHPOINTS
}
impl FlashpointId {
    pub fn info(self) -> &'static FlashpointDefinition {
        FLASHPOINTS
            .iter()
            .find(|f| f.id == self)
            .expect("every flashpoint is defined")
    }
}
impl FlashpointDefinition {
    pub fn stake(&self, power: &CountryId) -> Option<&'static FlashpointStake> {
        self.powers
            .iter()
            .find(|s| s.power == power.0)
            .or_else(|| self.kit_stakes().find(|s| s.power == power.0))
    }
    /// Stakes that countries added later bring with them.
    fn kit_stakes(&self) -> impl Iterator<Item = &'static FlashpointStake> {
        // They never change, so they are sorted by dispute once.
        static BY_DISPUTE: std::sync::LazyLock<BTreeMap<FlashpointId, Vec<&FlashpointStake>>> =
            std::sync::LazyLock::new(|| {
                let mut map: BTreeMap<_, Vec<_>> = BTreeMap::new();
                for (id, stake) in power_kits().iter().flat_map(|k| k.stakes) {
                    map.entry(*id).or_default().push(stake);
                }
                map
            });
        BY_DISPUTE.get(&self.id).into_iter().flatten().copied()
    }
    pub fn covers(&self, code: &str) -> bool {
        self.places.iter().any(|(p, _)| *p == code)
    }
}

/// Heat at which shots may be fired.
pub const CLASH_AT: i32 = 70;
/// Talks can only be concluded below this heat.
pub const SETTLE_BELOW: i32 = 45;
/// Days before the same government can act in the same dispute again.
pub const FLASHPOINT_REST: u32 = 150;
/// Days between two rounds of talks, whoever hosts them.
pub const TALKS_REST: u32 = 120;
/// Heat at which a settlement starts to come apart.
const UNRAVELS_AT: i32 = 30;
pub const OBSERVER_DAYS: u32 = 720;
pub const DETER_DAYS: u32 = 360;
/// Navy, aircraft and soldiers that must be able to get there for a warning to count.
const DETER_REACH: i32 = 45;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FlashNote {
    pub day: CampaignDay,
    pub text: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Warning {
    /// The side under protection.
    pub side: usize,
    pub until: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Flashpoint {
    pub id: FlashpointId,
    /// 0 forgotten through 100, where wars start.
    pub heat: i32,
    /// Heat added or removed by recent events; it wears off.
    pub pressure: i32,
    /// Arms delivered to each side from outside.
    pub arms: [i32; 2],
    /// Progress of the talks, 0 through 100.
    pub talks: i32,
    /// Talks moved forward by each mediator.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub brokers: BTreeMap<CountryId, i32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub observers: BTreeMap<CountryId, CampaignDay>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub warnings: BTreeMap<CountryId, Warning>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub next_move: BTreeMap<CountryId, CampaignDay>,
    /// Both sides need time after every round, whoever hosted it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_talks: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled: Option<CampaignDay>,
    /// Newest last.
    pub notes: Vec<FlashNote>,
}
impl Flashpoint {
    pub fn is_settled(&self) -> bool {
        self.settled.is_some()
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FlashpointMove {
    Mediate,
    Arm { side: usize },
    SendObservers,
    Deter { side: usize },
    PressClaim,
}
pub(super) fn opening_flashpoints() -> Vec<Flashpoint> {
    FLASHPOINTS
        .iter()
        .map(|d| Flashpoint {
            id: d.id,
            heat: d.opening,
            pressure: 0,
            arms: [0, 0],
            talks: 0,
            brokers: BTreeMap::new(),
            observers: BTreeMap::new(),
            warnings: BTreeMap::new(),
            next_move: BTreeMap::new(),
            next_talks: None,
            settled: None,
            notes: vec![],
        })
        .collect()
}
impl StatecraftState {
    pub fn flashpoint(&self, id: FlashpointId) -> Option<&Flashpoint> {
        self.flashpoints.iter().find(|f| f.id == id)
    }
    fn flash_mut(&mut self, id: FlashpointId) -> &mut Flashpoint {
        self.flashpoints
            .iter_mut()
            .find(|f| f.id == id)
            .expect("known flashpoint")
    }
    /// Disputes one government's mediation brought to an end.
    pub fn settlements_by(&self, power: &CountryId) -> usize {
        self.flashpoints
            .iter()
            .filter(|f| f.is_settled() && f.brokers.get(power).is_some_and(|v| *v >= 25))
            .count()
    }
}

impl World {
    /// The powers of this world with a stake in a dispute.
    pub fn stakes(&self, d: &FlashpointDefinition) -> Vec<&'static FlashpointStake> {
        let known = |s: &&FlashpointStake| self.countries.contains_key(&CountryId(s.power.into()));
        let first = d.id.info().powers.iter();
        first.chain(d.kit_stakes()).filter(known).collect()
    }
    /// The power most deeply involved on one side, when there is one.
    fn patron(&self, d: &FlashpointDefinition, side: usize) -> Option<CountryId> {
        self.stakes(d)
            .into_iter()
            .filter(|s| s.side == Some(side))
            .max_by_key(|s| self.patron_rank(s))
            .map(|s| CountryId(s.power.into()))
    }
    /// Disputes where two powers stand on opposite sides, with both stakes.
    pub(in crate::strategy) fn opposed_over<'a>(
        &'a self,
        a: &CountryId,
        b: &CountryId,
    ) -> Vec<(&'a Flashpoint, &'static FlashpointDefinition, i32, i32)> {
        self.sc()
            .flashpoints
            .iter()
            .filter_map(|f| {
                let d = f.id.info();
                let (x, y) = (d.stake(a)?, d.stake(b)?);
                (x.side? != y.side?).then_some((f, d, x.weight, y.weight))
            })
            .collect()
    }
    /// The hottest unsettled dispute in which two powers face each other, with its heat.
    pub(in crate::strategy) fn hottest_dispute(
        &self,
        a: &CountryId,
        b: &CountryId,
    ) -> Option<(&'static str, i32)> {
        self.opposed_over(a, b)
            .into_iter()
            .filter(|(f, _, x, y)| !f.is_settled() && x + y >= 4)
            .map(|(f, d, ..)| (d.name, f.heat))
            .max_by_key(|(name, heat)| (*heat, *name))
    }
    /// A place of that dispute where their forces could meet.
    pub(in crate::strategy) fn dispute_place(
        &self,
        a: &CountryId,
        b: &CountryId,
    ) -> Option<String> {
        let (_, d, ..) = self
            .opposed_over(a, b)
            .into_iter()
            .filter(|(f, _, x, y)| !f.is_settled() && x + y >= 4 && f.heat > 30)
            .max_by_key(|(f, d, ..)| (f.heat, d.name))?;
        let pick = self.roll(&format!("clash:place:{:?}", d.id), d.places.len() as i32);
        Some(d.places[pick as usize].0.into())
    }
    /// What the world's disputes add to world tension.
    pub(in crate::strategy) fn flashpoint_tension(&self) -> i32 {
        self.sc()
            .flashpoints
            .iter()
            .map(|f| {
                if f.is_settled() {
                    0
                } else {
                    (f.heat - 40).max(0) / 8
                }
            })
            .sum()
    }
    /// A stronger power has promised to answer an attack on this place.
    pub(in crate::strategy) fn warned_off(&self, actor: &CountryId, code: &str) -> bool {
        self.sc().flashpoints.iter().any(|f| {
            f.id.info().places.iter().any(|(p, side)| {
                *p == code
                    && f.warnings.iter().any(|(by, w)| {
                        by != actor
                            && Some(w.side) == *side
                            && self.nation(by).total_force() * 10
                                >= self.nation(actor).total_force() * 7
                    })
            })
        })
    }
    /// How far beyond ordinary the hottest dispute is that a power is a party to.
    pub(in crate::strategy) fn hot_dispute(&self, id: &CountryId) -> i32 {
        self.sc()
            .flashpoints
            .iter()
            .filter(|f| !f.is_settled() && f.id.info().stake(id).is_some_and(|s| s.weight == 3))
            .map(|f| (f.heat - 50).max(0))
            .max()
            .unwrap_or(0)
    }
    /// Marching where another power has drawn a line is remembered.
    pub(in crate::strategy) fn defy_warnings(&mut self, actor: &CountryId, code: &str) {
        let insulted: Vec<CountryId> = self
            .sc()
            .flashpoints
            .iter()
            .filter(|f| f.id.info().covers(code))
            .flat_map(|f| {
                let side =
                    f.id.info()
                        .places
                        .iter()
                        .find(|p| p.0 == code)
                        .and_then(|p| p.1);
                f.warnings
                    .iter()
                    .filter(move |(_, w)| Some(w.side) == side)
                    .map(|(c, _)| c.clone())
            })
            .filter(|c| c != actor)
            .collect();
        for c in insulted {
            self.incident(actor, &c, "Ignored a public warning", -18);
            self.hold_grievance(&c, actor, 15, "Your warning was ignored".into());
        }
    }
    /// Where the heat of a dispute is heading, as signed reasons.
    pub fn flashpoint_parts(&self, content: &Content, f: &Flashpoint) -> Vec<(String, i32)> {
        let d = f.id.info();
        let state = self.st();
        let mut parts = vec![("An old dispute".to_string(), d.base)];
        let mut add = |label: String, v: i32| {
            if v != 0 {
                parts.push((label, v));
            }
        };
        if f.is_settled() {
            add("The settlement".into(), 10 - d.base);
            // Those who signed grow old, and their successors read it differently.
            let years = f
                .settled
                .map_or(0, |s| (self.day.units() - s.units()) / 360) as i32;
            add("Old promises fading".into(), years.min(12));
        }
        let mut worst: Option<(i32, &str, &str)> = None;
        let mut fighting = false;
        let stakes = self.stakes(d);
        for (i, x) in stakes.iter().enumerate() {
            for y in &stakes[i + 1..] {
                let (Some(p), Some(q)) = (x.side, y.side) else {
                    continue;
                };
                if p == q || x.weight + y.weight < 4 {
                    continue;
                }
                let (a, b) = (CountryId(x.power.into()), CountryId(y.power.into()));
                fighting |= state.at_war(&a, &b);
                let v = state.opinion(&a, &b);
                if worst.is_none_or(|w| v < w.0) {
                    worst = Some((v, x.power, y.power));
                }
            }
        }
        if let Some((v, x, y)) = worst {
            add(
                format!(
                    "{} and {}",
                    target_name(content, x),
                    target_name(content, y)
                ),
                (-v / 9).clamp(-6, 9),
            );
        }
        if fighting {
            add("War between powers on both sides".into(), 18);
        }
        if d.places
            .iter()
            .any(|(p, _)| self.th().holdings.get(*p).is_some_and(|h| !h.annexed))
        {
            add("Foreign soldiers in the area".into(), 12);
        }
        let known: Vec<i32> = d
            .places
            .iter()
            .filter_map(|(p, _)| {
                let small = state.minors.get(*p).map(|m| m.stability);
                small.or_else(|| {
                    let id = CountryId((*p).into());
                    self.countries
                        .contains_key(&id)
                        .then(|| self.polity(&id).legitimacy)
                })
            })
            .collect();
        let calm = known.iter().sum::<i32>() / (known.len() as i32).max(1);
        add(
            "Strong or weak governments there".into(),
            ((48 - calm) / 6).clamp(-5, 6),
        );
        add(
            "Arms sent in from outside".into(),
            (f.arms[0] + f.arms[1]) / 3,
        );
        add("Recent events".into(), f.pressure);
        add("A nervous world".into(), ((state.tension - 25) / 6).max(0));
        add(
            "Observers on the ground".into(),
            -6 * (f.observers.len() as i32).min(2),
        );
        add(
            "Warnings from outside".into(),
            -6 * (f.warnings.len() as i32).min(2),
        );
        if !f.is_settled() {
            add("Talks under way".into(), -f.talks / 5);
        }
        parts
    }
    fn flash_target(&self, content: &Content, f: &Flashpoint) -> i32 {
        let sum: i32 = self.flashpoint_parts(content, f).iter().map(|p| p.1).sum();
        sum.clamp(0, 100)
    }
    /// Chance in a hundred that a round of mediation moves the talks, with reasons.
    pub fn mediation_parts(&self, id: &CountryId, f: &Flashpoint) -> Vec<(String, i32)> {
        let d = f.id.info();
        let mut parts = vec![("Getting both sides to one table".to_string(), 24)];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.to_string(), v));
            }
        };
        add("Your prestige", self.nation(id).prestige / 6);
        match d.stake(id) {
            Some(s) if s.side.is_some() && s.weight == 3 => add("You are a party yourself", -30),
            Some(s) if s.side.is_some() => add("You are known to favour one side", -12),
            Some(_) => add("Both sides know you as a go-between", 12),
            None => add("You have no stake in it", 4),
        }
        for side in [0, 1] {
            if let Some(p) = self.patron(d, side).filter(|p| p != id) {
                let v = (self.st().opinion(id, &p) + self.trust(&p, id)) / 12;
                add(
                    &format!("The friends of {}", d.sides[side]),
                    v.clamp(-12, 12),
                );
            }
        }
        if f.observers.contains_key(id) {
            add("Your observers know the ground", 8);
        }
        if f.warnings.contains_key(id) {
            add("You have warned one side", -8);
        }
        if f.arms[0].max(f.arms[1]) >= 20 {
            add("Both sides still hope to win", -8);
        }
        add("Heat of the dispute", -(f.heat - 40) / 2);
        parts
    }
    pub fn mediation_odds(&self, id: &CountryId, f: &Flashpoint) -> i32 {
        self.mediation_parts(id, f)
            .iter()
            .map(|p| p.1)
            .sum::<i32>()
            .clamp(5, 80)
    }
    pub(super) fn flashpoint_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        id: FlashpointId,
        action: FlashpointMove,
    ) -> Result<Quote, String> {
        use FlashpointMove as M;
        let f = self.sc().flashpoint(id).ok_or("Unknown dispute.")?;
        let d = id.info();
        let me = self.nation(actor);
        let stake = d.stake(actor);
        let mine = stake.and_then(|s| s.side);
        let mut q = Quote::default();
        if let Some(day) = f.next_move.get(actor).filter(|n| **n > self.day) {
            return Err(format!(
                "Your last step there is still being felt. The next is possible from {}.",
                spelled(*day)
            ));
        }
        let side_of = |side: usize| {
            d.sides
                .get(side)
                .copied()
                .ok_or("Choose one of the two sides.")
        };
        if f.is_settled() && action != M::PressClaim {
            return Err("The dispute is settled. Leave it alone.".into());
        }
        let fighting = self.stakes(d).iter().any(|s| {
            s.side.is_some()
                && s.side != mine
                && self.st().at_war(actor, &CountryId(s.power.into()))
        });
        match action {
            M::Mediate => {
                if fighting {
                    return Err("You are at war with one of the parties.".into());
                }
                if let Some(day) = f.next_talks.filter(|d| *d > self.day) {
                    return Err(format!(
                        "Both sides are weighing the last round. They can meet again from {}.",
                        spelled(day)
                    ));
                }
                let odds = self.mediation_odds(actor, f);
                q.influence = 25;
                q.lines = vec![
                    format!("{odds}% chance that the talks move forward by 12 to 20 points"),
                    format!("Talks stand at {} of 100", f.talks),
                    "Success: +2 prestige and a calmer dispute".into(),
                    "Failure: −1 prestige, and tempers rise".into(),
                    format!(
                        "The last step needs heat below {SETTLE_BELOW} (now {})",
                        f.heat
                    ),
                ];
            }
            M::Arm { side } => {
                let whom = side_of(side)?;
                if mine.is_some_and(|s| s != side) {
                    return Err(format!("You stand on the other side from {whom}."));
                }
                q.influence = 15;
                q.cash = Money(bps(content, actor, 3).max(1));
                q.lines = vec![
                    format!("Weapons for {whom}: heat rises by about 8 over the coming months"),
                    "The talks lose 12 points".into(),
                    "+2 infamy".into(),
                ];
                for (code, _) in d.places.iter().filter(|(_, s)| *s == Some(side)).take(2) {
                    let whom = target_name(content, code);
                    // A party that is a power gives thanks, not a share in itself.
                    if self.st().minors.contains_key(*code) {
                        q.lines.push(format!("+4 share in {whom}"));
                    } else if code != &actor.0 {
                        q.lines.push(format!("+6 opinion with {whom}"));
                    }
                }
                for p in self.across(d, side) {
                    if &p != actor {
                        q.lines
                            .push(format!("−8 opinion with {}", name(content, &p)));
                    }
                }
            }
            M::SendObservers => {
                if stake.is_some_and(|s| s.weight == 3) || fighting {
                    return Err("Neither side would accept observers from a party.".into());
                }
                if f.observers.contains_key(actor) {
                    return Err("Your observers are already there.".into());
                }
                if f.heat >= 80 {
                    return Err("The shooting is too heavy for unarmed observers (80 heat).".into());
                }
                q.influence = 15;
                q.cash = Money(bps(content, actor, 1).max(1));
                q.lines = vec![
                    format!(
                        "Heat settles 6 points lower for {} years",
                        OBSERVER_DAYS / 360
                    ),
                    "+8 points on your mediation there".into(),
                    "+1 prestige".into(),
                ];
            }
            M::Deter { side } => {
                let whom = side_of(side)?;
                if mine.is_some_and(|s| s != side) {
                    return Err(format!("You stand on the other side from {whom}."));
                }
                if f.warnings.contains_key(actor) {
                    return Err("Your warning still stands.".into());
                }
                let reach = self.reach(actor);
                let near = d
                    .places
                    .iter()
                    .any(|(c, _)| c == &actor.0 || super::super::theatre::by_land(actor, c));
                if reach < DETER_REACH && !near {
                    return Err(format!(
                        "Nobody would believe it: your forces can bring {reach} strength there, and it takes {DETER_REACH}."
                    ));
                }
                if me.readiness < 40 {
                    return Err("Your forces need 40% readiness to be believed.".into());
                }
                q.influence = 20;
                q.cash = Money(bps(content, actor, 2).max(1));
                q.lines = vec![
                    format!(
                        "For a year, no other government invades on the side of {whom} unless it is far stronger than you"
                    ),
                    "Heat settles 6 points lower meanwhile".into(),
                    "If shots are fired anyway: −3 prestige".into(),
                ];
                for p in self.across(d, side) {
                    q.lines
                        .push(format!("−5 opinion with {}", name(content, &p)));
                }
            }
            M::PressClaim => {
                let Some(side) = stake.filter(|s| s.weight == 3).and_then(|s| s.side) else {
                    return Err("You have no claim of your own there.".into());
                };
                q.influence = 20;
                q.lines = vec![
                    "+14 heat, falling again over the next year".into(),
                    "+2 prestige and a better case for using force".into(),
                    "+3 infamy".into(),
                    "The talks lose 20 points".into(),
                ];
                if f.is_settled() {
                    q.lines
                        .push("This tears up the settlement: +8 more infamy".into());
                }
                for p in self.across(d, side) {
                    q.lines
                        .push(format!("−6 opinion with {}", name(content, &p)));
                }
            }
        }
        Ok(q)
    }
    /// Powers with a real stake on the side facing `side`.
    fn across(&self, d: &FlashpointDefinition, side: usize) -> Vec<CountryId> {
        self.stakes(d)
            .into_iter()
            .filter(|s| s.side == Some(1 - side.min(1)) && s.weight >= 2)
            .map(|s| CountryId(s.power.into()))
            .collect()
    }
    fn flash_note(&mut self, id: FlashpointId, text: String) {
        let day = self.day;
        let notes = &mut self.sc_mut().flash_mut(id).notes;
        notes.push(FlashNote { day, text });
        if notes.len() > 8 {
            notes.remove(0);
        }
    }
    /// Tell everyone involved, and the player as news.
    fn flash_news(&mut self, id: FlashpointId, actor: &CountryId, text: &str) {
        let involved: Vec<CountryId> = self
            .stakes(id.info())
            .into_iter()
            .filter(|s| s.weight == 3)
            .map(|s| CountryId(s.power.into()))
            .filter(|c| c != actor)
            .collect();
        let mut list: Vec<&CountryId> = involved.iter().collect();
        list.push(actor);
        let player = self.player.clone();
        for who in &list {
            self.event(who, false, text.to_string());
        }
        if !list.contains(&&player) {
            self.event(&player, false, format!("World news: {text}"));
        }
        self.flash_note(id, text.to_string());
    }
    pub(super) fn apply_flashpoint(
        &mut self,
        content: &Content,
        actor: &CountryId,
        id: FlashpointId,
        action: FlashpointMove,
        quote: &Quote,
    ) {
        use FlashpointMove as M;
        let d = id.info();
        let me = name(content, actor);
        let place = d.name;
        if quote.cash.0 > 0 {
            self.strategy_spend(
                actor,
                Account::External,
                quote.cash.0,
                "Commitments in a regional dispute",
                false,
            );
        }
        let day = self.day;
        let later = |days: u32| CampaignDay::new(day.units() + days);
        self.sc_mut()
            .flash_mut(id)
            .next_move
            .insert(actor.clone(), later(FLASHPOINT_REST));
        match action {
            M::Mediate => {
                let odds = self.mediation_odds(actor, self.sc().flashpoint(id).expect("dispute"));
                self.sc_mut().flash_mut(id).next_talks = Some(later(TALKS_REST));
                let key = format!("mediate:{}:{id:?}", actor.0);
                if self.roll(&key, 100) >= odds {
                    self.nation_mut(actor).gain_prestige(-1);
                    let f = self.sc_mut().flash_mut(id);
                    f.pressure += 3;
                    self.flash_news(
                        id,
                        actor,
                        &format!("{place}: talks hosted by {me} break up without a result."),
                    );
                    return;
                }
                let step = 12 + self.roll(&format!("{key}:step"), 9);
                self.nation_mut(actor).gain_prestige(2);
                for side in [0, 1] {
                    if let Some(p) = self.patron(d, side).filter(|p| p != actor) {
                        self.st_mut().shift_opinion(actor, &p, 2);
                        self.shift_trust(&p, actor, 2);
                    }
                }
                let f = self.sc_mut().flash_mut(id);
                // The last clause is only signed once the shooting has died down.
                let limit = if f.heat < SETTLE_BELOW { 100 } else { 90 };
                f.talks = (f.talks + step).min(limit).max(f.talks);
                f.pressure -= 5;
                *f.brokers.entry(actor.clone()).or_insert(0) += step;
                if f.talks >= 100 {
                    self.settle_flashpoint(content, id, actor);
                } else {
                    let talks = self.sc_mut().flash_mut(id).talks;
                    self.flash_news(
                        id,
                        actor,
                        &format!("{place}: talks hosted by {me} make progress ({talks} of 100)."),
                    );
                }
            }
            M::Arm { side } => {
                let f = self.sc_mut().flash_mut(id);
                f.arms[side] = (f.arms[side] + 24).min(60);
                f.talks = (f.talks - 12).max(0);
                for (code, _) in d.places.iter().filter(|(_, s)| *s == Some(side)).take(2) {
                    if let Some(m) = self.st_mut().minors.get_mut(*code) {
                        m.gain(actor, 4);
                    } else if code != &actor.0 {
                        let party = CountryId((*code).into());
                        if self.st().nations.contains_key(&party) {
                            let why = format!("Arms for our side of a dispute: {place}");
                            self.incident(actor, &party, &why, 6);
                        }
                    }
                }
                for p in self.across(d, side) {
                    self.incident(actor, &p, &format!("Arms sent into a dispute: {place}"), -8);
                }
                self.add_infamy(actor, 2, &format!("Armed one side of a dispute: {place}"));
                let text = format!("{place}: {me} sends arms to {}.", d.sides[side]);
                self.flash_news(id, actor, &text);
            }
            M::SendObservers => {
                self.sc_mut()
                    .flash_mut(id)
                    .observers
                    .insert(actor.clone(), later(OBSERVER_DAYS));
                self.nation_mut(actor).gain_prestige(1);
                self.flash_news(
                    id,
                    actor,
                    &format!("{place}: observers from {me} take up their posts."),
                );
            }
            M::Deter { side } => {
                let until = later(DETER_DAYS);
                self.sc_mut()
                    .flash_mut(id)
                    .warnings
                    .insert(actor.clone(), Warning { side, until });
                for p in self.across(d, side) {
                    self.incident(actor, &p, &format!("A public warning: {place}"), -5);
                }
                let text = format!(
                    "{place}: {me} warns that it will not watch an attack on {}.",
                    d.sides[side]
                );
                self.flash_news(id, actor, &text);
            }
            M::PressClaim => {
                let side = d.stake(actor).and_then(|s| s.side).unwrap_or(0);
                let f = self.sc_mut().flash_mut(id);
                let torn = f.settled.take().is_some();
                f.pressure += 14;
                f.talks = if torn { 0 } else { (f.talks - 20).max(0) };
                if torn {
                    f.brokers.clear();
                }
                self.nation_mut(actor).gain_prestige(2);
                self.add_infamy(
                    actor,
                    if torn { 11 } else { 3 },
                    &format!("Pressed a claim: {place}"),
                );
                for p in self.across(d, side) {
                    self.incident(actor, &p, &format!("A claim pressed: {place}"), -6);
                    self.hold_grievance(actor, &p, 8, format!("Your claim: {place}"));
                }
                self.flash_news(
                    id,
                    actor,
                    &format!("{place}: {me} presses its claim in public."),
                );
            }
        }
    }
    fn settle_flashpoint(&mut self, content: &Content, id: FlashpointId, last: &CountryId) {
        let d = id.info();
        let day = self.day;
        let f = self.sc_mut().flash_mut(id);
        f.talks = 100;
        f.settled = Some(day);
        f.arms = [0, 0];
        f.pressure = 0;
        f.warnings.clear();
        let brokers: Vec<CountryId> = f
            .brokers
            .iter()
            .filter(|(_, v)| **v >= 25)
            .map(|(c, _)| c.clone())
            .collect();
        let stakes = self.stakes(d);
        for (code, _) in d.places {
            if let Some(m) = self.st_mut().minors.get_mut(*code) {
                m.stability = (m.stability + 10).min(95);
            }
        }
        for b in &brokers {
            self.nation_mut(b)
                .gain_prestige(if b == last { 10 } else { 6 });
            for s in stakes.iter().filter(|s| s.weight >= 2 && s.power != b.0) {
                self.incident(
                    b,
                    &CountryId(s.power.into()),
                    &format!("Helped settle a dispute: {}", d.name),
                    8,
                );
            }
        }
        for (i, x) in stakes.iter().enumerate() {
            for y in &stakes[i + 1..] {
                if x.side.is_some() && y.side.is_some() && x.side != y.side {
                    self.incident(
                        &CountryId(x.power.into()),
                        &CountryId(y.power.into()),
                        &format!("A dispute settled: {}", d.name),
                        10,
                    );
                }
            }
        }
        self.shift_tension(-4);
        let names: Vec<String> = brokers.iter().map(|c| name(content, c)).collect();
        let text = format!(
            "{}: both sides sign a settlement{}.",
            d.name,
            if names.is_empty() {
                String::new()
            } else {
                format!(", brokered by {}", and_list(&names))
            }
        );
        self.flash_news(id, last, &text);
        if brokers.contains(&self.player) {
            let player = self.player.clone();
            self.event(
                &player,
                true,
                format!(
                    "{}: a settlement with your name on it. History will remember this one.",
                    d.name
                ),
            );
        }
    }
    pub(super) fn step_flashpoints(&mut self, content: &Content) {
        let day = self.day;
        for d in &FLASHPOINTS {
            let f = self.sc_mut().flash_mut(d.id);
            f.observers.retain(|_, until| *until > day);
            f.warnings.retain(|_, w| w.until > day);
            f.next_move.retain(|_, until| *until > day);
            f.pressure -= f.pressure.signum() * (1 + f.pressure.abs() / 8);
            for a in &mut f.arms {
                *a -= (*a).min(1);
            }
            if !f.is_settled() && f.talks > 0 && day.units() % 60 < 30 {
                // Unfinished talks go stale.
                f.talks -= 1;
            }
            let f = self.sc().flashpoint(d.id).expect("dispute");
            let (heat, settled) = (f.heat, f.is_settled());
            let gap = self.flash_target(content, f) - heat;
            let shock = if settled {
                0
            } else {
                self.roll(&format!("flash:{:?}", d.id), 7) - 3
            };
            let step = gap.signum() * (1 + gap.abs() / 6) + shock;
            nudge(&mut self.sc_mut().flash_mut(d.id).heat, step, 0, 100);
            self.reopen_if_broken(content, d);
            let odds = 7 + (heat - CLASH_AT) / 2;
            if !settled && heat >= CLASH_AT && self.roll(&format!("clash:{:?}", d.id), 100) < odds {
                self.clash(content, d);
            }
        }
    }
    /// War between the parties ends any settlement, and neglect wears it down.
    fn reopen_if_broken(&mut self, content: &Content, d: &'static FlashpointDefinition) {
        let f = self.sc().flashpoint(d.id).expect("dispute");
        let hot = self.flash_target(content, f) - UNRAVELS_AT;
        let frayed = f.is_settled()
            && hot >= 0
            && self.roll(&format!("unravel:{:?}", d.id), 100) < 2 + hot / 6;
        let stakes = self.stakes(d);
        let war = self
            .sc()
            .flashpoint(d.id)
            .is_some_and(Flashpoint::is_settled)
            && stakes.iter().enumerate().any(|(i, x)| {
                stakes[i + 1..].iter().any(|y| {
                    x.weight + y.weight >= 5
                        && x.side.is_some()
                        && y.side.is_some()
                        && x.side != y.side
                        && self
                            .st()
                            .at_war(&CountryId(x.power.into()), &CountryId(y.power.into()))
                })
            });
        if war || frayed {
            let f = self.sc_mut().flash_mut(d.id);
            f.settled = None;
            f.talks = 0;
            f.brokers.clear();
            f.heat = f.heat.max(if war { 60 } else { 45 });
            let player = self.player.clone();
            let text = if war {
                format!("{}: the settlement does not survive the war.", d.name)
            } else {
                format!("{}: the settlement falls apart, clause by clause.", d.name)
            };
            self.event(&player, false, format!("World news: {text}"));
            self.flash_note(d.id, text);
        }
    }
    fn clash(&mut self, content: &Content, d: &'static FlashpointDefinition) {
        let pick = self.roll(&format!("clash:{:?}:where", d.id), d.places.len() as i32) as usize;
        let code = d.places[pick].0;
        if let Some(m) = self.st_mut().minors.get_mut(code) {
            m.stability = (m.stability - 6).max(5);
        }
        // Everyone looks over the edge and steps back a little.
        let f = self.sc_mut().flash_mut(d.id);
        f.pressure -= 14;
        f.talks = (f.talks - 10).max(0);
        let warned: Vec<CountryId> = f.warnings.keys().cloned().collect();
        for w in &warned {
            self.nation_mut(w).gain_prestige(-3);
        }
        if let (Some(a), Some(b)) = (self.patron(d, 0), self.patron(d, 1)) {
            // Where both patrons have forces of their own, theirs are the shots.
            let will = |c: &CountryId| self.assertiveness(content, c).max(0) + 10;
            let draw = self.roll(&format!("clash:{:?}:who", d.id), will(&a) + will(&b));
            let (x, y) = if draw < will(&a) { (&a, &b) } else { (&b, &a) };
            if !self.clash_risk(content, x, y).is_empty() {
                let kind = if self.nation(x).navy.min(self.nation(y).navy) >= 8 && draw % 2 == 0 {
                    ClashKind::Sea
                } else {
                    ClashKind::Air
                };
                self.open_skirmish(content, x, y, kind, code, false);
            }
        }
        self.shift_tension(2);
        let text = format!(
            "{}: shots are fired near {}. Both sides say the other began it.",
            d.name,
            target_name(content, code)
        );
        let player = self.player.clone();
        let mine = d.stake(&player).is_some_and(|s| s.weight >= 2);
        self.event(
            &player,
            mine && d.stake(&player).is_some_and(|s| s.weight == 3),
            if mine {
                text.clone()
            } else {
                format!("World news: {text}")
            },
        );
        self.flash_note(d.id, text);
    }
    /// At most one step a month, and most months none.
    pub(super) fn ai_flashpoints(&mut self, content: &Content, id: &CountryId) {
        if self.spare_influence(id) < 45 || self.st().wars_of(id).next().is_some() {
            return;
        }
        let will = self.assertiveness(content, id);
        let mut options: Vec<(i32, FlashpointId, FlashpointMove)> = vec![];
        for d in &FLASHPOINTS {
            let f = self.sc().flashpoint(d.id).expect("dispute");
            if f.is_settled() {
                continue;
            }
            let stake = d.stake(id);
            let weight = stake.map_or(0, |s| s.weight);
            let mut wish = |v: i32, m: FlashpointMove| {
                if v > 0 {
                    let whim = self.roll(&format!("dispute:{}:{:?}:{m:?}", id.0, d.id), 20);
                    options.push((v + whim, d.id, m));
                }
            };
            match stake.and_then(|s| s.side) {
                Some(side) => {
                    let foe = self
                        .across(d, side)
                        .iter()
                        .map(|p| self.st().opinion(id, p))
                        .min()
                        .unwrap_or(0);
                    if foe < 0 && weight >= 2 && will >= 30 && f.heat < 68 {
                        wish(
                            will / 2 + weight * 4 - foe / 5 - f.arms[side],
                            FlashpointMove::Arm { side },
                        );
                    }
                    if weight == 3 && will >= 25 && foe < 20 && f.heat < 58 {
                        wish(will / 2 + 6 - foe / 6, FlashpointMove::PressClaim);
                    }
                    if weight >= 2 && f.heat >= 50 {
                        wish(f.heat - 40 + weight * 4, FlashpointMove::Deter { side });
                    }
                    if weight < 3 && will <= 30 && f.heat >= 45 {
                        wish(self.mediation_odds(id, f) - 25, FlashpointMove::Mediate);
                    }
                }
                None if stake.is_some() || self.nation(id).prestige >= 50 => {
                    let odds = self.mediation_odds(id, f);
                    if odds >= 35 {
                        wish(
                            odds - 20 + weight * 8 + f.talks / 4,
                            FlashpointMove::Mediate,
                        );
                    }
                    if f.heat >= 48 && will <= 40 {
                        wish(f.heat - 35 + weight * 6, FlashpointMove::SendObservers);
                    }
                }
                None => {}
            }
        }
        if options.is_empty() || !self.ai_chance(id, "dispute", 8) {
            return;
        }
        options.sort_by_key(|(v, d, _)| (std::cmp::Reverse(*v), *d));
        for (_, flashpoint, action) in options.into_iter().take(3) {
            let order = StatecraftOrder::Flashpoint { flashpoint, action };
            if self.ai_order(content, id, StrategyAction::Statecraft(order)) {
                return;
            }
        }
    }
    pub(super) fn flashpoints_valid(&self) -> bool {
        let state = self.st();
        let day = self.day.units();
        let known = |c: &CountryId| state.nations.contains_key(c);
        let list = &state.statecraft.flashpoints;
        list.len() == FLASHPOINTS.len()
            && list.iter().zip(&FLASHPOINTS).all(|(f, d)| {
                f.id == d.id
                    && (0..=100).contains(&f.heat)
                    && (0..=100).contains(&f.talks)
                    && f.is_settled() == (f.talks == 100)
                    && f.pressure.abs() <= 200
                    && f.arms.iter().all(|a| (0..=60).contains(a))
                    && f.settled.is_none_or(|d| d.units() <= day)
                    && f.notes.len() <= 8
                    && f.brokers.iter().all(|(c, v)| known(c) && *v >= 0)
                    && f.warnings.iter().all(|(c, w)| known(c) && w.side < 2)
                    && f.observers.keys().chain(f.next_move.keys()).all(known)
            })
    }
}

impl World {
    /// Let a national focus warm or cool a dispute, or move its talks along.
    pub(in crate::strategy) fn focus_stir_flashpoint(
        &mut self,
        id: FlashpointId,
        heat: i32,
        talks: i32,
    ) {
        let f = self.sc_mut().flash_mut(id);
        if f.is_settled() {
            return;
        }
        f.pressure = (f.pressure + heat).clamp(-60, 60);
        // The last clause is left to the mediators.
        f.talks = (f.talks + talks).clamp(0, f.talks.max(90));
    }
}
