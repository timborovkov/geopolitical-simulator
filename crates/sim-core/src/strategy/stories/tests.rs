use super::*;

const RULES: [Rule; 6] = [VOTE, PARTY, CROWN, CLERGY, JUNTA, PERSON];
/// Icons the desktop client can draw.
const ICONS: &[&str] = &[
    "coins",
    "lightning",
    "grains",
    "package",
    "vault",
    "megaphone",
    "graduation",
    "users",
    "people",
    "user",
    "book",
    "scales",
    "briefcase",
    "handshake",
    "heart",
    "ear",
    "globe",
    "shield",
    "airplane",
    "anchor",
    "target",
    "crown",
    "music",
    "cpu",
    "flag",
    "factory",
    "warning",
    "trophy",
    "chart",
    "bars",
    "house",
    "map",
    "bank",
    "gavel",
    "scroll",
    "gear",
    "search",
    "clock",
    "star",
    "sword",
    "medal",
    "skull",
    "fire",
    "fist",
    "eye",
    "envelope",
    "buildings",
    "mountains",
    "smiley",
    "detective",
    "aid",
    "prohibit",
    "peace",
    "dove",
    "boat",
    "jeep",
    "path",
    "newspaper",
    "compass",
    "bell",
    "hourglass",
    "calendar",
    "rocket",
    "seal",
    "drop",
    "waves",
    "tractor",
    "medic",
    "flask",
    "atom",
    "crosshair",
    "lock",
];
fn rules_of(chain: &Chain) -> impl Iterator<Item = Rule> {
    let all = chain.rules();
    RULES.into_iter().filter(move |r| r & all != 0)
}
fn of_nation(chain: &Chain, id: &CountryId) -> bool {
    matches!(chain.scope, Scope::Nation(n) if n == id.0)
}
fn regime_of(rule: Rule) -> Regime {
    match rule {
        VOTE => Regime::Parliamentary,
        PARTY => Regime::SingleParty,
        CROWN => Regime::AbsoluteMonarchy,
        CLERGY => Regime::Theocracy,
        JUNTA => Regime::Military,
        _ => Regime::Personalist,
    }
}
fn effects_of(c: &Choice) -> impl Iterator<Item = Fx> {
    let (good, bad) = c.gamble.map_or((&[][..], &[][..]), |g| (g.good, g.bad));
    c.sure.iter().chain(good).chain(bad).copied()
}
fn every_choice() -> impl Iterator<Item = (&'static Chain, &'static Step, &'static Choice)> {
    chains().flat_map(|c| {
        c.steps
            .iter()
            .flat_map(move |s| s.choices.iter().map(move |o| (c, s, o)))
    })
}

#[test]
fn every_power_and_every_system_of_rule_has_its_own_stories() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    for n in &rules.nations {
        let own: Vec<_> = chains().filter(|c| of_nation(c, &n.country)).collect();
        assert!(own.len() >= 4, "{}: {}", n.country.0, own.len());
        assert!(own.iter().filter(|c| c.steps.len() >= 3).count() >= 3);
        // Something is left to tell in the second decade.
        let late = |c: &&&Chain| {
            (c.cause.iter()).any(|f| matches!(f, If::Over(Gauge::Course, y) if *y >= 7))
        };
        assert!(own.iter().any(|c| late(&c)), "{}", n.country.0);
    }
    for rule in RULES {
        let own = chains().filter(|c| matches!(c.scope, Scope::System(r) if r == rule));
        assert!(own.count() >= 2, "{rule}");
    }
    assert!(chains().filter(|c| c.scope == Scope::World).count() >= 7);
}

