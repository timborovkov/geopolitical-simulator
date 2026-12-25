//! The technology tree, the research plan, great projects and dealing with other
//! laboratories.
use sim_core::*;
use std::collections::BTreeSet;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn research<'a>(world: &'a World, code: &str) -> &'a ResearchState {
    &world.strategy.as_ref().unwrap().industry.nations[&id(code)].research
}
fn labs(world: &World) -> &LabState {
    &world.strategy.as_ref().unwrap().industry.labs
}
fn lab(world: &mut World, content: &Content, order: LabOrder) -> Result<Quote, String> {
    act(world, content, IndustryOrder::Lab(order))
}
fn act(world: &mut World, content: &Content, order: IndustryOrder) -> Result<Quote, String> {
    let player = world.player.clone();
    state(world).nations.get_mut(&player).unwrap().influence = INFLUENCE_CAP;
    let action = StrategyAction::Industry(order);
    let quote = world.strategy_quote(content, &player, &action);
    let before = world.hash();
    match (quote, world.issue(content, Action::Strategy { action })) {
        (Ok(quote), Ok(())) => {
            world.validate(content).unwrap();
            Ok(quote)
        }
        (Err(reason), Err(_)) => {
            assert_eq!(world.hash(), before, "a refused order changes nothing");
            Err(reason)
        }
        (quote, done) => panic!("quote {quote:?} disagrees with {done:?}"),
    }
}
fn learn(world: &mut World, code: &str, keys: &[&str]) {
    let known = &mut state(world)
        .industry
        .nations
        .get_mut(&id(code))
        .unwrap()
        .research
        .known;
    for key in keys {
        for t in tech_path(known, tech(key).unwrap()) {
            known.insert(t.key.into());
        }
    }
}
fn befriend(world: &mut World, a: &str, b: &str, by: i32) {
    let (a, b) = (id(a), id(b));
    for r in &mut state(world).relations {
        if (r.a == a && r.b == b) || (r.a == b && r.b == a) {
            r.opinion = (r.opinion + by).clamp(-100, 100);
        }
    }
}
fn advance(world: &mut World, content: &Content, days: u32) {
    for _ in 0..days {
        world.advance(content, DaySpan::new(1)).unwrap();
    }
    world.validate(content).unwrap();
}
/// Quiet laboratories: no accidents while a test counts points.
fn calm(world: &mut World) {
    let day = world.day;
    for n in state(world).industry.nations.values_mut() {
        n.research.last_moment = Some(day);
    }
}

