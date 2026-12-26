use super::super::tests::{expect, left_in_dollars, panel};
use super::*;

fn act(world: &mut World, content: &Content, order: FinanceOrder) {
    let me = world.player.clone();
    let s = &mut **world.strategy.as_mut().unwrap();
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
                    &[
                        "Central bank rate",
                        "Prices rise",
                        "Run the presses",
                        "Share and house prices",
                        "Supervision of banks",
                        "Pressure each month",
                    ][..],
                ),
                (
                    Page::Currency,
                    &[
                        "Real value",
                        "Reserves abroad",
                        "What moves it",
                        "How should the rate be set?",
                        "Join the euro",
                        "Exchange rates",
                        "Rate of any two currencies",
                    ][..],
                ),
                (
                    Page::Prices,
                    &[
                        "People expect",
                        "What a wage buys",
                        "Why prices rise",
                        "Ordinary rise",
                        "Ask the unions for a wage pact",
                        "Fix prices by law",
                    ][..],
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
    let p = &mut **world.strategy.as_mut().unwrap();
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
#[test]
fn members_of_the_shared_currency_see_what_they_gave_up() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("FRA"), 3).unwrap();
    for width in [272.0, 420.0] {
        let words = panel(width, |ui| {
            page(Page::Currency).show(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Uses the euro",
                "Shared with Germany",
                "European Central Bank",
                "6.55957 FRF for 1 EUR",
                "Prepare to leave",
                "Leave overnight",
                "Found a shared currency",
            ],
        );
        assert!(!words.iter().any(|w| w.contains("Devalue")));
    }
}
#[test]
fn talks_on_a_shared_currency_show_every_answer() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("FRA"), 3).unwrap();
    let terms = |seat: &str, partners: &[&str]| SharedMoneyTerms {
        name: "Crown of the northern seas".into(),
        partners: partners.iter().map(|c| id(c)).collect(),
        seat: id(seat),
        aim: 200,
        votes: MoneyVotes::Equal,
        debt_limit: 60,
        entry: MoneyEntry::Low,
        into: None,
    };
    let since = world.day;
    let state = world.strategy.as_mut().unwrap();
    state.finance.money_talks = vec![
        SharedMoneyTalks {
            host: id("FRA"),
            terms: terms("FRA", &["DEU", "GBR", "ITA"]),
            answers: [
                (id("DEU"), MoneyAnswer::Agreed),
                (
                    id("GBR"),
                    MoneyAnswer::Wants(MoneyWish::Entry(MoneyEntry::Market)),
                ),
                (id("ITA"), MoneyAnswer::Refused),
            ]
            .into(),
            since,
            starts: None,
        },
        SharedMoneyTalks {
            host: id("USA"),
            terms: terms("USA", &["FRA"]),
            answers: [(id("FRA"), MoneyAnswer::Waiting)].into(),
            since,
            starts: None,
        },
    ];
    world.validate(&content).unwrap();
    for width in [272.0, 420.0] {
        let words = panel(width, |ui| {
            page(Page::Currency).show(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Agree",
                "Refuse",
                "agrees",
                "wants to enter at the market rate",
                "Accept the change of United Kingdom",
                "Sign with those who agree",
                "End the talks",
                "Change the terms",
                "What it means for you",
                "Propose these terms",
            ],
        );
    }
}
#[test]
fn trouble_with_money_raises_alerts_and_colours_the_map() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("CUB"), 3).unwrap();
    let p = &mut **world.strategy.as_mut().unwrap();
    let p = p.finance.nations.get_mut(&id("CUB")).unwrap();
    (p.money.pressure, p.money.held_back, p.inflation) = (70, 900, 2500);
    let found = alerts(&content, &world);
    for title in [
        "The currency is under attack",
        "Shelves are emptying",
        "Prices run away",
    ] {
        assert!(found.iter().any(|a| a.title == title), "{title}");
    }
    let words = panel(272.0, |ui| {
        page(Page::Prices).show(ui, &content, &world);
    });
    expect(
        &words,
        &["Bring in new money", "Held back by price controls"],
    );
    assert!(lens::Lens::ALL.contains(&lens::Lens::Currencies));
    assert_eq!(
        currency_shade(&world, "CUB").unwrap().stripe,
        Some(BRASS_BRIGHT)
    );
    assert!(currency_shade(&world, "BEL").is_none());
    assert!(
        currency_hint(&world, "DEU")
            .unwrap()
            .contains("Uses the euro")
    );
    assert_eq!(currency_legend().len(), 5);
    let words = panel(272.0, |ui| {
        credit_card(ui, &content, &world, &id("RUS"));
    });
    expect(&words, &["Currency"]);
}
#[test]
fn every_sum_on_the_money_pages_follows_the_chosen_currency() {
    let content = Content::grand_strategy_world().unwrap();
    for player in ["KWT", "TUR", "FIN", "JPN", "MEX"] {
        let world = World::new(&content, id(player), 3).unwrap();
        let unit = world.money_unit(&id(player));
        for own in [false, true] {
            theme::count_in(own.then(|| unit.clone()));
            for which in [
                Page::Debt,
                Page::Bank,
                Page::Currency,
                Page::Prices,
                Page::Fund,
                Page::Lending,
            ] {
                for width in [272.0, 420.0] {
                    let words = panel(width, |ui| {
                        page(which).show(ui, &content, &world);
                    });
                    let text = format!("{words:?}");
                    if own {
                        assert!(!left_in_dollars(&text), "{player} {which:?}: {text}");
                    }
                    if which == Page::Debt {
                        let sign = if own { &*unit.sign } else { "$" };
                        assert!(text.contains(sign), "{player}: no {sign} in {text}");
                    }
                }
            }
        }
        theme::count_in(None);
    }
}
#[test]
fn the_board_lists_the_main_currencies_and_those_next_door() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, id("FIN"), 3).unwrap();
    let words = panel(420.0, |ui| {
        page(Page::Currency).show(ui, &content, &world);
    });
    expect(
        &words,
        &[
            "Your currency: euro",
            "US dollar",
            "Yen",
            "Pound sterling",
            "Swedish krona",
            "Russian rouble",
        ],
    );
}
