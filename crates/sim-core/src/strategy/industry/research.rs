//! Research: points, projects, the spread of ideas and what a technology gives.
use super::*;

simple_enum!(
    /// What the state puts into science beyond the universities.
    ScienceBudget { Cut => "Cut back", Ordinary => "Ordinary", Raised => "Raised", High => "High", Moonshot => "All in" }
);
impl ScienceBudget {
    /// Basis points of GDP a year; negative saves money.
    pub fn cost(self) -> i32 {
        [-6, 0, 12, 28, 50][self as usize]
    }
    pub fn speed(self) -> i32 {
        [-20, 0, 18, 36, 55][self as usize]
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveResearch {
    pub tech: String,
    /// Hundredths of a point.
    pub done: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResearchState {
    pub known: std::collections::BTreeSet<String>,
    pub active: Vec<ActiveResearch>,
    /// Work set aside, kept for when the project resumes.
    pub shelved: BTreeMap<String, i64>,
    /// Hundredths of a point waiting for a project.
    pub banked: i64,
    pub budget: ScienceBudget,
    /// Teams, and so projects at once.
    pub teams: i32,
    /// Technologies to study next, in order, as teams become free.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub queue: Vec<String>,
    #[serde(default)]
    pub focus: ResearchFocus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_since: Option<CampaignDay>,
    /// Great projects this government leads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projects: Vec<ProjectRun>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub built: BTreeMap<String, CampaignDay>,
    /// A decision waiting in the laboratories.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moment: Option<LabMoment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_moment: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_licence: Option<CampaignDay>,
}
pub const MAX_TEAMS: i32 = 4;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TechStatus {
    Known,
    /// Hundredths of a point done and needed.
    Active(i64, i64),
    Available,
    Locked(String),
    /// The rival choice was made.
    Closed(String),
}
impl ResearchState {
    pub(super) fn opening(p: &IndustryProfile) -> Self {
        Self {
            known: p.techs.iter().map(|t| t.to_string()).collect(),
            active: vec![],
            shelved: BTreeMap::new(),
            banked: 0,
            budget: ScienceBudget::Ordinary,
            teams: match p.science {
                ..20 => 1,
                20..60 => 2,
                _ => 3,
            },
            queue: vec![],
            focus: ResearchFocus::Balanced,
            focus_since: None,
            projects: vec![],
            built: BTreeMap::new(),
            moment: None,
            last_moment: None,
            last_licence: None,
        }
    }
    pub fn known(&self) -> impl Iterator<Item = &'static Tech> {
        self.known.iter().filter_map(|k| tech(k))
    }
    /// Everything technologies and great projects give, one by one.
    pub fn effects(&self) -> impl Iterator<Item = &'static TechEffect> {
        self.known().flat_map(|t| t.effects).chain(
            self.built
                .keys()
                .filter_map(|k| project(k))
                .flat_map(|p| p.effects),
        )
    }
    /// Great projects one government can lead at once.
    pub fn project_limit(&self) -> usize {
        if self.focus == ResearchFocus::GrandProjects {
            2
        } else {
            1
        }
    }
    pub(super) fn valid(&self) -> bool {
        let fresh = |t: &String| tech(t).is_some() && !self.known.contains(t);
        self.known.iter().all(|t| tech(t).is_some())
            && self.active.iter().all(|a| fresh(&a.tech) && a.done >= 0)
            && self.shelved.iter().all(|(t, v)| fresh(t) && *v >= 0)
            && self.active.len() <= self.teams.max(0) as usize
            && (1..=MAX_TEAMS).contains(&self.teams)
            && self.queue.iter().enumerate().all(|(i, k)| {
                fresh(k)
                    && !self.queue[..i].contains(k)
                    && !self.active.iter().any(|a| &a.tech == k)
            })
            && self.banked >= 0
    }
}
/// Days of idle work a country can hold in reserve.
const BANK_DAYS: i64 = 90;

/// No help brings a technology below this percentage of its cost.
const LEAST_COST: i64 = 35;

impl World {
    /// True once a country has mastered a technology.
    pub fn has_tech(&self, id: &CountryId, key: &str) -> bool {
        self.national_industry(id)
            .is_some_and(|n| n.research.known.contains(key))
    }
    /// Research a day in hundredths of a point, with its causes.
    pub fn research_rate(&self, content: &Content, id: &CountryId) -> (i64, Vec<(String, i64)>) {
        let (Some(state), Some(n)) = (&self.strategy, self.national_industry(id)) else {
            return (0, vec![]);
        };
        let nation = &state.nations[id];
        let country = &self.countries[id];
        let profile = industry_profile(id);
        let base = i64::from(profile.science) * 10 + 60;
        let mut parts = vec![("Universities and laboratories".to_string(), base)];
        let mut percent = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.into(), base * i64::from(v) / 100));
            }
        };
        let services = content
            .country(id)
            .map_or(country.services, |c| c.services.units() as i32);
        percent(
            "Schools and services",
            ((self.felt_services(id) - services * 100) * 3 / 100).clamp(-25, 25),
        );
        let clever = [Good::Electronics, Good::Services, Good::Pharma];
        let grown: i32 = clever
            .iter()
            .map(|g| n.levels[g.index()] - profile.levels[g.index()])
            .sum();
        percent("Skilled industry", (grown * 2).clamp(-10, 30));
        percent("Research budget", n.research.budget.speed());
        for m in nation
            .modifiers
            .iter()
            .filter(|m| m.kind == EffectKind::Research)
        {
            percent(&m.source, m.amount);
        }
        if self.overrules_objections(content, id) {
            percent("Censors and official truths", -8);
        }
        percent("War weariness", -nation.exhaustion / 4);
        let total = parts.iter().map(|(_, v)| v).sum::<i64>().max(base / 4);
        (total, parts)
    }
    /// Points a technology needs here today, in hundredths, with signed percentages.
    pub fn research_cost(&self, id: &CountryId, t: &Tech) -> (i64, Vec<(String, i32)>) {
        let base = i64::from(t.cost()) * 100;
        let mut parts = vec![];
        let Some(state) = &self.strategy else {
            return (base, parts);
        };
        let year: u32 = date(self.day)[..4].parse().unwrap_or(2000);
        let early = t.year().saturating_sub(year) as i32;
        if early > 0 {
            parts.push((
                format!("Ahead of its time ({})", t.year()),
                (early * 14).min(250),
            ));
        }
        let (mut holders, mut friends) = (0, 0);
        for (other, n) in &state.industry.nations {
            if other != id
                && n.research.known.contains(t.key)
                && !(t.branch.guarded() && state.industry.labs.controls(other, id))
            {
                holders += 1;
                // Five partners already give the most.
                if friends < 5
                    && (state.has_pact(id, other, Pact::Trade)
                        || state.has_pact(id, other, Pact::Alliance))
                {
                    friends += 1;
                }
            }
        }
        if holders > 0 {
            parts.push((
                format!("Already known in {holders} other powers"),
                -(holders * 4).min(40),
            ));
        }
        if friends > 0 {
            parts.push((
                "Partners share what they know".into(),
                -(friends * 5).min(25),
            ));
        }
        if state.nations.contains_key(id) {
            self.lab_cost_parts(id, t, holders > 0, &mut parts);
        }
        let percent = 100 + parts.iter().map(|(_, v)| i64::from(*v)).sum::<i64>();
        (base * percent.max(LEAST_COST) / 100, parts)
    }
    pub fn tech_status(&self, id: &CountryId, t: &Tech) -> TechStatus {
        let Some(n) = self.national_industry(id) else {
            return TechStatus::Locked("Not available.".into());
        };
        let r = &n.research;
        if r.known.contains(t.key) {
            return TechStatus::Known;
        }
        if let Some(a) = r.active.iter().find(|a| a.tech == t.key) {
            return TechStatus::Active(a.done, self.research_cost(id, t).0);
        }
        if let Some(rival) = t.excludes.and_then(tech)
            && (r.known.contains(rival.key) || r.active.iter().any(|a| a.tech == rival.key))
        {
            return TechStatus::Closed(format!("You chose {} instead.", rival.name));
        }
        let missing: Vec<&str> = t
            .requires
            .iter()
            .filter(|k| !r.known.contains(**k))
            .filter_map(|k| tech(k))
            .map(|p| p.name)
            .collect();
        if missing.is_empty() {
            TechStatus::Available
        } else {
            TechStatus::Locked(format!("Needs {} first.", missing.join(" and ")))
        }
    }
    /// Research handed over from outside, for example by spies or partners.
    /// It goes to the project closest to completion, or waits for one.
    pub fn grant_research(&mut self, id: &CountryId, points: i32) {
        let amount = i64::from(points.max(0)) * 100;
        let Some(n) = self
            .strategy
            .as_mut()
            .and_then(|s| s.industry.nations.get_mut(id))
        else {
            return;
        };
        match n.research.active.iter_mut().max_by_key(|a| a.done) {
            Some(a) => a.done += amount,
            None => n.research.banked += amount,
        }
    }
    pub(super) fn step_research(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let rate = self.research_rate(content, id).0;
            let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
            let r = &mut n.research;
            if r.active.is_empty() {
                r.banked = r.banked.max((r.banked + rate).min(rate * BANK_DAYS));
                continue;
            }
            let bonus = r.banked.min(rate);
            r.banked -= bonus;
            let each = (rate + bonus) / r.active.len() as i64;
            for a in &mut r.active {
                a.done += each;
            }
            let active: Vec<ActiveResearch> = r.active.clone();
            for a in active {
                let t = tech(&a.tech).expect("technology");
                if a.done < i64::from(t.cost()) * 100 * LEAST_COST / 100 {
                    continue;
                }
                let need = self.research_cost(id, t).0;
                if a.done >= need {
                    self.learn(content, id, t, a.done - need);
                }
            }
        }
    }
    fn learn(&mut self, content: &Content, id: &CountryId, t: &'static Tech, spare: i64) {
        let first = !self.st().industry.discovered.contains_key(t.key);
        let who = self.industry_name(content, id);
        {
            let market = &mut self.st_mut().industry;
            if first {
                market.discovered.insert(t.key.into(), id.clone());
            }
            let n = market.nations.get_mut(id).expect("nation");
            n.research.active.retain(|a| a.tech != t.key);
            n.research.shelved.remove(t.key);
            n.research.known.insert(t.key.into());
            n.research.banked += spare;
        }
        self.grant_effects(id, t.name, t.effects);
        self.after_learning(content, id, t);
        let own = id == &self.player;
        if first {
            self.nation_mut(id).gain_prestige(1 + t.era as i32 / 3);
            self.world_news(
                &[id],
                &format!("{who} is first to master {}.", t.name.to_lowercase()),
            );
        } else if own {
            self.event(id, false, format!("Research complete: {}.", t.name));
        }
    }
}

impl World {
    /// A national focus hands over a finished technology.
    pub(in crate::strategy) fn focus_learn(
        &mut self,
        content: &Content,
        id: &CountryId,
        t: &'static Tech,
    ) {
        self.learn(content, id, t, 0);
    }
}
