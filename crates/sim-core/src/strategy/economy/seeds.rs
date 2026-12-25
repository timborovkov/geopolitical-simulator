//! Published figures of 2000 by country, and what stands in for them where none exist.
//! `data/economy-2000.json` and `data/economy-trade-2000.json` name their sources.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct EcoRecord {
    /// Million dollars in `gdp`, otherwise thousandths of GDP.
    #[serde(default)]
    pub macros: BTreeMap<String, i64>,
    /// Yearly output in the unit of each good.
    #[serde(default)]
    pub output: BTreeMap<String, i64>,
    /// Thousandths of electricity by source.
    #[serde(default)]
    pub power: BTreeMap<String, i64>,
}
#[derive(Deserialize)]
struct RawCountry {
    #[serde(default, rename = "macro")]
    macros: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    output: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    power: BTreeMap<String, i64>,
}
#[derive(Deserialize)]
struct RawFacts {
    countries: BTreeMap<String, RawCountry>,
}
#[derive(Deserialize)]
struct RawFlow {
    exp: Vec<i64>,
    imp: Vec<i64>,
}
#[derive(Deserialize)]
struct RawTrade {
    goods: Vec<String>,
    countries: BTreeMap<String, RawFlow>,
}
fn numbers(raw: &BTreeMap<String, serde_json::Value>) -> BTreeMap<String, i64> {
    raw.iter()
        .filter_map(|(k, v)| Some((k.clone(), v.as_i64()?)))
        .collect()
}
pub fn eco_record(code: &str) -> Option<&'static EcoRecord> {
    static FACTS: OnceLock<BTreeMap<String, EcoRecord>> = OnceLock::new();
    FACTS
        .get_or_init(|| {
            let text = include_str!("../../../../../data/economy-2000.json");
            let raw: RawFacts = serde_json::from_str(text).expect("bundled facts are valid");
            raw.countries
                .iter()
                .map(|(code, c)| {
                    let record = EcoRecord {
                        macros: numbers(&c.macros),
                        output: numbers(&c.output),
                        power: c.power.clone(),
                    };
                    (code.clone(), record)
                })
                .collect()
        })
        .get(code)
}
/// Exports and imports of 2000 by good, in million dollars.
pub fn eco_trade_of(code: &str) -> [Vec<i64>; 2] {
    static TRADE: OnceLock<RawTrade> = OnceLock::new();
    let raw = TRADE.get_or_init(|| {
        let text = include_str!("../../../../../data/economy-trade-2000.json");
        serde_json::from_str(text).expect("bundled trade is valid")
    });
    let mut sums = [vec![0; ECO_GOODS], vec![0; ECO_GOODS]];
    if let Some(c) = raw.countries.get(code) {
        for (i, id) in raw.goods.iter().enumerate() {
            let g = eco_table()
                .good(id)
                .expect("trade lists goods of the table");
            sums[0][g] += c.exp[i];
            sums[1][g] += c.imp[i];
        }
    }
    sums
}
/// Usual shares at three levels of income, used where a country publishes nothing: farming,
/// industry, government, investment, health, schools, military, transfers.
const USUAL: [(i64, [i64; 8]); 3] = [
    (700, [330, 230, 120, 200, 45, 35, 18, 15]),
    (3000, [140, 340, 145, 220, 55, 42, 20, 70]),
    (15_000, [30, 290, 190, 225, 85, 52, 17, 135]),
];
fn usual(income: i64, i: usize) -> i64 {
    let [low, mid, high] = USUAL;
    let mix = |a: (i64, [i64; 8]), b: (i64, [i64; 8])| {
        let w = (income - a.0).clamp(0, b.0 - a.0);
        a.1[i] + (b.1[i] - a.1[i]) * w / (b.0 - a.0)
    };
    if income < mid.0 {
        mix(low, mid)
    } else {
        mix(mid, high)
    }
}
/// Which building types make electricity from which source.
const POWER: [(&str, &str); 6] = [
    ("coal", "coal_power"),
    ("gas", "gas_power"),
    ("oil", "oil_power"),
    ("hydro", "hydro_power"),
    ("nuclear", "nuclear_power"),
    ("wind", "wind_power"),
];
/// Technologies whose methods were in ordinary use by 2000, from the poorest user up:
/// dollars of output a head at which buildings of a country can use them.
const KNOWN: [(&str, i64); 26] = [
    ("tractors", 300),
    ("heavy_plant", 300),
    ("refining", 300),
    ("precision_tools", 700),
    ("retail", 700),
    ("oil_recovery", 700),
    ("turbines", 700),
    ("modern_medicine", 700),
    ("jet_engines", 900),
    ("containers", 900),
    ("nuclear_power", 0),
    ("petrochemistry", 1500),
    ("modern_steel", 900),
    ("modern_mining", 1500),
    ("modern_farming", 5000),
    ("computer_control", 6000),
    ("modern_building", 6000),
    ("personal_computers", 2500),
    ("fashion_houses", 5000),
    ("electric_steel", 5000),
    ("microchips", 0),
    ("automation", 9000),
    ("mobile_phones", 2500),
    ("wind", 0),
    ("biotech", 12_000),
    ("fine_chips", 9000),
];
/// GDP in million dollars where neither the World Bank nor the United Nations publishes any.
/// Taiwan's is an estimate of our own that follows a published 288 billion for 1999.
const ESTIMATES: [(&str, i64); 1] = [("TWN", 310_000)];
/// Whether a country's output is known. Those without, such as Western Sahara and the French
/// departments overseas, are counted in published figures with the country that holds them.
pub fn eco_known_land(code: &str) -> bool {
    ESTIMATES.iter().any(|e| e.0 == code)
        || eco_record(code).is_some_and(|r| r.macros.contains_key("gdp"))
}
/// Everything the opening needs about one country. `gdp` in million dollars wins over the
/// published figure when the campaign has its own.
pub fn eco_land_seed(code: &str, gdp: Option<i64>, places: Vec<EcoPlaceSeed>) -> EcoLandSeed {
    let t = eco_table();
    let blank = EcoRecord::default();
    let facts = eco_record(code).unwrap_or(&blank);
    let people: i64 = places.iter().map(|p| p.people).sum::<i64>().max(1);
    let gdp = gdp
        .or_else(|| facts.macros.get("gdp").copied())
        .or_else(|| ESTIMATES.iter().find(|e| e.0 == code).map(|e| e.1))
        .unwrap_or(people * 1500 / 1_000_000)
        .max(1);
    let income = (gdp as i128 * 1_000_000 / people as i128) as i64;
    let get = |key: &str, i: usize| {
        facts
            .macros
            .get(key)
            .copied()
            .filter(|v| *v > 0)
            .unwrap_or(usual(income, i))
    };
    let farm = get("agr", 0);
    let industry = get("ind", 1);
    let services = facts
        .macros
        .get("srv")
        .copied()
        .filter(|v| *v > 0)
        .unwrap_or((1000 - farm - industry).max(150));
    let all = (farm + industry + services).max(1);
    let sectors = [
        farm * 1000 / all,
        industry * 1000 / all,
        1000 - farm * 1000 / all - industry * 1000 / all,
    ];
    let investment = get("inv", 3).clamp(60, 400);
    let health = get("hea", 4);
    // Published for the state; homes pay the rest.
    let schools = get("edu", 5) * 1000 / 850;
    let ghe = facts
        .macros
        .get("hea_gov")
        .copied()
        .filter(|v| *v > 0)
        .unwrap_or(health * 55 / 100);
    let [mut exports, mut imports] = eco_trade_of(code);
    let share = |key: &str| facts.macros.get(key).copied().unwrap_or(0) * gdp / 1000;
    let business = t.good("business").expect("business services");
    exports[business] = share("serv_exp");
    imports[business] = share("serv_imp");
    let sum = |v: &[i64]| v.iter().sum::<i64>();
    // Ships bought and sold for the sake of a flag never come to the country.
    if let Some(ships) = t.good("ships") {
        for side in [&mut exports, &mut imports] {
            side[ships] = side[ships].min(gdp * 3 / 100);
        }
    }
    let net = if share("exp") > 0 && share("imp") > 0 {
        (share("exp") - share("imp")).max(-gdp * 6 / 10)
    } else {
        (sum(&exports) - sum(&imports)).clamp(-gdp * 15 / 100, gdp * 15 / 100)
    };
    let output = facts
        .output
        .iter()
        .filter_map(|(id, v)| {
            let g = t.good(id)?;
            Some((
                g,
                (*v as i128 * t.goods.get(g)?.price as i128 / 1_000_000) as i64,
            ))
        })
        .collect();
    // Countries that neither grow nor dig a good only pass on what they bought.
    let output: BTreeMap<usize, i64> = output;
    for g in (0..ECO_GOODS).filter(|g| eco_needs_nature(*g)) {
        let own = output.get(&g).copied().unwrap_or(0) * 95 / 100;
        let passed = (exports[g] - own).max(0);
        exports[g] -= passed;
        imports[g] = (imports[g] - passed).max(0);
    }
    let mut power: BTreeMap<usize, i64> = POWER
        .iter()
        .filter_map(|(source, kind)| Some((t.kind(kind)?, *facts.power.get(*source)?)))
        .collect();
    if power.values().sum::<i64>() == 0 {
        power = [("oil_power", 600), ("hydro_power", 400)]
            .iter()
            .filter_map(|(k, v)| Some((t.kind(k)?, *v)))
            .collect();
    }
    EcoLandSeed {
        code: code.into(),
        market: code.into(),
        gdp,
        sectors,
        government: get("gov", 2).clamp(50, 400),
        investment,
        // Three fifths where nothing is known. Published shares below two fifths come from
        // countries with thin records of their capital, so they count as two fifths. AUTHORED.
        wear: facts
            .macros
            .get("wear")
            .map_or(600, |w| w * 1000 / investment)
            .clamp(500, 950),
        military: get("mil", 6),
        health,
        free_health: (ghe * 1000 / health.max(1)).clamp(0, 950),
        schools,
        free_schools: 850,
        transfers: usual(income, 7),
        workers: [0; 3],
        exports,
        imports,
        near: Default::default(),
        net,
        turnover: share("exp") + share("imp"),
        output,
        power,
        known: KNOWN
            .iter()
            .filter(|(_, from)| income >= *from)
            .map(|(id, _)| (*id).to_string())
            .collect(),
        places,
    }
}
/// Goods of a certain climate or a rare rock. The published lists of who makes them are complete.
pub fn eco_needs_nature(good: usize) -> bool {
    let ids = ["coffee", "rubber", "bauxite", "uranium", "phosphates"];
    eco_table()
        .goods
        .get(good)
        .is_some_and(|g| ids.contains(&g.id.as_str()))
}
/// Goods that the older, shorter list of provincial specialities stands for.
pub fn eco_known_for(speciality: &str) -> Vec<usize> {
    let ids: &[&str] = match speciality {
        "grain" => &["grain", "meat", "produce"],
        "metals" => &[
            "iron_ore",
            "copper",
            "bauxite",
            "rare_metals",
            "gold",
            "aluminium",
        ],
        "machinery" => &["machine_tools", "engines", "electrical"],
        "vehicles" => &["cars"],
        "consumer" => &["clothes", "furniture", "household"],
        "electronics" => &["electronics", "chips", "computers", "appliances"],
        "services" => &["business", "software", "telecom"],
        "arms" => &[
            "small_arms",
            "ammunition",
            "heavy_weapons",
            "missiles",
            "aircraft",
        ],
        "pharma" => &["medicines"],
        "chemicals" => &["chemicals", "plastics", "fertiliser", "fuel"],
        other => &[other],
    };
    ids.iter().filter_map(|id| eco_table().good(id)).collect()
}
