use super::*;
use std::cell::RefCell;

fn input(width: f32, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        focused: true,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 9000.0))),
        events,
        ..Default::default()
    }
}
fn collect(shape: &Shape, found: &mut Vec<(String, Rect)>) {
    match shape {
        Shape::Text(t) => found.push((t.galley.text().to_owned(), t.visual_bounding_rect())),
        Shape::Vec(v) => v.iter().for_each(|s| collect(s, found)),
        _ => {}
    }
}
/// A politics panel that remembers its state between frames.
struct Bench {
    ctx: egui::Context,
    width: f32,
    panel: RefCell<Politics>,
}
impl Bench {
    fn new(width: f32, scale: f32, panel: Politics) -> Self {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.set_zoom_factor(scale);
        ctx.style_mut(|s| s.animation_time = 0.0);
        Self {
            ctx,
            width,
            panel: RefCell::new(panel),
        }
    }
    fn frame(
        &self,
        content: &Content,
        world: &World,
        events: Vec<egui::Event>,
    ) -> (Vec<(String, Rect)>, Option<Outcome>) {
        let mut outcome = None;
        let output = self.ctx.run(input(self.width, events), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    outcome = self.panel.borrow_mut().show(ui, content, world);
                });
            });
        });
        let mut found = vec![];
        for shape in &output.shapes {
            collect(&shape.shape, &mut found);
        }
        (found, outcome)
    }
    fn words(&self, content: &Content, world: &World) -> Vec<String> {
        self.frame(content, world, vec![]);
        let (found, _) = self.frame(content, world, vec![]);
        for (text, rect) in &found {
            assert!(
                rect.left() >= -1.0 && rect.right() <= self.width + 1.0,
                "{text:?} leaves a {}px panel at {rect:?}",
                self.width
            );
        }
        found.into_iter().map(|(t, _)| t).collect()
    }
    fn click(&self, content: &Content, world: &World, label: &str) -> Option<Outcome> {
        self.words(content, world);
        let (found, _) = self.frame(content, world, vec![]);
        let at = found
            .iter()
            .rfind(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("no {label:?} in {found:?}"))
            .1
            .center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(content, world, vec![egui::Event::PointerMoved(at)]);
        self.frame(content, world, vec![button(true)]);
        self.frame(content, world, vec![button(false)]).1
    }
}
fn at(view: View) -> Politics {
    Politics {
        view,
        ..Default::default()
    }
}
fn movement(law: Statute, defending: bool) -> PopularMovement {
    PopularMovement {
        id: 9_001,
        law,
        defending,
        leader: GroupKind::Civic,
        support: 24,
        radicalism: 62,
        started: CampaignDay::new(0),
        talks_until: None,
        next_answer: CampaignDay::new(0),
    }
}
/// A country in every kind of trouble the panel can show.
fn stormy(content: &Content, player: &str) -> World {
    let mut world = World::new(content, id(player), 5).unwrap();
    let day = world.day;
    let p = polity(&mut world);
    p.unrest = 72;
    p.stage = UnrestStage::Uprising;
    p.legitimacy = 28;
    p.movements.push(movement(Statute::GreenTransition, false));
    p.upheaval = Some(Upheaval {
        kind: UpheavalKind::Revolution,
        leader: GroupKind::Labour,
        started: day,
        deadline: CampaignDay::new(day.units() + 30),
        answers: vec![],
    });
    p.unrest_history = vec![20, 35, 50, 72];
    p.legitimacy_history = vec![60, 50, 40, 28];
    world
}
fn polity(world: &mut World) -> &mut Polity {
    let me = world.player.clone();
    world
        .strategy
        .as_mut()
        .unwrap()
        .politics
        .countries
        .get_mut(&me)
        .unwrap()
}
fn has(words: &[String], label: &str) {
    assert!(
        words.iter().any(|w| w.contains(label)),
        "missing {label:?} in {words:?}"
    );
}

