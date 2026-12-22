use super::*;
use std::cell::RefCell;

fn input(width: f32, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        focused: true,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 9000.0))),
        events,
        ..Default::default()
    }
}
fn collect(shape: &Shape, found: &mut Vec<(String, Rect)>) {
    match shape {
        Shape::Text(t) => found.push((t.galley.text().to_owned(), t.visual_bounding_rect())),
        Shape::Vec(v) => v.iter().for_each(|s| collect(s, found)),
        _ => {}
    }
}
/// A politics panel that remembers its state between frames.
struct Bench {
    ctx: egui::Context,
    width: f32,
    panel: RefCell<Politics>,
}
impl Bench {
    fn new(width: f32, scale: f32, panel: Politics) -> Self {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.set_zoom_factor(scale);
        ctx.style_mut(|s| s.animation_time = 0.0);
        Self {
            ctx,
            width,
            panel: RefCell::new(panel),
        }
    }
    fn frame(
        &self,
        content: &Content,
        world: &World,
        events: Vec<egui::Event>,
    ) -> (Vec<(String, Rect)>, Option<Outcome>) {
        let mut outcome = None;
        let output = self.ctx.run(input(self.width, events), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    outcome = self.panel.borrow_mut().show(ui, content, world);
                });
            });
        });
        let mut found = vec![];
        for shape in &output.shapes {
            collect(&shape.shape, &mut found);
        }
        (found, outcome)
    }
    fn words(&self, content: &Content, world: &World) -> Vec<String> {
        self.frame(content, world, vec![]);
        let (found, _) = self.frame(content, world, vec![]);
        for (text, rect) in &found {
            assert!(
                rect.left() >= -1.0 && rect.right() <= self.width + 1.0,
                "{text:?} leaves a {}px panel at {rect:?}",
                self.width
            );
        }
        found.into_iter().map(|(t, _)| t).collect()
    }
    fn click(&self, content: &Content, world: &World, label: &str) -> Option<Outcome> {
        self.words(content, world);
        let (found, _) = self.frame(content, world, vec![]);
        let at = found
            .iter()
            .rfind(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("no {label:?} in {found:?}"))
            .1
            .center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(content, world, vec![egui::Event::PointerMoved(at)]);
        self.frame(content, world, vec![button(true)]);
        self.frame(content, world, vec![button(false)]).1
    }
}
fn at(view: View) -> Politics {
    Politics {
        view,
        ..Default::default()
    }
}
fn movement(law: Statute, defending: bool) -> PopularMovement {
    PopularMovement {
        id: 9_001,
        law,
        defending,
        leader: GroupKind::Civic,
        support: 24,
        radicalism: 62,
        started: CampaignDay::new(0),
        talks_until: None,
        next_answer: CampaignDay::new(0),
    }
}
/// A country in every kind of trouble the panel can show.
fn stormy(content: &Content, player: &str) -> World {
    let mut world = World::new(content, id(player), 5).unwrap();
    let day = world.day;
    let p = polity(&mut world);
    p.unrest = 72;
    p.stage = UnrestStage::Uprising;
    p.legitimacy = 28;
    p.movements.push(movement(Statute::GreenTransition, false));
    p.upheaval = Some(Upheaval {
        kind: UpheavalKind::Revolution,
        leader: GroupKind::Labour,
        started: day,
        deadline: CampaignDay::new(day.units() + 30),
        answers: vec![],
    });
    p.unrest_history = vec![20, 35, 50, 72];
    p.legitimacy_history = vec![60, 50, 40, 28];
    world
}
fn polity(world: &mut World) -> &mut Polity {
    let me = world.player.clone();
    world
        .strategy
        .as_mut()
        .unwrap()
        .politics
        .countries
        .get_mut(&me)
        .unwrap()
}
fn has(words: &[String], label: &str) {
    assert!(
        words.iter().any(|w| w.contains(label)),
        "missing {label:?} in {words:?}"
    );
}

