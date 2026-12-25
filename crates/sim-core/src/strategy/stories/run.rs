//! When stories begin, when their cards arrive, and how governments answer them.
use super::super::roster::home_region;
use super::super::views::{bps, name};
use super::bubble_run::waits_for_a_bubble;
use super::effects::story_price;
use super::*;

/// Chance in percent, each month, that a government with little on its plate starts
/// living through another story.
const START_CHANCE: i32 = 20;
/// The player's stories begin a little sooner, so that they and not the occasional events
/// fill the desk.
const PLAYER_START_CHANCE: i32 = 30;
/// Chance in percent, twice a month while a card would fit, that the player meets an
/// occasional event of the pack, and how close a waiting chapter keeps it away.
const OCCASION_CHANCE: i32 = 12;
const OCCASION_WAIT: u32 = 75;
/// The same for a story that reaches the whole world, once enough time has passed.
const WORLD_CHANCE: i32 = 9;
const WORLD_REST: u32 = 540;
/// Occasional events of the pack stay away this many times longer than they once did.
const OCCASION_REST: u32 = 6;
const YEAR: u32 = 365;

/// How closely a story belongs to one country, as a weight: it is told about the country
/// itself, about its land and neighbours, about its wealth or system, or about anybody.
const NATIONAL: i32 = 8;
const LOCAL: i32 = 7;
const KINDRED: i32 = 5;
const GENERAL: i32 = 2;
fn closeness(chain: &Chain) -> i32 {
    let within = |list: &[Chain]| list.iter().any(|c| c.id == chain.id);
    match chain.scope {
        Scope::Nation(_) => NATIONAL,
        _ if within(places::CHAINS) => LOCAL,
        _ if within(character::CHAINS) || chain.scope != Scope::System(ANY) => KINDRED,
        _ => GENERAL,
    }
}

