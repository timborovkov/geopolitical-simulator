//! Myanmar. Background: military rule, an election result of 1990 never honoured, an
//! opposition leader in custody, ceasefires with some armed groups and war with others,
//! rice, timber and offshore gas, very little electricity, and larger neighbours on every
//! side. Minorities are described as people with rights; harm to them is never a reward.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "MMR",
    motto: "Military rule between India and China",
    limbs: ["Farms, Forests and Gas", "Society and Faith", "The Council", "Foreign Policy", "Ceasefires and Armed Forces"],
    trunk: [
        local("Exchange Rate Reform", "Narrow the gap between the official and unofficial exchange rates.", &[]),
        local("Urban Power Supply", "Reduce daily blackouts through repairs and new generation.", &[]),
        local("Rice Export Recovery", "Improve irrigation and milling to restore the country's role as a rice exporter.", &[R::Factory(Good::Grain)]),
        local("Resource Trade Controls", "Tax legal exports of teak, gems and beans and reduce smuggling.", &[]),
        local("Complaints Office", "Create an official channel for complaints against local authorities.", &[]),
        local("Civil Service Pay", "Raise pay and training to keep experienced officials.", &[]),
        local("Support for Monasteries", "Fund monastic schools and charity to improve relations with the clergy.", &[R::Group(G::Faith, 5)]),
        local("Regional Cooperation", "Take a more active part in the Association of South-East Asian Nations.", &[]),
        local("Cultural Diplomacy", "Welcome regional leaders to religious and historical sites.", &[R::Region("southeast_asia", 2)]),
        local("Domestic Informants", "Expand surveillance in towns and public meeting places.", &[]),
        local("Army Strength Review", "Compare the official number of battalions with troops actually present.", &[]),
        local("Reform the Commands", "Place powerful regional commanders under a stronger central staff.", &[R::Loyalty(3)]),
    ],
    late: super::late::MMR,
    own: &[
        focus("mmr_1", STA, "Controlled Transition", "scales", 140, "Permit limited party politics under military supervision.").all(&["open_government"]).open(&[C::Rule(&[Regime::Military])]).not(&["mmr_iron"])
            .gives(&[R::Law(S::ApprovedLists), R::Legitimacy(7), R::Wing(Wing::Reform, 7), R::World(2)]).lean(8),
        focus("mmr_iron", STA, "Continued Military Rule", "fist", 100, "Reject political concessions and expand the security services.").all(&["open_government"]).open(&[C::Rule(&[Regime::Military])]).not(&["mmr_1"])
            .gives(&[R::Loyalty(10), R::Service(B::CounterIntelligence, 10), R::Unrest(5), R::World(-3), R::Letter("mmr_monks", 1200)]),
        focus("mmr_lady", STA, "Release Aung San Suu Kyi", "key", 120, "End the opposition leader's detention and allow her to meet supporters.").all(&["mmr_1"]).open(&[C::Unelected])
            .gives(&[R::World(8), R::Gain(E::Approval, 7), R::Unrest(-6), R::Loyalty(-8), R::Toward("USA", 8), R::Toward("GBR", 8)]),
        focus("mmr_new_capital", STA, "New Capital City", "buildings", 170, "Move the government to a purpose-built capital in the interior, at high cost.").any(&["mmr_iron", "mmr_1"]).open(&[C::Unelected]).needs(&[C::UnrestAbove(20)])
            .gives(&[R::Loyalty(7), R::Gain(E::Administration, 5), R::Gain(E::Cash, -40), R::Tech("trunk_routes")]),
        focus("mmr_civilian_rule", STA, "Reserved Military Seats", "scroll", 190, "Hold elections but reserve one quarter of parliament for the armed forces.").all(&["mmr_lady"]).open(&[C::Unelected]).needs(&[C::UnrestAbove(25)])
            .gives(&[R::Law(S::ParliamentaryRule), R::Loyalty(-10), R::Wing(Wing::Reform, 8), R::World(6)]).lean(-4),
        focus("mmr_strongman", STA, "Rule by One General", "crown", 140, "Remove rivals in the council and concentrate power in one commander.").all(&["mmr_iron"]).open(&[C::Rule(&[Regime::Military])])
            .gives(&[R::Law(S::PersonalRule), R::Loyalty(-8), R::Succession(-10), R::Group(G::Security, 5)]).lean(-12),
        focus("mmr_first_parliament", STA, "First Elected Parliament", "bank", 110, "Open an elected parliament and end censorship of the press.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Legitimacy(10), R::World(7), R::Spirit("mmr_thaw")]).lean(18),
        focus("mmr_barracks_back", STA, "Army out of Politics", "medal", 160, "Transfer ministries and military businesses to civilian control.").all(&["mmr_first_parliament"]).open(&[C::Elected])
            .gives(&[R::Law(S::VolunteerArmy), R::Group(G::Security, -8), R::Legitimacy(6), R::Gain(E::Procurement, 8)]),
        focus("mmr_3", ECO, "Offshore Gas Exports", "lightning", 160, "Develop the Andaman Sea gas fields for sale to neighbouring countries.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Factory(Good::Gas), R::Spirit("mmr_gas_money")]).lean(12),
        focus("mmr_light_villages", ECO, "Domestic Gas Supply", "lightbulb", 150, "Use more offshore gas for power stations at home instead of export.").all(&["mmr_3"]).not(&["mmr_pipe_north"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Gain(E::PublicMood, 1), R::Tech("combined_cycle")]).lean(4),
        focus("mmr_pipe_north", ECO, "China Oil and Gas Pipelines", "drop", 160, "Build pipelines to Yunnan for transit income, despite disputes over farmland.").all(&["mmr_3"]).not(&["mmr_light_villages"])
            .gives(&[R::Treaty("CHN", D::Energy, D::Investment), R::Gain(E::Income, 14), R::Group(G::Farmers, -7), R::Unrest(4)]),
        focus("mmr_cronies", ECO, "Military-Linked Companies", "briefcase", 100, "Award major contracts to loyal businessmen, at a cost in public trust.").all(&["growth_compact"]).not(&["mmr_open_market"])
            .gives(&[R::Factory(Good::Steel), R::Loyalty(7), R::Group(G::Business, 5), R::Legitimacy(-4)]),
        focus("mmr_open_market", ECO, "Mobile Networks", "device_mobile", 160, "License private mobile networks and reduce the price of access.").all(&["growth_compact"]).not(&["mmr_cronies"])
            .gives(&[R::Law(S::ManagedTrade), R::Tech("packet_networks"), R::Factory(Good::Services), R::Gain(E::Income, 9), R::Loyalty(-3)]),
        focus("mmr_forest", ECO, "Teak Forest Protection", "tree", 130, "Limit logging and support local forest communities.").any(&["mmr_cronies", "mmr_open_market", "export_offensive"])
            .gives(&[R::Law(S::CleanAir), R::Gain(E::Prestige, 4), R::Group(G::Farmers, 4), R::World(2)]),
        focus("mmr_garments", ECO, "Garment Industry", "t_shirt", 150, "Build clothing factories to create urban jobs and exports.").any(&["mmr_open_market", "mmr_cronies"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Consumer), R::Group(G::Labour, 4)]).lean(4),
        focus("mmr_deep_harbour", ECO, "Bay of Bengal Port", "anchor", 200, "Develop a deep-water port with foreign investment, above all from India.").any(&["mmr_pipe_north", "mmr_garments"]).needs(&[C::Finished(16)])
            .gives(&[R::Project("great_port"), R::Offer("IND", Pact::Trade), R::Gain(E::Income, 6)]),
        focus("mmr_schools", SOC, "University Reopening", "student", 130, "Reopen campuses closed after student protests and restore full courses.").all(&["social_contract"]).not(&["mmr_quiet_campus"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3), R::Group(G::Professionals, 8), R::Loyalty(-4)]),
        focus("mmr_quiet_campus", SOC, "Distance Learning Policy", "book", 80, "Keep students away from large campuses to prevent political gatherings.").all(&["social_contract"]).not(&["mmr_schools"])
            .gives(&[R::Law(S::FaithSchools), R::Unrest(-4), R::Group(G::Professionals, -6), R::Group(G::Faith, 5)]),
        focus("mmr_all_peoples", SOC, "Equal Citizenship", "users_four", 150, "Grant equal rights, documents and land access to all communities, including the Rohingya.").any(&["mmr_schools", "mmr_2"]).not(&["mmr_silence"])
            .gives(&[R::World(7), R::Infamy(-8), R::Unrest(-6), R::Group(G::Faith, -6), R::Foothold("BGD", 10), R::Legitimacy(5)]).lean(2),
        focus("mmr_silence", SOC, "Continued Exclusion", "eye_slash", 80, "Refuse citizenship to stateless communities, causing displacement and foreign condemnation.").any(&["mmr_quiet_campus", "mmr_iron"]).not(&["mmr_all_peoples"])
            .gives(&[R::Loyalty(4), R::Infamy(6), R::World(-4), R::Unrest(5), R::Foothold("BGD", -10), R::Legitimacy(-4)]).lean(-14),
        focus("mmr_storm", SOC, "Delta Storm Preparedness", "wind", 130, "Restore mangroves and build shelters and warning systems in the Irrawaddy Delta.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 4), R::Gain(E::Administration, 3), R::Letter("mmr_cyclone", 1500)]),
        focus("mmr_clinics", SOC, "Rural Health Service", "first_aid", 150, "Train village midwives and supply basic medicines.").any(&["mmr_schools", "mmr_quiet_campus"])
            .gives(&[R::Law(S::WorkTested), R::Gain(E::PublicMood, 1), R::Tech("modern_pharmacology")]).lean(5),
        focus("mmr_dragon", WOR, "Partnership with China", "handshake", 120, "Accept Chinese arms and investment, increasing dependence on Beijing.").all(&["foreign_service"]).not(&["mmr_elephant"])
            .gives(&[R::Offer("CHN", Pact::Alliance), R::Treaty("CHN", D::Transit, D::Arms), R::Toward("IND", -5)]).lean(4),
        focus("mmr_elephant", WOR, "Partnership with India", "handshake", 130, "Build trade and transport links with India as a balance to China.").all(&["foreign_service"]).not(&["mmr_dragon"])
            .gives(&[R::Offer("IND", Pact::Trade), R::Treaty("IND", D::Investment, D::Trade), R::Toward("JPN", 6), R::Toward("CHN", -4)]),
        focus("mmr_neighbour_club", WOR, "Regional Summit Chair", "users_three", 130, "Chair regional meetings to improve the country's standing.").all(&["summit_circuit"])
            .gives(&[R::Foothold("THA", 10), R::Foothold("LAO", 12), R::Gain(E::Prestige, 4), R::Region("southeast_asia", 2)]),
        mission("mmr_sanctions_end", WOR, "End of Sanctions", "package", "Live without sanctions from any power.").any(&["mmr_lady", "mmr_first_parliament", "mmr_elephant"])
            .needs(&[C::NoSanctions]).gives(&[R::Gain(E::Income, 12), R::Factory(Good::Consumer), R::Gain(E::Prestige, 5)]),
        focus("mmr_tokyo", WOR, "Partnership with Japan", "handshake", 120, "Seek debt relief, trade and technical support from Japan.").any(&["mmr_elephant", "mmr_neighbour_club"])
            .gives(&[R::Toward("JPN", 14), R::Offer("JPN", Pact::Trade), R::Tech("precision_engineering")]),
        mission("mmr_crossroads", WOR, "Balanced Trade Policy", "path", "Hold trade agreements with three powers.").any(&["mmr_dragon", "mmr_elephant"])
            .needs(&[C::TradePartners(3)]).gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::Income, 7)]),
        focus("mmr_2", ARM, "Border Ceasefires", "handshake", 140, "Negotiate ceasefires with armed groups in the border regions.").all(&["force_review"]).not(&["mmr_four_cuts"])
            .gives(&[R::EndSpirit("mmr_hill_wars"), R::Unrest(-7), R::Gain(E::Procurement, 6), R::Factory(Good::Metals)]).lean(12),
        focus("mmr_four_cuts", ARM, "Four Cuts Campaign", "fire", 110, "Cut insurgents off from civilians by force. Villages suffer, and conflict and foreign condemnation grow.").all(&["force_review"]).not(&["mmr_2"])
            .gives(&[R::Infamy(12), R::Unrest(10), R::World(-6), R::Gain(E::Army, 5), R::Gain(E::Combat, 2), R::Legitimacy(-6)]).lean(-16),
        focus("mmr_federal", ARM, "Federal Union", "map", 200, "Honour the 1947 Panglong promise through regional autonomy and equal rights.").all(&["mmr_2"]).needs(&[C::Legitimacy(40), C::UnrestBelow(35)])
            .gives(&[R::Spirit("mmr_union"), R::Legitimacy(10), R::Law(S::CommunityPolicing), R::Gain(E::Prestige, 6)]).lean(4),
        focus("mmr_guard_force", ARM, "Border Guard Force", "shield", 140, "Bring former ceasefire groups into units under army command.").any(&["mmr_2", "mmr_four_cuts"])
            .gives(&[R::Gain(E::Army, 8), R::Commander, R::Doctrine(Doctrine::Depth), R::Law(S::NationalService)]),
        focus("mmr_navy", ARM, "Offshore Naval Patrols", "boat", 170, "Build ships to protect gas fields and the Bay of Bengal coast.").any(&["joint_command", "mmr_3"])
            .gives(&[R::Gain(E::Navy, 14), R::Factory(Good::Arms), R::Gain(E::Readiness, 6)]),
    ],
    spirits: &[
        spirit("mmr_hill_wars", "Continuing Civil Conflicts", "fire", "Decades of fighting have displaced communities and drained state resources.", &[(E::PublicMood, -1), (E::Procurement, -4)], End::Open).opening(),
        spirit("mmr_gas_money", "Gas Export Income", "gas_pump", "Gas sales bring foreign currency, though accounts lack public oversight.", &[(E::Income, 12)], End::While(C::Exports(Good::Gas))),
        spirit("mmr_thaw", "Political Opening", "leaf", "Freer media and elected institutions improve life and foreign relations.", &[(E::PublicMood, 2), (E::EnvoyEffect, 10), (E::Income, 6)], End::While(C::Elected)),
        spirit("mmr_union", "Federal Settlement", "users_four", "Agreements with minority communities have reduced conflict and opened trade routes.", &[(E::PublicMood, 1), (E::Income, 10), (E::Procurement, 5)], End::Years(20)),
    ],
    letters: &[
        letter("mmr_monks", "Monks' Protest March", "Thousands of monks are protesting after a sharp increase in fuel prices.", &[
            ("Reverse the price increase", &[R::Unrest(-8), R::Gain(E::Cash, -25), R::Group(G::Faith, 6), R::Loyalty(-4)]),
            ("Raid the monasteries", &[R::Unrest(8), R::Group(G::Faith, -14), R::Infamy(8), R::World(-5), R::Legitimacy(-8)]),
        ]),
        letter("mmr_cyclone", "Cyclone in the Delta", "A cyclone has flooded the delta. Foreign ships are waiting to deliver food and medical aid.", &[
            ("Admit foreign aid", &[R::World(5), R::Gain(E::Approval, 5), R::Loyalty(-4), R::Gain(E::Cash, -20)]),
            ("Refuse foreign aid", &[R::World(-7), R::Gain(E::Approval, -8), R::Unrest(8), R::Infamy(6)]),
        ]),
    ],
};
