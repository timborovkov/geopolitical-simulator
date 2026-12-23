use super::super::tests::{expect, panel};
use super::*;

fn act(world: &mut World, content: &Content, order: FinanceOrder) {
    let me = world.player.clone();
    let s = world.strategy.as_mut().unwrap();
    s.nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let action = finance(order);
    world.issue(content, Action::Strategy { action }).unwrap();
}
fn page(page: Page) -> Finance {
    Finance {
        page,
        ..Default::default()
    }
}
#[test]
fn every_page_fits_narrow_and_wide_panels() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "BRA", "PRK"] {
        let world = World::new(&content, id(player), 3).unwrap();
        let before = world.hash();
        for width in [272.0, 380.0, 420.0, 620.0] {
            for (which, labels) in [
                (
                    Page::Debt,
                    &[
                        "New five-year bond",
                        "Sell bonds",
                        "Prepare the sale",
                        "Repayment calendar",
                        "Who holds the debt",
                        "Why this rating",
                        "What would raise it",
                    ][..],
                ),
                (
                    Page::Bank,
                    &["Central bank rate", "Why prices rise", "Run the presses"][..],
                ),
                (Page::Fund, &["Found a wealth fund", "Found the fund"][..]),
                (Page::Lending, &["Offer a loan", "How others stand"][..]),
            ] {
                let words = panel(width, |ui| {
                    page(which).show(ui, &content, &world);
                });
                expect(&words, labels);
            }
        }
        assert_eq!(world.hash(), before);
    }
}
#[test]
fn a_running_fund_and_a_loan_show_their_controls() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("SAU"), 3).unwrap();
    for width in [272.0, 420.0] {
        let words = panel(width, |ui| {
            page(Page::Fund).show(ui, &content, &world);
        });
        expect(&words, &["Worth", "Pay in", "Take out", "Energy exports"]);
        let mut form = page(Page::Lending);
        form.debtor = Some(id("CUB"));
        let words = panel(width, |ui| {
            form.show(ui, &content, &world);
        });
        expect(&words, &["Offer the loan", "Rate above the world rate"]);
    }
}
#[test]
fn trouble_shows_the_ways_out_and_raises_alerts() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("BRA"), 3).unwrap();
    let p = world.strategy.as_mut().unwrap();
    p.finance.nations.get_mut(&id("BRA")).unwrap().rating = 1;
    for width in [272.0, 420.0] {
        let words = panel(width, |ui| {
            Finance::default().show(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Debt trouble",
                "Ask for a rescue",
                "Offer a settlement",
                "Stop paying foreign holders",
            ],
        );
    }
    act(&mut world, &content, FinanceOrder::AskRescue);
    let offered = world.public_finance(&id("BRA")).unwrap().offer.is_some();
    if offered {
        let words = panel(272.0, |ui| {
            Finance::default().show(ui, &content, &world);
        });
        expect(&words, &["Accept the terms", "Bargain", "Refuse"]);
        let found = alerts(&content, &world);
        assert!(found.iter().any(|a| a.title == "Rescue on offer"));
        assert!(found.iter().all(|a| a.target == AlertTarget::Finance));
    }
}
#[test]
fn other_countries_and_the_map_show_their_credit() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 3).unwrap();
    for width in [272.0, 420.0] {
        let words = panel(width, |ui| {
            credit_card(ui, &content, &world, &id("RUS"));
        });
        expect(&words, &["Rating", "Borrows at", "Debt 62% of GDP"]);
    }
    assert!(lens::Lens::ALL.contains(&lens::Lens::Credit));
    assert!(shade(&world, "RUS").is_some() && shade(&world, "BEL").is_none());
    assert!(hint(&content, &world, "RUS").unwrap().contains("Rating"));
    assert_eq!(legend().len(), 7);
    assert_ne!(grade_color(0), grade_color(19));
}
#[test]
fn the_treasury_points_to_public_finance() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("SAU"), 3).unwrap();
    for width in [272.0, 420.0] {
        let words = panel(width, |ui| {
            doorway(ui, &world);
        });
        expect(&words, &["Rating A", "Wealth fund", "Bonds, rating"]);
    }
}
