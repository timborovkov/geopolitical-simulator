//! Countries added after the first fifteen: complete, powers and nothing else, and the
//! older campaign without them still there.
use serde_json::Value;
use sim_core::*;
use std::collections::BTreeSet;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn content() -> Content {
    Content::grand_strategy_bundled().unwrap()
}

#[test]
fn no_power_is_missing_from_any_table() {
    let content = content();
    let mut gaps = vec![];
    for c in &content.countries {
        gaps.extend(roster_gaps(&content, &c.id.0));
    }
    assert!(
        gaps.is_empty(),
        "incomplete countries:\n{}",
        gaps.join("\n")
    );
    // A country nobody has written is found out, table by table.
    let missing = roster_gaps(&content, "XYZ");
    assert!(missing.len() >= 18, "{missing:#?}");
    assert!(missing[0].starts_with("XYZ has no country entry"));
}

#[test]
fn an_added_country_has_every_entry_its_template_has() {
    /// Where a code is written, with the codes themselves blanked out.
    fn places(v: &Value, code: &str, at: String, out: &mut BTreeSet<String>) {
        match v {
            Value::Object(o) => {
                for (k, x) in o {
                    let key = if k == code { "@" } else { k };
                    if k == code {
                        out.insert(format!("{at}/@"));
                    }
                    places(x, code, format!("{at}/{key}"), out);
                }
            }
            Value::Array(a) => a
                .iter()
                .for_each(|x| places(x, code, format!("{at}[]"), out)),
            Value::String(s) if s.contains(code) => {
                // Party and person ids differ from country to country,
                // and only two pairs of powers have migration of their own.
                let known = [
                    "party",
                    "parties",
                    "coalition",
                    "people",
                    "person",
                    "leadership",
                    "corridors",
                ];
                if !known.iter().any(|k| at.contains(k)) && !s.contains(":leadership") {
                    out.insert(format!("{at}={}", s.replace(code, "@")));
                }
            }
            _ => {}
        }
    }
    let pack = serde_json::to_value(content()).unwrap();
    for (code, template) in added_powers().map(|c| (c, added_template(c).unwrap())) {
        let found = |code: &str| {
            let mut out = BTreeSet::new();
            for (key, section) in pack.as_object().unwrap() {
                if !["strategy", "description", "sources"].contains(&key.as_str()) {
                    places(section, code, key.clone(), &mut out);
                }
            }
            out
        };
        let (own, model) = (found(code), found(template));
        let missing: Vec<_> = model.difference(&own).collect();
        assert!(
            missing.is_empty(),
            "{code} lacks what {template} has: {missing:#?}"
        );
    }
}

#[test]
fn a_promoted_country_leaves_nothing_of_the_small_state_behind() {
    let content = content();
    let rules = content.strategy.as_ref().unwrap();
    let old = Content::with_added_powers(0).unwrap();
    let before = old.strategy.as_ref().unwrap();
    assert_eq!(before.nations.len(), 15);
    assert_eq!(rules.nations.len(), 15 + added_powers().count());
    assert_eq!(
        rules.minors.len() + rules.nations.len(),
        before.minors.len() + 15
    );
    let world = World::new(&content, id("FRA"), 11).unwrap();
    let state = world.strategy.as_ref().unwrap();
    for code in added_powers() {
        assert!(
            before.minor(code).is_some() && rules.minor(code).is_none(),
            "{code}"
        );
        assert!(
            !state.minors.contains_key(code),
            "{code} is still a smaller state"
        );
        assert!(state.nations.contains_key(&id(code)));
        assert!(
            rules
                .minors
                .iter()
                .any(|m| m.leanings.contains_key(&id(code)))
        );
        // One entry in each organisation, provinces instead of one block of land.
        for o in &state.statecraft.orgs.list {
            let times = o.members.iter().filter(|m| m.code == code).count();
            assert!(times <= 1, "{code} is twice in {}", o.key);
        }
        assert!(
            !state.provinces.provinces.contains_key(code),
            "{code} has a province of its own size"
        );
        for good in Good::ALL {
            assert_eq!(
                minor_supply_share(&content, code, *good),
                0,
                "{code} {good:?}"
            );
        }
    }
    // What the remaining smaller states make still adds up to a whole.
    for good in Good::ALL {
        let all: i64 = (rules.minors.iter())
            .map(|m| minor_supply_share(&content, &m.code, *good))
            .sum();
        assert!((995_000..=1_000_100).contains(&all), "{good:?}: {all}");
    }
}

