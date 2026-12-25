//! Turkey. Background: prices that rise by half each year, a lender's programme, a
//! candidate for the European Union, a military that has removed governments before,
//! a long conflict in the south-east that has just gone quiet, an earthquake whose tents
//! are still standing, and straits through which half the region's trade must pass.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "TUR",
    motto: "One foot on each bank, and tea in between",
    limbs: ["Lira and Looms", "House and Quarter", "Ankara", "Straits and Neighbours", "The General Staff"],
    trunk: [
        local("Steady the Lira", "The menu in the restaurant is written in pencil.", &[]),
        local("Keep the Stoves Warm", "Somebody else's gas, somebody else's valve, our winter.", &[]),
        local("Hazelnuts, Wheat and Tea", "Two thirds of the world's hazelnuts, and one very powerful cooperative.", &[R::Group(G::Farmers, 4)]),
        local("From the Loom to the World", "The label says Paris. The needle was in Denizli.", &[R::Factory(Good::Consumer)]),
        local("The Glass Counter", "For the first time the clerk can see the queue. He is surprised.", &[]),
        local("Exams, Not Uncles", "The uncle has telephoned twice. The marks stay as they are.", &[]),
        local("The Quarter Looks After Its Own", "The grocer keeps a list of who has not paid. He does not read it aloud.", &[]),
        local("Zero Quarrels Before Breakfast", "Eight neighbours. An ambitious programme.", &[]),
        local("Tea on the Bosphorus", "Two continents, one tablecloth.", &[R::Region("eurasia", 3)]),
        local("The Shoeshine Man", "He knows every shoe in the ministry quarter, and where it has been.", &[]),
        local("The Second Largest Army", "Larger than most of its allies' put together. It would like newer boots.", &[]),
        local("Four Stars and a Civilian", "The seating plan of the Security Council is moved by one chair.", &[]),
    ],
    late: LATE,
    own: &[
        focus("tur_1", ECO, "Six Zeros Too Many", "coins", 150, "A cup of tea costs as much as a house once did. Cut the zeros and keep the promise behind them.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("tur_inflation"), R::Gain(E::Approval, 3), R::Gain(E::Income, 5)]).lean(14),
        focus("tur_bank_doctor", ECO, "The Doctor from Washington", "bank", 130, "He arrives with one suitcase and fifteen laws. Fifteen days, he says.").all(&["tur_1"]).not(&["tur_own_way"])
            .gives(&[R::Law(S::IndependentBank), R::Gain(E::Income, 12), R::Gain(E::Approval, -6), R::Group(G::Labour, -5), R::Toward("USA", 4)]).lean(10),
        focus("tur_own_way", ECO, "No Strangers in the Till", "fist", 110, "The lenders are thanked for their advice and shown the view from the ferry.").all(&["tur_1"]).not(&["tur_bank_doctor"])
            .gives(&[R::Law(S::GuidedMarket), R::Gain(E::Approval, 6), R::Gain(E::Cash, -35), R::Toward("USA", -5), R::Factory(Good::Consumer)]),
        focus("tur_2", ECO, "Tigers of Anatolia", "factory", 160, "In Kayseri they pray early, work late and sell sofas to Germany.").any(&["tur_bank_doctor", "tur_own_way"])
            .gives(&[R::Spirit("tur_tigers"), R::Factory(Good::Machinery), R::Factory(Good::Consumer), R::Group(G::Business, 6)]).lean(10),
        focus("tur_cars", ECO, "A Van for Every Baker in Europe", "truck", 170, "Built in Bursa, sold in Lyon, dented in Rome.").all(&["export_offensive"]).any(&["tur_2", "tur_bank_doctor"])
            .gives(&[R::Factory(Good::Vehicles), R::Factory(Good::Steel), R::Offer("DEU", Pact::Trade)]),
        focus("tur_gap", ECO, "Twenty-Two Dams", "drop", 190, "Two rivers, seventeen power stations, one ancient town below the waterline.").all(&["energy_security"]).not(&["tur_old_town"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Gain(E::FoodCapacity, 5), R::World(-3), R::Unrest(4)]).lean(4),
        focus("tur_old_town", ECO, "Save the Town with the Caves", "church", 120, "Twelve thousand years old, and so far no planning permission.").all(&["energy_security"]).not(&["tur_gap"])
            .gives(&[R::Gain(E::Prestige, 5), R::Foothold("SYR", 8), R::Foothold("IRQ", 6), R::Group(G::Civic, 7), R::Tech("wind_farms")]),
        focus("tur_tunnel", ECO, "A Train Under the Bosphorus", "train", 210, "The diggers find a harbour, thirty-seven ships and eight thousand years. The train will be late.").any(&["tur_2", "tur_cars"]).needs(&[C::Year(2010)])
            .gives(&[R::Tech("high_speed_rail"), R::Gain(E::Income, 8), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -30)]),
        mission("tur_workshop", ECO, "Workshop of Two Continents", "gear_six", "Export consumer goods with an industry level of thirty-four.").all(&["tur_2"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 34)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::InfluenceGain, 4)]),

        focus("tur_quake", SOC, "Houses That Stay Standing", "house", 160, "On an August night seventeen thousand people died in forty-five seconds. The sand in the concrete came from the beach.").all(&["social_contract"])
            .gives(&[R::EndSpirit("tur_tents"), R::Gain(E::Administration, 4), R::Legitimacy(5), R::Gain(E::Cash, -30), R::Letter("tur_builders", 400)]).lean(14),
        focus("tur_headscarf", SOC, "Leave the Scarf to Her", "student", 100, "She has the best marks of her year. The porter has a list of permitted hats.").all(&["tur_quake"]).not(&["tur_secular"])
            .gives(&[R::Group(G::Faith, 10), R::Group(G::Security, -6), R::Law(S::OpenUniversities), R::Unrest(3)]),
        focus("tur_secular", SOC, "The Founder's Portrait", "seal", 90, "It hangs in every office, slightly above the clock.").all(&["tur_quake"]).not(&["tur_headscarf"])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Security, 6), R::Group(G::CivilService, 6), R::Group(G::Faith, -9)]),
        focus("tur_mothers", SOC, "A Word in the Mother Tongue", "chats", 140, "The song had been banned so long that everyone knew it by heart.").all(&["tur_quake"]).not(&["tur_one_tongue"])
            .gives(&[R::EndSpirit("tur_southeast"), R::Unrest(-8), R::Legitimacy(6), R::Group(G::Security, -6), R::World(3), R::Foothold("IRQ", 6)]).lean(6),
        focus("tur_one_tongue", SOC, "One Language on the Signposts", "map_pin", 80, "The villages have new names on the map. The postman uses the old ones.").all(&["tur_quake"]).not(&["tur_mothers"])
            .gives(&[R::Law(S::CentralRule), R::Unrest(6), R::Group(G::Security, 7), R::World(-3), R::Gain(E::Covert, 6)]).lean(-6),
        focus("tur_girls", SOC, "Come On Girls, to School", "graduation", 150, "The teacher goes from door to door, and has learned to like very sweet tea.").any(&["tur_mothers", "tur_headscarf", "tur_secular"])
            .gives(&[R::Tech("mass_schooling"), R::Gain(E::Research, 3), R::Gain(E::PublicMood, 1), R::Law(S::EqualRights)]).lean(4),
        focus("tur_health_card", SOC, "One Card for the Hospital", "first_aid", 160, "Until now there were five kinds of patient and six kinds of queue.").all(&["civil_service"])
            .gives(&[R::Law(S::NationalHealth), R::Party(9), R::Gain(E::Income, -5), R::Gain(E::PublicMood, 1)]),

        focus("tur_criteria", STA, "The Copenhagen Homework", "scroll", 170, "Thirty-five chapters. The first is about hens.").all(&["open_government"]).open(&[C::Elected]).not(&["tur_palace"])
            .gives(&[R::Law(S::FreePress), R::Law(S::EqualRights), R::Legitimacy(6), R::Toward("DEU", 5), R::Toward("FRA", 4), R::Group(G::Security, -5)]).lean(10),
        focus("tur_civilians", STA, "The Generals Move Down a Chair", "medal", 150, "The council still meets. The minutes are now read by people without epaulettes.").all(&["tur_criteria"])
            .gives(&[R::Law(S::CommunityPolicing), R::Legitimacy(6), R::Group(G::Security, -10), R::Party(6)]),
        focus("tur_palace", STA, "A House with a Thousand Rooms", "castle_turret", 160, "The architect asked how many. He was asked how many there were numbers for.").all(&["open_government"]).not(&["tur_criteria"])
            .gives(&[R::Law(S::PresidentialRule), R::Wing(Wing::OldGuard, 5), R::Gain(E::Administration, 5), R::Group(G::Civic, -8), R::Toward("DEU", -5)]).lean(-6),
        focus("tur_columns", STA, "The Columnist Retires", "newspaper", 80, "Eleven newspapers, one headline, all of them delighted.").any(&["tur_palace", "tur_one_tongue"]).not(&["tur_civilians"])
            .gives(&[R::Law(S::LicensedPress), R::Law(S::BulkCollection), R::Loyalty(5), R::World(-4), R::Unrest(-3)]).lean(-14),
        focus("tur_memorandum", STA, "Music on the Radio at Dawn", "broadcast", 45, "Marches, then a communique with a number. Everybody over forty knows the tune.").open(&[C::Unelected])
            .gives(&[R::Spirit("tur_curfew"), R::Law(S::SecretPolice), R::World(-7), R::Unrest(5), R::Loyalty(8)]).lean(-10),
        focus("tur_ballots_back", STA, "Ballot Boxes in Every Village", "flag_banner", 100, "Eighty in a hundred turn out. The rest are at a wedding.").open(&[C::Unelected]).needs(&[C::Legitimacy(30)])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 8), R::World(7), R::Loyalty(-6)]).lean(16),

        focus("tur_3", WOR, "The Bridge Works Both Ways", "path", 140, "Toll in both directions, and a policeman who waves at everybody.").all(&["foreign_service"])
            .gives(&[R::Region("eurasia", 6), R::Region("middle_east", 3), R::Gain(E::Prestige, 3), R::Gain(E::EnvoyEffect, 5)]).lean(12),
        focus("tur_brussels", WOR, "A Date, Please", "calendar", 170, "Forty years engaged. The family is beginning to ask.").all(&["tur_3"]).not(&["tur_east"])
            .gives(&[R::JoinOrg("eu"), R::Toward("DEU", 6), R::Toward("FRA", 5), R::Gain(E::Income, 5)]).lean(8),
        focus("tur_east", WOR, "The Other Window", "compass", 150, "It opens on Moscow, Tehran and Beijing. The draught is considerable.").all(&["tur_3"]).not(&["tur_brussels"])
            .gives(&[R::Toward("RUS", 12), R::Toward("IRN", 9), R::Toward("CHN", 7), R::Toward("USA", -8), R::Toward("DEU", -6)]).lean(-4),
        focus("tur_seismic", WOR, "Seismic Diplomacy", "hand_heart", 120, "When the ground shook here, their rescue teams came first. Three weeks later it shook there.").all(&["summit_circuit"]).not(&["tur_blue_line"])
            .gives(&[R::Foothold("GRC", 14), R::Foothold("CYP", 8), R::World(3), R::Gain(E::Prestige, 5)]).lean(12),
        focus("tur_blue_line", WOR, "The Line in the Aegean", "waves", 100, "Two rocks, eleven goats and four frigates.").all(&["summit_circuit"]).not(&["tur_seismic"])
            .gives(&[R::Gain(E::Navy, 8), R::World(-4), R::Party(8), R::Gain(E::Tension, 4)]).lean(-6),
        focus("tur_pipeline", WOR, "Baku, Tbilisi, Ceyhan", "gas_pump", 190, "One thousand seven hundred kilometres, three presidents, one tap by the sea.").any(&["tur_3", "tur_seismic"])
            .gives(&[R::Foothold("AZE", 12), R::Foothold("GEO", 12), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Income, 6), R::Heat(F::Caucasus, -6)]).lean(8),
        focus("tur_ararat", WOR, "Open the Gate at Kars", "door_open", 130, "The railway stops at a buffer with a tree growing through it. The mountain can be seen from both sides.").any(&["tur_seismic", "tur_mothers"])
            .gives(&[R::Foothold("ARM", 18), R::Foothold("AZE", -10), R::Talks(F::Caucasus, 16), R::Toward("FRA", 5), R::Group(G::Security, -4)]),
        mission("tur_cousins", WOR, "A Summit of Cousins", "users_three", "Hold three states of the former Soviet south in the sphere.").all(&["tur_3"])
            .needs(&[C::Region("eurasia", 3)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Prestige, 5), R::Factory(Good::Services)]),

        focus("tur_mehmetcik", ARM, "Every Son, Eighteen Months", "users", 100, "Drums at the bus station. The whole street has come, and an aunt with a cake.").all(&["force_review"]).not(&["tur_professionals"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 10), R::Legitimacy(3), R::Gain(E::Income, -4)]),
        focus("tur_professionals", ARM, "Fewer Boots, Better Boots", "gear", 150, "The general asks what the cooks will do. They will cook.").all(&["force_review"]).not(&["tur_mehmetcik"])
            .gives(&[R::Law(S::SelectiveService), R::Gain(E::Combat, 4), R::Gain(E::Army, -6), R::Doctrine(Doctrine::Manoeuvre)]),
        focus("tur_own_arms", ARM, "Made at Home, Down to the Screw", "rocket_launch", 180, "An embargo in the seventies was never forgotten. It became an industry.").any(&["tur_mehmetcik", "tur_professionals"])
            .gives(&[R::Factory(Good::Arms), R::Factory(Good::Arms), R::Gain(E::Procurement, 8)]).lean(8),
        focus("tur_ships", ARM, "A Corvette Named After an Island", "anchor", 170, "Designed in Istanbul, launched on time. The shipyard is still talking about it.").all(&["joint_command", "tur_own_arms"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::Navy, 12), R::Gain(E::Prestige, 3)]),
        focus("tur_mountain_brigades", ARM, "Brigades for the High Passes", "mountains", 130, "They read the snow like others read a newspaper.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Army, 5), R::Gain(E::Readiness, 6)]),
    ],
    spirits: &[
        spirit("tur_inflation", "Prices in Pencil", "percent", "Wages are paid on Friday and worth less on Monday. Everybody keeps marks under the mattress.", &[(E::Income, -8), (E::PublicMood, -2)], End::Open).opening(),
        spirit("tur_tents", "Tents by the Motorway", "house", "It is winter in Kocaeli, and thousands still live under canvas.", &[(E::PublicMood, -1), (E::Production, -2)], End::Open).opening(),
        spirit("tur_southeast", "The Quiet Mountains", "mountains", "The shooting has almost stopped. The checkpoints have not been told.", &[(E::Procurement, -5), (E::EnvoyEffect, -3)], End::Open).opening(),
        spirit("tur_tigers", "The Tigers", "trend_up", "Handshake at noon, delivery on Tuesday, no paper.", &[(E::Production, 2), (E::Income, 6)], End::Years(12)),
        spirit("tur_curfew", "Curfew", "clock", "The tea houses close at eight. The dominoes go on at home.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("tur_builders", "Sand from the Beach", "The inspectors have found four hundred new buildings with sea shells in the pillars. Eleven of the builders sit on town councils. Two are from your own party.", &[
            ("Pull them down, all of them", &[R::Legitimacy(8), R::Gain(E::Cash, -25), R::Party(-6), R::Group(G::Business, -6)]),
            ("Issue an amnesty and a stamp", &[R::Gain(E::Income, 5), R::Party(6), R::Legitimacy(-8), R::Group(G::Civic, -7)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("tur_drones", ARM, "The Student's Little Aeroplane", "drone", 190, "It began in a garage with a lawnmower engine. Now ambassadors ask for the price list.").all(&["tur_own_arms"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Factory(Good::Arms), R::Spirit("tur_drone_sales"), R::Foothold("AZE", 6)]),
        focus("tur_airport", ECO, "The Largest Airport Anybody Asked For", "airplane", 200, "The tulip on the control tower is visible from space, says the brochure.").any(&["tur_tunnel", "tur_cars"]).not(&["tur_gardens"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -45), R::Group(G::Labour, -4)]),
        focus("tur_gardens", SOC, "Six Hundred Trees", "tree", 120, "A small park, a large bulldozer, and on the third evening a man at a piano.").any(&["tur_girls", "tur_criteria"]).not(&["tur_airport"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::CleanAir), R::Group(G::Civic, 9), R::Unrest(-5), R::Group(G::Business, -4)]).lean(4),
        focus("tur_guests", SOC, "Reception of Refugees", "suitcase", 170, "A neighbouring state is in disorder. Admit the people who flee it and give them work permits.").any(&["tur_girls", "tur_health_card"]).not(&["tur_wall"]).needs(&[C::Troubled(&["SYR", "IRQ", "GEO"], 30)])
            .gives(&[R::Law(S::GuestWorkers), R::World(5), R::Foothold("SYR", 10), R::Gain(E::Income, -5), R::Letter("tur_brussels_cheque", 120)]),
        focus("tur_wall", SOC, "Border Wall", "barricade", 140, "A neighbouring state is in disorder. Build a concrete barrier along the southern border.").any(&["tur_one_tongue", "tur_mountain_brigades"]).not(&["tur_guests"]).needs(&[C::Troubled(&["SYR", "IRQ", "GEO"], 30)])
            .gives(&[R::Law(S::ClosedBorders), R::Gain(E::Readiness, 6), R::World(-4)]),
        focus("tur_reactor", ECO, "Four Towers by the Sea", "nuclear_plant", 210, "The engineers speak Russian, the fishermen speak plainly.").any(&["tur_gap", "tur_old_town"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Toward("RUS", 5), R::Gain(E::Cash, -30), R::Tech("wind_farms")]),
        focus("tur_rates", ECO, "An Argument with Arithmetic", "percent", 90, "The leader believes that high interest causes high prices. The economists have stopped blinking.").any(&["tur_own_way", "tur_palace"]).needs(&[C::Year(2018)])
            .gives(&[R::Law(S::TreasuryBank), R::Gain(E::Approval, 6), R::Gain(E::Income, -8), R::Party(7)]).lean(-14),
        focus("tur_centenary", STA, "A Hundred Years of the Republic", "confetti", 180, "One more candle, and a long look at who is standing round the cake.").any(&["tur_civilians", "tur_palace", "tur_ballots_back"]).needs(&[C::Year(2023), C::Finished(22)])
            .gives(&[R::Legitimacy(10), R::Gain(E::Prestige, 8), R::Unrest(-8), R::Spirit("tur_second_century")]),
    ],
    spirits: &[
        spirit("tur_drone_sales", "Everybody's Favourite Aeroplane", "drone", "Cheap, patient and never late.", &[(E::Combat, 4), (E::Income, 5)], End::Years(10)),
        spirit("tur_second_century", "The Second Century", "star", "The grandchildren get the day off school. They would like another.", &[(E::PublicMood, 2), (E::InfluenceGain, 6)], End::Years(10)),
    ],
    letters: &[
        letter("tur_brussels_cheque", "Six Billion Reasons", "Brussels offers money if the boats stop. It also offers visas, soon, in principle, subject to seventy-two conditions.", &[
            ("Take the money and watch the coast", &[R::Gain(E::Cash, 40), R::Toward("DEU", 6), R::Group(G::Civic, -4)]),
            ("Decline, politely", &[R::Gain(E::Prestige, 4), R::Toward("DEU", -7), R::Party(5)]),
        ]),
    ],
};
