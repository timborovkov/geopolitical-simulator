//! Stories that belong to a certain kind of place: a coast, a mountain range, a forest, a
//! crop, a neighbourhood. The lists name countries by their geography and trade as they
//! were on 1 January 2000; the rest of the cause is the state of the campaign. What
//! happens in the stories is invented.
use super::prelude::*;

/// Low islands and coasts that live with the sea.
const LOW_ISLANDS: &[&str] = &[
    "BHS", "COM", "CPV", "FJI", "JAM", "MDV", "MUS", "SLB", "STP", "SYC", "TON", "TTO", "VUT",
    "WSM",
];
/// Coasts in the path of tropical storms.
const STORM_COASTS: &[&str] = &[
    "BGD", "BHS", "BLZ", "CUB", "DOM", "FJI", "GTM", "HND", "HTI", "JAM", "MDG", "MEX", "MOZ",
    "MUS", "NIC", "PHL", "TON", "VNM", "VUT", "WSM",
];
/// The southern edge of the Sahara.
const SAHEL: &[&str] = &["BFA", "ERI", "MLI", "MRT", "NER", "SDN", "SEN", "TCD"];
const GULF_COAST: &[&str] = &["ARE", "BHR", "KWT", "OMN", "QAT", "SAU"];
const ANDES: &[&str] = &["BOL", "CHL", "COL", "ECU", "PER"];
const HIGH_VALLEYS: &[&str] = &[
    "AFG", "AUT", "BTN", "CHE", "GEO", "KGZ", "NPL", "PAK", "TJK",
];
const FAR_NORTH: &[&str] = &["FIN", "NOR", "RUS", "SWE"];
const SHAKEN: &[&str] = &[
    "AFG", "ALB", "ARM", "CHL", "COL", "CRI", "DZA", "ECU", "GRC", "GTM", "IDN", "IRN", "ITA",
    "MEX", "MMR", "NIC", "NPL", "NZL", "PAK", "PER", "PHL", "PNG", "ROU", "SLV", "TJK", "TUR",
    "TWN",
];
const DRY_SUMMERS: &[&str] = &[
    "ALB", "AUS", "CHL", "CYP", "DZA", "ESP", "FRA", "GRC", "HRV", "ISR", "ITA", "LBN", "MAR",
    "PRT", "TUN", "TUR", "USA", "ZAF",
];
const RAINFOREST: &[&str] = &[
    "BOL", "BRA", "CAF", "CMR", "COD", "COG", "COL", "ECU", "GAB", "GNQ", "GUY", "IDN", "KHM",
    "LAO", "MMR", "MYS", "PER", "PNG", "SLB", "SUR", "VEN",
];
const COFFEE: &[&str] = &[
    "BDI", "BRA", "CIV", "COL", "CRI", "CUB", "ETH", "GTM", "HND", "KEN", "NIC", "RWA", "SLV",
    "TZA", "UGA", "VNM",
];
const COCOA_AND_COTTON: &[&str] = &[
    "BEN", "BFA", "CIV", "CMR", "GHA", "MLI", "NGA", "TCD", "TGO",
];
const GARMENTS: &[&str] = &[
    "BGD", "DOM", "HND", "HTI", "IND", "JOR", "KHM", "LKA", "LSO", "MAR", "MDG", "MUS", "NPL",
    "PAK", "PHL", "SLV", "TUN", "TUR", "VNM",
];
const FISHING: &[&str] = &[
    "CAN", "CHL", "CPV", "DNK", "ESP", "GBR", "GIN", "IRL", "ISL", "JPN", "MAR", "MRT", "NAM",
    "NOR", "PER", "PRT", "SEN", "THA",
];
const WILDLIFE: &[&str] = &[
    "BWA", "KEN", "MOZ", "MWI", "NAM", "TZA", "UGA", "ZAF", "ZMB", "ZWE",
];
const MINEFIELDS: &[&str] = &[
    "AFG", "AGO", "BIH", "ERI", "ETH", "HRV", "KHM", "LAO", "MOZ", "NIC", "SDN", "VNM",
];
const FORMER_UNION: &[&str] = &[
    "ARM", "AZE", "BLR", "EST", "GEO", "KAZ", "KGZ", "LTU", "LVA", "MDA", "TJK", "TKM", "UKR",
    "UZB",
];
const COAL_TOWNS: &[&str] = &["BGR", "CZE", "DEU", "GBR", "POL", "ROU", "RUS", "UKR"];
const NARROW_SEAS: &[&str] = &[
    "DJI", "DNK", "EGY", "IDN", "MYS", "PAN", "SGP", "TUR", "YEM",
];
const DEPOSIT_BANKS: &[&str] = &[
    "AUT", "BHR", "BHS", "CHE", "CYP", "GBR", "LBN", "LUX", "MLT", "MUS", "PAN", "SGP", "URY",
];
const GREAT_DELTAS: &[&str] = &["BGD", "EGY", "IND", "MMR", "NGA", "PAK", "THA", "VNM"];
const FORMER_EMPIRES: &[&str] = &["BEL", "ESP", "FRA", "GBR", "ITA", "NLD", "PRT"];
const RUINS: &[&str] = &[
    "CHN", "EGY", "ETH", "GRC", "GTM", "IND", "IRN", "IRQ", "KHM", "MEX", "MLI", "PER", "SYR",
    "TUR",
];
const HERDS: &[&str] = &[
    "ARG", "AUS", "BRA", "BWA", "DEU", "DNK", "FRA", "GBR", "IRL", "NLD", "NZL", "POL", "PRY",
    "URY",
];
const GRASSLAND: &[&str] = &["KAZ", "KGZ", "MNG", "TKM"];
/// Dry country where families move with their animals.
const HERDERS: &[&str] = &[
    "DJI", "ERI", "ETH", "KEN", "MLI", "MRT", "NER", "SDN", "SOM", "TCD", "UGA",
];
/// Countries without a coast whose trade passes through a neighbour's port.
const NO_PORT: &[&str] = &[
    "AFG", "ARM", "BDI", "BFA", "BOL", "BTN", "CAF", "ETH", "KGZ", "LAO", "LSO", "MKD", "MLI",
    "MNG", "MWI", "NER", "NPL", "PRY", "RWA", "SWZ", "TCD", "TJK", "UGA", "UZB", "ZMB", "ZWE",
];
const PILGRIM_ROUTES: &[&str] = &["DZA", "IDN", "MAR", "MYS", "TUN", "TUR"];

