//! Parties, chambers, campaigns, elections and their closed-system counterparts.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), seed).unwrap();
    (content, world)
}

#[test]
fn every_country_opens_with_its_own_kind_of_assembly() {
    let (content, world) = campaign("GBR", 1);
    for d in &content.countries {
        let p = world.politics_of(&d.id).unwrap();
        for c in &p.chambers {
            assert_eq!(c.benches.iter().map(|b| b.seats).sum::<i32>(), c.seats);
            for b in &c.benches {
                assert!(!world.party_name(&content, &d.id, &b.party).is_empty());
                let v = world.party_stance(&d.id, &b.party, Statute::GreenTransition);
                assert!((-100..=100).contains(&v));
            }
        }
        if d.regime.competitive() {
            assert_eq!(p.chambers[0].kind, ChamberKind::Lower);
            let ruling: i32 = d.coalition.iter().map(|x| p.chambers[0].seats_of(x)).sum();
            assert!(ruling > 0, "{}", d.name);
        }
    }
    let of = |code: &str| &world.politics_of(&id(code)).unwrap().chambers;
    assert_eq!(of("GBR")[0].seats, 659);
    assert_eq!(of("SAU")[0].power, ChamberPower::Advisory);
    assert!(of("MMR").is_empty());
}

fn polity(world: &mut World) -> &mut Polity {
    let me = world.player.clone();
    let politics = &mut world.strategy.as_mut().unwrap().politics;
    politics.countries.get_mut(&me).unwrap()
}
fn mine(world: &World) -> &Polity {
    world.politics_of(&world.player).unwrap()
}
fn own(world: &World) -> &Party {
    world.own_party(&world.player).unwrap()
}
fn own_mut(world: &mut World) -> &mut Party {
    let party = world.player_country().ruling_party.clone();
    polity(world)
        .parties
        .iter_mut()
        .find(|x| x.id == party)
        .unwrap()
}
fn issue(world: &mut World, content: &Content, order: PartyOrder) -> Result<(), String> {
    let action = StrategyAction::Politics(PoliticsOrder::Party(order));
    world.issue(content, Action::Strategy { action })
}
/// Give an order and check that it charges what it quoted and leaves a valid world.
fn ok(world: &mut World, content: &Content, order: PartyOrder) -> Quote {
    let me = world.player.clone();
    let influence = |w: &World| w.strategy.as_ref().unwrap().nations[&me].influence;
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let action = StrategyAction::Politics(PoliticsOrder::Party(order.clone()));
    let quote = world
        .strategy_quote(content, &me, &action)
        .unwrap_or_else(|e| panic!("{order:?}: {e}"));
    assert!(!quote.lines.is_empty(), "{order:?} explains itself");
    issue(world, content, order.clone()).unwrap();
    assert_eq!(
        INFLUENCE_CAP - influence(world),
        quote.influence * 100,
        "{order:?}"
    );
    world.validate(content).unwrap();
    quote
}
fn no(world: &mut World, content: &Content, order: PartyOrder, reason: &str) {
    let before = world.hash();
    let error = issue(world, content, order).unwrap_err();
    assert!(error.contains(reason), "{error:?} lacks {reason:?}");
    assert_eq!(world.hash(), before, "a refused order changes nothing");
}
fn days(world: &mut World, content: &Content, n: u32) {
    for _ in 0..n {
        world.advance(content, DaySpan::new(1)).unwrap();
        if world.day.units().is_multiple_of(10) {
            world.validate(content).unwrap();
        }
    }
}
/// Bring the deciding vote to a given number of days from now.
fn vote_in(world: &mut World, content: &Content, n: u32) {
    let me = world.player.clone();
    let day = CampaignDay::new(world.day.units() + n);
    world.countries.get_mut(&me).unwrap().next_election = Some(day);
    days(world, content, 1);
}
fn deciding(world: &World) -> &ElectionResult {
    let office = world.deciding_office(&world.player).unwrap();
    mine(world)
        .elections
        .results
        .iter()
        .rfind(|r| r.office == office)
        .unwrap()
}

