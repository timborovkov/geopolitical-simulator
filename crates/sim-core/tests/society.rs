//! Social groups, interest-group demands, agitators and the stages of a movement.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), seed).unwrap();
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn polity<'a>(world: &'a mut World, code: &str) -> &'a mut Polity {
    state(world).politics.countries.get_mut(&id(code)).unwrap()
}
fn mine(world: &World) -> &Polity {
    world.politics_of(&world.player).unwrap()
}
fn action(order: &SocietyOrder) -> StrategyAction {
    StrategyAction::Politics(PoliticsOrder::Society(order.clone()))
}
fn issue(world: &mut World, content: &Content, order: SocietyOrder) -> Result<(), String> {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    world.issue(
        content,
        Action::Strategy {
            action: action(&order),
        },
    )
}
fn ok(world: &mut World, content: &Content, order: SocietyOrder) -> Quote {
    let me = world.player.clone();
    let quote = world
        .strategy_quote(content, &me, &action(&order))
        .unwrap_or_else(|e| panic!("{order:?}: {e}"));
    assert!(!quote.lines.is_empty(), "{order:?} explains itself");
    issue(world, content, order).unwrap();
    world.validate(content).unwrap();
    quote
}
fn no(world: &mut World, content: &Content, order: SocietyOrder, reason: &str) {
    let error = issue(world, content, order).unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
}
fn days(world: &mut World, content: &Content, n: u32) {
    for _ in 0..n {
        world.advance(content, DaySpan::new(1)).unwrap();
        if world.day.units().is_multiple_of(15) {
            world.validate(content).unwrap();
        }
    }
}
fn agitator(world: &mut World, code: &str, quality: AgitatorTrait) -> u64 {
    let day = world.day;
    let serial = state(world).next_id;
    state(world).next_id += 1;
    polity(world, code).society.agitators.push(Agitator {
        id: serial,
        name: format!("Test Speaker {serial}"),
        calling: AgitatorCalling::Journalist,
        quality,
        cause: Cause::Freedoms,
        base: SocialGroup::Professionals,
        popularity: 30,
        place: Place::Home,
        since: day,
        retires: CampaignDay::new(day.units() + 3000),
        movement: None,
        backer: None,
        backed_until: None,
        exposed: false,
        protected: false,
        next_approach: day,
        mentor: None,
    });
    serial
}
fn person(world: &World, code: &str, agitator: u64) -> Agitator {
    world
        .agitators_of(&id(code))
        .iter()
        .find(|a| a.id == agitator)
        .unwrap()
        .clone()
}
fn approach(home: &str, agitator: u64, approach: Approach) -> SocietyOrder {
    SocietyOrder::Approach {
        home: id(home),
        agitator,
        approach,
    }
}
fn movement(world: &mut World, code: &str, law: Statute) -> u64 {
    let day = world.day;
    let serial = state(world).next_id;
    state(world).next_id += 1;
    polity(world, code).movements.push(PopularMovement {
        id: serial,
        law,
        defending: false,
        leader: GroupKind::Labour,
        support: 40,
        radicalism: 70,
        started: day,
        talks_until: None,
        next_answer: day,
    });
    serial
}
fn life(world: &mut World, code: &str, movement: u64, law: Statute, step: MovementStep) {
    let since = world.day;
    polity(world, code).society.lives.push(MovementLife {
        movement,
        law,
        step,
        since,
        counter: 0,
        settled: vec![],
    });
}

