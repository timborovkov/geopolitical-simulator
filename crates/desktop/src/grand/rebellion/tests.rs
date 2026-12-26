use super::super::tests::{expect, panel};
use super::*;

/// India with a rebellion at home, one in Iran and a civil war in a smaller state.
fn troubled() -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("IND"), 5).unwrap();
    let day = world.day;
    let s = &mut **world.strategy.as_mut().unwrap();
    // Every uprising here is placed by hand.
    s.rebels.risings.clear();
    s.rebels.anger.clear();
    let mut add = |country: &str, home: &str, cause, stage, strength| {
        let id = s.next_id;
        s.next_id += 1;
        s.rebels.risings.push(RebelRising {
            id,
            country: country.into(),
            home: home.into(),
            cause,
            movement: None,
            stage,
            began: day,
            stage_since: day,
            strength,
            trend: 1,
            held: if stage >= RebelStage::Rebellion {
                [(home.to_string(), 80)].into()
            } else {
                BTreeMap::new()
            },
            backers: BTreeMap::new(),
            stance: RebelStance::Local,
            talks: None,
            next_talks: None,
            reform: None,
            amnesty: None,
        });
    };
    use RebelCause as C;
    use RebelStage as S;
    add("IND", "IND.kashmir", C::OwnCountry, S::Rebellion, 44);
    add("IRN", "IRN.kurdistan", C::OwnCountry, S::Bands, 22);
    add("NPL", "NPL", C::Power, S::CivilWar, 50);
    s.rebels.anger.insert("IND.kashmir".into(), 71);
    s.rebels.anger.insert("IND.northeast".into(), 46);
    s.rebels.records.push(RebelRecord {
        since: None,
        country: "MMR".into(),
        home: "MMR.shan".into(),
        cause: C::OwnCountry,
        began: day,
        ended: day,
        peak: S::Rebellion,
        ending: RebelEnding::Settled,
    });
    (content, world)
}

#[test]
fn uprisings_show_who_is_winning_and_every_answer() {
    let (content, world) = troubled();
    let before = world.hash();
    for width in [380.0, 460.0, 620.0] {
        let words = panel(width, |ui| {
            page(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "At home",
                "Rebels 44",
                "Government 56",
                "Offer home rule",
                "Reforms",
                "Amnesty",
                "Send police",
                "Send the army",
                "Anger by province",
                "Abroad",
                "Arm the rebels",
                "Chronicle",
            ],
        );
        assert!(words.iter().any(|w| w.starts_with("Civil war in Nepal")));
        let words = panel(width, |ui| {
            super::province(ui, &content, &world, "IND.northeast");
        });
        expect(&words, &["Anger", "Grant home rule"]);
        let words = panel(width, |ui| {
            regional(ui, &content, &world, "NPL");
        });
        expect(&words, &["Help the government"]);
    }
    assert_eq!(world.hash(), before);
}
#[test]
fn uprisings_are_on_the_map_and_among_the_alerts() {
    let (content, world) = troubled();
    let found = alerts(&content, &world);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].target, alerts::AlertTarget::Uprisings);
    assert_eq!(fills(&world).len(), province_profiles().len());
    assert!(shade(&world, "NPL").unwrap().stripe.is_some());
    assert!(shade(&world, "NOR").is_none());
    assert!(legend().len() >= 5);
    assert!(hint(&content, &world, "NPL").unwrap().contains("50"));
    assert!(!map_notes(&content, &world, "IND.kashmir").is_empty());
}

#[test]
fn a_war_older_than_the_campaign_shows_its_year_its_people_and_a_slow_pace() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, id("LKA"), 5).unwrap();
    let words = panel(460.0, |ui| {
        page(ui, &content, &world);
    });
    expect(
        &words,
        &[
            "Sri Lankan Tamils: uprising in",
            "Since 1983",
            "Show the movement",
        ],
    );
    // Wars about a government, listed further down among those abroad, still move by the month.
    let own = words.iter().position(|w| w == "Abroad").unwrap();
    assert!(
        !words[..own].iter().any(|w| w.contains("a month")),
        "{words:?}"
    );
}
