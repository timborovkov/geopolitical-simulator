//! The organisations of 1 January 2000. Sources are listed in docs/organisations.md.
//!
//! Only states the game knows are listed. Names, members, candidates and suspensions
//! are historical; cohesion, dues, voting rules and progress in talks are authored.
use super::*;

simple_enum!(
    /// Simple drawings made for the game. None copies the badge of a real institution.
    OrgEmblem {
        Columns => "Columns", Bridge => "Bridge", Tower => "Tower", Shield => "Shield", Waves => "Waves",
        Leaf => "Leaf", Sun => "Sun", Compass => "Compass", Derrick => "Derrick", Lantern => "Lantern",
        Balance => "Balance", Road => "Road", Tree => "Tree", Peaks => "Peaks", Palm => "Palm",
        Dunes => "Dunes", Wheat => "Wheat", Anchor => "Anchor", Key => "Key", Knot => "Knot",
        Table => "Table", River => "River", Gate => "Gate",
    }
);

use OrgArticle as A;
use OrgCondition as C;
use OrgEmblem as M;
use OrgField as F;
use OrgScope as S;

const AFRICA: &str = "AGO BDI BEN BFA BWA CAF CIV CMR COD COG COM CPV DJI DZA EGY ERI ETH GAB GHA GIN GMB GNB GNQ KEN LBR LBY LSO MDG MLI MOZ MRT MUS MWI NAM NER NGA RWA SDN SEN SLE SOM STP SWZ SYC TCD TGO TUN TZA UGA ZAF ZMB ZWE";

