//! Sanctions as packages, embargoes with a price, and negotiated trade deals.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    fund(&mut world, player);
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn fund(world: &mut World, code: &str) {
    state(world).nations.get_mut(&id(code)).unwrap().influence = INFLUENCE_CAP;
}
fn trade(order: TradeOrder) -> StrategyAction {
    StrategyAction::Trade(order)
}
fn quote(world: &World, content: &Content, action: &StrategyAction) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, action)
}
fn ok(world: &mut World, content: &Content, action: StrategyAction) -> Quote {
    let q = quote(world, content, &action).unwrap_or_else(|e| panic!("{action:?}: {e}"));
    world.issue(content, Action::Strategy { action }).unwrap();
    world.validate(content).unwrap();
    let me = world.player.0.clone();
    fund(world, &me);
    q
}
fn no(world: &mut World, content: &Content, action: StrategyAction, reason: &str) {
    let before = world.hash();
    let error = world
        .issue(content, Action::Strategy { action })
        .unwrap_err();
    assert!(error.contains(reason), "{error:?} should say {reason:?}");
    assert_eq!(world.hash(), before);
}
fn relation<'a>(world: &'a mut World, a: &str, b: &str) -> &'a mut Relation {
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    let list = &mut state(world).relations;
    if !list.iter().any(|r| r.a.0 == x && r.b.0 == y) {
        list.push(Relation {
            a: id(x),
            b: id(y),
            opinion: 0,
            pacts: vec![],
            sanctioned_by: None,
            truce_until: None,
            cooldown_until: None,
        });
        list.sort_by(|p, q| (&p.a, &p.b).cmp(&(&q.a, &q.b)));
    }
    state(world)
        .relations
        .iter_mut()
        .find(|r| r.a.0 == x && r.b.0 == y)
        .unwrap()
}
fn opinion(world: &mut World, a: &str, b: &str, value: i32) {
    relation(world, a, b).opinion = value;
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}
fn run(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
fn plan(measures: &[SanctionMeasure]) -> SanctionsPlan {
    SanctionsPlan {
        measures: measures.to_vec(),
        reason: SanctionReason::Hostility,
        demand: SanctionDemand::HaltProgramme,
        with: vec![],
        exempt: true,
        secondary: false,
    }
}
fn sanction(target: &str, plan: SanctionsPlan) -> StrategyAction {
    trade(TradeOrder::Sanction {
        target: id(target),
        plan,
    })
}
fn lift(target: &str) -> StrategyAction {
    trade(TradeOrder::LiftSanctions { target: id(target) })
}
fn case<'a>(world: &'a World, by: &str, target: &str) -> Option<&'a SanctionsCase> {
    st(world).trade.case(&id(by), &id(target))
}
fn has_sanctions(world: &World, a: &str, b: &str) -> bool {
    st(world).has_pact(&id(a), &id(b), Pact::Sanctions)
}

