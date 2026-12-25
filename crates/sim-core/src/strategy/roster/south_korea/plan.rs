//! South Korea. Background: a divided peninsula with an armistice and no peace, a crash
//! in 1997 that broke some of the great family companies, presidents who may serve five
//! years once, parties that live from one region each, compulsory service for young men,
//! school days that end late in the evening, and nearly all fuel brought in by ship.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "KOR",
    motto: "A young democracy rebuilding after the crash",
    limbs: ["Chips, Ships and Industry", "School and Family Life", "The Five-Year Presidency", "North Korea and Neighbours", "The Armistice Line"],
    trunk: [
        local("Repay the Rescue Loans", "Return the money borrowed from the International Monetary Fund ahead of schedule.", &[]),
        local("Secure Fuel Imports", "Safeguard supplies for a country that imports nearly all of its energy.", &[]),
        local("Support Rice Farmers", "Keep rice prices high at home to protect small farms.", &[R::Group(G::Farmers, 4)]),
        local("Export Through Busan", "Expand container traffic and production of electronics for export.", &[R::Factory(Good::Electronics)]),
        local("Open Press Conferences", "Answer journalists' questions that have not been agreed in advance.", &[]),
        local("Civil Service Examinations", "Select officials through open and highly competitive examinations.", &[]),
        local("Support for the Unemployed", "Help those who lost their jobs in the financial crisis.", &[]),
        local("Active Trade Diplomacy", "Send trade missions to widen commercial contacts abroad.", &[]),
        local("Host East Asian Talks", "Invite regional governments to Seoul for regular meetings.", &[R::Region("east_asia", 2)]),
        local("The Intelligence Service", "Improve the collection of information on the North and on foreign threats.", &[]),
        local("Military Service", "Maintain twenty-six months of service for all able-bodied men.", &[]),
        local("Joint War Planning", "Bring the three services together under a single defence plan.", &[R::Commander]),
    ],
    late: LATE,
    own: &[
        focus("kor_one_term", STA, "A Single Five-Year Term", "hourglass", 100, "Use a term without re-election to carry out necessary but unpopular reforms.").all(&["open_government"]).open(&[C::Elected]).not(&["kor_two_terms"])
            .gives(&[R::Legitimacy(7), R::Gain(E::InfluenceGain, 5), R::Party(-6)]).lean(12),
        focus("kor_two_terms", STA, "Allow a Second Term", "calendar", 150, "Change the constitution so that a president may serve two terms of four years.").all(&["open_government"]).open(&[C::Elected]).not(&["kor_one_term"])
            .gives(&[R::Party(9), R::Gain(E::Administration, 4), R::Legitimacy(-3), R::Group(G::Civic, -4)]),
        focus("kor_barracks", STA, "Return to Democracy", "medal", 130, "End military rule and restore an elected presidency.").all(&["open_government"]).open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Legitimacy(10), R::Loyalty(-8), R::World(6), R::Toward("USA", 6)]).lean(8),
        focus("kor_article_seven", STA, "Relax the Security Law", "scales", 150, "Stop punishing people for reading or praising northern writings, against security advice.").all(&["civil_service"]).not(&["kor_keep_the_law"])
            .gives(&[R::Law(S::OpenRecords), R::Group(G::Civic, 9), R::Group(G::Security, -8), R::Toward("PRK", 5), R::Legitimacy(4)]).lean(6),
        focus("kor_keep_the_law", STA, "Keep the Security Law", "lock", 80, "Maintain strict rules against support for the North while its artillery threatens Seoul.").all(&["civil_service"]).not(&["kor_article_seven"])
            .gives(&[R::Service(B::CounterIntelligence, 9), R::Group(G::Security, 7), R::Group(G::Civic, -7), R::Toward("PRK", -5)]).lean(4),
        focus("kor_both_ends", STA, "A Cabinet of All Regions", "train", 120, "Appoint ministers from both the south-west and the south-east to reduce regional rivalry.").any(&["kor_one_term", "kor_two_terms", "kor_barracks"])
            .gives(&[R::EndSpirit("kor_hometowns"), R::Gain(E::Approval, 5), R::Unrest(-4), R::Party(-3)]).lean(8),
        focus("kor_move_ministries", STA, "Move Ministries South", "buildings", 200, "Relocate government offices to ease crowding in the capital region.").all(&["kor_both_ends"])
            .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::Income, 5), R::Gain(E::Cash, -35), R::Gain(E::Administration, 3)]),

        focus("kor_1", ECO, "Reform the Conglomerates", "scales", 160, "End mutual debt guarantees among group companies, despite resistance from their owners.").all(&["growth_compact"]).not(&["kor_champions"])
            .gives(&[R::EndSpirit("kor_crash"), R::Gain(E::Income, 9), R::Group(G::Business, -9), R::Unrest(3), R::Legitimacy(4)]).lean(10),
        focus("kor_champions", ECO, "Back the Conglomerates", "trophy", 110, "Support the largest groups with loans so that they can lead the recovery.").all(&["growth_compact"]).not(&["kor_1"])
            .gives(&[R::EndSpirit("kor_crash"), R::Law(S::NationalChampion), R::Gain(E::Production, 2), R::Group(G::Business, 8), R::Group(G::Civic, -6)]),
        focus("kor_chips", ECO, "Advanced Chip Factories", "cpu", 170, "Invest in the production of smaller and more powerful memory chips.").any(&["kor_1", "kor_champions"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Electronics), R::Tech("deep_submicron_chips")]).lean(12),
        focus("kor_3", ECO, "National Broadband Network", "wifi_high", 140, "Connect apartment blocks across the country to fast internet lines.").all(&["export_offensive"])
            .gives(&[R::Tech("broadband_networks"), R::Gain(E::Research, 3), R::Group(G::Professionals, 5)]).lean(14),
        focus("kor_ships", ECO, "Expand the Shipyards", "anchor", 160, "Increase capacity at the world's leading shipyards and the steelworks that supply them.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Steel), R::Gain(E::Navy, 5)]).lean(8),
        focus("kor_cards", ECO, "Promote Credit Cards", "receipt", 70, "Encourage spending on credit to revive demand, at the risk of high household debt.").all(&["export_offensive"])
            .gives(&[R::Gain(E::Cash, 35), R::Gain(E::Approval, 4), R::Letter("kor_cards", 900)]).lean(-6),
        focus("kor_open_rice", ECO, "Open the Rice Market", "grains", 140, "Allow more imported rice as trade rules require, against protest from farmers.").all(&["harvest_guarantee"]).not(&["kor_own_rice"])
            .gives(&[R::Law(S::OpenTrade), R::Gain(E::Income, 7), R::Group(G::Farmers, -10), R::Unrest(4), R::World(2)]),
        focus("kor_own_rice", ECO, "Protect Domestic Rice", "plant", 90, "Subsidise local farmers and restrict imports, at a cost to trade relations.").all(&["harvest_guarantee"]).not(&["kor_open_rice"])
            .gives(&[R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, 8), R::Gain(E::Cash, -20), R::World(-2)]),
        mission("kor_screens", ECO, "Electronics Export Drive", "device_mobile", "Export electronics with an industry level of twenty-four.").all(&["kor_chips"])
            .needs(&[C::Exports(Good::Electronics), C::Industry(Good::Electronics, 24)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 6)]),

        focus("kor_floor", SOC, "A Basic Living Standard", "hand_heart", 140, "Guarantee a minimum income to all poor households, including those able to work.").all(&["social_contract"])
            .gives(&[R::Law(S::UniversalCare), R::Unrest(-6), R::Group(G::Labour, 5), R::Gain(E::Cash, -20)]).lean(8),
        focus("kor_pills", SOC, "Doctors and Pharmacies", "pill", 130, "Stop doctors from selling the medicines they prescribe, although they threaten to strike.").all(&["kor_floor"])
            .gives(&[R::Law(S::NationalHealth), R::Group(G::Professionals, -7), R::Gain(E::PublicMood, 1), R::Tech("modern_pharmacology")]).lean(6),
        focus("kor_lights_out", SOC, "Limit Evening Cram Schools", "clock", 110, "Close private evening schools at ten to give children more rest.").any(&["kor_floor", "kor_3"]).not(&["kor_more_exams"])
            .gives(&[R::EndSpirit("kor_exam"), R::Gain(E::Approval, 5), R::Group(G::Professionals, -4)]).lean(6),
        focus("kor_more_exams", SOC, "Reward Exam Results", "student", 100, "Encourage hard study for university entrance, raising skills and stress alike.").any(&["kor_floor", "kor_3"]).not(&["kor_lights_out"])
            .gives(&[R::EndSpirit("kor_exam"), R::Gain(E::Research, 5), R::Gain(E::PublicMood, -1)]),
        focus("kor_family_head", SOC, "Reform Family Law", "house", 140, "Abolish the rule that makes a man the legal head of every family.").all(&["social_contract"])
            .gives(&[R::Law(S::EqualRights), R::Group(G::Civic, 8), R::Group(G::Faith, -6), R::Legitimacy(4)]).lean(4),
        focus("kor_soap_operas", SOC, "Television Drama Exports", "television", 130, "Support studios that sell their series across Asia.").all(&["kor_family_head"])
            .gives(&[R::Gain(E::Prestige, 7), R::Region("southeast_asia", 4), R::Foothold("UZB", 6), R::Gain(E::Income, 3)]).lean(10),

        focus("kor_2", WOR, "The Sunshine Policy", "handshake", 130, "Offer the North aid, tourism and talks to reduce tension on the peninsula.").all(&["foreign_service"]).not(&["kor_tit_for_tat"])
            .gives(&[R::Toward("PRK", 18), R::Talks(F::Korea, 16), R::Heat(F::Korea, -12), R::Gain(E::Cash, -25), R::Group(G::Security, -5)]).lean(10),
        focus("kor_tit_for_tat", WOR, "Strict Reciprocity", "arrows_left_right", 90, "Give aid to the North only in return for clear steps from Pyongyang.").all(&["foreign_service"]).not(&["kor_2"])
            .gives(&[R::Toward("PRK", -8), R::Toward("USA", 6), R::Toward("JPN", 5), R::Group(G::Security, 6), R::Heat(F::Korea, 4)]).lean(4),
        focus("kor_two_hundred", WOR, "Family Reunions", "users_three", 110, "Arrange meetings between relatives separated since the Korean War.").all(&["kor_2"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Prestige, 5), R::Heat(F::Korea, -6), R::Toward("PRK", 6)]).lean(8),
        focus("kor_zone", WOR, "A Joint Industrial Zone", "factory", 170, "Open factories in the North that combine southern capital with northern labour.").all(&["kor_two_hundred"])
            .gives(&[R::Factory(Good::Consumer), R::Toward("PRK", 10), R::Talks(F::Korea, 10), R::Letter("kor_wire", 1300)]).lean(4),
        focus("kor_japan", WOR, "World Cup with Japan", "flag", 120, "Use the tournament to be shared in 2002 to improve relations with Tokyo.").all(&["summit_circuit"]).not(&["kor_rocks"])
            .gives(&[R::Toward("JPN", 15), R::Gain(E::Prestige, 5), R::Region("east_asia", 3), R::Party(-3)]).lean(8),
        focus("kor_rocks", WOR, "Assert the Dokdo Claim", "mountains", 70, "Strengthen the presence on the disputed islets, straining relations with Japan.").all(&["summit_circuit"]).not(&["kor_japan"])
            .gives(&[R::Toward("JPN", -14), R::Party(8), R::Gain(E::Approval, 4), R::Group(G::Security, 4)]),
        focus("kor_yellow_sea", WOR, "Trade with China", "airplane", 140, "Help small firms to invest and sell across the Yellow Sea.").any(&["kor_japan", "kor_rocks"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Toward("CHN", 9), R::Gain(E::Income, 6)]).lean(8),
        mission("kor_quiet_line", WOR, "Calm on the Peninsula", "dove", "See the Korean peninsula cool below thirty, or settled.").any(&["kor_2", "kor_tit_for_tat"])
            .needs(&[C::Quiet(F::Korea, 30)]).gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Income, 8), R::World(4)]),

        focus("kor_own_command", ARM, "Wartime Command Transfer", "strategy", 160, "Take over command of Korean forces in war from the United States.").all(&["force_review"]).not(&["kor_shoulder"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Army, 8), R::Gain(E::Prestige, 4), R::Toward("USA", -5)]).lean(4),
        focus("kor_shoulder", ARM, "Joint Exercises with America", "handshake", 110, "Train regularly with American forces and share intelligence.").all(&["force_review"]).not(&["kor_own_command"])
            .gives(&[R::Toward("USA", 9), R::Treaty("USA", D::Intelligence, D::Basing), R::Gain(E::Readiness, 6), R::Group(G::Civic, -4)]).lean(8),
        focus("kor_blue_water", ARM, "An Ocean-Going Navy", "boat", 180, "Build destroyers and submarines that can protect distant trade routes.").all(&["joint_command"]).not(&["kor_guns_north"])
            .gives(&[R::Gain(E::Navy, 14), R::Tech("silent_submarines"), R::Toward("JPN", -3), R::Region("southeast_asia", 2)]),
        focus("kor_guns_north", ARM, "Forces Facing the North", "target", 150, "Concentrate artillery and aircraft against the threat from the North.").all(&["joint_command"]).not(&["kor_blue_water"])
            .gives(&[R::Gain(E::Army, 12), R::Gain(E::Air, 5), R::Heat(F::Korea, 6), R::Doctrine(Doctrine::Firepower)]).lean(6),
        focus("kor_howitzers", ARM, "Export Howitzers", "truck", 160, "Build artillery for foreign customers with fast delivery and reliable service.").any(&["kor_own_command", "kor_shoulder"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Procurement, 6), R::Gain(E::Income, 4), R::Toward("TUR", 5)]).lean(8),
        focus("kor_shorter", ARM, "Shorter Military Service", "suitcase", 90, "Reduce service by two months, which is popular but leaves a smaller army.").any(&["kor_own_command", "kor_shoulder"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Army, -4), R::Gain(E::PublicMood, 1), R::Group(G::Security, -4)]),
    ],
    spirits: &[
        spirit("kor_crash", "Effects of the 1997 Crisis", "trend_down", "Banks and companies still carry bad debts from the Asian financial crisis.", &[(E::Income, -7), (E::Production, -1)], End::Open).opening(),
        spirit("kor_hometowns", "Regional Rivalry", "map_pin", "Voters and appointments follow regional loyalty between south-west and south-east.", &[(E::InfluenceGain, -4)], End::Open).opening(),
        spirit("kor_exam", "Pressure of Examinations", "student", "A single entrance examination decides careers and puts families under strain.", &[(E::PublicMood, -1), (E::Research, 1)], End::Open).opening(),
    ],
    letters: &[
        letter("kor_cards", "The Credit Card Crisis", "Three million people can no longer repay their credit card debts. Many have used one card to pay for another. The largest card company will fail tomorrow unless it receives help.", &[
            ("Make the banks pay", &[R::Group(G::Business, -8), R::Gain(E::Income, -4), R::Unrest(-3), R::Legitimacy(4)]),
            ("Forgive small debts", &[R::Gain(E::Cash, -45), R::Gain(E::Approval, 6), R::Group(G::Business, 4), R::Legitimacy(-3)]),
        ]),
        letter("kor_wire", "Managers Held in the Zone", "After a political dispute, northern guards have closed the gate of the joint industrial zone. A hundred and twenty southern managers are held inside with little food.", &[
            ("Negotiate with Pyongyang", &[R::Toward("PRK", 6), R::Talks(F::Korea, 6), R::Gain(E::Approval, -4), R::Group(G::Security, -5)]),
            ("Cut power to the zone", &[R::Toward("PRK", -14), R::Heat(F::Korea, 9), R::Group(G::Security, 7), R::Gain(E::Income, -3)]),
        ]),
        letter("kor_square", "Candlelight Protests", "A small vigil has grown into a demonstration of a hundred thousand people with candles in the centre of Seoul. They accuse the government of ignoring the public. The protest is peaceful and shows no sign of ending.", &[
            ("Meet the protesters", &[R::Unrest(-9), R::Legitimacy(7), R::Party(-6), R::Group(G::Civic, 5)]),
            ("Block the streets", &[R::Unrest(6), R::Legitimacy(-8), R::Group(G::Security, 4), R::World(-2)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("kor_cradles", SOC, "Raise the Birth Rate", "house", 180, "Extend parental leave and childcare in answer to one of the world's lowest birth rates.").any(&["kor_pills", "kor_lights_out", "kor_more_exams"]).not(&["kor_new_neighbours"]).needs(&[C::Year(2012)])
            .gives(&[R::Law(S::FamilyLeave), R::Spirit("kor_first_steps"), R::Gain(E::Cash, -40), R::Group(G::Business, -4)]).lean(8),
        focus("kor_new_neighbours", SOC, "Support for Migrant Families", "globe", 160, "Offer language classes and equal rights to spouses and workers from abroad.").any(&["kor_pills", "kor_lights_out", "kor_more_exams"]).not(&["kor_cradles"]).needs(&[C::Year(2012)])
            .gives(&[R::Law(S::SkilledEntry), R::Foothold("VNM", 9), R::Gain(E::Production, 2), R::Unrest(3)]),
        focus("kor_boulevard", STA, "Accountability at the Top", "fire", 100, "Create an independent agency to investigate presidents and senior officials.").any(&["kor_article_seven", "kor_keep_the_law"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::WatchdogAgency), R::Letter("kor_square", 200), R::Legitimacy(4)]).lean(4),
        focus("kor_stage", SOC, "Pop Music Exports", "music", 150, "Promote Korean pop groups to audiences in the Americas and beyond.").all(&["kor_soap_operas"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Prestige, 10), R::Region("latin_america", 3), R::Gain(E::Income, 5), R::Toward("USA", 4)]).lean(10),
        focus("kor_batteries", ECO, "Electric Vehicle Batteries", "steering_wheel", 180, "Convert engine factories to batteries and electric cars, with some loss of jobs.").any(&["kor_chips", "kor_ships"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("grid_batteries"), R::Factory(Good::Vehicles), R::Factory(Good::Chemicals), R::Group(G::Labour, -3)]).lean(10),
        focus("kor_reactors", ECO, "Export Nuclear Reactors", "nuclear_plant", 200, "Build reactors at home and offer them to customers in the Middle East.").all(&["energy_security"]).not(&["kor_wind_sea"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::EnergyCapacity, 13), R::Region("middle_east", 3), R::Gain(E::Prestige, 4), R::Group(G::Civic, -5)]).lean(6),
        focus("kor_wind_sea", ECO, "Offshore Wind Power", "wind", 180, "Build wind farms off the south-west coast in agreement with local fishing communities.").all(&["energy_security"]).not(&["kor_reactors"]).needs(&[C::Year(2010)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 8), R::Group(G::Civic, 6)]),
        focus("kor_roof", ARM, "A Missile Defence Battery", "shield_star", 160, "Station an American missile defence system, although China objects strongly.").any(&["kor_shoulder", "kor_guns_north", "kor_blue_water"]).not(&["kor_no_roof"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("missile_defence"), R::Toward("USA", 6), R::Toward("CHN", -13), R::Gain(E::Income, -3)]).lean(4),
        focus("kor_no_roof", ARM, "Balance China and America", "waves", 90, "Avoid taking sides between the largest trading partner and the main ally.").any(&["kor_shoulder", "kor_guns_north", "kor_blue_water"]).not(&["kor_roof"]).needs(&[C::Year(2015)])
            .gives(&[R::Toward("CHN", 9), R::Toward("USA", -6), R::Region("southeast_asia", 4), R::Gain(E::Income, 3)]),
        focus("kor_one_day", WOR, "Reunification Fund", "vault", 210, "Save money for the high cost of a possible union with the North.").any(&["kor_zone", "kor_tit_for_tat"]).needs(&[C::Year(2018), C::Finished(20)])
            .gives(&[R::Spirit("kor_ready"), R::Talks(F::Korea, 12), R::Gain(E::Cash, -30), R::Gain(E::Prestige, 6)]),
    ],
    spirits: &[
        spirit("kor_first_steps", "Workplace Childcare", "tree", "More companies offer childcare, which helps young parents stay in work.", &[(E::PublicMood, 1), (E::Production, 1)], End::Years(12)),
        spirit("kor_ready", "Prepared for Unification", "suitcase", "Every ministry has plans for the first hundred days of a union with the North.", &[(E::EnvoyEffect, 8), (E::Covert, 4)], End::Years(10)),
    ],
    letters: &[],
};