#[test]
fn every_view_fits_every_width_for_every_power() {
    let content = Content::grand_strategy_bundled().unwrap();
    for c in &content.countries {
        let world = World::new(&content, c.id.clone(), 1).unwrap();
        for view in [View::Government, View::Laws, View::Streets] {
            for (width, scale) in [(380.0, 1.0), (620.0, 1.0), (400.0, 1.4)] {
                let words = Bench::new(width, scale, at(view)).words(&content, &world);
                has(&words, "Legitimacy");
                has(
                    &words,
                    match view {
                        View::Government => "Tools of government",
                        View::Laws => "The statute book",
                        View::Streets => "Movements",
                    },
                );
            }
        }
    }
}
#[test]
fn trouble_is_shown_and_explained() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "MMR"] {
        let world = stormy(&content, player);
        for view in [View::Government, View::Laws, View::Streets] {
            for width in [380.0, 560.0] {
                let words = Bench::new(width, 1.0, at(view)).words(&content, &world);
                has(&words, "chance to survive");
                has(&words, UpheavalAnswer::Yield.label());
            }
        }
        let titles: Vec<_> = alerts(&content, &world)
            .into_iter()
            .map(|a| a.title)
            .collect();
        assert!(titles.contains(&UpheavalKind::Revolution.label().to_string()));
        assert!(titles.contains(&"A movement is turning radical".to_string()));
    }
}
#[test]
fn every_group_and_law_opens() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["USA", "IRN"] {
        let world = World::new(&content, id(player), 1).unwrap();
        for kind in GroupKind::ALL {
            let panel = Politics {
                group: Some(*kind),
                ..Default::default()
            };
            Bench::new(380.0, 1.0, panel).words(&content, &world);
        }
        for d in &STATUTES {
            let panel = Politics {
                view: View::Laws,
                laws: laws::LawBook {
                    category: Some(d.category),
                    law: Some(d.law),
                    ..Default::default()
                },
                ..Default::default()
            };
            has(
                &Bench::new(380.0, 1.0, panel).words(&content, &world),
                d.law.label(),
            );
        }
    }
}
#[test]
fn buttons_return_their_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("GBR"), 1).unwrap();
    let me = world.player.clone();
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap()
        .influence = 20_000;
    let law = Statute::UniversalCare;
    let panel = Politics {
        view: View::Laws,
        laws: laws::LawBook {
            category: Some(law.category()),
            law: Some(law),
            ..Default::default()
        },
        ..Default::default()
    };
    let outcome = Bench::new(560.0, 1.0, panel).click(&content, &world, "Propose this law");
    let Some(Outcome::Order(order)) = outcome else {
        panic!("no order returned");
    };
    assert_eq!(order, act(PoliticsOrder::Propose { law, decree: false }));

    let panel = Politics {
        group: Some(GroupKind::Business),
        ..Default::default()
    };
    let outcome = Bench::new(560.0, 1.0, panel).click(&content, &world, "Offer a party deal");
    let Some(Outcome::Order(order)) = outcome else {
        panic!("no order returned");
    };
    assert_eq!(
        order,
        act(PoliticsOrder::Court {
            group: GroupKind::Business
        })
    );

    polity(&mut world)
        .movements
        .push(movement(Statute::GreenTransition, false));
    let outcome = Bench::new(560.0, 1.0, at(View::Streets)).click(&content, &world, "Open talks");
    let Some(Outcome::Order(order)) = outcome else {
        panic!("no order returned");
    };
    assert_eq!(order, act(PoliticsOrder::Negotiate { movement: 9_001 }));
}
#[test]
fn map_modes_colour_every_known_state() {
    use super::super::lens::Lens;
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 1).unwrap();
    let minors = &world.strategy.as_ref().unwrap().minors;
    for lens in [Lens::Regime, Lens::Unrest] {
        assert!(!legend(lens, &content, &world).is_empty());
        for code in minors.keys().chain(world.countries.keys().map(|c| &c.0)) {
            assert!(hint(lens, &content, &world, code).is_some(), "{code}");
            assert!(
                shade(lens, &content, &world, code).is_some() || code == "SOM",
                "{code}"
            );
        }
        assert!(shade(lens, &content, &world, "ATA").is_none());
    }
}
