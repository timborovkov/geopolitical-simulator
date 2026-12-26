//! Reading the tables, and the few measures every rule below asks for.
use super::*;

#[derive(Deserialize)]
pub(super) struct DebtRow {
    pub code: String,
    /// Percent of output when the year 2000 began.
    pub debt_pct: i64,
    pub source: String,
    /// Percent of the debt owed abroad.
    #[serde(default)]
    pub foreign_pct: Option<i64>,
    /// Paid in 2000 on the debt abroad, in basis points of it.
    #[serde(default)]
    pub interest_bps: Option<i32>,
    #[serde(default)]
    pub repaid_bps: Option<i32>,
}
#[derive(Deserialize)]
struct Debts {
    countries: Vec<DebtRow>,
}
#[derive(Deserialize)]
pub(super) struct Row {
    pub code: String,
    pub name: String,
    pub income: String,
    pub capital: String,
    pub capital_at: [f64; 2],
    pub regime: String,
    pub currency: String,
    #[serde(default)]
    pub houses: Vec<HouseRow>,
    pub ballot: String,
    #[serde(default)]
    pub next_election: String,
    #[serde(default)]
    pub president_next: String,
    #[serde(default)]
    pub term_years: Option<u16>,
    #[serde(default)]
    pub turnout: Option<i32>,
    pub tension: i32,
    #[serde(default)]
    pub incoming: Option<IncomingRow>,
    pub leader: String,
    pub leader_office: String,
    #[serde(default)]
    pub parties: Vec<PartyRow>,
    #[serde(default)]
    pub religion: BTreeMap<String, f64>,
    pub gdp_published: String,
    pub stats: BTreeMap<String, (i64, String, i64)>,
    /// Thousandths of the electricity by source, whether it is published, and its year.
    pub power: ([i32; POWER_SOURCES], String, i64),
}
/// A government elected before the campaign that takes office after it begins.
#[derive(Deserialize)]
pub(super) struct IncomingRow {
    pub executive: String,
    pub executive_from: String,
    #[serde(default)]
    pub house_seats: Option<i32>,
    pub seats: BTreeMap<String, f64>,
}
#[derive(Deserialize)]
pub(super) struct HouseRow {
    pub name: String,
    pub seats: i32,
    pub upper: bool,
}
#[derive(Deserialize)]
pub(super) struct PartyRow {
    pub name: String,
    #[serde(default)]
    pub leader: Option<String>,
    pub ideology: String,
    pub economic: i32,
    pub social: i32,
    #[serde(default)]
    pub seats: Option<f64>,
    #[serde(default)]
    pub governing: bool,
}
#[derive(Deserialize)]
pub(super) struct ProvinceRow {
    pub id: String,
    pub country: String,
    pub name: String,
    pub people: i32,
    pub economy: i32,
    pub restive: i32,
    pub capital: bool,
    pub at: [i32; 2],
    pub coast: bool,
    pub division: String,
    /// Thousandths by people.
    pub peoples: BTreeMap<String, i64>,
}
#[derive(Deserialize)]
struct World2000 {
    countries: Vec<Row>,
}
#[derive(Deserialize)]
struct Provinces {
    borders: Vec<(String, String)>,
    provinces: Vec<ProvinceRow>,
}
#[derive(Deserialize)]
struct Area {
    given: Vec<String>,
    family: Vec<String>,
    family_first: bool,
}
#[derive(Deserialize)]
struct NameBook {
    areas: BTreeMap<String, Area>,
    countries: BTreeMap<String, String>,
}
/// What the content pack says about a country as a smaller state.
#[derive(Deserialize)]
struct PackStates {
    strategy: PackMinors,
}
#[derive(Deserialize)]
struct PackMinors {
    minors: Vec<MinorProfile>,
}
pub(super) struct Tables {
    pub countries: Vec<Row>,
    pub debts: Vec<DebtRow>,
    provinces: Provinces,
    names: NameBook,
    minors: Vec<MinorProfile>,
}
pub(super) fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    fn read<T: serde::de::DeserializeOwned>(what: &str, text: &str) -> T {
        serde_json::from_str(text).unwrap_or_else(|e| panic!("the bundled {what}: {e}"))
    }
    TABLES.get_or_init(|| Tables {
        countries: read::<World2000>(
            "country table",
            include_str!("../../../../../../data/world-2000.json"),
        )
        .countries,
        provinces: read(
            "world provinces",
            include_str!("../../../../../../data/world-provinces.json"),
        ),
        debts: read::<Debts>(
            "debt table",
            include_str!("../../../../../../data/world-debt-2000.json"),
        )
        .countries,
        names: read(
            "book of names",
            include_str!("../../../../../../data/world-names.json"),
        ),
        minors: read::<PackStates>(
            "content pack",
            include_str!("../../../../../../data/initial-2000-grand-strategy.json"),
        )
        .strategy
        .minors,
    })
}

