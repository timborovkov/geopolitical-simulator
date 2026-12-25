//! What the screens say about the economy must agree with the economy itself.
use sim_core::*;
use std::sync::OnceLock;

fn after_eight_weeks() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut w = World::new(&content, CountryId("POL".into()), 2000).unwrap();
        w.advance(&content, DaySpan::new(56)).unwrap();
        w
    })
}
fn economy() -> &'static EcoState {
    &after_eight_weeks().strategy.as_ref().unwrap().economy
}
/// Within `share` per mille of each other, or both tiny.
fn near(a: i64, b: i64, share: i64) -> bool {
    (a - b).abs() <= a.max(b) * share / 1000 + 20_000
}

#[test]
fn the_page_of_a_good_agrees_with_the_market() {
    let e = economy();
    let t = eco_table();
    let mut seen = 0;
    for land in ["POL", "BRA", "JPN"] {
        for (at, good) in t.goods.iter().enumerate() {
            let r = e.good_report(land, at);
            assert!(r.price > 0, "{land} {}", good.id);
            assert_eq!(r.abroad.is_some(), good.traded, "{}", good.id);
            let by_place: i64 = r.places.iter().map(|p| p.1).sum();
            assert_eq!(by_place, r.made(), "{land} {}", good.id);
            assert!(r.makers.windows(2).all(|w| w[0].1 >= w[1].1));
            if t.local[at].is_some() {
                // Offers inside the country are what its own buildings make.
                assert!(
                    near(r.made(), r.sells, 60),
                    "{land} {}: {} made, {} offered",
                    good.id,
                    r.made(),
                    r.sells
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 10);
}

#[test]
fn all_kinds_together_are_all_who_work_in_buildings() {
    let e = economy();
    for land in ["POL", "IND", "USA"] {
        let all = e.kind_reports(land);
        let staff: i64 = all.iter().map(|r| r.staff).sum();
        let real: i64 = e
            .places_of(land)
            .flat_map(|p| &p.buildings)
            .map(|b| b.staff)
            .sum();
        // Traces of a building, below a twentieth of a level, are left out.
        assert!(
            staff <= real && near(staff, real, 5),
            "{land} {staff} {real}"
        );
        assert!(all.iter().all(|r| (0..=1000).contains(&r.state)));
    }
}

#[test]
fn the_best_sites_can_be_ordered_and_come_best_first() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = after_eight_weeks().clone();
    let sites = economy().best_sites("POL", None);
    assert!(sites.len() > 5);
    let back = |s: &EcoSite| s.forecast.yearly_return();
    assert!(sites.windows(2).all(|p| back(&p[0]) >= back(&p[1])));
    let action = Action::Strategy {
        action: StrategyAction::Economy(sites[0].order()),
    };
    w.issue(&content, action).unwrap();
    let place = &sites[0].place;
    assert!(
        economy()
            .best_sites("POL", Some(place))
            .iter()
            .all(|s| s.place == *place)
    );
    assert!(economy().best_sites("XXX", None).is_empty());
}

#[test]
fn figures_are_kept_every_four_weeks_for_the_powers() {
    let e = economy();
    let past = &e.books["POL"].past;
    assert!((1..=2).contains(&past.len()), "{}", past.len());
    let last = past.last().unwrap();
    assert!(last.gdp > 0 && last.real > 0 && last.taxes > 0 && last.outlays > 0);
    assert!(last.prices.iter().all(|p| *p > 0));
}

#[test]
fn an_empty_building_is_held_back_by_staff() {
    let mut e = economy().clone();
    let kind = eco_table().kind("steelworks").unwrap();
    let at = e
        .places
        .iter()
        .position(|p| p.land == "POL" && p.building(kind).is_some_and(|b| b.size > 100))
        .unwrap();
    let place = &mut e.places[at];
    let b = place
        .buildings
        .iter_mut()
        .find(|b| usize::from(b.kind) == kind)
        .unwrap();
    b.staff /= 4;
    let b = b.clone();
    let brakes = e.brakes(&e.places[at], &b);
    assert!(
        matches!(brakes[0], EcoBrake::Staff(n) if n < 300),
        "{brakes:?}"
    );
}
