//! Rebellions and civil wars: how lasting anger in a province becomes protest, armed
//! bands, a rebellion and, in a divided state, a civil war with two sides on the map.
//!
//! Every step is slow and announced. Anger builds over years (`climate.rs`), the balance
//! between rebels and government moves a few points a month (`course.rs`), governments
//! and foreign powers act through a handful of orders (`orders.rs`), and four endings
//! are possible (`endings.rs`): the rebels are beaten, both sides sign, the rebels take
//! the capital, or a province goes its own way.
//!
//! A smaller state is one place: it has a civil war or it has none, and powers may back
//! either side. Uprisings for independence belong to a movement for self-rule where the
//! campaign has them; those fought on 1 January 2000 come from its table, and the struggles
//! for a government from `data/civil-wars-2000.json`.
//! Every threshold, speed and size here is an AUTHORED GAME VALUE.
mod armed_movements;
mod climate;
mod course;
mod endings;
mod opening_risings;
mod orders;
mod rebel_ai;
pub use climate::*;
pub use course::*;
pub use orders::*;

use super::*;

simple_enum!(
    /// How far things have gone.
    RebelStage {
        Discontent => "Discontent",
        Protest => "Protest",
        Bands => "Armed bands",
        Rebellion => "Rebellion",
        CivilWar => "Civil war",
    }
);
simple_enum!(
    /// What they want.
    RebelCause {
        OwnCountry => "A country of their own",
        OldFlag => "Return to their old country",
        Power => "A different government",
    }
);
simple_enum!(
    /// The two sides anyone abroad can help.
    RebelSide {
        Government => "The government",
        Rebels => "The rebels",
    }
);
simple_enum!(
    /// Who is sent to deal with it, until further notice.
    RebelStance {
        Local => "Leave it to the province",
        Police => "Send the police",
        Army => "Send the army",
    }
);
simple_enum!(
    /// How it ended.
    RebelEnding {
        Faded => "The anger passed",
        Defeated => "The rebels were beaten",
        Settled => "Both sides signed",
        Takeover => "The rebels took power",
        Breakaway => "The province broke away",
    }
);

/// One uprising, from the first petitions to its ending.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RebelRising {
    pub id: u64,
    /// The power or smaller state it is directed against.
    pub country: String,
    /// Where it began: a province, or the smaller state itself.
    pub home: String,
    pub cause: RebelCause,
    /// The movement for self-rule whose people are fighting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movement: Option<u64>,
    pub stage: RebelStage,
    pub began: CampaignDay,
    pub stage_since: CampaignDay,
    /// Armed strength of the rebels against the state, 0 through 100.
    #[serde(default)]
    pub strength: i32,
    /// Change of strength last month.
    #[serde(default)]
    pub trend: i32,
    /// Percent of each province in rebel hands.
    #[serde(default)]
    pub held: BTreeMap<String, i32>,
    #[serde(default)]
    pub backers: BTreeMap<CountryId, RebelBacking>,
    pub stance: RebelStance,
    /// Talks under way, until this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub talks: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_talks: Option<CampaignDay>,
    /// A programme of reforms runs until this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reform: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amnesty: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RebelBacking {
    pub side: RebelSide,
    pub since: CampaignDay,
    /// Whether the world knows.
    pub known: bool,
}
/// A province that governs itself after a rebellion.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FreeProvince {
    pub from: CountryId,
    pub since: CampaignDay,
    /// Its old government accepted it.
    #[serde(default)]
    pub recognised: bool,
}
/// A finished uprising, for the chronicle.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RebelRecord {
    pub country: String,
    pub home: String,
    pub cause: RebelCause,
    pub began: CampaignDay,
    pub ended: CampaignDay,
    pub peak: RebelStage,
    pub ending: RebelEnding,
    /// Year in which a war older than the campaign began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<i32>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct RebelState {
    /// Lasting anger by province, 0 through 100. Absent means none.
    pub anger: BTreeMap<String, i32>,
    pub risings: Vec<RebelRising>,
    /// Provinces with their own parliament, and since when.
    pub home_rule: BTreeMap<String, CampaignDay>,
    /// Countries where nobody takes up arms again before this day.
    pub rest: BTreeMap<String, CampaignDay>,
    pub free: BTreeMap<String, FreeProvince>,
    /// Newest last.
    pub records: Vec<RebelRecord>,
    /// When the uprisings began that are older than the campaign.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub before: BTreeMap<u64, OldRising>,
}
/// What an uprising of the opening brings with it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OldRising {
    /// Month and year in which it began.
    pub since: String,
    /// Points of strength a month from bases, money and men won over the years.
    pub roots: i32,
}
impl RebelRising {
    pub fn armed(&self) -> bool {
        self.stage >= RebelStage::Bands
    }
    pub fn backers_of(&self, side: RebelSide) -> impl Iterator<Item = (&CountryId, &RebelBacking)> {
        self.backers.iter().filter(move |(_, b)| b.side == side)
    }
}
impl RebelState {
    /// Saves from before this system read the same as a world where nobody was ever angry.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    pub fn rising(&self, id: u64) -> Option<&RebelRising> {
        self.risings.iter().find(|r| r.id == id)
    }
    /// Uprisings against one government.
    pub fn against<'a>(&'a self, country: &'a str) -> impl Iterator<Item = &'a RebelRising> + 'a {
        self.risings.iter().filter(move |r| r.country == country)
    }
    /// The uprising that holds or began in a province or smaller state.
    pub fn rising_in(&self, place: &str) -> Option<&RebelRising> {
        self.risings
            .iter()
            .find(|r| r.home == place || r.held.contains_key(place))
    }
}

