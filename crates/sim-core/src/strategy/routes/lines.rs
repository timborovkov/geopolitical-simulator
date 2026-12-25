//! The main oil and gas lines of 1 January 2000 and the ones people were talking about.
//!
//! Routes, opening years and capacities are facts with sources in
//! docs/energy-and-routes.md. Shares of imports and exports, costs, building times and
//! fees are AUTHORED GAME VALUES in the order of size of published figures.
use super::*;
use RouteBasin as B;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipelineOpening {
    /// In use on the first day.
    Open,
    /// Under construction, with this percent done.
    Building(u32),
    Idea,
}
#[derive(Debug)]
pub struct PipelineLine {
    pub id: &'static str,
    pub name: &'static str,
    pub cargo: RouteCargo,
    pub from: &'static str,
    /// Countries it crosses on the way.
    pub through: &'static [&'static str],
    /// Customers, with the thousandths of their imports of this cargo it brings.
    pub to: &'static [(&'static str, i32)],
    /// Thousandths of the supplier's exports of this cargo.
    pub sends: i32,
    /// Waters it reaches when it ends at a port, with the usual and the greatest
    /// thousandths of the supplier's oil exports that leave there.
    pub port: Option<RouteBasin>,
    pub normal: i32,
    pub most: i32,
    pub capacity: &'static str,
    pub opening: PipelineOpening,
    /// Years of transit fees for each country crossed, in millions a year at full flow.
    pub fee: i64,
    /// State share of the building cost in millions, and days of work.
    pub cost: i64,
    pub days: u32,
    /// Longitude and latitude in tenths of a degree.
    pub path: &'static [[i32; 2]],
}
const BASE: PipelineLine = PipelineLine {
    id: "",
    name: "",
    cargo: RouteCargo::Gas,
    from: "",
    through: &[],
    to: &[],
    sends: 0,
    port: None,
    normal: 0,
    most: 0,
    capacity: "",
    opening: PipelineOpening::Idea,
    fee: 0,
    cost: 0,
    days: 1000,
    path: &[],
};
use PipelineOpening::{Building, Open};
#[rustfmt::skip]
pub static PIPELINES: &[PipelineLine] = &[
    // ---- Gas in 2000 ---------------------------------------------------------------
    PipelineLine { id: "brotherhood", name: "Brotherhood and Soyuz", from: "RUS", through: &["UKR"],
        to: &[("UKR", 800), ("SVK", 950), ("HUN", 850), ("CZE", 780), ("AUT", 750), ("ITA", 330), ("DEU", 320), ("FRA", 260), ("POL", 260)],
        sends: 680, capacity: "over 100 bn m³ a year", opening: Open, fee: 1500, cost: 9000, days: 1800,
        path: &[[735, 660], [600, 580], [520, 530], [420, 510], [360, 505], [305, 498], [223, 486], [190, 483], [165, 482], [120, 487]], ..BASE },
    PipelineLine { id: "trans_balkan", name: "Trans-Balkan line", from: "RUS", through: &["UKR", "MDA", "ROU", "BGR"],
        to: &[("TUR", 680), ("BGR", 950), ("ROU", 700), ("GRC", 700), ("MKD", 950), ("MDA", 950)],
        sends: 100, capacity: "about 20 bn m³ a year", opening: Open, fee: 160, cost: 2600, days: 1300,
        path: &[[420, 510], [360, 490], [300, 465], [283, 450], [276, 432], [272, 418], [290, 411]], ..BASE },
    PipelineLine { id: "yamal_europe", name: "Yamal–Europe", from: "RUS", through: &["BLR", "POL"],
        to: &[("POL", 480), ("DEU", 100), ("BLR", 950)],
        sends: 130, capacity: "33 bn m³ a year when complete", opening: Open, fee: 200, cost: 4500, days: 1500,
        path: &[[600, 580], [440, 566], [330, 548], [270, 535], [230, 528], [180, 527], [145, 525], [132, 526]], ..BASE },
    PipelineLine { id: "finland_gas", name: "Finnish gas line", from: "RUS", through: &[],
        to: &[("FIN", 980)], sends: 30, capacity: "all the gas Finland uses", opening: Open, fee: 0, cost: 500, days: 700,
        path: &[[440, 566], [335, 590], [303, 600], [288, 610], [250, 604]], ..BASE },
    PipelineLine { id: "transmed", name: "Trans-Mediterranean", from: "DZA", through: &["TUN"],
        to: &[("ITA", 400), ("SVN", 300)], sends: 420, capacity: "about 30 bn m³ a year", opening: Open, fee: 90, cost: 3000, days: 1200,
        path: &[[33, 329], [60, 345], [85, 353], [110, 370], [126, 377], [150, 383], [160, 395], [130, 420], [110, 445]], ..BASE },
    PipelineLine { id: "maghreb_europe", name: "Maghreb–Europe", from: "DZA", through: &["MAR"],
        to: &[("ESP", 480), ("PRT", 950)], sends: 160, capacity: "8.6 bn m³ a year", opening: Open, fee: 60, cost: 2300, days: 1000,
        path: &[[33, 329], [0, 340], [-40, 345], [-58, 358], [-48, 379]], ..BASE },
    PipelineLine { id: "norway_gas", name: "Norwegian sea lines", from: "NOR", through: &[],
        to: &[("DEU", 230), ("FRA", 290), ("BEL", 350), ("NLD", 300), ("GBR", 500)], sends: 950, capacity: "several lines under the North Sea", opening: Open, fee: 0, cost: 5000, days: 1300,
        path: &[[30, 610], [28, 585], [32, 560], [40, 545], [70, 535]], ..BASE },
    PipelineLine { id: "groningen", name: "Groningen lines", from: "NLD", through: &[],
        to: &[("DEU", 250), ("ITA", 130), ("FRA", 130), ("BEL", 450)], sends: 980, capacity: "a network of land lines", opening: Open, fee: 0, cost: 2000, days: 800,
        path: &[[67, 533], [70, 518], [75, 495], [78, 470], [90, 455]], ..BASE },
    PipelineLine { id: "interconnector", name: "Bacton–Zeebrugge", from: "GBR", through: &["BEL"],
        to: &[("DEU", 40), ("NLD", 100), ("BEL", 100)], sends: 800, capacity: "20 bn m³ a year", opening: Open, fee: 20, cost: 700, days: 700,
        path: &[[15, 528], [25, 520], [32, 513], [50, 512]], ..BASE },
    PipelineLine { id: "canada_gas", name: "Canadian gas lines", from: "CAN", through: &[],
        to: &[("USA", 940)], sends: 990, capacity: "about 100 bn m³ a year", opening: Open, fee: 0, cost: 9000, days: 1500,
        path: &[[-1140, 520], [-1060, 505], [-970, 490], [-920, 460], [-880, 420]], ..BASE },
    PipelineLine { id: "bolivia_brazil", name: "Bolivia–Brazil", from: "BOL", through: &[],
        to: &[("BRA", 900)], sends: 950, capacity: "about 11 bn m³ a year", opening: Open, fee: 0, cost: 2100, days: 900,
        path: &[[-631, -178], [-576, -190], [-520, -210], [-470, -228], [-490, -260], [-512, -300]], ..BASE },
    PipelineLine { id: "yadana", name: "Yadana line", from: "MMR", through: &[],
        to: &[("THA", 900)], sends: 900, capacity: "about 5 bn m³ a year", opening: Open, fee: 0, cost: 1200, days: 900,
        path: &[[946, 151], [978, 146], [990, 140], [999, 136]], ..BASE },
    // ---- Oil in 2000 ---------------------------------------------------------------
    PipelineLine { id: "druzhba_north", name: "Druzhba, northern branch", cargo: RouteCargo::Oil, from: "RUS", through: &["BLR", "POL"],
        to: &[("POL", 900), ("DEU", 200), ("BLR", 950)], sends: 220, capacity: "about 1 million barrels a day", opening: Open, fee: 120, cost: 3200, days: 1200,
        path: &[[523, 549], [450, 535], [340, 530], [292, 520], [235, 521], [197, 525], [143, 530]], ..BASE },
    PipelineLine { id: "druzhba_south", name: "Druzhba, southern branch", cargo: RouteCargo::Oil, from: "RUS", through: &["BLR", "UKR"],
        to: &[("SVK", 950), ("HUN", 900), ("CZE", 650), ("UKR", 500)], sends: 140, capacity: "about 400,000 barrels a day", opening: Open, fee: 90, cost: 2400, days: 1100,
        path: &[[292, 520], [262, 506], [240, 495], [223, 485], [190, 478], [171, 482]], ..BASE },
    PipelineLine { id: "kirkuk_ceyhan", name: "Kirkuk–Ceyhan", cargo: RouteCargo::Oil, from: "IRQ", through: &["TUR"],
        port: Some(B::Mediterranean), normal: 420, most: 620, sends: 0, capacity: "1.5 million barrels a day", opening: Open, fee: 250, cost: 1800, days: 900,
        path: &[[444, 355], [425, 371], [400, 373], [370, 371], [358, 369]], ..BASE },
    PipelineLine { id: "petroline", name: "Petroline, Abqaiq–Yanbu", cargo: RouteCargo::Oil, from: "SAU", through: &[],
        port: Some(B::RedSea), normal: 60, most: 560, sends: 0, capacity: "about 5 million barrels a day", opening: Open, fee: 0, cost: 2500, days: 1000,
        path: &[[497, 259], [465, 248], [425, 243], [380, 240]], ..BASE },
    PipelineLine { id: "sumed", name: "Sumed, past the Suez Canal", cargo: RouteCargo::Oil, from: "EGY", through: &[],
        capacity: "2.5 million barrels a day", opening: Open, fee: 0, cost: 1000, days: 800,
        path: &[[324, 296], [312, 300], [297, 311]], ..BASE },
    PipelineLine { id: "baku_supsa", name: "Baku–Supsa", cargo: RouteCargo::Oil, from: "AZE", through: &["GEO"],
        port: Some(B::BlackSea), normal: 500, most: 700, sends: 0, capacity: "about 145,000 barrels a day", opening: Open, fee: 10, cost: 500, days: 700,
        path: &[[494, 402], [465, 410], [447, 418], [418, 420]], ..BASE },
    PipelineLine { id: "canada_oil", name: "Canadian oil lines", cargo: RouteCargo::Oil, from: "CAN", through: &[],
        to: &[("USA", 150)], sends: 950, capacity: "lines to the American Midwest", opening: Open, fee: 0, cost: 6000, days: 1300,
        path: &[[-1135, 535], [-1040, 502], [-972, 490], [-921, 467], [-880, 418]], ..BASE },
    PipelineLine { id: "cpc", name: "Caspian Pipeline, Tengiz–Novorossiysk", cargo: RouteCargo::Oil, from: "KAZ", through: &["RUS"],
        port: Some(B::BlackSea), normal: 600, most: 800, sends: 0, capacity: "560,000 barrels a day at first", opening: Building(45), fee: 120, cost: 1300, days: 1100,
        path: &[[534, 461], [510, 470], [480, 464], [440, 455], [400, 453], [378, 447]], ..BASE },
    // ---- Plans ----------------------------------------------------------------------
    PipelineLine { id: "iran_turkey", name: "Tabriz–Ankara", from: "IRN", through: &[],
        to: &[("TUR", 240)], sends: 850, capacity: "14 bn m³ a year", opening: Building(60), fee: 0, cost: 900, days: 1400,
        path: &[[463, 381], [443, 393], [413, 399], [370, 397], [329, 399]], ..BASE },
    PipelineLine { id: "blue_stream", name: "Blue Stream", from: "RUS", through: &[],
        to: &[("TUR", 330)], sends: 90, capacity: "16 bn m³ a year", fee: 0, cost: 1500, days: 1000,
        path: &[[420, 452], [385, 444], [370, 430], [363, 413], [329, 399]], ..BASE },
    PipelineLine { id: "nord_stream", name: "North European line under the Baltic", from: "RUS", through: &[],
        to: &[("DEU", 330), ("FRA", 110), ("NLD", 100)], sends: 250, capacity: "55 bn m³ a year", fee: 0, cost: 4500, days: 1500,
        path: &[[330, 600], [287, 605], [250, 598], [205, 580], [180, 558], [136, 541]], ..BASE },
    PipelineLine { id: "btc", name: "Baku–Tbilisi–Ceyhan", cargo: RouteCargo::Oil, from: "AZE", through: &["GEO", "TUR"],
        port: Some(B::Mediterranean), normal: 700, most: 850, sends: 0, capacity: "1 million barrels a day", fee: 100, cost: 1600, days: 1100,
        path: &[[494, 402], [465, 410], [448, 417], [425, 410], [413, 399], [380, 392], [358, 369]], ..BASE },
    PipelineLine { id: "south_caucasus", name: "South Caucasus gas line", from: "AZE", through: &["GEO"],
        to: &[("TUR", 250), ("GEO", 600)], sends: 950, capacity: "about 9 bn m³ a year", fee: 40, cost: 500, days: 900,
        path: &[[494, 402], [465, 408], [447, 415], [427, 408], [413, 399]], ..BASE },
    PipelineLine { id: "central_asia_china", name: "Central Asia–China", from: "TKM", through: &["UZB", "KAZ"],
        to: &[("CHN", 550)], sends: 550, capacity: "about 30 bn m³ a year at first", fee: 200, cost: 3500, days: 1300,
        path: &[[630, 385], [660, 400], [695, 423], [768, 433], [803, 442], [870, 440], [950, 420], [1050, 370], [1130, 340]], ..BASE },
    PipelineLine { id: "siberia_china", name: "Siberia–China gas line", from: "RUS", through: &[],
        to: &[("CHN", 380)], sends: 180, capacity: "about 38 bn m³ a year", fee: 0, cost: 9000, days: 1900,
        path: &[[1130, 600], [1210, 585], [1275, 503], [1265, 457], [1235, 418], [1165, 398]], ..BASE },
    PipelineLine { id: "espo", name: "East Siberia–Pacific", cargo: RouteCargo::Oil, from: "RUS", through: &[],
        to: &[("CHN", 90)], port: Some(B::EastAsia), normal: 120, most: 200, sends: 80, capacity: "about 1 million barrels a day", fee: 0, cost: 6000, days: 1700,
        path: &[[980, 560], [1080, 565], [1180, 575], [1240, 540], [1275, 503], [1350, 485], [1330, 428]], ..BASE },
    PipelineLine { id: "kazakhstan_china", name: "Kazakhstan–China", cargo: RouteCargo::Oil, from: "KAZ", through: &[],
        to: &[("CHN", 80)], sends: 200, capacity: "about 200,000 barrels a day", fee: 0, cost: 900, days: 1000,
        path: &[[519, 471], [570, 500], [680, 480], [750, 468], [826, 452]], ..BASE },
    PipelineLine { id: "iran_india", name: "Iran–Pakistan–India", from: "IRN", through: &["PAK"],
        to: &[("PAK", 700), ("IND", 450)], sends: 600, capacity: "about 22 bn m³ a year", fee: 250, cost: 3500, days: 1500,
        path: &[[525, 275], [580, 270], [630, 262], [670, 263], [690, 280], [710, 285], [752, 285]], ..BASE },
    PipelineLine { id: "tapi", name: "Turkmenistan–Afghanistan–India", from: "TKM", through: &["AFG", "PAK"],
        to: &[("PAK", 450), ("IND", 350)], sends: 400, capacity: "33 bn m³ a year", fee: 200, cost: 3800, days: 1600,
        path: &[[622, 370], [622, 343], [657, 316], [670, 302], [715, 302], [739, 304]], ..BASE },
    PipelineLine { id: "habshan_fujairah", name: "Habshan–Fujairah", cargo: RouteCargo::Oil, from: "ARE", through: &[],
        port: Some(B::IndianOcean), normal: 350, most: 650, sends: 0, capacity: "1.5 million barrels a day", fee: 0, cost: 1700, days: 1000,
        path: &[[536, 238], [550, 242], [563, 252]], ..BASE },
    PipelineLine { id: "medgaz", name: "Algeria–Spain sea line", from: "DZA", through: &[],
        to: &[("ESP", 260)], sends: 130, capacity: "8 bn m³ a year", fee: 0, cost: 600, days: 900,
        path: &[[33, 329], [5, 345], [-14, 353], [-24, 368]], ..BASE },
    PipelineLine { id: "langeled", name: "Norway–Britain sea line", from: "NOR", through: &[],
        to: &[("GBR", 400)], sends: 200, capacity: "about 25 bn m³ a year", fee: 0, cost: 1500, days: 1000,
        path: &[[70, 628], [40, 610], [20, 584], [5, 555], [1, 537]], ..BASE },
    PipelineLine { id: "arab_gas", name: "Arab gas line", from: "EGY", through: &["JOR"],
        to: &[("JOR", 900), ("SYR", 400), ("LBN", 700)], sends: 350, capacity: "about 10 bn m³ a year", fee: 40, cost: 400, days: 1000,
        path: &[[338, 311], [349, 294], [358, 311], [361, 325], [365, 335], [367, 347]], ..BASE },
    PipelineLine { id: "korea_gas", name: "Siberia–Korea gas line", from: "RUS", through: &["PRK"],
        to: &[("KOR", 300)], sends: 60, capacity: "about 10 bn m³ a year", fee: 90, cost: 2200, days: 1400,
        path: &[[1319, 431], [1300, 422], [1275, 398], [1262, 385], [1270, 375]], ..BASE },
];
pub fn pipeline_line(id: &str) -> Option<&'static PipelineLine> {
    PIPELINES.iter().find(|l| l.id == id)
}
impl PipelineLine {
    /// Every country with a hand on the line, the supplier first.
    pub fn hands(&self) -> impl Iterator<Item = &'static str> {
        let customers = self
            .to
            .iter()
            .map(|(c, _)| *c)
            .filter(|c| !self.through.contains(c));
        std::iter::once(self.from)
            .chain(self.through.iter().copied())
            .chain(customers)
    }
    pub fn customer(&self, code: &str) -> i32 {
        self.to
            .iter()
            .find(|(c, _)| *c == code)
            .map_or(0, |(_, v)| *v)
    }
    pub fn crosses(&self, code: &str) -> bool {
        self.through.contains(&code)
    }
    pub fn touches(&self, code: &str) -> bool {
        self.from == code || self.crosses(code) || self.customer(code) > 0
    }
}