struct Row {
    key: &'static str,
    name: &'static str,
    short: &'static str,
    purpose: &'static str,
    field: OrgField,
    emblem: OrgEmblem,
    year: i32,
    scope: OrgScope,
    conditions: &'static [OrgCondition],
    charter: &'static [OrgArticle],
    rules: Preset,
    members: &'static str,
    chair: Option<(&'static str, u32, u32)>,
    dues: i32,
    cohesion: i32,
}
#[derive(Clone, Copy)]
enum Preset {
    /// Everybody has to agree.
    Consensus,
    /// Members decide most things together, the big ones unanimously.
    Council,
    /// Everyday matters by majority.
    Assembly,
}
fn rules(p: Preset) -> BTreeMap<OrgMatter, OrgRule> {
    use OrgMatter as T;
    use OrgRule as R;
    let list = match p {
        Preset::Consensus => [R::Unanimity; 6],
        Preset::Council => [
            R::Unanimity,
            R::Unanimity,
            R::Qualified,
            R::Unanimity,
            R::Qualified,
            R::Majority,
        ],
        Preset::Assembly => [
            R::Majority,
            R::Qualified,
            R::Majority,
            R::Qualified,
            R::Qualified,
            R::Majority,
        ],
    };
    T::ALL.iter().copied().zip(list).collect()
}
const fn row(
    key: &'static str,
    name: &'static str,
    short: &'static str,
    purpose: &'static str,
    look: (OrgField, OrgEmblem, i32, OrgScope),
    charter: &'static [OrgArticle],
    members: &'static str,
) -> Row {
    Row {
        key,
        name,
        short,
        purpose,
        field: look.0,
        emblem: look.1,
        year: look.2,
        scope: look.3,
        conditions: &[],
        charter,
        rules: Preset::Consensus,
        members,
        chair: None,
        dues: 0,
        cohesion: 50,
    }
}
impl Row {
    const fn asks(mut self, conditions: &'static [OrgCondition]) -> Self {
        self.conditions = conditions;
        self
    }
    const fn runs(mut self, rules: Preset, dues: i32, cohesion: i32) -> Self {
        self.rules = rules;
        self.dues = dues;
        self.cohesion = cohesion;
        self
    }
    /// Who sits in the chair, days left from 1 January 2000, months of a full term.
    const fn led(mut self, chair: &'static str, left: u32, term: u32) -> Self {
        self.chair = Some((chair, left, term));
        self
    }
}

const ROWS: [Row; 23] = [
    row(
        "eu", "European Union", "EU",
        "A single market of fifteen countries, eleven of which share a currency.",
        (F::Economic, M::Columns, 1957, S::Europe),
        &[A::Consultation, A::HumanRights, A::FreeTrade, A::CustomsUnion, A::SingleMarket, A::FreeMovement,
          A::CommonBudget, A::DevelopmentBank, A::Court, A::CommonParliament, A::CommonCurrency],
        "AUT BEL DEU DNK ESP FIN FRA GBR GRC IRL ITA LUX NLD PRT SWE",
    ).asks(&[C::OpenGovernment, C::Stable, C::SoundMoney]).runs(Preset::Council, 1, 66).led("PRT", 182, 6),
    row(
        "nato", "North Atlantic Treaty Organisation", "NATO",
        "An attack on one member is an attack on all.",
        (F::Security, M::Shield, 1949, S::Atlantic),
        &[A::Consultation, A::DefenceClause],
        "BEL CAN CZE DEU DNK ESP FRA GBR GRC HUN ISL ITA LUX NLD NOR POL PRT TUR USA",
    ).asks(&[C::OpenGovernment, C::Stable, C::AtPeace]).runs(Preset::Consensus, 1, 70),
    row(
        "g8", "Group of Eight", "G8",
        "The leaders of the big industrial countries and Russia meet once a year.",
        (F::Political, M::Table, 1975, S::Invited),
        &[A::Consultation],
        "CAN DEU FRA GBR ITA JPN RUS USA",
    ).asks(&[C::AtPeace]).runs(Preset::Consensus, 0, 52).led("JPN", 366, 12),
    row(
        "wto", "World Trade Organization", "WTO",
        "Rules for trade between countries, and judges when they are broken.",
        (F::Economic, M::Balance, 1995, S::World),
        &[A::TradeRules, A::Court],
        "USA GBR FRA DEU IND JPN BRA ZAF CUB MMR ARE BHR ISR KWT QAT TUR AGO BDI BEN BFA BWA CAF CIV CMR COD COG DJI GAB GHA GIN GMB GNB KEN LSO MDG MLI MOZ MUS MWI NAM NER NGA RWA SEN SLE SWZ TCD TGO TZA UGA ZMB ZWE AUT BEL BGR CHE CYP CZE DNK ESP EST FIN GRC HUN IRL ISL ITA LUX LVA MLT NLD NOR POL PRT ROU SVK SVN SWE ARG BOL CHL COL ECU GUY PER PRY SUR URY VEN KGZ MNG AUS FJI NZL PNG SLB BGD LKA MDV PAK DOM HTI JAM TTO BLZ CAN CRI GTM HND MEX NIC PAN SLV BRN IDN MYS PHL SGP THA EGY MAR MRT TUN KOR",
    ).runs(Preset::Assembly, 0, 50),
    row(
        "commonwealth", "Commonwealth of Nations", "Commonwealth",
        "A voluntary association made up mostly of former British territories.",
        (F::Political, M::Key, 1931, S::OldEmpire),
        &[A::Consultation, A::HumanRights],
        "AUS BGD BHS BLZ BRN BWA CAN CMR CYP FJI GBR GHA GMB GUY IND JAM KEN LKA LSO MDV MLT MOZ MUS MWI MYS NAM NGA NZL PAK PNG SGP SLB SLE SWZ SYC TON TTO TZA UGA VUT WSM ZAF ZMB ZWE",
    ).asks(&[C::AtPeace]).runs(Preset::Consensus, 0, 50),
    row(
        "cis", "Commonwealth of Independent States", "CIS",
        "A loose association of most former Soviet republics.",
        (F::Political, M::Knot, 1991, S::Eurasia),
        &[A::Consultation],
        "ARM AZE BLR GEO KAZ KGZ MDA RUS TJK TKM UKR UZB",
    ).runs(Preset::Consensus, 0, 38),
    row(
        "cst", "Collective Security Treaty", "Tashkent treaty",
        "Russia and five neighbours promise to defend one another.",
        (F::Security, M::Tower, 1992, S::Eurasia),
        &[A::Consultation, A::DefenceClause],
        "ARM BLR KAZ KGZ RUS TJK",
    ).asks(&[C::AtPeace]).runs(Preset::Consensus, 0, 48),
    row(
        "shanghai", "Shanghai Five", "Shanghai Five",
        "China, Russia and three neighbours cooperate on border security.",
        (F::Security, M::Gate, 1996, S::InnerAsia),
        &[A::Consultation, A::ArmsLimits],
        "CHN KAZ KGZ RUS TJK",
    ).runs(Preset::Consensus, 0, 50),
    row(
        "asean", "Association of Southeast Asian Nations", "ASEAN",
        "Ten neighbours trade freely and do not interfere in one another's affairs.",
        (F::Economic, M::Wheat, 1967, S::SoutheastAsia),
        &[A::Consultation, A::NonInterference, A::FreeTrade],
        "BRN IDN KHM LAO MMR MYS PHL SGP THA VNM",
    ).runs(Preset::Consensus, 0, 56).led("THA", 206, 12),
    row(
        "saarc", "South Asian Association for Regional Cooperation", "SAARC",
        "India and its neighbours cooperate, though disputes often delay their work.",
        (F::Political, M::Lantern, 1985, S::SouthAsia),
        &[A::Consultation],
        "BGD BTN IND LKA MDV NPL PAK",
    ).runs(Preset::Consensus, 0, 34),
    row(
        "arab", "League of Arab States", "Arab League",
        "The Arab countries, from the Atlantic to the Gulf.",
        (F::Political, M::Palm, 1945, S::Arab),
        &[A::Consultation, A::NonInterference],
        "ARE BHR COM DJI DZA EGY IRQ JOR KWT LBN LBY MAR MRT OMN QAT SAU SDN SOM SYR TUN YEM",
    ).runs(Preset::Consensus, 0, 40),
    row(
        "gcc", "Gulf Cooperation Council", "GCC",
        "Six Gulf monarchies with a common defence force.",
        (F::Security, M::Dunes, 1981, S::Gulf),
        &[A::Consultation, A::DefenceClause],
        "ARE BHR KWT OMN QAT SAU",
    ).runs(Preset::Consensus, 0, 58),
    row(
        "oau", "Organisation of African Unity", "OAU",
        "Every African state but Morocco, against foreign rule.",
        (F::Political, M::Sun, 1963, S::Africa),
        &[A::Consultation, A::NonInterference],
        AFRICA,
    ).runs(Preset::Assembly, 0, 44).led("DZA", 191, 12),
    row(
        "ecowas", "Economic Community of West African States", "ECOWAS",
        "West Africa without visas.",
        (F::Economic, M::Leaf, 1975, S::WestAfrica),
        &[A::Consultation, A::FreeMovement],
        "BEN BFA CIV CPV GHA GIN GMB GNB LBR MLI MRT NER NGA SEN SLE TGO",
    ).runs(Preset::Consensus, 0, 44),
    row(
        "sadc", "Southern African Development Community", "SADC",
        "South Africa and its neighbours plan roads, power and trade together.",
        (F::Economic, M::Road, 1992, S::SouthernAfrica),
        &[A::Consultation],
        "AGO BWA COD LSO MOZ MUS MWI NAM SWZ SYC TZA ZAF ZMB ZWE",
    ).runs(Preset::Consensus, 0, 46),
    row(
        "oas", "Organization of American States", "OAS",
        "A forum for the states of the Americas. Cuba has been excluded since 1962.",
        (F::Political, M::Bridge, 1948, S::Americas),
        &[A::Consultation, A::HumanRights],
        "ARG BHS BLZ BOL BRA CAN CHL COL CRI CUB DOM ECU GTM GUY HND HTI JAM MEX NIC PAN PER PRY SLV SUR TTO URY USA VEN",
    ).asks(&[C::OpenGovernment]).runs(Preset::Assembly, 0, 48),
    row(
        "nafta", "North American Free Trade Agreement", "NAFTA",
        "Free trade from Canada to Mexico.",
        (F::Economic, M::Waves, 1994, S::NorthAmerica),
        &[A::FreeTrade],
        "CAN MEX USA",
    ).runs(Preset::Consensus, 0, 58),
    row(
        "mercosur", "Southern Common Market", "Mercosur",
        "Brazil, Argentina and two neighbours behind one tariff.",
        (F::Economic, M::River, 1991, S::SouthAmerica),
        &[A::Consultation, A::HumanRights, A::FreeTrade, A::CustomsUnion],
        "ARG BRA PRY URY",
    ).asks(&[C::OpenGovernment, C::Stable]).runs(Preset::Consensus, 0, 52),
    row(
        "andean", "Andean Community", "Andean Community",
        "Free trade among the Andean countries. Peru takes part only partially.",
        (F::Economic, M::Peaks, 1969, S::SouthAmerica),
        &[A::FreeTrade],
        "BOL COL ECU PER VEN",
    ).runs(Preset::Consensus, 0, 44),
    row(
        "apec", "Asia-Pacific Economic Cooperation", "APEC",
        "The two shores of the Pacific talk about trade.",
        (F::Economic, M::Anchor, 1989, S::Pacific),
        &[A::Consultation],
        "AUS BRN CAN CHL CHN IDN JPN KOR MEX MYS NZL PER PHL PNG RUS SGP THA TWN USA VNM",
    ).runs(Preset::Consensus, 0, 46).led("BRN", 366, 12),
    row(
        "opec", "Organization of the Petroleum Exporting Countries", "OPEC",
        "Eleven oil countries that try to agree how much to pump.",
        (F::Economic, M::Derrick, 1960, S::Oil),
        &[A::ProductionQuotas],
        "ARE DZA IDN IRN IRQ KWT LBY NGA QAT SAU VEN",
    ).runs(Preset::Consensus, 0, 50),
    row(
        "oic", "Organisation of the Islamic Conference", "OIC",
        "The countries of the Muslim world, with a development bank.",
        (F::Political, M::Compass, 1969, S::Muslim),
        &[A::Consultation, A::DevelopmentBank],
        "AFG ALB ARE AZE BEN BFA BGD BHR BRN CMR COM DJI DZA EGY GAB GIN GMB GNB GUY IDN IRN IRQ JOR KAZ KGZ KWT LBN LBY MAR MDV MLI MOZ MRT MYS NER NGA OMN PAK QAT SAU SDN SEN SLE SOM SUR SYR TCD TGO TJK TKM TUN TUR UGA UZB YEM",
    ).runs(Preset::Assembly, 0, 42).led("IRN", 316, 36),
    row(
        "nam", "Non-Aligned Movement", "Non-aligned",
        "Countries that remain outside the alliances of the major powers.",
        (F::Political, M::Tree, 1961, S::Unaligned),
        &[A::Consultation, A::NonInterference],
        "AGO BDI BEN BFA BWA CAF CIV CMR COD COG COM CPV DJI DZA EGY ERI ETH GAB GHA GIN GMB GNB GNQ KEN LBR LBY LSO MAR MDG MLI MOZ MRT MUS MWI NAM NER NGA RWA SDN SEN SLE SOM STP SWZ SYC TCD TGO TUN TZA UGA ZAF ZMB ZWE AFG ARE BGD BHR BRN BTN IDN IND IRN IRQ JOR KHM KWT LAO LBN LKA MDV MMR MNG MYS NPL OMN PAK PHL PRK QAT SAU SGP SYR THA TKM UZB VNM YEM BLR BHS BLZ BOL CHL COL CUB ECU GTM GUY HND JAM NIC PAN PER SUR TTO VEN PNG VUT CYP MLT",
    ).runs(Preset::Assembly, 0, 40).led("ZAF", 1150, 36),
];

/// Applications open on 1 January 2000, with authored progress in thousandths. States
/// that had no talks yet stand at "applied".
const CANDIDATES: [(&str, &[(&str, i32)]); 3] = [
    (
        "eu",
        &[
            ("CYP", 380),
            ("CZE", 340),
            ("EST", 340),
            ("HUN", 370),
            ("POL", 330),
            ("SVN", 370),
            ("BGR", 40),
            ("LTU", 90),
            ("LVA", 90),
            ("MLT", 120),
            ("ROU", 30),
            ("SVK", 90),
            ("TUR", -1),
        ],
    ),
    (
        "nato",
        &[
            ("ALB", 60),
            ("BGR", 180),
            ("EST", 200),
            ("LTU", 200),
            ("LVA", 190),
            ("MKD", 60),
            ("ROU", 180),
            ("SVK", 190),
            ("SVN", 260),
        ],
    ),
    (
        "wto",
        &[
            ("ALB", 850),
            ("GEO", 900),
            ("HRV", 800),
            ("JOR", 940),
            ("OMN", 820),
            ("CHN", 800),
            ("TWN", 790),
            ("RUS", 60),
            ("SAU", 350),
            ("UKR", 250),
            ("VNM", 300),
            ("KAZ", 150),
            ("DZA", 150),
            ("AZE", 80),
            ("BLR", 80),
            ("BTN", 40),
            ("BIH", 40),
            ("LBN", 60),
            ("SDN", 80),
            ("UZB", 80),
        ],
    ),
];
/// Smaller states without contested national elections in 2000, as the game judges
/// them. Only used as an entry condition. AUTHORED.
const CLOSED: &str = "AFG ARE BHR BLR BRN CUB EGY ERI GNQ IRQ KAZ KWT LAO LBY OMN QAT RWA SDN SOM SRB SWZ SYR TJK TKM TUN UZB VNM";
pub(in crate::strategy) fn was_closed(code: &str) -> bool {
    CLOSED.split(' ').any(|c| c == code)
}
/// Members with a special position in 2000.
fn position(key: &str, code: &str) -> (bool, &'static [OrgArticle]) {
    match (key, code) {
        ("commonwealth", "PAK") | ("oas", "CUB") => (true, &[]),
        ("eu", "GBR") => (false, &[A::CommonCurrency, A::FreeMovement]),
        ("eu", "DNK" | "SWE" | "GRC") => (false, &[A::CommonCurrency]),
        ("andean", "PER") => (false, &[A::FreeTrade]),
        _ => (false, &[]),
    }
}
/// What a member's place was called on 1 January 2000, for the interface and tests.
pub fn org_opening_status(key: &str, code: &str) -> &'static str {
    let Some(row) = ROWS.iter().find(|r| r.key == key) else {
        return "unknown";
    };
    if row.members.split(' ').any(|m| m == code) {
        if position(key, code).0 {
            "suspended"
        } else {
            "member"
        }
    } else if CANDIDATES
        .iter()
        .any(|(k, list)| *k == key && list.iter().any(|(c, _)| *c == code))
    {
        "candidate"
    } else {
        "outside"
    }
}
/// How far a member likes to go in sharing power, from −20 to 15. AUTHORED for the
/// oldest unions; everybody else gets a small lasting draw.
pub(super) fn eagerness(key: &str, code: &str) -> Option<i32> {
    if key != "eu" {
        return None;
    }
    Some(match code {
        "GBR" => -16,
        "DNK" => -11,
        "SWE" => -8,
        "CZE" | "POL" | "HUN" => -5,
        "FIN" | "AUT" | "IRL" | "NLD" => 0,
        "GRC" | "PRT" | "FRA" => 3,
        "ESP" | "DEU" => 7,
        "ITA" | "BEL" | "LUX" => 10,
        _ => return None,
    })
}
/// States that keep their distance from an organisation they could join. AUTHORED.
pub(super) fn reluctance(key: &str, code: &str) -> i32 {
    match (key, code) {
        ("eu", "NOR") => 26,
        ("eu", "CHE") => 32,
        ("eu", "ISL") => 22,
        ("nato", "CHE") => 60,
        ("nato", "IRL" | "AUT" | "MLT" | "CYP") => 34,
        ("nato", "FIN" | "SWE") => 28,
        ("nato", "SRB") => 40,
        ("cst", "TKM") => 60,
        ("cst", "UKR") => 45,
        ("cst", "MDA") => 40,
        ("cst", "AZE" | "GEO") => 34,
        ("cst", "UZB") => 20,
        ("oau", "MAR") => 45,
        _ => 0,
    }
}
/// Applicants whose entry is argued over at home in every member state. AUTHORED.
pub(super) fn doubt(key: &str, code: &str, year: i32) -> i32 {
    let years = (year - 2000).max(0);
    let start = match (key, code) {
        ("eu", "TUR") => 40,
        ("eu", "UKR" | "MDA" | "GEO" | "ARM" | "AZE") => 38,
        ("eu", "SRB" | "ALB" | "BIH" | "MKD") => 30,
        ("eu", "HRV") => 26,
        ("nato", "UKR" | "GEO" | "MDA" | "SRB" | "BIH") => 28,
        ("nato", "RUS") => 60,
        ("gcc", _) => 26,
        ("nafta", _) => 40,
        ("g8", _) => 22,
        ("shanghai", _) => 20,
        _ => 0,
    };
    // Old doubts fade slowly.
    (start - years * 3 / 4).max(0)
}
/// Neighbours who hold up one another's plans. AUTHORED from quarrels open in 2000.
const QUARRELS: [(&str, &str); 14] = [
    ("GRC", "TUR"),
    ("GRC", "MKD"),
    ("CYP", "TUR"),
    ("ARM", "AZE"),
    ("ARM", "TUR"),
    ("IND", "PAK"),
    ("DZA", "MAR"),
    ("ERI", "ETH"),
    ("IRQ", "KWT"),
    ("IRN", "IRQ"),
    ("ALB", "SRB"),
    ("HRV", "SRB"),
    ("BIH", "SRB"),
    ("ISR", "SYR"),
];
pub(super) fn quarrel(a: &str, b: &str) -> bool {
    QUARRELS
        .iter()
        .any(|(x, y)| *x == a && *y == b || *x == b && *y == a)
}
/// Codes of the opening members of an organisation, or nothing for an unknown key.
pub(in crate::strategy) fn founding_members(key: &str) -> &'static str {
    ROWS.iter().find(|r| r.key == key).map_or("", |r| r.members)
}
pub(super) const OPENING_ORG_ID: u64 = 1 << 41;

