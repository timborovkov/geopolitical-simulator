use super::*;

fn world(seed: u64, code: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId(code.into()), seed).unwrap();
    (content, world)
}
/// Nature alone for some years: nothing but this system moves, so that a test sees many
/// years and seeds in a moment. Calls `seen` with every new record.
fn years(content: &Content, w: &mut World, years: u32, mut seen: impl FnMut(&World, &Disaster)) {
    let ids: Vec<CountryId> = w.st().nations.keys().cloned().collect();
    let mut last = w.st().next_id;
    for _ in 0..years * 365 {
        w.day = CampaignDay::new(w.day.units() + 1);
        w.shocks_daily(content);
        if w.day.units() % 30 == 12 {
            let me = w.player.clone();
            for id in ids.iter().filter(|id| **id != me) {
                w.shocks_ai(content, id);
            }
        }
        if w.day.units().is_multiple_of(30) {
            w.shocks_monthly(content, &ids);
            w.st_mut().decisions.clear();
        }
        let new: Vec<Disaster> = (w.st().shocks.disasters.iter())
            .filter(|d| d.id >= last)
            .cloned()
            .collect();
        for d in &new {
            seen(w, d);
        }
        last = w.st().next_id;
    }
    w.shocks_validate().unwrap();
}

#[test]
#[ignore = "prints figures for tuning"]
fn figures() {
    let mut fevers = vec![];
    for seed in 1..=6 {
        let (content, mut w) = world(seed, "JPN");
        let mut n: BTreeMap<Hazard, [u32; 5]> = BTreeMap::new();
        let mut dead: BTreeMap<Hazard, i64> = BTreeMap::new();
        let mut top: Vec<(i64, String)> = vec![];
        let mut fever: BTreeMap<u64, (String, usize, i64, i64, i64)> = BTreeMap::new();
        for _ in 0..30 {
            years(&content, &mut w, 1, |w, d| {
                n.entry(d.hazard).or_default()[usize::from(d.size) - 1] += 1;
                *dead.entry(d.hazard).or_default() += d.dead;
                if d.newsworthy() && d.hazard != Hazard::Drought {
                    *n.entry(Hazard::Volcano).or_default().last_mut().unwrap() += 1;
                }
                top.push((
                    d.dead,
                    format!(
                        "{} {} {} {:?}",
                        d.hazard.label(),
                        w.province_name(&content, &d.province),
                        d.holder,
                        d.answer
                    ),
                ));
            });
            for o in &w.st().shocks.outbreaks {
                fever.insert(
                    o.id,
                    (o.name.clone(), o.struck(), o.dead(), o.catching, o.deadly),
                );
            }
            for d in &w.st().shocks.disasters {
                if d.hazard == Hazard::Drought && d.over.is_some() && d.dead > 0 {
                    top.push((d.dead, format!("Drought-end {}", d.holder)));
                }
            }
        }
        println!("--- seed {seed}");
        for (h, c) in &n {
            println!(
                "{:18} a year {:6.1}  by size {:?}  dead a year {}",
                h.label(),
                c.iter().sum::<u32>() as f32 / 30.,
                c,
                dead[h] / 30
            );
        }
        top.sort_by_key(|t| -t.0);
        top.dedup();
        for t in top.iter().take(8) {
            println!("   {} {}", t.0, t.1);
        }
        println!(
            "over 1000 dead a year: {:.2}",
            top.iter()
                .filter(|t| t.0 >= 1000 && !t.1.contains("Drought"))
                .count() as f32
                / 30.
        );
        println!("warming {}", w.warming_permille());
        let mut f: Vec<_> = fever.into_values().collect();
        f.sort_by_key(|f| -f.2);
        println!("outbreaks {} : {:?}", f.len(), &f[..f.len().min(6)]);
        fevers.extend(f);
    }
    println!(
        "pandemics {} epidemics {} of {}",
        fevers.iter().filter(|f| f.1 >= 15).count(),
        fevers.iter().filter(|f| (2..15).contains(&f.1)).count(),
        fevers.len()
    );
}

type Count = BTreeMap<Hazard, [u32; 5]>;

