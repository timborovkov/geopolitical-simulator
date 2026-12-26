//! The pack that new campaigns are played on: its opening, and what one unattended world
//! has done when `world_countries` is through with it. A world of 174 countries is slow to
//! advance, so every check that needs a used world reads that one.
use sim_core::*;
use std::collections::BTreeSet;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}

/// Governments at odds, and friends, on 1 January 2000.
#[test]
fn enemies_and_friends_of_2000_open_as_such() {
    let content = Content::grand_strategy_world().unwrap();
    let w = World::new(&content, id("NZL"), 1).unwrap();
    let s = w.strategy.as_ref().unwrap();
    let opinion = |a: &str, b: &str| s.opinion(&id(a), &id(b));
    for (a, b) in [
        ("ERI", "ETH"),
        ("COD", "RWA"),
        ("COD", "UGA"),
        ("ARM", "AZE"),
        ("IND", "PAK"),
        ("IRQ", "KWT"),
        ("ISR", "SYR"),
        ("CHN", "TWN"),
        ("KOR", "PRK"),
    ] {
        assert!(opinion(a, b) <= -45, "{a} and {b}: {}", opinion(a, b));
    }
    for (a, b) in [("USA", "ISR"), ("AUS", "NZL"), ("CYP", "GRC")] {
        assert!(opinion(a, b) >= 50, "{a} and {b}: {}", opinion(a, b));
    }
    for (a, b) in [("USA", "NOR"), ("GBR", "TUR"), ("USA", "KOR")] {
        assert!(s.has_pact(&id(a), &id(b), Pact::Alliance), "{a} and {b}");
    }
    // No staff believes that it can cross a sea without the ships.
    let f = w.war_forecast(&content, &id("CHN"), &id("TWN")).unwrap();
    assert!(f.attacker.believed < f.defender.believed);
}

/// Ethiopia and Eritrea, and seven states in the Congo, are at war when the campaign
/// opens. Nobody pays for a declaration, and the end is open.
#[test]
fn wars_of_january_2000_are_under_way() {
    let content = Content::grand_strategy_world().unwrap();
    let w = World::new(&content, id("ETH"), 1).unwrap();
    w.validate(&content).unwrap();
    let s = w.strategy.as_ref().unwrap();
    assert_eq!(s.wars.len(), 2);
    let border = &s.wars[0];
    assert_eq!(
        (border.attacker.0.as_str(), border.defender.0.as_str()),
        ("ERI", "ETH")
    );
    assert_eq!(w.war_days(border), 605);
    let since = |x: &War| w.war_before_2000(&x.attacker, &x.defender).unwrap();
    assert_eq!(since(border), "6 May 1998");
    let congo = &s.wars[1];
    assert_eq!(since(congo), "2 August 1998");
    assert_eq!((congo.attackers.len(), congo.defenders.len()), (3, 4));
    let held = w.occupied_provinces();
    assert_eq!(held["COD.kivu"], id("RWA"));
    assert_eq!(held["COD.orientale"], id("UGA"));
    assert_eq!(s.theatre.fronts_of(congo.id).count(), 3);
    // The player reads it on the first day.
    let told = |e: &&Event| e.country == id("ETH") && e.important && e.text.contains("Badme");
    assert_eq!(w.events.iter().filter(told).count(), 1);
    // The world does not judge anybody for it a second time.
    assert!(s.theatre.alarm.is_empty());
    for x in &s.wars {
        for a in x.attackers.iter().chain(&x.defenders) {
            assert!(s.nations[a].exhaustion >= 10, "{}", a.0);
        }
    }
    // The smaller pack has none of these countries.
    let small = Content::grand_strategy_bundled().unwrap();
    let w = World::new(&small, id("USA"), 1).unwrap();
    assert!(w.strategy.as_ref().unwrap().wars.is_empty());
}

/// Governments that have fought for years do not offer peace because the campaign opens,
/// and each wants something of its own.
#[test]
fn old_wars_open_with_reasons_to_go_on() {
    let content = Content::grand_strategy_world().unwrap();
    for seed in 1..=6 {
        let w = World::new(&content, id("ETH"), seed).unwrap();
        let s = w.strategy.as_ref().unwrap();
        for war in &s.wars {
            for leader in [&war.attacker, &war.defender] {
                let will = w.war_will(&content, war, leader).score();
                let weary = will + s.nations[leader].exhaustion / 2;
                assert!(weary < 18, "{} {seed}: {weary}", leader.0);
            }
            assert_ne!(w.war_aim(war, true), w.war_aim(war, false));
            let told = w.war_briefing(&content, war, &war.defender).unwrap();
            assert!(told.contains("1998"), "{told}");
        }
    }
}

/// Ships cannot close the ports of a country that has none.
#[test]
fn a_landlocked_country_is_not_blockaded() {
    let content = Content::grand_strategy_world().unwrap();
    let mut w = World::new(&content, id("ERI"), 1).unwrap();
    w.advance(&content, DaySpan::new(8)).unwrap();
    let war = (w.strategy.as_ref().unwrap().wars.iter())
        .find(|x| x.attacker == id("ERI"))
        .unwrap()
        .id;
    let order = StrategyAction::Theatre(TheatreOrder::Blockade { war, impose: true });
    let refused = w.strategy_quote(&content, &id("ERI"), &order).unwrap_err();
    assert!(refused.contains("no coast"), "{refused}");
}

