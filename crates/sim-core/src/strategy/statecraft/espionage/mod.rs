//! Intelligence as an institution: services with chiefs and budgets, officers abroad,
//! what is known of others and how surely, staged operations, and the hunt at home.
//!
//! Everything here is abstract. Services carry generic titles, every person is
//! invented, opening levels are AUTHORED GAME VALUES derived from economic size and
//! system of rule, and no text describes how such work is really done.
mod dilemmas;
mod estimates;
mod evidence;
mod home;
mod monthly;
mod officers;
mod operations;
mod service;
pub use dilemmas::*;
pub use estimates::*;
pub use evidence::*;
pub use home::*;
pub use officers::*;
pub use operations::*;
pub use service::*;

use super::super::views::{name, scale};
use super::*;

/// What a covert success leaves in place.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    /// A listening post on the other government's lines.
    Tap,
    /// Somebody inside who reports.
    Insider,
    /// A false picture the target believes.
    Deception,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Asset {
    pub id: u64,
    pub kind: AssetKind,
    pub owner: CountryId,
    pub target: CountryId,
    pub since: CampaignDay,
    pub until: CampaignDay,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EspionageState {
    pub services: BTreeMap<CountryId, Service>,
    pub officers: Vec<Officer>,
    pub assets: Vec<Asset>,
    /// Proof of covert work, real or forged, that one government holds on another.
    pub cases: Vec<EspionageCase>,
    /// Matters waiting for the player's decision.
    pub dilemmas: Vec<Dilemma>,
    /// What the player's service believes about the other powers.
    pub dossiers: BTreeMap<CountryId, Dossier>,
    /// The player's reading pile, newest last.
    pub reports: Vec<IntelReport>,
    pub last_dilemma: Option<CampaignDay>,
    pub last_warning: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IntelligenceOrder {
    SetBudget {
        level: i32,
    },
    SetFocus {
        branch: ServiceBranch,
    },
    SetPowers {
        powers: ServicePowers,
    },
    ReplaceChief {
        quality: ChiefTrait,
    },
    HireOfficer,
    PostOfficer {
        officer: u64,
        target: CountryId,
        cover: Cover,
    },
    RecallOfficer {
        officer: u64,
    },
    /// Ask for one of ours by giving up one of theirs.
    SwapOfficers {
        ours: u64,
        theirs: u64,
    },
    BuyBack {
        officer: u64,
    },
    TurnOfficer {
        officer: u64,
    },
    ReleaseOfficer {
        officer: u64,
    },
    Plan {
        target: CountryId,
        operation: OperationKind,
        approach: SpyApproach,
    },
    Abort {
        target: CountryId,
    },
    Investigate,
    Sweep,
    Protect {
        programme: Option<Programme>,
    },
    Settle {
        dilemma: u64,
        option: usize,
    },
}

impl EspionageState {
    pub(super) fn opening(content: &Content) -> Self {
        let mut state = Self::default();
        let Some(rules) = &content.strategy else {
            return state;
        };
        let start = content.start_day().unwrap_or(CampaignDay::new(0));
        for n in &rules.nations {
            let id = &n.country;
            state
                .services
                .insert(id.clone(), Service::opening(content, id, start));
            for i in 0..2 {
                state.officers.push(Officer::opening(id, i, start));
            }
        }
        state
    }
    pub fn officer(&self, id: u64) -> Option<&Officer> {
        self.officers.iter().find(|o| o.id == id)
    }
    /// The officer who runs `owner`'s network in `target`.
    pub fn resident(&self, owner: &CountryId, target: &CountryId) -> Option<&Officer> {
        self.officers
            .iter()
            .find(|o| &o.owner == owner && o.posting.as_ref() == Some(target))
    }
    pub fn asset(&self, kind: AssetKind, owner: &CountryId, target: &CountryId) -> Option<&Asset> {
        self.assets
            .iter()
            .find(|a| a.kind == kind && &a.owner == owner && &a.target == target)
    }
}
impl World {
    pub(super) fn esp(&self) -> &EspionageState {
        &self.sc().espionage
    }
    pub(super) fn esp_mut(&mut self) -> &mut EspionageState {
        &mut self.sc_mut().espionage
    }
    /// A later day; the only arithmetic on dates in this module.
    fn in_days(&self, days: u32) -> CampaignDay {
        CampaignDay::new(self.day.units() + days)
    }
    fn has_asset(&self, kind: AssetKind, owner: &CountryId, target: &CountryId) -> bool {
        self.strategy.as_ref().is_some_and(|s| {
            s.statecraft
                .espionage
                .asset(kind, owner, target)
                .is_some_and(|a| a.until > self.day)
        })
    }
    fn add_asset(&mut self, kind: AssetKind, owner: &CountryId, target: &CountryId, days: u32) {
        let (since, until) = (self.day, self.in_days(days));
        let id = self.st_mut().allocate();
        let list = &mut self.esp_mut().assets;
        list.retain(|a| !(a.kind == kind && &a.owner == owner && &a.target == target));
        list.push(Asset {
            id,
            kind,
            owner: owner.clone(),
            target: target.clone(),
            since,
            until,
        });
    }
    fn drop_asset(&mut self, kind: AssetKind, owner: &CountryId, target: &CountryId) {
        self.esp_mut()
            .assets
            .retain(|a| !(a.kind == kind && &a.owner == owner && &a.target == target));
    }
    fn shift_network(&mut self, owner: &CountryId, target: &CountryId, by: i32) {
        if let Some(x) = self
            .sc_mut()
            .networks
            .iter_mut()
            .find(|x| &x.owner == owner && &x.target == target)
        {
            nudge(&mut x.strength, by, 1, 100);
        }
    }
    /// Lasting costs and side effects of the service itself.
    pub(super) fn espionage_effects(
        &self,
        id: &CountryId,
        wanted: &mut Vec<(&'static str, EffectKind, i32)>,
    ) {
        let Some(s) = self.service(id) else {
            return;
        };
        wanted.push((BUDGET_SOURCE, EffectKind::Income, s.budget_income()));
        let abroad = self
            .esp()
            .officers
            .iter()
            .filter(|o| &o.owner == id && o.posting.is_some())
            .count() as i32;
        let guard = if s.protected.is_some() { 4 } else { 0 };
        wanted.push((BUDGET_SOURCE, EffectKind::InfluenceGain, -abroad - guard));
        wanted.push((POWERS_SOURCE, EffectKind::PublicMood, s.powers.mood()));
    }
    pub(super) fn espionage_validate(&self) -> Result<(), String> {
        let state = self.st();
        let e = &state.statecraft.espionage;
        let fail = |what: &str| Err(format!("Invalid intelligence state: {what}"));
        let known = |c: &CountryId| state.nations.contains_key(c);
        let today = self.day;
        let percent = |v: &i32| (0..=100).contains(v);
        if e.services.iter().any(|(id, s)| {
            !known(id)
                || !s.levels.iter().all(percent)
                || !(0..=MAX_BUDGET).contains(&s.budget)
                || !percent(&s.abuse)
                || !percent(&s.chief.loyalty)
                || s.chief.name.is_empty()
                || s.chief.since > today
                || s.inquiry.is_some_and(|d| d <= today)
        }) {
            return fail("services");
        }
        let mut seen = std::collections::BTreeSet::new();
        if e.officers.iter().any(|o| {
            !seen.insert(o.id)
                || o.id >= state.next_id && o.id < OPENING_OFFICER_ID
                || !known(&o.owner)
                || !(1..=MAX_SKILL).contains(&o.skill)
                || o.name.is_empty()
                || o.posting.is_some() && o.held_by.is_some()
                || o.held_since.is_some() != o.held_by.is_some()
                || [&o.posting, &o.held_by, &o.turned_by]
                    .into_iter()
                    .flatten()
                    .any(|c| !known(c) || c == &o.owner)
        }) {
            return fail("officers");
        }
        if e.assets.iter().any(|a| {
            a.id >= state.next_id
                || !known(&a.owner)
                || !known(&a.target)
                || a.owner == a.target
                || a.until <= today
        }) || e.cases.len() > MAX_CASES
            || e.cases.iter().any(|c| {
                !known(&c.holder)
                    || !known(&c.against)
                    || c.holder == c.against
                    || !percent(&c.weight)
                    || c.until <= today
            })
        {
            return fail("assets and cases");
        }
        if e.dilemmas.len() > MAX_DILEMMAS
            || e.dilemmas
                .iter()
                .any(|d| d.id >= state.next_id || d.expires <= today || !d.known(known))
            || e.reports.len() > MAX_REPORTS
            || e.reports
                .iter()
                .any(|r| r.day > today || !known(&r.about) || !percent(&r.confidence))
            || e.dossiers
                .iter()
                .any(|(c, d)| !known(c) || d.day > today || !percent(&d.confidence))
        {
            return fail("reports");
        }
        Ok(())
    }
}