impl World {
    /// Runs every day after the pack's own calendar.
    pub(in crate::strategy) fn stories_daily(&mut self, content: &Content, ids: &[CountryId]) {
        let today = self.day.units();
        for id in ids {
            self.close_misfits(id);
        }
        if today % 30 == 1 {
            self.bubbles_monthly(content, ids);
        }
        if today % 30 == 3 {
            self.start_world_story(content, ids);
        }
        for (at, id) in ids.iter().enumerate() {
            // Governments do not all meet on the same morning.
            if today % 30 == (5 + at as u32) % 30 {
                self.start_story(content, id);
                if id != &self.player {
                    self.ai_occasion(content, id);
                }
            }
            let due = (self.ledger(id).into_iter().flat_map(|l| &l.runs))
                .filter(|r| r.due <= self.day)
                .min_by_key(|r| (r.due, &r.chain))
                .map(|r| (r.chain.clone(), r.step.clone()));
            let Some((chain, step)) = due else {
                continue;
            };
            let open = id == &self.player
                && (self.st().decisions.iter()).any(|d| d.event == card_key(&chain, &step));
            if !open && self.bubble_passed(id, &chain, &step) {
                self.end_story(id, &chain);
            } else if id != &self.player {
                self.ai_story(content, id, &chain, &step);
            } else if self.card_room() {
                self.open_story(content, &chain, &step);
            }
        }
    }
    /// War, a crisis in the streets or an attempt to bring the state down.
    pub(super) fn story_trouble(&self, id: &CountryId) -> bool {
        let p = self.polity_of(id);
        self.st().wars_of(id).next().is_some()
            || p.upheaval.is_some()
            || matches!(p.stage, UnrestStage::Crisis | UnrestStage::Uprising)
    }
    /// Whether the player's desk has room for another card today.
    pub(super) fn card_room(&self) -> bool {
        let today = self.day.units();
        let state = self.st();
        let (gap, most) = if self.story_trouble(&self.player) {
            (STORY_GAP_IN_TROUBLE, STORY_YEARLY_IN_TROUBLE)
        } else {
            (STORY_GAP, STORY_YEARLY)
        };
        let shown = self.ledger(&self.player).map_or(&[][..], |l| &l.shown);
        let recent = |d: &&CampaignDay| today - d.units() < YEAR;
        today >= 45
            && state.decisions.is_empty()
            && shown.last().is_none_or(|d| today - d.units() >= gap)
            && shown.iter().filter(recent).count() < most
    }
    /// Every card the player is shown counts towards the pace, whoever wrote it.
    pub(in crate::strategy) fn note_card(&mut self) {
        let day = self.day;
        let player = self.player.clone();
        let shown = &mut self.ledger_mut(&player).shown;
        shown.retain(|d| day.units() - d.units() < YEAR);
        shown.push(day);
    }
    pub(super) fn open_story(&mut self, content: &Content, chain: &str, step: &str) {
        let day = self.day;
        let player = self.player.clone();
        let (found, chapter) = read_key(&card_key(chain, step)).expect("story chapter");
        let title = self.story_card(content, &player, found, chapter).title;
        let state = self.st_mut();
        let id = state.allocate();
        state.decisions.push(PendingDecision {
            id,
            event: card_key(chain, step),
            day,
            expires: CampaignDay::new(day.units() + DECISION_DAYS),
        });
        self.note_card();
        self.event(&player, true, format!("Decision needed: {title}."));
    }
    /// A story about one system of rule ends with that system.
    pub(super) fn close_misfits(&mut self, id: &CountryId) {
        let rule = rule_of(&self.polity_of(id).regime);
        let misfit = |r: &StoryRun| find_chain(&r.chain).is_none_or(|c| c.rules() & rule == 0);
        let day = self.day;
        if !self.ledger(id).is_some_and(|l| l.runs.iter().any(misfit)) {
            return;
        }
        let l = self.ledger_mut(id);
        let (gone, kept) = std::mem::take(&mut l.runs).into_iter().partition(misfit);
        l.runs = kept;
        let gone: Vec<StoryRun> = gone;
        let keys: Vec<String> = gone.iter().map(|r| card_key(&r.chain, &r.step)).collect();
        for r in gone {
            l.ended.insert(r.chain, day);
        }
        if id == &self.player {
            self.st_mut().decisions.retain(|d| !keys.contains(&d.event));
        }
    }
    /// The story ends without another card.
    pub(super) fn end_story(&mut self, id: &CountryId, chain: &str) {
        let day = self.day;
        self.withdraw_card(id, chain);
        let l = self.ledger_mut(id);
        l.runs.retain(|r| r.chain != chain);
        l.ended.insert(chain.into(), day);
    }
    /// An open card of a story that has moved on is taken back.
    pub(super) fn withdraw_card(&mut self, id: &CountryId, chain: &str) {
        if id == &self.player {
            self.st_mut()
                .decisions
                .retain(|d| read_key(&d.event).is_none_or(|(c, _)| c.id != chain));
        }
    }
    pub(super) fn begin(
        &mut self,
        id: &CountryId,
        chain: &Chain,
        wait: u32,
        region: Option<String>,
    ) {
        let day = self.day;
        let l = self.ledger_mut(id);
        // A story told again does not remember how it went the last time.
        for c in chain.steps.iter().flat_map(|s| s.choices) {
            if let Some(m) = c.mark {
                l.marks.remove(m);
            }
        }
        l.runs.push(StoryRun {
            chain: chain.id.into(),
            step: chain.steps[0].id.into(),
            chapter: 0,
            since: day,
            due: CampaignDay::new(day.units() + wait),
            region,
        });
    }
    pub(super) fn start_story(&mut self, content: &Content, id: &CountryId) {
        let today = self.day.units();
        let busy = self.ledger(id).map_or(0, |l| l.runs.len());
        let key = format!("story:start:{}", id.0);
        let likely = if id == &self.player {
            PLAYER_START_CHANCE
        } else {
            START_CHANCE
        };
        let mut chance = match busy {
            0 | 1 => likely,
            2 => likely / 2,
            _ => 0,
        };
        if self.story_trouble(id) {
            chance /= 3;
        }
        if today < 45 || busy >= STORY_RUNS || self.roll(&key, 100) >= chance {
            return;
        }
        let rule = rule_of(&self.polity_of(id).regime);
        let ledger = self.ledger(id).cloned().unwrap_or_default();
        let ready: Vec<(&Chain, i32, i32, bool)> = chains()
            .filter(|c| match c.scope {
                Scope::Nation(n) => n == id.0,
                Scope::System(r) => r & rule != 0,
                Scope::World => false,
            })
            .filter(|c| !waits_for_a_bubble(c.id))
            .filter(|c| !ledger.runs.iter().any(|r| r.chain == c.id))
            .filter(|c| {
                ledger
                    .ended
                    .get(c.id)
                    .is_none_or(|d| c.rest > 0 && today - d.units() >= c.rest * YEAR)
            })
            .filter(|c| c.cause.iter().all(|f| self.story_fact(content, id, *f)))
            .map(|c| {
                let pull = (c.drive.iter())
                    .filter(|(f, _)| self.story_fact(content, id, *f))
                    .map(|(_, by)| by)
                    .sum::<i32>();
                let fresh = !ledger.ended.contains_key(c.id);
                (c, (10 + pull).max(1), closeness(c), fresh)
            })
            .collect();
        // A story that would fit anywhere, or was told before, waits while a new one about
        // this kind of country could begin.
        let better = ready
            .iter()
            .any(|(_, _, close, fresh)| *close > GENERAL && *fresh);
        let ready: Vec<(&Chain, i32)> = (ready.into_iter())
            .map(|(c, pull, close, fresh)| {
                let mut weight = pull * close * self.taste(id, c.id);
                if fresh {
                    weight *= 4;
                }
                if better && (close == GENERAL || !fresh) {
                    weight = (weight / 6).max(1);
                }
                if close != NATIONAL && self.told_elsewhere(id, c.id) {
                    // Computer governments wait for another one; the player's chance shrinks.
                    weight = if id == &self.player {
                        (weight / 3).max(1)
                    } else {
                        0
                    };
                }
                (c, weight)
            })
            .collect();
        let total: i32 = ready.iter().map(|(_, w)| w).sum();
        if total == 0 {
            return;
        }
        let mut at = self.roll(&format!("{key}:which"), total);
        for (c, w) in ready {
            if at < w {
                let wait = self.roll(&format!("{key}:wait"), 45) as u32;
                return self.begin(id, c, wait, None);
            }
            at -= w;
        }
    }
    /// How readily one country takes to one card in this campaign, from 1 to 6. It never
    /// changes during a campaign, so two countries with the same choice of cards, or one
    /// country in two campaigns, see different ones and in a different order.
    fn taste(&self, id: &CountryId, card: &str) -> i32 {
        let h = crate::stable_hash(format!("{}:taste:{}:{card}", self.seed, id.0).as_bytes());
        let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        [1, 1, 2, 4, 6][((mixed >> 33) % 5) as usize]
    }
    /// Whether enough other governments live through a story, or lately did.
    fn told_elsewhere(&self, id: &CountryId, chain: &str) -> bool {
        let today = self.day.units();
        let others = (self.st().stories.nations.iter()).filter(|(n, _)| *n != id);
        let lately = others.filter(|(_, l)| {
            l.runs.iter().any(|r| r.chain == chain)
                || (l.ended.get(chain)).is_some_and(|d| today - d.units() < STORY_ELSEWHERE)
        });
        lately.count() * STORY_SPREAD >= self.countries.len()
    }
    pub(super) fn start_world_story(&mut self, content: &Content, ids: &[CountryId]) {
        let today = self.day.units();
        let state = self.st();
        let last = state.stories.world.values().map(|d| d.units()).max();
        // The first years have the pack's own calendar.
        if today < 300
            || last.is_some_and(|d| today - d < WORLD_REST)
            || self.roll("story:world", 100) >= WORLD_CHANCE
        {
            return;
        }
        let anyone = self.player.clone();
        let ready: Vec<(&Chain, i32)> = chains()
            .filter(|c| c.scope == Scope::World && !waits_for_a_bubble(c.id))
            // Bread grows dear when harvests have failed, not before.
            .filter(|c| c.id != "world_bread" || self.world_harvest_lost() >= 12)
            .filter(|c| {
                (state.stories.world.get(c.id))
                    .is_none_or(|d| c.rest > 0 && today - d.units() >= c.rest * YEAR)
            })
            .filter(|c| {
                !(state.stories.nations.values()).any(|l| l.runs.iter().any(|r| r.chain == c.id))
            })
            .filter(|c| {
                c.cause
                    .iter()
                    .all(|f| self.story_fact(content, &anyone, *f))
            })
            .map(|c| {
                let pull = (c.drive.iter())
                    .filter(|(f, _)| self.story_fact(content, &anyone, *f))
                    .map(|(_, by)| by)
                    .sum::<i32>();
                let fresh = !state.stories.world.contains_key(c.id);
                (c, (10 + pull).max(1) * if fresh { 2 } else { 1 })
            })
            .collect();
        let total: i32 = ready.iter().map(|(_, w)| w).sum();
        if total == 0 {
            return;
        }
        let mut at = self.roll("story:world:which", total);
        let Some(chain) = ready.into_iter().find_map(|(c, w)| {
            at -= w;
            (at < 0).then_some(c)
        }) else {
            return;
        };
        let rules = content.strategy.as_ref().expect("strategy rules");
        let pick = self.roll("story:world:where", rules.regions.len() as i32) as usize;
        let anywhere = rules.regions.keys().nth(pick).cloned();
        // People leave where the ground has given way: one of the three shakiest regions.
        let region = if chain.id == "world_exodus" {
            let mut shaky: Vec<(i32, &String)> = (rules.regions.keys())
                .filter_map(|region| {
                    let states = rules.minors.iter().filter(|m| m.region == *region);
                    let calm: Vec<i32> = states
                        .filter_map(|m| state.minors.get(&m.code).map(|s| s.stability))
                        .collect();
                    let all = i32::try_from(calm.len()).unwrap_or(i32::MAX);
                    (all > 0).then(|| (calm.iter().sum::<i32>() / all, region))
                })
                .collect();
            shaky.sort_unstable();
            shaky
                .get(pick % shaky.len().clamp(1, 3))
                .map(|(_, region)| (*region).clone())
                .or(anywhere)
        } else {
            anywhere
        };
        let day = self.day;
        (self.st_mut().stories.world).insert(chain.id.into(), day);
        if let Some((shock, percent)) = chain.market {
            self.story_market(shock, percent, region.as_deref());
        }
        for id in ids {
            let own = id == &self.player;
            if !self.concerned(content, id, chain, region.as_deref()) {
                if own {
                    self.event(id, false, format!("World news: {}.", chain.title));
                }
                continue;
            }
            let wait = self.roll(&format!("story:world:{}", id.0), 60) as u32;
            self.begin(
                id,
                chain,
                if own { wait / 6 } else { 10 + wait },
                region.clone(),
            );
        }
    }
    /// Whether a world story asks this government for an answer.
    fn concerned(
        &self,
        content: &Content,
        id: &CountryId,
        chain: &Chain,
        region: Option<&str>,
    ) -> bool {
        let Some((_, facts)) = world::CONCERNS.iter().find(|(c, _)| *c == chain.id) else {
            return true;
        };
        let minor = content.strategy.as_ref().and_then(|s| s.minor(&id.0));
        let home = minor.map_or_else(|| home_region(&id.0), |m| m.region.as_str());
        // Only a story with a place on its card happens in one region.
        let placed = chain.steps.iter().any(|s| s.text.contains("{place}"));
        (placed && region == Some(home)) || facts.iter().any(|f| self.story_fact(content, id, *f))
    }
    /// Carry out an answer and set the next chapter in motion.
    pub(super) fn story_answer(
        &mut self,
        content: &Content,
        id: &CountryId,
        event: &str,
        option: usize,
        lapsed: bool,
    ) {
        let Some((chain, step)) = read_key(event) else {
            return;
        };
        let Some(c) = step.choices.get(option) else {
            return;
        };
        let own = id == &self.player;
        let card = self.story_card(content, id, chain, step);
        let echo = own || chain.scope != Scope::World;
        let odds = c.gamble.map(|g| (g, self.story_chance(content, id, &g).0));
        let (influence, cash) = story_price(content, id, c);
        // An accepted order already paid its influence through the quote.
        if !own {
            self.nation_mut(id).influence -= influence * 100;
        }
        if cash.0 > 0 {
            self.strategy_spend(id, Account::Firms, cash.0, &card.title, false);
        }
        let mut told = self.fx_tags(content, id, c.sure);
        let mut won = true;
        let mut verdict = "";
        if let Some((g, percent)) = &odds {
            won = self.roll(&format!("{event}:{}", id.0), 100) < *percent;
            told.extend(self.fx_tags(content, id, if won { g.good } else { g.bad }));
            verdict = if won {
                "It worked. "
            } else {
                "It went wrong. "
            };
        }
        self.apply_story(content, id, c.sure, &card.title, echo);
        if let Some((g, _)) = &odds {
            let list = if won { g.good } else { g.bad };
            self.apply_story(content, id, list, &card.title, echo);
        }
        self.bubble_answer(id, (chain.id, step.id), option, won);
        let day = self.day;
        let next = if won { c.next } else { c.other };
        let wait = next.map_or(0, |(_, from, to)| {
            from + self.roll(&format!("{event}:{}:wait", id.0), (to - from) as i32 + 1) as u32
        });
        let l = self.ledger_mut(id);
        if let Some(m) = c.mark {
            l.marks.insert(m.into(), day);
        }
        if let Some(at) = l.runs.iter().position(|r| r.chain == chain.id) {
            if let Some((step, ..)) = next {
                let r = &mut l.runs[at];
                r.step = step.into();
                r.chapter = r.chapter.saturating_add(1);
                r.due = CampaignDay::new(day.units() + wait);
            } else {
                l.runs.remove(at);
                l.ended.insert(chain.id.into(), day);
            }
        }
        let told: Vec<String> = told.into_iter().map(|t| t.text).collect();
        let told = if told.is_empty() {
            "no immediate change".to_string()
        } else {
            told.join(", ")
        };
        let silence = if lapsed {
            "no answer came, so your staff chose "
        } else {
            ""
        };
        self.event(
            id,
            own && odds.is_some(),
            format!(
                "{}: {silence}\"{}\". {verdict}({told})",
                card.title, c.label
            ),
        );
        if !own && next.is_none() && matches!(chain.scope, Scope::Nation(_)) {
            let news = format!("{}, {}: \"{}\".", name(content, id), card.title, c.label);
            self.world_news(&[], &news);
        }
    }
    /// The player's answer, or the consequences of silence.
    pub(in crate::strategy) fn resolve_story(
        &mut self,
        content: &Content,
        event: &str,
        option: usize,
        lapsed: bool,
    ) {
        let id = self.player.clone();
        let rule = rule_of(&self.polity_of(&id).regime);
        let option = if lapsed {
            read_key(event)
                .and_then(|(_, s)| s.silence(rule))
                .unwrap_or(0)
        } else {
            option
        };
        self.story_answer(content, &id, event, option, lapsed);
    }