#[test]
fn every_view_fits_every_width_for_every_power() {
    let content = Content::grand_strategy_bundled().unwrap();
    for c in &content.countries {
        let world = World::new(&content, c.id.clone(), 1).unwrap();
        for view in [
            View::Government,
            View::Laws,
            View::Constitution,
            View::People,
            View::Elections,
            View::Party,
            View::Streets,
        ] {
            for (width, scale) in [(380.0, 1.0), (620.0, 1.0), (400.0, 1.4)] {
                let words = Bench::new(width, scale, at(view)).words(&content, &world);
                has(&words, "Legitimacy");
                has(
                    &words,
                    match view {
                        View::Government => "Tools of government",
                        View::Laws => "The statute book",
                        View::Constitution => "Form of state",
                        View::People => "How people live",
                        View::Elections if c.regime.competitive() => "Opinion polls",
                        View::Elections => "chance the leadership is confirmed",
                        View::Party => "Organisation and funds",
                        View::Streets => "Movements",
                    },
                );
            }
        }
    }
}
#[test]
fn trouble_is_shown_and_explained() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "MMR"] {
        let world = stormy(&content, player);
        for view in [View::Government, View::Laws, View::Streets] {
            for width in [380.0, 560.0] {
                let words = Bench::new(width, 1.0, at(view)).words(&content, &world);
                has(&words, "chance to survive");
                has(&words, UpheavalAnswer::Yield.label());
            }
        }
        let titles: Vec<_> = alerts(&content, &world)
            .into_iter()
            .map(|a| a.title)
            .collect();
        assert!(titles.contains(&UpheavalKind::Revolution.label().to_string()));
        assert!(titles.contains(&"A movement is turning radical".to_string()));
    }
}
#[test]
fn every_group_and_law_opens() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["USA", "IRN"] {
        let world = World::new(&content, id(player), 1).unwrap();
        for kind in GroupKind::ALL {
            let panel = Politics {
                group: Some(*kind),
                ..Default::default()
            };
            Bench::new(380.0, 1.0, panel).words(&content, &world);
        }
        for d in &STATUTES {
            let panel = Politics {
                view: View::Laws,
                laws: laws::LawBook {
                    category: Some(d.category),
                    law: Some(d.law),
                    ..Default::default()
                },
                ..Default::default()
            };
            has(
                &Bench::new(380.0, 1.0, panel).words(&content, &world),
                d.law.label(),
            );
        }
    }
}
#[test]
fn buttons_return_their_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("GBR"), 1).unwrap();
    let me = world.player.clone();
    world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap()
        .influence = 20_000;
    let law = Statute::UniversalCare;
    let panel = Politics {
        view: View::Laws,
        laws: laws::LawBook {
            category: Some(law.category()),
            law: Some(law),
            ..Default::default()
        },
        ..Default::default()
    };
    let outcome = Bench::new(560.0, 1.0, panel).click(&content, &world, "Propose this law");
    let Some(Outcome::Order(order)) = outcome else {
        panic!("no order returned");
    };
    assert_eq!(order, act(PoliticsOrder::Propose { law, decree: false }));

    let panel = Politics {
        group: Some(GroupKind::Business),
        ..Default::default()
    };
    let outcome = Bench::new(560.0, 1.0, panel).click(&content, &world, "Offer a party deal");
    let Some(Outcome::Order(order)) = outcome else {
        panic!("no order returned");
    };
    assert_eq!(
        order,
        act(PoliticsOrder::Court {
            group: GroupKind::Business
        })
    );

    polity(&mut world)
        .movements
        .push(movement(Statute::GreenTransition, false));
    let outcome = Bench::new(560.0, 1.0, at(View::Streets)).click(&content, &world, "Open talks");
    let Some(Outcome::Order(order)) = outcome else {
        panic!("no order returned");
    };
    assert_eq!(order, act(PoliticsOrder::Negotiate { movement: 9_001 }));
}
#[test]
fn map_modes_colour_every_known_state() {
    use super::super::lens::Lens;
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 1).unwrap();
    let minors = &world.strategy.as_ref().unwrap().minors;
    for lens in [Lens::Regime, Lens::Unrest] {
        assert!(!legend(lens, &content, &world).is_empty());
        for code in minors.keys().chain(world.countries.keys().map(|c| &c.0)) {
            assert!(hint(lens, &content, &world, code).is_some(), "{code}");
            assert!(
                shade(lens, &content, &world, code).is_some() || code == "SOM",
                "{code}"
            );
        }
        assert!(shade(lens, &content, &world, "ATA").is_none());
    }
}

