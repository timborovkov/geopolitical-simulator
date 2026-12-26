//! What can happen where: the hazard grid, provinces on it, and the weather of a year.
use super::*;
use std::sync::OnceLock;

const ROWS: i32 = 72;
const COLS: i32 = 144;
/// Natural hazards and climate around one province.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exposure {
    /// Strong earthquakes a century within 250 km.
    pub quake: i32,
    /// Cyclones of hurricane strength a century within 200 km, and their main month.
    pub storm: i32,
    pub storm_month: i32,
    /// Coasts of the middle latitudes have winter storms.
    pub gales: bool,
    /// Volcanoes with known eruptions near by.
    pub volcano: i32,
    /// Hundredths of a millimetre of rain a day: the whole year, and the wettest month.
    pub rain: i32,
    pub wet: i32,
    pub wet_month: i32,
    /// Usual difference of a year's rain from the mean, in percent.
    pub swing: i32,
    /// Mean of the warmest month in degrees Celsius.
    pub warm: i32,
    pub warm_month: i32,
    pub coast: bool,
    /// Tenths of a degree, longitude first.
    pub at: [i32; 2],
}
#[derive(Deserialize)]
struct GridFile {
    #[allow(dead_code)]
    note: String,
    quake: Vec<String>,
    storm: Vec<String>,
    storm_month: Vec<String>,
    volcano: Vec<String>,
    rain: Vec<String>,
    swing: Vec<String>,
    wet: Vec<String>,
    wet_month: Vec<String>,
    warm: Vec<String>,
    warm_month: Vec<String>,
}
fn grid() -> &'static GridFile {
    static GRID: OnceLock<GridFile> = OnceLock::new();
    GRID.get_or_init(|| {
        let text = include_str!("../../../../../data/hazards.json");
        serde_json::from_str(text).expect("the bundled hazard grid is valid")
    })
}
fn digit(rows: &[String], row: i32, col: i32) -> i32 {
    let row = row.clamp(0, ROWS - 1) as usize;
    let c = rows[row].as_bytes()[col.rem_euclid(COLS) as usize];
    (c as char).to_digit(36).unwrap_or(0) as i32
}
/// Undo the scale on which four steps double a rate; in hundredths.
fn hundredths(level: i32) -> i32 {
    const PART: [i32; 4] = [100, 119, 141, 168];
    PART[(level % 4) as usize] * (1 << (level / 4)) - 100
}
/// Risks of any place on the map, in tenths of a degree. This is all a province that
/// arrives later needs.
pub fn exposure_at(at: [i32; 2], coast: bool) -> Exposure {
    let g = grid();
    let col = (at[0] + 1800).div_euclid(25);
    let row = (900 - at[1]).div_euclid(25);
    let around = |rows: &[String]| -> Vec<(i32, i32, i32)> {
        let mut out = vec![];
        for r in -1..=1 {
            for c in -1..=1 {
                out.push((digit(rows, row + r, col + c), row + r, col + c));
            }
        }
        out
    };
    let middle = |rows: &[String]| digit(rows, row, col);
    let blend = |rows: &[String]| {
        let all: i32 = around(rows).iter().map(|v| hundredths(v.0)).sum();
        (hundredths(middle(rows)) * 3 + all) / 12
    };
    let near_storm = around(&g.storm)
        .into_iter()
        .max_by_key(|v| (v.0, v.1, v.2))
        .expect("nine cells");
    let share = if coast { 65 } else { 25 };
    let storm = hundredths(middle(&g.storm)).max(hundredths(near_storm.0) * share / 100) / 100;
    let volcanoes: i32 = around(&g.volcano).iter().map(|v| v.0).sum();
    Exposure {
        quake: blend(&g.quake) / 100,
        storm,
        storm_month: digit(&g.storm_month, near_storm.1, near_storm.2),
        gales: coast && (430..=640).contains(&at[1].abs()) && storm < 10,
        volcano: middle(&g.volcano).max(volcanoes / 9),
        rain: blend(&g.rain),
        wet: blend(&g.wet),
        wet_month: middle(&g.wet_month),
        swing: middle(&g.swing) * 2,
        warm: middle(&g.warm),
        warm_month: middle(&g.warm_month),
        coast,
        at,
    }
}
pub(super) fn shock_place(province: &str) -> [i32; 2] {
    province_profile(province)
        .map_or_else(|| land_facts(province).map_or([0, 0], |l| l.at), |p| p.at)
}
/// Risks of a province or of a smaller state.
pub fn exposure_of(province: &str) -> Exposure {
    static KNOWN: OnceLock<BTreeMap<String, Exposure>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        (province_profiles().iter())
            .map(|p| (p.id.clone(), exposure_at(p.at, p.port)))
            .collect()
    });
    known
        .get(province)
        .copied()
        .unwrap_or_else(|| exposure_at(shock_place(province), province_has_coast(province)))
}
/// Months between two months of the calendar, 0 to 6.
fn apart(a: i32, b: i32) -> i32 {
    let d = (a - b).rem_euclid(12);
    d.min(12 - d)
}
impl Exposure {
    /// Events a year of any size, in millionths, before weather and warming.
    pub fn yearly(&self, hazard: Hazard) -> i64 {
        i64::from(match hazard {
            Hazard::Quake => self.quake * 3500,
            Hazard::Wave | Hazard::Drought => 0,
            Hazard::Storm => {
                self.storm * if self.coast { 5000 } else { 2000 }
                    + if self.gales { 250_000 } else { 0 }
            }
            Hazard::Flood => self.wet * 250,
            Hazard::Heat => match self.warm {
                ..=16 => 0,
                w => 50_000 + (w - 17).min(10) * 6000,
            },
            Hazard::Fire => {
                if self.warm >= 17 && (60..450).contains(&self.rain) {
                    40_000 + self.swing * 1000
                } else {
                    0
                }
            }
            Hazard::Volcano => self.volcano * 4000,
        })
    }
    /// How far this month is in season, in percent; the twelve months average 100.
    pub fn season(&self, hazard: Hazard, month: i32) -> i64 {
        let peak = |at: i32, by: [i64; 4]| by.get(apart(month, at) as usize).copied().unwrap_or(0);
        match hazard {
            Hazard::Storm if self.gales => {
                peak(if self.at[1] > 0 { 1 } else { 7 }, [300, 250, 200, 0])
            }
            Hazard::Storm => peak(self.storm_month, [480, 260, 100, 0]),
            Hazard::Flood => peak(self.wet_month, [380, 270, 120, 30]),
            Hazard::Heat | Hazard::Fire => peak(self.warm_month, [600, 250, 50, 0]),
            _ => 100,
        }
    }
    /// Yearly risk in five steps for maps and lists: 0 none, 4 very high.
    pub fn grade(&self, hazard: Hazard) -> i32 {
        let steps = |v: i64, at: [i64; 4]| at.iter().filter(|a| v >= **a).count() as i32;
        match hazard {
            Hazard::Quake => steps(self.quake.into(), [2, 8, 25, 60]),
            Hazard::Wave if self.coast => steps(self.quake.into(), [8, 25, 50, 90]),
            Hazard::Wave => 0,
            Hazard::Storm if self.gales => 1,
            Hazard::Storm => steps(self.storm.into(), [4, 12, 30, 70]),
            Hazard::Flood => steps(self.wet.into(), [250, 500, 900, 1400]),
            Hazard::Drought if self.rain < 40 => 0,
            Hazard::Drought => steps(self.swing.into(), [12, 18, 24, 34]),
            Hazard::Heat => steps(self.warm.into(), [21, 28, 33, 99]),
            Hazard::Fire => steps(self.yearly(Hazard::Fire), [1, 52_000, 62_000, 75_000]),
            Hazard::Volcano => steps(self.volcano.into(), [1, 3, 6, 10]),
        }
    }
}
impl World {
    /// Weather of the last months where a province lies, from about -100 (very dry) to
    /// 100 (very wet). Spells last months and cover whole regions. It is a function of
    /// the seed and the month, so nothing is stored.
    pub fn wet_spell(&self, at: [i32; 2]) -> i32 {
        const FADE: [i64; 9] = [100, 92, 84, 76, 68, 60, 50, 40, 30];
        let tile = (at[0].div_euclid(200), at[1].div_euclid(120));
        let month = i64::from(self.day.units() / 30);
        let sum: i64 = (FADE.iter().zip(0..))
            .map(|(w, back)| {
                let key = format!("{}:sky:{}:{}:{}", self.seed, tile.0, tile.1, month - back);
                let v = Dice(crate::stable_hash(key.as_bytes())).next(201) as i64;
                w * (v - 100)
            })
            .sum();
        // Scaled so that 100 is about two and a half standard deviations.
        (sum / 312).clamp(-130, 130) as i32
    }
}
