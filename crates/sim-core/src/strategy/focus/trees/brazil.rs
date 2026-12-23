//! Brazil. Background: a floated currency after a crisis, very unequal incomes, strong
//! farms and aircraft works, an electricity system that depends on rain, a vast forest
//! under pressure, and deep-water oil waiting to be found.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "BRA",
    motto: "The country of the future, now with a date",
    limbs: ["Land and Deep Water", "The Big House and the Hill", "Brasilia", "The Continent", "The Armed Forces"],
    trunk: [
        local("The Currency Holds", "People still count in the old money. Slowly they stop.", &[]),
        local("When the Rain Stops", "No rain, no river, no light. Build something that is not a dam.", &[R::Tech("combined_cycle")]),
        local("The Savannah Blooms", "Lime, science and a horizon full of soy.", &[R::Factory(Good::Grain)]),
        local("Jets from the Interior", "A small town builds aeroplanes for the whole world.", &[R::Factory(Good::Vehicles)]),
        local("The Glass Budget", "Citizens vote on paving their own street.", &[]),
        local("Fewer Colonels, More Clerks", "The old families keep the portraits and lose the payroll.", &[]),
        local("The School Purse", "Money for the mother if the child is in class.", &[]),
        local("The Pink Palace of Diplomats", "They have not lost a border dispute in a century.", &[]),
        local("South-South", "Three oceans, one buffet.", &[R::Toward("ZAF", 5), R::Toward("IND", 5)]),
        local("Eyes on the Canopy", "Radar over a forest the size of a continent.", &[R::Tech("satellite_imaging")]),
        local("A Ministry for Three Barracks", "For the first time the generals report to someone in a cardigan.", &[R::Legitimacy(2)]),
        local("The Long Border", "Ten neighbours, no quarrels, a great many rivers.", &[]),
    ],
    late: super::late::BRA,
    own: &[
        focus("bra_1", SOC, "Zero Hunger", "grains", 140, "Three meals a day. It is not a slogan, it is arithmetic.").all(&["social_contract"]).not(&["bra_order"])
            .gives(&[R::Spirit("bra_family_purse"), R::Group(G::Labour, 6), R::Group(G::Farmers, 5), R::Gain(E::Cash, -20)]).lean(12),
        focus("bra_order", SOC, "Order on the Hill", "shield", 120, "Armoured cars go up the hill at dawn. Mothers count heads at noon.").all(&["social_contract"]).not(&["bra_1"])
            .gives(&[R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Group(G::Civic, -7), R::Party(8), R::Unrest(3)]),
        focus("bra_hill_schools", SOC, "Cable Cars to the Clinic", "first_aid", 150, "Paint, lamps, a library, and policemen who know names.").any(&["bra_1", "bra_order"])
            .gives(&[R::Unrest(-7), R::Law(S::CommunityPolicing), R::Gain(E::PublicMood, 1)]),
        focus("bra_quotas", SOC, "Whose University?", "student", 140, "Half the country is black. Count the lecture hall.").all(&["bra_1"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3), R::Group(G::Civic, 6), R::Group(G::Professionals, -3)]),
        focus("bra_land", SOC, "Land for Those Who Work It", "tractor", 150, "Black plastic tents line the road beside an empty estate.").any(&["bra_1", "harvest_guarantee"]).not(&["bra_agribusiness"])
            .gives(&[R::Group(G::Farmers, 10), R::Unrest(-4), R::Group(G::Business, -7), R::Gain(E::FoodCapacity, 3)]),
        focus("bra_agribusiness", ECO, "The Agribusiness Belt", "tractor", 140, "One field, one pilot, one very straight line.").all(&["harvest_guarantee"]).not(&["bra_land"])
            .gives(&[R::Tech("precision_farming"), R::Factory(Good::Grain), R::Factory(Good::Grain), R::Group(G::Business, 6), R::Group(G::Civic, -4)]),
        focus("bra_games", SOC, "The Games Come to Rio", "trophy", 190, "New stadiums, new trams, and a bill that arrives after the fireworks.").any(&["bra_hill_schools", "bra_2"]).needs(&[C::Year(2009)])
            .gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Cash, -45), R::World(3), R::Letter("bra_bus_fare", 400)]).lean(4),
        focus("bra_3", ECO, "Deep Water", "lightning", 200, "Two kilometres of sea, two of salt, and then a very quiet cheer.").all(&["energy_security"])
            .gives(&[R::Tech("horizontal_drilling"), R::Tech("deepwater_fields"), R::Factory(Good::Oil), R::Factory(Good::Oil)]).lean(8),
        focus("bra_ethanol", ECO, "Sugar in the Tank", "gas_pump", 140, "The car smells faintly of rum.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 5), R::Law(S::CleanAir), R::Factory(Good::Chemicals)]).lean(5),
        focus("bra_champions", ECO, "The Development Bank", "bank", 140, "Cheap loans for large friends.").all(&["growth_compact"]).not(&["bra_open_shop"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Letter("bra_carwash", 1800)]),
        focus("bra_open_shop", ECO, "Open the Shop", "storefront", 140, "Sell the state's telephones, mines and other surprises.").all(&["growth_compact"]).not(&["bra_champions"])
            .gives(&[R::Law(S::OpenTrade), R::Gain(E::Income, 12), R::Group(G::Labour, -7), R::Group(G::Business, 6)]),
        focus("bra_salt_fund", ECO, "Oil for the Classroom", "vault", 170, "Spend it once on salaries, or for ever on schools.").all(&["bra_3"]).needs(&[C::Year(2010)])
            .gives(&[R::Spirit("bra_salt"), R::Gain(E::Research, 3)]),
        mission("bra_breadbasket", ECO, "The World's Pantry", "package", "Sell more grain and oil than you buy.").any(&["bra_agribusiness", "bra_land", "bra_3"])
            .needs(&[C::Exports(Good::Grain), C::Exports(Good::Oil)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 4)]),
        focus("bra_forest", ECO, "The Standing Forest", "tree", 160, "A tree is worth more upright. Prove it, with satellites and salaries.").all(&["listening_posts"]).not(&["bra_frontier"])
            .gives(&[R::Law(S::CleanAir), R::World(5), R::Gain(E::Prestige, 6), R::Group(G::Farmers, -5), R::Spirit("bra_green_giant")]).lean(5),
        focus("bra_frontier", ECO, "Roads into the Green", "truck", 140, "First the road, then the saw, then the cattle. Smoke is visible from space.").all(&["listening_posts"]).not(&["bra_forest"])
            .gives(&[R::Law(S::ExtractFirst), R::Factory(Good::Metals), R::Gain(E::Income, 8), R::World(-5), R::Group(G::Civic, -7)]),
        focus("bra_coalition", STA, "The Price of a Majority", "handshake", 100, "Thirty parties. Each would like a ministry, preferably one with roads.").all(&["open_government"]).not(&["bra_clean_hands"]).open(&[C::Elected])
            .gives(&[R::Gain(E::LegislativeSupport, 10), R::Legitimacy(-5), R::Wing(Wing::OldGuard, 6)]),
        focus("bra_clean_hands", STA, "Clean Hands", "scales", 150, "Independent prosecutors, plea deals, and very early mornings.").all(&["open_government"]).not(&["bra_coalition"]).open(&[C::Elected])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(9), R::Gain(E::LegislativeSupport, -8), R::Group(G::Business, -4)]),
        focus("bra_fewer_parties", STA, "Five Parties Are Enough", "list", 160, "A threshold. Twenty-five leaders discover a principle against it.").any(&["bra_coalition", "bra_clean_hands"]).open(&[C::Elected]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::OpenBallot), R::Gain(E::Administration, 4), R::Legitimacy(3)]),
        focus("bra_barracks", STA, "The Barracks Decide Again", "siren", 60, "The older people recognise the music on the radio.").open(&[C::Unelected])
            .gives(&[R::Spirit("bra_leaden"), R::World(-5), R::Group(G::Security, 8)]),
        focus("bra_direct_now", STA, "Elections Now!", "megaphone", 90, "Yellow shirts, drums, a million voices in one avenue.").open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Gain(E::Approval, 8), R::World(5)]).lean(18),
        focus("bra_2", WOR, "Leader of the Continent", "flag", 150, "Half its land, half its people, and for once a plan.").all(&["foreign_service"]).not(&["bra_northern_star"])
            .gives(&[R::Region("latin_america", 7), R::Foothold("ARG", 10), R::Gain(E::InfluenceGain, 4)]).lean(12),
        focus("bra_northern_star", WOR, "The Northern Star", "star", 130, "One big market, one big partner, one big gamble.").all(&["foreign_service"]).not(&["bra_2"])
            .gives(&[R::Toward("USA", 12), R::Treaty("USA", D::Trade, D::Investment), R::Region("latin_america", -2)]),
        mission("bra_common_house", WOR, "The Common House of the South", "house", "Hold four Latin American states in the sphere.").all(&["bra_2"])
            .needs(&[C::Region("latin_america", 4)]).gives(&[R::Gain(E::Income, 7), R::Heat(F::Andes, -12), R::Gain(E::Prestige, 5)]),
        focus("bra_andes_table", WOR, "Coffee for the Colombians", "chats", 140, "Fifty years of jungle war, and a long quiet table.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Andes, 20), R::Heat(F::Andes, -10), R::Gain(E::Prestige, 3)]).lean(5),
        focus("bra_council_seat", WOR, "A Chair in New York", "bank", 170, "The world has changed since 1945. The furniture has not.").any(&["bra_2", "bra_northern_star"]).needs(&[C::Prestige(35)])
            .gives(&[R::Gain(E::InfluenceGain, 5), R::Toward("DEU", 6), R::Toward("JPN", 6), R::Toward("IND", 6)]),
        focus("bra_five_letters", WOR, "Five Letters", "globe", 180, "A banker invented the group for a brochure. The members liked it.").all(&["bra_council_seat"]).needs(&[C::Year(2009)])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade), R::Offer("ZAF", Pact::Trade), R::Offer("RUS", Pact::Trade)]),
        focus("bra_portuguese", WOR, "One Language, Two Shores", "book", 120, "Luanda, Maputo, Salvador: the same songs, different beaches.").all(&["summit_circuit"])
            .gives(&[R::Foothold("AGO", 14), R::Foothold("MOZ", 14), R::Region("africa", 2)]),
        focus("bra_blue_amazon", ARM, "The Blue Amazon", "waves", 180, "As large as the green one, with worse mobile reception.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 12), R::Tech("missile_ships"), R::Factory(Good::Arms)]),
        focus("bra_peacekeepers", ARM, "Boots and Footballs", "peace", 130, "The national team plays a friendly in a broken city. The ticket price is one rifle.").all(&["force_review"]).not(&["bra_hard_border"])
            .gives(&[R::Foothold("HTI", 16), R::Gain(E::Prestige, 5), R::Gain(E::EnvoyEffect, 6)]).lean(8),
        focus("bra_hard_border", ARM, "Seal the Jungle Border", "barricade", 130, "Fifteen thousand kilometres. Begin at one end.").all(&["force_review"]).not(&["bra_peacekeepers"])
            .gives(&[R::Gain(E::Army, 7), R::Service(B::Analysis, 8), R::Doctrine(Doctrine::Depth)]),
        focus("bra_fighter", ARM, "Our Own Wings", "airplane", 200, "Ten years choosing a fighter, two years flying it.").any(&["bra_blue_amazon", "bra_hard_border", "bra_peacekeepers"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::Air, 12), R::Factory(Good::Arms), R::Commander]),
    ],
    spirits: &[
        spirit("bra_gap", "The Widest Gap", "scales", "A helicopter lands on the bank. Below, a child sells chewing gum.", &[(E::PublicMood, -1)], End::Years(6)).opening(),
        spirit("bra_family_purse", "The Family Purse", "hand_coins", "A yellow card in the kitchen drawer.", &[(E::PublicMood, 1), (E::Income, 5)], End::Years(15)),
        spirit("bra_salt", "Beneath the Salt", "drop", "Every state wants the royalties. All of them.", &[(E::Income, 12)], End::While(C::Exports(Good::Oil))),
        spirit("bra_green_giant", "Guardian of the Forest", "tree", "Foreign ministers arrive in new hiking boots.", &[(E::EnvoyEffect, 8), (E::InfluenceGain, 4)], End::Years(15)),
        spirit("bra_leaden", "Years of Lead", "lock", "The papers print recipes where the news was.", &[(E::Covert, 10), (E::PublicMood, -2)], End::Rule),
    ],
    letters: &[
        letter("bra_bus_fare", "Twenty Cents", "The bus fare goes up by twenty cents. A million people are in the street, and it is not about twenty cents.", &[
            ("Take back the increase", &[R::Unrest(-4), R::Gain(E::Cash, -15), R::Gain(E::Prestige, -2)]),
            ("Clear the avenues", &[R::Unrest(8), R::Gain(E::Approval, -5), R::Group(G::Security, 4)]),
        ]),
        letter("bra_carwash", "It Began at a Petrol Station", "A small money-laundering case leads to the state oil company, and then to everybody.", &[
            ("Let the judges work", &[R::Legitimacy(8), R::Party(-20), R::Group(G::Business, -5)]),
            ("Move the prosecutor", &[R::Legitimacy(-9), R::Unrest(7), R::Gain(E::LegislativeSupport, 5)]),
        ]),
    ],
};
