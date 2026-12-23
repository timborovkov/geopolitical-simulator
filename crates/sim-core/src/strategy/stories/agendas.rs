//! National agendas for the second and third decade.
//!
//! The pack gives every power three national agendas and four common branches, enough
//! for ten to fifteen years. These follow after them: two later branches per power,
//! one at home and one abroad, and six common ones for the long view. All of them are
//! authored plans of a fictional future, not a record of what any government did.
use super::super::*;
use super::EffectKind::*;
use std::sync::OnceLock;

/// The later branches of the agenda tree and what they are called.
pub const LATE_BRANCHES: [(&str, &str, &str); 3] = [
    ("later_home", "Later: at home", "house"),
    ("later_abroad", "Later: abroad", "globe"),
    ("later_common", "The long view", "hourglass"),
];
type Yield = (EffectKind, i32, &'static str);
/// Name, icon, days, text and effects.
type Row = (
    &'static str,
    &'static str,
    u32,
    &'static str,
    &'static [Yield],
);

const NATIONAL: &[(&str, [Row; 3], [Row; 3])] = &[
    (
        "GBR",
        [
            (
                "Homes People Can Buy",
                "house",
                340,
                "A million front doors, and a planning officer who says yes.",
                &[(PublicMood, 3, ""), (Income, 10, "")],
            ),
            (
                "Power from the North Sea Wind",
                "lightning",
                360,
                "The same sea, the same men in orange suits, a different tide.",
                &[(EnergyCapacity, 14, ""), (Production, 1, "")],
            ),
            (
                "A Kingdom of Equals",
                "scales",
                380,
                "Four nations, one table, and nobody at the head of it.",
                &[
                    (EliteSupport, 6, ""),
                    (LegislativeSupport, 6, ""),
                    (Administration, 4, ""),
                ],
            ),
        ],
        [
            (
                "The Commonwealth Desk",
                "globe",
                340,
                "Fifty-four telephone numbers that everybody had stopped dialling.",
                &[
                    (RegionInfluence, 7, "south_asia"),
                    (RegionInfluence, 7, "africa"),
                    (RegionInfluence, 5, "caribbean"),
                ],
            ),
            (
                "Laboratory of the World",
                "flask",
                360,
                "Damp buildings, brilliant people. Mend the roof first.",
                &[(Research, 5, ""), (Prestige, 5, "")],
            ),
            (
                "Two Great Ships",
                "boat",
                390,
                "They will spend much of their lives being photographed. That, too, is a mission.",
                &[(Navy, 12, ""), (Prestige, 6, "")],
            ),
        ],
    ),
    (
        "USA",
        [
            (
                "Rebuild America's Bridges",
                "path",
                340,
                "Forty thousand of them, and a ribbon for every congressman.",
                &[(Production, 2, ""), (Income, 12, "")],
            ),
            (
                "A Doctor for Every County",
                "medic",
                360,
                "Some counties have more rodeos than physicians. Keep the rodeos.",
                &[(PublicMood, 4, ""), (Administration, 3, "")],
            ),
            (
                "One Country Again",
                "handshake",
                390,
                "Start with something easy, such as the school lunch.",
                &[
                    (EliteSupport, 6, ""),
                    (LegislativeSupport, 8, ""),
                    (InfluenceGain, 15, ""),
                ],
            ),
        ],
        [
            (
                "The Pacific Century",
                "waves",
                340,
                "Move the desk so that it faces the other ocean.",
                &[
                    (RegionInfluence, 8, "southeast_asia"),
                    (RegionInfluence, 6, "oceania"),
                    (Navy, 6, ""),
                ],
            ),
            (
                "Back to the Moon",
                "rocket",
                380,
                "The flag up there has been bleached white. Somebody ought to see to it.",
                &[(Research, 6, ""), (Prestige, 9, "")],
            ),
            (
                "Lead by Example",
                "star",
                390,
                "The cheapest weapon in the arsenal, and the hardest to maintain.",
                &[(Opinion, 6, "all"), (EnvoyEffect, 10, "")],
            ),
        ],
    ),
    (
        "FRA",
        [
            (
                "Reactors of the Next Generation",
                "atom",
                350,
                "Smaller, safer, and on time. Two out of three would be a triumph.",
                &[(EnergyCapacity, 14, ""), (Research, 3, "")],
            ),
            (
                "The Republic in the Suburbs",
                "buildings",
                360,
                "A tram, a lycée and a town hall that opens in the evening.",
                &[(PublicMood, 4, ""), (LegislativeSupport, 4, "")],
            ),
            (
                "Land of Inventors",
                "gear",
                380,
                "Between the idea and the factory lies the prefecture. Shorten the way.",
                &[(Production, 2, ""), (Income, 14, "")],
            ),
        ],
        [
            (
                "A Europe That Defends Itself",
                "shield",
                350,
                "Eleven languages of command. In the end everyone shouts in English.",
                &[
                    (Army, 8, ""),
                    (Combat, 5, ""),
                    (RegionInfluence, 6, "europe"),
                ],
            ),
            (
                "Mediterranean Union",
                "waves",
                360,
                "One sea, twenty-one shores, and a shared opinion on olive oil.",
                &[
                    (RegionInfluence, 9, "north_africa"),
                    (RegionInfluence, 5, "middle_east"),
                ],
            ),
            (
                "The Third Voice",
                "megaphone",
                390,
                "When two great powers shout, somebody must speak in subordinate clauses.",
                &[(InfluenceGain, 25, ""), (Prestige, 7, "")],
            ),
        ],
    ),
    (
        "DEU",
        [
            (
                "Digital Town Halls",
                "cpu",
                340,
                "The fax machines receive a dignified burial.",
                &[(Administration, 5, ""), (Income, 8, "")],
            ),
            (
                "Factory Without a Chimney",
                "factory",
                360,
                "Steel from hydrogen, cars from sunlight, and overtime as before.",
                &[(Production, 2, ""), (EnergyCapacity, 8, "")],
            ),
            (
                "A Good Place to Grow Old",
                "heart",
                380,
                "Barrier-free, all of it, up to the allotment gardens.",
                &[(PublicMood, 4, ""), (EliteSupport, 5, "")],
            ),
        ],
        [
            (
                "Eastern Neighbours",
                "handshake",
                340,
                "Railways, youth exchanges and very long apologies.",
                &[
                    (RegionInfluence, 7, "europe"),
                    (RegionInfluence, 5, "eurasia"),
                ],
            ),
            (
                "Workshop for the World's Water",
                "drop",
                360,
                "Pumps, pipes and engineers who read the manual aloud.",
                &[(RegionInfluence, 7, "africa"), (Prestige, 6, "")],
            ),
            (
                "Grown-Up Security",
                "shield",
                390,
                "The helicopters fly. All of them. There is a small ceremony.",
                &[(Readiness, 12, ""), (Army, 8, ""), (Air, 6, "")],
            ),
        ],
    ),
    (
        "RUS",
        [
            (
                "Roads to the Last Village",
                "path",
                350,
                "The oldest promise in the country, this time with asphalt.",
                &[(PublicMood, 3, ""), (FoodCapacity, 8, "")],
            ),
            (
                "Beyond the Pipeline",
                "gear",
                370,
                "Something that can be sold without drilling a hole for it.",
                &[(Production, 2, ""), (Income, 14, "")],
            ),
            (
                "Cities of Science",
                "flask",
                390,
                "Birch trees, unheated genius, and heating.",
                &[(Research, 6, ""), (Prestige, 5, "")],
            ),
        ],
        [
            (
                "The Northern Sea Route",
                "anchor",
                350,
                "A short cut, open whenever the ice has no objection.",
                &[(Navy, 8, ""), (Income, 12, "")],
            ),
            (
                "Turn to the East",
                "globe",
                370,
                "Vladivostok is seven hours ahead of Moscow, and has been waiting for that to count.",
                &[
                    (Opinion, 8, "CHN"),
                    (Opinion, 6, "IND"),
                    (RegionInfluence, 6, "east_asia"),
                ],
            ),
            (
                "A Seat at Every Table",
                "scales",
                390,
                "Without us it cannot be settled. Now for the occasional settlement.",
                &[(InfluenceGain, 25, ""), (RegionInfluence, 6, "eurasia")],
            ),
        ],
    ),
    (
        "CHN",
        [
            (
                "Blue Skies over the Capital",
                "smiley",
                340,
                "One will be able to see the mountains again. Children will ask what they are.",
                &[(PublicMood, 3, ""), (EnergyCapacity, 8, "")],
            ),
            (
                "Rails Between All Cities",
                "path",
                360,
                "Three hundred kilometres an hour, and the tea does not even tremble.",
                &[(Production, 2, ""), (Income, 12, "")],
            ),
            (
                "From Made Here to Invented Here",
                "cpu",
                390,
                "The label stays the same length. It is worth more.",
                &[(Research, 7, ""), (Prestige, 5, "")],
            ),
        ],
        [
            (
                "Harbours Along Old Routes",
                "anchor",
                350,
                "The caravans had no container cranes. It took longer.",
                &[
                    (RegionInfluence, 7, "south_asia"),
                    (RegionInfluence, 7, "africa"),
                    (RegionInfluence, 5, "southeast_asia"),
                ],
            ),
            (
                "A Bank for Asia",
                "bank",
                370,
                "With marble, a charter and an astonishing number of applicants.",
                &[
                    (InfluenceGain, 25, ""),
                    (RegionInfluence, 5, "southeast_asia"),
                ],
            ),
            (
                "Under Heaven, Together",
                "peace",
                390,
                "Greatness is when the neighbours sleep well.",
                &[(Opinion, 6, "all"), (Tension, -8, "")],
            ),
        ],
    ),
    (
        "IND",
        [
            (
                "A Toilet for Every House",
                "house",
                340,
                "No statue will commemorate it. It will save more lives than any victory.",
                &[(PublicMood, 4, ""), (Administration, 3, "")],
            ),
            (
                "Power Day and Night",
                "lightning",
                360,
                "The generator dealers' association expresses its deep concern.",
                &[(EnergyCapacity, 15, ""), (Production, 1, "")],
            ),
            (
                "The Second Green Revolution",
                "grains",
                390,
                "More from the same field, with half the water.",
                &[(FoodCapacity, 14, ""), (Income, 8, "")],
            ),
        ],
        [
            (
                "Pharmacy of the World",
                "flask",
                340,
                "The same pill, a hundredth of the price, in eleven scripts.",
                &[
                    (RegionInfluence, 7, "africa"),
                    (Income, 10, ""),
                    (Prestige, 4, ""),
                ],
            ),
            (
                "Eyes on the Moon",
                "rocket",
                370,
                "On a budget for which others make a film about the moon.",
                &[(Research, 6, ""), (Prestige, 7, "")],
            ),
            (
                "Guardian of an Ocean",
                "boat",
                390,
                "It bears the country's name. One might as well look after it.",
                &[(Navy, 12, ""), (RegionInfluence, 7, "south_asia")],
            ),
        ],
    ),
    (
        "JPN",
        [
            (
                "Fathers Go Home at Six",
                "clock",
                340,
                "In the first week they stand outside the office and do not know which way.",
                &[(PublicMood, 4, ""), (EliteSupport, 4, "")],
            ),
            (
                "Power Without Tankers",
                "star",
                360,
                "Hot springs, wind at sea, and sun on every temple car park.",
                &[(EnergyCapacity, 14, ""), (Tension, -3, "")],
            ),
            (
                "The Silver Economy",
                "gear",
                390,
                "Machines for the oldest customers on earth, tested on the strictest.",
                &[(Production, 2, ""), (Income, 12, "")],
            ),
        ],
        [
            (
                "Trains for Asia",
                "path",
                340,
                "Punctual to the second. The apology for the second is included.",
                &[
                    (RegionInfluence, 8, "southeast_asia"),
                    (RegionInfluence, 6, "south_asia"),
                ],
            ),
            (
                "An Honest History Book",
                "book",
                370,
                "One, written together with the neighbours. Page one took a year.",
                &[
                    (Opinion, 10, "CHN"),
                    (Opinion, 8, "PRK"),
                    (RegionInfluence, 6, "east_asia"),
                ],
            ),
            (
                "The Quiet Shield",
                "shield",
                390,
                "Nobody attacks a house in which the light is on and everything works.",
                &[(Navy, 10, ""), (Air, 8, "")],
            ),
        ],
    ),
    (
        "BRA",
        [
            (
                "Land with a Deed",
                "scroll",
                340,
                "Ink is cheaper than fences, and lasts longer.",
                &[(FoodCapacity, 8, ""), (PublicMood, 3, "")],
            ),
            (
                "The Standing Forest",
                "drop",
                370,
                "Nuts, medicines, rain: a forest earns best upright.",
                &[(Income, 10, ""), (Prestige, 8, "")],
            ),
            (
                "A School That Lasts All Day",
                "graduation",
                390,
                "With lunch, a library and a goal at each end.",
                &[(Research, 4, ""), (Administration, 4, "")],
            ),
        ],
        [
            (
                "Two Oceans by Rail",
                "path",
                350,
                "Across the Andes. The mule drivers were consulted, and laughed.",
                &[(RegionInfluence, 9, "latin_america"), (Income, 10, "")],
            ),
            (
                "The Other Shore",
                "globe",
                370,
                "Africa lies opposite, speaks partly the same language and also has opinions about football.",
                &[(RegionInfluence, 9, "africa"), (Prestige, 4, "")],
            ),
            (
                "Voice of the South",
                "megaphone",
                390,
                "Those who grow the world's breakfast would like a word about the bill.",
                &[(InfluenceGain, 25, ""), (Opinion, 4, "all")],
            ),
        ],
    ),
    (
        "ZAF",
        [
            (
                "Trains That Run",
                "path",
                340,
                "On time, after dark, for everyone, in the same carriage.",
                &[(PublicMood, 4, ""), (Income, 8, "")],
            ),
            (
                "Sun over the Karoo",
                "star",
                360,
                "The coal has been waiting for three hundred million years. It can go on waiting.",
                &[(EnergyCapacity, 15, ""), (Production, 1, "")],
            ),
            (
                "Born After",
                "graduation",
                390,
                "A generation that knows the old signs only from the museum, and wants a job.",
                &[
                    (Research, 4, ""),
                    (EliteSupport, 5, ""),
                    (LegislativeSupport, 5, ""),
                ],
            ),
        ],
        [
            (
                "From Cape to Cairo, by Lorry",
                "tractor",
                350,
                "Nine borders. At present the paperwork weighs more than the load.",
                &[(RegionInfluence, 9, "africa"), (Income, 10, "")],
            ),
            (
                "A Listening Sky",
                "ear",
                370,
                "The largest radio telescope on earth, in a place blissfully without reception.",
                &[(Research, 5, ""), (Prestige, 7, "")],
            ),
            (
                "The Continent's Conscience",
                "scales",
                390,
                "It is an uncomfortable office. It cannot be filled by others.",
                &[
                    (InfluenceGain, 20, ""),
                    (Tension, -6, ""),
                    (RegionInfluence, 4, "africa"),
                ],
            ),
        ],
    ),
    (
        "SAU",
        [
            (
                "Cities Built for Shade",
                "buildings",
                340,
                "Narrow streets, wind towers, trees. Great-grandfather would find his way.",
                &[(PublicMood, 3, ""), (EnergyCapacity, 8, "")],
            ),
            (
                "Work for a Young Nation",
                "briefcase",
                360,
                "The tea boy retires. The office is still there in the morning.",
                &[(Production, 2, ""), (Administration, 4, "")],
            ),
            (
                "A Garden in the Empty Quarter",
                "drop",
                390,
                "Fed by the sun and the sea. The camels are sceptical.",
                &[(FoodCapacity, 12, ""), (Prestige, 6, "")],
            ),
        ],
        [
            (
                "Railway of the Pilgrims",
                "path",
                350,
                "Five stops, white robes, air conditioning, silence.",
                &[
                    (Prestige, 6, ""),
                    (RegionInfluence, 6, "southeast_asia"),
                    (RegionInfluence, 6, "south_asia"),
                ],
            ),
            (
                "Patron of Reconstruction",
                "handshake",
                370,
                "Bricks last longer than speeches, and are thanked for longer.",
                &[(RegionInfluence, 9, "middle_east"), (InfluenceGain, 15, "")],
            ),
            (
                "Peace Across the Gulf",
                "peace",
                390,
                "Two shores, one sea and an old quarrel that is tired.",
                &[(Opinion, 15, "IRN"), (Tension, -8, ""), (Prestige, 6, "")],
            ),
        ],
    ),
    (
        "IRN",
        [
            (
                "Water for the Plateau",
                "drop",
                350,
                "Ancient tunnels, modern pumps, and somebody who counts.",
                &[(FoodCapacity, 12, ""), (PublicMood, 2, "")],
            ),
            (
                "A Bazaar Without Middlemen",
                "coins",
                360,
                "The middlemen have asked to be present at the opening.",
                &[(Income, 14, ""), (Administration, 4, "")],
            ),
            (
                "Poets and Engineers",
                "book",
                390,
                "Every taxi driver quotes the former. Let the latter stay as well.",
                &[(Research, 6, ""), (EliteSupport, 5, "")],
            ),
        ],
        [
            (
                "The Corridor to the Ocean",
                "path",
                350,
                "From the Caspian to the Gulf, with tea at every station.",
                &[(Income, 10, ""), (Opinion, 6, "IND"), (Opinion, 6, "RUS")],
            ),
            (
                "Good Neighbour of Herat and Basra",
                "handshake",
                370,
                "Electricity, universities and pilgrims with sandwiches.",
                &[(RegionInfluence, 10, "middle_east")],
            ),
            (
                "The Long Conversation",
                "peace",
                390,
                "It began with pistachios.",
                &[
                    (Opinion, 14, "USA"),
                    (Tension, -6, ""),
                    (InfluenceGain, 15, ""),
                ],
            ),
        ],
    ),
    (
        "CUB",
        [
            (
                "Bread from Our Own Fields",
                "grains",
                340,
                "The thorn bush is defeated at last, by a goat and a loan.",
                &[(FoodCapacity, 14, ""), (PublicMood, 2, "")],
            ),
            (
                "Laboratories by the Sea",
                "flask",
                360,
                "Three vaccines, one centrifuge and no shortage of ideas.",
                &[(Research, 6, ""), (Income, 10, "")],
            ),
            (
                "Old Havana, New Roofs",
                "buildings",
                390,
                "Balcony by balcony. The residents stay, and supervise.",
                &[(PublicMood, 3, ""), (Prestige, 6, "")],
            ),
        ],
        [
            (
                "School of Medicine for the World",
                "medic",
                340,
                "They come for the diploma, and leave with an accent and a sweetheart.",
                &[
                    (RegionInfluence, 7, "africa"),
                    (RegionInfluence, 7, "caribbean"),
                    (RegionInfluence, 4, "latin_america"),
                ],
            ),
            (
                "Harbour of the Americas",
                "anchor",
                370,
                "Every ship through the canal has to pass by. It might as well stop.",
                &[(Income, 16, ""), (EnergyCapacity, 5, "")],
            ),
            (
                "Ninety Miles, One Ferry",
                "boat",
                390,
                "Departure at eight. There are grandmothers aboard who have packed for forty years.",
                &[
                    (Opinion, 16, "USA"),
                    (InfluenceGain, 15, ""),
                    (Prestige, 5, ""),
                ],
            ),
        ],
    ),
    (
        "PRK",
        [
            (
                "Light in Every Window",
                "lightning",
                350,
                "Small rivers, small turbines, and homework after dark.",
                &[(EnergyCapacity, 14, ""), (Approval, 3, "")],
            ),
            (
                "Household Fields",
                "grains",
                360,
                "A management method. It is important that it should be called that.",
                &[(FoodCapacity, 14, ""), (Income, 8, "")],
            ),
            (
                "From Rifles to Refrigerators",
                "factory",
                390,
                "The marshal cuts the ribbon. He asks how cold it gets.",
                &[(Production, 2, ""), (Income, 10, "")],
            ),
        ],
        [
            (
                "A Railway Through the Line",
                "path",
                350,
                "From Busan to Paris, with one very careful level crossing.",
                &[(RegionInfluence, 10, "east_asia"), (Income, 12, "")],
            ),
            (
                "Students in Six Capitals",
                "graduation",
                370,
                "In pairs. They come back with questions, also in pairs.",
                &[(Research, 5, ""), (Opinion, 4, "all")],
            ),
            (
                "An End to the Armistice",
                "peace",
                390,
                "The war has been over for a lifetime. It would be nice to have it in writing.",
                &[
                    (Opinion, 14, "USA"),
                    (Opinion, 8, "JPN"),
                    (Tension, -10, ""),
                ],
            ),
        ],
    ),
    (
        "MMR",
        [
            (
                "Clinics up the River",
                "medic",
                340,
                "By boat, with a refrigerator, a nurse and a very loud horn.",
                &[(PublicMood, 3, ""), (Administration, 4, "")],
            ),
            (
                "Rice for Half of Asia",
                "grains",
                360,
                "It used to be so once. The old scales are still in the harbour.",
                &[(FoodCapacity, 12, ""), (Income, 10, "")],
            ),
            (
                "A Union Worth the Name",
                "handshake",
                390,
                "A hundred and more languages, and for the first time a joint dictionary.",
                &[
                    (EliteSupport, 5, ""),
                    (PublicMood, 3, ""),
                    (InfluenceGain, 12, ""),
                ],
            ),
        ],
        [
            (
                "The Land Bridge",
                "path",
                350,
                "Between the two most populous countries on earth there is one road, and it is ours.",
                &[(Income, 14, ""), (Opinion, 6, "CHN"), (Opinion, 6, "IND")],
            ),
            (
                "Among Southeast Asians",
                "globe",
                370,
                "The neighbours have kept a chair free. It is a little dusty.",
                &[(RegionInfluence, 10, "southeast_asia"), (Prestige, 4, "")],
            ),
            (
                "Golden Land, Open Doors",
                "house",
                390,
                "Visitors take off their shoes, and stay longer than they had planned.",
                &[(Income, 12, ""), (Prestige, 7, ""), (Opinion, 4, "all")],
            ),
        ],
    ),
];
/// Id, tier and what it follows, then the same as a national one.
const COMMON: &[(&str, u8, &str, Row)] = &[
    (
        "honest_broker",
        5,
        "grand_bargain",
        (
            "The Honest Broker",
            "dove",
            360,
            "Two enemies, one mediator, and a hotel with two entrances.",
            &[(Tension, -8, ""), (EnvoyEffect, 10, ""), (Prestige, 5, "")],
        ),
    ),
    (
        "smaller_sharper",
        5,
        "deterrence",
        (
            "Smaller, Sharper",
            "crosshair",
            360,
            "Fewer parades, better boots.",
            &[(Procurement, 8, ""), (Combat, 6, "")],
        ),
    ),
    (
        "lifelong_school",
        5,
        "iron_consensus",
        (
            "School for Life",
            "graduation",
            360,
            "At fifty one sits on the small chairs again and learns something new.",
            &[(Research, 5, ""), (PublicMood, 2, "")],
        ),
    ),
    (
        "dignified_age",
        6,
        "lifelong_school",
        (
            "Growing Old in Dignity",
            "heart",
            380,
            "A country is judged by how it treats those who can no longer do anything for it.",
            &[(PublicMood, 3, ""), (EliteSupport, 5, "")],
        ),
    ),
    (
        "long_repair",
        7,
        "sovereign_fund",
        (
            "The Long Repair",
            "gear",
            360,
            "Pipes, bridges, roofs. Nobody has ever won an election with it. That is why it is on this list.",
            &[(Production, 2, ""), (Administration, 3, "")],
        ),
    ),
    (
        "clean_century",
        8,
        "long_repair",
        (
            "A Clean Century",
            "waves",
            390,
            "The grandchildren will ask what a chimney was.",
            &[(EnergyCapacity, 14, ""), (Prestige, 5, "")],
        ),
    ),
];

fn late(
    (id, tier, after, country, branch): (String, u8, String, Option<&str>, &str),
    (name, icon, days, text, effects): &Row,
) -> AgendaDefinition {
    AgendaDefinition {
        id,
        branch: branch.into(),
        tier,
        name: (*name).into(),
        icon: (*icon).into(),
        days: *days,
        requires: vec![after],
        country: country.map(|c| CountryId(c.into())),
        text: (*text).into(),
        effects: (effects.iter())
            .map(|(kind, amount, target)| Effect {
                kind: *kind,
                amount: *amount,
                days: None,
                target: (!target.is_empty()).then(|| (*target).into()),
            })
            .collect(),
    }
}
/// Agendas that follow the pack's own tree.
pub fn late_agendas() -> &'static [AgendaDefinition] {
    static TABLE: OnceLock<Vec<AgendaDefinition>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut all = vec![];
        for (code, home, abroad) in NATIONAL {
            let low = code.to_lowercase();
            for (mark, branch, rows) in [("h", "later_home", home), ("w", "later_abroad", abroad)] {
                let mut after = format!("{low}_3");
                for (at, row) in (1..).zip(rows) {
                    let id = format!("{low}_{mark}{at}");
                    let place = (id.clone(), 3 + at, after, Some(*code), branch);
                    all.push(late(place, row));
                    after = id;
                }
            }
        }
        for (id, tier, after, row) in COMMON {
            let place = ((*id).into(), *tier, (*after).into(), None, "later_common");
            all.push(late(place, row));
        }
        all
    })
}
impl StrategyDefinition {
    /// The pack's agendas and the later ones that build on them.
    pub fn all_agendas(&self) -> impl Iterator<Item = &AgendaDefinition> {
        self.agendas.iter().chain(late_agendas())
    }
}
