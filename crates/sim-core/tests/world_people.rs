//! The people of a campaign with every country of the world as a full nation: they open
//! complete, and their first months bring what the published figures of 2000 say.
use sim_core::*;
use std::sync::OnceLock;

/// The world on its first day and after two months, for all tests of this file.
fn worlds() -> &'static (Content, World, World) {
    static WORLDS: OnceLock<(Content, World, World)> = OnceLock::new();
    WORLDS.get_or_init(|| {
        let content = Content::grand_strategy_world().unwrap();
        let mut first = World::new(&content, CountryId("GBR".into()), 2000).unwrap();
        first.advance(&content, DaySpan::new(1)).unwrap();
        let mut later = first.clone();
        later.advance(&content, DaySpan::new(60)).unwrap();
        (content, first, later)
    })
}
fn state(w: &World) -> &StrategyState {
    w.strategy.as_ref().unwrap()
}

#[test]
fn every_nation_has_people_in_all_provinces_and_an_economy() {
    let (content, first, later) = worlds();
    assert!(content.countries.len() >= 174);
    for w in [first, later] {
        w.validate(content).unwrap();
        for c in &content.countries {
            assert!(
                state(w).economy.lands.contains_key(&c.id.0),
                "{} has no economy",
                c.id.0
            );
            assert!(w.population_of(&c.id.0).people > 0, "{}", c.id.0);
        }
        for id in state(w).population.provinces.keys() {
            let s = w.population_in(id).unwrap();
            assert!(s.people > 0 && !s.peoples.is_empty(), "{id} is empty");
            assert!(s.work.iter().sum::<i64>() > 0, "{id} has no workforce");
        }
    }
    assert_eq!(first.economy_money(), later.economy_money());
}

#[test]
fn people_and_economy_share_their_places_in_both_campaigns() {
    let small = Content::grand_strategy_bundled().unwrap();
    let mut few = World::new(&small, CountryId("GBR".into()), 2000).unwrap();
    few.advance(&small, DaySpan::new(1)).unwrap();
    for w in [&few, &worlds().1] {
        let places = &state(w).economy.places;
        let lost: Vec<&String> = state(w)
            .population
            .provinces
            .iter()
            .filter(|(id, p)| p.count() > 200_000 && !places.iter().any(|e| e.id == **id))
            .map(|(id, _)| id)
            .collect();
        assert!(lost.is_empty(), "{lost:?} have people and no economy");
    }
}

#[test]
fn no_country_empties_in_the_first_months() {
    let (content, _, later) = worlds();
    let mut wrong = vec![];
    for c in &content.countries {
        let s = later.population_of(&c.id.0);
        // People in a hundred thousand a year, as published and as it happens. Liberia is the
        // furthest off: the economy opens with many more people out of work there.
        let published = land_facts(&c.id.0).unwrap().net.clamp(-4000, 6000);
        let now = (s.year.arrived - s.year.departed) * 100_000 / s.people;
        if (now - published).abs() > 1500 {
            wrong.push((c.id.0.clone(), published, now));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Wars older than the campaign are part of ordinary life on the first day.
#[test]
fn old_wars_do_not_drive_people_out_anew() {
    let (_, first, later) = worlds();
    let danger = |w: &World| state(w).population.countries["SLE"].danger;
    assert!(danger(first) > 0);
    for code in ["SLE", "AFG", "COD"] {
        let (then, now) = (first.population_of(code), later.population_of(code));
        assert!(
            now.living >= then.living - 2,
            "{code}: {} {}",
            then.living,
            now.living
        );
    }
}

#[test]
fn few_people_change_province_anywhere() {
    let (_, _, later) = worlds();
    let mut most: Vec<(i64, &String)> = state(later)
        .population
        .provinces
        .keys()
        .filter_map(|id| {
            let s = later.population_in(id).unwrap();
            (s.people > 500_000).then(|| ((s.year.came - s.year.left) * 10_000 / s.people, id))
        })
        .collect();
    most.sort();
    let (low, high) = (most[0], most[most.len() - 1]);
    assert!(low.0 > -200 && high.0 < 250, "{low:?} {high:?}");
    // The capitals of poor countries draw people in, those of rich ones hardly any.
    let rate = |id: &str| most.iter().find(|m| m.1 == id).unwrap().0;
    assert!(rate("KEN.nairobi") > 50, "{}", rate("KEN.nairobi"));
    assert!(rate("GBR.london") < 20, "{}", rate("GBR.london"));
}

#[test]
fn hunger_is_a_loss_against_what_a_country_is_used_to() {
    let (_, _, later) = worlds();
    let hunger = |w: &World, code: &str| {
        let [_, deaths] = w.vital_reasons(code).unwrap();
        deaths.iter().find(|r| r.0 == "Hunger").map_or(0, |r| r.1)
    };
    // The market brings little food to Qatar in its first weeks. That is no famine.
    assert_eq!(hunger(later, "QAT"), 0);
    assert_eq!(hunger(later, "KEN"), 0);
    let mut starved = later.clone();
    let kenya = starved.countries.get_mut(&CountryId("KEN".into())).unwrap();
    kenya.report.food_coverage /= 2;
    assert!(hunger(&starved, "KEN") > 20);
}
