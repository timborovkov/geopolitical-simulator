//! Russia. Background: an acting president on New Year's Day, a default two years old, a war
//! in the north Caucasus, powerful owners of former state firms, unruly regions, and oil
//! prices that are about to matter a great deal. Neighbouring states are independent and
//! their borders are recognised; pressure on them is playable and carries its real price.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "RUS",
    motto: "A great power rebuilding after collapse",
    limbs: ["Oil and Industry", "Society", "The Kremlin", "Foreign Policy", "The General Staff"],
    trunk: [
        local("Recovery from the Default", "Pay wages and state debts on time to restore confidence after the default.", &[R::EndSpirit("rus_default")]),
        local("Export Pipelines", "Build pipelines towards both Europe and Asia to widen the market for gas.", &[R::Factory(Good::Gas)]),
        local("Black Earth Farming", "Invest in machinery and storage for the grain regions.", &[R::Factory(Good::Grain)]),
        local("Industrial Diversification", "Support steel and manufacturing to reduce dependence on raw materials.", &[R::Factory(Good::Steel)]),
        local("Presidential Phone-In", "Hold regular televised question sessions between the president and citizens.", &[]),
        local("Uniform Administration", "Apply one set of rules and inspections across all regions.", &[]),
        local("Stability Pledge", "Guarantee basic services and order in return for public support.", &[]),
        local("Foreign Ministry Renewal", "Rebuild embassies and diplomatic staff after a decade of cuts.", &[]),
        local("Multipolar Diplomacy", "Work with China and India for a balance among several great powers.", &[R::Toward("CHN", 6), R::Toward("IND", 6)]),
        local("Foreign Intelligence", "Rebuild the network of agents abroad.", &[R::Service(B::HumanSources, 6)]),
        local("Military Inventory", "Establish how many tanks, aircraft and units are fit for service.", &[]),
        local("Army Modernisation", "Cut surplus officers and spend the savings on working equipment.", &[R::Commander]),
    ],
    late: super::late::RUS,
    own: &[
        focus("rus_1", STA, "Vertical of Power", "crown", 120, "Bring governors, courts and broadcasters under central control, over liberal objections.").all(&["open_government"]).not(&["rus_federation"])
            .gives(&[R::Gain(E::Administration, 8), R::Law(S::NationalPolice), R::Wing(Wing::OldGuard, 7), R::Group(G::Civic, -7), R::Unrest(-3)]).lean(12),
        focus("rus_federation", STA, "Genuine Federalism", "map", 140, "Give the regions their own budgets and courts, and guarantee a free press.").all(&["open_government"]).not(&["rus_1"])
            .gives(&[R::Legitimacy(8), R::Law(S::FreePress), R::Wing(Wing::Reform, 7), R::Group(G::Security, -6)]).lean(-4),
        focus("rus_managed", STA, "Managed Democracy", "eye", 130, "Restrict candidates and control the media to secure election results, at a cost in legitimacy.").all(&["rus_1"]).open(&[C::Elected]).not(&["rus_rule_law"])
            .gives(&[R::Law(S::ApprovedLists), R::Law(S::StatePress), R::Party(20), R::Legitimacy(-8), R::World(-3)]),
        focus("rus_rule_law", STA, "Independent Courts", "scales", 160, "End ministry influence over judges and protect property and contracts.").any(&["rus_1", "rus_federation"]).open(&[C::Elected]).not(&["rus_managed"])
            .gives(&[R::Spirit("rus_courts"), R::Legitimacy(8), R::Group(G::Business, 6), R::Group(G::Security, -6)]),
        focus("rus_strong_hand", STA, "Personal Presidential Rule", "fist", 100, "Set aside constitutional limits and concentrate power in the president's hands.").all(&["rus_managed"])
            .open(&[C::Elected]).gives(&[R::Law(S::PersonalRule), R::Group(G::Security, 8), R::World(-6)]).lean(-14),
        focus("rus_court", STA, "The Inner Circle", "users_four", 110, "Concentrate decisions in a small group of loyal associates.").open(&[C::Unelected])
            .gives(&[R::Loyalty(12), R::Succession(12), R::Spirit("rus_vertical"), R::Group(G::Civic, -8)]),
        focus("rus_square", STA, "Democratic Opening", "megaphone", 100, "Negotiate with protesters and restore elected institutions, weakening the ruling circle.").open(&[C::Unelected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Unrest(-10), R::World(6), R::Loyalty(-10)]).lean(-4),
        focus("rus_2", ECO, "Energy Superpower", "lightning", 160, "Expand state-led oil and gas production and use exports as a source of influence.").all(&["energy_security"]).not(&["rus_open_fields"])
            .gives(&[R::Factory(Good::Oil), R::Factory(Good::Gas), R::Spirit("rus_tap"), R::Law(S::ExtractFirst), R::Group(G::Business, -4)]).lean(10),
        focus("rus_open_fields", ECO, "Foreign Oil Investment", "handshake", 150, "Admit foreign companies, loans and drilling technology to the oil fields.").all(&["energy_security"]).not(&["rus_2"])
            .gives(&[R::Tech("horizontal_drilling"), R::Gain(E::Income, 12), R::Toward("USA", 8), R::Toward("GBR", 6), R::Law(S::OpenTrade)]),
        focus("rus_tycoons", ECO, "Agreement with the Oligarchs", "suitcase", 110, "Let the owners of large firms keep their assets if they pay taxes and leave politics.").all(&["growth_compact"])
            .gives(&[R::Gain(E::Income, 10), R::Group(G::Business, -8), R::Gain(E::Approval, 4), R::Letter("rus_owner", 300)]).lean(8),
        focus("rus_fund", ECO, "Stabilisation Fund", "vault", 140, "Save part of the oil income as protection against falling prices.").any(&["rus_2", "rus_open_fields"])
            .gives(&[R::Spirit("rus_reserve"), R::Gain(E::Income, 5)]).lean(8),
        focus("rus_flat", ECO, "Flat Income Tax", "percent", 90, "Introduce a single thirteen per cent rate to improve tax collection.").all(&["growth_compact"])
            .gives(&[R::Law(S::FlatTax), R::Gain(E::Income, 8), R::Group(G::Business, 5)]),
        focus("rus_import_swap", ECO, "Import Substitution", "package", 160, "Protect the home market and build domestic food, consumer and machine production.").any(&["rus_2", "rus_court"]).not(&["rus_silicon_forest"]).needs(&[C::Any(&[C::Sanctioned, C::TensionAbove(35)])])
            .gives(&[R::Law(S::ProtectedMarkets), R::Factory(Good::Consumer), R::Factory(Good::Machinery), R::Toward("DEU", -5)]),
        focus("rus_silicon_forest", ECO, "Technology City", "cpu", 170, "Build a research centre near Moscow to keep scientists in the country.").any(&["rus_open_fields", "rus_rule_law", "rus_fund"]).not(&["rus_import_swap"]).needs(&[C::Finished(10)])
            .gives(&[R::Gain(E::Research, 5), R::Tech("many_core_processors"), R::Factory(Good::Electronics)]),
        focus("rus_far_east", ECO, "Far East Development", "train", 200, "Build ports and energy links on the Pacific coast in partnership with China.").any(&["rus_fund", "rus_import_swap"]).needs(&[C::Finished(15)])
            .gives(&[R::Project("great_port"), R::Treaty("CHN", D::Energy, D::Investment), R::Gain(E::Production, 2)]),
        focus("rus_mothers", SOC, "Maternity Capital", "heart", 130, "Pay families for second children to slow the fall in population.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Faith, 5), R::Gain(E::Cash, -15), R::Law(S::FamilyCare)]).lean(4),
        focus("rus_pensions", SOC, "Reliable Pensions", "receipt", 100, "Pay pensions in full and on the promised date.").all(&["social_contract"])
            .gives(&[R::Gain(E::Approval, 5), R::Party(10), R::Gain(E::Cash, -15)]),
        focus("rus_north_caucasus", SOC, "North Caucasus Rebuilding", "buildings", 170, "Rebuild homes, roads and courts, and account for the missing.").all(&["civil_service"]).not(&["rus_iron_order"])
            .gives(&[R::EndSpirit("rus_mountain_war"), R::Unrest(-6), R::Gain(E::Cash, -25), R::Legitimacy(4)]),
        focus("rus_iron_order", SOC, "Local Strongman Rule", "fist", 100, "Hand control to one loyal family, ending open fighting at the cost of rights and accountability.").all(&["civil_service"]).not(&["rus_north_caucasus"])
            .gives(&[R::EndSpirit("rus_mountain_war"), R::Infamy(5), R::Group(G::Security, 6), R::Group(G::Civic, -8), R::Legitimacy(-5)]),
        focus("rus_soul", SOC, "Religious Revival", "church", 110, "Fund churches and traditional culture, to the unease of secular professionals.").any(&["rus_mothers", "rus_pensions"])
            .gives(&[R::Group(G::Faith, 9), R::Party(8), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, -4)]),
        focus("rus_partner", WOR, "European Partnership", "handshake", 150, "Seek security and economic agreements with Germany, France and their partners.").all(&["foreign_service"]).not(&["rus_3"])
            .gives(&[R::Toward("DEU", 10), R::Toward("FRA", 10), R::Offer("DEU", Pact::Nonaggression), R::Heat(F::Balkans, -10), R::Spirit("rus_european")]),
        focus("rus_3", WOR, "Near Abroad Policy", "target", 140, "Use energy and trade to extend influence over neighbours, straining ties with Europe.").all(&["foreign_service"]).not(&["rus_partner"])
            .gives(&[R::Region("eurasia", 6), R::Heat(F::Caucasus, 10), R::Region("europe", -3), R::Infamy(3)]).lean(8),
        focus("rus_union", WOR, "Eurasian Customs Union", "users_three", 170, "Create a common market with Kazakhstan, Belarus and other neighbours.").all(&["rus_3"])
            .gives(&[R::Region("eurasia", 5), R::Foothold("KAZ", 12), R::Foothold("BLR", 14), R::Factory(Good::Consumer)]),
        mission("rus_circle", WOR, "Eurasian Sphere", "map", "Hold four states of the former union's east in the sphere, by influence.").all(&["rus_union"])
            .needs(&[C::Region("eurasia", 4)]).gives(&[R::Gain(E::Income, 7), R::Gain(E::InfluenceGain, 5)]),
        focus("rus_kyiv", WOR, "Respect for Ukraine's Choice", "door_open", 150, "Confirm the border with Ukraine, charge market prices for gas and end political interference.").any(&["rus_partner", "rus_federation"])
            .gives(&[R::Foothold("UKR", 10), R::Region("europe", 4), R::Infamy(-8), R::Toward("USA", 8), R::Group(G::Security, -7)]),
        focus("rus_tighten", WOR, "Pressure on Kyiv", "warning", 140, "Use gas cuts and military exercises against Ukraine. Its borders do not change, and Western sanctions are likely.").all(&["rus_3"]).not(&["rus_kyiv"]).needs(&[C::Cold("UKR", 0)])
            .gives(&[R::Claim("UKR"), R::Gain(E::Tension, 5), R::Infamy(10), R::Toward("USA", -14), R::Toward("DEU", -12), R::Toward("GBR", -12), R::Spirit("rus_besieged")]).lean(-6),
        focus("rus_dragon", WOR, "Partnership with China", "handshake", 150, "Expand trade, arms sales and investment while managing mutual distrust.").all(&["summit_circuit"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Treaty("CHN", D::Arms, D::Investment), R::Cohesion(6)]).lean(5),
        focus("rus_warm_water", WOR, "Mediterranean Naval Base", "anchor", 150, "Renew the naval facility in Syria to support a presence in the Levant.").any(&["rus_dragon", "rus_3"])
            .gives(&[R::Foothold("SYR", 16), R::Heat(F::Levant, 8), R::Toward("IRN", 8), R::Gain(E::Navy, 5)]),
        focus("rus_little_green", ARM, "Professional Army", "shield", 160, "Replace conscripts with smaller, better equipped contract forces.").all(&["joint_command"]).not(&["rus_mass"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 4), R::Doctrine(Doctrine::Manoeuvre), R::Gain(E::Army, -5)]),
        focus("rus_mass", ARM, "Mass Conscript Army", "users", 130, "Keep conscription and large reserves of older equipment.").all(&["force_review"]).not(&["rus_little_green"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 10), R::Doctrine(Doctrine::Firepower), R::Gain(E::Procurement, 4)]),
        focus("rus_arms_bazaar", ARM, "Arms Exports", "package", 120, "Sell affordable, durable weapons abroad, with India as a leading customer.").all(&["force_review"])
            .gives(&[R::Factory(Good::Arms), R::Treaty("IND", D::Arms, D::Trade), R::Gain(E::Income, 5)]).lean(5),
        focus("rus_troll_barn", ARM, "Online Influence Office", "eye", 170, "Run covert campaigns with invented accounts to sway opinion abroad.").all(&["listening_posts"]).needs(&[C::Finished(13)])
            .gives(&[R::Service(B::CovertAction, 14), R::Tech("offensive_cyber"), R::Infamy(4)]),
        focus("rus_arctic", ARM, "Arctic Development", "sailboat", 210, "Build ice-breakers, radar stations and gas fields along the northern sea route.").any(&["rus_mass", "rus_little_green", "rus_far_east"]).needs(&[C::Finished(20)])
            .gives(&[R::Gain(E::Navy, 10), R::Factory(Good::Gas), R::Gain(E::Prestige, 4)]),
        focus("rus_after", STA, "Succession Planning", "hourglass", 210, "Prepare an orderly transfer of power after a long presidency.").any(&["rus_court", "rus_rule_law", "rus_managed"]).needs(&[C::Finished(24)])
            .gives(&[R::Succession(20), R::Legitimacy(6), R::Gain(E::Administration, 5)]),
    ],
    spirits: &[
        spirit("rus_default", "Aftermath of the Default", "trend_down", "Families that lost their savings in 1998 still distrust banks and the rouble.", &[(E::Income, -6)], End::Open).opening(),
        spirit("rus_mountain_war", "North Caucasus War", "fire", "The war brings mounting casualties and drains the army's budget.", &[(E::PublicMood, -1), (E::Procurement, -3)], End::Open).opening(),
        spirit("rus_courts", "Independent Judiciary", "scales", "Reliable courts protect citizens and encourage investment.", &[(E::Income, 12), (E::PublicMood, 1)], End::While(C::Elected)),
        spirit("rus_vertical", "Closed Leadership", "lock", "Officials report success and conceal problems from the leadership.", &[(E::Covert, 12), (E::PublicMood, -1)], End::Rule),
        spirit("rus_tap", "Energy Leverage", "gas_pump", "Gas exports give Russia income and influence over its customers.", &[(E::InfluenceGain, 6), (E::Income, 6)], End::While(C::Exports(Good::Gas))),
        spirit("rus_reserve", "Stabilisation Fund", "vault", "Saved oil income protects the budget when prices fall.", &[(E::Income, 6), (E::PublicMood, 1)], End::Years(12)),
        spirit("rus_european", "European Cooperation", "house", "Open trade and travel strengthen ties with Europe.", &[(E::Income, 8), (E::EnvoyEffect, 6)], End::While(C::InfamyBelow(25))),
        spirit("rus_besieged", "Besieged Fortress", "castle_turret", "Isolation unites part of the public but damages trade and research.", &[(E::PublicMood, 1), (E::Income, -12), (E::Research, -3)], End::Years(12)),
    ],
    letters: &[
        letter("rus_owner", "An Oligarch Enters Politics", "One of the richest men in the country has begun to fund newspapers and opposition parties.", &[
            ("Bring a case in open court", &[R::Legitimacy(3), R::Group(G::Business, -3)]),
            ("Arrest him and seize assets", &[R::Gain(E::Cash, 40), R::Group(G::Business, -10), R::World(-3), R::Group(G::Security, 6)]),
        ]),
    ],
};
