//! Checks over the authored trees. Everything here runs against every country.
use super::rewards::FocusDelivery;
use super::*;

const LETTER_KEYS: usize = 1;

fn campaign(player: &str) -> (Content, World) {
    let content = if is_world_power(player) {
        Content::grand_strategy_world().unwrap()
    } else {
        Content::grand_strategy_bundled().unwrap()
    };
    let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
    (content, world)
}
fn plan_of(tree: &FocusTree) -> (CountryId, &'static FocusPlan) {
    let id = CountryId(tree.country.into());
    let plan = focus_plan(&id).unwrap();
    (id, plan)
}
/// The plans written for one country each.
fn own_plans() -> impl Iterator<Item = (CountryId, &'static FocusPlan)> {
    focus_trees().iter().map(plan_of)
}
/// The shared plan as one country in each situation reads it.
fn default_plans() -> impl Iterator<Item = (CountryId, &'static FocusPlan)> {
    let mut mottos = BTreeSet::new();
    default_focus_trees()
        .iter()
        .filter(move |t| mottos.insert(t.motto))
        .map(plan_of)
}
fn plans() -> impl Iterator<Item = (CountryId, &'static FocusPlan)> {
    own_plans().chain(default_plans())
}
fn every_reward(plan: &FocusPlan) -> Vec<(&'static str, FocusReward)> {
    let focuses = plan
        .focuses
        .iter()
        .flat_map(|f| f.rewards().map(|r| (f.id, *r)));
    let letters = plan.tree.all_letters().flat_map(|l| {
        l.answers
            .iter()
            .flat_map(|(_, list)| list.iter().map(|r| (l.key, *r)))
    });
    focuses.chain(letters).collect()
}
fn conditions(plan: &FocusPlan) -> Vec<(&'static str, FocusCondition)> {
    fn flat(c: &FocusCondition, out: &mut Vec<FocusCondition>) {
        out.push(*c);
        if let FocusCondition::Any(list) = c {
            list.iter().for_each(|c| flat(c, out));
        }
    }
    let mut out = vec![];
    for f in &plan.focuses {
        for c in f.open.iter().chain(f.needs) {
            let mut list = vec![];
            flat(c, &mut list);
            out.extend(list.into_iter().map(|c| (f.id, c)));
        }
    }
    for s in plan.tree.all_spirits() {
        if let FocusSpiritEnd::While(c) = s.end {
            let mut list = vec![];
            flat(&c, &mut list);
            out.extend(list.into_iter().map(|c| (s.key, c)));
        }
    }
    out
}

#[test]
fn every_power_has_a_large_tree_of_its_own() {
    let content = Content::grand_strategy_bundled().unwrap();
    let powers: BTreeSet<_> = content.countries.iter().map(|c| c.id.clone()).collect();
    let planned: BTreeSet<_> = own_plans().map(|(id, _)| id).collect();
    assert!(powers.is_subset(&planned));
    // The others are countries built from the tables that were given a plan of their own.
    assert!(planned.difference(&powers).all(|id| is_world_power(&id.0)));
    let mut titles = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for (id, plan) in own_plans() {
        let total = plan.focuses.len();
        let shared = plan.focuses.iter().filter(|f| f.shared).count();
        assert!((35..=60).contains(&total), "{id:?} has {total}");
        assert!(shared * 3 <= total, "{id:?} shares {shared} of {total}");
        for f in &plan.focuses {
            // Not even the shared trunk repeats a name or a sentence elsewhere.
            assert!(titles.insert((f.name, id.clone())), "{} twice", f.name);
            assert!(!f.name.is_empty() && !f.text.is_empty(), "{}", f.id);
            assert!(f.text.ends_with(['.', '?', '!']), "{}: {}", f.id, f.text);
            assert!(!f.icon.is_empty());
            assert!(f.rewards().next().is_some(), "{} gives nothing", f.id);
            assert!(f.days == 0 || (45..=220).contains(&f.days), "{}", f.id);
            assert!(f.shared || ids.insert(f.id), "{} used twice", f.id);
        }
        assert!(plan.focuses.iter().filter(|f| f.is_mission()).count() >= 1);
        let entries = plan
            .focuses
            .iter()
            .filter(|f| f.all.is_empty() && f.any.is_empty())
            .count();
        assert!(entries >= 5, "{id:?} has {entries} ways in");
        let forks = plan
            .focuses
            .iter()
            .filter(|f| !plan.rivals(f.id).is_empty())
            .count();
        assert!(
            forks >= 12,
            "{id:?} has {forks} focuses that exclude others"
        );
        // Something is left to do late in a long campaign. In the newer plans every focus of
        // the last chapter waits for finished work or a state of the country.
        let late = if is_world_power(&id.0) {
            let list = plan.tree.late.focuses;
            list.iter().filter(|f| !f.needs.is_empty()).count()
        } else {
            conditions(plan)
                .iter()
                .filter(|(_, c)| matches!(c, FocusCondition::Finished(n) if *n >= 13))
                .count()
        };
        assert!(late >= 8, "{id:?} has {late} late focuses");
        assert!(!plan.tree.motto.is_empty());
        assert!(!plan.tree.letters.is_empty() && !plan.tree.spirits.is_empty());
        assert!(plan.tree.all_spirits().any(|s| s.opening));
    }
    // A shared focus reads differently in every country.
    for i in 0..trunk::TRUNK {
        let names: BTreeSet<_> = focus_trees().iter().map(|t| t.trunk[i].name).collect();
        assert_eq!(
            names.len(),
            focus_trees().len(),
            "trunk entry {i}: {names:?}"
        );
    }
}

