use super::*;

fn world(code: &str) -> (Content, World) {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, CountryId(code.into()), 7).unwrap();
    (content, world)
}
fn home(code: &str) -> Vec<String> {
    (province_profiles().iter())
        .filter(|p| p.country.0 == code)
        .map(|p| p.id.clone())
        .collect()
}
/// To the next day on which a population month closes.
fn to_month_end(content: &Content, w: &mut World) {
    loop {
        w.advance(content, DaySpan::new(1)).unwrap();
        if w.day.units().is_multiple_of(30) {
            return;
        }
    }
}
#[test]
fn the_dead_leave_the_books_by_age_and_the_ledger_agrees() {
    let (content, base) = world("BGD");
    let place = home("BGD").remove(0);
    let run = |dead: [i64; 3]| {
        let mut w = base.clone();
        w.st_mut().shocks.toll.insert(place.clone(), dead);
        to_month_end(&content, &mut w);
        w.validate(&content).unwrap();
        assert!(!w.st().shocks.toll.contains_key(&place));
        let p = w.st().province_people(&place).unwrap();
        let book = &w.st().population.countries["BGD"];
        (
            p.bands(),
            p.month.deaths,
            book.months.last().unwrap().deaths,
        )
    };
    let (calm, struck) = (run([0; 3]), run([40_000, 50_000, 30_000]));
    // Births, moves and rounding differ a little once people are gone.
    let near = |a: i64, b: i64| (a - b).abs() < 4000;
    assert!(near(struck.1 - calm.1, 120_000), "{calm:?} {struck:?}");
    assert!(near(struck.2 - calm.2, 120_000), "{calm:?} {struck:?}");
    for (i, dead) in [40_000, 50_000, 30_000].into_iter().enumerate() {
        assert!(near(calm.0[i] - struck.0[i], dead), "{calm:?} {struck:?}");
    }
}
#[test]
fn workers_never_outnumber_adults_after_a_catastrophe() {
    let (_, w) = world("HTI");
    let mut pop = w.st().population.clone();
    let toll: BTreeMap<String, [i64; 3]> = (pop.provinces.iter())
        .map(|(id, p)| (id.clone(), p.bands()))
        .collect();
    let before: i64 = pop.provinces.values().map(ProvincePeople::count).sum();
    let step = w.bury_by_band(&mut pop, &toll);
    let after: i64 = pop.provinces.values().map(ProvincePeople::count).sum();
    let booked: u64 = step.values().flat_map(|p| p.deaths).sum();
    assert_eq!(before - after, booked as i64);
    assert!(after * 2 >= before, "half of a band at most");
    for c in pop.provinces.values().flat_map(|p| &p.communities) {
        assert!(c.labour() <= c.count() - c.bands()[0]);
    }
}
#[test]
fn people_without_a_home_move_on_or_go_back() {
    let (content, base) = world("BGD");
    let places = home("BGD");
    let struck = &places[0];
    let homeless = 900_000;
    let run = |n: i64| {
        let mut w = base.clone();
        if n > 0 {
            w.st_mut().shocks.wounds.insert(
                struck.clone(),
                Wound {
                    homeless: n,
                    ..Wound::default()
                },
            );
        }
        let mut left = 0;
        for _ in 0..12 {
            to_month_end(&content, &mut w);
            left += w.st().province_people(struck).unwrap().month.left;
        }
        w.validate(&content).unwrap();
        let here = w.st().province_people(struck).unwrap().count();
        let all = w.st().peopled("BGD").map(|(_, p)| p.count()).sum::<i64>();
        (left, here, all, w.st().shocks.wound(struck).homeless)
    };
    let (calm, hit) = (run(0), run(homeless));
    let moved = hit.0 - calm.0;
    assert!((50_000..400_000).contains(&moved), "{calm:?} {hit:?}");
    assert!(hit.1 < calm.1 - 40_000, "{calm:?} {hit:?}");
    // They are elsewhere in the country, not gone.
    assert!((hit.2 - calm.2).abs() < 60_000, "{calm:?} {hit:?}");
    assert!(hit.3 < homeless - moved / 2, "{hit:?}");
}
#[test]
fn no_province_is_flooded_with_the_homeless() {
    let (_, w) = world("PAK");
    let pop = &w.st().population;
    let leaving: BTreeMap<String, i64> = [
        ("PAK.punjab".to_string(), 900_000),
        ("PAK.frontier".to_string(), 700_000),
    ]
    .into();
    let mut came: BTreeMap<String, i64> = BTreeMap::new();
    for m in w.plan_flight(pop, &leaving) {
        assert!(!leaving.contains_key(&m.to));
        *came.entry(m.to).or_default() += m.count;
    }
    assert!(came.len() > 2, "{came:?}");
    for (id, n) in &came {
        assert!(*n * 400 <= pop.provinces[id].count(), "{id}: {n}");
    }
}
