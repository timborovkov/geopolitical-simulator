//! Turkey. Background: prices that rise by half each year, a lender's programme, a
//! candidate for the European Union, a military that has removed governments before,
//! a long conflict in the south-east that has just gone quiet, an earthquake whose tents
//! are still standing, and straits through which half the region's trade must pass.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "TUR",
    motto: "A regional power between Europe and Asia",
    limbs: ["Lira and Industry", "Society and Welfare", "Government in Ankara", "Straits and Neighbours", "The General Staff"],
    trunk: [
        local("Stabilise the Lira", "Slow the rise in prices so that wages and savings keep their value.", &[]),
        local("Secure Winter Gas Supply", "Maintain imports and storage so that homes stay warm in winter.", &[]),
        local("Hazelnuts, Wheat and Tea", "Support the farm cooperatives behind Turkey's main export crops.", &[R::Group(G::Farmers, 4)]),
        local("Textile Exports", "Expand the clothing and fabric industry that supplies European brands.", &[R::Factory(Good::Consumer)]),
        local("Transparent Public Offices", "Redesign public offices so that citizens can follow how their requests are handled.", &[]),
        local("Merit-Based Recruitment", "Hire civil servants by examination instead of personal connections.", &[]),
        local("Neighbourhood Solidarity", "Support local associations that help poor families in the growing cities.", &[]),
        local("Improve Neighbourly Ties", "Reduce old disputes with the countries along Turkey's borders.", &[]),
        local("Host Talks in Istanbul", "Invite leaders from Europe and Asia to regional meetings on the Bosphorus.", &[R::Region("eurasia", 3)]),
        local("Street-Level Informants", "Build a network of contacts around ministries and embassies.", &[]),
        local("Maintain NATO's Eastern Army", "Keep the alliance's second largest army equipped and ready.", &[]),
        local("National Security Council", "Coordinate the generals and the civilian government in regular meetings.", &[]),
    ],
    late: LATE,
    own: &[
        focus("tur_1", ECO, "Currency Reform", "coins", 150, "Remove six zeros from the lira and restore trust in the currency by controlling inflation.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("tur_inflation"), R::Gain(E::Approval, 3), R::Gain(E::Income, 5)]).lean(14),
        focus("tur_bank_doctor", ECO, "The Bank Rescue Programme", "bank", 130, "Bring in an international economist, free the central bank and accept painful spending cuts.").all(&["tur_1"]).not(&["tur_own_way"])
            .gives(&[R::Law(S::IndependentBank), R::Gain(E::Income, 12), R::Gain(E::Approval, -6), R::Group(G::Labour, -5), R::Toward("USA", 4)]).lean(10),
        focus("tur_own_way", ECO, "A Home-Grown Recovery", "fist", 110, "Reject foreign lenders' conditions and support industry with state money instead.").all(&["tur_1"]).not(&["tur_bank_doctor"])
            .gives(&[R::Law(S::GuidedMarket), R::Gain(E::Approval, 6), R::Gain(E::Cash, -35), R::Toward("USA", -5), R::Factory(Good::Consumer)]),
        focus("tur_2", ECO, "Industry in Anatolia", "factory", 160, "Support family firms in cities such as Kayseri that export furniture and machinery.").any(&["tur_bank_doctor", "tur_own_way"])
            .gives(&[R::Spirit("tur_tigers"), R::Factory(Good::Machinery), R::Factory(Good::Consumer), R::Group(G::Business, 6)]).lean(10),
        focus("tur_cars", ECO, "Commercial Vehicle Exports", "truck", 170, "Build vans and lorries in Bursa for customers across Europe.").all(&["export_offensive"]).any(&["tur_2", "tur_bank_doctor"])
            .gives(&[R::Factory(Good::Vehicles), R::Factory(Good::Steel), R::Offer("DEU", Pact::Trade)]),
        focus("tur_gap", ECO, "Dams on the Euphrates", "drop", 190, "Complete twenty-two dams for power and irrigation, despite flooded towns and foreign protest.").all(&["energy_security"]).not(&["tur_old_town"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Gain(E::FoodCapacity, 5), R::World(-3), R::Unrest(4)]).lean(4),
        focus("tur_old_town", ECO, "Protect Ancient Hasankeyf", "church", 120, "Cancel the dam that would flood an ancient town and invest in wind power instead.").all(&["energy_security"]).not(&["tur_gap"])
            .gives(&[R::Gain(E::Prestige, 5), R::Foothold("SYR", 8), R::Foothold("IRQ", 6), R::Group(G::Civic, 7), R::Tech("wind_farms")]),
        focus("tur_tunnel", ECO, "Rail Tunnel at the Bosphorus", "train", 210, "Connect the European and Asian railways under the strait, a slow and costly project.").any(&["tur_2", "tur_cars"]).needs(&[C::Finished(13)])
            .gives(&[R::Tech("high_speed_rail"), R::Gain(E::Income, 8), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -30)]),
        mission("tur_workshop", ECO, "Consumer Goods Exports", "gear_six", "Export consumer goods with an industry level of thirty-four.").all(&["tur_2"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 34)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::InfluenceGain, 4)]),

        focus("tur_quake", SOC, "Earthquake-Safe Housing", "house", 160, "Rebuild after the earthquake of August 1999, which killed about seventeen thousand people, and enforce building rules.").all(&["social_contract"])
            .gives(&[R::EndSpirit("tur_tents"), R::Gain(E::Administration, 4), R::Legitimacy(5), R::Gain(E::Cash, -30), R::Letter("tur_builders", 400)]).lean(14),
        focus("tur_headscarf", SOC, "Headscarves on Campus", "student", 100, "Let women wear headscarves at university, against the wishes of the military.").all(&["tur_quake"]).not(&["tur_secular"])
            .gives(&[R::Group(G::Faith, 10), R::Group(G::Security, -6), R::Law(S::OpenUniversities), R::Unrest(3)]),
        focus("tur_secular", SOC, "Defend Secular Education", "seal", 90, "Keep religion out of schools and offices, in line with the republic's founding principles.").all(&["tur_quake"]).not(&["tur_headscarf"])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Security, 6), R::Group(G::CivilService, 6), R::Group(G::Faith, -9)]),
        focus("tur_mothers", SOC, "Kurdish Language Rights", "chats", 140, "Allow broadcasts and lessons in Kurdish to ease the conflict in the south-east.").all(&["tur_quake"]).not(&["tur_one_tongue"])
            .gives(&[R::EndSpirit("tur_southeast"), R::Unrest(-8), R::Legitimacy(6), R::Group(G::Security, -6), R::World(3), R::Foothold("IRQ", 6)]).lean(6),
        focus("tur_one_tongue", SOC, "One Official Language", "map_pin", 80, "Permit only Turkish in schools and public offices, which deepens tension in the south-east.").all(&["tur_quake"]).not(&["tur_mothers"])
            .gives(&[R::Law(S::CentralRule), R::Unrest(6), R::Group(G::Security, 7), R::World(-3), R::Gain(E::Covert, 6)]).lean(-6),
        focus("tur_girls", SOC, "Schooling for Girls", "graduation", 150, "Send teachers to visit families so that more girls attend and complete school.").any(&["tur_mothers", "tur_headscarf", "tur_secular"])
            .gives(&[R::Tech("mass_schooling"), R::Gain(E::Research, 3), R::Gain(E::PublicMood, 1), R::Law(S::EqualRights)]).lean(4),
        focus("tur_health_card", SOC, "Universal Health Insurance", "first_aid", 160, "Replace several separate insurance funds with a single card for all patients.").all(&["civil_service"])
            .gives(&[R::Law(S::NationalHealth), R::Party(9), R::Gain(E::Income, -5), R::Gain(E::PublicMood, 1)]),

        focus("tur_criteria", STA, "EU Accession Reforms", "scroll", 170, "Strengthen press freedom and equal rights to meet the European Union's criteria.").all(&["open_government"]).open(&[C::Elected]).not(&["tur_palace"])
            .gives(&[R::Law(S::FreePress), R::Law(S::EqualRights), R::Legitimacy(6), R::Toward("DEU", 5), R::Toward("FRA", 4), R::Group(G::Security, -5)]).lean(10),
        focus("tur_civilians", STA, "Civilian Control of the Army", "medal", 150, "Reduce the generals' role in politics, gaining legitimacy but angering the military.").all(&["tur_criteria"])
            .gives(&[R::Law(S::CommunityPolicing), R::Legitimacy(6), R::Group(G::Security, -10), R::Party(6)]),
        focus("tur_palace", STA, "An Executive Presidency", "castle_turret", 160, "Concentrate power in the president's office for faster decisions and less oversight.").all(&["open_government"]).not(&["tur_criteria"])
            .gives(&[R::Law(S::PresidentialRule), R::Wing(Wing::OldGuard, 5), R::Gain(E::Administration, 5), R::Group(G::Civic, -8), R::Toward("DEU", -5)]).lean(-6),
        focus("tur_columns", STA, "Control the Press", "newspaper", 80, "Pressure newspapers into support for the government and monitor private communication.").any(&["tur_palace", "tur_one_tongue"]).not(&["tur_civilians"])
            .gives(&[R::Law(S::LicensedPress), R::Law(S::BulkCollection), R::Loyalty(5), R::World(-4), R::Unrest(-3)]).lean(-14),
        focus("tur_memorandum", STA, "Military Takeover", "broadcast", 45, "Suspend civilian politics and place the country under the rule of the generals.").open(&[C::Unelected])
            .gives(&[R::Spirit("tur_curfew"), R::Law(S::SecretPolice), R::World(-7), R::Unrest(5), R::Loyalty(8)]).lean(-10),
        focus("tur_ballots_back", STA, "Return to Civilian Rule", "flag_banner", 100, "Hold free elections and restore parliamentary government.").open(&[C::Unelected]).needs(&[C::Legitimacy(30)])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 8), R::World(7), R::Loyalty(-6)]).lean(16),

        focus("tur_3", WOR, "Between Europe and Asia", "path", 140, "Expand trade and diplomacy with Central Asia and the Middle East as well as Europe.").all(&["foreign_service"])
            .gives(&[R::Region("eurasia", 6), R::Region("middle_east", 3), R::Gain(E::Prestige, 3), R::Gain(E::EnvoyEffect, 5)]).lean(12),
        focus("tur_brussels", WOR, "Accession Talks", "calendar", 170, "Press the European Union for a date to begin negotiations on full membership.").all(&["tur_3"]).not(&["tur_east"])
            .gives(&[R::JoinOrg("eu"), R::Toward("DEU", 6), R::Toward("FRA", 5), R::Gain(E::Income, 5)]).lean(8),
        focus("tur_east", WOR, "Turn to the East", "compass", 150, "Seek closer ties with Moscow, Tehran and Beijing, at the expense of Western partners.").all(&["tur_3"]).not(&["tur_brussels"])
            .gives(&[R::Toward("RUS", 12), R::Toward("IRN", 9), R::Toward("CHN", 7), R::Toward("USA", -8), R::Toward("DEU", -6)]).lean(-4),
        focus("tur_seismic", WOR, "Earthquake Diplomacy", "hand_heart", 120, "Build on the help that Greece and Turkey gave each other after the earthquakes of 1999.").all(&["summit_circuit"]).not(&["tur_blue_line"])
            .gives(&[R::Foothold("GRC", 14), R::Foothold("CYP", 8), R::World(3), R::Gain(E::Prestige, 5)]).lean(12),
        focus("tur_blue_line", WOR, "Assert Aegean Claims", "waves", 100, "Send the navy to disputed waters, gaining support at home and raising tension with Greece.").all(&["summit_circuit"]).not(&["tur_seismic"])
            .gives(&[R::Gain(E::Navy, 8), R::World(-4), R::Party(8), R::Gain(E::Tension, 4)]).lean(-6),
        focus("tur_pipeline", WOR, "Baku–Ceyhan Pipeline", "gas_pump", 190, "Bring Caspian oil through Azerbaijan and Georgia to a Turkish port.").any(&["tur_3", "tur_seismic"])
            .gives(&[R::Foothold("AZE", 12), R::Foothold("GEO", 12), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Income, 6), R::Heat(F::Caucasus, -6)]).lean(8),
        focus("tur_ararat", WOR, "Open the Armenian Border", "door_open", 130, "Reopen the railway at Kars and start talks, although Azerbaijan objects.").any(&["tur_seismic", "tur_mothers"])
            .gives(&[R::Foothold("ARM", 18), R::Foothold("AZE", -10), R::Talks(F::Caucasus, 16), R::Toward("FRA", 5), R::Group(G::Security, -4)]),
        mission("tur_cousins", WOR, "Turkic States Summit", "users_three", "Hold three states of the former Soviet south in the sphere.").all(&["tur_3"])
            .needs(&[C::Region("eurasia", 3)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Prestige, 5), R::Factory(Good::Services)]),

        focus("tur_mehmetcik", ARM, "Universal Conscription", "users", 100, "Keep eighteen months of service for all men to maintain a large army.").all(&["force_review"]).not(&["tur_professionals"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 10), R::Legitimacy(3), R::Gain(E::Income, -4)]),
        focus("tur_professionals", ARM, "A Smaller Trained Army", "gear", 150, "Reduce the number of conscripts and invest in mobile, better trained units.").all(&["force_review"]).not(&["tur_mehmetcik"])
            .gives(&[R::Law(S::SelectiveService), R::Gain(E::Combat, 4), R::Gain(E::Army, -6), R::Doctrine(Doctrine::Manoeuvre)]),
        focus("tur_own_arms", ARM, "National Arms Industry", "rocket_launch", 180, "Produce more weapons at home so that a foreign embargo cannot stop supplies.").any(&["tur_mehmetcik", "tur_professionals"])
            .gives(&[R::Factory(Good::Arms), R::Factory(Good::Arms), R::Gain(E::Procurement, 8)]).lean(8),
        focus("tur_ships", ARM, "Build Warships at Home", "anchor", 170, "Design and launch corvettes in Turkish shipyards to strengthen the navy.").all(&["joint_command", "tur_own_arms"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Navy, 12), R::Gain(E::Prestige, 3)]),
        focus("tur_mountain_brigades", ARM, "Mountain Brigades", "mountains", 130, "Train units for operations in snow and high passes.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Army, 5), R::Gain(E::Readiness, 6)]),
    ],
    spirits: &[
        spirit("tur_inflation", "High Inflation", "percent", "Prices rise so fast that wages lose value within days and savers hold foreign currency.", &[(E::Income, -8), (E::PublicMood, -2)], End::Open).opening(),
        spirit("tur_tents", "Earthquake Homelessness", "house", "Thousands of families in Kocaeli still live in tents during the winter.", &[(E::PublicMood, -1), (E::Production, -2)], End::Open).opening(),
        spirit("tur_southeast", "Conflict in the South-East", "mountains", "Fighting has almost stopped, but checkpoints and emergency rule remain in place.", &[(E::Procurement, -5), (E::EnvoyEffect, -3)], End::Open).opening(),
        spirit("tur_tigers", "Anatolian Business Boom", "trend_up", "Family firms in central Anatolia are expanding quickly and winning export orders.", &[(E::Production, 2), (E::Income, 6)], End::Years(12)),
        spirit("tur_curfew", "Curfew", "clock", "Military patrols and night-time closures restrict daily life in every city.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("tur_builders", "Unsafe New Buildings", "Inspectors have found four hundred new buildings made with poor concrete that would not survive an earthquake. Eleven of the builders sit on town councils, and two belong to your own party.", &[
            ("Demolish unsafe buildings", &[R::Legitimacy(8), R::Gain(E::Cash, -25), R::Party(-6), R::Group(G::Business, -6)]),
            ("Grant an amnesty", &[R::Gain(E::Income, 5), R::Party(6), R::Legitimacy(-8), R::Group(G::Civic, -7)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("tur_drones", ARM, "National Drone Programme", "drone", 190, "Develop unmanned aircraft with young engineers and offer them for export.").all(&["tur_own_arms"]).needs(&[C::Finished(19)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Factory(Good::Arms), R::Spirit("tur_drone_sales"), R::Foothold("AZE", 6)]),
        focus("tur_airport", ECO, "A New Istanbul Airport", "airplane", 200, "Build one of the world's largest airports, at great expense and with difficult working conditions.").any(&["tur_tunnel", "tur_cars"]).not(&["tur_gardens"]).needs(&[C::Finished(19)])
            .gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -45), R::Group(G::Labour, -4)]),
        focus("tur_gardens", SOC, "Protect City Parks", "tree", 120, "Listen to residents and stop building on the last green spaces of the city centre.").any(&["tur_girls", "tur_criteria"]).not(&["tur_airport"]).needs(&[C::Finished(16), C::UnrestAbove(20)])
            .gives(&[R::Law(S::CleanAir), R::Group(G::Civic, 9), R::Unrest(-5), R::Group(G::Business, -4)]).lean(4),
        focus("tur_guests", SOC, "Reception of Refugees", "suitcase", 170, "A neighbouring state is in disorder. Admit the people who flee it and give them work permits.").any(&["tur_girls", "tur_health_card"]).not(&["tur_wall"]).needs(&[C::Troubled(&["SYR", "IRQ", "GEO"], 30)])
            .gives(&[R::Law(S::GuestWorkers), R::World(5), R::Foothold("SYR", 10), R::Gain(E::Income, -5), R::Letter("tur_brussels_cheque", 120)]),
        focus("tur_wall", SOC, "A Wall on the Southern Border", "barricade", 140, "Close the southern border with concrete barriers, against humanitarian criticism.").any(&["tur_one_tongue", "tur_mountain_brigades"]).not(&["tur_guests"]).needs(&[C::Troubled(&["SYR", "IRQ", "GEO"], 30)])
            .gives(&[R::Law(S::ClosedBorders), R::Gain(E::Readiness, 6), R::World(-4)]),
        focus("tur_reactor", ECO, "The First Nuclear Plant", "nuclear_plant", 210, "Build four reactors on the Mediterranean coast with Russian partners.").any(&["tur_gap", "tur_old_town"]).needs(&[C::Finished(15)])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Toward("RUS", 5), R::Gain(E::Cash, -30), R::Tech("wind_farms")]),
        focus("tur_rates", ECO, "Low Interest Rates", "percent", 90, "Order the central bank to keep rates low, which is popular now but weakens the currency.").any(&["tur_own_way", "tur_palace"]).needs(&[C::Finished(23)])
            .gives(&[R::Law(S::TreasuryBank), R::Gain(E::Approval, 6), R::Gain(E::Income, -8), R::Party(7)]).lean(-14),
        focus("tur_centenary", STA, "Centenary of the Republic", "confetti", 180, "Mark one hundred years since 1923 with national celebrations.").any(&["tur_civilians", "tur_palace", "tur_ballots_back"]).needs(&[C::Year(2023), C::Finished(22)])
            .gives(&[R::Legitimacy(10), R::Gain(E::Prestige, 8), R::Unrest(-8), R::Spirit("tur_second_century")]),
    ],
    spirits: &[
        spirit("tur_drone_sales", "Drone Exports", "drone", "Turkish unmanned aircraft have found buyers abroad.", &[(E::Combat, 4), (E::Income, 5)], End::Years(10)),
        spirit("tur_second_century", "The Second Century", "star", "The centenary has strengthened public confidence and the country's reputation.", &[(E::PublicMood, 2), (E::InfluenceGain, 6)], End::Years(10)),
    ],
    letters: &[
        letter("tur_brussels_cheque", "The European Migration Offer", "The European Union offers money if Turkey stops migrant boats. Easier visas may follow, but only after a long list of conditions is met.", &[
            ("Accept and patrol the coast", &[R::Gain(E::Cash, 40), R::Toward("DEU", 6), R::Group(G::Civic, -4)]),
            ("Decline the offer", &[R::Gain(E::Prestige, 4), R::Toward("DEU", -7), R::Party(5)]),
        ]),
    ],
};
