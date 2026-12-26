//! The figures that the rest of the campaign reads by group of goods, and what harvests, world
//! events, occupied land, export rules and national reserves do to the economy.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn see(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn days(content: &Content, world: &mut World, count: u32) {
    world.advance(content, DaySpan::new(count)).unwrap();
    world.validate(content).unwrap();
}
fn act(content: &Content, world: &mut World, order: IndustryOrder) -> Result<(), String> {
    let action = StrategyAction::Industry(order);
    let done = world.issue(content, Action::Strategy { action });
    done.map(|_| ()).map_err(|e| e.to_string())
}
fn good(name: &str) -> usize {
    eco_table().good(name).unwrap()
}
fn made(world: &World, land: &str, name: &str) -> i64 {
    see(world).economy.good_report(land, good(name)).made()
}

#[test]
fn the_figures_by_group_are_those_of_the_buildings() {
    let (content, mut world) = campaign("GBR");
    for round in 0..2 {
        let s = see(&world);
        for (code, n) in &s.industry.nations {
            let e = &s.economy;
            for group in Good::ALL {
                let k = group.index();
                if round == 0 {
                    assert_eq!(n.levels[k], industry_profile(code).levels[k], "{code:?}");
                }
                let goods =
                    (0..ECO_GOODS).filter(|g| eco_coarse_good(&eco_table().goods[*g].id) == *group);
                let weekly: i64 = goods.map(|g| e.good_report(&code.0, g).made()).sum();
                let yearly = weekly * ECO_WEEKS / ECO_MILLION;
                assert!(
                    (n.made[k] - yearly).abs() <= yearly / 100 + 1,
                    "{code:?} {group:?}"
                );
            }
            // A country that trades with the world shows it.
            assert!(n.exported.iter().sum::<i64>() > 0, "{code:?}");
            assert!(n.imported.iter().sum::<i64>() > 0, "{code:?}");
        }
        days(&content, &mut world, 35);
    }
}

#[test]
fn new_plants_raise_the_level_of_their_group_and_province() {
    let (content, mut world) = campaign("POL");
    let k = Good::Steel.index();
    let before = see(&world).industry.nations[&id("POL")].levels[k];
    let steelworks = |b: &&mut EcoBuilding| b.info().id == "steelworks";
    let place = {
        let e = &mut state(&mut world).economy;
        let places = e.places.iter_mut().filter(|p| p.land == "POL");
        let (place, b) = places
            .filter_map(|p| Some((p.id.clone(), p.buildings.iter_mut().find(steelworks)?)))
            .max_by_key(|(_, b)| b.size)
            .unwrap();
        b.size *= 2;
        place
    };
    let there = see(&world).province(&place).unwrap().levels[k];
    days(&content, &mut world, 7);
    let s = see(&world);
    assert!(s.industry.nations[&id("POL")].levels[k] > before);
    assert!(s.province(&place).unwrap().levels[k] > there);
}

#[test]
fn occupied_land_makes_less_and_its_goods_grow_dear() {
    let (_, world) = campaign("USA");
    let run = |idle: i64| {
        let mut world = world.clone();
        let places = &mut state(&mut world).economy.places;
        for p in places.iter_mut().filter(|p| p.land == "UKR") {
            p.idle = idle;
        }
        world.run_economy_week();
        let e = &see(&world).economy;
        assert_eq!(world.economy_money(), e.own_money);
        e.good_report("UKR", good("steel")).made()
    };
    let (peace, war) = (run(0), run(700));
    assert!(war * 100 < peace * 35, "{war} of {peace}");
}

#[test]
fn an_oil_squeeze_costs_its_region_output_and_raises_the_price() {
    let (content, calm) = campaign("DEU");
    let mut shaken = calm.clone();
    let land = "KWT".to_string();
    let minors = &content.strategy.as_ref().unwrap().minors;
    let region = &minors.iter().find(|m| m.code == land).unwrap().region;
    state(&mut shaken).industry.events.push(MarketEvent {
        shock: Shock::OilSqueeze,
        region: Some(region.clone()),
        strength: 60,
        warned: CampaignDay::new(0),
        starts: CampaignDay::new(1),
        ends: CampaignDay::new(300),
    });
    let mut calm = calm;
    days(&content, &mut calm, 70);
    days(&content, &mut shaken, 70);
    let (usual, now) = (made(&calm, &land, "oil"), made(&shaken, &land, "oil"));
    assert!(now * 100 < usual * 60, "{land}: {now} of {usual}");
    let price = |w: &World| see(w).industry.prices[Good::Oil.index()];
    assert!(price(&shaken) > price(&calm) + 200);
    // Without the event the wells work as before.
    days(&content, &mut shaken, 300);
    assert!(see(&shaken).industry.events.is_empty());
    assert!(
        see(&shaken).economy.lands[&land].weather.output.is_empty()
            || made(&shaken, &land, "oil") > now
    );
}

#[test]
fn a_ban_keeps_goods_at_home() {
    let (content, mut free) = campaign("RUS");
    let mut shut = free.clone();
    act(
        &content,
        &mut shut,
        IndustryOrder::SetExports {
            good: Good::Gas,
            control: ExportControl::Ban,
        },
    )
    .unwrap();
    days(&content, &mut free, 180);
    days(&content, &mut shut, 180);
    let sold = |w: &World| see(w).economy.lands["RUS"].exports[good("gas")];
    assert!(
        sold(&shut) * 4 < sold(&free),
        "{} of {}",
        sold(&shut),
        sold(&free)
    );
}

#[test]
fn a_reserve_is_bought_in_the_market_and_sold_again() {
    let (content, mut world) = campaign("DEU");
    let order = IndustryOrder::SetReserve {
        good: Good::Gas,
        days: 60,
    };
    act(&content, &mut world, order).unwrap();
    days(&content, &mut world, 182);
    let gas = good("gas") as u8;
    let store = see(&world).economy.lands["DEU"].stores[&gas];
    assert!(store.goal > 0 && store.held * 4 > store.goal, "{store:?}");
    let shown = see(&world).industry.nations[&id("DEU")].stock[Good::Gas.index()];
    assert_eq!(shown, store.held / ECO_MILLION);

    act(
        &content,
        &mut world,
        IndustryOrder::SellReserve { good: Good::Gas },
    )
    .unwrap();
    days(&content, &mut world, 91);
    let left = see(&world).economy.lands["DEU"].stores.get(&gas);
    assert!(left.is_none_or(|s| s.held * 2 < store.held), "{left:?}");
}

#[test]
fn harvests_differ_from_year_to_year_and_country_to_country() {
    let (content, mut world) = campaign("IND");
    assert!(
        see(&world)
            .economy
            .lands
            .values()
            .all(|l| l.weather.crop == 0)
    );
    days(&content, &mut world, 280);
    let e = &see(&world).economy;
    let crops: Vec<i64> = e.lands.values().map(|l| l.weather.crop).collect();
    assert!(crops.iter().any(|c| *c > 20) && crops.iter().any(|c| *c < -20));
    assert!(crops.iter().all(|c| (-110..=50).contains(c)), "{crops:?}");
    let grain = good("grain") as u8;
    for (code, l) in &e.lands {
        let made = l.weather.crop - world.harvest_lost(&id(code));
        let shown = l.weather.output.get(&grain).copied().unwrap_or(0);
        assert_eq!(shown, made, "{code}");
    }
}
