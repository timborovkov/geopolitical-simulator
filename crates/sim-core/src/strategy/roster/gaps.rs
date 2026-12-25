//! Which tables a power is missing from. Older tables fall back quietly for a code they
//! do not know; this list says so out loud, and a test keeps it empty.
use super::*;

/// Every gap of one power, in words. An empty list is a country that is complete.
pub fn roster_gaps(content: &Content, code: &str) -> Vec<String> {
    let id = CountryId(code.into());
    let mut gaps = vec![];
    let mut need = |there: bool, what: &str, at: &str| {
        if !there {
            gaps.push(format!("{code} has no {what} ({at})"));
        }
    };
    let rules = content.strategy.as_ref();
    let country = content.country(&id);
    need(
        country.is_some(),
        "country entry",
        "content pack: countries",
    );
    need(
        rules.is_some_and(|r| r.nation(&id).is_some()),
        "nation profile",
        "content pack: strategy.nations",
    );
    let count = |f: &dyn Fn(&StrategyDefinition) -> usize| rules.map_or(0, f);
    need(
        count(&|r| {
            r.relations
                .iter()
                .filter(|x| x.a == id || x.b == id)
                .count()
        }) >= 3,
        "opening relations with at least three powers",
        "content pack: strategy.relations",
    );
    need(
        count(&|r| {
            let own = r.agendas.iter().filter(|a| a.country.as_ref() == Some(&id));
            own.count()
        }) == 3,
        "three national agendas",
        "content pack: strategy.agendas",
    );
    need(
        count(&|r| {
            let near = r.minors.iter().filter(|m| m.leanings.contains_key(&id));
            near.count()
        }) >= 1
            // Most countries of the tables are too small to have a say abroad.
            || is_world_power(code),
        "influence in any smaller state",
        "content pack: strategy.minors",
    );
    need(
        has_politics(code),
        "opening politics",
        "politics/nations.rs",
    );
    need(
        has_modern_laws(code),
        "modern laws",
        "politics/laws_modern.rs",
    );
    need(has_society(code), "social groups", "politics/society.rs");
    need(has_agitators(code), "names", "politics/agitators.rs");
    for p in country.iter().flat_map(|c| &c.parties) {
        need(
            has_party_profile(&p.id.0),
            &format!("position for the party {}", p.id.0),
            "politics/party_data.rs",
        );
    }
    need(
        industry_profiles().any(|p| p.id == code),
        "industry",
        "industry/goods.rs",
    );
    need(
        has_character(code),
        "research character",
        "industry/labs_ai.rs",
    );
    need(
        credit_openings().any(|c| c.country == code),
        "public debt",
        "finance/data.rs",
    );
    need(
        currency_openings().any(|c| c.country == code),
        "currency",
        "finance/currency.rs",
    );
    need(
        nuclear_civil(code).is_some(),
        "civil nuclear industry",
        "nuclear/opening.rs",
    );
    // Myanmar's names double as the fallback of both tables.
    need(
        code == "MMR" || has_officers(code),
        "officers' names",
        "theatre/forces.rs",
    );
    need(
        code == "MMR" || has_envoys(code),
        "ambassadors' names",
        "statecraft/embassies/people.rs",
    );
    need(
        interests_of(&id).len() >= 3,
        "three interests abroad",
        "statecraft/interests.rs",
    );
    need(
        founding_city(code) != "New",
        "city for organisations",
        "statecraft/org/ai.rs",
    );
    let provinces = province_profiles().iter().filter(|p| p.country == id);
    let drawn = provinces.count();
    if is_world_power(code) {
        need(
            (1..=12).contains(&drawn),
            "1 to 12 provinces",
            "data/world-provinces.json",
        );
    } else {
        need(
            (8..=20).contains(&drawn),
            "8 to 20 provinces",
            "data/provinces.json",
        );
    }
    need(focus_plan(&id).is_some(), "national plan", "focus/trees");
    let own = (content.strategy.iter()).flat_map(|s| s.agendas.iter());
    for a in own.filter(|a| a.country.as_ref() == Some(&id)) {
        need(
            focus_plan(&id).is_some_and(|p| p.focus(&a.id).is_some()),
            &format!("focus with the id {} of its national agenda", a.id),
            "focus/trees",
        );
    }
    // Countries built from the tables live through the stories every country shares.
    need(
        own_chains(code) > 0 || is_world_power(code),
        "story of its own",
        "stories",
    );
    gaps
}
