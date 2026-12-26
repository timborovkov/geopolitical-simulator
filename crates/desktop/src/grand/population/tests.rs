use super::super::tests::{expect, panel};
use super::*;

fn world(code: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(code), 3).unwrap();
    for _ in 0..2 {
        world.advance(&content, sim_core::DaySpan::new(30)).unwrap();
    }
    (content, world)
}
#[test]
fn every_page_renders_without_changing_the_world() {
    let (content, world) = world("DEU");
    let before = world.hash();
    for (page, words) in [
        (Page::People, vec!["births", "Germans", "Farm workers"]),
        (
            Page::Moves,
            vec!["came from abroad", "Where newcomers come from"],
        ),
        (
            Page::Classes,
            vec!["Middle class", "Professions", "income a head", "Basic food"],
        ),
        (Page::Borders, vec!["Border guard", "Visas by country"]),
        (Page::Pensions, vec!["pensioners", "The rules"]),
    ] {
        for width in [430.0, 760.0] {
            let mut ministry = Population {
                page,
                other: Some("RUS".into()),
                ..Population::default()
            };
            let found = panel(width, |ui| {
                ministry.show(ui, &content, &world);
            });
            expect(&found, &words);
        }
    }
    assert_eq!(world.hash(), before);
}
#[test]
fn map_modes_colour_powers_provinces_and_smaller_states() {
    let (content, world) = world("GBR");
    for lens in [Lens::Living, Lens::Peoples, Lens::Moves] {
        assert!(Lens::ALL.contains(&lens));
        assert!(!lens.legend(&content, &world).is_empty());
        for code in ["GBR", "GBR.scotland", "MEX"] {
            assert!(lens.shade(&content, &world, code).is_some(), "{code}");
            assert!(lens.hint(&content, &world, code).is_some(), "{code}");
        }
    }
    // The Scottish north looks different from England.
    let fill = |code| shade(Lens::Peoples, &world, code).unwrap().fill;
    assert_ne!(fill("GBR.scotland"), fill("GBR"));
}
#[test]
fn the_province_panel_names_its_people() {
    let (_, world) = world("GBR");
    let found = panel(430.0, |ui| province(ui, &world, "GBR.scotland"));
    expect(&found, &["People", "Scots"]);
}
