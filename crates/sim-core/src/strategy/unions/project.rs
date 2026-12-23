//! From a proposal to a signed union: answers, treaty talks and ratification.
use super::*;
use crate::strategy::views::name;

/// Days between the end of the talks and the votes.
pub const RATIFICATION_DAYS: u32 = 180;
/// Most that campaigning can add to support in one country.
pub const CAMPAIGN_CAP: i32 = 15;
pub const CAMPAIGN_GAIN: i32 = 5;
/// Days between two campaigns in one country.
pub const UNION_CAMPAIGN_DAYS: u32 = 90;

simple_enum!(ProjectStage {
    Invited => "Waiting for answers",
    Talks => "Treaty talks",
    Ratifying => "Ratification",
});
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnionProject {
    pub id: u64,
    pub by: CountryId,
    pub members: BTreeMap<CountryId, ProjectMember>,
    pub terms: UnionTerms,
    pub stage: ProjectStage,
    pub started: CampaignDay,
    /// When the present stage ends.
    pub ends: CampaignDay,
    /// The union a new member would join.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joining: Option<u64>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectMember {
    /// Percent of the people in favour.
    pub support: i32,
    /// Part of the support won by campaigning.
    pub campaign: i32,
    pub route: VoteRoute,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_campaign: Option<CampaignDay>,
}
/// Votes in one chamber, or among all citizens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreatyCount {
    pub body: String,
    pub yes: i32,
    pub of: i32,
    pub need: i32,
}
impl TreatyCount {
    pub fn passes(&self) -> bool {
        self.yes >= self.need
    }
}
impl UnionProject {
    pub fn ids(&self) -> Vec<CountryId> {
        self.members.keys().cloned().collect()
    }
}

