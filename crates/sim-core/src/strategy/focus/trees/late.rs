//! The late generation of every plan, from about 2010 to the middle of the 2020s.
//!
//! These questions face the grandchildren of the opening year: who looks after the old,
//! who owns the thinking machines, where the power comes from, whom to trust. Nothing
//! here retells events; names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const USA: FocusLate = FocusLate {
    focuses: &[
        focus("usa_break_up", ECO, "Technology Antitrust", "hammer", 180, "Break up dominant technology companies to protect competition and personal data.").any(&["usa_wall_street", "usa_moonshot"]).not(&["usa_let_run"]).needs(&[C::Year(2013)])
            .gives(&[R::Group(G::Business, -8), R::Group(G::Professionals, 5), R::Party(12), R::Spirit("usa_garage")]),
        focus("usa_let_run", ECO, "Support for Tech Giants", "robot", 170, "Let large technology firms expand freely, to the benefit of research and business.").any(&["usa_wall_street", "usa_moonshot"]).not(&["usa_break_up"]).needs(&[C::Year(2013)])
            .gives(&[R::Tech("machine_learning"), R::Gain(E::Income, 9), R::Group(G::Labour, -5), R::Group(G::Business, 6)]),
        focus("usa_rust_belt", ECO, "Industrial Renewal", "factory", 200, "Reopen steel plants with cleaner technology in former industrial regions.").any(&["usa_break_up", "usa_let_run"]).needs(&[C::Year(2016)])
            .gives(&[R::Factory(Good::Steel), R::Method(Good::Steel, PlantMethod::Clean), R::Group(G::Labour, 8), R::Gain(E::Cash, -35)]),
        focus("usa_painkillers", SOC, "Opioid Treatment", "pill", 170, "Fund treatment and prosecute drug companies that encouraged dangerous painkiller use.").any(&["usa_health", "usa_own_feet"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::Approval, 5), R::Legitimacy(4), R::Group(G::Business, -3), R::Gain(E::Cash, -20)]),
        focus("usa_old_roads", ECO, "Infrastructure Repair", "wrench", 200, "Repair bridges, roads and power lines after years of poor maintenance.").any(&["usa_tax_cut", "usa_lockbox"]).needs(&[C::Year(2014)])
            .gives(&[R::Project("power_spine"), R::Gain(E::Production, 2), R::Group(G::Labour, 5), R::Gain(E::Cash, -45)]),
        focus("usa_old_friends", WOR, "Alliance Renewal", "users_four", 180, "Rebuild trust with major allies through consultation and shared funding.").any(&["usa_pacific", "usa_engage"]).not(&["usa_pay_up"]).needs(&[C::Year(2018)])
            .gives(&[R::Toward("GBR", 6), R::Toward("DEU", 6), R::Toward("JPN", 6), R::Gain(E::Cash, -20), R::Cohesion(6)]).lean(4),
        focus("usa_pay_up", WOR, "Allied Cost Sharing", "receipt", 150, "Demand payment for American protection, at a cost to relations with allies.").any(&["usa_pacific", "usa_come_home"]).not(&["usa_old_friends"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Cash, 60), R::Toward("DEU", -8), R::Toward("JPN", -6), R::Toward("FRA", -6), R::Party(8)]).lean(-4),
        focus("usa_quarter_millennium", STA, "National Anniversary", "confetti", 210, "Mark 250 years of independence with national ceremonies and civic projects.").any(&["usa_old_friends", "usa_pay_up", "usa_rust_belt"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::Gain(E::Prestige, 6), R::Legitimacy(8), R::Unrest(-8), R::Letter("usa_toast", 60)]),
    ],
    spirits: &[
        spirit("usa_garage", "New Technology Firms", "lightbulb", "More competition gives small technology companies room to grow.", &[(E::Research, 5), (E::Income, 6)], End::Years(15)),
    ],
    letters: &[
        letter("usa_toast", "Anniversary Address", "Two drafts of the anniversary speech are ready. One stresses national achievements, the other unfinished promises.", &[
            ("Stress achievements", &[R::Gain(E::Prestige, 4), R::Gain(E::Approval, 3)]),
            ("Stress unfinished promises", &[R::Legitimacy(6), R::Group(G::Civic, 6), R::Party(-5)]),
        ]),
    ],
};
#[rustfmt::skip]
pub(super) const GBR: FocusLate = FocusLate {
    focuses: &[
        focus("gbr_build_homes", SOC, "National Housebuilding", "house", 200, "Build homes on public and rural land, despite local objections.").any(&["gbr_hospitals", "gbr_borders"]).not(&["gbr_green_belt"]).needs(&[C::Year(2012)])
            .gives(&[R::Spirit("gbr_front_doors"), R::Group(G::Labour, 6), R::Group(G::Farmers, -5), R::Gain(E::Cash, -35)]),
        focus("gbr_green_belt", SOC, "Countryside Protection", "tree", 130, "Restrict building on green land, limiting the supply of new homes.").any(&["gbr_hospitals", "gbr_borders"]).not(&["gbr_build_homes"]).needs(&[C::Year(2012)])
            .gives(&[R::Group(G::Farmers, 7), R::Party(10), R::Group(G::Professionals, -4), R::Law(S::CleanAir)]),
        focus("gbr_high_street", ECO, "High Street Renewal", "storefront", 160, "Fund repairs, transport and small businesses in declining town centres.").any(&["gbr_build_homes", "gbr_green_belt"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Approval, 5), R::Group(G::Business, 4), R::Unrest(-4), R::Gain(E::Cash, -20)]),
        focus("gbr_battery", ECO, "Battery Manufacturing", "engine", 200, "Build a large battery and vehicle plant in a former coalfield.").any(&["gbr_offshore_wind", "gbr_science"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("grid_batteries"), R::Factory(Good::Vehicles), R::Group(G::Labour, 5)]),
        focus("gbr_second_chamber", STA, "House of Lords Reform", "bank", 180, "Reduce the size of the upper house and make its membership more accountable.").any(&["gbr_devolution", "gbr_strong_centre"]).open(&[C::Elected]).needs(&[C::Year(2011)])
            .gives(&[R::Legitimacy(7), R::Group(G::CivilService, -4), R::Wing(Wing::Reform, 6)]),
        focus("gbr_two_seas", WOR, "Indo-Pacific Policy", "sailboat", 190, "Expand naval and trade links with Asian partners, to China's displeasure.").all(&["gbr_carriers"]).not(&["gbr_home_waters"]).needs(&[C::Year(2019)])
            .gives(&[R::Toward("JPN", 7), R::Toward("IND", 6), R::Toward("CHN", -6), R::Region("southeast_asia", 3), R::Gain(E::Navy, 5)]),
        focus("gbr_home_waters", WOR, "Home Waters Defence", "anchor", 170, "Strengthen patrols around ports, pipelines and undersea cables.").any(&["gbr_carriers", "gbr_quiet_service"]).not(&["gbr_two_seas"]).needs(&[C::TensionAbove(30)])
            .gives(&[R::Service(B::Signals, 1), R::Gain(E::Navy, 7), R::Region("europe", 3), R::Toward("RUS", -4)]),
        focus("gbr_wider_union", STA, "Federal United Kingdom", "arrows_merge", 210, "Give England, Scotland, Wales and Northern Ireland equal places in a federal settlement.").any(&["gbr_two_seas", "gbr_home_waters", "gbr_second_chamber"]).needs(&[C::Year(2023), C::Finished(24)])
            .gives(&[R::Unrest(-8), R::Legitimacy(8), R::Gain(E::Approval, 5), R::Foothold("IRL", 6)]),
    ],
    spirits: &[
        spirit("gbr_front_doors", "Wider Home Ownership", "key", "New construction creates work and gives more households a home of their own.", &[(E::PublicMood, 1), (E::Production, 2)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const FRA: FocusLate = FocusLate {
    focuses: &[
        focus("fra_roundabouts", SOC, "National Public Debate", "chats", 160, "Hold local meetings on fuel prices, services and the cost of living.").any(&["fra_pensions", "fra_suburbs"]).not(&["fra_hold_line"]).needs(&[C::UnrestAbove(25)])
            .gives(&[R::Unrest(-9), R::Legitimacy(6), R::Gain(E::Cash, -30), R::Group(G::Professionals, 3)]),
        focus("fra_hold_line", SOC, "Protest Control Plan", "shield_warning", 130, "Clear blocked roads and city centres by force, despite public criticism.").any(&["fra_pensions", "fra_firm_hand"]).not(&["fra_roundabouts"]).needs(&[C::UnrestAbove(25)])
            .gives(&[R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Unrest(6), R::Gain(E::Approval, -4)]),
        focus("fra_village_doctor", SOC, "Rural Health Centres", "first_aid", 180, "Fund clinics and remote consultations in areas without a local doctor.").any(&["fra_roundabouts", "fra_hold_line"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("telemedicine"), R::Gain(E::Approval, 5), R::Group(G::Farmers, 5), R::Gain(E::Cash, -25)]),
        focus("fra_hydrogen", ECO, "Low-Emission Steel", "leaf", 200, "Replace coal with hydrogen in major steel plants.").any(&["fra_new_reactors", "fra_sun"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("green_hydrogen"), R::Method(Good::Steel, PlantMethod::Clean), R::Group(G::Labour, 4)]),
        focus("fra_wine", ECO, "Vineyard Adaptation", "plant", 170, "Help wine growers adapt harvests and irrigation to a warmer climate.").all(&["harvest_guarantee"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("drip_irrigation"), R::Group(G::Farmers, 7), R::Spirit("fra_terroir")]),
        focus("fra_brussels_core", WOR, "Core Group in Europe", "gauge", 190, "Let willing European states integrate faster than the rest.").any(&["fra_euro_army", "fra_middle_sea"]).not(&["fra_nations"]).needs(&[C::Year(2019)])
            .gives(&[R::Toward("DEU", 8), R::Cohesion(8), R::Region("europe", 4), R::Group(G::Farmers, -3)]).lean(3),
        focus("fra_nations", WOR, "Europe of Nations", "flag", 170, "Favour cooperation between governments over deeper integration.").any(&["fra_gaullist", "fra_mediator"]).not(&["fra_brussels_core"]).needs(&[C::Year(2019)])
            .gives(&[R::Party(14), R::Toward("GBR", 5), R::Toward("DEU", -6), R::Cohesion(-6), R::Gain(E::Prestige, 4)]),
        focus("fra_cathedral", STA, "Historic Monuments Plan", "church", 210, "Restore cathedrals and other monuments with traditional crafts.").any(&["fra_brussels_core", "fra_nations"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Approval, 5), R::Group(G::Faith, 6), R::Legitimacy(5)]),
    ],
    spirits: &[
        spirit("fra_terroir", "Resilient Wine Regions", "plant", "New methods protect vineyards and rural income in a warmer climate.", &[(E::Income, 7), (E::PublicMood, 1)], End::Years(15)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const DEU: FocusLate = FocusLate {
    focuses: &[
        focus("deu_welcome", SOC, "Open Reception of Refugees", "door_open", 160, "A state in the wider neighbourhood is in disorder. Admit those who flee it and pay for housing and language courses.").any(&["deu_new_germans", "deu_schools"]).not(&["deu_quota"]).needs(&[C::Troubled(&["SRB", "BIH", "IRQ", "SYR", "AFG"], 34)])
            .gives(&[R::World(3), R::Spirit("deu_arrivals"), R::Unrest(5), R::Party(-10)]),
        focus("deu_quota", SOC, "Refugee Quota", "barricade", 140, "A state in the wider neighbourhood is in disorder. Set an annual limit on asylum and tighten border controls.").any(&["deu_leitkultur", "deu_schools"]).not(&["deu_welcome"]).needs(&[C::Troubled(&["SRB", "BIH", "IRQ", "SYR", "AFG"], 34)])
            .gives(&[R::Law(S::ClosedBorders), R::Party(10), R::World(-3), R::Group(G::Civic, -6)]),
        focus("deu_trains", ECO, "Railway Punctuality Plan", "train", 200, "Repair tracks and add capacity to reduce delays.").any(&["deu_solidarity", "deu_factory_four"]).needs(&[C::Year(2016)])
            .gives(&[R::Project("rail_network"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -40)]),
        focus("deu_last_pit", ECO, "Coal Mining Exit", "hard_hat", 170, "Close the remaining deep coal mines and support new energy industries.").all(&["deu_2"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::GreenTransition), R::Group(G::Labour, -5), R::Group(G::Civic, 6), R::Tech("wind_farms")]),
        focus("deu_electric", ECO, "Electric Vehicle Transition", "engine", 200, "Convert car plants to electric production, accepting job losses in engine works.").any(&["deu_hidden", "deu_factory_four"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("electric_vehicles"), R::Method(Good::Vehicles, PlantMethod::Automated), R::Group(G::Labour, -4), R::Gain(E::Income, 6)]),
        focus("deu_east_shop", WOR, "Trade Priority with China", "package", 170, "Expand exports to China, despite American concern over strategic dependence.").any(&["deu_surplus", "deu_ostpolitik"]).not(&["deu_fewer_eggs"]).needs(&[C::Friend("CHN", 15)])
            .gives(&[R::Toward("CHN", 9), R::Toward("USA", -6), R::Gain(E::Income, 8), R::Group(G::Business, 5)]),
        focus("deu_fewer_eggs", WOR, "Supply Chain Diversification", "arrows_left_right", 180, "Shift trade towards India and Japan to reduce dependence on China, at higher cost.").any(&["deu_surplus", "deu_east"]).not(&["deu_east_shop"]).needs(&[C::Cold("CHN", 0)])
            .gives(&[R::Toward("IND", 7), R::Toward("JPN", 6), R::Toward("CHN", -5), R::Tech("strong_encryption"), R::Gain(E::Cash, -25)]),
        focus("deu_middle_age", STA, "National Cohesion Plan", "tree", 210, "Strengthen public institutions and present Germany as a reliable partner.").any(&["deu_east_shop", "deu_fewer_eggs", "deu_trains"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::World(4), R::Gain(E::Prestige, 5), R::Legitimacy(6), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("deu_arrivals", "Large-Scale Refugee Arrivals", "suitcase", "New arrivals add to the workforce but strain housing and language courses.", &[(E::Production, 3), (E::PublicMood, -1)], End::Years(10)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const RUS: FocusLate = FocusLate {
    focuses: &[
        focus("rus_digital", STA, "Digital Public Services", "device_mobile", 160, "Move passports, permits and tax services online.").any(&["rus_managed", "rus_rule_law", "civil_service"]).needs(&[C::Year(2011)])
            .gives(&[R::Tech("electronic_government"), R::Group(G::CivilService, 4), R::Gain(E::Approval, 4)]),
        focus("rus_own_network", STA, "Internet Controls", "wifi_high", 170, "Filter and monitor internet traffic within a state-controlled network.").all(&["rus_digital"]).open(&[C::Unelected]).not(&["rus_open_network"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::LicensedPress), R::Service(B::Signals, 1), R::Group(G::Professionals, -7), R::Legitimacy(-3)]),
        focus("rus_open_network", STA, "Open Internet Policy", "broadcast", 150, "Protect uncensored online debate, over objections from the security services.").all(&["rus_digital"]).not(&["rus_own_network"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::FreePress), R::Group(G::Professionals, 8), R::Gain(E::Research, 3), R::Group(G::Security, -5)]),
        focus("rus_grain", ECO, "Grain Export Expansion", "grains", 190, "Invest in farms and ports to sell more grain to North Africa.").all(&["rus_open_fields"]).needs(&[C::Year(2012)])
            .gives(&[R::Factory(Good::Grain), R::Region("north_africa", 4), R::Spirit("rus_breadbasket")]),
        focus("rus_villages", SOC, "Rural Settlement Support", "house", 180, "Fund roads, clinics and schools in shrinking villages.").any(&["rus_mothers", "rus_pensions"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Approval, 5), R::Group(G::Farmers, 6), R::Gain(E::Cash, -25)]),
        focus("rus_after_oil", ECO, "Economy beyond Oil", "gear_six", 210, "Invest oil income in machinery, materials and technical training.").any(&["rus_fund", "rus_import_swap", "rus_silicon_forest"]).not(&["rus_last_barrel"]).needs(&[C::Year(2019)])
            .gives(&[R::Factory(Good::Machinery), R::Tech("advanced_alloys"), R::Gain(E::Cash, -45), R::Group(G::Professionals, 5)]),
        focus("rus_last_barrel", ECO, "Maximum Oil Output", "gas_pump", 170, "Increase production while demand remains high, delaying other industries.").any(&["rus_fund", "rus_tycoons"]).not(&["rus_after_oil"]).needs(&[C::Year(2019)])
            .gives(&[R::Factory(Good::Oil), R::Gain(E::Cash, 60), R::Group(G::Business, 6), R::World(-2)]),
        focus("rus_quiet_house", WOR, "Neighbourhood Settlement", "peace", 210, "Reach security agreements with neighbouring states and respect their independence.").any(&["rus_after_oil", "rus_last_barrel", "rus_partner"]).needs(&[C::Year(2023), C::Peace, C::Finished(22)])
            .gives(&[R::World(6), R::Infamy(-10), R::Heat(F::Caucasus, -12), R::Region("europe", 3), R::Group(G::Security, -4)]),
    ],
    spirits: &[
        spirit("rus_breadbasket", "Grain Export Income", "grains", "Modern farms bring export revenue and influence in importing countries.", &[(E::Income, 9), (E::EnvoyEffect, 4)], End::While(C::Exports(Good::Grain))),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const CHN: FocusLate = FocusLate {
    focuses: &[
        focus("chn_ghost_towers", ECO, "Property Debt Limits", "buildings", 180, "Restrict lending to property developers, accepting slower growth to reduce empty construction.").any(&["chn_movers", "chn_champions"]).not(&["chn_build_on"]).needs(&[C::Any(&[C::PriceCrash, C::Year(2015)])])
            .gives(&[R::Gain(E::Income, -6), R::Legitimacy(5), R::Group(G::Business, -5), R::Unrest(-3)]),
        focus("chn_build_on", ECO, "Construction Stimulus", "wrench", 160, "Fund more building to protect employment, adding to public debt.").any(&["chn_movers", "chn_champions"]).not(&["chn_ghost_towers"]).needs(&[C::Year(2015)])
            .gives(&[R::Factory(Good::Steel), R::Gain(E::Cash, -50), R::Group(G::Labour, 5), R::Spirit("chn_concrete")]),
        focus("chn_electric_streets", ECO, "Urban Electric Transport", "engine", 190, "Replace petrol scooters, buses and cars with electric vehicles.").all(&["chn_blue_sky"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("electric_vehicles"), R::Factory(Good::Vehicles), R::Gain(E::Approval, 4)]),
        focus("chn_grandparents", SOC, "Elderly Care System", "heart", 200, "Expand pensions and care for families supporting many older relatives.").any(&["chn_second_child", "chn_household"]).needs(&[C::Year(2018)])
            .gives(&[R::Law(S::SocialInsurance), R::Tech("care_robotics"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -40)]),
        focus("chn_last_poor", SOC, "Rural Poverty Programme", "mountains", 190, "Build roads, housing and services in the poorest villages.").all(&["chn_villages"]).needs(&[C::Year(2017)])
            .gives(&[R::Gain(E::Approval, 7), R::Gain(E::Prestige, 5), R::Group(G::Farmers, 7), R::Gain(E::Cash, -30)]),
        focus("chn_two_markets", ECO, "Domestic Market Strategy", "swap", 180, "Reduce reliance on foreign technology and demand through home production.").all(&["chn_made_here"]).not(&["chn_open_gate"]).needs(&[C::Any(&[C::TensionAbove(35), C::Cold("USA", -25)])])
            .gives(&[R::Law(S::SelfReliance), R::Tech("many_core_processors"), R::Toward("USA", -6), R::Group(G::Business, -4)]).lean(4),
        focus("chn_open_gate", ECO, "Wider Market Opening", "door_open", 170, "Remove more trade and investment barriers to improve foreign relations.").any(&["chn_private", "chn_made_here"]).not(&["chn_two_markets"]).needs(&[C::Friend("USA", 5)])
            .gives(&[R::Law(S::OpenTrade), R::Toward("USA", 6), R::Toward("DEU", 6), R::Toward("JPN", 5), R::Wing(Wing::Reform, 5)]),
        focus("chn_moderate", STA, "Moderate Prosperity", "smiley", 210, "Share the gains of growth through better services in every region.").any(&["chn_two_markets", "chn_open_gate"]).needs(&[C::Year(2023), C::Finished(26)])
            .gives(&[R::Gain(E::Approval, 6), R::Legitimacy(7), R::Unrest(-8), R::World(2)]),
    ],
    spirits: &[
        spirit("chn_concrete", "Construction Boom", "stack", "Rapid building supports industry but adds debt and excess capacity.", &[(E::Production, 4), (E::Income, -6)], End::Years(8)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const IND: FocusLate = FocusLate {
    focuses: &[
        focus("ind_farm_laws", ECO, "Agricultural Market Reform", "tractor", 170, "Let private buyers compete with state markets, at the risk of large farmers' protests.").all(&["harvest_guarantee"]).not(&["ind_fair_price"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Income, 9), R::Group(G::Farmers, -10), R::Unrest(7), R::Tech("precision_farming")]),
        focus("ind_fair_price", ECO, "Guaranteed Crop Prices", "hand_coins", 160, "Buy grain at fixed prices to protect farmers, at high public cost.").all(&["harvest_guarantee"]).not(&["ind_farm_laws"]).needs(&[C::Year(2015)])
            .gives(&[R::Group(G::Farmers, 10), R::Gain(E::FoodCapacity, 4), R::Gain(E::Income, -7), R::Party(10)]),
        focus("ind_toilets", SOC, "Rural Sanitation Programme", "drop", 170, "Build household toilets to improve health, safety and school attendance.").any(&["ind_schools", "ind_vaccines"]).needs(&[C::Year(2013)])
            .gives(&[R::Gain(E::Approval, 7), R::Group(G::Civic, 5), R::Gain(E::Cash, -30)]),
        focus("ind_rivers", ECO, "Ganges Clean-Up", "waves", 190, "Treat sewage and industrial waste before it enters the river.").any(&["ind_sun_deserts", "ind_swadeshi"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::CleanAir), R::Project("desalination_works"), R::Group(G::Faith, 5), R::Group(G::Business, -4)]),
        focus("ind_payments", ECO, "Mobile Payments", "device_mobile", 160, "Create a public payment system usable by banks, shops and street traders.").any(&["ind_identity", "ind_2"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("electronic_government"), R::Spirit("ind_code_cart"), R::Group(G::Business, 4)]),
        focus("ind_four_corners", WOR, "Four-Power Partnership", "compass", 180, "Work with the United States, Japan and Australia on Indian Ocean security.").any(&["ind_strategic_partner", "ind_ocean"]).not(&["ind_own_pole"]).needs(&[C::Cold("CHN", -15)])
            .gives(&[R::Toward("USA", 8), R::Toward("JPN", 8), R::Toward("CHN", -7), R::Treaty("USA", D::Trade, D::Technology)]),
        focus("ind_own_pole", WOR, "Strategic Autonomy", "star", 180, "Keep separate energy and defence partnerships without joining a formal bloc.").any(&["ind_old_friend", "ind_voice_south"]).not(&["ind_four_corners"]).needs(&[C::Friend("RUS", 40)])
            .gives(&[R::World(4), R::Toward("RUS", 5), R::Gain(E::InfluenceGain, 5), R::Gain(E::Prestige, 4)]).lean(5),
        focus("ind_hundred", STA, "Centenary Plan", "hourglass", 210, "Set long-term goals for education and research before independence reaches its centenary.").any(&["ind_four_corners", "ind_own_pole"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 4), R::Legitimacy(6), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("ind_code_cart", "Digital Payments Network", "device_mobile", "Low-cost transfers bring small traders into the formal economy.", &[(E::Income, 9), (E::PublicMood, 1)], End::Years(15)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const JPN: FocusLate = FocusLate {
    focuses: &[
        focus("jpn_go_home", SOC, "Working Time Limits", "clock", 150, "Enforce shorter office hours to protect health and family life.").any(&["jpn_women", "jpn_family"]).not(&["jpn_overtime"]).needs(&[C::Year(2013)])
            .gives(&[R::Group(G::Labour, 8), R::Group(G::Business, -4), R::Spirit("jpn_evenings")]),
        focus("jpn_overtime", SOC, "Longer Working Hours", "suitcase", 140, "Relax overtime limits to increase output, at the expense of workers.").any(&["jpn_women", "jpn_family"]).not(&["jpn_go_home"]).needs(&[C::Year(2013)])
            .gives(&[R::Gain(E::Production, 3), R::Group(G::Business, 7), R::Group(G::Labour, -7), R::Gain(E::Approval, -3)]),
        focus("jpn_guests", ECO, "Tourism Expansion", "map_trifold", 170, "Increase visitor numbers and invest in transport at crowded historic sites.").any(&["jpn_reform", "jpn_convoy"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Income, 9), R::Toward("CHN", 4), R::World(2), R::Group(G::Civic, -3)]),
        focus("jpn_robot_farm", ECO, "Automated Rice Farming", "tractor", 180, "Use robots and sensors to support an ageing farm workforce.").all(&["harvest_guarantee"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("precision_farming"), R::Gain(E::FoodCapacity, 4), R::Group(G::Farmers, 4)]),
        focus("jpn_next_chips", ECO, "Advanced Chip Factory", "cpu", 200, "Subsidise a new semiconductor plant and the training of its workforce.").any(&["jpn_robots", "jpn_network"]).needs(&[C::Year(2018)])
            .gives(&[R::Factory(Good::Electronics), R::Tech("many_core_processors"), R::Gain(E::Cash, -45)]),
        focus("jpn_counterstrike", ARM, "Counterstrike Capability", "target", 190, "Buy long-range weapons able to strike missile bases, changing post-war defence policy.").any(&["jpn_article", "jpn_shield"]).not(&["jpn_still_shield"]).needs(&[C::TensionAbove(35)])
            .gives(&[R::Gain(E::Navy, 7), R::Gain(E::Air, 6), R::Toward("CHN", -6), R::Toward("USA", 6), R::Group(G::Civic, -6)]),
        focus("jpn_still_shield", ARM, "Defensive Forces Only", "peace", 160, "Limit the armed forces to missile defence and protection of national territory.").any(&["jpn_shield", "jpn_blue_helmets"]).not(&["jpn_counterstrike"]).needs(&[C::Year(2020)])
            .gives(&[R::World(5), R::Group(G::Civic, 7), R::Infamy(-6), R::Tech("missile_defence")]),
        focus("jpn_fewer", STA, "Smaller Population Plan", "smiley", 210, "Adapt housing, care and public services to long-term population decline.").any(&["jpn_empty_villages", "jpn_next_chips"]).needs(&[C::Year(2023), C::Finished(24)])
            .gives(&[R::Tech("care_robotics"), R::Gain(E::Approval, 6), R::Legitimacy(6), R::Gain(E::Prestige, 4)]),
    ],
    spirits: &[
        spirit("jpn_evenings", "Shorter Working Day", "house", "Reduced overtime gives families more time, with a small loss of output.", &[(E::PublicMood, 2), (E::Production, -1)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const BRA: FocusLate = FocusLate {
    focuses: &[
        focus("bra_dry_city", SOC, "Urban Water Reserve", "drop", 180, "São Paulo depends on a small number of reservoirs. Build new supply before a drought empties them.").any(&["bra_hill_schools", "bra_order"]).needs(&[C::Year(2014)])
            .gives(&[R::Project("desalination_works"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -30)]),
        focus("bra_slim_state", ECO, "Public Sector Reduction", "scales", 170, "Merge ministries and cut subsidies, against resistance from public staff.").any(&["bra_open_shop", "bra_clean_hands"]).not(&["bra_strong_state"]).needs(&[C::DebtAbove(70)])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 8), R::Group(G::CivilService, -7), R::Unrest(4)]),
        focus("bra_strong_state", ECO, "State Investment Plan", "hand_heart", 170, "Fund industry and employment through higher public borrowing.").any(&["bra_champions", "bra_1"]).not(&["bra_slim_state"]).needs(&[C::UnrestAbove(25)])
            .gives(&[R::Factory(Good::Machinery), R::Group(G::Labour, 7), R::Gain(E::Cash, -45), R::Party(8)]),
        focus("bra_pix", ECO, "Instant Payment System", "device_mobile", 160, "Create a public network for immediate, low-cost bank transfers.").any(&["bra_slim_state", "bra_strong_state"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("electronic_government"), R::Spirit("bra_quick_money"), R::Group(G::Business, 4)]),
        focus("bra_nation_songs", SOC, "Indigenous Land Rights", "users_three", 190, "Recognise Indigenous territories and require consent for major projects.").any(&["bra_forest", "bra_quotas"]).not(&["bra_through_road"]).needs(&[C::Year(2017)])
            .gives(&[R::Group(G::Civic, 9), R::World(4), R::Group(G::Farmers, -7), R::Legitimacy(4)]),
        focus("bra_through_road", ECO, "Amazon Highway", "path", 180, "Build a paved route through the forest for farm exports, increasing deforestation.").any(&["bra_frontier", "bra_agribusiness"]).not(&["bra_nation_songs"]).needs(&[C::Year(2017)])
            .gives(&[R::Factory(Good::Grain), R::Group(G::Farmers, 7), R::World(-5), R::Group(G::Civic, -7)]).lean(-3),
        focus("bra_green_fuel", ECO, "Sustainable Aviation Fuel", "airplane", 200, "Turn sugar cane and other crops into fuel for aircraft.").any(&["bra_ethanol", "bra_nation_songs"]).needs(&[C::Year(2020)])
            .gives(&[R::Tech("green_hydrogen"), R::Gain(E::Income, 7), R::Region("latin_america", 3)]),
        focus("bra_two_centuries", STA, "Independence Bicentenary", "confetti", 210, "Mark two centuries of independence with national ceremonies and public projects.").any(&["bra_pix", "bra_green_fuel"]).needs(&[C::Year(2022), C::Finished(22)])
            .gives(&[R::Gain(E::Prestige, 7), R::Legitimacy(7), R::Gain(E::Approval, 4), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("bra_quick_money", "Instant Bank Transfers", "device_mobile", "Fast payments reduce costs for households and small businesses.", &[(E::Income, 9), (E::PublicMood, 1)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const ZAF: FocusLate = FocusLate {
    focuses: &[
        focus("zaf_day_zero", SOC, "Urban Drought Plan", "drop", 180, "Cape Town depends on winter rain stored in dams. Build desalination plants before a drought empties them.").any(&["zaf_grants", "harvest_guarantee"]).needs(&[C::Year(2015)])
            .gives(&[R::Project("desalination_works"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -30)]),
        focus("zaf_free_study", SOC, "Free University Education", "student", 170, "End tuition fees for students from poor households, at high public cost.").any(&["zaf_maths", "zaf_truth"]).not(&["zaf_pay_study"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::OpenUniversities), R::Group(G::Professionals, 6), R::Gain(E::Income, -7), R::Unrest(-5)]),
        focus("zaf_pay_study", SOC, "University Fee Increase", "receipt", 140, "Raise fees to fund universities, despite student protests.").any(&["zaf_maths", "zaf_open"]).not(&["zaf_free_study"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 30), R::Unrest(7), R::Group(G::Professionals, -4), R::Gain(E::Research, 3)]),
        focus("zaf_commission", STA, "State Corruption Inquiry", "gavel", 190, "Give a judge powers to investigate contracts, ministers and public companies.").any(&["zaf_state_repair", "zaf_open_contest"]).open(&[C::Elected]).needs(&[C::Year(2016)])
            .gives(&[R::Legitimacy(10), R::Party(-14), R::Group(G::Business, 5), R::Letter("zaf_verdict", 120)]),
        focus("zaf_catalyst", ECO, "Platinum and Hydrogen", "atom", 200, "Use platinum reserves to develop hydrogen technology for foreign markets.").any(&["zaf_metal_house", "zaf_beneficiate"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("green_hydrogen"), R::Factory(Good::Metals), R::Toward("DEU", 5), R::Toward("JPN", 5)]),
        focus("zaf_new_partners", STA, "National Coalition", "arrows_merge", 180, "Share ministries among several parties when no single party holds a majority.").any(&["zaf_open_contest", "zaf_broad_church"]).open(&[C::Elected]).not(&["zaf_old_guard"]).needs(&[C::Year(2020)])
            .gives(&[R::Legitimacy(8), R::Wing(Wing::Reform, 6), R::Group(G::Business, 6), R::Party(-8)]),
        focus("zaf_old_guard", STA, "Single-Party Government", "flag_banner", 160, "Keep power within the liberation movement and reject wider coalition talks.").any(&["zaf_broad_church", "zaf_developmental"]).not(&["zaf_new_partners"]).needs(&[C::Year(2020)])
            .gives(&[R::Loyalty(9), R::Party(10), R::Wing(Wing::OldGuard, 6), R::Legitimacy(-5)]),
        focus("zaf_thirty", STA, "Post-Apartheid Generation", "users", 210, "Address the priorities of citizens born after the first free election.").any(&["zaf_new_partners", "zaf_old_guard", "zaf_catalyst"]).needs(&[C::Year(2023), C::Finished(22)])
            .gives(&[R::Spirit("zaf_born_free"), R::Unrest(-8), R::Gain(E::Approval, 5)]),
    ],
    spirits: &[
        spirit("zaf_born_free", "New Civic Generation", "users_three", "Younger citizens are entering work and public life with greater confidence.", &[(E::PublicMood, 2), (E::Production, 2)], End::Years(15)),
    ],
    letters: &[
        letter("zaf_verdict", "Corruption Report Published", "The judge has delivered findings against senior officials, including members of the government.", &[
            ("Send it to the prosecutors", &[R::Legitimacy(7), R::Loyalty(-8), R::Party(-6)]),
            ("Refer it to a committee", &[R::Loyalty(5), R::Legitimacy(-8), R::Unrest(5)]),
        ]),
    ],
};
#[rustfmt::skip]
pub(super) const SAU: FocusLate = FocusLate {
    focuses: &[
        focus("sau_price_water", ECO, "Water Price Reform", "drop", 170, "Raise subsidised water prices to reduce waste, despite public complaints.").any(&["sau_sea_water", "sau_beyond"]).not(&["sau_keep_gifts"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Approval, -5), R::Group(G::Professionals, 3), R::Unrest(4)]),
        focus("sau_keep_gifts", ECO, "Subsidy Protection", "hand_coins", 140, "Keep fuel, bread and water cheap to maintain public support.").any(&["sau_sea_water", "sau_high_price"]).not(&["sau_price_water"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Approval, 6), R::Unrest(-7), R::Gain(E::Income, -9), R::Loyalty(5)]),
        focus("sau_stadium", SOC, "International Sports Plan", "trophy", 160, "Fund football clubs and major sporting events to improve the country's image.").any(&["sau_cinema", "sau_scholars"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Prestige, 6), R::Group(G::Faith, -4), R::Gain(E::Cash, -50), R::Gain(E::Approval, 4)]),
        focus("sau_guests_temple", SOC, "Pilgrimage Expansion", "users_three", 190, "Improve transport, water and crowd safety for more pilgrims.").any(&["sau_clergy", "sau_guest_hands"]).needs(&[C::Year(2012)])
            .gives(&[R::Project("rail_network"), R::Group(G::Faith, 8), R::Region("southeast_asia", 3), R::Spirit("sau_hosts")]),
        focus("sau_rock_tombs", ECO, "Heritage Tourism", "mountains", 180, "Open the rock tombs of Hegra and other ancient sites to foreign visitors.").any(&["sau_beyond", "sau_stadium"]).needs(&[C::Year(2019)])
            .gives(&[R::Gain(E::Income, 8), R::World(2), R::Group(G::Business, 5)]),
        focus("sau_balance", WOR, "Balanced Foreign Policy", "swap", 190, "Improve ties with China and Iran while preserving links with Washington.").any(&["sau_look_east", "sau_gulf_calm"]).not(&["sau_one_patron"]).needs(&[C::Friend("IRN", -15)])
            .gives(&[R::Toward("CHN", 7), R::Toward("IRN", 7), R::Toward("USA", -4), R::Heat(F::Gulf, -10), R::Gain(E::InfluenceGain, 4)]),
        focus("sau_one_patron", WOR, "Formal American Alliance", "scroll", 180, "Turn long-standing security cooperation into a written defence commitment.").any(&["sau_american_roof", "sau_quiet_friend"]).not(&["sau_balance"]).needs(&[C::TensionAbove(35)])
            .gives(&[R::Offer("USA", Pact::Alliance), R::Toward("USA", 8), R::Toward("IRN", -6), R::Toward("CHN", -4)]),
        focus("sau_vision_due", STA, "Diversification Review", "calendar", 210, "Complete priority projects and report progress on the plan to move beyond oil.").any(&["sau_balance", "sau_one_patron", "sau_rock_tombs"]).needs(&[C::Year(2023), C::Finished(24)])
            .gives(&[R::Factory(Good::Services), R::Tech("green_hydrogen"), R::Legitimacy(6), R::Gain(E::Prestige, 5)]),
    ],
    spirits: &[
        spirit("sau_hosts", "Pilgrimage Services", "handshake", "Better services for pilgrims bring income and influence.", &[(E::EnvoyEffect, 7), (E::Income, 6)], End::Years(15)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const IRN: FocusLate = FocusLate {
    focuses: &[
        focus("irn_wells", ECO, "Groundwater Protection", "drop", 190, "Restrict pumping and fund efficient irrigation as wells run dry.").any(&["irn_lake", "irn_villages"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("drip_irrigation"), R::Group(G::Farmers, 6), R::Gain(E::FoodCapacity, 3), R::Gain(E::Cash, -25)]),
        focus("irn_young_firms", ECO, "Technology Start-Ups", "lightbulb", 170, "Support local online services, despite unease in the security services.").any(&["irn_knowledge", "irn_foreign_money"]).not(&["irn_foundations"]).needs(&[C::Year(2014)])
            .gives(&[R::Spirit("irn_twins"), R::Group(G::Professionals, 8), R::Group(G::Security, -4)]),
        focus("irn_foundations", ECO, "Foundation Asset Expansion", "vault", 160, "Let religious foundations buy more companies in return for funds and loyalty.").any(&["irn_refineries", "irn_guards_state"]).not(&["irn_young_firms"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 45), R::Loyalty(8), R::Group(G::Business, -8), R::Legitimacy(-5)]),
        focus("irn_loosen_scarf", SOC, "End Compulsory Hijab", "t_shirt", 180, "Abolish penalties for women's dress, against strong clerical opposition.").any(&["irn_women", "irn_cinema"]).not(&["irn_cameras"]).needs(&[C::Year(2016)])
            .gives(&[R::Unrest(-10), R::Gain(E::Approval, 8), R::Group(G::Faith, -10), R::Loyalty(-6), R::Letter("irn_sermon", 60)]),
        focus("irn_cameras", SOC, "Dress Code Surveillance", "eye", 150, "Use cameras to identify and fine women who break dress rules, provoking protest.").all(&["irn_patrols"]).open(&[C::Unelected]).not(&["irn_loosen_scarf"]).needs(&[C::Year(2016)])
            .gives(&[R::Service(B::CounterIntelligence, 1), R::Group(G::Faith, 6), R::Unrest(10), R::Legitimacy(-8), R::Gain(E::Approval, -7)]).lean(-6),
        focus("irn_gulf_bridge", WOR, "Gulf Trade Agreement", "chats", 180, "Offer Saudi Arabia trade and regular political talks.").all(&["irn_riyadh"]).needs(&[C::Friend("SAU", -15)])
            .gives(&[R::Offer("SAU", Pact::Trade), R::Heat(F::Gulf, -12), R::Toward("SAU", 8), R::Region("middle_east", 3)]),
        focus("irn_scholars_home", SOC, "Return of Skilled Workers", "graduation", 190, "Offer research posts and housing to doctors and scientists living abroad.").any(&["irn_young_firms", "irn_loosen_scarf"]).needs(&[C::Year(2020)])
            .gives(&[R::Gain(E::Research, 5), R::Tech("targeted_therapies"), R::Group(G::Professionals, 6)]),
        focus("irn_new_settlement", STA, "National Political Compact", "scales", 210, "Agree on reforms between the revolutionary leadership and younger citizens.").any(&["irn_loosen_scarf", "irn_foundations", "irn_scholars_home"]).needs(&[C::Year(2022), C::UnrestBelow(45), C::Finished(20)])
            .gives(&[R::Legitimacy(10), R::Unrest(-10), R::Gain(E::Prestige, 4), R::Succession(8)]),
    ],
    spirits: &[
        spirit("irn_twins", "Domestic Online Services", "device_mobile", "Local companies provide transport, payments and communication services.", &[(E::Income, 7), (E::Research, 3)], End::Years(12)),
    ],
    letters: &[
        letter("irn_sermon", "Clerical Opposition", "A senior cleric plans a Friday sermon against the government's dress code reform.", &[
            ("Meet him before the sermon", &[R::Group(G::Faith, 6), R::Gain(E::Approval, -2)]),
            ("Allow the sermon", &[R::Group(G::Civic, 5), R::Loyalty(-4), R::Unrest(3)]),
        ]),
    ],
};
#[rustfmt::skip]
pub(super) const CUB: FocusLate = FocusLate {
    focuses: &[
        focus("cub_sun_roof", ECO, "Household Solar Power", "leaf", 180, "Install solar panels to reduce blackouts and fuel imports.").all(&["cub_energy_revolution"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Approval, 3)]),
        focus("cub_small_firms", ECO, "Private Company Law", "storefront", 170, "Permit private firms with up to one hundred employees.").any(&["cub_own_account", "cub_one_currency"]).not(&["cub_state_plan"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::GuidedMarket), R::Group(G::Business, 8), R::Gain(E::Income, 8), R::Wing(Wing::OldGuard, -4)]),
        focus("cub_state_plan", ECO, "Return to Central Planning", "list", 150, "Limit private business and restore state control over production.").any(&["cub_battle", "cub_barracks_business"]).not(&["cub_small_firms"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::CommandEconomy), R::Loyalty(7), R::Group(G::Labour, 4), R::Gain(E::Income, -4)]),
        focus("cub_family_code", SOC, "Family Law Reform", "heart", 160, "Recognise a wider range of families, over the objections of some religious groups.").any(&["cub_music", "cub_faith"]).needs(&[C::Year(2018)])
            .gives(&[R::Law(S::FamilyCare), R::Group(G::Civic, 7), R::Group(G::Faith, -4), R::World(2)]),
        focus("cub_open_line", SOC, "Public Internet Access", "wifi_high", 160, "Add mobile networks and public wireless access points.").any(&["cub_school_seas", "cub_word_free"]).needs(&[C::Year(2013)])
            .gives(&[R::Tech("broadband_networks"), R::Group(G::Professionals, 6), R::Unrest(3), R::Spirit("cub_connected")]),
        focus("cub_north", WOR, "Trade with the United States", "sailboat", 180, "Reopen ferries, investment and direct trade across the Florida Straits.").any(&["cub_thaw", "cub_open_harbour"]).not(&["cub_far_friends"]).needs(&[C::Friend("USA", -20)])
            .gives(&[R::Offer("USA", Pact::Trade), R::Toward("USA", 10), R::Group(G::Business, 5), R::Wing(Wing::OldGuard, -3)]),
        focus("cub_far_friends", WOR, "Russian and Chinese Support", "anchor", 170, "Offer naval and intelligence access in return for credit and transport equipment.").any(&["cub_old_friend_east", "cub_red_tide"]).not(&["cub_north"]).needs(&[C::Friend("RUS", 30)])
            .gives(&[R::Treaty("CHN", D::Trade, D::Investment), R::Toward("RUS", 7), R::Toward("USA", -8), R::Gain(E::Cash, 30)]),
        focus("cub_last_beard", STA, "Post-Revolution Generation", "users", 210, "Transfer senior positions from the revolutionary veterans to younger leaders.").any(&["cub_north", "cub_far_friends"]).needs(&[C::Year(2022), C::Finished(22)])
            .gives(&[R::Succession(12), R::Legitimacy(7), R::Gain(E::Approval, 5), R::Unrest(-5)]),
    ],
    spirits: &[
        spirit("cub_connected", "Wider Internet Access", "wifi_high", "More people use online services and contact relatives abroad.", &[(E::Income, 6), (E::Research, 2), (E::Covert, -3)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const PRK: FocusLate = FocusLate {
    focuses: &[
        focus("prk_telephones", SOC, "Mobile Phone Network", "device_mobile", 170, "Expand domestic telephones while recording calls and user activity.").any(&["prk_technocrats", "prk_whistle"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("packet_networks"), R::Service(B::CounterIntelligence, 1), R::Gain(E::Approval, 3), R::Unrest(2)]),
        focus("prk_money_masters", ECO, "Private Traders", "hand_coins", 170, "Let wealthy traders invest in shops and transport under state licences.").any(&["prk_open_kitchens", "prk_field_house"]).not(&["prk_squeeze"]).needs(&[C::Year(2014)])
            .gives(&[R::Spirit("prk_donju"), R::Group(G::Business, 9), R::Loyalty(-5)]),
        focus("prk_squeeze", ECO, "State Market Takeover", "vault", 150, "Seize trading income and place major markets under official control.").any(&["prk_closed_door", "prk_juche_steel"]).not(&["prk_money_masters"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 25), R::Loyalty(7), R::Group(G::Business, -9), R::Unrest(6)]),
        focus("prk_skyline", SOC, "Pyongyang Housing Towers", "buildings", 190, "Build high-rise homes in the capital, mainly for favoured citizens.").any(&["prk_juche_steel", "prk_money_masters"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Approval, 4), R::Gain(E::Prestige, 3), R::Gain(E::Cash, -25), R::Group(G::Security, 3)]),
        focus("prk_clinics", SOC, "Provincial Health Service", "first_aid", 180, "Supply rural clinics with vaccines, basic medicine and trained staff.").any(&["prk_grandmothers", "prk_3"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("universal_vaccination"), R::Gain(E::Approval, 6), R::Unrest(-5), R::World(2)]),
        focus("prk_open_sea", WOR, "Joint Fishing Zone", "boat", 180, "Agree on safe fishing grounds with South Korea near the maritime border.").any(&["prk_peace_treaty", "prk_singapore"]).not(&["prk_locked_bay"]).needs(&[C::Friend("KOR", -15)])
            .gives(&[R::Heat(F::Korea, -14), R::Talks(F::Korea, 10), R::Foothold("KOR", 5), R::Group(G::Security, -5)]),
        focus("prk_locked_bay", WOR, "Coastal Closure", "lock", 160, "Restrict fishing and shipping to prevent escape and foreign contact.").any(&["prk_brink", "prk_mountain_fort"]).not(&["prk_open_sea"]).needs(&[C::Year(2019)])
            .gives(&[R::Heat(F::Korea, 8), R::Loyalty(8), R::Gain(E::FoodCapacity, -3), R::World(-3)]).lean(-3),
        focus("prk_ordinary", STA, "Normal Relations Plan", "house", 210, "Issue passports, publish state records and permit ordinary contact abroad.").any(&["prk_open_sea", "prk_clinics"]).needs(&[C::Year(2022), C::InfamyBelow(45), C::Finished(20)])
            .gives(&[R::Law(S::OpenRecords), R::World(7), R::Legitimacy(8), R::Loyalty(-6), R::Gain(E::Approval, 6)]),
    ],
    spirits: &[
        spirit("prk_donju", "Private Merchant Class", "coins", "Traders invest in transport, housing and shops, weakening state control.", &[(E::Income, 9), (E::PublicMood, 1), (E::Covert, -4)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const MMR: FocusLate = FocusLate {
    focuses: &[
        focus("mmr_sim_card", SOC, "Affordable Mobile Access", "device_mobile", 160, "License competing networks and reduce the price of mobile telephones.").any(&["mmr_schools", "mmr_open_market"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("broadband_networks"), R::Gain(E::Approval, 5), R::Group(G::Professionals, 5), R::Letter("mmr_rumour", 200)]),
        focus("mmr_jade", ECO, "Jade Trade Regulation", "hexagon", 180, "Record jade production and tax sales, against resistance from armed interests.").any(&["mmr_cronies", "mmr_forest"]).not(&["mmr_jade_generals"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Income, 11), R::Legitimacy(5), R::Group(G::Security, -7), R::Group(G::Civic, 4)]),
        focus("mmr_jade_generals", ECO, "Military Jade Income", "medal", 130, "Let officers keep jade profits in return for support, worsening corruption.").any(&["mmr_cronies", "mmr_iron"]).not(&["mmr_jade"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 35), R::Group(G::Security, 8), R::Legitimacy(-7), R::Unrest(5)]),
        focus("mmr_delta_rice", ECO, "Delta Rice Recovery", "grains", 180, "Repair canals and mills to increase rice exports from the delta.").any(&["mmr_3", "mmr_storm"]).needs(&[C::Year(2015)])
            .gives(&[R::Factory(Good::Grain), R::Group(G::Farmers, 8), R::Region("south_asia", 3)]),
        focus("mmr_temples", ECO, "Bagan Tourism", "map_trifold", 170, "Improve access to the temples while protecting the historic site.").any(&["mmr_garments", "mmr_open_market"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Income, 7), R::World(2), R::Group(G::Faith, 4)]),
        focus("mmr_return", SOC, "Return of the Refugees", "path", 190, "Members of the Muslim minority who fled to Bangladesh in the early 1990s still live in camps there. Negotiate a safe return.").any(&["mmr_all_peoples", "mmr_federal"]).not(&["mmr_silence"]).needs(&[C::Year(2018)])
            .gives(&[R::Foothold("BGD", 10), R::Infamy(-12), R::World(6), R::Group(G::Faith, -6), R::Party(-8)]),
        focus("mmr_young_army", ARM, "Civilian Control of the Army", "shield_star", 200, "Place military spending and appointments under parliamentary oversight.").any(&["mmr_first_parliament", "mmr_federal"]).open(&[C::Elected]).needs(&[C::Year(2018)])
            .gives(&[R::Law(S::VolunteerArmy), R::Legitimacy(9), R::Group(G::Security, -8), R::Group(G::Civic, 7)]),
        focus("mmr_eight_stars", STA, "Shared National Symbols", "flag", 210, "Adopt a flag and public ceremonies that recognise every community.").any(&["mmr_return", "mmr_young_army", "mmr_delta_rice"]).needs(&[C::Year(2022), C::UnrestBelow(45), C::Finished(20)])
            .gives(&[R::Spirit("mmr_room"), R::Unrest(-9), R::Legitimacy(7), R::Gain(E::Prestige, 5)]),
    ],
    spirits: &[
        spirit("mmr_room", "Inclusive Union", "users_four", "Equal language rights and representation strengthen trust in the union.", &[(E::PublicMood, 2), (E::Income, 6)], End::Years(20)),
    ],
    letters: &[
        letter("mmr_rumour", "False Report Spreads Online", "A false report has spread through three townships by telephone, and crowds are gathering.", &[
            ("Send community leaders to calm the crowds", &[R::Unrest(-3), R::Group(G::Civic, 5), R::Gain(E::Cash, -8)]),
            ("Shut down the network", &[R::Unrest(4), R::Group(G::Professionals, -6), R::Group(G::Security, 4)]),
        ]),
    ],
};
