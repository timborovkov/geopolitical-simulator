use super::*;
use std::collections::BTreeSet;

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

type Count = BTreeMap<Hazard, [u32; 5]>;

/// Thirty years of nature look like the real world: many small events, few great ones,
/// and no country is ruined by them.
#[test]
fn thirty_years_are_believable() {
    let mut deaths = vec![];
    for seed in [11, 12, 13] {
        let (content, mut w) = whole(seed, "JPN");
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
        assert!((15..=45).contains(&a_year(Hazard::Quake)), "{n:?}");
        assert!((90..=220).contains(&a_year(Hazard::Flood)), "{n:?}");
        assert!((30..=90).contains(&a_year(Hazard::Storm)), "{n:?}");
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

/// What the rest of the world reads: rarely, and in whole sentences.
#[test]
fn only_great_disasters_abroad_reach_the_news() {
    let (content, mut w) = world(12, "FRA");
    let mut lines = vec![];
    let mut last = 0;
    for _ in 0..10 {
        years(&content, &mut w, 1, |_, _| {});
        let me = w.player.clone();
        for e in w
            .events
            .iter()
            .filter(|e| e.country == me && e.day.units() > last)
        {
            if e.text.starts_with("World news: ") {
                lines.push(e.text.clone());
            }
        }
        last = w.day.units();
    }
    assert!(
        (5..=60).contains(&lines.len()),
        "{}: {lines:#?}",
        lines.len()
    );
    for l in &lines {
        assert!(
            l.ends_with('.') && !l.contains("..") && !l.contains("  "),
            "{l}"
        );
    }
}

type Strike = (u32, Hazard, String);
/// Large disasters and outbreaks of ten years, by day, kind and place.
fn story_of(seed: u64) -> (BTreeSet<Strike>, BTreeSet<Strike>) {
    let (content, mut w) = world(seed, "JPN");
    let (mut all, mut large) = (BTreeSet::new(), BTreeSet::new());
    years(&content, &mut w, 10, |_, d| {
        let strike = (d.day.units(), d.hazard, d.province.clone());
        if d.size >= 4 {
            large.insert(strike.clone());
        }
        all.insert(strike);
    });
    (all, large)
}
/// No two campaigns live through the same disasters.
#[test]
fn every_seed_has_its_own_disasters() {
    let runs: Vec<_> = (31..36).map(story_of).collect();
    for (i, a) in runs.iter().enumerate() {
        assert!(a.1.len() >= 10, "{}", a.1.len());
        for b in &runs[i + 1..] {
            let shared = a.0.intersection(&b.0).count();
            let great = a.1.intersection(&b.1).count();
            assert!(shared * 20 < a.0.len(), "{shared} of {}", a.0.len());
            assert!(great * 10 <= a.1.len(), "{great} of {}", a.1.len());
        }
    }
}
/// Protection changes what a disaster does, never whether, when or where it comes.
#[test]
fn preparation_leaves_the_dice_alone() {
    let run = |level: u8| {
        let (content, mut w) = world(8, "FRA");
        let ids: Vec<CountryId> = w.st().nations.keys().cloned().collect();
        for id in &ids {
            guard(&mut w, &id.0, level);
        }
        let (mut strikes, mut dead) = (vec![], 0);
        years(&content, &mut w, 6, |w, d| {
            // Old small records are cleared once a month, by size.
            if d.day.units() % 30 != 0 && w.is_power(&d.holder) {
                strikes.push((d.day.units(), d.hazard, d.province.clone(), d.places));
                dead += d.dead;
            }
        });
        (strikes, dead)
    };
    let (bare, safe) = (run(0), run(3));
    assert_eq!(bare.0, safe.0);
    assert!(safe.1 * 10 < bare.1 * 7, "{} {}", safe.1, bare.1);
}

// ---- The campaign players get: every country a full nation ----------------------------

fn whole(seed: u64, code: &str) -> (Content, World) {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, CountryId(code.into()), seed).unwrap();
    (content, world)
}
#[test]
fn every_country_of_the_world_has_risks_and_protection() {
    let (_, w) = whole(3, "BGD");
    assert_eq!(w.st().nations.len(), 174);
    // Every government is a full one: none falls back on the rules of smaller states.
    for id in w.st().provinces.provinces.keys() {
        let holder = w.st().province_holder(id).unwrap();
        assert!(w.is_power(holder), "{id}");
    }
    let mut quiet = vec![];
    for id in w.st().provinces.provinces.keys() {
        assert!(
            province_profile(id).is_some(),
            "{id} has no place on the map"
        );
        let e = exposure_of(id);
        assert!(e.at != [0, 0], "{id}: {e:?}");
        if Hazard::ALL.iter().all(|h| e.grade(*h) == 0) {
            quiet.push(id.clone());
        }
    }
    // A few cold places without storms or earthquakes are quiet, such as inland Finland.
    let all = w.st().provinces.provinces.len();
    println!("{} of {all} quiet: {quiet:?}", quiet.len());
    assert!(quiet.len() * 50 < all, "{quiet:?}");
    let works = |code: &str| {
        let all = Safeguard::ALL.iter().map(|s| w.protection_of(code, *s));
        all.sum::<i32>() / SAFEGUARDS as i32
    };
    // The state delivers by income and capacity.
    for (rich, poor) in [
        ("CHE", "NPL"),
        ("AUT", "HTI"),
        ("NZL", "PHL"),
        ("BEL", "TCD"),
    ] {
        assert!(works(rich) > works(poor) + 250, "{rich} {poor}");
    }
    let grips: BTreeSet<i32> = (w.st().nations.keys())
        .map(|id| w.protection_grip(id))
        .collect();
    assert!(grips.len() > 20, "{grips:?}");
}
#[test]
fn small_countries_ask_for_help_and_small_countries_send_it() {
    let (content, mut w) = whole(5, "BGD");
    let place = |code: &str| {
        let found = province_profiles().iter().find(|p| p.country.0 == code);
        found.unwrap().id.clone()
    };
    for (code, hazard) in [
        ("HTI", Hazard::Quake),
        ("NPL", Hazard::Quake),
        ("HND", Hazard::Storm),
        ("MOZ", Hazard::Flood),
    ] {
        w.disaster_strikes(&content, hazard, &place(code), 1500);
    }
    let holders = |w: &World| -> Vec<Disaster> {
        (w.st().shocks.disasters.iter())
            .filter(|d| ["HTI", "NPL", "HND", "MOZ"].contains(&d.holder.as_str()))
            .cloned()
            .collect()
    };
    for d in holders(&w) {
        assert!(d.answer.is_some() || d.size < 3, "{d:?}");
    }
    for _ in 0..15 {
        w.day = CampaignDay::new(w.day.units() + 1);
        w.relief_daily(&content);
    }
    let helpers: BTreeSet<CountryId> = holders(&w).into_iter().flat_map(|d| d.helpers).collect();
    assert!(helpers.len() >= 8, "{helpers:?}");
    let old = Content::grand_strategy_bundled().unwrap();
    let old = World::new(&old, CountryId("FRA".into()), 1).unwrap();
    assert!(
        helpers.iter().any(|h| !old.st().nations.contains_key(h)),
        "{helpers:?}"
    );
    w.shocks_validate().unwrap();
}
/// A failed harvest kills where stores, money and neighbours do not fill the gap.
#[test]
fn hunger_is_counted_in_full_nations() {
    let (content, base) = whole(5, "BGD");
    let run = |code: &str, level: u8| {
        let mut w = base.clone();
        guard(&mut w, code, level);
        let people = w.st().peopled(code).map(|(_, p)| p.count()).sum::<i64>();
        let place = (province_profiles().iter())
            .find(|p| p.country.0 == code)
            .unwrap()
            .id
            .clone();
        for _ in 0..4 {
            let left = 30 - w.day.units() % 30;
            w.advance(&content, DaySpan::new(left)).unwrap();
            w.land_dries(&content, code, 350, &place, 3);
        }
        w.validate(&content).unwrap();
        let died = (w.st().shocks.disasters.iter())
            .filter(|d| d.holder == code && d.hazard == Hazard::Drought)
            .map(|d| d.dead)
            .sum::<i64>();
        died * 1_000_000 / people
    };
    let (bare, stocked) = (run("ETH", 0), run("ETH", 3));
    let rich = run("CHE", 0);
    assert!(bare > 200 && bare < 50_000, "{bare}");
    assert!(stocked * 10 < bare * 8, "{stocked} {bare}");
    assert!(rich * 10 < bare, "{rich} {bare}");
}
#[test]
fn weather_marches_and_partners_bring_carbon_policy() {
    let (content, base) = whole(5, "BGD");
    let id = CountryId("ITA".into());
    let calm = base.carbon_score(&id);
    let mut hit = base.clone();
    let place = (province_profiles().iter())
        .find(|p| p.country.0 == "ITA")
        .unwrap()
        .id
        .clone();
    hit.disaster_strikes(&content, Hazard::Flood, &place, 2000);
    assert!(hit.carbon_score(&id) > calm);
    let mut led = base.clone();
    let others: Vec<CountryId> = led
        .st()
        .nations
        .keys()
        .filter(|o| **o != id)
        .cloned()
        .collect();
    for o in &others {
        led.protection_mut(o).carbon = 2;
    }
    assert!(led.carbon_score(&id) > calm + 8);
    // The next step needs better reasons than the last.
    led.protection_mut(&id).carbon = 1;
    assert!(led.carbon_score(&id) < calm + 8);
}
/// Epidemics alone for some years, with or without governments that set rules. The dice
/// depend on the seed and the day, so both runs meet the same diseases.
fn plagues(w: &mut World, content: &Content, days: u32, act: bool) -> Vec<Outbreak> {
    let ids: Vec<CountryId> = w.st().nations.keys().cloned().collect();
    let mut seen: BTreeMap<u64, Outbreak> = BTreeMap::new();
    for _ in 0..days {
        w.day = CampaignDay::new(w.day.units() + 1);
        if w.day.units() % 7 == 3 {
            w.fevers_weekly(content);
        }
        if act && w.day.units() % 30 == 12 {
            for id in &ids {
                let want = w.curb_wanted(id);
                if want != w.protection(id).curb {
                    w.set_curb(id, want);
                }
            }
        }
        if w.day.units().is_multiple_of(30) {
            w.fevers_monthly(content);
            w.st_mut().decisions.clear();
            for o in &w.st().shocks.outbreaks {
                seen.insert(o.id, o.clone());
            }
        }
    }
    seen.into_values().collect()
}
/// Rules, chosen as the computer chooses them, save lives in a pandemic.
#[test]
fn governments_lower_the_deaths_of_a_pandemic() {
    let (content, base) = whole(1, "BGD");
    let (mut with, mut without) = (0, 0);
    for (seed, catching, deadly) in [(1, 200, 3000), (2, 260, 6000), (3, 330, 12_000)] {
        let run = |act: bool| -> i64 {
            let mut w = base.clone();
            w.seed = seed;
            let mut dice = w.dice("test");
            w.fever_begins(&content, "CHN.guangdong", Spreads::Air, &mut dice);
            let o = w.st_mut().shocks.outbreaks.last_mut().unwrap();
            (o.catching, o.deadly) = (catching, deadly);
            o.sick.values_mut().for_each(|s| s.now = EVERYBODY / 10_000);
            let id = o.id;
            let all = plagues(&mut w, &content, 1500, act);
            all.iter().find(|o| o.id == id).unwrap().dead()
        };
        let (ruled, free) = (run(true), run(false));
        println!("catching {catching} deadly {deadly}: {ruled} with rules, {free} without");
        assert!(ruled < free, "{ruled} {free}");
        with += ruled;
        without += free;
    }
    assert!(with * 10 < without * 9, "{with} {without}");
}
#[test]
#[ignore = "prints the distribution of epidemics"]
fn epidemics_of_many_campaigns() {
    let (content, base) = whole(1, "BGD");
    for act in [true, false] {
        let clock = std::time::Instant::now();
        let next = std::sync::atomic::AtomicU64::new(1);
        let found = std::sync::Mutex::new(vec![]);
        std::thread::scope(|s| {
            for _ in 0..2 {
                s.spawn(|| {
                    content.pinned(|| {
                        loop {
                            let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            if seed > 41 {
                                return;
                            }
                            let seed = if seed == 41 { 101 } else { seed };
                            let mut w = base.clone();
                            w.seed = seed;
                            for o in plagues(&mut w, &content, 30 * 365, act) {
                                found.lock().unwrap().push((seed, o));
                            }
                        }
                    })
                });
            }
        });
        let mut found = found.into_inner().unwrap();
        found.sort_by_key(|(_, o)| -o.dead());
        for (seed, o) in found.iter().filter(|(_, o)| o.dead() >= 1_000_000) {
            println!(
                "{act} seed {seed} day {} {} dead {:.1}m {:?} catching {} deadly {} struck {}",
                o.began.units(),
                o.name,
                o.dead() as f64 / 1e6,
                o.way,
                o.catching,
                o.deadly,
                o.struck()
            );
        }
        let count = |m: i64| {
            (found.iter())
                .filter(|(s, o)| *s != 101 && o.dead() >= m * 1_000_000)
                .count()
        };
        let all: i64 = (found.iter().filter(|(s, _)| *s != 101))
            .map(|(_, o)| o.dead())
            .sum();
        println!(
            "== act {act}: 40 campaigns, above 1, 10, 50, 100 million: {} {} {} {}; dead {}m; {:?}",
            count(1),
            count(10),
            count(50),
            count(100),
            all / 1_000_000,
            clock.elapsed()
        );
    }
}
