use super::super::tests::{context, expect, input, panel, press, texts};
use super::*;
use std::cell::RefCell;

fn world(content: &Content, player: &str, days: u32) -> World {
    let mut world = World::new(content, id(player), 3).unwrap();
    if days > 0 {
        world.advance(content, DaySpan::new(days)).unwrap();
    }
    world
}
fn kind(name: &str) -> usize {
    let kinds = &eco_table().kinds;
    kinds.iter().position(|k| k.id == name).unwrap()
}
fn page(economy: Economy) -> industry::Industry {
    industry::Industry {
        economy,
        ..Default::default()
    }
}
/// Press the first control whose words begin like this, on a page tall enough for everything.
fn press_first(label: &str, draw: &dyn Fn(&mut Ui) -> Option<Outcome>) -> Option<Outcome> {
    let ctx = context();
    let result = RefCell::new(None);
    let run = |events| {
        ctx.run(input(580.0, 6000.0, events), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(outcome) = draw(ui) {
                    result.replace(Some(outcome));
                }
            });
        })
    };
    run(vec![]);
    let at = texts(&run(vec![]))
        .into_iter()
        .find(|(t, _)| t.starts_with(label))
        .unwrap_or_else(|| panic!("missing {label}"))
        .1
        .center();
    run(press(at, true));
    run(press(at, false));
    result.into_inner()
}

