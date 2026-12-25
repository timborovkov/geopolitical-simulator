//! The named places of every province, read once from `data/cities.json`.
use super::*;
use std::sync::OnceLock;

simple_enum!(
    /// What a named place is to its province. Each kind stands at most once in each.
    CityKind {
        Main => "Main city",
        Port => "Port",
        Works => "Industrial centre",
        Town => "Second centre",
    }
);
impl CityKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Port => "port",
            Self::Works => "works",
            Self::Town => "town",
        }
    }
}
simple_enum!(
    /// How buildings look in this part of the world.
    CityLook {
        Europe => "Europe",
        NorthAmerica => "North America",
        LatinAmerica => "Latin America",
        Africa => "Africa",
        MiddleEast => "Middle East",
        SouthAsia => "South Asia",
        SoutheastAsia => "Southeast Asia",
        EastAsia => "East Asia",
        Eurasia => "Eurasia",
        Oceania => "Oceania",
    }
);
impl CityLook {
    /// Yearly growth of a smaller state without accounts of its own, per thousand. Authored.
    fn growth(self) -> i64 {
        match self {
            Self::Africa => 25,
            Self::MiddleEast => 21,
            Self::SouthAsia => 17,
            Self::LatinAmerica => 13,
            Self::SoutheastAsia => 13,
            Self::Oceania => 13,
            Self::NorthAmerica => 9,
            Self::EastAsia => 6,
            Self::Europe => 2,
            Self::Eurasia => 2,
        }
    }
}
/// A real place: name, position and size on 1 January 2000.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CityProfile {
    pub kind: CityKind,
    pub name: String,
    /// Thousandths of a degree, longitude first.
    pub at: [i32; 2],
    /// Thousands of inhabitants.
    pub people: i32,
    /// Gazetteer and record: `ne:` Natural Earth, `gn:` GeoNames.
    pub source: String,
    #[serde(default)]
    pub estimate: bool,
    /// Compass bearing of the most open water near by.
    #[serde(default)]
    pub sea: Option<i32>,
    /// Kilometres to it.
    #[serde(default)]
    pub shore: i32,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CityGroup {
    pub province: String,
    pub look: CityLook,
    /// Thousands of people in the whole province on 1 January 2000.
    pub people: i32,
    pub hubs: Vec<CityProfile>,
}
#[derive(Deserialize)]
struct Table {
    provinces: Vec<CityGroup>,
}
struct Gazetteer {
    rows: Vec<CityGroup>,
    index: BTreeMap<String, usize>,
}
fn gazetteer() -> &'static Gazetteer {
    static ROWS: OnceLock<Gazetteer> = OnceLock::new();
    ROWS.get_or_init(|| {
        let text = include_str!("../../../../../data/cities.json");
        let rows = serde_json::from_str::<Table>(text)
            .expect("the bundled city table is valid")
            .provinces;
        let index = rows
            .iter()
            .enumerate()
            .map(|(i, g)| (g.province.clone(), i))
            .collect();
        Gazetteer { rows, index }
    })
}
/// Every province with named places, and every smaller state under its own code.
pub fn city_groups() -> &'static [CityGroup] {
    &gazetteer().rows
}
pub fn city_group(province: &str) -> Option<&'static CityGroup> {
    let all = gazetteer();
    all.index.get(province).map(|i| &all.rows[*i])
}
pub fn city_profile(province: &str, kind: CityKind) -> Option<&'static CityProfile> {
    city_group(province)?.hubs.iter().find(|h| h.kind == kind)
}
impl CityGroup {
    pub fn has(&self, kind: CityKind) -> bool {
        self.hubs.iter().any(|h| h.kind == kind)
    }
    /// Growth since the start of a smaller state, whose people nobody counts one by one.
    pub(super) fn grown(&self, days: i64) -> i64 {
        i64::from(self.people) * 1000 * (365_000 + self.look.growth() * days) / 365_000
    }
    /// The place where an industry stands.
    pub fn home_of(&self, good: Good) -> CityKind {
        use Good::*;
        let wish = match good {
            Services | Consumer | Pharma | Electronics => CityKind::Main,
            Oil | Gas | Coal | Metals | Grain | Chemicals | Steel | Machinery | Vehicles | Arms => {
                CityKind::Works
            }
        };
        let next = [wish, CityKind::Town, CityKind::Main];
        next.into_iter()
            .find(|k| self.has(*k))
            .unwrap_or(CityKind::Main)
    }
}
