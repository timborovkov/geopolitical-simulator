use super::super::tests::{expect, panel};
use super::*;

fn asked(player: &str, people: &str, aim: SelfRuleAim) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 5).unwrap();
    let made = world.day;
    let s = world.strategy.as_mut().unwrap();
    let m = s
        .independence
        .movements
        .iter_mut()
        .find(|m| m.country.0 == player && m.people.id() == people)
        .unwrap();
    m.demand = Some(SelfRuleDemand {
        aim,
        made,
        expires: CampaignDay::new(made.units() + SELF_RULE_ANSWER),
    });
    (content, world)
}
#[test]
fn a_demand_shows_its_answers_and_the_provinces_it_is_about() {
    let (content, world) = asked("TUR", "kurdish", SelfRuleAim::Autonomy);
    let before = world.hash();
    for width in [380.0, 460.0, 620.0] {
        let words = panel(width, |ui| {
            page(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Movement of the Kurds",
                "They demand a parliament",
                "Grant it",
                "Refuse",
                "Provinces they claim",
                "Diyarbakır",
                "Abroad",
            ],
        );
    }
    assert_eq!(world.hash(), before);
    assert_eq!(count(&world), 1);
    assert_eq!(alerts(&world).len(), 1);
}
#[test]
fn every_country_has_a_page_a_colour_and_a_hint() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("JPN"), 5).unwrap();
    let all = fills(&world);
    assert_ne!(all["CAN.quebec"], QUIET);
    assert_eq!(all["CAN.ontario"], QUIET);
    for code in state(&world).unwrap().nations.keys() {
        let mut w = world.clone();
        w.player = code.clone();
        panel(400.0, |ui| {
            page(ui, &content, &w);
        });
        assert!(hint(&w, &code.0).is_some());
    }
}

#[test]
fn neighbours_are_told_from_the_rest_of_the_world() {
    let content = Content::grand_strategy_world().unwrap();
    let me = id("SRB");
    assert!(next_door(&content, &me, &id("BIH")));
    assert!(next_door(&content, &me, &id("MKD")));
    assert!(!next_door(&content, &me, &id("CAN")));
    let world = World::new(&content, me, 5).unwrap();
    panel(400.0, |ui| {
        page(ui, &content, &world);
    });
}
#[test]
fn votes_and_declarations_show_what_is_expected_and_what_can_be_done() {
    let (content, mut world) = asked("GBR", "scottish", SelfRuleAim::Independence);
    let words = panel(460.0, |ui| {
        page(ui, &content, &world);
    });
    expect(&words, &["Agree to a vote"]);
    fn scots(w: &mut World) -> &mut SelfRuleMovement {
        let list = &mut w.strategy.as_mut().unwrap().independence.movements;
        list.iter_mut()
            .find(|m| m.people.id() == "scottish")
            .unwrap()
    }
    let result = {
        let m = scots(&mut world).clone();
        world.vote_count(&m, false, 0)
    };
    let day = CampaignDay::new(200);
    let m = scots(&mut world);
    m.demand = None;
    m.vote = Some(SelfRuleVote { day, agreed: false });
    for width in [380.0, 620.0] {
        let words = panel(width, |ui| {
            page(ui, &content, &world);
        });
        expect(
            &words,
            &["without your agreement", "Agree to it", "Stop the vote"],
        );
    }
    assert_eq!(alerts(&world).len(), 1);
    let m = scots(&mut world);
    m.vote = None;
    m.result = Some(result);
    m.declared = Some(CampaignDay::new(0));
    let words = panel(460.0, |ui| {
        page(ui, &content, &world);
    });
    expect(
        &words,
        &[
            "Independence declared",
            "Let them go",
            "Take over their offices",
            "turnout",
        ],
    );
    assert_eq!(alerts(&world).len(), 1);
}

#[test]
fn a_struggle_abroad_leads_to_its_movement() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("JPN"), 5).unwrap();
    // Too weak for the list of the strongest, so only the link can bring it up.
    let all = &state(&world).unwrap().independence.movements;
    let weakest = (all.iter().filter(|m| m.country.0 != "JPN"))
        .min_by_key(|m| (world.self_rule_strength(m), m.id))
        .unwrap();
    let plain = panel(460.0, |ui| {
        page(ui, &content, &world);
    });
    assert!(!plain.iter().any(|w| w.contains(&weakest.title())));
    let words = panel(460.0, |ui| {
        if ui
            .data(|d| d.get_temp::<bool>(egui::Id::new("asked")))
            .is_none()
        {
            ui.data_mut(|d| d.insert_temp(egui::Id::new("asked"), true));
            go_to(ui, weakest.id);
        }
        page(ui, &content, &world);
    });
    expect(&words, &[&weakest.title(), "Speak up for them"]);
}
