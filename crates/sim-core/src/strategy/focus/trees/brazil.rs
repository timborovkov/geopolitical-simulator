//! Brazil. Background: a floated currency after a crisis, very unequal incomes, strong
//! farms and aircraft works, an electricity system that depends on rain, a vast forest
//! under pressure, and deep-water oil waiting to be found.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "BRA",
    motto: "A large democracy closing its social divide",
    limbs: ["Land and Energy", "Society and Inequality", "Brasilia", "The Continent", "The Armed Forces"],
    trunk: [
        local("Currency Stability", "Keep inflation low and build trust in the real after the 1999 currency crisis.", &[]),
        local("Backup Power Plants", "Build gas-fired plants to protect supply when drought limits hydropower.", &[R::Tech("combined_cycle")]),
        local("Cerrado Farming", "Expand grain production on the savannah with soil treatment and research.", &[R::Factory(Good::Grain)]),
        local("Regional Aircraft Exports", "Support sales of Brazilian regional jets to foreign airlines.", &[R::Factory(Good::Vehicles)]),
        local("Participatory Budgeting", "Let residents help decide local public spending.", &[]),
        local("Civil Service Recruitment", "Replace political patronage with open recruitment and professional staff.", &[]),
        local("School Attendance Grants", "Pay poor families a grant when their children attend school.", &[]),
        local("Diplomatic Service Expansion", "Strengthen the foreign ministry and its tradition of negotiated settlements.", &[]),
        local("South-South Cooperation", "Build political and trade ties with South Africa and India.", &[R::Toward("ZAF", 5), R::Toward("IND", 5)]),
        local("Amazon Monitoring", "Use radar and satellites to watch the forest and its airspace.", &[R::Tech("satellite_imaging")]),
        local("Civilian Defence Ministry", "Place all three armed services firmly under a civilian minister.", &[R::Legitimacy(2)]),
        local("Border Coordination", "Coordinate army, navy and air patrols along the borders with ten neighbours.", &[]),
    ],
    late: super::late::BRA,
    own: &[
        focus("bra_1", SOC, "Zero Hunger", "grains", 140, "Fund food aid and family grants to end severe hunger.").all(&["social_contract"]).not(&["bra_order"])
            .gives(&[R::Spirit("bra_family_purse"), R::Group(G::Labour, 6), R::Group(G::Farmers, 5), R::Gain(E::Cash, -20)]).lean(12),
        focus("bra_order", SOC, "Favela Police Operations", "shield", 120, "Send armed police into favelas against drug gangs, at the risk of abuses.").all(&["social_contract"]).not(&["bra_1"])
            .gives(&[R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Group(G::Civic, -7), R::Party(8), R::Unrest(3)]),
        focus("bra_hill_schools", SOC, "Favela Public Services", "first_aid", 150, "Bring clinics, transport and community policing to poor hillside districts.").any(&["bra_1", "bra_order"])
            .gives(&[R::Unrest(-7), R::Law(S::CommunityPolicing), R::Gain(E::PublicMood, 1)]),
        focus("bra_quotas", SOC, "University Quotas", "student", 140, "Reserve university places for Black, Indigenous and low-income students.").all(&["bra_1"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3), R::Group(G::Civic, 6), R::Group(G::Professionals, -3)]),
        focus("bra_land", SOC, "Land Reform", "tractor", 150, "Settle landless families on unused estates, against landowner resistance.").any(&["bra_1", "harvest_guarantee"]).not(&["bra_agribusiness"])
            .gives(&[R::Group(G::Farmers, 10), R::Unrest(-4), R::Group(G::Business, -7), R::Gain(E::FoodCapacity, 3)]),
        focus("bra_agribusiness", ECO, "Agribusiness Expansion", "tractor", 140, "Support large mechanised grain farms, despite environmental objections.").all(&["harvest_guarantee"]).not(&["bra_land"])
            .gives(&[R::Tech("precision_farming"), R::Factory(Good::Grain), R::Factory(Good::Grain), R::Group(G::Business, 6), R::Group(G::Civic, -4)]),
        focus("bra_games", SOC, "Rio Olympic Games", "trophy", 190, "Host the Games to gain prestige, at high public cost.").any(&["bra_hill_schools", "bra_2"]).needs(&[C::Year(2009)])
            .gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Cash, -45), R::World(3), R::Letter("bra_bus_fare", 400)]).lean(4),
        focus("bra_3", ECO, "Offshore Oil Fields", "lightning", 200, "Drill deep beneath the seabed off the Atlantic coast.").all(&["energy_security"])
            .gives(&[R::Tech("horizontal_drilling"), R::Tech("deepwater_fields"), R::Factory(Good::Oil), R::Factory(Good::Oil)]).lean(8),
        focus("bra_ethanol", ECO, "Ethanol Fuel", "gas_pump", 140, "Expand sugar-cane fuel for cars and support the chemical industry.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 5), R::Law(S::CleanAir), R::Factory(Good::Chemicals)]).lean(5),
        focus("bra_champions", ECO, "Development Bank Loans", "bank", 140, "Offer cheap credit to large steel and machinery firms, creating risks of favouritism.").all(&["growth_compact"]).not(&["bra_open_shop"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Letter("bra_carwash", 1800)]),
        focus("bra_open_shop", ECO, "Privatisation and Open Trade", "storefront", 140, "Sell state companies and lower trade barriers, over union objections.").all(&["growth_compact"]).not(&["bra_champions"])
            .gives(&[R::Law(S::OpenTrade), R::Gain(E::Income, 12), R::Group(G::Labour, -7), R::Group(G::Business, 6)]),
        focus("bra_salt_fund", ECO, "Oil Education Fund", "vault", 170, "Save offshore oil income for schools and research.").all(&["bra_3"]).needs(&[C::Year(2010)])
            .gives(&[R::Spirit("bra_salt"), R::Gain(E::Research, 3)]),
        mission("bra_breadbasket", ECO, "Grain and Oil Exports", "package", "Sell more grain and oil than you buy.").any(&["bra_agribusiness", "bra_land", "bra_3"])
            .needs(&[C::Exports(Good::Grain), C::Exports(Good::Oil)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 4)]),
        focus("bra_forest", ECO, "Amazon Protection", "tree", 160, "Enforce limits on clearing with satellites and rangers, over farmers' objections.").all(&["listening_posts"]).not(&["bra_frontier"])
            .gives(&[R::Law(S::CleanAir), R::World(5), R::Gain(E::Prestige, 6), R::Group(G::Farmers, -5), R::Spirit("bra_green_giant")]).lean(5),
        focus("bra_frontier", ECO, "Amazon Roads and Mining", "truck", 140, "Open the forest to roads and mines, raising income and deforestation.").all(&["listening_posts"]).not(&["bra_forest"])
            .gives(&[R::Law(S::ExtractFirst), R::Factory(Good::Metals), R::Gain(E::Income, 8), R::World(-5), R::Group(G::Civic, -7)]),
        focus("bra_coalition", STA, "Coalition Bargaining", "handshake", 100, "Trade ministries for votes in Congress, at a cost in public trust.").all(&["open_government"]).not(&["bra_clean_hands"]).open(&[C::Elected])
            .gives(&[R::Gain(E::LegislativeSupport, 10), R::Legitimacy(-5), R::Wing(Wing::OldGuard, 6)]),
        focus("bra_clean_hands", STA, "Anti-Corruption Drive", "scales", 150, "Give prosecutors greater independence, even against allies in Congress.").all(&["open_government"]).not(&["bra_coalition"]).open(&[C::Elected])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(9), R::Gain(E::LegislativeSupport, -8), R::Group(G::Business, -4)]),
        focus("bra_fewer_parties", STA, "Party Threshold", "list", 160, "Set a minimum vote for seats in Congress to reduce the number of parties.").any(&["bra_coalition", "bra_clean_hands"]).open(&[C::Elected]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::OpenBallot), R::Gain(E::Administration, 4), R::Legitimacy(3)]),
        focus("bra_barracks", STA, "Military Rule", "siren", 60, "Return the armed forces to power, against the memory of the last dictatorship.").open(&[C::Unelected])
            .gives(&[R::Spirit("bra_leaden"), R::World(-5), R::Group(G::Security, 8)]),
        focus("bra_direct_now", STA, "Return to Direct Elections", "megaphone", 90, "End military rule and hold a direct presidential election.").open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Gain(E::Approval, 8), R::World(5)]).lean(18),
        focus("bra_2", WOR, "South American Leadership", "flag", 150, "Build a common regional policy with Argentina and other neighbours.").all(&["foreign_service"]).not(&["bra_northern_star"])
            .gives(&[R::Region("latin_america", 7), R::Foothold("ARG", 10), R::Gain(E::InfluenceGain, 4)]).lean(12),
        focus("bra_northern_star", WOR, "Partnership with Washington", "star", 130, "Deepen trade and investment with the United States, at some regional cost.").all(&["foreign_service"]).not(&["bra_2"])
            .gives(&[R::Toward("USA", 12), R::Treaty("USA", D::Trade, D::Investment), R::Region("latin_america", -2)]),
        mission("bra_common_house", WOR, "South American Union", "house", "Hold four Latin American states in the sphere.").all(&["bra_2"])
            .needs(&[C::Region("latin_america", 4)]).gives(&[R::Gain(E::Income, 7), R::Heat(F::Andes, -12), R::Gain(E::Prestige, 5)]),
        focus("bra_andes_table", WOR, "Colombian Peace Talks", "chats", 140, "Host talks to reduce the armed conflict in Colombia.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Andes, 20), R::Heat(F::Andes, -10), R::Gain(E::Prestige, 3)]).lean(5),
        focus("bra_council_seat", WOR, "Security Council Seat Bid", "bank", 170, "Campaign with Germany, Japan and India for permanent seats on the Council.").any(&["bra_2", "bra_northern_star"]).needs(&[C::Prestige(35)])
            .gives(&[R::Gain(E::InfluenceGain, 5), R::Toward("DEU", 6), R::Toward("JPN", 6), R::Toward("IND", 6)]),
        focus("bra_five_letters", WOR, "Emerging Economies Group", "globe", 180, "Offer trade agreements to China, India, South Africa and Russia.").all(&["bra_council_seat"]).needs(&[C::Year(2009)])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade), R::Offer("ZAF", Pact::Trade), R::Offer("RUS", Pact::Trade)]),
        focus("bra_portuguese", WOR, "Portuguese-Speaking Partners", "book", 120, "Build closer ties with Angola and Mozambique through language and trade.").all(&["summit_circuit"])
            .gives(&[R::Foothold("AGO", 14), R::Foothold("MOZ", 14), R::Region("africa", 2)]),
        focus("bra_blue_amazon", ARM, "Atlantic Naval Expansion", "waves", 180, "Build ships to protect coastal waters and offshore resources.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 12), R::Tech("missile_ships"), R::Factory(Good::Arms)]),
        focus("bra_peacekeepers", ARM, "Haiti Peacekeeping Mission", "peace", 130, "Send troops and aid to help stabilise Haiti.").all(&["force_review"]).not(&["bra_hard_border"])
            .gives(&[R::Foothold("HTI", 16), R::Gain(E::Prestige, 5), R::Gain(E::EnvoyEffect, 6)]).lean(8),
        focus("bra_hard_border", ARM, "Jungle Border Command", "barricade", 130, "Expand surveillance and troops along the remote northern and western borders.").all(&["force_review"]).not(&["bra_peacekeepers"])
            .gives(&[R::Gain(E::Army, 7), R::Service(B::Analysis, 8), R::Doctrine(Doctrine::Depth)]),
        focus("bra_fighter", ARM, "National Fighter Programme", "airplane", 200, "Build modern fighter aircraft with domestic industry.").any(&["bra_blue_amazon", "bra_hard_border", "bra_peacekeepers"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::Air, 12), R::Factory(Good::Arms), R::Commander]),
    ],
    spirits: &[
        spirit("bra_gap", "Severe Inequality", "scales", "A wide gap in income, housing and public services weakens confidence.", &[(E::PublicMood, -1)], End::Years(6)).opening(),
        spirit("bra_family_purse", "Family Grants", "hand_coins", "Regular payments support poor households and local trade.", &[(E::PublicMood, 1), (E::Income, 5)], End::Years(15)),
        spirit("bra_salt", "Offshore Oil Income", "drop", "Oil exports bring new revenue to the federal and state budgets.", &[(E::Income, 12)], End::While(C::Exports(Good::Oil))),
        spirit("bra_green_giant", "Forest Protection Leadership", "tree", "Lower deforestation strengthens Brazil's position in climate diplomacy.", &[(E::EnvoyEffect, 8), (E::InfluenceGain, 4)], End::Years(15)),
        spirit("bra_leaden", "Military Repression", "lock", "Censorship and arbitrary arrests suppress opposition.", &[(E::Covert, 10), (E::PublicMood, -2)], End::Rule),
    ],
    letters: &[
        letter("bra_bus_fare", "Transport Fare Protests", "A bus fare increase has led to mass protests over public services and spending.", &[
            ("Withdraw the increase", &[R::Unrest(-4), R::Gain(E::Cash, -15), R::Gain(E::Prestige, -2)]),
            ("Clear the streets", &[R::Unrest(8), R::Gain(E::Approval, -5), R::Group(G::Security, 4)]),
        ]),
        letter("bra_carwash", "State Oil Company Inquiry", "A money-laundering case has uncovered bribery at the state oil company and among politicians.", &[
            ("Let the courts continue", &[R::Legitimacy(8), R::Party(-20), R::Group(G::Business, -5)]),
            ("Remove the prosecutor", &[R::Legitimacy(-9), R::Unrest(7), R::Gain(E::LegislativeSupport, 5)]),
        ]),
    ],
};