#[test]
fn the_world_of_2000_opens_with_its_known_sanctions() {
    let (content, world) = campaign("USA");
    let cases = &st(&world).trade.sanctions;
    assert_eq!(cases.len(), 5);
    for c in cases {
        assert!(has_sanctions(&world, &c.by.0, &c.target.0));
        assert!(c.inherited(&content));
        assert_eq!(
            c.has(SanctionMeasure::Technology),
            st(&world).industry.labs.controls(&c.by, &c.target)
        );
    }
    assert!(case(&world, "GBR", "MMR").is_some());
    world.validate(&content).unwrap();
    round_trip(&world, &content);
}
#[test]
fn a_package_is_priced_for_both_sides_before_it_is_ordered() {
    use SanctionMeasure as M;
    let (content, mut world) = campaign("USA");
    let light = quote(
        &world,
        &content,
        &sanction("RUS", plan(&[M::Travel, M::Arms])),
    )
    .unwrap();
    let all = quote(&world, &content, &sanction("RUS", plan(M::ALL))).unwrap();
    assert!(all.influence > light.influence);
    let text = all.lines.join("\n");
    assert!(text.contains("Russia loses up to"), "{text}");
    assert!(text.contains("You lose up to"), "{text}");
    let price = |m: &[M]| world.sanctions_price(&content, &id("USA"), &id("RUS"), m, true);
    let (small, large) = (price(&[M::Travel, M::Arms]), price(M::ALL));
    assert!(large.target > small.target && large.own >= small.own);
    // The larger economy is hurt less.
    assert!(large.target_bps > large.own_bps);
    assert!(large.goods.iter().all(|(g, _)| *g != Good::Grain));
    let open = world.sanctions_price(&content, &id("USA"), &id("RUS"), M::ALL, false);
    assert!(open.target >= large.target);

    let before = world.infamy(&id("USA"));
    ok(
        &mut world,
        &content,
        sanction("RUS", plan(&[M::Travel, M::Arms])),
    );
    assert!(world.infamy(&id("USA")) > before);
    let c = case(&world, "USA", "RUS").unwrap();
    assert_eq!(c.measures, [M::Travel, M::Arms]);
    assert_eq!(
        relation(&mut world, "USA", "RUS").sanctioned_by,
        Some(id("USA"))
    );
    no(
        &mut world,
        &content,
        sanction("RUS", plan(&[M::Travel, M::Arms])),
        "in force today",
    );
    no(
        &mut world,
        &content,
        sanction("GBR", plan(&[M::Arms])),
        "ally",
    );
    no(
        &mut world,
        &content,
        sanction("CHN", plan(&[])),
        "at least one",
    );
}
#[test]
fn technology_measures_use_the_controls_of_the_laboratories() {
    use SanctionMeasure as M;
    let (content, mut world) = campaign("USA");
    let closed = |w: &World| st(w).industry.labs.controls(&id("USA"), &id("RUS"));
    let set = |on| {
        StrategyAction::Industry(IndustryOrder::Lab(LabOrder::SetControl {
            target: id("RUS"),
            on,
        }))
    };
    ok(
        &mut world,
        &content,
        sanction("RUS", plan(&[M::Technology])),
    );
    assert!(closed(&world));
    no(&mut world, &content, set(false), "include technology");
    // Taking the measure out of the package opens the laboratories again.
    ok(&mut world, &content, sanction("RUS", plan(&[M::Arms])));
    assert!(!closed(&world));
    // Controls set on their own outlive a package.
    ok(&mut world, &content, set(true));
    ok(
        &mut world,
        &content,
        sanction("RUS", plan(&[M::Technology])),
    );
    ok(&mut world, &content, lift("RUS"));
    assert!(closed(&world));
    ok(&mut world, &content, set(false));
    assert!(!closed(&world));
}
#[test]
fn the_plain_order_and_the_package_are_the_same_fact() {
    let (content, mut world) = campaign("CHN");
    let pact = StrategyAction::ProposePact {
        target: id("BRA"),
        pact: Pact::Sanctions,
    };
    ok(&mut world, &content, pact.clone());
    assert_eq!(
        case(&world, "CHN", "BRA").unwrap().measures,
        SanctionMeasure::ALL
    );
    assert!(quote(&world, &content, &pact).is_err());
    ok(
        &mut world,
        &content,
        StrategyAction::BreakPact {
            target: id("BRA"),
            pact: Pact::Sanctions,
        },
    );
    assert!(case(&world, "CHN", "BRA").is_none());
    assert!(!has_sanctions(&world, "CHN", "BRA"));
}
#[test]
fn both_sides_can_hold_sanctions_and_each_lifts_only_its_own() {
    use SanctionMeasure as M;
    let (content, mut world) = campaign("IRN");
    no(&mut world, &content, lift("USA"), "Only United States");
    let answer = |answer| {
        trade(TradeOrder::AnswerSanctions {
            by: id("USA"),
            answer,
        })
    };
    ok(&mut world, &content, answer(SanctionsAnswer::Retaliate));
    assert!(case(&world, "IRN", "USA").is_some());
    assert!(case(&world, "USA", "IRN").is_some());
    assert_eq!(
        relation(&mut world, "USA", "IRN").sanctioned_by,
        Some(id("USA"))
    );
    round_trip(&world, &content);
    // Answering in kind twice would file two packages for one pair.
    no(
        &mut world,
        &content,
        answer(SanctionsAnswer::Retaliate),
        "already in force",
    );
    ok(&mut world, &content, lift("USA"));
    assert!(has_sanctions(&world, "IRN", "USA"));
    assert!(case(&world, "USA", "IRN").is_some());
    // Losing the pact by any other road clears the packages too.
    let r = relation(&mut world, "USA", "IRN");
    r.pacts.retain(|p| *p != Pact::Sanctions);
    r.sanctioned_by = None;
    run_unchecked(&mut world, &content);
    assert!(case(&world, "USA", "IRN").is_none());
    // A pact without a package gets one.
    let r = relation(&mut world, "BRA", "IRN");
    r.pacts = vec![Pact::Sanctions];
    r.sanctioned_by = Some(id("BRA"));
    run(&mut world, &content, 1);
    assert!(case(&world, "BRA", "IRN").unwrap().has(M::FullTrade));
}
fn run_unchecked(world: &mut World, content: &Content) {
    // The edit above bypasses orders, so let one order reconcile the books.
    ok(
        world,
        content,
        sanction("JPN", plan(&[SanctionMeasure::Travel])),
    );
}
#[test]
fn partners_join_for_reasons_the_player_was_shown() {
    use SanctionMeasure as M;
    let (content, mut world) = campaign("USA");
    for c in ["GBR", "FRA", "DEU"] {
        opinion(&mut world, c, "RUS", -60);
    }
    opinion(&mut world, "IND", "RUS", 60);
    let mut p = plan(&[M::Travel, M::Arms]);
    let offers = world.sanction_partners(&content, &id("USA"), &id("RUS"), &p);
    let find = |c: &str| offers.iter().find(|o| o.0.0 == c).map(|o| &o.1).unwrap();
    assert!(find("GBR").accepted(), "{:?}", find("GBR"));
    assert!(!find("IND").accepted());
    assert!(find("GBR").reasons.len() >= 3);
    p.with = vec![id("GBR"), id("IND")];
    let q = ok(&mut world, &content, sanction("RUS", p.clone()));
    let text = q.lines.join("\n");
    assert!(text.contains("United Kingdom would join"), "{text}");
    assert!(text.contains("India would refuse"), "{text}");
    assert_eq!(case(&world, "GBR", "RUS").unwrap().led_by, Some(id("USA")));
    assert!(case(&world, "IND", "RUS").is_none());
    // The rest can be asked later, once.
    let ask = trade(TradeOrder::AskToJoin {
        target: id("RUS"),
        partner: id("IND"),
        favour: false,
    });
    ok(&mut world, &content, ask.clone());
    assert!(case(&world, "IND", "RUS").is_none());
    no(&mut world, &content, ask, "nothing new until");
    round_trip(&world, &content);
}
#[test]
fn pressure_builds_then_the_target_adapts_and_nobody_is_ruined() {
    let (content, mut world) = campaign("USA");
    opinion(&mut world, "USA", "BRA", -80);
    ok(
        &mut world,
        &content,
        sanction("BRA", plan(SanctionMeasure::ALL)),
    );
    let strength = |w: &World| w.sanction_strength(&content, case(w, "USA", "BRA").unwrap());
    let first = strength(&world);
    run(&mut world, &content, 180);
    let half = strength(&world);
    assert!(half > 2 * first, "{first} then {half}");
    run(&mut world, &content, 1100);
    let late = strength(&world);
    assert!(late < half && late > 0, "{half} then {late}");
    let c = case(&world, "USA", "BRA").unwrap();
    assert!(c.adapted > 300 && c.adapted <= 750);
    assert!(c.fatigue > 0);
    assert!(world.sanction_pain(&content, &id("BRA")) <= 90);
    round_trip(&world, &content);
}
#[test]
fn a_target_can_give_in_and_gets_its_trade_back() {
    let (content, mut world) = campaign("IRN");
    let give_in = trade(TradeOrder::AnswerSanctions {
        by: id("USA"),
        answer: SanctionsAnswer::Concede,
    });
    let q = ok(&mut world, &content, give_in);
    assert!(q.lines.iter().any(|l| l.contains("lifts its sanctions")));
    assert!(case(&world, "USA", "IRN").is_none());
    assert!(!has_sanctions(&world, "USA", "IRN"));
    assert!(!st(&world).industry.labs.controls(&id("USA"), &id("IRN")));
    world.validate(&content).unwrap();
}
#[test]
fn home_production_shortens_the_pain_and_costs_money() {
    let (content, mut world) = campaign("IRN");
    let answer = |a| {
        trade(TradeOrder::AnswerSanctions {
            by: id("USA"),
            answer: a,
        })
    };
    let q = ok(&mut world, &content, answer(SanctionsAnswer::Substitute));
    assert!(q.cash.0 > 0);
    no(
        &mut world,
        &content,
        answer(SanctionsAnswer::Substitute),
        "already running",
    );
    run(&mut world, &content, 300);
    if let Some(c) = case(&world, "USA", "IRN") {
        assert!(c.adapted > 500);
    }
}
#[test]
fn sanctions_reach_the_goods_market() {
    let (content, mut world) = campaign("CHN");
    // Japan buys from China until China stops trading with it.
    let (china, japan) = (id("CHN"), id("JPN"));
    let good = *Good::ALL
        .iter()
        .max_by_key(|g| world.trade_flow(&china, &japan, **g))
        .unwrap();
    let share = |w: &World| w.supplier_share(&content, &japan, &china, good);
    let before = share(&world);
    assert!(before > 0);
    let mut p = plan(SanctionMeasure::ALL);
    p.exempt = false;
    ok(&mut world, &content, sanction("JPN", p));
    run(&mut world, &content, 240);
    assert!(
        share(&world) < before / 2,
        "{before} then {}",
        share(&world)
    );
    // The estimate of what is at stake does not vanish with the trade.
    assert!(world.trade_flow(&china, &japan, good) > 0);
}
#[test]
fn producers_can_close_a_fuel_tap_together() {
    let (content, mut world) = campaign("SAU");
    for c in ["IRN", "RUS"] {
        opinion(&mut world, c, "JPN", -90);
        opinion(&mut world, c, "SAU", 70);
    }
    let with: Vec<CountryId> = world
        .coalition_partners(&content, &id("SAU"), &id("JPN"), Good::Oil)
        .into_iter()
        .filter(|(_, a)| a.accepted())
        .map(|(c, _)| c)
        .collect();
    assert!(with.contains(&id("IRN")), "{with:?}");
    let order = |target: &str, good, with| {
        trade(TradeOrder::EnergyCoalition {
            target: id(target),
            good,
            with,
        })
    };
    no(
        &mut world,
        &content,
        order("JPN", Good::Grain, with.clone()),
        "oil and gas",
    );
    let q = ok(&mut world, &content, order("JPN", Good::Oil, with.clone()));
    assert!(q.lines[0].contains("of its oil at first"), "{:?}", q.lines);
    for c in with.iter().chain([&id("SAU")]) {
        let e = &st(&world).industry.nations[c].embargoes;
        assert!(e.iter().any(|e| e.target.0 == "JPN" && e.good == Good::Oil));
        assert!(e.iter().all(|e| (240..=720).contains(&e.replace_days)));
    }
    round_trip(&world, &content);
}
#[test]
fn the_dependency_table_names_who_can_hurt_whom() {
    let (content, world) = campaign("JPN");
    let rows = world.reliance(&content, &id("JPN"));
    assert!(!rows.is_empty());
    for d in &rows {
        assert!(d.of_need <= d.of_imports && d.of_imports <= 1000);
        assert!((8..=24).contains(&d.months));
        assert_eq!(d.buyer.0, "JPN");
    }
    let pair = world.dependencies(&content, &id("JPN"), &id("SAU"));
    assert!(
        pair.iter()
            .any(|d| d.seller.0 == "SAU" && d.good == Good::Oil)
    );
}

