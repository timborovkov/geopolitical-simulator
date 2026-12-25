//! Money moves at once; schools, jobs and lives follow.
use sim_core::*;

fn campaign(code: &str) -> (Content, World, CountryId) {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId(code.into());
    let world = World::new(&content, id.clone(), 11).unwrap();
    (content, world, id)
}
/// Runs a month at a time with the budget held where the test wants it.
fn run(w: &mut World, content: &Content, months: u32, hold: impl Fn(&mut Country)) {
    let id = w.player.clone();
    for _ in 0..months {
        hold(w.countries.get_mut(&id).unwrap());
        w.advance(content, DaySpan::new(30)).unwrap();
    }
}
fn births(w: &World, id: &CountryId) -> u64 {
    let groups = &w.demographics.as_ref().unwrap().balances.countries[id];
    groups.values().map(|g| g.flows.births.0).sum()
}
#[test]
fn better_services_take_years_and_then_change_health_and_births() {
    let (content, start, id) = campaign("GBR");
    let level = start.countries[&id].services;
    let (mut plain, mut rich) = (start.clone(), start);
    run(&mut plain, &content, 1, |_| {});
    run(&mut rich, &content, 1, |_| {});
    let more = move |c: &mut Country| c.services = level + 5;
    run(&mut rich, &content, 2, more);
    run(&mut plain, &content, 2, |c| c.services = level);
    let felt = rich.felt_services(&id) - level * 100;
    assert!((20..150).contains(&felt), "after two months: {felt}");
    assert!(!rich.still_to_come(&content).is_empty());
    assert!(rich.long_run(&id).unwrap().health <= 1010);
    run(&mut rich, &content, 34, more);
    run(&mut plain, &content, 34, |c| c.services = level);
    let felt = rich.felt_services(&id) - level * 100;
    assert!(felt > 420, "after three years: {felt}");
    let better = rich.long_run(&id).unwrap().health - plain.long_run(&id).unwrap().health;
    assert!(
        (25..90).contains(&better),
        "health after three years: {better}"
    );
    assert!(births(&rich, &id) > births(&plain, &id));
}
#[test]
fn income_tax_costs_jobs_later_not_at_once() {
    let (content, start, id) = campaign("GBR");
    let tax = start.countries[&id].tax;
    let (mut plain, mut dear) = (start.clone(), start);
    run(&mut plain, &content, 1, |_| {});
    run(&mut dear, &content, 1, |_| {});
    let more = move |c: &mut Country| c.tax = tax + 10;
    // People without work in a thousand of those there were jobs for at the start.
    let jobs = |w: &World| w.strategy.as_ref().unwrap().economy.lands[&id.0].at_work;
    let first = jobs(&plain);
    let idle = |w: &World| ((first - jobs(w)) * 1000 / first) as i32;
    run(&mut dear, &content, 1, more);
    run(&mut plain, &content, 1, |c| c.tax = tax);
    assert!((idle(&dear) - idle(&plain)).abs() <= 3, "a month later");
    run(&mut dear, &content, 23, more);
    run(&mut plain, &content, 23, |c| c.tax = tax);
    let lost = idle(&dear) - idle(&plain);
    assert!(lost >= 10, "two years later: {lost} per thousand");
}
#[test]
fn the_plan_says_what_comes_now_and_what_comes_later() {
    let (content, world, id) = campaign("GBR");
    let c = &world.countries[&id];
    for (policy, value, lines) in [
        ("income_tax", c.tax - 4, 2),
        ("services", c.services + 3, 3),
        ("welfare", c.welfare + 2, 2),
    ] {
        let plan = world.policy_timeline(&content, policy, value);
        assert_eq!(plan.len(), lines, "{policy}: {plan:?}");
        assert_eq!(plan[0].0, FeltWhen::AtOnce);
        assert!(plan[1..].iter().all(|p| p.0 != FeltWhen::AtOnce && p.2 > 0));
    }
    assert!(
        world
            .policy_timeline(&content, "income_tax", c.tax)
            .is_empty()
    );
    assert!(world.still_to_come(&content).is_empty());
}
#[test]
fn slow_effects_survive_saving() {
    let (content, mut world, id) = campaign("BRA");
    let level = world.countries[&id].services;
    run(&mut world, &content, 3, |c| c.services = level + 2);
    let text = serde_json::to_string(&world).unwrap();
    let back: World = serde_json::from_str(&text).unwrap();
    assert_eq!(back, world);
    assert!(back.long_run(&id).is_some());
}
#[test]
fn new_medicine_slowly_makes_people_healthier() {
    let (content, start, id) = campaign("ZAF");
    let level = start.countries[&id].services;
    let (mut plain, mut cured) = (start.clone(), start);
    let hold = |c: &mut Country| c.services = level;
    run(&mut plain, &content, 2, hold);
    run(&mut cured, &content, 2, hold);
    for key in ["genome_mapping", "universal_vaccination", "medical_imaging"] {
        let state = &mut **cured.strategy.as_mut().unwrap();
        let known = &mut state.industry.nations.get_mut(&id).unwrap().research.known;
        known.insert(key.into());
    }
    let gain =
        |a: &World, b: &World| a.long_run(&id).unwrap().health - b.long_run(&id).unwrap().health;
    run(&mut cured, &content, 1, hold);
    run(&mut plain, &content, 1, hold);
    assert!(gain(&cured, &plain) <= 3);
    run(&mut cured, &content, 35, hold);
    run(&mut plain, &content, 35, hold);
    assert!(gain(&cured, &plain) >= 10, "{}", gain(&cured, &plain));
}
