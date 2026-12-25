use super::*;

fn world(seed: u64, code: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId(code.into()), seed).unwrap();
    (content, world)
}
fn rate(w: &mut World, id: &CountryId, rate: i32) {
    let p = w.st_mut().finance.nations.get_mut(id).unwrap();
    p.bank.rate = rate;
    p.expected_inflation = ORDINARY_INFLATION;
}
/// Months until the first crash of the country's own under fixed policy, if any. Only the
/// bubbles move, so that nothing but policy and chance can make the difference.
fn months_to_crash(
    content: &Content,
    base: &World,
    seed: u64,
    policy: impl Fn(&mut World),
) -> Option<u32> {
    let mut w = base.clone();
    w.seed = seed;
    let me = w.player.clone();
    let ids = [me.clone()];
    for month in 1..=180 {
        w.day = CampaignDay::new(month * 30);
        w.st_mut().finance.climate = CreditClimate::Normal;
        policy(&mut w);
        w.bubbles_monthly(content, &ids);
        w.bubbles_validate().unwrap();
        let r = w.price_bubbles(&me);
        if r.shares.burst.is_some() || r.homes.burst.is_some() {
            return Some(month);
        }
    }
    None
}
fn careful(w: &mut World) {
    let me = w.player.clone();
    rate(w, &me, NEUTRAL_RATE + 25);
    w.bubbles_mut(&me).supervision = BankSupervision::Strict;
}
fn reckless(w: &mut World) {
    let me = w.player.clone();
    rate(w, &me, 50);
    w.bubbles_mut(&me).supervision = BankSupervision::Light;
}

#[test]
fn careful_policy_avoids_the_crash_and_reckless_policy_usually_meets_it() {
    for code in ["USA", "GBR", "IND"] {
        let (content, base) = world(1, code);
        let mut crashed = vec![];
        for seed in 1..=60 {
            assert_eq!(
                months_to_crash(&content, &base, seed, careful),
                None,
                "{code}, seed {seed}"
            );
            crashed.extend(months_to_crash(&content, &base, seed, reckless));
        }
        assert!(crashed.len() >= 48, "{code}: {} of 60", crashed.len());
        // Chance picks the month: no year is written down anywhere.
        let years: BTreeSet<u32> = crashed.iter().map(|m| m / 12).collect();
        assert!(years.len() >= 3, "{code}: {years:?}");
        let most = (years.iter())
            .map(|y| crashed.iter().filter(|m| *m / 12 == *y).count())
            .max();
        assert!(
            most.unwrap() * 10 <= crashed.len() * 7,
            "{code}: {crashed:?}"
        );
    }
}

#[test]
fn a_bubble_can_be_let_down_after_the_warning() {
    let (content, base) = world(1, "USA");
    let me = base.player.clone();
    let warned = |w: &World| {
        let r = w.price_bubbles(&me);
        r.shares.warned || r.homes.warned
    };
    let mut saved = 0;
    for seed in 1..=40 {
        let turned = std::cell::Cell::new(false);
        let crash = months_to_crash(&content, &base, seed, |w| {
            if warned(w) {
                turned.set(true);
            }
            if turned.get() {
                careful(w);
                w.bubbles_mut(&me).levy = true;
            } else {
                reckless(w);
            }
        });
        assert!(turned.get());
        saved += i32::from(crash.is_none());
    }
    assert!(saved >= 36, "{saved} of 40");
}

#[test]
fn a_warning_brings_the_card_and_an_answer_cools_prices() {
    let (content, mut w) = world(3, "USA");
    let me = w.player.clone();
    w.bubbles_mut(&me).shares.heat = 520;
    w.bubbles_monthly(&content, std::slice::from_ref(&me));
    assert!(w.price_bubbles(&me).shares.warned);
    let run = |w: &World| {
        let l = w.ledger(&me).unwrap();
        l.runs
            .iter()
            .map(|r| (r.chain.clone(), r.step.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(&w), [("world_boom".to_string(), "bubble".to_string())]);
    w.stories_validate().unwrap();
    // The card names what each answer does to prices.
    let (chain, step) = read_key("story:world_boom:bubble").unwrap();
    let card = w.story_card(&content, &me, chain, step);
    let told = |at: usize| {
        card.options[at]
            .tags
            .iter()
            .any(|t| t.text.contains("share prices"))
    };
    assert!(told(0) && told(1) && !told(2) && told(3));
    let before = w.price_bubbles(&me).shares.heat;
    w.story_answer(&content, &me, "story:world_boom:bubble", 3, false);
    assert_eq!(w.price_bubbles(&me).shares.heat, before - 60);
    // A card is dropped once prices have calmed down.
    w.bubbles_mut(&me).shares.heat = 100;
    assert!(w.bubble_passed(&me, "world_boom", "bubble"));
}

#[test]
fn a_crash_reaches_partners_by_exposure_and_strict_rules_soften_it() {
    let (content, base) = world(5, "USA");
    let (me, partner, small) = (
        base.player.clone(),
        CountryId("CAN".into()),
        CountryId("CUB".into()),
    );
    let income = |w: &World, id: &CountryId| -> i32 {
        (w.nation(id).modifiers.iter())
            .filter(|m| m.source.starts_with("Fall in house prices"))
            .map(|m| m.growing_to.unwrap_or(m.amount))
            .sum()
    };
    let crash = |level: BankSupervision| {
        let mut w = base.clone();
        let r = w.bubbles_mut(&me);
        r.homes.heat = 900;
        r.supervision = level;
        w.bubble_bursts(&content, &me, BubbleKind::Homes);
        w.stories_validate().unwrap();
        w
    };
    let light = crash(BankSupervision::Light);
    let strict = crash(BankSupervision::Strict);
    assert!(income(&light, &me) < income(&strict, &me));
    assert!(income(&light, &partner) < 0);
    assert!(income(&light, &me) < income(&light, &partner));
    assert!(income(&light, &partner) <= income(&light, &small));
    assert_eq!(light.st().finance.climate, CreditClimate::Crunch);
    assert!(light.price_bubbles(&me).homes.heat < BUBBLE_WARNING);
    let runs = &light.ledger(&me).unwrap().runs;
    assert!(runs.iter().any(|r| r.chain == "world_crash"));
}

#[test]
fn no_crash_story_comes_without_a_bubble() {
    for chain in ["world_crash", "share_crash", "homes_warning"] {
        assert!(waits_for_a_bubble(chain) && find_chain(chain).is_some());
    }
    for (chain, step, option, ..) in ANSWERS {
        let step = find_chain(chain).unwrap().step(step).unwrap();
        assert!(step.choices.len() > *option);
    }
}

#[test]
fn a_warning_replaces_the_open_card_of_the_same_story() {
    let (content, mut w) = world(3, "USA");
    let me = w.player.clone();
    let boom = find_chain("world_boom").unwrap();
    w.begin(&me, boom, 0, None);
    w.open_story(&content, boom.id, boom.steps[0].id);
    assert!(!w.st().decisions.is_empty());
    w.bubble_warns(&content, &me, BubbleKind::Shares);
    assert!(w.st().decisions.is_empty());
    w.stories_validate().unwrap();
    // The same warning twice leaves an open card alone.
    w.open_story(&content, "world_boom", "bubble");
    w.bubble_warns(&content, &me, BubbleKind::Shares);
    assert_eq!(w.st().decisions.len(), 1);
    w.stories_validate().unwrap();
    // A story that ends takes its card along.
    w.end_story(&me, "world_boom");
    assert!(w.st().decisions.is_empty());
    w.stories_validate().unwrap();
}
