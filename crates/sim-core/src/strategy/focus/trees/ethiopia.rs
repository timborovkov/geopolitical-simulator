//! Ethiopia. Background: a border war with Eritrea since May 1998 and a peace plan of
//! the Organisation of African Unity on the table, a constitution of 1995 that divides
//! the state by peoples and lets each of them leave, public ownership of all land,
//! drought in the south-east, no port of its own and very little electricity.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "ETH",
    motto: "Many peoples, one state and a war at the border",
    limbs: ["Land and Water", "Harvest and Health", "Peoples and State", "Horn of Africa", "The Front"],
    trunk: [
        local("Birr and Budget Office", "Finance war and services without printing money.", &[]),
        local("Rural Electrification", "Bring power to market towns that have never had it.", &[]),
        local("Emergency Food Reserve", "Fill grain stores before the rains fail again.", &[]),
        local("Coffee at a Fair Price", "Wash, grade and sell coffee under the names of its regions.", &[]),
        local("Radio in Many Languages", "Broadcast laws and debates in Amharic, Oromo, Tigrinya and Somali.", &[]),
        local("Training for District Offices", "Teach accounting and planning to officials of the districts.", &[]),
        local("Health Posts in Villages", "Two trained women in every village give vaccines and advice.", &[]),
        local("Envoys to Donor Capitals", "Explain the country's needs where aid is decided.", &[]),
        local("Host of the OAU", "Prepare Addis Ababa for more African meetings and offices.", &[R::Region("africa", 3)]),
        local("Border Listening Units", "Intercept field radio along the northern front.", &[]),
        local("Supply of the Northern Front", "Move water, fuel and spare parts to the trenches on time.", &[]),
        local("Staff College at Debre Zeit", "Train officers of all peoples for joint operations.", &[]),
    ],
    late: LATE,
    own: &[
        focus("eth_3", ECO, "Farm First Strategy", "plant", 150, "Put roads, seed and advice for small farmers before heavy industry.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("eth_dry_years"), R::Gain(E::FoodCapacity, 6), R::Group(G::Farmers, 6)]).lean(14),
        focus("eth_state_land", ECO, "Land Kept by the State", "map", 140, "Families receive certificates to use land, but nobody may sell it.").all(&["eth_3"]).not(&["eth_land_title"])
            .gives(&[R::Law(S::StateLand), R::Unrest(-4), R::Gain(E::Administration, 3), R::Group(G::Farmers, 3)]).lean(4),
        focus("eth_land_title", ECO, "Land as Private Property", "file_text", 160, "Let farmers own, sell and mortgage their fields, against the constitution's rule.").all(&["eth_3"]).not(&["eth_state_land"])
            .gives(&[R::Law(S::LandMarket), R::Gain(E::Income, 8), R::Gain(E::Production, 1), R::Unrest(6), R::Loyalty(-4)]),
        focus("eth_factories", ECO, "Leather, Textiles and Cement", "factory", 170, "Guide public credit to a few industries that use local materials.").any(&["eth_state_land", "eth_land_title"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Consumer), R::Gain(E::Income, 5), R::Gain(E::Cash, -20)]).lean(6),
        focus("eth_nile", ECO, "Dams on the Blue Nile", "drop", 210, "Plan large dams for power, although Egypt and Sudan object.").all(&["energy_security"]).not(&["eth_small_water"])
            .gives(&[R::Gain(E::EnergyCapacity, 12), R::Toward("EGY", -10), R::Toward("SDN", -5), R::Party(6), R::Gain(E::Cash, -45)]),
        focus("eth_small_water", ECO, "Small Dams and Irrigation", "waves", 160, "Build many small works and share plans with the states downstream.").all(&["energy_security"]).not(&["eth_nile"])
            .gives(&[R::Gain(E::FoodCapacity, 7), R::Gain(E::EnergyCapacity, 4), R::Toward("EGY", 6), R::Toward("SDN", 5), R::Gain(E::Cash, -20)]).lean(4),
        mission("eth_debt_relief", ECO, "Relief of Foreign Debt", "receipt", "Be at peace with public debt below seventy per cent of output.").all(&["eth_factories"])
            .needs(&[C::Peace, C::DebtBelow(70)]).gives(&[R::Gain(E::Income, 11), R::World(2)]),

        focus("eth_relief", SOC, "Relief for the Ogaden", "hand_heart", 130, "Send food and water to herders in the dry south-east, also from abroad.").all(&["social_contract"])
            .gives(&[R::Unrest(-5), R::Toward("SOM", 5), R::Gain(E::Approval, 4), R::Gain(E::Cash, -15)]).lean(12),
        focus("eth_settle", SOC, "Voluntary Resettlement", "suitcase", 150, "Move families from the worn highlands to land in the west.").all(&["eth_relief"]).not(&["eth_terraces"])
            .gives(&[R::Gain(E::FoodCapacity, 7), R::Unrest(5), R::Gain(E::Cash, -15), R::Group(G::Farmers, -2)]),
        focus("eth_terraces", SOC, "Terraces and Trees", "tree", 170, "Pay villagers in grain to terrace slopes and plant trees at home.").all(&["eth_relief"]).not(&["eth_settle"])
            .gives(&[R::Gain(E::FoodCapacity, 5), R::Gain(E::PublicMood, 1), R::Group(G::Farmers, 4), R::Gain(E::Income, -2)]).lean(4),
        focus("eth_school_all", SOC, "A School in Every Village", "graduation", 170, "Build schools from local stone and teach in the children's language.").any(&["eth_settle", "eth_terraces"])
            .gives(&[R::Tech("mass_schooling"), R::Gain(E::Research, 3), R::Gain(E::Cash, -25)]).lean(6),
        focus("eth_hiv", SOC, "AIDS and Malaria Programme", "pill", 150, "Test, treat and hand out bed nets with help from abroad.").all(&["harvest_guarantee"])
            .gives(&[R::Tech("universal_vaccination"), R::Gain(E::Production, 2), R::Gain(E::Cash, -20)]).lean(6),

        focus("eth_1", STA, "Debate on the Federation", "chats", 130, "Hear parties and elders on five years of the federal constitution.").all(&["open_government"])
            .gives(&[R::Legitimacy(4), R::Gain(E::Influence, 10)]).lean(12),
        focus("eth_peoples", STA, "Federation of Peoples", "tree_structure", 170, "Keep states by language and the right of each people to leave.").all(&["eth_1"]).not(&["eth_union", "eth_coalition"])
            .gives(&[R::Law(S::FederalStates), R::Unrest(-7), R::Party(-3), R::Gain(E::Administration, -2)]).lean(4),
        focus("eth_union", STA, "One Ethiopian Citizenship", "users", 200, "Redraw states by geography and drop the right to leave.").all(&["eth_1"]).not(&["eth_peoples", "eth_coalition"])
            .gives(&[R::Law(S::AppointedGovernors), R::Gain(E::Administration, 7), R::Unrest(9), R::Party(6), R::Legitimacy(-2)]),
        focus("eth_coalition", STA, "Coalition Beyond the Front", "users_three", 170, "Share ministries with parties that stand outside the ruling front.").all(&["eth_1"]).not(&["eth_peoples", "eth_union"])
            .gives(&[R::Legitimacy(8), R::Unrest(-6), R::Loyalty(-7), R::Party(-8), R::World(3)]),
        focus("eth_contest", STA, "An Open Election", "calendar", 160, "Admit observers, opposition rallies and private radio before the vote.").any(&["eth_peoples", "eth_union", "eth_coalition"]).not(&["eth_front"]).open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Law(S::ProportionalBallot), R::Legitimacy(8), R::Party(-9), R::World(5)]).lean(2),
        focus("eth_front", STA, "Rule of the Front", "fist", 150, "Turn the ruling front into the only party that can govern.").any(&["eth_peoples", "eth_union", "eth_coalition"]).not(&["eth_contest"]).open(&[C::Elected])
            .gives(&[R::Law(S::OnePartyRule), R::Loyalty(8), R::Unrest(9), R::World(-6), R::Legitimacy(-7)]).lean(-2),
        focus("eth_oromo_talks", STA, "Talks with Armed Oromo Groups", "handshake", 160, "Offer a return to politics in exchange for a ceasefire.").all(&["civil_service"])
            .gives(&[R::Unrest(-8), R::Group(G::Security, -5), R::Letter("eth_exiles", 360)]).lean(4),
        focus("eth_return", STA, "Restored Constitution", "scroll", 150, "End rule without elections and return to the federal constitution.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(6), R::Loyalty(-7)]).lean(14),

        focus("eth_2", WOR, "Peace Plan of the OAU", "scroll", 140, "Answer the African peace plan for the border with Eritrea point by point.").all(&["foreign_service"])
            .gives(&[R::Region("africa", 3), R::Gain(E::Prestige, 3), R::Talks(F::Horn, 8)]).lean(14),
        focus("eth_border_court", WOR, "Border Set by Arbitration", "gavel", 170, "Stop fighting and accept the line that judges draw, wherever it runs.").all(&["eth_2"]).not(&["eth_own_line"])
            .gives(&[R::EndSpirit("eth_war"), R::Talks(F::Horn, 20), R::Heat(F::Horn, -14), R::Toward("ERI", 10), R::Party(-6), R::Letter("eth_badme", 720)]).lean(4),
        focus("eth_own_line", WOR, "Border Taken by Arms", "sword", 150, "Reject the plan until the army holds every place that is claimed.").all(&["eth_2"]).not(&["eth_border_court"])
            .gives(&[R::EndSpirit("eth_war"), R::Claim("ERI"), R::Heat(F::Horn, 14), R::Gain(E::Army, 6), R::Party(7), R::Gain(E::Cash, -40)]),
        focus("eth_djibouti", WOR, "Railway and Port of Djibouti", "train", 190, "Renew the old railway and lease berths in Djibouti.").any(&["eth_border_court", "eth_own_line"]).not(&["eth_many_ports"])
            .gives(&[R::EndSpirit("eth_no_port"), R::Toward("DJI", 10), R::Gain(E::Income, 7), R::Gain(E::Cash, -30)]).lean(4),
        focus("eth_many_ports", WOR, "Ports in Sudan and Berbera", "path", 180, "Spread trade over roads to Port Sudan, Berbera and Mombasa.").any(&["eth_border_court", "eth_own_line"]).not(&["eth_djibouti"])
            .gives(&[R::EndSpirit("eth_no_port"), R::Toward("SDN", 7), R::Toward("KEN", 6), R::Gain(E::Income, 5), R::Toward("DJI", -4)]).lean(2),
        focus("eth_somalia", WOR, "Buffer in Somalia", "shield", 150, "Support friendly administrations across the border against armed Islamists.").all(&["summit_circuit"])
            .gives(&[R::Toward("SOM", 5), R::Toward("USA", 6), R::Region("africa", 3), R::Infamy(1)]).lean(2),

        focus("eth_demobilise", ARM, "Soldiers Back to the Farms", "dove", 160, "Discharge the wartime recruits with seed, tools and an ox.").all(&["force_review"]).not(&["eth_standing"])
            .gives(&[R::Gain(E::Army, -9), R::Gain(E::Income, 10), R::Gain(E::FoodCapacity, 4), R::World(2)]).lean(2),
        focus("eth_standing", ARM, "Large Standing Army", "users", 140, "Keep the largest army of the region and buy aircraft and artillery.").all(&["force_review"]).not(&["eth_demobilise"])
            .gives(&[R::Gain(E::Army, 7), R::Gain(E::Air, 7), R::Gain(E::Income, -7), R::Loyalty(4)]).lean(2),
        focus("eth_national_army", ARM, "Army of All Peoples", "users_three", 160, "Recruit officers from every region, not mainly from the north.").any(&["eth_demobilise", "eth_standing"])
            .gives(&[R::Commander, R::Legitimacy(5), R::Unrest(-4), R::Loyalty(-3)]).lean(4),
        focus("eth_au_force", ARM, "Troops for African Peace", "peace", 160, "Offer trained battalions to missions in Africa and earn trust abroad.").all(&["joint_command"])
            .gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Cash, 15), R::Region("africa", 4)]).lean(4),
    ],
    spirits: &[
        spirit("eth_war", "War with Eritrea", "sword", "Hundreds of thousands of soldiers face each other along the disputed border.", &[(E::Income, -8), (E::EnvoyEffect, -4)], End::Open).opening(),
        spirit("eth_dry_years", "Drought in the South-East", "drop", "The rains have failed again, and herds are dying in the Ogaden.", &[(E::PublicMood, -1), (E::Production, -1)], End::Open).opening(),
        spirit("eth_no_port", "Without a Port", "anchor", "Trade used to pass through Eritrean ports. Now it takes longer and dearer roads.", &[(E::Income, -5)], End::Open).opening(),
    ],
    letters: &[
        letter("eth_badme", "The Line on the Map", "The judges give a small town for which thousands died to the other side. The army asks not to withdraw.", &[
            ("Withdraw as promised", &[R::World(5), R::Toward("ERI", 10), R::Party(-9), R::Unrest(4)]),
            ("Ask for new talks", &[R::Toward("ERI", -9), R::World(-3), R::Party(5), R::Heat(F::Horn, 7)]),
        ]),
        letter("eth_exiles", "Exiles Ask for Guarantees", "Leaders of armed groups will come home if foreign diplomats stand beside them at the airport.", &[
            ("Give the guarantees", &[R::Unrest(-6), R::World(3), R::Group(G::Security, -4)]),
            ("Offer only an amnesty", &[R::Unrest(3), R::Loyalty(4)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("eth_parks", ECO, "Industrial Parks", "buildings", 190, "Prepare land, power and customs for foreign clothing makers.").all(&["eth_factories"]).needs(&[C::Finished(17)])
            .gives(&[R::Factory(Good::Consumer), R::Toward("CHN", 5), R::Gain(E::Income, 6), R::Gain(E::Cash, -30)]).lean(4),
        focus("eth_telecom", ECO, "Telephone Monopoly Opened", "device_mobile", 160, "License private networks beside the state company.").all(&["eth_factories"]).needs(&[C::Finished(14)])
            .gives(&[R::Gain(E::Cash, 30), R::Gain(E::Research, 2), R::Gain(E::Income, 5), R::Loyalty(-4)]),
        focus("eth_safety_net", SOC, "Food for Work Each Year", "grains", 160, "Give poor households work and food every lean season, not only in famine.").all(&["eth_school_all"]).needs(&[C::Finished(13)])
            .gives(&[R::Law(S::WorkTested), R::Gain(E::PublicMood, 1), R::Unrest(-5), R::Gain(E::Cash, -20)]).lean(6),
        focus("eth_universities", SOC, "Universities in the Regions", "student", 190, "Found universities outside the capital, although lecturers are few.").any(&["eth_school_all", "eth_hiv"]).needs(&[C::Finished(16)])
            .gives(&[R::Tech("open_universities"), R::Gain(E::Research, 4), R::Gain(E::Cash, -30)]).lean(4),
        focus("eth_capital_plan", STA, "Addis Ababa and Its Farmers", "map_pin", 160, "Agree with the Oromo state on how far the capital may grow.").any(&["eth_contest", "eth_front", "eth_oromo_talks"]).needs(&[C::Finished(15)])
            .gives(&[R::Unrest(-7), R::Group(G::Farmers, 5), R::Gain(E::Income, -3), R::Legitimacy(3)]).lean(2),
        focus("eth_federal_bench", STA, "Constitutional Judges", "scales", 170, "Move the last word on the constitution from politicians to judges.").all(&["eth_contest"]).open(&[C::Elected]).needs(&[C::Finished(18)])
            .gives(&[R::Law(S::ConstitutionalCourt), R::Legitimacy(7), R::Party(-4)]).lean(4),
        focus("eth_nile_treaty", WOR, "Nile Basin Treaty", "signature", 190, "Seek one treaty on the river with all states from source to mouth.").any(&["eth_djibouti", "eth_many_ports"]).needs(&[C::Finished(17)])
            .gives(&[R::Toward("EGY", 7), R::Toward("SDN", 6), R::Toward("UGA", 6), R::Gain(E::Prestige, 5)]).lean(4),
        focus("eth_air_defence", ARM, "Air Force Modernisation", "airplane", 180, "Renew aircraft, radar and pilot training at Debre Zeit.").any(&["eth_national_army", "eth_au_force"]).needs(&[C::Finished(18)])
            .gives(&[R::Gain(E::Air, 10), R::Tech("early_warning_radar"), R::Gain(E::Cash, -30)]),
    ],
    spirits: &[],
    letters: &[],
};