#[test]
fn newer_plans_are_brief_and_name_no_date() {
    for (id, plan) in own_plans().filter(|(id, _)| is_world_power(&id.0)) {
        for f in &plan.focuses {
            assert!(f.name.len() <= 30, "{}: {}", f.id, f.name);
            assert!(f.text.len() <= 100, "{}: {}", f.id, f.text);
        }
        for (owner, c) in conditions(plan) {
            assert!(!matches!(c, FocusCondition::Year(_)), "{id:?} {owner}");
        }
    }
}

#[test]
fn every_other_country_has_the_shared_tree_in_full() {
    let content = Content::grand_strategy_world().unwrap();
    let powers: BTreeSet<_> = content.countries.iter().map(|c| c.id.clone()).collect();
    let own: BTreeSet<_> = own_plans().map(|(id, _)| id).collect();
    let shared: BTreeSet<_> = default_focus_trees().iter().map(|t| plan_of(t).0).collect();
    assert!(own.is_disjoint(&shared));
    assert_eq!(powers, own.union(&shared).cloned().collect());
    assert_eq!(default_plans().count(), 8, "one chapter for each situation");
    for (id, plan) in default_focus_trees().iter().map(plan_of) {
        let mut names = BTreeSet::new();
        for f in &plan.focuses {
            assert!(names.insert(f.name), "{id:?}: {} twice", f.name);
            assert!(f.text.ends_with('.') && !f.icon.is_empty(), "{}", f.id);
            assert!(f.rewards().next().is_some(), "{} gives nothing", f.id);
            assert!(f.days == 0 || (45..=220).contains(&f.days), "{}", f.id);
        }
        assert!((35..=60).contains(&plan.focuses.len()), "{id:?}");
        let count =
            |t: &dyn Fn(&NationalFocus) -> bool| plan.focuses.iter().filter(|f| t(f)).count();
        assert!(count(&|f| f.is_mission()) >= 1, "{id:?}");
        assert!(
            count(&|f| f.all.is_empty() && f.any.is_empty()) >= 5,
            "{id:?}"
        );
        assert!(count(&|f| !plan.rivals(f.id).is_empty()) >= 12, "{id:?}");
        let late = conditions(plan)
            .iter()
            .filter(|(_, c)| matches!(c, FocusCondition::Finished(n) if *n >= 13))
            .count();
        assert!(late >= 8, "{id:?} has {late} late focuses");
        assert!(plan.tree.all_spirits().any(|s| s.opening), "{id:?}");
    }
}