#[test]
fn a_campaign_uses_every_tool_and_ends_in_a_count() {
    let (content, mut world) = campaign("GBR", 3);
    no(
        &mut world,
        &content,
        PartyOrder::Tour { region: 0 },
        "Campaigns open",
    );
    vote_in(&mut world, &content, 50);
    assert!(mine(&world).elections.campaign.is_some());
    let party = own(&world).id.clone();
    let funds = own(&world).funds;
    ok(
        &mut world,
        &content,
        PartyOrder::Message {
            issue: Issue::Services,
            tone: Tone::Attack,
        },
    );
    let before = world.regional_lead(&id("GBR"), &party, 1);
    ok(&mut world, &content, PartyOrder::Tour { region: 1 });
    ok(&mut world, &content, PartyOrder::Adverts { region: 1 });
    assert_eq!(own(&world).funds, funds - ADVERT_FUNDS);
    assert!(world.regional_lead(&id("GBR"), &party, 1) > before);
    no(
        &mut world,
        &content,
        PartyOrder::Tour { region: 2 },
        "on the road",
    );
    no(
        &mut world,
        &content,
        PartyOrder::Tour { region: 99 },
        "No such region",
    );
    let law = own(&world).factions[0].wants;
    ok(&mut world, &content, PartyOrder::Pledge { law });
    no(
        &mut world,
        &content,
        PartyOrder::Pledge { law },
        "already made",
    );
    ok(&mut world, &content, PartyOrder::Observers);
    days(&mut world, &content, 20);
    ok(
        &mut world,
        &content,
        PartyOrder::Debate {
            stance: DebateStance::Steady,
        },
    );
    no(
        &mut world,
        &content,
        PartyOrder::Debate {
            stance: DebateStance::Bold,
        },
        "has been held",
    );
    assert!(mine(&world).elections.polls.len() >= 3);
    days(&mut world, &content, 30);
    let r = deciding(&world);
    assert_eq!(r.after.iter().map(|b| b.seats).sum::<i32>(), 659);
    assert!(r.trusted && (18..=97).contains(&r.turnout));
    assert!(!r.exit_poll.is_empty());
    assert_eq!(r.regions.len(), world.vote_regions(&id("GBR")).len());
    assert!(mine(&world).elections.campaign.is_none());
    let next = world.player_country().next_election.unwrap();
    assert!(next.units() > world.day.units() + 365);
}

#[test]
fn a_beaten_government_hands_over_and_the_campaign_goes_on() {
    let (content, mut world) = campaign("GBR", 4);
    let old = own(&world).id.clone();
    {
        let p = polity(&mut world);
        for x in &mut p.parties {
            let v = if x.id == old { 90 } else { 330 };
            (x.support, x.base) = (v, v);
        }
    }
    vote_in(&mut world, &content, 3);
    let influence = world.strategy.as_ref().unwrap().nations[&id("GBR")].influence;
    days(&mut world, &content, 60);
    let c = world.player_country();
    assert_ne!(c.ruling_party, old);
    assert!(c.coalition.contains(&c.ruling_party));
    assert!(mine(&world).elections.in_power_since > CampaignDay::new(0));
    let _ = influence;
    // Its promises are now the player's obligations.
    assert!(own(&world).pledges.iter().all(|g| g.due.is_some()));
    world.validate(&content).unwrap();
    days(&mut world, &content, 30);
}

#[test]
fn nobody_wins_and_the_player_builds_a_coalition() {
    let (content, mut world) = campaign("DEU", 6);
    let lead = own(&world).id.clone();
    for x in &mut polity(&mut world).parties {
        let v = if x.id == lead { 330 } else { 200 };
        (x.support, x.base) = (v, v);
    }
    // The old partners go their own way, so nobody starts with a majority.
    world.countries.get_mut(&id("DEU")).unwrap().coalition = vec![lead.clone()];
    vote_in(&mut world, &content, 2);
    days(&mut world, &content, 2);
    let f = mine(&world)
        .elections
        .formation
        .clone()
        .expect("a hung house");
    assert_eq!(f.lead, lead);
    let partners: Vec<PartyId> = mine(&world)
        .parties
        .iter()
        .map(|x| x.id.clone())
        .filter(|x| *x != lead)
        .collect();
    for party in partners {
        if mine(&world)
            .elections
            .formation
            .as_ref()
            .is_some_and(|f| !f.settled)
        {
            ok(&mut world, &content, PartyOrder::Approach { party });
        }
    }
    let settled = mine(&world).elections.formation.as_ref().unwrap().settled;
    if !settled {
        ok(&mut world, &content, PartyOrder::Settle);
    }
    days(&mut world, &content, 1);
    assert!(mine(&world).elections.formation.is_none());
    let coalition = world.player_country().coalition.clone();
    assert_eq!(coalition[0], lead);
    assert_eq!(world.has_majority(&id("DEU"), &coalition), settled);
}

