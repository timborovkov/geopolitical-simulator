use super::*;
use crate::grand::lens::Lens;
use crate::grand::tests::{context, dossier, expect, input, panel, press, texts};
use crate::grand::{decisions, diplomacy, regional};

fn day(n: u32) -> CampaignDay {
    CampaignDay::new(n)
}
/// The player leads a union, has states on every step, and is asked about two more.
fn busy(content: &Content, player: &str) -> World {
    let mut world = World::new(content, id(player), 7).unwrap();
    world.advance(content, DaySpan::new(3)).unwrap();
    let me = world.player.clone();
    let now = world.day;
    let state = &mut **world.strategy.as_mut().unwrap();
    state.nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    for (code, step, talks) in [
        (
            "IRL",
            Some(StateStep::Associated),
            Some(StateStep::Protected),
        ),
        ("PRT", Some(StateStep::Protected), None),
        ("BEL", Some(StateStep::Integrating), None),
        ("NLD", None, Some(StateStep::Associated)),
    ] {
        let m = state.minors.get_mut(code).unwrap();
        m.influence = [(me.clone(), 80)].into();
        m.sphere = Some(me.clone());
        state.unions.bonds.insert(
            code.into(),
            StateBond {
                patron: me.clone(),
                step,
                since: day(1),
                first: step.map(|_| day(1)),
                trust: 62,
                support: 51,
                goodwill: 7,
                next_programme: None,
                talks: talks.map(|goal| StateTalks {
                    goal,
                    route: VoteRoute::Referendum,
                    manner: UnionManner::Fair,
                    started: day(1),
                    ready: day(now.units() + 200),
                    objections: vec![id("RUS")],
                }),
                next_talks: None,
                bitterness: 0,
                decreed: false,
                home_rule: false,
                independence: if code == "PRT" { 58 } else { 0 },
                next_demand: None,
                leaving_vote: None,
            },
        );
    }
    let m = state.minors.get_mut("DNK").unwrap();
    m.influence = [(me.clone(), 80)].into();
    m.sphere = Some(me);
    world
}
fn united(content: &Content, player: &str) -> World {
    let mut world = busy(content, player);
    let other = if player == "FRA" { "DEU" } else { "FRA" };
    world
        .begin_federation(
            content,
            &[id(player), id(other)],
            &[],
            "Channel Federation",
            &id(player),
        )
        .unwrap();
    world.validate(content).unwrap();
    world
}
fn at(ctx: &egui::Context, page: Page, partner: Option<&str>) {
    keep(
        ctx,
        Board {
            page,
            partners: partner.map(id).into_iter().collect(),
            ..Default::default()
        },
    );
}
#[test]
fn every_page_fits_and_gives_its_numbers() {
    let content = Content::grand_strategy_bundled().unwrap();
    let plain = busy(&content, "GBR");
    let union = united(&content, "GBR");
    let before = (plain.hash(), union.hash());
    for width in [272.0, 380.0, 420.0, 620.0] {
        let page = |world: &World, page, partner| {
            panel(width, |ui| {
                at(ui.ctx(), page, partner);
                show(ui, &content, world);
            })
        };
        expect(
            &page(&plain, Page::States, None),
            &["Tied to you", "In your sphere", "Denmark", "Tied to others"],
        );
        expect(
            &page(&plain, Page::Powers, Some("FRA")),
            &[
                "Partners",
                "Who leads",
                "Common powers",
                "What it needs",
                "What people think",
                "What their governments say",
                "Propose the treaty",
            ],
        );
        expect(
            &page(&union, Page::Union, None),
            &[
                "Channel Federation",
                "Cohesion",
                "Government",
                "Members",
                "votes",
                "Put a motion to the council",
                "Leave the union",
            ],
        );
        page(&union, Page::Records, None);
        for code in ["IRL", "PRT", "BEL", "NLD", "DNK", "BLR", "CHE"] {
            let words = panel(width, |ui| {
                regional::Regional::default().show(ui, &content, &plain, Some(code));
            });
            expect(&words, &["Union and statehood"]);
            if code == "DNK" {
                expect(&words, &["Next: ", "expected", "Open talks"]);
            }
            if code == "PRT" {
                expect(&words, &["Wish for independence", "Grant independence"]);
            }
        }
        expect(
            &dossier(width, &content, &plain, "FRA"),
            &["Union and statehood"],
        );
    }
    assert_eq!(before, (plain.hash(), union.hash()), "pages only read");
}
#[test]
fn a_treaty_shows_its_votes_while_it_is_ratified() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = busy(&content, "GBR");
    let terms = UnionTerms::draft(UnionForm::Confederation, &id("GBR"), "Channel Union");
    let member = |route| ProjectMember {
        support: 44,
        campaign: 5,
        route,
        next_campaign: None,
    };
    let now = world.day.units();
    world.strategy.as_mut().unwrap().unions.projects = vec![UnionProject {
        id: 900,
        by: id("GBR"),
        members: [
            (id("GBR"), member(VoteRoute::Referendum)),
            (id("FRA"), member(VoteRoute::Parliament)),
        ]
        .into(),
        terms,
        stage: ProjectStage::Ratifying,
        started: day(0),
        ends: day(now + 100),
        joining: None,
    }];
    for width in [272.0, 420.0] {
        let words = panel(width, |ui| {
            at(ui.ctx(), Page::Powers, None);
            show(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Stage 2 of 2",
                "chance",
                "needed",
                "Campaign for it",
                "Abandon the plan",
            ],
        );
    }
    assert!(
        alerts(&content, &world)
            .iter()
            .any(|a| a.title.contains("Channel Union"))
    );
}
#[test]
fn cards_offer_every_answer_and_hand_back_the_order() {
    let content = Content::grand_strategy_bundled().unwrap();
    for scale in [1.0, 1.4] {
        for kind in [
            UnionMatterKind::Independence {
                state: "PRT".into(),
            },
            UnionMatterKind::Approach {
                state: "BLR".into(),
                patron: id("RUS"),
            },
        ] {
            let mut world = united(&content, "GBR");
            let expires = day(world.day.units() + 20);
            let matter = UnionMatter {
                id: 950,
                day: world.day,
                expires,
                kind,
            };
            world.strategy.as_mut().unwrap().unions.matters = vec![matter.clone()];
            let choices = world.union_choices(&content, &matter);
            assert!(choices.len() >= 2);
            let ctx = context();
            ctx.set_zoom_factor(scale);
            assert!(decisions::blocking(&ctx, &content, &world));
            let mut answer = None;
            let mut frame = |events| {
                texts(
                    &ctx.run(input(1280.0 / scale, 720.0 / scale, events), |ctx| {
                        if let Some(a) = matter_popup(ctx, &content, &world) {
                            answer = Some(a);
                        }
                    }),
                )
            };
            for _ in 0..3 {
                frame(vec![]);
            }
            let words = frame(vec![]);
            let label = choices.last().unwrap().0.label();
            let at = words
                .iter()
                .find(|(w, _)| w == label)
                .unwrap_or_else(|| panic!("{label} in {words:?}"))
                .1
                .center();
            assert!(at.y < 720.0 / scale, "{label} is off the screen");
            frame(press(at, true));
            frame(press(at, false));
            assert!(matches!(
                answer,
                Some(Outcome::Order(StrategyAction::Union(
                    UnionOrder::AnswerUnionMatter { matter: 950, .. }
                )))
            ));
        }
    }
}
#[test]
fn the_map_shows_one_country_once_foreign_policy_is_shared() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = united(&content, "GBR");
    assert_eq!(map_title(&world, "GBR"), None);
    let colour = shade(&content, &world, "GBR");
    assert_eq!(colour, shade(&content, &world, "FRA"));
    assert!(hint(&content, &world, "FRA").unwrap().contains("cohesion"));
    assert!(
        Lens::Unions.legend(&content, &world)[0]
            .1
            .contains("Channel")
    );
    let now = world.day;
    world.strategy.as_mut().unwrap().unions.federations[0]
        .powers
        .insert(FederalPower::Foreign, now);
    assert_eq!(map_title(&world, "GBR"), Some("Channel Federation"));
    assert_eq!(map_seat(&world, "FRA"), Some(id("GBR")));
    assert_eq!(map_seat(&world, "ESP"), None);
}
#[test]
fn another_powers_page_leads_to_the_treaty_desk() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = busy(&content, "GBR");
    let ctx = context();
    open_with(&ctx, &id("FRA"));
    let mut screen = diplomacy::Diplomacy::default();
    let mut words = vec![];
    for _ in 0..2 {
        words = texts(&ctx.run(input(420.0, 4000.0, vec![]), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                screen.show(ui, &content, &world, &id("GBR"));
            });
        }));
    }
    assert!(words.iter().any(|(w, _)| w == "Partners"));
    assert!(!asked_for(&ctx), "the request is used once");
}
