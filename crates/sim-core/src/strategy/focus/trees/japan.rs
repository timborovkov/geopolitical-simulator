//! Japan. Background: ten years after its great property crash, with falling prices, bad
//! bank loans, world-leading factories, an ageing public, no energy of its own and a
//! constitution that renounces war.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "JPN",
    motto: "Perfect trains, uncertain destination",
    limbs: ["The Factory Floor", "The Long-Lived", "Nagatacho", "Between Two Oceans", "Self-Defence"],
    trunk: [
        local("One More Stimulus", "Another bridge to an island with nine inhabitants.", &[]),
        local("Islands Without Oil", "Every lamp in the country burns something that came by ship.", &[]),
        local("The Perfect Melon", "Fewer farmers, older farmers, extraordinary fruit.", &[R::Group(G::Farmers, 6)]),
        local("Quality, Shipped", "It works out of the box. It will still work when the box is an antique.", &[R::Factory(Good::Electronics)]),
        local("The Slush Fund Hearings", "Bows of apology, measured in degrees.", &[]),
        local("Ministries Learn to Merge", "Twenty-two become twelve. The stamps are combined.", &[]),
        local("Lifetime Employment, Revisited", "The company song has a new second verse.", &[R::Group(G::Labour, 4)]),
        local("Chequebook and Chopsticks", "The largest aid budget in the world and the quietest press office.", &[]),
        local("The Hot Spring Summit", "Presidents in cotton robes agree to almost anything.", &[]),
        local("Watching the Launch Pads", "Two satellites look west, every ninety minutes.", &[R::Tech("early_warning_radar")]),
        local("The Self-Defence Review", "It is not an army. It has excellent tanks.", &[]),
        local("Coast Guard and Company", "White ships in front, grey ships behind.", &[R::Commander]),
    ],
    late: super::late::JPN,
    own: &[
        focus("jpn_1", ECO, "End the Lost Decade", "coins", 160, "Open the banks' cellars. Bring a torch.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("jpn_lost_decade"), R::Gain(E::Cash, -40), R::Gain(E::Income, 8), R::Group(G::Business, -4)]).lean(16),
        focus("jpn_reform", ECO, "Reform Without Sacred Cows", "trend_up", 150, "The post office is also the biggest bank in the world. Sell it.").all(&["jpn_1"]).not(&["jpn_convoy"])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 12), R::Wing(Wing::Reform, 8), R::Group(G::Farmers, -5), R::Party(8)]),
        focus("jpn_convoy", ECO, "The Convoy Sails Together", "sailboat", 130, "No bank left behind, no bank too fast.").all(&["jpn_1"]).not(&["jpn_reform"])
            .gives(&[R::Law(S::GuidedMarket), R::Group(G::Labour, 6), R::Group(G::Farmers, 6), R::Gain(E::PublicMood, 1), R::Wing(Wing::OldGuard, 6)]),
        focus("jpn_hybrid", ECO, "The Car That Sips", "steering_wheel", 150, "Two engines, one tank, a very smug driver.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Vehicles), R::Law(S::CleanAir), R::Method(Good::Vehicles, PlantMethod::Clean)]).lean(6),
        focus("jpn_robots", ECO, "A Robot for Every Task", "robot", 180, "It pours tea, welds doors and never calls in sick.").any(&["jpn_reform", "jpn_convoy"])
            .gives(&[R::Tech("industrial_robotics"), R::Method(Good::Electronics, PlantMethod::Automated), R::Gain(E::Production, 2)]).lean(8),
        focus("jpn_reactors", ECO, "Atoms by the Shore", "nuclear_plant", 170, "Fifty reactors, four plates of the earth's crust.").all(&["energy_security"]).not(&["jpn_no_atoms"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Law(S::EnergyIndependence), R::Letter("jpn_wave", 3400)]),
        focus("jpn_no_atoms", ECO, "Sun, Steam and Thrift", "leaf", 170, "Turn off the escalators. Heat the baths from the volcano.").all(&["energy_security"]).not(&["jpn_reactors"])
            .gives(&[R::Tech("smart_grids"), R::Law(S::GreenTransition), R::Gain(E::EnergyCapacity, 4), R::Group(G::Civic, 6)]),
        focus("jpn_three_arrows", ECO, "Three Arrows", "target", 200, "One arrow breaks. Three arrows make a slogan.").any(&["jpn_robots", "jpn_hybrid"]).needs(&[C::Year(2012)])
            .gives(&[R::Spirit("jpn_arrows"), R::Law(S::ConsumptionTax), R::Gain(E::Approval, -2)]),
        mission("jpn_maglev", ECO, "Faster Than the Bullet", "train", "Finish the national high-speed network.").all(&["jpn_robots"])
            .needs(&[C::Built("rail_network")]).gives(&[R::Gain(E::Prestige, 8), R::Tech("vacuum_lines"), R::Gain(E::Income, 5)]),
        focus("jpn_network", ECO, "Rails into Every Valley", "train", 160, "Eight years late to the mountains, eight seconds late to the platform.").any(&["jpn_reform", "jpn_convoy"])
            .gives(&[R::Tech("computer_aided_design"), R::Project("rail_network")]),
        focus("jpn_2", SOC, "Soft Power Archipelago", "music", 100, "Monsters that fit in a pocket conquer every playground on earth.").all(&["social_contract"])
            .gives(&[R::World(4), R::Gain(E::InfluenceGain, 4), R::Factory(Good::Services)]).lean(8),
        focus("jpn_women", SOC, "The Other Half of the Office", "user", 140, "Half the talent is pouring the tea.").all(&["social_contract"]).not(&["jpn_family"])
            .gives(&[R::Gain(E::Income, 10), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -4), R::Group(G::Professionals, 6)]),
        focus("jpn_family", SOC, "Three Generations Under One Roof", "house", 120, "Grandmother minds the baby. Who minds grandmother?").all(&["social_contract"]).not(&["jpn_women"])
            .gives(&[R::Law(S::FamilyCare), R::Group(G::Faith, 7), R::Gain(E::Income, 6)]),
        focus("jpn_newcomers", SOC, "New Neighbours", "door_open", 160, "Nurses from Manila, welders from Hanoi, and a class in bowing.").any(&["jpn_women", "jpn_2"]).not(&["jpn_care_robots"]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::GuestWorkers), R::Spirit("jpn_new_hands"), R::Group(G::Faith, -5)]).lean(-4),
        focus("jpn_care_robots", SOC, "The Mechanical Nurse", "robot", 180, "It lifts, listens and looks a little like a seal.").any(&["jpn_family", "jpn_2"]).not(&["jpn_newcomers"]).needs(&[C::Year(2006)])
            .gives(&[R::Tech("telemedicine"), R::Tech("care_robotics"), R::Gain(E::PublicMood, 1)]),
        focus("jpn_empty_villages", SOC, "The School with One Pupil", "map_pin", 200, "She has a headmaster, a cook and a sports day. Plan for what comes after.").any(&["jpn_newcomers", "jpn_care_robots"]).needs(&[C::Year(2018)])
            .gives(&[R::Unrest(-5), R::Gain(E::Administration, 5), R::Tech("precision_farming")]),
        focus("jpn_factions", STA, "The Rule of the Back Rooms", "door_open", 100, "Seven factions, seven restaurants.").all(&["open_government"]).not(&["jpn_two_party"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Wing(Wing::OldGuard, 7), R::Gain(E::Approval, -2)]),
        focus("jpn_two_party", STA, "A Real Opposition", "scales", 130, "Losing an election is allowed. Someone should try it.").all(&["open_government"]).open(&[C::Elected]).not(&["jpn_factions"])
            .gives(&[R::Legitimacy(7), R::Wing(Wing::Reform, 6), R::Party(-10), R::Group(G::Civic, 6)]),
        focus("jpn_politicians_lead", STA, "Politicians Lead, Officials Follow", "briefcase", 130, "For fifty years it was the other way round.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Influence, 20), R::Group(G::CivilService, -7)]),
        focus("jpn_directorate", STA, "The Directorate", "siren", 60, "Grey suits, no elections, impeccable punctuality.").open(&[C::Unelected])
            .gives(&[R::Spirit("jpn_silence"), R::World(-3), R::Loyalty(8)]),
        focus("jpn_restoration", STA, "The Diet Sits Again", "bank", 90, "Members bow to the empty chair and take their seats.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 7), R::World(5)]).lean(18),
        focus("jpn_pacific_partner", WOR, "The Unsinkable Friend", "handshake", 130, "The treaty is forty years old and still wears a tie.").all(&["foreign_service"]).not(&["jpn_asia_first"]).open(&[C::Ally("USA")])
            .gives(&[R::Treaty("USA", D::Basing, D::Technology), R::Toward("USA", 8), R::Toward("CHN", -4)]).lean(8),
        focus("jpn_asia_first", WOR, "Return to Asia", "globe", 140, "The nearest neighbours are the hardest conversation.").all(&["foreign_service"]).not(&["jpn_pacific_partner"])
            .gives(&[R::Toward("CHN", 12), R::Region("southeast_asia", 5), R::Offer("CHN", Pact::Trade), R::Toward("USA", -6)]),
        focus("jpn_apology", WOR, "The Words Themselves", "scroll", 110, "One sentence, sixty years of drafts.").all(&["summit_circuit"]).not(&["jpn_shrine"])
            .gives(&[R::Toward("CHN", 10), R::Foothold("KOR", 12), R::Infamy(-5), R::Group(G::Faith, -6), R::Gain(E::Prestige, 4)]).lean(4),
        focus("jpn_shrine", WOR, "The Visit to the Shrine", "seal", 80, "A private visit with forty cameras. In Seoul and Beijing they switch the channel to the news.").all(&["summit_circuit"]).not(&["jpn_apology"])
            .gives(&[R::Party(14), R::Group(G::Faith, 10), R::Toward("CHN", -14), R::Foothold("KOR", -12)]),
        focus("jpn_islands_north", WOR, "Four Islands in the Fog", "map", 150, "Two for now, two for later, says one draft. The other draft says fish.").any(&["jpn_apology", "jpn_asia_first"])
            .gives(&[R::Toward("RUS", 14), R::Treaty("RUS", D::Investment, D::Energy), R::Letter("jpn_fishermen", 240)]),
        mission("jpn_free_seas", WOR, "Lanes of Light", "waves", "Hold four South-East Asian states in the sphere.").any(&["jpn_asia_first", "jpn_pacific_partner"])
            .needs(&[C::Region("southeast_asia", 4)]).gives(&[R::Gain(E::Income, 7), R::Heat(F::SouthChinaSea, -4), R::Gain(E::InfluenceGain, 4)]),
        focus("jpn_climate_city", WOR, "The Protocol", "leaf", 130, "A promise made in an old capital full of temples.").any(&["jpn_no_atoms", "jpn_hybrid", "jpn_reactors"])
            .gives(&[R::World(4), R::Gain(E::Prestige, 5), R::Tech("clean_production")]),
        focus("jpn_3", ARM, "Normal Nation", "anchor", 170, "Nine short lines in the constitution, read again with new glasses.").all(&["joint_command"]).not(&["jpn_article"])
            .gives(&[R::Gain(E::Navy, 12), R::Gain(E::Air, 8), R::Toward("CHN", -8), R::Foothold("KOR", -6), R::Group(G::Civic, -6), R::Law(S::SelectiveService)]),
        focus("jpn_article", ARM, "Keep the Ninth Article", "dove", 100, "The shortest defence policy in the world, and the only one with a fan club.").all(&["force_review"]).not(&["jpn_3"])
            .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::Prestige, 4), R::Toward("CHN", 6), R::Group(G::Civic, 7), R::Heat(F::Korea, -3)]).lean(10),
        focus("jpn_shield", ARM, "A Net over the Sea", "shield_chevron", 180, "One test flight over the northern islands settled the argument.").any(&["jpn_3", "jpn_article"])
            .gives(&[R::Tech("missile_defence"), R::Gain(E::Combat, 3), R::Toward("PRK", -5)]).lean(4),
        focus("jpn_blue_helmets", ARM, "Engineers with Blue Helmets", "wrench", 120, "They build a well, drink nothing and go home.").all(&["force_review"])
            .gives(&[R::Gain(E::EnvoyEffect, 6), R::Region("southeast_asia", 3), R::Region("africa", 2)]),
        focus("jpn_silent_fleet", ARM, "The Quietest Boats", "waves", 210, "The loudest thing on board is the rice cooker.").all(&["jpn_shield"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 8), R::Doctrine(Doctrine::Depth)]),
    ],
    spirits: &[
        spirit("jpn_lost_decade", "The Lost Decade", "hourglass", "Prices fall, so people wait, so prices fall.", &[(E::Income, -12), (E::PublicMood, -1)], End::Open).opening(),
        spirit("jpn_arrows", "Three Arrows in Flight", "target", "The central bank buys everything that is not nailed down.", &[(E::Income, 14), (E::Production, 2)], End::Years(8)),
        spirit("jpn_new_hands", "New Hands", "users", "The corner shop greets you in nine accents.", &[(E::Production, 2), (E::Income, 6)], End::Years(15)),
        spirit("jpn_silence", "Public Harmony", "eye_slash", "Nobody complains. The complaints box was removed.", &[(E::Covert, 12), (E::PublicMood, -2)], End::Rule),
    ],
    letters: &[
        letter("jpn_wave", "The Wave", "The sea went back a long way, and then it came. A power station on the coast has lost its cooling.", &[
            ("Shut every reactor for tests", &[R::Gain(E::EnergyCapacity, -7), R::Gain(E::Approval, 3), R::Gain(E::Cash, -50)]),
            ("Shut only the oldest", &[R::Gain(E::EnergyCapacity, -2), R::Gain(E::Approval, -7), R::Unrest(6), R::Gain(E::Cash, -50)]),
        ]),
        letter("jpn_fishermen", "Fishermen Taken in the Fog", "A patrol boat has seized a crew near the disputed islands.", &[
            ("Pay the fine and talk on", &[R::Toward("RUS", 6), R::Party(-5)]),
            ("Protest at the highest level", &[R::Toward("RUS", -8), R::Party(6)]),
        ]),
    ],
};
