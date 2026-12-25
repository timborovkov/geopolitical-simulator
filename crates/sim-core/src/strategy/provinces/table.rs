//! The authored list of provinces, read once from `data/provinces.json`.
use super::*;
use std::sync::OnceLock;

/// What a province is and what it opens with. Shares are thousandths of the country.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProvinceProfile {
    pub id: String,
    pub country: CountryId,
    pub name: String,
    pub people: i32,
    pub economy: i32,
    /// Opening quality of roads, rail, power and telephones, 0 to 100.
    pub infrastructure: i32,
    /// Points of mood lost to an old quarrel with the capital.
    pub restive: i32,
    /// Reaches the sea or navigable water open to seagoing ships.
    pub port: bool,
    /// Middle of the province in tenths of a degree, longitude first.
    pub at: [i32; 2],
    pub specialities: Vec<Good>,
    /// Reference divisions it is drawn from.
    pub divisions: Vec<String>,
}
impl ProvinceProfile {
    pub fn special(&self, good: Good) -> bool {
        self.specialities.contains(&good)
    }
}
#[derive(Deserialize)]
struct Table {
    #[allow(dead_code)]
    note: String,
    provinces: Vec<ProvinceProfile>,
}
struct Atlas {
    rows: Vec<ProvinceProfile>,
    index: BTreeMap<&'static str, usize>,
}
fn atlas() -> &'static Atlas {
    static ATLAS: OnceLock<Atlas> = OnceLock::new();
    static ROWS: OnceLock<Vec<ProvinceProfile>> = OnceLock::new();
    ATLAS.get_or_init(|| {
        let rows = ROWS.get_or_init(|| {
            let text = include_str!("../../../../../data/provinces.json");
            serde_json::from_str::<Table>(text)
                .expect("the bundled province table is valid")
                .provinces
                .into_iter()
                .chain(kit_provinces())
                .collect()
        });
        Atlas {
            rows: rows.clone(),
            index: rows
                .iter()
                .enumerate()
                .map(|(i, p)| (p.id.as_str(), i))
                .collect(),
        }
    })
}
/// Every province of a country that is played as a power in some campaign. Smaller states have one each, under the
/// state's own code, and no entry here.
pub fn province_profiles() -> &'static [ProvinceProfile] {
    &atlas().rows
}
pub fn province_profile(id: &str) -> Option<&'static ProvinceProfile> {
    let atlas = atlas();
    atlas.index.get(id).map(|i| &atlas.rows[*i])
}
/// Smaller states without a sea; the ones on the Caspian do have ports.
const INLAND: [&str; 35] = [
    "AFG", "ARM", "AUT", "BDI", "BFA", "BLR", "BOL", "BTN", "BWA", "CAF", "CHE", "CZE", "ETH",
    "HUN", "KGZ", "LAO", "LSO", "LUX", "MDA", "MKD", "MLI", "MNG", "MWI", "NER", "NPL", "PRY",
    "RWA", "SVK", "SWZ", "TCD", "TJK", "UGA", "UZB", "ZMB", "ZWE",
];
/// Whether a province, or a smaller state, has a coast to build a port on.
pub fn province_has_coast(id: &str) -> bool {
    province_profile(id).map_or(!INLAND.contains(&id), |p| p.port)
}
/// Roads and power in smaller states at the start: an authored level by region.
pub(in crate::strategy) fn minor_infrastructure(region: &str, stability: i32) -> i32 {
    let base = match region {
        "europe" => 56,
        "north_america" | "caribbean" => 42,
        "east_asia" => 66,
        "middle_east" => 48,
        "eurasia" => 38,
        "oceania" => 40,
        "latin_america" | "north_africa" => 36,
        "southeast_asia" => 38,
        "south_asia" => 24,
        _ => 18,
    };
    (base + (stability - 50) / 4).clamp(8, 85)
}
