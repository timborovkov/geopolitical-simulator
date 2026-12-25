//! What a government can order in the economy: sites, methods, owners, subsidies and duties.
use sim_core::*;
use std::sync::OnceLock;

fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| Content::grand_strategy_bundled().unwrap())
}
fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn world(code: &str) -> World {
    World::new(content(), id(code), 2000).unwrap()
}
fn economy(world: &World) -> &EcoState {
    &world.strategy.as_ref().unwrap().economy
}
fn land<'a>(world: &'a World, code: &str) -> &'a EcoLand {
    &economy(world).lands[code]
}
fn order(world: &mut World, order: EcoOrder) -> Result<(), String> {
    let action = Action::Strategy {
        action: StrategyAction::Economy(order),
    };
    world.issue(content(), action)
}
fn weeks(world: &mut World, n: u32) {
    world.advance(content(), DaySpan::new(n * 7)).unwrap();
}
fn build(place: &str, kind: &str, levels: i32) -> EcoOrder {
    EcoOrder::Build {
        place: place.into(),
        kind: kind.into(),
        levels,
    }
}
fn kind(id: &str) -> usize {
    eco_table().kind(id).unwrap()
}
/// The province of a country with most people.
fn capital(world: &World, code: &str) -> String {
    let places = economy(world).places_of(code);
    let staff = |p: &EcoPlace| p.buildings.iter().map(|b| b.staff).sum::<i64>();
    places.max_by_key(|p| staff(p)).unwrap().id.clone()
}

