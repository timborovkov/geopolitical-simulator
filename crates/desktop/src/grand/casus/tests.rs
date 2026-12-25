use super::super::{
    diplomacy,
    military::{self, Page},
    tests::{expect, panel},
};
use super::*;
use sim_core::Action;

fn world(content: &Content, player: &str) -> World {
    World::new(content, id(player), 7).unwrap()
}
fn ground(world: &mut World, holder: &str, against: &str, kind: GroundKind, amount: i32) {
    let since = world.day;
    let state = &mut **world.strategy.as_mut().unwrap();
    let next = state.next_id;
    state.next_id += 1;
    state.theatre.grounds.push(Ground {
        id: next,
        holder: id(holder),
        against: id(against),
        kind,
        place: None,
        amount,
        since,
        until: CampaignDay::new(since.units() + 900),
    });
}
fn clash(world: &mut World, began: &str, against: &str) {
    let since = world.day;
    let state = &mut **world.strategy.as_mut().unwrap();
    let next = state.next_id;
    state.next_id += 1;
    state.theatre.skirmishes.push(Skirmish {
        id: next,
        kind: ClashKind::Border,
        began: id(began),
        against: id(against),
        place: began.into(),
        round: 1,
        since,
        expires: CampaignDay::new(since.units() + CLASH_DAYS),
        losses: [2, 5],
    });
}
#[test]
fn diplomacy_lists_the_grounds_and_who_would_be_alarmed() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = world(&content, "IND");
    ground(&mut w, "IND", "MMR", GroundKind::BorderIncident, 30);
    ground(&mut w, "MMR", "IND", GroundKind::BrokenTreaty, 24);
    let before = w.hash();
    for width in [380.0, 420.0, 560.0, 620.0] {
        let words = panel(width, |ui| {
            diplomacy::Diplomacy::at(diplomacy::Desk::Pressure).show(ui, &content, &w, &id("MMR"));
        });
        expect(
            &words,
            &[
                "Grounds for war",
                "Armed incident",
                "against you. Strongest",
                "Who this would alarm",
                "Raid the border",
                "Declare war",
            ],
        );
    }
    assert_eq!(w.hash(), before);
}
#[test]
fn a_clash_shows_its_answers_odds_and_deadline() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = world(&content, "IND");
    clash(&mut w, "MMR", "IND");
    let c = w.strategy.as_ref().unwrap().theatre.skirmishes[0].clone();
    for width in [380.0, 560.0] {
        let words = panel(width, |ui| {
            clash_terms(ui, &content, &w, &c);
        });
        expect(
            &words,
            &[
                "opened fire",
                "Strike back",
                "Hold the line",
                "Use the hotline",
                "80%",
                "your forces hold the line",
            ],
        );
    }
    assert!(alerts(&content, &w).iter().any(|a| a.icon == "crosshair"));
}
#[test]
fn the_war_screen_shows_a_ceasefire_and_the_way_out() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = world(&content, "IND");
    let me = id("IND");
    w.strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap()
        .influence = INFLUENCE_CAP;
    let action = StrategyAction::DeclareWar {
        target: id("MMR"),
        goal: WarGoal::Humiliate,
    };
    w.issue(&content, Action::Strategy { action }).unwrap();
    w.advance(&content, DaySpan::new(9)).unwrap();
    let show = |w: &World, page: Page| {
        panel(420.0, |ui| {
            military::open_page(ui.ctx(), page);
            military::show(ui, &content, w);
        })
    };
    expect(&show(&w, Page::Overview), &["Propose a ceasefire"]);
    expect(
        &show(&w, Page::Peace),
        &["What the war buys", "What would they accept?"],
    );
    let war = w.strategy.as_ref().unwrap().wars[0].id;
    let (since, until) = (w.day, CampaignDay::new(w.day.units() + 25));
    w.strategy.as_mut().unwrap().theatre.ceasefires.insert(
        war,
        Ceasefire {
            since,
            until,
            ordered: false,
            violations: [1, 0],
            last: None,
        },
    );
    expect(
        &show(&w, Page::Overview),
        &["Ceasefire until", "Extend the ceasefire", "Open fire again"],
    );
    assert!(alerts(&content, &w).iter().any(|a| a.icon == "hourglass"));
}
#[test]
fn the_map_shows_who_fears_the_player() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = world(&content, "IND");
    let calm = shade(&w, "MMR").unwrap();
    let alarm = Alarm {
        level: 50,
        notes: vec![],
    };
    w.strategy
        .as_mut()
        .unwrap()
        .theatre
        .alarm
        .entry(id("MMR"))
        .or_default()
        .insert(id("IND"), alarm);
    assert_ne!(shade(&w, "MMR").unwrap(), calm);
    assert!(hint(&w, "MMR").unwrap().contains("50"));
    assert_eq!(shade(&w, "NPL"), None);
}
