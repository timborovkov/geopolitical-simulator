//! Nuclear weapons as statecraft: arsenals, who decides, programmes, treaties,
//! standoffs and the consequences of use.
//!
//! This is a strategic abstraction only. Strengths are authored game points, stages are
//! political milestones, and nothing here describes how anything is made or works.
//! What was public knowledge on 1 January 2000 stands apart in `opening`.
mod accords;
mod aftermath;
mod ai;
mod council;
mod launch;
mod offences;
mod opening;
mod orders;
mod posture;
mod programme;
mod standoff;
mod views;
pub use accords::*;
pub use launch::*;
pub use offences::*;
pub use opening::*;
pub use orders::*;
pub use posture::*;
pub use programme::*;
pub use standoff::*;
pub use views::*;

use super::views::{bps, gdp, money_text, name, target_name};
use super::*;

/// Every report of nuclear use begins with these words, and nothing else does.
pub const NUCLEAR_USE: &str = "Nuclear weapons used:";
/// Every report of a nuclear test begins with these words.
pub const NUCLEAR_TEST: &str = "Nuclear test:";
/// Every report of an incoming attack, true or false, begins with these words.
pub const NUCLEAR_WARNING: &str = "Nuclear warning:";

simple_enum!(
    /// The three separate ways an arsenal is carried.
    NuclearLeg { Land => "Land missiles", Sea => "Submarines", Air => "Bombers" }
);
impl NuclearLeg {
    pub fn about(self) -> &'static str {
        match self {
            Self::Land => {
                "Fast and cheap to keep. Easy to find, so a first strike hits them hardest. Cannot be recalled."
            }
            Self::Sea => {
                "Dear and slow to build, but nearly impossible to find. They carry the second strike. Cannot be recalled."
            }
            Self::Air => {
                "Cheapest to build. Caught on the ground without warning, but the only leg that can be called back."
            }
        }
    }
    pub fn recallable(self) -> bool {
        self == Self::Air
    }
}
simple_enum!(
    /// How close the forces stand to use. Every government sees it.
    NuclearAlert { Calm => "Peacetime", Watch => "Raised watch", High => "High alert", Brink => "Ready to launch" }
);
simple_enum!(
    NuclearBudget { Lean => "Lean", Steady => "Steady", Generous => "Generous" }
);
simple_enum!(
    NuclearOpenness { Secret => "Say nothing", Guarded => "Say a little", Open => "Publish the figures" }
);
simple_enum!(
    NuclearExports { Loose => "Loose", Ordinary => "Ordinary", Strict => "Strict" }
);
simple_enum!(
    /// What a government says its weapons are for.
    NuclearPurpose {
        Survival => "Survival of the state", Allies => "Protection of allies",
        Standing => "A seat at the top table", Abolition => "A world without them",
    }
);

