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
/// Every page of one country's diplomacy panel, one after another.
pub(super) fn dossier(width: f32, content: &Content, world: &World, other: &str) -> Vec<String> {
    use diplomacy::{Desk, Diplomacy};
    [
        Desk::Treaties,
        Desk::Embassy,
        Desk::Intelligence,
        Desk::Pressure,
        Desk::Profile,
    ]
    .into_iter()
    .flat_map(|desk| {
        panel(width, |ui| {
            Diplomacy::at(desk).show(ui, content, world, &id(other));
        })
    })
    .collect()
}
pub(super) fn expect(words: &[String], labels: &[&str]) {
    for label in labels {
        assert!(
            words.iter().any(|w| w.contains(label)),
            "missing {label:?} in {words:?}"
        );
    }
}

/// Click the first text with this name, then return the words of the next frame.
fn click_word(
    ctx: &egui::Context,
    size: Vec2,
    word: &str,
    draw: &mut impl FnMut(&egui::Context),
) -> Vec<(String, Rect)> {
    let mut frame = |events| texts(&ctx.run(input(size.x, size.y, events), &mut *draw));
    let _ = frame(vec![]);
    let at = frame(vec![])
        .iter()
        .find(|(text, _)| text == word)
        .unwrap_or_else(|| panic!("no {word:?}"))
        .1
        .center();
    let _ = frame(press(at, true));
    let _ = frame(press(at, false));
    let _ = frame(vec![]);
    frame(vec![])
}
#[test]
fn tabs_keep_to_one_line_and_put_the_rest_in_a_list() {
    let options = [
        (0, "Crises (2)"),
        (1, "Flashpoints (3)"),
        (2, "Alliances"),
        (3, "Assembly (1)"),
        (4, "Blocs"),
        (5, "Intelligence"),
    ];
    for (width, all) in [(620.0, true), (420.0, false), (272.0, false)] {
        for open in 0..options.len() {
            let mut value = open;
            let ctx = context();
            let mut draw = |ctx: &egui::Context| {
                egui::CentralPanel::default().show(ctx, |ui| tabs(ui, &mut value, &options));
            };
            let size = Vec2::new(width, 400.0);
            let _ = ctx.run(input(size.x, size.y, vec![]), &mut draw);
            let shown = texts(&ctx.run(input(size.x, size.y, vec![]), &mut draw));
            let line = shown[0].1.center().y;
            for (text, rect) in &shown {
                assert!(
                    (rect.center().y - line).abs() < 8.0,
                    "{text} wraps at {width}"
                );
                assert!(rect.right() < width, "{text} leaves {width}");
            }
            assert!(shown.iter().any(|(text, _)| text == options[open].1));
            assert_eq!(shown.iter().any(|(text, _)| text == "More"), !all);
            if all {
                continue;
            }
            let hidden = options
                .iter()
                .find(|(_, label)| shown.iter().all(|(text, _)| text != label))
                .unwrap();
            let listed = click_word(&ctx, size, "More", &mut draw);
            assert!(listed.iter().any(|(text, _)| text == hidden.1));
            let _ = click_word(&ctx, size, hidden.1, &mut draw);
            assert_eq!(value, hidden.0, "the list opens the page it names");
        }
    }
}
#[test]
fn alerts_without_room_are_counted_and_listed() {
    let rest: Vec<alerts::Alert> = ["A strike", "A letter", "A bill"]
        .into_iter()
        .zip([
            alerts::AlertTarget::Politics,
            alerts::AlertTarget::Council,
            alerts::AlertTarget::Treasury,
        ])
        .map(|(title, target)| alerts::Alert {
            icon: "warning",
            color: WARN,
            title: title.into(),
            text: "Something happened.".into(),
            target,
        })
        .collect();
    let ctx = context();
    let mut chosen = None;
    let mut draw = |ctx: &egui::Context| {
        egui::CentralPanel::default().show(ctx, |ui| {
            chosen = alerts::more_button(ui, &rest).or(chosen.take());
        });
    };
    let size = Vec2::new(700.0, 500.0);
    let listed = click_word(&ctx, size, "+3", &mut draw);
    for alert in &rest {
        assert!(listed.iter().any(|(text, _)| text == &alert.title));
    }
    let _ = click_word(&ctx, size, "A letter", &mut draw);
    assert_eq!(chosen, Some(alerts::AlertTarget::Council));
    let ctx = context();
    let output = ctx.run(input(700.0, 500.0, vec![]), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            alerts::more_button(ui, &[]);
        });
    });
    assert!(texts(&output).is_empty(), "nothing is said when all fit");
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

            let words = dossier(width, &content, &world, "IND");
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
                        ..Default::default()
                    }
                    .show(ui, &content, &world);
                });
                expect(&words, &["State funding", "National focus", "Technology"]);
                expect(&words, &["Research "]);
            }
        }
        assert_eq!(world.hash(), before);
    }
}
/// A country with something to answer, share and finish in its laboratories.
fn busy_laboratories(content: &Content) -> World {
    let mut world = World::new(content, id("FRA"), 3).unwrap();
    let day = world.day;
    let s = world.strategy.as_mut().unwrap();
    for r in &mut s.relations {
        if r.a == id("DEU") && r.b == id("FRA") {
            r.opinion = 80;
        }
    }
    let (moment, offer) = (s.next_id, s.next_id + 1);
    s.next_id += 2;
    s.industry.labs.offers.push(LabOffer {
        id: offer,
        from: id("DEU"),
        kind: LabOfferKind::Joint {
            tech: "genome_mapping".into(),
        },
        expires: CampaignDay::new(day.units() + 30),
    });
    let r = &mut s.industry.nations.get_mut(&id("FRA")).unwrap().research;
    for key in project("great_collider").unwrap().requires {
        for t in tech_path(&r.known, tech(key).unwrap()) {
            r.known.insert(t.key.into());
        }
    }
    r.moment = Some(LabMoment {
        id: moment,
        kind: MomentKind::Overrun,
        subject: "great_collider".into(),
        day,
        expires: CampaignDay::new(day.units() + 30),
    });
    for order in [
        LabOrder::StartProject {
            project: "great_collider".into(),
        },
        LabOrder::ProposeJoint {
            target: id("DEU"),
            tech: "computer_aided_design".into(),
        },
        LabOrder::Plan {
            tech: "autonomous_factories".into(),
        },
    ] {
        world
            .strategy
            .as_mut()
            .unwrap()
            .nations
            .get_mut(&id("FRA"))
            .unwrap()
            .influence = INFLUENCE_CAP;
        world
            .issue(
                content,
                Action::Strategy {
                    action: StrategyAction::Industry(IndustryOrder::Lab(order)),
                },
            )
            .unwrap();
    }
    world.validate(content).unwrap();
    world
}
#[test]
fn laboratories_show_decisions_projects_partners_and_the_world() {
    use research::{Research, View};
    let content = Content::grand_strategy_bundled().unwrap();
    let world = busy_laboratories(&content);
    let before = world.hash();
    for width in [360.0, 580.0] {
        let view = |view: View| {
            panel(width, |ui| {
                Research {
                    view,
                    partner: Some(id("DEU")),
                    ..Default::default()
                }
                .show(ui, &content, &world);
            })
        };
        expect(
            &view(View::Tree),
            &[
                "Over budget, naturally",
                "Stretch it out",
                "Otherwise:",
                "Research plan",
                "Open the whole tree",
            ],
        );
        expect(
            &view(View::Projects),
            &[
                "Great Collider",
                "Under way",
                "Out of reach",
                "Abandon it",
                "left",
            ],
        );
        expect(
            &view(View::Partners),
            &[
                "Germany offers to study",
                "Accept",
                "Joint programmes",
                "Buy a licence",
                "Keep technology from them",
            ],
        );
        expect(&view(View::World), &["United States", " a day"]);
    }
    assert_eq!(world.hash(), before);
    let found = alerts::alerts(&content, &world);
    assert!(found.iter().any(|a| a.title == "Over budget, naturally"));
}
#[test]
fn the_whole_tree_fits_every_screen_and_plans_a_path() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 3).unwrap();
    for (width, height) in [(1600.0, 1000.0), (1000.0, 640.0), (680.0, 560.0)] {
        let ctx = context();
        let map = RefCell::new(techmap::TechMap::default());
        let picked = RefCell::new(None);
        let result = RefCell::new(None);
        map.borrow_mut().show_at(Some("computer_aided_design"));
        let run = |events| {
            texts(&ctx.run(input(width, height, events), |ctx| {
                let mut map = map.borrow_mut();
                if let Some(o) = map.show(ctx, &content, &world, &mut picked.borrow_mut()) {
                    result.replace(Some(o));
                }
            }))
        };
        for _ in 0..3 {
            run(vec![]);
        }
        let words = run(vec![]);
        for label in ["Technology", "Industry", "Computer-Aided Design"] {
            assert!(words.iter().any(|(t, _)| t == label), "missing {label}");
        }
        // Pick by pressing the card, then ask for the way there.
        picked.replace(Some("industrial_robotics"));
        run(vec![]);
        let words = run(vec![]);
        let (_, at) = words
            .iter()
            .find(|(t, _)| t.starts_with("Research everything needed"))
            .expect("the way there");
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height));
        if screen.shrink(20.0).contains(at.center()) {
            run(press(at.center(), true));
            run(press(at.center(), false));
            assert_eq!(
                result.borrow().clone(),
                Some(Outcome::Order(labs::lab(LabOrder::Plan {
                    tech: "industrial_robotics".into()
                })))
            );
        }
    }
}
#[test]
fn every_laboratory_icon_exists() {
    let names = TECHS
        .iter()
        .map(|t| t.icon)
        .chain(PROJECTS.iter().map(|p| p.icon))
        .chain(MomentKind::ALL.iter().map(|m| m.icon()))
        .chain(ResearchFocus::ALL.iter().map(|f| f.icon()))
        .chain(TechBranch::ALL.iter().map(|b| research::branch_symbol(*b)));
    let missing = theme::icon("no-such-icon");
    for name in names {
        assert_ne!(theme::icon(name), missing, "{name}");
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
    let begun = press_first("Start ", &|ui| {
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
#[test]
fn great_projects_name_their_bill_before_the_player_commits() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 3).unwrap();
    let words = panel(620.0, |ui| {
        labs::projects(ui, &content, &world);
    });
    for project in &PROJECTS {
        let bill = labs::yearly_bill(&content, &world.player, project);
        assert!(bill.starts_with('$') && bill != "$0M", "{bill}");
        assert!(
            words
                .iter()
                .any(|w| w.starts_with(&format!("{bill} a year for")))
        );
    }
}
/// 1280x720 at 140% interface scale leaves 914x514 points for the card.
#[test]
fn a_decision_card_fits_a_low_screen() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = sample::world(&content, "GBR");
    let ctx = context();
    let mut words = vec![];
    for _ in 0..4 {
        words = texts(&ctx.run(input(914.0, 514.0, vec![]), |ctx| {
            decisions::popup(ctx, &content, &world);
        }));
    }
    for label in ["A Currency You Can Hold", "Decide later"] {
        let at = words.iter().find(|(text, _)| text == label).unwrap().1;
        assert!(at.top() > 0.0 && at.bottom() < 514.0, "{label} at {at:?}");
    }
}
