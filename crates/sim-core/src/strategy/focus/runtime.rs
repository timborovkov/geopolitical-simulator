//! The daily life of a national plan: work ends, letters arrive, spirits fade, and a new
//! system of rule redraws the map.
use super::rewards::{FocusDelivery, REWARD_PATIENCE};
use super::*;

/// Rewards that wait are tried again this often.
const RETRY_DAYS: u32 = 10;

impl World {
    pub fn focus_record(&self, id: &CountryId) -> Option<&FocusRecord> {
        self.strategy.as_ref()?.focuses.nations.get(id)
    }
    pub(super) fn focus_record_mut(&mut self, id: &CountryId) -> &mut FocusRecord {
        self.st_mut().focuses.nations.entry(id.clone()).or_default()
    }
    /// The day a government finished a focus. A plain hook for stories and events.
    pub fn focus_finished_on(&self, id: &CountryId, focus: &str) -> Option<CampaignDay> {
        self.focus_record(id)?.finished.get(focus).map(|f| f.day)
    }
    pub(in crate::strategy) fn focus_daily(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            self.focus_new_rule(content, id);
            self.focus_letters(content, id);
            if self.day.units().is_multiple_of(RETRY_DAYS) {
                self.focus_retry(content, id);
                self.focus_spirits_fade(content, id);
            }
            if id == &self.player {
                self.focus_next_in_line(content, id);
            }
        }
    }
    /// The work a power began is done.
    pub(in crate::strategy) fn focus_complete(
        &mut self,
        content: &Content,
        id: &CountryId,
        focus: &str,
    ) {
        let regime = self.polity(id).regime.clone();
        let day = self.day;
        if self.nation(id).completed.iter().any(|c| c == focus) {
            return;
        }
        self.nation_mut(id).completed.push(focus.into());
        let record = self.focus_record_mut(id);
        record
            .finished
            .insert(focus.into(), FinishedFocus { day, regime });
        record.queue.retain(|q| q != focus);
        record.paused.retain(|p| p.focus != focus);
        let own = id == &self.player;
        let Some(f) = focus_plan(id).and_then(|p| p.focus(focus)).copied() else {
            // Work begun under a plan from an earlier version still pays out.
            if let Some(d) = content.strategy.as_ref().and_then(|s| s.agenda(focus)) {
                self.apply_effects(content, id, &d.effects, &d.name);
                self.event(id, own, format!("National focus complete: {}.", d.name));
            }
            return;
        };
        let told: Vec<String> = f
            .rewards()
            .filter(|r| !matches!(r, FocusReward::Letter(..)))
            .take(3)
            .map(|r| self.focus_reward_text(content, id, r))
            .collect();
        let (kind, detail) = (
            if f.is_mission() {
                "Mission fulfilled"
            } else {
                "National focus complete"
            },
            if told.is_empty() {
                String::new()
            } else {
                format!(" {}.", told.join("; "))
            },
        );
        self.event(id, own, format!("{kind}: {}.{detail}", f.name));
        self.focus_give(content, id, &f);
        self.focus_sets_term(content, id, focus);
        // The other road is no longer taken, so its mark on the country fades.
        let plan = focus_plan(id).expect("plan");
        for rival in plan.rivals(focus).iter().filter_map(|r| plan.focus(r)) {
            for reward in rival.rewards() {
                if let FocusReward::Spirit(key) = reward {
                    let kept = f
                        .rewards()
                        .any(|r| matches!(r, FocusReward::Spirit(k) if k == key));
                    if !kept {
                        self.end_focus_spirit(id, key);
                    }
                }
            }
        }
        if f.days >= 200 && !own {
            let who = name(content, id);
            self.world_news(
                &[],
                &format!("{who} completes a national plan: {}.", f.name),
            );
        }
        self.review_spheres(content);
    }
    fn focus_give(&mut self, content: &Content, id: &CountryId, f: &NationalFocus) {
        let until = CampaignDay::new(self.day.units() + REWARD_PATIENCE);
        for (i, reward) in f.rewards().enumerate() {
            if matches!(
                self.focus_deliver(content, id, f.name, reward),
                FocusDelivery::Later
            ) {
                self.focus_record_mut(id).waiting.push(WaitingReward {
                    focus: f.id.into(),
                    reward: i,
                    until,
                });
            }
        }
    }
    fn focus_retry(&mut self, content: &Content, id: &CountryId) {
        let Some(plan) = focus_plan(id) else {
            return;
        };
        let day = self.day;
        let waiting = std::mem::take(&mut self.focus_record_mut(id).waiting);
        for w in waiting {
            let Some((name, reward)) = plan
                .focus(&w.focus)
                .and_then(|f| f.rewards().nth(w.reward).map(|r| (f.name, *r)))
            else {
                continue;
            };
            if matches!(
                self.focus_deliver(content, id, name, &reward),
                FocusDelivery::Done
            ) {
                let text = self.focus_reward_text(content, id, &reward);
                if id == &self.player && !matches!(reward, FocusReward::Law(_)) {
                    self.event(id, false, format!("{name}, as promised: {text}."));
                }
            } else if w.until > day {
                self.focus_record_mut(id).waiting.push(w);
            } else if id == &self.player {
                self.event(
                    id,
                    false,
                    format!("{name}: the moment has passed for one of its promises."),
                );
            }
        }
    }

    // ---- National spirits ----------------------------------------------------------

    pub(super) fn begin_focus_spirit(&mut self, content: &Content, id: &CountryId, key: &str) {
        let Some(s) = focus_plan(id).and_then(|p| p.spirit(key)) else {
            return;
        };
        let since = self.day;
        let until = match s.end {
            FocusSpiritEnd::Years(y) => Some(CampaignDay::new(since.units() + 365 * y)),
            _ => None,
        };
        let record = self.focus_record_mut(id);
        record.spirits.retain(|x| x.key != key);
        record.spirits.push(NationalSpirit {
            key: key.into(),
            since,
            until,
        });
        for (kind, amount) in s.effects {
            self.nation_mut(id).grow_modifier(s.name, *kind, *amount);
        }
        if id == &self.player {
            let text = self.focus_spirit_text(content, id, s).join(", ");
            self.event(
                id,
                false,
                format!("A new national spirit: {} ({text}).", s.name),
            );
        }
    }
    pub(super) fn end_focus_spirit(&mut self, id: &CountryId, key: &str) {
        let Some(s) = focus_plan(id).and_then(|p| p.spirit(key)) else {
            return;
        };
        let record = self.focus_record_mut(id);
        let before = record.spirits.len();
        record.spirits.retain(|x| x.key != key);
        if record.spirits.len() == before {
            return;
        }
        for (kind, _) in s.effects {
            self.nation_mut(id).set_modifier(s.name, *kind, 0);
        }
        if id == &self.player {
            self.event(id, false, format!("A national spirit fades: {}.", s.name));
        }
    }
    fn focus_spirits_fade(&mut self, content: &Content, id: &CountryId) {
        let Some(plan) = focus_plan(id) else {
            return;
        };
        let day = self.day;
        let over: Vec<String> = self
            .focus_record(id)
            .into_iter()
            .flat_map(|r| &r.spirits)
            .filter(|x| {
                x.until.is_some_and(|d| d <= day)
                    || plan.spirit(&x.key).is_none_or(|s| match s.end {
                        // A new spirit gets half a year to prove itself.
                        FocusSpiritEnd::While(c) => {
                            day.units() >= x.since.units() + 180
                                && !self.focus_check(content, id, &c).met
                        }
                        _ => false,
                    })
            })
            .map(|x| x.key.clone())
            .collect();
        for key in over {
            self.end_focus_spirit(id, &key);
        }
    }

    // ---- Letters -------------------------------------------------------------------

    fn focus_letters(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let own = id == &self.player;
        let mut due = vec![];
        for l in self.focus_record(id).into_iter().flat_map(|r| &r.letters) {
            if l.arrives == day && own {
                due.push((l.id, l.key.clone(), true));
            } else if l.arrives <= day && !own
                || day.units() >= l.arrives.units() + FOCUS_LETTER_DAYS
            {
                due.push((l.id, l.key.clone(), false));
            }
        }
        for (letter, key, arrives) in due {
            let Some(l) = focus_plan(id).and_then(|p| p.letter(&key)) else {
                continue;
            };
            if arrives {
                self.event(id, true, format!("A decision is needed: {}.", l.title));
            } else {
                let answer = if own {
                    0
                } else {
                    let n = l.answers.len() as i32;
                    self.roll(&format!("answer:{}:{key}", id.0), n) as usize
                };
                self.focus_answer(content, id, letter, answer);
            }
        }
    }
    pub(super) fn focus_answer(
        &mut self,
        content: &Content,
        id: &CountryId,
        letter: u64,
        answer: usize,
    ) {
        let record = self.focus_record_mut(id);
        let Some(at) = record.letters.iter().position(|l| l.id == letter) else {
            return;
        };
        let key = record.letters.remove(at).key;
        let Some(l) = focus_plan(id).and_then(|p| p.letter(&key)) else {
            return;
        };
        let (label, rewards) = l.answers[answer.min(l.answers.len() - 1)];
        self.event(id, false, format!("{}: {label}.", l.title));
        for reward in rewards {
            // What cannot be done on the day of the answer is not promised for later.
            let _ = self.focus_deliver(content, id, l.title, reward);
        }
    }

    // ---- A new rule, a new government -------------------------------------------------

    fn focus_new_rule(&mut self, content: &Content, id: &CountryId) {
        let (regime, government) = {
            let p = self.polity(id);
            (p.regime.clone(), p.government)
        };
        let record = self.focus_record_mut(id);
        let old = record.regime.replace(regime.clone());
        let seen = record.government.replace(government);
        let (Some(old), Some(seen)) = (old, seen) else {
            return;
        };
        if old == regime && seen == government {
            return;
        }
        let Some(plan) = focus_plan(id) else {
            return;
        };
        let fits = |f: &NationalFocus| self.focus_open_reason(content, id, f).is_none();
        let running = self
            .nation(id)
            .agenda
            .as_ref()
            .and_then(|a| plan.focus(&a.id))
            .filter(|f| !fits(f))
            .map(|f| (f.id, f.name));
        let lost: Vec<&str> = plan
            .focuses
            .iter()
            .filter(|f| !fits(f))
            .map(|f| f.id)
            .collect();
        let by_rule = |f: &NationalFocus, r: &Regime| f.open.iter().all(|c| c.fits_rule(r));
        let unfinished = |f: &&NationalFocus| !self.nation(id).completed.iter().any(|c| c == f.id);
        let count = |from: &Regime, to: &Regime| {
            plan.focuses
                .iter()
                .filter(unfinished)
                .filter(|f| !by_rule(f, from) && by_rule(f, to))
                .count()
        };
        let (opened, closed) = (count(&old, &regime), count(&regime, &old));
        let record = self.focus_record_mut(id);
        record.queue.retain(|q| !lost.contains(&q.as_str()));
        record.paused.retain(|p| !lost.contains(&p.focus.as_str()));
        if let Some((_, title)) = running {
            let n = self.nation_mut(id);
            n.agenda = None;
            n.gain_prestige(-FOCUS_BROKEN_PRICE);
            self.event(
                id,
                id == &self.player,
                format!(
                    "The new government drops the national focus {title}: −{FOCUS_BROKEN_PRICE} prestige, and what it cost is lost."
                ),
            );
        }
        if old != regime {
            let ended: Vec<&str> = plan
                .tree
                .spirits
                .iter()
                .filter(|s| s.end == FocusSpiritEnd::Rule)
                .map(|s| s.key)
                .collect();
            for key in ended {
                self.end_focus_spirit(id, key);
            }
            if id == &self.player {
                self.event(
                    id,
                    true,
                    format!(
                        "A new system of rule redraws the national plan. New focuses: {opened}. Closed: {closed}. Old choices no longer bind."
                    ),
                );
            }
        }
    }

    // ---- The queue -----------------------------------------------------------------

    fn focus_next_in_line(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).agenda.is_some() {
            return;
        }
        let Some(queue) = self.focus_record(id).map(|r| r.queue.clone()) else {
            return;
        };
        for focus in queue {
            match self.focus_status(content, id, &focus) {
                // Closed or already done: it only blocks the line.
                FocusStatus::Closed(_) | FocusStatus::Done(_) => {
                    self.focus_record_mut(id).queue.retain(|q| *q != focus);
                }
                FocusStatus::Open => {
                    let order = StrategyAction::Focus(FocusOrder::Start {
                        focus: focus.clone(),
                    });
                    if let Ok(quote) = self.strategy_quote(content, id, &order) {
                        self.nation_mut(id).influence -= quote.influence * 100;
                        self.focus_begin(content, id, &focus, &quote);
                    }
                    // Waiting for influence or money keeps the place at the front.
                    return;
                }
                _ => {}
            }
        }
    }
    pub(super) fn focus_begin(
        &mut self,
        content: &Content,
        id: &CountryId,
        focus: &str,
        quote: &Quote,
    ) {
        let day = self.day;
        self.strategy_spend(id, Account::Firms, quote.cash.0, "National focus", false);
        let record = self.focus_record_mut(id);
        record.queue.retain(|q| q != focus);
        let worked = record
            .paused
            .iter()
            .position(|p| p.focus == focus)
            .map_or(0, |at| record.paused.remove(at).done);
        let days = quote.days.unwrap_or(1).max(1);
        self.nation_mut(id).agenda = Some(ActiveAgenda {
            id: focus.into(),
            started: CampaignDay::new(day.units().saturating_sub(worked)),
            ready: CampaignDay::new(day.units() + days),
        });
        let title = focus_title(content, id, focus);
        let verb = if worked > 0 {
            "taken up again"
        } else {
            "begun"
        };
        self.event(
            id,
            false,
            format!(
                "National focus {verb}: {title}, ready on {}.",
                spelled(CampaignDay::new(day.units() + days))
            ),
        );
    }

    pub(in crate::strategy) fn focus_validate(&self, content: &Content) -> Result<(), String> {
        let state = self.st();
        let day = self.day;
        let fail = |id: &CountryId| Err(format!("Invalid national focus state: {}", id.0));
        for (id, r) in &state.focuses.nations {
            let (Some(n), Some(plan)) = (state.nations.get(id), focus_plan(id)) else {
                return fail(id);
            };
            let known = |f: &String| plan.focus(f).is_some();
            let done = |f: &String| n.completed.contains(f);
            let running = |f: &String| n.agenda.as_ref().is_some_and(|a| &a.id == f);
            let distinct =
                |list: &[String]| list.iter().collect::<BTreeSet<_>>().len() == list.len();
            let paused: Vec<String> = r.paused.iter().map(|p| p.focus.clone()).collect();
            if r.queue.len() > FOCUS_QUEUE
                || !distinct(&r.queue)
                || r.queue.iter().any(|f| !known(f) || done(f) || running(f))
                || r.paused.len() > FOCUS_PAUSED
                || !distinct(&paused)
                || paused.iter().any(|f| !known(f) || done(f) || running(f))
                || r.paused.iter().any(|p| p.done >= p.days || p.days > 400)
                || r.spirits.iter().any(|s| {
                    plan.spirit(&s.key).is_none()
                        || s.since > day
                        || s.until.is_some_and(|d| d <= s.since)
                })
                || r.letters.iter().any(|l| {
                    l.id >= state.next_id
                        || plan.letter(&l.key).is_none()
                        || day.units() > l.arrives.units() + FOCUS_LETTER_DAYS
                })
                || r.waiting.iter().any(|w| {
                    plan.focus(&w.focus)
                        .is_none_or(|f| f.rewards().nth(w.reward).is_none())
                })
                || r.finished.iter().any(|(f, x)| !done(f) || x.day > day)
            {
                return fail(id);
            }
        }
        // Older plans are gone, but what they completed still counts.
        let rules = content.strategy.as_ref().expect("strategy rules");
        for (id, n) in &state.nations {
            let known = |f: &str| {
                rules.agenda(f).is_some() || focus_plan(id).is_some_and(|p| p.focus(f).is_some())
            };
            if !n.completed.iter().all(|f| known(f))
                || n.agenda.as_ref().is_some_and(|a| !known(&a.id))
            {
                return fail(id);
            }
        }
        Ok(())
    }
}
/// The local name of a focus, or of an agenda from an earlier plan.
pub fn focus_title(content: &Content, id: &CountryId, focus: &str) -> String {
    focus_plan(id)
        .and_then(|p| p.focus(focus))
        .map(|f| f.name.to_string())
        .or_else(|| {
            content
                .strategy
                .as_ref()
                .and_then(|s| s.agenda(focus))
                .map(|a| a.name.clone())
        })
        .unwrap_or_else(|| focus.into())
}
