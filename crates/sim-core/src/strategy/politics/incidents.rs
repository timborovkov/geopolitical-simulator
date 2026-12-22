//! Small political shocks: scandals, strikes, good news. Authored, invented events that
//! leave a mark on the gauges for a few months and give the government something to answer.
use super::*;
use GroupKind::*;
use MemoryTopic::{Group, Legitimacy, Loyalty, Unrest};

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
        "Receipts leak: a minister billed the state for a moat.",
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
        "An audit finds wards without doctors and doctors without wards.",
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
        "An official's remark empties the pulpits into the streets.",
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
        "The national side wins, and nobody works on Monday.",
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
impl World {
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