#[test]
fn an_ordered_site_is_paid_by_the_state_opens_and_hires() {
    let mut w = world("POL");
    let place = capital(&w, "POL");
    let at = kind("textile_mill");
    let size = |w: &World| {
        let p = economy(w).place(&place).unwrap();
        p.building(at)
            .map_or((0, 0, 0), |b| (b.size, b.state, b.staff))
    };
    let before = size(&w);
    order(&mut w, build(&place, "textile_mill", 2)).unwrap();
    let site = land(&w, "POL").queue.iter().find(|q| q.ordered).unwrap();
    assert_eq!((site.size, site.private), (200, false));
    weeks(&mut w, 3);
    let site = land(&w, "POL").queue.iter().find(|q| q.ordered).unwrap();
    assert!(site.done > 0 && site.done < site.points / 2);
    let told = |e: &Event| e.text.starts_with("Construction complete: ");
    let open = |w: &World| w.events.iter().any(|e| e.country == w.player && told(e));
    // The mill may give up a few empty posts meanwhile; the site itself adds all it promised.
    let mut last = size(&w);
    for _ in 0..25 {
        if open(&w) {
            break;
        }
        last = size(&w);
        weeks(&mut w, 1);
    }
    assert!(open(&w));
    let after = size(&w);
    assert!(after.0 >= last.0 + 199, "{last:?} {after:?}");
    assert!(after.1 > before.1, "the state owns what it paid for");
    let owned = economy(&w).all_money() - economy(&w).all_issued();
    assert_eq!(owned, economy(&w).own_money);
}
#[test]
fn land_and_deposits_limit_what_can_be_built() {
    let mut w = world("POL");
    let inland = economy(&w)
        .places_of("POL")
        .find(|p| !province_has_coast(&p.id))
        .unwrap()
        .id
        .clone();
    let coast = order(&mut w, build(&inland, "port", 1)).unwrap_err();
    assert!(coast.contains("no coast"), "{coast}");
    let ore = economy(&w)
        .places_of("POL")
        .find(|p| !p.limits.contains_key("deposit:uranium"))
        .unwrap()
        .id
        .clone();
    assert!(order(&mut w, build(&ore, "uranium_mine", 1)).is_err());
    assert!(order(&mut w, build("DEU", "port", 1)).is_err());
    for p in &economy(&w).places {
        for k in &eco_table().kinds {
            assert!(p.room_for(k, &[]) >= 0, "{} {}", p.id, k.id);
        }
    }
}
#[test]
fn the_queue_can_be_reordered_and_shortened() {
    let mut w = world("POL");
    let place = capital(&w, "POL");
    order(&mut w, build(&place, "textile_mill", 1)).unwrap();
    order(&mut w, build(&place, "furniture_works", 1)).unwrap();
    let ids = |w: &World| -> Vec<u64> {
        let queue = land(w, "POL").queue.iter();
        queue.filter(|q| q.ordered).map(|q| q.id).collect()
    };
    let [a, b] = ids(&w)[..] else { panic!() };
    order(&mut w, EcoOrder::First { project: b }).unwrap();
    assert_eq!(ids(&w), [b, a]);
    assert!(order(&mut w, EcoOrder::First { project: b }).is_err());
    order(&mut w, EcoOrder::Cancel { project: b }).unwrap();
    assert_eq!(ids(&w), [a]);
    let private = land(&w, "POL").queue.iter().find(|q| q.private);
    if let Some(project) = private.map(|q| q.id) {
        assert!(order(&mut w, EcoOrder::Cancel { project }).is_err());
    }
}
#[test]
fn methods_wait_for_their_technology_and_stay_as_chosen() {
    let mut w = world("POL");
    let choose = |m: Option<u8>| EcoOrder::Method {
        kind: "food_works".into(),
        group: 2,
        method: m,
    };
    let robots = order(&mut w, choose(Some(2))).unwrap_err();
    assert!(robots.contains("Industrial Robotics"), "{robots}");
    let e = &mut w.strategy.as_mut().unwrap().economy;
    e.lands
        .get_mut("POL")
        .unwrap()
        .known
        .insert("automation".into());
    order(&mut w, choose(Some(1))).unwrap();
    // New machines for all food works of the country take the building budget about a year.
    weeks(&mut w, 52);
    let all = |w: &World, fixed: bool| {
        let mut list = economy(w)
            .places_of("POL")
            .filter_map(|p| p.building(kind("food_works")));
        list.all(|b| b.fixed == fixed && (!fixed || b.method[2] == 1))
    };
    assert!(all(&w, true));
    order(&mut w, choose(None)).unwrap();
    assert!(all(&w, false));
}
#[test]
fn subsidies_pay_losses_and_keep_people_at_work() {
    let mut w = world("CHN");
    let at = kind("steelworks");
    let ruin = |w: &mut World| {
        let e = &mut w.strategy.as_mut().unwrap().economy;
        for p in e.places.iter_mut().filter(|p| p.land == "CHN") {
            for b in p.buildings.iter_mut().filter(|b| usize::from(b.kind) == at) {
                b.skill /= 20;
            }
        }
    };
    let staff = |w: &World| -> i64 {
        let list = economy(w).places_of("CHN").filter_map(|p| p.building(at));
        list.map(|b| b.staff).sum()
    };
    let mut alone = w.clone();
    ruin(&mut alone);
    ruin(&mut w);
    let subsidise = |on| EcoOrder::Subsidise {
        kind: "steelworks".into(),
        on,
    };
    order(&mut w, subsidise(true)).unwrap();
    assert!(order(&mut w, subsidise(true)).is_err());
    weeks(&mut w, 40);
    weeks(&mut alone, 40);
    assert!(staff(&w) > staff(&alone), "{} {}", staff(&w), staff(&alone));
    assert!(land(&w, "CHN").flows.grants > 0);
    assert_eq!(land(&alone, "CHN").flows.grants, 0);
}
#[test]
fn a_business_can_change_hands_and_its_profits_with_it() {
    let mut w = world("CHN");
    weeks(&mut w, 8);
    let places = economy(&w).places_of("CHN");
    let works = places.filter_map(|p| Some((p, p.building(kind("furniture_works"))?)));
    let place = works.max_by_key(|(_, b)| b.profit).unwrap().0.id.clone();
    let at = kind("furniture_works");
    let taking = EcoOrder::Nationalise {
        place: place.clone(),
        kind: "furniture_works".into(),
    };
    let nation = w.strategy.as_mut().unwrap().nations.get_mut(&id("CHN"));
    nation.unwrap().influence += 5000;
    let before = w.countries[&id("CHN")].accounts.clone();
    order(&mut w, taking.clone()).unwrap();
    let after = w.countries[&id("CHN")].accounts.clone();
    let paid = before.treasury.0 - after.treasury.0;
    assert!(paid > 0);
    assert_eq!(after.firms.0 - before.firms.0, paid);
    let state = |w: &World| {
        economy(w)
            .place(&place)
            .unwrap()
            .building(at)
            .unwrap()
            .state
    };
    assert_eq!(state(&w), 1000);
    assert!(order(&mut w, taking).is_err());
    weeks(&mut w, 8);
    assert!(land(&w, "CHN").flows.state_gains > 0);
    let selling = EcoOrder::Privatise {
        place: place.clone(),
        kind: "furniture_works".into(),
    };
    // Investors may have to save first; the law is not in the way.
    match order(&mut w, selling) {
        Ok(()) => assert_eq!(state(&w), 0),
        Err(why) => assert!(why.starts_with("Investors have"), "{why}"),
    }
}
#[test]
fn without_officials_and_orders_nothing_is_spent_on_building() {
    let mut w = world("POL");
    order(&mut w, EcoOrder::Officials { on: false }).unwrap();
    weeks(&mut w, 2);
    let done = |w: &World| -> i64 {
        let queue = land(w, "POL").queue.iter().filter(|q| !q.private);
        queue.map(|q| q.done).sum()
    };
    let before = done(&w);
    weeks(&mut w, 4);
    assert_eq!(done(&w), before);
    let spend = land(&w, "POL").works;
    order(&mut w, EcoOrder::Works { percent: 200 }).unwrap();
    assert_eq!(land(&w, "POL").works, spend * 2);
    assert!(order(&mut w, EcoOrder::Works { percent: 200 }).is_err());
    assert!(order(&mut w, EcoOrder::Works { percent: 999 }).is_err());
}
#[test]
fn a_duty_of_ones_own_brings_money_and_keeps_goods_out() {
    let mut w = world("POL");
    let mut free = w.clone();
    let g = eco_table().good("cars").unwrap();
    let border = |import, export| EcoOrder::Border {
        good: "cars".into(),
        import,
        export,
    };
    let mut paid = w.clone();
    order(&mut w, border(80, 0)).unwrap();
    order(&mut paid, border(0, -20)).unwrap();
    assert!(order(&mut w, border(80, 0)).is_err());
    assert!(order(&mut w, border(900, 0)).is_err());
    for w in [&mut w, &mut paid, &mut free] {
        weeks(w, 26);
    }
    let imports = |w: &World| land(w, "POL").imports[g];
    let exports = |w: &World| land(w, "POL").exports[g];
    assert!(imports(&w) < imports(&free));
    assert!(land(&w, "POL").flows.duties > land(&free, "POL").flows.duties);
    assert!(exports(&paid) > exports(&free));
    let mut member = world("DEU");
    let refused = order(&mut member, border(10, 0)).unwrap_err();
    assert!(refused.contains("customs union"), "{refused}");
}
#[test]
fn research_opens_methods_and_raises_output_over_time() {
    let mut w = world("CHN");
    let plain = w.clone();
    let key = eco_tech_for("robotics").unwrap().key;
    let nation = w
        .strategy
        .as_mut()
        .unwrap()
        .industry
        .nations
        .get_mut(&id("CHN"));
    nation.unwrap().research.known.insert(key.into());
    let mut plain = plain;
    weeks(&mut w, 60);
    weeks(&mut plain, 60);
    assert!(land(&w, "CHN").known.contains("robotics"));
    let promised = |w: &World| land(w, "CHN").offers.values().sum::<i64>();
    let gives = tech(key).unwrap().effects.iter();
    if gives.clone().any(|e| matches!(e, TechEffect::Output(..))) {
        assert!(promised(&w) > promised(&plain));
    }
}
#[test]
fn investors_found_businesses_that_a_province_did_not_have() {
    let start = EcoState::opening(&eco_world_seeds());
    let mut s = start.clone();
    for _ in 0..104 {
        s.run_week();
    }
    let new = s.places.iter().zip(&start.places).flat_map(|(now, then)| {
        now.buildings
            .iter()
            .filter(|b| b.size > 1 && then.building(b.kind.into()).is_none())
    });
    let new = new.count();
    assert!(new > 20, "{new}");
    assert_eq!(
        s.all_money() - s.all_issued(),
        start.all_money() - start.all_issued()
    );
}
#[test]
fn a_closed_strait_keeps_oil_away_and_makes_it_dearer() {
    let content = content();
    let mut calm = world("IRN");
    let mut shut = calm.clone();
    shut.issue(
        content,
        Action::Strategy {
            action: StrategyAction::Route(RouteOrder::Obstruct {
                strait: Strait::Hormuz,
                measure: StraitMeasure::Close,
            }),
        },
    )
    .unwrap();
    for w in [&mut calm, &mut shut] {
        weeks(w, 16);
    }
    let oil = eco_table().good("oil").unwrap();
    let away = |w: &World, code: &str| {
        let border = &land(w, code).border;
        let kept = border.no_sellers.get(&(oil as u8)).copied();
        kept.unwrap_or_default()
    };
    assert!(away(&shut, "JPN") > away(&calm, "JPN") + 100);
    let stuck = |w: &World| land(w, "SAU").border.stuck(oil);
    assert!(stuck(&shut) > stuck(&calm) + 100);
    let price = |w: &World| w.eco_price("JPN", oil);
    assert!(
        price(&shut) > price(&calm) * 103 / 100,
        "{} against {}",
        price(&shut),
        price(&calm)
    );
    assert!(land(&shut, "SAU").exports[oil] < land(&calm, "SAU").exports[oil]);
}
