//! Poland. Background: ten years of steady growth after a hard change of economy, mines
//! and shipyards that cost more than they earn, two million small farms, four reforms
//! begun in one winter, an alliance joined in March 1999, talks with the European Union,
//! and a long eastern border that is soon to be the Union's own.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "POL",
    motto: "The border has moved often. The tea stays in the glass",
    limbs: ["Pits, Yards and Workshops", "Parish and Allotment", "Between Sejm and Palace", "West Door, East Window", "The White-and-Red Army"],
    trunk: [
        local("After the Shock", "Ten years ago vinegar was the only thing on the shelves. Now there are forty kinds.", &[]),
        local("Black Gold, Grey Snow", "Nine lights in ten burn coal. In January you can taste it.", &[]),
        local("Apples, Cabbage and Rye", "Two million farms, and each of them has one cow with a name.", &[R::Group(G::Farmers, 4)]),
        local("Windows for Berlin", "They leave by the lorryload across the Oder. Only the view is made in Germany.", &[R::Factory(Good::Consumer)]),
        local("The Round Table, Polished", "It is still the best piece of furniture in the state's possession.", &[R::Legitimacy(3)]),
        local("Sixteen Capitals, Not Forty-Nine", "More than thirty towns have lost a governor and kept the building.", &[]),
        local("Four Reforms in One Winter", "Schools, clinics, pensions and provinces. Nobody can say which queue is which.", &[]),
        local("A Desk for the Neighbours", "Seven neighbours, none of whom existed in the same shape fifteen years ago.", &[]),
        local("The Castle at Visegrád", "Three kings agreed on a trade road here in 1335. The minutes are short.", &[R::Region("europe", 3)]),
        local("The Cipher Bureau", "Once upon a time three students here read the most secret letters in Europe.", &[]),
        local("New Flag at the Barracks", "The tanks are from the old alliance, the forms from the new one.", &[]),
        local("Say It in English", "The sergeant has learned three hundred words. Forty of them are printable.", &[]),
    ],
    late: LATE,
    own: &[
        focus("pol_2", ECO, "Coal, Steel and Severance", "factory", 160, "The pits employ whole towns and lose money on every tonne.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("pol_pits"), R::Gain(E::Income, 8), R::Gain(E::Cash, -30), R::Letter("pol_barbara", 200)]).lean(12),
        focus("pol_retrain", ECO, "The Miner Learns to Bake", "student", 140, "Forty years old, eighteen underground. The first loaf is as hard as his last seam.").all(&["pol_2"]).not(&["pol_keep_pits"])
            .gives(&[R::Gain(E::Production, 2), R::Group(G::Labour, 4), R::Gain(E::Cash, -18), R::Tech("clean_production")]).lean(8),
        focus("pol_keep_pits", ECO, "Not One Shaft Less", "hammer", 90, "Ten thousand men in helmets have come to Warsaw to explain the matter. They have brought screws.").all(&["pol_2"]).not(&["pol_retrain"])
            .gives(&[R::Factory(Good::Coal), R::Group(G::Labour, 9), R::Gain(E::Income, -5), R::Gain(E::EnergyCapacity, 5), R::Group(G::Business, -5)]),
        focus("pol_zones", ECO, "The Meadow Behind the Pithead", "car", 170, "No tax for ten years, one railway siding, and a Japanese gentleman with a measuring tape.").any(&["pol_retrain", "pol_keep_pits"])
            .gives(&[R::Factory(Good::Vehicles), R::Factory(Good::Machinery), R::Group(G::Business, 5)]).lean(10),
        focus("pol_save_yards", ECO, "The Gate with the Flowers", "anchor_simple", 130, "Everything began at this shipyard gate. It would look bad if it ended here as well.").all(&["export_offensive"]).not(&["pol_sell_yards"])
            .gives(&[R::Factory(Good::Machinery), R::Group(G::Labour, 7), R::Gain(E::Cash, -28), R::Legitimacy(3)]),
        focus("pol_sell_yards", ECO, "Yachts Instead of Freighters", "sailboat", 130, "The new owners build boats for people who do not ask the price.").all(&["export_offensive"]).not(&["pol_save_yards"])
            .gives(&[R::Gain(E::Cash, 30), R::Factory(Good::Consumer), R::Group(G::Labour, -7), R::Gain(E::Income, 4)]),
        focus("pol_motorway", ECO, "A Motorway to Somewhere", "path", 200, "There is a piece of it here and a piece of it there. Between them there is a horse.").any(&["pol_zones", "export_offensive"])
            .gives(&[R::Project("motorway_ring"), R::Tech("container_logistics"), R::Gain(E::Income, 5), R::Gain(E::Cash, -30)]).lean(8),
        focus("pol_aircraft", ECO, "The Valley of Small Aeroplanes", "airplane", 170, "In the south-east every village has a man who can weld aluminium.").any(&["pol_zones", "pol_motorway"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Electronics), R::Tech("computer_aided_design")]),
        mission("pol_sofa", ECO, "Every Sofa in Europe", "house", "Sell more consumer goods than you buy, with an industry level of twenty-six.").all(&["export_offensive"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 26)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]),

        focus("pol_jobs", SOC, "One in Seven Without Work", "briefcase", 150, "The labour office has a new building. It is the largest employer in the district.").all(&["social_contract"])
            .gives(&[R::EndSpirit("pol_queue"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -22), R::Unrest(-4)]).lean(12),
        focus("pol_family_farm", SOC, "One Cow, Two Fields", "tractor", 120, "The field is eleven metres wide and a kilometre long. Grandfather would not hear of a hedge.").all(&["harvest_guarantee"]).not(&["pol_large_farm"])
            .gives(&[R::Law(S::LandReform), R::Group(G::Farmers, 9), R::Gain(E::Income, -4), R::Unrest(-4)]),
        focus("pol_large_farm", SOC, "Take Down the Fences", "tractor", 150, "Eleven neighbours, one combine harvester, and a silence at Sunday mass.").all(&["harvest_guarantee"]).not(&["pol_family_farm"])
            .gives(&[R::Factory(Good::Grain), R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, -7), R::Tech("precision_farming")]),
        focus("pol_open_files", SOC, "Read Your Own File", "file_text", 130, "The informer had the code name Gardener. He really was the gardener.").all(&["social_contract"]).not(&["pol_thick_line"])
            .gives(&[R::Legitimacy(6), R::Group(G::Civic, 5), R::Wing(Wing::OldGuard, -5), R::Unrest(4)]).lean(4),
        focus("pol_thick_line", SOC, "A Thick Line", "minus", 80, "What was, was. The archivist goes home early for the first time since 1956.").all(&["social_contract"]).not(&["pol_open_files"])
            .gives(&[R::Unrest(-5), R::Group(G::CivilService, 5), R::Group(G::Faith, -5), R::Gain(E::LegislativeSupport, 4)]),
        focus("pol_schools", SOC, "An Extra Year at the Same Desk", "graduation", 160, "They complained about the new schools. Then the test results came, and Finland rang.").any(&["pol_open_files", "pol_thick_line"])
            .gives(&[R::Tech("open_universities"), R::Gain(E::Research, 3), R::Group(G::Professionals, 5)]).lean(6),
        focus("pol_clinic", SOC, "A Doctor Before Christmas", "first_aid", 150, "The appointment is in fourteen months. The knee has been informed.").any(&["pol_jobs", "pol_schools"])
            .gives(&[R::Law(S::NationalHealth), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -5), R::Group(G::CivilService, 4)]),
        focus("pol_pulpit", SOC, "Sunday at Eleven", "church", 90, "The sermon was about humility and mentioned four ministers by name.").any(&["pol_family_farm", "pol_thick_line"])
            .gives(&[R::Law(S::TraditionalFamily), R::Group(G::Faith, 9), R::Party(6), R::Group(G::Civic, -6)]),

        focus("pol_two_keys", STA, "Two Keys to One Door", "key", 120, "The president has the veto, the premier the money. They meet in the corridor and are polite.").all(&["open_government"]).open(&[C::Elected])
            .gives(&[R::Gain(E::LegislativeSupport, 7), R::Gain(E::Administration, 3), R::Legitimacy(2)]).lean(6),
        focus("pol_provinces", STA, "Money for the Sixteen", "map_pin", 150, "Lublin has found out that it can sign a contract. Warsaw has found out from the newspaper.").all(&["civil_service"]).not(&["pol_warsaw_hand"])
            .gives(&[R::Law(S::FederalStates), R::Gain(E::Production, 1), R::Unrest(-3), R::Group(G::CivilService, -4)]).lean(4),
        focus("pol_warsaw_hand", STA, "One Hand on the Map", "hand_fist", 130, "A decision made in Warsaw reaches Rzeszów in three hours. The road takes six.").all(&["civil_service"]).not(&["pol_provinces"])
            .gives(&[R::Law(S::AppointedGovernors), R::Gain(E::Administration, 5), R::Party(7), R::Group(G::Civic, -5)]),
        focus("pol_watchdog", STA, "An Office Without a Nameplate", "detective", 140, "The first case is about lorries of spirit marked as windscreen fluid.").all(&["open_government"])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(5), R::Service(B::CounterIntelligence, 1), R::Party(-4)]).lean(5),
        focus("pol_uniform_news", STA, "The Newsreader Wears a Uniform", "television", 45, "On Sunday morning the children's programme does not come on. A general does.").open(&[C::Unelected])
            .gives(&[R::Spirit("pol_curfew"), R::Law(S::SecretPolice), R::World(-7), R::Unrest(7), R::Loyalty(6)]).lean(-10),
        focus("pol_table_again", STA, "Fetch the Table Again", "users_four", 90, "It is still in the palace, taken apart, with the instructions taped underneath.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 9), R::World(8), R::Group(G::Labour, 5)]).lean(20),

        focus("pol_1", WOR, "The Road to Brussels", "flag", 160, "Eighty thousand pages, and somewhere in them the permitted bend of a cucumber.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Administration, 4), R::Toward("DEU", 4), R::Toward("FRA", 3), R::Gain(E::EnvoyEffect, 5)]).lean(14),
        focus("pol_full_speed", WOR, "Close the Chapter, Any Chapter", "train", 150, "The negotiators sleep in the train. They have learned the Danish for sugar beet.").all(&["pol_1"]).not(&["pol_hard_bargain"])
            .gives(&[R::JoinOrg("eu"), R::Toward("DEU", 6), R::Gain(E::Income, 5), R::Group(G::Farmers, -7)]).lean(10),
        focus("pol_hard_bargain", WOR, "Not Without the Milk Quota", "scales", 160, "At four in the morning the other side finds another billion under the cushion.").all(&["pol_1"]).not(&["pol_full_speed"])
            .gives(&[R::JoinOrg("eu"), R::Gain(E::Cash, 30), R::Group(G::Farmers, 7), R::Party(6), R::Toward("FRA", -5), R::Toward("DEU", -3)]).lean(6),
        focus("pol_atlantic", WOR, "The Guarantor Across the Water", "handshake", 130, "Chicago has more pierogi than Kraków. This is also a foreign policy.").all(&["summit_circuit"]).not(&["pol_weimar"])
            .gives(&[R::Toward("USA", 9), R::Treaty("USA", D::Arms, D::Basing), R::Toward("RUS", -6), R::Toward("FRA", -4), R::Gain(E::Readiness, 4)]),
        focus("pol_weimar", WOR, "Three at Weimar", "users_three", 140, "Paris, Berlin, Warsaw. Two old friends and the one who sits between their coats.").all(&["summit_circuit"]).not(&["pol_atlantic"])
            .gives(&[R::Toward("FRA", 7), R::Toward("DEU", 7), R::Cohesion(6), R::Gain(E::Prestige, 4)]).lean(4),
        focus("pol_3", WOR, "The Eastern Neighbour", "compass", 150, "The best visa policy is a good bus timetable.").all(&["foreign_service"])
            .gives(&[R::Toward("UKR", 9), R::Foothold("LTU", 7), R::Foothold("BLR", 6), R::Gain(E::Prestige, 3)]).lean(12),
        focus("pol_radio_minsk", WOR, "A Transmitter Pointed East", "broadcast", 130, "Two hours of news and one of accordion. In Hrodna they turn the volume down, not off.").all(&["pol_3"])
            .gives(&[R::Foothold("BLR", 14), R::Toward("RUS", -6), R::Gain(E::Covert, 6)]),
        focus("pol_advocate", WOR, "Kyiv's Advocate", "gavel", 140, "In every meeting in Brussels one chair clears its throat and says: and Ukraine?").any(&["pol_full_speed", "pol_hard_bargain", "pol_radio_minsk"])
            .gives(&[R::Toward("UKR", 10), R::Offer("UKR", Pact::Trade), R::Toward("RUS", -4), R::Gain(E::InfluenceGain, 4)]).lean(6),
        mission("pol_four_crowns", WOR, "Host of the Middle", "crown_simple", "Hold three states of Europe in the sphere.").all(&["summit_circuit"])
            .needs(&[C::Region("europe", 3)]).gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::Prestige, 5), R::Region("europe", 3)]),

        focus("pol_professionals", ARM, "The Last Autumn Call-up", "t_shirt", 150, "His father was drunk for two days at the station. The son signs a contract and drives there himself.").all(&["force_review"]).not(&["pol_reserve"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 4), R::Gain(E::Army, -4), R::Gain(E::Approval, 3)]).lean(5),
        focus("pol_reserve", ARM, "A Rifle in Every District", "users", 120, "The pharmacist, the forester and two teachers. They know every ford on the river.").all(&["force_review"]).not(&["pol_professionals"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 8), R::Doctrine(Doctrine::Depth), R::Gain(E::Income, -4)]),
        focus("pol_fighters", ARM, "Forty-Eight New Aeroplanes", "airplane", 190, "The old ones need five hours of repair for one of flight. The new ones need five lawyers.").all(&["joint_command"])
            .gives(&[R::Gain(E::Air, 12), R::Gain(E::Cash, -35), R::Toward("USA", 5), R::Gain(E::Readiness, 4)]).lean(4),
        focus("pol_battalion", ARM, "A Battalion in Two Languages", "handshake", 130, "Poles and Ukrainians share a kitchen in Kosovo. The dispute about the beetroot soup is unresolved.").any(&["pol_professionals", "pol_reserve"])
            .gives(&[R::Commander, R::Toward("UKR", 6), R::Heat(F::Balkans, -6), R::Gain(E::Army, 4)]).lean(6),
    ],
    spirits: &[
        spirit("pol_pits", "The Weight of the Pits", "hammer", "Every tonne of coal is sold at a loss, and there are a great many tonnes.", &[(E::Income, -7), (E::Production, -1)], End::Open).opening(),
        spirit("pol_queue", "The Queue at the Labour Office", "users", "The economy grows every year, and so does the queue.", &[(E::PublicMood, -2), (E::InfluenceGain, -3)], End::Open).opening(),
        spirit("pol_curfew", "Milk at Six, Home at Ten", "clock", "Letters arrive open, with a stamp to say so.", &[(E::Covert, 10), (E::PublicMood, -4), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("pol_barbara", "Saint Barbara's Day", "The miners' band plays in front of the closed pit, in plumed hats, for its patron saint. The conductor has sent an invitation, a photograph of the pit in 1970 and a list of forty-one names of men who have found nothing yet.", &[
            ("Go, and bring forty-one contracts", &[R::Gain(E::Cash, -12), R::Group(G::Labour, 7), R::Gain(E::Approval, 4)]),
            ("Send a wreath and a brochure", &[R::Group(G::Labour, -5), R::Gain(E::Income, 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("pol_home_again", SOC, "Return Ticket from London", "suitcase", 170, "He went for a summer, stayed for nine years, and has forgotten the word for drizzle.").any(&["pol_jobs", "pol_schools"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::Production, 2), R::Group(G::Professionals, 6), R::Tech("cloud_platforms"), R::Gain(E::Cash, -20)]),
        focus("pol_five_hundred", SOC, "Five Hundred a Month", "hand_coins", 110, "The first transfer arrives on a Tuesday. By Wednesday the seaside is fully booked.").any(&["pol_jobs", "pol_pulpit"]).not(&["pol_dull_budget"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::FamilyLeave), R::Party(12), R::Gain(E::PublicMood, 2), R::Gain(E::Income, -9)]),
        focus("pol_dull_budget", ECO, "A Remarkably Dull Budget", "receipt", 130, "All of Europe is in recession. Here the finance minister apologises for a lack of news.").any(&["pol_zones", "pol_motorway"]).not(&["pol_five_hundred"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Prestige, 4), R::Gain(E::Approval, -4)]),
        focus("pol_robes_stand", STA, "The Judges Walk in Silence", "scales", 120, "A thousand robes in a cold street, and nobody shouting. The street has seldom been so loud.").any(&["pol_two_keys", "pol_watchdog"]).not(&["pol_robes_bend"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::IndependentCourts), R::Legitimacy(7), R::Toward("DEU", 4), R::Party(-5)]).lean(6),
        focus("pol_robes_bend", STA, "The Judges Retire Early", "gavel", 90, "Thanked for their service at sixty-five, at sixty, and then by name.").any(&["pol_warsaw_hand", "pol_pulpit"]).not(&["pol_robes_stand"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::LoyalCourts), R::Gain(E::Administration, 4), R::Legitimacy(-7), R::Toward("DEU", -6), R::Toward("FRA", -6), R::Cohesion(-6)]).lean(-14),
        focus("pol_flank", ARM, "The Long Flank", "shield_chevron", 180, "A gap of a hundred kilometres between two borders. The storks have been told to expect company.").any(&["pol_fighters", "pol_battalion"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Army, 9), R::Tech("early_warning_radar"), R::Foothold("LTU", 8), R::Foothold("EST", 5), R::Gain(E::Cash, -30)]).lean(8),
        focus("pol_chimneys", ECO, "What the Stove Eats", "wind", 160, "In winter the town app shows a red face with a mask. The grandmothers burn what is there.").any(&["pol_retrain", "pol_clinic"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::CleanAir), R::Tech("wind_farms"), R::Gain(E::PublicMood, 1), R::Group(G::Labour, -4)]),
        focus("pol_atom", ECO, "A Reactor on the Dunes", "nuclear_plant", 210, "The first one was cancelled in 1990 with the foundations dug. Anglers use the pit.").any(&["energy_security", "pol_keep_pits"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("advanced_reactors"), R::Gain(E::EnergyCapacity, 9), R::Gain(E::Cash, -45), R::Toward("USA", 3)]),
        focus("pol_twenty", WOR, "A Chair Among the Twenty", "trophy", 200, "The economy has tripled since the empty shelves. The vinegar is now organic.").any(&["pol_dull_budget", "pol_advocate", "pol_home_again"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("pol_golden_age"), R::Gain(E::Prestige, 8), R::Legitimacy(6)]),
    ],
    spirits: &[
        spirit("pol_golden_age", "The Quiet Golden Age", "star", "Nothing terrible has happened for a generation. People have begun to complain about parking.", &[(E::Income, 9), (E::PublicMood, 2)], End::Years(12)),
    ],
    letters: &[],
};
