use super::*;
use crate::grand::lens::Lens;
use crate::grand::tests::{context, dossier, expect, input, panel, press, texts};
use crate::grand::{decisions, sample};

/// A network with an officer, a prisoner on each side, a report, proof and a decision.
fn busy(content: &Content, player: &str) -> World {
    let mut world = sample::world(content, player);
    let day = world.day;
    let later = |n: u32| CampaignDay::new(day.units() + n);
    let me = world.player.clone();
    let state = &mut **world.strategy.as_mut().unwrap();
    state.wars.clear();
    state.next_id = state.next_id.max(1_000);
    state.nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let network = |target, strength| SpyNetwork {
        owner: me.clone(),
        target: id(target),
        strength,
        since: CampaignDay::new(0),
    };
    let s = &mut state.statecraft;
    s.offers.clear();
    s.networks = vec![network("CHN", 72), network("IND", 40)];
    s.operations = vec![SpyOperation {
        owner: me.clone(),
        target: id("IND"),
        kind: OperationKind::TapCommunications,
        started: day,
        ready: later(40),
        chance: 58,
        exposure: 22,
    }];
    let e = &mut s.espionage;
    let model = e.officers[0].clone();
    e.officers.clear();
    let officer = |number, owner: &CountryId, name: &str| Officer {
        id: number,
        owner: owner.clone(),
        name: name.into(),
        skill: 3,
        cover: Cover::Business,
        posting: None,
        held_by: None,
        held_since: None,
        refused: false,
        turned_by: None,
        rest_until: None,
        ..model.clone()
    };
    let russia = id("RUS");
    e.officers = vec![
        Officer {
            posting: Some(id("CHN")),
            ..officer(801, &me, "Avery Hale")
        },
        Officer {
            held_by: Some(russia.clone()),
            held_since: Some(day),
            ..officer(802, &me, "Robin Marsh")
        },
        Officer {
            held_by: Some(me.clone()),
            held_since: Some(day),
            ..officer(803, &russia, "Lev Orlov")
        },
        officer(804, &me, "Kim Ashford"),
    ];
    e.dilemmas = vec![Dilemma {
        id: 805,
        kind: DilemmaKind::Suspect {
            name: "Morgan Ellery".into(),
            guilty: true,
            evidence: 61,
        },
        since: day,
        expires: later(15),
    }];
    e.reports = vec![IntelReport {
        day,
        about: id("CHN"),
        kind: ReportKind::Unrest,
        confidence: 64,
    }];
    e.cases = vec![EspionageCase {
        holder: me,
        against: russia,
        kind: CaseKind::CaughtAgents,
        weight: 70,
        day,
        until: later(300),
    }];
    world.validate(content).unwrap();
    world
}
fn page(page: Page) -> Office {
    Office {
        page,
        ..Default::default()
    }
}
#[test]
fn every_page_fits_every_panel() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "PRK"] {
        let world = busy(&content, player);
        let state = world.strategy.as_ref().unwrap();
        let before = world.hash();
        // 380 px at a 1.4 interface scale leaves about 270 points.
        for width in [272.0, 380.0, 420.0, 560.0, 620.0] {
            for (which, words) in [
                (
                    Page::Abroad,
                    &["Strength 72", "Avery Hale", "Networks 2/", "Estimates"][..],
                ),
                (
                    Page::Reports,
                    &["Trouble in the streets", "Evidence you hold"],
                ),
                (
                    Page::Home,
                    &[
                        "A suspect in the service",
                        "Morgan Ellery",
                        "Severe",
                        "Prisoners",
                    ],
                ),
                (
                    Page::Service,
                    &[
                        "Budget",
                        "Branches",
                        "Powers at home",
                        "Senior officers 3/3",
                    ],
                ),
            ] {
                let mut office = page(which);
                office.candidates = true;
                let found = panel(width, |ui| {
                    office.show(ui, &content, &world, state);
                });
                if width > 300.0 {
                    expect(&found, words);
                }
                for t in &found {
                    assert!(!t.contains("guilty: true"), "{t}");
                }
            }
            for kind in OperationKind::ALL {
                let mut office = page(Page::Abroad);
                office.target = Some(id("CHN"));
                office.operation = Some(*kind);
                let found = panel(width, |ui| {
                    office.show(ui, &content, &world, state);
                });
                expect(&found, &["Give the order"]);
            }
            let found = dossier(width, &content, &world, "CHN");
            expect(&found, &["Intelligence", "Confidence"]);
        }
        assert_eq!(world.hash(), before, "panels only read the world");
    }
}
#[test]
fn foreign_forces_are_shown_as_the_service_believes() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = busy(&content, "GBR");
    let estimate = world.estimate(&id("PRK"), Subject::Army).unwrap();
    assert!(!estimate.exact(), "{estimate:?}");
    let words = dossier(620.0, &content, &world, "PRK");
    expect(&words, &[&range(&estimate, Subject::Army)]);
}
#[test]
fn alerts_letters_and_the_map_tell_the_same_story() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = busy(&content, "GBR");
    let titles: Vec<String> = alerts(&content, &world)
        .into_iter()
        .map(|a| a.title)
        .collect();
    expect(
        &titles,
        &["A suspect in the service", "One of ours is in prison"],
    );

    let mut quiet = world.clone();
    let state = &mut **quiet.strategy.as_mut().unwrap();
    state.proposals.clear();
    state.theatre.offers.clear();
    state.statecraft.embassies.troubles.clear();
    let ctx = context();
    assert!(decisions::blocking(&ctx, &content, &quiet));
    let mut words = vec![];
    for _ in 0..3 {
        let output = ctx.run(input(1200.0, 900.0, vec![]), |ctx| {
            decisions::letter_popup(ctx, &content, &quiet);
        });
        words = texts(&output).into_iter().map(|(t, _)| t).collect();
    }
    expect(&words, &["Arrest and put on trial", "Decide later"]);

    assert!(Lens::ALL.contains(&Lens::Coverage));
    let shade = |code| Lens::Coverage.shade(&content, &world, code);
    assert!(shade("CHN").unwrap().stripe.is_some());
    assert!(shade("PRK").unwrap().stripe.is_none());
    assert_eq!(shade("NOR"), None);
    assert!(Lens::Coverage.legend(&content, &world).len() >= 5);
    let hint = Lens::Coverage.hint(&content, &world, "CHN").unwrap();
    assert!(hint.contains("strength 72"), "{hint}");
}
#[test]
fn buttons_send_the_order_they_name() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = busy(&content, "GBR");
    let state = world.strategy.as_ref().unwrap();
    let click = |mut office: Office, label: &str| {
        let ctx = context();
        let mut outcome = None;
        let mut run = |events| {
            ctx.run(input(560.0, 6000.0, events), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    outcome = office.show(ui, &content, &world, state).or(outcome.take());
                });
            })
        };
        run(vec![]);
        run(vec![]);
        let at = texts(&run(vec![]))
            .into_iter()
            .find(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .1
            .center();
        run(press(at, true));
        run(press(at, false));
        outcome
    };
    let order = |o| Some(Outcome::Order(o));
    assert_eq!(
        click(page(Page::Home), "Severe"),
        order(craft(StatecraftOrder::SetCounterIntelligence { level: 3 }))
    );
    assert_eq!(
        click(page(Page::Home), "Look for a traitor"),
        order(intel(IntelligenceOrder::Investigate))
    );
    assert_eq!(
        click(page(Page::Home), "Close the file"),
        order(intel(IntelligenceOrder::Settle {
            dilemma: 805,
            option: 3
        }))
    );
    assert_eq!(
        click(page(Page::Home), "Exchange for Lev Orlov"),
        order(intel(IntelligenceOrder::SwapOfficers {
            ours: 802,
            theirs: 803
        }))
    );
    let mut office = page(Page::Abroad);
    office.target = Some(id("CHN"));
    office.operation = Some(OperationKind::StealTechnology);
    assert_eq!(
        click(office, "Give the order"),
        order(intel(IntelligenceOrder::Plan {
            target: id("CHN"),
            operation: OperationKind::StealTechnology,
            approach: SpyApproach::Steady
        }))
    );
}
