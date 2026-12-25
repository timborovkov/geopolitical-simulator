use super::*;
use comfort::{Stops, Watch};
use std::sync::OnceLock;

/// The three kinds of start a newcomer is most likely to meet.
const STARTS: [&str; 3] = ["DEU", "CHN", "SAU"];
/// Window sizes a player can have: small, and small at 140% interface scale.
const SIZES: [(f32, f32); 2] = [(1280.0, 720.0), (1280.0 / 1.4, 720.0 / 1.4)];

fn content() -> &'static Content {
    static PACK: OnceLock<Content> = OnceLock::new();
    PACK.get_or_init(|| Content::grand_strategy_bundled().unwrap())
}
fn start(code: &str) -> World {
    World::new(content(), CountryId(code.into()), 2000).unwrap()
}
fn later(code: &str, days: u32) -> World {
    let mut world = start(code);
    world.advance(content(), DaySpan::new(days)).unwrap();
    world
}
fn app(ctx: &egui::Context, world: World) -> GameApp {
    let mut app = GameApp::from_context(ctx, content().clone(), settings::Preferences::default());
    theme::install(ctx);
    app.selected = world.player.clone();
    // The opening card would cover everything these tests look at.
    app.shell.announced.insert((0, "opening".into()));
    app.world = Some(world);
    app
}
fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("geosim-guide-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn frame_with(
    ctx: &egui::Context,
    app: &mut GameApp,
    (width, height): (f32, f32),
    events: Vec<egui::Event>,
) -> Vec<(String, Rect)> {
    fn collect(shape: &egui::Shape, found: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                found.push((t.galley.text().to_owned(), t.visual_bounding_rect()));
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, found)),
            _ => {}
        }
    }
    let input = egui::RawInput {
        focused: true,
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height))),
        events,
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| app.render(ctx));
    let mut found = vec![];
    output
        .shapes
        .iter()
        .for_each(|s| collect(&s.shape, &mut found));
    found
}
fn settle(ctx: &egui::Context, app: &mut GameApp, size: (f32, f32)) -> Vec<(String, Rect)> {
    for _ in 0..4 {
        frame_with(ctx, app, size, vec![]);
    }
    frame_with(ctx, app, size, vec![])
}
fn click(ctx: &egui::Context, app: &mut GameApp, size: (f32, f32), label: &str) {
    let words = settle(ctx, app, size);
    let at = words
        .iter()
        .find(|(text, _)| text == label)
        .unwrap_or_else(|| panic!("{label:?} is not on screen: {words:?}"))
        .1
        .center();
    for pressed in [true, false] {
        let events = vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ];
        frame_with(ctx, app, size, events);
    }
}
fn shows(words: &[(String, Rect)], text: &str) -> bool {
    words.iter().any(|(word, _)| word.contains(text))
}

#[test]
fn every_country_has_a_brief_and_every_word_leads_somewhere() {
    for country in &content().countries {
        assert!(briefs::of(&country.id.0).is_some(), "{}", country.name);
    }
    let written = briefs::BRIEFS.iter().map(|b| b.country);
    let known: std::collections::BTreeSet<_> = written.chain(sim_core::added_powers()).collect();
    assert_eq!(known.len(), content().countries.len());
    let names: Vec<_> = glossary::TERMS.iter().map(|t| t.name).collect();
    for term in glossary::TERMS {
        assert_eq!(names.iter().filter(|n| **n == term.name).count(), 1);
        for other in term.see {
            assert!(names.contains(other), "{} leads to {other}", term.name);
        }
    }
    assert_eq!(glossary::find("envoy")[0].name, "Envoy");
    assert_eq!(glossary::find("LEGIT")[0].name, "Legitimacy");
    assert!(glossary::find("zzz").is_empty());
}