#[test]
fn each_added_country_can_be_played_saved_and_replayed() {
    let content = content();
    for code in added_powers() {
        let mut w = World::new(&content, id(code), 77).unwrap();
        w.advance(&content, DaySpan::new(200)).unwrap();
        let saved = serde_json::to_string(&w).unwrap();
        let mut back: World = serde_json::from_str(&saved).unwrap();
        back.validate(&content).unwrap();
        w.advance(&content, DaySpan::new(200)).unwrap();
        back.advance(&content, DaySpan::new(200)).unwrap();
        w.validate(&content).unwrap();
        assert_eq!(w, back, "{code} does not replay");
    }
}

#[test]
fn a_campaign_with_fifteen_powers_still_opens_and_runs() {
    let old = Content::with_added_powers(0).unwrap();
    let found = Content::bundled_for_hash(old.hash()).unwrap();
    assert_eq!(found.id, "initial-2000-grand-strategy-v42");
    assert_eq!(found.countries.len(), 15);
    let mut w = World::new(&found, id("IND"), 5).unwrap();
    w.advance(&found, DaySpan::new(500)).unwrap();
    w.validate(&found).unwrap();
    let back: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
    assert_eq!(w, back);
    for code in added_powers() {
        assert!(w.strategy.as_ref().unwrap().minors.contains_key(code));
    }
}

/// Three years with nobody at the helm: long enough for focuses, bills, elections in
/// Italy and the end of the programme in Turkey; still no landslide.
#[test]
fn added_countries_live_through_unattended_years() {
    let content = content();
    std::thread::scope(|scope| {
        for code in added_powers() {
            let content = &content;
            scope.spawn(move || {
                let mut w = World::new(content, id(code), 2000).unwrap();
                for _ in 0..12 {
                    w.advance(content, DaySpan::new(91)).unwrap();
                    w.validate(content).unwrap();
                }
                let s = w.strategy.as_ref().unwrap();
                for (who, c) in &w.countries {
                    let gdp = content.country(who).unwrap().gdp.units();
                    assert!(
                        (25..=80).contains(&c.approval),
                        "{code}: {who:?} {}",
                        c.approval
                    );
                    assert!(c.available_cash().0 < gdp / 4, "{code}: {who:?} hoards");
                }
                for other in added_powers().filter(|x| *x != code) {
                    let n = &s.nations[&id(other)];
                    assert!(n.completed.len() >= 3, "{other} follows no plan");
                    assert!(n.overlord.is_none(), "{other} is already a client");
                    let own = |m: &&Minor| m.influence.contains_key(&id(other));
                    assert!(
                        s.minors.values().filter(own).count() >= 3,
                        "{other} is idle"
                    );
                }
            });
        }
    });
}

#[test]
fn powers_are_courted_as_powers_and_not_as_small_states() {
    let content = content();
    let w = World::new(&content, id("FRA"), 3).unwrap();
    for code in added_powers() {
        // Influence belongs to small states, treaties and pacts to powers.
        let deal = StrategyAction::Develop {
            target: code.into(),
        };
        assert!(
            w.strategy_quote(&content, &w.player, &deal).is_err(),
            "{code}"
        );
        assert!(w.ties(&w.player, &id(code)) >= Ties::Embassy, "{code}");
        assert!(!interests_of(&id(code)).is_empty(), "{code}");
    }
    let rank = |code: &str| {
        let list = w.power_ranking(&content);
        list.iter().position(|r| r.country == id(code)).unwrap()
    };
    assert!(rank("ITA") < rank("PAK") && rank("TUR") < rank("CUB"));
}

#[test]
fn finland_shares_the_euro_without_an_alliance_and_keeps_aland() {
    let content = content();
    let w = World::new(&content, id("FIN"), 3).unwrap();
    let s = w.strategy.as_ref().unwrap();
    assert!(w.currency_union_of(&id("FIN")).is_some());
    let inside = |key: &str| {
        let org = s.statecraft.orgs.find(key).expect(key);
        org.members.iter().any(|m| m.code == "FIN")
    };
    assert!(inside("eu") && !inside("nato"));
    let others = content.countries.iter().map(|c| &c.id);
    assert!(
        others
            .filter(|c| **c != id("FIN"))
            .all(|c| !s.has_pact(&id("FIN"), c, Pact::Alliance))
    );
    let aland = province_profiles().iter().find(|p| p.id == "FIN.aland");
    assert_eq!(aland.unwrap().divisions.len(), 11);
}
