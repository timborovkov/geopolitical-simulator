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
        let rate = (s.year.came - s.year.left).abs() * 1000 / s.people;
        assert!(rate <= 12, "{place}: {rate} per thousand a year");
    }
}
#[test]
fn families_and_the_old_leave_the_dearest_cities_and_the_young_move_in() {
    let (content, mut world) = campaign("GBR");
    let old = |w: &World, place: &str| {
        let s = w.population_in(place).unwrap();
        s.ages[13..].iter().sum::<i64>() * 10_000 / s.people
    };
    let before = old(&world, "GBR.london") - old(&world, "GBR.south_east");
    wait(&content, &mut world, 360);
    let rate = |place: &str| {
        let s = world.population_in(place).unwrap();
        (s.year.came - s.year.left) * 10_000 / s.people
    };
    // London and Paris grow, but not at the cost of the rest of the country.
    for place in ["GBR.london", "FRA.ile_de_france"] {
        assert!((-80..=5).contains(&rate(place)), "{place} {}", rate(place));
        let year = world.population_in(place).unwrap().year;
        let others = year.births - year.deaths + year.arrived - year.departed;
        assert!(
            others > 0 && others + year.came - year.left > 0,
            "{place} {year:?}"
        );
    }
    assert!(rate("GBR.south_east") > 0);
    // Cities of poorer countries still draw people in.
    assert!(rate("POL.masovia") > 0 && rate("IND.maharashtra") > 0);
    let after = old(&world, "GBR.london") - old(&world, "GBR.south_east");
    // London opens four points younger than its surroundings, and both streams together keep it so.
    assert!((-450..=-350).contains(&before), "{before}");
    assert!((after - before).abs() <= 20, "{after} {before}");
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
        // A farm also employs drivers, clerks and a manager, who have those professions.
        let on_farms: i64 = state(&world)
            .economy
            .places_of(code)
            .flat_map(|p| &p.buildings)
            .filter(|b| b.info().sector() == 0)
            .map(|b| b.staff)
            .sum();
        let published = facts.work[0] * 1000 / all;
        near(
            on_farms * 1000 / busy,
            published,
            6,
            "people at work on farms",
        );
        let hands = s.work[PopJob::Farm as usize] * 1000 / busy;
        assert!(hands <= published + 6, "{code}: {hands} of {published}");
        // Those who work the land themselves are as many as farms, forests and boats have posts
        // for: few where machines do the work, as in the forests of Sweden.
        let posts: i64 = state(&world)
            .economy
            .places_of(code)
            .flat_map(|p| &p.buildings)
            .filter(|b| b.info().sector() == 0)
            .map(|b| {
                let r = b.recipe();
                let by_hand = [eco_job::FARMER, eco_job::LABOURER, eco_job::INFORMAL];
                b.staff * by_hand.iter().map(|j| r.posts[*j]).sum::<i64>() / r.all_posts
            })
            .sum();
        let posts = posts * 1000 / busy;
        near(hands, posts, 6 + posts / 50, "farm hands");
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
    let mut pop = state(&world).population.clone();
    let bytes = |pop: &PopulationState| serde_json::to_vec(pop).unwrap().len();
    let all = bytes(&pop);
    for c in pop.provinces.values_mut().flat_map(|p| &mut p.communities) {
        c.trades.clear();
    }
    // Four megabytes for a thousand provinces, and as much again for professions and purses.
    let people = bytes(&pop);
    assert!(people / pop.provinces.len() < 4000, "{people}");
    assert!(
        (all - people) / pop.provinces.len() < 4000,
        "{all} {people}"
    );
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
/// A war once drove a third of Pakistan abroad within seven months, millions of them overseas.
#[test]
fn even_the_worst_year_does_not_empty_a_country() {
    let (content, mut world) = campaign("GBR");
    let first = world.population_of("PAK").people;
    let mut left = 0;
    for _ in 0..12 {
        let state = world.strategy.as_mut().unwrap();
        // Hunger: the country was used to far more food than it now gets.
        let pop = &mut *state.population;
        pop.countries.get_mut("PAK").unwrap().fed = 200;
        for p in (pop.provinces.values_mut()).filter(|p| p.counted_for == "PAK") {
            for c in &mut p.communities {
                c.living = 5;
            }
        }
        world.advance(&content, DaySpan::new(30)).unwrap();
        let months = &world.strategy.as_ref().unwrap().population.countries["PAK"].months;
        left += months.last().unwrap().departed;
    }
    assert!(left > first / 50, "{left} of {first}");
    assert!(left < first / 7, "{left} of {first}");
    let went = &world.strategy.as_ref().unwrap().population.countries["PAK"].went_to;
    let near: i64 = (["IND", "CHN", "IRN"].iter())
        .filter_map(|c| went.get(*c))
        .sum();
    let all: i64 = went.values().sum();
    assert!(near * 2 > all, "{near} of {all} to the neighbours");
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
    // Free workers earn a little more when hands are scarce, serfs lose far more than that.
    let wealth = |w: &World| {
        let rows = w.trades_in("MMR");
        let people: i64 = rows.iter().map(|r| r.people).sum();
        rows.iter().map(|r| r.wealth * r.people).sum::<i64>() / people
    };
    let (with, without) = (wealth(&serfs), wealth(&world));
    assert!(with < without, "{with} {without}");
    assert!(a.living <= b.living && a.radical > b.radical);
    assert!(a.flows.departed > b.flows.departed);
    // The landowner takes a part of what serfs earn.
    let earns = |job: usize| {
        let of = |t: &&PopTrade| usize::from(t.job) == job;
        let homes = serfs
            .strategy
            .as_ref()
            .unwrap()
            .population
            .provinces
            .values();
        let trades: Vec<_> = (homes.filter(|p| p.counted_for == "MMR"))
            .flat_map(|p| &p.communities)
            .flat_map(|c| c.trades.iter().filter(of))
            .collect();
        let heads: i64 = trades.iter().map(|t| i64::from(t.workers)).sum();
        trades.iter().map(|t| t.income).sum::<i64>() * 100 / heads
    };
    assert!(earns(eco_job::BOUND) * 10 < earns(eco_job::FARMER) * 9);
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
#[test]
fn a_new_campaign_already_knows_its_yearly_rates() {
    let (content, mut world) = campaign("GBR");
    let first = world.population_of("GBR").year;
    assert!(
        first.births > 600_000 && first.deaths > 500_000,
        "{first:?}"
    );
    let place = world.strategy.as_ref().unwrap().population.provinces.iter();
    let of_places: i64 = place
        .filter(|(_, p)| p.counted_for == "GBR")
        .map(|(id, _)| world.population_in(id).unwrap().year.births)
        .sum();
    assert!((of_places - first.births).abs() < first.births / 100);
    // One month kept up for a year says nearly the same.
    wait(&content, &mut world, 30);
    let month = world.population_of("GBR");
    assert_eq!(month.year.births, month.flows.births * 12);
    assert!((month.year.births - first.births).abs() < first.births / 10);
}
#[test]
fn numbers_of_people_are_rounded_to_the_nearest() {
    for (n, text) in [
        (58_860_000, "58.9 million"),
        (999_600, "1.0 million"),
        (12_700, "13,000"),
        (1_234, "1,234"),
    ] {
        assert_eq!(count_text(n), text);
    }
}
#[test]
fn provinces_open_with_their_own_ages_and_countries_keep_theirs() {
    let (_, world) = campaign("GBR");
    // Thousandths of the people below fifteen, and from sixty-five on.
    let shares = |s: &PopulationSummary| {
        let of = |r: std::ops::Range<usize>| s.ages[r].iter().sum::<i64>() * 1000 / s.people;
        (of(0..3), of(13..17))
    };
    let at = |place: &str| shares(&world.population_in(place).unwrap());
    let ((young, old), (_, usual)) = (at("USA.florida"), at("USA.california"));
    assert!(old > usual * 5 / 4, "Florida {old}, California {usual}");
    assert!(young < 220, "{young}");
    let (caucasus, moscow) = (at("RUS.north_caucasus").0, at("RUS.moscow").0);
    assert!(caucasus > moscow * 3 / 2, "{caucasus} {moscow}");
    for code in ["USA", "IND", "RUS", "POL"] {
        let s = world.population_of(code);
        let known = land_facts(code).unwrap().ages;
        for (n, want) in s.ages.iter().zip(known) {
            let is = n * 10_000 / s.people;
            assert!((is - want).abs() <= 3, "{code}: {is}, not {want}");
        }
    }
    assert!(has_own_ages("IND.kerala"));
    assert!(!has_own_ages("TUR.istanbul"));
}
#[test]
fn state_support_goes_to_the_old_the_young_and_the_jobless() {
    let (_, world) = campaign("DEU");
    let mut pops = state(&world).population.clone();
    let place = "USA.florida";
    let before = pops.provinces[place].clone();
    let purse = pops.purse();
    assert_eq!(pops.help(place, 10_000_000), Some(0));
    assert_eq!(pops.purse(), purse + 10_000_000);
    // What one worker of a profession got, in cents.
    let gain = |idle: bool| {
        let (mut heads, mut sum) = (0, 0);
        for (old, new) in before
            .communities
            .iter()
            .zip(&pops.provinces[place].communities)
        {
            let without = old.papers == PopPapers::Without;
            for (a, b) in old.trades.iter().zip(&new.trades) {
                assert!(!without || a.savings == b.savings);
                if (usize::from(a.job) == eco_job::IDLE) == idle && !without {
                    heads += i64::from(a.workers);
                    sum += b.savings - a.savings;
                }
            }
        }
        sum * 100 / heads.max(1)
    };
    assert!(
        gain(true) > gain(false) * 3 / 2,
        "{} {}",
        gain(true),
        gain(false)
    );
}
#[test]
fn a_barred_country_bars_back_until_the_door_opens_again() {
    let (content, mut world) = campaign("USA");
    let bar = |rule| PopulationOrder::Visa {
        country: "BRA".into(),
        rule,
    };
    let answer = |w: &World| {
        let b = w.border_service("BRA").unwrap();
        b.visas.get("USA").copied()
    };
    order(&content, &mut world, bar(VisaRule::Barred)).unwrap();
    assert_eq!(answer(&world), None);
    let mut months = 0;
    while answer(&world).is_none() {
        wait(&content, &mut world, 30);
        months += 1;
        assert!(months < 60, "Brazil never answers");
    }
    assert_eq!(answer(&world), Some(VisaRule::Barred));
    order(&content, &mut world, bar(VisaRule::Usual)).unwrap();
    months = 0;
    while answer(&world).is_some() {
        wait(&content, &mut world, 30);
        months += 1;
        assert!(months < 60, "Brazil never opens again");
    }
}
