use super::*;
use sim_core::CountryId;

fn view(content: &Content, world: &World, province: &str, kind: CityKind) -> CityView {
    let all = world.city_views(content, province);
    all.into_iter().find(|v| v.kind() == kind).unwrap()
}
#[test]
fn every_hub_has_its_place_and_small_changes_keep_the_picture() {
    assert!(sites().len() > 1300);
    let crimea: Vec<_> = sites()
        .iter()
        .filter(|s| s.province == "UKR.crimea")
        .collect();
    assert_eq!(crimea.len(), 3);
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId("FRA".into()), 1).unwrap();
    let paris = view(&content, &world, "FRA.ile_de_france", CityKind::Main);
    let first = plan(&paris, None);
    assert!(first.capital && first.ruin == 0 && first.water.is_none());
    let grown = CityView {
        people: paris.people * 101 / 100,
        ..paris.clone()
    };
    assert_eq!(plan(&grown, None).seed, first.seed);
    let doubled = CityView {
        people: paris.people / 4,
        ruin: 60,
        ..paris
    };
    assert_ne!(plan(&doubled, None), first);
    let port = view(&content, &world, "FRA.normandy", CityKind::Port);
    let port = plan(&port, None);
    assert!(port.docks >= 2 && port.water.is_some());
}
#[test]
fn renamed_cities_carry_their_new_name_to_the_atlas() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, CountryId("FRA".into()), 1).unwrap();
    let action = sim_core::Action::Strategy {
        action: sim_core::StrategyAction::Province(sim_core::ProvinceOrder::NameCity {
            province: "FRA.normandy".into(),
            city: CityKind::Port,
            name: Some("Port Royal".into()),
        }),
    };
    world.issue(&content, action).unwrap();
    let names = renamed(world.strategy.as_ref().unwrap());
    assert_eq!(names.values().collect::<Vec<_>>(), [&"Port Royal"]);
}
/// The painter's share of a frame: nothing far out, little when a province fills the map.
#[test]
fn placing_cities_is_cheap() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId("FRA".into()), 1).unwrap();
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let mut cache = Cache::default();
    for (scale, center) in [(8.0, [5.0, 50.0]), (40.0, [5.0, 50.0]), (75.0, [5.0, 50.0])] {
        let mut took = vec![];
        for _ in 0..30 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let frame = Frame {
                        rect: Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 1000.0)),
                        center: [center[0], field::miller(center[1])],
                        scale,
                    };
                    let start = std::time::Instant::now();
                    let painter = ui.painter().clone();
                    let mut shown = cache.paint(ui, &painter, &frame, &content, &world, true);
                    let mut occupied = vec![];
                    labels(&painter, frame.rect, &mut shown, &mut occupied);
                    let count = shown.len();
                    took.push((start.elapsed(), count));
                });
            });
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let count = took[0].1;
        took.sort();
        println!(
            "scale {scale}: {count} cities in {:?}",
            took[took.len() / 2].0
        );
        assert_eq!(count > 0, scale > 20.0);
    }
}
