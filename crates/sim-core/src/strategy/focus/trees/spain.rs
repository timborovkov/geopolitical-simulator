//! Spain. Background: strong growth but the highest unemployment in the European Union,
//! the euro in its second year, regions with parliaments of their own, a Basque
//! ceasefire that ended four weeks before, and conscription that is being wound up.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "ESP",
    motto: "More work and a settled place for the regions",
    limbs: ["Work and Industry", "Society and Water", "State of Autonomies", "Europe and Overseas", "The Armed Forces"],
    trunk: [
        local("Stability Pact Budget", "Keep the deficit within the limits agreed for the common currency.", &[]),
        local("Gas from Algeria", "Build storage and terminals so that supply does not rest on one pipeline.", &[R::Toward("DZA", 5)]),
        local("Olive and Vine Support", "Help growers of oil, wine and fruit to modernise and to sell abroad.", &[R::Group(G::Farmers, 4)]),
        local("Export Institute Offices", "Open trade offices for small firms that have never sold abroad.", &[]),
        local("Cortes Question Time", "Ministers answer deputies every week and publish the figures asked for.", &[]),
        local("State Service Entrance Exams", "Recruit officials by open examination and shorten long procedures.", &[]),
        local("Pension Pact Renewal", "Unions, employers and parties agree on how to finance pensions.", &[]),
        local("Ibero-American Embassies", "Add staff in Latin America, where Spanish firms invest heavily.", &[]),
        local("Barcelona Process", "Host talks between European and southern Mediterranean governments.", &[R::Region("north_africa", 3)]),
        local("Strait Monitoring Centre", "Follow ships and radio traffic between the Atlantic and the Mediterranean.", &[]),
        local("Barracks Closure Plan", "Close unused barracks and spend the savings on equipment.", &[]),
        local("Rota Joint Headquarters", "Plan navy, army and air operations in one headquarters.", &[]),
    ],
    late: LATE,
    own: &[
        focus("esp_3", ECO, "Work for the Unemployed", "briefcase", 150, "Combine training with lower contributions for firms that hire the long-term unemployed.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("esp_jobless"), R::Gain(E::Approval, 4), R::Gain(E::Cash, -20)]).lean(12),
        focus("esp_housing", ECO, "Construction and Tourism", "buildings", 130, "Release land and credit for homes and hotels. Prices and household debt will rise.").all(&["esp_3"]).not(&["esp_industry"])
            .gives(&[R::Law(S::LandMarket), R::Gain(E::Income, 13), R::Group(G::Business, 6), R::Group(G::Civic, -4), R::Letter("esp_mortgages", 1500)]).lean(4),
        focus("esp_industry", ECO, "Industrial Modernisation", "factory", 170, "Direct credit to machinery, vehicles and suppliers instead of building land.").all(&["esp_3"]).not(&["esp_housing"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Vehicles), R::Gain(E::Production, 2), R::Gain(E::Cash, -30)]),
        focus("esp_contracts", ECO, "Permanent Contracts Reform", "signature", 140, "Limit temporary contracts in exchange for lower costs when a post is cut.").any(&["esp_housing", "esp_industry"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Labour, 6), R::Group(G::Business, -5), R::Gain(E::Production, 1)]).lean(4),
        focus("esp_wind", ECO, "Wind Power on the Plateau", "leaf", 160, "Guarantee prices for wind farms in Navarre, Galicia and Castile.").all(&["energy_security"]).not(&["esp_reactors"])
            .gives(&[R::Tech("wind_farms"), R::Law(S::GreenTransition), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Income, -3)]).lean(4),
        focus("esp_reactors", ECO, "Longer Reactor Lives", "nuclear_plant", 140, "Extend the licences of the nuclear plants, against protests near the sites.").all(&["energy_security"]).not(&["esp_wind"])
            .gives(&[R::Gain(E::EnergyCapacity, 8), R::Gain(E::Income, 4), R::Group(G::Civic, -7), R::Group(G::Labour, 3)]),
        mission("esp_convergence", ECO, "Income Convergence", "trend_up", "Reach approval of fifty-five with public debt below half of output.").any(&["esp_housing", "esp_industry"])
            .needs(&[C::Approval(55), C::DebtBelow(50)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),

        focus("esp_ebro", SOC, "Ebro Water Transfer", "drop", 180, "Pipe river water to the dry south-east. Aragon and Catalonia object.").all(&["harvest_guarantee"]).not(&["esp_coast_water"])
            .gives(&[R::Gain(E::FoodCapacity, 9), R::Group(G::Farmers, 6), R::Unrest(5), R::Gain(E::Cash, -30)]),
        focus("esp_coast_water", SOC, "Desalination and Leak Repair", "waves", 160, "Supply the coast from the sea and mend old canals. Water becomes dearer.").all(&["harvest_guarantee"]).not(&["esp_ebro"])
            .gives(&[R::Tech("drip_irrigation"), R::Gain(E::FoodCapacity, 5), R::Group(G::Civic, 5), R::Group(G::Farmers, -4)]).lean(4),
        focus("esp_permits", SOC, "Residence for Migrants", "users_three", 130, "Give legal status to foreign workers already employed on farms and sites.").all(&["social_contract"]).not(&["esp_strait"])
            .gives(&[R::Law(S::GuestWorkers), R::Gain(E::Income, 7), R::World(2), R::Party(-4)]).lean(2),
        focus("esp_strait", SOC, "Strait Border Controls", "barricade", 120, "Add radar, patrol boats and quicker returns on the southern coast.").all(&["social_contract"]).not(&["esp_permits"])
            .gives(&[R::Law(S::SkilledEntry), R::Party(6), R::Toward("MAR", -5), R::Service(B::Signals, 6)]),
        focus("esp_families", SOC, "Nurseries and Parental Leave", "heart", 150, "Pay for nursery places so that parents can stay in work.").any(&["esp_permits", "esp_strait"])
            .gives(&[R::Law(S::FamilyLeave), R::Gain(E::PublicMood, 1), R::Gain(E::Production, 1), R::Gain(E::Cash, -20)]).lean(4),

        focus("esp_1", STA, "Funding of the Regions", "scales", 130, "Agree with the regions on a stable share of taxes in return for open accounts.").all(&["open_government"])
            .gives(&[R::Gain(E::Administration, 4), R::Unrest(-4), R::Legitimacy(3)]).lean(12),
        focus("esp_federal", STA, "Federal Constitution", "tree_structure", 210, "Name the regions as states and turn the Senate into their chamber.").all(&["esp_1"]).not(&["esp_common", "esp_devolve"])
            .gives(&[R::Law(S::FederalStates), R::Unrest(-8), R::Legitimacy(5), R::Party(-8), R::Group(G::Security, -5)]),
        focus("esp_devolve", STA, "Gradual Devolution", "map_pin", 140, "Transfer single powers one by one and leave the constitution as it is.").all(&["esp_1"]).not(&["esp_common", "esp_federal"])
            .gives(&[R::Unrest(-5), R::Gain(E::LegislativeSupport, 6), R::Gain(E::Administration, -2), R::Legitimacy(3)]).lean(6),
        focus("esp_common", STA, "Common Powers Act", "bank", 150, "Fix by law what the centre decides, against the regional parties.").all(&["esp_1"]).not(&["esp_federal", "esp_devolve"])
            .gives(&[R::Gain(E::Administration, 7), R::Party(8), R::Unrest(8), R::Gain(E::LegislativeSupport, -6)]),
        focus("esp_talks", STA, "Contacts on the Basque Peace", "chats", 140, "Offer talks with no political price if the armed group ends its attacks.").all(&["open_government"]).not(&["esp_police"])
            .gives(&[R::EndSpirit("esp_eta"), R::Unrest(-6), R::Party(-8), R::Group(G::Security, -6), R::Letter("esp_truce", 420)]),
        focus("esp_police", STA, "Police Action Against ETA", "detective", 150, "Use courts, police and French help to break up the armed group.").all(&["open_government"]).not(&["esp_talks"])
            .gives(&[R::EndSpirit("esp_eta"), R::Service(B::CounterIntelligence, 9), R::Toward("FRA", 5), R::Party(6), R::Unrest(4)]).lean(4),
        focus("esp_decree", STA, "Government by Decree", "siren", 110, "Rule without the Cortes and hand public order to the generals.").open(&[C::Unelected])
            .gives(&[R::Spirit("esp_order"), R::Loyalty(7), R::World(-7), R::Unrest(6)]).lean(-10),
        focus("esp_cortes", STA, "Return of the Cortes", "calendar", 140, "Call free elections and restore a government that parliament can dismiss.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(6), R::Loyalty(-7)]).lean(18),

        focus("esp_2", WOR, "Bridge to Latin America", "globe", 150, "Speak in Europe for Latin American trade, debt relief and visas.").all(&["foreign_service"])
            .gives(&[R::Region("latin_america", 5), R::Toward("MEX", 6), R::Toward("ARG", 6), R::Gain(E::InfluenceGain, 5)]).lean(12),
        focus("esp_core", WOR, "Closer Union with Partners", "users_three", 160, "Work with Paris and Berlin on common taxes, police and foreign policy.").all(&["esp_2"]).not(&["esp_atlantic"])
            .gives(&[R::Toward("FRA", 8), R::Toward("DEU", 8), R::Cohesion(5), R::Toward("USA", -3), R::Gain(E::Income, 5)]).lean(4),
        focus("esp_atlantic", WOR, "Atlantic Partnership", "anchor", 140, "Give Washington wider use of the bases in return for arms and trade.").all(&["esp_2"]).not(&["esp_core"])
            .gives(&[R::Toward("USA", 11), R::Toward("GBR", 5), R::Treaty("USA", D::Basing, D::Arms), R::Toward("FRA", -5), R::Group(G::Civic, -5)]),
        focus("esp_rabat", WOR, "Agreement with Morocco", "handshake", 140, "Settle fishing, farm imports and returns in one agreement with Rabat.").all(&["summit_circuit"])
            .gives(&[R::Toward("MAR", 12), R::Offer("MAR", Pact::Trade), R::Gain(E::FoodCapacity, 3), R::Group(G::Farmers, -3)]).lean(4),
        focus("esp_rock", WOR, "Talks on Gibraltar", "mountains", 150, "Propose shared use of the airport and shared sovereignty to London.").any(&["esp_core", "esp_atlantic"])
            .gives(&[R::Toward("GBR", 6), R::Gain(E::Prestige, 5), R::Gain(E::Influence, 10), R::Letter("esp_gibraltar", 500)]),
        mission("esp_ibero", WOR, "Voice of Two Continents", "star", "Have eight trade agreements and opinion of thirty with Mexico.").all(&["esp_2"])
            .needs(&[C::TradePartners(8), C::Friend("MEX", 30)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Income, 7)]),

        focus("esp_volunteers", ARM, "Fully Professional Army", "medal", 150, "End conscription and recruit volunteers, at higher pay and with fewer soldiers.").all(&["force_review"]).not(&["esp_reservists"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 6), R::Gain(E::Army, -5), R::Gain(E::PublicMood, 1)]).lean(12),
        focus("esp_reservists", ARM, "Short Service and Reserve", "users", 130, "Keep a few months of service so that a trained reserve remains.").all(&["force_review"]).not(&["esp_volunteers"])
            .gives(&[R::Law(S::SelectiveService), R::Gain(E::Army, 7), R::Gain(E::Readiness, 5), R::Party(-8)]),
        focus("esp_fleet", ARM, "Frigates and Landing Ships", "boat", 190, "Order ships from Ferrol and Cadiz that can carry troops and aid overseas.").any(&["esp_volunteers", "esp_reservists"])
            .gives(&[R::Gain(E::Navy, 10), R::Tech("missile_ships"), R::Group(G::Labour, 4), R::Gain(E::Cash, -30)]),
        focus("esp_missions", ARM, "Peacekeeping Brigade", "peace", 140, "Keep one brigade ready for missions of the United Nations and the alliance.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Prestige, 5), R::Gain(E::EnvoyEffect, 5), R::Region("europe", 2)]).lean(4),
    ],
    spirits: &[
        spirit("esp_jobless", "High Unemployment", "users", "About one worker in seven has no job, and young people wait longest.", &[(E::PublicMood, -1), (E::Income, -5)], End::Open).opening(),
        spirit("esp_eta", "End of the Basque Ceasefire", "warning", "The armed group ETA ended its ceasefire in December 1999. Attacks are feared.", &[(E::PublicMood, -1), (E::InfluenceGain, -2)], End::Open).opening(),
        spirit("esp_order", "State of Exception", "lock", "Censorship and military courts have returned after a quarter of a century.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -5)], End::Rule),
    ],
    letters: &[
        letter("esp_mortgages", "Bank Warns of Mortgage Lending", "The central bank reports that homes are now bought with loans of forty years. It asks for stricter rules.", &[
            ("Set stricter lending rules", &[R::Gain(E::Income, -4), R::Legitimacy(4), R::Group(G::Business, -5)]),
            ("Leave lending to the banks", &[R::Gain(E::Income, 5), R::Party(4), R::Legitimacy(-5), R::Group(G::Civic, -4)]),
        ]),
        letter("esp_truce", "Message from the Armed Group", "An intermediary brings an offer: a lasting truce in return for prisoners moved closer to home.", &[
            ("Move the prisoners", &[R::Unrest(-6), R::Party(-6), R::Group(G::Security, -5), R::Legitimacy(3)]),
            ("Demand disarmament first", &[R::Unrest(4), R::Party(5), R::Group(G::Security, 4)]),
        ]),
        letter("esp_gibraltar", "Gibraltar Demands a Say", "The government of Gibraltar asks for its own seat at the talks and a vote on any result.", &[
            ("Accept a third seat", &[R::Toward("GBR", 6), R::Gain(E::Prestige, 2), R::Party(-4)]),
            ("Talk only with London", &[R::Toward("GBR", -5), R::Party(5)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("esp_rail", ECO, "High-Speed Rail Network", "train", 210, "Link the provincial capitals with Madrid by fast lines, at great expense.").any(&["esp_contracts", "export_offensive"]).needs(&[C::Finished(12), C::DebtBelow(70)])
            .gives(&[R::Tech("high_speed_rail"), R::Gain(E::Income, 8), R::Unrest(-3), R::Gain(E::Cash, -45)]).lean(4),
        focus("esp_banks", ECO, "Savings Bank Reform", "vault", 170, "Merge weak savings banks and remove politicians from their boards.").all(&["esp_contracts"]).needs(&[C::Any(&[C::PriceCrash, C::Finished(18)])])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 6), R::Legitimacy(4), R::Gain(E::Cash, -30)]),
        focus("esp_care", SOC, "Care for the Elderly", "first_aid", 180, "Fund home care and day centres for an ageing population.").all(&["esp_families"]).not(&["esp_young"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::SocialInsurance), R::Gain(E::Approval, 5), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -5)]),
        focus("esp_young", SOC, "Homes for Young Households", "house", 180, "Build public housing for rent so that the young can leave home.").all(&["esp_families"]).not(&["esp_care"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::PublicHousing), R::Unrest(-5), R::Group(G::Business, -5), R::Gain(E::Cash, -30)]),
        focus("esp_senate", STA, "Reform of the Senate", "bank", 170, "Give the regional governments a direct vote on laws that concern them.").any(&["esp_federal", "esp_devolve", "esp_common"]).open(&[C::Elected]).needs(&[C::Finished(16)])
            .gives(&[R::Legitimacy(7), R::Gain(E::LegislativeSupport, 5), R::Gain(E::Administration, 3)]).lean(4),
        focus("esp_memory", STA, "Records of the Civil War", "scroll", 150, "Open the archives and help families to find those killed and buried unnamed.").any(&["esp_talks", "esp_police"]).needs(&[C::Finished(13)])
            .gives(&[R::Law(S::OpenRecords), R::Group(G::Civic, 8), R::Group(G::Faith, -6), R::Unrest(3), R::Legitimacy(4)]),
        focus("esp_sahel", WOR, "West African Partnership", "map", 170, "Offer patrol boats, schools and work visas to states along the route north.").all(&["esp_rabat"]).needs(&[C::Finished(15)])
            .gives(&[R::Region("africa", 5), R::Toward("SEN", 8), R::Toward("MRT", 8), R::Gain(E::Cash, -20)]),
        focus("esp_yards", ARM, "Shared European Procurement", "gear", 180, "Order aircraft and vehicles together with other European forces.").all(&["esp_fleet"]).needs(&[C::Finished(20)])
            .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::Air, 7), R::Toward("DEU", 5), R::Toward("FRA", 5)]),
    ],
    spirits: &[],
    letters: &[],
};
