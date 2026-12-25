use sim_core::*;
use std::collections::BTreeMap;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
fn state(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn wait(content: &Content, world: &mut World, days: u32) {
    let mut left = days;
    while left > 0 {
        let step = left.min(30);
        world.advance(content, DaySpan::new(step)).unwrap();
        left -= step;
    }
    world.validate(content).unwrap();
}
fn everybody(world: &World) -> i64 {
    state(world)
        .population
        .provinces
        .values()
        .map(ProvincePeople::count)
        .sum()
}
fn people(name: &str) -> PeopleId {
    PeopleId::find(name).unwrap()
}

/// Provinces whose peoples are known from a census of about 2000, in thousandths. The
/// sources are named in data/README.md.
const CENSUS_SHARES: [(&str, &str, i64); 20] = [
    ("GBR.northern_ireland", "irish", 438),
    ("CAN.quebec", "french_canadian", 800),
    ("UKR.crimea", "russian", 621),
    ("UKR.crimea", "crimean_tatar", 111),
    ("UKR.donbas", "ukrainian", 584),
    ("UKR.donbas", "russian", 393),
    ("UKR.odesa", "russian", 216),
    ("CHN.xinjiang", "uyghur", 455),
    ("CHN.tibet", "tibetan", 930),
    ("IND.kashmir", "kashmiri", 530),
    ("RUS.north_caucasus", "chechen", 193),
    ("RUS.tatarstan", "tatar", 386),
    ("RUS.east_siberia", "buryat", 89),
    ("PAK.islamabad", "punjabi", 724),
    ("PAK.sindh", "sindhi", 606),
    ("PAK.balochistan", "baloch", 565),
    ("ZAF.kwazulu_natal", "zulu", 815),
    ("ZAF.western_cape", "coloured", 550),
    ("BRA.bahia", "brazilian_mixed", 607),
    ("USA.california", "mexican", 260),
];
#[test]
fn mixed_provinces_open_with_the_peoples_of_their_census() {
    let (_, world) = campaign("GBR");
    let share = |place: &str, name: &str| {
        let s = world.population_in(place).unwrap();
        let own = s.peoples.iter().find(|(p, _)| *p == people(name));
        own.map_or(0, |(_, n)| n * 1000 / s.people)
    };
    for (place, name, want) in CENSUS_SHARES {
        let is = share(place, name);
        assert!((is - want).abs() <= 15, "{place}: {name} {is}, not {want}");
    }
    // Estimates, but far from what distance alone once gave.
    for (place, name) in [
        ("IRN.tehran", "persian"),
        ("TUR.istanbul", "turkish"),
        ("USA.deep_south", "white_american"),
        ("CAN.saskatchewan", "canadian"),
    ] {
        assert!(share(place, name) > 500, "{place}: {name}");
    }
}
#[test]
fn few_people_change_province_at_the_opening() {
    let (content, mut world) = campaign("GBR");
    wait(&content, &mut world, 30);
    for (place, p) in &state(&world).population.provinces {
        if !world.countries.contains_key(&id(&p.counted_for)) {
            continue;
        }
        let s = world.population_in(place).unwrap();
        let rate = (s.flows.came - s.flows.left).abs() * 12_000 / s.people;
        assert!(rate <= 12, "{place}: {rate} per thousand a year");
    }
}
#[test]
fn every_country_opens_with_its_published_people() {
    let (content, world) = campaign("GBR");
    world.validate(&content).unwrap();
    for (code, c) in &world.countries {
        assert_eq!(world.population_of(&code.0).people, c.population.0 as i64);
    }
    for code in state(&world).minors.keys() {
        let facts = land_facts(code).unwrap_or_else(|| panic!("no facts about {code}"));
        assert_eq!(world.population_of(code).people, facts.people, "{code}");
    }
    let world_total = everybody(&world);
    assert!((5_900_000_000..6_300_000_000).contains(&world_total));
}
#[test]
fn every_place_stays_within_its_limits() {
    let (_, world) = campaign("GBR");
    for (id, p) in &state(&world).population.provinces {
        assert!((1..=MAX_COMMUNITIES).contains(&p.communities.len()), "{id}");
        assert!(p.communities.is_sorted_by_key(|c| -c.count()), "{id}");
    }
}
#[test]
fn ages_jobs_and_towns_follow_the_published_shares() {
    let (_, world) = campaign("GBR");
    let codes = ["GBR", "CHN", "IND", "POL", "NGA", "SWE", "MEX"];
    for code in codes {
        let facts = land_facts(code).unwrap();
        let s = world.population_of(code);
        let near = |a: i64, b: i64, by: i64, what: &str| {
            assert!((a - b).abs() <= by, "{code} {what}: {a} against {b}");
        };
        let young: i64 = s.ages[..3].iter().sum::<i64>() * 10_000 / s.people;
        near(young, facts.ages[..3].iter().sum(), 5, "children");
        near(s.towns.into(), facts.urban.into(), 15, "towns");
        near(s.idle().into(), facts.idle, 6, "unemployment");
        let busy = s.labour() - s.work[PopJob::Idle as usize];
        let all: i64 = facts.work.iter().sum();
        near(
            s.work[0] * 1000 / busy,
            facts.work[0] * 1000 / all,
            6,
            "farm workers",
        );
        let able: i64 = s.ages[3..13].iter().sum();
        near(s.labour() * 1000 / able, facts.active, 40, "people at work");
    }
}
#[test]
fn peoples_live_where_their_homes_are() {
    let (_, world) = campaign("GBR");
    let largest = |province: &str| world.peoples_of(province)[0].people;
    assert_eq!(largest("GBR.scotland"), people("scottish"));
    assert_eq!(largest("CAN.quebec"), people("french_canadian"));
    let serbs = world.homelands_of(people("serb"));
    let places: Vec<&str> = serbs.iter().map(|s| s.province.as_str()).collect();
    assert!(
        places.contains(&"SRB") && places.contains(&"BIH"),
        "{places:?}"
    );
    // The national shares of the table survive being spread over provinces.
    let uk = world.population_of("GBR");
    let scots = uk
        .peoples
        .iter()
        .find(|p| p.0 == people("scottish"))
        .unwrap();
    let share = scots.1 * 1000 / uk.people;
    assert!((70..95).contains(&share), "{share}");
}
#[test]
fn nobody_appears_or_vanishes_except_by_birth_death_or_move() {
    let (content, mut world) = campaign("GBR");
    let mut before: BTreeMap<String, i64> = state(&world)
        .population
        .provinces
        .iter()
        .map(|(id, p)| (id.clone(), p.count()))
        .collect();
    for _ in 0..12 {
        wait(&content, &mut world, 30);
        let (mut came, mut left) = (0, 0);
        for (id, p) in &state(&world).population.provinces {
            let old = before.insert(id.clone(), p.count()).unwrap();
            assert_eq!(p.count(), old + p.month.net(), "{id}");
            came += p.month.came + p.month.arrived;
            left += p.month.left + p.month.departed;
        }
        assert_eq!(came, left);
    }
}
#[test]
fn births_and_deaths_keep_to_the_published_rates_at_first() {
    let (content, mut world) = campaign("GBR");
    let opening: BTreeMap<&str, i64> = ["GBR", "IND", "NGA", "RUS", "JPN"]
        .into_iter()
        .map(|c| (c, world.population_of(c).people))
        .collect();
    wait(&content, &mut world, 360);
    for (code, people) in opening {
        let f = land_facts(code).unwrap();
        let births: i64 = (0..7).map(|i| f.ages[3 + i] * f.births[i]).sum::<i64>() * 49 / 100;
        let births = births as i128 * people as i128 / 100_000_000;
        let deaths: i64 = (0..AGE_BANDS).map(|i| f.ages[i] * f.deaths[i]).sum();
        let deaths = deaths as i128 * people as i128 / 1_000_000_000;
        let flows = world.population_of(code).flows;
        for (now, usual, what) in [
            (flows.births, births, "births"),
            (flows.deaths, deaths, "deaths"),
        ] {
            let percent = i128::from(now) * 100 / usual;
            assert!((92..=108).contains(&percent), "{code} {what}: {percent}%");
        }
    }
}
#[test]
fn a_province_that_changes_hands_takes_its_people_along() {
    let (content, mut world) = campaign("GBR");
    wait(&content, &mut world, 30);
    let moved = world.population_in("GBR.scotland").unwrap().people;
    let (uk, france) = (
        world.countries[&id("GBR")].population.0 as i64,
        world.countries[&id("FRA")].population.0 as i64,
    );
    world.transfer_province("GBR.scotland", "FRA").unwrap();
    wait(&content, &mut world, 1);
    assert_eq!(world.countries[&id("GBR")].population.0 as i64, uk - moved);
    assert_eq!(
        world.countries[&id("FRA")].population.0 as i64,
        france + moved
    );
    // Independence takes them out of every ledger, but not out of the world.
    let total = everybody(&world);
    world
        .transfer_province("GBR.scotland", "GBR.scotland")
        .unwrap();
    wait(&content, &mut world, 1);
    assert_eq!(world.countries[&id("FRA")].population.0 as i64, france);
    assert_eq!(everybody(&world), total);
}
#[test]
fn people_move_between_annexed_land_and_the_rest_without_breaking_the_ledger() {
    let (content, mut world) = campaign("CHN");
    world.transfer_province("MNG", "CHN").unwrap();
    let started = world.population_in("MNG").unwrap().people;
    let (mut came, mut left) = (0, 0);
    // Every day compares the provinces with the ledger of each power.
    for _ in 0..4 {
        wait(&content, &mut world, 30);
        let flows = world.population_in("MNG").unwrap().flows;
        came += flows.came;
        left += flows.left;
    }
    assert!(started > 0 && came + left > 0, "{came} came, {left} left");
}
#[test]
fn a_saved_campaign_continues_with_the_same_people() {
    let (content, mut world) = campaign("FRA");
    wait(&content, &mut world, 45);
    let text = serde_json::to_string(&world).unwrap();
    let mut copy: World = serde_json::from_str(&text).unwrap();
    assert_eq!(copy, world);
    wait(&content, &mut world, 30);
    wait(&content, &mut copy, 30);
    assert_eq!(copy.hash(), world.hash());
}
#[test]
fn the_layer_stays_small() {
    let (_, world) = campaign("GBR");
    let pop = &state(&world).population;
    let bytes = serde_json::to_vec(pop).unwrap().len();
    // Four megabytes for a thousand provinces.
    assert!(bytes / pop.provinces.len() < 4000, "{bytes}");
}

fn order(content: &Content, world: &mut World, order: PopulationOrder) -> Result<(), String> {
    let country = world.player.clone();
    if let Some(n) = world.strategy.as_mut().unwrap().nations.get_mut(&country) {
        n.influence = 60_000;
    }
    world
        .issue(
            content,
            Action::Strategy {
                action: StrategyAction::Population(order),
            },
        )
        .map(|_| ())
}
fn set_law(world: &mut World, code: &str, law: Statute) {
    let p = world
        .strategy
        .as_mut()
        .unwrap()
        .politics
        .countries
        .get_mut(&id(code))
        .unwrap();
    p.laws.insert(law.category(), law);
}
fn year(content: &Content, world: &mut World) {
    wait(content, world, 360);
}
#[test]
fn villages_empty_into_the_towns_and_permits_slow_them() {
    let (content, mut free) = campaign("GBR");
    let mut bound = free.clone();
    set_law(&mut free, "CHN", Statute::FreeResidence);
    set_law(&mut bound, "CHN", Statute::FixedResidence);
    let before = free.population_of("CHN").towns;
    year(&content, &mut free);
    year(&content, &mut bound);
    let (a, b) = (free.population_of("CHN"), bound.population_of("CHN"));
    assert!(
        a.flows.came > 4 * b.flows.came,
        "{} {}",
        a.flows.came,
        b.flows.came
    );
    assert!(a.towns > before);
    // Free movement does not empty the country within a year.
    assert!(a.flows.came < a.people / 20);
}
#[test]
fn the_first_year_of_migration_is_close_to_the_published_balance() {
    let (content, mut world) = campaign("GBR");
    year(&content, &mut world);
    for (code, least, most) in [
        ("USA", 200, 800),
        ("DEU", 0, 400),
        ("MEX", -900, -100),
        ("JPN", -60, 160),
    ] {
        let s = world.population_of(code);
        let net = (s.flows.arrived - s.flows.departed) * 100_000 / s.people;
        assert!((least..=most).contains(&net), "{code}: {net} per 100,000");
    }
}
#[test]
fn closed_borders_and_an_exit_ban_really_stop_people() {
    let (content, mut open) = campaign("DEU");
    let mut shut = open.clone();
    set_law(&mut shut, "DEU", Statute::ClosedBorders);
    order(
        &content,
        &mut shut,
        PopulationOrder::Guard {
            level: GuardLevel::Fortified,
        },
    )
    .unwrap();
    shut.strategy
        .as_mut()
        .unwrap()
        .population
        .countries
        .get_mut("DEU")
        .unwrap()
        .borders
        .quality = 92;
    let mut locked = open.clone();
    set_law(&mut locked, "RUS", Statute::ExitPermits);
    year(&content, &mut open);
    year(&content, &mut shut);
    year(&content, &mut locked);
    // The union still lets its own citizens in.
    let came = |w: &World| w.population_of("DEU").flows.arrived;
    assert!(
        came(&shut) * 2 < came(&open),
        "{} {}",
        came(&shut),
        came(&open)
    );
    let left = |w: &World| w.population_of("RUS").flows.departed;
    assert!(
        left(&locked) * 3 < left(&open) * 2,
        "{} {}",
        left(&locked),
        left(&open)
    );
    // People who may not leave do not love the government for it.
    assert!(locked.population_of("RUS").radical > open.population_of("RUS").radical);
}
#[test]
fn papers_can_be_given_and_people_can_be_expelled() {
    let (content, mut world) = campaign("USA");
    let without = |w: &World| w.population_of("USA").papers[PopPapers::Without as usize];
    let first = without(&world);
    assert!(first > 1_000_000);
    let mut raids = world.clone();
    order(&content, &mut raids, PopulationOrder::Expel { on: true }).unwrap();
    let mexico = raids.population_of("MEX").flows.arrived;
    year(&content, &mut raids);
    assert!(raids.population_of("MEX").flows.arrived > mexico);
    order(&content, &mut world, PopulationOrder::Amnesty).unwrap();
    assert_eq!(without(&world), 0);
    assert!(order(&content, &mut world, PopulationOrder::Amnesty).is_err());
    year(&content, &mut world);
    assert!(without(&world) < without(&raids));
}
#[test]
fn a_later_pension_saves_money_and_makes_people_angry() {
    let (content, mut world) = campaign("DEU");
    let s = *world.pension_scheme("DEU").unwrap();
    let change = |age, benefit, saved| PopulationOrder::Pension {
        age,
        rate: s.rate_goal,
        benefit,
        saved,
    };
    assert!(order(&content, &mut world, change(90, 400, 0)).is_err());
    assert!(order(&content, &mut world, change(66, s.benefit_goal, 900)).is_err());
    assert!(world.pension_forecast("DEU", 67, s.rate_goal, s.benefit_goal, 0) > 0);
    // Saving for the future costs money now.
    assert!(world.pension_forecast("DEU", 63, s.rate_goal, s.benefit_goal, 500) < 0);
    let mut lazy = world.clone();
    order(&content, &mut world, change(67, s.benefit_goal, 0)).unwrap();
    assert!(world.pension_scheme("DEU").unwrap().anger > 10);
    for _ in 0..3 {
        year(&content, &mut world);
        year(&content, &mut lazy);
    }
    assert!(world.pension_year("DEU").gap < lazy.pension_year("DEU").gap);
}
#[test]
fn more_old_people_cost_more() {
    let s = PensionScheme {
        age: 780,
        rate: 180,
        benefit: 450,
        cover: 900,
        ..PensionScheme::default()
    };
    let young = [1000_i64; AGE_BANDS];
    let mut old = young;
    for n in &mut old[13..] {
        *n *= 2;
    }
    assert!(s.year(&old, 7000).gap > s.year(&young, 7000).gap);
}
#[test]
fn serfdom_is_open_only_to_the_worst_and_ruins_whoever_tries_it() {
    let (content, mut world) = campaign("MMR");
    let state = state(&world);
    for (code, p) in &state.politics.countries {
        assert_ne!(p.law(LawCategory::Bondage), Statute::Serfdom, "{code:?}");
        if p.regime.competitive() {
            assert!(p.law_open(Statute::Serfdom).is_err());
            assert!(p.law_open(Statute::BondedLabour).is_err());
        }
    }
    let mut serfs = world.clone();
    set_law(&mut serfs, "MMR", Statute::Serfdom);
    year(&content, &mut world);
    year(&content, &mut serfs);
    assert!(
        serfs.bound_share("MMR").1 > 80,
        "{:?}",
        serfs.bound_share("MMR")
    );
    let (a, b) = (serfs.population_of("MMR"), world.population_of("MMR"));
    assert!(a.living < b.living && a.radical > b.radical);
    assert!(a.flows.departed > b.flows.departed);
    let income = |w: &World| {
        w.strategy.as_ref().unwrap().nations[&id("MMR")]
            .modifiers
            .iter()
            .filter(|m| m.source == "Forced labour")
            .map(|m| m.amount)
            .sum::<i32>()
    };
    assert!(income(&serfs) < income(&world));
}
