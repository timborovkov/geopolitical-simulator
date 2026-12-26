//! Stories in a running campaign: pace, causes, choices, saves and replay.
use sim_core::*;
use std::collections::{BTreeMap, BTreeSet};

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn state(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn answer(decision: u64, option: usize) -> StrategyAction {
    StrategyAction::ResolveDecision { decision, option }
}
fn story(event: &str) -> Option<(&str, &str)> {
    event.strip_prefix("story:")?.split_once(':')
}
/// Plays on until a card lies on the desk.
fn await_card(world: &mut World, content: &Content, days: u32) {
    let quiet = |w: &World| state(w).decisions.is_empty();
    let days = DaySpan::new(days.min(3660));
    world.advance_while(content, days, quiet).unwrap();
}
/// Answers every open card with something the government can afford, by turns.
fn settle(world: &mut World, content: &Content) -> Vec<PendingDecision> {
    let open = state(world).decisions.clone();
    for d in &open {
        let card = world
            .decision_card(content, d)
            .expect("a card for every decision");
        assert!((2..=4).contains(&card.options.len()), "{}", d.event);
        let legal: Vec<_> = (card.options.iter())
            .filter(|o| {
                world
                    .strategy_quote(content, &world.player, &answer(d.id, o.index))
                    .is_ok()
            })
            .collect();
        assert!(!legal.is_empty(), "{}: nothing affordable", d.event);
        let pick = legal[(d.id as usize / 7) % legal.len()].index;
        let action = answer(d.id, pick);
        world.issue(content, Action::Strategy { action }).unwrap();
    }
    open
}

#[test]
fn thirty_years_of_cards_keep_their_pace_and_their_variety() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("CUB"), 2000).unwrap();
    let mut days: Vec<u32> = vec![];
    let mut last: BTreeMap<String, u32> = BTreeMap::new();
    let mut decades: [BTreeSet<String>; 3] = Default::default();
    let mut saved = false;
    while world.day.units() < 30 * 365 {
        let left = 30 * 365 - world.day.units();
        await_card(&mut world, &content, left);
        if state(&world).decisions.is_empty() {
            continue;
        }
        // Once, in the middle of a story, the campaign is saved, loaded and compared.
        let middle = (state(&world).stories.nations[&world.player].runs.iter())
            .any(|r| r.chapter > 0 && state(&world).decisions[0].event.contains(&r.chain));
        if middle && !saved {
            saved = true;
            let bytes = persistence::encode(&world, &content).unwrap();
            let mut copy = persistence::decode(&bytes, &content).unwrap();
            assert_eq!(copy, world);
            let mut original = world.clone();
            for w in [&mut copy, &mut original] {
                settle(w, &content);
                w.advance(&content, DaySpan::new(40)).unwrap();
            }
            assert_eq!(copy.hash(), original.hash());
        }
        for d in settle(&mut world, &content) {
            let day = d.day.units();
            if let Some(gap) = days.last().map(|x| day - x) {
                // Dated occasions of the pack may fall close to another card.
                assert!(
                    gap >= STORY_GAP || story(&d.event).is_none(),
                    "{}: {gap}",
                    d.event
                );
            }
            days.push(day);
            if let Some(before) = last.insert(d.event.clone(), day) {
                assert!(
                    day - before >= 5 * 365,
                    "{} after {} days",
                    d.event,
                    day - before
                );
            }
            decades[(day / 3650).min(2) as usize].insert(d.event);
        }
    }
    world.validate(&content).unwrap();
    assert!(saved, "no story had a second chapter");
    for (i, from) in days.iter().enumerate() {
        let year = days[i..].iter().take_while(|d| **d < from + 365).count();
        // Four, and a dated occasion of the first years on top.
        assert!(
            year <= STORY_YEARLY + 1,
            "{year} cards in the year after day {from}"
        );
    }
    for (i, d) in decades.iter().enumerate() {
        assert!(
            d.len() >= 15,
            "decade {}: {} different cards",
            i + 1,
            d.len()
        );
    }
    let all: BTreeSet<_> = decades.iter().flatten().collect();
    assert!(
        all.len() >= 60,
        "{} different cards in thirty years",
        all.len()
    );
}

#[test]
fn computer_governments_live_through_stories_and_campaigns_differ() {
    let content = Content::grand_strategy_bundled().unwrap();
    let told = |seed: u64| {
        let mut world = World::new(&content, id("DEU"), seed).unwrap();
        world.advance(&content, DaySpan::new(1100)).unwrap();
        world.validate(&content).unwrap();
        state(&world).stories.clone()
    };
    let (a, b) = (told(1), told(2));
    let begun = |s: &StoryState| -> BTreeSet<(CountryId, String, CampaignDay)> {
        (s.nations.iter())
            .flat_map(|(c, l)| {
                let runs = l.runs.iter().map(|r| (c.clone(), r.chain.clone(), r.since));
                runs.collect::<Vec<_>>()
            })
            .collect()
    };
    assert!(begun(&a).len() >= 10, "{}", begun(&a).len());
    let (first, second) = (begun(&a), begun(&b));
    let same: Vec<_> = first.intersection(&second).collect();
    // Each government has one day a month on which a story may begin, and few stories to
    // choose from, so with eighteen of them one or two pairs fall together by chance.
    let all = first.len();
    assert!(
        same.len() * 8 <= all,
        "{} of {all} began on the same day twice: {same:?}",
        same.len()
    );
    let answered = |s: &StoryState| s.nations.values().filter(|l| !l.marks.is_empty()).count();
    assert!(answered(&a) >= 5, "{}", answered(&a));
    // Governments of different character do not all answer alike.
    let events: BTreeSet<_> = a.nations.values().flat_map(|l| l.met.keys()).collect();
    assert!(events.len() >= 5, "{events:?}");
}