#[test]
fn every_path_can_be_walked_and_forks_never_trap() {
    let nothing = BTreeSet::new();
    for t in &TECHS {
        let path = tech_path(&nothing, t);
        assert_eq!(path.last().unwrap().key, t.key);
        let mut known = BTreeSet::new();
        for step in &path {
            for r in step.requires {
                assert!(known.contains(r), "{} before {r}", step.key);
            }
            if let Some(rival) = step.excludes {
                assert!(
                    !path.iter().any(|p| p.key == rival),
                    "{} needs both {} and {rival}",
                    t.key,
                    step.key
                );
            }
            known.insert(step.key);
        }
        assert!(t.lane < 4, "{}", t.key);
        assert!(
            t.requires
                .iter()
                .any(|r| tech(r).unwrap().branch == t.branch)
                || t.era == 0
                || t.requires.is_empty()
                || t.key == "electric_vehicles"
                || t.key == "unmanned_aircraft",
            "{} hangs in the air",
            t.key
        );
    }
    let forks = TECHS.iter().filter(|t| t.excludes.is_some()).count();
    assert_eq!(forks, 18);
}
#[test]
fn branches_are_joined_and_every_era_has_work() {
    let crossing = TECHS
        .iter()
        .filter(|t| {
            t.requires
                .iter()
                .any(|r| tech(r).unwrap().branch != t.branch)
        })
        .count();
    assert!(crossing >= 45, "{crossing}");
    for b in TechBranch::ALL.iter().copied() {
        let count = TECHS.iter().filter(|t| t.branch == b).count();
        assert!((9..=16).contains(&count), "{b:?} {count}");
        for era in 0..ERA_YEARS.len() {
            assert!(TECHS.iter().any(|t| t.branch == b && t.era == era));
        }
    }
    // Nothing a system of rule needs is out of reach of the others.
    let open = TECHS
        .iter()
        .filter_map(|t| t.bond)
        .filter(|b| b.climate == Climate::Elected(false))
        .count();
    assert!(open <= 2);
}
#[test]
fn words_are_short_and_human() {
    let texts = TECHS
        .iter()
        .map(|t| (t.key, t.name, t.text))
        .chain(PROJECTS.iter().map(|p| (p.key, p.name, p.text)));
    for (key, name, text) in texts {
        assert!(text.len() <= 100, "{key}: {}", text.len());
        assert!(name.len() <= 30, "{key}");
        assert!(text.ends_with('.') || text.ends_with('?'), "{key}");
        assert!(!name.contains('_') && !text.contains('_'), "{key}");
    }
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("FRA"), 2000).unwrap();
    for e in TECHS
        .iter()
        .flat_map(|t| t.effects)
        .chain(PROJECTS.iter().flat_map(|p| p.effects))
    {
        let line = world.tech_effect_text(&content, &id("FRA"), e);
        assert!(!line.contains('_') && line.len() < 60, "{line}");
    }
    for kind in MomentKind::ALL {
        for (i, o) in kind.options().iter().enumerate() {
            for line in o.lines(&world, &content, &id("FRA")) {
                assert!(!line.is_empty() && !line.contains("  "), "{line}");
            }
            assert!(
                i > 0
                    || !o
                        .changes
                        .iter()
                        .any(|c| matches!(c, LabChange::Give(EffectKind::Cash, v) if *v < 0))
            );
        }
    }
    for f in ResearchFocus::ALL {
        assert!(!f.lines().is_empty());
    }
}
#[test]
fn projects_ask_for_real_technologies() {
    for p in &PROJECTS {
        assert!(p.requires.len() >= 2, "{}", p.key);
        assert!(p.requires.iter().all(|k| tech(k).is_some()), "{}", p.key);
        assert!(p.helps.is_none_or(|k| tech(k).is_some()), "{}", p.key);
        assert!(!p.effects.is_empty());
    }
}

