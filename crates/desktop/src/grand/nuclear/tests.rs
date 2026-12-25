use super::super::tests::{context, input, panel, texts};
use super::*;

fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&id(player))
        .unwrap()
        .influence = INFLUENCE_CAP;
    (content, world)
}
fn arms<'a>(world: &'a mut World, code: &str) -> &'a mut NuclearNation {
    world
        .strategy
        .as_mut()
        .unwrap()
        .nuclear
        .nations
        .get_mut(&id(code))
        .unwrap()
}
fn programme(world: &mut World, code: &str) {
    let day = world.day;
    arms(world, code).programme = Some(NuclearProgramme {
        stage: ProgrammeStage::Threshold,
        progress: 0,
        effort: ProgrammeEffort::Steady,
        open: false,
        cover: true,
        frozen: false,
        help: None,
        started: day,
        known: Default::default(),
        exposed: true,
    });
}
fn war(world: &mut World, a: &str, b: &str) {
    let day = world.day;
    let s = &mut **world.strategy.as_mut().unwrap();
    let war = s.next_id;
    s.next_id += 1;
    s.wars.push(War {
        id: war,
        attacker: id(a),
        defender: id(b),
        attackers: vec![id(a)],
        defenders: vec![id(b)],
        goal: WarGoal::Humiliate,
        started: day,
        score: 0,
        battles: vec![],
        attacker_losses: 0,
        defender_losses: 0,
        offensives: vec![],
    });
}
fn words(world: &World, content: &Content, part: Part, width: f32) -> String {
    let hash = world.hash();
    let out = panel(width, |ui| {
        open_part(ui.ctx(), part);
        page(ui, content, world);
    })
    .join("\n");
    assert_eq!(world.hash(), hash, "reading a page changes nothing");
    out
}
const ALL: [Part; 9] = [
    Part::Danger,
    Part::Triad,
    Part::Policy,
    Part::Authority,
    Part::Doctrine,
    Part::Programme,
    Part::Treaties,
    Part::Sanctions,
    Part::World,
];

#[test]
fn every_page_fits_narrow_and_wide_panels() {
    for player in ["USA", "BRA", "PRK"] {
        let (content, mut world) = campaign(player);
        war(
            &mut world,
            player,
            if player == "USA" { "RUS" } else { "CHN" },
        );
        if player == "BRA" {
            programme(&mut world, player);
        }
        for width in [272.0, 380.0, 560.0] {
            for part in ALL {
                let text = words(&world, &content, part, width);
                assert!(text.len() > 60, "{player} {part:?}: {text}");
            }
        }
    }
}
#[test]
fn each_of_the_seven_subjects_has_its_own_place() {
    let (content, mut world) = campaign("USA");
    programme(&mut world, "IRN");
    let day = world.day;
    arms(&mut world, "IRN").offences.push(NuclearOffence {
        kind: NuclearOffenceKind::Programme,
        day,
        proof: 9,
        against: None,
    });
    let has = |part, list: &[&str]| {
        let text = words(&world, &content, part, 560.0);
        for word in list {
            assert!(text.contains(word), "{part:?} lacks {word:?}:\n{text}");
        }
    };
    has(
        Part::Triad,
        &[
            "Land missiles",
            "Submarines",
            "Bombers",
            "Second strike",
            "Modernise",
        ],
    );
    has(
        Part::Policy,
        &["Under your protection", "Budget", "Secrecy"],
    );
    has(Part::Authority, &["Who holds the key", "Cabinet"]);
    has(
        Part::Doctrine,
        &[
            "What you say",
            "What officers are told",
            "Order it in secret",
        ],
    );
    has(Part::Treaties, &["Ratify", "Inspectors", "Bargains"]);
    has(Part::Sanctions, &["Offences on record", "Iran"]);
    has(Part::World, &["Russia", "Pakistan"]);
}
#[test]
fn a_false_alarm_and_a_launch_cover_the_screen() {
    let (content, mut world) = campaign("USA");
    world.raise_nuclear_alarm(&content, &id("USA"), &id("RUS"), 55, None);
    let ctx = context();
    let mut found = String::new();
    for _ in 0..3 {
        let out = ctx.run(input(1280.0, 900.0, vec![]), |ctx| {
            assert!(decisions::blocking(ctx, &content, &world));
            matter_popup(ctx, &content, &world);
        });
        found = texts(&out)
            .into_iter()
            .map(|t| t.0)
            .collect::<Vec<_>>()
            .join("\n");
    }
    assert!(found.contains("55% certain"), "{found}");
    assert!(found.contains("Wait for proof") && found.contains("Use the direct line"));
    world.strategy.as_mut().unwrap().nuclear.matters.clear();
    war(&mut world, "USA", "IRN");
    let day = world.day;
    arms(&mut world, "USA").prepared = Some(PreparedLaunch {
        target: id("IRN"),
        strike: NuclearStrike::Limited,
        leg: NuclearLeg::Land,
        ordered: day,
        ready: day,
        expires: CampaignDay::new(day.units() + 9),
    });
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("nuclear-launch-screen"), true));
    for _ in 0..3 {
        let out = ctx.run(input(1280.0, 900.0, vec![]), |ctx| {
            assert_eq!(launch_popup(ctx, &content, &world), None);
        });
        found = texts(&out)
            .into_iter()
            .map(|t| t.0)
            .collect::<Vec<_>>()
            .join("\n");
    }
    for word in ["Withdraw the order", "Give the order", "dead", "refused"] {
        assert!(found.contains(word), "{word}: {found}");
    }
}
#[test]
fn the_map_shows_powers_umbrellas_and_scars() {
    let (content, mut world) = campaign("DEU");
    let lens = lens::Lens::Nuclear;
    assert!(lens.shade(&content, &world, "USA").is_some());
    assert!(
        lens.hint(&content, &world, "DEU")
            .unwrap()
            .contains("Protected by")
    );
    assert!(scars(&world).is_empty());
    world.strategy.as_mut().unwrap().nuclear.scars.insert(
        "IRQ".into(),
        NuclearScar {
            ruin: 40,
            fallout: 50,
        },
    );
    assert_eq!(scars(&world).len(), 1);
    assert!(
        lens.shade(&content, &world, "IRQ")
            .unwrap()
            .stripe
            .is_some()
    );
    assert!(lens.legend(&content, &world).len() >= 8);
}