/// Seven governments fight for their survival when the campaign opens.
#[test]
fn civil_wars_of_january_2000_are_under_way() {
    let content = Content::grand_strategy_world().unwrap();
    let w = World::new(&content, id("SLE"), 1).unwrap();
    w.validate(&content).unwrap();
    let s = w.strategy.as_ref().unwrap();
    let opening = |c: &str| {
        (s.rebels.risings.iter()).find(|r| r.country == c && r.cause == RebelCause::Power)
    };
    for (code, stage, since) in [
        ("AFG", RebelStage::CivilWar, "September 1996"),
        ("AGO", RebelStage::Rebellion, "June 1998"),
        ("BDI", RebelStage::Rebellion, "October 1993"),
        ("COD", RebelStage::CivilWar, "August 1998"),
        ("COL", RebelStage::Rebellion, "May 1964"),
        ("DZA", RebelStage::Bands, "January 1992"),
        ("SLE", RebelStage::Rebellion, "March 1991"),
    ] {
        let r = opening(code).unwrap_or_else(|| panic!("{code}"));
        assert_eq!(
            (r.stage, w.rising_before_2000(r.id)),
            (stage, Some(since)),
            "{code}"
        );
    }
    let congo = opening("COD").unwrap();
    assert_eq!(congo.backers_of(RebelSide::Rebels).count(), 2);
    let told = |e: &&Event| e.country == id("SLE") && e.important && e.text.contains("Lomé");
    assert_eq!(w.events.iter().filter(told).count(), 1);
}

/// Checked in the first and second year of an unattended world.
pub fn governments_govern(content: &Content, w: &World) {
    let s = w.strategy.as_ref().unwrap();
    let today = w.day;
    let mut overdue = vec![];
    let mut votes = 0;
    for (id, p) in &s.politics.countries {
        votes += p.elections.results.len();
        // An election day is held or put off, never forgotten.
        if p.elections.calendar.iter().any(|c| c.day < today) {
            overdue.push(id.0.clone());
        }
    }
    assert!(overdue.is_empty(), "elections overdue in {overdue:?}");
    assert!(votes >= 20, "{votes} elections in the whole world");
    let planners = s.nations.values().filter(|n| !n.completed.is_empty());
    assert!(planners.count() >= 100, "few governments follow a plan");
    // Whoever holds the bomb or shelters under it is not attacked by another holder.
    let bombs: BTreeSet<CountryId> = w.nuclear_powers().into_iter().collect();
    let wars = (s.wars.iter().map(|x| (&x.attacker, &x.defender)))
        .chain(s.concluded.iter().map(|x| (&x.attacker, &x.defender)));
    for (attacker, defender) in wars {
        let sheltered = bombs
            .iter()
            .any(|p| p != attacker && s.has_pact(p, defender, Pact::Alliance));
        assert!(
            !bombs.contains(attacker) || !bombs.contains(defender) && !sheltered,
            "{} attacks {}",
            attacker.0,
            defender.0
        );
    }
    for (id, c) in &w.countries {
        assert!(c.accounts.treasury.0 >= 0 && c.debt.0 >= 0, "{}", id.0);
        assert!(content.country(id).is_some());
    }
}

/// A campaign saved in its second year goes on exactly as the one that was not.
pub fn a_saved_campaign_goes_on(content: &Content, w: &World) {
    let bytes = persistence::encode(w, content).unwrap();
    let mut copy = persistence::decode(&bytes, content).unwrap();
    assert_eq!(&copy, w);
    let mut original = w.clone();
    for world in [&mut original, &mut copy] {
        world.advance(content, DaySpan::new(31)).unwrap();
        world.validate(content).unwrap();
    }
    assert_eq!(copy.hash(), original.hash());
}

/// Six years in three worlds. The bounds are what the years around 2000 make believable:
/// between one and five wars between states in six years, most of them among neighbours.
/// Nightly: about ten minutes a world.
#[test]
fn six_years_hold_a_few_wars_and_none_against_a_sheltered_state() {
    let content = Content::grand_strategy_world().unwrap();
    let wars: Vec<usize> = std::thread::scope(|scope| {
        let runs: Vec<_> = [2000, 2001, 2002]
            .into_iter()
            .map(|seed| {
                let content = &content;
                scope.spawn(move || {
                    let mut w = World::new(content, id("BRA"), seed).unwrap();
                    for _ in 0..24 {
                        w.advance(content, DaySpan::new(91)).unwrap();
                        w.validate(content).unwrap();
                    }
                    governments_govern(content, &w);
                    let s = w.strategy.as_ref().unwrap();
                    let started = |d: CampaignDay| d.units() > 0;
                    let wars = s.wars.iter().filter(|x| started(x.started)).count()
                        + s.concluded.iter().filter(|x| started(x.started)).count();
                    assert!(wars <= 8, "{seed}: {wars} wars in six years");
                    wars
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let all: usize = wars.iter().sum();
    assert!((3..=15).contains(&all), "wars by world: {wars:?}");
}

#[test]
fn a_campaign_of_another_version_says_so() {
    let why = Content::bundled_for_hash(0x0123_4567_89ab_cdef).unwrap_err();
    assert!(why.starts_with("This campaign comes from another version of the game"));
}