fn law_page(page: laws::Page, law: Option<Statute>) -> Politics {
    Politics {
        view: View::Laws,
        laws: laws::LawBook {
            page,
            category: law.map(Statute::category),
            law,
            ..Default::default()
        },
        ..Default::default()
    }
}
#[test]
fn the_law_book_shows_votes_challenges_and_outside_bills() {
    let content = Content::grand_strategy_bundled().unwrap();
    // One country for every kind of route.
    for player in [
        "GBR", "USA", "FRA", "CHN", "SAU", "IRN", "PRK", "MMR", "RUS",
    ] {
        let mut world = World::new(&content, id(player), 5).unwrap();
        let day = world.day;
        let elected = polity(&mut world).regime.competitive();
        let me = world.player.clone();
        let free = [LawCategory::Rule, LawCategory::Schools, LawCategory::Land];
        let law = STATUTES
            .iter()
            .filter(|d| !free.contains(&d.category) && !constitutional(d.law))
            .map(|d| d.law)
            .find(|l| {
                let action = act(PoliticsOrder::Propose {
                    law: *l,
                    decree: false,
                });
                world.strategy_quote(&content, &me, &action).is_ok()
            })
            .unwrap();
        let action = act(PoliticsOrder::Propose { law, decree: false });
        world
            .issue(&content, Action::Strategy { action })
            .unwrap_or_else(|e| panic!("{player}: {e}"));
        let deadline = CampaignDay::new(day.units() + 50);
        let p = polity(&mut world);
        let contested = p.law(LawCategory::Schools);
        p.rollouts.insert(
            LawCategory::Schools,
            Rollout {
                law: contested,
                old: Statute::OpenUniversities,
                since: day,
                level: 35,
                clauses: vec![BillClause::Sunset],
                until: Some(deadline),
            },
        );
        let b = p.bill.as_mut().unwrap();
        b.delaying = 1;
        b.clauses = vec![
            BillClause::Exempt(GroupKind::Labour),
            BillClause::PoisonPill,
        ];
        p.challenge = Some(Challenge {
            kind: ChallengeKind::of(&p.regime),
            law: contested,
            leader: GroupKind::Business,
            started: day,
            deadline,
            defended: false,
        });
        p.side_bill = Some(SideBill {
            law: Statute::PublicHousing,
            sponsor: GroupKind::Farmers,
            started: day,
            next: deadline,
            passed: false,
            share: 0,
        });
        for (width, scale) in [(380.0, 1.0), (620.0, 1.0), (400.0, 1.4)] {
            let panel = law_page(laws::Page::Fields, Some(contested));
            let words = Bench::new(width, scale, panel).words(&content, &world);
            for label in [
                "to become law",
                "undecided",
                "Strike the amendment",
                "to survive",
                "Adopt it",
                "Obeyed in 35%",
                "Send inspectors",
                "Make it permanent",
                if elected {
                    "Cut off debate"
                } else {
                    "Find the files"
                },
            ] {
                has(&words, label);
            }
            for page in [laws::Page::Web, laws::Page::Programmes] {
                let words = Bench::new(width, scale, law_page(page, None)).words(&content, &world);
                has(
                    &words,
                    if page == laws::Page::Web {
                        "Strengthens"
                    } else {
                        "Make it your programme"
                    },
                );
            }
        }
        let titles: Vec<_> = alerts(&content, &world)
            .into_iter()
            .map(|a| a.title)
            .collect();
        for title in ["A bill from outside", "A law is running out"] {
            assert!(titles.contains(&title.to_string()), "{player}: {titles:?}");
        }
        polity(&mut world).side_bill.as_mut().unwrap().passed = true;
        let panel = law_page(laws::Page::Fields, None);
        has(
            &Bench::new(400.0, 1.0, panel).words(&content, &world),
            "Veto",
        );
        polity(&mut world).side_bill = None;
        polity(&mut world).challenge = None;
        let panel = law_page(laws::Page::Fields, None);
        let outcome = Bench::new(560.0, 1.0, panel).click(&content, &world, "Fast track");
        assert!(matches!(outcome, Some(Outcome::Order(_))), "{player}");
    }
}
#[test]
fn a_locked_law_shows_the_way_there() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut shown = 0;
    for player in ["GBR", "CHN", "SAU"] {
        let world = World::new(&content, id(player), 1).unwrap();
        let me = world.player.clone();
        let p = world.politics_of(&me).unwrap();
        for d in &STATUTES {
            if p.has(d.law) || p.law_open(d.law).is_ok() || world.reform_path(&me, d.law).is_err() {
                continue;
            }
            shown += 1;
            let panel = law_page(laws::Page::Fields, Some(d.law));
            let words = Bench::new(400.0, 1.4, panel).words(&content, &world);
            has(&words, "The way there");
        }
    }
    assert!(shown > 0);
}

