//! The cheat console: how lines are read, what cheats do, and that campaigns survive them.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(code: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(code), 77).unwrap();
    (content, world)
}
fn cheat(world: &mut World, content: &Content, line: &str) -> Result<(), String> {
    match world.read_cheat(content, line)? {
        CheatInput::Say(_) => Err(format!("{line} is no order")),
        CheatInput::Order(action) => {
            world.issue(content, Action::Strategy { action })?;
            world
                .validate(content)
                .unwrap_or_else(|e| panic!("{line}: {e}"));
            Ok(())
        }
    }
}
fn state(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn replays(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    let stored = persistence::decode(&bytes, content).unwrap();
    assert_eq!(stored.hash(), world.hash());
    let again = persistence::replay(world, content).unwrap();
    assert_eq!(again.hash(), world.hash());
}

#[test]
fn help_lists_every_command_and_each_example_is_understood() {
    let (content, world) = campaign("GBR");
    let CheatInput::Say(list) = world.read_cheat(&content, " HELP ").unwrap() else {
        panic!("help is text");
    };
    for c in CHEATS {
        assert!(list.iter().any(|l| l.starts_with(c.name)), "{}", c.name);
        world
            .read_cheat(&content, c.example)
            .unwrap_or_else(|e| panic!("{}: {e}", c.example));
        world
            .read_cheat(&content, &format!("help {}", c.name))
            .unwrap();
    }
    let CheatInput::Say(found) = world.read_cheat(&content, "find bav").unwrap() else {
        panic!("find is text");
    };
    assert!(found.iter().any(|l| l.contains("Bavaria")), "{found:?}");
}

#[test]
fn lines_that_make_no_sense_are_refused_with_a_reason() {
    let (content, world) = campaign("GBR");
    for (line, why) in [
        ("", "Unknown command"),
        ("moeny 5", "Unknown command"),
        ("help moeny", "Unknown command"),
        ("money", "Usage: money"),
        ("money lots", "not a sum"),
        ("money nan", "Use a sum"),
        ("money 1e300", "Use a sum"),
        ("money é", "not a sum"),
        ("influence 5000", "Use a number"),
        ("influence 0", "Use a number"),
        ("peace now", "takes nothing"),
        ("opinion France", "Usage: opinion"),
        ("ally Atlantis", "No country"),
        ("ally South", "Which country?"),
        ("yesmen maybe", "Usage: yesmen"),
    ] {
        let error = world.read_cheat(&content, line).unwrap_err();
        assert!(error.contains(why), "{line}: {error}");
    }
    let money = |line: &str| world.read_cheat(&content, line).unwrap();
    let millions =
        |millions| CheatInput::Order(StrategyAction::Cheat(CheatOrder::Money { millions }));
    assert_eq!(money("money 1.5"), millions(1500));
    assert_eq!(money("MONEY $500m"), millions(500));
    assert_eq!(money("money -2t"), millions(-2_000_000));
}

#[test]
fn cheats_change_what_they_say_and_the_campaign_still_replays() {
    let (content, mut world) = campaign("GBR");
    let w = &mut world;
    w.advance(&content, DaySpan::new(5)).unwrap();
    let cash = w.player_country().available_cash().0;
    cheat(w, &content, "money 50").unwrap();
    assert_eq!(w.player_country().available_cash().0, cash + 50_000);
    cheat(w, &content, "money -20").unwrap();
    assert_eq!(w.player_country().available_cash().0, cash + 30_000);
    cheat(w, &content, "cleardebt").unwrap();
    assert_eq!(w.player_country().debt.0, 0);
    assert!(w.player_country().available_cash().0 >= cash + 30_000);

    let before = state(w).nations[&id("GBR")].clone();
    for line in [
        "influence 100",
        "prestige 10",
        "army 25",
        "approval 100",
        "support 100",
        "tension 100",
        "infamy 20",
        "rest",
        "opinion France 200",
        "ally Japan",
        "nukes 200",
    ] {
        cheat(w, &content, line).unwrap_or_else(|e| panic!("{line}: {e}"));
    }
    let now = &state(w).nations[&id("GBR")];
    assert_eq!(now.influence, before.influence + 10_000);
    assert_eq!(now.army, before.army + 25);
    assert_eq!((now.readiness, now.exhaustion), (100, 0));
    assert_eq!(w.player_country().approval, 100);
    assert_eq!(state(w).tension, 100);
    assert_eq!(state(w).opinion(&id("GBR"), &id("FRA")), 100);
    assert!(state(w).has_pact(&id("GBR"), &id("JPN"), Pact::Alliance));
    assert_eq!(
        w.nuclear_nation(&id("GBR")).leg(NuclearLeg::Land).strength,
        100
    );
    let last = w.events.iter().rev().find(|e| e.country == w.player);
    assert!(last.unwrap().text.starts_with("Cheat: "));

    w.advance(&content, DaySpan::new(70)).unwrap();
    replays(w, &content);
}

#[test]
fn work_under_way_ends_with_the_next_day() {
    let (content, mut world) = campaign("DEU");
    let w = &mut world;
    w.advance(&content, DaySpan::new(1)).unwrap();
    for line in ["focus", "build"] {
        assert!(cheat(w, &content, line).is_err(), "{line}");
    }
    let me = w.player.clone();
    let order = |action| Action::Strategy { action };
    let focus = focus_plan(&me)
        .unwrap()
        .focuses
        .iter()
        .filter(|f| !f.is_mission())
        .find(|f| w.focus_status(&content, &me, f.id) == FocusStatus::Open)
        .unwrap()
        .id;
    let start = FocusOrder::Start {
        focus: focus.into(),
    };
    w.issue(&content, order(StrategyAction::Focus(start)))
        .unwrap();
    let recruit = StrategyAction::Recruit {
        branch: Branch::Army,
    };
    w.issue(&content, order(recruit)).unwrap();
    let place = "DEU.bavaria".to_string();
    let site = EcoOrder::Build {
        place: place.clone(),
        kind: "steelworks".into(),
        levels: 1,
    };
    w.issue(&content, order(StrategyAction::Economy(site)))
        .unwrap();
    let sites = |w: &World| {
        let mut all = state(w).economy.lands["DEU"].queue.iter();
        all.any(|s| s.place == place && s.ordered)
    };
    assert!(sites(w));
    let t = TECHS
        .iter()
        .find(|t| w.tech_status(&me, t) == TechStatus::Available)
        .unwrap();
    let study = IndustryOrder::Research { tech: t.key.into() };
    w.issue(&content, order(StrategyAction::Industry(study)))
        .unwrap();
    for line in ["focus", "build", "research"] {
        cheat(w, &content, line).unwrap_or_else(|e| panic!("{line}: {e}"));
    }
    w.advance(&content, DaySpan::new(1)).unwrap();
    assert!(w.focus_finished_on(&me, focus).is_some());
    assert!(state(w).nations[&me].recruits.is_empty());
    assert!(!sites(w));
    assert!(w.has_tech(&me, t.key));
    // One technology by name, without what it would need first.
    let late = TECHS
        .iter()
        .find(|t| matches!(w.tech_status(&me, t), TechStatus::Locked(_)))
        .unwrap();
    cheat(w, &content, &format!("research {}", late.name)).unwrap();
    assert!(w.has_tech(&me, late.key));
    assert!(cheat(w, &content, &format!("research {}", late.key)).is_err());
    w.advance(&content, DaySpan::new(40)).unwrap();
    replays(w, &content);
}

#[test]
fn land_changes_hands_but_every_power_keeps_its_capital() {
    let (content, mut world) = campaign("DEU");
    let w = &mut world;
    w.advance(&content, DaySpan::new(1)).unwrap();
    let minor = state(w).minors.keys().next().unwrap().clone();
    let infamy = w.infamy(&id("DEU"));
    cheat(w, &content, &format!("annex {minor}")).unwrap();
    assert_eq!(w.holder_of(&minor), Some((id("DEU"), true)));
    assert!(cheat(w, &content, &format!("annex {minor}")).is_err());
    let seat = seat_province(&id("FRA")).unwrap();
    assert!(
        cheat(w, &content, &format!("annex {seat}"))
            .unwrap_err()
            .contains("capital")
    );
    cheat(w, &content, "annex France").unwrap();
    let left: Vec<&str> = state(w).provinces_of("FRA").map(|(p, _)| p).collect();
    assert_eq!(left, [seat]);
    assert_eq!(w.infamy(&id("DEU")), infamy);
    assert!(cheat(w, &content, "annex France").is_err());
    assert!(cheat(w, &content, "annex Germany").is_err());
    w.advance(&content, DaySpan::new(400)).unwrap();
    w.validate(&content).unwrap();
    replays(w, &content);
}

#[test]
fn wars_end_on_command() {
    for (line, won) in [("win", true), ("peace", false)] {
        let (content, mut world) = campaign("USA");
        let w = &mut world;
        w.advance(&content, DaySpan::new(1)).unwrap();
        assert!(cheat(w, &content, line).is_err());
        cheat(w, &content, "influence 300").unwrap();
        cheat(w, &content, "opinion Iraq -200")
            .or_else(|_| cheat(w, &content, "opinion China -200"))
            .unwrap();
        let foe = state(w)
            .relations
            .iter()
            .filter(|r| r.opinion == -100)
            .find_map(|r| {
                let other = if r.a == w.player { &r.b } else { &r.a };
                (r.a == w.player || r.b == w.player).then(|| other.clone())
            })
            .unwrap();
        let declare = StrategyAction::DeclareWar {
            target: foe.clone(),
            goal: WarGoal::Humiliate,
        };
        w.issue(&content, Action::Strategy { action: declare })
            .unwrap();
        w.advance(&content, DaySpan::new(20)).unwrap();
        cheat(w, &content, line).unwrap();
        assert_eq!(state(w).wars_of(&w.player).count(), 0);
        let end = state(w).concluded.last().unwrap();
        assert_eq!(end.winner.as_ref() == Some(&w.player), won);
        w.advance(&content, DaySpan::new(30)).unwrap();
        w.validate(&content).unwrap();
    }
}

#[test]
fn yesmen_agree_only_while_the_cheat_is_on_and_only_with_the_player() {
    let (content, mut world) = campaign("USA");
    let w = &mut world;
    w.advance(&content, DaySpan::new(1)).unwrap();
    let offer = |target: &CountryId| StrategyAction::ProposePact {
        target: target.clone(),
        pact: Pact::Alliance,
    };
    let refuses = |w: &World, by: &CountryId, target: &CountryId| {
        w.strategy_terms(&content, by, &offer(target))
            .ok()
            .and_then(|q| q.acceptance)
            .map(|a| !a.accepted())
    };
    let me = w.player.clone();
    let cold = (state(w).nations.keys())
        .find(|c| refuses(w, &me, c) == Some(true))
        .unwrap()
        .clone();
    cheat(w, &content, "yesmen").unwrap();
    assert_eq!(refuses(w, &me, &cold), Some(false));
    let other = |a: &CountryId, b: &CountryId| refuses(w, a, b) == Some(true);
    let ids: Vec<_> = state(w).nations.keys().filter(|c| **c != me).collect();
    assert!(
        ids.iter()
            .any(|a| ids.iter().any(|b| a != b && other(a, b)))
    );
    cheat(w, &content, "influence 300").unwrap();
    let action = offer(&cold);
    w.issue(&content, Action::Strategy { action }).unwrap();
    assert!(state(w).has_pact(&me, &cold, Pact::Alliance));
    cheat(w, &content, "yesmen off").unwrap();
    assert!(state(w).cheats.is_empty());
}

#[test]
fn only_the_player_cheats_and_bad_orders_change_nothing() {
    let (content, mut world) = campaign("GBR");
    let order = |o| StrategyAction::Cheat(o);
    let gift = order(CheatOrder::Money { millions: 5 });
    assert!(world.strategy_quote(&content, &id("USA"), &gift).is_err());
    let before = world.hash();
    for bad in [
        CheatOrder::Money { millions: i64::MIN },
        CheatOrder::Influence { points: i32::MIN },
        CheatOrder::Learn { tech: "x".into() },
        CheatOrder::Ally { target: id("GBR") },
        CheatOrder::Annex { place: "x".into() },
        CheatOrder::Calm,
    ] {
        let action = order(bad.clone());
        assert!(
            world.issue(&content, Action::Strategy { action }).is_err(),
            "{bad:?}"
        );
    }
    assert_eq!(world.hash(), before);
}

#[test]
fn calm_ends_an_uprising_and_its_anger() {
    let (content, mut world) = campaign("RUS");
    let w = &mut world;
    // Years of neglect; whoever rises first is quelled.
    for _ in 0..40 {
        w.advance(&content, DaySpan::new(90)).unwrap();
        if state(w).rebels.against("RUS").next().is_some() {
            break;
        }
    }
    if state(w).rebels.against("RUS").next().is_none() {
        assert!(cheat(w, &content, "calm").is_err());
        return;
    }
    cheat(w, &content, "calm").unwrap();
    assert!(state(w).rebels.against("RUS").next().is_none());
    w.advance(&content, DaySpan::new(31)).unwrap();
}