#[test]
fn silence_has_an_answer_and_a_story_replays_exactly() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("IND"), 7).unwrap();
    let open = loop {
        await_card(&mut world, &content, 1500);
        let first = state(&world).decisions.first().cloned();
        match first {
            Some(d) if story(&d.event).is_some() => break d,
            Some(_) => drop(settle(&mut world, &content)),
            None => assert!(world.day.units() < 1500, "no story began in four years"),
        }
    };
    let card = world.decision_card(&content, &open).unwrap();
    let silent = card.options.iter().find(|o| o.silent).unwrap();
    // The answer that comes of itself never costs money or influence.
    let order = answer(open.id, silent.index);
    let quote = world
        .strategy_quote(&content, &world.player, &order)
        .unwrap();
    assert_eq!((quote.influence, quote.cash), (0, Money(0)));
    assert!(card.options.iter().all(|o| !o.summary().is_empty()));
    // An answer the system of rule does not offer changes nothing.
    let before = world.hash();
    let bad = answer(open.id, 9);
    assert!(
        world
            .issue(&content, Action::Strategy { action: bad })
            .is_err()
    );
    assert_eq!(world.hash(), before);
    let chain = story(&open.event).unwrap().0.to_string();
    let wait = open.expires.units() - world.day.units() + 1;
    world.advance(&content, DaySpan::new(wait)).unwrap();
    assert!(state(&world).decisions.iter().all(|d| d.id != open.id));
    let ledger = &state(&world).stories.nations[&world.player];
    let moved = ledger.ended.contains_key(&chain)
        || ledger
            .runs
            .iter()
            .any(|r| r.chain == chain && r.chapter == 1);
    assert!(moved, "{chain} is stuck");
    assert_eq!(persistence::replay(&world, &content).unwrap(), world);
}

#[test]
fn campaigns_without_the_strategy_layer_have_no_stories() {
    let content = Content::bundled().unwrap();
    let mut world = World::new(&content, id("USA"), 1).unwrap();
    world.advance(&content, DaySpan::new(40)).unwrap();
    assert!(world.strategy.is_none());
    let card = PendingDecision {
        id: 1,
        event: "story:gbr_rail:cracks".into(),
        day: world.day,
        expires: world.day,
    };
    assert!(world.decision_card(&content, &card).is_none());
}

#[test]
fn a_save_without_stories_still_loads() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("FRA"), 3).unwrap();
    let mut saved = serde_json::to_value(state(&world)).unwrap();
    assert!(saved.as_object_mut().unwrap().remove("stories").is_some());
    let old: StrategyState = serde_json::from_value(saved).unwrap();
    assert_eq!(old.stories, StoryState::default());
}

/// What an idle government is shown in ten years: the titles of the cards it answered.
fn ten_years(content: &Content, code: &str, seed: u64) -> BTreeSet<String> {
    let mut world = World::new(content, id(code), seed).unwrap();
    let mut titles = BTreeSet::new();
    while world.day.units() < 3650 {
        let left = 3650 - world.day.units();
        await_card(&mut world, content, left);
        for d in &state(&world).decisions {
            titles.insert(world.decision_card(content, d).unwrap().title);
        }
        settle(&mut world, content);
    }
    titles
}

/// Every country used to be told much the same stories. One campaign can draw many shared
/// cards by chance, so three are counted together.
#[test]
fn ten_years_read_differently_in_different_countries() {
    let content = Content::grand_strategy_bundled().unwrap();
    let codes = ["PAK", "SAU", "POL", "GBR"];
    let told = [2000, 2001, 2002].map(|seed| {
        std::thread::scope(|s| {
            let content = &content;
            codes
                .map(|c| s.spawn(move || ten_years(content, c, seed)))
                .map(|run| run.join().unwrap())
        })
    });
    for i in 0..codes.len() {
        for one in &told {
            assert!(one[i].len() >= 15, "{}: {:#?}", codes[i], one[i]);
        }
        for j in i + 1..codes.len() {
            let shared: Vec<Vec<_>> = (told.iter())
                .map(|one| one[i].intersection(&one[j]).collect())
                .collect();
            let least: usize = (told.iter())
                .map(|one| one[i].len().min(one[j].len()))
                .sum();
            assert!(
                shared.iter().map(Vec::len).sum::<usize>() * 2 < least,
                "{} and {}: {shared:#?}",
                codes[i],
                codes[j]
            );
        }
    }
}