/// One country with the measures the rules use.
pub(super) struct Land {
    pub row: &'static Row,
    pub code: &'static str,
    pub name: &'static str,
    pub region: &'static str,
    pub regime: Regime,
    pub minor: &'static MinorProfile,
    pub provinces: Vec<&'static ProvinceRow>,
    /// Countries across a land border.
    pub near: Vec<&'static str>,
    pub people: i64,
    /// Million US dollars.
    pub gdp: i64,
    /// 0 poor to 3 rich, by the World Bank's income group.
    pub wealth: usize,
    /// 0 calm to 3 at war with itself.
    pub tension: i32,
    /// A number of its own, so that equal countries do not read alike.
    pub draw: usize,
    given: &'static [String],
    family: &'static [String],
    family_first: bool,
}
impl Land {
    pub fn new(tables: &'static Tables, row: &'static Row) -> Self {
        let code = row.code.as_str();
        let minor = (tables.minors.iter())
            .find(|m| m.code == code)
            .unwrap_or_else(|| panic!("{code} is no smaller state of the pack"));
        let area = &tables.names.areas[&tables.names.countries[code]];
        let across = |(a, b): &'static (String, String)| {
            let other = if a == code { b } else { a };
            (a == code || b == code).then_some(other.as_str())
        };
        Self {
            row,
            code,
            name: &row.name,
            region: &minor.region,
            regime: serde_json::from_value(serde_json::json!(row.regime))
                .unwrap_or_else(|e| panic!("{code}: {e}")),
            minor,
            provinces: (tables.provinces.provinces.iter())
                .filter(|p| p.country == code)
                .collect(),
            near: tables.provinces.borders.iter().filter_map(across).collect(),
            people: land_facts(code)
                .unwrap_or_else(|| panic!("{code}: no population"))
                .people,
            gdp: row.stats["gdp"].0,
            wealth: match row.income.as_str() {
                "low" => 0,
                "lower_middle" => 1,
                "upper_middle" => 2,
                _ => 3,
            },
            tension: row.tension,
            draw: code.bytes().fold(7, |n, b| n * 31 + usize::from(b)),
            given: &area.given,
            family: &area.family,
            family_first: area.family_first,
        }
    }
    /// A figure of the table; thousandths, basis points or persons as its name says.
    pub fn stat(&self, key: &str) -> i64 {
        self.row.stats.get(key).map_or(0, |v| v.0)
    }
    pub fn debt(&self) -> &'static DebtRow {
        let row = tables().debts.iter().find(|r| r.code == self.code);
        row.unwrap_or_else(|| panic!("{}: no debt", self.code))
    }
    pub fn facts(&self) -> &'static LandFacts {
        land_facts(self.code).expect("checked when the land was read")
    }
    pub fn published(&self, key: &str) -> bool {
        (self.row.stats.get(key)).is_some_and(|v| v.1 == "published_observation")
    }
    pub fn by_wealth(&self, values: [i32; 4]) -> i32 {
        values[self.wealth]
    }
    pub fn coast(&self) -> bool {
        self.provinces.iter().any(|p| p.coast)
    }
    pub fn pick(&self, salt: usize, list: &[&'static str]) -> &'static str {
        list[(self.draw / (salt + 1) + salt) % list.len()]
    }
    /// Percent of believers of one faith.
    pub fn faith(&self, words: &[&str]) -> i32 {
        let ours = |name: &str| words.iter().any(|w| name.to_lowercase().contains(w));
        let all = self.row.religion.iter().filter(|(k, _)| ours(k));
        all.map(|(_, v)| *v).sum::<f64>().round() as i32
    }
    pub fn muslim(&self) -> bool {
        self.faith(&["muslim", "islam", "sunni", "shi"]) >= 50
    }
    /// Given and family names from the book, a different handful for every use.
    pub fn names<const G: usize, const F: usize>(
        &self,
        salt: usize,
    ) -> ([&'static str; G], [&'static str; F]) {
        let turn = |list: &'static [String], step: usize| {
            let at = self.draw % list.len() + salt * step;
            move |i: usize| list[(at + i) % list.len()].as_str()
        };
        (
            std::array::from_fn(turn(self.given, 5)),
            std::array::from_fn(turn(self.family, 3)),
        )
    }
    pub fn envoys(&self) -> Pool {
        let (given, family) = self.names(5);
        (given, family, self.family_first)
    }
    pub fn officers(&self, names: ([&'static str; 8], [&'static str; 12])) -> Officers {
        Officers {
            given: names.0,
            family: names.1,
            family_first: self.family_first,
        }
    }
}
/// Founding members of an organisation of the year 2000.
pub(super) fn member(org: &str, code: &str) -> bool {
    founding_members(org).split(' ').any(|c| c == code)
}
/// Whole parts of a total by weight; the largest remainders get what is left over.
pub(super) fn split(total: i32, weights: &[i64]) -> Vec<i32> {
    apportion(i64::from(total), weights)
        .into_iter()
        .map(|v| v as i32)
        .collect()
}
/// The province a country is governed from.
pub(super) fn capital(code: &str) -> Option<&'static str> {
    let rows = &tables().provinces.provinces;
    rows.iter()
        .find(|p| p.capital && p.country == code)
        .map(|p| p.id.as_str())
}
/// Where the electricity of a country built from the tables came from.
pub(in crate::strategy) fn world_power_mix(code: &str) -> Option<[i32; POWER_SOURCES]> {
    let rows = &tables().countries;
    let at = rows.binary_search_by(|r| r.code.as_str().cmp(code)).ok()?;
    Some(rows[at].power.0)
}
/// Who lives in a province built from the tables, by its identity.
pub(in crate::strategy) fn world_peoples(province: &str) -> Option<&'static [ProvinceShare]> {
    static BOOK: OnceLock<BTreeMap<&'static str, Vec<ProvinceShare>>> = OnceLock::new();
    let book = BOOK.get_or_init(|| {
        let rows = tables().provinces.provinces.iter();
        rows.map(|p| {
            let shares = p.peoples.iter().map(|(people, share)| ProvinceShare {
                people: people.clone(),
                share: *share,
            });
            (p.id.as_str(), shares.collect())
        })
        .collect()
    });
    book.get(province).map(Vec::as_slice)
}
/// Whether the opening output of a country is an estimate and not a published figure.
pub fn output_is_estimated(code: &str) -> bool {
    let row = tables().countries.iter().find(|r| r.code == code);
    row.is_some_and(|r| r.stats["gdp"].1 != "published_observation")
}
/// Whether the opening debt of a country is an estimate and not its published debt.
pub fn debt_is_estimated(code: &str) -> bool {
    let row = tables().debts.iter().find(|r| r.code == code);
    row.is_some_and(|r| r.source == "estimated")
}
