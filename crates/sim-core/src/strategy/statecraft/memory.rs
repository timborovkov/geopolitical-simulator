//! What governments remember: trust, favours, rivalry, infamy and containment.
use super::*;

/// What two governments have in common on paper.
struct SharedTies {
    treaties: i32,
    tables: i32,
    close: bool,
}

impl World {
    /// How far the world distrusts a power, 0 through 100.
    pub fn infamy(&self, id: &CountryId) -> i32 {
        self.strategy
            .as_ref()
            .and_then(|s| s.statecraft.infamy.get(id))
            .map_or(0, |i| i.level)
    }
    /// How far `a` trusts the word of `b`, -100 through 100.
    pub fn trust(&self, a: &CountryId, b: &CountryId) -> i32 {
        self.strategy
            .as_ref()
            .and_then(|s| s.statecraft.kept_esteem(a, b))
            .map_or(0, |e| e.trust)
    }
    /// Blacken (or slowly restore) a government's name; the reason is shown to players.
    pub fn add_infamy(&mut self, id: &CountryId, amount: i32, reason: &str) {
        let day = self.day;
        let Some(state) = self.strategy.as_mut() else {
            return;
        };
        if amount == 0 || !state.nations.contains_key(id) {
            return;
        }
        let entry = state.statecraft.infamy.entry(id.clone()).or_default();
        let before = entry.level;
        nudge(&mut entry.level, amount, 0, 100);
        entry.notes.push(InfamyNote {
            day,
            amount: entry.level - before,
            reason: reason.into(),
        });
        if entry.notes.len() > 8 {
            entry.notes.remove(0);
        }
    }
    pub(in crate::strategy) fn shift_trust(
        &mut self,
        observer: &CountryId,
        subject: &CountryId,
        by: i32,
    ) {
        if observer != subject {
            nudge(
                &mut self.sc_mut().esteem_mut(observer, subject).trust,
                by,
                -100,
                100,
            );
        }
    }
    /// Every government but the two principals revises its trust in `subject`.
    pub(in crate::strategy) fn shift_world_trust(
        &mut self,
        subject: &CountryId,
        except: &CountryId,
        by: i32,
    ) {
        let others: Vec<_> = self.countries.keys().cloned().collect();
        for o in others.iter().filter(|o| *o != except) {
            self.shift_trust(o, subject, by);
        }
    }
    /// `debtor` owes `creditor` one more favour, up to a sensible limit.
    pub(super) fn owe_favour(&mut self, creditor: &CountryId, debtor: &CountryId) {
        let e = self.sc_mut().esteem_mut(creditor, debtor);
        e.favours = (e.favours + 1).min(FAVOUR_CAP);
    }
    pub(in crate::strategy) fn spend_favour(&mut self, creditor: &CountryId, debtor: &CountryId) {
        let e = self.sc_mut().esteem_mut(creditor, debtor);
        e.favours = (e.favours - 1).max(0);
    }
    /// Record something both governments will remember; opinion has already moved.
    pub(in crate::strategy) fn remember(
        &mut self,
        actor: &CountryId,
        target: &CountryId,
        text: &str,
        amount: i32,
    ) {
        if actor == target || amount == 0 {
            return;
        }
        let day = self.day;
        let list = &mut self.sc_mut().incidents;
        list.push(Incident {
            day,
            actor: actor.clone(),
            target: target.clone(),
            text: text.into(),
            amount,
            left: amount,
        });
        if list.len() > 240 {
            list.remove(0);
        }
    }
    /// Whether two governments fell out over a chance incident in the last `days`.
    pub(in crate::strategy) fn quarrelled_since(
        &self,
        a: &CountryId,
        b: &CountryId,
        days: u32,
    ) -> bool {
        self.sc().incidents.iter().any(|i| {
            i.day.units() + days > self.day.units()
                && i.text.starts_with("Quarrel over ")
                && (&i.actor == a && &i.target == b || &i.actor == b && &i.target == a)
        })
    }
    /// Move opinion now and remember why.
    pub(in crate::strategy) fn incident(
        &mut self,
        actor: &CountryId,
        target: &CountryId,
        text: &str,
        amount: i32,
    ) {
        if actor != target {
            self.st_mut().shift_opinion(actor, target, amount);
            self.remember(actor, target, text, amount);
        }
    }
    /// Where a relationship settles beyond history and pacts, with reasons.
    pub(super) fn conduct_parts(&self, a: &CountryId, b: &CountryId) -> Vec<(String, i32)> {
        let s = self.sc();
        let mut parts = vec![];
        for i in &s.incidents {
            let ours = (&i.actor == a && &i.target == b) || (&i.actor == b && &i.target == a);
            if ours && i.left != 0 {
                parts.push((i.text.clone(), i.left));
            }
        }
        let shared = SharedTies {
            treaties: s.treaties_between(a, b).count() as i32,
            tables: s.orgs.loose_ties(&a.0, &b.0),
            close: s.share_org(a, b),
        };
        self.conduct_from(a, b, &shared, &mut |label, v| {
            if v != 0 {
                parts.push((label.to_string(), v));
            }
        });
        parts
    }
    /// The same without the incidents, from ties that were counted before.
    fn conduct_from(
        &self,
        a: &CountryId,
        b: &CountryId,
        shared: &SharedTies,
        add: &mut dyn FnMut(&str, i32),
    ) {
        let s = self.sc();
        add("Trust", (self.trust(a, b) + self.trust(b, a)) / 12);
        add("Treaties in force", (3 * shared.treaties).min(6));
        add("Seats at the same tables", shared.tables.min(3));
        if shared.close {
            add("Partners in an organisation", 5);
        } else {
            let dread = |v: i32| (v - WARY_AT).max(0) / 5;
            let dread = (dread(self.infamy(a)) + dread(self.infamy(b))).min(14);
            add("Infamy", -dread);
            add("Alarm at conquests", -self.alarm_chill(a, b, dread));
        }
        add("Embassies and ambassadors", self.embassy_warmth(a, b));
        if s.is_rival(a, b) || s.is_rival(b, a) {
            add("Declared rivalry", -12);
        }
        for (label, v) in self.interest_opinion(a, b) {
            add(&label, v);
        }
    }
    /// Extra settling level for every stored relationship, in the same order.
    pub(in crate::strategy) fn conduct_levels(&self) -> Vec<i32> {
        // Every pair is asked for, so incidents, treaties and memberships are sorted once.
        let s = self.sc();
        fn pair<'a>(a: &'a CountryId, b: &'a CountryId) -> (&'a CountryId, &'a CountryId) {
            if a < b { (a, b) } else { (b, a) }
        }
        let mut incidents: BTreeMap<_, i32> = BTreeMap::new();
        for i in &s.incidents {
            *incidents.entry(pair(&i.actor, &i.target)).or_default() += i.left;
        }
        let mut treaties: BTreeMap<_, i32> = BTreeMap::new();
        for t in &s.treaties {
            *treaties.entry(pair(&t.a, &t.b)).or_default() += 1;
        }
        let tables = s.orgs.seating();
        self.st()
            .relations
            .iter()
            .map(|r| {
                let key = pair(&r.a, &r.b);
                let (loose, close) = tables.shared(&r.a.0, &r.b.0);
                let shared = SharedTies {
                    treaties: treaties.get(&key).copied().unwrap_or(0),
                    tables: loose,
                    close,
                };
                let mut sum = incidents.get(&key).copied().unwrap_or(0);
                self.conduct_from(&r.a, &r.b, &shared, &mut |_, v| sum += v);
                sum
            })
            .collect()
    }
    /// The opinion between two powers as signed reasons that add up exactly to it.
    pub fn opinion_parts(
        &self,
        content: &Content,
        a: &CountryId,
        b: &CountryId,
    ) -> Vec<(String, i32)> {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return vec![];
        };
        let mut parts = vec![];
        let history = rules
            .relations
            .iter()
            .find(|r| (&r.a == a && &r.b == b) || (&r.a == b && &r.b == a))
            .map_or(0, |r| r.opinion);
        if history != 0 {
            parts.push(("Shared history".into(), history));
        }
        for p in state.relation(a, b).map_or(&[][..], |r| &r.pacts) {
            parts.push((
                p.label().to_string(),
                match p {
                    Pact::Alliance => 15,
                    Pact::Trade => 10,
                    Pact::Nonaggression => 5,
                    Pact::Sanctions => -10,
                },
            ));
        }
        parts.extend(self.conduct_parts(a, b));
        let rest = state.opinion(a, b) - parts.iter().map(|p| p.1).sum::<i32>();
        if rest != 0 {
            parts.push((
                if rest > 0 {
                    "Envoys and recent goodwill"
                } else {
                    "Still cooling towards the rest"
                }
                .into(),
                rest,
            ));
        }
        parts
    }
    /// A government other than the parties would fight for the defender.
    pub(in crate::strategy) fn statecraft_bound(
        &self,
        id: &CountryId,
        attacker: &CountryId,
        defender: &CountryId,
    ) -> bool {
        let s = self.sc();
        let contained = s.containment(attacker).is_some_and(|c| {
            c.members.contains(id)
                && (c.members.contains(defender) || self.st().opinion(id, defender) >= 10)
        });
        contained || self.org_defends(id, attacker, &defender.0).is_some()
    }

    // ---- Hooks from the shared order and war code ----------------------------

    /// Remember an ordinary order that other governments will hold against, or
    /// in favour of, the one that gave it.
    pub(in crate::strategy) fn statecraft_witness(
        &mut self,
        content: &Content,
        id: &CountryId,
        action: &StrategyAction,
        refused: bool,
    ) {
        if refused {
            return;
        }
        match action {
            StrategyAction::Denounce { target } => {
                self.remember(id, target, "A public denunciation", -8);
            }
            StrategyAction::SendAid { target } => {
                self.remember(id, target, "Aid received", 5);
                self.shift_trust(target, id, 3);
                if self.sc().esteem(id, target).favours == 0 {
                    self.owe_favour(id, target);
                }
            }
            StrategyAction::ProposePact { target, pact } => {
                // Sanctions keep their own record in the trade module.
                if *pact != Pact::Sanctions && self.st().has_pact(id, target, *pact) {
                    self.shift_trust(id, target, 4);
                    self.shift_trust(target, id, 4);
                }
            }
            StrategyAction::BreakPact { target, pact } if *pact != Pact::Sanctions => {
                let them = super::super::views::name(content, target);
                let (trust, infamy, amount) = match pact {
                    Pact::Alliance => (-35, 6, -20),
                    Pact::Nonaggression => (-25, 4, -10),
                    Pact::Trade | Pact::Sanctions => (-8, 0, -5),
                };
                self.shift_trust(target, id, trust);
                self.remember(id, target, "A broken agreement", amount);
                if infamy > 0 {
                    let weight = if *pact == Pact::Alliance { 28 } else { 24 };
                    self.add_ground(content, target, id, GroundKind::BrokenTreaty, None, weight);
                    self.shift_world_trust(id, target, -4);
                    self.add_infamy(
                        id,
                        infamy,
                        &format!("Broke the {} with {them}", pact.label().to_lowercase()),
                    );
                }
            }
            StrategyAction::Intervene { target } => {
                let place = super::super::views::target_name(content, target);
                let held = self.st().minors[target].sphere.is_some();
                self.add_infamy(
                    id,
                    if held { 9 } else { 5 },
                    &format!("Intervened in {place}"),
                );
                self.hands_off_tested(content, id, target);
                self.raise_alarm(
                    content,
                    id,
                    target,
                    if held { 8 } else { 4 },
                    &format!("Intervention in {place}"),
                );
                self.breach_pledges(content, id, target);
            }
            StrategyAction::AssignEnvoy { target } | StrategyAction::Develop { target } => {
                self.breach_pledges(content, id, target);
            }
            _ => {}
        }
        self.refresh_statecraft(content);
    }
    pub(in crate::strategy) fn covert_exposed(&mut self, id: &CountryId, target: &CountryId) {
        self.remember(id, target, "Agents caught in the act", -15);
        self.shift_trust(target, id, -15);
        self.add_infamy(id, 4, "Caught running agents abroad");
        self.add_case(target, id, CaseKind::CaughtAgents, 60);
    }
    /// An ally answered, or failed to answer, a call to arms.
    pub(in crate::strategy) fn call_answered(
        &mut self,
        caller: &CountryId,
        ally: &CountryId,
        kept: bool,
    ) {
        if kept {
            self.shift_trust(caller, ally, 25);
            self.owe_favour(ally, caller);
            self.incident(ally, caller, "Came when called", 15);
        } else {
            self.shift_trust(caller, ally, -45);
            self.shift_world_trust(ally, caller, -8);
            self.remember(ally, caller, "Refused a call to arms", -20);
        }
    }
    pub(super) fn review_containment(&mut self, content: &Content, ids: &[CountryId]) {
        for target in ids {
            let level = self.infamy(target);
            // Those who fear a power act on it even when the wider world shrugs.
            let alarmed = |w: &Self, at: i32| {
                ids.iter()
                    .filter(|c| *c != target && w.alarm(c, target) >= at)
                    .count()
            };
            let standing = self.sc().containment(target).cloned();
            if let Some(c) = &standing
                && level < CONTAINMENT_AT - 15
                && alarmed(self, ALARM_ACTS - 15) < 2
            {
                self.sc_mut().containments.retain(|x| &x.target != target);
                let members: Vec<&CountryId> = c.members.iter().chain([target]).collect();
                self.world_news(
                    &members,
                    &format!(
                        "The coalition containing {} quietly dissolves.",
                        super::super::views::name(content, target)
                    ),
                );
                continue;
            }
            if level < CONTAINMENT_AT && alarmed(self, ALARM_ACTS) < 2 {
                continue;
            }
            let rules = content.strategy.as_ref().expect("strategy rules");
            let willing: Vec<CountryId> = ids
                .iter()
                .filter(|c| {
                    *c != target
                        && *c != &self.player
                        && self.containment_legal(content, c, target).is_ok()
                        && {
                            let near = rules.adjacent(c, target) || rules.neighbourhood(c, target);
                            let alarm = self.alarm(c, target);
                            // The far away and unafraid leave it to others.
                            if alarm < ALARM_NOTED && !near && level < CONTAINMENT_AT + 15 {
                                return false;
                            }
                            let close = if near { 15 } else { 0 };
                            let fear = (level - CONTAINMENT_AT).max(0) + close.max(alarm / 2);
                            self.st().opinion(c, target) < -10 + fear
                        }
                })
                .take(3)
                .cloned()
                .collect();
            if willing.is_empty() {
                continue;
            }
            let day = self.day;
            let new = standing.is_none();
            if new && willing.len() < 2 {
                continue;
            }
            let list = &mut self.sc_mut().containments;
            match list.iter_mut().find(|c| &c.target == target) {
                Some(c) => {
                    c.members.extend(willing.iter().cloned());
                    c.members.sort();
                }
                None => list.push(Containment {
                    target: target.clone(),
                    members: willing.clone(),
                    since: day,
                }),
            }
            let names: Vec<String> = willing
                .iter()
                .map(|c| super::super::views::name(content, c))
                .collect();
            let them = super::super::views::name(content, target);
            let involved: Vec<&CountryId> = willing.iter().chain([target]).collect();
            self.world_news(
                &involved,
                &if new {
                    format!("{} form a coalition to contain {them}.", and_list(&names))
                } else {
                    format!("{} joins the coalition against {them}.", and_list(&names))
                },
            );
        }
    }
    pub(super) fn containment_legal(
        &self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        let them = super::super::views::name(content, target);
        let state = self.st();
        if id == target {
            return Err("Choose another government.".into());
        }
        if self.infamy(target) < CONTAINMENT_AT && self.alarm(id, target) < ALARM_ACTS {
            return Err(format!(
                "Nobody will organise against {them} until its infamy reaches {CONTAINMENT_AT}, or your own alarm {ALARM_ACTS}."
            ));
        }
        if state.has_pact(id, target, Pact::Alliance) || state.statecraft.share_org(id, target) {
            return Err(format!(
                "{them} is your partner; leave that arrangement first."
            ));
        }
        if state.nations[id].overlord.is_some()
            || state.nations[target].overlord.as_ref() == Some(id)
        {
            return Err("A client and its patron cannot take opposite sides.".into());
        }
        if state
            .statecraft
            .containment(target)
            .is_some_and(|c| c.members.contains(id))
        {
            return Err(format!("You already stand against {them}."));
        }
        Ok(())
    }
}
