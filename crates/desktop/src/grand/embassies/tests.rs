use super::*;
use crate::grand::lens::Lens;
use crate::grand::tests::{context, expect, input, panel, press, texts};
use crate::grand::{decisions, diplomacy, regional, sample};

/// A scandal in Moscow, an empty desk in Tokyo, a thinned staff and a warning.
fn busy(content: &Content, player: &str) -> World {
    let mut world = sample::world(content, player);
    let day = world.day;
    let me = world.player.clone();
    let state = world.strategy.as_mut().unwrap();
    state.wars.clear();
    state.next_id = state.next_id.max(1_000);
    state.nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let e = &mut state.statecraft.embassies;
    for l in &mut e.links {
        let ours = l.a == me;
        let other = if ours { l.b.clone() } else { l.a.clone() };
        if l.a != me && l.b != me {
            continue;
        }
        let (mine, theirs) = if ours {
            (&mut l.a_post, &mut l.b_post)
        } else {
            (&mut l.b_post, &mut l.a_post)
        };
        match other.0.as_str() {
            "IND" => {
                mine.ambassador = None;
                mine.vacant_since = Some(day);
            }
            "RUS" => {
                mine.staff_lost = 1;
                mine.restaffed = Some(CampaignDay::new(day.units() + 90));
                theirs.expel_after = Some(CampaignDay::new(day.units() + 59));
            }
            _ => {}
        }
    }
    e.troubles = vec![Trouble {
        id: 700,
        kind: TroubleKind::Asylum,
        owner: me,
        host: id("RUS"),
        since: day,
        expires: CampaignDay::new(day.units() + 12),
    }];
    e.reports.insert(
        id("CHN"),
        EmbassyReport {
            day,
            intention: Intention::Demand(CrisisDemand::OpenMarket),
        },
    );
    world
}
#[test]
fn the_network_and_each_capital_fit_every_panel() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "PRK"] {
        let world = busy(&content, player);
        let before = world.hash();
        // 380 px at a 1.4 interface scale leaves about 270 points.
        for width in [272.0, 380.0, 420.0, 620.0] {
            let mut desk = Desk {
                network: true,
                ..Default::default()
            };
            let words = panel(width, |ui| {
                desk.page(ui, &content, &world);
            });
            expect(
                &words,
                &["Your embassies", "Regional embassies", "France", "Japan"],
            );
            if width > 300.0 {
                expect(
                    &words,
                    &[
                        "Asylum seeker in the embassy",
                        "Hand the dissident over",
                        "% chance",
                        "If you do not decide by",
                    ],
                );
            }
            for other in ["RUS", "USA", "CHN"] {
                let mut desk = Desk {
                    network: false,
                    choosing: Some(id(other)),
                };
                let words = panel(width, |ui| {
                    desk.section(ui, &content, &world, &id(other));
                });
                expect(&words, &["Embassies", "What your embassy does"]);
                if player == "GBR" {
                    expect(
                        &words,
                        &[
                            "State visit",
                            "Appoint",
                            "Break off relations",
                            "In January 2000",
                        ][..if other == "USA" { 4 } else { 3 }],
                    );
                }
                if player == "PRK" && other == "USA" {
                    expect(
                        &words,
                        &["No relations", "Open interests sections", "back channel"],
                    );
                }
            }
            let words = panel(width, |ui| {
                diplomacy::Diplomacy::default().show(ui, &content, &world, &id("CHN"));
            });
            expect(&words, &["Embassies", "Post an envoy", "Report of"]);
            let words = panel(width, |ui| {
                regional::Regional::default().show(ui, &content, &world, Some("NOR"));
            });
            expect(&words, &["Post an envoy", "Open a regional embassy"]);
        }
        assert_eq!(world.hash(), before, "panels only read the world");
    }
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
        &[
            "Asylum seeker",
            "Your diplomats were expelled",
            "An embassy without an ambassador",
        ],
    );
    let mut quiet = world.clone();
    quiet.strategy.as_mut().unwrap().proposals.clear();
    let ctx = context();
    assert!(decisions::blocking(&ctx, &content, &quiet));
    let mut words = vec![];
    for _ in 0..3 {
        let output = ctx.run(input(1200.0, 900.0, vec![]), |ctx| {
            decisions::letter_popup(ctx, &content, &quiet);
        });
        words = texts(&output).into_iter().map(|(t, _)| t).collect();
    }
    expect(&words, &["Smuggle the dissident out", "Decide later"]);

    assert!(Lens::ALL.contains(&Lens::Embassies));
    let shade = |code| Lens::Embassies.shade(&content, &world, code);
    assert_eq!(shade("PRK").unwrap().fill, level_color(Ties::Severed));
    assert_eq!(shade("USA").unwrap().fill, level_color(Ties::Mission));
    assert_eq!(shade("RUS").unwrap().stripe, Some(BAD));
    assert_eq!(shade("NOR"), None);
    let legend = Lens::Embassies.legend(&content, &world);
    assert!(legend.iter().any(|(_, t)| t == "No relations"));
    let hint = Lens::Embassies.hint(&content, &world, "PRK").unwrap();
    assert!(hint.contains("No relations"));
}
#[test]
fn buttons_send_the_order_they_name() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = busy(&content, "GBR");
    let click = |other: &str, label: &str| {
        let ctx = context();
        let mut desk = Desk::default();
        let mut outcome = None;
        let mut run = |events| {
            ctx.run(input(560.0, 6000.0, events), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    outcome = desk
                        .section(ui, &content, &world, &id(other))
                        .or(outcome.take());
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
    let order = |o| Some(Outcome::Order(embassy(o)));
    assert_eq!(
        click("FRA", "State visit"),
        order(EmbassyOrder::Visit { target: id("FRA") })
    );
    assert_eq!(
        click("RUS", "Expel theirs in return"),
        order(EmbassyOrder::Expel { target: id("RUS") })
    );
    assert_eq!(
        click("FRA", "Break off relations"),
        None,
        "needs a second press"
    );
    assert_eq!(
        click("RUS", "Hand the dissident over"),
        order(EmbassyOrder::Settle {
            trouble: 700,
            option: 1
        })
    );
}
