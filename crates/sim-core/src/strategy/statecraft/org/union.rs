//! How a group of states grows together: one treaty at a time, over decades.
use super::super::super::views::target_name;
use super::*;

/// Treaties on the way from a free trade area to a federation, in order.
pub const ORG_LADDER: [OrgArticle; 7] = [
    OrgArticle::FreeTrade,
    OrgArticle::CustomsUnion,
    OrgArticle::SingleMarket,
    OrgArticle::CommonCurrency,
    OrgArticle::FiscalUnion,
    OrgArticle::CommonForeignPolicy,
    OrgArticle::CommonDefence,
];
pub const ORG_FEDERATION_COHESION: i32 = 80;
/// Common armed forces have to exist this long before a federation is talked about.
pub const ORG_FEDERATION_WAIT: u32 = 3600;
/// Largest share of weight, in percent, that may stay outside a treaty.
const OUTSIDE: i32 = 35;

impl Organisation {
    /// Steps taken from a loose club towards one state, 0 through 8.
    pub fn integration(&self) -> i32 {
        ORG_LADDER.iter().filter(|a| self.has(**a)).count() as i32
            + i32::from(self.federal.is_some())
    }
}
impl World {
    fn org_treaty_pause(&self, o: &Organisation) -> Result<(), String> {
        if o.treaty.is_some() {
            return Err("The last treaty is still being ratified.".into());
        }
        if o.federal.is_some() {
            return Err("It is one federation already.".into());
        }
        if let Some(d) = o.last_treaty {
            let next = CampaignDay::new(d.units() + ORG_TREATY_GAP);
            if next > self.day {
                return Err(format!(
                    "Members want to digest the last treaty until {}.",
                    spelled(next)
                ));
            }
        }
        Ok(())
    }
    pub(super) fn org_article_legal(
        &self,
        content: &Content,
        o: &Organisation,
        article: OrgArticle,
    ) -> Result<(), String> {
        if o.has(article) {
            return Err("It is in the charter already.".into());
        }
        if let Some(a) = article.needs().iter().find(|a| !o.has(**a)) {
            return Err(format!(
                "It needs this first: {}.",
                a.label().to_lowercase()
            ));
        }
        if o.cohesion < article.cohesion() {
            return Err(format!(
                "Needs {} cohesion; there is {}.",
                article.cohesion(),
                o.cohesion
            ));
        }
        if article.deep() {
            self.org_treaty_pause(o)?;
            // Clubs of half the world stay clubs.
            if o.members.len() > 40 {
                return Err("Too many members to go this deep. At most 40.".into());
            }
        }
        if article == OrgArticle::HumanRights
            && self
                .org_powers(o)
                .iter()
                .any(|m| !self.is_competitive(content, m))
        {
            return Err("Not every member holds contested elections.".into());
        }
        if article == OrgArticle::ProductionQuotas && o.scope != OrgScope::Oil {
            return Err("Its members do not live from oil.".into());
        }
        if article == OrgArticle::CommonCurrency
            && let Some(x) = self.sc().orgs.list.iter().find(|x| x.has(article))
        {
            return Err(format!(
                "The {} has the only shared currency the banks can handle.",
                x.short
            ));
        }
        Ok(())
    }
    pub(super) fn org_federation_legal(&self, o: &Organisation) -> Result<(), String> {
        if let Some(a) = ORG_LADDER.iter().find(|a| !o.has(**a)) {
            return Err(format!(
                "It needs this first: {}.",
                a.label().to_lowercase()
            ));
        }
        self.org_treaty_pause(o)?;
        if let Some(since) = o
            .charter
            .iter()
            .find(|c| c.article == OrgArticle::CommonDefence)
            .and_then(|c| c.since)
        {
            let ready = CampaignDay::new(since.units() + ORG_FEDERATION_WAIT);
            if ready > self.day {
                return Err(format!(
                    "The common forces are too young. Not before {}.",
                    spelled(ready)
                ));
            }
        }
        if o.cohesion < ORG_FEDERATION_COHESION {
            return Err(format!(
                "Needs {ORG_FEDERATION_COHESION} cohesion; there is {}.",
                o.cohesion
            ));
        }
        Ok(())
    }
    /// The next step towards one state; empty article means the federation itself.
    pub fn org_next_step(
        &self,
        content: &Content,
        o: &Organisation,
    ) -> (Option<OrgArticle>, Result<(), String>) {
        // The first gap in the ladder whose groundwork is laid, or its groundwork.
        let mut step = ORG_LADDER.iter().copied().find(|a| !o.has(*a));
        while let Some(a) = step {
            match a.needs().iter().copied().find(|n| !o.has(*n)) {
                Some(n) => step = Some(n),
                None => break,
            }
        }
        let bar = match step {
            Some(a) => self.org_article_legal(content, o, a),
            None => self.org_federation_legal(o),
        };
        (step, bar)
    }
    pub(super) fn org_open_treaty(
        &mut self,
        content: &Content,
        org: u64,
        article: Option<OrgArticle>,
    ) {
        let until = CampaignDay::new(self.day.units() + ORG_RATIFY_DAYS);
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        o.treaty = Some(OrgTreaty {
            article,
            until,
            ratified: vec![],
            refused: vec![],
        });
        let title = o.name.clone();
        let what = article.map_or("one federation".into(), |a| a.label().to_lowercase());
        let powers = self
            .sc()
            .orgs
            .get(org)
            .map_or(vec![], |o| self.org_powers(o));
        self.org_members_news(
            org,
            &format!("The members of the {title} sign a treaty: {what}. Every member has to ratify it by {}.", spelled(until)),
        );
        for p in powers {
            self.org_ask_home(content, org, &p, OrgHomeMatter::Treaty { article }, None);
        }
    }
    /// Smaller members ratify one after another; at the deadline the treaty stands or falls.
    pub(super) fn org_treaty_day(&mut self, content: &Content) {
        let open: Vec<(u64, OrgTreaty)> = self
            .sc()
            .orgs
            .list
            .iter()
            .filter_map(|o| Some((o.id, o.treaty.clone()?)))
            .collect();
        for (org, t) in open {
            let Some(o) = self.sc().orgs.get(org).cloned() else {
                continue;
            };
            let left = t.until.units().saturating_sub(self.day.units()).max(1) as i32;
            for m in o.members.iter().filter(|m| m.active()) {
                let c = &m.code;
                if self.countries.contains_key(&CountryId(c.clone()))
                    || t.ratified.contains(c)
                    || t.refused.contains(c)
                    || self.roll(&format!("ratify:{org}:{c}"), left) != 0
                {
                    continue;
                }
                let eager = self.org_eagerness(&o, c);
                let burden = t.article.map_or(38, OrgArticle::weight);
                let chance = (88 + 2 * eager + (o.cohesion - 60) / 2 - burden / 2).clamp(5, 98);
                let yes = self.roll(&format!("ratify-vote:{org}:{c}"), 100) < chance;
                if let Some(t) = self
                    .sc_mut()
                    .orgs
                    .get_mut(org)
                    .and_then(|o| o.treaty.as_mut())
                {
                    if yes {
                        t.ratified.push(c.clone())
                    } else {
                        t.refused.push(c.clone())
                    }
                }
                if !yes {
                    let who = target_name(content, c);
                    self.org_whisper(org, &format!("{who} votes against the {} treaty.", o.short));
                }
            }
            if t.until <= self.day {
                self.org_close_treaty(content, org);
            }
        }
    }
    fn org_close_treaty(&mut self, content: &Content, org: u64) {
        let day = self.day;
        let Some(o) = self.sc().orgs.get(org).cloned() else {
            return;
        };
        let Some(t) = o.treaty.clone() else {
            return;
        };
        // Whoever has not answered by now has not ratified.
        let outside: Vec<String> = o
            .members
            .iter()
            .filter(|m| m.active() && !t.ratified.contains(&m.code))
            .map(|m| m.code.clone())
            .collect();
        let weigh = |list: &[String]| {
            list.iter()
                .map(|c| self.org_weight(content, c))
                .sum::<i32>()
        };
        let share = weigh(&outside) * 100 / (weigh(&outside) + weigh(&t.ratified)).max(1);
        let may = t.article.is_none_or(OrgArticle::may_opt_out);
        let stands = outside.is_empty() || may && share <= OUTSIDE && t.ratified.len() >= 2;
        let short = o.short.clone();
        let Some(x) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        x.treaty = None;
        x.last_treaty = Some(day);
        if !stands {
            nudge(&mut x.cohesion, -10, 0, 100);
            let names: Vec<String> = outside
                .iter()
                .take(3)
                .map(|c| target_name(content, c))
                .collect();
            x.note(day, "The treaty fails".to_string());
            self.org_members_news(
                org,
                &format!("The {short} treaty fails. No from {}.", and_list(&names)),
            );
            return;
        }
        match t.article {
            Some(a) => {
                x.charter.push(OrgClause {
                    article: a,
                    since: Some(day),
                });
                for m in x.members.iter_mut().filter(|m| outside.contains(&m.code)) {
                    m.opt_outs.push(a);
                }
                nudge(&mut x.cohesion, -6, 0, 100);
                x.note(
                    day,
                    format!("Treaty in force: {}", a.label().to_lowercase()),
                );
                self.org_members_news(
                    org,
                    &format!(
                        "The {short} treaty is in force: {}.",
                        a.label().to_lowercase()
                    ),
                );
                for p in self.org_powers(&o) {
                    if !outside.contains(&p.0) {
                        self.org_passing_cost(
                            content,
                            &p,
                            a.weight() / 3,
                            720,
                            &format!("New rules in the {short}"),
                        );
                    }
                }
            }
            None => self.org_federate(content, org, &o, &t.ratified, &outside),
        }
    }
    fn org_federate(
        &mut self,
        content: &Content,
        org: u64,
        o: &Organisation,
        inside: &[String],
        outside: &[String],
    ) {
        let day = self.day;
        let mut powers: Vec<CountryId> = vec![];
        let mut small: Vec<String> = vec![];
        for c in inside {
            let id = CountryId(c.clone());
            if self.countries.contains_key(&id) {
                powers.push(id);
            } else {
                small.push(c.clone());
            }
        }
        powers.sort();
        small.sort();
        // The seat of government goes to the largest power inside.
        let Some(seat) = powers
            .iter()
            .max_by_key(|p| (self.org_mass(content, &p.0), (*p).clone()))
            .cloned()
        else {
            return;
        };
        let title = o.name.clone();
        // States that are not free to decide stay outside for now.
        small.retain(|c| self.may_join_as_state(content, c, &powers).is_ok());
        let before = self.clone();
        self.end_smaller_unions(content, &powers, &title);
        if let Err(why) = self.begin_federation(content, &powers, &small, &title, &seat) {
            *self = before;
            self.org_members_news(
                org,
                &format!("The federation of the {title} is put off. {why}"),
            );
            return;
        }
        if let Some(x) = self.sc_mut().orgs.get_mut(org) {
            x.federal = Some(day);
            x.note(day, "The members become one federation");
            let shared = [
                OrgArticle::FiscalUnion,
                OrgArticle::CommonForeignPolicy,
                OrgArticle::CommonDefence,
            ];
            for m in x.members.iter_mut() {
                if outside.contains(&m.code) {
                    // Outside the state, but still in what it joined before.
                    for a in shared {
                        if !m.opt_outs.contains(&a) {
                            m.opt_outs.push(a);
                        }
                    }
                } else {
                    // One state has one government: old exceptions end.
                    m.opt_outs.retain(|a| !shared.contains(a));
                }
            }
        }
        self.org_members_news(
            org,
            &format!("The members of the {title} become one federation."),
        );
    }
    /// The organisation follows the state it became: whoever is not in that state is
    /// only a partner, and if the state falls apart the treaties below it remain.
    pub(super) fn org_follow_federations(&mut self) {
        for o in self.sc().orgs.list.clone() {
            if o.federal.is_none() {
                continue;
            }
            let day = self.day;
            let state = self.federations().iter().find(|f| f.title == o.name);
            let outside: Option<Vec<String>> = state.map(|f| {
                o.members
                    .iter()
                    .map(|m| m.code.clone())
                    .filter(|c| !f.small.contains_key(c) && !f.members.keys().any(|id| &id.0 == c))
                    .collect()
            });
            let Some(x) = self.sc_mut().orgs.get_mut(o.id) else {
                continue;
            };
            let Some(outside) = outside else {
                x.federal = None;
                x.last_treaty = Some(day);
                x.note(
                    day,
                    "The federation ends; the treaties between members remain",
                );
                continue;
            };
            for m in x.members.iter_mut().filter(|m| outside.contains(&m.code)) {
                for a in [
                    OrgArticle::FiscalUnion,
                    OrgArticle::CommonForeignPolicy,
                    OrgArticle::CommonDefence,
                ] {
                    if !m.opt_outs.contains(&a) {
                        m.opt_outs.push(a);
                    }
                }
            }
        }
    }
}
