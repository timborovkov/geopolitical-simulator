//! Monarchies among the countries built from the tables, on 1 January 2000.
//!
//! Reigning monarchs and heirs come from the CIA World Factbook 2000; the sources of the
//! birth years are listed in `docs/world-countries.md`. Claims and respect are authored game values. Oman and
//! Swaziland had named no heir. Malaysia's rulers take turns: the deputy stands next.
use super::OpeningCrown;

const fn crown(
    country: &'static str,
    house: &'static str,
    born: i32,
    respect: i32,
    heirs: &'static [(i32, i32)],
) -> OpeningCrown {
    OpeningCrown {
        country,
        house,
        born,
        respect,
        heirs,
    }
}
pub(super) const WORLD_CROWNS: &[OpeningCrown] = &[
    crown("ARE", "House of Nahyan", 1918, 84, &[(1948, 82)]),
    crown(
        "AUS",
        "House of Windsor",
        1926,
        55,
        &[(1948, 72), (1982, 85), (1984, 80)],
    ),
    crown(
        "BEL",
        "House of Saxe-Coburg and Gotha",
        1934,
        62,
        &[(1960, 85), (1962, 75)],
    ),
    crown("BHR", "House of Khalifa", 1950, 55, &[(1969, 80)]),
    crown(
        "BHS",
        "House of Windsor",
        1926,
        62,
        &[(1948, 75), (1982, 85), (1984, 80)],
    ),
    crown(
        "BLZ",
        "House of Windsor",
        1926,
        58,
        &[(1948, 75), (1982, 85), (1984, 80)],
    ),
    crown("BRN", "House of Bolkiah", 1946, 72, &[(1974, 88)]),
    crown("BTN", "House of Wangchuck", 1955, 82, &[(1980, 85)]),
    crown(
        "DNK",
        "House of Glücksburg",
        1940,
        76,
        &[(1968, 90), (1969, 80)],
    ),
    crown(
        "ESP",
        "House of Bourbon",
        1938,
        70,
        &[(1968, 88), (1963, 70)],
    ),
    crown(
        "JAM",
        "House of Windsor",
        1926,
        52,
        &[(1948, 70), (1982, 80), (1984, 75)],
    ),
    crown("JOR", "Hashemites", 1962, 62, &[(1980, 80)]),
    crown("KHM", "House of Norodom", 1922, 70, &[(1944, 55)]),
    crown("KWT", "House of Sabah", 1926, 62, &[(1930, 70)]),
    crown("LSO", "House of Moshoeshoe", 1963, 60, &[(1966, 75)]),
    crown(
        "LUX",
        "House of Nassau-Weilburg",
        1921,
        76,
        &[(1955, 92), (1981, 88)],
    ),
    crown("MAR", "Alaouite dynasty", 1963, 68, &[(1970, 80)]),
    crown(
        "MYS",
        "Rulers of the nine royal states",
        1926,
        64,
        &[(1962, 75)],
    ),
    crown(
        "NLD",
        "House of Orange-Nassau",
        1938,
        74,
        &[(1967, 88), (1968, 80)],
    ),
    crown(
        "NOR",
        "House of Glücksburg",
        1937,
        74,
        &[(1973, 88), (1971, 70)],
    ),
    crown("NPL", "Shah dynasty", 1945, 66, &[(1971, 80), (1978, 70)]),
    crown(
        "NZL",
        "House of Windsor",
        1926,
        60,
        &[(1948, 75), (1982, 85), (1984, 80)],
    ),
    crown("OMN", "House of Busaid", 1940, 76, &[]),
    crown(
        "PNG",
        "House of Windsor",
        1926,
        64,
        &[(1948, 75), (1982, 80), (1984, 75)],
    ),
    crown("QAT", "House of Thani", 1952, 62, &[(1978, 72)]),
    crown(
        "SLB",
        "House of Windsor",
        1926,
        62,
        &[(1948, 75), (1982, 80), (1984, 75)],
    ),
    crown(
        "SWE",
        "House of Bernadotte",
        1946,
        70,
        &[(1977, 90), (1979, 80)],
    ),
    crown("SWZ", "House of Dlamini", 1968, 62, &[]),
    crown(
        "THA",
        "House of Chakri",
        1927,
        90,
        &[(1952, 72), (1955, 70)],
    ),
    crown("TON", "House of Tupou", 1918, 74, &[(1948, 82)]),
];
