//! Pakistan. Background: a military government three months old, a bomb eighteen months
//! old, sanctions for both, half the budget spent on debt and defence, one river system
//! that waters nearly everything, two languages of rule, many schools without teachers,
//! a war next door in Afghanistan and a line of control where soldiers died last summer.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "PAK",
    motto: "The general has a plan, and the plan has a general",
    limbs: ["Canals and Cotton", "Village and Mosque", "The Chief Executive's Desk", "Passes and Straits", "The Corps Commanders"],
    trunk: [
        local("Balance the Household", "Half goes to old debts, a third to the army. The rest is called development.", &[]),
        local("Less Load Shedding", "The timetable of the power cuts is the only one that is kept.", &[]),
        local("Water at the Last Field", "The canal is a hundred years old, and full only at the landlord's end.", &[R::Group(G::Farmers, 4)]),
        local("Footballs from Sialkot", "Every World Cup is stitched here. The team is still practising.", &[R::Factory(Good::Consumer)]),
        local("Letters to the Editor", "The censor was abolished. He sends his regards.", &[]),
        local("The District Officer's Bicycle", "He used to have a jeep. Now people stop him and ask.", &[]),
        local("Tea for Everyone in the Queue", "The dispensary opens at nine. The doctor, God willing, at eleven.", &[]),
        local("Friends in Need of Friends", "Several ambassadors return calls again. One even rings first.", &[]),
        local("Guests at the Guesthouse", "The marble is polished, the subject avoided.", &[R::Region("south_asia", 2)]),
        local("The House Without a Sign", "Everyone in the street knows which house. The milkman delivers twice.", &[]),
        local("Count the Divisions", "All present. Three of them also run a bakery.", &[]),
        local("One Room with Four Maps", "Until now each service had its own war.", &[R::Loyalty(3)]),
    ],
    late: LATE,
    own: &[
        focus("pak_1", STA, "Seven Points on Television", "television", 90, "Between two marches the general reads out seven points. The country counts along.").all(&["open_government"])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Approval, 4), R::Legitimacy(3)]).lean(12),
        focus("pak_accounts", STA, "The Accountability Bureau", "scales", 130, "The list of defaulters fills a page of the newspaper. Some are proud to be on it.").all(&["pak_1"]).not(&["pak_deal"])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(6), R::Gain(E::Cash, 25), R::Group(G::Business, -7), R::Party(-4)]).lean(8),
        focus("pak_deal", STA, "Clean Files for Clean Votes", "handshake", 80, "The file on the senator has been mislaid. The senator has found his convictions.").all(&["pak_1"]).not(&["pak_accounts"])
            .gives(&[R::Party(10), R::Loyalty(6), R::Legitimacy(-7), R::Group(G::Civic, -6)]).lean(-4),
        focus("pak_elections", STA, "October, as Promised", "calendar", 170, "The judges allowed three years. Somebody has kept the calendar.").any(&["pak_accounts", "pak_deal"]).open(&[C::Unelected]).not(&["pak_uniform"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Loyalty(-8), R::World(8), R::Legitimacy(8), R::Toward("USA", 6), R::Toward("GBR", 6)]).lean(10),
        focus("pak_uniform", STA, "Second Skin", "t_shirt", 110, "He calls the uniform his second skin. The constitution has a view on skins.").any(&["pak_accounts", "pak_deal"]).open(&[C::Unelected]).not(&["pak_elections"])
            .gives(&[R::Loyalty(10), R::Succession(8), R::World(-3), R::Unrest(4), R::Letter("pak_judge", 1400)]),
        focus("pak_two_terms", STA, "A Prime Minister Who Finishes", "gavel", 160, "Not one of them ever has. There is a photograph wall with a very quick rhythm.").open(&[C::Elected])
            .gives(&[R::Legitimacy(9), R::Gain(E::Approval, 6), R::Group(G::Security, -6), R::Law(S::ConstitutionalCourt)]).lean(16),
        focus("pak_barracks", STA, "Back Across the Parade Ground", "medal", 150, "They hand over the ministries. The golf course is a more difficult conversation.").all(&["pak_two_terms"]).open(&[C::Elected])
            .gives(&[R::Law(S::VolunteerArmy), R::Group(G::Security, -8), R::Gain(E::Procurement, 6), R::World(4)]),
        focus("pak_districts", STA, "Power to the Districts", "map_pin", 150, "The mayor gets the money, the policeman and the blame. The provinces get a headache.").all(&["civil_service"])
            .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::Administration, 3), R::Unrest(-4), R::Group(G::Farmers, 3)]).lean(6),

        focus("pak_paris", ECO, "A Pen in Paris", "signature", 140, "Nineteen creditors, one long table, and a debt that is allowed to grow old.").all(&["growth_compact"]).not(&["pak_own_feet"])
            .gives(&[R::EndSpirit("pak_debt"), R::Gain(E::Income, 11), R::Toward("USA", 5), R::Gain(E::Approval, -4)]).lean(12),
        focus("pak_own_feet", ECO, "Sell the Silver, Keep the Keys", "vault", 120, "A telephone company, a bank and half a steelworks. The keys stay on the general's desk.").all(&["growth_compact"]).not(&["pak_paris"])
            .gives(&[R::EndSpirit("pak_debt"), R::Gain(E::Cash, 60), R::Law(S::NationalChampion), R::Group(G::Labour, -7), R::Group(G::Business, 5)]),
        focus("pak_mills", ECO, "Twelve Million Spindles", "factory", 150, "Faisalabad hums in one key, day and night, except on Thursdays from two to four.").any(&["pak_paris", "pak_own_feet"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Consumer), R::Factory(Good::Machinery), R::Group(G::Labour, 3)]).lean(10),
        focus("pak_big_dam", ECO, "The Dam Everyone Has Marched Against", "waves", 200, "The engineers agree. The provinces agree as well: against.").all(&["energy_security"]).not(&["pak_3"])
            .gives(&[R::Gain(E::EnergyCapacity, 12), R::Gain(E::FoodCapacity, 6), R::Unrest(8), R::Gain(E::Cash, -30)]),
        focus("pak_3", ECO, "Line the Canals", "drop", 160, "Four litres in ten never reach a field. The frogs are doing well.").all(&["energy_security"]).not(&["pak_big_dam"])
            .gives(&[R::EndSpirit("pak_salt"), R::Tech("drip_irrigation"), R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, 6)]).lean(8),
        focus("pak_gas", ECO, "The Flame at Sui", "fire", 140, "It has lit Lahore since 1955. The village next to the wellhead cooks with wood.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Gain(E::EnergyCapacity, 5), R::Unrest(4), R::Letter("pak_sui", 600)]),
        focus("pak_truck_road", ECO, "The Painted Trucks", "truck", 150, "Peacocks, poets and film stars, at thirty kilometres an hour. Give them a road worthy of the paint.").all(&["export_offensive"])
            .gives(&[R::Tech("trunk_routes"), R::Gain(E::Income, 7), R::Factory(Good::Vehicles)]),
        mission("pak_cloth", ECO, "Dress the World", "t_shirt", "Export consumer goods with an industry level of thirty-three.").all(&["pak_mills"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 33)]).gives(&[R::Gain(E::Income, 11), R::Gain(E::Prestige, 3)]),

        focus("pak_ghost_schools", SOC, "Teachers for the Ghost Schools", "graduation", 150, "On paper there are nine thousand more schools than on the ground. The goats have been informed.").all(&["social_contract"])
            .gives(&[R::EndSpirit("pak_letters"), R::Law(S::NationalSchools), R::Gain(E::Research, 3), R::Gain(E::Cash, -20)]).lean(12),
        focus("pak_seminaries", SOC, "Arithmetic in the Seminary", "book", 140, "Everyone agrees on the arithmetic. The quarrel is over who signs the timetable.").all(&["pak_ghost_schools"]).not(&["pak_blind_eye"])
            .gives(&[R::Group(G::Faith, -9), R::Unrest(5), R::World(4), R::Service(B::CounterIntelligence, 6), R::Legitimacy(3)]).lean(4),
        focus("pak_blind_eye", SOC, "Our Friends with the Beards", "eye_slash", 80, "The colonel says they are useful. He has not asked them what they say about him.").all(&["pak_ghost_schools"]).not(&["pak_seminaries"])
            .gives(&[R::Foothold("AFG", 12), R::Group(G::Faith, 7), R::Infamy(5), R::World(-4), R::Letter("pak_mosque", 1500)]).lean(-8),
        focus("pak_women", SOC, "Four Witnesses", "scales", 130, "She went to the police to report a crime, and was charged with it. Change the law.").any(&["pak_seminaries", "pak_two_terms"])
            .gives(&[R::Law(S::EqualRights), R::Group(G::Civic, 9), R::Group(G::Faith, -8), R::World(4), R::Legitimacy(3)]).lean(4),
        focus("pak_health_workers", SOC, "Fifty Thousand Lady Health Workers", "first_aid", 140, "She knows every kitchen in the village, and every kitchen knows her.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Tech("modern_pharmacology"), R::Group(G::Labour, 4), R::Unrest(-3)]).lean(6),
        focus("pak_land", SOC, "Whose Field Is It?", "grains", 170, "Two reforms so far. After both of them the same families signed the register.").any(&["pak_health_workers", "pak_3"])
            .gives(&[R::Law(S::LandReform), R::Group(G::Farmers, -8), R::Gain(E::FoodCapacity, 5), R::Unrest(-6), R::Legitimacy(5)]),

        focus("pak_2", WOR, "A Friend Higher than the Mountains", "mountains", 130, "Four thousand seven hundred metres up, two sentries share a thermos.").all(&["foreign_service"])
            .gives(&[R::Toward("CHN", 10), R::Treaty("CHN", D::Investment, D::Arms), R::Gain(E::Army, 5)]).lean(14),
        focus("pak_phone_call", WOR, "Cooperate with Washington over Afghanistan", "device_mobile", 60, "The United States wants bases, overflights and an end to support for the government in Kabul. Accept in return for aid.").all(&["pak_2"]).not(&["pak_no_thanks"]).needs(&[C::Any(&[C::TensionAbove(30), C::Troubled(&["AFG"], 15)])])
            .gives(&[R::Toward("USA", 22), R::Gain(E::Cash, 60), R::Foothold("AFG", -16), R::Group(G::Faith, -9), R::Unrest(7)]).lean(4),
        focus("pak_no_thanks", WOR, "Refuse Foreign Bases", "fist", 90, "Decline any request for foreign bases or overflights.").all(&["pak_2"]).not(&["pak_phone_call"])
            .gives(&[R::Toward("USA", -14), R::Toward("IRN", 7), R::Toward("CHN", 5), R::Group(G::Faith, 7), R::Gain(E::Prestige, 4)]),
        focus("pak_bus", WOR, "The Bus to Delhi", "handshake", 140, "Eleven hours, two inspections, and a passenger who has not seen his sister since 1947.").all(&["summit_circuit"]).not(&["pak_line"])
            .gives(&[R::Toward("IND", 14), R::Talks(F::Kashmir, 20), R::Heat(F::Kashmir, -14), R::Group(G::Security, -5), R::Loyalty(-3)]).lean(4),
        focus("pak_line", WOR, "Never Forget the Line", "flag", 70, "The speech is the same each February. The audience knows where to clap.").all(&["summit_circuit"]).not(&["pak_bus"])
            .gives(&[R::Rivalry("IND"), R::Heat(F::Kashmir, 10), R::Loyalty(7), R::Group(G::Security, 7), R::Toward("IND", -10)]),
        focus("pak_gwadar", WOR, "A Harbour in the Desert", "anchor", 190, "Today there are fishing boats and a hotel with a view of where the port will be.").any(&["pak_phone_call", "pak_no_thanks", "pak_truck_road"])
            .gives(&[R::Project("great_port"), R::Offer("CHN", Pact::Trade), R::Region("eurasia", 3), R::Gain(E::Income, 5)]).lean(6),
        mission("pak_kashmir_calm", WOR, "Apples Across the Line", "dove", "See Kashmir cool below thirty, or settled.").all(&["pak_bus"])
            .needs(&[C::Quiet(F::Kashmir, 30)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Income, 10), R::World(4)]),

        focus("pak_strategic_plans", ARM, "Lock the Laboratory", "lock", 140, "The doctor has his own plane, his own guards and his own customers. Two of these must stop.").all(&["force_review"]).not(&["pak_bazaar"])
            .gives(&[R::Service(B::CounterIntelligence, 10), R::World(4), R::Infamy(-6), R::Toward("USA", 5), R::Gain(E::Readiness, 4)]).lean(12),
        focus("pak_bazaar", ARM, "The Doctor's Brochure", "suitcase", 90, "It is printed in colour, with an order form. Payment in missiles is accepted.").all(&["force_review"]).not(&["pak_strategic_plans"])
            .gives(&[R::Toward("PRK", 14), R::Toward("IRN", 8), R::Gain(E::Cash, 45), R::Infamy(16), R::World(-5), R::Letter("pak_confession", 900)]).lean(-20),
        focus("pak_tanks", ARM, "A Tank Called the Champion", "shield", 170, "The hull from Taxila, the drawings from a friend, the gun from another.").any(&["pak_strategic_plans", "pak_bazaar"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Army, 9), R::Doctrine(Doctrine::Firepower)]).lean(6),
        focus("pak_fighters", ARM, "Thunder over Kamra", "airplane", 180, "The other aircraft were paid for ten years ago. These will actually arrive.").all(&["joint_command"])
            .gives(&[R::Gain(E::Air, 14), R::Factory(Good::Arms), R::Toward("CHN", 4)]).lean(6),
        focus("pak_blue_helmets", ARM, "Ten Thousand Blue Helmets", "globe", 130, "In Sierra Leone the children know the Punjabi for good morning.").all(&["joint_command"])
            .gives(&[R::Commander, R::Region("africa", 3), R::Gain(E::Prestige, 5), R::Gain(E::Cash, 15)]),
    ],
    spirits: &[
        spirit("pak_debt", "Half for the Lenders", "receipt", "The finance minister knows the lenders' hotel better than his own office.", &[(E::Income, -8), (E::EnvoyEffect, -4)], End::Open).opening(),
        spirit("pak_letters", "Four in Ten Can Read", "book", "The ballot papers carry pictures: a tiger, an arrow, a kite, a lantern.", &[(E::Research, -2), (E::Production, -1)], End::Open).opening(),
        spirit("pak_salt", "Salt in the Fields", "grains", "The water came, stayed and left its salt. White fields, and no frost.", &[(E::PublicMood, -1)], End::Open).opening(),
    ],
    letters: &[
        letter("pak_judge", "The Judge Says No", "The Chief Justice was asked to resign over tea. He stayed seated. Outside, lawyers in black suits are filling the road from one end to the other.", &[
            ("Reinstate him", &[R::Legitimacy(9), R::Loyalty(-8), R::Law(S::IndependentCourts), R::Unrest(-6)]),
            ("Declare an emergency", &[R::Unrest(10), R::Legitimacy(-10), R::World(-6), R::Loyalty(5)]),
        ]),
        letter("pak_sui", "The Pipe Has a Hole", "At night somebody has blown up the gas line, the third time this month. An old tribal chief, educated at Oxford, sends you a poem and a list of demands.", &[
            ("A share of the royalties", &[R::Unrest(-9), R::Gain(E::Income, -5), R::Legitimacy(5)]),
            ("Send a brigade", &[R::Unrest(7), R::Infamy(4), R::Group(G::Security, 5), R::Gain(E::Cash, -10)]),
        ]),
        letter("pak_mosque", "Sticks and Books", "Students from a seminary in the middle of the capital have occupied a children's library. They carry sticks, and lately rifles. Shopkeepers are being given advice about music.", &[
            ("Talk until they are bored", &[R::Unrest(-3), R::Legitimacy(-6), R::Group(G::Faith, 4), R::Loyalty(-4)]),
            ("Clear the compound", &[R::Unrest(9), R::Group(G::Faith, -12), R::Loyalty(4), R::World(3)]),
        ]),
        letter("pak_confession", "Centrifuges in the Hold", "A ship was opened in the Mediterranean. The crates are labelled in your doctor's handwriting. Vienna and Washington would like to talk to him, and he is on every schoolbook.", &[
            ("Let him confess on television", &[R::Infamy(-8), R::Gain(E::Approval, -7), R::Toward("USA", 6), R::World(2)]),
            ("Deny it. He is a national hero", &[R::Infamy(10), R::World(-7), R::Party(6), R::Toward("USA", -12)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("pak_valley", ARM, "The Valley Without Barbers", "scales", 170, "First they closed the barbers, then the girls' schools. People ask how far the capital is. A hundred kilometres.").any(&["pak_blind_eye", "pak_seminaries"]).not(&["pak_valley_truce"]).needs(&[C::Year(2010)])
            .gives(&[R::Spirit("pak_cleared"), R::Gain(E::Army, -5), R::Unrest(6), R::Legitimacy(7), R::Toward("USA", 5)]).lean(4),
        focus("pak_valley_truce", ARM, "A Truce with the Radio Mullah", "broadcast", 90, "He gets the court and the frequency. He asks for the next valley as well.").any(&["pak_blind_eye", "pak_seminaries"]).not(&["pak_valley"]).needs(&[C::Year(2010)])
            .gives(&[R::Unrest(-4), R::Legitimacy(-9), R::World(-4), R::Group(G::Faith, 6), R::Group(G::Civic, -8)]),
        focus("pak_corridor", ECO, "The Corridor", "path", 210, "Three thousand kilometres from Kashgar to the sea. On the map it is already finished.").all(&["pak_gwadar"]).not(&["pak_many_doors"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::EnergyCapacity, 10), R::Treaty("CHN", D::Transit, D::Investment), R::Gain(E::Income, 7), R::Toward("IND", -6), R::Toward("USA", -4)]).lean(8),
        focus("pak_many_doors", ECO, "A Harbour with Many Doors", "door_open", 180, "Tehran, Muscat and Tokyo would like a pier each. Let them.").all(&["pak_gwadar"]).not(&["pak_corridor"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::OpenTrade), R::Region("eurasia", 4), R::Toward("IRN", 5), R::Toward("JPN", 7), R::Gain(E::Income, 6)]),
        focus("pak_flood", SOC, "Flood Protection on the Indus", "waves", 170, "The Indus floods regularly. Buy rescue boats, map the flood plain and improve warnings.").any(&["pak_big_dam", "pak_3"]).needs(&[C::Year(2010)])
            .gives(&[R::Tech("earth_observation"), R::Gain(E::Administration, 4), R::Gain(E::Cash, -25), R::Group(G::Farmers, 6), R::World(2)]),
        focus("pak_solar", ECO, "A Panel on Every Roof", "leaf", 160, "Nobody planned it. The bazaar simply began to sell them by weight.").any(&["pak_gas", "pak_big_dam", "pak_3"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 9), R::Group(G::Business, 4)]).lean(6),
        focus("pak_million_trees", SOC, "A Billion Trees, Counted", "tree", 180, "The auditor stands in a forest and asks to see the receipts.").any(&["pak_land", "pak_flood"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::CleanAir), R::Gain(E::Prestige, 5), R::Gain(E::FoodCapacity, 3), R::Group(G::Labour, 4)]),
        focus("pak_young_country", STA, "The Youngest Country in the Room", "student", 200, "Two in three have no memory of the coup. They have a telephone and an opinion.").any(&["pak_barracks", "pak_uniform", "pak_districts"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("pak_young"), R::Gain(E::Research, 4), R::Unrest(-6), R::Gain(E::Prestige, 5)]),
    ],
    spirits: &[
        spirit("pak_cleared", "The Road Is Open Again", "path", "The barber has hung his mirror back up. There is a crack in it.", &[(E::PublicMood, 1), (E::Covert, 5)], End::Years(8)),
        spirit("pak_young", "Sixty Percent Under Thirty", "users_three", "They queue for exams, for visas and for concerts.", &[(E::Production, 2), (E::Income, 6)], End::Years(12)),
    ],
    letters: &[],
};
