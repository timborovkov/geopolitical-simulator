//! Finland. Background: a rich small country that climbed out of a deep slump in the
//! nineties, a boom built on telephones and paper, one worker in ten without a job, a
//! new constitution two months away, no alliance, and a long border with Russia.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "FIN",
    motto: "A small Nordic state between East and West",
    limbs: ["Pulp and Telephones", "Welfare and Regions", "Cabinet and President", "Nordic and Eastern Ties", "The Reserve"],
    trunk: [
        local("Protect the Budget Surplus", "Keep public finances in surplus after the deep recession of the early nineties.", &[]),
        local("Winter Heating Networks", "Maintain district heating plants so that towns stay warm through the coldest months.", &[]),
        local("Northern Farm Support", "Support grain and dairy farms that work with a very short growing season.", &[R::Group(G::Farmers, 4)]),
        local("Heavy Engineering", "Expand production of lifts, ships and paper machines for export.", &[R::Factory(Good::Machinery)]),
        local("Public Access to Files", "Let citizens read official documents and ministers' correspondence on request.", &[]),
        local("Pre-Filled Tax Returns", "Send citizens completed forms based on data the state already holds.", &[]),
        local("Maternity Package", "Give every newborn's family a package of clothes and basic supplies.", &[]),
        local("Compact Embassies", "Cover several countries from each small embassy to widen contacts at low cost.", &[]),
        local("Host Summits in Helsinki", "Offer Helsinki as neutral ground for talks, as it has been since the Cold War.", &[R::Region("europe", 2)]),
        local("Baltic Listening Posts", "Monitor radio traffic and ship movements in the Baltic and the far north.", &[]),
        local("Reserve Equipment", "Keep uniforms and equipment ready for a wartime force of four hundred thousand reservists.", &[]),
        local("Joint Border Surveillance", "Combine the maps and patrols of the coast guard, border guard and army.", &[]),
    ],
    late: LATE,
    own: &[
        focus("fin_constitution", STA, "The New Constitution", "scroll", 60, "Bring four older basic laws together in a single constitution that takes effect on 1 March.").all(&["open_government"])
            .gives(&[R::EndSpirit("fin_two_captains"), R::Legitimacy(6), R::Gain(E::Administration, 3)]).lean(16),
        focus("fin_cabinet", STA, "Cabinet-Led Government", "steering_wheel", 120, "Give the prime minister the lead in European and domestic policy, leaving the president a narrower role.").all(&["fin_constitution"]).open(&[C::Elected]).not(&["fin_palace"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(5), R::Gain(E::Administration, 3), R::Toward("DEU", 3)]).lean(8),
        focus("fin_palace", STA, "A Strong Presidency", "castle_turret", 110, "Keep a popular president in charge of foreign policy, at some cost to clear administration.").all(&["fin_constitution"]).open(&[C::Elected]).not(&["fin_cabinet"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Prestige, 5), R::Loyalty(4), R::Gain(E::Administration, -2)]).lean(6),
        focus("fin_one_voice", STA, "Single Leadership", "megaphone", 90, "Move all major decisions to one office, gaining loyalty at the expense of legitimacy.").all(&["fin_constitution"]).open(&[C::Unelected])
            .gives(&[R::Loyalty(9), R::Gain(E::Administration, 3), R::Legitimacy(-6), R::World(-4)]).lean(6),
        focus("fin_records", STA, "Public Tax Records", "list", 100, "Publish income and tax records each year so that citizens can check who pays what.").all(&["civil_service"])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(5), R::Group(G::Civic, 5), R::Group(G::Business, -3)]).lean(8),
        focus("fin_sami", STA, "Sámi Self-Government", "flag_banner", 140, "Give the Sámi parliament in Inari a real say over land and culture in the far north.").all(&["fin_records"])
            .gives(&[R::Legitimacy(6), R::Gain(E::Prestige, 3), R::Unrest(-3), R::Foothold("NOR", 4), R::Group(G::Business, -4)]).lean(4),
        focus("fin_islands", STA, "Åland's Autonomy", "sailboat", 100, "Reaffirm the self-government and demilitarised status of the Åland Islands under existing treaties.").any(&["fin_cabinet", "fin_palace", "fin_one_voice"])
            .gives(&[R::Foothold("SWE", 5), R::Legitimacy(4), R::World(2)]).lean(4),

        focus("fin_1", ECO, "National Mobile Coverage", "device_mobile", 130, "Extend mobile networks to rural areas and support the electronics industry.").all(&["growth_compact"])
            .gives(&[R::Factory(Good::Electronics), R::Tech("mobile_computing"), R::Gain(E::Income, 4)]).lean(14),
        focus("fin_all_in", ECO, "Back the Telephone Giant", "chart_line_up", 120, "Build growth around the leading telephone maker, accepting dependence on a single firm.").all(&["fin_1"]).not(&["fin_baskets"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Electronics), R::Gain(E::Income, 6), R::Letter("fin_warning", 2600)]).lean(4),
        focus("fin_baskets", ECO, "A Diversified Economy", "stack", 150, "Spread support across machinery, services and medicine so that no single firm carries growth.").all(&["fin_1"]).not(&["fin_all_in"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Services), R::Gain(E::Income, 3), R::Group(G::Professionals, 4)]).lean(8),
        focus("fin_tree", ECO, "New Wood Products", "tree", 150, "Develop chemicals, energy and textiles from timber alongside pulp and paper.").all(&["export_offensive"])
            .gives(&[R::Tech("circular_materials"), R::Factory(Good::Consumer), R::Group(G::Farmers, 5)]).lean(8),
        focus("fin_icebreakers", ECO, "Icebreaker Shipyards", "boat", 140, "Build specialised icebreakers for use in home waters and for export.").all(&["fin_tree"])
            .gives(&[R::Factory(Good::Machinery), R::Gain(E::Navy, 2), R::Gain(E::Income, 5), R::Toward("USA", 3)]).lean(6),
        focus("fin_reactor", ECO, "The Fifth Reactor", "nuclear_plant", 210, "Build a large nuclear reactor to secure power for industry, with a risk of delays.").all(&["energy_security"]).not(&["fin_wood"])
            .gives(&[R::Gain(E::EnergyCapacity, 14), R::Gain(E::Cash, -25), R::Group(G::Labour, 4), R::Group(G::Civic, -6), R::Letter("fin_reactor_late", 1700)]).lean(8),
        focus("fin_wood", ECO, "Wood and Wind Energy", "leaf", 170, "Heat towns with sawmill by-products and add wind power as an alternative to imports.").all(&["energy_security"]).not(&["fin_reactor"])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 7), R::Group(G::Farmers, 4), R::Group(G::Business, -4)]).lean(4),
        focus("fin_save", ECO, "Pension Reserve", "clock", 130, "Set money aside before the large post-war generation retires.").all(&["growth_compact"]).not(&["fin_tax_cut"])
            .gives(&[R::Law(S::LaterPension), R::Gain(E::Income, 9), R::Gain(E::Approval, -4)]).lean(8),
        focus("fin_tax_cut", ECO, "Pre-Election Tax Cut", "percent", 80, "Cut income taxes for quick approval, leaving less money for later years.").all(&["growth_compact"]).not(&["fin_save"])
            .gives(&[R::Gain(E::Approval, 8), R::Gain(E::Income, -4), R::Group(G::Business, 6), R::Factory(Good::Consumer)]).lean(2),
        mission("fin_exports", ECO, "Electronics Export Drive", "swap", "Export electronics with an industry level of twenty-two.").all(&["fin_1"])
            .needs(&[C::Exports(Good::Electronics), C::Industry(Good::Electronics, 22)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),

        focus("fin_jobs", SOC, "Retrain the Jobless", "briefcase", 150, "Offer training and advice to workers who lost their trades in the recession.").all(&["social_contract"])
            .gives(&[R::EndSpirit("fin_dole"), R::Group(G::Labour, 6), R::Gain(E::Cash, -20), R::Unrest(-3)]).lean(14),
        focus("fin_teachers", SOC, "Teacher Education", "graduation", 160, "Keep teaching a respected profession with selective entry and university training.").all(&["harvest_guarantee"])
            .gives(&[R::Tech("academy_cities"), R::Gain(E::Research, 6), R::Group(G::Professionals, 5)]).lean(10),
        focus("fin_campuses", SOC, "Regional Universities", "buildings", 170, "Fund universities in Oulu, Joensuu and Rovaniemi to keep young people in the regions.").all(&["fin_teachers"]).not(&["fin_one_campus"])
            .gives(&[R::EndSpirit("fin_north"), R::Law(S::OpenUniversities), R::Gain(E::Research, 5), R::Group(G::Farmers, 3), R::Gain(E::Cash, -15)]).lean(8),
        focus("fin_one_campus", SOC, "One Leading University", "atom", 150, "Merge engineering, design and business schools into one university with an international profile.").all(&["fin_teachers"]).not(&["fin_campuses"])
            .gives(&[R::Project("supercomputer"), R::Gain(E::Research, 10), R::Group(G::Farmers, -5)]).lean(4),
        focus("fin_last_shop", SOC, "Village Services", "storefront", 140, "Support shops that also provide post, medicine and banking in remote villages.").all(&["fin_jobs"])
            .gives(&[R::EndSpirit("fin_north"), R::Tech("telemedicine"), R::Group(G::Farmers, 6), R::Gain(E::Income, -2)]).lean(6),
        focus("fin_newcomers", SOC, "Integration Programme", "suitcase", 130, "Offer language courses and work to refugees and other newcomers.").all(&["fin_jobs"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 6), R::Group(G::Civic, 5), R::Group(G::Faith, -5), R::Unrest(3)]).lean(-2),

        focus("fin_core", WOR, "Closer European Cooperation", "map_trifold", 140, "Work closely with the larger members on European policy and the common currency.").all(&["foreign_service"]).not(&["fin_3"])
            .gives(&[R::Toward("DEU", 6), R::Toward("FRA", 6), R::Treaty("DEU", D::Investment, D::Technology), R::Gain(E::Income, 4)]).lean(8),
        focus("fin_3", WOR, "The Northern Dimension", "compass", 140, "Promote cooperation with Russia and the Baltic states on water, harbours and the environment.").all(&["foreign_service"]).not(&["fin_core"])
            .gives(&[R::Region("europe", 4), R::Toward("RUS", 6), R::Foothold("NOR", 6), R::Foothold("SWE", 5), R::Gain(E::Prestige, 4)]).lean(8),
        focus("fin_tallinn", WOR, "Partnership with Estonia", "sailboat", 130, "Expand trade, ferry links and investment across the Gulf of Finland.").any(&["fin_core", "fin_3"])
            .gives(&[R::Foothold("EST", 12), R::Foothold("LVA", 7), R::Foothold("LTU", 6), R::Toward("RUS", -3)]).lean(10),
        focus("fin_timber", WOR, "Cross-Border Timber Trade", "train", 140, "Increase rail freight and timber imports across the Russian border.").all(&["export_offensive"]).not(&["fin_guard"])
            .gives(&[R::Toward("RUS", 9), R::Offer("RUS", Pact::Trade), R::Treaty("RUS", D::Transit, D::Energy), R::Gain(E::Income, 5)]).lean(6),
        focus("fin_guard", WOR, "A Calm Eastern Border", "binoculars", 110, "Keep regular contact between border guards along the 1,300-kilometre Russian frontier.").all(&["export_offensive"]).not(&["fin_timber"])
            .gives(&[R::Service(B::Signals, 9), R::Gain(E::Readiness, 6), R::Group(G::Security, 5), R::Toward("RUS", -4)]).lean(4),
        focus("fin_quiet_room", WOR, "Peace Mediation", "chats", 130, "Host discreet talks between parties to conflicts abroad.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Balkans, 16), R::Heat(F::Balkans, -10), R::World(4), R::Gain(E::Prestige, 5)]).lean(10),
        mission("fin_balkan_calm", WOR, "Peacekeepers in Kosovo", "dove", "See the Balkans cool below thirty, or settled.").all(&["fin_quiet_room"])
            .needs(&[C::Quiet(F::Balkans, 30)]).gives(&[R::Gain(E::Prestige, 8), R::World(4), R::Region("europe", 3)]),

        focus("fin_2", ARM, "General Conscription", "strategy", 140, "Keep universal male service and a large trained reserve as the basis of defence.").all(&["force_review"]).not(&["fin_brigades"])
            .gives(&[R::Tech("mass_reserve"), R::Gain(E::Army, 8), R::Doctrine(Doctrine::Depth), R::Group(G::Security, 4)]).lean(10),
        focus("fin_brigades", ARM, "Rapid Brigades", "parachute", 150, "Build smaller, better equipped units that can deploy within thirty days.").all(&["force_review"]).not(&["fin_2"])
            .gives(&[R::Tech("professional_core"), R::Law(S::SelectiveService), R::Gain(E::Readiness, 10), R::Commander, R::Group(G::Farmers, -4)]).lean(4),
        focus("fin_road_runways", ARM, "Highway Air Bases", "airplane", 130, "Prepare stretches of motorway as runways so that fighters can disperse in war.").all(&["joint_command"])
            .gives(&[R::Gain(E::Air, 9), R::Gain(E::Readiness, 5), R::Toward("USA", 3)]).lean(6),
        focus("fin_peacekeepers", ARM, "Veteran Peacekeepers", "globe", 110, "Send experienced troops to United Nations missions such as southern Lebanon.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Prestige, 5), R::World(3), R::Region("middle_east", 2)]).lean(8),
        focus("fin_stay_out", ARM, "Military Non-Alignment", "shield", 100, "Stay outside military alliances, as most voters prefer, and rely on national defence.").any(&["fin_2", "fin_brigades"]).not(&["fin_apply"])
            .gives(&[R::Toward("RUS", 6), R::Gain(E::Approval, 5), R::Gain(E::Army, 4), R::Group(G::Civic, 3)]).lean(8),
        focus("fin_apply", ARM, "Apply to Join NATO", "envelope", 170, "Seek membership of the alliance, gaining protection but straining relations with Russia.").any(&["fin_2", "fin_brigades"]).not(&["fin_stay_out"])
            .gives(&[R::JoinOrg("nato"), R::Toward("USA", 10), R::Toward("RUS", -18), R::Gain(E::Approval, -9), R::Unrest(4)]).lean(-16),
    ],
    spirits: &[
        spirit("fin_two_captains", "Divided Leadership", "users", "The president and the prime minister both claim to speak for the country abroad.", &[(E::EnvoyEffect, -4), (E::InfluenceGain, -3)], End::Open).opening(),
        spirit("fin_dole", "Long-Term Unemployment", "door_open", "The recession has ended, but many workers have not found a new job.", &[(E::PublicMood, -1), (E::Income, -4)], End::Open).opening(),
        spirit("fin_north", "Northern Depopulation", "truck", "Young people are leaving the north, and schools and services are closing behind them.", &[(E::Production, -1), (E::Income, -2)], End::Open).opening(),
    ],
    letters: &[
        letter("fin_warning", "Falling Telephone Sales", "The leading telephone maker reports a sharp fall in sales as customers turn to rival products. Tax revenue will drop, and the town that depends on the main factory fears large job losses.", &[
            ("Fund retraining for the town", &[R::Gain(E::Cash, -45), R::Group(G::Labour, 8), R::Gain(E::Research, 5), R::Unrest(-3)]),
            ("Lend the firm what it asks", &[R::Gain(E::Cash, -30), R::Factory(Good::Electronics), R::Group(G::Civic, -5), R::Legitimacy(-4)]),
            ("Leave the firm to the market", &[R::Group(G::Labour, -9), R::Unrest(6), R::Gain(E::Approval, -5)]),
        ]),
        letter("fin_reactor_late", "Reactor Welding Faults", "The fifth reactor is three years behind schedule. Inspectors have found several hundred welds that do not match the approved drawings. The builder offers a discount and a new date if the work is accepted as it stands.", &[
            ("Order every weld redone", &[R::Gain(E::Cash, -30), R::Legitimacy(6), R::Gain(E::Administration, 2)]),
            ("Accept the discount", &[R::Gain(E::Cash, 25), R::Legitimacy(-7), R::Group(G::Civic, -6), R::Gain(E::EnergyCapacity, 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("fin_after_phone", ECO, "Start-Up Support", "rocket_launch", 160, "Help engineers laid off by the electronics industry to found their own companies.").any(&["fin_all_in", "fin_baskets"]).needs(&[C::Finished(15)])
            .gives(&[R::Spirit("fin_founders"), R::Tech("research_parks"), R::Factory(Good::Services), R::Group(G::Professionals, 5)]).lean(10),
        focus("fin_cold_servers", ECO, "Data Centres in the North", "cpu", 170, "Turn closed paper mills into data centres cooled by sea water, and reuse their heat.").all(&["fin_tree"]).needs(&[C::Finished(14)])
            .gives(&[R::Tech("cloud_platforms"), R::Factory(Good::Services), R::Gain(E::Income, 5), R::Gain(E::EnergyCapacity, -3)]).lean(6),
        focus("fin_cave", ECO, "Nuclear Waste Repository", "hourglass", 220, "Store spent fuel in bedrock four hundred metres below ground for the very long term.").any(&["fin_reactor", "fin_wood"]).needs(&[C::Finished(20)])
            .gives(&[R::Tech("advanced_reactors"), R::Legitimacy(5), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -20)]).lean(6),
        focus("fin_basic_money", SOC, "Basic Income Trial", "hand_coins", 150, "Pay two thousand unemployed people a monthly sum without conditions and study the results.").any(&["fin_last_shop", "fin_newcomers"]).not(&["fin_activation"]).needs(&[C::Finished(20)])
            .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Civic, 6), R::Group(G::Business, -5), R::Tech("social_statistics")]).lean(4),
        focus("fin_activation", SOC, "Stricter Jobseeker Rules", "receipt", 100, "Require regular job applications from the unemployed in return for benefits.").any(&["fin_last_shop", "fin_newcomers"]).not(&["fin_basic_money"]).needs(&[C::Finished(20)])
            .gives(&[R::Law(S::WorkTested), R::Gain(E::Income, 7), R::Group(G::Labour, -7), R::Unrest(3)]).lean(4),
        focus("fin_happiest", SOC, "High Life Satisfaction", "smiley", 120, "Use the country's strong social results to raise its standing abroad.").any(&["fin_campuses", "fin_one_campus"]).needs(&[C::Finished(20)])
            .gives(&[R::Spirit("fin_happy"), R::Gain(E::Prestige, 6), R::Legitimacy(4)]).lean(8),
        focus("fin_shelters", ARM, "Civil Defence Shelters", "key", 160, "Build shelters below cities that serve as sports halls and car parks in peacetime.").any(&["fin_2", "fin_brigades"]).needs(&[C::Finished(18)])
            .gives(&[R::Gain(E::Readiness, 7), R::Tech("hardened_state"), R::Service(B::CounterIntelligence, 6), R::Gain(E::Cash, -15)]).lean(6),
        focus("fin_new_wings", ARM, "New Fighter Programme", "drone", 190, "Choose a new fighter aircraft after a long comparison of several makers.").all(&["fin_road_runways"]).needs(&[C::Finished(23)])
            .gives(&[R::Gain(E::Air, 14), R::Gain(E::Cash, -35), R::Toward("USA", 5), R::Toward("RUS", -4)]).lean(6),
        focus("fin_door_open", ARM, "Apply for NATO Membership", "signature", 90, "Relations with Russia or the world situation have worsened enough to reopen the question of joining the alliance.").all(&["fin_stay_out"]).not(&["fin_manage"]).needs(&[C::Any(&[C::Cold("RUS", -20), C::TensionAbove(45)])])
            .gives(&[R::JoinOrg("nato"), R::Toward("USA", 10), R::Toward("GBR", 6), R::Toward("RUS", -15), R::Gain(E::Readiness, 5)]).lean(6),
        focus("fin_manage", ARM, "Independent Defence", "hand_heart", 90, "Decline alliance membership and pay for a stronger national defence instead.").all(&["fin_stay_out"]).not(&["fin_door_open"]).needs(&[C::Any(&[C::Cold("RUS", -20), C::TensionAbove(45)])])
            .gives(&[R::Gain(E::Army, 10), R::Gain(E::Cash, -25), R::Toward("RUS", 4), R::Spirit("fin_alone")]).lean(4),
    ],
    spirits: &[
        spirit("fin_founders", "A Wave of Start-Ups", "lightbulb", "New technology firms are attracting investment and skilled workers.", &[(E::Research, 4), (E::Income, 6)], End::Years(10)),
        spirit("fin_happy", "A Contented Society", "smiley", "High trust and good public services keep the public satisfied.", &[(E::PublicMood, 1), (E::InfluenceGain, 4)], End::Years(10)),
        spirit("fin_alone", "National Self-Reliance", "shield_star", "A large reserve and well-stocked stores raise confidence in national defence.", &[(E::Combat, 4), (E::PublicMood, 1)], End::Years(12)),
    ],
    letters: &[],
};
