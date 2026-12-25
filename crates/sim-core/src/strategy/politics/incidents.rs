//! Small political shocks: scandals, strikes, good news. Authored, invented events that
//! leave a mark on the gauges for a few months and give the government something to answer.
use super::*;
use GroupKind::*;
use MemoryTopic::{Group, Legitimacy, Loyalty, Unrest};

const LOST_WAR: &str = "The lost war";
#[derive(Clone, Copy, PartialEq, Eq)]
enum Setting {
    Any,
    Elected,
    Closed,
}
struct Incident {
    title: &'static str,
    text: &'static str,
    setting: Setting,
    good: bool,
    marks: &'static [(MemoryTopic, i32)],
}
const fn event(
    title: &'static str,
    text: &'static str,
    setting: Setting,
    good: bool,
    marks: &'static [(MemoryTopic, i32)],
) -> Incident {
    Incident {
        title,
        text,
        setting,
        good,
        marks,
    }
}
static INCIDENTS: [Incident; 18] = [
    event(
        "Expenses scandal",
        "Leaked receipts show that a minister charged private repairs to the state.",
        Setting::Elected,
        false,
        &[(Legitimacy, -9), (Unrest, 6), (Group(Civic), -8)],
    ),
    event(
        "Party donors exposed",
        "Donors turn out to have drafted the contracts they won.",
        Setting::Elected,
        false,
        &[(Legitimacy, -8), (Unrest, 5), (Group(Professionals), -8)],
    ),
    event(
        "Cabinet row",
        "Two ministers brief the papers against each other.",
        Setting::Elected,
        false,
        &[(Legitimacy, -7), (Unrest, 3)],
    ),
    event(
        "Fuel price protests",
        "Hauliers and farmers block the depots over the price of diesel.",
        Setting::Any,
        false,
        &[(Unrest, 14), (Group(Farmers), -12), (Group(Business), -5)],
    ),
    event(
        "Factory closures",
        "A great employer shuts three plants in one week.",
        Setting::Any,
        false,
        &[(Unrest, 11), (Group(Labour), -14)],
    ),
    event(
        "Police violence",
        "A film of a beating in custody goes round the country.",
        Setting::Any,
        false,
        &[
            (Unrest, 13),
            (Group(Civic), -14),
            (Group(Security), -4),
            (Legitimacy, -4),
        ],
    ),
    event(
        "Hospital failures",
        "An audit finds hospitals without enough doctors, beds or medicine.",
        Setting::Any,
        false,
        &[(Unrest, 8), (Group(Professionals), -8), (Legitimacy, -5)],
    ),
    event(
        "Student occupation",
        "Students occupy the main campus and refuse to leave.",
        Setting::Any,
        false,
        &[(Unrest, 11), (Group(Civic), -9)],
    ),
    event(
        "Pay dispute",
        "Clerks and inspectors work to rule over frozen pay.",
        Setting::Any,
        false,
        &[(Unrest, 7), (Group(CivilService), -13)],
    ),
    event(
        "Insult to the faithful",
        "An official's remark about religion leads to protests across the country.",
        Setting::Any,
        false,
        &[(Unrest, 9), (Group(Faith), -14)],
    ),
    event(
        "Barracks grumbling",
        "Late pay and poor boots: officers put their names to a letter.",
        Setting::Any,
        false,
        &[(Group(Security), -14), (Loyalty, -6)],
    ),
    event(
        "Contraband ring",
        "A relative of the ruling circle is caught with a warehouse of luxury goods.",
        Setting::Closed,
        false,
        &[(Legitimacy, -9), (Unrest, 7), (Loyalty, -5)],
    ),
    event(
        "Rival faction",
        "A rival collects allies inside the ruling circle.",
        Setting::Closed,
        false,
        &[(Loyalty, -14), (Legitimacy, -4)],
    ),
    event(
        "Bread queues",
        "Supplies fail in several cities and queues turn angry.",
        Setting::Closed,
        false,
        &[(Unrest, 14), (Group(Labour), -9)],
    ),
    event(
        "Sporting triumph",
        "The national team wins, and celebrations continue into the next working day.",
        Setting::Any,
        true,
        &[(Unrest, -6), (Legitimacy, 4)],
    ),
    event(
        "Bumper harvest",
        "Barns are full and market prices fall.",
        Setting::Any,
        true,
        &[(Unrest, -5), (Group(Farmers), 9)],
    ),
    event(
        "Wage settlement",
        "Employers and workers sign a two-year peace.",
        Setting::Any,
        true,
        &[(Unrest, -6), (Group(Labour), 9), (Group(Business), 4)],
    ),
    event(
        "Rescue praised",
        "Soldiers and medics save a flooded town.",
        Setting::Any,
        true,
        &[
            (Legitimacy, 5),
            (Group(Security), 8),
            (Group(Professionals), 5),
        ],
    ),
];
/// Rare blows that hang over a government for two years. They are what makes a settled
/// system crack: the gauges they push are the ones plots and uprisings are made of.
static STORMS: [Incident; 7] = [
    event(
        "The passed-over generals",
        "The leader's relatives receive promotions, and senior officers begin to lose their loyalty.",
        Setting::Closed,
        false,
        &[(Group(Security), -52), (Loyalty, -26), (Legitimacy, -8)],
    ),
    event(
        "Rival heirs",
        "Two possible successors give orders of their own, and the ruling circle is split between them.",
        Setting::Closed,
        false,
        &[
            (Loyalty, -32),
            (Group(Security), -42),
            (Group(CivilService), -16),
            (Legitimacy, -12),
        ],
    ),
    event(
        "A death in custody",
        "A student has died in a police cell. The funeral grows into a large protest that continues for days.",
        Setting::Closed,
        false,
        &[
            (Unrest, 40),
            (Group(Civic), -28),
            (Group(Professionals), -20),
            (Group(Faith), -12),
            (Legitimacy, -16),
        ],
    ),
    event(
        "The bribery trial",
        "A former minister names the officials who took bribes, in three days of televised hearings.",
        Setting::Elected,
        false,
        &[
            (Legitimacy, -24),
            (Unrest, 28),
            (Group(Civic), -24),
            (Group(Professionals), -14),
        ],
    ),
    event(
        "Banking panic",
        "Long queues form outside the banks before dawn. By noon many have closed.",
        Setting::Any,
        false,
        &[
            (Unrest, 30),
            (Legitimacy, -14),
            (Group(Business), -28),
            (Group(Professionals), -18),
            (Group(Labour), -16),
        ],
    ),
    event(
        "Bread riots",
        "The price of bread doubles in a month, and shops are looted in several cities.",
        Setting::Any,
        false,
        &[
            (Unrest, 42),
            (Legitimacy, -14),
            (Group(Labour), -26),
            (Group(Farmers), -14),
            (Group(Civic), -14),
        ],
    ),
    event(
        "The poisoned river",
        "A tailings dam fails above four towns. Inspectors had been told not to report the danger.",
        Setting::Any,
        false,
        &[
            (Unrest, 26),
            (Legitimacy, -18),
            (Group(Civic), -26),
            (Group(Farmers), -22),
        ],
    ),
];
/// Days a storm hangs over the government it struck.
const STORM_DAYS: u32 = 720;
/// What a government can do about one, for the player who has just been hit.
fn remedy(i: &Incident) -> &'static str {
    if i.marks.iter().any(|(t, _)| *t == Group(Security)) {
        "Resentment will last for two years. Win over the security services before they start to meet in private."
    } else {
        "Resentment will last for two years. An inquiry, a concession or a new cabinet can prevent protests."
    }
}
impl World {
    /// Once every seven years or so for a settled country, more often for a brittle one.
    pub(super) fn political_storm(&mut self, content: &Content, id: &CountryId) {
        let start = content.start_day().map_or(0, CampaignDay::units);
        let own = id == &self.player;
        let p = self.polity(id);
        if self.day.units() < start + if own { 540 } else { 240 }
            || p.upheaval.is_some()
            || p.transition.is_some()
            || p.rest_until > self.day
            || STORMS
                .iter()
                .any(|s| p.memories.iter().any(|m| m.reason == s.title))
        {
            return;
        }
        let elected = p.regime.competitive();
        let beaten = p.memories.iter().any(|m| m.reason == LOST_WAR);
        let mut strain = 11
            + opening(id).grievances / 2
            + (55 - p.legitimacy).max(0) / 2
            + if beaten { 14 } else { 0 };
        if own {
            strain = match self.st().difficulty {
                Difficulty::Relaxed => strain / 2,
                Difficulty::Standard => strain,
                Difficulty::Ruthless => strain * 3 / 2,
            };
        }
        if self.roll(&format!("storm:{}", id.0), 1000) >= strain {
            return;
        }
        let armed = p.clout()[Security as usize] >= 12;
        let pool: Vec<&Incident> = STORMS
            .iter()
            .filter(|i| match i.setting {
                Setting::Any => true,
                Setting::Elected => elected,
                // Generals only matter where the army has a voice.
                Setting::Closed => {
                    !elected && (armed || i.marks.iter().all(|(t, _)| *t != Group(Security)))
                }
            })
            .collect();
        let pick = self.roll(&format!("storm:pick:{}", id.0), pool.len() as i32) as usize;
        let storm = pool[pick];
        for (topic, amount) in storm.marks {
            self.group_remember(id, *topic, *amount, STORM_DAYS, storm.title);
        }
        let place = super::super::views::name(content, id);
        self.record_politics(
            id,
            true,
            format!("{}. {} {}", storm.title, storm.text, remedy(storm)),
        );
        self.world_politics(id, &format!("{place}: {}. {}", storm.title, storm.text));
    }
    /// A victory parade on one side, an inquest on the other.
    pub(in crate::strategy) fn war_comes_home(&mut self, winner: &CountryId, loser: &CountryId) {
        self.group_remember(winner, Legitimacy, 8, 540, "A war won");
        self.group_remember(loser, Legitimacy, -14, 720, LOST_WAR);
        self.group_remember(loser, Group(Security), -16, 720, LOST_WAR);
        self.group_remember(loser, Loyalty, -10, 720, LOST_WAR);
        self.group_remember(loser, Unrest, 14, 540, LOST_WAR);
    }
    /// Roughly one incident a year for a settled country, two for a troubled one.
    pub(super) fn political_incident(&mut self, id: &CountryId) {
        let p = self.polity(id);
        if p.upheaval.is_some() || p.transition.is_some() {
            return;
        }
        let elected = p.regime.competitive();
        let strain = 7 + opening(id).grievances / 3 + (50 - p.legitimacy).max(0) / 6;
        if self.roll(&format!("incident:{}", id.0), 100) >= strain {
            return;
        }
        let good = self.roll(&format!("incident:mood:{}", id.0), 100) < 28;
        // Bad news comes one story at a time, so a run of dice cannot topple anyone.
        let live = |i: &Incident| p.memories.iter().any(|m| m.reason == i.title);
        if !good && INCIDENTS.iter().any(|i| !i.good && live(i)) {
            return;
        }
        let pool: Vec<&Incident> = INCIDENTS
            .iter()
            .filter(|i| {
                i.good == good
                    && match i.setting {
                        Setting::Any => true,
                        Setting::Elected => elected,
                        Setting::Closed => !elected,
                    }
                    && !live(i)
            })
            .collect();
        if pool.is_empty() {
            return;
        }
        let pick = self.roll(&format!("incident:pick:{}", id.0), pool.len() as i32) as usize;
        let incident = pool[pick];
        for (topic, amount) in incident.marks {
            self.group_remember(id, *topic, *amount, 270, incident.title);
        }
        self.record_politics(id, true, format!("{}. {}", incident.title, incident.text));
    }
}
