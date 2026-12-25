//! Changing government in the middle of a campaign.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn take(world: &mut World, content: &Content, code: &str) -> Result<(), String> {
    let action = StrategyAction::TakeOver { country: id(code) };
    world.issue(content, Action::Strategy { action })
}

#[test]
fn a_campaign_that_changes_hands_stays_valid_and_replays() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("GBR"), 4711).unwrap();
    let codes: Vec<String> = world.countries.keys().map(|c| c.0.clone()).collect();
    // Long enough at each desk for letters, stories and incidents to pile up on it.
    for (at, code) in codes.iter().filter(|c| *c != "GBR").enumerate() {
        world
            .advance(&content, DaySpan::new(47 + at as u32 * 5 % 40))
            .unwrap();
        take(&mut world, &content, code).unwrap_or_else(|e| panic!("{code}: {e}"));
        assert_eq!(world.player.0, *code);
        let desk = world.strategy.as_ref().unwrap();
        assert!(desk.decisions.is_empty() && desk.proposals.is_empty());
        world
            .validate(&content)
            .unwrap_or_else(|e| panic!("{code}: {e}"));
    }
    world.advance(&content, DaySpan::new(60)).unwrap();
    world.validate(&content).unwrap();
    assert_eq!(world.opening_player().0, "GBR");
    let bytes = persistence::encode(&world, &content).unwrap();
    let stored = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(stored.hash(), world.hash());
    let again = persistence::replay(&world, &content).unwrap();
    assert_eq!(again.hash(), world.hash());
}

#[test]
fn the_old_government_acts_for_itself_and_the_new_one_waits_for_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("DEU"), 9).unwrap();
    world.advance(&content, DaySpan::new(100)).unwrap();
    let before = world.clone();
    take(&mut world, &content, "FRA").unwrap();
    // Letters still on the desk are settled by the staff left behind, who may pay
    // for it. Nothing else changes on the day itself.
    let open = before.strategy.as_ref().unwrap().decisions.len();
    let settled = world
        .events
        .iter()
        .filter(|e| e.day == world.day && e.text.contains("no answer came"))
        .count();
    assert_eq!(settled, open);
    assert!(world.strategy.as_ref().unwrap().decisions.is_empty());
    for (code, country) in &before.countries {
        if open > 0 && code.0 == "DEU" {
            continue;
        }
        let now = &world.countries[code];
        assert_eq!(
            (country.available_cash(), country.debt),
            (now.available_cash(), now.debt),
            "{code:?}"
        );
    }
    let given = world.journal.len();
    world.advance(&content, DaySpan::new(400)).unwrap();
    let later = &world.journal[given..];
    assert!(later.iter().all(|e| e.ai && e.command.issuer != id("FRA")));
    assert!(later.iter().any(|e| e.command.issuer == id("DEU")));
    assert!(
        take(&mut world, &content, "FRA")
            .unwrap_err()
            .contains("already lead")
    );
    assert!(take(&mut world, &content, "XXX").is_err());
    let order = StrategyAction::TakeOver { country: id("CHN") };
    assert!(world.strategy_quote(&content, &id("USA"), &order).is_err());
}
