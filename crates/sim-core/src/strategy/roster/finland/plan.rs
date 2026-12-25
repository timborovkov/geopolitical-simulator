//! Finland. Background: a rich small country that climbed out of a deep slump in the
//! nineties, a boom built on telephones and paper, one worker in ten without a job, a
//! new constitution two months away, no alliance, and a long border with Russia.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "FIN",
    motto: "Silence is a point of view",
    limbs: ["Pulp and Telephones", "Welfare and Distance", "Cabinet and Palace", "Bridges North and East", "The Reserve"],
    trunk: [
        local("A Surplus, Handle with Care", "The slump taught everyone to count. Now they cannot stop.", &[]),
        local("Heat at Minus Thirty", "In January the power plant is the most popular building in town.", &[]),
        local("Rye, Milk and Cloudberries", "The farm lies at the latitude of Alaska. The oats have not been told.", &[R::Group(G::Farmers, 4)]),
        local("Lifts, Ships and Paper Rolls", "If it is heavy and goes a long way, it was probably made here.", &[R::Factory(Good::Machinery)]),
        local("Ask and It Is Posted", "Any citizen may read the minister's letters. Most are about snow.", &[]),
        local("The Form Fills Itself", "The office already knows your address. It asks out of courtesy.", &[]),
        local("The Baby Box", "Every newborn gets a cardboard box of clothes, and sleeps in it.", &[]),
        local("Small Embassies, Long Memos", "Four people, eleven countries, and one reliable car.", &[]),
        local("The Good Conference Hall", "Two rival presidents once found it calm here. The chairs are still for rent.", &[R::Region("europe", 2)]),
        local("Listening to the Ice", "It creaks. Some of the creaking has a call sign.", &[]),
        local("Count the Rubber Boots", "Four hundred thousand pairs, sorted by size, for people who are at work today.", &[]),
        local("One Map of the Forest", "The coast guard, the border guard and the army find they patrol the same moose.", &[]),
    ],
    late: LATE,
    own: &[
        focus("fin_constitution", STA, "The First of March", "scroll", 60, "Four old laws become one. For the first time the whole constitution fits in a coat pocket.").all(&["open_government"])
            .gives(&[R::EndSpirit("fin_two_captains"), R::Legitimacy(6), R::Gain(E::Administration, 3)]).lean(16),
        focus("fin_cabinet", STA, "The Cabinet Steers", "steering_wheel", 120, "The prime minister flies to the summits. The president waves from the steps, and means it.").all(&["fin_constitution"]).open(&[C::Elected]).not(&["fin_palace"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(5), R::Gain(E::Administration, 3), R::Toward("DEU", 3)]).lean(8),
        focus("fin_palace", STA, "The Yellow Palace by the Market", "castle_turret", 110, "People like a head of state who buys fish in person. The palace would like to keep foreign policy as well.").all(&["fin_constitution"]).open(&[C::Elected]).not(&["fin_cabinet"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Prestige, 5), R::Loyalty(4), R::Gain(E::Administration, -2)]).lean(6),
        focus("fin_one_voice", STA, "One Voice for the Whole Forest", "megaphone", 90, "The debate has been moved to a smaller room. It is one man, and he agrees.").all(&["fin_constitution"]).open(&[C::Unelected])
            .gives(&[R::Loyalty(9), R::Gain(E::Administration, 3), R::Legitimacy(-6), R::World(-4)]).lean(6),
        focus("fin_records", STA, "Everybody's Tax Return", "list", 100, "Once a year the papers print what the neighbours earned. It sells better than the election.").all(&["civil_service"])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(5), R::Group(G::Civic, 5), R::Group(G::Business, -3)]).lean(8),
        focus("fin_sami", STA, "A Parliament in Inari", "flag_banner", 140, "The reindeer have four seasons more than the calendar. Their owners would like to be asked.").all(&["fin_records"])
            .gives(&[R::Legitimacy(6), R::Gain(E::Prestige, 3), R::Unrest(-3), R::Foothold("NOR", 4), R::Group(G::Business, -4)]).lean(4),
        focus("fin_islands", STA, "Islands Without Soldiers", "sailboat", 100, "Åland has its own flag, its own stamps and no barracks. The treaties are older than the country.").any(&["fin_cabinet", "fin_palace", "fin_one_voice"])
            .gives(&[R::Foothold("SWE", 5), R::Legitimacy(4), R::World(2)]).lean(4),

        focus("fin_1", ECO, "Reception in the Forest", "device_mobile", 130, "Mushroom pickers send each other pictures of mushrooms. Keep the exact place to yourself.").all(&["growth_compact"])
            .gives(&[R::Factory(Good::Electronics), R::Tech("mobile_computing"), R::Gain(E::Income, 4)]).lean(14),
        focus("fin_all_in", ECO, "Everything on One Telephone", "chart_line_up", 120, "One firm pays more tax than all the farms together. Nobody has a plan for a bad quarter.").all(&["fin_1"]).not(&["fin_baskets"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Electronics), R::Gain(E::Income, 6), R::Letter("fin_warning", 2600)]).lean(4),
        focus("fin_baskets", ECO, "Eggs in Several Baskets", "stack", 150, "Lifts, medicines, games and a machine that peels birch trees. Give the money to all of them.").all(&["fin_1"]).not(&["fin_all_in"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Services), R::Gain(E::Income, 3), R::Group(G::Professionals, 4)]).lean(8),
        focus("fin_tree", ECO, "What a Tree Can Become", "tree", 150, "Paper, power, glue, a shirt. Nothing is thrown away except the squirrel's opinion.").all(&["export_offensive"])
            .gives(&[R::Tech("circular_materials"), R::Factory(Good::Consumer), R::Group(G::Farmers, 5)]).lean(8),
        focus("fin_icebreakers", ECO, "Icebreakers for Hire", "boat", 140, "Every harbour freezes, so the shipyards learned. Now others ring in February.").all(&["fin_tree"])
            .gives(&[R::Factory(Good::Machinery), R::Gain(E::Navy, 2), R::Gain(E::Income, 5), R::Toward("USA", 3)]).lean(6),
        focus("fin_reactor", ECO, "The Fifth Reactor", "nuclear_plant", 210, "It will be finished in four years, says the brochure. The brochure is very well printed.").all(&["energy_security"]).not(&["fin_wood"])
            .gives(&[R::Gain(E::EnergyCapacity, 14), R::Gain(E::Cash, -25), R::Group(G::Labour, 4), R::Group(G::Civic, -6), R::Letter("fin_reactor_late", 1700)]).lean(8),
        focus("fin_wood", ECO, "Wood, Wind and Wool Socks", "leaf", 170, "Chips from the sawmill warm the town that owns the sawmill.").all(&["energy_security"]).not(&["fin_reactor"])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 7), R::Group(G::Farmers, 4), R::Group(G::Business, -4)]).lean(4),
        focus("fin_save", ECO, "Save for the Grey Years", "clock", 130, "The large classes of 1947 will all retire in the same week. Buy cake, and bonds.").all(&["growth_compact"]).not(&["fin_tax_cut"])
            .gives(&[R::Law(S::LaterPension), R::Gain(E::Income, 9), R::Gain(E::Approval, -4)]).lean(8),
        focus("fin_tax_cut", ECO, "A Tax Cut Before Midsummer", "percent", 80, "It arrives in time for the boat, the cottage and the ballot.").all(&["growth_compact"]).not(&["fin_save"])
            .gives(&[R::Gain(E::Approval, 8), R::Gain(E::Income, -4), R::Group(G::Business, 6), R::Factory(Good::Consumer)]).lean(2),
        mission("fin_exports", ECO, "Calls from Everywhere", "swap", "Export electronics with an industry level of twenty-two.").all(&["fin_1"])
            .needs(&[C::Exports(Good::Electronics), C::Industry(Good::Electronics, 22)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),

        focus("fin_jobs", SOC, "One in Ten at the Window", "briefcase", 150, "He built ships until 1992. The adviser is twenty-six and has a leaflet about attitude.").all(&["social_contract"])
            .gives(&[R::EndSpirit("fin_dole"), R::Group(G::Labour, 6), R::Gain(E::Cash, -20), R::Unrest(-3)]).lean(14),
        focus("fin_teachers", SOC, "The Best Students Teach", "graduation", 160, "Ten apply for every place. The nine others become merely doctors.").all(&["harvest_guarantee"])
            .gives(&[R::Tech("academy_cities"), R::Gain(E::Research, 6), R::Group(G::Professionals, 5)]).lean(10),
        focus("fin_campuses", SOC, "A University in Every Town", "buildings", 170, "Oulu writes software, Joensuu knows forests, Rovaniemi has a professor of snow.").all(&["fin_teachers"]).not(&["fin_one_campus"])
            .gives(&[R::EndSpirit("fin_north"), R::Law(S::OpenUniversities), R::Gain(E::Research, 5), R::Group(G::Farmers, 3), R::Gain(E::Cash, -15)]).lean(8),
        focus("fin_one_campus", SOC, "One Very Good Campus", "atom", 150, "Merge the engineers, the designers and the bankers. They share a canteen and suspicion.").all(&["fin_teachers"]).not(&["fin_campuses"])
            .gives(&[R::Project("supercomputer"), R::Gain(E::Research, 10), R::Group(G::Farmers, -5)]).lean(4),
        focus("fin_last_shop", SOC, "The Last Shop in the Village", "storefront", 140, "It is also the post office, the chemist, the bank and the reason to get up.").all(&["fin_jobs"])
            .gives(&[R::EndSpirit("fin_north"), R::Tech("telemedicine"), R::Group(G::Farmers, 6), R::Gain(E::Income, -2)]).lean(6),
        focus("fin_newcomers", SOC, "Someone Sat Next to Me", "suitcase", 130, "On the bus every seat was free, and he chose this one. He is from Mogadishu, and he drives it now.").all(&["fin_jobs"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 6), R::Group(G::Civic, 5), R::Group(G::Faith, -5), R::Unrest(3)]).lean(-2),

        focus("fin_core", WOR, "In the Core, Please", "map_trifold", 140, "Whenever the large members agree on something, a Finn is already holding the pen.").all(&["foreign_service"]).not(&["fin_3"])
            .gives(&[R::Toward("DEU", 6), R::Toward("FRA", 6), R::Treaty("DEU", D::Investment, D::Technology), R::Gain(E::Income, 4)]).lean(8),
        focus("fin_3", WOR, "The Northern Dimension", "compass", 140, "Clean water in Saint Petersburg, harbours on the Barents Sea, and a map with north in the middle.").all(&["foreign_service"]).not(&["fin_core"])
            .gives(&[R::Region("europe", 4), R::Toward("RUS", 6), R::Foothold("NOR", 6), R::Foothold("SWE", 5), R::Gain(E::Prestige, 4)]).lean(8),
        focus("fin_tallinn", WOR, "Eighty Kilometres to Tallinn", "sailboat", 130, "The ferry sails nine times a day. They go for the shopping and stay for the cousins.").any(&["fin_core", "fin_3"])
            .gives(&[R::Foothold("EST", 12), R::Foothold("LVA", 7), R::Foothold("LTU", 6), R::Toward("RUS", -3)]).lean(10),
        focus("fin_timber", WOR, "Timber Trains at the Border", "train", 140, "The rails have the same width on both sides. Somebody in 1862 was thinking ahead.").all(&["export_offensive"]).not(&["fin_guard"])
            .gives(&[R::Toward("RUS", 9), R::Offer("RUS", Pact::Trade), R::Treaty("RUS", D::Transit, D::Energy), R::Gain(E::Income, 5)]).lean(6),
        focus("fin_guard", WOR, "A Dull Border Is a Good Border", "binoculars", 110, "One thousand three hundred kilometres, eight crossings, and a guard who knows every elk.").all(&["export_offensive"]).not(&["fin_timber"])
            .gives(&[R::Service(B::Signals, 9), R::Gain(E::Readiness, 6), R::Group(G::Security, 5), R::Toward("RUS", -4)]).lean(4),
        focus("fin_quiet_room", WOR, "A Quiet Room for Enemies", "chats", 130, "A manor, a lake, two delegations. By the third day somebody asks how the stove works.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Balkans, 16), R::Heat(F::Balkans, -10), R::World(4), R::Gain(E::Prestige, 5)]).lean(10),
        mission("fin_balkan_calm", WOR, "Home from Pristina", "dove", "See the Balkans cool below thirty, or settled.").all(&["fin_quiet_room"])
            .needs(&[C::Quiet(F::Balkans, 30)]).gives(&[R::Gain(E::Prestige, 8), R::World(4), R::Region("europe", 3)]),

        focus("fin_2", ARM, "Everybody Knows Their Boot Size", "strategy", 140, "The dentist commands a battery. The battery includes his bank manager.").all(&["force_review"]).not(&["fin_brigades"])
            .gives(&[R::Tech("mass_reserve"), R::Gain(E::Army, 8), R::Doctrine(Doctrine::Depth), R::Group(G::Security, 4)]).lean(10),
        focus("fin_brigades", ARM, "Ready in Thirty Days", "parachute", 150, "Fewer people, better kit, and a passport in the breast pocket.").all(&["force_review"]).not(&["fin_2"])
            .gives(&[R::Tech("professional_core"), R::Law(S::SelectiveService), R::Gain(E::Readiness, 10), R::Commander, R::Group(G::Farmers, -4)]).lean(4),
        focus("fin_road_runways", ARM, "Fighters on the Motorway", "airplane", 130, "The road is straight for three kilometres. The moose fence is higher than usual.").all(&["joint_command"])
            .gives(&[R::Gain(E::Air, 9), R::Gain(E::Readiness, 5), R::Toward("USA", 3)]).lean(6),
        focus("fin_peacekeepers", ARM, "A Sauna in Southern Lebanon", "globe", 110, "Built in the first week. By the second the other battalions had a rota.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Prestige, 5), R::World(3), R::Region("middle_east", 2)]).lean(8),
        focus("fin_stay_out", ARM, "Nobody's Ally, Nobody's Enemy", "shield", 100, "Three in four are against joining. The fourth is a retired colonel, and he writes letters.").any(&["fin_2", "fin_brigades"]).not(&["fin_apply"])
            .gives(&[R::Toward("RUS", 6), R::Gain(E::Approval, 5), R::Gain(E::Army, 4), R::Group(G::Civic, 3)]).lean(8),
        focus("fin_apply", ARM, "An Envelope for the Alliance", "envelope", 170, "It contains one page, many maps and the longest border anyone has ever offered them.").any(&["fin_2", "fin_brigades"]).not(&["fin_stay_out"])
            .gives(&[R::JoinOrg("nato"), R::Toward("USA", 10), R::Toward("RUS", -18), R::Gain(E::Approval, -9), R::Unrest(4)]).lean(-16),
    ],
    spirits: &[
        spirit("fin_two_captains", "Two Captains, One Boat", "users", "The president and the prime minister both fly to the summit. There is one chair.", &[(E::EnvoyEffect, -4), (E::InfluenceGain, -3)], End::Open).opening(),
        spirit("fin_dole", "Left Behind by the Boom", "door_open", "The slump ended years ago. The letter from the job centre still comes on Tuesdays.", &[(E::PublicMood, -1), (E::Income, -4)], End::Open).opening(),
        spirit("fin_north", "Vans Heading South", "truck", "The school in the north has nine pupils and a very good roof.", &[(E::Production, -1), (E::Income, -2)], End::Open).opening(),
    ],
    letters: &[
        letter("fin_warning", "A Bad Quarter", "The telephone maker has sold fewer telephones. People now want ones without buttons. The tax office rings the ministry, the ministry rings the town with the factory, and there it rings for a long time.", &[
            ("Retrain the whole town", &[R::Gain(E::Cash, -45), R::Group(G::Labour, 8), R::Gain(E::Research, 5), R::Unrest(-3)]),
            ("Lend the firm what it asks", &[R::Gain(E::Cash, -30), R::Factory(Good::Electronics), R::Group(G::Civic, -5), R::Legitimacy(-4)]),
            ("Firms come and go", &[R::Group(G::Labour, -9), R::Unrest(6), R::Gain(E::Approval, -5)]),
        ]),
        letter("fin_reactor_late", "The Weld on Page Nine Hundred", "The fifth reactor is three years behind. An inspector has found a weld that does not match its drawing, and then four hundred more. The builder offers a discount, a new date and a very long lunch.", &[
            ("Every weld again", &[R::Gain(E::Cash, -30), R::Legitimacy(6), R::Gain(E::Administration, 2)]),
            ("Take the discount", &[R::Gain(E::Cash, 25), R::Legitimacy(-7), R::Group(G::Civic, -6), R::Gain(E::EnergyCapacity, 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("fin_after_phone", ECO, "Start-up Support for Engineers", "rocket_launch", 160, "Offer premises and loans to engineers who leave the telephone industry and found firms of their own.").any(&["fin_all_in", "fin_baskets"]).needs(&[C::Year(2012)])
            .gives(&[R::Spirit("fin_founders"), R::Tech("research_parks"), R::Factory(Good::Services), R::Group(G::Professionals, 5)]).lean(10),
        focus("fin_cold_servers", ECO, "Cold Sea, Warm Computers", "cpu", 170, "An old paper mill now stores the world's holiday photographs. The heat goes into the swimming hall.").all(&["fin_tree"]).needs(&[C::Year(2011)])
            .gives(&[R::Tech("cloud_platforms"), R::Factory(Good::Services), R::Gain(E::Income, 5), R::Gain(E::EnergyCapacity, -3)]).lean(6),
        focus("fin_cave", ECO, "A Cave for a Hundred Thousand Years", "hourglass", 220, "The spent fuel goes four hundred metres down. The hard part is what to write on the door.").any(&["fin_reactor", "fin_wood"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("advanced_reactors"), R::Legitimacy(5), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -20)]).lean(6),
        focus("fin_basic_money", SOC, "Money Without a Form", "hand_coins", 150, "Two thousand people get a sum each month and are asked nothing. They find this suspicious.").any(&["fin_last_shop", "fin_newcomers"]).not(&["fin_activation"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Civic, 6), R::Group(G::Business, -5), R::Tech("social_statistics")]).lean(4),
        focus("fin_activation", SOC, "Four Applications a Month", "receipt", 100, "He has applied to be a dentist, a jockey and a bishop. The bishop wrote back.").any(&["fin_last_shop", "fin_newcomers"]).not(&["fin_basic_money"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::WorkTested), R::Gain(E::Income, 7), R::Group(G::Labour, -7), R::Unrest(3)]).lean(4),
        focus("fin_happiest", SOC, "The Happiest People, Officially", "smiley", 120, "The report came out again. Asked for a comment, the country said it was fine.").any(&["fin_campuses", "fin_one_campus"]).needs(&[C::Year(2018), C::Finished(20)])
            .gives(&[R::Spirit("fin_happy"), R::Gain(E::Prestige, 6), R::Legitimacy(4)]).lean(8),
        focus("fin_shelters", ARM, "Room for Everyone Below", "key", 160, "Under the city there is a second one: swimming pool, playground, blast doors. Children think it is for them.").any(&["fin_2", "fin_brigades"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Readiness, 7), R::Tech("hardened_state"), R::Service(B::CounterIntelligence, 6), R::Gain(E::Cash, -15)]).lean(6),
        focus("fin_new_wings", ARM, "The Next Fighter", "drone", 190, "Five makers, three rounds and one spreadsheet with eleven thousand rows.").all(&["fin_road_runways"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Air, 14), R::Gain(E::Cash, -35), R::Toward("USA", 5), R::Toward("RUS", -4)]).lean(6),
        focus("fin_door_open", ARM, "Apply for NATO Membership", "signature", 90, "Relations with Russia or the world situation have worsened enough to reopen the question of joining the alliance.").all(&["fin_stay_out"]).not(&["fin_manage"]).needs(&[C::Any(&[C::Cold("RUS", -20), C::TensionAbove(45)])])
            .gives(&[R::JoinOrg("nato"), R::Toward("USA", 10), R::Toward("GBR", 6), R::Toward("RUS", -15), R::Gain(E::Readiness, 5)]).lean(6),
        focus("fin_manage", ARM, "Stay Outside the Alliance", "hand_heart", 90, "Relations with Russia or the world situation have worsened. Remain outside the alliance and raise the defence budget instead.").all(&["fin_stay_out"]).not(&["fin_door_open"]).needs(&[C::Any(&[C::Cold("RUS", -20), C::TensionAbove(45)])])
            .gives(&[R::Gain(E::Army, 10), R::Gain(E::Cash, -25), R::Toward("RUS", 4), R::Spirit("fin_alone")]).lean(4),
    ],
    spirits: &[
        spirit("fin_founders", "Four Hundred Small Firms", "lightbulb", "Every one of them has a sauna, a hoodie and a plan for America.", &[(E::Research, 4), (E::Income, 6)], End::Years(10)),
        spirit("fin_happy", "Fine, Thanks", "smiley", "Contentment is measured each spring and not discussed.", &[(E::PublicMood, 1), (E::InfluenceGain, 4)], End::Years(10)),
        spirit("fin_alone", "On Our Own Feet", "shield_star", "The cellars are full, the boots are greased, the neighbours are quiet.", &[(E::Combat, 4), (E::PublicMood, 1)], End::Years(12)),
    ],
    letters: &[],
};