/// One leg of the triad.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearForce {
    /// Authored strength points, never a count of weapons.
    pub strength: i32,
    /// How modern and safe the leg is, 0 through 100.
    pub quality: i32,
    pub readiness: i32,
    /// Strength the ordinary budget already pays for.
    pub baseline: i32,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum NuclearWorkKind {
    Build {
        leg: NuclearLeg,
    },
    Modernise {
        leg: NuclearLeg,
    },
    Warning,
    Shield,
    /// Civil power stations, research and trained people.
    Civil,
}
impl NuclearWorkKind {
    pub fn label(self) -> String {
        match self {
            Self::Build { leg } => format!("Build: {}", leg.label().to_lowercase()),
            Self::Modernise { leg } => format!("Modernise: {}", leg.label().to_lowercase()),
            Self::Warning => "Early warning".into(),
            Self::Shield => "Missile defence".into(),
            Self::Civil => "Civil nuclear power".into(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearWork {
    pub kind: NuclearWorkKind,
    pub started: CampaignDay,
    pub ready: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearPolicy {
    pub purpose: NuclearPurpose,
    pub budget: NuclearBudget,
    pub openness: NuclearOpenness,
    pub exports: NuclearExports,
    /// International inspectors may go where they ask.
    pub inspectors: bool,
    /// Allies promised protection.
    pub umbrella: Vec<CountryId>,
    /// Powers and smaller states whose soil carries this country's weapons.
    pub hosts: Vec<String>,
}
impl Default for NuclearPolicy {
    fn default() -> Self {
        Self {
            purpose: NuclearPurpose::Survival,
            budget: NuclearBudget::Steady,
            openness: NuclearOpenness::Guarded,
            exports: NuclearExports::Ordinary,
            inspectors: true,
            umbrella: vec![],
            hosts: vec![],
        }
    }
}
/// Everything nuclear about one power, armed or not.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearNation {
    /// In `NuclearLeg::ALL` order.
    pub legs: [NuclearForce; 3],
    /// Early warning, 0 through 100.
    pub warning: i32,
    /// Missile defence, 0 through 40: it is never a wall.
    pub shield: i32,
    /// Civil nuclear industry, 0 through 100.
    pub civil: i32,
    pub alert: NuclearAlert,
    pub alert_since: CampaignDay,
    /// What the world is told.
    pub declared: NuclearDoctrine,
    /// What the officers are told.
    pub doctrine: NuclearDoctrine,
    pub aim: NuclearAim,
    pub authority: LaunchAuthority,
    /// Commanders may fire if they lose contact with the capital.
    pub delegated: bool,
    pub next_reform: CampaignDay,
    pub policy: NuclearPolicy,
    pub works: Vec<NuclearWork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme: Option<NuclearProgramme>,
    pub accords: BTreeMap<NuclearAccord, AccordStanding>,
    /// Weapons held but never admitted.
    #[serde(default)]
    pub undeclared: bool,
    pub tested: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_test: Option<CampaignDay>,
    /// Last day of a staged disarmament under way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disarming: Option<CampaignDay>,
    /// Gave up a programme or an arsenal of its own.
    #[serde(default)]
    pub renounced: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepared: Option<PreparedLaunch>,
    /// Officers refused an order; nobody will carry another out before this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused_until: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offences: Vec<NuclearOffence>,
}
impl NuclearNation {
    pub(super) fn blank(day: CampaignDay) -> Self {
        Self {
            legs: Default::default(),
            warning: 0,
            shield: 0,
            civil: 0,
            alert: NuclearAlert::Calm,
            alert_since: day,
            declared: NuclearDoctrine::Ambiguity,
            doctrine: NuclearDoctrine::Ambiguity,
            aim: NuclearAim::Minimum,
            authority: LaunchAuthority::Cabinet,
            delegated: false,
            next_reform: day,
            policy: NuclearPolicy::default(),
            works: vec![],
            programme: None,
            accords: BTreeMap::new(),
            undeclared: false,
            tested: false,
            last_test: None,
            disarming: None,
            renounced: false,
            prepared: None,
            refused_until: None,
            offences: vec![],
        }
    }
    pub fn total(&self) -> i32 {
        self.legs.iter().map(|l| l.strength).sum()
    }
    pub fn leg(&self, leg: NuclearLeg) -> &NuclearForce {
        &self.legs[leg as usize]
    }
    pub fn armed(&self) -> bool {
        self.total() > 0
    }
    pub fn standing(&self, accord: NuclearAccord) -> AccordStanding {
        self.accords.get(&accord).cloned().unwrap_or_default()
    }
    pub fn member(&self, accord: NuclearAccord) -> bool {
        self.standing(accord).stage == AccordStage::Member
    }
}
/// A weapons state among the smaller countries.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmallerArsenal {
    pub strength: i32,
    /// Its own government says so.
    pub declared: bool,
}
/// Lasting damage in one country, 0 through 100 each.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearScar {
    pub ruin: i32,
    pub fallout: i32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearState {
    pub nations: BTreeMap<CountryId, NuclearNation>,
    pub smaller: BTreeMap<String, SmallerArsenal>,
    /// Governments with a direct line, each pair sorted.
    pub hotlines: Vec<(CountryId, CountryId)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standoffs: Vec<NuclearStandoff>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub matters: Vec<NuclearMatter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flights: Vec<NuclearFlight>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strikes: Vec<NuclearStrikeRecord>,
    /// Powers and smaller states, by code.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub scars: BTreeMap<String, NuclearScar>,
    /// Dead still to leave the population, in thousandths.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub toll: BTreeMap<CountryId, u32>,
    /// Darkened skies and failed harvests, 0 through 100.
    #[serde(default)]
    pub winter: i32,
    /// Governments in a staged disarmament agreed by a world conference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conference: Option<DisarmamentConference>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DisarmamentConference {
    pub members: Vec<CountryId>,
    pub until: CampaignDay,
}

/// Lasting effects this module owns and rebuilds every month.
const OWN_SOURCES: [&str; 8] = [
    "Nuclear forces",
    "Weapons programme",
    "Nuclear policy",
    "Nuclear devastation",
    "Fallout",
    "Failed harvests",
    "Nuclear outcast",
    "Refugees",
];
/// Yearly upkeep of one strength point, in millions.
fn upkeep_price(leg: NuclearLeg) -> i64 {
    match leg {
        NuclearLeg::Land => 25,
        NuclearLeg::Sea => 60,
        NuclearLeg::Air => 35,
    }
}
/// The next multiple of five, for limits people can remember.
fn round_to_five(v: i32) -> i32 {
    (v + 4) / 5 * 5
}
fn later(day: CampaignDay, days: u32) -> CampaignDay {
    CampaignDay::new(day.units() + days)
}
fn pair(a: &CountryId, b: &CountryId) -> (CountryId, CountryId) {
    if a < b {
        (a.clone(), b.clone())
    } else {
        (b.clone(), a.clone())
    }
}

impl World {
    /// Everything nuclear in this campaign, for panels and maps.
    pub fn nuclear_state(&self) -> Option<&NuclearState> {
        self.strategy.as_ref().map(|s| &s.nuclear)
    }
    fn nu(&self) -> &NuclearState {
        &self.st().nuclear
    }
    fn nu_mut(&mut self) -> &mut NuclearState {
        &mut self.st_mut().nuclear
    }
    /// Everything nuclear about a power. Panels must not show another country's truth.
    pub fn nuclear_nation(&self, id: &CountryId) -> &NuclearNation {
        static BLANK: std::sync::LazyLock<NuclearNation> =
            std::sync::LazyLock::new(|| NuclearNation::blank(CampaignDay::new(0)));
        self.strategy
            .as_ref()
            .and_then(|s| s.nuclear.nations.get(id))
            .unwrap_or(&BLANK)
    }
    fn nun_mut(&mut self, id: &CountryId) -> &mut NuclearNation {
        let day = self.day;
        self.nu_mut()
            .nations
            .entry(id.clone())
            .or_insert_with(|| NuclearNation::blank(day))
    }
    /// The one answer to "does this government have nuclear weapons today".
    /// Campaigns without a live record keep the fixed answer of their definition.
    pub fn nuclear_power(&self, content: &Content, id: &CountryId) -> bool {
        match self
            .strategy
            .as_ref()
            .and_then(|s| s.nuclear.nations.get(id))
        {
            Some(n) => n.armed(),
            None => content
                .strategy
                .as_ref()
                .and_then(|s| s.nation(id))
                .is_some_and(|n| n.nuclear),
        }
    }
    /// A smaller state no government would dare to invade.
    pub fn nuclear_smaller_state(&self, code: &str) -> Option<&SmallerArsenal> {
        self.strategy.as_ref()?.nuclear.smaller.get(code)
    }
    /// The direct lines between governments, once both agreed to one.
    pub fn nuclear_hotline(&self, a: &CountryId, b: &CountryId) -> bool {
        self.nu().hotlines.contains(&pair(a, b))
    }
    /// Tell the player, in words that always begin the same way.
    fn nuclear_news(&mut self, involved: &[&CountryId], text: &str) {
        let player = self.player.clone();
        self.event(&player, true, text.to_string());
        for id in involved.iter().filter(|c| ***c != player) {
            self.event(id, false, text.to_string());
        }
    }

    pub(in crate::strategy) fn nuclear_daily(&mut self, content: &Content) {
        if self.nu().nations.is_empty() {
            self.st_mut().nuclear = NuclearState::opening(content);
        }
        let ids: Vec<CountryId> = self.nu().nations.keys().cloned().collect();
        let day = self.day;
        for id in &ids {
            self.finish_nuclear_works(content, id);
            self.step_accord_notice(content, id);
            let n = self.nun_mut(id);
            if n.refused_until.is_some_and(|d| d <= day) {
                n.refused_until = None;
            }
            if n.prepared.as_ref().is_some_and(|p| p.expires <= day) {
                n.prepared = None;
                self.event(
                    id,
                    false,
                    "The order to prepare a launch lapses.".to_string(),
                );
            }
        }
        self.land_nuclear_flights(content);
        self.expire_nuclear_matters(content);
        self.step_nuclear_standoffs(content);
        self.watch_for_false_alarms(content, &ids);
    }
    pub(in crate::strategy) fn nuclear_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            self.keep_nuclear_forces(content, id);
            self.step_nuclear_programme(id);
            self.step_disarmament(content, id);
        }
        self.discover_nuclear_programmes(content, ids);
        self.check_nuclear_promises(content);
        self.heal_nuclear_scars();
        self.age_nuclear_offences();
        self.refresh_nuclear(content);
    }
    fn finish_nuclear_works(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let done: Vec<NuclearWork> = self
            .nuclear_nation(id)
            .works
            .iter()
            .filter(|w| w.ready <= day)
            .cloned()
            .collect();
        for w in done {
            let n = self.nun_mut(id);
            n.works.retain(|x| x != &w);
            match w.kind {
                NuclearWorkKind::Build { leg } => {
                    let l = &mut n.legs[leg as usize];
                    l.quality = (l.quality * l.strength + 85 * NUCLEAR_BLOCK)
                        / (l.strength + NUCLEAR_BLOCK);
                    l.strength = (l.strength + NUCLEAR_BLOCK).min(100);
                }
                NuclearWorkKind::Modernise { leg } => {
                    let l = &mut n.legs[leg as usize];
                    l.quality = (l.quality + 20).min(100);
                }
                NuclearWorkKind::Warning => n.warning = (n.warning + 12).min(100),
                NuclearWorkKind::Shield => n.shield = (n.shield + 8).min(40),
                NuclearWorkKind::Civil => {
                    n.civil = (n.civil + 8).min(100);
                    self.apply_effects(
                        content,
                        id,
                        &[Effect {
                            kind: EffectKind::EnergyCapacity,
                            amount: 2,
                            days: None,
                            target: None,
                        }],
                        "Civil nuclear power",
                    );
                }
            }
            let own = id == &self.player;
            self.event(id, own, format!("{}: finished.", w.kind.label()));
        }
    }
    /// Land missiles from nowhere, or none where there were some.
    pub(in crate::strategy) fn cheat_nukes(&mut self, content: &Content, id: &CountryId, by: i32) {
        let n = self.nun_mut(id);
        let was_armed = n.armed();
        let leg = &mut n.legs[NuclearLeg::Land as usize];
        leg.strength = (leg.strength + by).clamp(0, 100);
        if leg.strength > 0 {
            leg.quality = leg.quality.max(80);
            leg.readiness = leg.readiness.max(60);
        } else {
            *leg = NuclearForce::default();
        }
        if n.armed() {
            // Nobody works towards a weapon it already has.
            n.programme = None;
            n.renounced = false;
        } else if was_armed {
            self.disarmed(content, id);
        }
        self.refresh_nuclear(content);
    }
    fn keep_nuclear_forces(&mut self, content: &Content, id: &CountryId) {
        let competitive = self.competitive_rule(content, id);
        let day = self.day.units() / 30;
        let n = self.nun_mut(id);
        let target = [45, 65, 85, 97][n.alert as usize]
            + match n.policy.budget {
                NuclearBudget::Lean => -12,
                NuclearBudget::Steady => 0,
                NuclearBudget::Generous => 6,
            };
        for l in &mut n.legs {
            if l.strength == 0 {
                *l = NuclearForce {
                    baseline: l.baseline,
                    ..Default::default()
                };
                continue;
            }
            l.readiness = (l.readiness + (target - l.readiness).clamp(-12, 12)).clamp(0, 100);
            // Machines age; money decides how fast.
            let step = match n.policy.budget {
                NuclearBudget::Lean => day.is_multiple_of(3).then_some(-1),
                NuclearBudget::Steady => None,
                NuclearBudget::Generous => day.is_multiple_of(3).then_some(1),
            };
            l.quality = (l.quality + step.unwrap_or(0)).clamp(10, 100);
        }
        let (alert, armed) = (n.alert, n.armed());
        if armed && alert >= NuclearAlert::High {
            self.shift_tension(if alert == NuclearAlert::Brink { 5 } else { 2 });
            if competitive {
                self.shift_approval(id, -1);
            }
        }
    }
    fn competitive_rule(&self, content: &Content, id: &CountryId) -> bool {
        self.governing_regime(content, id)
            .is_ok_and(|r| r.competitive())
    }
    /// Yearly cost beyond the budget of 2000, in millions; negative when cuts save money.
    pub fn nuclear_upkeep(&self, id: &CountryId) -> i64 {
        let n = self.nuclear_nation(id);
        let base: i64 = NuclearLeg::ALL
            .iter()
            .map(|l| {
                let f = n.leg(*l);
                upkeep_price(*l) * i64::from(f.strength - f.baseline)
            })
            .sum();
        let whole: i64 = NuclearLeg::ALL
            .iter()
            .map(|l| upkeep_price(*l) * i64::from(n.leg(*l).strength))
            .sum();
        let budget = match n.policy.budget {
            NuclearBudget::Lean => -whole / 4,
            NuclearBudget::Steady => 0,
            NuclearBudget::Generous => whole / 3,
        };
        let aim = if n.aim == NuclearAim::Warfighting && n.armed() {
            whole / 6
        } else {
            0
        };
        let alert = whole * [0, 5, 20, 45][n.alert as usize] / 100;
        base + budget + aim + alert
    }
    /// Lasting effects of weapons, policy, ruin and fallout on one government.
    fn nuclear_effects(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> Vec<(&'static str, EffectKind, i32)> {
        use EffectKind as E;
        let n = self.nuclear_nation(id);
        let s = self.nu();
        let mut out: Vec<(&'static str, E, i32)> = vec![];
        let mut add = |source, kind, v: i32| {
            if v != 0 {
                out.push((source, kind, v));
            }
        };
        let share = |v: i64| (v * 10_000 / gdp(content, id)) as i32;
        add(
            "Nuclear forces",
            E::Income,
            -share(self.nuclear_upkeep(id)).clamp(-60, 120),
        );
        if let Some(p) = n.programme.as_ref().filter(|p| !p.frozen) {
            add(
                "Weapons programme",
                E::Income,
                -share(self.programme_price(content, id, p.effort)),
            );
        }
        let (mood, gain) = self.nuclear_politics(content, id);
        add("Nuclear policy", E::PublicMood, mood);
        add("Nuclear policy", E::InfluenceGain, gain);
        let scar = s.scars.get(&id.0).cloned().unwrap_or_default();
        add("Nuclear devastation", E::Income, -scar.ruin * 9);
        add("Nuclear devastation", E::PublicMood, -(scar.ruin * 2 / 5));
        add("Nuclear devastation", E::Production, -(scar.ruin * 3 / 5));
        add("Nuclear devastation", E::Combat, -(scar.ruin / 2));
        add("Fallout", E::Income, -scar.fallout * 2);
        add("Fallout", E::PublicMood, -(scar.fallout / 8));
        add("Failed harvests", E::Income, -s.winter * 3);
        add("Failed harvests", E::PublicMood, -(s.winter / 8));
        if self.nuclear_outcast(id) {
            add("Nuclear outcast", E::InfluenceGain, -60);
        }
        let camps: i32 = content
            .strategy
            .iter()
            .flat_map(|r| {
                s.scars.iter().filter(move |(c, _)| {
                    r.adjacent(id, &CountryId((*c).clone())) || by_land(id, c)
                })
            })
            .map(|(_, x)| x.ruin / 4)
            .sum();
        add("Refugees", E::Income, -camps.min(30));
        out
    }
    pub(in crate::strategy) fn refresh_nuclear(&mut self, content: &Content) {
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in ids {
            let wanted = self.nuclear_effects(content, &id);
            let n = self.nation_mut(&id);
            let ours = |m: &Modifier| m.until.is_none() && OWN_SOURCES.contains(&m.source.as_str());
            let same = n
                .modifiers
                .iter()
                .filter(|m| ours(m))
                .map(|m| (m.source.as_str(), m.kind, m.amount))
                .eq(wanted.iter().copied());
            if !same {
                n.modifiers.retain(|m| !ours(m));
                for (source, kind, amount) in wanted {
                    n.set_modifier(source, kind, amount);
                }
            }
        }
    }
    pub(in crate::strategy) fn nuclear_validate(&self) -> Result<(), String> {
        let state = self.st();
        let s = &state.nuclear;
        let fail = |what: &str| Err(format!("Invalid nuclear state: {what}"));
        let known = |c: &CountryId| state.nations.contains_key(c);
        let place = |c: &String| state.minors.contains_key(c) || known(&CountryId(c.clone()));
        let percent = |v: i32| (0..=100).contains(&v);
        let day = self.day;
        // Saves from before this system are filled in on the next day.
        if !s.nations.is_empty() && s.nations.keys().ne(state.nations.keys()) {
            return fail("countries");
        }
        for (id, n) in &s.nations {
            if n.legs.iter().any(|l| {
                ![l.strength, l.quality, l.readiness, l.baseline]
                    .into_iter()
                    .all(percent)
            }) || !percent(n.warning)
                || !(0..=40).contains(&n.shield)
                || !percent(n.civil)
                || n.alert_since > day
            {
                return fail("arsenal");
            }
            if !n.armed() && (n.undeclared || n.prepared.is_some() || n.alert != NuclearAlert::Calm)
            {
                return fail("posture without weapons");
            }
            if n.programme.as_ref().is_some_and(|p| {
                !percent(p.progress)
                    || p.started > day
                    || p.known
                        .iter()
                        .any(|(c, v)| !known(c) || c == id || !percent(*v))
                    || p.help.as_ref().is_some_and(|c| !known(c) || c == id)
            }) || n.armed() && n.programme.is_some()
            {
                return fail("programme");
            }
            if n.works.len() > MAX_NUCLEAR_WORKS
                || n.works.iter().any(|w| w.started > day || w.ready <= day)
                || n.policy.umbrella.iter().any(|c| !known(c) || c == id)
                || n.policy.hosts.iter().any(|c| !place(c) || c == &id.0)
            {
                return fail("policy");
            }
            if n.offences.iter().any(|o| {
                !(0..=10).contains(&o.proof)
                    || o.day > day
                    || o.against.as_ref().is_some_and(|c| !known(c))
            }) {
                return fail("record of offences");
            }
            if n.prepared.as_ref().is_some_and(|p| {
                !known(&p.target) || &p.target == id || p.ordered > day || p.expires <= day
            }) {
                return fail("prepared launch");
            }
        }
        if s.smaller
            .iter()
            .any(|(c, a)| !state.minors.contains_key(c) || !(1..=100).contains(&a.strength))
            || s.hotlines
                .iter()
                .any(|(a, b)| a >= b || !known(a) || !known(b))
        {
            return fail("arsenals and lines");
        }
        if s.standoffs.iter().any(|x| {
            x.a == x.b
                || !known(&x.a)
                || !known(&x.b)
                || x.by != x.a && x.by != x.b
                || x.since > day
        }) || s
            .flights
            .iter()
            .any(|f| !known(&f.by) || !known(&f.target) || f.by == f.target || f.lands <= day)
            || s.matters
                .iter()
                .any(|m| m.to != self.player || m.expires <= day || !m.kind.known(state))
        {
            return fail("standoffs");
        }
        if s.strikes
            .iter()
            .any(|r| r.day > day || !known(&r.by) || !known(&r.target))
            || s.scars
                .iter()
                .any(|(c, x)| !place(c) || !percent(x.ruin) || !percent(x.fallout))
            || !percent(s.winter)
            || s.toll.iter().any(|(c, x)| !known(c) || *x > 900)
            || s.conference
                .as_ref()
                .is_some_and(|c| c.members.iter().any(|m| !known(m)))
        {
            return fail("aftermath");
        }
        Ok(())
    }
}
