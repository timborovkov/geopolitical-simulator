//! Writes added countries into the newest content pack while it is read.
//!
//! The pack on disk stays as it was published. What a country shares with every other
//! country (portfolios, institutions, electoral authority) is copied from a country
//! with the same system of rule; what is its own comes from its [`PowerKit`].
use super::*;
use serde_json::{Map, Value, json};
use std::sync::OnceLock;

const FACTS: &str = "world-bank-api-added-powers";
const CROSSWALK: &str = "authored-starter-bookmark-crosswalk-v1";
const CROSSWALK_VERSION: &str = "opening-label-crosswalk-v1";
/// Sections with entries of a country's own, written by hand below.
const OWN: [&str; 6] = [
    "countries",
    "facts",
    "identities",
    "party_preferences",
    "sources",
    "strategy",
];

const PUBLISHED: &str = include_str!("../../../../../data/initial-2000-grand-strategy.json");

/// The published pack with the first `count` added countries written into it.
fn with_kits(count: usize) -> Result<Value, String> {
    let mut pack: Value =
        serde_json::from_str(PUBLISHED).map_err(|e| format!("Content JSON: {e}"))?;
    let misfit = |kit: &PowerKit| format!("{} does not fit the newest content pack", kit.code);
    for kit in HAND.iter().take(count) {
        graft(&mut pack, &[*kit]).ok_or_else(|| misfit(kit))?;
        let id = format!(
            "{}+{}",
            pack["id"].as_str().unwrap_or_default(),
            kit.code.to_lowercase()
        );
        pack["id"] = json!(id);
        settle(&mut pack, kit).ok_or_else(|| misfit(kit))?;
    }
    if count > HAND.len() {
        // Countries with the same template are written in one walk through the pack.
        let world = &power_kits()[HAND.len()..count.min(power_kits().len())];
        let mut groups: BTreeMap<&str, Vec<&PowerKit>> = BTreeMap::new();
        for kit in world {
            groups.entry(kit.template).or_default().push(kit);
        }
        for kits in groups.values() {
            graft(&mut pack, kits).ok_or_else(|| misfit(kits[0]))?;
        }
        for kit in world {
            settle(&mut pack, kit).ok_or_else(|| misfit(kit))?;
        }
        let id = format!(
            "{}+world-{}",
            pack["id"].as_str().unwrap_or_default(),
            world.len()
        );
        pack["id"] = json!(id);
    }
    Ok(pack)
}
/// Takes out of the pack what only became true after 1 January 2000.
/// Sources: `docs/start-of-2000.md`.
fn as_of_2000(pack: &mut Value) -> Option<()> {
    // The Republican candidate was chosen during 2000; the Speaker led the party in office.
    let (later, then) = ("George W. Bush", "Dennis Hastert");
    let usa = (list(pack, "/countries")?.iter_mut()).find(|c| c["id"] == "USA")?;
    let party = (usa["parties"].as_array_mut()?.iter_mut()).find(|p| p["leader"] == later)?;
    party["leader"] = json!(then);
    let people = list(pack, "/identities/people")?;
    people.iter_mut().find(|p| p["name"] == later)?["name"] = json!(then);
    let events = list(pack, "/strategy/events")?;
    events.retain(|e| !e["id"].as_str().is_some_and(story_retires));
    for (id, text) in [
        (
            "millennium_summit",
            "The General Assembly has called heads of state and government to New York to agree on goals for the new century.",
        ),
        (
            "euro_cash",
            "The countries of the shared currency put notes and coins into circulation today, as their law of 1998 provides.",
        ),
    ] {
        events.iter_mut().find(|e| e["id"] == id)?["text"] = json!(text);
    }
    Some(())
}

