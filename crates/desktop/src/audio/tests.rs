use super::{
    cue::{Bed, Cue, Group},
    listen::{Listener, Scene, Touch, Wish, phrases, report},
    mixer::{Bank, Command, Levels, Mixer, Play, VOICES},
    output::spread,
    wav,
};
use sim_core::{CampaignDay, Content, DaySpan, Event, World};
use std::sync::Arc;

const FULL: Levels = Levels {
    interface: 1.0,
    events: 1.0,
    ambience: 1.0,
};
fn play(cue: Cue) -> Command {
    Command::Play(Play {
        cue,
        take: 0,
        gain: 1.0,
        speed: 1.0,
        delay: 0.0,
    })
}
fn mixer(cues: &[Cue], levels: Levels) -> Mixer {
    let mut mixer = Mixer::new(Arc::new(Bank::load(cues)), 48_000);
    mixer.apply(Command::Levels(levels));
    // Let the volume arrive.
    run(&mut mixer, 0.1);
    mixer
}
fn run(mixer: &mut Mixer, seconds: f32) -> Vec<[f32; 2]> {
    (0..(seconds * 48_000.0) as usize)
        .map(|_| mixer.frame())
        .collect()
}
fn peak(frames: &[[f32; 2]]) -> f32 {
    frames.iter().flatten().fold(0.0, |top, v| top.max(v.abs()))
}
/// The largest step from one frame to the next; a click is a large one.
fn jump(frames: &[[f32; 2]]) -> f32 {
    frames
        .windows(2)
        .map(|w| (w[0][0] - w[1][0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn every_sound_file_is_sound() {
    let files = Cue::ALL.iter().flat_map(|cue| {
        let bed = false;
        cue.manner().takes.iter().map(move |file| (*file, bed))
    });
    let mut total = 0;
    for (file, bed) in files.chain(Bed::ALL.iter().map(|bed| (bed.file(), true))) {
        total += file.len();
        let clip = wav::read(file).expect("a readable file");
        let seconds = clip.frames() as f32 / clip.rate as f32;
        assert!((0.03..=25.0).contains(&seconds), "{seconds} s");
        let peak = clip.samples.iter().map(|v| i32::from(*v).abs()).max();
        assert!((300..=29_000).contains(&peak.unwrap()), "peak {peak:?}");
        let mean =
            clip.samples.iter().map(|v| i64::from(*v)).sum::<i64>() / clip.samples.len() as i64;
        assert!(mean.abs() < 40, "constant offset {mean}");
        let (first, last) = (clip.frame(0), clip.frame(clip.frames() - 1));
        // A loop must meet itself; everything else starts and ends in silence.
        let edge = if bed {
            (first[0] - last[0]).abs()
        } else {
            first[0].abs().max(last[0].abs())
        };
        assert!(edge < 0.01, "a click of {edge}");
    }
    assert!(total < 6_000_000, "{total} bytes of sound");
}
#[test]
fn damaged_files_are_refused_quietly() {
    let good = Cue::War.manner().takes[0];
    for end in [0, 3, 11, 20, 47, 61] {
        assert!(wav::read(&good[..end]).is_none(), "cut at {end}");
    }
    let mut wrong = good.to_vec();
    wrong[22] = 9;
    assert!(wav::read(&wrong).is_none());
}
#[test]
fn a_sound_starts_and_ends_without_a_trace() {
    let mut m = mixer(&[Cue::Order], FULL);
    m.apply(play(Cue::Order));
    let heard = run(&mut m, 1.0);
    assert!(peak(&heard) > 0.05);
    assert_eq!(m.sounding(), 0);
    assert_eq!(peak(&run(&mut m, 0.1)), 0.0);
}
#[test]
fn many_loud_sounds_stay_below_full_scale() {
    let cues = [Cue::War, Cue::Nuclear, Cue::Coup, Cue::Peace, Cue::Brink];
    let mut m = mixer(&cues, FULL);
    for cue in cues {
        m.apply(play(cue));
        m.apply(play(cue));
    }
    let heard = run(&mut m, 4.0);
    assert!(peak(&heard) > 0.5 && peak(&heard) < 1.0);
}
#[test]
fn a_full_mixer_drops_the_least_important_sound() {
    let mut m = mixer(&[Cue::War, Cue::Battle, Cue::Press], FULL);
    for _ in 0..VOICES {
        m.apply(play(Cue::Battle));
    }
    // A click may not push out a battle, a declaration of war may.
    m.apply(play(Cue::Press));
    assert_eq!(m.sounding(), VOICES);
    run(&mut m, 0.3);
    m.apply(play(Cue::War));
    assert_eq!(m.sounding(), VOICES);
    assert!(jump(&run(&mut m, 0.2)) < 0.25);
}
#[test]
fn muting_fades_out_and_new_sounds_do_not_start() {
    let mut m = mixer(&[Cue::War], FULL);
    m.apply(Command::Bed(Bed::Calm));
    m.apply(play(Cue::War));
    run(&mut m, 1.0);
    m.apply(Command::Levels(Levels::default()));
    let fading = run(&mut m, 0.1);
    assert!(peak(&fading[..200]) > 0.0);
    assert_eq!(peak(&run(&mut m, 0.1)), 0.0);
    let before = m.sounding();
    m.apply(play(Cue::War));
    assert_eq!(m.sounding(), before);
}
#[test]
fn beds_cross_over_and_go_round_without_a_gap() {
    let mut m = mixer(&[], FULL);
    m.apply(Command::Bed(Bed::Calm));
    run(&mut m, 6.0);
    m.apply(Command::Bed(Bed::War));
    let level = |frames: &[[f32; 2]]| {
        (frames.iter().map(|f| f[0] * f[0]).sum::<f32>() / frames.len() as f32).sqrt()
    };
    // Past the crossing and once round the loop.
    let heard = run(&mut m, 27.0);
    for second in heard.chunks(48_000) {
        assert!(level(second) > 0.001, "the room fell silent");
    }
    assert!(jump(&heard) < 0.03, "a click of {}", jump(&heard));
}
#[test]
fn frames_reach_any_number_of_speakers() {
    let mut out = [9.0_f32; 1];
    spread([0.5, 0.1], &mut out);
    assert!((out[0] - 0.3).abs() < 1e-6);
    let mut out = [9.0_f32; 6];
    spread([0.5, 0.1], &mut out);
    assert_eq!(out, [0.5, 0.1, 0.0, 0.0, 0.0, 0.0]);
    let mut out = [0_i16; 2];
    spread([0.5, -0.5], &mut out);
    assert_eq!(out, [16_384, -16_384]);
}

#[test]
fn reports_have_the_cue_they_deserve() {
    for (text, cue) in [
        (
            "France declares war on Italy. War goal: Humiliate.",
            Some(Cue::War),
        ),
        (
            "Crisis: Russia confronts Poland with a demand to leave.",
            Some(Cue::Crisis),
        ),
        ("Iran and Israel are on the brink of war.", Some(Cue::Brink)),
        (
            "Peace treaty: white peace between Iran and Iraq.",
            Some(Cue::Peace),
        ),
        (
            "Surrender: Iran defeats Iraq. Iraq is publicly humiliated.",
            Some(Cue::Peace),
        ),
        ("New law: Universal health care.", Some(Cue::LawPassed)),
        (
            "The country votes no: Free press is dead.",
            Some(Cue::LawFailed),
        ),
        (
            "Nuclear ladder: Alert. Bombers stay in the air.",
            Some(Cue::Alarm),
        ),
        (
            "Nuclear ladder: The brink. One more step.",
            Some(Cue::Brink),
        ),
        (
            "Nuclear catastrophe: India and Pakistan lie in ruins. Nobody won.",
            Some(Cue::Nuclear),
        ),
        ("Trade pact signed with Japan.", Some(Cue::TreatySigned)),
        (
            "Agents of Russia are arrested and expelled.",
            Some(Cue::Spy),
        ),
        ("Research complete: Jet engines.", Some(Cue::Technology)),
        ("Counter-intelligence set to level 2.", None),
        ("Envoy posted to Peru.", None),
    ] {
        assert_eq!(report(text).map(|r| r.0), cue, "{text}");
    }
    // Far away, only what shakes the world is heard.
    let far = |text: &str| report(&format!("World news: {text}"));
    assert_eq!(
        far("France declares war on Italy."),
        Some((Cue::War, false))
    );
    assert_eq!(far("Spain occupies Andorra."), None);
}
/// Reworded reports would fall silent without anyone noticing.
#[test]
fn the_rules_still_use_these_words() {
    fn gather(folder: &std::path::Path, all: &mut String) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                gather(&path, all);
            } else if path.extension().is_some_and(|e| e == "rs") {
                all.push_str(&std::fs::read_to_string(path).unwrap());
            }
        }
    }
    let mut rules = String::new();
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/../sim-core/src");
    gather(std::path::Path::new(source), &mut rules);
    // Put together from two parts in the rules.
    let joined = [
        "catastrophe.",
        "Nuclear ladder: The brink",
        ": the brink.",
        "Nuclear ladder: ",
        " has fallen.",
        " will leave your alliance on ",
        " signed with ",
    ];
    for part in ["Nuclear ladder", "The brink", "Catastrophe"] {
        assert!(rules.contains(part));
    }
    for words in phrases().filter(|w| !joined.contains(w)) {
        assert!(
            rules.contains(words.trim()),
            "no rule says “{words}” any more"
        );
    }
}

fn content() -> Content {
    Content::grand_strategy_bundled().unwrap()
}
fn world(content: &Content) -> World {
    World::new(content, sim_core::CountryId("DEU".into()), 3).unwrap()
}
fn tell(world: &mut World, text: &str) {
    world.events.push(Event {
        context: None,
        id: None,
        day: world.day,
        country: world.player.clone(),
        important: true,
        text: text.into(),
    });
}
fn scene(world: Option<&World>) -> Scene<'_> {
    Scene {
        world,
        screen: None,
        selected: "DEU",
        speed: 0,
        halted: false,
        window: false,
        touch: Touch::None,
    }
}
fn cues(wishes: &[Wish]) -> Vec<Cue> {
    wishes.iter().map(|w| w.cue).collect()
}
fn hear(listener: &mut Listener, scene: Scene<'_>, now: f64) -> Vec<Cue> {
    cues(&listener.hear(scene, &[], |_| Default::default(), now))
}