#[test]
fn advice_is_short_reasoned_and_leaves_the_world_alone() {
    for code in STARTS {
        for days in [0, 40] {
            let world = later(code, days);
            let before = world.hash();
            let found = advisor::advice(content(), &world);
            assert!((3..=5).contains(&found.len()), "{code} {days}: {found:?}");
            for item in &found {
                assert!(!item.title.is_empty() && !item.why.is_empty());
                assert!(item.title.len() < 60, "{}", item.title);
            }
            assert_eq!(world.hash(), before);
        }
    }
    let hungry = advisor::advice(content(), &start("SAU"));
    assert_eq!(hungry[0].go, Go::Programme("agriculture"));
}

#[test]
fn a_suggestion_disappears_once_it_is_followed() {
    let mut world = start("DEU");
    let focus = suggest::focus(content(), &world).unwrap().id;
    let starting = |world: &World| {
        advisor::advice(content(), world)
            .iter()
            .any(|a| matches!(a.go, Go::Focus(_)))
    };
    assert!(starting(&world) && !suggest::ever(&world, Task::Focus));
    let action = suggest::begin(focus);
    world
        .issue_with_receipt(content(), Action::Strategy { action })
        .unwrap();
    assert!(!starting(&world) && suggest::ever(&world, Task::Focus));
}

#[test]
fn unpaid_bills_come_before_everything_else() {
    let mut world = later("DEU", 40);
    let me = world.player.clone();
    world.countries.get_mut(&me).unwrap().arrears.0 = 5_000;
    let found = advisor::advice(content(), &world);
    assert_eq!(found[0].go, Go::Open(Tab::Treasury));
}

#[test]
fn lessons_fit_the_system_of_rule() {
    let said = |code: &str| {
        let world = start(code);
        tour::lesson(tour::Step::Power, content(), &world, "Space")
            .unwrap()
            .text
    };
    assert!(said("DEU").contains("Voters"));
    for code in ["CHN", "SAU"] {
        assert!(said(code).contains("inner circle"), "{code}");
    }
    for code in STARTS {
        let world = start(code);
        for step in tour::Step::ALL {
            let lesson = tour::lesson(step, content(), &world, "Space");
            let Some(lesson) = lesson else {
                panic!("{code} has no {step:?} lesson on the first day");
            };
            assert!(lesson.text.len() < 190, "{step:?}: {}", lesson.text);
        }
    }
}

#[test]
fn the_tour_follows_real_orders_and_can_be_left_and_resumed() {
    for size in SIZES {
        let ctx = egui::Context::default();
        let mut app = app(&ctx, start("DEU"));
        app.tour_start(true);
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "Look around"), "{size:?}: {words:?}");
        click(&ctx, &mut app, size, "Next");
        assert!(shows(&settle(&ctx, &mut app, size), "Read your numbers"));
        click(&ctx, &mut app, size, "Next");
        click(&ctx, &mut app, size, "Open the focus tree");
        assert!(app.tab == Tab::Agendas);
        // The tree opens on the suggested focus. Its button gives the real order, puts
        // the tree away, and the guide moves on by itself.
        let focus = suggest::focus(content(), app.world.as_ref().unwrap())
            .unwrap()
            .id;
        let words = settle(&ctx, &mut app, size);
        assert!(
            words.iter().any(|(text, _)| text.starts_with("Begin (")),
            "{focus}: {words:?}"
        );
        app.carry_out(grand::Outcome::Order(suggest::begin(focus)));
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "Send an envoy") && shows(&words, "Well done."));
        click(&ctx, &mut app, size, "End the tour");
        app.tab = Tab::Overview;
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "What now?") && !shows(&words, "End the tour"));
        app.tour_start(false);
        assert!(shows(&settle(&ctx, &mut app, size), "Send an envoy"));
    }
}

