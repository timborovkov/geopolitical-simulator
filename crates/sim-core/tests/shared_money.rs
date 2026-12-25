//! Shared currencies that governments found, join and leave, on the pack of 174 countries.
use sim_core::*;
use std::sync::OnceLock;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| Content::grand_strategy_world().unwrap())
}
/// A government with influence to spare and a parliament behind it.
fn strong(world: &mut World) {
    let me = world.player.clone();
    let state = world.strategy.as_mut().unwrap();
    state.nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    let c = world.countries.get_mut(&me).unwrap();
    (c.legislative_support, c.elite_support) = (100, 100);
}
fn campaign(country: &str) -> World {
    let mut world = World::new(content(), id(country), 2000).unwrap();
    strong(&mut world);
    world
}
fn action(order: MoneyOrder) -> StrategyAction {
    StrategyAction::Finance(FinanceOrder::Money(order))
}
fn ok(world: &mut World, order: MoneyOrder) {
    strong(world);
    let action = action(order);
    let quote = world
        .strategy_quote(content(), &world.player, &action)
        .unwrap_or_else(|e| panic!("{action:?}: {e}"));
    if let Some(a) = quote.acceptance {
        assert!(a.accepted(), "{action:?}: {:?}", a.reasons);
    }
    for line in &quote.lines {
        assert!(line.len() <= 100, "{line}");
    }
    world.issue(content(), Action::Strategy { action }).unwrap();
    world.validate(content()).unwrap();
}
fn no(world: &World, order: MoneyOrder, reason: &str) {
    let refused = world.strategy_quote(content(), &world.player, &action(order));
    let why = refused.expect_err(reason);
    assert!(why.contains(reason), "{why}");
}
fn terms(name: &str, seat: &str, partners: &[&str]) -> SharedMoneyTerms {
    SharedMoneyTerms {
        name: name.into(),
        partners: partners.iter().map(|c| id(c)).collect(),
        seat: id(seat),
        aim: 200,
        votes: MoneyVotes::Equal,
        debt_limit: 0,
        entry: MoneyEntry::Market,
        into: None,
    }
}
fn finance(world: &mut World) -> &mut FinanceState {
    &mut world.strategy.as_mut().unwrap().finance
}
fn coin<'a>(world: &'a World, code: &str) -> &'a CurrencyRecord {
    &world.public_finance(&id(code)).unwrap().money
}
fn answer(world: &World, host: &str, partner: &str) -> MoneyAnswer {
    let host = id(host);
    let talks = world.money_talks_of(&host).find(|t| t.host == host);
    talks.unwrap().answers[&id(partner)].clone()
}
/// Skips the long preparation: the day comes at the end of this month.
fn soon(world: &mut World) {
    let day = world.day;
    for t in &mut finance(world).money_talks {
        t.starts = t.starts.map(|_| day);
    }
}
/// Friends say yes; what they say otherwise is tested apart.
fn befriend(world: &mut World, codes: &[&str]) {
    let all: Vec<CountryId> = codes.iter().map(|c| id(c)).collect();
    for r in &mut world.strategy.as_mut().unwrap().relations {
        if all.contains(&r.a) && all.contains(&r.b) {
            r.opinion = 90;
        }
    }
}
fn month(world: &mut World) {
    world.advance(content(), DaySpan::new(31)).unwrap();
    world.validate(content()).unwrap();
}

