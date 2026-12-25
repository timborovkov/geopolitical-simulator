//! New and wider organisations that the campaign may bring about.
//!
//! Causes, odds and names are authored. Nothing here follows a real date.
use super::*;

/// Names a forum of large states may take.
const FORUM_NAMES: [&str; 4] = [
    "Forum of Large States",
    "Multipolar Forum",
    "New Delhi Dialogue",
    "Emerging Powers Conference",
];
const SHANGHAI_NAMES: [(&str, &str); 3] = [
    ("Shanghai Council", "SC"),
    ("Shanghai Security Forum", "SSF"),
    ("Eurasian Cooperation Council", "ECC"),
];

impl World {
    /// The five states of the Shanghai agreements widen their work when China and Russia
    /// get on well enough.
    pub(super) fn org_shanghai_grows(&mut self, content: &Content) {
        let Some(o) = self.sc().orgs.find("shanghai").cloned() else {
            return;
        };
        if o.name != "Shanghai Five"
            || self.day.units() < 365
            || o.cohesion < 40
            || self.org_regard(content, "CHN", "RUS") < 15
            || self.roll("org-sco", 100) >= 6
        {
            return;
        }
        let pick = self.roll("org-shanghai-name", SHANGHAI_NAMES.len() as i32) as usize;
        let (name, short) = SHANGHAI_NAMES[pick];
        self.org_rename(
            o.id,
            (
                name,
                short,
                "China, Russia and Central Asian states coordinate border security and action against armed groups.",
            ),
            &[],
            &[OrgArticle::NonInterference, OrgArticle::SharedIntelligence],
        );
        // The neighbour that thinks best of the two large members asks to join.
        let Some(org) = self.sc().orgs.get(o.id).cloned() else {
            return;
        };
        let asks = ["KGZ", "MNG", "TJK", "TKM", "UZB"]
            .into_iter()
            .filter(|c| self.org_join_legal(content, &org, c, true).is_ok())
            .max_by_key(|c| {
                let regard = |p| self.org_regard(content, c, p);
                (regard("CHN") + regard("RUS"), *c)
            });
        if let Some(code) = asks {
            self.org_apply_for(content, o.id, code, None);
        }
    }
    /// Large states outside the military alliances, on good terms with one another, may
    /// found a forum. The player is never signed up; it can apply like anybody else.
    pub(super) fn org_large_states_forum(&mut self, content: &Content) {
        const KEY: &str = "large_states";
        if self.day.units() < 365 || self.sc().orgs.find(KEY).is_some() {
            return;
        }
        let mut large: Vec<(std::cmp::Reverse<u64>, String)> = (self.countries.iter())
            .filter(|(id, c)| c.population.0 >= 100_000_000 && *id != &self.player)
            .filter(|(id, _)| self.nation(id).overlord.is_none())
            .filter(|(id, _)| self.holder_of(&id.0).is_none())
            .filter(|(id, _)| {
                !(self.sc().orgs.of(&id.0)).any(|o| o.field == OrgField::Security && o.close())
            })
            .map(|(id, c)| (std::cmp::Reverse(c.population.0), id.0.clone()))
            .collect();
        large.sort();
        let mut founders: Vec<String> = vec![];
        for (_, code) in large {
            let friendly = |other: &String| self.org_regard(content, &code, other) >= 10;
            if founders.len() < 5 && founders.iter().all(friendly) {
                founders.push(code);
            }
        }
        if founders.len() < 3 || self.roll("org-forum", 1000) >= 15 {
            return;
        }
        let pick = self.roll("org-forum-name", FORUM_NAMES.len() as i32) as usize;
        let draft = OrgDraft {
            name: FORUM_NAMES[pick].into(),
            purpose: "Large states coordinate their positions on trade, lending and international institutions.".into(),
            field: OrgField::Political,
            emblem: OrgEmblem::Table,
            scope: OrgScope::Invited,
            charter: vec![OrgArticle::Consultation, OrgArticle::NonInterference],
            rule: OrgRule::Unanimity,
            dues: 0,
            founders: founders.clone(),
        };
        let names: Vec<_> = founders.iter().map(|c| target_name(content, c)).collect();
        self.org_create(&draft, founders, KEY, None);
        self.world_news(
            &[],
            &format!(
                "New organisation: {}. Members: {}.",
                draft.name,
                names.join(", ")
            ),
        );
    }
}