pub(super) fn opening_orgs(content: &Content) -> Vec<Organisation> {
    let start = content.start_day().unwrap_or(CampaignDay::new(0));
    let known = |c: &str| {
        content.country(&CountryId(c.into())).is_some()
            || content
                .strategy
                .as_ref()
                .is_some_and(|s| s.minor(c).is_some())
    };
    ROWS.iter()
        .enumerate()
        .map(|(i, r)| {
            let mut members: Vec<OrgMember> = r
                .members
                .split(' ')
                .filter(|c| known(c))
                .map(|c| {
                    let (out, opt_outs) = position(r.key, c);
                    OrgMember {
                        code: c.into(),
                        joined: None,
                        standing: if out {
                            OrgStanding::Suspended { since: start }
                        } else {
                            OrgStanding::Full
                        },
                        opt_outs: opt_outs.to_vec(),
                    }
                })
                .collect();
            members.sort_by(|a, b| a.code.cmp(&b.code));
            let mut candidates: Vec<OrgCandidate> = CANDIDATES
                .iter()
                .filter(|(k, _)| *k == r.key)
                .flat_map(|(_, list)| list.iter())
                .filter(|(c, _)| known(c))
                .map(|(c, p)| OrgCandidate {
                    code: (*c).into(),
                    stage: if *p < 0 {
                        OrgStage::Applied
                    } else {
                        OrgStage::Talks
                    },
                    since: start,
                    progress: (*p).max(0),
                    backers: vec![],
                    opponents: vec![],
                })
                .collect();
            candidates.sort_by(|a, b| a.code.cmp(&b.code));
            Organisation {
                id: OPENING_ORG_ID + i as u64,
                key: r.key.into(),
                name: r.name.into(),
                short: r.short.into(),
                purpose: r.purpose.into(),
                field: r.field,
                emblem: r.emblem,
                year: r.year,
                starts: None,
                scope: r.scope,
                conditions: r.conditions.to_vec(),
                charter: r
                    .charter
                    .iter()
                    .map(|a| OrgClause {
                        article: *a,
                        since: None,
                    })
                    .collect(),
                rules: rules(r.rules),
                notice_days: if r.charter.len() >= 8 { 720 } else { 360 },
                dues: r.dues,
                quota: 0,
                members,
                candidates,
                chair: r.chair.map(|c| c.0.into()),
                term: r.chair.map_or(0, |c| c.2),
                chair_until: r.chair.map(|c| CampaignDay::new(start.units() + c.1)),
                cohesion: r.cohesion,
                motions: vec![],
                treaty: None,
                last_treaty: (r.key == "eu").then_some(start),
                last_summit: None,
                federal: None,
                refused: BTreeMap::new(),
                log: vec![],
            }
        })
        .collect()
}
/// Whether an organisation is meant for this country.
pub(super) fn in_scope(content: &Content, scope: OrgScope, code: &str) -> bool {
    let region = content
        .strategy
        .as_ref()
        .and_then(|s| s.minor(code))
        .map_or_else(|| home_region(code), |m| m.region.as_str());
    let among = |list: &str| list.split(' ').any(|c| c == code);
    match scope {
        S::World => true,
        S::Invited => false,
        S::Europe => region == "europe" || among("DEU FRA GBR TUR UKR MDA GEO ARM"),
        S::Atlantic => region == "europe" || among("DEU FRA GBR USA CAN TUR UKR GEO MDA"),
        S::Eurasia => region == "eurasia" && code != "MNG" || code == "RUS",
        S::InnerAsia => {
            region == "eurasia" && among("KAZ KGZ TJK TKM UZB MNG")
                || among("CHN RUS IND PAK IRN AFG")
        }
        S::SoutheastAsia => region == "southeast_asia" || among("MMR PNG"),
        S::SouthAsia => region == "south_asia" || among("IND AFG MMR"),
        S::Pacific => {
            region == "oceania"
                || region == "southeast_asia" && !among("LAO")
                || among("CHN JPN KOR TWN USA CAN MEX RUS CHL PER ECU COL")
        }
        S::Arab => among(
            "ARE BHR COM DJI DZA EGY IRQ JOR KWT LBN LBY MAR MRT OMN QAT SAU SDN SOM SYR TUN YEM",
        ),
        S::Gulf => among("ARE BHR KWT OMN QAT SAU YEM JOR"),
        S::Africa => region == "africa" || region == "north_africa" || code == "ZAF",
        S::WestAfrica => among("BEN BFA CIV CPV GHA GIN GMB GNB LBR MLI MRT NER NGA SEN SLE TGO"),
        S::SouthernAfrica => {
            among("AGO BWA COD COM LSO MDG MOZ MUS MWI NAM SWZ SYC TZA ZAF ZMB ZWE")
        }
        S::Americas => {
            matches!(region, "latin_america" | "caribbean" | "north_america")
                || among("BRA USA CUB")
        }
        S::SouthAmerica => region == "latin_america" || code == "BRA",
        S::NorthAmerica => region == "north_america" || among("USA DOM"),
        S::Muslim => among(
            "AFG ALB ARE AZE BEN BFA BGD BHR BIH BRN CIV CMR COM DJI DZA EGY ERI ETH GAB GIN GMB GNB GUY IDN IRN IRQ JOR KAZ KGZ KWT LBN LBY MAR MDV MLI MOZ MRT MYS NER NGA OMN PAK QAT SAU SDN SEN SLE SOM SUR SYR TCD TGO TJK TKM TUN TUR TZA UGA UZB YEM",
        ),
        S::Oil => among(
            "ARE DZA IDN IRN IRQ KWT LBY NGA QAT SAU VEN AGO ECU GAB GNQ COG OMN AZE KAZ SDN RUS NOR MEX BRA TCD",
        ),
        S::Industrial => among("CAN DEU FRA GBR ITA JPN RUS USA CHN IND BRA KOR ESP"),
        S::OldEmpire => among(
            "AUS BGD BHS BLZ BRN BWA CAN CMR CYP FJI GBR GHA GMB GUY IND JAM KEN LKA LSO MDV MLT MOZ MUS MWI MYS NAM NGA NZL PAK PNG RWA SGP SLB SLE SWZ SYC TON TTO TZA UGA VUT WSM ZAF ZMB ZWE YEM SDN MDG",
        ),
        S::Unaligned => {
            !matches!(region, "europe" | "north_america")
                && !among("USA GBR FRA DEU RUS CHN JPN AUS NZL CAN TUR KOR TWN ISR")
                || among("CYP MLT SRB NIC GTM HND BLZ PAN CRI SLV")
        }
    }
}
/// Opening pull towards an organisation for states outside it. AUTHORED.
pub(super) fn pull(key: &str) -> i32 {
    match key {
        "eu" => 24,
        "nato" => 10,
        "wto" => 26,
        "nam" => -14,
        "g8" => 12,
        "opec" => -8,
        "commonwealth" => -8,
        "oau" => 30,
        "arab" | "asean" | "ecowas" | "sadc" | "oas" => 14,
        "cis" | "cst" => -4,
        _ => 4,
    }
}
