//! What a country is to others: neighbours, friends, rivals, forces and provinces.
use super::*;
use InterestKind as I;

/// The countries every government keeps an eye on, whatever the distance.
const FIRST_POWERS: [&str; 15] = [
    "GBR", "USA", "FRA", "DEU", "RUS", "CHN", "IND", "JPN", "BRA", "ZAF", "SAU", "IRN", "CUB",
    "PRK", "MMR",
];
/// Relations that no rule could guess: wars, occupations, old quarrels and close
/// friendships as they stood on 1 January 2000. The numbers are authored.
#[rustfmt::skip]
const KNOWN: [(&str, &str, i32); 78] = [
    ("ERI", "ETH", -80), ("IRQ", "KWT", -80), ("IRQ", "USA", -80), ("GBR", "IRQ", -65), ("IRN", "IRQ", -42),
    ("IRQ", "SAU", -45), ("IRQ", "ISR", -80), ("ISR", "SYR", -70), ("ISR", "LBN", -50), ("IRN", "ISR", -72),
    ("ISR", "LBY", -60), ("ISR", "SAU", -34), ("ISR", "USA", 74), ("DEU", "ISR", 40), ("ISR", "TUR", 36),
    ("LBN", "SYR", 40), ("JOR", "USA", 40), ("KWT", "USA", 62), ("SAU", "KWT", 60), ("ARM", "AZE", -76),
    ("ARM", "TUR", -48), ("ARM", "RUS", 58), ("ARM", "IRN", 30), ("AZE", "TUR", 56), ("AZE", "IRN", -10),
    ("GEO", "RUS", -24), ("BLR", "RUS", 66), ("KAZ", "RUS", 40), ("EST", "RUS", -22), ("LVA", "RUS", -24),
    ("GRC", "TUR", -32), ("CYP", "TUR", -66), ("CYP", "GRC", 72), ("HRV", "SRB", -36), ("BIH", "SRB", -36),
    ("BIH", "HRV", 4), ("ALB", "SRB", -46), ("SRB", "USA", -58), ("GBR", "SRB", -50), ("DEU", "SRB", -34),
    ("FRA", "SRB", -28), ("ITA", "SRB", -14), ("RUS", "SRB", 44), ("CHN", "SRB", 34), ("DZA", "MAR", -36),
    ("COD", "RWA", -74), ("COD", "UGA", -64), ("BDI", "COD", -44), ("COD", "ZWE", 52), ("AGO", "COD", 44),
    ("COD", "NAM", 34), ("RWA", "UGA", -8), ("ERI", "SDN", -48), ("SDN", "UGA", -46), ("SDN", "USA", -52),
    ("LBY", "USA", -60), ("GBR", "LBY", -26), ("SYR", "USA", -24), ("AFG", "IRN", -46), ("AFG", "RUS", -54),
    ("AFG", "USA", -58), ("AFG", "PAK", 52), ("AFG", "SAU", 14), ("AFG", "TJK", -42), ("AFG", "UZB", -36),
    ("LBR", "SLE", -48), ("GIN", "LBR", -46), ("BLZ", "GTM", -18), ("CHN", "TWN", -66), ("TWN", "USA", 48),
    ("JPN", "TWN", 38), ("CHN", "VNM", 2), ("KHM", "VNM", 12), ("LAO", "VNM", 48), ("AUS", "IDN", -10),
    ("AUS", "USA", 62), ("AUS", "NZL", 72), ("ECU", "PER", -4),
];
/// Organisations whose members treat one another differently, with the warmth they add.
const CIRCLES: [(&str, i32, &[Pact]); 13] = [
    ("nato", 20, &[Pact::Alliance]),
    ("eu", 20, &[Pact::Trade]),
    ("cst", 16, &[Pact::Alliance]),
    ("gcc", 26, &[Pact::Trade]),
    ("asean", 14, &[Pact::Trade]),
    ("mercosur", 18, &[Pact::Trade]),
    ("nafta", 16, &[Pact::Trade]),
    ("andean", 10, &[Pact::Trade]),
    ("ecowas", 12, &[]),
    ("sadc", 12, &[]),
    ("arab", 10, &[]),
    ("cis", 8, &[]),
    ("commonwealth", 5, &[]),
];
fn known(a: &str, b: &str) -> Option<i32> {
    let same = |x: &(&str, &str, i32)| (x.0, x.1) == (a, b) || (x.0, x.1) == (b, a);
    KNOWN.iter().find(|x| same(x)).map(|x| x.2)
}
fn open(code: &str) -> bool {
    !was_closed(code) && !["CHN", "PRK", "SAU", "IRN", "PAK", "MMR"].contains(&code)
}
/// Opinion and pacts with another country, or `None` when nothing sets the pair apart
/// from any two states of the world.
fn bond(land: &Land, other: &str) -> Option<(i32, Vec<Pact>)> {
    let mut warmth = 8;
    let mut pacts = vec![];
    for (org, more, promise) in CIRCLES {
        if member(org, land.code) && member(org, other) {
            warmth += more;
            for p in promise {
                if !pacts.contains(p) {
                    pacts.push(*p);
                }
            }
        }
    }
    let near = land.near.contains(&other);
    if near {
        warmth += 4;
    }
    let lean = land.minor.leanings.get(&CountryId(other.into()));
    warmth += lean.map_or(0, |v| v * 2 / 5);
    warmth += match (land.regime.competitive(), open(other)) {
        (true, true) => 6,
        (false, false) => 2,
        _ => -6,
    };
    let story = known(land.code, other);
    if story.is_some_and(|v| v < 0) {
        pacts.clear();
    }
    // Permanent members of the Security Council have a mission nearly everywhere.
    let council = ["USA", "GBR", "CHN"].contains(&other);
    let heard =
        council || near || lean.is_some() || story.is_some() || !pacts.is_empty() || warmth >= 26;
    pacts.sort_unstable();
    heard.then(|| (story.unwrap_or(warmth).clamp(-90, 78), pacts))
}
/// Pairs with the powers and hand-made countries, and with rows before this one.
pub(super) fn relations(
    lands: &[Land],
    i: usize,
) -> &'static [(&'static str, i32, &'static [Pact])] {
    let land = &lands[i];
    let by_hand = HAND.iter().map(|k| k.code);
    let first = FIRST_POWERS.into_iter().chain(by_hand);
    let list = first.chain(lands[..i].iter().map(|l| l.code));
    let rows = list.filter_map(|other| {
        let (opinion, pacts) = bond(land, other)?;
        Some((other, opinion, hold(pacts)))
    });
    hold(rows.collect())
}
/// A larger neighbour has some say in a small state next door.
pub(super) fn leanings(lands: &[Land], i: usize) -> &'static [(&'static str, i32)] {
    let land = &lands[i];
    let next = lands.iter().filter(|l| land.near.contains(&l.code));
    let small = next.filter(|l| l.gdp * 3 < land.gdp);
    let mut list: Vec<(&'static str, i32)> = small
        .filter(|l| known(land.code, l.code).is_none_or(|v| v > -20))
        .map(|l| (l.code, if l.gdp * 10 < land.gdp { 12 } else { 7 }))
        .collect();
    list.truncate(5);
    hold(list)
}
/// Rivals first, then the countries that matter most to this one.
fn rivals(land: &Land) -> Vec<&'static str> {
    let ours = KNOWN.iter().filter(|x| x.2 <= -24);
    ours.filter_map(|(a, b, _)| match land.code {
        c if c == *a => Some(*b),
        c if c == *b => Some(*a),
        _ => None,
    })
    .collect()
}
fn friends(land: &Land) -> Vec<&'static str> {
    let mut list: Vec<(i32, &'static str)> = (land.minor.leanings.iter())
        .map(|(c, v)| (*v, c.0.as_str()))
        .collect();
    list.sort_by_key(|(v, c)| (std::cmp::Reverse(*v), *c));
    let enemies = rivals(land);
    list.into_iter()
        .map(|(_, c)| c)
        .filter(|c| !enemies.contains(c))
        .collect()
}
pub(super) fn interests(land: &Land) -> &'static [Interest] {
    let mut list = vec![];
    let near = &land.near;
    let few = |codes: &[&'static str], most: usize| {
        hold(codes.iter().copied().take(most).collect::<Vec<_>>())
    };
    let enemies = rivals(land);
    if !enemies.is_empty() {
        let (title, why) = land.pick_pair(
            1,
            &[
                (
                    "Historical dispute",
                    "Past wars and open claims still shape public opinion on both sides.",
                ),
                (
                    "Rival state",
                    "Defence planning is directed at this country.",
                ),
            ],
        );
        list.push(interest(
            land.code,
            I::Rival,
            3,
            title,
            why,
            few(&enemies, 3),
        ));
    }
    let calm: Vec<&'static str> = near
        .iter()
        .copied()
        .filter(|c| !enemies.contains(c))
        .collect();
    if !calm.is_empty() {
        let (title, why) = land.pick_pair(
            2,
            &[
                (
                    "Unstable neighbour",
                    "Fighting and refugees cross the common border.",
                ),
                (
                    "Friendly neighbour",
                    "Local trade and family ties cross the common border.",
                ),
                (
                    "Border security",
                    "Instability there quickly affects the border provinces.",
                ),
            ],
        );
        list.push(interest(
            land.code,
            I::SecurityZone,
            2,
            title,
            why,
            few(&calm, 4),
        ));
    }
    let close = friends(land);
    if !close.is_empty() {
        let (title, why) = land.pick_pair(
            3,
            &[
                (
                    "Main partner",
                    "Loans, scholarships and diplomatic support come from this country.",
                ),
                (
                    "Dominant power in the region",
                    "Its decisions strongly affect trade and security here.",
                ),
            ],
        );
        list.push(interest(
            land.code,
            I::Partner,
            2,
            title,
            why,
            few(&close, 2),
        ));
    }
    let suppliers: &[&'static str] = match land.region {
        "europe" => &["RUS", "NOR", "DZA"],
        "caribbean" | "north_america" | "latin_america" => &["VEN", "MEX", "USA"],
        "africa" => &["NGA", "AGO", "SAU"],
        "eurasia" => &["RUS", "KAZ", "AZE"],
        _ => &["SAU", "ARE", "KWT"],
    };
    let buyers = ["USA", "JPN", "DEU"];
    let (title, why, places): (_, _, &[&'static str]) = if economy::oil(land) >= 10 {
        (
            "Oil customers",
            "Public revenue depends on sales to this market.",
            &buyers,
        )
    } else {
        (
            "Imported energy",
            "Power generation and transport depend on foreign fuel.",
            suppliers,
        )
    };
    let places: Vec<_> = places.iter().copied().filter(|c| *c != land.code).collect();
    list.push(interest(
        land.code,
        I::Lifeline,
        2,
        title,
        why,
        hold(places),
    ));
    if list.len() < 3 {
        list.push(interest(
            land.code,
            I::Ambition,
            1,
            "International voice",
            "Membership of international bodies gives small states influence.",
            &["USA", "GBR", "FRA"],
        ));
    }
    hold(list)
}
pub(super) fn ties(land: &Land) -> &'static [(&'static str, Ties, &'static str)] {
    let cold = KNOWN.iter().filter(|x| x.2 <= -58);
    let list = cold.filter_map(|(a, b, v)| {
        let other = match land.code {
            c if c == *a => *b,
            c if c == *b => *a,
            _ => return None,
        };
        let (state, why) = if *v <= -70 {
            (
                Ties::Severed,
                "Diplomatic relations were broken off after armed conflict.",
            )
        } else {
            (Ties::Charge, "Embassies operate without ambassadors.")
        };
        Some((other, state, why))
    });
    hold(list.collect())
}
/// A country where a dispute is played out is a party to it, like any other government.
pub(super) fn stakes(land: &Land) -> &'static [(FlashpointId, FlashpointStake)] {
    let sides = flashpoint_catalogue().iter().filter_map(|d| {
        let (_, side) = d.places.iter().find(|p| p.0 == land.code)?;
        let party = FlashpointStake {
            power: land.code,
            side: Some((*side)?),
            weight: 3,
        };
        Some((d.id, party))
    });
    hold(sides.collect())
}
pub(super) fn infamy(code: &str) -> i32 {
    match code {
        "IRQ" => 40,
        "SRB" => 34,
        "AFG" => 32,
        "LBY" => 24,
        "SDN" | "LBR" => 20,
        "RWA" | "UGA" | "ERI" | "ETH" | "SYR" => 10,
        _ => 0,
    }
}
/// Root of a whole number, for rules that grow slower than their measure.
fn root(v: i64) -> i64 {
    v.max(0).isqrt()
}
pub(super) fn nation(land: &Land) -> KitNation {
    let armed = armed(land);
    let size = root(land.gdp) as i32;
    let (trait_name, trait_text, trait_effects) = words::character(land);
    KitNation {
        color: color(land),
        army: armed[0],
        navy: armed[1],
        air: armed[2],
        envoys: match land.gdp {
            ..8_000 => 1,
            8_000..80_000 => 2,
            80_000..400_000 => 3,
            _ => 4,
        },
        prestige: (6 + size / 18 + land.wealth as i32 * 4 - infamy(land.code) / 4).clamp(4, 60),
        assertiveness: (match land.regime {
            Regime::Military | Regime::Personalist => 24,
            Regime::Theocracy | Regime::SingleParty => 20,
            Regime::AbsoluteMonarchy => 14,
            _ => 9,
        } + rivals(land).len().min(3) as i32 * 7
            + infamy(land.code) / 3)
            .min(60),
        neighbours: hold(land.near.clone()),
        trait_name,
        trait_text,
        trait_effects,
    }
}
/// Army from the number of soldiers, air force and navy from the money spent; the
/// curves run through the countries made by hand.
fn armed(land: &Land) -> [i32; 3] {
    let soldiers = land.stat("soldiers");
    let spent = land.gdp * land.stat("military_permille") / 1000;
    let army = (root(soldiers) * 11 / 200 + soldiers / 30_000).clamp(1, 120);
    let air = (root(spent) * 26 / 100).clamp(1, 60);
    let navy = if land.coast() {
        (air * 11 / 20).max(1)
    } else {
        0
    };
    [army as i32, navy as i32, air as i32]
}
fn color(land: &Land) -> [u8; 3] {
    // Steps of the golden angle keep neighbours in the alphabet apart.
    let hue = (land.draw * 137 % 360) as i32;
    let (low, high) = (92, 176 + (land.draw / 7 % 3) as i32 * 14);
    let wave = |shift: i32| {
        let at = (hue + shift).rem_euclid(360);
        let up = match at {
            0..60 => at,
            60..180 => 60,
            180..240 => 240 - at,
            _ => 0,
        };
        (low + (high - low) * up / 60) as u8
    };
    [wave(120), wave(0), wave(240)]
}
pub(super) fn forces(land: &Land, names: ([&'static str; 8], [&'static str; 12])) -> KitForces {
    use FormationKind as K;
    let spent = land.gdp * land.stat("military_permille") / 1000;
    let field = match land.region {
        "southeast_asia" | "oceania" | "caribbean" => Terrain::Jungle,
        "middle_east" | "north_africa" => Terrain::Desert,
        "eurasia" => Terrain::Steppe,
        "south_asia" => Terrain::Mountains,
        _ => Terrain::Plains,
    };
    let steep = |code: &str| {
        [
            "CHE", "AUT", "NPL", "BTN", "TJK", "KGZ", "AFG", "GEO", "ARM", "BOL", "CHL", "PER",
            "ECU", "COL", "ALB", "LSO", "ETH", "ERI", "RWA", "MKD", "BIH",
        ]
        .contains(&code)
    };
    KitForces {
        officers: land.officers(names),
        army: if spent > 2_000 {
            &[(K::Infantry, 60), (K::Armoured, 40)]
        } else {
            &[(K::Infantry, 100)]
        },
        navy: &[(K::Escort, 100)],
        air: &[(K::Fighter, 100)],
        doctrine: None,
        steps: 0,
        borders: hold(land.near.clone()),
        fronts: hold(
            (land.near.iter())
                .map(|other| {
                    let ground = if steep(land.code) || steep(other) {
                        Terrain::Mountains
                    } else {
                        field
                    };
                    (*other, ground, "Border front")
                })
                .collect(),
        ),
        winter: matches!(land.region, "europe" | "eurasia" | "east_asia") && land.code != "MLT",
    }
}
/// Countries with power reactors at work on 1 January 2000.
pub(super) fn reactors(code: &str) -> i32 {
    match code {
        "SWE" | "BEL" | "CHE" | "ESP" => 60,
        "CZE" | "SVK" | "HUN" | "BGR" | "LTU" | "TWN" => 45,
        "NLD" | "ROU" | "SVN" | "ARG" | "MEX" | "ARM" => 32,
        "AUS" | "ISR" | "KAZ" => 24,
        _ => 0,
    }
}
pub(super) fn nuclear(land: &Land) -> KitNuclear {
    KitNuclear {
        // Never confirmed by its government; widely assumed abroad.
        force: (land.code == "ISR").then_some(([1, 0, 2], 20)),
        civil: reactors(land.code).max(2 + 3 * land.wealth as i32),
        treaty: land.code != "ISR",
        test_ban: if land.region == "europe" && land.wealth >= 2 {
            AccordStage::Member
        } else {
            AccordStage::Signed
        },
        sheltered: member("nato", land.code) || land.code == "AUS",
    }
}
pub(super) fn provinces(land: &Land) -> &'static [KitProvince] {
    let roads = land.by_wealth([20, 32, 46, 70]);
    let list = land.provinces.iter().map(|p| KitProvince {
        key: p.id.split_once('.').map_or(p.id.as_str(), |x| x.1),
        name: &p.name,
        people: p.people,
        economy: p.economy,
        infrastructure: (roads + if p.capital { 14 } else { 0 } - p.restive / 2).clamp(6, 90),
        restive: (p.restive + land.tension).min(20),
        port: p.coast,
        at: p.at,
        specialities: specialities(land, p),
        divisions: hold(vec![p.division.as_str()]),
    });
    hold(list.collect())
}
/// The capital lives from offices and workshops, the rest from what the country sells.
fn specialities(land: &Land, p: &ProvinceRow) -> &'static [Good] {
    let levels = economy::industry(land).levels;
    let mut goods: Vec<Good> = Good::ALL.to_vec();
    goods.sort_by_key(|g| std::cmp::Reverse(levels[g.index()] * g.info().size));
    goods.truncate(5);
    let turn = p.id.bytes().map(usize::from).sum::<usize>();
    let mut list = if p.capital {
        vec![Good::Services, Good::Consumer]
    } else {
        vec![goods[turn % 5], goods[(turn / 5 + turn + 1) % 5]]
    };
    list.dedup();
    hold(list)
}
impl Land {
    fn pick_pair(
        &self,
        salt: usize,
        list: &[(&'static str, &'static str)],
    ) -> (&'static str, &'static str) {
        list[(self.draw / (salt + 1) + salt) % list.len()]
    }
}
