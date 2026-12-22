use sim_core::*;

fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
    (content, world)
}

#[test]
fn campaign_opens_with_strategic_state_and_advances() {
    let (content, mut world) = campaign("GBR");
    assert_eq!(world.strategy.as_ref().unwrap().nations.len(), 15);
    world.advance(&content, DaySpan::new(3)).unwrap();
    world.validate(&content).unwrap();
    let bytes = persistence::encode(&world, &content).unwrap();
    assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
}