#[test]
fn finland_leaves_the_euro_for_a_nordic_currency() {
    let mut world = campaign("FIN");
    befriend(&mut world, &["FIN", "SWE", "NOR", "DNK"]);
    let plan = terms("Nordic crown", "FIN", &["SWE", "NOR", "DNK"]);
    let quote = world
        .strategy_quote(
            content(),
            &world.player,
            &action(MoneyOrder::ProposeUnion {
                terms: plan.clone(),
            }),
        )
        .unwrap();
    assert!(
        quote.lines.iter().any(|l| l.contains("leave your present")),
        "{:?}",
        quote.lines
    );
    no(&world, MoneyOrder::SignUnion, "no talks");
    ok(&mut world, MoneyOrder::ProposeUnion { terms: plan });
    for c in ["SWE", "NOR", "DNK"] {
        assert_eq!(answer(&world, "FIN", c), MoneyAnswer::Agreed, "{c}");
    }
    ok(&mut world, MoneyOrder::SignUnion);
    // Until the day comes Finland keeps the euro.
    assert_eq!(world.money_code(&id("FIN")), EURO);
    soon(&mut world);
    let before = world.exchange_rate(&id("USA"), &id("SWE"));
    month(&mut world);
    let nordic = world.currency_union_of(&id("FIN")).unwrap().clone();
    assert_eq!(nordic.name, "Nordic crown");
    assert_eq!(nordic.members, ["DNK", "FIN", "NOR", "SWE"].map(id));
    assert_eq!(nordic.bank, "Common Bank in Finland");
    assert_eq!(nordic.votes, MoneyVotes::Equal);
    let euro = world.currency_union_of(&id("DEU")).unwrap();
    assert_eq!((euro.code.as_str(), euro.members.len()), (EURO, 10));
    // One rate and one bank for all four, and a unit of its own.
    for m in &nordic.members {
        assert_eq!(world.money_code(m), nordic.code);
        assert_eq!(world.exchange_rate(m, &id("SWE")), CrossRate::ONE);
        assert_eq!(world.money_unit(m).name, "Nordic crown");
        assert_eq!(
            world.public_finance(m).unwrap().bank.rate,
            world.public_finance(&id("SWE")).unwrap().bank.rate
        );
    }
    assert!(world_currency(&nordic.code).is_none());
    // One crown starts near a dollar; the old krona was worth a tenth of that.
    let now = world.exchange_rate(&id("USA"), &id("SWE"));
    let ratio = now.then(before.inverse()).millionths();
    assert!((7_000_000..10_000_000).contains(&ratio), "{ratio}");
    // Alone again, Finland has its markka and Sweden its krona, at the last worth.
    let last = world.exchange_rate(&id("USA"), &id("FIN")).millionths();
    ok(&mut world, MoneyOrder::PrepareExit);
    no(&world, MoneyOrder::PrepareExit, "being prepared");
    let day = world.day;
    finance(&mut world)
        .nations
        .get_mut(&id("FIN"))
        .unwrap()
        .money
        .leaving = Some(day);
    month(&mut world);
    assert_eq!(world.money_code(&id("FIN")), "FIM");
    let markka = world.exchange_rate(&id("USA"), &id("FIN")).millionths();
    let per_crown = last / markka.max(1);
    assert!((4..9).contains(&per_crown), "{last} {markka}");
    assert_eq!(
        world.currency_union_of(&id("SWE")).unwrap().members.len(),
        3
    );
    assert!(coin(&world, "FIN").entry.is_none() && coin(&world, "SWE").entry.is_some());
}
#[test]
fn the_baltic_states_share_a_currency_that_grows_and_breaks_up() {
    let mut world = campaign("EST");
    befriend(&mut world, &["EST", "LVA", "LTU"]);
    ok(
        &mut world,
        MoneyOrder::ProposeUnion {
            terms: terms("Amber", "LVA", &["LVA"]),
        },
    );
    ok(&mut world, MoneyOrder::SignUnion);
    // A campaign saved in the middle of the talks goes on in the same way.
    let bytes = persistence::encode(&world, content()).unwrap();
    let copy = persistence::decode(&bytes, content()).unwrap();
    assert_eq!(copy, world);
    soon(&mut world);
    month(&mut world);
    let amber = world.currency_union_of(&id("EST")).unwrap().clone();
    assert_eq!(amber.members, ["EST", "LVA"].map(id));
    assert_eq!(amber.bank, "Common Bank in Latvia");
    // Too small for strangers to save in.
    assert!(!world.currency_trusted(&id("EST")));
    // Lithuania asks to come in, and Estonia has a say.
    let day = world.day;
    let host = id("LTU");
    let mut into = terms("Amber", "EST", &["EST", "LVA"]);
    into.into = Some(amber.code.clone());
    finance(&mut world).money_talks.push(SharedMoneyTalks {
        host: host.clone(),
        terms: into,
        answers: [
            (id("EST"), MoneyAnswer::Waiting),
            (id("LVA"), MoneyAnswer::Agreed),
        ]
        .into(),
        since: day,
        starts: None,
    });
    world.validate(content()).unwrap();
    ok(
        &mut world,
        MoneyOrder::AnswerUnion {
            host: host.clone(),
            yes: true,
        },
    );
    assert_eq!(answer(&world, "LTU", "EST"), MoneyAnswer::Agreed);
    let day = world.day;
    finance(&mut world).money_talks[0].starts = Some(day);
    month(&mut world);
    assert_eq!(world.currency_union_of(&host).unwrap().members.len(), 3);
    assert_eq!(world.exchange_rate(&host, &id("EST")), CrossRate::ONE);
    // Two go, and the last one cannot share with itself.
    ok(&mut world, MoneyOrder::PrepareExit);
    let day = world.day;
    for c in ["EST", "LVA"] {
        let p = finance(&mut world).nations.get_mut(&id(c)).unwrap();
        p.money.leaving = Some(day);
    }
    month(&mut world);
    for (c, code) in [("EST", "EEK"), ("LVA", "LVL"), ("LTU", "LTL")] {
        assert!(world.currency_union_of(&id(c)).is_none(), "{c}");
        assert_eq!(world.money_code(&id(c)), code);
    }
    // The kroon is a kroon again: about seventeen for a dollar.
    let kroon = world.exchange_rate(&id("EST"), &id("USA")).millionths();
    assert!((14_000_000..20_000_000).contains(&kroon), "{kroon}");
}
#[test]
fn partners_answer_for_their_own_reasons() {
    let mut world = campaign("SWE");
    let plan = terms("Crown", "SWE", &["DNK", "JPN", "DEU"]);
    let welcome = |t: &SharedMoneyTerms, c: &str| {
        world.shared_money_welcome(content(), &id("SWE"), t, &id(c))
    };
    assert!(welcome(&plan, "DNK").score() > welcome(&plan, "JPN").score() + 30);
    let reasons = welcome(&plan, "DEU").reasons;
    for why in [
        "The world saves in its money",
        "Would have to leave its shared currency",
    ] {
        assert!(reasons.iter().any(|(r, v)| r == why && *v < 0), "{why}");
    }
    // Every wish is one that would win the partner over.
    let mut asked = 0;
    for c in ["DNK", "NOR", "ISL", "FIN", "EST", "LVA", "LTU"] {
        for limit in [0, 60] {
            for aim in [0, 200, 600] {
                let mut t = terms("Crown", "SWE", &[c]);
                (t.debt_limit, t.aim) = (limit, aim);
                if welcome(&t, c).accepted() {
                    continue;
                }
                if let Some(w) = world.shared_money_wish(content(), &id("SWE"), &t, &id(c)) {
                    w.apply(&mut t, &id(c));
                    assert!(welcome(&t, c).accepted(), "{c} {w:?}");
                    assert!(!w.text().is_empty());
                    asked += 1;
                }
            }
        }
    }
    assert!(asked > 0, "nobody asked for a change");
    ok(&mut world, MoneyOrder::ProposeUnion { terms: plan });
    for c in ["JPN", "DEU"] {
        assert_eq!(answer(&world, "SWE", c), MoneyAnswer::Refused);
    }
    for (t, why) in [
        (terms("X", "SWE", &["DNK"]), "3 to 30 letters"),
        (terms("euro", "SWE", &["DNK"]), "name already"),
        (terms("Crown", "SWE", &[]), "at least one"),
        (terms("Crown", "USA", &["DNK"]), "has to sit"),
    ] {
        let fresh = campaign("SWE");
        no(&fresh, MoneyOrder::ProposeUnion { terms: t }, why);
    }
}
#[test]
fn a_signed_partner_can_drop_out_and_the_plan_falls() {
    let mut world = campaign("SWE");
    befriend(&mut world, &["SWE", "DNK"]);
    ok(
        &mut world,
        MoneyOrder::ProposeUnion {
            terms: terms("Crown", "SWE", &["DNK"]),
        },
    );
    ok(&mut world, MoneyOrder::SignUnion);
    for r in &mut world.strategy.as_mut().unwrap().relations {
        if [&r.a, &r.b].contains(&&id("DNK")) && [&r.a, &r.b].contains(&&id("SWE")) {
            r.opinion = -100;
        }
    }
    for _ in 0..12 {
        month(&mut world);
        if world.money_talks_of(&id("SWE")).next().is_none() {
            return;
        }
    }
    panic!("Denmark stayed in a plan it dislikes");
}
#[test]
fn denmark_has_to_give_up_its_opt_out_before_the_euro() {
    let mut world = campaign("DNK");
    assert!(world.euro_opt_out(&id("DNK")) && world.euro_opt_out(&id("GBR")));
    assert!(!world.euro_opt_out(&id("SWE")));
    no(&world, MoneyOrder::JoinUnion, "opt-out");
    let state = world.strategy.as_mut().unwrap();
    let groups = &mut state.politics.countries.get_mut(&id("DNK")).unwrap();
    groups.unrest = 0;
    let end = action(MoneyOrder::EndOptOut);
    let quote = world
        .strategy_quote(content(), &world.player, &end)
        .unwrap();
    assert!(quote.acceptance.is_some(), "it is decided at home");
    ok(&mut world, MoneyOrder::EndOptOut);
    assert!(!world.euro_opt_out(&id("DNK")));
    let bars = world.union_entry_bars(content(), &id("DNK"));
    assert!(bars.iter().all(|b| !b.contains("opt-out")), "{bars:?}");
}
#[test]
fn sweden_joins_the_euro_once_it_meets_the_conditions() {
    let mut world = campaign("SWE");
    let bars = world.union_entry_bars(content(), &id("SWE"));
    assert!(bars.iter().all(|b| !b.contains("opt-out")), "{bars:?}");
    if bars.is_empty() {
        ok(&mut world, MoneyOrder::JoinUnion);
    }
    let day = world.day;
    let p = finance(&mut world).nations.get_mut(&id("SWE")).unwrap();
    (p.money.joining, p.inflation) = (Some(day), 150);
    month(&mut world);
    assert_eq!(world.money_code(&id("SWE")), EURO);
    assert_eq!(world.exchange_rate(&id("SWE"), &id("DEU")), CrossRate::ONE);
    // And out again overnight: the krona, not a new unit worth one euro.
    let euro = world.exchange_rate(&id("DEU"), &id("USA")).millionths();
    ok(&mut world, MoneyOrder::LeaveUnion);
    assert_eq!(world.money_code(&id("SWE")), "SEK");
    let krona = world.exchange_rate(&id("SWE"), &id("DEU")).millionths();
    assert!((8_000_000..13_000_000).contains(&krona), "{krona} {euro}");
}
#[test]
fn a_prepared_exit_costs_less_than_a_sudden_one() {
    let mut calm = campaign("FIN");
    let mut sudden = calm.clone();
    ok(&mut calm, MoneyOrder::PrepareExit);
    let day = calm.day;
    let p = finance(&mut calm).nations.get_mut(&id("FIN")).unwrap();
    p.money.leaving = Some(day);
    month(&mut calm);
    ok(&mut sudden, MoneyOrder::LeaveUnion);
    month(&mut sudden);
    let fall = |w: &World| coin(w, "FIN").crises.last().unwrap().drop;
    assert!(fall(&calm) < fall(&sudden));
    let anger = |w: &World| w.strategy.as_ref().unwrap().opinion(&id("DEU"), &id("FIN"));
    assert!(anger(&calm) > anger(&sudden));
    let abroad = |w: &World| w.foreign_money_debt(&id("FIN"));
    assert!(
        abroad(&calm) < abroad(&sudden),
        "{} {}",
        abroad(&calm),
        abroad(&sudden)
    );
}
#[test]
fn an_invitation_left_open_counts_as_a_refusal() {
    let mut world = campaign("LTU");
    befriend(&mut world, &["EST", "LVA", "LTU"]);
    let host = id("LVA");
    let likely = world.likely_shared_money(content(), &host);
    assert!(likely.is_some(), "Latvia sees nobody to share with");
    let since = world.day;
    finance(&mut world).money_talks.push(SharedMoneyTalks {
        host: host.clone(),
        terms: terms("Amber", "LVA", &["EST", "LTU"]),
        answers: [
            (id("EST"), MoneyAnswer::Agreed),
            (id("LTU"), MoneyAnswer::Waiting),
        ]
        .into(),
        since,
        starts: None,
    });
    no(
        &world,
        MoneyOrder::AnswerUnion {
            host: id("EST"),
            yes: true,
        },
        "not asked you",
    );
    // Latvia waits for the answer before it signs.
    month(&mut world);
    assert_eq!(answer(&world, "LVA", "LTU"), MoneyAnswer::Waiting);
    for _ in 0..3 {
        month(&mut world);
    }
    let me = id("LTU");
    let mut talks = world.money_talks_of(&me);
    assert!(!talks.any(|t| t.answers.get(&me) == Some(&MoneyAnswer::Waiting)));
}
