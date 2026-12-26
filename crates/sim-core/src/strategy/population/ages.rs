//! The ages a province opens with. Every country keeps its published ages; what is known
//! about its provinces decides who of them lives where.
use super::opening::balance;
use super::*;
use std::sync::OnceLock;

/// Age groups of the bundled table: every second band of the people, from the first on.
const KNOWN: usize = AGE_BANDS.div_ceil(2);

#[derive(Deserialize)]
struct AgeTable {
    /// Share of each group against the whole country, 1000 for the same.
    provinces: BTreeMap<String, [i64; KNOWN]>,
}
fn table() -> &'static BTreeMap<String, [i64; KNOWN]> {
    static TABLE: OnceLock<BTreeMap<String, [i64; KNOWN]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let text = include_str!("../../../../../data/province-ages-2000.json");
        serde_json::from_str::<AgeTable>(text)
            .expect("the bundled ages of provinces are valid")
            .provinces
    })
}
/// Whether the ages of a province are its own rather than those of its country.
pub fn has_own_ages(province: &str) -> bool {
    table().contains_key(province)
}
/// How common each age band is in a province against its country, in thousandths.
fn tilt(province: &str) -> [i64; AGE_BANDS] {
    table().get(province).map_or([1000; AGE_BANDS], |known| {
        std::array::from_fn(|i| (known[i / 2] + known[i.div_ceil(2)]) / 2)
    })
}
/// People of each age band in each of these provinces of one country. Provinces keep their
/// people and the country its ages.
pub(super) fn ages_by_province(ages: &[i64; AGE_BANDS], places: &[(&str, i64)]) -> Vec<Vec<i64>> {
    let people: Vec<i64> = places.iter().map(|(_, n)| *n).collect();
    let bands = apportion(people.iter().sum(), ages);
    let tilts: Vec<_> = places.iter().map(|(id, _)| tilt(id)).collect();
    let fit: Vec<Vec<i64>> = (0..AGE_BANDS)
        .map(|band| {
            (people.iter().zip(&tilts))
                .map(|(n, t)| (n / 1000 + 1) * t[band].max(1))
                .collect()
        })
        .collect();
    let split = balance(&bands, &people, &fit);
    (0..places.len())
        .map(|k| split.iter().map(|row| row[k]).collect())
        .collect()
}
