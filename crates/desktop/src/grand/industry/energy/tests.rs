use super::*;
use crate::grand::tests::{expect, panel};

/// A Germany in trouble: Hormuz shut by Iran, Russia holding gas back, stations short.
fn troubled(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 5).unwrap();
    world.advance(&content, DaySpan::new(1)).unwrap();
    let day = world.day;
    let until = CampaignDay::new(day.units() + 40);
    let s = world.strategy.as_mut().unwrap();
    let plant = s.next_id;
    s.next_id += 1;
    let hormuz = &mut s.routes.straits[Strait::Hormuz.index()];
    hormuz.grip = 820;
    hormuz.closure = Some(StraitClosure {
        by: id("IRN"),
        measure: StraitMeasure::Close,
        since: day,
    });
    let line = s.routes.pipelines.get_mut("brotherhood").unwrap();
    line.flow = 300;
    line.valves.insert("RUS".into(), PipelineValve::Half);
    line.dispute = Some(until);
    line.damage = 300;
    let home = province_profiles()
        .iter()
        .find(|p| p.country.0 == player)
        .unwrap()
        .id
        .clone();
    let grid = s.routes.grids.get_mut(&id(player)).unwrap();
    for v in &mut grid.built {
        *v = *v * 8 / 10;
    }
    grid.shortage = 90;
    grid.plants.push(EnergyPlant {
        id: plant,
        source: PowerSource::Gas,
        province: home,
        done: 200,
        days: 1200,
        paid: 500,
    });
    (content, world)
}
fn page(content: &Content, world: &World, energy: &mut Energy, width: f32) -> Vec<String> {
    let mine = world.national_industry(&world.player).unwrap();
    panel(width, |ui| {
        energy.show(ui, content, world, mine);
    })
}

#[test]
fn every_page_explains_itself_at_every_width() {
    let (content, world) = troubled("DEU");
    let before = world.hash();
    for width in [380.0, 460.0, 620.0] {
        let mut energy = Energy {
            source: Some(PowerSource::Gas),
            ..Energy::default()
        };
        let words = page(&content, &world, &mut energy, width);
        expect(
            &words,
            &[
                "Blackouts",
                "Generation by source",
                "Priority in a shortage",
                "Power stations under way",
                "Build a power station",
                "Suitable provinces",
                "Build in ",
            ],
        );
        energy.page = Page::Fuel;
        let words = page(&content, &world, &mut energy, width);
        expect(
            &words,
            &["Import routes", "Suppliers", "Reserve", "days in store"],
        );
        assert!(energy.open("route:0"));
        let words = page(&content, &world, &mut energy, width);
        expect(
            &words,
            &[
                "Strait of Hormuz",
                "Closed",
                "Alternative route",
                "Escort your ships",
                "Pay for a year of passage",
                "Law of the Sea Convention",
            ],
        );
        assert!(energy.open("pipe:brotherhood"));
        let words = page(&content, &world, &mut energy, width);
        expect(
            &words,
            &[
                "Your pipelines",
                "Brotherhood and Soyuz",
                "Reasons for reduced flow",
                "Settle the fees",
                "Send repair crews",
            ],
        );
    }
    assert!(!Energy::default().open("DEU"));
    assert_eq!(world.hash(), before);
}
#[test]
fn a_shore_power_sees_its_levers() {
    let (content, world) = troubled("IRN");
    let mut energy = Energy::default();
    energy.open("route:0");
    let words = page(&content, &world, &mut energy, 460.0);
    expect(
        &words,
        &[
            "Shore controls",
            "Open it again",
            "Lay mines",
            "Refuse ships of",
        ],
    );
}
#[test]
fn alerts_lead_to_the_page_that_deals_with_them() {
    let (content, world) = troubled("DEU");
    let found = alerts(&content, &world);
    assert!(!found.is_empty() && found.len() <= 3, "{found:?}");
    for a in &found {
        let alerts::AlertTarget::Route(key) = &a.target else {
            panic!("{a:?}");
        };
        assert!(Energy::default().open(key), "{key}");
    }
    assert!(found.iter().any(|a| a.title == "Power cuts"));
}
#[test]
fn the_map_mode_colours_powers_holders_and_transit_states() {
    let (content, world) = troubled("DEU");
    for code in ["DEU", "JPN", "UKR", "EGY", "PAN", "BLR"] {
        assert!(shade(&world, code).is_some(), "{code}");
        assert!(hint(&content, &world, code).is_some(), "{code}");
    }
    assert!(shade(&world, "ATA").is_none());
    assert_eq!(legend().len(), 5);
}
