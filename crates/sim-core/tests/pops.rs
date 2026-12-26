//! Pops by profession: money, work, classes and what people buy.
use sim_core::*;
use std::collections::BTreeMap;

fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
    (content, world)
}
fn state(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn wait(content: &Content, world: &mut World, months: u32) {
    for _ in 0..months {
        world.advance(content, DaySpan::new(30)).unwrap();
    }
    world.validate(content).unwrap();
}
fn need(name: &str) -> usize {
    let found = eco_table().needs.iter().position(|n| n.name == name);
    found.unwrap_or_else(|| panic!("no need {name}"))
}
const PLAIN: [i64; ECO_NEEDS] = [ECO_ONE; ECO_NEEDS];
/// What a province orders for each need when the incomes of its pops are changed first.
fn orders(
    pop: &PopulationState,
    place: &str,
    change: impl Fn(&PopTrade) -> i64,
) -> (EcoClassOrders, [i64; ECO_NEEDS]) {
    let mut pop = pop.clone();
    let p = pop.provinces.get_mut(place).unwrap();
    for t in p.communities.iter_mut().flat_map(|c| &mut c.trades) {
        t.income = change(t);
        t.got = t.income;
        t.savings = t.income * ECO_SAVED_WEEKS;
    }
    // Lives follow means a quarter of a level a week.
    let mut out = EcoClassOrders::default();
    for _ in 0..400 {
        out = pop.class_orders(place, &PLAIN);
        for t in pop
            .provinces
            .get_mut(place)
            .unwrap()
            .communities
            .iter_mut()
            .flat_map(|c| &mut c.trades)
        {
            t.got = t.income;
        }
    }
    let sum = std::array::from_fn(|n| out.iter().map(|c| c[n]).sum());
    (out, sum)
}
fn incomes(pop: &PopulationState, place: &str) -> (i64, i64) {
    let trades = || {
        pop.provinces[place]
            .communities
            .iter()
            .flat_map(|c| &c.trades)
    };
    (
        trades().map(|t| t.income).sum(),
        trades().map(|t| i64::from(t.workers)).sum(),
    )
}

#[test]
fn no_dollar_appears_or_vanishes_while_people_live_move_and_die() {
    let (content, mut world) = campaign("DEU");
    let first = world.economy_money();
    for _ in 0..13 {
        world.advance(&content, DaySpan::new(30)).unwrap();
        assert_eq!(world.economy_money(), first, "day {}", world.day.units());
    }
}
#[test]
fn everybody_who_works_has_one_profession() {
    let (content, mut world) = campaign("IND");
    let check = |world: &World| {
        for (id, p) in &state(world).population.provinces {
            for c in p.communities.iter().filter(|_| p.market.is_some()) {
                let sum: i64 = c.trades.iter().map(|t| i64::from(t.workers)).sum();
                assert_eq!(sum, c.labour(), "{} in {id}", c.people.id());
                assert!(c.trades.is_sorted_by_key(|t| t.job));
            }
        }
    };
    check(&world);
    wait(&content, &mut world, 7);
    check(&world);
}
#[test]
fn no_more_people_are_at_work_than_live_there() {
    let (content, mut world) = campaign("POL");
    wait(&content, &mut world, 4);
    let s = state(&world);
    for place in &s.economy.places {
        let Some(p) = s.population.provinces.get(&place.id) else {
            continue;
        };
        let staff: i64 = place.buildings.iter().map(|b| b.staff).sum();
        assert!(
            staff <= p.labour(),
            "{}: {staff} of {}",
            place.id,
            p.labour()
        );
    }
}
#[test]
fn a_saved_campaign_keeps_every_purse() {
    let (content, mut world) = campaign("GBR");
    wait(&content, &mut world, 2);
    let text = serde_json::to_string(&state(&world).population).unwrap();
    let back: PopulationState = serde_json::from_str(&text).unwrap();
    assert_eq!(back.purse(), state(&world).population.purse());
    assert_eq!(serde_json::to_string(&back).unwrap(), text);
}
#[test]
fn the_same_income_shared_differently_buys_different_things() {
    let (_, world) = campaign("POL");
    let pop = &state(&world).population;
    let place = "POL.masovia";
    let (all, workers) = incomes(pop, place);
    let (_, as_is) = orders(pop, place, |t| t.income);
    let (_, alike) = orders(pop, place, |t| all * i64::from(t.workers) / workers);
    let (before, after): (i64, i64) = (as_is.iter().sum(), alike.iter().sum());
    assert!(
        (before - after).abs() * 100 < before * 6,
        "{before} {after}"
    );
    let luxury = need("Luxury");
    assert!(
        alike[luxury] * 10 < as_is[luxury] * 8,
        "{as_is:?} {alike:?}"
    );
    let food = need("Basic food");
    assert!(alike[food] > as_is[food]);
}
#[test]
fn a_growing_middle_class_wants_cars_machines_travel_and_services() {
    let (_, world) = campaign("CHN");
    let pop = &state(&world).population;
    let place = state(&world)
        .provinces_of("CHN")
        .map(|(id, _)| id)
        .max_by_key(|id| pop.provinces[*id].count())
        .unwrap();
    // Everybody but the owners earns three times as much.
    let richer = |t: &PopTrade| t.income * if t.job < 2 { 1 } else { 3 };
    let (poor, before) = orders(pop, place, |t| t.income);
    let (rich, after) = orders(pop, place, richer);
    let middle = WealthClass::Middle as usize;
    let sum = |o: &EcoClassOrders| o[middle].iter().sum::<i64>();
    assert!(sum(&rich) > sum(&poor) * 3);
    let times = |name: &str| after[need(name)] * 100 / before[need(name)].max(1);
    // Against all spending, which grows by less than three times.
    let all = after.iter().sum::<i64>() * 100 / before.iter().sum::<i64>();
    assert!(all > 200, "{all}");
    for name in ["Cars", "Appliances and electronics", "Leisure"] {
        assert!(times(name) > all, "{name}: {} of {all}", times(name));
    }
    // Buses, haircuts and meals out are bought by the poor as well, and still grow more
    // than food.
    for name in ["Getting about", "Everyday services"] {
        assert!(times(name) > 250, "{name}: {}", times(name));
        assert!(times(name) > times("Basic food"), "{name}");
    }
    assert!(times("Basic food") < all * 3 / 4, "{}", times("Basic food"));
}
/// Dollars ordered of single goods: the usual mix of each need, weighed by who buys.
fn goods(orders: &EcoClassOrders) -> BTreeMap<&'static str, i64> {
    let table = eco_table();
    let mut out: BTreeMap<&str, i64> = BTreeMap::new();
    for (class, row) in orders.iter().enumerate() {
        for (need, order) in table.needs.iter().zip(row) {
            let weigh = |&(g, usual): &(usize, i64)| {
                let id = table.goods[g].id.as_str();
                (id, usual * eco_class_weight(id)[class])
            };
            let all: i64 = need.goods.iter().map(|g| weigh(g).1).sum();
            for (id, part) in need.goods.iter().map(weigh) {
                *out.entry(id).or_default() += order * part / all.max(1);
            }
        }
    }
    out
}
#[test]
fn a_middle_class_buys_cars_and_travel_and_the_poor_buy_staples_and_clothes() {
    let (_, world) = campaign("CHN");
    let pop = &state(&world).population;
    let place = state(&world)
        .provinces_of("CHN")
        .map(|(id, _)| id)
        .max_by_key(|id| pop.provinces[*id].count())
        .unwrap();
    // The same province with everybody at the income of a middle class, and with everybody
    // but the owners at a third of what they have.
    let now = goods(&orders(pop, place, |t| t.income).0);
    let (all, workers) = incomes(pop, place);
    let middle = goods(&orders(pop, place, |t| all * 4 * i64::from(t.workers) / workers).0);
    let poor = goods(&orders(pop, place, |t| t.income / if t.job < 2 { 1 } else { 3 }).0);
    let part = |o: &BTreeMap<&str, i64>, id: &str| o[id] * 1_000_000 / o.values().sum::<i64>();
    for id in ["cars", "electronics", "computers", "software", "business"] {
        assert!(middle[id] > now[id] * 4, "{id}: {} {}", middle[id], now[id]);
        assert!(part(&middle, id) > part(&now, id), "{id}");
        assert!(part(&poor, id) < part(&now, id), "{id}");
    }
    assert!(middle["transport"] > now["transport"] * 2);
    // Staples and everyday clothes take a larger part of what the poor spend.
    for id in ["grain", "groceries", "clothes"] {
        assert!(part(&poor, id) > part(&now, id), "{id}");
        assert!(part(&middle, id) < part(&now, id), "{id}");
    }
}
#[test]
fn taxing_the_rich_for_pensions_moves_orders_from_luxury_to_food_heat_and_health() {
    let (_, world) = campaign("BRA");
    let pop = &state(&world).population;
    let trades_of = |place: &str| {
        let homes = &pop.provinces[place].communities;
        homes.iter().flat_map(|c| &c.trades)
    };
    let rich = |t: &PopTrade| t.wealth >= 5000;
    // Nobody is rich in the poorer provinces.
    let place = state(&world)
        .provinces_of("BRA")
        .map(|(place, _)| place)
        .find(|place| trades_of(place).any(rich))
        .expect("rich Brazilians");
    let trades = || trades_of(place);
    let poor = |t: &PopTrade| t.wealth < 2500;
    let tax: i64 = trades()
        .filter(|t| rich(t))
        .map(|t| t.income * 3 / 10)
        .sum();
    let heads: i64 = trades()
        .filter(|t| poor(t))
        .map(|t| i64::from(t.workers))
        .sum();
    assert!(tax > 0 && heads > 0);
    let taxed = |t: &PopTrade| {
        if rich(t) {
            t.income - t.income * 3 / 10
        } else if poor(t) {
            t.income + tax * i64::from(t.workers) / heads
        } else {
            t.income
        }
    };
    let (_, before) = orders(pop, place, |t| t.income);
    let (_, after) = orders(pop, place, taxed);
    assert!(after[need("Luxury")] < before[need("Luxury")]);
    for name in ["Basic food", "Heating and power"] {
        assert!(after[need(name)] > before[need(name)], "{name}");
    }
    // The rich buy much health care as well, so the gain is seen among those who receive.
    let (_, before) = orders(pop, place, |t| if poor(t) { t.income } else { 0 });
    let (_, after) = orders(pop, place, |t| if poor(t) { taxed(t) } else { 0 });
    let health = need("Health");
    let sum = |o: &[i64; ECO_NEEDS]| o.iter().sum::<i64>();
    assert!(after[health] > before[health]);
    // Of every dollar more, a larger part goes to health than of the dollars they had.
    assert!(after[health] * sum(&before) > before[health] * sum(&after));
}
#[test]
fn every_country_has_its_own_lower_middle_and_upper_class() {
    let (_, world) = campaign("USA");
    let share = |code: &str| state(&world).population.class_shares(code);
    for code in world.countries.keys() {
        let [lower, middle, upper] = share(&code.0);
        // The most in North Korea, where few have an office or a business.
        assert!((250..=870).contains(&lower), "{code:?} {lower}");
        assert!((100..=650).contains(&middle), "{code:?} {middle}");
        // Few in Finland or Japan live off what they own, and fewer still where the state takes
        // over three quarters of the profits, as in Cuba and Saudi Arabia. The best paid managers
        // and engineers belong to the upper class everywhere.
        let (mut profit, mut public) = (0, 0);
        let places = state(&world).economy.places_of(&code.0);
        for b in places.flat_map(|p| &p.buildings) {
            if !b.is_informal() && !b.info().public() {
                profit += b.profit.max(0);
                public += b.profit.max(0) * b.state / 1000;
            }
        }
        let least = if public * 4 > profit * 3 { 2 } else { 5 };
        assert!((least..=120).contains(&upper), "{code:?} {upper}");
        let rows = world.trades_in(&code.0);
        let owner = |r: &TradeView| r.job == eco_job::CAPITALIST && r.class == WealthClass::Upper;
        assert!(rows.iter().any(owner), "{code:?} has no owners");
    }
    let (usa, india) = (share("USA"), share("IND"));
    assert!(usa[0] >= 300, "{usa:?}");
    assert!(india[0] > usa[0] && india[1] < usa[1], "{india:?} {usa:?}");
    assert_eq!(world.class_history("USA"), [usa, usa]);
}
#[test]
fn class_follows_the_country_and_wealth_follows_the_world() {
    let (_, world) = campaign("USA");
    let row = |code: &str, job: usize| {
        let rows = world.trades_in(code);
        rows.into_iter().find(|r| r.job == job).unwrap()
    };
    // An American labourer can buy more than an Indian clerk, and still stands lower at home.
    let (labourer, clerk) = (row("USA", eco_job::LABOURER), row("IND", eco_job::CLERK));
    assert!(labourer.wealth > clerk.wealth);
    assert_eq!(labourer.class, WealthClass::Lower);
    assert_eq!(clerk.class, WealthClass::Middle);
    for (job, percent, class) in [
        (eco_job::CAPITALIST, 300, WealthClass::Upper),
        (eco_job::CAPITALIST, 150, WealthClass::Middle),
        (eco_job::CLERK, 60, WealthClass::Lower),
        (eco_job::OPERATOR, 160, WealthClass::Middle),
        (eco_job::OPERATOR, 900, WealthClass::Middle),
        (eco_job::MANAGER, 520, WealthClass::Upper),
        (eco_job::BOUND, 900, WealthClass::Lower),
    ] {
        assert_eq!(WealthClass::at_home(job, percent), class, "{job} {percent}");
    }
}
#[test]
fn age_and_climate_change_what_people_need() {
    let (_, world) = campaign("RUS");
    let pop = &state(&world).population;
    let place = state(&world).provinces_of("RUS").next().unwrap().0;
    let aged = |from: std::ops::Range<usize>, to: usize| {
        let mut pop = pop.clone();
        for c in &mut pop.provinces.get_mut(place).unwrap().communities {
            for i in from.clone() {
                // Dependants change their age; the workforce stays as it is.
                c.ages[to] += std::mem::take(&mut c.ages[i]);
            }
        }
        orders(&pop, place, |t| t.income).1
    };
    let (old, young) = (aged(0..3, 15), aged(13..17, 1));
    let share = |o: &[i64; ECO_NEEDS], name: &str| o[need(name)] * 1000 / o.iter().sum::<i64>();
    assert!(share(&old, "Health") > share(&young, "Health"));
    assert!(share(&young, "Learning") > share(&old, "Learning"));
}
#[test]
fn faiths_and_peoples_have_their_own_tastes() {
    let (_, world) = campaign("IND");
    let pop = &state(&world).population;
    let good = |id: &str| eco_table().good(id).unwrap();
    let (kashmir, orissa) = (pop.tastes("IND.kashmir"), pop.tastes("IND.orissa"));
    assert!(kashmir[good("meat")] > orissa[good("meat")]);
    assert!(kashmir[good("alcohol")] < orissa[good("alcohol")]);
    assert_eq!(kashmir[good("steel")], 1000);
}
#[test]
fn the_market_hears_what_each_class_wants() {
    let (content, mut world) = campaign("DEU");
    world.advance(&content, DaySpan::new(7)).unwrap();
    let classes = |code: &str| state(&world).economy.lands[code].classes[need("Basic food")];
    let (india, germany) = (classes("IND"), classes("DEU"));
    assert!(india[0] > 800 && germany[0] < 200, "{india:?} {germany:?}");
    assert!(germany[2] > india[2], "{india:?} {germany:?}");
}
#[test]
fn soldiers_killed_in_a_war_leave_their_communities() {
    let (content, mut world) = campaign("RUS");
    let mut quiet = world.clone();
    let pop = &mut world.strategy.as_mut().unwrap().population;
    pop.countries.get_mut("RUS").unwrap().fallen = 40_000;
    let first = world.economy_money();
    for w in [&mut world, &mut quiet] {
        w.advance(&content, DaySpan::new(1)).unwrap();
        w.validate(&content).unwrap();
    }
    let count = |w: &World| w.population_of("RUS").people;
    assert_eq!(count(&quiet) - count(&world), 40_000);
    let old = |w: &World| w.population_of("RUS").ages[8..].iter().sum::<i64>();
    assert_eq!(old(&quiet), old(&world));
    assert_eq!(world.economy_money(), first);
}
#[test]
fn a_profession_shows_what_it_earns_and_buys() {
    let (content, mut world) = campaign("POL");
    wait(&content, &mut world, 1);
    let rows = world.trades_in("POL");
    assert!(rows.len() > 10);
    assert!(rows.is_sorted_by_key(|r| -r.wealth));
    let people: i64 = rows.iter().map(|r| r.people).sum();
    let all = world.population_of("POL").people;
    assert!((all - people).abs() < all / 1000, "{people} of {all}");
    let row = |job: usize| rows.iter().find(|r| r.job == job).unwrap();
    let (clerk, manager) = (row(eco_job::CLERK), row(eco_job::MANAGER));
    assert!(manager.each(manager.income) > clerk.each(clerk.income));
    let share = |r: &TradeView, name: &str| r.wants[need(name)] * 1000 / r.income.max(1);
    assert!(share(clerk, "Basic food") > share(manager, "Basic food"));
    let one = world.trades_in("POL.masovia");
    assert!(one.iter().map(|r| r.workers).sum::<i64>() < clerk.workers * 10);
}
#[test]
fn professions_vote_differently_and_together_make_the_polls() {
    let (_, world) = campaign("GBR");
    let me = CountryId("GBR".into());
    let p = world.politics_of(&me).unwrap();
    let vote = |job: usize, party: &PartyId| {
        let votes = world.profession_vote(&me, job);
        votes.iter().find(|(x, _)| x == party).map_or(0, |x| x.1)
    };
    let big = |right: bool| {
        p.parties
            .iter()
            .filter(|x| (x.economy > 0) == right)
            .max_by_key(|x| x.support)
            .unwrap()
    };
    let (left, right) = (big(false), big(true));
    assert!(vote(eco_job::LABOURER, &left.id) > vote(eco_job::CAPITALIST, &left.id) + 50);
    assert!(vote(eco_job::CAPITALIST, &right.id) > vote(eco_job::LABOURER, &right.id) + 50);
    // Everybody together votes as the polls say.
    let rows = world.trades_in("GBR");
    let all: i64 = rows.iter().map(|r| r.people).sum();
    for x in &p.parties {
        let sum: i64 = rows
            .iter()
            .map(|r| r.people * i64::from(vote(r.job, &x.id)))
            .sum();
        let polls = i64::from(x.support);
        assert!(
            (sum / all - polls).abs() <= 12,
            "{}: {} {polls}",
            x.name,
            sum / all
        );
    }
    // Nobody votes between parties where there is only one.
    assert!(
        world
            .profession_vote(&CountryId("PRK".into()), eco_job::CLERK)
            .is_empty()
    );
}
#[test]
fn parties_gain_when_the_people_behind_them_grow_in_number() {
    let (_, mut world) = campaign("GBR");
    let me = CountryId("GBR".into());
    let party = {
        let p = world.politics_of(&me).unwrap();
        let left = p.parties.iter().filter(|x| x.economy < 0);
        left.max_by_key(|x| x.support).unwrap().id.clone()
    };
    let score = |w: &World| {
        w.support_reasons(&me, &party)
            .into_iter()
            .find(|r| r.0 == "Professions and classes")
            .map_or(0, |r| r.1)
    };
    assert_eq!(score(&world), 0, "nothing has changed on the first day");
    let labour = world.pop_voice(&me)[GroupKind::Labour as usize];
    let book = |w: &mut World| {
        let pop = &mut w.strategy.as_mut().unwrap().population;
        pop.countries.get_mut("GBR").unwrap().cells.clone()
    };
    let mut cells = book(&mut world);
    // A fifth of the people leave the offices for the building sites.
    let (from, to) = (
        eco_job::CLERK * WEALTH_CLASSES + 1,
        eco_job::LABOURER * WEALTH_CLASSES,
    );
    let moved = cells[from].min(2000);
    assert!(moved > 1000);
    cells[from] -= moved;
    cells[to] += moved;
    let pop = &mut world.strategy.as_mut().unwrap().population;
    pop.countries.get_mut("GBR").unwrap().cells = cells;
    let now = score(&world);
    assert!((3..=150).contains(&now), "{now}");
    assert!(world.pop_voice(&me)[GroupKind::Labour as usize] > labour);
}
#[test]
fn support_follows_the_old_and_the_jobless_and_money_from_abroad_follows_those_who_left() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = World::new(&content, CountryId("POL".into()), 2000).unwrap();
    w.advance(&content, DaySpan::new(60)).unwrap();
    let money = w.economy_money();
    let place = "POL.masovia";
    let (mut poor, mut rich) = (w.clone(), w.clone());
    // Everybody over fifty in one province is over seventy from now on, and twice as many
    // relatives live abroad.
    let pop = &mut poor.strategy.as_mut().unwrap().population;
    for c in &mut pop.provinces.get_mut(place).unwrap().communities {
        let moved: u32 = c.ages[10..14].iter().sum();
        c.ages[10..14].fill(0);
        c.ages[14] += moved;
    }
    for b in pop.countries.values_mut() {
        b.sent_told /= 2;
    }
    for world in [&mut poor, &mut rich] {
        world.advance(&content, DaySpan::new(35)).unwrap();
        assert_eq!(world.economy_money(), money);
    }
    rich.validate(&content).unwrap();
    let land = |w: &World| w.strategy.as_ref().unwrap().economy.lands["POL"].clone();
    let (a, b) = (land(&poor), land(&rich));
    assert_eq!(a.elders.values().sum::<i64>(), 1_000_000);
    assert!(
        a.elders[place] > b.elders[place],
        "{:?} {:?}",
        a.elders,
        b.elders
    );
    assert!(a.sent_home > b.sent_home && b.sent_home > 0);
}
/// The upper class buys for itself even where no profession is rich as a whole.
#[test]
fn the_best_paid_of_a_profession_buy_as_the_upper_class() {
    let (_, world) = campaign("USA");
    let spent = |code: &str| {
        let mut pop = state(&world).population.clone();
        let mut sums = [0; WEALTH_CLASSES];
        let places: Vec<String> = (state(&world).economy.places_of(code))
            .map(|p| p.id.clone())
            .collect();
        for place in places {
            for (sum, by) in sums.iter_mut().zip(pop.class_orders(&place, &PLAIN)) {
                *sum += by.iter().sum::<i64>();
            }
        }
        let all = sums.iter().sum::<i64>();
        sums.map(|v| v * 1000 / all)
    };
    let (finland, germany, china) = (spent("FIN")[2], spent("DEU")[2], spent("CHN")[2]);
    assert!(finland > 100 && germany > finland, "{finland} {germany}");
    assert!(china < 50, "{china}");
}
