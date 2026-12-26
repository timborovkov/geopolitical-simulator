//! What charters do to the rest of the world: income, war, pressure, prices.
use super::super::super::views::{name, target_name};
use super::*;

const SOURCES: [&str; 3] = [
    "Security organisations",
    "Economic organisations",
    "Political organisations",
];
/// Sizes of the members of one organisation, weighed once for a whole round of effects.
pub(in crate::strategy) struct OrgBooks {
    masses: Vec<i64>,
    /// Members under each article of the charter, taken together.
    bound: Vec<i64>,
    payer_line: i64,
}
/// Which organisations in force each country belongs to, with their books.
pub(in super::super) type OrgRounds = BTreeMap<String, Vec<(usize, std::rc::Rc<OrgBooks>)>>;
/// As `binds`, for a member already at hand of a charter known to hold the article.
fn takes_part(m: &OrgMember, article: OrgArticle) -> bool {
    m.active() && !m.opt_outs.contains(&article)
}
impl World {
    fn org_books(&self, content: &Content, org: &Organisation) -> OrgBooks {
        let masses: Vec<i64> = (org.members.iter())
            .map(|m| self.org_mass(content, &m.code))
            .collect();
        let bound = (org.charter.iter())
            .map(|c| {
                (org.members.iter().zip(&masses))
                    .filter(|(m, _)| takes_part(m, c.article))
                    .map(|(_, v)| v)
                    .sum()
            })
            .collect();
        OrgBooks {
            payer_line: Self::payer_line(org, &masses),
            masses,
            bound,
        }
    }
    /// The books of every organisation in force, by member, in the order of the list.
    pub(in super::super) fn org_rounds(&self, content: &Content) -> OrgRounds {
        let mut rounds = OrgRounds::new();
        for (i, o) in self.sc().orgs.list.iter().enumerate() {
            if !o.in_force() {
                continue;
            }
            let books = std::rc::Rc::new(self.org_books(content, o));
            for m in &o.members {
                let row = rounds.entry(m.code.clone()).or_default();
                if row.last().is_none_or(|x| x.0 != i) {
                    row.push((i, books.clone()));
                }
            }
        }
        rounds
    }
    /// Percent of full strength a clause has for a member. New rules start weak.
    pub fn org_settled(&self, org: &Organisation, code: &str, article: OrgArticle) -> i32 {
        let Some(m) = org.member(code) else {
            return 0;
        };
        let clause = org.charter.iter().find(|c| c.article == article);
        let since = m.joined.max(clause.and_then(|c| c.since));
        since.map_or(100, |d| {
            let days = self.day.units().saturating_sub(d.units());
            (days * 100 / ORG_SETTLE_DAYS).min(100) as i32
        })
    }
    /// Every lasting effect of one membership, article by article, at full strength.
    pub fn org_member_effects(
        &self,
        content: &Content,
        org: &Organisation,
        code: &str,
    ) -> Vec<(OrgArticle, EffectKind, i32)> {
        self.org_effects_from(content, org, code, &self.org_books(content, org))
    }
    fn org_effects_from(
        &self,
        content: &Content,
        org: &Organisation,
        code: &str,
        books: &OrgBooks,
    ) -> Vec<(OrgArticle, EffectKind, i32)> {
        use EffectKind as E;
        use OrgArticle as A;
        let mut out = vec![];
        let partners = |a: A| -> i64 {
            let all = org.charter.iter().position(|c| c.article == a);
            let own: i64 = (org.members.iter().zip(&books.masses))
                .filter(|(m, _)| m.code == code && takes_part(m, a))
                .map(|(_, v)| v)
                .sum();
            all.map_or(0, |i| books.bound[i] - own)
        };
        let trade = |a: A, per: i64, most: i64| (partners(a) / per).min(most) as i32;
        let own = org.member(code);
        let bound = |a: A| own.is_some_and(|m| takes_part(m, a));
        // Only these ask who pays; finding out means weighing every member.
        let pays = [A::CommonBudget, A::DevelopmentBank, A::FiscalUnion]
            .into_iter()
            .any(|a| org.has(a) && bound(a))
            && self.org_mass(content, code) >= books.payer_line;
        for c in org.charter.iter().filter(|c| bound(c.article)) {
            let mut add = |kind: EffectKind, v: i32| out.push((c.article, kind, v));
            match c.article {
                A::HumanRights => add(E::InfluenceGain, 6),
                A::ArmsLimits => add(E::Procurement, -2),
                A::SharedIntelligence => add(E::Covert, 5),
                A::DefenceClause => add(E::Combat, 4),
                A::TradeRules => add(E::Income, 1),
                A::FreeTrade => add(E::Income, trade(c.article, 450, 3)),
                A::CustomsUnion => add(E::Income, trade(c.article, 700, 2)),
                A::SingleMarket => add(E::Income, trade(c.article, 700, 5)),
                A::FreeMovement => add(E::Income, trade(c.article, 700, 1)),
                A::CommonCurrency => add(E::Income, trade(c.article, 1200, 2)),
                A::CommonBudget => {
                    add(
                        E::Income,
                        if pays {
                            -(1 + org.dues)
                        } else {
                            2 * (1 + org.dues)
                        },
                    );
                }
                A::DevelopmentBank => add(E::Income, if pays { -1 } else { 2 }),
                A::FiscalUnion => add(E::Income, if pays { 2 } else { 6 }),
                A::CommonForeignPolicy => add(E::InfluenceGain, 6),
                A::CommonDefence => {
                    add(E::Combat, 3);
                    add(E::Procurement, 4);
                }
                A::Consultation
                | A::NonInterference
                | A::ProductionQuotas
                | A::Court
                | A::CommonParliament => {}
            }
        }
        out.retain(|e| e.2 != 0);
        out
    }
    pub(in super::super) fn org_effects(
        &self,
        content: &Content,
        id: &CountryId,
        rounds: &OrgRounds,
        wanted: &mut Vec<(&'static str, EffectKind, i32)>,
    ) {
        for (i, books) in rounds.get(&id.0).into_iter().flatten() {
            let o = &self.sc().orgs.list[*i];
            let source = SOURCES[match o.field {
                OrgField::Security => 0,
                OrgField::Economic => 1,
                OrgField::Political => 2,
            }];
            for (article, kind, v) in self.org_effects_from(content, o, &id.0, books) {
                // Costs come at once, benefits over years.
                let v = if v > 0 {
                    v * self.org_settled(o, &id.0, article) / 100
                } else {
                    v
                };
                wanted.push((source, kind, v));
            }
            if o.dues > 0 && !o.has(OrgArticle::CommonBudget) {
                let share = if self.org_mass(content, &id.0) >= books.payer_line {
                    o.dues
                } else {
                    o.dues / 2
                };
                wanted.push((source, EffectKind::Income, -share));
            }
            if o.chair.as_ref() == Some(&id.0) {
                wanted.push((source, EffectKind::EnvoyEffect, 5));
            }
        }
        // Two entries of one kind from one source would overwrite each other.
        let mut merged: Vec<(&'static str, EffectKind, i32)> = vec![];
        for (s, k, v) in wanted.drain(..) {
            match merged.iter_mut().find(|m| m.0 == s && m.1 == k) {
                Some(m) => m.2 += v,
                None => merged.push((s, k, v)),
            }
        }
        *wanted = merged;
    }
    /// A charter that obliges `id` to fight for `defender` against `attacker`.
    pub(in crate::strategy) fn org_defends(
        &self,
        id: &CountryId,
        attacker: &CountryId,
        defender: &str,
    ) -> Option<&Organisation> {
        self.sc().orgs.list.iter().find(|o| {
            o.in_force()
                && o.cohesion >= 30
                && !o.active(&attacker.0)
                && [OrgArticle::DefenceClause, OrgArticle::CommonDefence]
                    .iter()
                    .any(|a| o.binds(&id.0, *a) && o.binds(defender, *a))
        })
    }
    /// The strongest power bound to fight for a smaller state against this attacker.
    pub fn org_guardian(&self, code: &str, attacker: &CountryId) -> Option<(CountryId, String)> {
        let state = self.strategy.as_ref()?;
        state
            .nations
            .iter()
            .filter(|(id, n)| *id != attacker && n.overlord.as_ref() != Some(attacker))
            .filter_map(|(id, n)| {
                let o = self.org_defends(id, attacker, code)?;
                Some((n.total_force(), id.clone(), o.name.clone()))
            })
            .max()
            .map(|(_, id, title)| (id, title))
    }
    /// An invasion of a smaller member means war with the alliance.
    pub(in crate::strategy) fn org_invasion_answered(
        &mut self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) {
        let Some((guardian, title)) = self.org_guardian(code, actor) else {
            return;
        };
        if self.st().at_war(actor, &guardian) {
            return;
        }
        let (me, place) = (name(content, actor), target_name(content, code));
        self.world_news(
            &[actor, &guardian],
            &format!(
                "{me} has attacked {place}, a member of the {title}. Its members answer together."
            ),
        );
        self.start_war(content, actor, &guardian, WarGoal::Humiliate);
    }
    /// How much a doctrine of non-interference stiffens a government under pressure.
    pub(in crate::strategy) fn org_resolve(&self, id: &CountryId) -> i32 {
        let any = self
            .sc()
            .orgs
            .of(&id.0)
            .any(|o| o.in_force() && o.binds(&id.0, OrgArticle::NonInterference));
        if any { 5 } else { 0 }
    }
    /// Percent by which a producers' agreement cuts a member's oil output.
    pub fn org_oil_cut(&self, code: &str) -> i32 {
        // Few organisations set quotas: ask for that before looking through the members.
        (self.sc().orgs.list.iter())
            .filter(|o| o.binds(code, OrgArticle::ProductionQuotas) && o.in_force())
            // Members cheat, and the more so the less they trust one another.
            .map(|o| o.quota * 5 * (30 + o.cohesion).min(100) / 100)
            .max()
            .unwrap_or(0)
    }
    /// Thousandths missing from the oil supply of the smaller states.
    pub(super) fn org_oil_shortfall(&self, content: &Content) -> i32 {
        let state = self.st();
        state
            .minors
            .keys()
            .map(|c| {
                let cut = i64::from(self.org_oil_cut(c));
                if cut == 0 {
                    return 0;
                }
                minor_supply_share(content, c, Good::Oil) * cut / 100
            })
            .sum::<i64>() as i32
            / 1000
    }
    /// Extra influence a tariff costs because of what the country has signed.
    pub(in crate::strategy) fn org_tariff_price(
        &self,
        id: &CountryId,
        percent: i32,
        now: i32,
    ) -> Vec<(String, i32)> {
        if percent <= now {
            return vec![];
        }
        let mut out = vec![];
        for o in self.sc().orgs.of(&id.0).filter(|o| o.in_force()) {
            if o.binds(&id.0, OrgArticle::CustomsUnion) {
                out.push((
                    format!("The {} shares one tariff: the partners must agree", o.short),
                    10,
                ));
            } else if percent >= 35 && o.binds(&id.0, OrgArticle::TradeRules) {
                out.push((format!("Against the rules of the {}", o.short), 10));
            }
        }
        out
    }
    pub(super) fn org_sanction_bar(
        &self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        self.joining_bar(content, id, target)
    }
    /// Close partners in trade do not sanction one another.
    pub(in crate::strategy) fn org_trade_peace(
        &self,
        a: &CountryId,
        b: &CountryId,
    ) -> Option<&Organisation> {
        self.sc().orgs.list.iter().find(|o| {
            o.in_force()
                && o.binds(&a.0, OrgArticle::FreeTrade)
                && o.binds(&b.0, OrgArticle::FreeTrade)
        })
    }
    pub(super) fn org_sanction(
        &mut self,
        content: &Content,
        members: &[CountryId],
        target: &CountryId,
    ) {
        for m in members {
            if self.joining_bar(content, m, target).is_err() {
                continue;
            }
            let (reason, _) = self.best_sanction_reason(content, m, target);
            let demand = self
                .sanction_demands(content, m, target, reason)
                .into_iter()
                .next()
                .unwrap_or(SanctionDemand::Contain);
            let plan = SanctionsPlan::full(reason, demand);
            self.impose_sanctions(content, m, target, &plan, None);
        }
    }
}