#[test]
fn cards_stay_inside_the_window_with_and_without_a_panel() {
    for code in ["DEU", "SAU"] {
        for size in SIZES {
            for touring in [false, true] {
                let ctx = egui::Context::default();
                let mut app = app(&ctx, later(code, 40));
                app.guidance.saved.running = touring;
                for tab in [Tab::Overview, Tab::Factions] {
                    app.tab = tab;
                    settle(&ctx, &mut app, size);
                    let slot = app.guide_slot(&ctx).expect("room for the guide");
                    assert!(slot.left() >= 0.0 && slot.right() <= size.0);
                    assert!(slot.bottom() <= size.1 && slot.width() >= 200.0);
                }
            }
        }
    }
}

#[test]
fn progress_outlives_the_session_and_bad_files_mean_a_first_visit() {
    let place = folder("progress").join("first-hour.progress");
    let mut guidance = Guidance::at(place.clone());
    assert_eq!(guidance.saved, Saved::default());
    guidance.saved.step = Some("law".into());
    guidance.saved.running = true;
    guidance.saved.stops = Stops::Answers;
    guidance.store();
    assert_eq!(Guidance::at(place.clone()).saved, guidance.saved);
    std::fs::write(&place, "{\"step\": 7").unwrap();
    assert_eq!(Guidance::at(place.clone()).saved, Saved::default());
    std::fs::remove_dir_all(place.parent().unwrap()).unwrap();
}

#[test]
fn autosaves_rotate_and_leave_other_files_alone() {
    let folder = folder("rotation");
    let world = start("DEU");
    let name = |day: &str| {
        let fixed = persistence::autosave_path(&world);
        let fixed = fixed.file_name().unwrap().to_str().unwrap().to_owned();
        fixed
            .replacen("DEU-", &format!("DEU-{day}-"), 1)
            .replace(".json", &format!("-{:x}.json", world.seed))
    };
    let own = comfort::autosave_path(&world);
    assert_eq!(
        own.file_name().unwrap().to_str(),
        Some(&*name("2000-01-01"))
    );
    let other = "autosave-GBR-2000-02-01-1-2-3-v43.json";
    for untouched in ["my campaign.json", other, "autosave-DEU-1-2-3-v43.json"] {
        std::fs::write(folder.join(untouched), "{}").unwrap();
    }
    let then = std::time::SystemTime::now() - Duration::from_secs(10_000);
    let mut minute = 0;
    for year in 2000..2006 {
        for month in ["01", "04", "07", "10"] {
            let path = folder.join(name(&format!("{year}-{month}-01")));
            let file = std::fs::File::create(&path).unwrap();
            minute += 60;
            file.set_modified(then + Duration::from_secs(minute))
                .unwrap();
            comfort::prune(&path);
        }
    }
    let mut left: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    for untouched in ["my campaign.json", other, "autosave-DEU-1-2-3-v43.json"] {
        assert!(left.iter().any(|n| n == untouched), "{left:?}");
    }
    let days = [
        "2002-01-01",
        "2003-01-01",
        "2004-01-01",
        "2005-01-01",
        "2005-04-01",
        "2005-07-01",
        "2005-10-01",
    ];
    for day in days {
        assert!(left.contains(&name(day)), "{day} is missing in {left:?}");
    }
    assert_eq!(left.len(), 3 + days.len());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn loading_asks_only_when_progress_would_be_lost() {
    let folder = folder("question");
    let path = folder.join("wanted.json");
    let wanted = later("CHN", 2);
    persistence::save(&path, &wanted, content()).unwrap();

    let ctx = egui::Context::default();
    let size = SIZES[1];
    let mut fresh = app(&ctx, start("DEU"));
    fresh.request_load(path.clone());
    assert_eq!(fresh.world.as_ref().unwrap().player.0, "CHN");
    // What was just loaded is on disk already.
    fresh.request_load(path.clone());
    assert!(!fresh.guidance.comfort.asking());

    let ctx = egui::Context::default();
    let mut played = app(&ctx, later("DEU", 3));
    played.request_load(path.clone());
    assert!(played.guidance.comfort.asking());
    click(&ctx, &mut played, size, "Cancel");
    assert_eq!(played.world.as_ref().unwrap().player.0, "DEU");
    assert!(!played.guidance.comfort.asking());
    played.request_load(path);
    click(&ctx, &mut played, size, "Load without saving");
    assert_eq!(played.world.as_ref().unwrap().hash(), wanted.hash());

    let entry = menu::saves(&folder).remove(0);
    assert_eq!(
        played
            .guidance
            .comfort
            .describe(content(), &entry)
            .as_deref(),
        Some("China · 3 January 2000")
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_clock_stops_only_for_what_the_player_chose() {
    let mut world = later("DEU", 1);
    let mut watches: Vec<Watch> = [Stops::News, Stops::Danger, Stops::Answers, Stops::Never]
        .map(|s| Watch::new(s, &world))
        .into();
    let mut halts =
        |world: &World| -> Vec<bool> { watches.iter_mut().map(|w| w.halts(world)).collect() };
    world.events.clear();
    assert_eq!(halts(&world), [false; 4]);
    let me = world.player.clone();
    world.countries.get_mut(&me).unwrap().arrears.0 = 10;
    assert_eq!(halts(&world), [false, true, false, false]);
    // The same trouble the next day is no news.
    assert_eq!(halts(&world), [false; 4]);
    let state = &mut **world.strategy.as_mut().unwrap();
    state.decisions.push(sim_core::PendingDecision {
        id: 99_999,
        event: "test".into(),
        day: world.day,
        expires: world.day,
    });
    assert_eq!(halts(&world), [false, true, true, false]);
    // A law passed is worth reading, not worth stopping for; the fall of the cabinet is both.
    for (text, expected) in [
        (
            "A law passes against the government's wishes: Land reform.",
            [true, false, false, false],
        ),
        (
            "The government falls. A new cabinet takes over.",
            [true, true, false, false],
        ),
    ] {
        let mut event = later("DEU", 1).events.last().unwrap().clone();
        event.text = text.into();
        event.day = world.day;
        event.country = me.clone();
        event.important = true;
        world.events = vec![event];
        assert_eq!(halts(&world), expected, "{text}");
    }
}

#[test]
fn main_numbers_explain_themselves() {
    for code in STARTS {
        for days in [0, 40] {
            let world = later(code, days);
            let before = world.hash();
            let ctx = egui::Context::default();
            theme::install(&ctx);
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    explain::cash(ui, content(), &world);
                    explain::influence(ui, content(), &world);
                    explain::approval(ui, content(), &world);
                    explain::needs(ui, &world);
                    explain::rank(ui, content(), &world);
                    explain::forces(ui, &world);
                });
            });
            assert!(!output.shapes.is_empty());
            assert_eq!(world.hash(), before);
        }
    }
}