impl Content {
    /// The campaign the game opens with: every country of the world a full nation.
    pub fn grand_strategy_world() -> Result<Self, String> {
        static PACK: OnceLock<Result<Content, String>> = OnceLock::new();
        PACK.get_or_init(|| Self::opening_pack(usize::MAX)).clone()
    }
    /// The grand-strategy campaign with the countries written by hand: every recommended
    /// system plus diplomacy, spheres, agendas, decision events, forces and wars. The rest
    /// of the world takes part as smaller states.
    pub fn grand_strategy_bundled() -> Result<Self, String> {
        static PACK: OnceLock<Result<Content, String>> = OnceLock::new();
        PACK.get_or_init(|| Self::opening_pack(HAND.len())).clone()
    }
    fn opening_pack(count: usize) -> Result<Self, String> {
        let mut pack = with_kits(count)?;
        as_of_2000(&mut pack).ok_or("The newest content pack has another shape")?;
        Self::from_json(&pack.to_string())
    }
    /// The newest pack with only the first `count` added countries, as it was before
    /// the later ones joined. None gives the pack exactly as it is on disk.
    pub fn with_added_powers(count: usize) -> Result<Self, String> {
        if count == 0 {
            return Self::from_json(PUBLISHED);
        }
        Self::from_json(&with_kits(count)?.to_string())
    }
    /// The pack of a save begun with fewer added countries, or before `as_of_2000`.
    pub(crate) fn earlier_roster(hash: u64) -> Option<Self> {
        let whole = [Self::grand_strategy_world, Self::grand_strategy_bundled];
        let known = whole.iter().filter_map(|pack| pack().ok());
        let mut earlier = (0..=HAND.len()).filter_map(|n| Self::with_added_powers(n).ok());
        known
            .into_iter()
            .find(|c| c.hash() == hash)
            .or_else(|| earlier.find(|c| c.hash() == hash))
    }
}

fn list<'a>(pack: &'a mut Value, path: &str) -> Option<&'a mut Vec<Value>> {
    pack.pointer_mut(path)?.as_array_mut()
}
fn table<'a>(pack: &'a mut Value, path: &str) -> Option<&'a mut Map<String, Value>> {
    pack.pointer_mut(path)?.as_object_mut()
}
/// The country a kit starts from, as the pack describes it.
fn template(pack: &Value, code: &str) -> Option<Value> {
    let countries = pack["countries"].as_array()?;
    countries.iter().find(|c| c["id"] == code).cloned()
}
/// Copies the shared entries of one template for each of its countries. `None`, here and
/// below, when the pack does not have the shape this code knows.
fn graft(pack: &mut Value, kits: &[&PowerKit]) -> Option<()> {
    let from = kits.first()?.template;
    let name = template(pack, from)?["name"].as_str()?.to_string();
    let words: Vec<Words> = (kits.iter())
        .map(|kit| Words {
            code: [from, kit.code],
            name: [&name, kit.facts.name],
        })
        .collect();
    for (key, section) in pack.as_object_mut()? {
        if !OWN.contains(&key.as_str()) {
            graft_into(section, &words);
        }
    }
    Some(())
}
/// Writes what is a country's own.
fn settle(pack: &mut Value, kit: &PowerKit) -> Option<()> {
    let f = &kit.facts;
    let code = kit.code;
    let mut country = template(pack, kit.template)?;

    // The country itself.
    let own = country.as_object_mut()?;
    for (key, v) in [
        ("id", json!(code)),
        ("name", json!(f.name)),
        ("capital", json!(f.capital)),
        ("regime", json!(f.regime)),
        ("executive", json!(f.executive)),
        ("office", json!(f.office)),
        ("currency", json!(f.currency)),
        ("population", json!(f.population)),
        ("gdp", json!(f.gdp)),
        ("tax", json!(f.tax)),
        ("services", json!(f.services)),
        ("welfare", json!(f.welfare)),
        ("energy", json!(f.energy)),
        ("food", json!(f.food)),
        ("capacity", json!(f.capacity)),
        ("approval", json!(f.approval)),
        ("longitude", json!(f.at[0])),
        ("latitude", json!(f.at[1])),
        ("ruling_party", json!(kit.coalition.first()?)),
        ("coalition", json!(kit.coalition)),
        (
            "governing_office",
            json!(format!("{code}:governing-office")),
        ),
        (
            "parties",
            kit.parties
                .iter()
                .map(|p| {
                    json!({"id": p.profile.party, "name": p.name, "leader": p.leader,
                        "ideology": p.ideology, "seats": p.seats})
                })
                .collect(),
        ),
    ] {
        own.insert(key.into(), v);
    }
    let made = production(&country)?;
    table(pack, "/industry/countries")?.insert(code.into(), made["installed"].clone());
    table(pack, "/production/countries")?.insert(code.into(), made);
    table(pack, "/territorial/ai_targets")?.insert(code.into(), json!(f.territorial_form));
    let shares = match f.territorial_form {
        "federation" => [1800, 1200],
        "decentralized_unitary" => [1200, 800],
        _ => [600, 400],
    };
    let charters = list(pack, "/subnational/charters")?;
    let charter = charters.iter_mut().find(|c| c["country"] == code)?;
    charter["form"] = json!(f.territorial_form);
    for (region, share) in charter["regions"].as_array_mut()?.iter_mut().zip(shares) {
        region["tax_entitlement_bps"] = json!(share);
        region["autonomous_services"] = json!(f.territorial_form != "delegated_unitary");
    }
    list(pack, "/countries")?.push(country);

    sources(pack, kit)?;
    preferences(pack, kit)?;
    identities(pack, kit)?;
    strategy(pack, kit)
}

