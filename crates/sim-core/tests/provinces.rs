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
fn act(order: ProvinceOrder) -> Action {
    Action::Strategy {
        action: StrategyAction::Province(order),
    }
}
fn quote(
    content: &Content,
    world: &World,
    who: &str,
    order: ProvinceOrder,
) -> Result<Quote, String> {
    world.strategy_quote(content, &id(who), &StrategyAction::Province(order))
}
fn enrich(world: &mut World, who: &str) {
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&id(who))
        .unwrap()
        .influence = 30_000;
}
/// Days pass; whatever asks for an answer is left to its deadline.
fn wait(content: &Content, world: &mut World, days: u32) {
    let mut left = days;
    while left > 0 {
        let step = left.min(30);
        world.advance(content, DaySpan::new(step)).unwrap();
        left -= step;
    }
    world.validate(content).unwrap();
}
fn parts_sum_to_the_whole(world: &World) {
    for (country, n) in &state(world).industry.nations {
        let mut sum = [0; GOODS];
        for (key, p) in state(world).provinces_of(&country.0) {
            if province_profile(key).is_some() {
                for (a, b) in sum.iter_mut().zip(p.levels) {
                    *a += b;
                }
            }
        }
        assert_eq!(sum, n.levels, "{}", country.0);
    }
}