#[test]
fn a_campaign_opens_without_replaying_its_past() {
    let content = content();
    let mut w = world(&content);
    tell(&mut w, "France declares war on Germany.");
    let mut ear = Listener::default();
    assert!(hear(&mut ear, scene(Some(&w)), 0.0).is_empty());
    tell(&mut w, "New law: Free press.");
    assert_eq!(hear(&mut ear, scene(Some(&w)), 1.0), [Cue::LawPassed]);
    assert!(hear(&mut ear, scene(Some(&w)), 9.0).is_empty());
    ear.forget();
    tell(&mut w, "France declares war on Germany.");
    assert!(hear(&mut ear, scene(Some(&w)), 20.0).is_empty());
}
#[test]
fn a_long_advance_is_one_or_two_sounds() {
    let content = content();
    let mut w = world(&content);
    let mut ear = Listener::default();
    hear(&mut ear, scene(Some(&w)), 0.0);
    w.day = CampaignDay::new(w.day.units() + 365);
    // More than the list can hold, so the last known report is gone.
    w.events.clear();
    for _ in 0..80 {
        tell(&mut w, "Research complete: Radar.");
        tell(&mut w, "New law: Free press.");
        tell(&mut w, "Lyon: Assault, +4. War score +12.");
    }
    tell(&mut w, "Italy breaks its treaty with Germany.");
    tell(&mut w, "France declares war on Germany.");
    let wishes = ear.hear(scene(Some(&w)), &[], |_| Default::default(), 1.0);
    assert_eq!(cues(&wishes), [Cue::War, Cue::TreatyBroken]);
    assert!(wishes[0].delay == 0.0 && wishes[1].delay > 1.0);
}
#[test]
fn the_weightiest_report_keeps_the_floor() {
    let content = content();
    let mut w = world(&content);
    let mut ear = Listener::default();
    hear(&mut ear, scene(Some(&w)), 0.0);
    tell(&mut w, "Research complete: Radar.");
    assert_eq!(hear(&mut ear, scene(Some(&w)), 1.0), [Cue::Technology]);
    // Something greater cuts in, something smaller waits its turn and is passed over.
    tell(&mut w, "France declares war on Germany.");
    assert_eq!(hear(&mut ear, scene(Some(&w)), 1.2), [Cue::War]);
    tell(&mut w, "New law: Free press.");
    assert!(hear(&mut ear, scene(Some(&w)), 1.4).is_empty());
    // The same news again needs a rest first.
    tell(&mut w, "Research complete: Sonar.");
    assert!(hear(&mut ear, scene(Some(&w)), 6.0).is_empty());
    tell(&mut w, "Research complete: Lasers.");
    assert_eq!(hear(&mut ear, scene(Some(&w)), 30.0), [Cue::Technology]);
}
#[test]
fn distant_news_is_quieter() {
    let content = content();
    let mut w = world(&content);
    let mut ear = Listener::default();
    hear(&mut ear, scene(Some(&w)), 0.0);
    tell(&mut w, "World news: France declares war on Italy.");
    tell(&mut w, "Italy breaks its treaty with Germany.");
    let wishes = ear.hear(scene(Some(&w)), &[], |_| Default::default(), 1.0);
    assert_eq!(cues(&wishes), [Cue::TreatyBroken]);
    tell(&mut w, "World news: Spain declares war on Italy.");
    let wishes = ear.hear(scene(Some(&w)), &[], |_| Default::default(), 60.0);
    assert!(wishes[0].cue == Cue::War && wishes[0].gain < 0.6);
}
#[test]
fn alerts_sound_once_and_by_weight() {
    let content = content();
    let mut w = world(&content);
    let mut ear = Listener::default();
    hear(&mut ear, scene(Some(&w)), 0.0);
    let mut look = |day: u32, serious: bool, now: f64| {
        w.day = CampaignDay::new(day);
        let alerts = |_: &World| [(serious, "Bills unpaid".to_string())].into();
        cues(&ear.hear(scene(Some(&w)), &[], alerts, now))
    };
    assert_eq!(look(40, false, 1.0), [Cue::Notice]);
    assert!(look(41, false, 50.0).is_empty());
    assert_eq!(look(42, true, 100.0), [Cue::Alarm]);
}
#[test]
fn one_sound_answers_one_touch() {
    let mut ear = Listener::default();
    let base = scene(None);
    hear(&mut ear, base, 0.0);
    let with = |touch, screen, speed| Scene {
        touch,
        screen,
        speed,
        ..base
    };
    let press = Touch::Press;
    assert_eq!(hear(&mut ear, with(press, None, 0), 1.0), [Cue::Press]);
    assert_eq!(hear(&mut ear, with(press, Some(3), 0), 2.0), [Cue::Open]);
    assert_eq!(hear(&mut ear, with(press, Some(4), 0), 3.0), [Cue::Tab]);
    assert_eq!(hear(&mut ear, with(press, None, 0), 4.0), [Cue::Close]);
    assert_eq!(hear(&mut ear, with(press, None, 3), 5.0), [Cue::Clock]);
    assert_eq!(hear(&mut ear, with(press, None, 0), 6.0), [Cue::Pause]);
    // An order is heard as an order, whatever else the click did.
    let order = ear.hear(
        with(press, Some(2), 0),
        &[Cue::Order],
        |_| Default::default(),
        7.0,
    );
    assert_eq!(cues(&order), [Cue::Order]);
    // A dragged slider ticks, it does not buzz.
    let ticks = (0..60).map(|i| {
        hear(
            &mut ear,
            with(Touch::Step, Some(2), 0),
            8.0 + f64::from(i) / 60.0,
        )
        .len()
    });
    assert!((5..=15).contains(&ticks.sum::<usize>()));
    // The clock stopping by itself leaves the word to the event that stopped it.
    hear(&mut ear, with(Touch::None, Some(2), 2), 10.0);
    let halted = Scene {
        halted: true,
        ..with(Touch::None, Some(2), 0)
    };
    assert!(hear(&mut ear, halted, 11.0).is_empty());
}
#[test]
fn faster_clocks_tick_higher() {
    let mut ear = Listener::default();
    let mut last = 0.0;
    for speed in 1..=5 {
        let s = Scene {
            speed,
            ..scene(None)
        };
        let wish = ear.hear(s, &[], |_| Default::default(), f64::from(speed))[0];
        assert!(wish.cue == Cue::Clock && wish.speed > last);
        last = wish.speed;
    }
}
/// Plays years of a real campaign at full speed: news is heard, but never a barrage.
#[test]
fn a_real_campaign_speaks_now_and_then() {
    let content = content();
    let mut w = world(&content);
    let mut ear = Listener::default();
    let mut heard = vec![];
    for step in 0..60 {
        w.advance(&content, DaySpan::new(10)).unwrap();
        let now = f64::from(step) * 0.5;
        let s = Scene {
            speed: 5,
            ..scene(Some(&w))
        };
        heard.extend(
            ear.hear(s, &[], |_| Default::default(), now)
                .into_iter()
                .filter(|wish| wish.cue.manner().group == Group::Events),
        );
    }
    // Half a minute of play.
    assert!((2..=20).contains(&heard.len()), "{:?}", cues(&heard));
}