fn draft(give: Vec<TradeArticle>, want: Vec<TradeArticle>) -> TreatyDraft {
    let wrap = |l: Vec<TradeArticle>| l.into_iter().map(TreatyArticle::Trade).collect();
    TreatyDraft {
        give: wrap(give),
        want: wrap(want),
        years: 5,
        favour: false,
    }
}
fn propose(target: &str, draft: TreatyDraft) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
        target: id(target),
        draft,
    })
}
fn oil(world: &World, percent: i32) -> TradeArticle {
    let today = st(world).industry.prices[Good::Oil.index()] / 100;
    TradeArticle::SupplyContract {
        good: Good::Oil,
        price: today * percent / 100,
    }
}
#[test]
fn a_supply_contract_takes_effect_and_keeps_its_price() {
    let (content, mut world) = campaign("JPN");
    opinion(&mut world, "JPN", "SAU", 80);
    let deal = draft(vec![TradeArticle::MostFavoured], vec![oil(&world, 110)]);
    let q = quote(&world, &content, &propose("SAU", deal.clone())).unwrap();
    let answer = q.acceptance.unwrap();
    assert!(answer.accepted(), "{answer:?}");
    assert!(world.contract_volume(&id("SAU"), &id("JPN"), Good::Oil) > 0);
    ok(&mut world, &content, propose("SAU", deal));
    // Nothing in it needs a parliament.
    assert!(st(&world).trade.pending.is_empty());
    assert_eq!(world.trade_deals(&id("JPN")).len(), 1);
    round_trip(&world, &content);
}
#[test]
fn a_poor_price_is_refused_and_met_with_a_better_one() {
    let (content, mut world) = campaign("JPN");
    opinion(&mut world, "JPN", "SAU", 40);
    let silly = draft(vec![], vec![oil(&world, 200)]);
    no(
        &mut world,
        &content,
        propose("SAU", silly),
        "Nobody signs at",
    );
    let mean = draft(vec![], vec![oil(&world, 70)]);
    let answer = world.treaty_answer(&content, "JPN", "SAU", &mean);
    assert!(!answer.0.accepted(), "{:?}", answer.0);
    let next = answer.1.expect("a counter-offer");
    assert_ne!(next, mean);
    ok(&mut world, &content, propose("SAU", next));
    assert_eq!(world.trade_deals(&id("JPN")).len(), 1);
}
trait Answer {
    fn treaty_answer(
        &self,
        content: &Content,
        from: &str,
        to: &str,
        draft: &TreatyDraft,
    ) -> (Acceptance, Option<TreatyDraft>);
}
impl Answer for World {
    fn treaty_answer(
        &self,
        content: &Content,
        from: &str,
        to: &str,
        draft: &TreatyDraft,
    ) -> (Acceptance, Option<TreatyDraft>) {
        let q = self
            .strategy_quote(content, &id(from), &propose(to, draft.clone()))
            .unwrap();
        (
            q.acceptance.unwrap(),
            self.treaty_counter(content, &id(from), &id(to), draft),
        )
    }
}
/// A free trade agreement between two willing democracies, signed but not approved.
fn pending(player: &str, other: &str) -> (Content, World, u64) {
    let (content, mut world) = campaign(player);
    opinion(&mut world, player, other, 95);
    let deal = draft(vec![TradeArticle::FreeTrade], vec![]);
    ok(&mut world, &content, propose(other, deal));
    let p = &st(&world).trade.pending;
    assert_eq!(p.len(), 1);
    let deal = p[0].id;
    (content, world, deal)
}
#[test]
fn free_trade_waits_for_both_parliaments() {
    let (content, mut world, deal) = pending("USA", "GBR");
    assert_eq!(st(&world).trade.pending[0].voters.len(), 2);
    assert!(world.trade_deals(&id("USA")).is_empty());
    no(
        &mut world,
        &content,
        propose("GBR", draft(vec![TradeArticle::MostFavoured], vec![])),
        "before parliament",
    );
    let back = trade(TradeOrder::BackDeal { deal });
    for _ in 0..MAX_LOBBYING {
        ok(&mut world, &content, back.clone());
    }
    no(&mut world, &content, back, "every argument");
    round_trip(&world, &content);
    run(&mut world, &content, APPROVAL_DAYS);
    assert!(st(&world).trade.pending.is_empty());
    let signed = world.trade_deals(&id("USA")).len();
    let told = world
        .events
        .iter()
        .any(|e| e.text.contains("rejects the trade deal"));
    assert!(signed == 1 || told, "the vote has a visible result");
}
#[test]
fn a_deal_can_be_dropped_before_the_vote() {
    let (content, mut world, deal) = pending("USA", "GBR");
    ok(
        &mut world,
        &content,
        trade(TradeOrder::WithdrawDeal { deal }),
    );
    assert!(st(&world).trade.pending.is_empty());
    no(
        &mut world,
        &content,
        trade(TradeOrder::WithdrawDeal { deal }),
        "no longer waiting",
    );
}
#[test]
fn deals_have_winners_and_losers_at_home() {
    let (content, world) = campaign("USA");
    let free = [TreatyArticle::Trade(TradeArticle::FreeTrade)];
    let rows = world.deal_sectors(&id("USA"), &id("JPN"), &free, &[]);
    assert!(rows.iter().any(|r| r.1 > 0));
    assert!(rows.iter().any(|r| r.1 < 0));
    let odds = world.approval_odds(&content, &id("USA"), &id("JPN"), &free, &[], 0);
    assert!((5..=95).contains(&World::approval_chance(&odds)));
}
fn disputed() -> (Content, World, u64) {
    let (content, mut world) = campaign("JPN");
    opinion(&mut world, "JPN", "SAU", 80);
    let deal = draft(vec![TradeArticle::MostFavoured], vec![oil(&world, 110)]);
    ok(&mut world, &content, propose("SAU", deal));
    let raise = StrategyAction::Industry(IndustryOrder::SetTariff {
        good: Good::Oil,
        percent: 20,
    });
    ok(&mut world, &content, raise);
    let d = &st(&world).trade.disputes;
    assert_eq!(d.len(), 1);
    assert_eq!(
        (d[0].by.0.as_str(), d[0].against.0.as_str()),
        ("SAU", "JPN")
    );
    let dispute = d[0].id;
    (content, world, dispute)
}
#[test]
fn a_broken_promise_becomes_a_dispute_that_can_be_settled() {
    for settlement in [DisputeSettlement::Comply, DisputeSettlement::Compensate] {
        let (content, mut world, dispute) = disputed();
        round_trip(&world, &content);
        let q = ok(
            &mut world,
            &content,
            trade(TradeOrder::SettleDispute {
                dispute,
                settlement,
            }),
        );
        let tariff = st(&world).industry.nations[&id("JPN")].tariffs[Good::Oil.index()];
        match settlement {
            DisputeSettlement::Comply => assert_eq!(tariff, 0),
            DisputeSettlement::Compensate => assert!(tariff == 20 && q.cash.0 > 0),
        }
        assert!(st(&world).trade.disputes.is_empty());
        assert_eq!(world.trade_deals(&id("JPN")).len(), 1);
    }
}
#[test]
fn an_ignored_dispute_ends_the_treaty() {
    let (content, mut world, _) = disputed();
    run(&mut world, &content, DISPUTE_DAYS + 1);
    assert!(st(&world).trade.disputes.is_empty());
    assert!(world.trade_deals(&id("JPN")).is_empty());
}
#[test]
fn heavy_sanctions_end_trade_agreements_and_deals() {
    let (content, mut world) = campaign("JPN");
    opinion(&mut world, "JPN", "SAU", 80);
    let deal = draft(vec![TradeArticle::MostFavoured], vec![oil(&world, 110)]);
    ok(&mut world, &content, propose("SAU", deal));
    let q = ok(
        &mut world,
        &content,
        sanction("SAU", plan(SanctionMeasure::ALL)),
    );
    assert!(q.lines.iter().any(|l| l.contains("Breaks your trade deal")));
    assert!(world.trade_deals(&id("JPN")).is_empty());
}
#[test]
fn a_campaign_with_sanctions_and_deals_replays_exactly() {
    let (content, mut world) = campaign("GBR");
    ok(
        &mut world,
        &content,
        sanction("RUS", plan(&[SanctionMeasure::Finance])),
    );
    let mut twin = world.clone();
    for _ in 0..4 {
        run(&mut world, &content, 90);
        let bytes = persistence::encode(&twin, &content).unwrap();
        twin = persistence::decode(&bytes, &content).unwrap();
        run(&mut twin, &content, 90);
        assert_eq!(world.hash(), twin.hash());
    }
    assert_eq!(world, twin);
}
#[test]
fn earlier_packs_know_nothing_of_trade_orders() {
    let content = Content::bundled().unwrap();
    let player = content.countries[0].id.clone();
    let mut world = World::new(&content, player, 2000).unwrap();
    assert!(world.trade_state().is_none());
    assert!(
        world
            .issue(
                &content,
                Action::Strategy {
                    action: lift("USA")
                }
            )
            .is_err()
    );
}
/// Contracts are audited once a month of play, whatever the length of a step.
#[test]
fn a_forged_contract_history_is_found_within_a_month_of_single_days() {
    let (content, mut world) = campaign("GBR");
    world.advance(&content, DaySpan::new(3)).unwrap();
    let forged = &mut world.production.as_mut().unwrap().countries;
    let goods = &mut forged.get_mut(&id("GBR")).unwrap().inventory.positions;
    goods.values_mut().next().unwrap().totals.imported.0 += 1;
    // A saved campaign is always read in full.
    assert!(world.validate(&content).is_err());
    let mut long = world.clone();
    assert!(long.advance(&content, DaySpan::new(30)).is_err());
    assert!((0..31).any(|_| world.advance(&content, DaySpan::new(1)).is_err()));
}
