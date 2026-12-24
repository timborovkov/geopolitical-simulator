//! South Korea. Background: a divided peninsula with an armistice and no peace, a crash
//! in 1997 that broke some of the great family companies, presidents who may serve five
//! years once, parties that live from one region each, compulsory service for young men,
//! school days that end late in the evening, and nearly all fuel brought in by ship.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "KOR",
    motto: "Hurry, hurry, and take your shoes off at the door",
    limbs: ["Chips, Ships and Family Firms", "School Until Eleven", "Five Years, Once", "Sun, Wind and Neighbours", "The Armistice Line"],
    trunk: [
        local("Pay Back the Rescue", "The lenders came with three suitcases and a list. Send both back early.", &[]),
        local("Lights for the Night Shift", "Nine tenths of the fuel comes by ship. The night shift does not care how.", &[]),
        local("Rice on the Terraces", "The rice costs four times what it costs elsewhere. Nobody says so at table.", &[R::Group(G::Farmers, 4)]),
        local("Containers from Busan", "Red ones, blue ones, forty hours, and the next ship is already waving.", &[R::Factory(Good::Electronics)]),
        local("Questions at the Press Club", "They used to be handed in beforehand. This year one was a surprise.", &[]),
        local("The Examination Never Ends", "Forty thousand sit the test for four hundred desks. The rest sit it again.", &[]),
        local("A Bowl for the Laid-off", "He leaves home each morning in a suit and sits in the park. The family knows.", &[]),
        local("Seventy New Name Cards", "Hold them with both hands, and read them before you put them away.", &[]),
        local("Hosts with Nine Side Dishes", "The delegations come for the talks and stay for the radish.", &[R::Region("east_asia", 2)]),
        local("The Hill Above the City", "On maps the hill is a park. The gardeners wear earpieces.", &[]),
        local("Every Man, Twenty-six Months", "He comes home thinner, punctual, and able to sleep standing.", &[]),
        local("One Table Under the Mountain", "Three services, one bunker and, since Tuesday, one map.", &[R::Commander]),
    ],
    late: LATE,
    own: &[
        focus("kor_one_term", STA, "Five Years and Not a Day More", "hourglass", 100, "Whoever may never run again can finally do something unpopular. There are plenty of ideas.").all(&["open_government"]).open(&[C::Elected]).not(&["kor_two_terms"])
            .gives(&[R::Legitimacy(7), R::Gain(E::InfluenceGain, 5), R::Party(-6)]).lean(12),
        focus("kor_two_terms", STA, "Four Years, and Four Again", "calendar", 150, "The proposal comes back with every president. So far it has outlived them all.").all(&["open_government"]).open(&[C::Elected]).not(&["kor_one_term"])
            .gives(&[R::Party(9), R::Gain(E::Administration, 4), R::Legitimacy(-3), R::Group(G::Civic, -4)]),
        focus("kor_barracks", STA, "The Tanks Stay in the Garage", "medal", 130, "Two generals have already ruled from this desk. Both were later tried in a very ordinary courtroom.").all(&["open_government"]).open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Legitimacy(10), R::Loyalty(-8), R::World(6), R::Toward("USA", 6)]).lean(8),
        focus("kor_article_seven", STA, "Article Seven", "scales", 150, "It punishes praise of the enemy. A student got ten months for a book the library lends out.").all(&["civil_service"]).not(&["kor_keep_the_law"])
            .gives(&[R::Law(S::OpenRecords), R::Group(G::Civic, 9), R::Group(G::Security, -8), R::Toward("PRK", 5), R::Legitimacy(4)]).lean(6),
        focus("kor_keep_the_law", STA, "Not While Their Guns Can Reach Us", "lock", 80, "The law is older than most of its readers. So is the artillery.").all(&["civil_service"]).not(&["kor_article_seven"])
            .gives(&[R::Service(B::CounterIntelligence, 9), R::Group(G::Security, 7), R::Group(G::Civic, -7), R::Toward("PRK", -5)]).lean(4),
        focus("kor_both_ends", STA, "A Cabinet from Both Ends of the Line", "train", 120, "The south-west votes one way, the south-east the other. The express train stops in both.").any(&["kor_one_term", "kor_two_terms", "kor_barracks"])
            .gives(&[R::EndSpirit("kor_hometowns"), R::Gain(E::Approval, 5), R::Unrest(-4), R::Party(-3)]).lean(8),
        focus("kor_move_ministries", STA, "Ministries Among the Rice Fields", "buildings", 200, "Half the country lives in one basin. Send the clerks south, and see who follows.").all(&["kor_both_ends"])
            .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::Income, 5), R::Gain(E::Cash, -35), R::Gain(E::Administration, 3)]),

        focus("kor_1", ECO, "Cut the Octopus's Arms", "scales", 160, "Every company in the house guarantees the debts of every other. Untie one knot and listen for the crash.").all(&["growth_compact"]).not(&["kor_champions"])
            .gives(&[R::EndSpirit("kor_crash"), R::Gain(E::Income, 9), R::Group(G::Business, -9), R::Unrest(3), R::Legitimacy(4)]).lean(10),
        focus("kor_champions", ECO, "Too Big for a Small Country", "trophy", 110, "The chairman bows deeply and leaves with a loan. His grandfather bowed in the same way.").all(&["growth_compact"]).not(&["kor_1"])
            .gives(&[R::EndSpirit("kor_crash"), R::Law(S::NationalChampion), R::Gain(E::Production, 2), R::Group(G::Business, 8), R::Group(G::Civic, -6)]),
        focus("kor_chips", ECO, "The Clean Room", "cpu", 170, "Dust is stopped at the door, and so are visitors, uncles and ministers.").any(&["kor_1", "kor_champions"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Electronics), R::Tech("deep_submicron_chips")]).lean(12),
        focus("kor_3", ECO, "A Line into Every Flat", "wifi_high", 140, "Grandmother asks what it is for. By the weekend she is playing cards with a stranger in Daegu.").all(&["export_offensive"])
            .gives(&[R::Tech("broadband_networks"), R::Gain(E::Research, 3), R::Group(G::Professionals, 5)]).lean(14),
        focus("kor_ships", ECO, "The Longest Shed in the World", "anchor", 160, "It has its own weather. A tanker is finished every week, and nobody waves any more.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Steel), R::Gain(E::Navy, 5)]).lean(8),
        focus("kor_cards", ECO, "A Credit Card on Every Corner", "receipt", 70, "They are handed out at the subway exit, with a free umbrella. No questions, no income, no problem.").all(&["export_offensive"])
            .gives(&[R::Gain(E::Cash, 35), R::Gain(E::Approval, 4), R::Letter("kor_cards", 900)]).lean(-6),
        focus("kor_open_rice", ECO, "Rice from Elsewhere", "grains", 140, "Four percent of the market, says the treaty. The tractors arrive in front of the Assembly at dawn.").all(&["harvest_guarantee"]).not(&["kor_own_rice"])
            .gives(&[R::Law(S::OpenTrade), R::Gain(E::Income, 7), R::Group(G::Farmers, -10), R::Unrest(4), R::World(2)]),
        focus("kor_own_rice", ECO, "Body and Soil Are One", "plant", 90, "It is on the poster, on the wrapper and on the tractor blocking the motorway.").all(&["harvest_guarantee"]).not(&["kor_open_rice"])
            .gives(&[R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, 8), R::Gain(E::Cash, -20), R::World(-2)]),
        mission("kor_screens", ECO, "In Every Pocket", "device_mobile", "Export electronics with an industry level of twenty-four.").all(&["kor_chips"])
            .needs(&[C::Exports(Good::Electronics), C::Industry(Good::Electronics, 24)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 6)]),

        focus("kor_floor", SOC, "A Floor Under Everyone", "hand_heart", 140, "Until now the poor were those who could not work. Now they are those who have no money.").all(&["social_contract"])
            .gives(&[R::Law(S::UniversalCare), R::Unrest(-6), R::Group(G::Labour, 5), R::Gain(E::Cash, -20)]).lean(8),
        focus("kor_pills", SOC, "Whoever Prescribes May Not Sell", "pill", 130, "The doctors close their practices for a week. The pharmacists try not to smile.").all(&["kor_floor"])
            .gives(&[R::Law(S::NationalHealth), R::Group(G::Professionals, -7), R::Gain(E::PublicMood, 1), R::Tech("modern_pharmacology")]).lean(6),
        focus("kor_lights_out", SOC, "Lights Out at Ten", "clock", 110, "Inspectors with torches stand outside the cram school. Behind the curtain somebody whispers an equation.").any(&["kor_floor", "kor_3"]).not(&["kor_more_exams"])
            .gives(&[R::EndSpirit("kor_exam"), R::Gain(E::Approval, 5), R::Group(G::Professionals, -4)]).lean(6),
        focus("kor_more_exams", SOC, "Four Hours' Sleep, You Pass", "student", 100, "Five hours, you fail. It is a proverb and a timetable.").any(&["kor_floor", "kor_3"]).not(&["kor_lights_out"])
            .gives(&[R::EndSpirit("kor_exam"), R::Gain(E::Research, 5), R::Gain(E::PublicMood, -1)]),
        focus("kor_family_head", SOC, "The Head of the Household", "house", 140, "By law it is the son, who is four. His mother needs his register to move flat.").all(&["social_contract"])
            .gives(&[R::Law(S::EqualRights), R::Group(G::Civic, 8), R::Group(G::Faith, -6), R::Legitimacy(4)]).lean(4),
        focus("kor_soap_operas", SOC, "The Rain Scene, Episode Sixteen", "television", 130, "He has an umbrella and an illness. In Hanoi and Tashkent the buses are empty at eight.").all(&["kor_family_head"])
            .gives(&[R::Gain(E::Prestige, 7), R::Region("southeast_asia", 4), R::Foothold("UZB", 6), R::Gain(E::Income, 3)]).lean(10),

        focus("kor_2", WOR, "The Sun and the Traveller", "handshake", 130, "Fertiliser, a tour ship and patience. The wind has been tried for fifty years.").all(&["foreign_service"]).not(&["kor_tit_for_tat"])
            .gives(&[R::Toward("PRK", 18), R::Talks(F::Korea, 16), R::Heat(F::Korea, -12), R::Gain(E::Cash, -25), R::Group(G::Security, -5)]).lean(10),
        focus("kor_tit_for_tat", WOR, "Nothing for Nothing", "arrows_left_right", 90, "One sack of rice, one answered letter. The accountant is pleased, the grandmother less so.").all(&["foreign_service"]).not(&["kor_2"])
            .gives(&[R::Toward("PRK", -8), R::Toward("USA", 6), R::Toward("JPN", 5), R::Group(G::Security, 6), R::Heat(F::Korea, 4)]).lean(4),
        focus("kor_two_hundred", WOR, "Two Hundred Families in One Hall", "users_three", 110, "She recognises him by the ear. They have been given three days, and lunch.").all(&["kor_2"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Prestige, 5), R::Heat(F::Korea, -6), R::Toward("PRK", 6)]).lean(8),
        focus("kor_zone", WOR, "Workshops Behind the Wire", "factory", 170, "Their hands, our machines, and a bus with curtains between the two.").all(&["kor_two_hundred"])
            .gives(&[R::Factory(Good::Consumer), R::Toward("PRK", 10), R::Talks(F::Korea, 10), R::Letter("kor_wire", 1300)]).lean(4),
        focus("kor_japan", WOR, "The Tournament for Two", "flag", 120, "Two hosts, one cup, and a very long discussion about whose name comes first on the ticket.").all(&["summit_circuit"]).not(&["kor_rocks"])
            .gives(&[R::Toward("JPN", 15), R::Gain(E::Prestige, 5), R::Region("east_asia", 3), R::Party(-3)]).lean(8),
        focus("kor_rocks", WOR, "A Postman for Two Rocks", "mountains", 70, "Two rocks, thirty policemen, one dog and now a postcode. Tokyo has asked for the address.").all(&["summit_circuit"]).not(&["kor_japan"])
            .gives(&[R::Toward("JPN", -14), R::Party(8), R::Gain(E::Approval, 4), R::Group(G::Security, 4)]),
        focus("kor_yellow_sea", WOR, "Lunch in Qingdao, Dinner at Home", "airplane", 140, "Ten thousand small firms have already crossed. The chamber of commerce has stopped counting.").any(&["kor_japan", "kor_rocks"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Toward("CHN", 9), R::Gain(E::Income, 6)]).lean(8),
        mission("kor_quiet_line", WOR, "Cranes Over the Line", "dove", "See the Korean peninsula cool below thirty, or settled.").any(&["kor_2", "kor_tit_for_tat"])
            .needs(&[C::Quiet(F::Korea, 30)]).gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Income, 8), R::World(4)]),

        focus("kor_own_command", ARM, "Whose Finger on the Map", "strategy", 160, "In wartime the orders would come in English. The generals have prepared a translation.").all(&["force_review"]).not(&["kor_shoulder"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Army, 8), R::Gain(E::Prestige, 4), R::Toward("USA", -5)]).lean(4),
        focus("kor_shoulder", ARM, "Shoulder to Shoulder", "handshake", 110, "The exercise has a new name every year. The mud is the old one.").all(&["force_review"]).not(&["kor_own_command"])
            .gives(&[R::Toward("USA", 9), R::Treaty("USA", D::Intelligence, D::Basing), R::Gain(E::Readiness, 6), R::Group(G::Civic, -4)]).lean(8),
        focus("kor_blue_water", ARM, "A Navy That Leaves the Coast", "boat", 180, "The first destroyer has come home from the other side of the world. The cook has learned Spanish.").all(&["joint_command"]).not(&["kor_guns_north"])
            .gives(&[R::Gain(E::Navy, 14), R::Tech("silent_submarines"), R::Toward("JPN", -3), R::Region("southeast_asia", 2)]),
        focus("kor_guns_north", ARM, "Every Barrel Faces North", "target", 150, "The staff knows the place of each of their guns. They know that we know.").all(&["joint_command"]).not(&["kor_blue_water"])
            .gives(&[R::Gain(E::Army, 12), R::Gain(E::Air, 5), R::Heat(F::Korea, 6), R::Doctrine(Doctrine::Firepower)]).lean(6),
        focus("kor_howitzers", ARM, "Howitzers with a Warranty", "truck", 160, "Delivered in eighteen months, painted as wished. The brochure has a telephone number that is answered.").any(&["kor_own_command", "kor_shoulder"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Procurement, 6), R::Gain(E::Income, 4), R::Toward("TUR", 5)]).lean(8),
        focus("kor_shorter", ARM, "Home Two Months Early", "suitcase", 90, "The mothers had asked for three. The generals had asked for the mothers to be quiet.").any(&["kor_own_command", "kor_shoulder"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Army, -4), R::Gain(E::PublicMood, 1), R::Group(G::Security, -4)]),
    ],
    spirits: &[
        spirit("kor_crash", "After the Crash", "trend_down", "In the winter of the crash people gave their wedding rings to the central bank. The bank still has the queue in its brochure.", &[(E::Income, -7), (E::Production, -1)], End::Open).opening(),
        spirit("kor_hometowns", "Which Town Are You From?", "map_pin", "It sounds like small talk. It is an opinion poll.", &[(E::InfluenceGain, -4)], End::Open).opening(),
        spirit("kor_exam", "The Day the Planes Wait", "student", "During the listening test no aircraft may land. The whole country holds its breath, and its horn.", &[(E::PublicMood, -1), (E::Research, 1)], End::Open).opening(),
    ],
    letters: &[
        letter("kor_cards", "Three Million Umbrellas", "Three million people can no longer pay. Most of them hold five cards and paid the first with the second. The largest card company opens tomorrow at nine, or it does not.", &[
            ("Make the banks carry it", &[R::Group(G::Business, -8), R::Gain(E::Income, -4), R::Unrest(-3), R::Legitimacy(4)]),
            ("Forgive the small debts", &[R::Gain(E::Cash, -45), R::Gain(E::Approval, 6), R::Group(G::Business, 4), R::Legitimacy(-3)]),
        ]),
        letter("kor_wire", "The Manager Is Not Allowed Home", "There has been a quarrel over a poster. The northern guards have closed the gate, and inside sit a hundred and twenty managers with two days of noodles.", &[
            ("Call Pyongyang and stay calm", &[R::Toward("PRK", 6), R::Talks(F::Korea, 6), R::Gain(E::Approval, -4), R::Group(G::Security, -5)]),
            ("Cut the power to the zone", &[R::Toward("PRK", -14), R::Heat(F::Korea, 9), R::Group(G::Security, 7), R::Gain(E::Income, -3)]),
        ]),
        letter("kor_square", "A Hundred Thousand Candles", "It began with a school class and a paper cup. Now the boulevard is a river of light from the gate to the river bridge. There is singing. Somebody is selling warm chestnuts, and nobody is going home.", &[
            ("Go down and listen", &[R::Unrest(-9), R::Legitimacy(7), R::Party(-6), R::Group(G::Civic, 5)]),
            ("Park containers across the street", &[R::Unrest(6), R::Legitimacy(-8), R::Group(G::Security, 4), R::World(-2)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("kor_cradles", SOC, "The Empty Maternity Ward", "house", 180, "The fewest children in the world, and the best prams. Someone should ask the parents.").any(&["kor_pills", "kor_lights_out", "kor_more_exams"]).not(&["kor_new_neighbours"]).needs(&[C::Year(2012)])
            .gives(&[R::Law(S::FamilyLeave), R::Spirit("kor_first_steps"), R::Gain(E::Cash, -40), R::Group(G::Business, -4)]).lean(8),
        focus("kor_new_neighbours", SOC, "The Mayor's Wife Is from Hue", "globe", 160, "In the village school every third child has a grandmother overseas. They win the spelling prize.").any(&["kor_pills", "kor_lights_out", "kor_more_exams"]).not(&["kor_cradles"]).needs(&[C::Year(2012)])
            .gives(&[R::Law(S::SkilledEntry), R::Foothold("VNM", 9), R::Gain(E::Production, 2), R::Unrest(3)]),
        focus("kor_boulevard", STA, "The Boulevard at Night", "fire", 100, "Presidents used to be afraid of the barracks. Now they are afraid of Saturdays.").any(&["kor_article_seven", "kor_keep_the_law"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::WatchdogAgency), R::Letter("kor_square", 200), R::Legitimacy(4)]).lean(4),
        focus("kor_stage", SOC, "Seven Boys and a Stadium", "music", 150, "They practise fourteen hours a day. In São Paulo people queue for a week to hear a language they do not speak.").all(&["kor_soap_operas"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Prestige, 10), R::Region("latin_america", 3), R::Gain(E::Income, 5), R::Toward("USA", 4)]).lean(10),
        focus("kor_batteries", ECO, "The Battery Is the Car", "steering_wheel", 180, "The old engine works closes. The new hall is quiet, white and three times as long.").any(&["kor_chips", "kor_ships"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("grid_batteries"), R::Factory(Good::Vehicles), R::Factory(Good::Chemicals), R::Group(G::Labour, -3)]).lean(10),
        focus("kor_reactors", ECO, "Reactors on Schedule", "nuclear_plant", 200, "It was finished on the day in the contract. Engineers from four countries came to see it.").all(&["energy_security"]).not(&["kor_wind_sea"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::EnergyCapacity, 13), R::Region("middle_east", 3), R::Gain(E::Prestige, 4), R::Group(G::Civic, -5)]).lean(6),
        focus("kor_wind_sea", ECO, "Windmills off the South-west", "wind", 180, "The seaweed growers want one free lane, and one free light bill.").all(&["energy_security"]).not(&["kor_reactors"]).needs(&[C::Year(2010)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 8), R::Group(G::Civic, 6)]),
        focus("kor_roof", ARM, "Melons Under the Radar", "shield_star", 160, "The farmers fear for their melons, Beijing for its secrets. The battery is parked on a golf course.").any(&["kor_shoulder", "kor_guns_north", "kor_blue_water"]).not(&["kor_no_roof"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("missile_defence"), R::Toward("USA", 6), R::Toward("CHN", -13), R::Gain(E::Income, -3)]).lean(4),
        focus("kor_no_roof", ARM, "Between Two Whales", "waves", 90, "The proverb is about a shrimp. This shrimp has a trade surplus with both.").any(&["kor_shoulder", "kor_guns_north", "kor_blue_water"]).not(&["kor_roof"]).needs(&[C::Year(2015)])
            .gives(&[R::Toward("CHN", 9), R::Toward("USA", -6), R::Region("southeast_asia", 4), R::Gain(E::Income, 3)]),
        focus("kor_one_day", WOR, "The Fund for the Day After", "vault", 210, "Economists have worked out what unity would cost. Then they asked for a glass of water.").any(&["kor_zone", "kor_tit_for_tat"]).needs(&[C::Year(2018), C::Finished(20)])
            .gives(&[R::Spirit("kor_ready"), R::Talks(F::Korea, 12), R::Gain(E::Cash, -30), R::Gain(E::Prestige, 6)]),
    ],
    spirits: &[
        spirit("kor_first_steps", "A Playground on the Roof", "tree", "The office tower has a slide. It leads to accounts.", &[(E::PublicMood, 1), (E::Production, 1)], End::Years(12)),
        spirit("kor_ready", "A Suitcase by the Door", "suitcase", "Every ministry has a drawer with a plan for the first hundred days. Some have dusted it.", &[(E::EnvoyEffect, 8), (E::Covert, 4)], End::Years(10)),
    ],
    letters: &[],
};