/// Wars of the first day are numbered from here, apart from the campaign's other numbers, on
/// which the chance of many unrelated events depends.
const OPENING_WARS: u64 = 1 << 40;
/// Finished uprisings kept.
const REBEL_RECORDS: usize = 60;

impl World {
    pub(in crate::strategy) fn rb(&self) -> &RebelState {
        &self.st().rebels
    }
    pub(in crate::strategy) fn rb_mut(&mut self) -> &mut RebelState {
        &mut self.st_mut().rebels
    }
    fn rising_mut(&mut self, id: u64) -> Option<&mut RebelRising> {
        self.rb_mut().risings.iter_mut().find(|r| r.id == id)
    }
    /// The power an uprising is directed against, when it is one.
    pub(in crate::strategy) fn rebel_power(&self, r: &RebelRising) -> Option<CountryId> {
        let id = CountryId(r.country.clone());
        self.st().nations.contains_key(&id).then_some(id)
    }
    /// Provinces of the powers and smaller states where rebels rule at least half, with
    /// the percent they hold.
    pub fn rebel_provinces(&self) -> BTreeMap<String, i32> {
        self.strategy.as_ref().map_or_else(BTreeMap::new, |s| {
            s.rebels
                .risings
                .iter()
                .flat_map(|r| &r.held)
                .filter(|(_, v)| **v >= 50)
                .map(|(id, v)| (id.clone(), *v))
                .collect()
        })
    }
    /// Army points tied down by an uprising at home.
    pub(in crate::strategy) fn rebel_garrisons(&self, id: &CountryId) -> i32 {
        self.rb()
            .against(&id.0)
            .filter(|r| r.stance == RebelStance::Army)
            .map(|r| {
                // The opening forces are those that a war of the first day leaves free.
                let sent = (self.opening_war(r).filter(|w| w.army))
                    .map_or(0, |w| 2 + w.strength / 12 + w.held.len() as i32);
                (2 + r.strength / 12 + r.held.len() as i32 - sent).max(0)
            })
            .sum()
    }
    pub(in crate::strategy) fn rebels_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.settle_anger();
        self.begin_risings(content, ids);
        self.minor_risings(content);
        let open: Vec<u64> = self.rb().risings.iter().map(|r| r.id).collect();
        for id in open {
            self.step_rising(content, id);
        }
        self.review_free_provinces(content);
        for id in ids {
            self.rebel_accounts(id);
        }
    }
    /// Lasting costs of uprisings, reforms, home rule and help abroad, by name.
    fn rebel_accounts(&mut self, id: &CountryId) {
        let (mut losses, mut mood, mut reform, mut army) = (0, 0, 0, 0);
        for r in self.rb().against(&id.0) {
            let step = r.stage as i32;
            // The opening budget already pays for a war of the first day as it was then.
            let paid = self.opening_war(r);
            if r.armed() {
                let (lost, sad) = paid.map_or((0, 0), |w| {
                    (
                        4 * (w.stage() as i32 - 1) + w.strength / 5,
                        w.stage() as i32 - 1,
                    )
                });
                losses -= (4 * (step - 1) + r.strength / 5 - lost).max(0);
                mood -= (step - 1 - sad).max(0);
            }
            if r.reform.is_some_and(|d| d > self.day) {
                reform -= 12;
            }
            if r.stance == RebelStance::Army {
                let sent = (paid.filter(|w| w.army)).map_or(0, |w| 6 + w.strength / 10);
                army -= (6 + r.strength / 10 - sent).max(0);
            }
        }
        let rule: i32 = self
            .rb()
            .home_rule
            .keys()
            .filter(|p| self.st().province_holder(p) == Some(id.0.as_str()))
            .filter_map(|p| province_profile(p))
            .map(|p| -(p.economy / 12).clamp(1, 12))
            .sum();
        let abroad = -7
            * self
                .rb()
                .risings
                .iter()
                .filter(|r| r.backers.contains_key(id))
                .count() as i32;
        let n = self.nation_mut(id);
        n.set_modifier("Armed uprising", EffectKind::Income, losses);
        n.set_modifier("Armed uprising", EffectKind::PublicMood, mood);
        n.set_modifier("Reforms in angry provinces", EffectKind::Income, reform);
        n.set_modifier("Army against the rebels", EffectKind::Income, army);
        n.set_modifier("Provinces with home rule", EffectKind::Income, rule);
        n.set_modifier("Help in a civil war abroad", EffectKind::Income, abroad);
    }
    pub(in crate::strategy) fn rebels_valid(&self) -> Result<(), String> {
        let state = self.st();
        let s = &state.rebels;
        let map = &state.provinces.provinces;
        // A save without provinces gets them on its first day.
        let place = |id: &String| map.is_empty() || map.contains_key(id);
        let percent = |v: &i32| (0..=100).contains(v);
        let ok = s.anger.iter().all(|(id, v)| place(id) && percent(v))
            && s.home_rule.keys().all(place)
            && s.free
                .iter()
                .all(|(id, f)| place(id) && state.nations.contains_key(&f.from))
            && s.risings.iter().all(|r| {
                (r.id < state.next_id || r.id > OPENING_WARS)
                    && place(&r.home)
                    && percent(&r.strength)
                    && r.held.iter().all(|(id, v)| place(id) && percent(v))
                    && r.backers.keys().all(|b| state.nations.contains_key(b))
            });
        if ok {
            Ok(())
        } else {
            Err("Invalid state of the rebellions".into())
        }
    }
}
