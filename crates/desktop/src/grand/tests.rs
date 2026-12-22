use super::*;
use std::cell::RefCell;

pub(super) fn context() -> egui::Context {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    ctx.style_mut(|s| s.animation_time = 0.0);
    ctx
}
pub(super) fn input(width: f32, height: f32, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        focused: true,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
        events,
        ..Default::default()
    }
}
pub(super) fn texts(output: &egui::FullOutput) -> Vec<(String, Rect)> {
    fn collect(shape: &Shape, found: &mut Vec<(String, Rect)>) {
        match shape {
            Shape::Text(t) => {
                found.push((t.galley.text().to_owned(), t.visual_bounding_rect()));
            }
            Shape::Vec(v) => v.iter().for_each(|s| collect(s, found)),
            _ => {}
        }
    }
    let mut found = vec![];
    for shape in &output.shapes {
        collect(&shape.shape, &mut found);
    }
    found
}
pub(super) fn press(at: Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(at),
        egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}
/// Render a docked panel tall enough to paint everything, check that nothing
/// leaves its column, and return the words on it.
pub(super) fn panel(width: f32, mut draw: impl FnMut(&mut Ui)) -> Vec<String> {
    let ctx = context();
    let mut last = vec![];
    for _ in 0..3 {
        let output = ctx.run(input(width, 6000.0, vec![]), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| draw(ui));
            });
        });
        last = texts(&output);
    }
    for (text, rect) in &last {
        assert!(
            rect.left() >= -1.0 && rect.right() <= width + 1.0,
            "{text:?} leaves a {width}px panel at {rect:?}, beside {:?}",
            last.iter()
                .filter(|(_, r)| (r.center().y - rect.center().y).abs() < 30.0)
                .map(|(t, _)| t)
                .collect::<Vec<_>>()
        );
    }
    last.into_iter().map(|(text, _)| text).collect()
}
pub(super) fn expect(words: &[String], labels: &[&str]) {
    for label in labels {
        assert!(
            words.iter().any(|w| w.contains(label)),
            "missing {label:?} in {words:?}"
        );
    }
}

