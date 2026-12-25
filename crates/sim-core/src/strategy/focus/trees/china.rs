//! China. Background: rapid growth on a poor average, a large state sector being cut back,
//! an inland far behind the coast, entry to the world trade system under negotiation, a
//! single ruling party and an open dispute across the Taiwan Strait.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "CHN",
    motto: "Gradual reform under one party",
    limbs: ["Industry and Trade", "City and Village", "The Party", "Foreign Policy", "The Army"],
    trunk: [
        local("Tenth Five-Year Plan", "Set national targets for growth, investment and industrial change.", &[]),
        local("Coal and Power Links", "Expand coal railways and long-distance power lines from the inland provinces.", &[R::Factory(Good::Coal)]),
        local("Grain Security", "Protect farmland and raise yields to feed a fifth of the world's people.", &[]),
        local("World Trade Entry", "Conclude the long entry talks and lower barriers to foreign trade.", &[R::Law(S::OpenTrade), R::Factory(Good::Consumer)]),
        local("Petition Offices", "Improve the offices that receive citizens' complaints against local officials.", &[]),
        local("Civil Service Examinations", "Recruit and promote officials by examination and professional training.", &[]),
        local("Urban Welfare Reform", "Replace benefits once provided by state factories with public social services.", &[R::Unrest(-3)]),
        local("Low-Profile Diplomacy", "Avoid confrontation abroad while building economic strength and diplomatic skill.", &[]),
        local("Africa Forum", "Hold regular meetings with African governments on trade, aid and investment.", &[R::Region("africa", 3)]),
        local("Signals Intelligence", "Expand the military's interception and analysis of foreign communications.", &[]),
        local("Troop Reductions", "Reduce troop numbers and spend the savings on better equipment.", &[]),
        local("High-Technology Warfare", "Train commanders for joint operations with precision weapons.", &[R::Commander]),
    ],
    late: super::late::CHN,
    own: &[
        focus("chn_1", ECO, "Go Out Policy", "package", 130, "Help Chinese firms invest in mines, ports and construction overseas.").all(&["export_offensive"])
            .gives(&[R::Spirit("chn_go_out"), R::Region("africa", 4), R::Region("latin_america", 3)]).lean(10),
        focus("chn_2", ECO, "Western Development", "factory", 170, "Build roads, mines and power supply in the poorer inland provinces.").all(&["growth_compact"]).not(&["chn_coast"])
            .gives(&[R::Factory(Good::Metals), R::Factory(Good::Coal), R::Gain(E::PublicMood, 1), R::Tech("trunk_routes")]).lean(6),
        focus("chn_coast", ECO, "Coastal Export Zones", "sailboat", 130, "Favour the export industries of the coast, accepting a wider gap with the interior.").all(&["growth_compact"]).not(&["chn_2"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Consumer), R::Gain(E::Income, 8), R::Unrest(4)]),
        focus("chn_champions", ECO, "State Enterprise Reform", "buildings", 150, "Keep the largest state firms and sell or close smaller ones, with heavy job losses.").any(&["chn_2", "chn_coast"]).not(&["chn_private"])
            .gives(&[R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Loyalty(4), R::Group(G::Labour, -4)]),
        focus("chn_private", ECO, "Entrepreneurs in the Party", "storefront", 150, "Protect private business and admit entrepreneurs to the Party, against conservative resistance.").any(&["chn_2", "chn_coast"]).not(&["chn_champions"])
            .gives(&[R::Law(S::FreeMarket), R::Spirit("chn_founders"), R::Group(G::Business, 9), R::Wing(Wing::Reform, 6), R::Wing(Wing::OldGuard, -3)]),
        focus("chn_dams", ECO, "Yangtze Dam", "waves", 180, "Complete the Three Gorges Dam for power and flood control, resettling more than a million people.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 8), R::Unrest(4), R::Factory(Good::Steel)]).lean(5),
        focus("chn_fast_rails", ECO, "High-Speed Railways", "train", 200, "Build a national network of high-speed lines between the major cities.").any(&["chn_champions", "chn_private"]).needs(&[C::Year(2005)])
            .gives(&[R::Tech("high_speed_rail"), R::Project("rail_network"), R::Gain(E::Prestige, 3)]).lean(6),
        focus("chn_blue_sky", ECO, "Air Pollution Controls", "leaf", 180, "Limit factory emissions, clean up steelmaking and expand solar power.").any(&["chn_dams", "chn_fast_rails"]).needs(&[C::Year(2010)])
            .gives(&[R::Law(S::CleanAir), R::Tech("cheap_solar"), R::Gain(E::PublicMood, 1), R::Method(Good::Steel, PlantMethod::Clean)]),
        focus("chn_made_here", ECO, "Domestic Technology Plan", "circuitry", 210, "Fund Chinese design in computing and electric vehicles to reduce foreign dependence.").any(&["chn_champions", "chn_private"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("machine_learning"), R::Tech("electric_vehicles"), R::Gain(E::Research, 5), R::Toward("USA", -5)]),
        mission("chn_workshop", ECO, "Global Manufacturing Leader", "globe", "Sell more electronics, consumer goods and machines than you buy.").all(&["chn_1"])
            .needs(&[C::Exports(Good::Electronics), C::Exports(Good::Consumer), C::Exports(Good::Machinery)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 5)]),
        focus("chn_villages", SOC, "Abolition of the Farm Tax", "grains", 140, "End the agricultural tax to raise rural incomes and calm the villages.").all(&["harvest_guarantee"])
            .gives(&[R::Group(G::Farmers, 10), R::Unrest(-5), R::Gain(E::Income, -4)]),
        focus("chn_movers", SOC, "Rights for Migrant Workers", "suitcase", 140, "Give rural migrants access to city schools, housing and public services.").all(&["social_contract"]).not(&["chn_household"])
            .gives(&[R::Spirit("chn_new_citizens"), R::Group(G::Labour, 7), R::Gain(E::Cash, -15)]),
        focus("chn_household", SOC, "Household Registration", "list", 90, "Keep the household registration system to control migration and city budgets.").all(&["social_contract"]).not(&["chn_movers"])
            .gives(&[R::Gain(E::Administration, 5), R::Group(G::Labour, -6), R::Law(S::OfficialUnions), R::Gain(E::Income, 7)]),
        focus("chn_universities", SOC, "University Expansion", "graduation", 160, "Build new campuses and sharply increase student numbers.").any(&["chn_movers", "chn_household"])
            .gives(&[R::Law(S::OpenUniversities), R::Tech("open_universities"), R::Gain(E::Research, 4)]).lean(5),
        focus("chn_second_child", SOC, "Two-Child Policy", "heart", 180, "Relax the one-child policy and extend social insurance as the population ages.").all(&["chn_universities"]).needs(&[C::Year(2013)])
            .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Faith, 5), R::Law(S::SocialInsurance)]),
        focus("chn_village_votes", STA, "Village Elections", "scroll", 130, "Extend supervised local elections, as reformers wish, without ending one-party rule.").all(&["open_government"]).not(&["chn_discipline"]).open(&[C::Rule(&[Regime::SingleParty])])
            .gives(&[R::Law(S::ApprovedLists), R::Legitimacy(6), R::Wing(Wing::Reform, 8)]),
        focus("chn_discipline", STA, "Discipline Inspection", "gavel", 120, "Investigate corrupt officials and strengthen Party discipline.").all(&["open_government"]).not(&["chn_village_votes"]).open(&[C::Unelected])
            .gives(&[R::Loyalty(8), R::Wing(Wing::OldGuard, 7), R::Gain(E::Approval, 4), R::Group(G::CivilService, -5)]).lean(6),
        focus("chn_great_firewall", STA, "Internet Controls", "lock", 140, "Filter foreign websites and monitor online speech, over objections from professionals.").all(&["chn_discipline"]).needs(&[C::Year(2003)])
            .gives(&[R::Law(S::StatePress), R::Tech("strong_encryption"), R::Gain(E::Covert, 8), R::Group(G::Professionals, -5)]),
        focus("chn_core", STA, "Personal Leadership", "crown", 160, "Remove term limits and concentrate power in one leader, leaving the succession unclear.").any(&["chn_great_firewall", "chn_discipline"]).open(&[C::Rule(&[Regime::SingleParty])]).needs(&[C::Year(2012)]).not(&["chn_collective"])
            .gives(&[R::Law(S::PersonalRule), R::Loyalty(10), R::Succession(-15)]).lean(-8),
        focus("chn_collective", STA, "Collective Leadership", "users_four", 130, "Share power among senior leaders and set rules for regular succession.").all(&["civil_service"]).open(&[C::Rule(&[Regime::SingleParty])]).not(&["chn_core"])
            .gives(&[R::Succession(18), R::Spirit("chn_orderly"), R::Legitimacy(5)]).lean(5),
        focus("chn_constitution", STA, "Constitutional Democracy", "scroll", 170, "Introduce parliamentary government, accepting unrest and the loss of Party control.").all(&["chn_village_votes"]).open(&[C::Unelected]).needs(&[C::Legitimacy(50)])
            .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Loyalty(-15), R::Unrest(8)]).lean(-14),
        focus("chn_many_voices", STA, "Multi-Party Politics", "megaphone", 140, "Protect a free press and competition among political parties.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Legitimacy(10), R::Spirit("chn_spring")]).lean(12),
        focus("chn_3", WOR, "Peaceful Rise", "globe", 120, "Reassure neighbours that economic growth will not become military expansion.").all(&["foreign_service"]).not(&["chn_great_power"])
            .gives(&[R::World(5), R::Gain(E::InfluenceGain, 5), R::Heat(F::SouthChinaSea, -8), R::Infamy(-4)]).lean(10),
        focus("chn_great_power", WOR, "Assertive Diplomacy", "flag_banner", 130, "Press territorial claims and national status more openly, raising tension with rivals.").all(&["foreign_service"]).not(&["chn_3"])
            .gives(&[R::Heat(F::SouthChinaSea, 12), R::Toward("JPN", -8), R::Toward("USA", -6), R::Gain(E::Prestige, 6), R::Infamy(4), R::Wing(Wing::OldGuard, 4)]),
        focus("chn_strait_trade", WOR, "Cross-Strait Links", "swap", 150, "Open direct post, shipping and flights with Taiwan and leave political status aside.").any(&["chn_3", "export_offensive"]).not(&["chn_strait_pressure"])
            .gives(&[R::Heat(F::Taiwan, -14), R::Talks(F::Taiwan, 14), R::Foothold("TWN", 6), R::Gain(E::Income, 6)]),
        focus("chn_strait_pressure", WOR, "Strait Military Exercises", "target", 130, "Hold missile and landing exercises near Taiwan, damaging trade and foreign relations.").any(&["chn_great_power", "joint_command"]).not(&["chn_strait_trade"])
            .gives(&[R::Heat(F::Taiwan, 16), R::Gain(E::Readiness, 12), R::Toward("USA", -10), R::Toward("JPN", -8), R::Infamy(5), R::Gain(E::Income, -5)]),
        focus("chn_pearls", WOR, "Indian Ocean Ports", "anchor", 160, "Finance ports in Pakistan and Sri Lanka along the main trade routes, to India's concern.").all(&["chn_1"])
            .gives(&[R::Foothold("PAK", 12), R::Foothold("LKA", 14), R::Region("southeast_asia", 4), R::Toward("IND", -5)]),
        focus("chn_silk_road", WOR, "Eurasian Trade Routes", "path", 220, "Finance railways, ports and roads across Eurasia and Africa at great cost.").all(&["chn_pearls"]).needs(&[C::Year(2013)])
            .gives(&[R::Region("eurasia", 6), R::Region("africa", 4), R::Project("great_port"), R::Gain(E::Cash, -40), R::Letter("chn_unpaid", 900)]).lean(8),
        mission("chn_silk_friends", WOR, "Trade Route Partners", "map", "Hold ten smaller states in the sphere.").all(&["chn_silk_road"])
            .needs(&[C::Sphere(10)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 6)]),
        focus("chn_korea", WOR, "Korean Peninsula Talks", "chats", 140, "Host talks among the states concerned with the Korean dispute.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Korea, 20), R::Heat(F::Korea, -10), R::Toward("PRK", 5), R::Gain(E::Prestige, 3)]).lean(4),
        focus("chn_blue_navy", ARM, "Ocean-Going Navy", "anchor", 190, "Build ships able to operate beyond the first island chain.").all(&["force_review"]).not(&["chn_missile_wall"])
            .gives(&[R::Gain(E::Navy, 14), R::Tech("missile_ships"), R::Heat(F::SouthChinaSea, 6)]),
        focus("chn_missile_wall", ARM, "Coastal Missile Defence", "rocket", 160, "Deploy affordable missiles and radar to keep hostile fleets at a distance.").all(&["force_review"]).not(&["chn_blue_navy"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Tech("early_warning_radar"), R::Gain(E::Combat, 4), R::Gain(E::Procurement, 4)]),
        focus("chn_party_gun", ARM, "Party Control of the Army", "medal", 100, "Strengthen political officers and Party loyalty, at some cost to combat skill.").all(&["joint_command"]).open(&[C::Unelected])
            .gives(&[R::Law(S::PoliticalArmy), R::Loyalty(8), R::Commander, R::Gain(E::Combat, -1)]),
        focus("chn_space", ARM, "Space Station Programme", "rocket_launch", 210, "Build a crewed space station and a satellite navigation network.").any(&["chn_missile_wall", "chn_blue_navy"]).needs(&[C::Year(2008)])
            .gives(&[R::Tech("satellite_navigation"), R::Project("space_station"), R::Gain(E::Prestige, 6)]),
        focus("chn_world_class", ARM, "World-Class Armed Forces", "shield_star", 220, "Complete the modernisation of the air force and joint combat units.").all(&["chn_space"]).needs(&[C::Year(2020)])
            .gives(&[R::Gain(E::Combat, 5), R::Gain(E::Air, 10), R::Gain(E::Tension, 2)]),
    ],
    spirits: &[
        spirit("chn_layoffs", "State Sector Layoffs", "suitcase", "Millions of workers have lost jobs and benefits as state factories close.", &[(E::PublicMood, -1)], End::Years(4)).opening(),
        spirit("chn_go_out", "Overseas Expansion", "package", "Chinese firms are winning trade and construction contracts abroad.", &[(E::Income, 10), (E::EnvoyEffect, 6)], End::Years(15)),
        spirit("chn_founders", "Private Enterprise Growth", "storefront", "New private firms are creating jobs and technology.", &[(E::Income, 8), (E::Research, 3)], End::Years(15)),
        spirit("chn_new_citizens", "Settled Migrant Workers", "buildings", "Migrant families are making permanent homes in the cities.", &[(E::Production, 2), (E::PublicMood, 1)], End::Years(15)),
        spirit("chn_orderly", "Orderly Succession", "calendar", "Agreed rules for retirement and succession reassure the public and partners.", &[(E::PublicMood, 1), (E::InfluenceGain, 3)], End::Rule),
        spirit("chn_spring", "Democratic Opening", "leaf", "Open debate and competitive politics improve public life and foreign relations.", &[(E::PublicMood, 2), (E::EnvoyEffect, 8)], End::While(C::Elected)),
    ],
    letters: &[
        letter("chn_unpaid", "Partner Cannot Repay Loan", "Sri Lanka's new port has too little traffic to repay its Chinese loan.", &[
            ("Extend the loan", &[R::Gain(E::Cash, -15), R::Region("south_asia", 3), R::Gain(E::Prestige, 3)]),
            ("Take a long lease on the port", &[R::Foothold("LKA", 12), R::Infamy(4), R::Toward("IND", -6)]),
        ]),
    ],
};