/// The template's words and the new country's in their place.
struct Words<'a> {
    code: [&'a str; 2],
    name: [&'a str; 2],
}
impl Words<'_> {
    fn text(&self, s: &str) -> String {
        let [from, to] = self.code;
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some(at) = rest.find(from) {
            let end = at + from.len();
            let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            let whole = !word(rest[..at].chars().next_back()) && !word(rest[end..].chars().next());
            out.push_str(&rest[..at]);
            out.push_str(if whole { to } else { from });
            rest = &rest[end..];
        }
        out.push_str(rest);
        out.replace(self.name[0], self.name[1])
    }
    fn renamed(&self, v: &Value) -> Value {
        match v {
            Value::String(s) => json!(self.text(s)),
            Value::Array(a) => a.iter().map(|x| self.renamed(x)).collect(),
            Value::Object(o) => o
                .iter()
                .map(|(k, x)| (self.text(k), self.renamed(x)))
                .collect::<Map<_, _>>()
                .into(),
            _ => v.clone(),
        }
    }
}
/// Wherever a section names the template, it names the new countries as well.
fn graft_into(v: &mut Value, words: &[Words]) {
    let first = &words[0];
    match v {
        Value::Object(o) => {
            if let Some(own) = o.get(first.code[0]).cloned() {
                for w in words {
                    o.insert(w.code[1].into(), w.renamed(&own));
                }
            } else {
                o.values_mut().for_each(|x| graft_into(x, words));
            }
        }
        Value::Array(a) => {
            let mut more: Vec<Vec<Value>> = vec![vec![]; words.len()];
            for x in a.iter_mut() {
                let about = |s: &Value| s.as_str().is_some_and(|s| first.text(s) != s);
                let ours = match x {
                    Value::Object(o) => o.values().any(about),
                    _ => about(x),
                };
                if ours {
                    for (list, w) in more.iter_mut().zip(words) {
                        list.push(w.renamed(x));
                    }
                } else {
                    graft_into(x, words);
                }
            }
            a.extend(more.into_iter().flatten());
        }
        _ => {}
    }
}