#[test]
fn every_panel_renders_at_both_widths_without_changing_the_world() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "PRK"] {
        let world = sample::world(&content, player);
        let before = world.hash();
        for width in [420.0, 620.0] {
            let words = panel(width, |ui| {
                power::Nation::default().show(ui, &content, &world);
            });
            expect(
                &words,
                &["Approval", "Prestige", "Ambition", "The powers", "Honours"],
            );
            assert!(words.iter().any(|w| w == &name_of(&content, player)));

            let words = panel(width, |ui| {
                diplomacy::Diplomacy::default().show(ui, &content, &world, &world.player);
            });
            expect(&words, &["Relations with the powers", "France", "Cuba"]);

            let words = panel(width, |ui| {
                diplomacy::Diplomacy::default().show(ui, &content, &world, &id("IND"));
            });
            expect(
                &words,
                &[
                    "India",
                    "Offers and agreements",
                    "Recall envoy",
                    "Impose sanctions",
                    "Declare war",
                    "Balance of power",
                    "Their circle",
                ],
            );

            let words = panel(width, |ui| {
                regional::Regional::default().show(ui, &content, &world, Some("NOR"));
            });
            expect(
                &words,
                &[
                    "Norway",
                    "Sphere at 60%",
                    "Recall envoy",
                    "Intervene",
                    "Envoys",
                    "Best openings",
                ],
            );

            let words = panel(width, |ui| {
                military::show(ui, &content, &world);
            });
            expect(
                &words,
                &[
                    "Iran–",
                    "Launch offensive",
                    "Offer white peace",
                    "Forces",
                    "Readiness",
                    "Mobilised",
                    "Hold the line",
                    "Concluded wars",
                ],
            );

            let words = panel(width, |ui| {
                agendas::Agendas::default().show(ui, &content, &world);
            });
            expect(
                &words,
                &[
                    "Current agenda",
                    "Expand the Foreign Service",
                    "National Wealth Fund",
                    "Doctrine of Deterrence",
                ],
            );
        }
        let words = panel(260.0, |ui| {
            alerts::outliner(ui, &content, &world);
        });
        expect(&words, &["Agenda", "Wars", "Training", "Envoys", "Norway"]);
        assert_eq!(world.hash(), before, "rendering changed {player}'s world");
    }
}
#[test]
fn quiet_openings_render_for_every_power() {
    let content = Content::grand_strategy_bundled().unwrap();
    for country in &content.countries {
        let world = World::new(&content, country.id.clone(), 3).unwrap();
        panel(420.0, |ui| {
            power::Nation::default().show(ui, &content, &world);
            military::show(ui, &content, &world);
            agendas::Agendas::default().show(ui, &content, &world);
            regional::Regional::default().show(ui, &content, &world, None);
            alerts::outliner(ui, &content, &world);
        });
        alerts::alerts(&content, &world);
    }
}
#[test]
fn panels_explain_themselves_without_the_strategy_layer() {
    let content = Content::recommended_bundled().unwrap();
    let world = World::new(&content, content.countries[0].id.clone(), 3).unwrap();
    let words = panel(420.0, |ui| {
        power::Nation::default().show(ui, &content, &world);
        military::show(ui, &content, &world);
        assert!(alerts::outliner(ui, &content, &world).is_none());
    });
    expect(&words, &["no grand-strategy layer"]);
    assert!(alerts::alerts(&content, &world).is_empty());
}
#[test]
fn alerts_lead_with_the_urgent_and_name_their_destination() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = sample::world(&content, "GBR");
    let found = alerts::alerts(&content, &world);
    let titles: Vec<_> = found.iter().map(|a| a.title.as_str()).collect();
    assert!(titles.contains(&"Decision pending"), "{titles:?}");
    assert!(titles.contains(&"Offer awaiting an answer"));
    assert!(titles.contains(&"Forces not ready"));
    assert!(titles.contains(&"France is standing aside"));
    assert_eq!(found[0].color, BAD);
    assert!(
        found
            .iter()
            .any(|a| a.target == alerts::AlertTarget::Diplomacy(id("FRA")))
    );
}
#[test]
fn popups_show_the_story_and_can_be_set_aside() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = sample::world(&content, "GBR");
    let before = world.hash();
    let ctx = context();
    let run = |events| {
        ctx.run(input(1200.0, 900.0, events), |ctx| {
            assert_eq!(decisions::popup(ctx, &content, &world), None);
        })
    };
    let mut output = run(vec![]);
    for _ in 0..2 {
        output = run(vec![]);
    }
    let words = texts(&output);
    let find = |label: &str| {
        words
            .iter()
            .find(|(text, _)| text == label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .1
            .center()
    };
    find("A Currency You Can Hold");
    find("Embrace the moment");
    let later = find("Decide later");
    run(press(later, true));
    run(press(later, false));
    let next = texts(&run(vec![]));
    assert!(next.iter().any(|(t, _)| t == "Whales in the Harbour"));
    assert!(decisions::blocking(&ctx, &content, &world));
    decisions::reopen(&ctx);
    let again = texts(&run(vec![]));
    assert!(again.iter().any(|(t, _)| t == "A Currency You Can Hold"));

    let ctx = context();
    let mut words = vec![];
    for _ in 0..3 {
        words = texts(&ctx.run(input(1200.0, 900.0, vec![]), |ctx| {
            decisions::proposal_popup(ctx, &content, &world);
        }));
    }
    for label in ["Brazil offers a trade agreement", "Accept", "Decline"] {
        assert!(words.iter().any(|(t, _)| t == label), "missing {label}");
    }
    let ctx = context();
    for _ in 0..3 {
        words = texts(&ctx.run(input(1200.0, 900.0, vec![]), |ctx| {
            let answer = decisions::announcement(
                ctx,
                "War in the Gulf",
                "World news",
                "The fleets are moving.",
                ("sword", "IRN"),
                Some("Go to the crisis"),
            );
            assert_eq!(answer, decisions::Answer::Open);
        }));
    }
    assert!(words.iter().any(|(t, _)| t == "Continue"));
    assert_eq!(world.hash(), before);
}
#[test]
fn destructive_orders_need_a_second_press() {
    let ctx = context();
    let order = StrategyAction::DeclareWar {
        target: id("FRA"),
        goal: WarGoal::Humiliate,
    };
    let quote = Ok(Quote {
        influence: 80,
        lines: vec!["War begins at once.".into()],
        ..Default::default()
    });
    let result = RefCell::new(None);
    let run = |events| {
        ctx.run(input(620.0, 400.0, events), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let pressed = confirm(
                    ui,
                    order.clone(),
                    "Declare war",
                    "sword",
                    "This starts a war.",
                    &quote,
                );
                if pressed.is_some() {
                    result.replace(pressed);
                }
            });
        })
    };
    let find = |output: &egui::FullOutput, label: &str| {
        texts(output)
            .into_iter()
            .find(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .1
            .center()
    };
    run(vec![]);
    let at = find(&run(vec![]), "Declare war");
    run(press(at, true));
    run(press(at, false));
    let armed = run(vec![]);
    assert_eq!(*result.borrow(), None, "one press must not commit");
    let at = find(&armed, "Confirm: Declare war");
    run(press(at, true));
    run(press(at, false));
    assert_eq!(*result.borrow(), Some(Outcome::Order(order.clone())));
}
#[test]
fn every_event_has_a_scene_and_every_scene_paints() {
    let ctx = context();
    let output = ctx.run(input(1200.0, 900.0, vec![]), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            for scene in scenes::ALL {
                let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(580.0, 209.0));
                scenes::paint(ui.painter(), rect, scene);
            }
        });
    });
    assert!(output.shapes.len() > 1000);
    let content = Content::grand_strategy_bundled().unwrap();
    let used: std::collections::HashSet<_> = content
        .strategy
        .as_ref()
        .unwrap()
        .events
        .iter()
        .map(|e| format!("{:?}", scenes::Scene::for_icon(&e.icon)))
        .collect();
    assert!(used.len() >= 6, "{used:?}");
}

