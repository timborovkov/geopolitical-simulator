//! Indonesia. Background: the first freely elected assembly in decades, a president
//! chosen by that assembly in October 1999, new laws that give districts power and
//! money, banks taken over by the state after the crisis of 1997 and 1998, war in Aceh,
//! killings between communities in the Moluccas, the loss of East Timor, and an army
//! with reserved seats in parliament.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "IDN",
    motto: "A new democracy across an archipelago",
    limbs: ["Banks and Resources", "Faiths and Schools", "Reformasi", "Southeast Asia", "The Armed Forces"],
    trunk: [
        local("State Budget After the Crisis", "Agree with lenders on spending while prices settle.", &[]),
        local("Java-Bali Power Contracts", "Renegotiate dear power contracts signed before the crisis.", &[]),
        local("Rice Logistics Agency", "Keep rice in store on every large island and publish the prices.", &[]),
        local("Textiles and Furniture", "Win back buyers who moved their orders during the unrest of 1998.", &[R::Factory(Good::Consumer)]),
        local("Free Press Protected", "Register newspapers without licences and end calls from the ministry.", &[R::Group(G::Civic, 4)]),
        local("Civil Service Neutrality", "Officials may no longer campaign for a party.", &[]),
        local("Village Development Grants", "Villages choose a road, a well or a clinic and build it themselves.", &[]),
        local("Return to World Diplomacy", "Rebuild the foreign ministry's standing after East Timor.", &[]),
        local("Jakarta as Asean Host", "Invite the ministers of the region to regular talks.", &[R::Region("southeast_asia", 3)]),
        local("Intelligence Under Law", "Set limits for services that once watched every village.", &[]),
        local("Police Apart from the Army", "Complete the separation that began in April 1999.", &[]),
        local("Archipelago Command", "Plan patrols of navy and air force between the islands.", &[]),
    ],
    late: LATE,
    own: &[
        focus("idn_3", ECO, "Bank Restructuring", "bank", 160, "Clean the balance sheets of the banks that the state took over.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("idn_crisis"), R::Gain(E::Income, 5), R::Gain(E::Cash, -25)]).lean(14),
        focus("idn_sell", ECO, "Quick Sale to Foreign Buyers", "handshake", 140, "Sell seized banks and firms soon, although prices are low.").all(&["idn_3"]).not(&["idn_keep"])
            .gives(&[R::Gain(E::Cash, 45), R::Law(S::OpenTrade), R::Party(-6), R::Toward("USA", 4), R::Toward("SGP", 6)]).lean(4),
        focus("idn_keep", ECO, "Assets Held by the State", "vault", 150, "Keep the seized firms until prices recover, with a risk of favours.").all(&["idn_3"]).not(&["idn_sell"])
            .gives(&[R::Law(S::GuidedMarket), R::Group(G::CivilService, 5), R::Party(4), R::Legitimacy(-3), R::Letter("idn_tycoon", 700)]).lean(2),
        focus("idn_small", ECO, "Credit for Small Traders", "storefront", 140, "Give small loans to the traders and farmers who create most jobs.").any(&["idn_sell", "idn_keep"])
            .gives(&[R::Gain(E::Income, 7), R::Gain(E::PublicMood, 1), R::Group(G::Farmers, 5), R::Gain(E::Cash, -15)]).lean(6),
        focus("idn_forest", ECO, "Halt to Forest Clearing", "tree", 160, "Stop new permits and prosecute those who burn forest for plantations.").all(&["energy_security"]).not(&["idn_palm"])
            .gives(&[R::Law(S::CleanAir), R::Toward("SGP", 6), R::Toward("MYS", 6), R::Group(G::Business, -7), R::Gain(E::Prestige, 5)]),
        focus("idn_palm", ECO, "Palm Oil and Mining", "mountains", 150, "Grant land for plantations and mines, with smoke and land disputes.").all(&["energy_security"]).not(&["idn_forest"])
            .gives(&[R::Law(S::ExtractFirst), R::Factory(Good::Metals), R::Gain(E::Income, 9), R::Unrest(5), R::Toward("SGP", -4)]).lean(4),
        mission("idn_recovered", ECO, "End of Emergency Lending", "check_circle", "Bring public debt below forty per cent of output at approval of fifty.").all(&["idn_small"])
            .needs(&[C::DebtBelow(40), C::Approval(50)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5)]),

        focus("idn_moluccas", SOC, "Peace in the Moluccas", "dove", 150, "Bring Christian and Muslim leaders together and disarm the militias.").all(&["social_contract"])
            .gives(&[R::EndSpirit("idn_communal"), R::Unrest(-6), R::Group(G::Faith, 3)]).lean(14),
        focus("idn_pancasila", SOC, "Equal Rights for All Faiths", "users_three", 140, "Repeal rules against Chinese customs and protect every place of worship.").all(&["idn_moluccas"]).not(&["idn_sharia"])
            .gives(&[R::Law(S::EqualRights), R::Unrest(-4), R::Toward("CHN", 6), R::Group(G::Faith, -5), R::Group(G::Civic, 6)]).lean(4),
        focus("idn_sharia", SOC, "Religious Law by Province", "church", 130, "Let provinces add rules of faith to family and public life.").all(&["idn_moluccas"]).not(&["idn_pancasila"])
            .gives(&[R::Law(S::FaithSchools), R::Group(G::Faith, 9), R::Group(G::Civic, -7), R::Party(4), R::Unrest(3)]),
        focus("idn_nine_years", SOC, "Nine Years of School", "graduation", 170, "Keep every child in school to the age of fifteen, also on small islands.").any(&["idn_pancasila", "idn_sharia"])
            .gives(&[R::Tech("mass_schooling"), R::Gain(E::Research, 3), R::Gain(E::Cash, -25)]).lean(6),
        focus("idn_transmigrants", SOC, "End of Transmigration", "suitcase", 130, "Stop moving families from Java to other islands at public cost.").all(&["harvest_guarantee"])
            .gives(&[R::Unrest(-5), R::Gain(E::FoodCapacity, -2), R::Gain(E::Cash, 12), R::Legitimacy(3)]).lean(2),

        focus("idn_1", STA, "Amending the Constitution", "scroll", 140, "Continue the changes begun in October 1999 and limit every office.").all(&["open_government"])
            .gives(&[R::Legitimacy(5), R::Gain(E::Influence, 10)]).lean(14),
        focus("idn_direct", STA, "President Elected by Voters", "check_circle", 190, "Let the people and not the assembly choose the head of state.").all(&["idn_1"]).not(&["idn_assembly"]).open(&[C::Elected])
            .gives(&[R::Law(S::OpenBallot), R::Legitimacy(9), R::Gain(E::LegislativeSupport, -6), R::Law(S::PresidentialRule)]).lean(2),
        focus("idn_assembly", STA, "Government by the Assembly", "bank", 180, "Make ministers answer to the assembly and leave the president few powers.").all(&["idn_1"]).not(&["idn_direct"]).open(&[C::Elected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Group(G::Civic, 5), R::Gain(E::Administration, -3)]).lean(2),
        focus("idn_autonomy", STA, "Self-Rule for the Districts", "map_pin", 170, "Hand schools, clinics and a share of oil income to districts and provinces.").all(&["civil_service"]).not(&["idn_federal", "idn_centre"])
            .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-7), R::Gain(E::Administration, -3), R::Gain(E::Income, -4)]).lean(6),
        focus("idn_federal", STA, "Federal Indonesia", "tree_structure", 210, "Replace the unitary state with states that keep most of their revenue.").all(&["civil_service"]).not(&["idn_autonomy", "idn_centre"])
            .gives(&[R::Law(S::FederalStates), R::Unrest(-11), R::Gain(E::Income, -9), R::Group(G::Security, -9), R::Party(-5)]),
        focus("idn_centre", STA, "Unitary State Defended", "fist", 140, "Delay the new laws and keep governors who answer to Jakarta.").all(&["civil_service"]).not(&["idn_autonomy", "idn_federal"])
            .gives(&[R::Law(S::AppointedGovernors), R::Gain(E::Administration, 6), R::Unrest(8), R::Group(G::Security, 6)]).lean(2),
        focus("idn_new_order", STA, "Return of the New Order", "siren", 110, "Restore military rule with a single approved movement.").open(&[C::Unelected])
            .gives(&[R::Spirit("idn_silence"), R::Loyalty(8), R::World(-6), R::Unrest(7)]).lean(-10),
        focus("idn_reformasi", STA, "Second Reformasi", "megaphone", 140, "Release prisoners, admit all parties and hold free elections again.").open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Legitimacy(9), R::World(6), R::Loyalty(-7)]).lean(18),

        focus("idn_2", WOR, "Asean's Largest Member", "users_three", 150, "Lead the association again on trade, haze and sea lanes.").all(&["foreign_service"])
            .gives(&[R::Region("southeast_asia", 6), R::Gain(E::Prestige, 3), R::Gain(E::InfluenceGain, 4)]).lean(12),
        focus("idn_timor", WOR, "Friendship with East Timor", "heart", 150, "Accept the vote of 1999, return refugees and open the border.").all(&["idn_2"]).not(&["idn_offended"])
            .gives(&[R::World(5), R::Toward("AUS", 9), R::Toward("PRT", 9), R::Group(G::Security, -6), R::Letter("idn_dili", 400)]).lean(4),
        focus("idn_offended", WOR, "Distance to Canberra", "flag", 120, "Reject foreign inquiries into East Timor and end the security treaty talks.").all(&["idn_2"]).not(&["idn_timor"])
            .gives(&[R::Toward("AUS", -9), R::World(-3), R::Party(7), R::Group(G::Security, 6)]),
        focus("idn_axis", WOR, "Closer to Asia's Giants", "compass", 160, "Seek trade and credit from Beijing and New Delhi as well as the West.").any(&["idn_timor", "idn_offended"])
            .gives(&[R::Toward("CHN", 8), R::Toward("IND", 8), R::Offer("CHN", Pact::Trade), R::Toward("USA", -3)]).lean(4),
        focus("idn_malacca", WOR, "Safety in the Malacca Strait", "waves", 160, "Patrol against pirates together with Malaysia and Singapore.").all(&["summit_circuit"])
            .gives(&[R::Toward("MYS", 7), R::Toward("SGP", 7), R::Toward("JPN", 5), R::Gain(E::Navy, 4)]).lean(4),
        mission("idn_leader", WOR, "Voice of the Region", "star", "Reach prestige of thirty-five with four trade agreements.").all(&["idn_2"])
            .needs(&[C::Prestige(35), C::TradePartners(4), C::Finished(6)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Income, 6)]),

        focus("idn_barracks", ARM, "Army Out of Politics", "door_open", 170, "End reserved seats in parliament and military posts in the provinces.").all(&["force_review"]).not(&["idn_dual"])
            .gives(&[R::Law(S::CommunityPolicing), R::Legitimacy(7), R::Group(G::Security, -11), R::World(3)]).lean(4),
        focus("idn_dual", ARM, "Two Duties of the Army", "castle_turret", 120, "Let the army keep its role in defence and in public affairs.").all(&["force_review"]).not(&["idn_barracks"])
            .gives(&[R::Group(G::Security, 9), R::Gain(E::Readiness, 6), R::Loyalty(4), R::Legitimacy(-6), R::World(-2)]).lean(2),
        focus("idn_aceh_talks", ARM, "Ceasefire in Aceh", "peace", 160, "Talk with the Free Aceh Movement about self-rule and withdraw units.").any(&["idn_barracks", "idn_dual"]).not(&["idn_aceh_war"])
            .gives(&[R::EndSpirit("idn_aceh"), R::Unrest(-8), R::Gain(E::Prestige, 4), R::Group(G::Security, -6)]).lean(4),
        focus("idn_aceh_war", ARM, "Offensive in Aceh", "sword", 140, "Send more battalions against the rebels. Villages will suffer.").any(&["idn_barracks", "idn_dual"]).not(&["idn_aceh_talks"])
            .gives(&[R::EndSpirit("idn_aceh"), R::Gain(E::Army, 7), R::Unrest(9), R::Infamy(3), R::World(-4)]),
        focus("idn_navy", ARM, "A Navy for the Islands", "anchor", 190, "Build patrol boats in Surabaya to stop smuggling and illegal fishing.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 10), R::Gain(E::FoodCapacity, 3), R::Gain(E::Cash, -30)]).lean(4),
    ],
    spirits: &[
        spirit("idn_crisis", "After the Asian Crisis", "bank", "Banks are in state hands, and many firms cannot pay their foreign loans.", &[(E::Income, -8), (E::Production, -2)], End::Open).opening(),
        spirit("idn_communal", "Violence in the Moluccas", "warning", "Christians and Muslims have fought on Ambon and nearby islands since January 1999.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("idn_aceh", "War in Aceh", "mountains", "Rebels fight for independence in the north of Sumatra, and civilians are killed.", &[(E::EnvoyEffect, -4), (E::Income, -2)], End::Open).opening(),
        spirit("idn_silence", "Fear in the Villages", "lock", "Soldiers sit in every district office, and newspapers have lost their licences.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -5)], End::Rule),
    ],
    letters: &[
        letter("idn_tycoon", "An Old Owner Bids Again", "A businessman whose bank was rescued offers to buy his firms back through friends at a tenth of their debt.", &[
            ("Refuse and prosecute", &[R::Legitimacy(6), R::Group(G::Business, -6), R::Gain(E::Cash, -10)]),
            ("Accept the offer", &[R::Gain(E::Cash, 25), R::Legitimacy(-8), R::Group(G::Business, 5)]),
        ]),
        letter("idn_dili", "Trials over East Timor", "Dili and the United Nations ask what will happen to officers accused of crimes in 1999.", &[
            ("Open trials in Jakarta", &[R::World(4), R::Legitimacy(4), R::Group(G::Security, -7)]),
            ("Offer a joint commission", &[R::World(-2), R::Group(G::Security, 3), R::Toward("AUS", -3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("idn_subsidy", ECO, "Fuel Subsidy Replaced", "gas_pump", 150, "Raise fuel prices and pay the poorest third in cash.").all(&["idn_small"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Income, 12), R::Gain(E::Approval, -6), R::Unrest(6), R::Law(S::SocialInsurance)]).lean(4),
        focus("idn_smelters", ECO, "Ore Smelted at Home", "factory", 190, "Forbid the export of raw ore so that metal is made in the country.").all(&["idn_small"]).needs(&[C::Finished(18)])
            .gives(&[R::Factory(Good::Metals), R::Tech("advanced_alloys"), R::World(-3), R::Gain(E::Income, 5)]).lean(4),
        focus("idn_insurance", SOC, "One National Health Card", "first_aid", 180, "Insure farmers and street traders together with officials.").all(&["idn_nine_years"]).needs(&[C::Finished(16)])
            .gives(&[R::Law(S::NationalHealth), R::Gain(E::PublicMood, 1), R::Party(6), R::Gain(E::Income, -8)]).lean(4),
        focus("idn_warning", SOC, "Tsunami and Quake Warning", "waves", 160, "Place sensors at sea and sirens on the coasts of a restless earth.").any(&["idn_nine_years", "idn_transmigrants"]).needs(&[C::Finished(14)])
            .gives(&[R::Tech("earth_observation"), R::Gain(E::Administration, 4), R::Gain(E::Cash, -20), R::Toward("JPN", 3)]).lean(2),
        focus("idn_kpk", STA, "Anti-Corruption Court", "scales", 170, "A separate commission and court may arrest ministers and governors.").any(&["idn_direct", "idn_assembly"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(9), R::Party(-6), R::Gain(E::Income, 5)]).lean(4),
        focus("idn_papua", STA, "Special Status for Papua", "users", 170, "Leave mining income and local offices to the Papuans.").any(&["idn_autonomy", "idn_federal", "idn_centre"]).needs(&[C::Finished(17)])
            .gives(&[R::Unrest(-8), R::Gain(E::Income, -5), R::World(3), R::Group(G::Security, -5)]).lean(2),
        focus("idn_bandung", WOR, "Bandung Remembered", "globe", 170, "Call Asian and African governments together as in 1955.").all(&["idn_axis"]).needs(&[C::Finished(16), C::Prestige(25)])
            .gives(&[R::Region("africa", 4), R::Gain(E::Prestige, 7), R::Gain(E::EnvoyEffect, 5), R::Gain(E::Cash, -15)]).lean(4),
        focus("idn_natuna", ARM, "Patrols off the Natunas", "crosshair", 160, "Protect fishing grounds and gas fields in the north, also from friends.").all(&["idn_navy"]).needs(&[C::Finished(19)])
            .gives(&[R::Gain(E::Navy, 7), R::Gain(E::Air, 5), R::Toward("CHN", -6), R::Heat(F::SouthChinaSea, 3)]),
    ],
    spirits: &[],
    letters: &[],
};
