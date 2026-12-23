//! China. Background: rapid growth on a poor average, a large state sector being cut back,
//! an inland far behind the coast, entry to the world trade system under negotiation, a
//! single ruling party and an open dispute across the Taiwan Strait.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "CHN",
    motto: "Cross the river by feeling the stones",
    limbs: ["The Workshop", "City and Village", "The Party", "All Under Heaven", "The Army"],
    trunk: [
        local("The Tenth Plan", "Targets for everything, including the targets.", &[]),
        local("Coal by Rail, Power by Wire", "Half the railway carries coal. Build the other half.", &[R::Factory(Good::Coal)]),
        local("Rice in Every Jar", "A fifth of the world's mouths, a fourteenth of its fields.", &[]),
        local("A Seat at the Trading Table", "Fifteen years of talks about oranges, insurance and film quotas.", &[R::Law(S::OpenTrade), R::Factory(Good::Consumer)]),
        local("The Letters Office", "Farmers queue for days to hand in one page. Read it.", &[]),
        local("Cadres with Diplomas", "Examinations. The empire had them too.", &[]),
        local("The Iron Rice Bowl, Mended", "The factory no longer provides the clinic. Somebody must.", &[R::Unrest(-3)]),
        local("Hide the Strength", "Smile, sign, take notes.", &[]),
        local("Friends in the South", "Forty African ministers and one very large banquet.", &[R::Region("africa", 3)]),
        local("The Third Department", "It has no sign on the door and its own bus stop.", &[]),
        local("Fewer Boots, Better Boots", "Half a million soldiers go home with a certificate.", &[]),
        local("Fight Under Modern Conditions", "The generals watched someone else's war on television, twice.", &[R::Commander]),
    ],
    late: super::late::CHN,
    own: &[
        focus("chn_1", ECO, "Go Out Policy", "package", 130, "Buy the mine, build the port, bring the noodles.").all(&["export_offensive"])
            .gives(&[R::Spirit("chn_go_out"), R::Region("africa", 4), R::Region("latin_america", 3)]).lean(10),
        focus("chn_2", ECO, "Open Up the West", "factory", 170, "Two hours by air from the glass towers, the roads turn to dust. Pave them.").all(&["growth_compact"]).not(&["chn_coast"])
            .gives(&[R::Factory(Good::Metals), R::Factory(Good::Coal), R::Gain(E::PublicMood, 1), R::Tech("trunk_routes")]).lean(6),
        focus("chn_coast", ECO, "Let the Coast Run", "sailboat", 130, "The delta makes the toys, the shirts and the money. Do not stand in the way.").all(&["growth_compact"]).not(&["chn_2"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Consumer), R::Gain(E::Income, 8), R::Unrest(4)]),
        focus("chn_champions", ECO, "Keep the Large, Free the Small", "buildings", 150, "A hundred giants stay with the state. Ten thousand corner shops do not.").any(&["chn_2", "chn_coast"]).not(&["chn_private"])
            .gives(&[R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Loyalty(4), R::Group(G::Labour, -4)]),
        focus("chn_private", ECO, "Red Hats, Black Ink", "storefront", 150, "Entrepreneurs may join the Party. Some already own the building.").any(&["chn_2", "chn_coast"]).not(&["chn_champions"])
            .gives(&[R::Law(S::FreeMarket), R::Spirit("chn_founders"), R::Group(G::Business, 9), R::Wing(Wing::Reform, 6), R::Wing(Wing::OldGuard, -3)]),
        focus("chn_dams", ECO, "The Great Wall Across the River", "waves", 180, "A lake six hundred kilometres long. A million people move uphill.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 8), R::Unrest(4), R::Factory(Good::Steel)]).lean(5),
        focus("chn_fast_rails", ECO, "Rails at Three Hundred", "train", 200, "Dinner in Beijing, breakfast in Shanghai. No, the other way round.").any(&["chn_champions", "chn_private"]).needs(&[C::Year(2005)])
            .gives(&[R::Tech("high_speed_rail"), R::Project("rail_network"), R::Gain(E::Prestige, 3)]).lean(6),
        focus("chn_blue_sky", ECO, "Give Back the Blue Sky", "leaf", 180, "On a good day one can see the end of the street.").any(&["chn_dams", "chn_fast_rails"]).needs(&[C::Year(2010)])
            .gives(&[R::Law(S::CleanAir), R::Tech("cheap_solar"), R::Gain(E::PublicMood, 1), R::Method(Good::Steel, PlantMethod::Clean)]),
        focus("chn_made_here", ECO, "Designed Here Too", "circuitry", 210, "The label changes one word. The world notices.").any(&["chn_champions", "chn_private"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("machine_learning"), R::Tech("electric_vehicles"), R::Gain(E::Research, 5), R::Toward("USA", -5)]),
        mission("chn_workshop", ECO, "Workshop of the World", "globe", "Sell more electronics, consumer goods and machines than you buy.").all(&["chn_1"])
            .needs(&[C::Exports(Good::Electronics), C::Exports(Good::Consumer), C::Exports(Good::Machinery)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 5)]),
        focus("chn_villages", SOC, "A New Countryside", "grains", 140, "Two thousand years of farm tax end on a Tuesday.").all(&["harvest_guarantee"])
            .gives(&[R::Group(G::Farmers, 10), R::Unrest(-5), R::Gain(E::Income, -4)]),
        focus("chn_movers", SOC, "Two Hundred Million Movers", "suitcase", 140, "They built the city. Let their children go to school in it.").all(&["social_contract"]).not(&["chn_household"])
            .gives(&[R::Spirit("chn_new_citizens"), R::Group(G::Labour, 7), R::Gain(E::Cash, -15)]),
        focus("chn_household", SOC, "The Register Stands", "list", 90, "Everyone has a place, printed in a small red book.").all(&["social_contract"]).not(&["chn_movers"])
            .gives(&[R::Gain(E::Administration, 5), R::Group(G::Labour, -6), R::Law(S::OfficialUnions), R::Gain(E::Income, 7)]),
        focus("chn_universities", SOC, "Seven Million Graduates", "graduation", 160, "Whole new towns of lecture halls, and cranes over every one.").any(&["chn_movers", "chn_household"])
            .gives(&[R::Law(S::OpenUniversities), R::Tech("open_universities"), R::Gain(E::Research, 4)]).lean(5),
        focus("chn_second_child", SOC, "A Second Child", "heart", 180, "The slogans on the village walls are painted over. The nurseries stay quiet.").all(&["chn_universities"]).needs(&[C::Year(2013)])
            .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Faith, 5), R::Law(S::SocialInsurance)]),
        focus("chn_village_votes", STA, "The Village Ballot", "scroll", 130, "Beans in bowls to choose a headman. It works. That is what worries some.").all(&["open_government"]).not(&["chn_discipline"]).open(&[C::Rule(&[Regime::SingleParty])])
            .gives(&[R::Law(S::ApprovedLists), R::Legitimacy(6), R::Wing(Wing::Reform, 8)]),
        focus("chn_discipline", STA, "Discipline Inspection", "gavel", 120, "The inspectors arrive at dawn and leave with a cousin.").all(&["open_government"]).not(&["chn_village_votes"]).open(&[C::Unelected])
            .gives(&[R::Loyalty(8), R::Wing(Wing::OldGuard, 7), R::Gain(E::Approval, 4), R::Group(G::CivilService, -5)]).lean(6),
        focus("chn_great_firewall", STA, "The Garden Wall", "lock", 140, "The network is welcome. It will find its way round the gardener.").all(&["chn_discipline"]).needs(&[C::Year(2003)])
            .gives(&[R::Law(S::StatePress), R::Tech("strong_encryption"), R::Gain(E::Covert, 8), R::Group(G::Professionals, -5)]),
        focus("chn_core", STA, "One Core", "crown", 160, "Term limits are a detail, says the resolution, unanimously.").any(&["chn_great_firewall", "chn_discipline"]).open(&[C::Rule(&[Regime::SingleParty])]).needs(&[C::Year(2012)]).not(&["chn_collective"])
            .gives(&[R::Law(S::PersonalRule), R::Loyalty(10), R::Succession(-15)]).lean(-8),
        focus("chn_collective", STA, "Nine Men, One Table", "users_four", 130, "Nobody rules alone and nobody rules for long. Write that down.").all(&["civil_service"]).open(&[C::Rule(&[Regime::SingleParty])]).not(&["chn_core"])
            .gives(&[R::Succession(18), R::Spirit("chn_orderly"), R::Legitimacy(5)]).lean(5),
        focus("chn_constitution", STA, "The Fifth Modernisation", "scroll", 170, "The four others were easier.").all(&["chn_village_votes"]).open(&[C::Unelected]).needs(&[C::Legitimacy(50)])
            .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Loyalty(-15), R::Unrest(8)]).lean(-14),
        focus("chn_many_voices", STA, "Many Voices, One River", "megaphone", 140, "Thirty provinces, forty parties, one very long ballot paper.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Legitimacy(10), R::Spirit("chn_spring")]).lean(12),
        focus("chn_3", WOR, "Peaceful Rise", "globe", 120, "A large guest enters the room and tries not to break anything.").all(&["foreign_service"]).not(&["chn_great_power"])
            .gives(&[R::World(5), R::Gain(E::InfluenceGain, 5), R::Heat(F::SouthChinaSea, -8), R::Infamy(-4)]).lean(10),
        focus("chn_great_power", WOR, "Standing Up Straight", "flag_banner", 130, "The smile was a policy. So is this.").all(&["foreign_service"]).not(&["chn_3"])
            .gives(&[R::Heat(F::SouthChinaSea, 12), R::Toward("JPN", -8), R::Toward("USA", -6), R::Gain(E::Prestige, 6), R::Infamy(4), R::Wing(Wing::OldGuard, 4)]),
        focus("chn_strait_trade", WOR, "Three Links", "swap", 150, "Post, ships and planes across the strait. No flags on the table.").any(&["chn_3", "export_offensive"]).not(&["chn_strait_pressure"])
            .gives(&[R::Heat(F::Taiwan, -14), R::Talks(F::Taiwan, 14), R::Foothold("TWN", 6), R::Gain(E::Income, 6)]),
        focus("chn_strait_pressure", WOR, "Exercises off the Island", "target", 130, "Missiles splash into empty sea. The message is not empty. Factories on both shores hold their breath.").any(&["chn_great_power", "joint_command"]).not(&["chn_strait_trade"])
            .gives(&[R::Heat(F::Taiwan, 16), R::Gain(E::Readiness, 12), R::Toward("USA", -10), R::Toward("JPN", -8), R::Infamy(5), R::Gain(E::Income, -5)]),
        focus("chn_pearls", WOR, "Harbours on the Way", "anchor", 160, "A crane here, a pier there. On a map it looks like a necklace.").all(&["chn_1"])
            .gives(&[R::Foothold("PAK", 12), R::Foothold("LKA", 14), R::Region("southeast_asia", 4), R::Toward("IND", -5)]),
        focus("chn_silk_road", WOR, "Belts and Roads", "path", 220, "Camels once, containers now.").all(&["chn_pearls"]).needs(&[C::Year(2013)])
            .gives(&[R::Region("eurasia", 6), R::Region("africa", 4), R::Project("great_port"), R::Gain(E::Cash, -40), R::Letter("chn_unpaid", 900)]).lean(8),
        mission("chn_silk_friends", WOR, "All Roads Lead Here", "map", "Hold ten smaller states in the sphere.").all(&["chn_silk_road"])
            .needs(&[C::Sphere(10)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 6)]),
        focus("chn_korea", WOR, "Six Chairs in Beijing", "chats", 140, "Seat everyone around one table and serve duck until they talk.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Korea, 20), R::Heat(F::Korea, -10), R::Toward("PRK", 5), R::Gain(E::Prestige, 3)]).lean(4),
        focus("chn_blue_navy", ARM, "Past the First Islands", "anchor", 190, "An old hull is towed home to become a casino. It becomes something else.").all(&["force_review"]).not(&["chn_missile_wall"])
            .gives(&[R::Gain(E::Navy, 14), R::Tech("missile_ships"), R::Heat(F::SouthChinaSea, 6)]),
        focus("chn_missile_wall", ARM, "The Assassin's Mace", "rocket", 160, "Cheap things that frighten expensive things.").all(&["force_review"]).not(&["chn_blue_navy"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Tech("early_warning_radar"), R::Gain(E::Combat, 4), R::Gain(E::Procurement, 4)]),
        focus("chn_party_gun", ARM, "The Party Commands the Gun", "medal", 100, "And the gun attends the lecture.").all(&["joint_command"]).open(&[C::Unelected])
            .gives(&[R::Law(S::PoliticalArmy), R::Loyalty(8), R::Commander, R::Gain(E::Combat, -1)]),
        focus("chn_space", ARM, "Palace in Heaven", "rocket_launch", 210, "One poet, two pilots and a small flag.").any(&["chn_missile_wall", "chn_blue_navy"]).needs(&[C::Year(2008)])
            .gives(&[R::Tech("satellite_navigation"), R::Project("space_station"), R::Gain(E::Prestige, 6)]),
        focus("chn_world_class", ARM, "A World-Class Force", "shield_star", 220, "The parade is flawless. The neighbours count along.").all(&["chn_space"]).needs(&[C::Year(2020)])
            .gives(&[R::Gain(E::Combat, 5), R::Gain(E::Air, 10), R::Gain(E::Tension, 2)]),
    ],
    spirits: &[
        spirit("chn_layoffs", "Off the Payroll", "suitcase", "Thirty million workers were told that the factory was theirs. Now it is closed.", &[(E::PublicMood, -1)], End::Years(4)).opening(),
        spirit("chn_go_out", "Going Out", "package", "There is a man from Wenzhou in every harbour.", &[(E::Income, 10), (E::EnvoyEffect, 6)], End::Years(15)),
        spirit("chn_founders", "Year of the Founders", "storefront", "A former teacher sells the whole country slippers by post.", &[(E::Income, 8), (E::Research, 3)], End::Years(15)),
        spirit("chn_new_citizens", "New Townspeople", "buildings", "The spring trains are a little emptier every year.", &[(E::Production, 2), (E::PublicMood, 1)], End::Years(15)),
        spirit("chn_orderly", "Orderly Handover", "calendar", "A leader retires and grows roses. It is considered remarkable.", &[(E::PublicMood, 1), (E::InfluenceGain, 3)], End::Rule),
        spirit("chn_spring", "A Long Spring", "leaf", "Every tea house has a debating society.", &[(E::PublicMood, 2), (E::EnvoyEffect, 8)], End::While(C::Elected)),
    ],
    letters: &[
        letter("chn_unpaid", "A Harbour That Cannot Pay", "A small country's new port has three cranes, no ships and a very large loan.", &[
            ("Stretch the loan", &[R::Gain(E::Cash, -15), R::Region("south_asia", 3), R::Gain(E::Prestige, 3)]),
            ("Take the harbour on a long lease", &[R::Foothold("LKA", 12), R::Infamy(4), R::Toward("IND", -6)]),
        ]),
    ],
};
