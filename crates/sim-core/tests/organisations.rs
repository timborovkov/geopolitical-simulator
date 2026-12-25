//! International organisations: members of 2000, charters, votes, entry, exit and union.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    fund(&mut world);
    (content, world)
}
fn st(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn orgs(world: &World) -> &OrgState {
    &world.strategy.as_ref().unwrap().statecraft.orgs
}
fn fund(world: &mut World) {
    let me = world.player.clone();
    st(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn org<'a>(world: &'a World, key: &str) -> &'a Organisation {
    orgs(world).find(key).unwrap()
}
fn org_mut<'a>(world: &'a mut World, key: &str) -> &'a mut Organisation {
    let list = &mut st(world).statecraft.orgs.list;
    list.iter_mut().find(|o| o.key == key).unwrap()
}
fn wrap(order: OrgOrder) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::Organisation(order))
}
fn quote(world: &World, content: &Content, order: OrgOrder) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, &wrap(order))
}
fn ok(world: &mut World, content: &Content, order: OrgOrder) {
    fund(world);
    let price = quote(world, content, order.clone())
        .unwrap_or_else(|e| panic!("{order:?}: {e}"))
        .influence;
    let me = world.player.clone();
    let before = st(world).nations[&me].influence;
    world
        .issue(
            content,
            Action::Strategy {
                action: wrap(order),
            },
        )
        .unwrap();
    assert_eq!(before - st(world).nations[&me].influence, price * 100);
    world.validate(content).unwrap();
}
fn no(world: &World, content: &Content, order: OrgOrder, reason: &str) {
    let error = quote(world, content, order).unwrap_err();
    assert!(
        error.contains(reason),
        "{error:?} should mention {reason:?}"
    );
}
fn advance(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
fn round_trip(world: &World, content: &Content) {
    let text = serde_json::to_string(world).unwrap();
    let back: World = serde_json::from_str(&text).unwrap();
    back.validate(content).unwrap();
    assert_eq!(back.hash(), world.hash());
}
/// Everybody gets along splendidly.
fn harmony(world: &mut World) {
    for r in &mut st(world).relations {
        r.opinion = 80;
    }
}

#[test]
fn the_real_organisations_of_january_2000_open_with_their_members() {
    let (content, world) = campaign("USA");
    for (key, count) in [
        ("eu", 15),
        ("nato", 19),
        ("g8", 8),
        ("asean", 10),
        ("opec", 11),
        ("mercosur", 4),
        ("nafta", 3),
        ("shanghai", 5),
        ("saarc", 7),
        ("gcc", 6),
        ("cst", 6),
        ("cis", 12),
        ("oau", 52),
    ] {
        assert_eq!(org(&world, key).members.len(), count, "{key}");
    }
    assert!(!org(&world, "oas").active("CUB"), "suspended since 1962");
    assert!(
        !org(&world, "commonwealth").active("PAK"),
        "suspended in 1999"
    );
    assert!(!org(&world, "oau").has_member("MAR"), "left in 1984");
    assert!(org(&world, "nato").has_member("POL") && !org(&world, "eu").has_member("POL"));
    let eu = org(&world, "eu");
    assert_eq!(eu.chair.as_deref(), Some("PRT"));
    assert_eq!(eu.candidate("CZE").unwrap().stage, OrgStage::Talks);
    assert_eq!(eu.candidate("TUR").unwrap().stage, OrgStage::Applied);
    for code in ["GBR", "DNK", "SWE", "GRC"] {
        assert!(!eu.binds(code, OrgArticle::CommonCurrency), "{code}");
    }
    assert!(eu.binds("DEU", OrgArticle::CommonCurrency));
    // Every organisation can explain itself and every member exists.
    for o in &orgs(&world).list {
        assert!(!o.purpose.is_empty() && !o.charter.is_empty());
        for c in &o.charter {
            assert!(
                c.article.needs().iter().all(|n| o.has(*n)),
                "{}: {:?}",
                o.short,
                c.article
            );
        }
        let _ = world.org_cohesion_parts(&content, o);
    }
    round_trip(&world, &content);
}

#[test]
fn an_applicant_goes_through_talks_a_vote_and_its_own_government() {
    let (content, mut world) = campaign("CHN");
    let wto = org(&world, "wto").id;
    no(
        &world,
        &content,
        OrgOrder::Apply { org: wto },
        "already on the table",
    );
    no(
        &world,
        &content,
        OrgOrder::Apply {
            org: org(&world, "eu").id,
        },
        "European countries",
    );
    no(
        &world,
        &content,
        OrgOrder::Apply {
            org: org(&world, "g8").id,
        },
        "invitation",
    );
    let start = org(&world, "wto").candidate("CHN").unwrap().progress;
    advance(&mut world, &content, 180);
    let later = org(&world, "wto").candidate("CHN").unwrap().progress;
    assert!(
        (start + 20..start + 140).contains(&later),
        "{start} to {later}"
    );
    let list = &mut org_mut(&mut world, "wto").candidates;
    list.iter_mut().find(|c| c.code == "CHN").unwrap().progress = 995;
    advance(&mut world, &content, 30 + ORG_VOTE_DAYS);
    assert_eq!(
        org(&world, "wto").candidate("CHN").unwrap().stage,
        OrgStage::Ratifying
    );
    let home = orgs(&world)
        .home
        .iter()
        .find(|h| h.who == world.player)
        .unwrap()
        .clone();
    assert_eq!(home.route, OrgRoute::Government, "no parliament to ask");
    no(
        &world,
        &content,
        OrgOrder::HomeRoute {
            vote: home.id,
            route: OrgRoute::Referendum,
        },
        "does not know",
    );
    let before = World::org_home_chance(&world.org_home_support(&content, &home));
    ok(&mut world, &content, OrgOrder::Campaign { vote: home.id });
    let home = orgs(&world).home[0].clone();
    assert!(World::org_home_chance(&world.org_home_support(&content, &home)) >= before);
    round_trip(&world, &content);
    advance(&mut world, &content, ORG_HOME_DAYS);
    let o = org(&world, "wto");
    if let Some(m) = o.member("CHN") {
        assert!(m.joined.is_some());
        // New rules start weak and grow.
        assert!(world.org_settled(o, "CHN", OrgArticle::TradeRules) < 10);
    } else {
        assert!(
            o.refused.contains_key("CHN"),
            "a no at home closes the door for years"
        );
    }
}

#[test]
fn a_charter_has_rules_and_members_vote_by_them() {
    let (content, mut world) = campaign("USA");
    let nato = org(&world, "nato").id;
    let propose = |motion| OrgOrder::Propose { org: nato, motion };
    no(
        &world,
        &content,
        propose(OrgMotionKind::AddArticle {
            article: OrgArticle::SingleMarket,
        }),
        "needs this first",
    );
    no(
        &world,
        &content,
        propose(OrgMotionKind::DropArticle {
            article: OrgArticle::FreeTrade,
        }),
        "not in the charter",
    );
    no(
        &world,
        &content,
        propose(OrgMotionKind::Quota { cut: 1 }),
        "no production quotas",
    );
    no(
        &world,
        &content,
        propose(OrgMotionKind::Suspend { code: "DEU".into() }),
        "No grounds",
    );
    no(
        &world,
        &content,
        propose(OrgMotionKind::Expel { code: "DEU".into() }),
        "suspended for a year",
    );
    no(
        &world,
        &content,
        propose(OrgMotionKind::Admit { code: "SVN".into() }),
        "talks have to finish",
    );
    let eu = org(&world, "eu").id;
    no(
        &world,
        &content,
        OrgOrder::Propose {
            org: eu,
            motion: OrgMotionKind::Dissolve,
        },
        "not a member",
    );
    // One no is a veto, abstaining is not.
    let o = org(&world, "nato").clone();
    let kind = OrgMotionKind::Sanction { target: id("CHN") };
    let t = world.org_trial_tally(&content, &o, kind, Some("USA".into()));
    assert_eq!(t.rule, OrgRule::Unanimity);
    assert_eq!(t.passes, t.no == 0 && t.yes * 3 >= t.seats.len() as i32);
    assert!(
        t.seats.iter().all(|s| !s.reasons.reasons.is_empty()),
        "everybody has reasons"
    );
    // Everything a government says is kept until the vote.
    let kind = OrgMotionKind::Chair { code: "USA".into() };
    ok(&mut world, &content, propose(kind.clone()));
    let motion = org(&world, "nato").motions.last().unwrap().id;
    let score = |w: &World, code: &str| {
        let o = org(w, "nato");
        w.org_stance(&content, o, o.motion(motion).unwrap(), code)
            .score()
    };
    let before = score(&world, "FRA");
    let lobby = OrgOrder::Lobby {
        org: nato,
        motion,
        voter: "FRA".into(),
        support: true,
    };
    ok(&mut world, &content, lobby.clone());
    assert_eq!(score(&world, "FRA"), before + ORG_LOBBY);
    no(&world, &content, lobby, "already made your case");
    no(&world, &content, propose(kind), "already voting");
    advance(&mut world, &content, ORG_VOTE_DAYS + 1);
    assert!(org(&world, "nato").motion(motion).is_none());
}

#[test]
fn leaving_takes_a_vote_at_home_a_notice_and_costs_money() {
    let (content, mut world) = campaign("DEU");
    let eu = org(&world, "eu").id;
    no(
        &world,
        &content,
        OrgOrder::Leave {
            org: eu,
            route: OrgRoute::Parliament,
        },
        "common currency",
    );
    let (content2, mut world2) = campaign("GBR");
    assert_eq!(content.countries.len(), content2.countries.len());
    let leave = OrgOrder::Leave {
        org: eu,
        route: OrgRoute::Referendum,
    };
    // An unloved organisation and a loved government: a yes is likely, not certain.
    for _ in 0..8 {
        org_mut(&mut world2, "eu").cohesion = 5;
        ok(&mut world2, &content2, leave.clone());
        no(&world2, &content2, leave.clone(), "already deciding");
        advance(&mut world2, &content2, ORG_HOME_DAYS + 1);
        if !org(&world2, "eu").member("GBR").unwrap().full() {
            break;
        }
    }
    let o = org(&world2, "eu");
    let OrgStanding::Leaving { until, .. } = o.member("GBR").unwrap().standing else {
        panic!("eight tries and no yes: {:?}", o.log);
    };
    no(
        &world2,
        &content2,
        OrgOrder::Propose {
            org: eu,
            motion: OrgMotionKind::Dissolve,
        },
        "on your way out",
    );
    let hard = World::org_exit_cost(o, 0);
    ok(&mut world2, &content2, OrgOrder::ExitTalks { org: eu });
    assert!(World::org_exit_cost(org(&world2, "eu"), 1) < hard);
    round_trip(&world2, &content2);
    let left = until.units() - world2.day.units();
    advance(&mut world2, &content2, left + 1);
    assert!(!org(&world2, "eu").has_member("GBR"));
    let n = &st(&mut world2).nations[&id("GBR")];
    let after: i32 = (n.modifiers.iter())
        .filter(|m| m.source.starts_with("Leaving the") && m.kind == EffectKind::Income)
        .map(|m| m.amount)
        .sum();
    assert!(after < 0);
    assert!(
        !n.modifiers
            .iter()
            .any(|m| m.source == "Economic organisations" && m.amount > 6),
        "the market is gone"
    );
    advance(&mut world, &content, 1);
}

#[test]
fn deepening_takes_treaties_and_the_last_one_makes_a_federation() {
    let (content, mut world) = campaign("FRA");
    let eu = org(&world, "eu").id;
    let deepen = |article| OrgOrder::Propose {
        org: eu,
        motion: OrgMotionKind::AddArticle { article },
    };
    no(
        &world,
        &content,
        deepen(OrgArticle::FiscalUnion),
        "digest the last treaty",
    );
    no(
        &world,
        &content,
        OrgOrder::Propose {
            org: eu,
            motion: OrgMotionKind::Federate,
        },
        "needs this first",
    );
    // Decades of patience, in one stroke.
    let mut treaties = 0;
    for article in [
        Some(OrgArticle::FiscalUnion),
        Some(OrgArticle::CommonForeignPolicy),
        Some(OrgArticle::CommonDefence),
        None,
    ] {
        let mut passed = false;
        for _ in 0..12 {
            harmony(&mut world);
            let today = world.day.units();
            let o = org_mut(&mut world, "eu");
            o.cohesion = 100;
            o.last_treaty = None;
            o.motions.clear();
            if article.is_none() {
                for c in &mut o.charter {
                    c.since = c.since.map(|_| CampaignDay::new(0));
                }
                if today < ORG_FEDERATION_WAIT {
                    // Young forces hold the federation up.
                    o.charter.iter_mut().for_each(|c| c.since = None);
                }
            }
            let order = article.map_or(
                OrgOrder::Propose {
                    org: eu,
                    motion: OrgMotionKind::Federate,
                },
                deepen,
            );
            ok(&mut world, &content, order);
            let motion = org(&world, "eu").motions[0].id;
            // Every reluctant capital hears a good argument, more than once.
            let codes: Vec<String> = org(&world, "eu")
                .members
                .iter()
                .map(|m| m.code.clone())
                .collect();
            for c in codes.into_iter().filter(|c| c != "FRA") {
                org_mut(&mut world, "eu").motions[0].pressure.insert(c, 48);
            }
            assert!(org(&world, "eu").motion(motion).is_some());
            advance(&mut world, &content, ORG_VOTE_DAYS + 1);
            assert!(
                org(&world, "eu").treaty.is_some(),
                "{:?}: {:?}",
                article,
                org(&world, "eu").log
            );
            assert!(!orgs(&world).home.is_empty(), "every power asks at home");
            // Some powers may stay out of the federation; ask on another day until the
            // French are in.
            let eve = world.clone();
            for wait in 0..12 {
                world = eve.clone();
                advance(&mut world, &content, wait);
                for h in &mut st(&mut world).statecraft.orgs.home {
                    h.on = CampaignDay::new(h.on.units() + wait);
                }
                advance(&mut world, &content, ORG_RATIFY_DAYS + 1);
                let state = world.federations().first();
                if state.is_none_or(|s| s.members.contains_key(&id("FRA"))) {
                    break;
                }
            }
            let o = org(&world, "eu");
            assert!(o.treaty.is_none());
            passed = article.map_or(o.federal.is_some(), |a| o.has(a));
            if passed {
                treaties += 1;
                break;
            }
        }
        assert!(passed, "{article:?}: {:?}", org(&world, "eu").log);
    }
    assert_eq!(treaties, 4);
    let o = org(&world, "eu");
    assert_eq!(o.integration(), 8);
    // The federation is a state: its members appear in it, and it shares their powers.
    let title = o.name.clone();
    let state = &world.federations()[0];
    assert_eq!(state.title, title);
    // Powers whose voters agreed join as powers, never among the smaller states.
    assert!(state.members.contains_key(&CountryId("FRA".into())));
    assert!(state.members.len() >= 2 && !state.small.is_empty());
    for code in world.countries.keys() {
        assert!(!state.small.contains_key(&code.0), "{code:?}");
    }
    let shared = [OrgArticle::CommonForeignPolicy, OrgArticle::CommonDefence];
    for m in &o.members {
        // Whoever said no stays a partner; whoever is inside keeps no way around it.
        let inside = state.small.contains_key(&m.code)
            || state.members.contains_key(&CountryId(m.code.clone()));
        for a in shared {
            assert_eq!(o.binds(&m.code, a), inside, "{} {a:?}", m.code);
        }
    }
    round_trip(&world, &content);
    no(
        &world,
        &content,
        OrgOrder::Propose {
            org: eu,
            motion: OrgMotionKind::Dissolve,
        },
        "not dissolved",
    );
    advance(&mut world, &content, 60);
    assert!(org(&world, "eu").federal.is_some());
    // When the state falls apart, the treaties below it stay.
    let unions = &mut world.strategy.as_mut().unwrap().unions;
    unions.federations.clear();
    advance(&mut world, &content, 31);
    let o = org(&world, "eu");
    assert!(o.federal.is_none());
    assert_eq!(o.integration(), 7);
    world.validate(&content).unwrap();
}

#[test]
fn an_attack_on_a_small_member_is_an_attack_on_the_alliance() {
    let (_, mut world) = campaign("RUS");
    let (guardian, title) = world
        .org_guardian("EST", &id("RUS"))
        .map_or((None, String::new()), |g| (Some(g.0), g.1));
    assert!(
        guardian.is_none() && title.is_empty(),
        "Estonia is only a candidate"
    );
    assert_eq!(world.org_guardian("HUN", &id("RUS")).unwrap().0, id("USA"));
    assert_eq!(world.org_guardian("KAZ", &id("CHN")).unwrap().0, id("RUS"));
    assert!(
        world.org_guardian("KAZ", &id("RUS")).is_none(),
        "nobody is protected from a member"
    );
    org_mut(&mut world, "nato").cohesion = 10;
    assert!(
        world.org_guardian("HUN", &id("RUS")).is_none(),
        "a hollow alliance frightens nobody"
    );
}

#[test]
fn a_member_without_elections_loses_its_seat() {
    let (content, mut world) = campaign("USA");
    let mut o = org(&world, "eu").clone();
    o.members.push(OrgMember {
        code: "CHN".into(),
        joined: None,
        standing: OrgStanding::Full,
        opt_outs: vec![],
    });
    let kind = OrgMotionKind::Suspend { code: "CHN".into() };
    let t = world.org_trial_tally(&content, &o, kind, None);
    assert!(
        t.passes && t.seats.iter().all(|s| s.code != "CHN"),
        "nobody judges its own case"
    );
    // The office brings the motion by itself.
    org_mut(&mut world, "eu").members = o.members;
    let mut gone = false;
    for _ in 0..30 {
        advance(&mut world, &content, 30);
        gone |= !org(&world, "eu").active("CHN");
    }
    assert!(gone, "{:?}", org(&world, "eu").log);
}

#[test]
fn producers_can_make_oil_dear() {
    let (_, mut a) = campaign("SAU");
    let content = Content::grand_strategy_bundled().unwrap();
    let mut b = a.clone();
    org_mut(&mut a, "opec").quota = 3;
    assert!(a.org_oil_cut("SAU") > 5 && b.org_oil_cut("SAU") == 0);
    for w in [&mut a, &mut b] {
        w.advance(&content, DaySpan::new(90)).unwrap();
        w.validate(&content).unwrap();
    }
    let price = |w: &World| w.strategy.as_ref().unwrap().industry.prices[Good::Oil.index()];
    assert!(price(&a) > price(&b), "{} and {}", price(&a), price(&b));
}

#[test]
fn the_world_moves_its_organisations_by_itself() {
    let (content, mut world) = campaign("BRA");
    let mut twin = world.clone();
    for _ in 0..10 {
        advance(&mut world, &content, 360);
    }
    let eu = org(&world, "eu").members.len();
    let nato = org(&world, "nato").members.len();
    assert!((15..=31).contains(&eu), "{eu}");
    assert!((18..=30).contains(&nato), "{nato}");
    assert!(
        org(&world, "eu").federal.is_none(),
        "nobody federates in ten years"
    );
    assert!(org(&world, "wto").members.len() > 124);
    // Some things happened, not everything.
    let own = orgs(&world).list.iter().filter(|o| o.key == "own").count();
    assert!(own <= 5, "{own}");
    // The same days give the same world.
    twin.advance(&content, DaySpan::new(720)).unwrap();
    let (_, mut again) = campaign("BRA");
    again.advance(&content, DaySpan::new(720)).unwrap();
    assert_eq!(twin.hash(), again.hash());
}