#[test]
fn the_game_runs_in_silence_without_a_sound_card() {
    use crate::{GameApp, audio, settings::Preferences};
    use eframe::egui;
    let ctx = egui::Context::default();
    // The classic rules open without a letter on the desk, so every key is free.
    let content = Content::recommended_bundled().unwrap();
    let mut app = GameApp::from_context(&ctx, content.clone(), Preferences::default());
    app.world = Some(World::new(&content, content.countries[0].id.clone(), 3).unwrap());
    assert!(!app.audio.started());
    let frame = |app: &mut GameApp, keys: &[egui::Key]| {
        let mut input = egui::RawInput {
            focused: true,
            ..Default::default()
        };
        input.events.extend(keys.iter().map(|key| egui::Event::Key {
            key: *key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }));
        app.audio.played.clear();
        let _ = ctx.run(input, |ctx| app.render(ctx));
    };
    frame(&mut app, &[]);
    frame(&mut app, &[]);
    app.issue(sim_core::Action::OrderIndustrialTrade {
        good: sim_core::GoodId("no such good".into()),
        direction: sim_core::IndustrialTradeDirection::Import,
        quantity: sim_core::ProductionQuantity(1),
    });
    frame(&mut app, &[]);
    assert_eq!(app.audio.played.first(), Some(&Cue::Refused));
    frame(&mut app, &[egui::Key::T]);
    assert_eq!(app.audio.played.first(), Some(&Cue::Open));
    // V silences everything and brings it back.
    frame(&mut app, &[egui::Key::V]);
    let muted = app.preferences.active.sound;
    assert!(muted.mute && muted.levels(true) == Levels::default());
    frame(&mut app, &[egui::Key::V]);
    let sound: audio::Settings = app.preferences.active.sound;
    assert!(!sound.mute);
    // In the background it is quiet too, unless the player wants otherwise.
    assert!(sound.levels(true).events > 0.0);
    assert_eq!(sound.levels(false), Levels::default());
    let always = audio::Settings {
        mute_in_background: false,
        ..sound
    };
    assert_eq!(always.levels(false), always.levels(true));
}
