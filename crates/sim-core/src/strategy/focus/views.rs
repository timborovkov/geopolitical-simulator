//! Where every focus stands, why, and the way there.
use super::*;

pub use super::rewards::focus_spirit_text;
pub use super::runtime::focus_title;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FocusStatus {
    /// Finished, with the day where it is known.
    Done(Option<CampaignDay>),
    /// Days worked and needed.
    Running(u32, u32),
    Paused(u32, u32),
    /// Can be started, or claimed when it is a mission.
    Open,
    /// Not yet; each reason stands on its own.
    Locked(Vec<String>),
    /// The path is shut under the present government or by an earlier choice.
    Closed(String),
}
impl FocusStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Done(_) => "Finished",
            Self::Running(..) => "Under way",
            Self::Paused(..) => "Laid aside",
            Self::Open => "Open",
            Self::Locked(_) => "Not yet",
            Self::Closed(_) => "Closed",
        }
    }
}
impl World {
    /// Why a path does not exist under the present rule, government or circumstances.
    pub(super) fn focus_open_reason(
        &self,
        content: &Content,
        id: &CountryId,
        f: &NationalFocus,
    ) -> Option<String> {
        f.open
            .iter()
            .map(|c| self.focus_check(content, id, c))
            .find(|c| !c.met)
            .map(|c| format!("This path is open only while this holds: {}", c.line()))
    }
    /// The finished or running choice that rules a focus out.
    pub fn focus_blocker(&self, id: &CountryId, focus: &str) -> Option<&'static NationalFocus> {
        let plan = focus_plan(id)?;
        let n = self.nation(id);
        let regime = &self.st().politics.countries[id].regime;
        plan.rivals(focus)
            .iter()
            .find(|r| {
                n.agenda.as_ref().is_some_and(|a| a.id == **r)
                    || n.completed.iter().any(|c| c == *r)
                        // Choices made under an earlier system of rule no longer bind.
                        && self
                            .focus_record(id)
                            .and_then(|x| x.finished.get(**r))
                            .is_none_or(|x| &x.regime == regime)
            })
            .and_then(|r| plan.focus(r))
    }
    pub fn focus_status(&self, content: &Content, id: &CountryId, focus: &str) -> FocusStatus {
        let Some(n) = self.strategy.as_ref().and_then(|s| s.nations.get(id)) else {
            return FocusStatus::Closed("Not available in this campaign.".into());
        };
        let record = self.focus_record(id);
        if n.completed.iter().any(|c| c == focus) {
            return FocusStatus::Done(self.focus_finished_on(id, focus));
        }
        if let Some(a) = n.agenda.as_ref().filter(|a| a.id == focus) {
            return FocusStatus::Running(
                self.day.units().saturating_sub(a.started.units()),
                a.ready.units() - a.started.units(),
            );
        }
        let Some(plan) = focus_plan(id) else {
            return FocusStatus::Closed("Not available in this campaign.".into());
        };
        let Some(f) = plan.focus(focus) else {
            let owner = focus_trees()
                .iter()
                .find(|t| t.national().any(|f| f.id == focus))
                .map(|t| CountryId(t.country.into()))
                .or_else(|| {
                    content
                        .strategy
                        .as_ref()?
                        .agenda(focus)?
                        .country
                        .clone()
                        .filter(|c| c != id)
                });
            return FocusStatus::Closed(match owner {
                Some(c) => format!("Only for {}.", name(content, &c)),
                None => "This is no longer part of the national plan.".into(),
            });
        };
        if let Some(why) = self.focus_open_reason(content, id, f) {
            return FocusStatus::Closed(why);
        }
        if let Some(rival) = self.focus_blocker(id, focus) {
            return FocusStatus::Closed(format!(
                "Ruled out by {}. Only a new system of rule would reopen the question.",
                rival.name
            ));
        }
        if let Some(p) = record.and_then(|r| r.paused.iter().find(|p| p.focus == focus)) {
            return FocusStatus::Paused(p.done, p.days);
        }
        let done = |k: &&&'static str| n.completed.iter().any(|c| c == **k);
        let title = |k: &&'static str| plan.focus(k).map_or(*k, |f| f.name);
        let mut reasons = vec![];
        let missing: Vec<_> = f.all.iter().filter(|k| !done(k)).map(title).collect();
        if !missing.is_empty() {
            reasons.push(format!("Complete {} first.", missing.join(" and ")));
        }
        if !f.any.is_empty() && !f.any.iter().any(|k| done(&k)) {
            let any: Vec<_> = f.any.iter().map(title).collect();
            reasons.push(format!("Complete {} first.", any.join(" or ")));
        }
        for c in f.needs {
            let c = self.focus_check(content, id, c);
            if !c.met {
                reasons.push(format!("Needs: {}.", c.line()));
            }
        }
        if reasons.is_empty() {
            FocusStatus::Open
        } else {
            FocusStatus::Locked(reasons)
        }
    }
    /// Every condition of a focus with its present state, for the side card.
    pub fn focus_checks(
        &self,
        content: &Content,
        id: &CountryId,
        f: &NationalFocus,
    ) -> Vec<FocusCheck> {
        f.open
            .iter()
            .chain(f.needs)
            .map(|c| self.focus_check(content, id, c))
            .collect()
    }
    /// The shortest set of unfinished focuses that leads to a goal, goal last. Empty when
    /// an earlier choice or the system of rule blocks every road.
    pub fn focus_path(&self, content: &Content, id: &CountryId, goal: &str) -> Vec<&'static str> {
        let Some(plan) = focus_plan(id) else {
            return vec![];
        };
        let mut memo = BTreeMap::new();
        let Some(path) = self.focus_way(content, id, plan, goal, &mut memo, 0) else {
            return vec![];
        };
        let mut path: Vec<&'static str> = path.into_iter().collect();
        path.sort_by_key(|k| (plan.depth(k), *k));
        path
    }
    fn focus_way(
        &self,
        content: &Content,
        id: &CountryId,
        plan: &'static FocusPlan,
        goal: &str,
        memo: &mut BTreeMap<&'static str, Option<BTreeSet<&'static str>>>,
        depth: usize,
    ) -> Option<BTreeSet<&'static str>> {
        let f = plan.focus(goal)?;
        if self.nation(id).completed.iter().any(|c| c == goal) {
            return Some(BTreeSet::new());
        }
        if let Some(known) = memo.get(f.id) {
            return known.clone();
        }
        if depth > plan.focuses.len()
            || matches!(self.focus_status(content, id, goal), FocusStatus::Closed(_))
        {
            memo.insert(f.id, None);
            return None;
        }
        let mut way = BTreeSet::from([f.id]);
        let mut blocked = false;
        for k in f.all {
            match self.focus_way(content, id, plan, k, memo, depth + 1) {
                Some(more) => way.extend(more),
                None => blocked = true,
            }
        }
        if !f.any.is_empty() {
            let best = f
                .any
                .iter()
                .filter_map(|k| self.focus_way(content, id, plan, k, memo, depth + 1))
                .min_by_key(|w| {
                    w.iter()
                        .filter(|k| !way.contains(*k))
                        .filter_map(|k| plan.focus(k))
                        .map(|f| f.days.max(1))
                        .sum::<u32>()
                });
            match best {
                Some(more) => way.extend(more),
                None => blocked = true,
            }
        }
        // A road that needs both sides of a choice leads nowhere.
        blocked |= way
            .iter()
            .any(|k| plan.rivals(k).iter().any(|r| way.contains(r)));
        let result = (!blocked).then_some(way);
        memo.insert(f.id, result.clone());
        result
    }
    /// National spirits in force, with the day each ends where that is fixed.
    pub fn focus_spirits(&self, id: &CountryId) -> Vec<(&'static FocusSpirit, &NationalSpirit)> {
        let plan = focus_plan(id);
        self.focus_record(id)
            .into_iter()
            .flat_map(|r| &r.spirits)
            .filter_map(|s| Some((plan?.spirit(&s.key)?, s)))
            .collect()
    }
    /// Letters on the desk today.
    pub fn focus_desk(&self, id: &CountryId) -> Vec<(&'static FocusLetter, &PendingLetter)> {
        let plan = focus_plan(id);
        self.focus_record(id)
            .into_iter()
            .flat_map(|r| &r.letters)
            .filter(|l| l.arrives <= self.day)
            .filter_map(|l| Some((plan?.letter(&l.key)?, l)))
            .collect()
    }
}