/// A society with everything the People view can show.
fn restless(content: &Content, player: &str) -> World {
    let mut world = World::new(content, id(player), 5).unwrap();
    let day = world.day;
    let later = |days: u32| CampaignDay::new(day.units() + days);
    let person = |serial: u64, name: &str, place: Place| Agitator {
        id: serial,
        name: name.into(),
        calling: AgitatorCalling::RetiredGeneral,
        quality: AgitatorTrait::Incorruptible,
        cause: Cause::Belonging,
        base: SocialGroup::Precarious,
        popularity: 44,
        place,
        since: day,
        retires: later(2000),
        movement: None,
        backer: None,
        backed_until: None,
        exposed: false,
        protected: false,
        next_approach: day,
        mentor: Some("An Older Teacher".into()),
    };
    let mut speaker = person(41, "Speaker At Home", Place::Home);
    speaker.movement = Some(9_001);
    let jailed = person(42, "Speaker In Prison", Place::Prison { until: later(400) });
    let p = polity(&mut world);
    p.movements.push(movement(Statute::GreenTransition, false));
    p.society.agitators = vec![speaker, jailed];
    p.society.currents.push(Current {
        cause: Cause::Belonging,
        since: day,
        until: later(900),
        peak: 8,
    });
    p.society.demand = Some(GroupDemand {
        group: GroupKind::Farmers,
        kind: DemandKind::Funds,
        since: day,
        deadline: later(180),
        promised: false,
    });
    p.society.lives.push(MovementLife {
        movement: 9_001,
        law: Statute::GreenTransition,
        step: MovementStep::Marches,
        since: day,
        counter: 22,
        settled: vec![],
    });
    let abroad = if player == "BRA" { "RUS" } else { "BRA" };
    let politics = &mut world.strategy.as_mut().unwrap().politics;
    politics
        .countries
        .get_mut(&id(abroad))
        .unwrap()
        .society
        .agitators = vec![person(
        43,
        "Speaker In Flight",
        Place::Transit { until: later(40) },
    )];
    world
}
#[test]
fn people_and_agitators_open_at_every_width() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "PRK", "ZAF"] {
        let world = restless(&content, player);
        for (width, scale) in [(380.0, 1.0), (620.0, 1.0), (400.0, 1.4)] {
            for (agitator, action) in [(41, "Meet them"), (42, "Set free"), (43, "Offer refuge")] {
                let mut panel = at(View::People);
                panel.people.agitator = Some(agitator);
                let words = Bench::new(width, scale, panel).words(&content, &world);
                has(&words, action);
                has(&words, "Causes of the day");
                has(&words, "An Older Teacher");
            }
            for kind in SocialGroup::ALL {
                let mut panel = at(View::People);
                panel.people.group = Some(*kind);
                let words = Bench::new(width, scale, panel).words(&content, &world);
                has(&words, "Laws they would like");
                has(&words, "Who speaks for them");
            }
            let words = Bench::new(width, scale, at(View::Streets)).words(&content, &world);
            has(&words, "Marches");
            has(&words, "Public hearing");
            let panel = Politics {
                group: Some(GroupKind::Labour),
                ..Default::default()
            };
            let words = Bench::new(width, scale, panel).words(&content, &world);
            for label in ["Laws they campaign for", "Back the challenger", "Refuse"] {
                has(&words, label);
            }
        }
        let titles: Vec<_> = alerts(&content, &world)
            .into_iter()
            .map(|a| a.title)
            .collect();
        assert!(titles.contains(&"Somebody seeks refuge".to_string()));
        assert!(titles.iter().any(|t| t.ends_with("want an answer")));
    }
}
#[test]
fn society_buttons_return_their_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = restless(&content, "GBR");
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = 20_000;
    let mut panel = at(View::People);
    panel.people.agitator = Some(41);
    let outcome = Bench::new(560.0, 1.0, panel).click(&content, &world, "Meet them");
    let expected = act(PoliticsOrder::Society(SocietyOrder::Approach {
        home: me,
        agitator: 41,
        approach: Approach::Meet,
    }));
    assert_eq!(outcome, Some(Outcome::Order(expected)));
    let outcome = Bench::new(560.0, 1.0, at(View::Streets)).click(&content, &world, "Refuse");
    let expected = act(PoliticsOrder::Society(SocietyOrder::Demand {
        answer: DemandAnswer::Refuse,
    }));
    assert_eq!(outcome, Some(Outcome::Order(expected)));
}
/// Play a country to the day before its deciding vote, with everything on show.
fn on_the_trail(content: &Content, player: &str) -> World {
    let mut world = World::new(content, id(player), 7).unwrap();
    let me = world.player.clone();
    world.countries.get_mut(&me).unwrap().next_election = Some(CampaignDay::new(40));
    for _ in 0..30 {
        world.advance(content, DaySpan::new(1)).unwrap();
    }
    world
}
#[test]
fn campaigns_polls_and_election_night_fit_and_speak_plainly() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "DEU", "USA", "FRA", "RUS"] {
        let mut world = on_the_trail(&content, player);
        for (width, scale) in [(380.0, 1.0), (620.0, 1.0), (400.0, 1.4)] {
            let words = Bench::new(width, scale, at(View::Elections)).words(&content, &world);
            for label in [
                "Your campaign",
                "War chest",
                "Campaign under way",
                "Battlegrounds",
                "Behind closed doors",
                "Average of the last three polls",
                "No vote has been held",
            ] {
                has(&words, label);
            }
        }
        let titles: Vec<_> = alerts(&content, &world)
            .into_iter()
            .map(|a| a.title)
            .collect();
        assert!(titles.contains(&"Election campaign".to_string()));
        for _ in 0..12 {
            world.advance(&content, DaySpan::new(1)).unwrap();
        }
        for (width, scale) in [(380.0, 1.0), (620.0, 1.0), (400.0, 1.4)] {
            let words = Bench::new(width, scale, at(View::Elections)).words(&content, &world);
            has(&words, "comes first");
            has(&words, "exit poll");
            has(&words, "Turnout");
        }
    }
}
#[test]
fn courts_talks_and_challenges_offer_answers() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("DEU"), 1).unwrap();
    let day = world.day;
    let soon = CampaignDay::new(day.units() + 20);
    let lead = world.player_country().ruling_party.clone();
    let e = &mut polity(&mut world).elections;
    e.formation = Some(CoalitionTalks {
        since: day,
        deadline: soon,
        lead,
        partners: vec![],
        refused: vec![],
        settled: false,
    });
    e.dispute = Some(Dispute {
        deadline: soon,
        methods: vec![FraudMethod::BuyVotes],
        defied: false,
    });
    e.challenge = Some(ChairContest {
        wing: Wing::OldGuard,
        challenger: "Karin Vogt".into(),
        deadline: soon,
        fighting: false,
    });
    for width in [380.0, 620.0] {
        let words = Bench::new(width, 1.0, at(View::Elections)).words(&content, &world);
        for label in [
            "Forming a government",
            "Invite ",
            "Govern without a majority",
            "The result is in court",
            "Hold the vote again",
        ] {
            has(&words, label);
        }
        let words = Bench::new(width, 1.0, at(View::Party)).words(&content, &world);
        has(&words, "The chair is challenged");
        has(&words, "chance the chair survives");
    }
    assert!(alerts(&content, &world).len() >= 3);
}
#[test]
fn party_buttons_return_their_orders() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = on_the_trail(&content, "GBR");
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = 20_000;
    let party = |order| Some(Outcome::Order(act(PoliticsOrder::Party(order))));
    let outcome = Bench::new(620.0, 1.0, at(View::Elections)).click(&content, &world, "Stay calm");
    assert_eq!(
        outcome,
        party(PartyOrder::Debate {
            stance: DebateStance::Steady
        })
    );
    let mut panel = at(View::Party);
    panel.party.wing = Some(Wing::Reform);
    let outcome = Bench::new(620.0, 1.0, panel).click(&content, &world, "Give way");
    assert_eq!(outcome, party(PartyOrder::Heed { wing: Wing::Reform }));

    let mut world = World::new(&content, id("CHN"), 1).unwrap();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&id("CHN")).unwrap().influence = 20_000;
    let soon = CampaignDay::new(world.day.units() + 90);
    for c in &mut polity(&mut world).elections.calendar {
        c.day = soon;
    }
    let outcome = Bench::new(620.0, 1.0, at(View::Elections)).click(
        &content,
        &world,
        "Promise seats to: Technocrats",
    );
    assert_eq!(outcome, party(PartyOrder::Elevate { wing: Wing::Centre }));
}
#[test]
fn founding_partners_and_banned_parties_fit_and_answer() {
    let content = Content::grand_strategy_bundled().unwrap();
    let party = |order| Some(Outcome::Order(act(PoliticsOrder::Party(order))));
    let rich = |world: &mut World| {
        let me = world.player.clone();
        let nations = &mut world.strategy.as_mut().unwrap().nations;
        nations.get_mut(&me).unwrap().influence = 20_000;
    };
    let founder = |partner: Option<&str>| {
        let mut panel = at(View::Party);
        panel.party.founder.open = true;
        panel.party.founder.partner = partner.map(|p| PartyId(p.into()));
        panel
    };
    let mut world = World::new(&content, id("FRA"), 1).unwrap();
    rich(&mut world);
    for (width, scale) in [(380.0, 1.0), (620.0, 1.0), (400.0, 1.4)] {
        let words = Bench::new(width, scale, founder(Some("FRA:udf"))).words(&content, &world);
        for label in [
            "A party of your own",
            "Who goes with you?",
            "What does it stand for?",
            "Colour: Red",
            "% follow",
            "Found New Centre",
            "accept a joint list",
            "Offer a merger",
        ] {
            has(&words, label);
        }
        let words = Bench::new(width, scale, at(View::Elections)).words(&content, &world);
        has(&words, "Regional governments");
    }
    let bench = Bench::new(620.0, 1.0, founder(None));
    bench.click(&content, &world, "Green");
    let words = bench.words(&content, &world);
    has(&words, "Found Green Future");

    // Ordering it for real: the congress is announced on the panel and in the alerts.
    let order = PoliticsOrder::Party(PartyOrder::Found {
        with: Some(Wing::Reform),
        course: PartyCourse::Green,
        name: 0,
        color: 3,
    });
    let action = act(order);
    world
        .issue(&content, sim_core::Action::Strategy { action })
        .unwrap();
    has(
        &Bench::new(380.0, 1.0, founder(None)).words(&content, &world),
        "The founding congress meets in",
    );
    let titles: Vec<_> = alerts(&content, &world)
        .into_iter()
        .map(|a| a.title)
        .collect();
    assert!(titles.contains(&"Your new party".to_string()));

    let trail = on_the_trail(&content, "GBR");
    let words = Bench::new(380.0, 1.0, at(View::Elections)).words(&content, &trail);
    has(&words, "Where do you campaign?");
    assert_eq!(words.iter().filter(|w| w.starts_with("Tour ")).count(), 2);

    let mut world = World::new(&content, id("CHN"), 1).unwrap();
    rich(&mut world);
    let p = polity(&mut world);
    let mut hidden = p.parties[0].clone();
    hidden.id = "CHN:new-1".into();
    hidden.name = "Clean Slate".into();
    hidden.support = 60;
    hidden.base = 60;
    hidden.standing = PartyStanding::Underground;
    p.parties.push(hidden);
    let bench = Bench::new(380.0, 1.0, founder(Some("CHN:new-1")));
    let words = bench.words(&content, &world);
    has(&words, "Underground");
    has(&words, "License a loyal party");
    assert_eq!(
        bench.click(&content, &world, "Send the police"),
        party(PartyOrder::Raid {
            party: "CHN:new-1".into()
        })
    );
}
/// Pressing a page name must not send the row of names somewhere else.
#[test]
fn page_names_stay_put_from_page_to_page() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "CHN", "SAU"] {
        let world = World::new(&content, id(player), 5).unwrap();
        for width in [420.0, 620.0] {
            let bar = |view| {
                let bench = Bench::new(width, 1.0, at(view));
                bench.words(&content, &world);
                let (found, _) = bench.frame(&content, &world, vec![]);
                let name = found.iter().find(|(text, _)| text == "People").unwrap();
                name.1.center().y
            };
            let first = bar(View::Government);
            assert!(first < 60.0, "the page names lead the panel");
            for view in [
                View::Laws,
                View::Constitution,
                View::People,
                View::Elections,
                View::Party,
                View::Streets,
            ] {
                assert!((bar(view) - first).abs() < 1.0);
            }
        }
    }
}