#[test]
fn every_chapter_is_reachable_and_every_story_ends_under_every_fitting_rule() {
    let mut ids = BTreeSet::new();
    for chain in chains() {
        assert!(ids.insert(chain.id), "{} twice", chain.id);
        assert!((2..=5).contains(&chain.steps.len()), "{}", chain.id);
        let names: BTreeSet<_> = chain.steps.iter().map(|s| s.id).collect();
        assert_eq!(names.len(), chain.steps.len(), "{}", chain.id);
        for rule in rules_of(chain) {
            // Follow every answer; steps only ever lead further down the table, so no
            // story can run in circles.
            let mut reached = BTreeSet::from([0]);
            for (at, step) in chain.steps.iter().enumerate() {
                let open: Vec<_> = step.choices.iter().filter(|c| c.rule & rule != 0).collect();
                let here = format!("{} / {} / {rule}", chain.id, step.id);
                assert!(reached.contains(&at), "{here}: nobody gets there");
                assert!(
                    (2..=4).contains(&open.len()),
                    "{here}: {} answers",
                    open.len()
                );
                assert!(
                    open.iter().any(|c| c.influence == 0 && c.cash == 0),
                    "{here}: nothing a broke government could say"
                );
                assert!(step.silence(rule).is_some());
                for c in open {
                    for (next, from, to) in [c.next, c.other].into_iter().flatten() {
                        let to_at = chain.steps.iter().position(|s| s.id == next);
                        let to_at = to_at.unwrap_or_else(|| panic!("{here}: no chapter {next}"));
                        assert!(to_at > at, "{here}: goes back to {next}");
                        assert!(from >= 30 && to > from, "{here}: {from}..{to}");
                        reached.insert(to_at);
                    }
                }
            }
        }
    }
}

