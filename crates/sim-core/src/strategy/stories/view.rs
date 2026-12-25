//! What a decision card says: the same card for the pack's events and for stories.
use super::super::views::{bps, name};
pub use super::effects::StoryTag;
use super::effects::{effect_tag, story_price};
use super::*;

/// A wager inside an answer, with its chance and the reasons for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryOdds {
    pub percent: i32,
    pub good: Vec<StoryTag>,
    pub bad: Vec<StoryTag>,
    /// "45% to begin with", "+6 the administration can deliver", ...
    pub reasons: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryOption {
    /// What `ResolveDecision` expects.
    pub index: usize,
    pub label: String,
    pub text: String,
    /// Price and certain consequences.
    pub tags: Vec<StoryTag>,
    pub odds: Option<StoryOdds>,
    /// What happens if nobody answers in time.
    pub silent: bool,
    /// The matter comes back later.
    pub returns: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryCard {
    pub title: String,
    /// The story and how far it has come; empty for a single occasion.
    pub caption: String,
    pub icon: String,
    pub text: String,
    pub options: Vec<StoryOption>,
}
impl StoryOption {
    /// One paragraph for text interfaces: price, effects, chance and reasons.
    pub fn summary(&self) -> String {
        let list = |tags: &[StoryTag]| {
            let texts: Vec<&str> = tags.iter().map(|t| t.text.as_str()).collect();
            if texts.is_empty() {
                "nothing changes".to_string()
            } else {
                texts.join(", ")
            }
        };
        let mut parts = vec![];
        if !self.tags.is_empty() || self.odds.is_none() {
            parts.push(list(&self.tags));
        }
        if let Some(o) = &self.odds {
            parts.push(format!(
                "{}% chance: {}; {}% chance: {}. Why: {}",
                o.percent,
                list(&o.good),
                100 - o.percent,
                list(&o.bad),
                o.reasons.join(", ")
            ));
        }
        parts.join("; ")
    }
}
impl World {
    /// The card for one open decision, whichever table it was written in.
    pub fn decision_card(&self, content: &Content, d: &PendingDecision) -> Option<StoryCard> {
        self.strategy.as_ref()?;
        if let Some(card) = self.shock_card(content, &d.event) {
            return Some(card);
        }
        if let Some((chain, step)) = read_key(&d.event) {
            return Some(self.story_card(content, &self.player, chain, step));
        }
        let event = content.strategy.as_ref()?.event(&d.event)?;
        let options = event.options.iter().enumerate();
        let (title, text) = self.occasion_words(content, &self.player, event);
        Some(StoryCard {
            title,
            caption: String::new(),
            icon: event.icon.clone(),
            text,
            options: options
                .map(|(index, o)| StoryOption {
                    index,
                    label: answer_words(event, index).0.into(),
                    text: answer_words(event, index).1.into(),
                    tags: (o.effects.iter())
                        .filter(|e| e.amount != 0)
                        .map(|e| effect_tag(content, &self.player, e))
                        .collect(),
                    odds: None,
                    silent: index == 0,
                    returns: false,
                })
                .collect(),
        })
    }
    pub(super) fn story_card(
        &self,
        content: &Content,
        id: &CountryId,
        chain: &Chain,
        step: &Step,
    ) -> StoryCard {
        let run = self
            .ledger(id)
            .and_then(|l| l.runs.iter().find(|r| r.chain == chain.id));
        let rule = rule_of(&self.polity_of(id).regime);
        let mut text = self.story_words(content, id, run, step.text);
        for (fact, line) in step.echoes {
            if self.story_fact(content, id, *fact) {
                text.push(' ');
                text.push_str(&self.story_words(content, id, run, line));
            }
        }
        let silent = step.silence(rule);
        let chapter = run.map_or(0, |r| r.chapter);
        StoryCard {
            title: self.story_words(content, id, run, step.title),
            caption: if chapter == 0 {
                chain.title.into()
            } else {
                format!("{}, part {}", chain.title, chapter + 1)
            },
            icon: step.icon.into(),
            text,
            options: (step.choices.iter().enumerate())
                .filter(|(_, c)| c.rule & rule != 0)
                .map(|(index, c)| StoryOption {
                    index,
                    label: c.label.into(),
                    text: self.story_words(content, id, run, c.text),
                    tags: (self.story_tags(content, id, c).into_iter())
                        .chain(self.bubble_tag(chain.id, step.id, index))
                        .collect(),
                    odds: self.story_odds(content, id, c),
                    silent: silent == Some(index),
                    returns: c.next.is_some() || c.other.is_some(),
                })
                .collect(),
        }
    }
    fn story_words(
        &self,
        content: &Content,
        id: &CountryId,
        run: Option<&StoryRun>,
        text: &str,
    ) -> String {
        if !text.contains('{') {
            return text.into();
        }
        let place = run
            .and_then(|r| r.region.as_ref())
            .and_then(|r| content.strategy.as_ref()?.regions.get(r).cloned())
            .map_or_else(
                || "a distant region".into(),
                |r: String| match r.as_str() {
                    "Middle East" | "Caribbean" => format!("the {r}"),
                    _ => r,
                },
            );
        with_articles(
            &text
                .replace("{place}", &place)
                .replace("{country}", &name(content, id)),
        )
    }
    /// Price first, then everything that is certain.
    fn story_tags(&self, content: &Content, id: &CountryId, c: &Choice) -> Vec<StoryTag> {
        let mut tags = vec![];
        if c.influence != 0 {
            tags.push(effects::plain_tag(
                content,
                id,
                EffectKind::Influence,
                -c.influence,
            ));
        }
        if c.cash != 0 {
            tags.push(effects::plain_tag(content, id, EffectKind::Cash, -c.cash));
        }
        tags.extend(self.fx_tags(content, id, c.sure));
        tags
    }
    pub(super) fn fx_tags(&self, content: &Content, id: &CountryId, list: &[Fx]) -> Vec<StoryTag> {
        let mut tags: Vec<StoryTag> = vec![];
        for tag in list.iter().filter_map(|f| f.tag(self, content, id)) {
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        tags
    }
    fn story_odds(&self, content: &Content, id: &CountryId, c: &Choice) -> Option<StoryOdds> {
        let g = c.gamble.as_ref()?;
        let (percent, reasons) = self.story_chance(content, id, g);
        Some(StoryOdds {
            percent,
            good: self.fx_tags(content, id, g.good),
            bad: self.fx_tags(content, id, g.bad),
            reasons,
        })
    }
    /// The chance of a gamble and where it comes from.
    pub(super) fn story_chance(
        &self,
        content: &Content,
        id: &CountryId,
        g: &Gamble,
    ) -> (i32, Vec<String>) {
        let p = self.polity_of(id);
        let c = &self.countries[id];
        let closed = !p.regime.competitive();
        let (shift, why) = match g.lean {
            Lean::Home => ((p.legitimacy - 50) / 3, "the government's legitimacy"),
            Lean::Desk => (
                (c.administration - 60) / 3,
                "the skill of the administration",
            ),
            Lean::Abroad => ((self.nation(id).prestige - 40) / 4, "your prestige abroad"),
            Lean::Force => (
                (self.nation(id).readiness - 45) / 3,
                "how ready the forces are",
            ),
            Lean::Circle if closed => ((p.loyalty - 50) / 3, "loyalty in the inner circle"),
            Lean::Circle => ((c.approval - 50) / 3, "your approval"),
            Lean::Luck => (0, ""),
        };
        let shift = shift.clamp(-15, 15);
        let sign = |v: i32| {
            if v < 0 {
                format!("−{}%", -v)
            } else {
                format!("+{v}%")
            }
        };
        let mut total = g.percent + shift;
        let mut reasons = vec![format!("{}% to begin with", g.percent)];
        if shift != 0 {
            reasons.push(format!("{} from {why}", sign(shift)));
        }
        for (fact, by, why) in g.swings {
            if self.story_fact(content, id, *fact) {
                total += by;
                reasons.push(format!("{} because {why}", sign(*by)));
            }
        }
        (total.clamp(5, 95), reasons)
    }
    pub(super) fn story_fact(&self, content: &Content, id: &CountryId, fact: If) -> bool {
        let state = self.st();
        let p = self.polity_of(id);
        let marks = |m: &str| self.ledger(id).is_some_and(|l| l.marks.contains_key(m));
        let other = |code: &str| CountryId(code.into());
        let heat = |at: FlashpointId| state.statecraft.flashpoint(at).map_or(0, |f| f.heat);
        let price = |g: Good| state.industry.prices[g.index()] / 100;
        match fact {
            If::Did(m) => marks(m),
            If::Over(g, v) => self.story_gauge(content, id, g) >= v,
            If::Under(g, v) => self.story_gauge(content, id, g) < v,
            If::Likes(c, v) => state.opinion(id, &other(c)) >= v,
            If::Dislikes(c, v) => state.opinion(id, &other(c)) <= -v,
            If::Hot(at, v) => heat(at) >= v,
            If::Cool(at, v) => heat(at) < v,
            If::Dear(g, v) => price(g) >= v,
            If::Cheap(g, v) => price(g) <= v,
            If::Makes(g, v) => state.industry.nations[id].levels[g.index()] >= v,
            If::Happy(k, v) => p.group(k).mood >= v,
            If::Ruled(rule) => rule_of(&p.regime) & rule != 0,
            If::Peace => state.wars_of(id).next().is_none(),
            If::Sanctioned => state.trade.sanctions.iter().any(|c| &c.target == id),
            If::Lives(law) => p.statutes().any(|s| s == law),
            If::Opening => self.overhaul_direction(id) > 0,
            If::Closing => self.overhaul_direction(id) < 0,
            If::Throne => self.crown(id).is_some(),
            If::Among(codes) => codes.contains(&id.0.as_str()),
            If::Not(codes) => !codes.contains(&id.0.as_str()),
            If::No(other) => !self.story_fact(content, id, *other),
            If::Either(facts) => facts.iter().any(|f| self.story_fact(content, id, *f)),
            If::Faithful(family, percent) => {
                let family = match family {
                    Family::Islam => "islam",
                    Family::Christian => "christian",
                };
                let summary = self.population_of(&id.0);
                let count: i64 = (summary.faiths.iter())
                    .filter(|(f, _)| f.profile().family == family)
                    .map(|(_, n)| n)
                    .sum();
                count * 100 >= i64::from(percent) * summary.people.max(1)
            }
            If::NoVote => self.basic_law(id).is_some_and(|b| b.interim.is_some()),
        }
    }
    fn story_gauge(&self, content: &Content, id: &CountryId, gauge: Gauge) -> i32 {
        let state = self.st();
        let p = self.polity_of(id);
        let c = &self.countries[id];
        let n = self.nation(id);
        let share = |v: i64| (v * 100 / bps(content, id, 10_000).max(1)) as i32;
        match gauge {
            Gauge::Approval => c.approval,
            Gauge::Legitimacy => p.legitimacy,
            Gauge::Unrest => p.unrest,
            Gauge::Debt => share(c.debt.0),
            Gauge::Administration => c.administration,
            Gauge::Prestige => n.prestige,
            Gauge::Energy => c.energy_capacity,
            Gauge::Food => c.food_capacity,
            Gauge::Tension => state.tension,
            Gauge::Course => {
                let told = self.ledger(id).map_or(0, |l| l.ended.len());
                i32::try_from((n.completed.len() + told) / 3).unwrap_or(i32::MAX)
            }
            Gauge::Office => {
                ((self.day.units() - p.office_since.units().min(self.day.units())) / 365) as i32
            }
            Gauge::Wealth => content.country(id).map_or(0, |d| {
                let heads = i64::try_from(d.population.0).unwrap_or(i64::MAX).max(1);
                i32::try_from(d.gdp.units() * 1_000_000 / heads).unwrap_or(i32::MAX)
            }),
            Gauge::People => {
                i32::try_from(self.population_of(&id.0).people / 1_000_000).unwrap_or(i32::MAX)
            }
            Gauge::Towns => self.population_of(&id.0).towns / 10,
            Gauge::Peoples => {
                let summary = self.population_of(&id.0);
                let large = |(_, n): &&(PeopleId, i64)| n * 20 >= summary.people;
                summary.peoples.iter().filter(large).count() as i32
            }
            Gauge::Navy => n.navy,
            Gauge::Science => state.industry.nations[id].research.known().count() as i32,
        }
    }
    /// The bill and the visible consequences of one answer of a story.
    pub(in crate::strategy) fn story_quote(
        &self,
        content: &Content,
        actor: &CountryId,
        event: &str,
        option: usize,
        q: &mut Quote,
    ) -> Result<(), String> {
        let (chain, step) = read_key(event).ok_or("Unknown option.")?;
        let card = self.story_card(content, actor, chain, step);
        let shown = (card.options.iter())
            .find(|o| o.index == option)
            .ok_or("Your system of rule does not offer this answer.")?;
        (q.influence, q.cash) = story_price(content, actor, &step.choices[option]);
        q.lines.extend(shown.tags.iter().map(|t| t.text.clone()));
        if let Some(o) = &shown.odds {
            let side = |p: i32, tags: &[StoryTag]| {
                let texts: Vec<&str> = tags.iter().map(|t| t.text.as_str()).collect();
                format!("{p}% chance: {}", texts.join(", "))
            };
            q.lines.push(side(o.percent, &o.good));
            q.lines.push(side(100 - o.percent, &o.bad));
        }
        Ok(())
    }
}