#[test]
fn industry_and_research_render_in_every_view() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["USA", "SAU", "PRK", "MMR"] {
        let mut world = World::new(&content, id(player), 3).unwrap();
        world.advance(&content, DaySpan::new(20)).unwrap();
        let before = world.hash();
        for width in [360.0, 580.0] {
            let words = panel(width, |ui| {
                industry::Industry::default().show(ui, &content, &world);
            });
            expect(
                &words,
                &[
                    "Industrial income",
                    "Best investments now",
                    "Train another crew",
                ],
            );
            let words = panel(width, |ui| {
                industry::Industry {
                    view: industry::View::Industries,
                    open: Some(Good::Steel),
                    ..Default::default()
                }
                .show(ui, &content, &world);
            });
            expect(&words, &[Good::Consumer.info().industry, "Build a level"]);
            for good in [Good::Oil, Good::Services] {
                industry::choose_good(good);
                let words = panel(width, |ui| {
                    industry::Industry {
                        view: industry::View::Market,
                        ..Default::default()
                    }
                    .show(ui, &content, &world);
                });
                expect(&words, &["World prices", "Oil", "Need "]);
            }
            for branch in TechBranch::ALL {
                let picked = TECHS
                    .iter()
                    .rev()
                    .find(|t| t.branch == *branch)
                    .map(|t| t.key);
                let words = panel(width, |ui| {
                    research::Research {
                        branch: *branch,
                        picked,
                    }
                    .show(ui, &content, &world);
                });
                expect(&words, &["State funding", "Technology", "Research this"]);
            }
        }
        assert_eq!(world.hash(), before);
    }
}
#[test]
fn building_and_researching_are_one_click() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 3).unwrap();
    let press_first = |label: &str, draw: &dyn Fn(&mut Ui) -> Option<Outcome>| {
        let ctx = context();
        let result = RefCell::new(None);
        let run = |events| {
            ctx.run(input(580.0, 4000.0, events), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(outcome) = draw(ui) {
                        result.replace(Some(outcome));
                    }
                });
            })
        };
        run(vec![]);
        let at = texts(&run(vec![]))
            .into_iter()
            .find(|(t, _)| t.starts_with(label))
            .unwrap_or_else(|| panic!("missing {label}"))
            .1
            .center();
        run(press(at, true));
        run(press(at, false));
        result.into_inner()
    };
    let (best, _) = world.best_investments(&content, &world.player)[0];
    assert_eq!(
        press_first("Build", &|ui| industry::Industry::default()
            .show(ui, &content, &world)),
        // The first match is the view tab, which gives no order.
        None
    );
    let built = press_first("Build a level", &|ui| {
        industry::Industry {
            view: industry::View::Industries,
            open: Some(best),
            ..Default::default()
        }
        .show(ui, &content, &world)
    });
    assert_eq!(
        built,
        Some(Outcome::Order(StrategyAction::Industry(
            IndustryOrder::Expand { good: best }
        )))
    );
    let begun = press_first("Free team", &|ui| {
        research::Research::default().show(ui, &content, &world)
    });
    assert!(matches!(
        begun,
        Some(Outcome::Order(StrategyAction::Industry(
            IndustryOrder::Research { .. }
        )))
    ));
}
#[test]
fn economic_map_modes_colour_powers_and_smaller_states() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 3).unwrap();
    for lens in [
        lens::Lens::Industry,
        lens::Lens::Resources,
        lens::Lens::Research,
    ] {
        for code in ["GBR", "SAU", "NOR", "NER"] {
            assert!(
                lens.shade(&content, &world, code).is_some(),
                "{lens:?} {code}"
            );
            assert!(lens.hint(&content, &world, code).is_some());
        }
        assert!(lens.shade(&content, &world, "ATA").is_none());
        assert!(lens.legend(&content, &world).len() >= 3);
    }
}
