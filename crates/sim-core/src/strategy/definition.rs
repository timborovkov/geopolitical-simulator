//! Authored content for the grand-strategy layer.
use super::*;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind {
    // Immediate changes.
    Approval,
    EliteSupport,
    LegislativeSupport,
    Administration,
    EnergyCapacity,
    FoodCapacity,
    /// Basis points of opening annual GDP, received or paid.
    Cash,
    Influence,
    Prestige,
    Tension,
    Readiness,
    /// Percent of current branch strength.
    Army,
    Navy,
    Air,
    Opinion,
    RegionInfluence,
    // Lasting modifiers.
    /// Hundredths of an influence point per day.
    InfluenceGain,
    /// Basis points of opening GDP per year.
    Income,
    /// Points added to the monthly approval target.
    PublicMood,
    Combat,
    Procurement,
    EnvoyEffect,
    EnvoySlots,
    Covert,
    /// Percent of research speed.
    Research,
    /// Percent of industrial output.
    Production,
}
impl EffectKind {
    pub fn lasting(self) -> bool {
        self >= Self::InfluenceGain
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Effect {
    pub kind: EffectKind,
    pub amount: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NationProfile {
    pub country: CountryId,
    pub color: [u8; 3],
    pub army: i32,
    pub navy: i32,
    pub air: i32,
    pub nuclear: bool,
    pub envoys: i32,
    pub prestige: i32,
    pub assertiveness: i32,
    pub neighbours: Vec<CountryId>,
    pub trait_name: String,
    pub trait_text: String,
    pub trait_effects: Vec<Effect>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RelationProfile {
    pub a: CountryId,
    pub b: CountryId,
    pub opinion: i32,
    pub pacts: Vec<Pact>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MinorProfile {
    pub code: String,
    pub name: String,
    pub region: String,
    pub weight: i32,
    pub stability: i32,
    pub leanings: BTreeMap<CountryId, i32>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgendaDefinition {
    pub id: String,
    pub branch: String,
    pub tier: u8,
    pub name: String,
    pub icon: String,
    pub days: u32,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<CountryId>,
    pub text: String,
    pub effects: Vec<Effect>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventTrigger {
    /// Absolute day of a dated occasion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<u32>,
    /// Minimum days between recurring appearances.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_approval: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_approval: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_energy: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_tension: Option<i32>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventOption {
    pub label: String,
    pub text: String,
    pub effects: Vec<Effect>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StrategyEvent {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub trigger: EventTrigger,
    pub text: String,
    pub options: Vec<EventOption>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StrategyDefinition {
    pub nations: Vec<NationProfile>,
    pub relations: Vec<RelationProfile>,
    pub regions: BTreeMap<String, String>,
    pub minors: Vec<MinorProfile>,
    /// Presentation only: map feature code to the government it is shown with.
    pub territories: BTreeMap<String, String>,
    pub agendas: Vec<AgendaDefinition>,
    pub events: Vec<StrategyEvent>,
}
impl StrategyDefinition {
    pub fn nation(&self, id: &CountryId) -> Option<&NationProfile> {
        thread_local! {
            // Where a profile was last found; a wrong hint only costs a search.
            static NEAR: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }
        let hint = NEAR.get();
        if let Some(n) = self.nations.get(hint).filter(|n| &n.country == id) {
            return Some(n);
        }
        let at = self.nations.iter().position(|n| &n.country == id)?;
        NEAR.set(at);
        self.nations.get(at)
    }
    pub fn minor(&self, code: &str) -> Option<&MinorProfile> {
        // The bundled packs list them by code; a pack in another order is read through.
        let near = self.minors.partition_point(|m| m.code.as_str() < code);
        (self.minors.get(near).filter(|m| m.code == code))
            .or_else(|| self.minors.iter().find(|m| m.code == code))
    }
    pub fn agenda(&self, id: &str) -> Option<&AgendaDefinition> {
        self.agendas.iter().find(|a| a.id == id)
    }
    pub fn event(&self, id: &str) -> Option<&StrategyEvent> {
        self.events.iter().find(|e| e.id == id)
    }
    /// True when both powers have authored interests in at least one common region.
    pub fn neighbourhood(&self, a: &CountryId, b: &CountryId) -> bool {
        let near = self.home_regions(a);
        self.home_regions(b).iter().any(|r| near.contains(r))
    }
    /// Regions where a power has had a real say since before the campaign.
    pub(in crate::strategy) fn home_regions(
        &self,
        id: &CountryId,
    ) -> std::collections::BTreeSet<&str> {
        (self.minors.iter())
            .filter(|m| m.leanings.get(id).is_some_and(|v| *v >= 20))
            .map(|m| m.region.as_str())
            .collect()
    }
    pub fn adjacent(&self, a: &CountryId, b: &CountryId) -> bool {
        self.nation(a).is_some_and(|n| n.neighbours.contains(b))
    }
    pub(crate) fn validate(&self, content: &Content) -> Result<(), String> {
        let fail = |what: &str| Err(format!("Invalid grand-strategy definition: {what}"));
        let known = |id: &CountryId| content.country(id).is_some();
        let unique = |ids: Vec<&str>| {
            let count = ids.len();
            ids.into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == count
        };
        if self.nations.len() != content.countries.len()
            || !unique(self.nations.iter().map(|n| n.country.0.as_str()).collect())
            || self.nations.iter().any(|n| {
                !known(&n.country)
                    || [n.army, n.navy, n.air]
                        .iter()
                        .any(|v| !(0..=500).contains(v))
                    || !(1..=8).contains(&n.envoys)
                    || !(0..=100).contains(&n.prestige)
                    || !(0..=100).contains(&n.assertiveness)
                    || n.neighbours
                        .iter()
                        .any(|x| !known(x) || !self.adjacent(x, &n.country))
                    || n.trait_effects.iter().any(|e| !e.kind.lasting())
            })
        {
            return fail("nation profiles");
        }
        let mut pairs = std::collections::BTreeSet::new();
        for r in &self.relations {
            if r.a >= r.b
                || !known(&r.a)
                || !known(&r.b)
                || !(-100..=100).contains(&r.opinion)
                || !pairs.insert((&r.a, &r.b))
            {
                return fail("relations");
            }
        }
        if !unique(self.minors.iter().map(|m| m.code.as_str()).collect())
            || self.minors.iter().any(|m| {
                known(&CountryId(m.code.clone())) && !is_world_power(&m.code)
                    || !self.regions.contains_key(&m.region)
                    || !(1..=10).contains(&m.weight)
                    || !(0..=100).contains(&m.stability)
                    || m.leanings
                        .iter()
                        .any(|(c, v)| !known(c) || !(1..=100).contains(v))
                    || m.leanings.values().sum::<i32>() > 100
            })
        {
            return fail("regional states");
        }
        let effects_valid = |effects: &[Effect]| {
            effects.iter().all(|e| {
                (-200..=200).contains(&e.amount)
                    && e.days
                        .is_none_or(|d| (1..=3650).contains(&d) && e.kind.lasting())
                    && match e.kind {
                        EffectKind::Opinion => e
                            .target
                            .as_ref()
                            .is_some_and(|t| t == "all" || known(&CountryId(t.clone()))),
                        EffectKind::RegionInfluence => e
                            .target
                            .as_ref()
                            .is_some_and(|t| self.regions.contains_key(t)),
                        _ => e.target.is_none(),
                    }
            })
        };
        if !unique(self.agendas.iter().map(|a| a.id.as_str()).collect())
            || self.agendas.iter().any(|a| {
                !(10..=400).contains(&a.days)
                    || a.country.as_ref().is_some_and(|c| !known(c))
                    || a.requires.iter().any(|r| {
                        self.agenda(r).is_none_or(|p| {
                            p.tier >= a.tier || (p.country.is_some() && p.country != a.country)
                        })
                    })
                    || !effects_valid(&a.effects)
            })
        {
            return fail("agendas");
        }
        if !unique(self.events.iter().map(|e| e.id.as_str()).collect())
            || self.events.iter().any(|e| {
                !(2..=4).contains(&e.options.len())
                    || e.trigger.day.is_some() == e.trigger.every.is_some()
                    || e.trigger.every.is_some_and(|d| d < 90)
                    || e.options.iter().any(|o| !effects_valid(&o.effects))
            })
        {
            return fail("events");
        }
        Ok(())
    }
}
