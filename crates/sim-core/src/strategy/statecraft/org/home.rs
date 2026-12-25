//! Decisions at home: joining, leaving and ratifying need the country's agreement.
use super::super::super::views::name;
use super::*;

simple_enum!(OrgRoute {
    Government => "The leadership decides",
    Parliament => "Parliament votes",
    Referendum => "The people vote",
});
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrgHomeMatter {
    Join,
    Leave,
    /// The treaty under ratification; empty article means the federation.
    Treaty {
        article: Option<OrgArticle>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgHomeVote {
    pub id: u64,
    pub org: u64,
    pub who: CountryId,
    pub matter: OrgHomeMatter,
    pub route: OrgRoute,
    pub on: CampaignDay,
    /// Rounds of campaigning, 0 through 3.
    pub campaigned: i32,
}
impl OrgHomeVote {
    pub fn title(&self, org: &str) -> String {
        match &self.matter {
            OrgHomeMatter::Join => format!("Joining the {org}"),
            OrgHomeMatter::Leave => format!("Leaving the {org}"),
            OrgHomeMatter::Treaty { article: Some(a) } => {
                format!("{org} treaty: {}", a.label().to_lowercase())
            }
            OrgHomeMatter::Treaty { article: None } => format!("The {org} becomes one federation"),
        }
    }
}
impl World {
    /// Routes this system of rule offers, the usual one first.
    pub fn org_routes(&self, content: &Content, id: &CountryId) -> Vec<OrgRoute> {
        if self.is_competitive(content, id) {
            vec![OrgRoute::Parliament, OrgRoute::Referendum]
        } else {
            vec![OrgRoute::Government]
        }
    }
    /// How a matter would go down at home, reason by reason.
    pub fn org_home_support(&self, content: &Content, vote: &OrgHomeVote) -> Acceptance {
        let mut a = Acceptance::default();
        let Some(o) = self.sc().orgs.get(vote.org) else {
            return a;
        };
        let id = &vote.who;
        let c = &self.countries[id];
        let eager = self.org_eagerness(o, &id.0);
        let leaving = vote.matter == OrgHomeMatter::Leave;
        let worth: i32 = self
            .org_member_effects(content, o, &id.0)
            .iter()
            .filter(|e| e.1 == EffectKind::Income)
            .map(|e| e.2)
            .sum();
        match &vote.matter {
            OrgHomeMatter::Join => {
                a.add("The talks went well", 18);
                a.add("Freedom given up", -o.depth() / 5);
            }
            OrgHomeMatter::Leave => {
                a.add("Jobs and habits tied to it", -10 - o.depth() / 5);
                a.add("What it brings in", -worth);
                a.add("Trouble inside the organisation", (50 - o.cohesion) / 3);
            }
            OrgHomeMatter::Treaty { article } => {
                a.add("The governments all agreed", 16);
                a.add("What it has brought so far", worth.clamp(-6, 12));
                match article {
                    Some(x) => a.add("Freedom given up", -x.weight()),
                    None => a.add("The end of the country as people know it", -38),
                }
                a.add("Confidence in the organisation", (o.cohesion - 60) / 3);
            }
        }
        let sign = if leaving { -1 } else { 1 };
        a.add(
            "How the country feels about sharing power",
            sign * eager
                * if vote.route == OrgRoute::Referendum {
                    3
                } else {
                    1
                }
                / 2,
        );
        match vote.route {
            OrgRoute::Parliament => a.add("Your majority", (c.legislative_support - 50) / 2),
            OrgRoute::Referendum => {
                a.add("Approval of the government", (c.approval - 50) / 2);
            }
            OrgRoute::Government => a.add(
                "Loyalty of the inner circle",
                12 + (c.elite_support - 50) / 2,
            ),
        }
        a.add("Your campaign", 8 * vote.campaigned);
        a
    }
    pub fn org_home_chance(support: &Acceptance) -> i32 {
        (50 + support.score()).clamp(5, 95)
    }
    pub(super) fn org_ask_home(
        &mut self,
        content: &Content,
        org: u64,
        who: &CountryId,
        matter: OrgHomeMatter,
        route: Option<OrgRoute>,
    ) {
        let route = route.unwrap_or_else(|| {
            let routes = self.org_routes(content, who);
            // Giving up the state itself is a question for the people.
            if matter == (OrgHomeMatter::Treaty { article: None }) {
                *routes.last().expect("a route")
            } else {
                routes[0]
            }
        });
        let on = CampaignDay::new(self.day.units() + ORG_HOME_DAYS);
        let id = self.st_mut().allocate();
        let title = self
            .sc()
            .orgs
            .get(org)
            .map_or(String::new(), |o| o.short.clone());
        let vote = OrgHomeVote {
            id,
            org,
            who: who.clone(),
            matter,
            route,
            on,
            campaigned: 0,
        };
        let text = format!(
            "{}: {} on {}.",
            vote.title(&title),
            route.label().to_lowercase(),
            spelled(on)
        );
        self.sc_mut().orgs.home.push(vote);
        self.event(who, who == &self.player.clone(), text);
    }
    pub(super) fn org_home_day(&mut self, content: &Content) {
        let due: Vec<OrgHomeVote> = self
            .sc()
            .orgs
            .home
            .iter()
            .filter(|h| h.on <= self.day)
            .cloned()
            .collect();
        for h in due {
            self.sc_mut().orgs.home.retain(|x| x.id != h.id);
            self.org_settle_home(content, &h);
        }
    }
    fn org_settle_home(&mut self, content: &Content, h: &OrgHomeVote) {
        let Some(o) = self.sc().orgs.get(h.org).cloned() else {
            return;
        };
        let chance = Self::org_home_chance(&self.org_home_support(content, h));
        let draw = self.roll(&format!("org-home:{}:{}", h.id, h.who.0), 100);
        let yes = draw < chance;
        let me = name(content, &h.who);
        let what = h.title(&o.short);
        let player = self.player.clone();
        let body = match h.route {
            OrgRoute::Government => "The leadership",
            OrgRoute::Parliament => "Parliament",
            OrgRoute::Referendum => "The people",
        };
        self.event(
            &h.who,
            h.who == player,
            format!(
                "{what}. {body} {}.",
                if yes { "said yes" } else { "said no" }
            ),
        );
        if yes {
            match &h.matter {
                OrgHomeMatter::Join => self.org_enter(content, h.org, &h.who.0),
                OrgHomeMatter::Leave => self.org_give_notice(content, h.org, &h.who.0),
                OrgHomeMatter::Treaty { .. } => {
                    if let Some(t) = self
                        .sc_mut()
                        .orgs
                        .get_mut(h.org)
                        .and_then(|o| o.treaty.as_mut())
                    {
                        t.ratified.push(h.who.0.clone());
                    }
                }
            }
            return;
        }
        if h.route != OrgRoute::Government {
            let c = &mut **self.countries.get_mut(&h.who).expect("country");
            let blow = if h.route == OrgRoute::Referendum {
                3
            } else {
                1
            };
            c.approval = (c.approval - blow).max(0);
            self.group_remember(
                &h.who,
                MemoryTopic::Legitimacy,
                -3 * blow,
                540,
                &format!("{what}: a no"),
            );
        }
        match &h.matter {
            OrgHomeMatter::Join => {
                let until = CampaignDay::new(self.day.units() + ORG_REFUSED_DAYS);
                if let Some(x) = self.sc_mut().orgs.get_mut(h.org) {
                    x.candidates.retain(|c| c.code != h.who.0);
                    x.refused.insert(h.who.0.clone(), until);
                }
                self.world_news(
                    &[&h.who],
                    &format!("{me} turns down membership of the {}.", o.name),
                );
            }
            OrgHomeMatter::Leave => {}
            OrgHomeMatter::Treaty { .. } => {
                if let Some(t) = self
                    .sc_mut()
                    .orgs
                    .get_mut(h.org)
                    .and_then(|o| o.treaty.as_mut())
                {
                    t.refused.push(h.who.0.clone());
                }
                self.org_whisper(h.org, &format!("{me} says no to the {} treaty.", o.short));
            }
        }
        // A leader who campaigned and lost the people rarely stays.
        let staked = h.route == OrgRoute::Referendum && h.matter != OrgHomeMatter::Join
            || h.matter == (OrgHomeMatter::Treaty { article: None });
        if staked
            && self.is_competitive(content, &h.who)
            && self.roll(&format!("org-fall:{}", h.id), 100) < 20 + 15 * h.campaigned
        {
            self.call_early_election(&h.who);
            self.event(
                &h.who,
                h.who == player,
                "The government staked its name on this vote and lost. New elections are called.",
            );
            self.world_news(
                &[&h.who],
                &format!("The government of {me} falls over the {} vote.", o.short),
            );
        }
    }
}
