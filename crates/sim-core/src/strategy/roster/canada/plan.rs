//! Canada. Background: Quebec voted on leaving in 1980 and 1995 and stayed, the second
//! time by about a point; five sixths of the exports go to one neighbour; the budget
//! balances again after deep cuts; the Senate is appointed; the cod grounds off
//! Newfoundland have been closed since 1992; Nunavut was created in 1999; and treaties
//! with the First Nations are still being written.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "CAN",
    motto: "Peace, order and a very large snow shovel",
    limbs: ["Wells, Woods and Wheat", "The Waiting Room", "One House, Two Languages", "The Neighbour and the World", "Radar and Blue Helmets"],
    trunk: [
        local("The Books Are Black Again", "For the first time in a generation something is left over. Nine ministers have ideas.", &[]),
        local("Water Behind the Dam", "In the north a river does the work of ten coal mines and never asks for a raise.", &[]),
        local("The Elevator and the Prairie", "The tallest building for a hundred kilometres is full of wheat.", &[R::Group(G::Farmers, 4)]),
        local("Trucks Over the Ambassador Bridge", "A car crosses this river seven times before it has a number plate.", &[R::Factory(Good::Vehicles)]),
        local("Access to Information, Form B", "The page arrives in both languages. In both languages it is blacked out.", &[]),
        local("The Mandarins of Wellington Street", "Governments come and go. The deputy minister has kept the same mug.", &[]),
        local("Soup, Shelter and Snowploughs", "At minus thirty the state is a warm bus that still runs.", &[]),
        local("Our Man Who Apologises First", "It confuses the other side for about an hour. A good deal can be done in an hour.", &[]),
        local("Chairs for the Middle Powers", "Too small to frighten anyone, too rich to be ignored. There are fifteen like that. Invite them.", &[R::Gain(E::Prestige, 2)]),
        local("The Farmhouse on the Ottawa River", "It looks like a farm. No farm has that many aerials.", &[]),
        local("Sixty Thousand and a Marching Band", "The roll call is short. The list of missions beside it is long.", &[]),
        local("One Coat for Three Services", "It is green, it is warm, and the navy has not forgiven anybody.", &[R::Commander]),
    ],
    late: LATE,
    own: &[
        focus("can_1", STA, "A Clear Question", "question", 130, "A question a child can answer, and a majority nobody has to look up.").all(&["open_government"]).not(&["can_meech"])
            .gives(&[R::EndSpirit("can_two_solitudes"), R::Legitimacy(7), R::Gain(E::Administration, 3), R::Unrest(4), R::Party(4)]).lean(12),
        focus("can_meech", STA, "Eleven Signatures by the Lake", "signature", 190, "Twice they nearly had it. The lake is lovely, and the eleventh premier is still reading.").all(&["open_government"]).not(&["can_1"])
            .gives(&[R::EndSpirit("can_two_solitudes"), R::Unrest(-9), R::Law(S::FederalStates), R::Gain(E::InfluenceGain, 4), R::Party(-6)]).lean(6),
        focus("can_elected_senate", STA, "Vote for a Senator", "users", 170, "It is the best job in the country. Until now there was only one voter.").all(&["civil_service"]).open(&[C::Elected]).not(&["can_sober_senate"])
            .gives(&[R::Legitimacy(8), R::Law(S::OpenRecords), R::Gain(E::Approval, 4), R::Party(-5)]),
        focus("can_sober_senate", STA, "The House of Sober Second Thought", "buildings", 90, "They are appointed until they are seventy-five and read every bill to the end. Somebody has to.").all(&["civil_service"]).open(&[C::Elected]).not(&["can_elected_senate"])
            .gives(&[R::Gain(E::Administration, 4), R::Party(7), R::Group(G::Civic, -4)]).lean(8),
        focus("can_writ", STA, "Drop the Writ", "calendar", 120, "The Crown is asked to send the country to the polls. The Crown had been wondering.").all(&["civil_service"]).open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(11), R::Loyalty(-7), R::World(7), R::Toward("USA", 6)]).lean(10),
        focus("can_valley", STA, "The Valley Gets Its Treaty", "scroll", 160, "They asked in 1887. A man with a map told them the government would look into it.").any(&["can_1", "can_meech"])
            .gives(&[R::EndSpirit("can_treaties"), R::Legitimacy(6), R::Group(G::Civic, 6), R::Gain(E::Cash, -15), R::Gain(E::Prestige, 3)]).lean(10),
        focus("can_sorry", STA, "The Schools by the Lake", "book", 150, "The children were given numbers. The numbers have come to Ottawa, and they are eighty years old.").all(&["can_valley"])
            .gives(&[R::Legitimacy(7), R::Unrest(-4), R::Gain(E::Cash, -25), R::World(3), R::Group(G::Faith, -4)]).lean(4),

        focus("can_debt_first", ECO, "First the Mortgage", "receipt", 140, "The minister wears old shoes on budget day. It is a tradition, and it is a warning.").all(&["growth_compact"]).not(&["can_tax_cut"])
            .gives(&[R::EndSpirit("can_mortgage"), R::Gain(E::Income, 9), R::Gain(E::Approval, -4), R::Group(G::Labour, -3)]).lean(10),
        focus("can_tax_cut", ECO, "A Hundred Billion Back", "percent", 100, "Spread over five years it buys everyone a new parka, and two companies a new country.").all(&["growth_compact"]).not(&["can_debt_first"])
            .gives(&[R::EndSpirit("can_mortgage"), R::Gain(E::Approval, 6), R::Gain(E::Income, 5), R::Group(G::Business, 7), R::Group(G::Labour, -5)]).lean(4),
        focus("can_oil_sands", ECO, "The Sand That Burns", "gas_pump", 180, "Two tonnes of sand, one barrel of oil and a truck as tall as a church.").all(&["energy_security"]).not(&["can_leave_it"])
            .gives(&[R::Factory(Good::Oil), R::Factory(Good::Oil), R::Gain(E::Income, 8), R::Group(G::Civic, -8), R::Letter("can_pipe", 1100)]).lean(8),
        focus("can_leave_it", ECO, "Leave It in the Ground", "leaf", 130, "Alberta asks whether the pensions will also be paid in clean air.").all(&["energy_security"]).not(&["can_oil_sands"])
            .gives(&[R::Law(S::CleanAir), R::Tech("clean_production"), R::Group(G::Civic, 8), R::Unrest(3), R::World(3)]),
        focus("can_uptown", ECO, "A Garage in Waterloo", "device_mobile", 150, "Two students have built a telephone with a tiny keyboard. The minister types with both thumbs.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Services), R::Gain(E::Research, 3)]).lean(10),
        focus("can_two_by_four", ECO, "The Two-by-Four War", "tree", 120, "It is a plank. It has cost the lawyers of both countries four forests.").all(&["export_offensive"])
            .gives(&[R::Gain(E::Income, 6), R::Toward("USA", -5), R::Group(G::Labour, 5), R::Factory(Good::Consumer)]).lean(6),
        focus("can_second_customer", ECO, "The Second Customer", "boat", 160, "Turn the map round. On the other side there is also an ocean, and it is buying.").all(&["can_two_by_four"])
            .gives(&[R::Offer("JPN", Pact::Trade), R::Toward("CHN", 7), R::Toward("KOR", 6), R::Gain(E::Income, 5)]).lean(8),
        mission("can_wheat_king", ECO, "Bread for Somebody Else", "grains", "Export grain with an industry level of twelve.").all(&["harvest_guarantee"])
            .needs(&[C::Exports(Good::Grain), C::Industry(Good::Grain, 12)]).gives(&[R::Gain(E::Income, 9), R::Group(G::Farmers, 6)]),

        focus("can_medicare", SOC, "The Queue Belongs to Everyone", "first_aid", 160, "The premier and the plumber wait in the same corridor. They have begun to play cards.").all(&["social_contract"]).not(&["can_fast_lane"])
            .gives(&[R::EndSpirit("can_corridor"), R::Law(S::NationalHealth), R::Gain(E::Cash, -35), R::Gain(E::PublicMood, 1), R::Group(G::Labour, 4)]).lean(10),
        focus("can_fast_lane", SOC, "A Clinic with a Cash Desk", "coins", 110, "The knee can be done on Thursday. The knee next door has been waiting since March.").all(&["social_contract"]).not(&["can_medicare"])
            .gives(&[R::EndSpirit("can_corridor"), R::Law(S::PrivateCover), R::Group(G::Business, 6), R::Group(G::Labour, -7), R::Gain(E::Income, 4)]),
        focus("can_cod", SOC, "The Boats on the Lawn", "anchor", 140, "Eight years without cod. The nets make good fences, and the young have gone to Alberta.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 4), R::Unrest(-3), R::Law(S::CleanAir), R::Gain(E::Cash, -10)]).lean(6),
        focus("can_new_citizens", SOC, "Two Hundred and Fifty Thousand a Year", "suitcase", 140, "They swear the oath in a school gym and get a small flag, a handshake and a doughnut.").all(&["social_contract"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Production, 2), R::Gain(E::Research, 2), R::Group(G::Faith, -3)]).lean(12),
        focus("can_two_languages", SOC, "The Back of the Cereal Box", "book", 100, "Generations have learned their French at breakfast.").all(&["can_new_citizens"])
            .gives(&[R::Law(S::OpenUniversities), R::Toward("FRA", 6), R::Region("africa", 2), R::Gain(E::Research, 2)]),

        focus("can_2", WOR, "Blue Helmets, Clean Hands", "dove", 130, "Mines cost three dollars to lay and a thousand to lift. Start with the arithmetic.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Prestige, 7), R::World(4), R::Region("africa", 3), R::Infamy(-4)]).lean(12),
        focus("can_perimeter", WOR, "One Fence Around the Continent", "castle_turret", 140, "The guard at the bridge still asks about apples. After that everything goes faster.").all(&["foreign_service"]).not(&["can_own_house"])
            .gives(&[R::Toward("USA", 11), R::Gain(E::Income, 7), R::Treaty("USA", D::Trade, D::Transit), R::Group(G::Civic, -6)]).lean(8),
        focus("can_own_house", WOR, "Sleeping Beside an Elephant", "house", 110, "However friendly the beast, one feels every twitch. Buy a wider bed.").all(&["foreign_service"]).not(&["can_perimeter"])
            .gives(&[R::Toward("USA", -7), R::Toward("DEU", 6), R::Toward("FRA", 6), R::Toward("GBR", 5), R::Party(5)]).lean(4),
        focus("can_haiti", WOR, "Nurses for Port-au-Prince", "hand_heart", 140, "They speak the same French, only faster, and with better music.").all(&["summit_circuit"])
            .gives(&[R::Foothold("HTI", 12), R::Region("caribbean", 4), R::Gain(E::Cash, -12), R::Gain(E::Prestige, 2)]).lean(6),
        focus("can_havana", WOR, "The Beach Without Neighbours", "tree", 90, "A million of us fly there every winter. At the pool nobody has ever met an American.").all(&["summit_circuit"])
            .gives(&[R::Toward("CUB", 13), R::Treaty("CUB", D::Investment, D::Trade), R::Toward("USA", -4)]),
        focus("can_responsibility", WOR, "The Duty to Look", "globe", 150, "A state is sovereign, yes. What if it uses its sovereignty on its own people? Twelve wise persons are writing.").all(&["can_2"])
            .gives(&[R::Gain(E::EnvoyEffect, 6), R::World(3), R::Toward("CHN", -4), R::Toward("RUS", -4), R::Gain(E::Prestige, 4)]),
        mission("can_good_name", WOR, "Everybody's Second Favourite", "star", "Reach seventy prestige, with infamy below five.").all(&["can_2"])
            .needs(&[C::Prestige(70), C::InfamyBelow(5)]).gives(&[R::Gain(E::InfluenceGain, 7), R::World(4)]),

        focus("can_peacekeepers", ARM, "Between the Lines, with Coffee", "path", 130, "Nobody shoots at the man with the thermos. Mostly.").all(&["force_review"]).not(&["can_sharp_end"])
            .gives(&[R::Foothold("BIH", 8), R::Gain(E::Prestige, 5), R::Region("africa", 2), R::Service(B::Analysis, 5)]).lean(10),
        focus("can_sharp_end", ARM, "The Sharp End", "target", 160, "Fewer missions, heavier boots. The band is asked to learn something slower.").all(&["force_review"]).not(&["can_peacekeepers"])
            .gives(&[R::Gain(E::Army, 10), R::Gain(E::Combat, 4), R::Toward("USA", 5), R::Gain(E::Cash, -25)]).lean(4),
        focus("can_helicopter", ARM, "The Helicopter Older Than Its Pilot", "wrench", 170, "For every hour in the air it spends thirty in the hangar. The mechanic calls it Grandfather.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 7), R::Gain(E::Air, 5), R::Gain(E::Readiness, 5), R::Factory(Good::Arms)]).lean(8),
        focus("can_3", ARM, "North of Everything", "compass", 160, "Five rangers, two snowmobiles and a flag. The bear has not been informed about the border.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 6), R::Tech("early_warning_radar"), R::Factory(Good::Metals), R::Gain(E::Prestige, 3)]).lean(10),
    ],
    spirits: &[
        spirit("can_two_solitudes", "Fifty Thousand Votes", "scales", "That was the distance, last time, between one country and two. The posters are still in the garage.", &[(E::InfluenceGain, -4), (E::Income, -3)], End::Open).opening(),
        spirit("can_mortgage", "The Family Mortgage", "receipt", "Every fourth tax dollar pays for something built before the taxpayer was born.", &[(E::Income, -6)], End::Open).opening(),
        spirit("can_corridor", "Bed Nine, in the Corridor", "clock", "It is free, it is excellent, and it is in October.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("can_treaties", "The Unsigned Map", "map", "Half the maps in the ministry carry a note in pencil: to be settled.", &[(E::EnvoyEffect, -3)], End::Open).opening(),
    ],
    letters: &[
        letter("can_pipe", "The Pipe to the Sea", "The oil needs a port, the port needs a pipe, and the pipe needs forty-six signatures from people who fish in the river. In Alberta they are selling bumper stickers. In the valley they are building a cabin on the route.", &[
            ("Build it", &[R::Gain(E::Income, 7), R::Group(G::Civic, -9), R::Unrest(6), R::Party(3)]),
            ("Take the long way round", &[R::Gain(E::Income, 3), R::Group(G::Civic, 3), R::Gain(E::Cash, -25), R::Unrest(-2)]),
            ("No pipe", &[R::Group(G::Civic, 8), R::Group(G::Business, -7), R::Unrest(4), R::World(2)]),
        ]),
        letter("can_strait", "A Tanker in the Passage", "A foreign tanker has sailed through the northern strait without asking. It was very polite about it. The captain sent a postcard. Your lawyers say these are our waters, and their lawyers say they are everybody's.", &[
            ("Escort it with a smile", &[R::Gain(E::Prestige, 4), R::Toward("USA", 3), R::Party(-3)]),
            ("Send the bill, and a ship", &[R::Party(7), R::Toward("USA", -8), R::Toward("RUS", 4), R::Gain(E::Navy, 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("can_open_strait", ARM, "The Strait Without Ice", "sailboat", 170, "Two hundred years ago whole crews starved here looking for it. In September a cruise ship came through, with a casino.").all(&["can_3"]).needs(&[C::Year(2012)])
            .gives(&[R::Letter("can_strait", 150), R::Gain(E::Navy, 8), R::Gain(E::Income, 5), R::Project("great_port")]).lean(10),
        focus("can_carbon", ECO, "A Price on Smoke", "leaf", 150, "It comes back as a cheque in spring. Most people keep the cheque and the grudge.").any(&["can_leave_it", "can_oil_sands"]).not(&["can_axe"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("grid_batteries"), R::Group(G::Civic, 6), R::Group(G::Farmers, -5), R::World(3)]).lean(6),
        focus("can_axe", ECO, "Three Words on a Cap", "megaphone", 90, "The slogan rhymes. The budget does not.").any(&["can_leave_it", "can_oil_sands"]).not(&["can_carbon"]).needs(&[C::Year(2015)])
            .gives(&[R::Factory(Good::Gas), R::Gain(E::Income, 7), R::Group(G::Farmers, 6), R::Group(G::Civic, -7), R::World(-3)]).lean(4),
        focus("can_minds", ECO, "The Professor with the Neural Net", "cpu", 180, "For thirty years colleagues crossed the street. Now the street is full of recruiters.").all(&["can_uptown"]).needs(&[C::Year(2013)])
            .gives(&[R::Tech("machine_learning"), R::Gain(E::Research, 5), R::Factory(Good::Services), R::Gain(E::Prestige, 4)]).lean(12),
        focus("can_unmarked", STA, "The Orchard Behind the School", "heart", 160, "The radar finds what the grandmothers had always said was there. Small shoes stand on every town hall step.").all(&["can_sorry"]).needs(&[C::Year(2018)])
            .gives(&[R::Spirit("can_listening"), R::Legitimacy(6), R::Gain(E::Cash, -25), R::Group(G::Faith, -6), R::Unrest(-4)]),
        focus("can_houses", SOC, "A Shed for a Million", "key", 180, "It has no roof, and it had eleven bidders. The teacher commutes from another climate zone.").any(&["can_medicare", "can_fast_lane", "can_two_languages"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::PublicHousing), R::Gain(E::PublicMood, 1), R::Tech("modular_construction"), R::Group(G::Business, -5)]).lean(8),
        focus("can_grid_north", ECO, "A Wire from the Bay", "lightning", 200, "From the bay to the prairie, over eleven hundred lakes. The moose use it as a path.").any(&["can_debt_first", "can_tax_cut"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::EnergyCapacity, 10), R::Tech("smart_grids"), R::Gain(E::Income, 5), R::Toward("USA", 3)]).lean(6),
        focus("can_elbows", WOR, "Less Dependence on the United States", "fist", 130, "Relations with the United States have cooled. Diversify trade and defence purchases towards Europe.").any(&["can_own_house", "can_perimeter"]).needs(&[C::Cold("USA", 25), C::Finished(20)])
            .gives(&[R::Spirit("can_elbows"), R::Toward("USA", -6), R::Toward("DEU", 5), R::Toward("FRA", 5), R::Party(8)]).lean(4),
        focus("can_arsenal", ARM, "Two Percent, After Fifty Years", "chart_line_up", 190, "The promise is older than the soldiers. This year the cheque was enclosed.").any(&["can_sharp_end", "can_peacekeepers"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Army, 9), R::Gain(E::Air, 9), R::Factory(Good::Arms), R::Gain(E::Cash, -50), R::Toward("USA", 5)]).lean(4),
    ],
    spirits: &[
        spirit("can_listening", "The Long Listening", "ear", "Every meeting begins by naming whose land the building stands on. Some have begun to mean it.", &[(E::PublicMood, 1), (E::EnvoyEffect, 5)], End::Years(12)),
        spirit("can_elbows", "Elbows Up", "fist", "The supermarket puts small red leaves on everything that is ours. Even on the salt.", &[(E::Production, 2), (E::Income, 5)], End::Years(8)),
    ],
    letters: &[],
};