#[test]
fn a_stolen_election_can_come_back() {
    let (content, mut exposed) = campaign("RUS", 1);
    let mut found = false;
    for seed in 1..12 {
        let (_, mut world) = campaign("RUS", seed);
        vote_in(&mut world, &content, 5);
        let clean = world.national_lead(&id("RUS"));
        for method in FraudMethod::ALL {
            let quote = ok(&mut world, &content, PartyOrder::Rig { method: *method });
            assert!(quote.lines.iter().any(|l| l.contains("chance of exposure")));
        }
        let _ = clean;
        days(&mut world, &content, 6);
        assert!(!deciding(&world).trusted);
        if mine(&world).elections.dispute.is_some() {
            exposed = world;
            found = true;
            break;
        }
    }
    assert!(found, "falsifying everything is usually noticed");
    let me = id("RUS");
    assert!(exposed.infamy(&me) > 0);
    let odds = exposed.court_odds(&me);
    ok(
        &mut exposed,
        &content,
        PartyOrder::AnswerDispute {
            answer: DisputeAnswer::Defy,
        },
    );
    assert!(exposed.court_odds(&me) > odds);
    ok(
        &mut exposed,
        &content,
        PartyOrder::AnswerDispute {
            answer: DisputeAnswer::Rerun,
        },
    );
    let next = exposed.player_country().next_election.unwrap();
    assert!(next.units() <= exposed.day.units() + SNAP_DAYS);
    days(&mut exposed, &content, 5);
}

#[test]
fn my_party_has_wings_a_chair_and_a_memory() {
    let (content, mut world) = campaign("FRA", 2);
    let wing = Wing::Reform;
    let mood = own(&world).faction(wing).mood;
    ok(&mut world, &content, PartyOrder::Heed { wing });
    assert!(own(&world).faction(wing).mood > mood);
    no(
        &mut world,
        &content,
        PartyOrder::Heed { wing },
        "One concession",
    );
    ok(
        &mut world,
        &content,
        PartyOrder::Discipline {
            wing: Wing::OldGuard,
        },
    );
    ok(&mut world, &content, PartyOrder::Recruit);
    ok(&mut world, &content, PartyOrder::Fundraise);
    ok(
        &mut world,
        &content,
        PartyOrder::Congress { wing: Wing::Centre },
    );
    let chair = own(&world).chair.clone();
    ok(&mut world, &content, PartyOrder::NewChair { wing });
    assert_ne!(own(&world).chair, chair);
    ok(&mut world, &content, PartyOrder::Commission);

    let deadline = CampaignDay::new(world.day.units() + 20);
    polity(&mut world).elections.challenge = Some(ChairContest {
        wing,
        challenger: "Ines Fournier".into(),
        deadline,
        fighting: false,
    });
    let odds = world.chair_odds(&id("FRA"));
    ok(
        &mut world,
        &content,
        PartyOrder::AnswerChallenge {
            answer: ChairAnswer::Fight,
        },
    );
    assert!(world.chair_odds(&id("FRA")) > odds);
    ok(
        &mut world,
        &content,
        PartyOrder::AnswerChallenge {
            answer: ChairAnswer::StandDown,
        },
    );
    assert_eq!(own(&world).chair, "Ines Fournier");

    // A broken promise is remembered.
    let law = STATUTES
        .iter()
        .map(|d| d.law)
        .find(|l| {
            mine(&world).law(l.category()) != *l && l.suits(&Regime::SemiPresidential).is_ok()
        })
        .unwrap();
    let day = world.day;
    let x = own_mut(&mut world);
    x.pledges = vec![Pledge {
        law,
        made: day,
        due: Some(CampaignDay::new(day.units() + 1)),
    }];
    let support = x.support;
    days(&mut world, &content, 32);
    assert!(own(&world).pledges.is_empty());
    assert!(own(&world).support < support + 10);
}