#[test]
fn every_reference_division_belongs_to_exactly_one_province() {
    let text = include_str!("../../../data/administrative-references-10m.json");
    let atlas: serde_json::Value = serde_json::from_str(text).unwrap();
    let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for p in province_profiles() {
        *count.entry(p.country.0.as_str()).or_default() += 1;
        for d in &p.divisions {
            assert!(owner.insert(d, &p.country.0).is_none(), "{d} is used twice");
        }
    }
    // Countries that became playable later have a file each.
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/playable");
    let added: Vec<serde_json::Value> = added_powers()
        .map(|code| {
            let file = format!("{folder}/{code}-divisions-10m.json");
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
        })
        .collect();
    // Countries from the tables share one file.
    let world: serde_json::Value = serde_json::from_str(include_str!(
        "../../../data/playable/world-divisions-10m.json"
    ))
    .unwrap();
    let rows: Vec<_> = (std::iter::once(&atlas).chain(&added).chain([&world]))
        .flat_map(|a| a["subdivisions"].as_array().unwrap())
        .collect();
    assert_eq!(rows.len(), owner.len());
    for row in rows {
        let country = row["country"].as_str().unwrap();
        assert_eq!(owner.get(row["id"].as_str().unwrap()), Some(&country));
    }
    let content = Content::grand_strategy_world().unwrap();
    assert_eq!(
        count.len(),
        content.strategy.as_ref().unwrap().nations.len()
    );
    for (country, n) in count {
        let usual = if is_world_power(country) {
            1..=12
        } else {
            6..=20
        };
        assert!(usual.contains(&n), "{country} has {n}");
        let rows = province_profiles()
            .iter()
            .filter(|p| p.country.0 == country);
        let (people, economy) = rows.fold((0, 0), |s, p| (s.0 + p.people, s.1 + p.economy));
        assert_eq!((people, economy), (1000, 1000), "{country}");
    }
}
#[test]
fn disputed_places_are_nobodys_prize() {
    for p in province_profiles() {
        assert!(!p.name.contains("Taiwan"));
        // Crimea is Ukrainian: a province of Ukraine and of nobody else.
        let crimea = p.name.contains("Crimea") || p.name.contains("Sevastopol");
        assert!(!crimea || p.country.0 == "UKR", "{:?}", p.country);
        for division in ["RUS-283", "RUS-5482"] {
            let inside = p.divisions.iter().any(|d| d == division);
            assert!(!inside || p.country.0 == "UKR", "{:?}", p.country);
        }
    }
    // Both divisions lie in one ordinary province of Ukraine, whatever their file codes.
    let crimea = province_profile("UKR.crimea").unwrap();
    assert_eq!(crimea.name, "Crimea and Sevastopol");
    assert_eq!(crimea.divisions, ["RUS-283", "RUS-5482"]);
    assert_eq!(province_neighbours("UKR.crimea"), ["UKR.black_sea"]);
    for player in ["GBR", "RUS", "UKR"] {
        let (_, world) = campaign(player);
        assert_eq!(state(&world).province_holder("UKR.crimea"), Some("UKR"));
        assert!(world.occupied_provinces().is_empty());
    }
    let (_, world) = campaign("GBR");
    assert_eq!(state(&world).province_holder("TWN"), Some("TWN"));
}
#[test]
fn the_opening_spreads_the_national_industry() {
    let (content, world) = campaign("GBR");
    parts_sum_to_the_whole(&world);
    let s = state(&world);
    let scotland = s.province("GBR.scotland").unwrap();
    let london = s.province("GBR.london").unwrap();
    assert!(scotland.levels[Good::Oil.index()] > 0);
    assert_eq!(london.levels[Good::Oil.index()], 0);
    assert!(london.levels[Good::Services.index()] > scotland.levels[Good::Services.index()]);
    for n in &content.strategy.as_ref().unwrap().nations {
        assert_eq!(
            world.province_bonus(&n.country),
            [0; GOODS],
            "{}",
            n.country.0
        );
    }
    assert_eq!(
        s.provinces.provinces.len(),
        province_profiles()
            .iter()
            .filter(|p| s.nations.contains_key(&p.country))
            .count()
            + s.minors.len()
    );
}
#[test]
fn an_order_without_a_place_gets_a_sensible_one() {
    let (content, mut world) = campaign("USA");
    let order = StrategyAction::Industry(IndustryOrder::Expand {
        good: Good::Vehicles,
    });
    world
        .issue(&content, Action::Strategy { action: order })
        .unwrap();
    let site = state(&world)
        .provinces
        .sites
        .values()
        .next()
        .unwrap()
        .clone();
    assert!(
        province_profile(&site.province)
            .unwrap()
            .special(Good::Vehicles),
        "{site:?}"
    );
    let best = &world.province_choices(&id("USA"), Good::Vehicles)[0];
    assert!(best.room > 0);
}
#[test]
fn a_chosen_province_gets_the_factory() {
    let (content, mut world) = campaign("GBR");
    let place = "GBR.wales".to_string();
    let before = state(&world).province(&place).unwrap().levels;
    let k = Good::Steel.index();
    let order = ProvinceOrder::Build {
        province: place.clone(),
        good: Good::Steel,
    };
    let days = quote(&content, &world, "GBR", order.clone())
        .unwrap()
        .days
        .unwrap();
    world.issue(&content, act(order)).unwrap();
    wait(&content, &mut world, days + 5);
    assert_eq!(
        state(&world).province(&place).unwrap().levels[k],
        before[k] + 1
    );
    parts_sum_to_the_whole(&world);
}
#[test]
fn building_has_limits_that_are_explained() {
    let (content, mut world) = campaign("GBR");
    let refuse = |w: &World, order| quote(&content, w, "GBR", order).unwrap_err();
    let build = |province: &str, good| ProvinceOrder::Build {
        province: province.into(),
        good,
    };
    assert!(refuse(&world, build("GBR.london", Good::Oil)).contains("worth digging"));
    assert!(refuse(&world, build("FRA.brittany", Good::Grain)).contains("not yours"));
    assert!(refuse(&world, build("nowhere", Good::Grain)).contains("Unknown"));
    let port = ProvinceOrder::Improve {
        province: "GBR.west_midlands".into(),
        work: ProvinceWork::Port,
    };
    assert!(refuse(&world, port).contains("no coast"));
    let s = &mut **world.strategy.as_mut().unwrap();
    s.provinces.provinces.get_mut("GBR.wales").unwrap().founded = -20;
    assert!(refuse(&world, build("GBR.wales", Good::Steel)).contains("full"));
}
#[test]
fn roads_cost_first_and_pay_later() {
    let (content, mut world) = campaign("GBR");
    let place = "GBR.wales".to_string();
    let order = ProvinceOrder::Improve {
        province: place.clone(),
        work: ProvinceWork::Rail,
    };
    let q = quote(&content, &world, "GBR", order.clone()).unwrap();
    assert!(q.cash.0 > 0);
    let cash = world.countries[&id("GBR")].available_cash().0;
    let was = state(&world).province(&place).unwrap().clone();
    let room = state(&world).provinces.capacity(&place);
    world.issue(&content, act(order.clone())).unwrap();
    assert_eq!(
        cash - world.countries[&id("GBR")].available_cash().0,
        q.cash.0
    );
    let steel = Good::Steel.index();
    assert!(
        world.province_bonus(&id("GBR"))[steel] <= 0,
        "the road is still a trench"
    );
    assert!(
        quote(&content, &world, "GBR", order)
            .unwrap_err()
            .contains("One project")
    );
    // A setback may add up to the wait and the delay it brings.
    wait(&content, &mut world, q.days.unwrap() + 200);
    let now = state(&world).province(&place).unwrap();
    assert_eq!(now.infrastructure, was.infrastructure + 7);
    assert_eq!(now.stages, [1, 0, 0]);
    assert!(state(&world).provinces.capacity(&place) > room);
}
#[test]
fn a_setback_asks_and_every_answer_works() {
    for answer in ProvinceAnswer::ALL {
        let (content, mut world) = campaign("GBR");
        let place = "GBR.scotland".to_string();
        let order = ProvinceOrder::Improve {
            province: place.clone(),
            work: ProvinceWork::Grid,
        };
        world.issue(&content, act(order)).unwrap();
        let day = world.day;
        let w = &mut world.strategy.as_mut().unwrap().provinces.projects[0];
        w.trouble = Some((ProvinceTrouble::Court, day));
        w.tested = true;
        let (project, days) = (w.id, w.days);
        wait(&content, &mut world, 20);
        assert_eq!(
            state(&world).provinces.projects[0].done,
            0,
            "work stands still"
        );
        let was = state(&world).province(&place).unwrap().infrastructure;
        world
            .issue(
                &content,
                act(ProvinceOrder::Settle {
                    project,
                    answer: *answer,
                }),
            )
            .unwrap();
        let extra = if *answer == ProvinceAnswer::Wait {
            120
        } else {
            0
        };
        assert_eq!(state(&world).provinces.projects[0].days, days + extra);
        wait(&content, &mut world, days + extra);
        let gain = if *answer == ProvinceAnswer::Cut { 2 } else { 4 };
        assert_eq!(
            state(&world).province(&place).unwrap().infrastructure,
            was + gain
        );
    }
}
#[test]
fn an_unanswered_setback_settles_itself() {
    let (content, mut world) = campaign("GBR");
    let order = ProvinceOrder::Improve {
        province: "GBR.scotland".into(),
        work: ProvinceWork::Rail,
    };
    world.issue(&content, act(order)).unwrap();
    let day = world.day;
    world.strategy.as_mut().unwrap().provinces.projects[0].trouble =
        Some((ProvinceTrouble::Strike, day));
    wait(&content, &mut world, SETBACK_DAYS + 2);
    let w = &state(&world).provinces.projects[0];
    assert!(w.trouble.is_none() && w.done > 0);
}
#[test]
fn a_province_changes_hands_with_its_industry() {
    let (content, mut world) = campaign("GBR");
    let total = |w: &World, c: &str| state(w).industry.nations[&id(c)].levels.iter().sum::<i32>();
    let moved = state(&world)
        .province("GBR.northern_ireland")
        .unwrap()
        .industry();
    let (gbr, fra) = (total(&world, "GBR"), total(&world, "FRA"));
    world
        .transfer_province("GBR.northern_ireland", "IRL")
        .unwrap();
    assert_eq!(
        state(&world).province_holder("GBR.northern_ireland"),
        Some("IRL")
    );
    assert_eq!(total(&world, "GBR"), gbr - moved);
    world
        .transfer_province("GBR.northern_ireland", "FRA")
        .unwrap();
    assert_eq!(total(&world, "FRA"), fra + moved);
    assert!(
        world
            .transfer_province("GBR.northern_ireland", "XXX")
            .is_err()
    );
    wait(&content, &mut world, 95);
    parts_sum_to_the_whole(&world);
}
#[test]
fn building_in_a_smaller_state_buys_influence() {
    let (content, mut world) = campaign("FRA");
    enrich(&mut world, "FRA");
    let code = "CIV";
    let own = |w: &World| {
        state(w).minors[code]
            .influence
            .get(&id("FRA"))
            .copied()
            .unwrap_or(0)
    };
    let before = own(&world);
    let offer = |terms| ProvinceOrder::Offer {
        province: code.into(),
        work: ProvinceWork::Port,
        terms,
    };
    let inland = ProvinceOrder::Offer {
        province: "MDA".into(),
        work: ProvinceWork::Port,
        terms: ProvinceTerms::Loan,
    };
    let refused = quote(&content, &world, "FRA", inland).unwrap_err();
    assert!(refused.contains("no coast"), "{refused}");
    let q = quote(&content, &world, "FRA", offer(ProvinceTerms::Loan)).unwrap();
    assert!(q.acceptance.is_none());
    world
        .issue(&content, act(offer(ProvinceTerms::Loan)))
        .unwrap();
    assert!(own(&world) > before);
    let lease = state(&world).provinces.leases[0].clone();
    assert_eq!(lease.yearly, q.cash.0 * 11 / 100);
    assert!(lease.starts > world.day);
    assert!(quote(&content, &world, "FRA", offer(ProvinceTerms::Grant)).is_err());
    // The deal dies when the state falls apart.
    world
        .strategy
        .as_mut()
        .unwrap()
        .minors
        .get_mut(code)
        .unwrap()
        .stability = 5;
    wait(&content, &mut world, 31);
    assert!(state(&world).provinces.leases.is_empty());
}
#[test]
fn powers_weigh_an_offer_and_the_player_answers_in_person() {
    let (content, mut world) = campaign("IND");
    let offer = ProvinceOrder::Offer {
        province: "IND.bihar".into(),
        work: ProvinceWork::Rail,
        terms: ProvinceTerms::Concession,
    };
    let q = quote(&content, &world, "JPN", offer.clone()).unwrap();
    assert!(q.acceptance.is_none(), "the player decides");
    enrich(&mut world, "JPN");
    let expires = CampaignDay::new(world.day.units() + PROVINCE_OFFER_DAYS);
    let s = &mut **world.strategy.as_mut().unwrap();
    s.provinces.offers.push(ProvinceOffer {
        id: s.next_id,
        from: id("JPN"),
        province: "IND.bihar".into(),
        work: ProvinceWork::Rail,
        terms: ProvinceTerms::Concession,
        cost: q.cash.0,
        expires,
    });
    s.next_id += 1;
    let o = state(&world).provinces.offers[0].clone();
    assert!(!world.province_host_lines(&content, &o).is_empty());
    let answer = |accept| {
        act(ProvinceOrder::Answer {
            offer: o.id,
            accept,
        })
    };
    let mut refused = world.clone();
    refused.issue(&content, answer(false)).unwrap();
    assert!(
        state(&refused).provinces.offers.is_empty()
            && state(&refused).provinces.projects.is_empty()
    );
    let cash = world.countries[&id("IND")].available_cash().0;
    world.issue(&content, answer(true)).unwrap();
    assert_eq!(
        world.countries[&id("IND")].available_cash().0,
        cash,
        "Japan pays"
    );
    let s = state(&world);
    assert_eq!(s.provinces.projects[0].payer, id("JPN"));
    assert_eq!(s.provinces.leases[0].host, "IND");
    let mut late = refused;
    late.strategy.as_mut().unwrap().provinces.offers.push(o);
    wait(&content, &mut late, PROVINCE_OFFER_DAYS + 1);
    assert!(state(&late).provinces.offers.is_empty(), "offers expire");
    // Another power answers through reasons the player can read.
    let to_russia = ProvinceOrder::Offer {
        province: "RUS.yakutia".into(),
        work: ProvinceWork::Rail,
        terms: ProvinceTerms::Grant,
    };
    let q = quote(&content, &world, "IND", to_russia).map(|q| q.acceptance.unwrap().reasons.len());
    assert!(q.is_ok_and(|n| n >= 3) || cash < 10_000);
}
#[test]
fn a_breakthrough_occupies_the_nearest_provinces() {
    let (content, mut world) = campaign("RUS");
    assert!(world.occupied_provinces().is_empty());
    let declare = StrategyAction::DeclareWar {
        target: id("CHN"),
        goal: WarGoal::Humiliate,
    };
    enrich(&mut world, "RUS");
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&id("RUS"))
        .unwrap()
        .readiness = 80;
    // The two begin the century as partners; this one has fallen out.
    for r in &mut world.strategy.as_mut().unwrap().relations {
        if [&r.a, &r.b].map(|c| c.0.as_str()) == ["CHN", "RUS"] {
            r.pacts.clear();
            r.opinion = -60;
        }
    }
    world
        .issue(&content, Action::Strategy { action: declare })
        .unwrap();
    wait(&content, &mut world, 3);
    let fronts = &mut world.strategy.as_mut().unwrap().theatre.fronts;
    let front = fronts
        .iter_mut()
        .find(|f| f.kind == FrontKind::Land)
        .expect("a land front");
    front.sides = [id("RUS"), id("CHN")];
    front.progress = 60;
    wait(&content, &mut world, 1);
    let held = world.occupied_provinces();
    assert!((3..=8).contains(&held.len()), "{held:?}");
    assert!(held.contains_key("CHN.jilin_heilongjiang"), "{held:?}");
    assert!(!held.contains_key("CHN.guangdong"));
    assert!(held.values().all(|h| h == &id("RUS")));
}
#[test]
fn saves_and_older_saves_load() {
    let (content, mut world) = campaign("DEU");
    let order = ProvinceOrder::Improve {
        province: "DEU.saxony".into(),
        work: ProvinceWork::Rail,
    };
    world.issue(&content, act(order)).unwrap();
    wait(&content, &mut world, 40);
    let text = serde_json::to_string(&world).unwrap();
    let mut back: World = serde_json::from_str(&text).unwrap();
    assert_eq!(back, world);
    wait(&content, &mut back, 40);
    wait(&content, &mut world, 40);
    assert_eq!(back, world);
    // Written before provinces existed.
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["strategy"]
        .as_object_mut()
        .unwrap()
        .remove("provinces");
    let mut old: World = serde_json::from_value(value).unwrap();
    old.validate(&content).unwrap();
    wait(&content, &mut old, 40);
    parts_sum_to_the_whole(&old);
}
/// Years left alone: `YEARS=20 cargo test --release --test provinces -- --nocapture years`.
#[test]
fn years_of_neglect_leave_a_valid_world() {
    let years: u32 = std::env::var("YEARS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);
    let (content, mut world) = campaign("GBR");
    let opening = state(&world).provinces.clone();
    let mut started = std::collections::BTreeSet::new();
    let mut foreign = std::collections::BTreeSet::new();
    let mut offers = std::collections::BTreeSet::new();
    let mut troubles = 0;
    for _ in 0..years * 12 {
        wait(&content, &mut world, 30);
        parts_sum_to_the_whole(&world);
        let s = &state(&world).provinces;
        started.extend(s.projects.iter().map(|w| w.id));
        foreign.extend(
            s.projects
                .iter()
                .filter(|w| w.terms.is_some())
                .map(|w| (w.id, w.province.clone())),
        );
        offers.extend(s.offers.iter().map(|o| o.id));
        troubles += s.projects.iter().filter(|w| w.trouble.is_some()).count();
    }
    let s = &state(&world).provinces;
    println!(
        "{years} years: {} projects, {} abroad, {} offers to the player, {troubles} setback-months, {} leases, {} at war",
        started.len(),
        foreign.len(),
        offers.len(),
        s.leases.len(),
        state(&world).wars.len()
    );
    println!("abroad: {foreign:?}");
    for (c, n) in &state(&world).industry.nations {
        let gain: i32 = s
            .provinces
            .iter()
            .filter(|(k, _)| province_profile(k).is_some_and(|p| &p.country == c))
            .map(|(k, p)| p.infrastructure - opening.provinces[k].infrastructure)
            .sum();
        let moods: Vec<i32> = state(&world)
            .provinces_of(&c.0)
            .map(|(_, p)| p.mood)
            .collect();
        println!(
            "{} levels {:>3} infrastructure +{gain:>2} bonus {:?} mood {}..{}",
            c.0,
            n.levels.iter().sum::<i32>(),
            world.province_bonus(c),
            moods.iter().min().unwrap_or(&0),
            moods.iter().max().unwrap_or(&0)
        );
        let full = state(&world)
            .provinces_of(&c.0)
            .filter(|(k, _)| province_profile(k).is_some() && s.room(k) < 0)
            .count();
        if full > 0 {
            println!("   {full} overfull");
        }
    }
    assert!(started.len() >= 5, "governments should build");
    assert!(started.len() < years as usize * 40, "but rarely");
}