#[test]
fn links_exclusions_and_keys_are_sound() {
    // The full pack knows every place a plan can name.
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, CountryId("GBR".into()), 2000).unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let power = |code: &str| rules.nations.iter().any(|n| n.country.0 == code);
    let place = |code: &str| power(code) || rules.minor(code).is_some();
    for (id, plan) in plans() {
        for f in &plan.focuses {
            for k in f.all.iter().chain(f.any).chain(f.not) {
                assert!(plan.focus(k).is_some(), "{} points at {k}", f.id);
                assert_ne!(*k, f.id);
            }
            // A chain never passes through both sides of a choice, and never loops.
            for k in f.all {
                assert!(
                    !plan.rivals(f.id).contains(k),
                    "{} needs its rival {k}",
                    f.id
                );
                assert!(plan.depth(k) < plan.depth(f.id), "{} loops", f.id);
            }
            assert!(
                f.any.is_empty() || f.any.iter().any(|k| !plan.rivals(f.id).contains(k)),
                "{} can only follow what it excludes",
                f.id
            );
            for r in plan.rivals(f.id) {
                assert!(plan.rivals(r).contains(&f.id), "one-sided: {} {r}", f.id);
            }
            assert!(plan.depth(f.id) < 10);
        }
        for (owner, c) in conditions(plan) {
            use FocusCondition as C;
            let good = match c {
                C::Ally(p)
                | C::TradePartner(p)
                | C::Friend(p, _)
                | C::Cold(p, _)
                | C::Embassy(p) => power(p) && p != id.0,
                C::Region(r, _) => rules.regions.contains_key(r),
                C::State(s) | C::Foothold(s, _) => {
                    (rules.minor(s).is_some() || rules.is_promoted(s)) && s != id.0
                }
                C::Tech(t) => tech(t).is_some(),
                C::Built(p) => project(p).is_some(),
                // Only an anniversary waits for the calendar.
                C::Year(_) => ANNIVERSARIES.contains(&owner),
                C::Finished(n) => (1..=26).contains(&n),
                _ => true,
            };
            assert!(good, "{owner}: {c:?}");
            let check = world.focus_check(&content, &id, &c);
            assert!(
                !check.text.is_empty() && !check.text.contains('_'),
                "{check:?}"
            );
        }
        for (owner, r) in every_reward(plan) {
            let good = match r {
                FocusReward::Toward(p, _)
                | FocusReward::Offer(p, _)
                | FocusReward::Treaty(p, _, _)
                | FocusReward::Embassy(p)
                | FocusReward::Rivalry(p) => power(p) && p != id.0,
                FocusReward::Region(p, _) => rules.regions.contains_key(p),
                FocusReward::Foothold(p, _) => {
                    (rules.minor(p).is_some() || rules.is_promoted(p)) && p != id.0
                }
                FocusReward::Claim(p) => place(p),
                FocusReward::Spirit(k) | FocusReward::EndSpirit(k) => plan.spirit(k).is_some(),
                FocusReward::Letter(k, days) => plan.letter(k).is_some() && days >= 30,
                FocusReward::Project(k) => project(k).is_some(),
                FocusReward::Tech(k) => tech(k).is_some(),
                FocusReward::JoinOrg(b) => world.st().statecraft.orgs.find(b).is_some(),
                FocusReward::Gain(kind, v) => {
                    v != 0 && !matches!(kind, EffectKind::Opinion | EffectKind::RegionInfluence)
                }
                _ => true,
            };
            assert!(good, "{owner}: {r:?}");
            let text = world.focus_reward_text(&content, &id, &r);
            assert!(!text.is_empty() && !text.contains('_'), "{owner}: {text}");
        }
        // Every spirit begins somewhere, and every open-ended one can end.
        for s in plan.tree.all_spirits() {
            let rewards = every_reward(plan);
            let begins = |r: &FocusReward| *r == FocusReward::Spirit(s.key);
            let ends = |r: &FocusReward| *r == FocusReward::EndSpirit(s.key);
            assert!(
                s.opening || rewards.iter().any(|(_, r)| begins(r)),
                "{}",
                s.key
            );
            if s.end == FocusSpiritEnd::Open {
                assert!(rewards.iter().any(|(_, r)| ends(r)), "{} never ends", s.key);
            }
            assert!(
                s.effects.iter().all(|(k, v)| k.lasting() && *v != 0),
                "{}",
                s.key
            );
            if let FocusSpiritEnd::Years(y) = s.end {
                assert!((1..=30).contains(&y));
            }
        }
        for l in plan.tree.all_letters() {
            let sent = |r: &FocusReward| matches!(r, FocusReward::Letter(k, _) if *k == l.key);
            assert!(every_reward(plan).iter().any(|(_, r)| sent(r)), "{}", l.key);
            assert!(l.answers.len() > LETTER_KEYS);
        }
        // The trunk and spirits of one country never lend a source name to another entry.
        let names: BTreeSet<_> = plan.focuses.iter().map(|f| f.name).collect();
        assert_eq!(names.len(), plan.focuses.len(), "{id:?} repeats a name");
    }
}