#[test]
fn every_page_of_the_economy_renders_without_changing_the_world() {
    let content = Content::grand_strategy_bundled().unwrap();
    for (player, days) in [("USA", 0), ("DEU", 35), ("SAU", 0), ("PRK", 0), ("MMR", 0)] {
        let world = world(&content, player, days);
        let before = world.hash();
        for width in [360.0, 580.0] {
            for (view, wanted) in [
                (View::Buildings, &["Industry and power", "Return"][..]),
                (View::Market, &["Staples", "Grain", "Price"]),
                (
                    View::Construction,
                    &[
                        "The state spends a year",
                        "Your orders (0)",
                        "Private investors",
                    ],
                ),
                (View::Trade, &["Your sanctions"]),
            ] {
                let words = panel(width, |ui| {
                    let mut page = page(Economy {
                        view,
                        ..Default::default()
                    });
                    page.show(ui, &content, &world);
                });
                expect(&words, wanted);
                expect(&words, &["cost of living", "Market"]);
            }
            for name in [
                "steelworks",
                "shops",
                "school",
                "subsistence",
                "uranium_mine",
            ] {
                let words = panel(width, |ui| {
                    let mut economy = Economy::default();
                    economy.buildings.open(kind(name));
                    page(economy).show(ui, &content, &world);
                });
                expect(&words, &[&eco_table().kinds[kind(name)].name]);
            }
            for name in ["oil", "services", "housing", "steel"] {
                let good = eco_table().good(name).unwrap();
                let words = panel(width, |ui| {
                    let mut economy = Economy {
                        view: View::Market,
                        ..Default::default()
                    };
                    economy.goods.open(good);
                    page(economy).show(ui, &content, &world);
                });
                expect(&words, &["Where it comes from", "Where it goes"]);
                assert_eq!(
                    words.iter().any(|w| w == "Duties at the border"),
                    eco_table().goods[good].traded,
                    "{name}"
                );
            }
        }
        assert_eq!(world.hash(), before);
    }
}
#[test]
fn what_a_good_page_says_adds_up() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = world(&content, "POL", 35);
    let e = &world.strategy.as_ref().unwrap().economy;
    let mut seen = 0;
    for g in (0..ECO_GOODS).filter(|g| eco_table().goods[*g].traded) {
        let r = e.good_report("POL", g);
        // Orders and offers of the market are what the page lists, up to a week's change.
        let (buys, sells) = (r.used() + r.exports, r.made() + r.imports);
        for (listed, market) in [(buys, r.buys), (sells, r.sells)] {
            if market > 20_000_000 {
                seen += 1;
                let off = (listed - market).abs() * 100 / market;
                assert!(off <= 12, "{}: {listed} against {market}", good_name(g));
            }
        }
    }
    assert!(seen > 20, "{seen}");
}
#[test]
fn building_and_building_methods_are_one_click() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = world(&content, "GBR", 0);
    let e = &world.strategy.as_ref().unwrap().economy;
    let sites = e.best_sites("GBR", None);
    let stands = |s: &&EcoSite| {
        let there = e.place(&s.place).and_then(|p| p.building(s.kind));
        there.is_some_and(|b| b.size >= 5)
    };
    // One more of what stands in a province, from its own card.
    let site = sites.iter().find(stands).unwrap();
    let open = |ui: &mut Ui| {
        let mut economy = Economy::default();
        economy.buildings.open(site.kind);
        economy.buildings.place = Some(site.place.clone());
        page(economy).show(ui, &content, &world)
    };
    assert_eq!(
        press_first("Build for", &open),
        Some(Outcome::Order(order(site.order())))
    );
    // The best site of all, from the list of places, also where it is the first of its kind.
    let best = &sites[0];
    let list = |ui: &mut Ui| {
        let mut economy = Economy::default();
        economy.buildings.open(best.kind);
        page(economy).show(ui, &content, &world)
    };
    let place = name_of(&content, &best.place);
    let label = if stands(&best) {
        format!("{place}: ")
    } else {
        format!("{place}, the first there: ")
    };
    assert_eq!(
        press_first(&label, &list),
        Some(Outcome::Order(order(best.order())))
    );
    let steel = |ui: &mut Ui| {
        let mut economy = Economy::default();
        economy.buildings.open(kind("steelworks"));
        page(economy).show(ui, &content, &world)
    };
    assert!(matches!(
        press_first("Electric arc", &steel),
        Some(Outcome::Order(StrategyAction::Economy(
            EcoOrder::Method { .. }
        )))
    ));
}
#[test]
fn a_dear_good_that_is_needed_raises_an_alert() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = world(&content, "JPN", 0);
    let quiet = alerts(&world).iter().any(|a| a.2 == "Steel is scarce");
    assert!(!quiet);
    let steel = eco_table().good("steel").unwrap();
    let e = &mut world.strategy.as_mut().unwrap().economy;
    let market = e.lands["JPN"].market.clone();
    e.markets
        .iter_mut()
        .find(|m| m.id == market)
        .unwrap()
        .prices[steel] = 17_000;
    assert!(alerts(&world).iter().any(|a| a.2 == "Steel is scarce"));
}
#[test]
fn figures_are_short_and_plain() {
    assert_eq!(permille_change(-6), "−0.6%");
    assert_eq!(yearly(1025), "10.2%");
    assert_eq!(levels(40), "0.4");
    assert_eq!(levels(123_456), "1,235");
    assert_eq!(price_text(10_449), "104");
    let steel = eco_table().good("steel").unwrap();
    let tonne = eco_table().goods[steel].price;
    assert_eq!(amount(steel, tonne * 10), "520 tonnes");
}
#[test]
fn the_budget_names_taxes_and_spending() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = world(&content, "POL", 35);
    for width in [360.0, 580.0] {
        let words = panel(width, |ui| budget(ui, &world));
        expect(&words, &["Tax on pay", "Pensions and benefits", "Together"]);
        expect(&words, &["Health", "Schools and universities", "Defence"]);
    }
}
#[test]
fn economic_map_modes_answer_for_countries_and_provinces() {
    let content = Content::grand_strategy_world().unwrap();
    let world = world(&content, "GBR", 0);
    for good in ["oil", "housing", "grain"] {
        choose_for_test(eco_table().good(good).unwrap());
        for lens in [
            Lens::Industry,
            Lens::Market,
            Lens::Resources,
            Lens::Factories,
        ] {
            assert!(lens.legend(&content, &world).len() >= 3);
            for code in ["GBR", "SAU", "NOR", "NER"] {
                let shade = lens.shade(&content, &world, code);
                assert!(shade.is_some(), "{lens:?} {code}");
            }
            assert!(lens.shade(&content, &world, "ATA").is_none());
        }
    }
    // This campaign holds the smaller countries as one whole, without provinces.
    let people = &world.strategy.as_ref().unwrap().population.provinces;
    let held = people.keys().filter(|id| province_profile(id).is_some());
    assert_eq!(fills(&world).len(), held.count());
}
fn choose_for_test(good: usize) {
    maps::choose(good);
}
#[test]
fn a_hoard_in_the_treasury_is_pointed_out() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = world(&content, "SAU", 0);
    let told = |w: &World| {
        let all = super::super::alerts::alerts(&content, w);
        all.iter().any(|a| a.title == "Money lies idle")
    };
    assert!(!told(&world));
    let land = world
        .strategy
        .as_mut()
        .unwrap()
        .economy
        .lands
        .get_mut("SAU");
    let land = land.unwrap();
    land.treasury = land.flows.outlays * ECO_WEEKS;
    land.flows.taxes = land.flows.outlays * 2;
    assert!(told(&world));
}
