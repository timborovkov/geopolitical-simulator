//! Myanmar. Background: military rule, an election result of 1990 never honoured, an
//! opposition leader in custody, ceasefires with some armed groups and war with others,
//! rice, timber and offshore gas, very little electricity, and larger neighbours on every
//! side. Minorities are described as people with rights; harm to them is never a reward.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "MMR",
    motto: "Between two giants, with the door ajar",
    limbs: ["Rice, Teak and Gas", "Village and Monastery", "The Council", "Giants Next Door", "Hills and Barracks"],
    trunk: [
        local("One Exchange Rate, Please", "The official one is six. The one in the tea shop is six hundred.", &[]),
        local("Four Hours a Day", "The generator hums, the shopkeeper prays.", &[]),
        local("The Rice Bowl of Asia, Again", "It was once. The old men remember the ships.", &[R::Factory(Good::Grain)]),
        local("Teak, Rubies and Beans", "Two of them are smuggled. Try taxing the third.", &[]),
        local("A Postbox for Complaints", "It fills slowly. People look over their shoulders.", &[]),
        local("Clerks Who Can Stay", "The capital's files are kept in the damp. So are the clerks.", &[]),
        local("Alms at Dawn", "Barefoot monks, one long line, and the whole street gives rice.", &[R::Group(G::Faith, 5)]),
        local("The Association of Neighbours", "Ten countries, one rule: never mention each other's troubles.", &[]),
        local("Golden Pagoda Diplomacy", "Guests take off their shoes. It evens things out.", &[R::Region("southeast_asia", 2)]),
        local("The Tea Shop Ears", "The man at the next table has been stirring for an hour.", &[]),
        local("How Many Battalions?", "Five hundred on paper. Some have more flags than men.", &[]),
        local("One Staff for the Hills", "Twelve regional commanders, each with a hotel.", &[R::Loyalty(3)]),
    ],
    late: super::late::MMR,
    own: &[
        focus("mmr_1", STA, "Roadmap to Discipline", "scales", 140, "Seven steps to a disciplined democracy. The word discipline appears first.").all(&["open_government"]).open(&[C::Rule(&[Regime::Military])]).not(&["mmr_iron"])
            .gives(&[R::Law(S::ApprovedLists), R::Legitimacy(7), R::Wing(Wing::Reform, 7), R::World(2)]).lean(8),
        focus("mmr_iron", STA, "The Council Stays", "fist", 100, "The army is father and mother, says the sign. The family has no say in it.").all(&["open_government"]).open(&[C::Rule(&[Regime::Military])]).not(&["mmr_1"])
            .gives(&[R::Loyalty(10), R::Service(B::CounterIntelligence, 10), R::Unrest(5), R::World(-3), R::Letter("mmr_monks", 1200)]),
        focus("mmr_lady", STA, "Unlock the House by the Lake", "key", 120, "The guard at the gate is told to go home. A crowd is already there.").all(&["mmr_1"]).open(&[C::Unelected])
            .gives(&[R::World(8), R::Gain(E::Approval, 7), R::Unrest(-6), R::Loyalty(-8), R::Toward("USA", 8), R::Toward("GBR", 8)]),
        focus("mmr_new_capital", STA, "A Capital in the Scrub", "buildings", 170, "At half past six one morning, chosen by astrologers, the ministries drive north.").any(&["mmr_iron", "mmr_1"]).open(&[C::Unelected]).needs(&[C::Year(2004)])
            .gives(&[R::Loyalty(7), R::Gain(E::Administration, 5), R::Gain(E::Cash, -40), R::Tech("trunk_routes")]),
        focus("mmr_civilian_rule", STA, "Twenty-Five Percent", "scroll", 190, "The chamber is elected. One quarter of it arrives in uniform.").all(&["mmr_lady"]).open(&[C::Unelected]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::ParliamentaryRule), R::Loyalty(-10), R::Wing(Wing::Reform, 8), R::World(6)]).lean(-4),
        focus("mmr_strongman", STA, "One General Too Many", "crown", 140, "Three generals share power. Then two. Then the portraits are changed.").all(&["mmr_iron"]).open(&[C::Rule(&[Regime::Military])])
            .gives(&[R::Law(S::PersonalRule), R::Loyalty(-8), R::Succession(-10), R::Group(G::Security, 5)]).lean(-12),
        focus("mmr_first_parliament", STA, "The First Real Parliament", "bank", 110, "Many of the new members know each other from prison.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Legitimacy(10), R::World(7), R::Spirit("mmr_thaw")]).lean(18),
        focus("mmr_barracks_back", STA, "Soldiers Back to Barracks", "medal", 160, "They hand over the ministries first, the breweries last.").all(&["mmr_first_parliament"]).open(&[C::Elected])
            .gives(&[R::Law(S::VolunteerArmy), R::Group(G::Security, -8), R::Legitimacy(6), R::Gain(E::Procurement, 8)]),
        focus("mmr_3", ECO, "Offshore Gas", "lightning", 160, "A flame on the dark sea, and buyers on two borders.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Factory(Good::Gas), R::Spirit("mmr_gas_money")]).lean(12),
        focus("mmr_light_villages", ECO, "Keep Some for the Villages", "lightbulb", 150, "The gas lights Bangkok. A little could light Bago.").all(&["mmr_3"]).not(&["mmr_pipe_north"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Gain(E::PublicMood, 1), R::Tech("combined_cycle")]).lean(4),
        focus("mmr_pipe_north", ECO, "Two Pipes to Yunnan", "drop", 160, "Eight hundred kilometres through other people's rice.").all(&["mmr_3"]).not(&["mmr_light_villages"])
            .gives(&[R::Treaty("CHN", D::Energy, D::Investment), R::Gain(E::Income, 14), R::Group(G::Farmers, -7), R::Unrest(4)]),
        focus("mmr_cronies", ECO, "Friends of the Regiment", "briefcase", 100, "One man owns the cement, the bank and the football club.").all(&["growth_compact"]).not(&["mmr_open_market"])
            .gives(&[R::Factory(Good::Steel), R::Loyalty(7), R::Group(G::Business, 5), R::Legitimacy(-4)]),
        focus("mmr_open_market", ECO, "A SIM Card for Everyone", "device_mobile", 160, "It used to cost two thousand dollars. Now it costs one, and everyone is on the telephone.").all(&["growth_compact"]).not(&["mmr_cronies"])
            .gives(&[R::Law(S::ManagedTrade), R::Tech("packet_networks"), R::Factory(Good::Services), R::Gain(E::Income, 9), R::Loyalty(-3)]),
        focus("mmr_forest", ECO, "Leave Some Teak Standing", "tree", 130, "The elephants haul logs. Offer them early retirement.").any(&["mmr_cronies", "mmr_open_market", "export_offensive"])
            .gives(&[R::Law(S::CleanAir), R::Gain(E::Prestige, 4), R::Group(G::Farmers, 4), R::World(2)]),
        focus("mmr_garments", ECO, "Sewing Machines by the River", "t_shirt", 150, "The bus leaves at five. By six, ten thousand needles are running.").any(&["mmr_open_market", "mmr_cronies"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Consumer), R::Group(G::Labour, 4)]).lean(4),
        focus("mmr_deep_harbour", ECO, "The Harbour on the Bay", "anchor", 200, "India to the west, China to the north. Both would like to help.").any(&["mmr_pipe_north", "mmr_garments"]).needs(&[C::Year(2013)])
            .gives(&[R::Project("great_port"), R::Offer("IND", Pact::Trade), R::Gain(E::Income, 6)]),
        focus("mmr_schools", SOC, "Reopen the Universities", "student", 130, "They were closed because students talk. They still do.").all(&["social_contract"]).not(&["mmr_quiet_campus"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3), R::Group(G::Professionals, 8), R::Loyalty(-4)]),
        focus("mmr_quiet_campus", SOC, "Distance Learning", "book", 80, "The further the students are from each other, the better they learn, says the ministry.").all(&["social_contract"]).not(&["mmr_schools"])
            .gives(&[R::Law(S::FaithSchools), R::Unrest(-4), R::Group(G::Professionals, -6), R::Group(G::Faith, 5)]),
        focus("mmr_all_peoples", SOC, "Citizens, All of Them", "users_four", 150, "A hundred and thirty-five peoples are on the official list. Some who were left off it live here too. Give them papers, land and a vote.").any(&["mmr_schools", "mmr_2"]).not(&["mmr_silence"])
            .gives(&[R::World(7), R::Infamy(-8), R::Unrest(-6), R::Group(G::Faith, -6), R::Foothold("BGD", 10), R::Legitimacy(5)]).lean(2),
        focus("mmr_silence", SOC, "Not on the Agenda", "eye_slash", 80, "Asked about the people without papers, the minister talks about the weather. The boats leave at night.").any(&["mmr_quiet_campus", "mmr_iron"]).not(&["mmr_all_peoples"])
            .gives(&[R::Loyalty(4), R::Infamy(6), R::World(-4), R::Unrest(5), R::Foothold("BGD", -10), R::Legitimacy(-4)]).lean(-14),
        focus("mmr_storm", SOC, "Ready for the Great Storm", "wind", 130, "Mangroves, radios, mounds of earth. The delta is as flat as a plate.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 4), R::Gain(E::Administration, 3), R::Letter("mmr_cyclone", 1500)]),
        focus("mmr_clinics", SOC, "A Midwife for Every Village", "first_aid", 150, "She has a bicycle, a bag and forty villages.").any(&["mmr_schools", "mmr_quiet_campus"])
            .gives(&[R::Law(S::WorkTested), R::Gain(E::PublicMood, 1), R::Tech("modern_pharmacology")]).lean(5),
        focus("mmr_dragon", WOR, "The Northern Giant", "handshake", 120, "He is generous. He keeps the receipts.").all(&["foreign_service"]).not(&["mmr_elephant"])
            .gives(&[R::Offer("CHN", Pact::Alliance), R::Treaty("CHN", D::Transit, D::Arms), R::Toward("IND", -5)]).lean(4),
        focus("mmr_elephant", WOR, "The Western Giant", "handshake", 130, "Same teachers, same tea, same railway gauge.").all(&["foreign_service"]).not(&["mmr_dragon"])
            .gives(&[R::Offer("IND", Pact::Trade), R::Treaty("IND", D::Investment, D::Trade), R::Toward("JPN", 6), R::Toward("CHN", -4)]),
        focus("mmr_neighbour_club", WOR, "Chair of the Club", "users_three", 130, "It is your turn. Several members hope you will be ill.").all(&["summit_circuit"])
            .gives(&[R::Foothold("THA", 10), R::Foothold("LAO", 12), R::Gain(E::Prestige, 4), R::Region("southeast_asia", 2)]),
        mission("mmr_sanctions_end", WOR, "Goods with a Label", "package", "Live without sanctions from any power.").any(&["mmr_lady", "mmr_first_parliament", "mmr_elephant"])
            .needs(&[C::NoSanctions]).gives(&[R::Gain(E::Income, 12), R::Factory(Good::Consumer), R::Gain(E::Prestige, 5)]),
        focus("mmr_tokyo", WOR, "Old Ties with Tokyo", "handshake", 120, "They forgave the debt and then built the thing the debt was for.").any(&["mmr_elephant", "mmr_neighbour_club"])
            .gives(&[R::Toward("JPN", 14), R::Offer("JPN", Pact::Trade), R::Tech("precision_engineering")]),
        mission("mmr_crossroads", WOR, "Crossroads of Asia", "path", "Hold trade agreements with three powers.").any(&["mmr_dragon", "mmr_elephant"])
            .needs(&[C::TradePartners(3)]).gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::Income, 7)]),
        focus("mmr_2", ARM, "Border Ceasefires", "handshake", 140, "Seventeen signatures, seventeen interpretations.").all(&["force_review"]).not(&["mmr_four_cuts"])
            .gives(&[R::EndSpirit("mmr_hill_wars"), R::Unrest(-7), R::Gain(E::Procurement, 6), R::Factory(Good::Metals)]).lean(12),
        focus("mmr_four_cuts", ARM, "Cut Food, Funds, News and Men", "fire", 110, "The villages in between pay for it. The hills do not forget, and neither will the world.").all(&["force_review"]).not(&["mmr_2"])
            .gives(&[R::Infamy(12), R::Unrest(10), R::World(-6), R::Gain(E::Army, 5), R::Gain(E::Combat, 2), R::Legitimacy(-6)]).lean(-16),
        focus("mmr_federal", ARM, "A Union of Equals", "map", 200, "The promise was made in a hill town in 1947. Keep it.").all(&["mmr_2"]).needs(&[C::Year(2008), C::UnrestBelow(35)])
            .gives(&[R::Spirit("mmr_union"), R::Legitimacy(10), R::Law(S::CommunityPolicing), R::Gain(E::Prestige, 6)]).lean(4),
        focus("mmr_guard_force", ARM, "New Caps for Old Rebels", "shield", 140, "Same men, same hills, a government salary.").any(&["mmr_2", "mmr_four_cuts"])
            .gives(&[R::Gain(E::Army, 8), R::Commander, R::Doctrine(Doctrine::Depth), R::Law(S::NationalService)]),
        focus("mmr_navy", ARM, "Boats for the Bay", "boat", 170, "The gas is at sea. Until now the navy preferred the river.").any(&["joint_command", "mmr_3"])
            .gives(&[R::Gain(E::Navy, 14), R::Factory(Good::Arms), R::Gain(E::Readiness, 6)]),
    ],
    spirits: &[
        spirit("mmr_hill_wars", "Fifty Years of Hill Wars", "fire", "Children in the east can tell a mortar by its cough.", &[(E::PublicMood, -1), (E::Procurement, -4)], End::Open).opening(),
        spirit("mmr_gas_money", "Gas Money", "gas_pump", "It goes into the books at the official rate. The rest goes elsewhere.", &[(E::Income, 12)], End::While(C::Exports(Good::Gas))),
        spirit("mmr_thaw", "The Thaw", "leaf", "The first uncensored newspaper sells out before breakfast.", &[(E::PublicMood, 2), (E::EnvoyEffect, 10), (E::Income, 6)], End::While(C::Elected)),
        spirit("mmr_union", "A Union of Equals", "users_four", "The road into the hills has no checkpoint. Drivers still slow down.", &[(E::PublicMood, 1), (E::Income, 10), (E::Procurement, 5)], End::Years(20)),
    ],
    letters: &[
        letter("mmr_monks", "Saffron in the Rain", "Fuel prices doubled overnight. Now ten thousand monks walk through the rain, bowls turned upside down.", &[
            ("Bring the prices down", &[R::Unrest(-8), R::Gain(E::Cash, -25), R::Group(G::Faith, 6), R::Loyalty(-4)]),
            ("Close the monasteries at night", &[R::Unrest(8), R::Group(G::Faith, -14), R::Infamy(8), R::World(-5), R::Legitimacy(-8)]),
        ]),
        letter("mmr_cyclone", "The Cyclone", "The delta is under water. Foreign ships with food and doctors wait beyond the horizon.", &[
            ("Let them land", &[R::World(5), R::Gain(E::Approval, 5), R::Loyalty(-4), R::Gain(E::Cash, -20)]),
            ("Refuse", &[R::World(-7), R::Gain(E::Approval, -8), R::Unrest(8), R::Infamy(6)]),
        ]),
    ],
};
