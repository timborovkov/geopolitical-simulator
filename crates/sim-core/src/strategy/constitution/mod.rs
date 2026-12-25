//! The basic law of every country: articles, political culture and state capacity.
//!
//! Who governs stays in the older `Constitution` record and in `Polity::regime`; ordinary
//! laws stay in `Polity::laws`. A basic law says which of them fit, and follows every
//! change of regime.
mod amend;
mod articles;
mod capacity;
mod crown;
mod culture;
mod opening;
mod orders;
mod overhaul;
mod review;
mod sway;
mod tenure;
mod world_crowns;

pub use amend::*;
pub use articles::*;
pub use capacity::*;
pub use crown::*;
pub use culture::*;
pub use opening::*;
pub use orders::*;
pub use overhaul::*;
pub(in crate::strategy) use tenure::*;

use super::*;

/// Constitutional events kept for each country.
const ANNALS: usize = 40;
const BREACHES: usize = 12;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CharterState {
    pub countries: BTreeMap<CountryId, BasicLaw>,
}
/// The constitution of one country and what stands behind it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BasicLaw {
    pub provisions: BTreeMap<Article, Provision>,
    /// The system of rule this country opened with.
    pub origin: Regime,
    /// Articles the ordinary procedure may not touch.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entrenched: Vec<Article>,
    pub culture: PoliticalCulture,
    pub capacity: StateCapacity,
    /// Laws in force although the constitution forbids them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breaches: Vec<Breach>,
    /// Who governed on unequal terms on the first day, and by how much.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_sway: Option<(PartyId, i32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme: Option<StateProgramme>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interim: Option<Interim>,
    /// The change of one article now being decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amendment: Option<Amendment>,
    /// A new political order under preparation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overhaul: Option<OverhaulPlan>,
    /// Articles agreed for the system of rule about to begin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub promised: Vec<Provision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crown: Option<Crown>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub annals: Vec<PoliticalRecord>,
}
/// A law that stands against an article.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Breach {
    pub law: Statute,
    pub article: Article,
    pub since: CampaignDay,
}
/// What the state is able to do, each from 0 to 1000.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateCapacity {
    /// Tax, police and schools in every part of the country.
    pub reach: i32,
    /// Trained officials who are paid on time.
    pub officials: i32,
    pub courts: i32,
    /// Freedom from bribery.
    pub honesty: i32,
}
impl CharterState {
    pub(in crate::strategy) fn opening(content: &Content) -> Self {
        Self {
            countries: content
                .countries
                .iter()
                .map(|d| (d.id.clone(), BasicLaw::opening(&d.id, &d.regime)))
                .collect(),
        }
    }
}
impl BasicLaw {
    pub fn provision(&self, article: Article) -> Provision {
        self.provisions[&article]
    }
    pub fn has(&self, p: Provision) -> bool {
        self.provision(p.article()) == p
    }
    pub fn crowned(&self) -> bool {
        self.has(Provision::ConstitutionalCrown) || self.has(Provision::RulingCrown)
    }
    /// Freedom as the constitution and the system of rule give it, from 0 to 100.
    pub fn freedom(&self) -> i32 {
        let score = |p: Provision| match p.definition().weights[CultureAxis::Liberty as usize] {
            2.. => 2,
            0..=1 => 1,
            _ => 0,
        };
        let rights = [
            Article::Speech,
            Article::Assembly,
            Article::Belief,
            Article::Equality,
            Article::Trial,
            Article::Privacy,
        ];
        let sum: i32 = rights.iter().map(|a| score(self.provision(*a))).sum();
        let vote = match self.provision(Article::Answers) {
            Provision::ToParliament | Provision::ToPresident | Provision::ToBoth => 40,
            _ => 0,
        };
        vote + sum * 5
    }
    pub(in crate::strategy) fn valid(
        &self,
        regime: &Regime,
        day: CampaignDay,
    ) -> Result<(), String> {
        if self.provisions.len() != Article::ALL.len()
            || self.provisions.iter().any(|(a, p)| p.article() != *a)
        {
            return Err("articles".into());
        }
        if let Some(p) = self.provisions.values().find(|p| !p.suits(regime)) {
            return Err(format!("{} under {}", p.label(), regime.label()));
        }
        if self.crowned() != self.has(Provision::Hereditary) {
            return Err("the crown".into());
        }
        if self.entrenched.windows(2).any(|w| w[0] >= w[1])
            || self.breaches.len() > BREACHES
            || self.breaches.iter().any(|b| b.since > day)
            || self.annals.len() > ANNALS
        {
            return Err("records".into());
        }
        if self.crown.is_some() != self.crowned()
            || self.crown.as_ref().is_some_and(|c| !c.valid(day))
        {
            return Err("the dynasty".into());
        }
        if self.amendment.as_ref().is_some_and(|a| {
            a.started > day || a.next < a.started || !(0..=12).contains(&a.campaign)
        }) || self.overhaul.as_ref().is_some_and(|o| {
            o.started > day
                || !(0..=1000).contains(&o.groundwork)
                || o.steps.windows(2).any(|w| w[0] >= w[1])
        }) {
            return Err("a change under way".into());
        }
        if self.interim.is_some_and(|i| {
            i.since > day || !(0..=100).contains(&i.pressure) || i.promised.is_some_and(|d| d < day)
        }) {
            return Err("the interim government".into());
        }
        let c = &self.capacity;
        if self
            .culture
            .values
            .iter()
            .chain(&[c.reach, c.officials, c.courts, c.honesty])
            .any(|v| !(0..=1000).contains(v))
        {
            return Err("culture or capacity".into());
        }
        Ok(())
    }
}
impl World {
    pub(in crate::strategy) fn charter(&self, id: &CountryId) -> &BasicLaw {
        &self.st().charters.countries[id]
    }
    pub(in crate::strategy) fn charter_mut(&mut self, id: &CountryId) -> &mut BasicLaw {
        self.st_mut()
            .charters
            .countries
            .get_mut(id)
            .expect("basic law")
    }
    pub fn basic_law(&self, id: &CountryId) -> Option<&BasicLaw> {
        self.strategy.as_ref()?.charters.countries.get(id)
    }
    pub fn provision(&self, id: &CountryId, article: Article) -> Provision {
        self.charter(id).provision(article)
    }
    /// Percent of political strength a group holds. The only place that reads it, so that
    /// a finer count of the population can replace it.
    pub fn group_strength(&self, id: &CountryId, kind: GroupKind) -> i32 {
        self.polity(id).clout()[kind as usize]
    }
    pub(in crate::strategy) fn note_constitution(&mut self, id: &CountryId, text: String) {
        let day = self.day;
        let b = self.charter_mut(id);
        b.annals.push(PoliticalRecord { day, text });
        let extra = b.annals.len().saturating_sub(ANNALS);
        b.annals.drain(..extra);
    }
    /// Saves from before this layer existed receive one.
    pub(in crate::strategy) fn ensure_charters(&mut self) {
        let missing: Vec<(CountryId, Regime)> = {
            let s = self.st();
            s.politics
                .countries
                .iter()
                .filter(|(id, _)| !s.charters.countries.contains_key(id))
                .map(|(id, p)| (id.clone(), p.regime.clone()))
                .collect()
        };
        for (id, regime) in missing {
            let law = BasicLaw::opening(&id, &regime);
            self.st_mut().charters.countries.insert(id, law);
        }
    }
    pub(in crate::strategy) fn charters_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.ensure_charters();
        self.note_first_sway(ids);
        for id in ids {
            self.drift_culture(id);
            self.review_breaches(id);
            self.crown_monthly(content, id);
            self.overhaul_monthly(id);
            self.capacity_monthly(id);
            self.interim_monthly(id);
        }
    }
    pub(in crate::strategy) fn charters_daily(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let Some(b) = self.basic_law(id) else {
                continue;
            };
            if b.amendment.is_some() {
                self.step_amendment(content, id);
            }
            if self.charter(id).interim.is_some() {
                self.interim_daily(content, id);
            }
            if self.charter(id).overhaul.is_some() {
                self.step_overhaul(content, id);
            }
        }
    }
    pub(in crate::strategy) fn charters_validate(&self) -> Result<(), String> {
        for (id, b) in &self.st().charters.countries {
            let Some(p) = self.politics_of(id) else {
                return Err(format!("Invalid basic law: {} is unknown", id.0));
            };
            b.valid(&p.regime, self.day)
                .map_err(|what| format!("Invalid basic law of {}: {what}", id.0))?;
        }
        Ok(())
    }
}