/// Thirty years of nature look like the real world: many small events, few great ones,
/// and no country is ruined by them.
#[test]
fn thirty_years_are_believable() {
    let mut deaths = vec![];
    for seed in [11, 12, 13] {
        let (content, mut w) = world(seed, "JPN");
        let people: BTreeMap<String, i64> = (w.st().provinces.provinces.keys())
            .map(|id| (id.clone(), w.shock_people(id)))
            .collect();
        let mut n = Count::new();
        let mut great = 0;
        years(&content, &mut w, 30, |_, d| {
            n.entry(d.hazard).or_default()[usize::from(d.size) - 1] += 1;
            great += u32::from(d.hazard != Hazard::Drought && d.dead >= 1000);
        });
        let a_year = |h: Hazard| n[&h].iter().sum::<u32>() / 30;
        assert!((6..=18).contains(&a_year(Hazard::Quake)), "{n:?}");
        assert!((40..=120).contains(&a_year(Hazard::Flood)), "{n:?}");
        assert!((15..=60).contains(&a_year(Hazard::Storm)), "{n:?}");
        for h in [Hazard::Quake, Hazard::Flood, Hazard::Storm] {
            let c = n[&h];
            // Disasters of the two highest sizes are the exception.
            assert!((c[3] + c[4]) * 5 < c[0] + c[1] + c[2], "{h:?} {c:?}");
        }
        assert!(
            (30..=150).contains(&great),
            "{great} with over a thousand dead"
        );
        // Chance alone takes no country away: at most one in twenty, epidemics included.
        let mut by_land: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for (id, all) in &people {
            let row = by_land
                .entry(w.st().province_holder(id).unwrap().into())
                .or_default();
            row.0 += w.st().shocks.toll.get(id).map_or(0, |t| t.iter().sum());
            row.1 += all;
        }
        for (land, (dead, all)) in &by_land {
            assert!(dead * 20 < *all, "{land}: {dead} of {all}");
        }
        assert!(w.st().shocks.wounds.values().all(|x| x.wreck < MOST_WRECK));
        assert!((350..=900).contains(&w.warming_permille()));
        deaths.push(by_land.values().map(|v| v.0).sum::<i64>());
    }
    assert_ne!(deaths[0], deaths[1]);
}
#[test]
fn the_same_seed_gives_the_same_world() {
    let run = |seed| {
        let (content, mut w) = world(seed, "JPN");
        years(&content, &mut w, 4, |_, _| {});
        serde_json::to_string(&w.st().shocks).unwrap()
    };
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
}
fn guard(w: &mut World, id: &str, level: u8) {
    let p = w.protection_mut(&CountryId(id.into()));
    p.level = [level; SAFEGUARDS];
    p.built = [i32::from(level) * 1000 / 3; SAFEGUARDS];
}
fn part_dead(
    content: &Content,
    base: &World,
    holder: &str,
    province: &str,
    h: Hazard,
    level: u8,
) -> i64 {
    let mut w = base.clone();
    guard(&mut w, holder, level);
    let people = w.shock_people(province);
    w.disaster_strikes(content, h, province, 600);
    let d = w
        .st()
        .shocks
        .disasters
        .iter()
        .find(|d| d.hazard == h && d.province == province);
    d.unwrap().dead * 1_000_000 / people
}
#[test]
fn preparation_and_wealth_save_lives() {
    let (content, w) = world(3, "FRA");
    let find = |code: &str| {
        province_profiles()
            .iter()
            .find(|p| p.country.0 == code)
            .unwrap()
            .id
            .clone()
    };
    let (rich, poor) = (find("JPN"), find("PAK"));
    for h in [
        Hazard::Quake,
        Hazard::Storm,
        Hazard::Flood,
        Hazard::Heat,
        Hazard::Volcano,
    ] {
        let safe = part_dead(&content, &w, "JPN", &rich, h, 3);
        let bare = part_dead(&content, &w, "JPN", &rich, h, 0);
        let worst = part_dead(&content, &w, "PAK", &poor, h, 0);
        assert!(safe * 3 < bare * 2, "{h:?} {safe} {bare}");
        assert!(safe * 4 < worst, "{h:?} {safe} {worst}");
    }
}
#[test]
fn protection_takes_years_and_money() {
    let (content, mut w) = world(3, "PAK");
    let me = w.player.clone();
    let what = Safeguard::Codes;
    let start = w.protection_of("PAK", what);
    let level = w.protection(&me).level[what as usize];
    let before = w.protection_cost(&me);
    let order = StrategyAction::Shock(ShockOrder::Protect { what, level: 3 });
    let quote = w.strategy_quote(&content, &me, &order).unwrap();
    assert!(level < 3 && quote.cash.0 > 0 && quote.influence > 0);
    w.shock_apply(
        &content,
        &me,
        &ShockOrder::Protect { what, level: 3 },
        &quote,
    )
    .unwrap();
    assert!(w.protection_cost(&me) > before);
    assert_eq!(w.protection_of("PAK", what), start);
    let mut after = vec![];
    for _ in 0..15 {
        for _ in 0..12 {
            w.protection_monthly(&me);
        }
        after.push(w.protection_of("PAK", what));
    }
    assert!(after[1] < after[7] && after[7] < after[14]);
    // A weak state never gets all it pays for.
    let grip = w.protection_grip(&me);
    assert!(grip < 90 && after[14] <= 10 * grip, "{grip}");
}
#[test]
fn a_large_disaster_asks_for_an_answer_and_trust_follows() {
    let (content, mut base) = world(3, "JPN");
    base.st_mut().decisions.clear();
    let me = base.player.clone();
    let place = province_profiles()
        .iter()
        .find(|p| p.country.0 == "JPN")
        .unwrap()
        .id
        .clone();
    base.disaster_strikes(&content, Hazard::Quake, &place, 900);
    let card = base
        .st()
        .decisions
        .iter()
        .find(|d| is_shock_card(&d.event))
        .unwrap()
        .clone();
    let shown = base.shock_card(&content, &card.event).unwrap();
    // A free press leaves no way to hide it.
    assert_eq!(shown.options.len(), 3, "{shown:?}");
    assert!(base.shock_card_terms(&content, &card.event, 3).is_err());
    let try_out = |option: usize| {
        let mut w = base.clone();
        w.resolve_shock(&content, &card.event, option, false);
        let d = w
            .st()
            .shocks
            .disasters
            .iter()
            .find(|d| d.answer.is_some())
            .unwrap()
            .clone();
        (w, d)
    };
    let (_, local) = try_out(0);
    let (full, helped) = try_out(1);
    assert!(local.dead > helped.dead);
    assert!(full.repair_pace("JPN") > base.repair_pace("JPN"));
    let (mut abroad, _) = try_out(2);
    for _ in 0..15 {
        abroad.day = CampaignDay::new(abroad.day.units() + 1);
        abroad.relief_daily(&content);
    }
    let asked = (abroad.st().shocks.disasters.iter())
        .find(|d| d.answer.is_some())
        .unwrap();
    assert!(
        asked.appeal.is_some() && !asked.helpers.is_empty(),
        "nobody helped"
    );
    assert!(abroad.nation(&me).prestige < base.nation(&me).prestige);
    abroad.shocks_validate().unwrap();
}
#[test]
fn a_secret_costs_more_when_it_comes_out() {
    let (content, mut w) = world(3, "CHN");
    let me = w.player.clone();
    let place = province_profiles()
        .iter()
        .find(|p| p.country.0 == "CHN")
        .unwrap()
        .id
        .clone();
    w.disaster_strikes(&content, Hazard::Quake, &place, 700);
    let d = w
        .st()
        .shocks
        .disasters
        .iter()
        .find(|d| d.hazard == Hazard::Quake)
        .unwrap()
        .clone();
    assert!(w.may_hush(&me));
    w.answer_disaster(&content, &me, d.id, ReliefAnswer::Hush);
    assert!(w.st().shocks.disaster(d.id).unwrap().hidden);
    for _ in 0..24 {
        w.day = CampaignDay::new(w.day.units() + 30);
        w.secrets_monthly(&content);
    }
    assert!(
        !w.st().shocks.disaster(d.id).unwrap().hidden,
        "two years and nobody talked"
    );
}
#[test]
fn stores_carry_a_country_through_a_drought() {
    let (content, base) = world(3, "IND");
    let me = base.player.clone();
    let run = |level: u8| {
        let mut w = base.clone();
        guard(&mut w, "IND", level);
        w.land_dries(&content, "IND", 200, "IND", 3);
        (
            w.harvest_lost(&me),
            w.protection(&me).built[Safeguard::Stores as usize],
        )
    };
    let (bare, _) = run(0);
    let (stocked, left) = run(3);
    assert!(stocked < bare * 7 / 10, "{stocked} {bare}");
    assert!(left < 1000, "stores are used up");
}
fn fever(w: &mut World, content: &Content, home: &str, catching: i64, deadly: i64) {
    let mut dice = w.dice("test");
    w.fever_begins(content, home, Spreads::Air, &mut dice);
    let o = w.st_mut().shocks.outbreaks.last_mut().unwrap();
    (o.catching, o.deadly) = (catching, deadly);
}
/// Weeks of one disease and nothing else.
fn weeks(w: &mut World, content: &Content, n: u32) {
    for _ in 0..n {
        w.day = CampaignDay::new(w.day.units() + 7);
        w.fevers_weekly(content);
    }
}
#[test]
fn rules_and_tracing_slow_an_epidemic() {
    let (content, base) = world(3, "FRA");
    let me = base.player.clone();
    let home = province_profiles()
        .iter()
        .find(|p| p.country.0 == "FRA")
        .unwrap()
        .id
        .clone();
    let run = |curb: Curb, level: u8, catching: i64| {
        let mut w = base.clone();
        guard(&mut w, "FRA", level);
        fever(&mut w, &content, &home, catching, 5000);
        weeks(&mut w, &content, 4);
        w.protection_mut(&me).curb = curb;
        weeks(&mut w, &content, 26);
        w.shocks_validate().unwrap();
        w.st().shocks.outbreaks[0].lands["FRA"].dead
    };
    let free = run(Curb::None, 1, 220);
    let shut = run(Curb::Lockdown, 1, 220);
    assert!(free > 10_000 && shut * 4 < free, "{free} {shut}");
    let traced = run(Curb::None, 3, 130);
    let blind = run(Curb::None, 0, 130);
    assert!(traced * 3 < blind, "{traced} {blind}");
}
#[test]
fn a_very_catching_disease_crosses_borders_and_ends() {
    let (content, mut w) = world(3, "FRA");
    fever(&mut w, &content, "NGA", 260, 2000);
    let people: i64 = (w.st().provinces.provinces.keys())
        .map(|p| w.shock_people(p))
        .sum();
    weeks(&mut w, &content, 30);
    let o = w.st().shocks.outbreaks[0].clone();
    assert!(o.struck() >= 15, "{}", o.struck());
    assert!(o.told.is_some());
    assert_eq!(o.reach(), "Pandemic");
    weeks(&mut w, &content, 200);
    let o = &w.st().shocks.outbreaks[0];
    // It burns out, and most people live.
    assert!(o.dead() * 100 < people, "{} of {people}", o.dead());
}
#[test]
fn long_restrictions_wear_people_out_and_cost_money() {
    let (content, mut w) = world(3, "FRA");
    let me = w.player.clone();
    w.set_curb(&me, Curb::Lockdown);
    let income = |w: &World| {
        let n = w.nation(&me);
        n.modifiers
            .iter()
            .filter(|m| m.source == "Epidemic")
            .map(|m| (m.kind, m.amount))
            .collect::<Vec<_>>()
    };
    let first = income(&w);
    assert!(!first.is_empty());
    let leak = w.curb_leak(&me, Curb::Lockdown);
    let ids = vec![me.clone()];
    for _ in 0..12 {
        w.shocks_monthly(&content, &ids);
    }
    assert!(w.curb_leak(&me, Curb::Lockdown) > leak);
    assert_ne!(income(&w), first);
    w.set_curb(&me, Curb::None);
    assert_eq!(w.protection(&me).weary, 0);
}
#[test]
fn carbon_policy_lowers_warming_slowly() {
    let (_, base) = world(3, "USA");
    let run = |level: u8| {
        let mut w = base.clone();
        let ids: Vec<CountryId> = w.st().nations.keys().cloned().collect();
        for id in ids {
            w.protection_mut(&id).carbon = level;
        }
        let mut seen = vec![];
        for month in 0..360 {
            w.climate_monthly();
            if month % 60 == 59 {
                seen.push(w.warming_permille());
            }
        }
        seen
    };
    let (none, strict) = (run(0), run(3));
    assert!(none[0] - strict[0] < 15, "{none:?} {strict:?}");
    assert!(strict[5] * 100 < none[5] * 80, "{none:?} {strict:?}");
}
/// Provinces that come later need nothing but a position and a coast.
#[test]
fn any_place_on_earth_has_its_risks() {
    let mut any = [false; 8];
    for y in -8..=8 {
        for x in -18..18 {
            let e = exposure_at([x * 100, y * 100], true);
            for (i, h) in Hazard::ALL.iter().enumerate() {
                assert!((0..=4).contains(&e.grade(*h)));
                any[i] |= e.grade(*h) > 0;
            }
        }
    }
    assert_eq!(any, [true; 8]);
}