#[test]
fn every_consequence_names_something_that_exists() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let power = |code: &str| rules.nation(&CountryId(code.into())).is_some();
    let marks: BTreeSet<_> = every_choice().filter_map(|(_, _, c)| c.mark).collect();
    let fact = |f: &If| match f {
        If::Did(m) => assert!(marks.contains(m), "mark {m} is never set"),
        If::Likes(c, _) | If::Dislikes(c, _) => assert!(power(c), "{c}"),
        _ => {}
    };
    for chain in chains() {
        if let Scope::Nation(code) = chain.scope {
            assert!(power(code), "{code}");
        }
        chain
            .cause
            .iter()
            .chain(chain.drive.iter().map(|(f, _)| f))
            .for_each(fact);
        for step in chain.steps {
            step.echoes.iter().for_each(|(f, _)| fact(f));
        }
        if chain.scope == Scope::World {
            // One story begins for everybody, so only the world itself can cause it.
            for f in chain.cause.iter().chain(chain.drive.iter().map(|(f, _)| f)) {
                let parts = match f {
                    If::Either(facts) => *facts,
                    one => std::slice::from_ref(one),
                };
                assert!(
                    parts.iter().all(|f| matches!(
                        f,
                        If::Over(Gauge::Tension, _)
                            | If::Under(Gauge::Tension, _)
                            | If::Hot(..)
                            | If::Cool(..)
                            | If::Dear(..)
                            | If::Cheap(..)
                    )),
                    "{}: {f:?}",
                    chain.id
                );
            }
        }
    }
    let mut wrong = vec![];
    for (chain, step, c) in every_choice() {
        let here = format!("{} / {} / {}", chain.id, step.id, c.label);
        assert!(
            (0..=60).contains(&c.influence) && (0..=60).contains(&c.cash),
            "{here}"
        );
        if let Some(g) = c.gamble {
            assert!((20..=80).contains(&g.percent), "{here}: {}%", g.percent);
            g.swings.iter().for_each(|(f, by, why)| {
                fact(f);
                assert!(by.abs() <= 45 && !why.is_empty(), "{here}");
            });
        }
        for fx in effects_of(c) {
            let ok = match fx {
                Fx::With(code, v) => {
                    (code == "all" && v.abs() <= 5) || (power(code) && v.abs() <= 30)
                }
                Fx::Trust(code, _) | Fx::Sanction(code) | Fx::Relief(code) => power(code),
                Fx::Region(r, v) => rules.regions.contains_key(r) && v.abs() <= 10,
                Fx::Land(m, ..) => rules.minor(m).is_some() || rules.is_promoted(m),
                Fx::Now(kind, v) => !kind.lasting() && v.abs() <= 90,
                Fx::For(kind, v, days) => {
                    kind.lasting() && v.abs() <= 60 && (30..=3650).contains(&days)
                }
                Fx::Plant(_, v) => v.abs() <= 3,
                Fx::Science(v) => (1..=150).contains(&v),
                Fx::Legit(v) | Fx::Unrest(v) | Fx::Mood(_, v) | Fx::Loyal(v) => v.abs() <= 16,
                Fx::Votes(v) => v.abs() <= 20,
                Fx::Infamy(v) => (0..=15).contains(&v),
                Fx::People(_, v) => v.abs() <= 15,
                Fx::Heir(v) | Fx::Heat(_, v) => v.abs() <= 40,
            };
            if !ok {
                wrong.push(format!("{here}: {fx:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_card_is_written_out_in_plain_words() {
    let sentence = |here: &str, text: &str| {
        assert!(text.len() >= 4, "{here}: {text:?}");
        assert_eq!(text, text.trim(), "{here}");
        assert!(text.ends_with(['.', '?', '!', '…']), "{here}: {text}");
        assert!(
            text.starts_with(|c: char| c.is_uppercase() || c == '{'),
            "{here}: {text}"
        );
        for bad in ["  ", "--", "—", "TODO", "_", "::", " ,", " ."] {
            assert!(!text.contains(bad), "{here}: {bad:?} in {text}");
        }
        for word in text.split('{').skip(1) {
            assert!(
                word.starts_with("place}") || word.starts_with("country}"),
                "{here}"
            );
        }
    };
    let title = |here: &str, text: &str| {
        assert!((3..=60).contains(&text.chars().count()), "{here}: {text}");
        assert!(!text.ends_with('.'), "{here}: {text}");
    };
    for chain in chains() {
        title(chain.id, chain.title);
        for step in chain.steps {
            let here = format!("{} / {}", chain.id, step.id);
            title(&here, step.title);
            assert!(ICONS.contains(&step.icon), "{here}: icon {}", step.icon);
            assert!(
                (80..=560).contains(&step.text.len()),
                "{here}: {}",
                step.text.len()
            );
            sentence(&here, step.text);
            step.echoes
                .iter()
                .for_each(|(_, line)| sentence(&here, line));
            if chain.scope != Scope::World {
                assert!(!step.text.contains("{place}"), "{here}");
            }
            let mut labels = BTreeSet::new();
            for c in step.choices {
                title(&here, c.label);
                sentence(&here, c.text);
                assert!(labels.insert(c.label), "{here}: {} twice", c.label);
                assert!(c.text.len() <= 160, "{here}: {}", c.text);
            }
        }
    }
}

#[test]
fn answers_are_trade_offs_and_differ_by_system_of_rule() {
    let mut presents = vec![];
    for (chain, step, c) in every_choice() {
        let here = format!("{} / {} / {}", chain.id, step.id, c.label);
        // Whatever costs something also does something.
        if c.influence > 0 || c.cash > 0 {
            assert!(effects_of(c).next().is_some(), "{here}");
        }
        // A free answer with a good side also has a bad one, or stays small.
        if c.influence == 0 && c.cash == 0 && c.gamble.is_none() && c.next.is_none() {
            let gain: i32 = c.sure.iter().map(|f| rough(*f).max(0)).sum();
            let loss: i32 = c.sure.iter().map(|f| rough(*f).min(0)).sum();
            if loss == 0 && gain > 60 {
                presents.push(format!("{here}: free gain of {gain}"));
            }
        }
    }
    assert!(presents.is_empty(), "{presents:#?}");
    let differ = |c: &&Chain| {
        c.steps
            .iter()
            .any(|s| s.choices.iter().any(|o| o.rule != ANY))
    };
    let own: BTreeSet<_> = chains()
        .filter(differ)
        .filter_map(|c| match c.scope {
            Scope::Nation(code) => Some(code),
            _ => None,
        })
        .collect();
    assert_eq!(own.len(), 15 + added_powers().count(), "{own:?}");
}
/// A crude common scale, only good enough to catch a present without a price.
fn rough(fx: Fx) -> i32 {
    match fx {
        Fx::Now(EffectKind::Tension, v) | Fx::Unrest(v) | Fx::Heat(_, v) | Fx::Infamy(v) => -v * 3,
        Fx::Now(EffectKind::Approval | EffectKind::Administration, v) => v * 5,
        Fx::Now(_, v) | Fx::For(_, v, _) => v * 2,
        Fx::Votes(v) => v,
        Fx::With("all", v) => v * 6,
        Fx::With(_, v) | Fx::Trust(_, v) | Fx::Land(_, v, _) | Fx::Region(_, v) => v * 2,
        Fx::Legit(v) | Fx::Loyal(v) => v * 4,
        Fx::Mood(_, v) | Fx::People(_, v) | Fx::Heir(v) => v * 2,
        Fx::Plant(_, v) => v * 8,
        Fx::Science(v) => v / 3,
        Fx::Sanction(_) => -40,
        Fx::Relief(_) => 20,
    }
}

/// Put one chapter on the player's desk, with money for every answer.
fn on_the_desk(content: &Content, base: &World, chain: &Chain, step: &Step) -> World {
    let mut w = base.clone();
    let me = w.player.clone();
    let day = w.day;
    let region = (chain.scope == Scope::World).then(|| "africa".to_string());
    let l = w.ledger_mut(&me);
    *l = StoryLedger::default();
    l.runs.push(StoryRun {
        chain: chain.id.into(),
        step: step.id.into(),
        chapter: 1,
        since: day,
        due: day,
        region,
    });
    w.st_mut().decisions.clear();
    w.open_story(content, chain.id, step.id);
    w
}
fn rich(w: &mut World, id: &CountryId) {
    w.nation_mut(id).influence = 20_000;
}

#[test]
fn every_answer_of_every_card_can_be_given_and_leads_on() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut answered = 0;
    let mut seen = BTreeSet::new();
    for n in &content.strategy.as_ref().unwrap().nations {
        let mut base = World::new(&content, n.country.clone(), 5).unwrap();
        base.advance(&content, DaySpan::new(60)).unwrap();
        for chain in chains() {
            let own = of_nation(chain, &n.country);
            // Shared stories are told once per system; one power stands for all.
            if !own && (n.country.0 != "BRA" || matches!(chain.scope, Scope::Nation(_))) {
                continue;
            }
            for rule in rules_of(chain) {
                let mut base = base.clone();
                let me = base.player.clone();
                rich(&mut base, &me);
                let p = base.st_mut().politics.countries.get_mut(&me).unwrap();
                if rule_of(&p.regime) != rule {
                    p.regime = regime_of(rule);
                }
                for step in chain.steps {
                    let desk = on_the_desk(&content, &base, chain, step);
                    let pending = desk.st().decisions[0].clone();
                    let card = desk.decision_card(&content, &pending).unwrap();
                    let here = format!("{} / {} / {rule}", chain.id, step.id);
                    assert_eq!(
                        card.options.iter().filter(|o| o.silent).count(),
                        1,
                        "{here}"
                    );
                    let words = std::iter::once(&card.text)
                        .chain(card.options.iter().map(|o| &o.text))
                        .chain(
                            card.options
                                .iter()
                                .flat_map(|o| o.tags.iter().map(|t| &t.text)),
                        );
                    for w in words {
                        assert!(!w.is_empty() && !w.contains('{'), "{here}: {w}");
                    }
                    for o in &card.options {
                        let c = &step.choices[o.index];
                        // Everything but a plain refusal says what it does.
                        if c.influence + c.cash > 0 {
                            assert!(!o.tags.is_empty(), "{here}: {}", o.label);
                        }
                        if let Some(odds) = &o.odds {
                            assert!((5..=95).contains(&odds.percent), "{here}");
                            assert!(!odds.reasons.is_empty(), "{here}");
                            assert!(!(odds.good.is_empty() && odds.bad.is_empty()), "{here}");
                        }
                        let order = StrategyAction::ResolveDecision {
                            decision: pending.id,
                            option: o.index,
                        };
                        let quote = desk.strategy_quote(&content, &desk.player, &order);
                        if c.cash == 0 {
                            quote
                                .as_ref()
                                .unwrap_or_else(|e| panic!("{here}: {}: {e}", o.label));
                        }
                        let mut after = desk.clone();
                        after.st_mut().decisions.clear();
                        after.resolve_story(&content, &pending.event, o.index, false);
                        let ends = c.next.is_none() || c.other.is_none();
                        let l = after.ledger(&me).unwrap();
                        assert_eq!(l.runs.len() + l.ended.len(), 1, "{here}");
                        assert!(ends || l.runs.len() == 1, "{here}");
                        after.stories_validate().unwrap();
                        answered += 1;
                        seen.insert((chain.id, step.id, o.index));
                    }
                    for (index, c) in step.choices.iter().enumerate() {
                        if c.rule & rule == 0 {
                            let order = StrategyAction::ResolveDecision {
                                decision: pending.id,
                                option: index,
                            };
                            assert!(
                                desk.strategy_quote(&content, &me, &order).is_err(),
                                "{here}"
                            );
                        }
                    }
                }
            }
        }
    }
    let all = every_choice().count();
    assert_eq!(seen.len(), all, "some answers were never on a card");
    assert!(answered > all);
}

#[test]
fn a_story_ends_when_its_system_of_rule_does() {
    let content = Content::grand_strategy_bundled().unwrap();
    let base = World::new(&content, CountryId("CUB".into()), 1).unwrap();
    let chain = find_chain("party_congress").unwrap();
    let mut w = on_the_desk(&content, &base, chain, &chain.steps[1]);
    let me = w.player.clone();
    assert_eq!(w.st().decisions.len(), 1);
    w.close_misfits(&me);
    assert_eq!(w.st().decisions.len(), 1, "still a single-party state");
    w.st_mut().politics.countries.get_mut(&me).unwrap().regime = Regime::Parliamentary;
    w.close_misfits(&me);
    assert!(w.st().decisions.is_empty());
    assert!(w.ledger(&me).unwrap().runs.is_empty());
    w.stories_validate().unwrap();
}

#[test]
fn stories_about_a_place_name_countries_of_this_world_and_reach_most_of_them() {
    let content = Content::grand_strategy_world().unwrap();
    let nations = &content.strategy.as_ref().unwrap().nations;
    let mut homes: BTreeMap<&str, usize> = BTreeMap::new();
    for chain in places::CHAINS {
        let Some(If::Among(codes)) = chain.cause.first() else {
            panic!("{}: no place", chain.id);
        };
        assert!(codes.len() >= 3, "{}", chain.id);
        assert!(codes.is_sorted(), "{}", chain.id);
        for code in *codes {
            let known = nations.iter().any(|n| n.country.0 == *code);
            assert!(known, "{}: {code}", chain.id);
            *homes.entry(code).or_default() += 1;
        }
    }
    // Two countries in three have a story about their own land.
    assert!(homes.len() * 3 >= nations.len() * 2, "{}", homes.len());
}

#[test]
fn a_story_about_this_kind_of_country_comes_before_one_that_fits_anybody() {
    let content = Content::grand_strategy_bundled().unwrap();
    let (mut close, mut general, mut firsts) = (0, 0, BTreeSet::new());
    for seed in 0..12 {
        for code in ["SAU", "GBR", "PAK"] {
            let mut w = World::new(&content, CountryId(code.into()), seed).unwrap();
            let me = w.player.clone();
            for day in (50..4_000).step_by(30) {
                w.day = CampaignDay::new(day);
                w.start_story(&content, &me);
                if let Some(r) = w.ledger(&me).and_then(|l| l.runs.first()) {
                    let chain = find_chain(&r.chain).unwrap();
                    let anyone = shared::CHAINS.iter().any(|c| c.id == chain.id);
                    *(if anyone { &mut general } else { &mut close }) += 1;
                    firsts.insert(format!("{code}:{}", r.chain));
                    break;
                }
            }
        }
    }
    assert!(close >= 33 && general <= 3, "{close} against {general}");
    // The same country does not open with the same story in every campaign.
    assert!(firsts.len() >= 9, "{firsts:?}");
}

#[test]
fn a_world_story_asks_only_the_governments_it_concerns() {
    let content = Content::grand_strategy_bundled().unwrap();
    for (id, facts) in world::CONCERNS {
        assert!(find_chain(id).is_some_and(|c| c.scope == Scope::World));
        assert!(!facts.is_empty(), "{id}");
    }
    let mut asked = BTreeMap::<String, usize>::new();
    for seed in 0..12 {
        let mut w = World::new(&content, CountryId("GBR".into()), seed).unwrap();
        w.st_mut().tension = 50;
        let ids: Vec<CountryId> = w.st().nations.keys().cloned().collect();
        for day in (400..1_400).step_by(30) {
            w.day = CampaignDay::new(day);
            w.start_world_story(&content, &ids);
        }
        for chain in w.st().stories.world.keys() {
            let told = |l: &&StoryLedger| l.runs.iter().any(|r| r.chain == *chain);
            let count = w.st().stories.nations.values().filter(told).count();
            assert!(count > 0, "{chain} concerns nobody");
            asked.insert(chain.clone(), count);
        }
    }
    let all = content.strategy.as_ref().unwrap().nations.len();
    assert!(asked.values().any(|n| *n < all), "{asked:?}");
}
