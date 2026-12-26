//! Vietnam. Background: fourteen years of reform under one party, a company law that
//! takes effect on the first day of the campaign, a trade agreement with the United
//! States drafted but unsigned, a border treaty with China signed two days before,
//! disputed islands, weak state firms, and rural protests of 1997 still remembered.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "VNM",
    motto: "One party, two economies and many neighbours",
    limbs: ["Doi Moi", "Villages and Schools", "Party and Assembly", "Friends with All", "The People's Army"],
    trunk: [
        local("Hanoi Budget Discipline", "Limit credit to state firms so that prices stay stable.", &[]),
        local("North-South Power Line", "Strengthen the line that joins northern dams and southern factories.", &[]),
        local("Mekong Rice Surplus", "Improve mills and storage in one of the largest rice exporters.", &[R::Factory(Good::Grain)]),
        local("Coffee, Shrimp and Shoes", "Help exporters to meet the standards of rich markets.", &[]),
        local("Village Accounts on Display", "Communes must show villagers how fees and land are used.", &[R::Unrest(-3)]),
        local("One Door for Permits", "One office handles papers that once needed ten stamps.", &[]),
        local("Hunger and Poverty Programme", "Send credit, seed and teachers to the poorest communes.", &[]),
        local("Embassies After Isolation", "Open missions in countries that had no relations with Hanoi before 1990.", &[]),
        local("Hanoi Hosts the Region", "Use membership of Asean to host ministers and donors.", &[R::Region("southeast_asia", 2)]),
        local("Coastal Listening Stations", "Follow ships near the islands from stations on the coast.", &[]),
        local("Fewer Army Businesses", "Return soldiers from company work to training.", &[]),
        local("People's War Doctrine Revised", "Combine militia, army and navy in one plan of defence.", &[]),
    ],
    late: LATE,
    own: &[
        focus("vnm_3", ECO, "The Enterprise Law", "briefcase", 140, "Let citizens register a company without asking an official for permission.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("vnm_permits"), R::Gain(E::Income, 6), R::Group(G::Business, 6), R::Group(G::CivilService, -3)]).lean(14),
        focus("vnm_private", ECO, "Private Firms First", "storefront", 160, "Sell small state firms and lend to private ones on equal terms.").all(&["vnm_3"]).not(&["vnm_state"])
            .gives(&[R::Law(S::SocialMarket), R::Factory(Good::Consumer), R::Gain(E::Income, 6), R::Loyalty(-5), R::Group(G::Labour, -4)]).lean(2),
        focus("vnm_state", ECO, "Leading Role of State Firms", "factory", 160, "Group state firms into large corporations for ships, steel and coal.").all(&["vnm_3"]).not(&["vnm_private"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Steel), R::Factory(Good::Coal), R::Loyalty(6), R::Letter("vnm_shipyard", 1500)]).lean(4),
        focus("vnm_zones", ECO, "Industrial Parks", "buildings", 150, "Prepare land, power and ports for foreign makers of shoes and electronics.").any(&["vnm_private", "vnm_state"])
            .gives(&[R::Factory(Good::Electronics), R::Gain(E::Income, 7), R::Gain(E::Cash, -20), R::Group(G::Farmers, -3)]).lean(6),
        focus("vnm_dam", ECO, "Great Dam in the North-West", "drop", 210, "Dam the Black River for power and move tens of thousands of hill people.").all(&["energy_security"]).not(&["vnm_gas"])
            .gives(&[R::Gain(E::EnergyCapacity, 11), R::Unrest(5), R::Gain(E::Cash, -40), R::Project("power_spine")]).lean(2),
        focus("vnm_gas", ECO, "Gas from the Southern Sea", "gas_pump", 170, "Pipe gas ashore with foreign partners and burn it in new plants.").all(&["energy_security"]).not(&["vnm_dam"])
            .gives(&[R::Tech("combined_cycle"), R::Factory(Good::Gas), R::Gain(E::EnergyCapacity, 5), R::Toward("CHN", -4)]).lean(2),
        mission("vnm_workshop", ECO, "Export Growth", "package", "Reach five trade agreements while the country is at peace.").all(&["vnm_zones"])
            .needs(&[C::TradePartners(5), C::Peace]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),

        focus("vnm_land_books", SOC, "Land Use Certificates", "file_text", 150, "Give each farming family a paper for its fields that it can sell or inherit.").all(&["social_contract"])
            .gives(&[R::EndSpirit("vnm_thai_binh"), R::Group(G::Farmers, 8), R::Unrest(-4)]).lean(14),
        focus("vnm_farm_small", SOC, "Family Farms Protected", "plant", 140, "Limit the size of holdings so that no family loses its land.").all(&["vnm_land_books"]).not(&["vnm_farm_large"])
            .gives(&[R::Law(S::LandReform), R::Group(G::Farmers, 6), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -3)]).lean(2),
        focus("vnm_farm_large", SOC, "Large Farms Allowed", "tractor", 140, "Let good farmers rent and buy more land. Others move to the towns.").all(&["vnm_land_books"]).not(&["vnm_farm_small"])
            .gives(&[R::Law(S::LandMarket), R::Gain(E::FoodCapacity, 7), R::Gain(E::Income, 5), R::Unrest(4)]).lean(2),
        focus("vnm_students", SOC, "Universities and Study Abroad", "student", 160, "Send students abroad and let universities choose what they teach.").any(&["vnm_farm_small", "vnm_farm_large"])
            .gives(&[R::Tech("open_universities"), R::Gain(E::Research, 4), R::Loyalty(-3), R::Gain(E::Cash, -20)]).lean(4),
        focus("vnm_faith", SOC, "Room for Temples and Churches", "church", 130, "Return buildings and let clergy train without a permit for each step.").all(&["harvest_guarantee"])
            .gives(&[R::Group(G::Faith, 8), R::World(3), R::Loyalty(-3), R::Unrest(-3)]).lean(2),

        focus("vnm_1", STA, "Grassroots Democracy Decree", "megaphone", 130, "Villagers discuss local plans and vote on fees, as decreed in 1998.").all(&["open_government"])
            .gives(&[R::Unrest(-5), R::Legitimacy(4), R::Group(G::Farmers, 3)]).lean(12),
        focus("vnm_collective", STA, "Collective Leadership", "users_four", 140, "Share power among party, state and government, with fixed terms.").all(&["vnm_1"]).not(&["vnm_core", "vnm_pluralism"]).open(&[C::Rule(&[Regime::SingleParty])])
            .gives(&[R::Loyalty(6), R::Succession(8), R::Legitimacy(4), R::Gain(E::Administration, 2)]).lean(6),
        focus("vnm_core", STA, "One Leader of Party and State", "crown", 140, "Unite the highest offices in one person and quicken decisions.").all(&["vnm_1"]).not(&["vnm_collective", "vnm_pluralism"]).open(&[C::Rule(&[Regime::SingleParty])])
            .gives(&[R::Gain(E::Administration, 7), R::Loyalty(-5), R::Wing(Wing::OldGuard, 6), R::Succession(-4)]).lean(2),
        focus("vnm_pluralism", STA, "More Than One Party", "calendar", 210, "Give up the leading role of the party and let others stand for election.").all(&["vnm_1"]).not(&["vnm_collective", "vnm_core"]).open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(7), R::Loyalty(-14), R::Toward("CHN", -8)]).lean(-6),
        focus("vnm_assembly", STA, "A Stronger National Assembly", "bank", 160, "Deputies question ministers on television and vote on confidence.").any(&["vnm_collective", "vnm_core", "vnm_pluralism"])
            .gives(&[R::Legitimacy(7), R::Group(G::Civic, 5), R::Loyalty(-3)]).lean(4),
        focus("vnm_inspect", STA, "Party Inspectors", "eye", 150, "Punish officials of any rank who take land or money.").all(&["civil_service"]).open(&[C::Unelected])
            .gives(&[R::Law(S::DisciplineInspectors), R::Legitimacy(6), R::Loyalty(-5), R::Group(G::CivilService, -4)]).lean(6),
        focus("vnm_reconcile", STA, "Old Opponents Reconciled", "handshake", 170, "Name war graves of both sides and invite exiles to vote and return.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Unrest(-7), R::Toward("USA", 6), R::Gain(E::Income, 6)]).lean(12),

        focus("vnm_2", WOR, "Friends with All Countries", "globe", 140, "Seek good relations with every power and dependence on none.").all(&["foreign_service"])
            .gives(&[R::World(4), R::Gain(E::EnvoyEffect, 5), R::Gain(E::InfluenceGain, 4)]).lean(12),
        focus("vnm_washington", WOR, "Trade Treaty with Washington", "signature", 160, "Sign the treaty drafted in 1999 and open markets to American firms.").all(&["vnm_2"]).not(&["vnm_beijing"])
            .gives(&[R::Toward("USA", 11), R::Offer("USA", Pact::Trade), R::Law(S::OpenTrade), R::Toward("CHN", -4), R::Loyalty(-3)]).lean(2),
        focus("vnm_beijing", WOR, "Comradeship with Beijing", "flag", 150, "Learn from China's reforms and align the two ruling parties.").all(&["vnm_2"]).not(&["vnm_washington"])
            .gives(&[R::Toward("CHN", 11), R::Offer("CHN", Pact::Trade), R::Loyalty(5), R::Toward("USA", -5), R::Party(-4)]).lean(2),
        focus("vnm_moscow", WOR, "Old Friends in Moscow", "anchor", 140, "Renew arms and oil contracts and settle the debts of the war years.").any(&["vnm_washington", "vnm_beijing"])
            .gives(&[R::Toward("RUS", 10), R::Treaty("RUS", D::Trade, D::Arms), R::Gain(E::Income, 4)]).lean(4),
        focus("vnm_sea_talks", WOR, "Code of Conduct at Sea", "scroll", 160, "Ask Asean and China to sign rules for the disputed islands.").all(&["summit_circuit"]).not(&["vnm_sea_posts"])
            .gives(&[R::Talks(F::SouthChinaSea, 18), R::Heat(F::SouthChinaSea, -9), R::Toward("PHL", 6), R::Toward("MYS", 4)]).lean(4),
        focus("vnm_sea_posts", WOR, "Posts on the Spratly Islands", "map_pin", 140, "Enlarge the posts already held on the reefs that several states claim.").all(&["summit_circuit"]).not(&["vnm_sea_talks"])
            .gives(&[R::Heat(F::SouthChinaSea, 9), R::Toward("CHN", -8), R::Legitimacy(4), R::Gain(E::Navy, 5)]),
        focus("vnm_laos", WOR, "Mekong Neighbours", "waves", 150, "Build roads and power lines with Laos and Cambodia.").any(&["vnm_sea_talks", "vnm_sea_posts"])
            .gives(&[R::Toward("LAO", 10), R::Toward("KHM", 8), R::Gain(E::EnergyCapacity, 3)]).lean(4),

        focus("vnm_smaller_army", ARM, "Smaller, Better Paid Army", "medal", 150, "Send conscripts home earlier and train a core of regulars.").all(&["force_review"]).not(&["vnm_mass_army"])
            .gives(&[R::Gain(E::Army, -6), R::Gain(E::Combat, 7), R::Gain(E::Income, 6), R::Group(G::Security, -4)]).lean(4),
        focus("vnm_mass_army", ARM, "Whole People in Defence", "users", 130, "Keep a militia in every commune and long service for the young.").all(&["force_review"]).not(&["vnm_smaller_army"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 8), R::Doctrine(Doctrine::Depth), R::Gain(E::Income, -4)]).lean(2),
        focus("vnm_clear_mines", ARM, "Clearing Mines and Poison", "hard_hat", 170, "Clear shells and defoliants that still kill and sicken after the war.").any(&["vnm_smaller_army", "vnm_mass_army"])
            .gives(&[R::Gain(E::FoodCapacity, 4), R::Gain(E::PublicMood, 1), R::Toward("USA", 5), R::Gain(E::Cash, -15)]).lean(4),
        focus("vnm_navy", ARM, "Coast Guard and Patrol Ships", "boat", 170, "Build ships that can stay near the islands for weeks.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 11), R::Gain(E::Cash, -25), R::Tech("missile_ships")]).lean(2),
    ],
    spirits: &[
        spirit("vnm_permits", "Permits for Everything", "file_text", "Every new business still depends on the favour of several offices.", &[(E::Production, -2), (E::Income, -3)], End::Open).opening(),
        spirit("vnm_thai_binh", "Memory of the Thai Binh Protests", "users", "In 1997 farmers protested against fees and corrupt officials in a loyal province.", &[(E::PublicMood, -1)], End::Open).opening(),
    ],
    letters: &[
        letter("vnm_shipyard", "Losses at a State Corporation", "A large state corporation hid losses in dozens of companies that had nothing to do with its trade.", &[
            ("Break it up", &[R::Legitimacy(6), R::Gain(E::Cash, -25), R::Loyalty(-4)]),
            ("Cover the losses quietly", &[R::Gain(E::Cash, -40), R::Loyalty(5), R::Legitimacy(-5)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("vnm_chips", ECO, "From Assembly to Design", "cpu", 190, "Train engineers so that more than assembly remains in the country.").all(&["vnm_zones"]).needs(&[C::Finished(18)])
            .gives(&[R::Tech("microelectronics"), R::Factory(Good::Electronics), R::Gain(E::Research, 3), R::Gain(E::Cash, -30)]).lean(6),
        focus("vnm_banks", ECO, "Bad Loans Removed", "bank", 170, "Move the bad loans of the state banks to a separate company.").all(&["vnm_zones"]).needs(&[C::Finished(14)])
            .gives(&[R::Gain(E::Income, 8), R::Gain(E::Administration, 3), R::Gain(E::Cash, -30)]).lean(4),
        focus("vnm_delta", SOC, "Salt Water in the Delta", "waves", 180, "Store fresh water and change crops where the sea enters the Mekong delta.").any(&["vnm_students", "vnm_faith"]).needs(&[C::Finished(17)])
            .gives(&[R::Tech("climate_proof_harvests"), R::Gain(E::FoodCapacity, 6), R::Gain(E::Cash, -25)]).lean(4),
        focus("vnm_motorbikes", SOC, "Metro for Two Cities", "train", 200, "Build urban railways for cities that move on motorbikes.").all(&["vnm_students"]).needs(&[C::Finished(19)])
            .gives(&[R::Gain(E::Administration, 3), R::Gain(E::PublicMood, 1), R::Toward("JPN", 5), R::Gain(E::Cash, -40)]),
        focus("vnm_press_open", STA, "Open Internet", "globe", 150, "Let papers and websites report on officials without prior approval.").all(&["vnm_assembly"]).not(&["vnm_press_shut"]).needs(&[C::Finished(15)])
            .gives(&[R::Law(S::HandsOffNet), R::Group(G::Civic, 8), R::Loyalty(-6), R::World(3), R::Gain(E::Research, 2)]),
        focus("vnm_press_shut", STA, "Supervised Internet", "eye", 140, "Filter foreign sites and make providers store what users write.").all(&["vnm_assembly"]).not(&["vnm_press_open"]).needs(&[C::Finished(15)])
            .gives(&[R::Law(S::BulkCollection), R::Loyalty(6), R::Group(G::Civic, -7), R::World(-3), R::Service(B::Signals, 6)]).lean(4),
        focus("vnm_partners", WOR, "Trade Treaties on All Sides", "handshake", 180, "Negotiate with Europe, Japan and the neighbours at the same time.").all(&["vnm_moscow"]).needs(&[C::Finished(16)])
            .gives(&[R::Offer("JPN", Pact::Trade), R::Offer("KOR", Pact::Trade), R::Offer("DEU", Pact::Trade), R::Gain(E::Income, 5)]).lean(4),
        focus("vnm_submarines", ARM, "Submarine Flotilla", "anchor", 200, "Buy submarines and train crews to keep stronger navies at a distance.").all(&["vnm_navy"]).needs(&[C::Finished(20)])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 10), R::Toward("CHN", -5), R::Gain(E::Cash, -40)]),
    ],
    spirits: &[],
    letters: &[],
};
