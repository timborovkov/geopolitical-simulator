//! Japan. Background: ten years after its great property crash, with falling prices, bad
//! bank loans, world-leading factories, an ageing public, no energy of its own and a
//! constitution that renounces war.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "JPN",
    motto: "An industrial power seeking renewed growth",
    limbs: ["Industry and Finance", "An Ageing Society", "Government", "Foreign Policy", "Self-Defence"],
    trunk: [
        local("Public Works Stimulus", "Fund public works to support demand after a decade of weak growth.", &[]),
        local("Fuel Import Security", "Diversify suppliers and reserves for a country that imports nearly all its fuel.", &[]),
        local("Farm Modernisation", "Support ageing farmers and high-quality domestic produce.", &[R::Group(G::Farmers, 6)]),
        local("Electronics Exports", "Promote reliable Japanese electronics in foreign markets.", &[R::Factory(Good::Electronics)]),
        local("Political Funding Inquiry", "Investigate illegal party funds and publish the findings.", &[]),
        local("Ministry Mergers", "Reduce the number of ministries to simplify government.", &[]),
        local("Secure Employment Pact", "Encourage firms to keep permanent staff while adjusting pay and working hours.", &[R::Group(G::Labour, 4)]),
        local("Foreign Aid Diplomacy", "Use Japan's large aid budget to build influence abroad.", &[]),
        local("Informal Leaders' Summit", "Invite foreign leaders to private talks to build personal trust.", &[]),
        local("Missile Launch Monitoring", "Build satellites and radar to give early warning of missile launches.", &[R::Tech("early_warning_radar")]),
        local("Self-Defence Force Review", "Review equipment and readiness within the limits of the constitution.", &[]),
        local("Maritime Joint Command", "Coordinate the coast guard and naval forces under joint planning.", &[R::Commander]),
    ],
    late: super::late::JPN,
    own: &[
        focus("jpn_1", ECO, "Bank Recapitalisation", "coins", 160, "Use public money to clear bad loans and end the lost decade.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("jpn_lost_decade"), R::Gain(E::Cash, -40), R::Gain(E::Income, 8), R::Group(G::Business, -4)]).lean(16),
        focus("jpn_reform", ECO, "Postal Privatisation", "trend_up", 150, "Sell the postal savings bank and deregulate markets, against rural opposition.").all(&["jpn_1"]).not(&["jpn_convoy"])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 12), R::Wing(Wing::Reform, 8), R::Group(G::Farmers, -5), R::Party(8)]),
        focus("jpn_convoy", ECO, "Coordinated Bank Support", "sailboat", 130, "Protect weaker banks and existing jobs through state guidance.").all(&["jpn_1"]).not(&["jpn_reform"])
            .gives(&[R::Law(S::GuidedMarket), R::Group(G::Labour, 6), R::Group(G::Farmers, 6), R::Gain(E::PublicMood, 1), R::Wing(Wing::OldGuard, 6)]),
        focus("jpn_hybrid", ECO, "Hybrid Vehicle Programme", "steering_wheel", 150, "Support low-emission hybrid cars and cleaner vehicle plants.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Vehicles), R::Law(S::CleanAir), R::Method(Good::Vehicles, PlantMethod::Clean)]).lean(6),
        focus("jpn_robots", ECO, "Industrial Robot Programme", "robot", 180, "Expand robotics in electronics and other factories.").any(&["jpn_reform", "jpn_convoy"])
            .gives(&[R::Tech("industrial_robotics"), R::Method(Good::Electronics, PlantMethod::Automated), R::Gain(E::Production, 2)]).lean(8),
        focus("jpn_reactors", ECO, "Nuclear Power Expansion", "nuclear_plant", 170, "Build more reactors to reduce fuel imports, accepting the risk of earthquakes and tsunamis.").all(&["energy_security"]).not(&["jpn_no_atoms"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Law(S::EnergyIndependence), R::Letter("jpn_wave", 3400)]),
        focus("jpn_no_atoms", ECO, "Renewables and Conservation", "leaf", 170, "Invest in geothermal power, solar energy and lower demand.").all(&["energy_security"]).not(&["jpn_reactors"])
            .gives(&[R::Tech("smart_grids"), R::Law(S::GreenTransition), R::Gain(E::EnergyCapacity, 4), R::Group(G::Civic, 6)]),
        focus("jpn_three_arrows", ECO, "Three-Part Recovery Plan", "target", 200, "Combine monetary easing, public spending and a higher consumption tax.").any(&["jpn_robots", "jpn_hybrid"]).needs(&[C::Year(2012)])
            .gives(&[R::Spirit("jpn_arrows"), R::Law(S::ConsumptionTax), R::Gain(E::Approval, -2)]),
        mission("jpn_maglev", ECO, "High-Speed Rail Network", "train", "Finish the national high-speed network.").all(&["jpn_robots"])
            .needs(&[C::Built("rail_network")]).gives(&[R::Gain(E::Prestige, 8), R::Tech("vacuum_lines"), R::Gain(E::Income, 5)]),
        focus("jpn_network", ECO, "Regional Rail Extension", "train", 160, "Extend high-speed rail to more regions and mountain valleys.").any(&["jpn_reform", "jpn_convoy"])
            .gives(&[R::Tech("computer_aided_design"), R::Project("rail_network")]),
        focus("jpn_2", SOC, "Popular Culture Exports", "music", 100, "Promote Japanese games, animation and music abroad.").all(&["social_contract"])
            .gives(&[R::World(4), R::Gain(E::InfluenceGain, 4), R::Factory(Good::Services)]).lean(8),
        focus("jpn_women", SOC, "Women in the Workforce", "user", 140, "Remove barriers to women's careers, over the objections of traditionalists.").all(&["social_contract"]).not(&["jpn_family"])
            .gives(&[R::Gain(E::Income, 10), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -4), R::Group(G::Professionals, 6)]),
        focus("jpn_family", SOC, "Family Care Support", "house", 120, "Support households that care for children and elderly relatives at home.").all(&["social_contract"]).not(&["jpn_women"])
            .gives(&[R::Law(S::FamilyCare), R::Group(G::Faith, 7), R::Gain(E::Income, 6)]),
        focus("jpn_newcomers", SOC, "Foreign Worker Programme", "door_open", 160, "Admit foreign nurses and skilled workers to fill vacancies, over conservative objections.").any(&["jpn_women", "jpn_2"]).not(&["jpn_care_robots"]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::GuestWorkers), R::Spirit("jpn_new_hands"), R::Group(G::Faith, -5)]).lean(-4),
        focus("jpn_care_robots", SOC, "Care Robotics", "robot", 180, "Develop robots and remote medicine for hospitals and elderly care.").any(&["jpn_family", "jpn_2"]).not(&["jpn_newcomers"]).needs(&[C::Year(2006)])
            .gives(&[R::Tech("telemedicine"), R::Tech("care_robotics"), R::Gain(E::PublicMood, 1)]),
        focus("jpn_empty_villages", SOC, "Rural Depopulation Plan", "map_pin", 200, "Combine local services and automate farming in shrinking villages.").any(&["jpn_newcomers", "jpn_care_robots"]).needs(&[C::Year(2018)])
            .gives(&[R::Unrest(-5), R::Gain(E::Administration, 5), R::Tech("precision_farming")]),
        focus("jpn_factions", STA, "Party Faction Agreement", "door_open", 100, "Secure votes through the ruling party's factions, at some cost to public trust.").all(&["open_government"]).not(&["jpn_two_party"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Wing(Wing::OldGuard, 7), R::Gain(E::Approval, -2)]),
        focus("jpn_two_party", STA, "Competitive Two-Party System", "scales", 130, "Reform party politics to make a change of government possible.").all(&["open_government"]).open(&[C::Elected]).not(&["jpn_factions"])
            .gives(&[R::Legitimacy(7), R::Wing(Wing::Reform, 6), R::Party(-10), R::Group(G::Civic, 6)]),
        focus("jpn_politicians_lead", STA, "Cabinet-Led Government", "briefcase", 130, "Move policy decisions from senior officials to elected ministers.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Influence, 20), R::Group(G::CivilService, -7)]),
        focus("jpn_directorate", STA, "The Directorate", "siren", 60, "Replace elected government with an appointed ruling council.").open(&[C::Unelected])
            .gives(&[R::Spirit("jpn_silence"), R::World(-6), R::Loyalty(8)]),
        focus("jpn_restoration", STA, "Recall of the Diet", "bank", 90, "Reconvene the Diet and restore parliamentary government.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 7), R::World(5)]).lean(18),
        focus("jpn_pacific_partner", WOR, "Alliance with Washington", "handshake", 130, "Expand security and technology cooperation with the United States.").all(&["foreign_service"]).not(&["jpn_asia_first"]).open(&[C::Ally("USA")])
            .gives(&[R::Treaty("USA", D::Basing, D::Technology), R::Toward("USA", 8), R::Toward("CHN", -4)]).lean(8),
        focus("jpn_asia_first", WOR, "Asia-First Diplomacy", "globe", 140, "Improve relations with China and South-East Asia, accepting distance from Washington.").all(&["foreign_service"]).not(&["jpn_pacific_partner"])
            .gives(&[R::Toward("CHN", 12), R::Region("southeast_asia", 5), R::Offer("CHN", Pact::Trade), R::Toward("USA", -6)]),
        focus("jpn_apology", WOR, "Formal Wartime Apology", "scroll", 110, "Issue a clear apology for wartime conduct to China and Korea, over nationalist objections.").all(&["summit_circuit"]).not(&["jpn_shrine"])
            .gives(&[R::Toward("CHN", 10), R::Foothold("KOR", 12), R::Infamy(-5), R::Group(G::Faith, -6), R::Gain(E::Prestige, 4)]).lean(4),
        focus("jpn_shrine", WOR, "Yasukuni Shrine Visit", "seal", 80, "Visit the shrine to win nationalist support, damaging relations with China and South Korea.").all(&["summit_circuit"]).not(&["jpn_apology"])
            .gives(&[R::Party(14), R::Group(G::Faith, 10), R::Toward("CHN", -14), R::Foothold("KOR", -12)]),
        focus("jpn_islands_north", WOR, "Kuril Islands Negotiations", "map", 150, "Seek a compromise with Russia on the four disputed islands.").any(&["jpn_apology", "jpn_asia_first"])
            .gives(&[R::Toward("RUS", 14), R::Treaty("RUS", D::Investment, D::Energy), R::Letter("jpn_fishermen", 240)]),
        mission("jpn_free_seas", WOR, "South-East Asian Sea Lanes", "waves", "Hold four South-East Asian states in the sphere.").any(&["jpn_asia_first", "jpn_pacific_partner"])
            .needs(&[C::Region("southeast_asia", 4)]).gives(&[R::Gain(E::Income, 7), R::Heat(F::SouthChinaSea, -8), R::Gain(E::InfluenceGain, 4)]),
        focus("jpn_climate_city", WOR, "Kyoto Climate Leadership", "leaf", 130, "Promote the Kyoto Protocol and cleaner industrial production.").any(&["jpn_no_atoms", "jpn_hybrid", "jpn_reactors"])
            .gives(&[R::World(4), R::Gain(E::Prestige, 5), R::Tech("clean_production")]),
        focus("jpn_3", ARM, "Constitutional Reform", "anchor", 170, "Reinterpret the pacifist clause to expand the navy and air force, alarming neighbours.").all(&["joint_command"]).not(&["jpn_article"])
            .gives(&[R::Gain(E::Navy, 12), R::Gain(E::Air, 8), R::Toward("CHN", -8), R::Foothold("KOR", -6), R::Group(G::Civic, -6), R::Law(S::SelectiveService)]),
        focus("jpn_article", ARM, "Keep Article Nine", "dove", 100, "Preserve the constitutional ban on war and limit defence spending.").all(&["force_review"]).not(&["jpn_3"])
            .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::Prestige, 4), R::Toward("CHN", 6), R::Group(G::Civic, 7), R::Heat(F::Korea, -5)]).lean(10),
        focus("jpn_shield", ARM, "Regional Missile Defence", "shield_chevron", 180, "Build missile defences in response to North Korea's test flight over Japan.").any(&["jpn_3", "jpn_article"])
            .gives(&[R::Tech("missile_defence"), R::Gain(E::Combat, 3), R::Toward("PRK", -5)]).lean(4),
        focus("jpn_blue_helmets", ARM, "Peacekeeping Engineers", "wrench", 120, "Send military engineers to build roads and water supplies on UN missions.").all(&["force_review"])
            .gives(&[R::Gain(E::EnvoyEffect, 6), R::Region("southeast_asia", 3), R::Region("africa", 2)]),
        focus("jpn_silent_fleet", ARM, "Submarine Fleet", "waves", 210, "Build quiet submarines to defend the sea approaches.").all(&["jpn_shield"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 8), R::Doctrine(Doctrine::Depth)]),
    ],
    spirits: &[
        spirit("jpn_lost_decade", "The Lost Decade", "hourglass", "Falling prices and bad bank loans discourage spending and investment.", &[(E::Income, -12), (E::PublicMood, -1)], End::Open).opening(),
        spirit("jpn_arrows", "Monetary Easing", "target", "Large asset purchases by the central bank support growth.", &[(E::Income, 14), (E::Production, 2)], End::Years(8)),
        spirit("jpn_new_hands", "Foreign Workers", "users", "New arrivals fill vacancies and support growth.", &[(E::Production, 2), (E::Income, 6)], End::Years(15)),
        spirit("jpn_silence", "Restricted Public Life", "eye_slash", "Censorship and surveillance silence criticism of the government.", &[(E::Covert, 12), (E::PublicMood, -2)], End::Rule),
    ],
    letters: &[
        letter("jpn_wave", "Tsunami and Reactor Failure", "A tsunami has struck the coast, and a nuclear power station has lost its cooling.", &[
            ("Shut every reactor for tests", &[R::Gain(E::EnergyCapacity, -7), R::Gain(E::Approval, 3), R::Gain(E::Cash, -50)]),
            ("Shut the oldest reactors", &[R::Gain(E::EnergyCapacity, -2), R::Gain(E::Approval, -7), R::Unrest(6), R::Gain(E::Cash, -50)]),
        ]),
        letter("jpn_fishermen", "Fishing Crew Detained", "A Russian patrol boat has seized a Japanese crew near the disputed islands.", &[
            ("Pay the fine and continue", &[R::Toward("RUS", 6), R::Party(-5)]),
            ("Lodge a formal protest", &[R::Toward("RUS", -8), R::Party(6)]),
        ]),
    ],
};
