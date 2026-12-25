//! The economy of goods, buildings and people: its tables, its opening, and money that adds up.
use sim_core::*;
use std::collections::BTreeSet;
use std::sync::OnceLock;

fn seeds() -> &'static [EcoLandSeed] {
    static SEEDS: OnceLock<Vec<EcoLandSeed>> = OnceLock::new();
    SEEDS.get_or_init(eco_world_seeds)
}
fn opening() -> &'static EcoState {
    static STATE: OnceLock<EcoState> = OnceLock::new();
    STATE.get_or_init(|| EcoState::opening(seeds()))
}
/// Half a year on from the opening.
fn later() -> &'static EcoState {
    static STATE: OnceLock<EcoState> = OnceLock::new();
    STATE.get_or_init(|| run(opening(), 26))
}
fn run(from: &EcoState, weeks: u32) -> EcoState {
    let mut s = from.clone();
    for _ in 0..weeks {
        s.run_week();
    }
    s
}
/// The powers of the first campaigns.
const POWERS: [&str; 24] = [
    "USA", "GBR", "FRA", "DEU", "RUS", "CHN", "JPN", "IND", "BRA", "IRN", "SAU", "CUB", "PRK",
    "MMR", "ITA", "TUR", "PAK", "POL", "UKR", "FIN", "KOR", "CAN", "EGY", "NGA",
];

#[test]
fn every_good_has_a_maker_and_a_buyer() {
    let t = eco_table();
    let recipes = || t.kinds.iter().flat_map(|k| &k.recipes);
    let made: BTreeSet<usize> = recipes().flat_map(|r| r.out.iter().map(|o| o.0)).collect();
    let mut wanted: BTreeSet<usize> = recipes().flat_map(|r| r.uses.iter().map(|o| o.0)).collect();
    wanted.extend(t.needs.iter().flat_map(|n| n.goods.iter().map(|g| g.0)));
    for (g, info) in t.goods.iter().enumerate() {
        assert!(made.contains(&g), "nobody makes {}", info.id);
        assert!(wanted.contains(&g), "nobody buys {}", info.id);
    }
}
#[test]
fn prices_rise_when_orders_exceed_offers_and_stay_in_their_band() {
    assert_eq!(eco_price(1000, 1000), ECO_ONE);
    assert!(eco_price(1100, 1000) > ECO_ONE);
    assert!(eco_price(1000, 1100) < ECO_ONE);
    assert_eq!(eco_price(1_000_000, 1), ECO_ONE * 175 / 100);
    assert_eq!(eco_price(1, 1_000_000), ECO_ONE * 25 / 100);
}
#[test]
fn no_dollar_appears_or_vanishes() {
    let owned = |s: &EcoState| s.all_money() - s.all_issued();
    let mut s = opening().clone();
    let start = owned(&s);
    for week in 1..=60 {
        s.run_week();
        assert_eq!(owned(&s), start, "week {week}");
    }
}
#[test]
fn the_same_opening_gives_the_same_year() {
    assert_eq!(run(opening(), 26), *later());
}
#[test]
fn a_saved_economy_goes_on_as_before() {
    let text = serde_json::to_string(opening()).expect("a state is written");
    let back: EcoState = serde_json::from_str(&text).expect("and read");
    assert_eq!(run(&back, 4), run(opening(), 4));
}
#[test]
fn the_powers_open_with_their_published_output() {
    for code in POWERS {
        let seed = seeds().iter().find(|s| s.code == code).expect("a power");
        let land = &opening().lands[code];
        let gdp = land.flows.gdp * ECO_WEEKS / 1_000_000;
        let off = (gdp - seed.gdp).abs() * 100 / seed.gdp;
        assert!(off <= 5, "{code}: {gdp} instead of {}", seed.gdp);
    }
}
#[test]
fn nobody_works_twice_and_no_post_is_filled_twice() {
    let s = later();
    for p in &s.places {
        // Work on one's own account has no fixed posts.
        for b in p
            .buildings
            .iter()
            .filter(|b| b.info().category != "subsistence")
        {
            assert!(
                (0..=b.posts()).contains(&b.staff),
                "{} {}",
                p.id,
                b.info().id
            );
        }
        let staff: i64 = p.buildings.iter().map(|b| b.staff).sum();
        let labour = s.people.0[&p.id].labour();
        assert!(staff <= labour, "{}: {staff} at work of {labour}", p.id);
    }
}
#[test]
fn the_first_half_year_brings_no_slump() {
    let sum = |s: &EcoState| s.lands.values().map(|l| l.flows.real).sum::<i64>();
    let (before, after) = (sum(opening()), sum(later()));
    assert!(after * 100 >= before * 96, "{before} to {after}");
}
#[test]
fn trade_lasts_and_nobody_moves_more_than_merchants_can_carry() {
    let mut s = opening().clone();
    let volume = |s: &EcoState, code: &str| -> i64 {
        let l = &s.lands[code];
        l.exports.iter().chain(&l.imports).sum()
    };
    let start: Vec<i64> = POWERS.iter().map(|c| volume(&s, c)).collect();
    for _ in 0..104 {
        s.run_week();
    }
    let rooms = s.trade_rooms();
    let mut kept = 0;
    for (code, before) in POWERS.iter().zip(start) {
        let now = volume(&s, code);
        assert!(
            now <= rooms[*code] * 101 / 100,
            "{code} trades without hands"
        );
        kept += i32::from(now * 100 >= before * 70);
    }
    assert!(kept >= 20, "only {kept} of 24 powers keep their trade");
}
#[test]
fn merchants_live_on_their_margin() {
    let s = later();
    for code in ["DEU", "FRA", "GBR", "KOR", "CHN", "CAN"] {
        let (mut profit, mut sales) = (0, 0);
        for b in s
            .places
            .iter()
            .filter(|p| p.land == code)
            .flat_map(|p| &p.buildings)
            .filter(|b| b.info().main == ECO_TRADE)
        {
            profit += b.profit;
            sales += b.sales;
        }
        assert!(profit * 5 > -sales, "{code}: {profit} on {sales}");
    }
}
#[test]
fn a_province_takes_its_buildings_and_no_money_is_lost() {
    let mut s = later().clone();
    let owned = |s: &EcoState| s.all_money() - s.all_issued();
    let before = owned(&s);
    let place = s
        .places_of("DEU")
        .next()
        .expect("a German province")
        .id
        .clone();
    let output = |s: &EcoState, c: &str| s.lands[c].flows.gdp;
    let (germany, poland) = (output(&s, "DEU"), output(&s, "POL"));
    s.hand_over(&place, "POL");
    assert_eq!(s.place(&place).map(|p| p.land.as_str()), Some("POL"));
    assert_eq!(owned(&s), before);
    assert!(output(&s, "DEU") < germany && output(&s, "POL") > poland);
    // A new state, and one that loses its last province.
    s.hand_over(&place, "NEW");
    s.hand_over("AUT", "DEU");
    assert_eq!(owned(&s), before);
    assert_eq!(s.lands["AUT"].treasury, 0);
    let s = run(&s, 8);
    assert_eq!(owned(&s), before);
    assert!(s.lands["NEW"].flows.gdp > 0);
}
#[test]
fn a_campaign_has_the_economy_and_moves_it_every_week() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, CountryId("POL".into()), 2000).unwrap();
    let economy = |w: &World| w.strategy.as_ref().unwrap().economy.clone();
    let start = economy(&world);
    assert!(start.lands.len() > 150);
    world.advance(&content, DaySpan::new(8)).unwrap();
    assert_eq!(economy(&world).week, start.week + 1);
}