/// Walks the tree under one system of rule with every outside condition granted.
fn reachable(plan: &FocusPlan, regime: &Regime) -> BTreeSet<&'static str> {
    // For each focus: is there a set of earlier focuses without a contradiction?
    fn way(
        plan: &FocusPlan,
        regime: &Regime,
        id: &'static str,
        taken: &BTreeSet<&'static str>,
    ) -> Option<BTreeSet<&'static str>> {
        if taken.contains(id) {
            return Some(taken.clone());
        }
        let f = plan.focus(id)?;
        if !f.open.iter().all(|c| c.fits_rule(regime))
            || plan.rivals(id).iter().any(|r| taken.contains(r))
        {
            return None;
        }
        let mut now = taken.clone();
        now.insert(f.id);
        for k in f.all {
            now = way(plan, regime, k, &now)?;
        }
        if f.any.is_empty() {
            return Some(now);
        }
        f.any.iter().find_map(|k| way(plan, regime, k, &now))
    }
    plan.focuses
        .iter()
        .filter(|f| way(plan, regime, f.id, &BTreeSet::new()).is_some())
        .map(|f| f.id)
        .collect()
}
/// Focuses that mark a number of years since an event before the campaign.
const ANNIVERSARIES: [&str; 3] = [
    "usa_quarter_millennium",
    "bra_two_centuries",
    "tur_centenary",
];
/// A plan never stops because too few focuses are open to reach the number a later one
/// asks for, even when no mission is ever fulfilled.
#[test]
fn enough_focuses_are_open_to_reach_the_later_ones() {
    let wants = |f: &NationalFocus| {
        (f.needs.iter())
            .filter_map(|c| match c {
                FocusCondition::Finished(n) => Some(*n as usize),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    };
    for (id, plan) in plans() {
        for regime in REGIMES {
            let open: BTreeSet<_> = reachable(plan, &regime);
            for turned in [false, true] {
                let mut order: Vec<_> = plan.focuses.iter().filter(|f| !f.is_mission()).collect();
                if turned {
                    order.reverse();
                }
                let mut done: BTreeSet<&str> = BTreeSet::new();
                let ready = |done: &BTreeSet<&str>, f: &NationalFocus| {
                    !done.contains(f.id)
                        && open.contains(f.id)
                        && f.open.iter().all(|c| c.fits_rule(&regime))
                        && f.all.iter().all(|k| done.contains(k))
                        && (f.any.is_empty() || f.any.iter().any(|k| done.contains(k)))
                        && !plan.rivals(f.id).iter().any(|r| done.contains(r))
                };
                while let Some(f) =
                    (order.iter()).find(|f| ready(&done, f) && wants(f) <= done.len())
                {
                    done.insert(f.id);
                }
                let stuck: Vec<_> = order
                    .iter()
                    .filter(|f| ready(&done, f))
                    .map(|f| f.id)
                    .collect();
                assert!(
                    stuck.is_empty(),
                    "{id:?} {regime:?}: {} done, {stuck:?}",
                    done.len()
                );
            }
        }
    }
}
const REGIMES: [Regime; 8] = [
    Regime::Parliamentary,
    Regime::Presidential,
    Regime::SemiPresidential,
    Regime::SingleParty,
    Regime::AbsoluteMonarchy,
    Regime::Theocracy,
    Regime::Personalist,
    Regime::Military,
];
#[test]
fn every_focus_can_be_reached_under_some_rule() {
    for (id, plan) in plans() {
        let mut found = BTreeSet::new();
        let mut trees = BTreeSet::new();
        for regime in &REGIMES {
            let here = reachable(plan, regime);
            assert!(here.len() >= 25, "{id:?} under {regime:?}: {}", here.len());
            found.extend(here.iter().copied());
            trees.insert(here);
        }
        let lost: Vec<_> = plan
            .focuses
            .iter()
            .filter(|f| !found.contains(f.id))
            .map(|f| f.id)
            .collect();
        assert!(lost.is_empty(), "{id:?} cannot reach {lost:?}");
        // Elections and their absence lead to different plans.
        assert!(trees.len() >= 2, "{id:?} has one tree for every rule");
    }
}

#[test]
fn a_bill_in_the_plan_suits_the_rule_it_is_offered_under() {
    for (id, plan) in plans() {
        for f in &plan.focuses {
            for r in f.rewards() {
                if let FocusReward::Law(law) = r {
                    assert!(
                        REGIMES
                            .iter()
                            .any(|g| f.open.iter().all(|c| c.fits_rule(g)) && law.suits(g).is_ok()),
                        "{id:?} {}: {law:?}",
                        f.id
                    );
                }
            }
        }
    }
}

#[test]
fn every_reward_changes_the_world_it_promises_to_change() {
    // One kind of reward per country and kind is tried on a fresh world.
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let mut silent = vec![];
    for (id, plan) in plans() {
        let (content, fresh) = campaign(&id.0);
        for (owner, reward) in every_reward(plan) {
            let shown = format!("{reward:?}");
            let kind = shown.split('(').next().unwrap().to_string();
            let mut world = fresh.clone();
            // Room to move in both directions.
            world.nation_mut(&id).prestige = 50;
            let before = world.strategy.clone();
            let countries = world.countries.clone();
            let done = world.focus_deliver(&content, &id, "A test", &reward);
            let changed = world.strategy != before || world.countries != countries;
            match done {
                FocusDelivery::Done => {
                    let idle = matches!(reward, FocusReward::EndSpirit(k)
                        if !fresh.focus_spirits(&id).iter().any(|(s, _)| s.key == k));
                    if !changed && !idle {
                        silent.push(format!("{} {owner}: {shown}", id.0));
                    }
                    *seen.entry(kind).or_default() += 1;
                }
                FocusDelivery::Later => {
                    // Only what depends on others or on groundwork may wait.
                    assert!(
                        matches!(
                            reward,
                            FocusReward::Law(_)
                                | FocusReward::Project(_)
                                | FocusReward::Offer(..)
                                | FocusReward::Treaty(..)
                                | FocusReward::Embassy(_)
                                | FocusReward::JoinOrg(_)
                        ),
                        "{id:?} {owner}: {shown}"
                    );
                    assert_eq!(world.strategy, before, "waiting changes nothing");
                }
            }
            world
                .validate(&content)
                .unwrap_or_else(|e| panic!("{id:?} {owner} {shown}: {e}"));
        }
    }
    assert!(silent.is_empty(), "nothing happened: {silent:#?}");
    for kind in [
        "Gain",
        "Toward",
        "World",
        "Region",
        "Foothold",
        "Spirit",
        "EndSpirit",
        "Law",
        "Claim",
        "Heat",
        "Talks",
        "Offer",
        "Treaty",
        "Embassy",
        "Cohesion",
        "Rivalry",
        "Factory",
        "Method",
        "Tech",
        "Research",
        "Doctrine",
        "Commander",
        "Service",
        "Group",
        "Wing",
        "Party",
        "Legitimacy",
        "Unrest",
        "Loyalty",
        "Succession",
        "Infamy",
        "Letter",
    ] {
        // Research points are handed over by other rewards and need no focus of their own.
        assert!(
            kind == "Research" || seen.contains_key(kind),
            "{kind} is never used or never works"
        );
    }
}

#[test]
fn words_keep_the_promises_of_the_project() {
    // No jargon, no ids, and no claim about disputed ground.
    let banned = ["TODO", "AI ", "modifier", "regime:", "  ", "Crimea is"];
    for (id, plan) in plans() {
        let words = plan
            .focuses
            .iter()
            .flat_map(|f| [f.name, f.text])
            .chain(plan.tree.all_spirits().flat_map(|s| [s.name, s.text]))
            .chain(plan.tree.all_letters().flat_map(|l| [l.title, l.text]))
            .chain(plan.tree.limbs)
            .chain([plan.tree.motto]);
        for text in words {
            for b in banned {
                assert!(!text.contains(b), "{id:?}: {text}");
            }
            assert!(text.chars().count() < 260, "{text}");
        }
        assert!(plan.focuses.iter().all(|f| f.name.chars().count() <= 48));
    }
}
