use super::*;
use crate::grand::lens::Lens;
use crate::grand::sample;
use crate::grand::tests::{context, expect, input, panel, press, texts};

/// A demand on the player at the brink, a quarrel elsewhere, votes, offers and spies.
fn tense(content: &Content, player: &str) -> World {
    let mut world = sample::world(content, player);
    let now = world.day.units();
    let me = world.player.clone();
    let state = world.strategy.as_mut().unwrap();
    state.wars.clear();
    state.next_id = state.next_id.max(1_000);
    let foe = id(if player == "RUS" { "USA" } else { "RUS" });
    let demand = CrisisDemand::OpenMarket;
    let mut c = world.draft_crisis(content, &foe, &me, &demand);
    c.id = 900;
    c.phase = CrisisPhase::Brink;
    c.phase_ends = CampaignDay::new(now + 6);
    c.escalation = 78;
    c.claimant_backers = vec![id("CUB")];
    c.target_backers = vec![id("DEU"), id("JPN")];
    c.compromise = Some(foe);
    let mut other = world.draft_crisis(
        content,
        &id("IND"),
        &id("MMR"),
        &CrisisDemand::HandOverDissidents,
    );
    other.id = 901;
    let mut motion = world.draft_motion(&id("BRA"), &Motion::TradeRound);
    motion.id = 902;
    let mut accused = world.draft_motion(&id("SAU"), &Motion::Condemn { target: me.clone() });
    accused.id = 903;
    let s = &mut world.strategy.as_mut().unwrap().statecraft;
    s.crises = vec![other, c];
    s.docket = vec![motion, accused];
    s.networks = vec![SpyNetwork {
        owner: me,
        target: id("CHN"),
        strength: 62,
        since: CampaignDay::new(0),
    }];
    s.offers = vec![StatecraftOffer {
        id: 904,
        from: id("ZAF"),
        kind: StatecraftOfferKind::Treaty(TreatyDraft {
            give: vec![TreatyArticle::EnergySupply],
            want: vec![TreatyArticle::Investment, TreatyArticle::CouncilSupport],
            years: 5,
            favour: false,
        }),
        expires: CampaignDay::new(now + 30),
    }];
    world
}
#[test]
fn every_page_fits_narrow_wide_and_scaled_panels() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "PRK"] {
        let quiet = World::new(&content, id(player), 7).unwrap();
        let busy = tense(&content, player);
        let before = busy.hash();
        for (page, words) in [
            (
                Page::Crises,
                &[
                    "The brink",
                    "6 days",
                    "Escalation 78",
                    "Your move",
                    "Mobilise",
                    "Win over",
                    "Accept the compromise",
                    "Give in",
                    "Where do you stand?",
                ][..],
            ),
            (
                Page::Flashpoints,
                &[
                    "Korean Peninsula",
                    "Kashmir",
                    "Persian Gulf",
                    "Taiwan Strait",
                ],
            ),
            (
                Page::Alliances,
                &[
                    "Strength",
                    "Strain",
                    "Work on this alliance",
                    "If war comes",
                    "They attack you",
                    "Offer an alliance",
                    "What your country wants",
                    "Other alliances",
                ],
            ),
            (
                Page::Assembly,
                &[
                    "World trade round",
                    "Your delegation",
                    "Closest to changing sides",
                    "Table a motion",
                    "for",
                    "against",
                ],
            ),
            (
                Page::Blocs,
                &[
                    "Atlantic Security Compact",
                    "Cohesion",
                    "Southern Sovereignty Forum",
                ],
            ),
            (
                Page::Intelligence,
                &[
                    "Abroad",
                    "At home",
                    "Strength 62",
                    "Steal technology",
                    "Recruit agents",
                ],
            ),
        ] {
            // 380 px at a 1.4 interface scale leaves about 270 points.
            for width in [272.0, 380.0, 560.0] {
                let mut council = Council {
                    page,
                    ..Default::default()
                };
                panel(width, |ui| {
                    council.show(ui, &content, &quiet);
                });
                let mut council = Council {
                    page,
                    ..Default::default()
                };
                let found = panel(width, |ui| {
                    council.show(ui, &content, &busy);
                });
                if width > 300.0 {
                    expect(&found, words);
                }
                expect(&found, &["Accept", "Decline"]);
            }
        }
        for width in [272.0, 380.0, 560.0] {
            let mut diplomacy = crate::grand::diplomacy::Diplomacy::default();
            let found = panel(width, |ui| {
                diplomacy.show(ui, &content, &busy, &id("IND"));
            });
            if width > 300.0 {
                expect(
                    &found,
                    &["Trust", "Infamy", "You offer", "You ask", "Press a demand"],
                );
            }
        }
        assert_eq!(busy.hash(), before, "panels only read the world");
    }
}
#[test]
fn buttons_send_the_order_they_name() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = tense(&content, "GBR");
    let me = world.player.clone();
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap()
        .influence = INFLUENCE_CAP;
    let click = |page, label: &str| {
        let ctx = context();
        let mut council = Council {
            page,
            ..Default::default()
        };
        let mut outcome = None;
        let mut run = |events| {
            ctx.run(input(560.0, 6000.0, events), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    outcome = council.show(ui, &content, &world).or(outcome.take());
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
    let order = |o| Some(Outcome::Order(craft(o)));
    let mv = |action| {
        order(StatecraftOrder::Crisis {
            crisis: 900,
            action,
        })
    };
    assert_eq!(
        click(Page::Crises, "Accept the compromise"),
        mv(CrisisMove::AcceptCompromise)
    );
    assert_eq!(click(Page::Crises, "Mobilise"), mv(CrisisMove::Mobilise));
    assert_eq!(click(Page::Crises, "Give in"), None, "needs a second press");
    assert_eq!(
        click(Page::Assembly, "Against"),
        order(StatecraftOrder::CastVote {
            motion: 902,
            ballot: Ballot::No
        })
    );
    assert_eq!(
        click(Page::Blocs, "Accept"),
        order(StatecraftOrder::AnswerOffer {
            offer: 904,
            accept: true
        })
    );
    assert_eq!(
        click(Page::Intelligence, "Steal technology"),
        None,
        "the plan comes before the order"
    );
}
#[test]
fn map_modes_and_alerts_tell_the_same_story() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = tense(&content, "GBR");
    for lens in [
        Lens::Blocs,
        Lens::Crises,
        Lens::Infamy,
        Lens::Alliances,
        Lens::Flashpoints,
    ] {
        assert!(!legend(lens, &content, &world).is_empty());
        let shaded = content
            .countries
            .iter()
            .filter(|c| shade(lens, &content, &world, &c.id.0).is_some())
            .count();
        // Powers without an ally, or without a dispute of their own, stay quiet.
        let least = match lens {
            Lens::Alliances | Lens::Flashpoints => 6,
            _ => 9,
        };
        assert!(shaded >= least, "{lens:?} shades {shaded}");
        assert!(hint(lens, &content, &world, "RUS").is_some());
        assert!(shade(lens, &content, &world, "nowhere").is_none());
    }
    // The disputes themselves are mostly drawn over smaller states.
    for d in flashpoint_catalogue() {
        for (place, _) in d.places {
            assert!(shade(Lens::Flashpoints, &content, &world, place).is_some());
            assert!(hint(Lens::Flashpoints, &content, &world, place).is_some());
        }
    }
    assert_eq!(
        hint(Lens::Crises, &content, &world, "DEU").unwrap(),
        "Stands with United Kingdom"
    );
    let found = alerts(&content, &world);
    for title in [
        "Crisis with Russia",
        "Proposal from South Africa",
        "The council debates us",
    ] {
        assert!(found.iter().any(|a| a.title == title), "missing {title}");
    }
    assert!(found.iter().all(|a| a.target == AlertTarget::Council));
}
#[test]
fn alliances_and_flashpoints_open_up_and_give_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("GBR"), 7).unwrap();
    let me = world.player.clone();
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap()
        .influence = INFLUENCE_CAP;
    let ctx = context();
    let mut council = Council {
        page: Page::Flashpoints,
        ..Default::default()
    };
    let press_on = |council: &mut Council, label: &str| {
        let mut outcome = None;
        let mut run = |events| {
            ctx.run(input(560.0, 6000.0, events), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    outcome = council.show(ui, &content, &world).or(outcome.take());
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
    press_on(&mut council, "Western Balkans");
    assert_eq!(
        press_on(&mut council, "Send observers"),
        Some(Outcome::Order(craft(StatecraftOrder::Flashpoint {
            flashpoint: FlashpointId::Balkans,
            action: FlashpointMove::SendObservers,
        })))
    );
    council.page = Page::Alliances;
    press_on(&mut council, "Work on this alliance");
    assert!(matches!(
        press_on(&mut council, "Joint exercises"),
        Some(Outcome::Order(StrategyAction::Statecraft(
            StatecraftOrder::Alliance {
                action: AllianceMove::Exercise,
                ..
            }
        )))
    ));
    assert_eq!(press_on(&mut council, "Give notice"), None, "asks twice");
    // Every page still fits with a dispute, an ally, an enemy and a guest chosen.
    for width in [272.0, 380.0, 560.0] {
        let mut council = Council {
            page: Page::Alliances,
            alliances: Alliances::chosen("USA", "RUS", "IND"),
            ..Default::default()
        };
        let found = panel(width, |ui| {
            council.show(ui, &content, &world);
        });
        if width > 300.0 {
            expect(
                &found,
                &["On your side", "With Russia", "Their view", "Ask for bases"],
            );
        }
        council.page = Page::Flashpoints;
        council.flashpoints = Flashpoints::opened(FlashpointId::Gulf);
        let found = panel(width, |ui| {
            council.show(ui, &content, &world);
        });
        if width > 300.0 {
            expect(&found, &["Tehran", "Between them", "Talks 0 of 100"]);
        }
    }
}
#[test]
fn a_call_to_arms_offers_a_third_way() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = sample::world(&content, "GBR");
    let now = world.day.units();
    let state = world.strategy.as_mut().unwrap();
    let war = state.wars[0].clone();
    state.decisions.clear();
    state.statecraft.offers.clear();
    state.proposals = vec![Proposal {
        id: state.next_id,
        from: war.defender.clone(),
        kind: ProposalKind::CallToArms { war: war.id },
        expires: CampaignDay::new(now + 20),
    }];
    let ctx = context();
    let mut words = vec![];
    for _ in 0..3 {
        words = texts(&ctx.run(input(1200.0, 900.0, vec![]), |ctx| {
            crate::grand::decisions::proposal_popup(ctx, &content, &world);
        }));
    }
    for label in ["Accept", "Decline", "Send aid only"] {
        assert!(words.iter().any(|(t, _)| t == label), "missing {label}");
    }
}
