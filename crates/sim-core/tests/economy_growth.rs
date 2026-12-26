//! Growth has causes: more people, more buildings, better tools that somebody pays for, and
//! buyers. Without them output per head stands still.
use sim_core::*;
use std::sync::OnceLock;

fn opening() -> &'static EcoState {
    static STATE: OnceLock<EcoState> = OnceLock::new();
    // As campaigns open: savers abroad lend what the trade of the first week needs.
    STATE.get_or_init(|| {
        let mut state = EcoState::opening(&eco_world_seeds());
        state.look_ahead();
        state
    })
}
fn run(weeks: u32, mut each: impl FnMut(&mut EcoState)) -> EcoState {
    let mut s = opening().clone();
    for _ in 0..weeks {
        each(&mut s);
        s.run_week();
    }
    s
}
fn good(id: &str) -> usize {
    eco_table().good(id).unwrap()
}
fn real(s: &EcoState, code: &str) -> i64 {
    s.lands[code].flows.real
}
fn idle(s: &EcoState, code: &str) -> i64 {
    let homes = s.places_of(code).map(|p| &s.people.0[&p.id]);
    homes.map(|h| h.folk[eco_job::IDLE].workers).sum()
}
/// People at work in one kind of building.
fn staff(s: &EcoState, code: &str, kind: &str) -> i64 {
    let at = eco_table().kind(kind).unwrap();
    let all = s.places_of(code).filter_map(|p| p.building(at));
    all.map(|b| b.staff).sum()
}
/// Nobody builds or renews anything in a country.
fn build_nothing(s: &mut EcoState, code: &str) {
    let l = s.lands.get_mut(code).unwrap();
    l.queue.clear();
    l.officials = false;
    // Homes get what the state would have spent on building.
    l.transfers += std::mem::take(&mut l.works);
    l.reinvest = 0;
    l.invest = 0;
    l.weather.invest = -1000;
    // What nobody invests goes back into use.
    l.treasury += std::mem::take(&mut l.pool);
}

