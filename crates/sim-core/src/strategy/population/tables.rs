//! What is known about the people of each country on 1 January 2000, read once from
//! `data/population-2000.json` and `data/peoples-2000.json`.
use super::*;
use std::sync::OnceLock;

/// Published figures and marked estimates about one country. Shares are thousandths.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LandFacts {
    pub people: i64,
    /// Ten-thousandths of the people in each age band.
    pub ages: [i64; AGE_BANDS],
    /// Children a year per 10,000 women, from ages 15 to 19 up to 45 to 49.
    pub births: [i64; 7],
    /// Deaths a year per 100,000 people of each age band.
    pub deaths: [i64; AGE_BANDS],
    /// People gained from abroad a year per 100,000.
    pub net: i64,
    /// Life expectancy at birth in tenths of a year.
    pub life: i32,
    pub urban: i32,
    pub work: [i64; 3],
    pub idle: i64,
    pub active: i64,
    #[serde(rename = "self")]
    pub own_account: i64,
    /// Adults with upper secondary schooling, then secondary and tertiary enrolment.
    pub school: [i32; 3],
    pub literate: i32,
    pub foreign: i32,
    /// Money sent home from abroad, in hundredths of a percent of output.
    pub remitted: i32,
    /// Income a head in international dollars of 2021.
    pub income: i64,
    /// Middle of the settled land in tenths of a degree, longitude first.
    pub at: [i32; 2],
    pub borders: Vec<String>,
    /// Figures that are estimates rather than published.
    #[serde(default)]
    pub guess: Vec<String>,
}
#[derive(Deserialize)]
struct LandTable {
    countries: BTreeMap<String, LandFacts>,
}
/// A people: a name, and which peoples feel close to it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct PeopleProfile {
    pub id: String,
    pub name: String,
    /// Family of related peoples.
    pub kin: String,
    /// The language most of them speak at home.
    pub tongue: String,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct FaithProfile {
    pub id: String,
    pub name: String,
    pub family: String,
}
/// One people within one country at the start. Shares are thousandths.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PeopleRow {
    pub people: String,
    pub share: i64,
    #[serde(default)]
    pub faiths: BTreeMap<String, i64>,
    /// Where they mostly live: longitude and latitude in tenths of a degree, a radius in
    /// kilometres and a weight. Empty means everywhere alike.
    #[serde(default)]
    pub homes: Vec<[i64; 4]>,
    /// -100 for a people of the countryside, 100 for one of the towns.
    #[serde(default)]
    pub town: i64,
    /// Parts of the row who hold a foreign passport, have no papers, or fled here.
    #[serde(default)]
    pub abroad: i64,
    #[serde(default)]
    pub without: i64,
    #[serde(default)]
    pub refugee: i64,
}
#[derive(Clone, Debug, Deserialize)]
pub(super) struct PeopleLand {
    pub peoples: Vec<PeopleRow>,
}
#[derive(Clone, Debug, Deserialize)]
pub(in crate::strategy) struct ProvinceShare {
    pub people: String,
    pub share: i64,
}
#[derive(Deserialize)]
struct PeopleTable {
    peoples: Vec<PeopleProfile>,
    faiths: Vec<FaithProfile>,
    countries: BTreeMap<String, PeopleLand>,
    #[serde(default)]
    provinces: BTreeMap<String, Vec<ProvinceShare>>,
}
fn lands() -> &'static BTreeMap<String, LandFacts> {
    static LANDS: OnceLock<BTreeMap<String, LandFacts>> = OnceLock::new();
    LANDS.get_or_init(|| {
        let text = include_str!("../../../../../data/population-2000.json");
        serde_json::from_str::<LandTable>(text)
            .expect("the bundled population table is valid")
            .countries
    })
}
fn people_table() -> &'static PeopleTable {
    static TABLE: OnceLock<PeopleTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let text = include_str!("../../../../../data/peoples-2000.json");
        let mut t: PeopleTable =
            serde_json::from_str(text).expect("the bundled table of peoples is valid");
        t.peoples.sort_by(|a, b| a.id.cmp(&b.id));
        t.faiths.sort_by(|a, b| a.id.cmp(&b.id));
        t
    })
}
/// What is known about a country, by its three-letter code.
pub fn land_facts(code: &str) -> Option<&'static LandFacts> {
    lands().get(code)
}
/// Every country the population table knows.
pub fn land_codes() -> impl Iterator<Item = &'static str> {
    lands().keys().map(String::as_str)
}
pub(super) fn people_rows(code: &str) -> Option<&'static PeopleLand> {
    people_table().countries.get(code)
}
/// The entry of a people that lives in one province of a country and is too few to stand
/// in the row of the whole country, as another country has it.
pub(super) fn stray_people(id: &str) -> Option<PeopleRow> {
    let mut rows = (people_table().countries.values()).flat_map(|l| &l.peoples);
    let row = rows.find(|r| r.people == id)?;
    Some(PeopleRow {
        share: 1,
        homes: vec![],
        abroad: 0,
        without: 0,
        refugee: 0,
        ..row.clone()
    })
}
pub(super) fn province_exception(province: &str) -> Option<&'static [ProvinceShare]> {
    let known = people_table().provinces.get(province);
    known.map(Vec::as_slice).or_else(|| world_peoples(province))
}
pub fn people_profiles() -> &'static [PeopleProfile] {
    &people_table().peoples
}
pub fn faith_profiles() -> &'static [FaithProfile] {
    &people_table().faiths
}
macro_rules! table_id {
    ($(#[$m:meta])* $name:ident, $profile:ident, $rows:ident, $what:literal) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u16);
        impl $name {
            pub fn find(id: &str) -> Option<Self> {
                $rows().binary_search_by(|p| p.id.as_str().cmp(id)).ok().map(|i| Self(i as u16))
            }
            /// Position in the bundled table.
            pub(super) fn place(self) -> usize {
                usize::from(self.0)
            }
            pub fn profile(self) -> &'static $profile {
                &$rows()[usize::from(self.0)]
            }
            pub fn id(self) -> &'static str {
                &self.profile().id
            }
            pub fn name(self) -> &'static str {
                &self.profile().name
            }
        }
        impl Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.id())
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let id = String::deserialize(d)?;
                Self::find(&id)
                    .ok_or_else(|| serde::de::Error::custom(format!(concat!("Unknown ", $what, " {}"), id)))
            }
        }
    };
}
table_id!(
    /// A people of the bundled table; saved by its name, so the table can grow.
    PeopleId, PeopleProfile, people_profiles, "people"
);
table_id!(
    /// A faith of the bundled table.
    FaithId, FaithProfile, faith_profiles, "faith"
);
impl PeopleId {
    /// How close two peoples feel: 0 strangers, 1 a shared family, 2 a shared language, 3 the same.
    pub fn closeness(self, other: Self) -> i32 {
        if self == other {
            return 3;
        }
        let (a, b) = (self.profile(), other.profile());
        if a.tongue == b.tongue {
            2
        } else {
            i32::from(a.kin == b.kin)
        }
    }
}