#[test]
fn every_map_mode_can_be_chosen_from_the_menu() {
    let ctx = egui::Context::default();
    let size = (1600.0, 1000.0);
    let mut app = app(&ctx, start("GBR"));
    click(&ctx, &mut app, size, "Political");
    let words = settle(&ctx, &mut app, size);
    for lens in grand::lens::Lens::ALL {
        assert!(shows(&words, lens.title()), "{} is missing", lens.title());
    }
}

/// Only decisions and grave news stop the clock; the rest passes by beside the map.
#[test]
fn far_fewer_days_stop_the_clock_than_carry_important_news() {
    for code in ["GBR", "SAU"] {
        let mut world = World::new(content(), CountryId(code.into()), 3).unwrap();
        let mut watches = [Stops::News, Stops::Danger].map(|s| Watch::new(s, &world));
        let mut halts = [0, 0];
        for _ in 0..3 * 365 {
            world.advance(content(), DaySpan::new(1)).unwrap();
            for (n, w) in halts.iter_mut().zip(&mut watches) {
                *n += i32::from(w.halts(&world));
            }
        }
        println!("{code}: {halts:?} stops in three years, all news and danger only");
        assert!(halts[1] >= 3, "{code}: {halts:?}");
        assert!(halts[1] * 3 < halts[0] * 2, "{code}: {halts:?}");
    }
}
