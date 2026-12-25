//! The campaign knows nothing that was decided after 1 January 2000.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn content() -> Content {
    Content::grand_strategy_bundled().unwrap()
}
fn advance(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
}
/// Day of the first vote for an office, as a date.
fn first_vote(world: &World, code: &str, office: ElectedOffice) -> Option<String> {
    let polity = world.politics_of(&id(code)).unwrap();
    let vote = polity
        .elections
        .calendar
        .iter()
        .find(|c| c.office == office)?;
    Some(date(vote.day))
}

#[test]
fn only_events_on_the_calendar_of_1999_have_a_day() {
    let content = content();
    let rules = content.strategy.as_ref().unwrap();
    let dated: Vec<_> = (rules.events.iter())
        .filter_map(|e| Some((e.id.as_str(), e.trigger.day?)))
        .collect();
    // A UN summit, a change of money and Olympic games: each agreed before 2000.
    assert_eq!(
        dated,
        [
            ("millennium_summit", 249),
            ("euro_cash", 731),
            ("athens", 1686)
        ]
    );
}

#[test]
fn texts_do_not_tell_the_future() {
    let content = content();
    let mut all = serde_json::to_string(&content.strategy).unwrap();
    all.push_str(&serde_json::to_string(&content.countries).unwrap());
    let world = World::new(&content, id("CAN"), 7).unwrap();
    all.push_str(&serde_json::to_string(&world).unwrap());
    for later in [
        "George W. Bush",
        "Twelve countries wake up",
        "September Attacks",
        "BRIC",
        "Shanghai Cooperation",
        "in 2001",
        "February 2001",
        "South Sudan",
        "North Macedonia",
        "Eswatini",
        "Cabo Verde",
    ] {
        assert!(!all.contains(later), "{later}");
    }
}

#[test]
fn euro_notes_need_a_currency_union() {
    let content = content();
    for dissolved in [false, true] {
        let mut world = World::new(&content, id("ZAF"), 11).unwrap();
        world.day = CampaignDay::new(730);
        if dissolved {
            let finance = &mut world.strategy.as_mut().unwrap().finance;
            finance.currency_unions.clear();
        }
        // Only the calendar matters here, so the day is reached directly.
        let fires = world.scheduled_event_holds("euro_cash");
        assert_eq!(fires, !dissolved);
    }
}

#[test]
fn elections_follow_the_law_of_1_january_2000() {
    let content = content();
    let world = World::new(&content, id("USA"), 3).unwrap();
    use ElectedOffice::*;
    for (code, office, day) in [
        ("USA", Presidency, "2000-11-07"),
        ("GBR", Lower, "2002-05-30"),
        ("JPN", Lower, "2000-10-15"),
        ("IND", Lower, "2004-10-03"),
        ("FRA", Presidency, "2002-05-05"),
        ("FRA", Lower, "2002-03-24"),
        ("ZAF", Lower, "2004-06-02"),
        ("CAN", Lower, "2002-06-02"),
        ("TUR", Lower, "2004-04-18"),
    ] {
        assert_eq!(
            first_vote(&world, code, office).as_deref(),
            Some(day),
            "{code}"
        );
    }
    // Pakistan's army has suspended parliament and set no date.
    assert_eq!(first_vote(&world, "PAK", Lower), None);
    assert_eq!(first_vote(&world, "PAK", Presidency), None);
}

/// Nothing is founded or renamed on a date: the same years give different worlds.
#[test]
fn new_organisations_depend_on_the_campaign() {
    let content = content();
    let mut outcomes = std::collections::BTreeSet::new();
    for seed in 0..6 {
        let mut world = World::new(&content, id("ZAF"), seed).unwrap();
        advance(&mut world, &content, 364);
        let names = |w: &World| -> Vec<String> {
            let orgs = &w.strategy.as_ref().unwrap().statecraft.orgs.list;
            orgs.iter().map(|o| o.name.clone()).collect()
        };
        assert!(names(&world).iter().any(|n| n == "Shanghai Five"));
        for _ in 0..4 {
            advance(&mut world, &content, 365);
        }
        world.validate(&content).unwrap();
        for o in &world.strategy.as_ref().unwrap().statecraft.orgs.list {
            if o.key == "large_states" {
                assert!(o.members.len() >= 3);
                assert!(o.members.iter().all(|m| m.code != "ZAF"));
            }
        }
        outcomes.insert(names(&world));
    }
    assert!(outcomes.len() > 1, "{outcomes:?}");
}