/// The auxiliary production network, by the rule every country of the pack follows:
/// one unit for each million people.
fn production(country: &Value) -> Option<Value> {
    let people = country["population"].as_i64()?;
    let need = (people / 1000).max(1);
    let unit = (need + 999) / 1000;
    let services = (unit * 35 + 9) / 10;
    let mut employed = 0;
    for h in country["households"].as_array()? {
        let group = people * h["population_share"].as_i64()? / 100;
        employed += group * h["working_age_share"].as_i64()? * 90 / 10_000;
    }
    let equipment = unit * 4 + services;
    let deposits = need * 365_250;
    let mut stocks = Map::new();
    let mut storage = Map::new();
    for (key, loss) in [
        ("deposits", 0),
        ("biomass", 100),
        ("industrial_fuel", 0),
        ("raw_materials", 0),
        ("tools", 50),
        ("construction_materials", 0),
        ("assembly_packages", 0),
        ("contracted_services", 0),
    ] {
        let (stock, room) = match key {
            "deposits" => (deposits, deposits),
            "assembly_packages" => (0, unit * 300),
            "contracted_services" => (0, 0),
            _ => (unit * 200, unit * 300),
        };
        stocks.insert(key.into(), json!(stock));
        storage.insert(key.into(), json!({"capacity": room, "loss_bps": loss}));
    }
    Some(json!({
        "labor_requirement_multiplier": (employed / (equipment * 10)).max(1),
        "installed": {"agriculture": unit, "extraction": unit, "manufacturing": unit,
            "construction": unit, "services": services},
        "capital": {"equipment": equipment},
        "stocks": stocks,
        "storage": storage,
        "service_units_per_percent": unit,
        "maintenance_units_per_step": unit,
        "construction_unit": unit,
    }))
}
fn sources(pack: &mut Value, kit: &PowerKit) -> Option<()> {
    let all = list(pack, "/sources")?;
    if !all.iter().any(|s| s["id"] == FACTS) {
        all.push(json!({"id": FACTS, "quality": "published_observation",
            "description": "World Bank World Development Indicators through api.worldbank.org, series SP.POP.TOTL and NY.GDP.MKTP.CD, year 2000, read 23 December 2026, for the countries added after the first fifteen. See docs/playable-countries.md."}));
    }
    let facts = list(pack, "/facts")?;
    let f = &kit.facts;
    for (field, text, units, value, how) in [
        (
            "population",
            f.population.to_string(),
            "persons",
            f.population,
            "Use annual population observation as bookmark population proxy; not a 1 January census.",
        ),
        (
            "gdp",
            f.gdp_published.into(),
            "current USD",
            f.gdp,
            if f.gdp_published.len() < 10 || f.gdp_published.find('.').is_some_and(|i| i < 10) {
                "Raised to one billion, the smallest economy whose daily payments the game can count in whole millions; use as bookmark proxy."
            } else {
                "Divide annual observation by one million and round down; use as bookmark proxy."
            },
        ),
    ] {
        facts.push(
            json!({"country": kit.code, "field": field, "observation_period": "2000",
            "original_value": text, "original_units": units, "applied_value": value,
            "source": FACTS, "source_version": "2026-12-23",
            "quality": "published_observation", "transformation": how}),
        );
    }
    Some(())
}
fn preferences(pack: &mut Value, kit: &PowerKit) -> Option<()> {
    let model = list(pack, "/party_preferences/profiles")?.first()?.clone();
    for p in kit.parties {
        let mut row = model.clone();
        row["country"] = json!(kit.code);
        row["party"] = json!(p.profile.party);
        let policies = ["income_tax", "services", "welfare"];
        row["positions"] = policies
            .iter()
            .enumerate()
            .map(|(i, policy)| match p.wants {
                Some(w) => json!({"policy": policy, "importance": w[i].0,
                    "preferred": {"min": w[i].1, "max": w[i].2}}),
                None => json!({"policy": policy, "importance": 1, "preferred": null}),
            })
            .collect();
        if p.wants.is_none() {
            row["quality"] = json!("unknown");
        }
        list(pack, "/party_preferences/profiles")?.push(row);
    }
    let influences = list(pack, "/party_preferences/influences")?;
    let mut row = influences
        .iter()
        .find(|i| i["country"] == kit.template)?
        .clone();
    row["country"] = json!(kit.code);
    influences.push(row);
    Some(())
}
fn identities(pack: &mut Value, kit: &PowerKit) -> Option<()> {
    let (code, f) = (kit.code, &kit.facts);
    let day = json!({"valid_from": "2000-01-01", "valid_to": "2000-01-02"});
    let signed = |mut v: Value| {
        v["source"] = json!(CROSSWALK);
        v["source_version"] = json!(CROSSWALK_VERSION);
        v["quality"] = json!("authored");
        v
    };
    let model = list(pack, "/identities/offices")?
        .iter()
        .find(|o| o["id"] == format!("{}:governing-office", kit.template))?
        .clone();
    let (mut people, mut offices, mut terms) = (vec![], vec![], vec![]);
    let mut post = |office: &str, holder: Value| {
        terms.push(signed(
            json!({"id": format!("{office}:opening-term"), "office": office,
            "holder": holder, "validity": day}),
        ));
    };
    let mut head = None;
    for p in kit.parties {
        let party = p.profile.party;
        let office = format!("{party}:leadership");
        let person = format!("{party}:opening-person");
        offices.push(signed(json!({"id": office, "country": code,
            "title": format!("{} leadership", p.name), "role": "party_body",
            "required": true, "validity": day})));
        if p.leader == "Collective leadership" {
            post(
                &office,
                json!({"kind": "collective", "name": p.leader, "members": []}),
            );
            continue;
        }
        people.push(signed(json!({"id": person, "name": p.leader})));
        post(&office, json!({"kind": "person", "person": person}));
        if p.leader == f.executive {
            head = Some(person);
        }
    }
    let head = if f.executive == "Collective leadership" {
        table(pack, "/executive_identities/initial_collectives")?.insert(
            code.into(),
            json!(format!("reference:{code}:governing-body")),
        );
        json!({"kind": "collective", "name": f.executive, "members": []})
    } else {
        let person = head.unwrap_or_else(|| {
            let person = format!("{code}:executive:opening-person");
            people.push(signed(json!({"id": person, "name": f.executive})));
            person
        });
        json!({"kind": "person", "person": person})
    };
    let mut office = model;
    office["id"] = json!(format!("{code}:governing-office"));
    office["country"] = json!(code);
    office["title"] = json!(f.office);
    offices.push(office);
    post(&format!("{code}:governing-office"), head);
    let money = signed(
        json!({"id": format!("{code}:opening-currency"), "country": code,
        "code": f.currency, "validity": day}),
    );
    list(pack, "/identities/people")?.append(&mut people);
    list(pack, "/identities/offices")?.append(&mut offices);
    list(pack, "/identities/terms")?.append(&mut terms);
    list(pack, "/identities/currencies")?.push(money);
    Some(())
}
/// The grand-strategy layer: the smaller state steps back and the power steps in.
fn strategy(pack: &mut Value, kit: &PowerKit) -> Option<()> {
    let code = kit.code;
    let n = &kit.profile;
    let effects = |list: &[(EffectKind, i32, Option<&str>)]| -> Value {
        list.iter()
            .map(|(kind, amount, target)| {
                let mut e = json!({"kind": kind, "amount": amount});
                if let Some(t) = target {
                    e["target"] = json!(t);
                }
                e
            })
            .collect()
    };
    let plain: Vec<_> = n.trait_effects.iter().map(|e| (e.0, e.1, None)).collect();
    let minors = list(pack, "/strategy/minors")?;
    let before = minors.len();
    // A country from the tables stays on the list as the face it shows to others.
    let stays = is_world_power(code);
    minors.retain(|m| stays || m["code"] != code);
    if minors.len() + usize::from(!stays) != before {
        return None;
    }
    for (state, share) in kit.leanings {
        let leanings =
            minors.iter_mut().find(|m| m["code"] == *state)?["leanings"].as_object_mut()?;
        leanings.insert(code.into(), json!(share));
        // Influence is a share of a whole: older friends make room.
        let total: i64 = leanings.values().filter_map(Value::as_i64).sum();
        if total > 100 {
            let others = total - i64::from(*share);
            let room = 100 - i64::from(*share);
            for (who, v) in leanings.iter_mut() {
                if who != code {
                    *v = json!((v.as_i64()? * room / others).max(1));
                }
            }
        }
    }
    let nations = list(pack, "/strategy/nations")?;
    for other in nations.iter_mut() {
        if n.neighbours.iter().any(|c| other["country"] == *c) {
            other["neighbours"].as_array_mut()?.push(json!(code));
        }
    }
    let near: Vec<&str> = (n.neighbours.iter().copied())
        .filter(|c| nations.iter().any(|x| x["country"] == *c))
        .collect();
    nations.push(
        json!({"country": code, "color": n.color, "army": n.army, "navy": n.navy,
        "air": n.air, "nuclear": kit.nuclear.force.is_some(), "envoys": n.envoys,
        "prestige": n.prestige, "assertiveness": n.assertiveness, "neighbours": near,
        "trait_name": n.trait_name, "trait_text": n.trait_text,
        "trait_effects": effects(&plain)}),
    );
    let relations = list(pack, "/strategy/relations")?;
    for (other, opinion, pacts) in kit.relations {
        let (a, b) = if code < *other {
            (code, *other)
        } else {
            (*other, code)
        };
        relations.push(json!({"a": a, "b": b, "opinion": opinion, "pacts": pacts}));
    }
    let agendas = list(pack, "/strategy/agendas")?;
    let low = code.to_lowercase();
    for ((i, a), days) in kit.agendas.iter().enumerate().zip([120, 220, 320]) {
        let requires: Vec<String> = (i > 0).then(|| format!("{low}_{i}")).into_iter().collect();
        agendas.push(
            json!({"id": format!("{low}_{}", i + 1), "branch": "national",
            "tier": i + 1, "name": a.name, "icon": a.icon, "days": days,
            "requires": requires, "country": code, "text": a.text,
            "effects": effects(a.effects)}),
        );
    }
    Some(())
}