    // ---- Governments run by the computer ---------------------------------------------

    fn story_purse(&self, id: &CountryId) -> (i32, i64) {
        (
            self.nation(id).influence / 100,
            self.countries[id].available_cash().0,
        )
    }
    fn ai_story(&mut self, content: &Content, id: &CountryId, chain: &str, step: &str) {
        let key = card_key(chain, step);
        let Some((_, step)) = read_key(&key) else {
            return;
        };
        let rule = rule_of(&self.polity_of(id).regime);
        let eye = self.story_eye(content, id);
        let (influence, cash) = self.story_purse(id);
        let choice = (step.choices.iter().enumerate())
            .filter(|(_, c)| {
                let price = story_price(content, id, c);
                c.rule & rule != 0 && price.0 <= influence && price.1.0 <= cash.max(0)
            })
            .max_by_key(|(i, c)| {
                let odds = c.gamble.map(|g| self.story_chance(content, id, &g).0);
                let whim = self.roll(&format!("{key}:{}:{i}", id.0), 12);
                (eye.answer(c, odds) + whim, *i)
            })
            .map(|(i, _)| i);
        self.story_answer(content, id, &key, choice.unwrap_or(0), false);
    }
    /// How a government answers an event of the pack: by its character, not by lot.
    pub(in crate::strategy) fn ai_event_option(
        &self,
        content: &Content,
        id: &CountryId,
        event: &StrategyEvent,
    ) -> usize {
        let eye = self.story_eye(content, id);
        let (influence, cash) = self.story_purse(id);
        (event.options.iter().enumerate())
            .filter(|(_, o)| {
                o.effects.iter().all(|e| match e.kind {
                    EffectKind::Cash => -bps(content, id, e.amount) <= cash.max(0),
                    EffectKind::Influence => -e.amount <= influence,
                    _ => true,
                })
            })
            .max_by_key(|(i, o)| {
                let whim = self.roll(&format!("event:{}:{}:{i}", event.id, id.0), 12);
                (eye.effects(&o.effects) + whim, *i)
            })
            .map_or(0, |(i, _)| i)
    }
    /// Occasional events of the pack that could happen to this government now.
    fn occasions<'a>(
        &self,
        content: &'a Content,
        id: &CountryId,
        met: &BTreeMap<String, CampaignDay>,
    ) -> Vec<&'a StrategyEvent> {
        let rules = content.strategy.as_ref().expect("strategy rules");
        let c = &self.countries[id];
        let today = self.day.units();
        (rules.events.iter())
            .filter(|e| {
                let t = &e.trigger;
                t.every.is_some_and(|every| {
                    met.get(&e.id)
                        .is_none_or(|d| today - d.units() >= every * OCCASION_REST)
                }) && t.max_approval.is_none_or(|v| c.approval <= v)
                    && t.min_approval.is_none_or(|v| c.approval >= v)
                    && t.max_energy.is_none_or(|v| c.energy_capacity <= v)
                    && t.min_tension.is_none_or(|v| self.st().tension >= v)
                    && self.occasion_fits(content, id, &e.id)
            })
            .collect()
    }
    /// An occasional event for the player, when no story is waiting to be told.
    pub(in crate::strategy) fn player_occasion(&self, content: &Content) -> Option<StrategyEvent> {
        let soon = self.day.units() + OCCASION_WAIT;
        let waiting = self
            .ledger(&self.player)
            .is_some_and(|l| l.runs.iter().any(|r| r.due.units() <= soon));
        if waiting || !self.card_room() || self.roll("event:chance", 100) >= OCCASION_CHANCE {
            return None;
        }
        let list = self.occasions(content, &self.player, &self.st().event_history);
        // Something new comes before something seen.
        let fresh: Vec<_> = (list.iter())
            .filter(|e| !self.st().event_history.contains_key(&e.id))
            .copied()
            .collect();
        let list = if fresh.is_empty() { list } else { fresh };
        // What this kind of country is told in its own words comes before what fits anybody.
        let weights = list.iter().map(|e| {
            self.occasion_closeness(content, &self.player, &e.id) * self.taste(&self.player, &e.id)
        });
        let weights: Vec<i32> = weights.collect();
        let mut at = self.roll("event:pick", weights.iter().sum());
        let found = (list.iter().zip(weights)).find(|(_, w)| {
            at -= w;
            at < 0
        });
        found.map(|(e, _)| (*e).clone())
    }
    fn ai_occasion(&mut self, content: &Content, id: &CountryId) {
        let key = format!("event:{}", id.0);
        if self.roll(&key, 100) >= 10 {
            return;
        }
        let met = self.ledger(id).map(|l| l.met.clone()).unwrap_or_default();
        let mut list = self.occasions(content, id, &met);
        // What another government met within the year is not told again next door.
        list.retain(|e| {
            let others = (self.st().stories.nations.iter())
                .filter(|(n, _)| *n != id)
                .filter_map(|(_, l)| l.met.get(&e.id));
            let lately = others.filter(|d| self.day.units() - d.units() < YEAR);
            lately.count() * STORY_SPREAD < self.countries.len()
        });
        if list.is_empty() {
            return;
        }
        let event = list[self.roll(&format!("{key}:pick"), list.len() as i32) as usize];
        let answer = self.ai_event_option(content, id, event);
        let option = &event.options[answer];
        let title = self.occasion_words(content, id, event).0;
        self.apply_effects(content, id, &option.effects, &title);
        let day = self.day;
        self.ledger_mut(id).met.insert(event.id.clone(), day);
        self.event(
            id,
            false,
            format!("{title}: \"{}\".", answer_words(event, answer).0),
        );
    }
}
