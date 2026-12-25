//! Share and house prices as a player meets them: orders, saves and unattended years.
//! Policy against many seeds is tested next to the code in `stories/bubble_tests.rs`.
use sim_core::*;

fn campaign(code: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId(code.into()), seed).unwrap();
    (content, world)
}
fn rules(level: BankSupervision, levy: bool) -> StrategyAction {
    StrategyAction::Finance(FinanceOrder::Supervise { level, levy })
}

#[test]
fn bank_rules_have_a_price_and_rest_for_half_a_year() {
    let (content, mut world) = campaign("USA", 4);
    let me = world.player.clone();
    let before = world.price_bubbles(&me);
    assert_eq!(before.supervision, BankSupervision::Light);
    let same = rules(before.supervision, before.levy);
    let error = world.strategy_quote(&content, &me, &same).unwrap_err();
    assert!(error.contains("already in force"), "{error}");

    let strict = rules(BankSupervision::Strict, true);
    let quote = world.strategy_quote(&content, &me, &strict).unwrap();
    assert!(quote.influence > 0);
    assert!(quote.lines.iter().any(|l| l.contains("income")));
    let pull = |w: &World| -> i32 {
        let parts = w.bubble_parts(&me, BubbleKind::Shares);
        parts.iter().map(|(_, v)| v).sum()
    };
    let old = pull(&world);
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap()
        .influence = INFLUENCE_CAP;
    let action = Action::Strategy { action: strict };
    world.issue(&content, action).unwrap();
    world.validate(&content).unwrap();
    assert!(pull(&world) < old - 20);

    let back = rules(BankSupervision::Light, false);
    let error = world.strategy_quote(&content, &me, &back).unwrap_err();
    assert!(error.contains("still adapting"), "{error}");
}

#[test]
fn unattended_years_stay_valid_and_a_save_carries_the_bubbles() {
    let (content, mut world) = campaign("USA", 11);
    let mut warned = false;
    for _ in 0..16 {
        world.advance(&content, DaySpan::new(180)).unwrap();
        world.validate(&content).unwrap();
        let state = world.strategy.as_ref().unwrap();
        for id in state.nations.keys() {
            let r = world.price_bubbles(id);
            warned |= r.shares.warned || r.homes.warned;
            for kind in BubbleKind::ALL {
                assert!(world.bubble_risk(id, *kind) == 0 || r.of(*kind).heat >= BUBBLE_DANGER);
            }
        }
    }
    assert!(warned, "nobody was ever warned");
    let mut copy =
        persistence::decode(&persistence::encode(&world, &content).unwrap(), &content).unwrap();
    assert_eq!(copy.hash(), world.hash());
    for w in [&mut world, &mut copy] {
        w.advance(&content, DaySpan::new(90)).unwrap();
    }
    assert_eq!(copy.hash(), world.hash());
}
