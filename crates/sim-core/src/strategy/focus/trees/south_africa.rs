//! South Africa. Background: six years after its first free election, with mines and heavy
//! industry, very high unemployment and inequality, a fast-growing epidemic, cheap coal
//! power without new plants, and great moral standing on its continent.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "ZAF",
    motto: "Eleven languages, one very long queue",
    limbs: ["Mines and Markets", "Homes and Health", "The New Republic", "The Continent", "The Defence Force"],
    trunk: [
        local("Growth, Jobs, Redistribution", "Three words. The unions object to the order.", &[]),
        local("Keep the Lights On", "The engineers wrote a warning in 1998. It is still in the tray.", &[]),
        local("Land and Bread", "The best farms have the longest memories.", &[R::Group(G::Farmers, 4)]),
        local("Cars from the Cape", "Steering wheel on the right, order book in the north.", &[R::Factory(Good::Vehicles)]),
        local("The Open Court", "A former prison is now the highest court. The stairs were kept.", &[R::Legitimacy(3)]),
        local("One Service for Everyone", "Ten administrations, some of them invented, become one.", &[]),
        local("A Million Houses", "Four rooms, one tap, a front door with a key.", &[]),
        local("From Outcast to Host", "Everybody visits. Some of them used to be on the other list.", &[]),
        local("The Continent Convenes", "Fifty leaders, one new union, no agreement on the anthem.", &[R::Region("africa", 3)]),
        local("The Old Files", "Half were burned. Read the other half.", &[]),
        local("Yesterday's Enemies, One Mess", "Seven armies, some of which fought each other, share breakfast.", &[]),
        local("Patrols off the Cape", "Two oceans meet here. So do smugglers.", &[]),
    ],
    late: super::late::ZAF,
    own: &[
        focus("zaf_1", ECO, "Rainbow Economy", "users", 140, "Share the boardroom before somebody else shares it out.").all(&["growth_compact"])
            .gives(&[R::Spirit("zaf_shares"), R::Group(G::Business, -3), R::Group(G::Professionals, 5), R::Party(6)]).lean(10),
        focus("zaf_open", ECO, "Investors Welcome", "trend_up", 140, "Lower tariffs, firm currency, crossed fingers.").all(&["zaf_1"]).not(&["zaf_developmental"])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 12), R::Group(G::Labour, -8), R::Group(G::Business, 7)]),
        focus("zaf_developmental", ECO, "The Developmental State", "factory", 150, "Steel, rail, power and a minister with a clipboard.").all(&["zaf_1"]).not(&["zaf_open"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Group(G::Labour, 6), R::Letter("zaf_brothers", 1800)]),
        focus("zaf_beneficiate", ECO, "Rings, Not Rocks", "seal", 140, "The gold leaves as bars and comes back as watches. Stop the bars.").any(&["zaf_open", "zaf_developmental"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Metals), R::Tech("advanced_alloys")]),
        focus("zaf_big_coal", ECO, "Two Giant Boilers", "factory", 190, "The biggest coal stations on earth, somewhat behind the biggest schedule.").all(&["energy_security"]).not(&["zaf_sun_plan"])
            .gives(&[R::Gain(E::EnergyCapacity, 10), R::Factory(Good::Coal), R::Gain(E::Cash, -35), R::Group(G::Labour, 4)]),
        focus("zaf_sun_plan", ECO, "Mirrors in the Karoo", "leaf", 170, "Sheep graze between the panels and approve of the shade.").all(&["energy_security"]).not(&["zaf_big_coal"])
            .gives(&[R::Tech("cheap_solar"), R::Law(S::GreenTransition), R::Gain(E::EnergyCapacity, 5), R::Group(G::Labour, -4)]),
        focus("zaf_load_shedding", ECO, "Stage Six", "lightning", 180, "Candles, traffic police, generators. Fix it for good.").any(&["zaf_big_coal", "zaf_sun_plan"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::EnergyCapacity, 7), R::Project("power_spine"), R::Gain(E::PublicMood, 1)]),
        focus("zaf_gateway", ECO, "Gateway to the Continent", "package", 170, "Every shop from Lusaka to Lagos has the same yellow bag.").any(&["zaf_beneficiate", "export_offensive"])
            .gives(&[R::Region("africa", 4), R::Factory(Good::Services), R::Gain(E::Income, 6)]).lean(5),
        mission("zaf_metal_house", ECO, "The Metal House", "stack", "Sell more metals and coal than you buy, with an industry level of twenty.").all(&["zaf_beneficiate"])
            .needs(&[C::Exports(Good::Metals), C::Industry(Good::Metals, 20)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]),
        focus("zaf_treat", SOC, "Treat the People", "pill", 130, "The courts, the nurses and the grandmothers all say the same thing.").all(&["social_contract"]).not(&["zaf_denial"])
            .gives(&[R::EndSpirit("zaf_epidemic"), R::Tech("universal_vaccination"), R::Gain(E::Cash, -30), R::Gain(E::PublicMood, 1), R::Gain(E::Prestige, 4)]).lean(12),
        focus("zaf_denial", SOC, "Beetroot and Doubt", "question", 80, "The minister recommends vegetables. The cemeteries open on Sundays.").all(&["social_contract"]).not(&["zaf_treat"])
            .gives(&[R::Gain(E::Income, 5), R::Gain(E::Approval, -6), R::Unrest(8), R::Group(G::Professionals, -9), R::Letter("zaf_court_order", 300)]).lean(-20),
        focus("zaf_grants", SOC, "The Social Grant", "hand_heart", 120, "A small sum on the first of the month keeps whole villages alive.").any(&["zaf_treat", "zaf_1"])
            .gives(&[R::Law(S::SocialInsurance), R::Gain(E::PublicMood, 1), R::Unrest(-4), R::Gain(E::Income, -5)]),
        focus("zaf_land_talk", SOC, "Willing Buyer, Willing Seller", "handshake", 150, "Slow, legal, and everybody is still speaking.").all(&["harvest_guarantee"]).not(&["zaf_land_now"])
            .gives(&[R::Group(G::Farmers, 5), R::Unrest(-3), R::Gain(E::Cash, -15), R::Legitimacy(4)]).lean(6),
        focus("zaf_land_now", SOC, "The Land, Now", "tractor", 130, "The crowd sings, the banks telephone, the harvest waits.").all(&["harvest_guarantee"]).not(&["zaf_land_talk"])
            .gives(&[R::Party(14), R::Gain(E::FoodCapacity, -4), R::Group(G::Business, -10), R::Group(G::Labour, 7), R::Toward("GBR", -8)]).lean(-6),
        focus("zaf_maths", SOC, "Doors of Learning", "student", 160, "Forty children, one textbook, one excellent teacher.").any(&["zaf_grants", "zaf_treat"])
            .gives(&[R::Law(S::NationalSchools), R::Gain(E::Research, 3), R::Tech("open_universities")]),
        focus("zaf_cup", SOC, "The Loudest World Cup", "trophy", 170, "Plastic trumpets. A month of them.").any(&["zaf_maths", "zaf_gateway"]).needs(&[C::Year(2006)])
            .gives(&[R::Gain(E::Prestige, 8), R::World(4), R::Gain(E::Cash, -30), R::Gain(E::PublicMood, 1)]),
        focus("zaf_truth", STA, "Truth, Then Reconciliation", "scroll", 110, "Confess in public, and go home. It is a hard bargain for both sides.").all(&["open_government"])
            .gives(&[R::Legitimacy(6), R::Unrest(-5), R::Gain(E::Prestige, 4)]).lean(8),
        focus("zaf_broad_church", STA, "The Broad Church", "users_three", 110, "Communists, chiefs and bankers sing the same hymn, in parts.").all(&["zaf_truth"]).not(&["zaf_open_contest"])
            .gives(&[R::Party(12), R::Wing(Wing::OldGuard, 5), R::Gain(E::LegislativeSupport, 6), R::Legitimacy(-3)]),
        focus("zaf_open_contest", STA, "A Party That Can Lose", "scales", 140, "The real test of a liberation movement comes on election night.").all(&["zaf_truth"]).not(&["zaf_broad_church"]).open(&[C::Elected])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(8), R::Party(-8), R::Group(G::Civic, 8)]),
        focus("zaf_state_repair", STA, "Repair the State", "wrench", 180, "A commission hears four hundred witnesses. Some even attend.").any(&["zaf_broad_church", "zaf_open_contest"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Administration, 7), R::Gain(E::Income, 7), R::Legitimacy(5)]),
        focus("zaf_curfew", STA, "The Old Curfew, New Uniforms", "siren", 60, "People know what this is. They have a word for it.").open(&[C::Unelected])
            .gives(&[R::Spirit("zaf_shadow"), R::World(-8), R::Unrest(5), R::Group(G::Security, 7)]).lean(-10),
        focus("zaf_long_queue", STA, "The Long Queue Again", "users", 90, "They waited in line once before, for a day and for three hundred years.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 9), R::World(7), R::Gain(E::Prestige, 4)]).lean(20),
        focus("zaf_2", WOR, "African Renaissance", "globe", 150, "The century is new. The speech is excellent. Now the roads.").all(&["foreign_service"])
            .gives(&[R::Region("africa", 6), R::Gain(E::InfluenceGain, 4), R::Gain(E::Prestige, 3)]).lean(12),
        focus("zaf_quiet", WOR, "Quiet Diplomacy", "ear", 110, "Say it softly to the neighbour, and never in the newspaper.").all(&["zaf_2"]).not(&["zaf_loud"])
            .gives(&[R::Foothold("ZWE", 14), R::Toward("GBR", -6), R::Region("africa", 2), R::Group(G::Civic, -4)]),
        focus("zaf_loud", WOR, "The Moral Voice", "megaphone", 110, "Others spoke up for us once.").all(&["zaf_2"]).not(&["zaf_quiet"])
            .gives(&[R::Foothold("ZWE", -8), R::Toward("GBR", 8), R::Toward("USA", 6), R::Gain(E::Prestige, 6), R::Group(G::Civic, 7)]),
        focus("zaf_3", WOR, "Peacemaker's Mandate", "handshake", 150, "Lock the generals in a safari lodge until they sign.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::GreatLakes, 22), R::Heat(F::GreatLakes, -12), R::Foothold("BDI", 12), R::Foothold("COD", 10)]).lean(10),
        mission("zaf_quiet_lakes", WOR, "Silence on the Lakes", "dove", "See the war of the Great Lakes cool below thirty, or settled.").all(&["zaf_3"])
            .needs(&[C::Quiet(F::GreatLakes, 30)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::EnvoyEffect, 8), R::Region("africa", 3)]),
        mission("zaf_union", WOR, "First Among Fifty", "map", "Hold eight African states in the sphere.").all(&["zaf_2"])
            .needs(&[C::Region("africa", 8)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 5), R::Factory(Good::Services)]),
        focus("zaf_fifth_letter", WOR, "The Extra Letter", "plus", 160, "The club adds a seat, and a capital letter to its name.").any(&["zaf_quiet", "zaf_loud"]).needs(&[C::Year(2010)])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade), R::Offer("BRA", Pact::Trade), R::Gain(E::Influence, 20)]),
        focus("zaf_no_bomb", ARM, "The Country That Gave It Up", "peace", 100, "It built the bomb, took it apart and kept the diagram as a warning.").all(&["force_review"])
            .gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Tension, -2), R::Gain(E::EnvoyEffect, 5), R::Talks(F::Korea, 4)]).lean(8),
        focus("zaf_corvettes", ARM, "The Arms Deal", "anchor", 150, "Four ships, three submarines, one shoebox of receipts.").all(&["force_review"]).not(&["zaf_ploughshares"])
            .gives(&[R::Gain(E::Navy, 14), R::Gain(E::Air, 8), R::Legitimacy(-6), R::Toward("DEU", 5)]),
        focus("zaf_ploughshares", ARM, "Ploughshares First", "plant", 100, "The enemy is poverty, and it has no navy.").all(&["force_review"]).not(&["zaf_corvettes"])
            .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::PublicMood, 1), R::Group(G::Security, -6)]),
        focus("zaf_standby", ARM, "The Standby Brigade", "shield", 180, "African peace, African soldiers, borrowed aeroplanes.").all(&["joint_command"]).needs(&[C::Year(2005)])
            .gives(&[R::Gain(E::Army, 9), R::Commander, R::Region("africa", 3), R::Doctrine(Doctrine::Manoeuvre)]),
    ],
    spirits: &[
        spirit("zaf_epidemic", "The Silent Funerals", "heart", "Teachers are dying faster than they can be trained.", &[(E::PublicMood, -1), (E::Income, -6)], End::Open).opening(),
        spirit("zaf_shares", "A Share for Everyone", "chart_line_up", "Some got a share. Some got a very large share.", &[(E::Income, 6), (E::PublicMood, 1)], End::Years(10)),
        spirit("zaf_shadow", "The Old Shadow", "lock", "Grandparents teach the children which streets to avoid.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -5)], End::Rule),
    ],
    letters: &[
        letter("zaf_court_order", "The Court Orders Medicine", "The highest court tells the government to hand out the pills.", &[
            ("Obey", &[R::EndSpirit("zaf_epidemic"), R::Legitimacy(6), R::Gain(E::Cash, -30)]),
            ("Appeal and delay", &[R::Legitimacy(-10), R::Unrest(8), R::Gain(E::Prestige, -5)]),
        ]),
        letter("zaf_brothers", "The Wedding Guests", "A family of businessmen lands its private jet at an air force base, for a wedding. They also choose ministers, it is said.", &[
            ("Open an inquiry", &[R::Legitimacy(6), R::Party(-14), R::Wing(Wing::Reform, 6)]),
            ("Send flowers", &[R::Legitimacy(-9), R::Gain(E::Administration, -4), R::Gain(E::Income, -5)]),
        ]),
    ],
};