#[test]
fn every_society_opens_whole_and_leaves_clout_alone() {
    let (content, world) = campaign("GBR", 1);
    for (code, p) in &world.strategy.as_ref().unwrap().politics.countries {
        let s = &p.society;
        assert_eq!(
            s.strata[..STRATA].iter().map(|s| s.share).sum::<i32>(),
            WHOLE,
            "{code:?}"
        );
        let laws: Vec<Statute> = p.statutes().collect();
        assert_eq!(s.strengths(&laws).iter().sum::<i32>(), 100);
        for kind in SocialGroup::ALL {
            let living = world.living_reasons(&content, code, *kind);
            let heading: i32 = living.iter().map(|r| r.1).sum();
            let now = s.stratum(*kind).living;
            assert!((heading - now).abs() <= 6, "{code:?} {kind:?} {living:?}");
            assert_eq!(world.social_backing(code, *kind).iter().sum::<i32>(), 100);
        }
        let names: std::collections::BTreeSet<_> = s.rivals.iter().map(|r| &r.name).collect();
        assert_eq!(names.len(), GroupKind::ALL.len(), "{code:?}");
        for kind in GroupKind::ALL {
            assert!(!world.group_followers(code, *kind).is_empty(), "{code:?}");
        }
    }
}
#[test]
fn hardship_makes_radicals_and_relief_makes_loyalists() {
    let (content, mut world) = campaign("GBR", 3);
    let me = world.player.clone();
    let before = mine(&world).society.stratum(SocialGroup::Pensioners).living;
    let welfare = world.countries[&me].welfare;
    world.countries.get_mut(&me).unwrap().welfare = welfare - 4;
    let worse: i32 = world
        .living_reasons(&content, &me, SocialGroup::Pensioners)
        .iter()
        .map(|r| r.1)
        .sum();
    assert!(worse < before, "{worse} against {before}");
    let temper = |world: &World| -> i32 {
        world
            .temper_reasons(&id("GBR"), SocialGroup::Pensioners)
            .iter()
            .map(|r| r.1)
            .sum()
    };
    let calm = temper(&world);
    polity(&mut world, "GBR").society.strata[SocialGroup::Pensioners as usize].living -= 15;
    assert!(temper(&world) < calm - 10);
}
#[test]
fn closed_and_open_systems_offer_different_answers() {
    let (content, mut world) = campaign("GBR", 4);
    let a = agitator(&mut world, "GBR", AgitatorTrait::Conciliator);
    no(
        &mut world,
        &content,
        approach("GBR", a, Approach::Exile),
        "cannot banish",
    );
    let open = ok(&mut world, &content, approach("GBR", a, Approach::Arrest));
    let Place::Prison { until } = person(&world, "GBR", a).place else {
        panic!("not arrested");
    };
    let open_days = until.units() - world.day.units();
    ok(&mut world, &content, approach("GBR", a, Approach::Release));
    assert!(person(&world, "GBR", a).at_home());

    let (content, mut world) = campaign("CHN", 4);
    let a = agitator(&mut world, "CHN", AgitatorTrait::Conciliator);
    no(
        &mut world,
        &content,
        approach("CHN", a, Approach::Debate),
        "Nobody debates",
    );
    let closed = ok(&mut world, &content, approach("CHN", a, Approach::Arrest));
    let Place::Prison { until } = person(&world, "CHN", a).place else {
        panic!("not arrested");
    };
    assert!(until.units() - world.day.units() > 3 * open_days);
    assert_ne!(open.lines, closed.lines);
}
#[test]
fn every_approach_applies_and_validates() {
    for player in ["FRA", "IRN"] {
        let (content, world) = campaign(player, 5);
        for approach_kind in [
            Approach::Meet,
            Approach::CoOpt,
            Approach::Debate,
            Approach::Protect,
            Approach::Discredit,
            Approach::Arrest,
            Approach::Exile,
        ] {
            for quality in [AgitatorTrait::Ambitious, AgitatorTrait::Incorruptible] {
                let mut world = world.clone();
                let a = agitator(&mut world, player, quality);
                let home = person(&world, player, a);
                let me = world.player.clone();
                if !world.approaches(&me, &me, &home).contains(&approach_kind) {
                    continue;
                }
                let odds = world.approach_odds(&me, &me, &home, approach_kind);
                assert!((5..=100).contains(&odds));
                ok(&mut world, &content, approach(player, a, approach_kind));
                days(&mut world, &content, 50);
            }
        }
    }
}
#[test]
fn exiles_find_a_host_and_can_be_sheltered_funded_and_handed_over() {
    let (content, mut world) = campaign("USA", 6);
    let a = agitator(&mut world, "IRN", AgitatorTrait::Showman);
    no(
        &mut world,
        &content,
        approach("IRN", a, Approach::Fund),
        "network",
    );
    let until = CampaignDay::new(world.day.units() + 45);
    polity(&mut world, "IRN").society.agitators[0].place = Place::Transit { until };
    // The answer is a matter of odds, so try until they accept.
    for _ in 0..40 {
        if person(&world, "IRN", a).host() == Some(&id("USA")) {
            break;
        }
        ok(&mut world, &content, approach("IRN", a, Approach::Shelter));
        polity(&mut world, "IRN").society.agitators[0].quality = AgitatorTrait::Strategist;
        if person(&world, "IRN", a).host().is_none() {
            days(&mut world, &content, 1);
        }
    }
    assert_eq!(person(&world, "IRN", a).host(), Some(&id("USA")));
    // A guest can be paid without a network.
    days(&mut world, &content, 10);
    ok(&mut world, &content, approach("IRN", a, Approach::Fund));
    polity(&mut world, "IRN").society.agitators[0].next_approach = world.day;
    let opinion = world
        .strategy
        .as_ref()
        .unwrap()
        .opinion(&id("USA"), &id("IRN"));
    ok(&mut world, &content, approach("IRN", a, Approach::HandOver));
    assert!(matches!(
        person(&world, "IRN", a).place,
        Place::Prison { .. }
    ));
    assert!(
        world
            .strategy
            .as_ref()
            .unwrap()
            .opinion(&id("USA"), &id("IRN"))
            > opinion
    );

    // Left alone, an exile still lands somewhere.
    let (content, mut world) = campaign("USA", 7);
    let a = agitator(&mut world, "CHN", AgitatorTrait::Strategist);
    polity(&mut world, "CHN").society.agitators[0].place = Place::Transit { until };
    days(&mut world, &content, 80);
    let place = person(&world, "CHN", a).place;
    assert!(matches!(place, Place::Abroad { .. }), "{place:?}");
}
#[test]
fn a_new_order_opens_the_prisons() {
    let (content, mut world) = campaign("GBR", 8);
    let a = agitator(&mut world, "IRN", AgitatorTrait::Incendiary);
    let until = CampaignDay::new(world.day.units() + 900);
    let society = &mut polity(&mut world, "IRN").society;
    society.agitators[0].place = Place::Prison { until };
    // As if the country had been under another system until now.
    society.regime = Regime::Personalist;
    days(&mut world, &content, 32);
    assert!(person(&world, "IRN", a).at_home());
}
#[test]
fn movements_climb_from_petition_to_general_strike_or_go_underground() {
    let (content, mut world) = campaign("GBR", 9);
    let m = movement(&mut world, "GBR", Statute::BoardSeats);
    let mut seen = vec![];
    for _ in 0..14 {
        // Hold the anger steady; only the stages move.
        for x in &mut polity(&mut world, "GBR").movements {
            if x.id == m {
                (x.support, x.radicalism) = (45, 80);
            }
        }
        days(&mut world, &content, 30);
        let step = world.movement_step(&id("GBR"), m);
        if seen.last() != Some(&step) {
            seen.push(step);
        }
    }
    use MovementStep::*;
    assert_eq!(seen[..4], [Petition, Organising, Marches, GeneralStrike]);
    assert!(seen.len() > 4, "a general strike does not last: {seen:?}");

    let (content, mut world) = campaign("CHN", 9);
    let m = movement(&mut world, "CHN", Statute::FreeUnions);
    life(&mut world, "CHN", m, Statute::FreeUnions, Marches);
    let action = Action::Strategy {
        action: StrategyAction::Politics(PoliticsOrder::Repress { movement: m }),
    };
    world.issue(&content, action).unwrap();
    assert_eq!(world.movement_step(&id("CHN"), m), Underground);
    world.validate(&content).unwrap();
}
#[test]
fn movements_take_smaller_answers_once() {
    let (content, mut world) = campaign("FRA", 10);
    let m = movement(&mut world, "FRA", Statute::BoardSeats);
    life(
        &mut world,
        "FRA",
        m,
        Statute::BoardSeats,
        MovementStep::Marches,
    );
    let settle = |ask| SocietyOrder::Settle { movement: m, ask };
    no(
        &mut world,
        &content,
        settle(MovementAsk::Amnesty),
        "None of its",
    );
    let a = agitator(&mut world, "FRA", AgitatorTrait::Strategist);
    let until = CampaignDay::new(world.day.units() + 100);
    let leader = &mut polity(&mut world, "FRA").society.agitators[0];
    leader.movement = Some(m);
    leader.place = Place::Prison { until };
    for ask in MovementAsk::ALL {
        ok(&mut world, &content, settle(*ask));
        no(&mut world, &content, settle(*ask), "already");
    }
    assert!(person(&world, "FRA", a).at_home());
    let heat = mine(&world).movements[0].radicalism;
    assert_eq!(heat, 70 - 12 - 15 - 8);
    ok(&mut world, &content, SocietyOrder::Rally { movement: m });
    assert_eq!(mine(&world).society.life(m).unwrap().counter, 20);
    no(
        &mut world,
        &content,
        SocietyOrder::Rally { movement: m },
        "again",
    );
}
#[test]
fn demands_can_be_met_promised_refused_or_forgotten() {
    let (content, world) = campaign("DEU", 11);
    let demand = |world: &World, kind| GroupDemand {
        group: GroupKind::Farmers,
        kind,
        since: world.day,
        deadline: CampaignDay::new(world.day.units() + GROUP_DEMAND_DAYS),
        promised: false,
    };
    let answer = |answer| SocietyOrder::Demand { answer };
    let mood = |w: &World| mine(w).group(GroupKind::Farmers).mood;

    let mut paid = world.clone();
    no(&mut paid, &content, answer(DemandAnswer::Refuse), "waiting");
    polity(&mut paid, "DEU").society.demand = Some(demand(&world, DemandKind::Funds));
    let before = mood(&paid);
    no(&mut paid, &content, answer(DemandAnswer::Promise), "money");
    ok(&mut paid, &content, answer(DemandAnswer::Grant));
    assert!(mood(&paid) > before && mine(&paid).society.demand.is_none());

    let law = DemandKind::Law(Statute::ProtectedMarkets);
    let mut promised = world.clone();
    polity(&mut promised, "DEU").society.demand = Some(demand(&world, law));
    no(
        &mut promised,
        &content,
        answer(DemandAnswer::Grant),
        "Money will not do",
    );
    ok(&mut promised, &content, answer(DemandAnswer::Promise));
    no(
        &mut promised,
        &content,
        answer(DemandAnswer::Promise),
        "already",
    );
    days(&mut promised, &content, GROUP_DEMAND_DAYS + 130);
    assert!(
        mine(&promised)
            .memories
            .iter()
            .any(|m| m.reason == "A broken promise" && m.amount == -14)
    );

    let mut refused = world.clone();
    polity(&mut refused, "DEU").society.demand = Some(demand(&world, law));
    let before = mood(&refused);
    ok(&mut refused, &content, answer(DemandAnswer::Refuse));
    assert!(mood(&refused) < before);
}
#[test]
fn a_backed_challenger_takes_the_chair() {
    let (content, mut world) = campaign("BRA", 12);
    let rival = &mut polity(&mut world, "BRA").society.rivals[GroupKind::Labour as usize];
    rival.strength = 80;
    let name = rival.name.clone();
    let back = SocietyOrder::BackRival {
        group: GroupKind::Labour,
    };
    ok(&mut world, &content, back.clone());
    assert_eq!(mine(&world).group(GroupKind::Labour).leader.name, name);
    assert_ne!(
        mine(&world).society.rivals[GroupKind::Labour as usize].name,
        name
    );
    no(&mut world, &content, back, "Try again");
}
#[test]
fn society_moves_on_survives_a_save_and_repeats_exactly() {
    let (content, mut world) = campaign("FRA", 13);
    days(&mut world, &content, 600);
    let politics = &world.strategy.as_ref().unwrap().politics;
    let voices: usize = politics
        .countries
        .values()
        .map(|p| p.society.agitators.len())
        .sum();
    let causes: usize = politics
        .countries
        .values()
        .map(|p| p.society.currents.len() + p.society.rested.len())
        .sum();
    assert!(voices >= 3, "{voices} agitators");
    assert!(causes >= 3, "{causes} causes");
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut loaded = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(loaded.hash(), world.hash());
    days(&mut world, &content, 60);
    days(&mut loaded, &content, 60);
    assert_eq!(loaded.hash(), world.hash());

    let (_, mut again) = campaign("FRA", 13);
    days(&mut again, &content, 660);
    assert_eq!(again.hash(), world.hash());
}
#[test]
fn broken_records_are_refused() {
    let (content, world) = campaign("GBR", 14);
    let broken: [fn(&mut Society); 5] = [
        |s| s.strata[0].share += 1,
        |s| s.strata[3].radical = 101,
        |s| s.rivals[0].name.clear(),
        |s| s.base.clear(),
        |s| {
            s.strata.pop();
        },
    ];
    for break_it in broken {
        let mut world = world.clone();
        break_it(&mut polity(&mut world, "GBR").society);
        assert!(world.validate(&content).is_err());
    }
    let mut world = world.clone();
    let a = agitator(&mut world, "GBR", AgitatorTrait::Showman);
    let since = world.day;
    polity(&mut world, "GBR").society.agitators[0].place = Place::Abroad {
        host: id("GBR"),
        since,
    };
    assert!(world.validate(&content).is_err(), "{a}");
}
#[test]
fn nobody_in_public_life_shares_a_name() {
    let (content, mut world) = campaign("IRN", 15);
    let check = |world: &World| {
        for (code, p) in &world.strategy.as_ref().unwrap().politics.countries {
            let names: Vec<&str> = p
                .groups
                .iter()
                .map(|g| g.leader.name.as_str())
                .chain(p.society.rivals.iter().map(|r| r.name.as_str()))
                .chain(p.society.agitators.iter().map(|a| a.name.as_str()))
                .collect();
            let unique: std::collections::BTreeSet<_> = names.iter().collect();
            assert_eq!(unique.len(), names.len(), "{code:?}: {names:?}");
        }
    };
    check(&world);
    for month in 0..20_usize {
        // Force more turnover than any real campaign sees.
        for p in state(&mut world).politics.countries.values_mut() {
            p.society.rivals[month % 8].strength = if month % 2 == 0 { 0 } else { 100 };
            p.groups[(month + 3) % 8].leader.since = CampaignDay::new(0);
        }
        days(&mut world, &content, 30);
        check(&world);
    }
}
#[test]
fn groups_back_whichever_parties_exist() {
    let (_, mut world) = campaign("GBR", 4);
    let me = id("GBR");
    let backs = |w: &World| w.group_party(&me, GroupKind::Labour).map(|x| x.id.clone());
    let labour = world.player_country().ruling_party.clone();
    assert_eq!(backs(&world), Some(labour.clone()));

    // A breakaway speaks for the same people, but only wins them once they are angry.
    let p = polity(&mut world, "GBR");
    let mut rebels = p.party(&labour).unwrap().clone();
    rebels.id = PartyId("GBR:rebels".into());
    rebels.name = "Rebels".into();
    rebels.support = 150;
    p.parties.push(rebels.clone());
    p.groups[GroupKind::Labour as usize].mood = 60;
    assert_eq!(backs(&world), Some(labour.clone()));
    let score = |w: &World| -> i32 {
        w.support_reasons(&me, &labour)
            .iter()
            .filter(|(name, _)| name == "Interest groups")
            .map(|(_, v)| v)
            .sum()
    };
    let before = score(&world);
    polity(&mut world, "GBR").groups[GroupKind::Labour as usize].mood = 5;
    assert_eq!(backs(&world), Some(rebels.id.clone()));
    assert!(score(&world) < before);

    // When it dissolves they choose again, and with nobody left they back nobody.
    polity(&mut world, "GBR")
        .parties
        .retain(|x| x.id != rebels.id);
    assert_eq!(backs(&world), Some(labour));
    for x in &mut polity(&mut world, "GBR").parties {
        x.speaks_for.retain(|g| *g != GroupKind::Labour);
    }
    assert_eq!(backs(&world), None);
    let (_, closed) = campaign("CHN", 4);
    assert!(closed.group_party(&id("CHN"), GroupKind::Labour).is_none());
}

#[test]
fn nobody_campaigns_for_less_freedom_in_a_healthy_democracy() {
    let (_, mut world) = campaign("USA", 3);
    polity(&mut world, "USA").legitimacy = 60;
    let backward = |law: &Statute| {
        law.repressive() || matches!(law, Statute::LicensedPress | Statute::CentralRule)
    };
    for kind in GroupKind::ALL {
        let wants = world.group_wants(&id("USA"), *kind);
        assert!(!wants.iter().any(backward), "{kind:?} wants {wants:?}");
    }
    // The conservatives next door to a clerical state still do.
    assert!(GroupKind::ALL.iter().any(|kind| {
        ["IRN", "SAU", "CHN", "PRK"]
            .iter()
            .any(|c| world.group_wants(&id(c), *kind).iter().any(backward))
    }));
}
