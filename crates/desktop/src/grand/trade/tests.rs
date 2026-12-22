use super::super::tests::{expect, panel};
use super::*;

fn act(world: &mut World, content: &Content, action: StrategyAction) {
    let me = world.player.clone();
    let s = world.strategy.as_mut().unwrap();
    s.nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    world.issue(content, Action::Strategy { action }).unwrap();
}
fn like(world: &mut World, a: &str, b: &str, value: i32) {
    for r in &mut world.strategy.as_mut().unwrap().relations {
        if (r.a.0 == a && r.b.0 == b) || (r.a.0 == b && r.b.0 == a) {
            r.opinion = value;
        }
    }
}
/// The United States with a package, a deal before parliament and an open dispute.
fn busy(content: &Content) -> World {
    let mut world = World::new(content, id("USA"), 3).unwrap();
    like(&mut world, "USA", "GBR", 95);
    like(&mut world, "USA", "SAU", 90);
    let treaty = |target: &str, article| {
        StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
            target: id(target),
            draft: TreatyDraft {
                give: vec![TreatyArticle::Trade(article)],
                want: vec![],
                years: 5,
                favour: false,
            },
        })
    };
    act(&mut world, content, treaty("GBR", TradeArticle::FreeTrade));
    act(
        &mut world,
        content,
        treaty("SAU", TradeArticle::MostFavoured),
    );
    act(
        &mut world,
        content,
        StrategyAction::Industry(IndustryOrder::SetTariff {
            good: Good::Oil,
            percent: 20,
        }),
    );
    world.validate(content).unwrap();
    world
}
#[test]
fn the_trade_page_shows_everything_in_force() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = busy(&content);
    let before = world.hash();
    for width in [272.0, 380.0, 420.0, 620.0] {
        let words = panel(width, |ui| {
            page(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Trade dispute with Saudi Arabia",
                "Undo the measure",
                "Pay compensation",
                "Trade deal with United Kingdom",
                "Your parliament",
                "Win votes",
                "Your sanctions",
                "Since before 2000",
                "Lift sanctions",
                "Costs them",
                "Whom you rely on",
            ],
        );
    }
    let titles: Vec<String> = alerts(&content, &world)
        .into_iter()
        .map(|a| a.title)
        .collect();
    assert!(titles.contains(&"Trade dispute".to_owned()), "{titles:?}");
    assert_eq!(world.hash(), before);
}
#[test]
fn a_target_sees_what_is_wanted_and_its_four_answers() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("IRN"), 3).unwrap();
    let words = panel(272.0, |ui| {
        page(ui, &content, &world);
    });
    expect(
        &words,
        &[
            "Sanctions against you",
            "They want",
            "Costs you",
            "Give in",
            "Answer in kind",
            "Pay for home production",
            "Wait it out",
        ],
    );
}
#[test]
fn the_sanctions_window_shows_the_price_to_both_sides() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("USA"), 3).unwrap();
    let before = world.hash();
    for width in [272.0, 380.0, 420.0, 620.0] {
        for (target, labels) in [
            (
                "RUS",
                ["Announce the sanctions", "Ask others to join", "Measures"],
            ),
            ("IRN", ["Change the package", "Lift sanctions", "Ask "]),
        ] {
            let mut window = Window {
                target: Some(id(target)),
                open: true,
                plan: None,
            };
            let words = panel(width, |ui| {
                window.show(ui, &content, &world, &id(target));
            });
            expect(&words, &labels);
            expect(
                &words,
                &[
                    "Price at full strength",
                    "of the economy",
                    "You: ",
                    "Let food and medicine through",
                    "Technology controls",
                ],
            );
        }
    }
    assert_eq!(world.hash(), before);
}
#[test]
fn each_side_of_a_pair_sees_who_needs_whom() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("JPN"), 3).unwrap();
    let words = panel(272.0, |ui| between(ui, &content, &world, &id("SAU")));
    expect(&words, &["Who needs whom", "Oil from Saudi Arabia"]);
}
