//! Ukraine. Background: a decade of shrinking output that has just reached its floor, a
//! disputed gas debt, wages paid late or in goods, collective farms dissolved by decree a
//! month ago, regional business houses, one last working reactor at Chornobyl, a large
//! army built for another state, Crimean Tatars who are coming home, a foreign fleet that
//! rents berths at Sevastopol, and two directions in which the road can lead.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "UKR",
    motto: "A young state choosing its own direction",
    limbs: ["Steel, Gas and Farmland", "Wages, Health and Language", "President and Parliament", "A Many-Sided Policy", "The Inherited Army"],
    trunk: [
        local("Pay Wages in Money", "End payment in goods and make sure public employees receive their wages in cash.", &[]),
        local("Metering at the Gas Border", "Measure gas deliveries accurately so that supply and debt can be agreed with Moscow.", &[]),
        local("Larger Grain Harvests", "Raise harvests on some of the most fertile soil in the world.", &[R::Group(G::Farmers, 4)]),
        local("Steel for Export", "Increase output at the steelworks and ship more through the port of Mariupol.", &[R::Factory(Good::Steel)]),
        local("Open Parliament Files", "Publish the full record of debates and decisions since independence in 1991.", &[]),
        local("Fewer Business Inspections", "Limit each firm to one yearly inspection so that small businesses face less harassment.", &[]),
        local("Factory Clinics and Schools", "Keep hospitals and camps running where the factories that owned them have closed.", &[]),
        local("A New Foreign Service", "Train diplomats and establish embassies for a state that is less than ten years old.", &[]),
        local("A Multi-Vector Policy", "Keep working relations with Russia, Europe and the United States at the same time.", &[]),
        local("Security Service Reform", "Turn the former Soviet security apparatus into a national service.", &[]),
        local("Reorganise the Armed Forces", "Move units and equipment inherited from the Soviet army to suit national defence.", &[]),
        local("Ukrainian in the Army", "Issue orders and manuals in one language so that units work together more easily.", &[]),
    ],
    late: LATE,
    own: &[
        focus("ukr_1", ECO, "Settle the Gas Debt", "receipt", 150, "Agree the amount owed to Russia and pay it, improving relations and energy supply.").all(&["energy_security"])
            .gives(&[R::EndSpirit("ukr_gas_debt"), R::Toward("RUS", 6), R::Gain(E::Cash, -30), R::Gain(E::EnergyCapacity, 3)]).lean(16),
        focus("ukr_cash_only", ECO, "Cash Payments for Energy", "lightning", 140, "End barter in the electricity market, raising revenue at the expense of well-connected firms.").all(&["ukr_1"]).not(&["ukr_barter"])
            .gives(&[R::Gain(E::Income, 12), R::Group(G::Business, -7), R::Legitimacy(4), R::Unrest(3)]).lean(12),
        focus("ukr_barter", ECO, "Tolerate Barter Trade", "swap", 90, "Let large firms settle debts in coal, steel and gas, which suits them but costs the state revenue.").all(&["ukr_1"]).not(&["ukr_cash_only"])
            .gives(&[R::Group(G::Business, 9), R::Party(6), R::Gain(E::Income, -4), R::Legitimacy(-5), R::Factory(Good::Coal)]).lean(-10),
        focus("ukr_3", ECO, "Break Up Collective Farms", "grains", 160, "Turn shares in the collective farms into real plots owned by the people who work them.").all(&["harvest_guarantee"])
            .gives(&[R::EndSpirit("ukr_kolkhoz"), R::Law(S::LandReform), R::Gain(E::FoodCapacity, 5), R::Group(G::Farmers, 4)]).lean(14),
        focus("ukr_family_fields", ECO, "Support Family Farms", "plant", 140, "Offer credit and machinery to small farmers who cannot borrow from commercial banks.").all(&["ukr_3"]).not(&["ukr_agroholding"])
            .gives(&[R::Group(G::Farmers, 9), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -18), R::Unrest(-3)]).lean(4),
        focus("ukr_agroholding", ECO, "Large Farm Companies", "tractor", 160, "Let companies lease vast fields for export crops, at the expense of small farmers.").all(&["ukr_3"]).not(&["ukr_family_fields"])
            .gives(&[R::Factory(Good::Grain), R::Factory(Good::Grain), R::Gain(E::Income, 5), R::Group(G::Farmers, -6), R::Group(G::Business, 5)]).lean(4),
        focus("ukr_open_sale", ECO, "Open Privatisation", "gavel", 130, "Sell state firms at public auctions with open bidding for the highest price.").all(&["growth_compact"]).not(&["ukr_friendly_sale"])
            .gives(&[R::Gain(E::Cash, 60), R::Law(S::OpenRecords), R::Legitimacy(6), R::Group(G::Business, -6)]).lean(10),
        focus("ukr_friendly_sale", ECO, "Insider Privatisation", "briefcase", 80, "Sell state firms cheaply to allies of the government in return for political support.").all(&["growth_compact"]).not(&["ukr_open_sale"])
            .gives(&[R::Gain(E::Cash, 16), R::Group(G::Business, 10), R::Party(8), R::Legitimacy(-7)]).lean(-14),
        focus("ukr_rockets", ECO, "Commercial Rocket Launches", "rocket_launch", 180, "Use the rocket works at Dnipropetrovsk to launch satellites for foreign customers.").any(&["export_offensive", "ukr_open_sale"])
            .gives(&[R::Tech("satellite_imaging"), R::Factory(Good::Electronics), R::Toward("USA", 4), R::Toward("BRA", 6), R::Gain(E::Prestige, 4)]).lean(6),
        focus("ukr_big_plane", ECO, "Heavy Transport Aircraft", "airplane", 160, "Support the builders of the world's largest cargo aircraft and win new orders.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Machinery), R::Gain(E::Prestige, 5), R::Gain(E::Air, 5), R::Gain(E::Cash, -20)]),
        mission("ukr_granary", ECO, "Grain Export Drive", "grains", "Sell more grain than you buy, with an industry level of thirty.").all(&["ukr_3"])
            .needs(&[C::Exports(Good::Grain), C::Industry(Good::Grain, 30)]).gives(&[R::Gain(E::Income, 10), R::Region("north_africa", 3), R::Gain(E::InfluenceGain, 4)]),

        focus("ukr_arrears", SOC, "Pay Overdue Pensions", "coins", 120, "Clear months of unpaid pensions and wages, easing unrest at high cost to the budget.").all(&["social_contract"])
            .gives(&[R::EndSpirit("ukr_unpaid"), R::Gain(E::Approval, 7), R::Unrest(-7), R::Gain(E::Cash, -32), R::Party(6)]).lean(18),
        focus("ukr_last_reactor", SOC, "Close the Chornobyl Plant", "radioactive", 160, "Shut the last working reactor in return for Western support, at the cost of power and jobs.").all(&["social_contract"])
            .gives(&[R::World(5), R::Gain(E::EnergyCapacity, -4), R::Toward("DEU", 6), R::Toward("FRA", 5), R::Gain(E::Cash, 22), R::Gain(E::Prestige, 4)]).lean(10),
        focus("ukr_return", SOC, "Return of the Crimean Tatars", "house", 150, "Give land and equal rights to families deported in 1944 who have come home since 1989.").all(&["ukr_arrears"])
            .gives(&[R::Unrest(-5), R::Legitimacy(6), R::Toward("TUR", 7), R::Law(S::EqualRights), R::Gain(E::Cash, -12), R::Group(G::Civic, 5)]).lean(8),
        focus("ukr_two_words", SOC, "Two Languages in Daily Life", "chats", 110, "Accept the use of both Ukrainian and Russian to reduce tension between regions.").any(&["ukr_arrears", "ukr_return"]).not(&["ukr_one_word"])
            .gives(&[R::Unrest(-6), R::Toward("RUS", 4), R::Group(G::Civic, -4), R::Party(4), R::Gain(E::PublicMood, 1)]),
        focus("ukr_one_word", SOC, "Ukrainian in Public Life", "book", 140, "Expand teaching and official use of Ukrainian, despite objections from Moscow.").any(&["ukr_arrears", "ukr_return"]).not(&["ukr_two_words"])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Civic, 7), R::Legitimacy(4), R::Toward("RUS", -6), R::Unrest(3), R::Tech("mass_schooling")]),
        focus("ukr_canary", SOC, "Mine Safety Programme", "hard_hat", 150, "Install gas detectors and better equipment in coal mines, where hundreds of men die each year.").any(&["ukr_arrears", "ukr_cash_only"])
            .gives(&[R::Group(G::Labour, 9), R::Tech("clean_production"), R::Gain(E::Cash, -20), R::Letter("ukr_lamp", 180)]).lean(6),

        focus("ukr_strong_hand", STA, "A Stronger Presidency", "castle_turret", 130, "Use a referendum to reduce the size and powers of parliament.").all(&["open_government"]).not(&["ukr_rada"])
            .gives(&[R::Law(S::PresidentialRule), R::Gain(E::Administration, 4), R::Party(6), R::Group(G::Civic, -7), R::World(-2)]).lean(-4),
        focus("ukr_rada", STA, "Parliamentary Government", "bank", 160, "Make the cabinet answer to parliament, gaining legitimacy but slowing decisions.").all(&["open_government"]).not(&["ukr_strong_hand"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::LegislativeSupport, 7), R::Legitimacy(6), R::World(3), R::Gain(E::Administration, -2)]).lean(6),
        focus("ukr_prosecutor", STA, "Independent Prosecutor", "scales", 150, "Appoint a prosecutor without political ties and pursue corruption at the highest level.").all(&["civil_service"]).not(&["ukr_drawer"])
            .gives(&[R::EndSpirit("ukr_houses"), R::Law(S::WatchdogAgency), R::Legitimacy(8), R::Group(G::Business, -10), R::Toward("USA", 4)]).lean(12),
        focus("ukr_drawer", STA, "Shelve Corruption Cases", "lock", 70, "Close sensitive investigations to protect allies, at the cost of legitimacy.").all(&["civil_service"]).not(&["ukr_prosecutor"])
            .gives(&[R::Group(G::Business, 8), R::Loyalty(5), R::Wing(Wing::OldGuard, 6), R::Legitimacy(-8), R::World(-3)]).lean(-16),
        focus("ukr_vertical", STA, "Direct Rule of the Regions", "fingerprint", 45, "Place governors under strict orders from the capital, backed by a secret police.").open(&[C::Unelected])
            .gives(&[R::Spirit("ukr_silence"), R::Law(S::SecretPolice), R::World(-7), R::Unrest(6), R::Loyalty(7)]).lean(-10),
        focus("ukr_square", STA, "Restore Elections", "flag_banner", 90, "Accept the demands of the protesters and return to elected government.").open(&[C::Unelected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::Approval, 10), R::World(9), R::Legitimacy(5)]).lean(20),

        focus("ukr_2", WOR, "Balance Moscow and the West", "compass", 140, "Accept cooperation from both sides without joining either camp.").all(&["foreign_service"])
            .gives(&[R::Gain(E::EnvoyEffect, 6), R::Toward("RUS", 4), R::Toward("USA", 4), R::Gain(E::Prestige, 3)]).lean(14),
        focus("ukr_west", WOR, "Seek European Membership", "flag", 170, "Apply to join the European Union, improving ties in the West while straining those with Russia.").all(&["ukr_2"]).not(&["ukr_east", "ukr_both"])
            .gives(&[R::JoinOrg("eu"), R::Toward("DEU", 8), R::Toward("FRA", 6), R::Toward("POL", 6), R::Toward("RUS", -8), R::Group(G::Civic, 5)]).lean(8),
        focus("ukr_east", WOR, "Customs Union with Russia", "handshake", 140, "Join closer economic ties with Moscow in return for cheaper gas, against pro-European opinion.").all(&["ukr_2"]).not(&["ukr_west", "ukr_both"])
            .gives(&[R::Toward("RUS", 14), R::Gain(E::EnergyCapacity, 6), R::Gain(E::Income, 5), R::Toward("USA", -5), R::Toward("POL", -5), R::Group(G::Civic, -7)]).lean(-2),
        focus("ukr_both", WOR, "Active Neutrality", "arrows_left_right", 130, "Stay outside both blocs and build ties with China, Turkey and India.").all(&["ukr_2"]).not(&["ukr_west", "ukr_east"])
            .gives(&[R::Gain(E::InfluenceGain, 8), R::Toward("CHN", 7), R::Toward("TUR", 6), R::Toward("IND", 5), R::Gain(E::Prestige, 4)]).lean(4),
        focus("ukr_five_letters", WOR, "Black Sea Partnership", "waves", 140, "Work with Georgia, Azerbaijan, Moldova and Uzbekistan on trade and transport routes.").all(&["summit_circuit"])
            .gives(&[R::Foothold("GEO", 8), R::Foothold("AZE", 6), R::Foothold("MDA", 9), R::Foothold("UZB", 5), R::Toward("RUS", -4)]).lean(10),
        focus("ukr_lease", WOR, "Enforce the Naval Lease", "anchor", 150, "Insist that the Russian fleet respects Ukrainian law and pays its rent in full.").all(&["ukr_2"])
            .gives(&[R::Gain(E::Income, 5), R::Gain(E::Navy, 4), R::Legitimacy(5), R::Toward("RUS", -4), R::Toward("USA", 4)]).lean(8),
        focus("ukr_posts", WOR, "Mark the Eastern Border", "map_pin", 160, "Survey and mark the long border with Russia, and equip the border guard.").any(&["ukr_lease", "ukr_west"])
            .gives(&[R::Gain(E::Readiness, 6), R::Law(S::ClosedBorders), R::Legitimacy(4), R::Toward("RUS", -3), R::Service(B::CounterIntelligence, 1)]).lean(10),
        mission("ukr_middle_sea", WOR, "Leader of the Black Sea", "sailboat", "Hold two states of the former union in the sphere, and keep a friend in Ankara.").all(&["ukr_five_letters"])
            .needs(&[C::Region("eurasia", 2), C::Friend("TUR", 40)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Prestige, 5), R::Factory(Good::Services)]),

        focus("ukr_small_army", ARM, "A Smaller Volunteer Army", "gear", 150, "Sell surplus tanks and use the money to pay and train professional soldiers.").all(&["force_review"]).not(&["ukr_mass_army"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 5), R::Gain(E::Army, -7), R::Gain(E::Cash, 14), R::Doctrine(Doctrine::Manoeuvre)]).lean(6),
        focus("ukr_mass_army", ARM, "Keep a Mass Army", "engine", 110, "Maintain conscription and the large tank force, despite the cost to the economy.").all(&["force_review"]).not(&["ukr_small_army"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 9), R::Doctrine(Doctrine::Depth), R::Gain(E::Income, -5)]).lean(4),
        focus("ukr_export_desk", ARM, "Controlled Arms Exports", "package", 130, "Account for the weapons left in Soviet depots and sell them only to approved buyers.").any(&["ukr_small_army", "ukr_mass_army"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Income, 5), R::World(3), R::Treaty("IND", D::Arms, D::Trade)]).lean(6),
        focus("ukr_helmets", ARM, "Ukrainian Peacekeepers", "peace", 120, "Send transport aircraft and troops to United Nations missions abroad.").all(&["joint_command"])
            .gives(&[R::Commander, R::World(3), R::Region("africa", 2), R::Gain(E::Prestige, 4), R::Heat(F::Balkans, -5)]).lean(6),
    ],
    spirits: &[
        spirit("ukr_gas_debt", "The Gas Debt Dispute", "receipt", "Moscow demands two billion dollars, while Kyiv accepts less than half of that sum.", &[(E::Income, -7), (E::EnvoyEffect, -3)], End::Open).opening(),
        spirit("ukr_unpaid", "Unpaid Wages", "package", "Wages arrive late or are paid in goods, which harms both morale and output.", &[(E::PublicMood, -2), (E::Production, -2)], End::Open).opening(),
        spirit("ukr_kolkhoz", "Unfinished Farm Reform", "tractor", "Collective farms were dissolved by decree, but land and machinery have not been shared out.", &[(E::Income, -4)], End::Open).opening(),
        spirit("ukr_houses", "Regional Business Groups", "buildings", "Powerful business groups in three cities influence ministers and public contracts.", &[(E::Procurement, -5), (E::InfluenceGain, -5)], End::Open).opening(),
        spirit("ukr_silence", "Life Under Surveillance", "speaker", "Fear of the security service has ended open political discussion.", &[(E::Covert, 10), (E::PublicMood, -4), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("ukr_lamp", "A Widow's Appeal", "The widow of a miner killed in the Donbas has written to the government. She says that the gas detector at his seam had been switched off because it kept interrupting work. She asks for the most dangerous pits to be closed.", &[
            ("Close the most dangerous pits", &[R::Gain(E::EnergyCapacity, -4), R::Group(G::Labour, 8), R::Legitimacy(7)]),
            ("Grant her a pension", &[R::Gain(E::Cash, -5), R::Group(G::Labour, -3), R::Gain(E::Approval, 1)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("ukr_code", ECO, "Software Industry", "device_mobile", 160, "Support young firms that write software for customers abroad.").any(&["ukr_rockets", "ukr_one_word", "ukr_two_words"]).needs(&[C::Year(2011)])
            .gives(&[R::Tech("cloud_platforms"), R::Factory(Good::Services), R::Factory(Good::Electronics), R::Group(G::Professionals, 7)]),
        focus("ukr_own_gas", ECO, "Gas Imports from the West", "gas_pump", 180, "Reverse the flow of pipelines to buy gas through Slovakia and rely less on Russia.").any(&["ukr_cash_only", "ukr_west"]).needs(&[C::Any(&[C::Cold("RUS", 0), C::Year(2012)])])
            .gives(&[R::Gain(E::EnergyCapacity, 7), R::Foothold("SVK", 7), R::Toward("DEU", 4), R::Toward("RUS", -6), R::Tech("horizontal_drilling")]),
        focus("ukr_town_money", STA, "Local Budgets", "coins", 170, "Let towns and villages keep part of their taxes to pay for local services.").any(&["ukr_rada", "ukr_prosecutor", "ukr_square"]).not(&["ukr_one_centre"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::PublicMood, 1), R::Unrest(-6), R::Legitimacy(5)]).lean(8),
        focus("ukr_one_centre", STA, "Centralised Administration", "target", 130, "Manage the regions from Kyiv for faster decisions, at the risk of local discontent.").any(&["ukr_strong_hand", "ukr_drawer", "ukr_vertical"]).not(&["ukr_town_money"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::CentralRule), R::Gain(E::Administration, 5), R::Loyalty(5), R::Unrest(5)]),
        focus("ukr_workshop_wings", ARM, "Domestic Drone Production", "drone", 170, "Turn small workshops into suppliers of reconnaissance aircraft for the army.").any(&["ukr_export_desk", "ukr_helmets"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Factory(Good::Arms), R::Gain(E::Readiness, 6)]).lean(8),
        focus("ukr_hedgehogs", ARM, "Territorial Defence", "barricade", 180, "Train local volunteers to guard bridges and roads, at considerable cost.").any(&["ukr_posts", "ukr_mass_army"]).needs(&[C::Any(&[C::Cold("RUS", 0), C::TensionAbove(35)])])
            .gives(&[R::Gain(E::Army, 9), R::Doctrine(Doctrine::Depth), R::Spirit("ukr_territorial"), R::Gain(E::Cash, -26)]).lean(10),
        focus("ukr_phone_state", STA, "Digital Public Services", "device_mobile", 160, "Offer passports, licences and certificates online, with fewer offices and less corruption.").any(&["civil_service", "ukr_code"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("electronic_government"), R::Gain(E::Administration, 5), R::Legitimacy(4), R::Group(G::CivilService, -4)]).lean(6),
        focus("ukr_land_for_sale", ECO, "Open the Land Market", "map_trifold", 150, "Allow farmland to be bought and sold, raising investment and concern in the villages.").any(&["ukr_agroholding", "ukr_family_fields"]).needs(&[C::Year(2017)])
            .gives(&[R::Law(S::LandMarket), R::Gain(E::Income, 9), R::Unrest(4), R::Letter("ukr_foreign_field", 120)]),
        focus("ukr_jubilee", SOC, "Independence Generation", "confetti", 190, "Celebrate a generation that has grown up entirely in an independent Ukraine.").any(&["ukr_town_money", "ukr_one_centre", "ukr_phone_state"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("ukr_own_road"), R::Legitimacy(9), R::Unrest(-8), R::Gain(E::Prestige, 7)]),
    ],
    spirits: &[
        spirit("ukr_territorial", "Territorial Defence Units", "users", "Local volunteers train every week to protect their own districts.", &[(E::Combat, 4), (E::PublicMood, 1)], End::Years(12)),
        spirit("ukr_own_road", "Confidence in Independence", "path", "Citizens see the country's own course as settled, which strengthens morale and growth.", &[(E::PublicMood, 2), (E::Income, 8)], End::Years(12)),
    ],
    letters: &[
        letter("ukr_foreign_field", "A Foreign Bid for Farmland", "A company registered in Luxembourg has offered to buy the farmland around nineteen villages. Its real owners are unknown. Villagers ask the government to clarify who the buyers are and whether local schools and jobs would survive.", &[
            ("Sell only to local residents", &[R::Group(G::Farmers, 8), R::Gain(E::Income, -4), R::Group(G::Business, -5)]),
            ("Allow the sale", &[R::Gain(E::Cash, 32), R::Group(G::Farmers, -8), R::Legitimacy(-4)]),
        ]),
    ],
};
