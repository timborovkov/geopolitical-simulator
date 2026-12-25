//! Constitutions: opening articles, political culture and laws that break an article.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 7).unwrap();
    (content, world)
}
fn lean(world: &World, country: &str, group: GroupKind, law: Statute) -> i32 {
    world
        .law_leanings(&id(country), law)
        .into_iter()
        .find(|l| l.group == group)
        .unwrap()
        .lean
}
/// Percent of strength for a law minus percent against it.
fn balance(world: &World, country: &str, law: Statute) -> i32 {
    world
        .law_leanings(&id(country), law)
        .iter()
        .map(|l| l.clout * l.lean.signum())
        .sum()
}
#[test]
fn opening_articles_describe_the_countries_of_2000() {
    let (content, world) = campaign("GBR");
    world.validate(&content).unwrap();
    let value = |c: &str, a| world.provision(&id(c), a);
    for (country, article, expected) in [
        ("GBR", Article::Form, Provision::ConstitutionalCrown),
        ("GBR", Article::Religion, Provision::EstablishedChurch),
        ("JPN", Article::HeadChoice, Provision::Hereditary),
        ("USA", Article::Amending, Provision::TwoThirdsRegions),
        ("SAU", Article::Form, Provision::RulingCrown),
        ("IRN", Article::Answers, Provision::ToClergy),
        ("CHN", Article::Form, Provision::PartyState),
        ("PAK", Article::Houses, Provision::NoHouse),
        ("DEU", Article::Death, Provision::DeathAbolished),
        ("KOR", Article::TermLimit, Provision::OneTerm),
        ("IRN", Article::TermLimit, Provision::TwoInRow),
        ("TUR", Article::Emergency, Provision::ParliamentConsents),
        ("RUS", Article::Emergency, Provision::ParliamentConsents),
    ] {
        assert_eq!(value(country, article), expected, "{country}");
    }
    let free = |c: &str| world.basic_law(&id(c)).unwrap().freedom();
    assert!(free("FIN") > free("TUR") && free("TUR") > free("EGY") && free("EGY") > free("PRK"));
}
/// Nobody starts in breach: the opening laws fit the opening articles.
#[test]
fn opening_laws_fit_the_opening_articles() {
    let (_, world) = campaign("GBR");
    let mut wrong = vec![];
    for (country, p) in &world.strategy.as_ref().unwrap().politics.countries {
        for law in p.statutes() {
            if let Some(a) = world.law_conflict(country, law) {
                wrong.push(format!("{}: {law:?} against {a:?}", country.0));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
#[test]
fn the_same_group_thinks_differently_in_different_countries() {
    let (_, world) = campaign("GBR");
    for k in GroupKind::ALL {
        assert!(lean(&world, "GBR", *k, Statute::OnePartyRule) < 0, "{k:?}");
    }
    for law in [Statute::StatePress, Statute::LicensedPress] {
        assert!(balance(&world, "USA", law) < -50, "{law:?}");
    }
    assert!(lean(&world, "DEU", GroupKind::Labour, Statute::OnePartyRule) < 0);
    // Views of ordinary economic law do not come from political culture.
    let parts = world.law_view(&id("GBR"), GroupKind::Business, Statute::FlatTax);
    assert!(
        parts.iter().all(|(label, _)| label == "Interests"),
        "{parts:?}"
    );
    let parts = world.law_view(&id("GBR"), GroupKind::Labour, Statute::OnePartyRule);
    assert!(
        parts
            .iter()
            .any(|(l, v)| l == "Political culture" && *v < -100)
    );
}
#[test]
fn culture_changes_over_a_generation_and_not_in_a_year() {
    let (content, mut world) = campaign("RUS");
    let me = id("RUS");
    let habit = |w: &World| {
        w.basic_law(&me)
            .unwrap()
            .culture
            .value(CultureAxis::Elections)
    };
    let first = habit(&world);
    for _ in 0..12 {
        world.advance(&content, DaySpan::new(30)).unwrap();
    }
    let year = habit(&world) - first;
    assert!((5..=30).contains(&year), "{year} thousandths in a year");
}
#[test]
fn a_law_against_the_constitution_is_struck_down_or_leaves_a_mark() {
    let (content, mut world) = campaign("USA");
    let me = id("USA");
    let law = Statute::LicensedPress;
    assert_eq!(
        world.law_conflict(&me, law),
        Some(Provision::SpeechProtected)
    );
    assert!(world.challenge_risk(&me, law, false) >= 60);
    let britain = world.challenge_risk(&id("GBR"), law, false);
    assert!(britain < 40, "British courts have little say: {britain}");
    // The law is suddenly in force and nobody goes to court.
    let day = world.day;
    let p = world
        .strategy
        .as_mut()
        .unwrap()
        .politics
        .countries
        .get_mut(&me)
        .unwrap();
    let old = p.laws.insert(law.category(), law).unwrap();
    p.rollouts.insert(
        law.category(),
        Rollout {
            law,
            old,
            since: day,
            level: 50,
            clauses: vec![],
            until: None,
        },
    );
    let calm = p.legitimacy;
    world.advance(&content, DaySpan::new(120)).unwrap();
    let b = world.basic_law(&me).unwrap();
    assert_eq!(b.breaches.len(), 1);
    assert_eq!(b.breaches[0].article, Article::Speech);
    assert!(world.politics_of(&me).unwrap().legitimacy < calm + 3);
    world.validate(&content).unwrap();
    let text = serde_json::to_string(&world).unwrap();
    let again: World = serde_json::from_str(&text).unwrap();
    assert_eq!(again.hash(), world.hash());
}

fn order(world: &mut World, content: &Content, order: CharterOrder) -> Result<(), String> {
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let action = StrategyAction::Charter(order);
    world.issue(content, Action::Strategy { action })?;
    world.validate(content)
}
fn days(world: &mut World, content: &Content, n: u32) {
    for _ in 0..n.div_ceil(5) {
        world.advance(content, DaySpan::new(5)).unwrap();
    }
    world.validate(content).unwrap();
}
fn law_of<'a>(world: &'a mut World, country: &str) -> &'a mut BasicLaw {
    let charters = &mut world.strategy.as_mut().unwrap().charters;
    charters.countries.get_mut(&id(country)).unwrap()
}
#[test]
fn every_provision_has_a_road_or_a_reason_against_it() {
    let (_, world) = campaign("GBR");
    for country in world.countries.keys() {
        for to in Provision::ALL {
            for route in AmendRoute::ALL {
                match world.amendment_bar(country, *to, *route) {
                    Err(e) => assert!(e.ends_with('.'), "{e}"),
                    Ok(()) => {
                        let look = world.amendment_outlook(country, *to, *route);
                        assert!(!look.stages.is_empty() && (0..=100).contains(&look.chance));
                    }
                }
            }
        }
        for aim in Overhaul::ALL {
            for road in OverhaulRoad::ALL {
                let odds = world.overhaul_chance(country, *aim, *road);
                assert!((1..=95).contains(&odds));
            }
        }
    }
}
#[test]
fn an_article_passes_both_houses_and_changes_the_law() {
    let (content, mut world) = campaign("SAU");
    let me = id("SAU");
    let regular = CharterOrder::Amend {
        to: Provision::EqualityLimited,
        route: AmendRoute::Regular,
    };
    assert!(order(&mut world, &content, regular).is_err());
    let to = Article::Death
        .values()
        .find(|v| *v != world.provision(&me, Article::Death))
        .unwrap();
    let route = AmendRoute::Decree;
    order(&mut world, &content, CharterOrder::Amend { to, route }).unwrap();
    days(&mut world, &content, 20);
    assert_eq!(world.provision(&me, Article::Death), to);
    // In an elected country the houses are counted one after the other.
    let (content, mut world) = campaign("USA");
    let me = id("USA");
    let route = AmendRoute::Regular;
    let to = Provision::SpeechLimited;
    let look = world.amendment_outlook(&me, to, route);
    assert_eq!(look.stages.len(), 4, "committee, two houses and the states");
    assert!(look.chance <= 5, "{look:?}");
    order(&mut world, &content, CharterOrder::Amend { to, route }).unwrap();
    days(&mut world, &content, 600);
    assert_eq!(
        world.provision(&me, Article::Speech),
        Provision::SpeechProtected
    );
    assert!(world.basic_law(&me).unwrap().amendment.is_none());
}
#[test]
fn a_breach_can_fail_and_costs_the_government_dearly() {
    let (content, mut world) = campaign("DEU");
    let me = id("DEU");
    let before = world.politics_of(&me).unwrap().legitimacy;
    let order_breach = CharterOrder::Amend {
        to: Provision::SpeechDenied,
        route: AmendRoute::Breach,
    };
    order(&mut world, &content, order_breach).unwrap();
    days(&mut world, &content, 20);
    assert_eq!(
        world.provision(&me, Article::Speech),
        Provision::SpeechProtected
    );
    assert!(world.politics_of(&me).unwrap().legitimacy <= before - 10);
}
/// Win the decision of a prepared change and follow it to the end.
fn achieve(world: &mut World, content: &Content, aim: Overhaul, road: OverhaulRoad) {
    let me = world.player.clone();
    order(world, content, CharterOrder::Prepare { aim }).unwrap();
    // Every try starts from the same day before, so that failures leave no trace.
    let mut before = world.clone();
    for _ in 0..40 {
        *world = before.clone();
        let started = world.day;
        let plan = OverhaulPlan {
            aim,
            groundwork: 1000,
            started,
            steps: vec![OverhaulStep::Campaign],
            launched: Some(OverhaulLaunch {
                road,
                decided: started,
            }),
        };
        let politics = &mut world.strategy.as_mut().unwrap().politics;
        let p = politics.countries.get_mut(&me).unwrap();
        p.upheaval = None;
        p.cooldowns.clear();
        law_of(world, &me.0.clone()).overhaul = Some(plan);
        for k in GroupKind::ALL {
            let politics = &mut world.strategy.as_mut().unwrap().politics;
            politics.countries.get_mut(&me).unwrap().groups[*k as usize].mood = 100;
        }
        days(world, content, 5);
        let goal = aim.goal();
        let begun = world.politics_of(&me).unwrap().transition.is_some();
        let done = goal.regime.is_none() && world.overhaul_bar(&me, aim).is_err();
        if begun || done {
            days(world, content, 420);
            return;
        }
        days(&mut before, content, 1);
    }
    panic!("{aim:?} never won");
}
#[test]
fn any_country_can_gain_lose_or_obey_a_crown() {
    // A republic becomes a constitutional monarchy with a dynasty of its own.
    let (content, mut world) = campaign("CHN");
    achieve(
        &mut world,
        &content,
        Overhaul::CrownRestored,
        OverhaulRoad::Force,
    );
    let b = world.basic_law(&id("CHN")).unwrap();
    assert!(b.has(Provision::ConstitutionalCrown), "{:?}", b.provisions);
    assert!(b.crown.as_ref().is_some_and(|c| !c.heirs.is_empty()));
    assert_eq!(
        world.politics_of(&id("CHN")).unwrap().regime,
        Regime::Parliamentary
    );
    // Britain ends its monarchy and keeps its parliament.
    let (content, mut world) = campaign("GBR");
    achieve(
        &mut world,
        &content,
        Overhaul::CrownAbolished,
        OverhaulRoad::Lawful,
    );
    let b = world.basic_law(&id("GBR")).unwrap();
    assert!(b.has(Provision::Republic) && b.crown.is_none());
    assert_eq!(
        world.politics_of(&id("GBR")).unwrap().regime,
        Regime::Parliamentary
    );
}
#[test]
fn rule_by_the_crown_ends_free_elections_and_angers_the_world() {
    let (content, mut world) = campaign("RUS");
    let me = id("RUS");
    let abroad = world.strategy.as_ref().unwrap().opinion(&me, &id("DEU"));
    achieve(
        &mut world,
        &content,
        Overhaul::CrownRule,
        OverhaulRoad::Force,
    );
    assert_eq!(
        world.politics_of(&me).unwrap().regime,
        Regime::AbsoluteMonarchy
    );
    let b = world.basic_law(&me).unwrap();
    assert!(b.has(Provision::RulingCrown) && b.freedom() < 40);
    assert!(world.strategy.as_ref().unwrap().opinion(&me, &id("DEU")) < abroad);
}
#[test]
fn opening_a_closed_system_brings_rights_and_a_real_vote() {
    let (content, mut world) = campaign("SAU");
    let me = id("SAU");
    achieve(
        &mut world,
        &content,
        Overhaul::Parliament,
        OverhaulRoad::Lawful,
    );
    let p = world.politics_of(&me).unwrap();
    assert_eq!(p.regime, Regime::Parliamentary);
    assert!(p.chambers.iter().any(|c| c.kind == ChamberKind::Lower));
    let b = world.basic_law(&me).unwrap();
    assert!(
        b.has(Provision::ConstitutionalCrown),
        "the dynasty stays without its power"
    );
    assert!(b.freedom() >= 50, "{}", b.freedom());
}
#[test]
fn a_crown_passes_on_with_regents_and_disputes() {
    let (content, mut world) = campaign("SAU");
    let me = id("SAU");
    assert!(world.crown(&id("FRA")).is_none());
    let year = 2000;
    law_of(&mut world, "SAU").crown.as_mut().unwrap().heirs = vec![Heir {
        born: year - 9,
        claim: 90,
    }];
    order(&mut world, &content, CharterOrder::Abdicate).unwrap();
    let c = world.crown(&me).unwrap();
    assert!(c.regency_until.is_some() && c.heirs.is_empty() && c.born == year - 9);
    assert!(order(&mut world, &content, CharterOrder::Abdicate).is_err());
    let crown = law_of(&mut world, "SAU").crown.as_mut().unwrap();
    crown.regency_until = None;
    crown.disputed_until = Some(CampaignDay::new(29));
    days(&mut world, &content, 31);
    assert!(world.crown(&me).unwrap().disputed_until.is_none());
}
#[test]
fn a_failing_party_loses_the_help_of_the_state() {
    let (content, mut world) = campaign("RUS");
    let me = id("RUS");
    days(&mut world, &content, 31);
    world.countries.get_mut(&me).unwrap().approval = 70;
    let strong = world.sway(&me);
    world.countries.get_mut(&me).unwrap().approval = 20;
    let weak = world.sway(&me);
    assert!(strong > 60 && weak < strong / 2, "{strong} {weak}");
    let free = world.sway(&id("FIN"));
    assert!(free <= 5, "{free}");
}
#[test]
fn weak_states_carry_out_less_and_can_be_built_up() {
    let (content, mut world) = campaign("MMR");
    let me = id("MMR");
    let grip = |w: &World, c: &str| -> i32 { w.state_grip(&id(c)).iter().map(|(_, v)| v).sum() };
    assert!(grip(&world, "MMR") + 15 < grip(&world, "FIN"));
    let before = world.basic_law(&me).unwrap().capacity.officials;
    let what = StateReform::Officials;
    order(&mut world, &content, CharterOrder::Reform { what }).unwrap();
    assert!(order(&mut world, &content, CharterOrder::Reform { what }).is_err());
    days(&mut world, &content, 730);
    let after = world.basic_law(&me).unwrap().capacity.officials;
    assert!(
        (before + 40..before + 160).contains(&after),
        "{before} {after}"
    );
}
#[test]
fn a_missing_parliament_is_a_choice_and_not_a_notice() {
    let (content, mut world) = campaign("PAK");
    let me = id("PAK");
    days(&mut world, &content, 60);
    let first = world.basic_law(&me).unwrap().interim.unwrap();
    assert!(first.pressure > 0 && first.promised.is_none());
    let answer = InterimAnswer::Early;
    order(&mut world, &content, CharterOrder::Interim { answer }).unwrap();
    let answer = InterimAnswer::Delay;
    order(&mut world, &content, CharterOrder::Interim { answer }).unwrap();
    let i = world.basic_law(&me).unwrap().interim.unwrap();
    assert_eq!(i.delays, 1);
    assert!(i.promised.unwrap().units() > 700);
    let soon = CampaignDay::new(world.day.units() + 1);
    law_of(&mut world, "PAK").interim.as_mut().unwrap().promised = Some(soon);
    days(&mut world, &content, 500);
    let p = world.politics_of(&me).unwrap();
    assert!(p.regime.competitive(), "{:?} {:?}", p.regime, p.transition);
    assert!(world.basic_law(&me).unwrap().interim.is_none());
    assert!(world.basic_law(&id("GBR")).unwrap().interim.is_none());
}

#[test]
fn an_old_democracy_closes_only_after_long_preparation_and_in_a_crisis() {
    let aims = [
        ("DEU", Overhaul::FirmHand),
        ("GBR", Overhaul::CrownRule),
        ("USA", Overhaul::StrongRule),
    ];
    for (country, aim) in aims {
        let (_, mut world) = campaign(country);
        let me = id(country);
        let best = |w: &World| {
            let roads = OverhaulRoad::ALL.iter();
            roads
                .map(|r| w.overhaul_chance(&me, aim, *r))
                .max()
                .unwrap()
        };
        assert_eq!(best(&world), 1, "{country} is safe on the first day");
        let started = world.day;
        let b = law_of(&mut world, country);
        b.capacity.courts = 200;
        b.overhaul = Some(OverhaulPlan {
            aim,
            groundwork: 1000,
            started,
            steps: OverhaulStep::ALL.to_vec(),
            launched: None,
        });
        assert!(
            best(&world) <= 10,
            "{country} in quiet times: {}",
            best(&world)
        );
        let politics = &mut world.strategy.as_mut().unwrap().politics;
        let p = politics.countries.get_mut(&me).unwrap();
        (p.legitimacy, p.unrest) = (10, 85);
        p.groups[GroupKind::Security as usize].mood = 90;
        let odds = best(&world);
        let why = world.overhaul_odds(&me, aim, OverhaulRoad::Force);
        assert!(
            (5..=55).contains(&odds),
            "{country} in a crisis: {odds} {why:?}"
        );
    }
}

fn plan(world: &mut World, country: &str, aim: Overhaul, groundwork: i32) {
    let started = world.day;
    law_of(world, country).overhaul = Some(OverhaulPlan {
        aim,
        groundwork,
        started,
        steps: OverhaulStep::ALL.to_vec(),
        launched: None,
    });
}
/// Laws that bind people meet both the constitution and what people are used to.
#[test]
fn a_free_country_rules_out_forced_work() {
    let (_, world) = campaign("DEU");
    let conflict = |law| world.law_conflict(&id("DEU"), law);
    assert_eq!(
        conflict(Statute::PrisonLabour),
        Some(Provision::TrialProtected)
    );
    assert_eq!(
        conflict(Statute::Serfdom),
        Some(Provision::EqualityProtected)
    );
    assert_eq!(conflict(Statute::FreeLabour), None);
    let dislike = |country: &str| {
        let view = world.law_view(&id(country), GroupKind::Civic, Statute::NoDeparture);
        view.iter()
            .find(|(why, _)| why == "Political culture")
            .map_or(0, |(_, v)| *v)
    };
    assert!(dislike("DEU") < dislike("RUS"), "habit of liberty counts");
}
/// Ending a monarchy is a contest wherever people are attached to the crown.
#[test]
fn monarchists_make_a_republic_a_contest() {
    let aim = Overhaul::CrownAbolished;
    let (_, mut world) = campaign("GBR");
    plan(&mut world, "GBR", aim, 1000);
    let chance = |w: &World| w.overhaul_chance(&id("GBR"), aim, OverhaulRoad::Lawful);
    let odds = chance(&world);
    assert!((25..=70).contains(&odds), "GBR: {odds}");
    let named = |w: &World, label: &str| {
        w.overhaul_odds(&id("GBR"), aim, OverhaulRoad::Lawful)
            .iter()
            .any(|(l, v)| l == label && *v < 0)
    };
    assert!(named(&world, "Attachment to the monarchy"));
    assert!(named(&world, "Campaign for the monarchy"));
    law_of(&mut world, "GBR").culture.values[CultureAxis::Crown as usize] = 200;
    assert!(chance(&world) >= odds + 20);
    assert!(!named(&world, "Attachment to the monarchy"));
}
/// Freedoms granted one by one make a change of system thinkable in a closed state.
#[test]
fn gradual_reform_opens_the_way_out_of_a_closed_system() {
    for country in ["CHN", "SAU"] {
        let aim = Overhaul::Parliament;
        let (_, mut world) = campaign(country);
        let me = id(country);
        let pace = |w: &World| -> i32 { w.overhaul_pace(&me, aim).iter().map(|(_, v)| v).sum() };
        let before = (pace(&world), world.overhaul_backing(&me, aim));
        assert!(before.0 <= 0, "{country} does not drift into it");
        let (granted, first) = world.freedoms_granted(&me);
        assert_eq!(granted, first, "{country}");
        let b = law_of(&mut world, country);
        for x in [
            Provision::SpeechLimited,
            Provision::AssemblyLimited,
            Provision::BeliefLimited,
            Provision::EqualityLimited,
            Provision::TrialLimited,
            Provision::PrivacyLimited,
        ] {
            b.provisions.insert(x.article(), x);
        }
        let p = world.strategy.as_mut().unwrap();
        let p = p.politics.countries.get_mut(&me).unwrap();
        for law in [
            Statute::LicensedPress,
            Statute::LimitedReview,
            Statute::NationalPolice,
            Statute::ElectedCouncils,
        ] {
            p.laws.insert(law.category(), law);
        }
        assert!(world.freedoms_granted(&me).0 >= granted + 6, "{country}");
        assert!(pace(&world) > before.0, "{country}");
        assert!(
            world.overhaul_backing(&me, aim) >= before.1 + 100,
            "{country}"
        );
    }
}
/// Whoever rises against a reform keeps the old system and ends the plan.
#[test]
fn an_uprising_against_reform_does_not_carry_it_out() {
    let (_, mut world) = campaign("SAU");
    let me = id("SAU");
    let aim = Overhaul::Parliament;
    let day = world.day;
    let rise = |world: &mut World| {
        let p = world.strategy.as_mut().unwrap();
        let p = p.politics.countries.get_mut(&me).unwrap();
        p.upheaval = Some(Upheaval {
            kind: UpheavalKind::Revolution,
            leader: GroupKind::Business,
            started: day,
            deadline: CampaignDay::new(day.units() + 60),
            answers: vec![],
        });
        world.upheaval_target(&me)
    };
    assert_eq!(rise(&mut world), Some(Regime::Presidential));
    plan(&mut world, "SAU", aim, 200);
    assert!(world.overhaul_view(&id("SAU"), GroupKind::Business, aim) < 0);
    assert_eq!(rise(&mut world), None);
    // The same crowd, once it wants more of the reform, brings what was prepared.
    law_of(&mut world, "SAU").culture.values[CultureAxis::Authority as usize] = 0;
    law_of(&mut world, "SAU").culture.values[CultureAxis::Elections as usize] = 1000;
    law_of(&mut world, "SAU").culture.values[CultureAxis::Liberty as usize] = 1000;
    assert!(world.overhaul_view(&id("SAU"), GroupKind::Business, aim) >= 0);
    assert_eq!(rise(&mut world), Some(Regime::Parliamentary));
}