impl World {
    pub fn union_projects_of<'a>(
        &'a self,
        id: &'a CountryId,
    ) -> impl Iterator<Item = &'a UnionProject> {
        self.unions_state()
            .into_iter()
            .flat_map(|u| &u.projects)
            .filter(move |p| p.members.contains_key(id))
    }
    /// Ways a treaty can be ratified at home.
    pub fn treaty_routes(&self, content: &Content, id: &CountryId) -> Vec<VoteRoute> {
        if self
            .governing_regime(content, id)
            .is_ok_and(|r| r.competitive())
        {
            vec![VoteRoute::Parliament, VoteRoute::Referendum]
        } else {
            vec![VoteRoute::Decree, VoteRoute::Referendum]
        }
    }
    /// Every vote a treaty has to win in one country, counted as things stand; `luck`
    /// moves the result by that many percent.
    pub fn treaty_counts(
        &self,
        id: &CountryId,
        support: i32,
        route: VoteRoute,
        majority: i32,
        luck: i32,
    ) -> Vec<TreatyCount> {
        let c = &self.countries[id];
        let p = self.polity(id);
        match route {
            VoteRoute::Referendum => vec![TreatyCount {
                body: "Referendum".into(),
                yes: (support + (c.approval - 50) / 8 + luck).clamp(1, 99),
                of: 100,
                need: 50,
            }],
            // A ruler signs alone, if the inner circle lets it happen.
            VoteRoute::Decree => vec![TreatyCount {
                body: "Loyalty of the inner circle".into(),
                yes: (p.loyalty + luck).clamp(0, 100),
                of: 100,
                need: 40,
            }],
            VoteRoute::Parliament => p
                .chambers
                .iter()
                .filter(|h| {
                    h.kind != ChamberKind::Consultative
                        && (h.kind == ChamberKind::Lower || h.power == ChamberPower::Equal)
                })
                .map(|h| {
                    let mut yes = 0;
                    for b in &h.benches {
                        let governs = c.ruling_party == b.party || c.coalition.contains(&b.party);
                        let tradition = p.party(&b.party).map_or(0, |x| x.society);
                        let share = if governs {
                            68 + support / 2 - tradition.max(0) / 5
                        } else {
                            support - tradition / 3
                        };
                        yes += b.seats * (share + luck).clamp(0, 100) / 100;
                    }
                    TreatyCount {
                        body: h.name.clone(),
                        yes,
                        of: h.seats,
                        need: h.seats * majority / 100 + 1,
                    }
                })
                .collect(),
        }
    }
    /// Percent chance that one country ratifies as things stand.
    pub fn ratification_chance(&self, p: &UnionProject, id: &CountryId) -> i32 {
        let Some(m) = p.members.get(id) else {
            return 0;
        };
        let ways = (-VOTE_LUCK..=VOTE_LUCK)
            .filter(|luck| {
                self.treaty_counts(id, m.support, m.route, p.terms.form.majority(), *luck)
                    .iter()
                    .all(TreatyCount::passes)
            })
            .count() as i32;
        ways * 100 / (2 * VOTE_LUCK + 1)
    }
    pub(in crate::strategy) fn start_union_project(
        &mut self,
        content: &Content,
        by: &CountryId,
        partners: &[CountryId],
        terms: &UnionTerms,
        joining: Option<u64>,
    ) {
        let mut ids = vec![by.clone()];
        ids.extend(partners.iter().cloned());
        let members = ids
            .iter()
            .map(|m| {
                let member = ProjectMember {
                    support: self.union_support(content, m, &ids, terms).0,
                    campaign: 0,
                    route: self.treaty_routes(content, m)[0],
                    next_campaign: None,
                };
                (m.clone(), member)
            })
            .collect();
        let day = self.day;
        let asks = partners.contains(&self.player);
        let id = self.st_mut().allocate();
        let (stage, days) = if asks {
            (ProjectStage::Invited, 60)
        } else {
            (ProjectStage::Talks, terms.form.needs().talks)
        };
        self.un_mut().projects.push(UnionProject {
            id,
            by: by.clone(),
            members,
            terms: terms.clone(),
            stage,
            started: day,
            ends: CampaignDay::new(day.units() + days),
            joining,
        });
        if by != &self.player {
            self.un_mut().last_ai_project = Some(day);
        }
        let who: Vec<String> = ids.iter().map(|m| name(content, m)).collect();
        if asks {
            let text = format!(
                "{} proposes a {} with you: the {}.",
                name(content, by),
                terms.form.label().to_lowercase(),
                terms.title
            );
            self.union_matter(60, UnionMatterKind::Invitation { project: id }, &text);
        } else {
            self.announce_union_talks(&ids, &who, terms);
        }
    }
    fn announce_union_talks(&mut self, ids: &[CountryId], who: &[String], terms: &UnionTerms) {
        let involved: Vec<&CountryId> = ids.iter().collect();
        let text = format!(
            "{} open talks on a {}, the {}.",
            and_list(who),
            terms.form.label().to_lowercase(),
            terms.title
        );
        self.world_news(&involved, &text);
        let about: Vec<&str> = ids.iter().map(|i| i.0.as_str()).collect();
        self.record_statehood(&about, &text);
    }
    pub(in crate::strategy) fn answer_invitation(
        &mut self,
        content: &Content,
        project: u64,
        accept: bool,
    ) {
        let day = self.day;
        let Some(p) = self
            .un()
            .projects
            .iter()
            .find(|p| p.id == project && p.stage == ProjectStage::Invited)
            .cloned()
        else {
            return;
        };
        if !accept {
            self.un_mut().projects.retain(|x| x.id != project);
            let me = self.player.clone();
            self.rest_union_question(&p.ids());
            self.incident(&me, &p.by, "Turned down a union", -4);
            return;
        }
        let ends = CampaignDay::new(day.units() + p.terms.form.needs().talks);
        if let Some(x) = self.un_mut().projects.iter_mut().find(|x| x.id == project) {
            x.stage = ProjectStage::Talks;
            x.ends = ends;
        }
        let ids = p.ids();
        let who: Vec<String> = ids.iter().map(|m| name(content, m)).collect();
        self.announce_union_talks(&ids, &who, &p.terms);
    }
    /// Nobody reopens the question between these countries for five years.
    fn rest_union_question(&mut self, ids: &[CountryId]) {
        let until = CampaignDay::new(self.day.units() + RETRY_DAYS);
        for id in ids {
            self.un_mut().rest.insert(id.clone(), until);
        }
    }
    pub(in crate::strategy) fn drop_union_project(
        &mut self,
        project: u64,
        by: Option<&CountryId>,
        why: &str,
    ) {
        let Some(p) = self.un().projects.iter().find(|p| p.id == project).cloned() else {
            return;
        };
        self.un_mut().projects.retain(|x| x.id != project);
        let ids = p.ids();
        self.rest_union_question(&ids);
        if let Some(by) = by {
            for other in ids.iter().filter(|x| *x != by) {
                self.incident(by, other, "Walked away from a union", -8);
            }
            self.nation_mut(by).gain_prestige(-4);
        }
        let involved: Vec<&CountryId> = ids.iter().collect();
        let text = format!("The plan for the {} is dead. {why}", p.terms.title);
        self.world_news(&involved, &text);
        let about: Vec<&str> = ids.iter().map(|i| i.0.as_str()).collect();
        self.record_statehood(&about, &text);
    }
    pub(in crate::strategy) fn step_union_projects(&mut self, content: &Content) {
        let day = self.day;
        let list = self.un().projects.clone();
        for p in list {
            let ids = p.ids();
            // War between or around the partners ends every plan.
            let broken = ids.iter().enumerate().any(|(i, a)| {
                self.nation(a).overlord.is_some()
                    || ids[i + 1..].iter().any(|b| self.st().opinion(a, b) < 20)
            }) || ids
                .iter()
                .any(|a| self.federation_of(a).map(|f| f.id) != p.joining.filter(|_| a == &p.by));
            if broken {
                self.drop_union_project(p.id, None, "The partners have grown apart.");
                continue;
            }
            if day.units().is_multiple_of(30) {
                self.move_union_support(content, &p);
            }
            if p.ends > day {
                continue;
            }
            match p.stage {
                // The invitation itself lapses with the open matter.
                ProjectStage::Invited => {}
                ProjectStage::Talks => {
                    if let Some(x) = self.un_mut().projects.iter_mut().find(|x| x.id == p.id) {
                        x.stage = ProjectStage::Ratifying;
                        x.ends = CampaignDay::new(day.units() + RATIFICATION_DAYS);
                    }
                    let involved: Vec<&CountryId> = ids.iter().collect();
                    let text = format!(
                        "The treaty on the {} is signed. Ratification follows within {RATIFICATION_DAYS} days.",
                        p.terms.title
                    );
                    self.world_news(&involved, &text);
                }
                ProjectStage::Ratifying => self.count_ratification(content, &p),
            }
        }
    }
    fn move_union_support(&mut self, content: &Content, p: &UnionProject) {
        let ids = p.ids();
        for id in &ids {
            let target = self.union_support(content, id, &ids, &p.terms).0;
            // Other cabinets campaign for their own treaty.
            let tries = id != &self.player && self.roll(&format!("sell:{}", id.0), 100) < 25;
            if let Some(m) = self
                .un_mut()
                .projects
                .iter_mut()
                .find(|x| x.id == p.id)
                .and_then(|x| x.members.get_mut(id))
            {
                if tries {
                    m.campaign = (m.campaign + 2).min(CAMPAIGN_CAP);
                }
                let goal = (target + m.campaign).clamp(0, 100);
                approach(&mut m.support, goal, 2);
            }
        }
    }
    fn count_ratification(&mut self, content: &Content, p: &UnionProject) {
        let ids = p.ids();
        let mut refused = vec![];
        for (id, m) in &p.members {
            let luck =
                self.roll(&format!("ratify:{}:{}", p.id, id.0), 2 * VOTE_LUCK + 1) - VOTE_LUCK;
            let counts = self.treaty_counts(id, m.support, m.route, p.terms.form.majority(), luck);
            let passed = counts.iter().all(TreatyCount::passes);
            let said: Vec<String> = counts
                .iter()
                .map(|c| {
                    if m.route == VoteRoute::Decree {
                        if c.passes() {
                            "signed by decree".into()
                        } else {
                            "the inner circle refuses".into()
                        }
                    } else {
                        format!("{} {} of {}, {} needed", c.body, c.yes, c.of, c.need)
                    }
                })
                .collect();
            let text = format!(
                "{} {} the {}: {}.",
                name(content, id),
                if passed { "ratifies" } else { "rejects" },
                p.terms.title,
                said.join("; ")
            );
            self.world_news(&[id], &text);
            if m.route == VoteRoute::Decree {
                let title = format!("Union by decree: {}", p.terms.title);
                self.group_remember(id, MemoryTopic::Loyalty, -8, 1825, &title);
                self.group_remember(id, MemoryTopic::Unrest, 6, 1095, &title);
            }
            if !passed {
                refused.push(name(content, id));
            }
        }
        if !refused.is_empty() {
            for id in &ids {
                self.nation_mut(id).gain_prestige(-5);
            }
            let why = format!("It failed in {}.", and_list(&refused));
            self.drop_union_project(p.id, None, &why);
            return;
        }
        self.un_mut().projects.retain(|x| x.id != p.id);
        match p.joining {
            Some(f) => {
                for (id, m) in p.members.iter().filter(|(id, _)| **id != p.by) {
                    self.admit_power(content, f, id, m.support, m.route == VoteRoute::Decree);
                }
            }
            None => self.found_union(content, p),
        }
    }
}