#[test]
fn closed_systems_hold_their_own_contests() {
    for (code, circle) in [
        ("CHN", "Party congress"),
        ("SAU", "Family council"),
        ("IRN", "Clerical council"),
        ("MMR", "Council rotation"),
    ] {
        let (content, mut world) = campaign(code, 5);
        no(
            &mut world,
            &content,
            PartyOrder::Rig {
                method: FraudMethod::BuyVotes,
            },
            "",
        );
        assert_eq!(gathering_name(&mine(&world).regime), circle);
        let day = CampaignDay::new(world.day.units() + 4);
        for c in &mut polity(&mut world).elections.calendar {
            c.day = day;
        }
        polity(&mut world)
            .elections
            .calendar
            .sort_by_key(|c| (c.day, c.office));
        ok(
            &mut world,
            &content,
            PartyOrder::Elevate {
                wing: Wing::OldGuard,
            },
        );
        let weight = own(&world).faction(Wing::OldGuard).weight;
        let arranged = mine(&world)
            .elections
            .calendar
            .iter()
            .any(|c| c.office != ElectedOffice::Circle);
        if world.vetted_vote(&id(code)) {
            assert_eq!(code, "IRN");
            ok(
                &mut world,
                &content,
                PartyOrder::Vet {
                    vetting: Vetting::Strict,
                },
            );
        } else if arranged {
            ok(
                &mut world,
                &content,
                PartyOrder::Script {
                    script: Script::Unanimous,
                },
            );
        }
        days(&mut world, &content, 6);
        assert!(
            own(&world).faction(Wing::OldGuard).weight > weight,
            "{code}"
        );
        let results = &mine(&world).elections.results;
        assert_eq!(!results.is_empty(), arranged, "{code}");
        assert!(results.iter().all(|r| !r.trusted));
        assert!(mine(&world).elections.calendar[0].day > world.day);
    }
}

#[test]
fn a_council_that_turns_replaces_the_leader() {
    let (content, mut world) = campaign("MMR", 5);
    let mut replaced = false;
    for seed in 0..20 {
        let (_, mut w) = campaign("MMR", 100 + seed);
        let day = CampaignDay::new(w.day.units() + 2);
        let p = polity(&mut w);
        (p.loyalty, p.legitimacy, p.succession) = (0, 0, 0);
        p.elections.calendar[0].day = day;
        for f in &mut own_mut(&mut w).factions {
            f.mood = 0;
        }
        let government = w.player_country().government_number;
        days(&mut w, &content, 40);
        if w.player_country().government_number > government {
            replaced = true;
            world = w;
            break;
        }
    }
    assert!(replaced);
    world.validate(&content).unwrap();
}

#[test]
fn campaigns_with_elections_save_and_replay() {
    let (content, mut world) = campaign("IND", 9);
    vote_in(&mut world, &content, 20);
    ok(&mut world, &content, PartyOrder::Tour { region: 0 });
    let mut twin: World = serde_json::from_str(&serde_json::to_string(&world).unwrap()).unwrap();
    days(&mut world, &content, 70);
    days(&mut twin, &content, 70);
    assert_eq!(world.hash(), twin.hash());
    assert!(!mine(&world).elections.results.is_empty());
}

#[test]
fn parties_rise_split_and_fade_while_governments_alternate() {
    let (content, mut world) = campaign("BRA", 8);
    let open: Vec<CountryId> = content
        .countries
        .iter()
        .filter(|d| d.regime.competitive())
        .map(|d| d.id.clone())
        .collect();
    let first: Vec<PartyId> = open
        .iter()
        .map(|c| world.countries[c].ruling_party.clone())
        .collect();
    let born: usize = open
        .iter()
        .map(|c| world.politics_of(c).unwrap().parties.len())
        .sum();
    let mut changed = vec![false; open.len()];
    let mut cast = std::collections::BTreeSet::new();
    for _ in 0..10 * 12 {
        world.advance(&content, DaySpan::new(30)).unwrap();
        for (i, c) in open.iter().enumerate() {
            changed[i] |= world.countries[c].ruling_party != first[i];
            let p = world.politics_of(c).unwrap();
            assert!((2..=MAX_PARTIES + 2).contains(&p.parties.len()));
            cast.extend(p.parties.iter().map(|x| x.id.clone()));
        }
    }
    world.validate(&content).unwrap();
    assert!(changed.iter().filter(|c| **c).count() >= 4, "{changed:?}");
    assert!(cast.len() > born, "new parties appear");
}