#[test]
fn the_plan_walks_to_a_distant_goal() {
    let (content, mut world) = campaign("ZAF");
    let goal = "industrial_robotics";
    let quote = lab(&mut world, &content, LabOrder::Plan { tech: goal.into() }).unwrap();
    assert!(quote.days.unwrap() > 365);
    let r = research(&world, "ZAF");
    assert!(!r.active.is_empty() && r.active.len() <= r.teams as usize);
    assert!(r.queue.contains(&goal.to_string()));
    let again = lab(&mut world, &content, LabOrder::Plan { tech: goal.into() }).unwrap_err();
    assert!(again.contains("Already in the plan"), "{again}");
    // The rest follows without another order.
    for _ in 0..400 {
        if world.has_tech(&world.player, goal) {
            break;
        }
        advance(&mut world, &content, 10);
        let me = world.player.clone();
        world.grant_research(&me, 60);
    }
    assert!(world.has_tech(&world.player, goal));
    assert!(research(&world, "ZAF").queue.is_empty());
}
#[test]
fn plans_can_be_changed_and_refuse_both_sides_of_a_fork() {
    let (content, mut world) = campaign("GBR");
    let plan =
        |world: &mut World, key: &str| lab(world, &content, LabOrder::Plan { tech: key.into() });
    plan(&mut world, "machine_learning").unwrap();
    plan(&mut world, "high_speed_rail").unwrap();
    let error = plan(&mut world, "smart_motorways").unwrap_err();
    assert!(error.contains("High-Speed Rail"), "{error}");
    plan(&mut world, "gene_editing").unwrap();
    lab(
        &mut world,
        &content,
        LabOrder::PlanFirst {
            tech: "gene_editing".into(),
        },
    )
    .unwrap();
    let queue = research(&world, "GBR").queue.clone();
    let at = |k: &str| queue.iter().position(|q| q == k);
    assert!(at("gene_editing") < at("machine_learning"));
    // Taking out a step takes out what stands on it.
    let step = queue
        .iter()
        .find(|k| tech("gene_editing").unwrap().requires.contains(&k.as_str()))
        .unwrap()
        .clone();
    lab(&mut world, &content, LabOrder::Unplan { tech: step }).unwrap();
    assert!(
        !research(&world, "GBR")
            .queue
            .contains(&"gene_editing".into())
    );
    lab(&mut world, &content, LabOrder::ClearPlan).unwrap();
    assert!(lab(&mut world, &content, LabOrder::ClearPlan).is_err());
}
#[test]
fn a_focus_changes_costs_and_follows_the_law() {
    let (content, mut world) = campaign("FRA");
    let me = world.player.clone();
    let t = tech("genome_mapping").unwrap();
    let before = world.research_cost(&me, t).0;
    lab(
        &mut world,
        &content,
        LabOrder::SetFocus {
            focus: ResearchFocus::Universities,
        },
    )
    .unwrap();
    assert!(world.research_cost(&me, t).0 < before);
    let error = lab(
        &mut world,
        &content,
        LabOrder::SetFocus {
            focus: ResearchFocus::GrandProjects,
        },
    )
    .unwrap_err();
    assert!(error.contains("You can change it again on"), "{error}");
    let closed = LabOrder::SetFocus {
        focus: ResearchFocus::ClosedInstitutes,
    };
    let error = lab(&mut world, &content, closed.clone()).unwrap_err();
    assert!(error.contains("without contested elections"), "{error}");
    let (content, mut world) = campaign("PRK");
    lab(&mut world, &content, closed).unwrap();
    let error = lab(
        &mut world,
        &content,
        LabOrder::SetFocus {
            focus: ResearchFocus::StartupTowns,
        },
    )
    .unwrap_err();
    assert!(error.contains("market"), "{error}");
}
#[test]
fn laws_make_a_technology_worth_more() {
    let (content, mut world) = campaign("CHN");
    learn(&mut world, "CHN", &["planned_production"]);
    learn(&mut world, "USA", &["planned_production"]);
    advance(&mut world, &content, 35);
    let bonus = |code: &str| {
        world.strategy.as_ref().unwrap().nations[&id(code)]
            .modifiers
            .iter()
            .any(|m| m.source == "Planning Software and the law")
    };
    assert!(bonus("CHN"));
    assert!(!bonus("USA"));
}
#[test]
fn a_great_project_costs_every_year_and_pays_at_the_end() {
    let (content, mut world) = campaign("JPN");
    let me = world.player.clone();
    let p = project("rail_network").unwrap();
    let start = LabOrder::StartProject {
        project: p.key.into(),
    };
    let error = lab(&mut world, &content, start.clone()).unwrap_err();
    assert!(error.contains("Computer-Aided Design"), "{error}");
    learn(&mut world, "JPN", p.requires);
    let quote = lab(&mut world, &content, start).unwrap();
    assert_eq!(quote.days, Some(p.days));
    let income = |world: &World| -> i32 {
        world.strategy.as_ref().unwrap().nations[&id("JPN")]
            .modifiers
            .iter()
            .filter(|m| m.source.starts_with("Building:"))
            .map(|m| m.amount)
            .sum()
    };
    assert_eq!(income(&world), -p.yearly);
    // An empty Treasury stops the cranes.
    let mut broke = world.clone();
    broke.countries.get_mut(&me).unwrap().accounts.treasury = Money(-1);
    assert_eq!(broke.project_pace(&me), 0);
    advance(&mut world, &content, 10);
    let run = &mut state(&mut world)
        .industry
        .nations
        .get_mut(&me)
        .unwrap()
        .research
        .projects[0];
    assert!(run.done > 0);
    run.done = run.need - 100;
    advance(&mut world, &content, 2);
    assert!(world.has_built(&me, p.key));
    assert_eq!(income(&world), 0);
    assert_eq!(labs(&world).first_built[p.key], me);
}
#[test]
fn partners_share_the_bill_and_the_result() {
    let (content, mut world) = campaign("FRA");
    befriend(&mut world, "FRA", "DEU", 60);
    let p = project("great_collider").unwrap();
    learn(&mut world, "FRA", p.requires);
    lab(
        &mut world,
        &content,
        LabOrder::StartProject {
            project: p.key.into(),
        },
    )
    .unwrap();
    let invite = LabOrder::InvitePartner {
        project: p.key.into(),
        target: id("DEU"),
    };
    let quote = lab(&mut world, &content, invite.clone()).unwrap();
    assert!(quote.acceptance.unwrap().accepted());
    let run = &research(&world, "FRA").projects[0];
    assert_eq!(run.partner, Some(id("DEU")));
    assert!(lab(&mut world, &content, invite).is_err());
    let run = &mut state(&mut world)
        .industry
        .nations
        .get_mut(&id("FRA"))
        .unwrap()
        .research
        .projects[0];
    run.done = run.need - 100;
    advance(&mut world, &content, 2);
    assert!(world.has_built(&id("DEU"), p.key) && world.has_built(&id("FRA"), p.key));
}
#[test]
fn joint_work_and_licences_need_trust() {
    let (content, mut world) = campaign("GBR");
    calm(&mut world);
    let key = "genome_mapping";
    let joint = |target: &str| LabOrder::ProposeJoint {
        target: id(target),
        tech: key.into(),
    };
    befriend(&mut world, "GBR", "USA", 80);
    let before = world.research_cost(&id("GBR"), tech(key).unwrap()).0;
    let quote = lab(&mut world, &content, joint("USA")).unwrap();
    assert!(quote.acceptance.unwrap().accepted());
    assert_eq!(labs(&world).joint_with(&id("GBR"), key), Some(&id("USA")));
    assert!(world.research_cost(&id("GBR"), tech(key).unwrap()).0 < before);
    // A stranger says no, and says why.
    befriend(&mut world, "GBR", "PRK", -60);
    learn(&mut world, "PRK", &["stealth_aircraft"]);
    let quote = lab(
        &mut world,
        &content,
        LabOrder::BuyLicence {
            target: id("PRK"),
            tech: "stealth_aircraft".into(),
        },
    )
    .unwrap();
    let a = quote.acceptance.unwrap();
    assert!(!a.accepted() && a.reasons.iter().any(|(why, _)| why == "Military secrets"));
    assert_eq!(
        world.research_left(&id("GBR"), tech("stealth_aircraft").unwrap()),
        world
            .research_cost(&id("GBR"), tech("stealth_aircraft").unwrap())
            .0
    );
    // A friend sells more than half the work.
    learn(&mut world, "USA", &["lean_production"]);
    let t = tech("lean_production").unwrap();
    lab(
        &mut world,
        &content,
        LabOrder::BuyLicence {
            target: id("USA"),
            tech: t.key.into(),
        },
    )
    .unwrap();
    assert!(world.research_left(&id("GBR"), t) * 100 <= world.research_cost(&id("GBR"), t).0 * 46);
    let error = lab(
        &mut world,
        &content,
        LabOrder::BuyLicence {
            target: id("USA"),
            tech: "satellite_imaging".into(),
        },
    )
    .unwrap_err();
    assert!(error.contains("unpacked"), "{error}");
}
#[test]
fn closed_laboratories_slow_a_rival() {
    let (content, mut world) = campaign("USA");
    let t = tech("satellite_imaging").unwrap();
    let before = world.research_cost(&id("CHN"), t).0;
    let set = |on| LabOrder::SetControl {
        target: id("CHN"),
        on,
    };
    let had = world
        .strategy
        .as_ref()
        .unwrap()
        .has_pact(&id("USA"), &id("CHN"), Pact::Trade);
    assert!(!had, "the test needs a rival without an agreement");
    lab(&mut world, &content, set(true)).unwrap();
    assert!(world.research_cost(&id("CHN"), t).0 > before);
    let error = lab(
        &mut world,
        &content,
        LabOrder::BuyLicence {
            target: id("CHN"),
            tech: "high_speed_rail".into(),
        },
    )
    .unwrap_err();
    assert!(error.contains("controls"), "{error}");
    lab(&mut world, &content, set(false)).unwrap();
    assert_eq!(world.research_cost(&id("CHN"), t).0, before);
}
#[test]
fn moments_wait_for_an_answer_and_lapse_quietly() {
    let (content, mut world) = campaign("GBR");
    lab(
        &mut world,
        &content,
        LabOrder::Plan {
            tech: "machine_learning".into(),
        },
    )
    .unwrap();
    let mut answered = false;
    for _ in 0..200 {
        advance(&mut world, &content, 10);
        let Some(m) = research(&world, "GBR").moment.clone() else {
            continue;
        };
        let order = LabOrder::AnswerMoment {
            moment: m.id,
            option: 1,
        };
        assert!(lab(&mut world.clone(), &content, order.clone()).is_ok());
        assert!(
            lab(
                &mut world,
                &content,
                LabOrder::AnswerMoment {
                    moment: m.id,
                    option: 9
                }
            )
            .is_err()
        );
        let mut silent = world.clone();
        advance(&mut silent, &content, MOMENT_DAYS);
        assert!(
            research(&silent, "GBR")
                .moment
                .as_ref()
                .is_none_or(|x| x.id != m.id)
        );
        lab(&mut world, &content, order).unwrap();
        assert!(research(&world, "GBR").moment.is_none());
        answered = true;
        break;
    }
    assert!(answered, "nothing happened in a laboratory for five years");
}
#[test]
fn thieves_copy_what_is_worth_copying() {
    let (_, mut world) = campaign("IRN");
    learn(&mut world, "USA", &["cloud_platforms"]);
    let (t, share) = world.theft_prize(&id("IRN"), &id("USA")).unwrap();
    assert!((10..=60).contains(&share));
    assert_eq!(world.tech_status(&id("IRN"), t), TechStatus::Available);
    learn(&mut world, "USA", &["hardened_state", "academy_cities"]);
    learn(&mut world, "IRN", &["signals_intelligence"]);
    assert!(world.theft_prize(&id("IRN"), &id("USA")).unwrap().1 < share);
}
#[test]
fn other_governments_use_everything_and_it_replays() {
    let (content, mut world) = campaign("MMR");
    let (mut joint, mut letters, mut planned, mut running) = (false, false, false, false);
    for _ in 0..12 * 12 {
        world.advance(&content, DaySpan::new(30)).unwrap();
        world.validate(&content).unwrap();
        joint |= !labs(&world).joint.is_empty();
        letters |= !labs(&world).offers.is_empty();
        for n in world.strategy.as_ref().unwrap().industry.nations.values() {
            planned |= !n.research.queue.is_empty();
            running |= !n.research.projects.is_empty();
        }
    }
    let nations = &world.strategy.as_ref().unwrap().industry.nations;
    let focused = nations
        .values()
        .filter(|n| n.research.focus != ResearchFocus::Balanced)
        .count();
    let licences = nations
        .values()
        .filter(|n| n.research.last_licence.is_some())
        .count();
    let built: usize = nations.values().map(|n| n.research.built.len()).sum();
    assert!(joint && planned && running, "{joint} {planned} {running}");
    assert!(focused >= 8, "{focused}");
    assert!(licences >= 2, "{licences}");
    assert!(built >= 3, "{built}");
    let _ = letters;
    // Saves keep all of it, and the same days bring the same results.
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut loaded = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(loaded, world);
    world.advance(&content, DaySpan::new(60)).unwrap();
    loaded.advance(&content, DaySpan::new(60)).unwrap();
    assert_eq!(loaded.hash(), world.hash());
}
