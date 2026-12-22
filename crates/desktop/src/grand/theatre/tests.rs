use super::super::{
    military::{self, Page},
    tests::{context, expect, input, panel, press, texts},
};
use super::*;
use sim_core::Action;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn order(world: &mut World, content: &Content, action: StrategyAction) {
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    world.issue(content, Action::Strategy { action }).unwrap();
}
/// India at war with Myanmar, with a campaign in Nepal if asked for.
fn at_war(content: &Content, campaign: bool) -> World {
    let mut world = World::new(content, id("IND"), 7).unwrap();
    if campaign {
        let target = "NPL".to_string();
        order(&mut world, content, act(TheatreOrder::Invade { target }));
    }
    let (target, goal) = (id("MMR"), WarGoal::Humiliate);
    order(
        &mut world,
        content,
        StrategyAction::DeclareWar { target, goal },
    );
    world.advance(content, DaySpan::new(9)).unwrap();
    world
}
/// Press the first piece of text that reads `label` and return what came back.
fn click(content: &Content, world: &World, page: Page, labels: &[&str]) -> Option<Outcome> {
    let ctx = context();
    military::open_page(&ctx, page);
    let outcome = std::cell::RefCell::new(None);
    let run = |events| {
        ctx.run(input(560.0, 6000.0, events), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(o) = military::show(ui, content, world) {
                    outcome.replace(Some(o));
                }
            });
        })
    };
    run(vec![]);
    for label in labels {
        run(vec![]);
        let words = texts(&run(vec![]));
        let at = words
            .iter()
            .find(|(t, _)| t.starts_with(label))
            .unwrap_or_else(|| panic!("missing {label:?} in {words:?}"))
            .1
            .center();
        run(press(at, true));
        run(press(at, false));
    }
    outcome.into_inner()
}
fn page(content: &Content, world: &World, width: f32, page: Page) -> Vec<String> {
    panel(width, |ui| {
        military::open_page(ui.ctx(), page);
        military::show(ui, content, world);
    })
}

#[test]
fn every_page_fits_in_peace_and_war() {
    let content = Content::grand_strategy_bundled().unwrap();
    let calm = World::new(&content, id("GBR"), 7).unwrap();
    let war = at_war(&content, true);
    let before = war.hash();
    for width in [380.0, 420.0, 560.0, 620.0] {
        for world in [&calm, &war] {
            let words = page(&content, world, width, Page::Formations);
            expect(&words, &["Formations"]);
            let words = page(&content, world, width, Page::Stores);
            expect(&words, &["Equipment", "Fuel", "Doctrine", "Firepower"]);
            let words = page(&content, world, width, Page::Campaigns);
            expect(&words, &["Best pretext", "Pretext"]);
        }
        let words = page(&content, &war, width, Page::Campaigns);
        expect(&words, &["Campaign in Nepal", "Withdraw"]);
        let words = page(&content, &war, width, Page::Peace);
        expect(&words, &["We ask", "We give", "Send these terms"]);
        let words = page(&content, &war, width, Page::Overview);
        expect(&words, &["Fall back", "All-out", "Launch offensive"]);
    }
    assert_eq!(war.hash(), before);
}
#[test]
fn front_and_supply_buttons_return_their_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = at_war(&content, false);
    let front = world.strategy.as_ref().unwrap().theatre.fronts[0].id;
    let got = click(&content, &world, Page::Overview, &["All-out"]);
    let want = TheatreOrder::SetFrontOrder {
        front,
        order: Some(FrontOrder::AllOut),
    };
    assert_eq!(got, Some(Outcome::Order(act(want))));
    let got = click(&content, &world, Page::Stores, &["Priority"]);
    let want = TheatreOrder::SetProduction {
        level: Production::Priority,
    };
    assert_eq!(got, Some(Outcome::Order(act(want))));
}
#[test]
fn a_formation_opens_to_its_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 7).unwrap();
    let f = world.strategy.as_ref().unwrap().theatre.commands[&id("GBR")].formations[0].clone();
    let labels = [f.name.as_str(), "Appoint a new commander"];
    let got = click(&content, &world, Page::Formations, &labels);
    let want = TheatreOrder::ReplaceCommander { formation: f.id };
    assert_eq!(got, Some(Outcome::Order(act(want))));
}
#[test]
fn the_peace_table_sends_what_was_laid_on_it() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = at_war(&content, false);
    let war = &mut world.strategy.as_mut().unwrap().wars[0];
    war.score = 60;
    let war = war.id;
    let demand = Demand::Goal(WarGoal::Humiliate);
    let name = world.demand_name(&content, &demand);
    let labels = [name.as_str(), "Send these terms"];
    let got = click(&content, &world, Page::Peace, &labels);
    let want = TheatreOrder::OfferSettlement {
        war,
        demands: vec![demand],
        concessions: vec![],
    };
    assert_eq!(got, Some(Outcome::Order(act(want))));
}
#[test]
fn campaign_targets_open_and_invading_asks_twice() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("IND"), 7).unwrap();
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let words = page(&content, &world, 560.0, Page::Campaigns);
    let target = "Nepal";
    expect(&words, &["Where force could settle it"]);
    let labels = ["All", target, "Invade", "Confirm: Invade"];
    let got = click(&content, &world, Page::Campaigns, &labels);
    let want = TheatreOrder::Invade {
        target: "NPL".into(),
    };
    assert_eq!(got, Some(Outcome::Order(act(want))));
}