#[test]
fn without_building_output_per_head_stands_still() {
    const LANDS: [&str; 4] = ["USA", "CHN", "IND", "POL"];
    // Builders lose their work in the first year; after that nothing is left to change.
    let mut s = run(52, |s| LANDS.iter().for_each(|c| build_nothing(s, c)));
    let first = s.clone();
    for _ in 0..52 * 5 {
        LANDS.iter().for_each(|c| build_nothing(&mut s, c));
        s.run_week();
    }
    for code in LANDS {
        let years = &s.lands[code].growth.years;
        // Worn-out machines are still replaced and paid for. Who leads has nothing newer to put in
        // their place; the others get a little of what the leaders use already.
        let made: Vec<i32> = years.iter().map(|y| y.methods).collect();
        let most = if code == "USA" { 5 } else { 200 };
        assert!(
            made.iter().all(|m| (0..=most).contains(m)),
            "{code}: {made:?}"
        );
        let change = real(&s, code) * 100 / real(&first, code);
        let top = if code == "USA" { 104 } else { 110 };
        assert!((85..=top).contains(&change), "{code}: {change}%");
    }
}
#[test]
fn the_account_of_growth_adds_up() {
    let s = run(52 * 3, |_| {});
    for (code, l) in &s.lands {
        assert_eq!(l.growth.years.len(), 2, "{code}");
        for y in &l.growth.years {
            let parts = y.people + y.capacity + y.methods + y.usage;
            assert!((y.all - parts).abs() <= 2, "{code}: {y:?}");
        }
    }
}
#[test]
fn who_builds_more_eats_less_now_and_makes_more_later() {
    let saver = |s: &mut EcoState| {
        let l = s.lands.get_mut("IND").unwrap();
        l.reinvest = 9500;
    };
    let homes = |s: &EcoState| {
        let l = &s.lands["IND"];
        l.flows.homes * 1000 / l.flows.gdp
    };
    let (soon, plain) = (run(52, saver), run(52, |_| {}));
    assert!(
        homes(&soon) < homes(&plain),
        "{} {}",
        homes(&soon),
        homes(&plain)
    );
    let (late, plain) = (run(52 * 7, saver), run(52 * 7, |_| {}));
    let (more, less) = (real(&late, "IND"), real(&plain, "IND"));
    assert!(more * 100 > less * 103, "{more} against {less}");
}
#[test]
fn lost_buyers_abroad_cost_output_and_jobs() {
    let clothes = good("clothes");
    let shut = run(52, |s| {
        for l in s.lands.values_mut() {
            l.border.no_sellers.insert(clothes as u8, 1000);
        }
    });
    let plain = run(52, |_| {});
    let made = |s: &EcoState| staff(s, "BGD", "textile_mill");
    assert!(made(&shut) * 10 < made(&plain) * 9);
    assert!(real(&shut, "BGD") < real(&plain, "BGD"));
}
#[test]
fn more_mills_without_more_buyers_lower_prices_and_staffing() {
    let at = eco_table().kind("cement_works").unwrap();
    let cement = eco_table().kinds[at].main;
    let more = run(40, |s| {
        if s.week > 0 {
            return;
        }
        for p in s.places.iter_mut().filter(|p| p.land == "IND") {
            for b in p.buildings.iter_mut().filter(|b| usize::from(b.kind) == at) {
                b.size *= 2;
            }
        }
    });
    let plain = run(40, |_| {});
    let price = |s: &EcoState| s.market_of("IND").unwrap().prices[cement];
    let filled = |s: &EcoState| {
        let all = s.places_of("IND").filter_map(|p| p.building(at));
        let (n, of) = all.fold((0, 0), |(n, of), b| (n + b.staff, of + b.posts()));
        n * 1000 / of.max(1)
    };
    assert!(price(&more) < price(&plain));
    assert!(filled(&more) < filled(&plain));
}
#[test]
fn more_people_without_more_buildings_make_less_each() {
    let crowd = |s: &mut EcoState| {
        if s.week != 0 {
            return;
        }
        let homes: Vec<_> = s.places_of("EGY").map(|p| p.id.clone()).collect();
        for id in homes {
            let h = &s.people.0[&id];
            let (n, labour, school) = (h.people, h.labour(), h.schooling);
            s.count_people(&id, n * 6 / 5, labour * 6 / 5, school);
        }
    };
    let (more, plain) = (run(52, crowd), run(52, |_| {}));
    let heads = |s: &EcoState| s.people_in("EGY");
    assert!(real(&more, "EGY") > real(&plain, "EGY") || idle(&more, "EGY") > idle(&plain, "EGY"));
    let each = |s: &EcoState| real(s, "EGY") * 1000 / heads(s);
    assert!(each(&more) < each(&plain));
}
#[test]
fn schooling_pays_only_after_years() {
    let taught = |s: &mut EcoState| {
        if s.week != 0 {
            return;
        }
        let homes: Vec<_> = s.places_of("PAK").map(|p| p.id.clone()).collect();
        for id in homes {
            let h = &s.people.0[&id];
            let (n, labour) = (h.people, h.labour());
            s.count_people(&id, n, labour, 900);
        }
    };
    let gain = |weeks| {
        // A single week swings by more than schooling adds, so whole years are compared.
        let made = |teach: bool| {
            let mut sum = 0;
            run(weeks, |s| {
                if teach {
                    taught(s);
                }
                if s.week + 52 >= weeks {
                    sum += real(s, "PAK");
                }
            });
            sum
        };
        let (a, b) = (made(true), made(false));
        (a - b) * 1000 / b
    };
    let (soon, late) = (gain(13), gain(52 * 6));
    assert!(soon < 10, "{soon} per mille in a quarter");
    assert!(
        late > 10 && late > soon * 2,
        "{late} per mille in six years"
    );
}
#[test]
fn research_pays_only_through_machines_that_somebody_buys() {
    let offer = |s: &mut EcoState| {
        let l = s.lands.get_mut("DEU").unwrap();
        for k in 0..eco_table().kinds.len() {
            l.offers.insert(k as u8, 200_000);
        }
    };
    let idle = |s: &mut EcoState| build_nothing(s, "DEU");
    let both = |s: &mut EcoState| {
        offer(s);
        idle(s);
    };
    // Nothing in the first weeks, whatever has been found out.
    assert_eq!(real(&run(10, both), "DEU"), real(&run(10, idle), "DEU"));
    // Where nobody invests it comes in only as fast as machines wear out.
    let gain =
        |a: &EcoState, b: &EcoState| (real(a, "DEU") - real(b, "DEU")) * 1000 / real(b, "DEU");
    let slow = gain(&run(52 * 4, both), &run(52 * 4, idle));
    let fast = gain(&run(52 * 4, offer), &run(52 * 4, |_| {}));
    assert!((1..70).contains(&slow), "{slow} per mille in four years");
    assert!(fast > slow, "{fast} and {slow} per mille in four years");
}
#[test]
fn new_demand_raises_the_price_then_the_staff_then_the_mills() {
    let at = eco_table().kind("textile_mill").unwrap();
    let goods = eco_table().kinds[at].main;
    let meets = |n: &EcoNeed| n.goods.iter().any(|g| g.0 == goods);
    let need = eco_table().needs.iter().position(meets).unwrap();
    let wanted = |s: &mut EcoState| {
        if s.week == 0 {
            for l in s.lands.values_mut() {
                l.habits[need] = l.habits[need] * 3 / 2;
            }
        }
    };
    let seen = |s: &EcoState| {
        let mills = s.places.iter().filter_map(|p| p.building(at));
        let (size, staff) = mills.fold((0, 0), |(a, b), m| (a + m.size, b + m.staff));
        [s.market_of("POL").unwrap().prices[goods], staff, size]
    };
    // Thousandths above the same world without the new demand.
    let above = |weeks| {
        let (a, b) = (seen(&run(weeks, wanted)), seen(&run(weeks, |_| {})));
        [0, 1, 2].map(|i| (a[i] - b[i]) * 1000 / b[i])
    };
    let (soon, late) = (above(6), above(52 * 3));
    assert!(soon[0] > 20 && soon[2] < soon[0] / 2, "{soon:?}");
    assert!(
        late[1] > soon[1] && late[2] > soon[2] && late[2] > 20,
        "{late:?}"
    );
}
#[test]
fn a_richer_middle_class_wants_cars_appliances_and_services() {
    let richer = run(3, |s| {
        if s.week == 0 {
            for p in s.places.iter().filter(|p| p.land == "BRA") {
                for f in &mut s.people.0.get_mut(&p.id).unwrap().folk {
                    f.wealth = f.wealth * 13 / 10;
                }
            }
        }
    });
    let plain = run(3, |_| {});
    let more = |id: &str| {
        let bought = |s: &EcoState| s.market_of("BRA").unwrap().buys[good(id)];
        bought(&richer) * 1000 / bought(&plain)
    };
    let bread = more("grain").max(1000);
    for id in ["cars", "appliances"] {
        assert!(more(id) > bread + 30, "{id}: {} against {bread}", more(id));
    }
}
#[test]
fn currencies_move_against_each_other_and_not_all_the_same_way() {
    let mut e = opening().clone();
    // Gifts that nobody in the world gives lift every currency at once.
    for _ in 0..104 {
        for l in e.lands.values_mut() {
            l.aid = l.flows.imports / 20;
        }
        e.run_week();
    }
    let trade = |l: &EcoLand| (l.flows.imports + l.flows.exports) / 1000;
    let all: i64 = e.lands.values().map(trade).sum();
    let mean = e.lands.values().map(|l| l.rate * trade(l)).sum::<i64>() / all;
    assert!((9_800..=10_200).contains(&mean), "{mean}");
    assert!(e.lands.values().any(|l| (l.rate - mean).abs() > 100));
}
