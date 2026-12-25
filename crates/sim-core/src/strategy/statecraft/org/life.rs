//! Time passing: votes, talks, chairs, cohesion and slow tendencies.
use super::super::super::views::{name, target_name};
use super::*;

impl World {
    /// Older campaigns get the organisations of 2000 once.
    fn org_open(&mut self, content: &Content) {
        if !self.sc().orgs.opened {
            self.sc_mut().orgs = OrgState::opening(content);
        }
    }
    pub(in super::super) fn org_daily(&mut self, content: &Content) {
        self.org_open(content);
        let day = self.day;
        // Votes that are due.
        let due: Vec<(u64, OrgMotion)> = self
            .sc()
            .orgs
            .list
            .iter()
            .flat_map(|o| {
                o.motions
                    .iter()
                    .filter(|m| m.vote_on <= day)
                    .map(|m| (o.id, m.clone()))
            })
            .collect();
        for (org, m) in due {
            if let Some(o) = self.sc_mut().orgs.get_mut(org) {
                o.motions.retain(|x| x.id != m.id);
            }
            // Events may have settled the matter already.
            let still = self
                .sc()
                .orgs
                .get(org)
                .is_some_and(|o| self.org_motion_legal(content, o, &m.kind).is_ok());
            if still {
                self.org_decide(content, org, &m);
            }
        }
        self.org_home_day(content);
        self.org_treaty_day(content);
        // New charters, chairs and departures.
        for o in self.sc().orgs.list.clone() {
            if o.starts.is_some_and(|d| d <= day) {
                if let Some(x) = self.sc_mut().orgs.get_mut(o.id) {
                    x.starts = None;
                }
                self.org_members_news(
                    o.id,
                    &format!("The charter of the {} takes effect.", o.name),
                );
            }
            if o.chair_until.is_some_and(|d| d <= day) {
                self.org_next_chair(content, &o);
            }
            for m in &o.members {
                if let OrgStanding::Leaving { until, talks } = m.standing
                    && until <= day
                {
                    self.org_walk_out(content, o.id, &m.code, talks);
                }
            }
        }
        let shortfall = self.org_oil_shortfall(content);
        self.st_mut().industry.oil_cut = shortfall;
    }
    /// Rotating chairs pass on in alphabetical order, elected ones to the best placed.
    fn org_next_chair(&mut self, content: &Content, o: &Organisation) {
        let full: Vec<&OrgMember> = o.members.iter().filter(|m| m.full()).collect();
        if full.is_empty() {
            return;
        }
        let next = if o.key == "eu" && o.members.len() == 15 {
            // The order the fifteen had agreed on.
            const ORDER: [&str; 15] = [
                "PRT", "FRA", "SWE", "BEL", "ESP", "DNK", "GRC", "ITA", "IRL", "NLD", "LUX", "GBR",
                "AUT", "FIN", "DEU",
            ];
            let now = ORDER.iter().position(|c| Some(*c) == o.chair.as_deref());
            now.map(|i| ORDER[(i + 1) % 15].to_string())
                .filter(|c| full.iter().any(|m| &m.code == c))
        } else {
            None
        };
        let next = next.unwrap_or_else(|| {
            let after = |m: &&&OrgMember| o.chair.as_ref().is_none_or(|c| &m.code > c);
            full.iter().find(after).unwrap_or(&full[0]).code.clone()
        });
        self.org_seat_chair(content, o.id, next);
    }
    pub(super) fn org_seat_chair(&mut self, content: &Content, org: u64, code: String) {
        let day = self.day;
        let player = self.player.clone();
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        let term = if o.term == 0 { 36 } else { o.term };
        o.chair_until = Some(CampaignDay::new(day.units() + term * 61 / 2));
        o.chair = Some(code.clone());
        let (title, mine) = (o.name.clone(), o.has_member(&player.0));
        let who = target_name(content, &code);
        o.note(day, format!("{who} takes the chair"));
        if code == player.0 {
            self.event(&player, true, format!("You take the chair of the {title}."));
        } else if mine {
            self.event(
                &player,
                false,
                format!("{who} takes the chair of the {title}."),
            );
        }
    }
    /// Where cohesion is heading, with reasons.
    pub fn org_cohesion_parts(&self, content: &Content, o: &Organisation) -> Vec<(String, i32)> {
        let powers = self.org_powers(o);
        let mut pairs = vec![];
        for (i, x) in powers.iter().enumerate() {
            for y in &powers[i + 1..] {
                pairs.push(self.st().opinion(x, y));
            }
        }
        let small: Vec<i32> = o
            .members
            .iter()
            .filter(|m| m.active() && !self.countries.contains_key(&CountryId(m.code.clone())))
            .flat_map(|m| {
                powers
                    .iter()
                    .map(|p| self.org_regard(content, &m.code, &p.0))
            })
            .collect();
        let mean = |v: &[i32]| v.iter().sum::<i32>() / (v.len() as i32).max(1);
        let mood = match (pairs.is_empty(), small.is_empty()) {
            (false, false) => (mean(&pairs) * 2 + mean(&small)) / 3,
            (false, true) => mean(&pairs),
            _ => mean(&small),
        };
        let age = (theme_year(self.day) - o.year).max(0);
        let wars = o.members.iter().any(|x| {
            powers
                .iter()
                .any(|y| self.st().at_war(&CountryId(x.code.clone()), y))
        });
        let deep = [
            (OrgArticle::Court, 4),
            (OrgArticle::CommonParliament, 6),
            (OrgArticle::DefenceClause, 8),
            (OrgArticle::SingleMarket, 6),
            (OrgArticle::CommonBudget, 3),
            (OrgArticle::CommonForeignPolicy, 4),
        ];
        let mut parts = vec![
            ("Founding purpose".to_string(), 28),
            ("How members get along".into(), mood / 3),
            (
                "What the charter gives them".into(),
                deep.iter().filter(|(a, _)| o.has(*a)).map(|(_, v)| v).sum(),
            ),
            ("Habit of working together".into(), (age / 4).min(12)),
            ("Money spent together".into(), 2 * o.dues),
            (
                "Many voices at one table".into(),
                -((o.members.len() as i32 - 8).max(0) / 4).min(14),
            ),
            (
                "Members standing apart".into(),
                -(o.members
                    .iter()
                    .map(|m| m.opt_outs.len() as i32)
                    .sum::<i32>()
                    * 4
                    / o.members.len().max(1) as i32),
            ),
            (
                "Members on their way out".into(),
                -4 * o
                    .members
                    .iter()
                    .filter(|m| matches!(m.standing, OrgStanding::Leaving { .. }))
                    .count() as i32,
            ),
        ];
        let feared = powers.iter().map(|p| self.infamy(p)).max().unwrap_or(0);
        parts.push((
            "The worst reputation among them".into(),
            -(feared - 10).max(0) / 4,
        ));
        if wars {
            parts.push(("War between members".into(), -35));
        }
        parts.retain(|p| p.1 != 0);
        parts
    }
    pub(in super::super) fn org_monthly(&mut self, content: &Content) {
        self.org_follow_federations();
        let mut fallen = vec![];
        for o in self.sc().orgs.list.clone() {
            // States that no longer exist lose their seat.
            for m in &o.members {
                if self.holder_of(&m.code).is_some_and(|h| h.1) {
                    self.org_remove(content, o.id, &m.code);
                }
            }
            let gone: Vec<String> = o
                .candidates
                .iter()
                .filter(|c| self.holder_of(&c.code).is_some())
                .map(|c| c.code.clone())
                .collect();
            let goal = self
                .org_cohesion_parts(content, &o)
                .iter()
                .map(|p| p.1)
                .sum::<i32>()
                .clamp(5, 95);
            let Some(x) = self.sc_mut().orgs.get_mut(o.id) else {
                continue;
            };
            x.candidates.retain(|c| !gone.contains(&c.code));
            let step = (goal - x.cohesion).signum();
            nudge(&mut x.cohesion, step, 0, 100);
            if x.key == "own" && x.cohesion < 14 {
                fallen.push(x.id);
            }
            self.org_talks(content, o.id);
            self.org_clause_watch(content, o.id);
        }
        for id in fallen {
            self.org_dissolve(id, "falls apart");
        }
        self.org_tendencies(content);
        self.org_small_states(content);
    }
    /// How fast entry talks move, in percent of an ordinary pace, with reasons.
    pub fn org_talk_pace(
        &self,
        content: &Content,
        o: &Organisation,
        c: &OrgCandidate,
    ) -> Vec<(String, i32)> {
        let mut parts = vec![("Ordinary pace".to_string(), 100)];
        for (condition, met) in self.org_conditions(content, o, &c.code) {
            if !met {
                parts.push((
                    format!("Not met: {}", condition.label().to_lowercase()),
                    -45,
                ));
            }
        }
        parts.push(("Mood among the members".into(), (o.cohesion - 50) / 2));
        parts.push((
            "Members who push for it".into(),
            10 * c.backers.len().min(3) as i32,
        ));
        parts.push((
            "Governments who hinder it".into(),
            -10 * c.opponents.len().min(3) as i32,
        ));
        if let Some(m) = self.st().minors.get(&c.code) {
            parts.push(("Its own government".into(), (m.stability - 60) / 2));
        }
        parts.retain(|p| p.1 != 0);
        parts
    }
    fn org_talks(&mut self, content: &Content, org: u64) {
        let Some(o) = self.sc().orgs.get(org).cloned() else {
            return;
        };
        let today = self.day.units();
        for c in &o.candidates {
            match c.stage {
                OrgStage::Applied => {
                    // An application left lying comes up again now and then.
                    let resting = o.refused.get(&c.code).is_some_and(|d| *d > self.day);
                    if !resting && self.roll(&format!("org-open:{org}:{}", c.code), 100) < 8 {
                        let kind = if o.light() {
                            OrgMotionKind::Admit {
                                code: c.code.clone(),
                            }
                        } else {
                            OrgMotionKind::OpenTalks {
                                code: c.code.clone(),
                            }
                        };
                        self.org_office(content, org, kind);
                    }
                }
                OrgStage::Talks => {
                    let pace: i32 = self.org_talk_pace(content, &o, c).iter().map(|p| p.1).sum();
                    let luck = 70 + self.roll(&format!("org-talks:{org}:{}", c.code), 61);
                    let step = 1000 * pace.clamp(0, 160) * luck / 10_000 / o.talk_months();
                    let mut ready = false;
                    if let Some(x) = self
                        .sc_mut()
                        .orgs
                        .get_mut(org)
                        .and_then(|o| o.candidate_mut(&c.code))
                    {
                        x.progress = (x.progress + step).min(1000);
                        ready = x.progress >= 1000;
                    }
                    if ready {
                        self.org_office(
                            content,
                            org,
                            OrgMotionKind::Admit {
                                code: c.code.clone(),
                            },
                        );
                    }
                }
                OrgStage::Ratifying => {
                    let small = !self.countries.contains_key(&CountryId(c.code.clone()));
                    if small && today >= c.since.units() + 240 {
                        let keen = data::reluctance(&o.key, &c.code);
                        if self.roll(&format!("org-join:{org}:{}", c.code), 100) < 92 - 2 * keen {
                            self.org_enter(content, org, &c.code);
                        } else {
                            let until = CampaignDay::new(today + 2 * ORG_REFUSED_DAYS);
                            if let Some(x) = self.sc_mut().orgs.get_mut(org) {
                                x.candidates.retain(|y| y.code != c.code);
                                x.refused.insert(c.code.clone(), until);
                            }
                            let who = target_name(content, &c.code);
                            self.org_tell(
                                &c.code,
                                format!("Voters in {who} turn down membership of the {}.", o.name),
                            );
                        }
                    }
                }
            }
        }
    }
    /// A motion brought by the organisation's own office, when it is in order.
    fn org_office(&mut self, content: &Content, org: u64, kind: OrgMotionKind) {
        let legal = self
            .sc()
            .orgs
            .get(org)
            .is_some_and(|o| self.org_motion_legal(content, o, &kind).is_ok());
        if legal {
            self.org_table(content, org, kind, None);
        }
    }
    /// The office watches the clause on democracy and wars between members.
    fn org_clause_watch(&mut self, content: &Content, org: u64) {
        let Some(o) = self.sc().orgs.get(org).cloned() else {
            return;
        };
        if self.roll(&format!("org-watch:{org}"), 100) >= 20 {
            return;
        }
        for m in &o.members {
            let grounds: i32 = self
                .org_grounds(content, &o, &m.code)
                .iter()
                .map(|g| g.1)
                .sum();
            let small = !self.countries.contains_key(&CountryId(m.code.clone()));
            match m.standing {
                OrgStanding::Full if grounds >= 50 => {
                    self.org_office(
                        content,
                        org,
                        OrgMotionKind::Suspend {
                            code: m.code.clone(),
                        },
                    );
                    return;
                }
                OrgStanding::Suspended { since } if grounds == 0 => {
                    let long = self.day.units() >= since.units() + 720;
                    if long
                        && (!small || self.roll(&format!("org-back:{org}:{}", m.code), 100) < 12)
                    {
                        self.org_office(
                            content,
                            org,
                            OrgMotionKind::Restore {
                                code: m.code.clone(),
                            },
                        );
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    /// Things that tended to happen, as chances with conditions. Nothing is certain.
    fn org_tendencies(&mut self, content: &Content) {
        let year = theme_year(self.day);
        let union = self.finance_state().and_then(|f| f.currency_union.clone());
        // Who shares the currency follows the banks.
        let mut adopted = vec![];
        for o in self
            .sc()
            .orgs
            .list
            .clone()
            .iter()
            .filter(|o| o.has(OrgArticle::CommonCurrency))
        {
            for m in o.members.iter().filter(|m| m.active()) {
                let id = CountryId(m.code.clone());
                let out = m.opt_outs.contains(&OrgArticle::CommonCurrency);
                if self.countries.contains_key(&id) {
                    let inside = union.as_ref().is_some_and(|u| u.members.contains(&id));
                    if inside == out
                        && let Some(x) = self
                            .sc_mut()
                            .orgs
                            .get_mut(o.id)
                            .and_then(|o| o.member_mut(&m.code))
                    {
                        x.opt_outs.retain(|a| *a != OrgArticle::CommonCurrency);
                        if !inside {
                            x.opt_outs.push(OrgArticle::CommonCurrency);
                        }
                    }
                    continue;
                }
                let waited = m.joined.is_none_or(|d| self.day.units() >= d.units() + 800);
                let steady = self
                    .st()
                    .minors
                    .get(&m.code)
                    .is_some_and(|m| m.stability >= 60);
                if !out || !waited || !steady {
                    continue;
                }
                let eager = self.org_eagerness(o, &m.code);
                let chance = if m.code == "GRC" {
                    90
                } else if eager >= 0 {
                    14
                } else if eager >= -6 {
                    6
                } else {
                    1
                };
                if self.roll(&format!("org-coin:{}", m.code), 1000) < chance {
                    adopted.push((o.id, m.code.clone()));
                }
            }
        }
        for (org, code) in adopted {
            if let Some(m) = self
                .sc_mut()
                .orgs
                .get_mut(org)
                .and_then(|o| o.member_mut(&code))
            {
                m.opt_outs.retain(|a| *a != OrgArticle::CommonCurrency);
            }
            let who = target_name(content, &code);
            let coin = union
                .as_ref()
                .map_or("common currency".to_string(), |u| u.name.clone());
            self.org_tell(&code, format!("{who} adopts the {coin}."));
        }
        let find = |w: &Self, key: &str| w.sc().orgs.find(key).cloned();
        if let Some(o) = find(self, "oau")
            && o.name == "Organisation of African Unity"
            && year >= 2001
            && o.cohesion >= 36
            && self.roll("org-au", 100) < 6
        {
            self.org_rename(
                o.id,
                (
                    "African Union",
                    "AU",
                    "Africa's states, with a say in one another's crises.",
                ),
                &[OrgArticle::NonInterference],
                &[
                    OrgArticle::Court,
                    OrgArticle::CommonParliament,
                    OrgArticle::DevelopmentBank,
                ],
            );
        }
        if let Some(o) = find(self, "shanghai")
            && o.name == "Shanghai Five"
            && year >= 2001
            && self.org_regard(content, "CHN", "RUS") >= 15
            && self.roll("org-sco", 100) < 8
        {
            self.org_rename(
                o.id,
                (
                    "Shanghai Cooperation Organisation",
                    "SCO",
                    "China, Russia and Central Asia against rebels, separatists and foreign advice.",
                ),
                &[],
                &[OrgArticle::NonInterference, OrgArticle::SharedIntelligence],
            );
            let legal = self
                .sc()
                .orgs
                .get(o.id)
                .is_some_and(|x| self.org_join_legal(content, x, "UZB", true).is_ok());
            if legal {
                self.org_apply_for(content, o.id, "UZB", None);
            }
        }
        let four = ["BRA", "RUS", "IND", "CHN"];
        if year >= 2006
            && find(self, "bric").is_none()
            && self.roll("org-bric", 1000) < 20
            && four.iter().all(|a| {
                four.iter()
                    .all(|b| a == b || self.org_regard(content, a, b) >= -5)
                    && self.holder_of(a).is_none()
            })
        {
            let draft = OrgDraft {
                name: "BRIC Forum".into(),
                purpose: "Four big countries that want more say in how the world is run.".into(),
                field: OrgField::Political,
                emblem: OrgEmblem::Table,
                scope: OrgScope::Invited,
                charter: vec![OrgArticle::Consultation, OrgArticle::NonInterference],
                rule: OrgRule::Unanimity,
                dues: 0,
                founders: four.iter().map(|c| (*c).to_string()).collect(),
            };
            // The player is not signed up without being asked.
            if !four.contains(&self.player.0.as_str()) {
                let members = draft.founders.clone();
                self.org_create(&draft, members, "bric", None);
                self.world_news(&[], "Brazil, Russia, India and China found the BRIC Forum.");
            }
        }
        // Closed systems do not stay closed for ever.
        for m in content.strategy.as_ref().map_or(&[][..], |s| &s.minors) {
            if self.is_dual(&m.code) || self.org_open_government(content, &m.code) {
                continue;
            }
            let odds = match m.code.as_str() {
                "SRB" => 90,
                _ if m.region == "europe" => 8,
                _ => 3,
            };
            if self.roll(&format!("org-elections:{}", m.code), 1000) < odds {
                self.sc_mut().orgs.opened_up.push(m.code.clone());
                self.world_news(
                    &[],
                    &format!("{} holds its first contested elections in years.", m.name),
                );
            }
        }
    }
    fn org_rename(
        &mut self,
        org: u64,
        (title, short, purpose): (&str, &str, &str),
        drop: &[OrgArticle],
        add: &[OrgArticle],
    ) {
        let day = self.day;
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        let old = std::mem::replace(&mut o.name, title.into());
        o.short = short.into();
        o.purpose = purpose.into();
        o.charter.retain(|c| !drop.contains(&c.article));
        for a in add {
            if !o.has(*a) {
                o.charter.push(OrgClause {
                    article: *a,
                    since: Some(day),
                });
            }
        }
        nudge(&mut o.cohesion, 6, 0, 100);
        o.note(day, format!("The {old} becomes the {title}"));
        self.org_members_news(org, &format!("The {old} becomes the {title}."));
    }
    /// Every month a few smaller states look at their memberships.
    fn org_small_states(&mut self, content: &Content) {
        let turn = (self.day.units() / 30 % 12) as usize;
        let codes: Vec<String> = self
            .st()
            .minors
            .keys()
            .enumerate()
            .filter(|(i, _)| i % 12 == turn)
            .map(|(_, c)| c.clone())
            .collect();
        for code in codes {
            // A government of its own decides for itself.
            if self.is_dual(&code) || self.holder_of(&code).is_some() {
                continue;
            }
            let mut best: Option<(i32, u64)> = None;
            let mut worst: Option<(i32, u64)> = None;
            for o in self.sc().orgs.list.iter().filter(|o| o.in_force()) {
                if o.member(&code).is_some_and(OrgMember::full) {
                    let score = self.org_appeal(content, o, &code).score();
                    if score < -24 && !o.light() && worst.is_none_or(|w| score < w.0) {
                        worst = Some((score, o.id));
                    }
                } else if self.org_join_legal(content, o, &code, false).is_ok() {
                    let score = self.org_appeal(content, o, &code).score();
                    if score >= 16 && best.is_none_or(|b| score > b.0) {
                        best = Some((score, o.id));
                    }
                }
            }
            // A sure no is mostly not worth the asking.
            let best = best.filter(|(_, org)| {
                self.sc().orgs.get(*org).is_some_and(|o| {
                    let kind = if o.light() {
                        OrgMotionKind::Admit { code: code.clone() }
                    } else {
                        OrgMotionKind::OpenTalks { code: code.clone() }
                    };
                    self.org_trial_tally(content, o, kind, None).passes
                        || self.roll(&format!("org-hope:{code}"), 5) == 0
                })
            });
            if let Some((score, org)) = best
                && self.roll(&format!("org-apply:{code}"), 100) < score.min(45) / 2
            {
                self.org_apply_for(content, org, &code, None);
            } else if let Some((_, org)) = worst
                && self.roll(&format!("org-quit:{code}"), 100) < 6
            {
                self.org_give_notice(content, org, &code);
            }
        }
        // Membership steadies the small and the poor.
        let steady: Vec<String> = self
            .st()
            .minors
            .iter()
            .filter(|(c, m)| {
                m.stability < 80
                    && self.sc().orgs.of(c).any(|o| {
                        o.in_force()
                            && [OrgArticle::CommonBudget, OrgArticle::DevelopmentBank]
                                .iter()
                                .any(|a| o.binds(c, *a))
                    })
            })
            .map(|(c, _)| c.clone())
            .collect();
        for c in steady {
            if self.roll(&format!("org-steady:{c}"), 12) == 0
                && let Some(m) = self.st_mut().minors.get_mut(&c)
            {
                m.stability = (m.stability + 1).min(100);
            }
        }
    }
    /// A leader's name for the news.
    pub(super) fn org_name_list(&self, content: &Content, codes: &[String]) -> String {
        let names: Vec<String> = codes
            .iter()
            .map(|c| {
                let id = CountryId(c.clone());
                if self.countries.contains_key(&id) {
                    name(content, &id)
                } else {
                    target_name(content, c)
                }
            })
            .collect();
        and_list(&names)
    }
    pub(in super::super) fn org_valid(&self, content: &Content) -> bool {
        let state = self.st();
        let day = self.day;
        let known = |c: &str| {
            state.nations.contains_key(&CountryId(c.into()))
                || content
                    .strategy
                    .as_ref()
                    .is_some_and(|s| s.minor(c).is_some())
        };
        let s = &state.statecraft.orgs;
        let unique = |v: Vec<&str>| {
            let n = v.len();
            v.into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == n
        };
        s.list.iter().all(|o| {
            (o.id < state.next_id || o.id >= data::OPENING_ORG_ID)
                && !o.members.is_empty()
                && unique(o.members.iter().map(|m| m.code.as_str()).collect())
                && o.members.iter().all(|m| {
                    known(&m.code)
                        && !matches!(m.standing, OrgStanding::Leaving { until, talks } if until <= day || !(0..=3).contains(&talks))
                })
                && o.candidates.iter().all(|c| {
                    known(&c.code) && !o.has_member(&c.code) && (0..=1000).contains(&c.progress)
                })
                && (0..=100).contains(&o.cohesion)
                && (0..=3).contains(&o.dues)
                && (0..=3).contains(&o.quota)
                && !o.charter.is_empty()
                && o.motions.iter().all(|m| m.id < state.next_id && m.vote_on > day)
                && o.motions.len() <= ORG_MOTIONS
        }) && s.home.iter().all(|h| {
            h.on > day && s.get(h.org).is_some() && (0..=3).contains(&h.campaigned) && state.nations.contains_key(&h.who)
        })
    }
}
/// The calendar year of a campaign day.
pub(super) fn theme_year(day: CampaignDay) -> i32 {
    spelled(day)
        .rsplit(' ')
        .next()
        .and_then(|y| y.parse().ok())
        .unwrap_or(2000)
}
