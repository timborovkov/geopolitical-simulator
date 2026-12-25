//! A busy mid-campaign world for rendering tests.
use sim_core::*;

fn day(n: u32) -> CampaignDay {
    CampaignDay::new(n)
}
fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
/// Tension, wars, envoys, recruits, decisions and offers, all at once.
pub fn world(content: &Content, player: &str) -> World {
    let mut world = World::new(content, id(player), 7).expect("campaign");
    world
        .advance(content, DaySpan::new(3))
        .expect("first reports");
    let now = world.day.units();
    let me = id(player);
    let state = &mut **world.strategy.as_mut().expect("strategy state");
    let nation = state.nations.get_mut(&me).expect("player nation");
    nation.influence = 13_450;
    nation.readiness = 41;
    nation.exhaustion = 34;
    nation.completed = vec![
        "growth_compact".into(),
        "energy_security".into(),
        "open_government".into(),
        "force_review".into(),
    ];
    nation.agenda = Some(ActiveAgenda {
        id: "foreign_service".into(),
        started: day(0),
        ready: day(now + 26),
    });
    nation.recruits = vec![
        Recruit {
            branch: Branch::Navy,
            points: 4,
            started: day(0),
            ready: day(now + 70),
        },
        Recruit {
            branch: Branch::Air,
            points: 4,
            started: day(0),
            ready: day(now + 118),
        },
    ];
    nation.envoys = vec![
        Envoy {
            target: "NOR".into(),
            since: day(0),
        },
        Envoy {
            target: "IND".into(),
            since: day(0),
        },
    ];
    let foe = id(if player == "IRN" { "SAU" } else { "IRN" });
    state.wars = vec![War {
        id: 91,
        attacker: foe.clone(),
        defender: me.clone(),
        attackers: vec![foe.clone(), id("CUB")],
        defenders: vec![me.clone(), id("USA"), id("DEU")],
        goal: WarGoal::Reparations,
        started: day(0),
        score: -37,
        battles: [
            ("Battle of the Gulf of Oman", 4, 1240, 860),
            ("Second Raid on the Tanker Lanes", -9, 2210, 640),
            ("Bandar Abbas Landings", -14, 5130, 3890),
        ]
        .into_iter()
        .map(|(name, change, attacker_losses, defender_losses)| Battle {
            day: day(now),
            change,
            name: name.into(),
            attacker_losses,
            defender_losses,
        })
        .collect(),
        attacker_losses: 12_840,
        defender_losses: 6_390,
        offensives: vec![],
    }];
    // Read from JSON so optional record fields may be added without edits here.
    state.concluded = vec![
        serde_json::from_value(serde_json::json!({
            "attacker": "RUS",
            "defender": "JPN",
            "started": 0,
            "ended": now,
            "outcome": "White peace",
            "winner": null,
        }))
        .expect("concluded war"),
    ];
    state.interventions = vec![Intervention {
        actor: me.clone(),
        target: "SLE".into(),
        started: day(0),
        ready: day(now + 31),
        chance: 64,
    }];
    state.decisions = ["euro_cash", "whales"]
        .into_iter()
        .enumerate()
        .map(|(i, event)| PendingDecision {
            id: 200 + i as u64,
            event: event.into(),
            day: day(now),
            expires: day(now + DECISION_DAYS),
        })
        .collect();
    state.proposals = vec![Proposal {
        id: 300,
        from: id("BRA"),
        kind: ProposalKind::Pact(Pact::Trade),
        expires: day(now + PROPOSAL_DAYS),
    }];
    state.score_history = (0..24)
        .map(|q| ScoreRecord {
            day: day(q * 91),
            scores: state
                .nations
                .iter()
                .enumerate()
                .map(|(i, (code, nation))| {
                    let base = nation.total_force() / 3 + nation.prestige;
                    let drift =
                        ((q * 7 + i as u32 * 13) % 17) as i32 + (q as i32 * (i as i32 % 5)) / 2;
                    (code.clone(), base + drift)
                })
                .collect(),
        })
        .collect();
    world
}
