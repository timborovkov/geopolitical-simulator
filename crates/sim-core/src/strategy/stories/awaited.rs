//! Occasions that governments had already agreed to prepare on 1 January 2000: a summit of
//! the United Nations, the cash of a currency union and the games in Athens.
//!
//! The pack gives each of them a day, which only the texts of old releases still follow.
//! In the campaign they come when the preparations are complete, and the state of the
//! world decides how fast these go: a tense, poor or fighting world is late or never ready.
use super::*;

/// Preparation, in points, that each occasion needs. A month in good conditions adds two
/// or three. Authored values.
const AWAITED: [(&str, u32); 3] = [
    ("millennium_summit", 16),
    ("euro_cash", 60),
    ("athens", 130),
];
const AWAITED_CALM: i32 = 45;
const AWAITED_TENSE: i32 = 65;
const GAMES_HOST: &str = "GRC";

impl World {
    /// Whether what the occasion is about still exists.
    pub fn awaited_event_holds(&self, event: &str) -> bool {
        if self.strategy.is_none() {
            return false;
        }
        match event {
            "euro_cash" => (self.finance_state()).is_some_and(|f| f.currency_union.is_some()),
            "athens" => self.holder_of(GAMES_HOST).is_none(),
            _ => true,
        }
    }
    /// Points a month of preparation adds, before luck; `None` while the work rests.
    fn awaited_pace(&self, event: &str) -> Option<u32> {
        if !self.awaited_event_holds(event) {
            return None;
        }
        let state = self.st();
        match event {
            "millennium_summit" => match state.tension {
                t if t < AWAITED_CALM => Some(2),
                t if t < AWAITED_TENSE => Some(1),
                _ => None,
            },
            "euro_cash" => match self.st().finance.panic {
                p if p < 40 => Some(2),
                p if p < 70 => Some(1),
                _ => None,
            },
            "athens" => {
                let host = CountryId(GAMES_HOST.into());
                if !state.nations.contains_key(&host) {
                    return Some(2);
                }
                if self.story_trouble(&host) {
                    return None;
                }
                Some(1 + u32::from(self.countries[&host].available_cash().0 > 0))
            }
            _ => None,
        }
    }
    /// Once a month: preparations go on, and an occasion that is ready takes place as soon
    /// as the player's desk has room for it.
    pub(in crate::strategy) fn awaited_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for (event, needed) in AWAITED {
            if self.st().event_history.contains_key(event) {
                continue;
            }
            let Some(pace) = self.awaited_pace(event) else {
                continue;
            };
            let more = pace + self.roll(&format!("awaited:{event}"), 2) as u32;
            let done = self
                .st_mut()
                .stories
                .awaited
                .entry(event.into())
                .or_default();
            *done = (*done + more).min(needed);
            if *done < needed || !self.card_room() {
                continue;
            }
            let rules = content.strategy.as_ref().expect("strategy rules");
            let Some(event) = rules.event(event) else {
                continue;
            };
            self.open_decision(content, event);
            self.awaited_elsewhere(content, ids, event);
        }
    }
    fn awaited_elsewhere(&mut self, content: &Content, ids: &[CountryId], event: &StrategyEvent) {
        for id in ids {
            if id == &self.player {
                continue;
            }
            let answer = self.ai_event_option(content, id, event);
            // World tension follows the player's answer, not an echo from every capital.
            let effects: Vec<Effect> = (event.options[answer].effects.iter())
                .filter(|e| e.kind != EffectKind::Tension)
                .cloned()
                .collect();
            let title = self.occasion_words(content, id, event).0;
            self.apply_effects(content, id, &effects, &title);
            let label = answer_words(event, answer).0;
            self.event(id, false, format!("{title}: \"{label}\"."));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Months until each occasion is ready in a world whose state is held as it is.
    fn months(seed: u64, change: impl Fn(&mut World)) -> Vec<Option<u32>> {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, CountryId("ZAF".into()), seed).unwrap();
        change(&mut world);
        (AWAITED.iter())
            .map(|(event, needed)| {
                let mut done = 0;
                (1..=120).find(|month| {
                    world.day = CampaignDay::new(month * 30 + 2);
                    done += world.awaited_pace(event).map_or(0, |pace| {
                        pace + world.roll(&format!("awaited:{event}"), 2) as u32
                    });
                    done >= *needed
                })
            })
            .collect()
    }

    #[test]
    fn preparations_follow_the_world_and_not_the_calendar() {
        let runs: BTreeSet<_> = (0..12).map(|seed| months(seed, |_| {})).collect();
        assert!(runs.len() > 6, "{runs:?}");
        for run in &runs {
            assert!((5..=9).contains(&run[0].unwrap()), "{run:?}");
            assert!((20..=32).contains(&run[1].unwrap()), "{run:?}");
            assert!((40..=90).contains(&run[2].unwrap()), "{run:?}");
        }
        let tense = months(1, |w| w.strategy.as_mut().unwrap().tension = 90);
        assert_eq!(tense[0], None);
        let calm = months(1, |_| {});
        let tenser = months(1, |w| w.strategy.as_mut().unwrap().tension = 55);
        assert!(tenser[0] > calm[0]);
        let no_union = months(1, |w| {
            w.strategy.as_mut().unwrap().finance.currency_union = None;
        });
        assert_eq!(no_union[1], None);
    }
    /// The pack still carries these days for old releases; nothing else in it has one.
    #[test]
    fn every_event_with_a_day_is_awaited() {
        let content = Content::grand_strategy_world().unwrap();
        let dated: BTreeSet<_> = (content.strategy.as_ref().unwrap().events.iter())
            .filter(|e| e.trigger.day.is_some())
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(dated, AWAITED.iter().map(|(e, _)| *e).collect());
    }
}
