//! Getting in and getting out.
use super::super::super::views::target_name;
use super::*;

impl World {
    /// Why this country cannot apply today, if anything stands in the way.
    pub(super) fn org_join_legal(
        &self,
        content: &Content,
        o: &Organisation,
        code: &str,
        invited: bool,
    ) -> Result<(), String> {
        let id = CountryId(code.into());
        let state = self.st();
        if o.has_member(code) {
            return Err(format!("Already a member of the {}.", o.short));
        }
        if o.candidate(code).is_some() {
            return Err("The application is already on the table.".into());
        }
        if o.scope == OrgScope::Invited && !invited {
            return Err("Members come in by invitation only.".into());
        }
        if !data::in_scope(content, o.scope, code) && !invited {
            return Err(format!("It takes in {} only.", o.scope.within()));
        }
        if let Some(d) = o.refused.get(code).filter(|d| **d > self.day) {
            return Err(format!(
                "Turned down before. Nobody will look at it again until {}.",
                spelled(*d)
            ));
        }
        if self.holder_of(code).is_some() {
            return Err("It is occupied and cannot speak for itself.".into());
        }
        if o.conditions.contains(&OrgCondition::OpenGovernment)
            && !self.org_open_government(content, code)
        {
            return Err("Its charter admits elected governments only.".into());
        }
        if state.nations.contains_key(&id) {
            if self.org_powers(o).iter().any(|m| state.at_war(&id, m)) {
                return Err("At war with one of its members.".into());
            }
            if let Some(patron) = &state.nations[&id].overlord
                && o.close()
                && !o.has_member(&patron.0)
            {
                return Err("A client joins only the organisations of its patron.".into());
            }
        }
        for (article, what) in [
            (OrgArticle::DefenceClause, "defence pact"),
            (OrgArticle::CustomsUnion, "customs union"),
        ] {
            if o.has(article)
                && let Some(x) = self.sc().orgs.of(code).find(|x| x.has(article))
            {
                return Err(format!(
                    "One {what} at a time: leave the {} first.",
                    x.short
                ));
            }
        }
        // Members of a customs union bargain about trade together.
        if o.has(OrgArticle::FreeTrade)
            && let Some(x) = self
                .sc()
                .orgs
                .of(code)
                .find(|x| x.binds(code, OrgArticle::CustomsUnion))
        {
            return Err(format!(
                "It is inside the customs union of the {}, which makes trade deals as one.",
                x.short
            ));
        }
        Ok(())
    }
    pub(in super::super) fn org_invitation_terms(
        &self,
        content: &Content,
        id: &CountryId,
        org: u64,
    ) -> Result<Vec<String>, String> {
        let o = self
            .sc()
            .orgs
            .get(org)
            .ok_or("That organisation no longer exists.")?;
        self.org_join_legal(content, o, &id.0, true)?;
        Ok(self.org_offer_lines(content, o, &id.0))
    }
    /// Reasons for a country to want in.
    pub fn org_appeal(&self, content: &Content, o: &Organisation, code: &str) -> Acceptance {
        let mut a = Acceptance::default();
        let id = CountryId(code.into());
        let state = self.st();
        a.add("What it stands for", data::pull(&o.key));
        let reluctant = data::reluctance(&o.key, code);
        a.add("Likes to keep its distance", -reluctant);
        // Judge the charter as if it were inside.
        let mut inside = o.clone();
        inside.members.push(OrgMember {
            code: code.into(),
            joined: None,
            standing: OrgStanding::Full,
            opt_outs: vec![],
        });
        let effects = self.org_member_effects(content, &inside, code);
        let sum = |k: EffectKind| {
            effects
                .iter()
                .filter(|e| e.1 == k)
                .map(|e| e.2)
                .sum::<i32>()
        };
        a.add(
            "Trade and money",
            (sum(EffectKind::Income) * 2).clamp(-16, 20),
        );
        let (mut regard, mut mass) = (0i64, 0i64);
        for m in o.members.iter().filter(|m| m.active()) {
            let w = self.org_mass(content, &m.code);
            regard += i64::from(self.org_regard(content, code, &m.code)) * w;
            mass += w;
        }
        a.add(
            "How it gets on with the members",
            (regard / mass.max(1)) as i32 / 2,
        );
        if o.has(OrgArticle::DefenceClause) {
            let threatened = state.minors.get(code).map_or_else(
                || {
                    let worst = state
                        .nations
                        .keys()
                        .filter(|x| **x != id)
                        .map(|x| self.alarm(&id, x))
                        .max();
                    worst.unwrap_or(0) / 4
                        - state
                            .nations
                            .get(&id)
                            .map_or(0, |n| n.total_force() / 40)
                            .min(20)
                },
                |_| 12,
            );
            a.add("Somebody to stand by it", threatened);
        }
        a.add("Freedom given up", -o.depth() / 4);
        let feared = o
            .members
            .iter()
            .map(|m| self.infamy(&CountryId(m.code.clone())))
            .max()
            .unwrap_or(0);
        a.add(
            "The reputation of its members",
            -((feared - 15).max(0) / 2).min(12),
        );
        if o.has(OrgArticle::DefenceClause)
            && let Some(m) = state.minors.get(code)
            && let Some((share, power)) = (m.influence.iter())
                .filter(|(p, _)| !o.has_member(&p.0))
                .map(|(p, v)| (*v, p))
                .max()
        {
            a.add(
                format!(
                    "Does not want to anger {}",
                    super::super::super::views::name(content, power)
                ),
                -(share / 3).min(20),
            );
        }
        if !data::in_scope(content, o.scope, code) && o.scope != OrgScope::Invited {
            a.add("Made for others", -40);
        }
        if o.key == "own" {
            a.add("Founded only recently", -8);
        }
        a
    }
    pub(in super::super) fn org_apply_for(
        &mut self,
        content: &Content,
        org: u64,
        code: &str,
        backer: Option<&CountryId>,
    ) {
        let day = self.day;
        let who = target_name(content, code);
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        o.candidates.push(OrgCandidate {
            code: code.into(),
            stage: OrgStage::Applied,
            since: day,
            progress: 0,
            backers: backer.cloned().into_iter().collect(),
            opponents: vec![],
        });
        o.candidates.sort_by(|a, b| a.code.cmp(&b.code));
        o.refused.remove(code);
        let (title, light, full) = (o.name.clone(), o.light(), o.motions.len() >= ORG_MOTIONS);
        self.org_tell(code, format!("{who} applies to join the {title}."));
        if !full {
            let kind = if light {
                OrgMotionKind::Admit { code: code.into() }
            } else {
                OrgMotionKind::OpenTalks { code: code.into() }
            };
            self.org_table(content, org, kind, backer.map(|b| b.0.clone()));
        }
    }
    /// The members have said yes; now the applicant decides at home.
    pub(super) fn org_accepted(&mut self, content: &Content, org: u64, code: &str) {
        let day = self.day;
        let id = CountryId(code.into());
        let major = self.countries.contains_key(&id);
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        let (title, light) = (o.name.clone(), o.light());
        if light {
            self.org_enter(content, org, code);
            return;
        }
        if let Some(c) = o.candidate_mut(code) {
            c.stage = OrgStage::Ratifying;
            c.since = day;
        }
        let who = target_name(content, code);
        self.org_tell(
            code,
            format!("The {title} agrees to admit {who}. The country decides at home."),
        );
        if major {
            self.org_ask_home(content, org, &id, OrgHomeMatter::Join, None);
        }
    }
    pub(super) fn org_enter(&mut self, content: &Content, org: u64, code: &str) {
        let day = self.day;
        let id = CountryId(code.into());
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        o.candidates.retain(|c| c.code != code);
        if o.has_member(code) {
            return;
        }
        // The common currency has conditions of its own and comes later.
        let opt_outs = if o.has(OrgArticle::CommonCurrency) {
            vec![OrgArticle::CommonCurrency]
        } else {
            vec![]
        };
        o.members.push(OrgMember {
            code: code.into(),
            joined: Some(day),
            standing: OrgStanding::Full,
            opt_outs,
        });
        o.members.sort_by(|a, b| a.code.cmp(&b.code));
        nudge(
            &mut o.cohesion,
            if o.members.len() > 60 { 0 } else { -1 },
            0,
            100,
        );
        let who = target_name(content, code);
        o.note(day, format!("{who} joins"));
        let (title, depth) = (o.name.clone(), o.depth());
        if self.countries.contains_key(&id) {
            for m in self
                .sc()
                .orgs
                .get(org)
                .map_or(vec![], |o| self.org_powers(o))
            {
                if m != id {
                    self.st_mut().shift_opinion(&id, &m, 4);
                }
            }
            // Old firms close before new ones open.
            if depth >= 12 {
                self.org_passing_cost(
                    content,
                    &id,
                    depth / 8,
                    720,
                    &format!("Joining the {title}"),
                );
            }
        }
        self.org_tell(code, format!("{who} joins the {title}."));
    }
    pub(super) fn org_passing_cost(
        &mut self,
        content: &Content,
        id: &CountryId,
        bps: i32,
        days: u32,
        why: &str,
    ) {
        if bps > 0 {
            let effect = Effect {
                kind: EffectKind::Income,
                amount: -bps,
                days: Some(days),
                target: None,
            };
            self.apply_effects(content, id, &[effect], why);
        }
    }
    /// Income lost after leaving, in basis points, for a number of exit-talk rounds.
    pub fn org_exit_cost(o: &Organisation, talks: i32) -> i32 {
        o.depth() / 4 * (100 - 25 * talks) / 100
    }
    pub(super) fn org_give_notice(&mut self, content: &Content, org: u64, code: &str) {
        let day = self.day;
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        let until = CampaignDay::new(day.units() + o.notice_days);
        let title = o.name.clone();
        if let Some(m) = o.member_mut(code) {
            m.standing = OrgStanding::Leaving { until, talks: 0 };
        }
        nudge(&mut o.cohesion, -4, 0, 100);
        let who = target_name(content, code);
        o.note(day, format!("{who} gives notice"));
        self.org_tell(
            code,
            format!("{who} will leave the {title} on {}.", spelled(until)),
        );
    }
    /// The seat is empty from today.
    pub(super) fn org_remove(&mut self, content: &Content, org: u64, code: &str) {
        let day = self.day;
        let id = CountryId(code.into());
        let who = target_name(content, code);
        let Some(o) = self.sc_mut().orgs.get_mut(org) else {
            return;
        };
        o.members.retain(|m| m.code != code);
        o.note(day, format!("{who} is out"));
        if o.chair.as_deref() == Some(code) {
            o.chair_until = Some(day);
        }
        o.motions.retain(|m| m.kind.subject() != Some(code));
        if let Some(t) = &mut o.treaty {
            t.ratified.retain(|c| c != code);
            t.refused.retain(|c| c != code);
        }
        let empty = o.members.len() < 2;
        let s = self.sc_mut();
        s.orgs.home.retain(|h| h.org != org || h.who != id);
        if empty {
            self.org_dissolve(org, "is dissolved");
        }
    }
    pub(super) fn org_walk_out(&mut self, content: &Content, org: u64, code: &str, talks: i32) {
        let Some(o) = self.sc().orgs.get(org).cloned() else {
            return;
        };
        let id = CountryId(code.into());
        let who = target_name(content, code);
        if self.countries.contains_key(&id) {
            for m in self.org_powers(&o) {
                if m != id && o.close() {
                    self.shift_trust(&m, &id, -8 + 2 * talks);
                    self.incident(&id, &m, "Left the organisation", -8 + 2 * talks);
                }
            }
            self.org_passing_cost(
                content,
                &id,
                Self::org_exit_cost(&o, talks),
                1080,
                &format!("Leaving the {}", o.short),
            );
        }
        self.org_tell(code, format!("{who} leaves the {}.", o.name));
        if let Some(x) = self.sc_mut().orgs.get_mut(org) {
            nudge(&mut x.cohesion, -4, 0, 100);
        }
        self.org_remove(content, org, code);
    }
}
