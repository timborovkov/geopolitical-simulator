//! What each economy consisted of in 2000.
//!
//! Shares come from the World Bank's World Development Indicators for 2000 (the
//! nearest year where 2000 is missing; docs/economic-growth.md lists every exception and
//! every value written by hand).
use super::*;

/// One country's opening structure. Shares are tenths of a percent.
#[derive(Clone, Copy, Debug)]
pub struct EconProfile {
    pub id: &'static str,
    /// Value added in farming, industry with building, manufacturing within it, services.
    pub made: [i64; 4],
    /// Government consumption and fixed investment, against GDP.
    pub spent: [i64; 2],
    /// Share of people at work in farming, industry and services.
    pub jobs: [i64; 3],
    /// People who work or look for work, in thousands.
    pub hands: i64,
    /// Share of them without work.
    pub idle: i64,
}
const fn row(
    id: &'static str,
    made: [i64; 4],
    spent: [i64; 2],
    jobs: [i64; 3],
    hands: i64,
    idle: i64,
) -> EconProfile {
    EconProfile {
        id,
        made,
        spent,
        jobs,
        hands,
        idle,
    }
}
#[rustfmt::skip]
static ECON_PROFILES: [EconProfile; 24] = [
    row("BRA", [48, 230, 131, 583], [188, 183], [142, 235, 623], 80295, 109),
    row("CAN", [21, 298, 173, 610], [191, 196], [25, 233, 742], 16187, 68),
    row("CHN", [145, 451, 320, 404], [170, 326], [500, 246, 253], 706838, 33),
    row("CUB", [66, 255, 164, 666], [296, 119], [221, 204, 576], 4698, 54),
    row("DEU", [10, 273, 203, 617], [194, 229], [26, 335, 638], 40211, 79),
    row("EGY", [155, 308, 180, 465], [112, 189], [305, 219, 476], 21302, 90),
    row("FIN", [30, 316, 242, 529], [197, 231], [62, 280, 658], 2602, 111),
    row("FRA", [20, 211, 144, 664], [226, 209], [39, 264, 697], 27314, 102),
    row("GBR", [8, 228, 133, 661], [166, 183], [17, 253, 730], 29284, 56),
    row("IND", [216, 273, 159, 427], [119, 260], [596, 163, 241], 409618, 76),
    row("IRN", [86, 388, 161, 510], [135, 307], [203, 369, 428], 19477, 117),
    row("ITA", [26, 241, 177, 630], [178, 212], [52, 318, 630], 23342, 108),
    row("JPN", [14, 325, 222, 661], [163, 297], [55, 304, 641], 67813, 47),
    row("KOR", [37, 344, 266, 525], [106, 315], [104, 291, 605], 22568, 41),
    row("MMR", [572, 97, 70, 331], [80, 120], [607, 136, 257], 20801, 7),
    row("PAK", [254, 172, 91, 521], [99, 146], [417, 219, 364], 44283, 6),
    row("POL", [32, 288, 159, 568], [180, 238], [196, 307, 497], 17101, 149),
    row("PRK", [300, 370, 180, 330], [250, 120], [558, 262, 181], 14479, 37),
    row("RUS", [58, 339, 152, 497], [151, 169], [142, 293, 565], 73641, 106),
    row("SAU", [49, 535, 92, 403], [259, 174], [65, 254, 681], 4891, 46),
    row("TUR", [100, 268, 187, 528], [120, 223], [346, 263, 392], 22805, 65),
    row("UKR", [140, 317, 174, 397], [179, 197], [183, 257, 560], 23286, 117),
    row("USA", [12, 224, 151, 729], [140, 231], [24, 227, 749], 147140, 40),
    row("ZAF", [26, 282, 190, 612], [166, 144], [85, 245, 670], 17579, 228),
];
pub fn econ_profile(id: &CountryId) -> &'static EconProfile {
    ECON_PROFILES
        .iter()
        .find(|p| p.id == id.0)
        .unwrap_or(&ECON_PROFILES[0])
}