pub(super) static CHAINS: &[Chain] = &[
    // ---- Sea and weather ----------------------------------------------------------
    chain("place_shore", "The Eroding Coast", System(ANY), &[Among(LOW_ISLANDS)], &[
        step("wells", "Salt in the Village Wells", "waves",
            "High tides have reached the main road, and wells in two villages taste of salt. A school stands ten metres from the beach. The villagers ask whether the state will protect the shore or help them to move.",
            &[
                choose("Build a sea wall", "Protect the road, the school and the wells at a high cost.")
                    .pay(0, 18).does(&[Now(Approval, 3), Legit(3), Mood(Of::Labour, 3)]).mark("place_wall").then("land", 260, 520),
                choose("Plant mangroves and reefs", "Restore natural protection, which needs several years to grow.")
                    .pay(4, 5).odds(60, Desk, &[], &[Legit(5), Mood(Of::Civic, 6)], &[Legit(-3), Now(Cash, -3)]).then("land", 260, 520),
                choose("Move the school first", "Protect the children and leave the villages for later.")
                    .does(&[Now(Administration, 1), Now(Approval, -2)]).then("land", 260, 520),
            ]),
        step("land", "Two Villages Ask to Move", "house",
            "Families from two villages want to settle on higher ground. The land there belongs to another community, whose elders fear that they will lose their gardens.",
            &[
                choose("Buy the land for the villages", "Pay the present owners and mark the new plots with both communities.")
                    .pay(0, 14).does(&[Legit(6), People(Folk::Farmers, 6), Unrest(-2)]),
                choose("Let the elders negotiate", "Offer a mediator and accept whatever both sides agree.")
                    .odds(55, Home, &[(Did("place_wall"), 10, "the sea wall has reduced the pressure")], &[Legit(6), People(Folk::Farmers, 4)], &[Unrest(5), Legit(-3)]),
                choose("Ask larger countries to pay", "Bring the case before international donors and wait for an answer.")
                    .odds(45, Abroad, &[], &[Now(Prestige, 4), Now(Cash, 14)], &[Now(Approval, -3), Now(Prestige, -1)]),
            ]),
    ]).again(9),
    chain("place_storm", "The Storm Season", System(ANY), &[Among(STORM_COASTS)], &[
        step("landfall", "A Severe Storm Approaches", "warning",
            "The weather service expects a severe tropical storm to reach the coast in two days. Half a million people live in its path, many of them in light wooden houses.",
            &[
                choose("Order an evacuation", "Move people from the coast in buses and army lorries.")
                    .pay(4, 6).does(&[Legit(6), Now(Approval, 3)]).mark("place_moved").then("roofs", 60, 150),
                choose("Open schools as shelters", "Let families decide for themselves whether to leave.")
                    .odds(55, Desk, &[], &[Now(Approval, 3), Legit(2)], &[Now(Approval, -4), Legit(-4)]).then("roofs", 60, 150),
                choose("Issue a warning by radio", "Tell people about the storm and keep the services at their posts.")
                    .does(&[Now(Approval, -3), Legit(-3)]).then("roofs", 60, 150),
            ]),
        step("roofs", "Rebuilding after the Storm", "house",
            "The storm has destroyed forty thousand roofs and flattened the plantations. Building materials are short, and prices in the coastal towns have doubled.",
            &[
                choose("Build to a safer standard", "Pay part of the cost of every house that can withstand the next storm.")
                    .pay(0, 18).does(&[Legit(5), People(Folk::Precarious, 7), For(Income, 3, 1800)]),
                choose("Give every family materials", "Hand out timber and metal sheets for quick repairs.")
                    .pay(0, 8).does(&[Now(Approval, 4), People(Folk::Precarious, 4)]),
                choose("Fix the price of materials", "Protect buyers, while some traders withdraw their goods.")
                    .odds(48, Desk, &[], &[Now(Approval, 3), Mood(Of::Business, -3)], &[Now(Approval, -3), Mood(Of::Business, -5)]),
            ]).echo(&[(Did("place_moved"), "Hardly anybody died, because the coast had been evacuated in time.")]),
    ]).again(9),
    chain("place_tremor", "Houses That Do Not Stand", System(ANY), &[Among(SHAKEN), Over(G::Towns, 20)], &[
        step("report", "Unsafe Buildings in the Capital", "buildings",
            "Engineers have tested apartment blocks in the capital. One in five would collapse in a strong earthquake, because builders saved steel and inspectors signed false papers.",
            &[
                choose("Strengthen schools and hospitals", "Begin with public buildings and publish the list of dangerous blocks.")
                    .pay(4, 14).does(&[Legit(6), Mood(Of::Professionals, 4)]).mark("place_steel").then("shock", 300, 700),
                choose("Prosecute the inspectors", "Investigate the false papers and the builders who paid for them.")
                    .odds(52, Desk, &[], &[Legit(6), Now(Administration, 2)], &[Legit(-3), Mood(Of::Business, -5)]).then("shock", 300, 700),
                choose("Keep the report confidential", "Avoid alarm among residents and a fall in property prices.")
                    .does(&[Mood(Of::Business, 3), Legit(-3)]).then("shock", 300, 700),
            ]),
        step("shock", "An Earthquake Tests the Buildings", "warning",
            "An earthquake has shaken the capital during the night. Hundreds of buildings are damaged. Residents sleep in parks and refuse to go home before their houses have been inspected.",
            &[
                choose("Inspect every building", "Bring engineers from all provinces and house the residents until they finish.")
                    .pay(0, 12).odds(62, Desk, &[(Did("place_steel"), 20, "the schools and hospitals were strengthened")], &[Legit(7), Now(Approval, 4)], &[Legit(-4), Now(Approval, -3)]),
                choose("Accept foreign teams", "Admit engineers and rescue workers from other countries.")
                    .pay(4, 0).does(&[With("all", 2), Now(Approval, 2), Now(Prestige, -2)]),
                choose("Ask residents to return", "Say that most buildings are safe and reopen the offices.")
                    .does(&[Now(Approval, -4), Legit(-3), Now(Administration, 1)]),
            ]),
    ]).again(12),
    chain("place_fire", "The Dry Summer", System(ANY), &[Among(DRY_SUMMERS)], &[
        step("smoke", "Forest Fires near the Coast", "fire",
            "Forest fires are burning in eleven places after three months without rain. Hotels near the coast have been evacuated. The fire service says that some of the fires were started on land where building is forbidden.",
            &[
                choose("Hire aircraft and crews", "Bring more firefighters and water bombers at any price.")
                    .pay(0, 9).does(&[Now(Approval, 4), Legit(2)]).then("plots", 120, 300),
                choose("Send soldiers to the forests", "Use the army to dig firebreaks and guard villages.")
                    .odds(60, Force, &[], &[Now(Approval, 4), Mood(Of::Security, 4)], &[Now(Approval, -4), Mood(Of::Security, -4)]).then("plots", 120, 300),
                choose("Protect only the towns", "Let the remote forests burn and keep the crews near houses.")
                    .does(&[Now(FoodCapacity, -1), Mood(Of::Farmers, -5)]).then("plots", 120, 300),
            ]),
        step("plots", "Building on Burnt Land", "house",
            "Developers have applied for permits to build on land that burned last summer. The local mayors support them because construction would bring work.",
            &[
                choose("Ban building for thirty years", "Protect burnt land by law and replant the forest.")
                    .pay(6, 3).does(&[Mood(Of::Civic, 8), Legit(4), Mood(Of::Business, -6)]),
                choose("Decide case by case", "Let a commission examine who owned the land before the fire.")
                    .odds(50, Desk, &[], &[Legit(4), For(Income, 2, 900)], &[Legit(-4), Mood(Of::Civic, -5)]),
                choose("Grant the permits", "Accept hotels and jobs in place of the forest.")
                    .does(&[For(Income, 5, 1200), Mood(Of::Civic, -8), Legit(-3)]),
            ]),
    ]).again(10),
    chain("place_nets", "The Fishing Grounds", System(ANY), &[Among(FISHING)], &[
        step("catch", "The Catch Is Shrinking", "boat",
            "Fishing boats return with half the catch of ten years ago, and most of the fish are young. Scientists ask for a closed season. The harbour towns fear that they will not survive one.",
            &[
                choose("Close the grounds for a season", "Pay the crews to stay in harbour while the stocks recover.")
                    .pay(4, 9).does(&[Mood(Of::Professionals, 5), Legit(2), People(Folk::Workers, -4)]).mark("place_closed").then("fleet", 300, 600),
                choose("Give every boat a quota", "Limit the catch and check it at the quay.")
                    .odds(55, Desk, &[], &[Now(FoodCapacity, 2), Legit(3)], &[Legit(-3), Mood(Of::Farmers, -4)]).then("fleet", 300, 600),
                choose("Leave the crews to decide", "Avoid a conflict with the harbour towns this year.")
                    .does(&[Now(Approval, 1), Now(FoodCapacity, -2)]).then("fleet", 300, 600),
            ]),
        step("fleet", "Foreign Trawlers in Your Waters", "anchor",
            "Large foreign trawlers are fishing at the edge of your waters and sometimes inside them. One of them has cut the nets of a local boat and sailed away.",
            &[
                choose("Send the coast guard", "Arrest ships that cross the line and bring them into port.")
                    .odds(56, Force, &[], &[Now(Approval, 4), Now(FoodCapacity, 1)], &[Now(Tension, 2), Now(Prestige, -3)]),
                choose("Sell fishing licences", "Allow a fixed number of foreign ships in return for a yearly fee.")
                    .does(&[For(Income, 4, 1100), People(Folk::Workers, -5), Mood(Of::Farmers, -3)]),
                choose("Negotiate a shared limit", "Agree on one limit for all fleets in the area.")
                    .pay(8, 0).odds(54, Abroad, &[(Did("place_closed"), 12, "your own fleet accepted a closed season first")], &[Now(FoodCapacity, 3), With("all", 1)], &[Now(Prestige, -2)]),
            ]),
    ]).again(10),
    chain("place_straits", "The Narrow Passage", System(ANY), &[Among(NARROW_SEAS)], &[
        step("tanker", "A Tanker Runs Aground", "anchor",
            "A loaded tanker has run aground in the shipping lane. Two hundred ships are waiting to pass, and oil is drifting towards the fishing villages.",
            &[
                choose("Clear the lane first", "Tow the ship away and let traffic pass before the coast is cleaned.")
                    .does(&[For(Income, 3, 600), Mood(Of::Business, 4), Mood(Of::Farmers, -6), Legit(-3)]).then("pilots", 150, 360),
                choose("Stop the oil first", "Close the lane until the leak has been sealed.")
                    .pay(0, 8).does(&[Legit(5), Mood(Of::Farmers, 5), With("all", -1)]).mark("place_boom").then("pilots", 150, 360),
                choose("Ask maritime nations for help", "Request salvage tugs from the countries whose ships are waiting.")
                    .odds(62, Abroad, &[], &[Now(Prestige, 3), Legit(3)], &[Now(Prestige, -3), Now(Approval, -3)]).then("pilots", 150, 360),
            ]),
        step("pilots", "Rules for the Passage", "compass",
            "Harbour masters propose that every large ship take a local pilot and pay for him. Shipping companies call it a hidden toll and threaten to complain abroad.",
            &[
                choose("Make pilots compulsory", "Improve safety and collect a fee from every large ship.")
                    .odds(56, Abroad, &[(Did("place_boom"), 12, "the last accident was handled well")], &[For(Income, 6, 1500), Legit(2)], &[With("all", -2), Now(Prestige, -3)]),
                choose("Offer pilots at no charge", "Pay for them from the budget to prevent another accident.")
                    .pay(0, 5).does(&[Now(Prestige, 3), With("all", 1), Mood(Of::Labour, 3)]),
                choose("Keep the present rules", "Leave the decision to the captains and accept the risk.")
                    .does(&[Mood(Of::Business, 2), Mood(Of::Civic, -3)]),
            ]),
    ]).again(11),
    // ---- Land and water ---------------------------------------------------------------
    chain("place_sahel", "The Edge of the Desert", System(ANY), &[Among(SAHEL), Under(G::Wealth, 4_000)], &[
        step("sand", "Sand Covers the Fields", "grains",
            "Sand has covered fields in the northern districts for the third year. Villagers have cut the last trees for firewood, and the young men have left for the cities.",
            &[
                choose("Plant a belt of trees", "Pay villages to plant and guard young trees for five years.")
                    .pay(3, 8).odds(58, Desk, &[], &[Now(FoodCapacity, 3), People(Folk::Farmers, 6)], &[Now(Cash, -4), Legit(-3)]).mark("place_trees").then("locusts", 260, 560),
                choose("Subsidise bottled gas", "Give families a fuel that spares the remaining trees.")
                    .pay(0, 7).does(&[Now(Approval, 3), Mood(Of::Farmers, 4)]).then("locusts", 260, 560),
                choose("Send food to the districts", "Relieve hunger this year without changing its cause.")
                    .does(&[Now(FoodCapacity, -1), Legit(1)]).then("locusts", 260, 560),
            ]),
        step("locusts", "Locusts in the North", "warning",
            "Swarms of locusts have crossed the northern border. They can eat the harvest of a district in one afternoon. The crop protection service has three vehicles and one aircraft.",
            &[
                choose("Spray the breeding grounds", "Rent aircraft and chemicals at once and warn the herders.")
                    .pay(0, 7).odds(66, Desk, &[(Did("place_trees"), 8, "the villages of the tree belt report every swarm")], &[Now(FoodCapacity, 2), Legit(4)], &[Now(FoodCapacity, -3), Mood(Of::Farmers, -4)]),
                choose("Act with the neighbours", "Share aircraft and reports with the governments across the border.")
                    .pay(6, 0).does(&[With("all", 1), Now(FoodCapacity, 1), Now(Prestige, 2)]),
                choose("Compensate the farmers later", "Wait for the damage and promise seed for the next season.")
                    .does(&[Now(FoodCapacity, -3), Mood(Of::Farmers, -5)]),
            ]),
    ]).again(9),
    chain("place_herds", "The Livestock Trade", System(ANY), &[Among(HERDERS)], &[
        step("ban", "Live Animals Are Turned Away", "boat",
            "Countries across the sea have stopped buying live animals after an outbreak of fever. Ships with sheep and cattle have been sent back. Herders cannot pay for grain, and the price of an animal has fallen by half.",
            &[
                choose("Open veterinary stations", "Test and mark every animal so that the buyers return.")
                    .pay(3, 7).odds(62, Desk, &[], &[For(Income, 6, 1500), People(Folk::Farmers, 6)], &[Now(Prestige, -2), Mood(Of::Farmers, -3)]).mark("place_stamp").then("school", 240, 500),
                choose("Buy animals for the public stores", "Keep the price from falling further until trade resumes.")
                    .pay(0, 8).does(&[People(Folk::Farmers, 7), Now(FoodCapacity, 1)]).then("school", 240, 500),
                choose("Wait for the ban to end", "Leave the herders to sell across the land border.")
                    .does(&[People(Folk::Farmers, -7), Unrest(2)]).then("school", 240, 500),
            ]),
        step("school", "Schools for Families on the Move", "book",
            "Children of herding families attend school for three months a year at most. Teachers propose schools that travel with the camps. The ministry would rather see the families settle near a town.",
            &[
                choose("Send teachers with the camps", "Pay teachers who are willing to live in tents.")
                    .pay(0, 5).does(&[Legit(4), People(Folk::Minorities, 7)]),
                choose("Build boarding schools", "House the children in towns while their parents move on.")
                    .pay(0, 8).odds(55, Desk, &[(Did("place_stamp"), 12, "herders know your veterinary officers")], &[Legit(4), Science(15), People(Folk::Minorities, 4)], &[People(Folk::Minorities, -5), Now(Cash, -2)]),
                choose("Encourage families to settle", "Offer plots near towns and close the distant pastures.")
                    .does(&[Now(Administration, 1), People(Folk::Minorities, -6)]),
            ]),
    ]).again(10),
    chain("place_transit", "The Neighbour's Port", System(ANY), &[Among(NO_PORT)], &[
        step("queue", "Lorries Wait at the Border", "path",
            "Four hundred lorries are waiting at the border because the neighbouring country has changed its customs rules. Fuel and medicines come in on that road. Traders say that a small payment to the officers would shorten the wait.",
            &[
                choose("Negotiate a transit treaty", "Seek fixed fees and sealed lorries that nobody opens on the way.")
                    .pay(9, 0).odds(54, Abroad, &[], &[For(Income, 6, 1500), Now(Prestige, 3)], &[Now(Approval, -2), Now(Prestige, -2)]).mark("place_treaty").then("rail", 260, 540),
                choose("Open a second road", "Improve the longer route through another country.")
                    .pay(0, 13).does(&[For(Income, 4, 1800), Now(FoodCapacity, 1)]).then("rail", 260, 540),
                choose("Leave it to the traders", "Accept that they pay the officers and pass on the cost.")
                    .does(&[Now(Approval, -3), Mood(Of::Business, -3), Legit(-2)]).then("rail", 260, 540),
            ]),
        step("rail", "A Share in a Foreign Harbour", "anchor",
            "The port authority of a coastal country offers a long lease on a quay with its own warehouse. Your exporters support it. The finance ministry warns that a new government there could cancel the lease.",
            &[
                choose("Lease the quay", "Pay now for storage and berths that belong to your own trade.")
                    .pay(0, 16).odds(62, Abroad, &[(Did("place_treaty"), 14, "the transit treaty protects the lease")], &[For(Income, 9, 2200), Mood(Of::Business, 6)], &[Now(Prestige, -3), Mood(Of::Business, -4)]),
                choose("Share the lease with neighbours", "Divide the cost and the space with other countries that have no coast.")
                    .pay(7, 6).does(&[For(Income, 4, 1800), With("all", 1)]),
                choose("Invest in air freight instead", "Fly out only what is light and valuable.")
                    .pay(0, 5).does(&[For(Income, 2, 1500), Mood(Of::Farmers, -2)]),
                choose("Decline the offer", "Keep the money and use the port as before.")
                    .does(&[Mood(Of::Business, -4)]),
            ]),
    ]).again(11),
    chain("place_glacier", "Water from the Mountains", System(ANY), &[Among(HIGH_VALLEYS)], &[
        step("lake", "A Lake above the Valley", "mountains",
            "A lake has formed behind loose rock at the foot of a glacier. Twelve villages lie below it. Geologists cannot say whether the rock will hold for ten years or for ten days.",
            &[
                choose("Drain the lake slowly", "Cut a channel through the rock, which is dangerous and expensive work.")
                    .pay(0, 9).odds(66, Desk, &[], &[Legit(6), Now(EnergyCapacity, 2)], &[Legit(-5), Now(Approval, -4)]).then("power", 260, 560),
                choose("Install sirens", "Warn the villages in time and practise the way to safety.")
                    .pay(3, 2).does(&[Legit(3), Now(Administration, 1)]).mark("place_sirens").then("power", 260, 560),
                choose("Ask for another survey", "Wait for a clearer answer and leave the villages where they are.")
                    .does(&[Legit(-3), Mood(Of::Farmers, -4)]).then("power", 260, 560),
            ]),
        step("power", "Selling Water Power Abroad", "lightning",
            "A foreign company offers to build a power station in the upper valley and to buy most of its electricity. The valley would lose its best pasture and gain a road.",
            &[
                choose("Sign the contract", "Accept the investment and sell electricity for twenty years.")
                    .does(&[For(Income, 8, 1800), Now(EnergyCapacity, 1), Mood(Of::Farmers, -9), Mood(Of::Civic, -6)]),
                choose("Demand half of the electricity", "Accept the project only if the country can use half of its output.")
                    .odds(50, Abroad, &[(Did("place_sirens"), 8, "the valley trusts your engineers")], &[Now(EnergyCapacity, 4), For(Income, 4, 1500)], &[Now(Prestige, -2)]),
                choose("Build small stations instead", "Give each valley its own turbine at public expense.")
                    .pay(0, 14).does(&[Now(EnergyCapacity, 3), People(Folk::Farmers, 7), Legit(3)]),
            ]),
    ]).again(12),
    chain("place_forest", "The Logging Concession", System(ANY), &[Among(RAINFOREST), Under(G::Wealth, 12_000)], &[
        step("saws", "Chainsaws in the Reserve", "tractor",
            "A timber company is cutting trees inside a forest reserve. It holds a permit signed by a deputy minister. The people who live in the forest have blocked the road with logs.",
            &[
                choose("Cancel the permit", "Stop the work and investigate how the permit was issued.")
                    .pay(5, 0).does(&[Legit(5), People(Folk::Minorities, 7), Mood(Of::Business, -6)]).mark("place_reserve").then("carbon", 260, 560),
                choose("Move the company elsewhere", "Offer another area and pay the forest people for the damage.")
                    .pay(0, 4).does(&[Legit(2), For(Income, 3, 900), Mood(Of::Civic, -3)]).then("carbon", 260, 560),
                choose("Clear the road", "Let the company continue under police protection.")
                    .does(&[For(Income, 5, 900), People(Folk::Minorities, -9), Unrest(4), Legit(-4)]).then("carbon", 260, 560),
            ]),
        step("carbon", "Payment for Standing Trees", "globe",
            "A group of foreign governments offers a yearly payment for every district that keeps its forest. Their inspectors would count the trees from the air and publish the results.",
            &[
                choose("Accept the inspectors", "Take the money and let foreigners check the forest every year.")
                    .odds(60, Desk, &[(Did("place_reserve"), 15, "the reserve has been defended before")], &[For(Income, 7, 1500), Now(Prestige, 4)], &[Now(Prestige, -4), Legit(-3)]),
                choose("Negotiate a national fund", "Receive the money only if your own ministry decides how it is spent.")
                    .pay(9, 0).does(&[For(Income, 4, 1500), Legit(2)]),
                choose("Refuse the offer", "Keep the right to use the forest as the country needs.")
                    .does(&[Mood(Of::Farmers, 4), Mood(Of::Business, 3), Now(Prestige, -2)]),
            ]),
    ]).again(12),
    chain("place_delta", "The Great Delta", System(ANY), &[Among(GREAT_DELTAS)], &[
        step("salt", "Salt Water in the Rice Fields", "drop",
            "The river brings less water every dry season, and the sea is moving into the delta. Rice has failed in the lower districts. Upstream, new dams and pumps take their share first.",
            &[
                choose("Negotiate with those upstream", "Seek a written minimum flow for the dry season.")
                    .pay(9, 0).odds(48, Abroad, &[], &[Now(FoodCapacity, 4), Now(Prestige, 3)], &[Now(Prestige, -2), Mood(Of::Farmers, -3)]).then("shrimp", 260, 520),
                choose("Build gates against the tide", "Close the river mouths when the water is low.")
                    .pay(0, 15).does(&[Now(FoodCapacity, 3), Mood(Of::Farmers, 5)]).mark("place_gates").then("shrimp", 260, 520),
                choose("Advise farmers to change crops", "Distribute leaflets and seed for plants that tolerate salt.")
                    .does(&[Now(FoodCapacity, -1), Now(Administration, 1)]).then("shrimp", 260, 520),
            ]),
        step("shrimp", "Shrimp Ponds or Rice", "boat",
            "Investors rent rice land and turn it into shrimp ponds for export. The ponds earn five times as much as rice, but they employ few people and make neighbouring fields salty.",
            &[
                choose("Set zones for ponds and rice", "Separate the two and pay officers to check the border.")
                    .pay(3, 5).odds(58, Desk, &[(Did("place_gates"), 12, "the gates keep salt out of the rice zone")], &[For(Income, 5, 1400), Now(FoodCapacity, 2)], &[Legit(-3), Mood(Of::Farmers, -4)]),
                choose("Encourage the export", "Let owners decide and tax the companies that buy the shrimp.")
                    .does(&[For(Income, 8, 1400), Now(FoodCapacity, -3), People(Folk::Farmers, -7)]),
                choose("Forbid new ponds", "Protect rice for the home market and accept lower exports.")
                    .does(&[Now(FoodCapacity, 2), People(Folk::Farmers, 4), Mood(Of::Business, -6)]),
            ]),
    ]).again(11),
    chain("place_steppe", "The Hard Winter", System(ANY), &[Among(GRASSLAND)], &[
        step("ice", "Herds Die on the Pastures", "jeep",
            "Ice covers the pastures, and the animals cannot reach the grass. A third of the herds may die before spring. Many families own nothing else.",
            &[
                choose("Fly in fodder", "Use army aircraft to reach the most distant camps.")
                    .pay(0, 8).does(&[People(Folk::Farmers, 8), Legit(4), Now(Readiness, -2)]).mark("place_fodder").then("camps", 200, 420),
                choose("Buy the weak animals", "Pay a fixed price now and store the meat.")
                    .pay(0, 5).does(&[Now(FoodCapacity, 1), People(Folk::Farmers, 4)]).then("camps", 200, 420),
                choose("Wait for the thaw", "Trust the experience of the herders and save the money.")
                    .does(&[Now(FoodCapacity, -3), People(Folk::Farmers, -7)]).then("camps", 200, 420),
            ]),
        step("camps", "Tents around the Capital", "house",
            "Thousands of families without herds have put up tents around the capital. They have no water supply and burn coal and tyres against the cold.",
            &[
                choose("Connect the tent districts", "Lay pipes and power lines and accept that the families will stay.")
                    .pay(0, 14).does(&[People(Folk::Precarious, 9), Legit(4), Now(EnergyCapacity, -1)]),
                choose("Lend families new animals", "Help them to return and let them repay with young animals.")
                    .pay(0, 7).odds(58, Desk, &[(Did("place_fodder"), 10, "many herds survived the winter")], &[Now(FoodCapacity, 3), People(Folk::Farmers, 6)], &[Now(Cash, -4)]),
                choose("Require permits for the capital", "Turn back families that have no work or relatives in the city.")
                    .does(&[People(Folk::Precarious, -8), Unrest(4), Now(Administration, 1)]),
            ]),
    ]).again(10),
    chain("place_north", "The Far North", System(ANY), &[Among(FAR_NORTH)], &[
        step("herders", "Reindeer and a Mine", "mountains",
            "A mining company has found ore on winter pastures in the north. The herders who use the land say that the noise and the road would end their work. The nearest town has lost its last factory.",
            &[
                choose("Give the herders a veto", "Allow the mine only with the agreement of those who use the land.")
                    .pay(5, 0).does(&[People(Folk::Minorities, 9), Mood(Of::Civic, 4), Mood(Of::Business, -5)]).mark("place_veto").then("thaw", 300, 600),
                choose("Permit a smaller mine", "Protect the main pastures and close the road in winter.")
                    .odds(56, Desk, &[], &[For(Income, 5, 1500), Legit(3)], &[Legit(-3), People(Folk::Minorities, -5)]).then("thaw", 300, 600),
                choose("Permit the whole project", "Give the town its jobs and offer the herders money.")
                    .does(&[For(Income, 7, 1500), People(Folk::Minorities, -9), Mood(Of::Labour, 5), Mood(Of::Civic, -6)]).then("thaw", 300, 600),
            ]),
        step("thaw", "The Last School in the District", "book",
            "The last school in a northern district has nine pupils. Closing it would save money and send the children on a journey of ninety minutes each way. Their parents say that they would move south.",
            &[
                choose("Keep the school open", "Pay for two teachers and offer the building to the whole village.")
                    .pay(0, 4).does(&[Legit(4), People(Folk::Farmers, 5)]),
                choose("Teach through the network", "Send lessons over the computer and visit once a week.")
                    .odds(55, Desk, &[(Did("place_veto"), 8, "northern communities trust your promises")], &[Science(25), Legit(3)], &[Mood(Of::Professionals, -5), Legit(-2)]),
                choose("Close it and run a bus", "Treat the district by the same rule as every other.")
                    .does(&[Now(Administration, 1), People(Folk::Farmers, -5)]),
            ]),
    ]).again(12),
    // ---- What the land sells --------------------------------------------------------------
    chain("place_coffee", "The Coffee Price", System(ANY), &[Among(COFFEE)], &[
        step("sacks", "Coffee Sells below Its Cost", "package",
            "The world price of coffee has fallen below what it costs to pick it. Growers leave the ripe fruit on the bushes. Their children have stopped going to school because the fees are not paid.",
            &[
                choose("Guarantee a minimum price", "Buy the harvest above the market price and store it.")
                    .pay(0, 14).does(&[People(Folk::Farmers, 9), Mood(Of::Farmers, 7)]).mark("place_price").then("label", 240, 500),
                choose("Agree limits with other growers", "Hold back exports together until the price rises.")
                    .pay(7, 0).odds(42, Abroad, &[], &[For(Income, 6, 1100), Now(Prestige, 3)], &[For(Income, -2, 500), Now(Prestige, -2)]).then("label", 240, 500),
                choose("Let weak farms close", "Leave the price to the market and accept that people will leave.")
                    .does(&[People(Folk::Farmers, -8), Mood(Of::Business, 3)]).then("label", 240, 500),
            ]),
        step("label", "A Mark of Origin for Coffee", "star",
            "Buyers abroad pay twice as much for coffee from a named valley if somebody can prove where it was grown. Growers ask for a mark that only they may use.",
            &[
                choose("Create the mark", "Register farms, test every sack and protect the name abroad.")
                    .pay(3, 4).odds(60, Desk, &[(Did("place_price"), 10, "growers survived the bad years")], &[For(Income, 6, 1800), People(Folk::Farmers, 5)], &[Now(Cash, -4), Mood(Of::Farmers, -3)]),
                choose("Let the exporters do it", "Allow trading houses to set and check the standard.")
                    .does(&[For(Income, 4, 1200), Mood(Of::Business, 4), People(Folk::Farmers, -6)]),
                choose("Help growers to plant other crops", "Offer seedlings of fruit and nuts to those who want to change.")
                    .pay(0, 6).does(&[Now(FoodCapacity, 2), People(Folk::Farmers, 4)]),
            ]),
    ]).again(9),
    chain("place_gin", "Cocoa and Cotton", System(ANY), &[Among(COCOA_AND_COTTON)], &[
        step("board", "The Marketing Board Owes Farmers", "coins",
            "The state marketing board bought last season's crop on credit and has not paid the farmers. Its own report shows new cars and a debt that nobody can explain.",
            &[
                choose("Pay the farmers now", "Use public money and demand the sum back from the board.")
                    .pay(0, 11).does(&[Mood(Of::Farmers, 9), Legit(4)]).mark("place_paid").then("children", 240, 480),
                choose("Dissolve the board", "Let private traders buy the crop directly from the villages.")
                    .odds(50, Desk, &[], &[For(Income, 6, 1400), Legit(4)], &[People(Folk::Farmers, -6), Legit(-3)]).then("children", 240, 480),
                choose("Appoint a new director", "Change the management and promise payment after the next harvest.")
                    .does(&[Mood(Of::Farmers, -6), Loyal(2)]).then("children", 240, 480),
            ]),
        step("children", "Children on the Plantations", "book",
            "A foreign television report shows children who carry heavy loads on your plantations. Large buyers say that they will look for other suppliers unless something changes.",
            &[
                choose("Open schools in the plantations", "Give families a school and a meal in place of the child's wage.")
                    .pay(0, 10).does(&[Legit(6), Now(Prestige, 3), People(Folk::Farmers, 4)]),
                choose("Inspect the plantations", "Fine owners who employ children and publish their names.")
                    .odds(54, Desk, &[(Did("place_paid"), 12, "farmers have been paid and can hire adults")], &[Now(Prestige, 4), Legit(3)], &[Now(Prestige, -4), Mood(Of::Farmers, -5)]),
                choose("Dispute the report", "Invite the buyers to plantations that you have chosen.")
                    .does(&[Now(Prestige, -3), Mood(Of::Farmers, 3)]),
            ]),
    ]).again(10),
    chain("place_looms", "The Garment Factories", System(ANY), &[Among(GARMENTS), Under(G::Wealth, 9_000)], &[
        step("doors", "A Fire behind Locked Doors", "fire",
            "Thirty women have died in a garment factory because the exits were locked. The factory sews shirts for well-known shops abroad. Workers from other factories are marching to the ministry.",
            &[
                choose("Inspect every factory", "Close buildings without safe exits, although some orders will be lost.")
                    .pay(3, 5).does(&[Mood(Of::Labour, 8), Legit(5), Mood(Of::Business, -5)]).mark("place_exits").then("orders", 180, 400),
                choose("Make the buyers pay", "Ask foreign shops to pay for repairs in the factories they use.")
                    .odds(46, Abroad, &[], &[Mood(Of::Labour, 6), Now(Prestige, 3)], &[For(Income, -3, 700), Mood(Of::Business, -3)]).then("orders", 180, 400),
                choose("Arrest the factory owner", "Punish one owner and leave the rules as they are.")
                    .does(&[Now(Approval, 1), Mood(Of::Labour, -3)]).then("orders", 180, 400),
            ]),
        step("orders", "The Orders Move Away", "package",
            "A large buyer has moved its orders to a country with lower wages. Six factories may close within weeks. The owners ask for lower taxes, and the unions ask for a higher minimum wage.",
            &[
                choose("Raise the minimum wage", "Accept fewer factories and better pay in those that remain.")
                    .does(&[People(Folk::Workers, 9), Mood(Of::Labour, 5), Mood(Of::Business, -9), For(Income, -3, 900)]),
                choose("Lower taxes on exports", "Keep the orders in the country at the expense of the budget.")
                    .does(&[For(Income, -4, 900), Mood(Of::Business, 7), People(Folk::Workers, 2)]),
                choose("Support a national brand", "Help factories to design and sell their own clothes.")
                    .pay(4, 8).odds(48, Desk, &[(Did("place_exits"), 14, "buyers trust the safety of your factories")], &[Plant(Good::Consumer, 1), For(Income, 4, 1500)], &[Now(Cash, -5)]),
            ]),
    ]).again(9),
    chain("place_pit", "The Coal Towns", System(ANY), &[Among(COAL_TOWNS)], &[
        step("seam", "The Deepest Mine Loses Money", "factory",
            "The deepest coal mine in the country loses money on every tonne. Four thousand people work there, and the town has no other large employer. Imported coal costs half as much.",
            &[
                choose("Close it over five years", "Retrain the miners and pay early pensions to the oldest.")
                    .pay(0, 12).does(&[Legit(3), Mood(Of::Labour, -3), For(Income, 4, 1800)]).mark("place_closing").then("heaps", 300, 620),
                choose("Merge it with a healthy mine", "Spread the loss and keep both towns at work for now.")
                    .odds(45, Desk, &[], &[Mood(Of::Labour, 6), Legit(2)], &[For(Income, -4, 900), Mood(Of::Business, -4)]).then("heaps", 300, 620),
                choose("Keep it open", "Pay the loss from the budget and avoid a strike.")
                    .does(&[For(Income, -5, 1500), Mood(Of::Labour, 7)]).then("heaps", 300, 620),
            ]),
        step("heaps", "What to Do with the Old Mines", "map",
            "Abandoned shafts are filling with water, and the ground is sinking under several streets. A museum association would like the winding tower. The mayor would like a business park.",
            &[
                choose("Secure the shafts first", "Pump the water, repair the streets and compensate the owners.")
                    .pay(0, 10).does(&[Legit(5), People(Folk::Workers, 4)]),
                choose("Clear a business park", "Offer cheap land and tax relief to new employers.")
                    .pay(0, 6).odds(52, Desk, &[(Did("place_closing"), 12, "former miners have been retrained")], &[For(Income, 6, 1600), People(Folk::Workers, 6)], &[Now(Cash, -5), Legit(-2)]),
                choose("Give the tower to the museum", "Preserve the memory of the mine and leave the rest to the town.")
                    .does(&[Mood(Of::Labour, 3), Now(Approval, -1)]),
            ]),
    ]).again(12),
    chain("place_ledger", "The Discreet Banks", System(ANY), &[Among(DEPOSIT_BANKS)], &[
        step("account", "A Dictator's Account", "vault",
            "A newspaper abroad reports that one of your banks holds two hundred million for the family of a fallen ruler. His country asks for the money. The bank refers to its duty of silence.",
            &[
                choose("Freeze the account", "Hold the money until a court has decided who owns it.")
                    .pay(3, 0).does(&[Now(Prestige, 5), Mood(Of::Business, -5)]).mark("place_frozen").then("list", 260, 540),
                choose("Ask the bank to settle it", "Urge the directors to reach an agreement in private.")
                    .odds(50, Circle, &[], &[Now(Prestige, 2), Mood(Of::Business, 3)], &[Now(Prestige, -4), Legit(-3)]).then("list", 260, 540),
                choose("Defend bank secrecy", "Protect the rule that attracts foreign deposits.")
                    .does(&[For(Income, 3, 700), Now(Prestige, -5), With("all", -1)]).then("list", 260, 540),
            ]),
        step("list", "Neighbours Ask for Names", "search",
            "Several governments want the names of their citizens who keep undeclared money in your banks. They threaten to put a tax on payments to your country.",
            &[
                choose("Exchange the names", "Give up secrecy step by step and keep access to foreign markets.")
                    .does(&[With("all", 3), Now(Prestige, 3), For(Income, -7, 1500), Mood(Of::Business, -7)]),
                choose("Collect the tax yourselves", "Deduct a tax from foreign accounts and pass it on without names.")
                    .pay(8, 0).odds(54, Abroad, &[(Did("place_frozen"), 10, "you have dealt openly with stolen money before")], &[With("all", 1), For(Income, 2, 1200)], &[With("all", -2), Now(Prestige, -2)]),
                choose("Refuse the request", "Protect the accounts and prepare for sanctions on banks.")
                    .does(&[Mood(Of::Business, 5), With("all", -3), Now(Prestige, -3)]),
            ]),
    ]).again(12),
    chain("place_herd", "Disease on the Farms", System(ANY), &[Among(HERDS)], &[
        step("vet", "A Sick Animal at the Market", "tractor",
            "A veterinary surgeon has found a contagious disease at a cattle market. Animals from sixty farms were sold there this week. Other countries will stop imports when they hear of it.",
            &[
                choose("Report it and close the markets", "Stop all transport of animals and compensate the farms.")
                    .pay(0, 10).does(&[Now(Prestige, 2), Legit(4), Mood(Of::Farmers, -3)]).mark("place_reported").then("feed", 90, 220),
                choose("Vaccinate the herds", "Protect the animals, although vaccinated meat cannot be exported for a year.")
                    .odds(62, Desk, &[], &[Now(FoodCapacity, 1), Mood(Of::Farmers, 4)], &[For(Income, -5, 700), Mood(Of::Farmers, -5)]).then("feed", 90, 220),
                choose("Wait for a second test", "Avoid a panic and lose four days.")
                    .does(&[Now(FoodCapacity, -2), Now(Prestige, -3)]).then("feed", 90, 220),
            ]),
        step("feed", "What the Animals Were Fed", "flask",
            "The inquiry shows that feed companies mixed waste into the feed to lower the price. Small farmers bought it without knowing. Shoppers have stopped buying meat.",
            &[
                choose("Set strict rules for feed", "Test every delivery and print the origin on every package.")
                    .pay(3, 4).does(&[Legit(5), Mood(Of::Civic, 5), Mood(Of::Business, -5)]),
                choose("Make the companies pay", "Demand compensation for the farmers in court.")
                    .odds(52, Desk, &[(Did("place_reported"), 14, "every step was documented from the first day")], &[Mood(Of::Farmers, 8), Legit(4)], &[Mood(Of::Farmers, -5), Mood(Of::Business, -3)]),
                choose("Appear at a butcher's shop", "Reassure shoppers without a change in the rules.")
                    .does(&[Now(Approval, 1), Mood(Of::Civic, -4)]),
            ]),
    ]).again(12),
    // ---- What history left behind ------------------------------------------------------------
    chain("place_mines", "The Mined Fields", System(ANY), &[Among(MINEFIELDS)], &[
        step("plough", "A Farmer Hits a Mine", "tractor",
            "A farmer has lost a leg on a field that was ploughed for three seasons. Nobody has a complete map of the mines laid in the war. The planting season begins next month.",
            &[
                choose("Clear the farmland first", "Train local teams and begin with the fields closest to villages.")
                    .pay(0, 9).does(&[Now(FoodCapacity, 3), People(Folk::Farmers, 7)]).mark("place_teams").then("workshop", 260, 540),
                choose("Ask the old commanders for maps", "Offer them immunity in return for what they remember.")
                    .odds(54, Home, &[], &[Now(FoodCapacity, 2), Legit(4)], &[Legit(-4), Mood(Of::Security, -3)]).then("workshop", 260, 540),
                choose("Fence off the fields", "Put up warning signs and leave the land unused.")
                    .does(&[Now(FoodCapacity, -2), Mood(Of::Farmers, -3)]).then("workshop", 260, 540),
            ]),
        step("workshop", "The Workshop for Artificial Legs", "aid",
            "Twelve thousand people wait for an artificial leg. A foreign charity runs the only workshop and will leave next year. Former soldiers and farmers sit in the same queue.",
            &[
                choose("Take over the workshop", "Employ its technicians in a public hospital and add two branches.")
                    .pay(0, 7).does(&[Legit(6), People(Folk::Veterans, 6), People(Folk::Farmers, 3)]),
                choose("Hire people from the queue", "Train patients to make and repair the legs themselves.")
                    .odds(60, Desk, &[(Did("place_teams"), 10, "the clearing teams already train local people")], &[Legit(6), People(Folk::Precarious, 6)], &[Now(Cash, -3), Legit(-2)]),
                choose("Ask the charity to stay", "Write to its donors and promise nothing yourself.")
                    .does(&[Now(Prestige, -2), Legit(-1)]),
            ]),
    ]).again(12),
    chain("place_union", "After the Old Union", System(ANY), &[Among(FORMER_UNION)], &[
        step("savings", "The Lost Savings", "bank",
            "Pensioners demand the savings that they lost when the old union and its bank disappeared. They still have their savings books. The full sum would be larger than this year's budget.",
            &[
                choose("Repay the oldest first", "Pay a small fixed sum to everybody over seventy.")
                    .pay(0, 10).does(&[People(Folk::Pensioners, 9), Legit(4)]).mark("place_books").then("signs", 260, 520),
                choose("Issue bonds to the savers", "Promise the money in twenty years with modest interest.")
                    .odds(50, Home, &[], &[People(Folk::Pensioners, 6), Legit(3)], &[People(Folk::Pensioners, -6), Legit(-3)]).then("signs", 260, 520),
                choose("Declare the matter closed", "Say that the present state did not take the money.")
                    .does(&[People(Folk::Pensioners, -7), Mood(Of::Business, 2)]).then("signs", 260, 520),
            ]),
        step("signs", "The Language of the Schools", "book",
            "A law would make the state language compulsory in every school. Families who speak the language of the old union fear for their children's examinations. Teachers say that they have no textbooks.",
            &[
                choose("Introduce it over ten years", "Train teachers first and print books in both languages.")
                    .pay(4, 6).does(&[Legit(4), People(Folk::Minorities, 3), Mood(Of::Professionals, 3)]),
                choose("Let each district choose", "Accept different school languages in different places.")
                    .odds(52, Home, &[(Did("place_books"), 10, "the repayments were made without regard to language")], &[People(Folk::Minorities, 8), Legit(3)], &[Legit(-4), Unrest(3)]),
                choose("Apply the law at once", "Satisfy national feeling and accept protests by the minority.")
                    .does(&[Now(Approval, 3), People(Folk::Minorities, -9), Unrest(3)]),
            ]),
    ]).again(14),
    chain("place_museum", "Objects from the Colonies", System(ANY), &[Among(FORMER_EMPIRES), Over(G::Wealth, 9_000)], &[
        step("bronzes", "A Request to the Museum", "bank",
            "A government in another continent asks for the return of bronze figures that your soldiers took a century ago. The national museum calls them the centre of its collection.",
            &[
                choose("Return the figures", "Hand them over and ask for permission to keep copies.")
                    .does(&[With("all", 2), Now(Prestige, 4), Mood(Of::Faith, -4), Now(Approval, -2)]).mark("place_returned").then("letters", 300, 640),
                choose("Lend them for ten years", "Keep ownership and send the figures on a long journey.")
                    .odds(55, Abroad, &[], &[Now(Prestige, 3), With("all", 1)], &[Now(Prestige, -3)]).then("letters", 300, 640),
                choose("Refer to the museum's statutes", "Say that the law forbids the museum to give anything away.")
                    .does(&[Now(Prestige, -2), Now(Approval, 1)]).then("letters", 300, 640),
            ]),
        step("letters", "Veterans of a Colonial Army", "medal",
            "Old men who fought for your country in its colonies receive a tenth of the pension paid to soldiers born at home. A court has asked the government to explain the difference.",
            &[
                choose("Pay equal pensions", "Raise all pensions to the same level from next month.")
                    .pay(0, 8).does(&[Legit(6), Now(Prestige, 4), People(Folk::Veterans, 5)]),
                choose("Pay according to local prices", "Raise the pensions to what the same goods cost where they live.")
                    .odds(52, Home, &[(Did("place_returned"), 8, "the return of the bronzes has opened the debate")], &[Legit(3), People(Folk::Veterans, 3)], &[Legit(-3), Now(Prestige, -3)]),
                choose("Appeal against the ruling", "Let the highest court decide and save the money for now.")
                    .does(&[Now(Prestige, -3), People(Folk::Veterans, -4)]),
            ]),
    ]).again(14),
    chain("place_ruins", "The Ancient Site", System(ANY), &[Among(RUINS)], &[
        step("thieves", "Thieves among the Ruins", "search",
            "Guards at the country's most famous ruins have found fresh holes and missing sculptures. Villagers earn a year's wages for one good piece. Dealers abroad ask no questions.",
            &[
                choose("Hire villagers as guards", "Pay the people who know the site to protect it.")
                    .pay(0, 5).does(&[People(Folk::Precarious, 5), Legit(3), Now(Prestige, 2)]).mark("place_guards").then("hotel", 260, 540),
                choose("Ask foreign police for help", "Search auction houses abroad for the missing pieces.")
                    .odds(52, Abroad, &[], &[Now(Prestige, 5), Legit(2)], &[Now(Prestige, -2)]).then("hotel", 260, 540),
                choose("Move the best pieces", "Store them in the capital and leave the site as it is.")
                    .does(&[Mood(Of::Civic, -4), Now(Administration, 1)]).then("hotel", 260, 540),
            ]),
        step("hotel", "A Hotel beside the Ruins", "buildings",
            "An investor wants to build a hotel with six hundred beds within sight of the ruins. It would double the number of visitors. Archaeologists believe that an older town lies under the building site.",
            &[
                choose("Dig before they build", "Give the archaeologists two years and move the hotel if necessary.")
                    .pay(3, 3).odds(60, Desk, &[(Did("place_guards"), 10, "villagers show the diggers where to look")], &[Now(Prestige, 6), For(Income, 3, 1500)], &[Mood(Of::Business, -5), Now(Cash, -2)]),
                choose("Approve the hotel", "Take the investment and accept the loss of what lies below.")
                    .does(&[For(Income, 7, 1500), Mood(Of::Business, 4), Now(Prestige, -4), Mood(Of::Civic, -6)]),
                choose("Keep the site empty", "Protect the view and the ground and forgo the income.")
                    .does(&[Mood(Of::Civic, 4), Mood(Of::Business, -4)]),
            ]),
    ]).again(12),
    chain("place_andes", "The High Plateau", System(ANY), &[Among(ANDES)], &[
        step("block", "Road Blocks on the Plateau", "path",
            "Villagers have blocked the roads to the capital with stones. They demand land titles, a school in their own language and a share of the income from the mines. Petrol is running out in the city.",
            &[
                choose("Go and negotiate", "Travel to the plateau and stay until there is an agreement.")
                    .pay(8, 0).odds(58, Home, &[], &[Legit(8), People(Folk::Minorities, 8), Unrest(-4)], &[Legit(-4), Now(Approval, -3)]).mark("place_plateau").then("leaf", 260, 540),
                choose("Grant the land titles", "Register village land and leave the other demands open.")
                    .pay(3, 6).does(&[People(Folk::Farmers, 7), People(Folk::Minorities, 5), Mood(Of::Business, -4)]).then("leaf", 260, 540),
                choose("Clear the roads", "Send police with bulldozers before the shops are empty.")
                    .does(&[Unrest(5), People(Folk::Minorities, -9), Mood(Of::Security, 3)]).then("leaf", 260, 540),
            ]),
        step("leaf", "The Coca Growers", "grains",
            "Farmers grow coca because it earns more than any other crop and people have chewed it for centuries. Foreign governments pay for programmes that destroy the fields, and the growers have formed a union.",
            &[
                choose("Allow a small legal crop", "Register growers and buy a fixed amount for medicine and tea.")
                    .odds(52, Desk, &[(Did("place_plateau"), 14, "the villages trust the last agreement")], &[People(Folk::Farmers, 9), Legit(4)], &[With("USA", -8), Legit(-3)]),
                choose("Pay for other crops", "Offer roads, seed and a guaranteed price to those who change.")
                    .pay(0, 12).does(&[Now(FoodCapacity, 2), With("USA", 5), People(Folk::Farmers, 3)]),
                choose("Destroy the fields", "Accept foreign money and helicopters, against the growers' resistance.")
                    .does(&[With("USA", 9), Now(Cash, 10), People(Folk::Farmers, -10), Unrest(5)]),
            ]),
    ]).again(10),
    chain("place_parks", "Elephants and Villages", System(ANY), &[Among(WILDLIFE)], &[
        step("maize", "Elephants in the Maize", "shield",
            "Elephants have left the national park and eaten the maize of three villages. The park brings the country its most valuable visitors. The villagers have received nothing from it for thirty years.",
            &[
                choose("Share the entrance fees", "Give the villages around the park a fixed part of its income.")
                    .does(&[People(Folk::Farmers, 8), Legit(3), For(Income, -3, 1500)]).mark("place_fees").then("ivory", 260, 540),
                choose("Build a fence", "Separate the animals from the fields along the most dangerous border.")
                    .pay(0, 7).odds(58, Desk, &[], &[Now(FoodCapacity, 2), Mood(Of::Farmers, 5)], &[Now(Cash, -3), Mood(Of::Farmers, -3)]).then("ivory", 260, 540),
                choose("Compensate the lost harvest", "Pay once for the maize and change nothing else.")
                    .pay(0, 2).does(&[People(Folk::Farmers, 3)]).then("ivory", 260, 540),
                choose("Remind them of the park rules", "Say that the animals were there first and send more rangers.")
                    .does(&[People(Folk::Farmers, -7), Mood(Of::Security, 2)]).then("ivory", 260, 540),
            ]),
        step("ivory", "The Ivory Store", "package",
            "A guarded warehouse holds forty tonnes of ivory from dead animals and arrested poachers. Its sale would pay for the parks for ten years. Conservation groups say that any sale encourages poaching.",
            &[
                choose("Burn the ivory in public", "Destroy the store and ask donors to pay for the parks.")
                    .odds(55, Abroad, &[], &[Now(Prestige, 7), Now(Cash, 6)], &[Now(Approval, -4), Now(Prestige, 2)]),
                choose("Seek permission for one sale", "Negotiate a single sale and spend the income on the parks.")
                    .pay(8, 0).odds(48, Abroad, &[(Did("place_fees"), 10, "the villages help to stop poachers")], &[Now(Cash, 24), Legit(3)], &[Now(Prestige, -4)]),
                choose("Keep it under guard", "Postpone the decision and count the tusks every month.")
                    .does(&[Now(Administration, -1)]),
            ]),
    ]).again(11),
    chain("place_gulf", "Life on the Gulf Coast", System(ANY), &[Among(GULF_COAST)], &[
        step("port", "A Free Port on the Coast", "buildings",
            "A merchant family proposes a free port with shops, hotels and a harbour for large ships. Foreign companies could own their businesses there without a local partner. Other merchant families object.",
            &[
                choose("Build the free port", "Open the coast to foreign owners and pay for the harbour.")
                    .pay(0, 18).odds(58, Desk, &[], &[For(Income, 10, 2200), Now(Prestige, 4)], &[Now(Cash, -8), Now(Prestige, -3)]).mark("place_port").then("power", 260, 560),
                choose("Keep the partner rule", "Allow the project if every company takes a local partner.")
                    .does(&[Mood(Of::Business, 5), For(Income, 2, 1100)]).then("power", 260, 560),
                choose("Protect the old market", "Refuse the project and restore the shops by the old harbour.")
                    .does(&[Mood(Of::Faith, 4), Mood(Of::Business, -5)]).then("power", 260, 560),
            ]),
        step("power", "Electricity without a Price", "lightning",
            "Households pay almost nothing for water and electricity and use more than any others in the world. The power stations burn fuel that could be exported. The engineers expect cuts next summer.",
            &[
                choose("Charge for high consumption", "Leave a basic amount free and send a bill for the rest.")
                    .odds(48, Home, &[(Did("place_port"), 10, "the free port shows that new income is possible")], &[For(Income, 8, 1800), Now(EnergyCapacity, 3)], &[Now(Approval, -6), Legit(-3)]),
                choose("Build another power station", "Meet the demand and keep the bills low.")
                    .pay(0, 16).does(&[Now(EnergyCapacity, 5), Now(Approval, 3)]),
                choose("Cut the supply at midday", "Switch off districts by turns and exempt nobody.")
                    .does(&[Now(Approval, -4), Now(EnergyCapacity, 1), Legit(1)]),
            ]),
        ]).again(9),
    chain("place_seats", "Pilgrims Abroad", System(ANY), &[Among(PILGRIM_ROUTES), Faithful(Family::Islam, 50)], &[
        step("savings", "The Pilgrims' Savings Fund", "coins",
            "Families have saved for the pilgrimage in a state fund for many years. Auditors have found that part of the money was lent to companies of well-connected people and has not come back.",
            &[
                choose("Refund the savers", "Replace the missing money and remove the directors.")
                    .pay(0, 8).does(&[Mood(Of::Faith, 8), Legit(5)]).mark("place_refund").then("preachers", 240, 500),
                choose("Collect the loans", "Take the companies to court, whoever owns them.")
                    .odds(50, Circle, &[], &[Legit(8), Mood(Of::Civic, 4)], &[Now(EliteSupport, -5), Legit(-2)]).then("preachers", 240, 500),
                choose("Spread the loss", "Reduce every account a little and explain it as a bad year.")
                    .does(&[Mood(Of::Faith, -7), Now(EliteSupport, 2)]).then("preachers", 240, 500),
            ]),
        step("preachers", "Who May Preach on Friday", "megaphone",
            "Some mosques invite preachers from abroad whose sermons attack the state schools. Officials would like to send the same text to every mosque. Many believers find that improper.",
            &[
                choose("Train preachers at home", "Open colleges with recognised degrees and decent salaries.")
                    .pay(2, 6).does(&[Mood(Of::Faith, 5), Legit(3)]),
                choose("Send one text to all mosques", "Control the sermons and accept resentment among believers.")
                    .does(&[Mood(Of::Faith, -7), Mood(Of::Security, 4), Now(Administration, 1)]),
                choose("Let the congregations decide", "Trust believers to choose, and act only against calls to violence.")
                    .odds(56, Home, &[(Did("place_refund"), 12, "believers saw their savings protected")], &[Mood(Of::Faith, 7), Legit(3)], &[Unrest(4), Legit(-3)]),
            ]),
    ]).again(12),
];
