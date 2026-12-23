//! Italy. Background: a founder of the euro with the largest public debt in Europe,
//! small family firms that sell to the whole world, a wide gap between north and south,
//! many short governments, few births and a long coast facing the Balkans and Africa.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "ITA",
    motto: "Fifty-seven governments, one very good lunch",
    limbs: ["Workshops and Books", "Family and Piazza", "The Palaces of Rome", "The Middle Sea", "The Armed Forces"],
    trunk: [
        local("The Euro on the Counter", "The last lira coins are thrown into fountains, for luck.", &[]),
        local("Light from Elsewhere", "The country closed its reactors and buys the neighbour's.", &[]),
        local("Wheat, Oil and Wine", "Four hundred cheeses and one very strict inspector.", &[R::Group(G::Farmers, 4)]),
        local("Made Here, Worn Everywhere", "The label is worth more than the shoe. The shoe is very good.", &[R::Factory(Good::Consumer)]),
        local("Glass Ministries", "The file was in the third cupboard. There is no third cupboard.", &[R::Legitimacy(3)]),
        local("Stamps, Fewer of Them", "Form B asks for proof that you have filled in form A.", &[]),
        local("Hold the Family Together", "Grandmother minds the children and signs the mortgage.", &[]),
        local("The Farnesina Wakes", "Good diplomats, good suits, and at last instructions.", &[]),
        local("A Summit with a View", "The seating plan was agreed in March. The dessert took until June.", &[R::Region("europe", 3)]),
        local("The Man at the Station Bar", "He has read the same newspaper since nine. It is upside down.", &[]),
        local("Count the Barracks", "Some have more generals than beds.", &[]),
        local("Four Services, One Staff Room", "The gendarmes insist on their own coffee machine.", &[]),
    ],
    late: LATE,
    own: &[
        focus("ita_1", ECO, "The Long Privatisation", "receipt", 140, "The state owns motorways, telephones and a cake factory. It cannot recall why.").all(&["growth_compact"])
            .gives(&[R::Gain(E::Cash, 60), R::Gain(E::Administration, 3), R::Group(G::Business, 5), R::Group(G::Labour, -4)]).lean(8),
        focus("ita_books", ECO, "Honest Books", "scales", 160, "Debt is larger than the economy. Start by adding it up once.").all(&["ita_1"]).not(&["ita_promises"])
            .gives(&[R::EndSpirit("ita_debt"), R::Gain(E::Income, 10), R::Gain(E::Approval, -5), R::Unrest(4)]).lean(10),
        focus("ita_promises", ECO, "A Contract with Everybody", "signature", 100, "Lower taxes, higher pensions, signed on television at a cherry-wood desk.").all(&["ita_1"]).not(&["ita_books"])
            .gives(&[R::Gain(E::Approval, 7), R::Party(12), R::Gain(E::Cash, -45), R::Letter("ita_auditors", 700)]).lean(-4),
        focus("ita_districts", ECO, "One Town, One Craft", "wrench", 140, "This valley makes taps. That one makes spectacles. Do not mix them up.").any(&["ita_books", "ita_promises"])
            .gives(&[R::Spirit("ita_workshops"), R::Factory(Good::Machinery), R::Group(G::Business, 5)]).lean(8),
        focus("ita_champions", ECO, "Two or Three Big Ones", "buildings", 160, "Small is beautiful, says every banker, and lends to the large.").any(&["ita_books", "ita_promises"]).not(&["ita_small_firms"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Vehicles), R::Factory(Good::Steel), R::Group(G::Labour, 4)]),
        focus("ita_small_firms", ECO, "Fifteen Employees and a Dog", "storefront", 140, "At sixteen employees another law applies. Everybody stops at fifteen.").any(&["ita_books", "ita_promises"]).not(&["ita_champions"])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 9), R::Group(G::Labour, -7), R::Factory(Good::Consumer)]),
        focus("ita_grid", ECO, "The Night the Lights Went Out", "lightning", 170, "A tree in Switzerland, and fifty-six million people in the dark.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 6), R::Tech("smart_grids"), R::Toward("FRA", 3)]),
        focus("ita_fast_line", ECO, "Naples in Four Hours", "train", 200, "Eighty tunnels, and in every one of them an Etruscan.").all(&["export_offensive"])
            .gives(&[R::Tech("high_speed_rail"), R::Project("rail_network"), R::Gain(E::Income, 5)]).lean(6),
        mission("ita_workbench", ECO, "The World's Workbench", "gear_six", "Sell more machinery than you buy, with an industry level of twenty-four.").all(&["ita_districts"])
            .needs(&[C::Exports(Good::Machinery), C::Industry(Good::Machinery, 24)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]),

        focus("ita_south", SOC, "The Question of the South", "map", 150, "Asked in 1861. The file is thick and slightly damp.").all(&["social_contract"])
            .gives(&[R::EndSpirit("ita_two_speeds"), R::Gain(E::Cash, -35), R::Unrest(-4), R::Legitimacy(3)]).lean(10),
        focus("ita_clans", SOC, "The Empty Chair of the Judge", "gavel", 160, "His photograph hangs in every school. Finish his work.").all(&["ita_south"]).not(&["ita_accommodate"])
            .gives(&[R::Legitimacy(8), R::Service(B::CounterIntelligence, 1), R::Group(G::Civic, 7), R::Group(G::Security, 4), R::Unrest(3)]).lean(10),
        focus("ita_accommodate", SOC, "A Matter for the Locals", "eye_slash", 70, "Nobody saw anything. The concrete is already dry.").all(&["ita_south"]).not(&["ita_clans"])
            .gives(&[R::Gain(E::Income, 5), R::Party(8), R::Legitimacy(-9), R::Group(G::Civic, -8)]).lean(-18),
        focus("ita_cradles", SOC, "Empty Cradles", "heart", 150, "The village has nine hundred pensioners and one pram. It is used for firewood.").any(&["ita_south", "harvest_guarantee"])
            .gives(&[R::Law(S::FamilyLeave), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -5), R::Group(G::Faith, 5)]),
        focus("ita_brains", SOC, "Bring the Professors Home", "graduation", 150, "They left with one suitcase and a grudge against the examination board.").any(&["ita_cradles", "ita_clans"])
            .gives(&[R::Gain(E::Research, 4), R::Tech("research_parks"), R::Group(G::Professionals, 6)]),
        focus("ita_channels", SOC, "Six Channels, Two Owners", "television", 110, "One belongs to the state, one to a politician. On Sundays it is hard to tell.").all(&["social_contract"])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(4), R::Party(-6), R::Group(G::Civic, 6)]),
        focus("ita_landings", SOC, "Boats at Lampedusa", "boat", 120, "The island has six thousand people, one doctor and tonight four hundred guests.").any(&["ita_channels", "ita_south"]).not(&["ita_push_back"])
            .gives(&[R::Law(S::GuestWorkers), R::World(3), R::Region("north_africa", 3), R::Group(G::Faith, 5), R::Gain(E::Approval, -4)]),
        focus("ita_push_back", SOC, "Turn the Boats", "barricade", 90, "A treaty with the other shore, and no questions about what happens there.").any(&["ita_channels", "ita_south"]).not(&["ita_landings"])
            .gives(&[R::Law(S::ClosedBorders), R::Foothold("LBY", 8), R::World(-3), R::Party(9), R::Group(G::Faith, -6)]),

        focus("ita_ballot", STA, "A Law to Elect With", "scroll", 130, "Every parliament writes a new electoral law, so that it will never lose. It always does.").all(&["open_government"]).open(&[C::Elected])
            .gives(&[R::Law(S::ProportionalBallot), R::Gain(E::LegislativeSupport, 5), R::Legitimacy(-2)]),
        focus("ita_strong_premier", STA, "A Government That Lasts", "castle_turret", 160, "Five years. The same people. The barbers of parliament cannot imagine it.").all(&["open_government"]).not(&["ita_grand_coalition"])
            .gives(&[R::Gain(E::Administration, 5), R::Party(8), R::Wing(Wing::Reform, 5), R::Group(G::Civic, -4)]),
        focus("ita_grand_coalition", STA, "Everybody in the Room", "users_four", 120, "Eleven parties, nine of them in government, two of them surprised.").all(&["open_government"]).not(&["ita_strong_premier"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Unrest(-5), R::Party(-5), R::Gain(E::Administration, -2)]),
        focus("ita_regions", STA, "Twenty Little Romes", "map_pin", 150, "Each region gets its own health service, embassy and coat of arms.").any(&["ita_strong_premier", "ita_grand_coalition"])
            .gives(&[R::Law(S::FederalStates), R::Unrest(-3), R::Group(G::Farmers, 4), R::Group(G::CivilService, -4)]),
        focus("ita_night", STA, "Lights in the Palace", "eye", 50, "A long night. In the morning there is a new broadcast and an old march.").open(&[C::Unelected])
            .gives(&[R::Spirit("ita_balcony"), R::World(-8), R::Unrest(6), R::Group(G::Security, 7)]).lean(-10),
        focus("ita_april", STA, "Another Twenty-Fifth of April", "flag_banner", 90, "The country has done this once before. There is a holiday for it.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 9), R::World(7), R::Gain(E::Prestige, 4)]).lean(20),

        focus("ita_2", WOR, "Bridge of the Middle Sea", "anchor", 140, "Every quarrel around this sea ends up on an Italian quay. Build a table there.").all(&["foreign_service"])
            .gives(&[R::Region("north_africa", 6), R::Gain(E::Prestige, 3), R::Gain(E::EnvoyEffect, 5)]).lean(12),
        focus("ita_founders", WOR, "One of the Six", "star", 140, "The treaty was signed in Rome. It says so on the cover.").all(&["ita_2"]).not(&["ita_own_way"])
            .gives(&[R::Cohesion(9), R::Toward("DEU", 5), R::Toward("FRA", 5), R::Gain(E::Income, 4)]).lean(8),
        focus("ita_own_way", WOR, "A Friend to Everyone", "handshake", 130, "Dinner in Moscow, breakfast in Washington, a hunting trip in between.").all(&["ita_2"]).not(&["ita_founders"])
            .gives(&[R::Toward("RUS", 9), R::Toward("USA", 6), R::Toward("DEU", -4), R::Toward("FRA", -5), R::Gain(E::InfluenceGain, 5)]),
        focus("ita_adriatic", WOR, "The Other Shore", "waves", 140, "On a clear day you can see Albania. On a bad one it arrives.").all(&["summit_circuit"])
            .gives(&[R::Foothold("ALB", 14), R::Foothold("MKD", 6), R::Heat(F::Balkans, -10), R::Talks(F::Balkans, 14)]).lean(10),
        focus("ita_pipes", WOR, "Three Pipes and a Handshake", "gas_pump", 160, "One from the desert, one from the steppe, one from under the sea.").any(&["ita_founders", "ita_own_way"])
            .gives(&[R::Foothold("DZA", 8), R::Foothold("LBY", 10), R::Gain(E::EnergyCapacity, 6), R::Factory(Good::Gas)]),
        focus("ita_debt_of_empire", WOR, "Give Back the Obelisk", "seal", 90, "It has stood in Rome since 1937. The empty plinth in Axum is older.").any(&["ita_2", "summit_circuit"])
            .gives(&[R::Foothold("ETH", 12), R::Foothold("ERI", 5), R::Region("africa", 2), R::Gain(E::Prestige, 3), R::Gain(E::Cash, -6)]),
        mission("ita_our_sea", WOR, "Host of the Middle Sea", "compass", "Hold three states of the southern shore in the sphere.").all(&["ita_2"])
            .needs(&[C::Region("north_africa", 3)]).gives(&[R::Gain(E::Income, 7), R::Gain(E::InfluenceGain, 5), R::Factory(Good::Services)]),
        mission("ita_balkan_peace", WOR, "Quiet Across the Water", "dove", "See the Western Balkans cool below eighteen, or settled.").all(&["ita_adriatic"])
            .needs(&[C::Quiet(F::Balkans, 18)]).gives(&[R::Gain(E::Prestige, 6), R::Region("europe", 3), R::Gain(E::EnvoyEffect, 5)]),

        focus("ita_volunteers", ARM, "Goodbye, Barracks Coffee", "t_shirt", 140, "A year of guard duty has made generations of excellent card players.").all(&["force_review"]).not(&["ita_keep_draft"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 3), R::Gain(E::Army, -4), R::Gain(E::Approval, 3)]).lean(6),
        focus("ita_keep_draft", ARM, "Every Son, One Year", "users_three", 100, "A Sicilian and a Tyrolean share a tent. By spring they share a language.").all(&["force_review"]).not(&["ita_volunteers"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 8), R::Gain(E::Approval, -4), R::Legitimacy(3)]),
        focus("ita_flat_top", ARM, "A Carrier Called Cavour", "sailboat", 190, "Officially a hospital ship with a very long roof.").all(&["ita_volunteers"])
            .gives(&[R::Gain(E::Navy, 12), R::Factory(Good::Arms), R::Gain(E::Cash, -30), R::Gain(E::Prestige, 3)]),
        focus("ita_carabinieri", ARM, "Policemen with Parachutes", "shield_star", 150, "They direct traffic in Rome and patrol in Sarajevo, with the same hat.").all(&["joint_command"])
            .gives(&[R::Commander, R::Region("africa", 2), R::Gain(E::Army, 5), R::Group(G::Security, 5)]).lean(6),
    ],
    spirits: &[
        spirit("ita_debt", "The Mountain of Debt", "mountains", "Interest is the ministry with the largest budget and the smallest office.", &[(E::Income, -8), (E::InfluenceGain, -3)], End::Open).opening(),
        spirit("ita_two_speeds", "Two Speeds", "arrows_left_right", "The train to the south still changes engines at Rome, and so does the economy.", &[(E::PublicMood, -1), (E::Production, -1)], End::Open).opening(),
        spirit("ita_workshops", "Ten Thousand Workshops", "wrench", "The design is on a napkin. The napkin is patented.", &[(E::Production, 2), (E::Income, 5)], End::Years(12)),
        spirit("ita_balcony", "Speeches from a Balcony", "megaphone", "The square is full. Attendance has been taken.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -5)], End::Rule),
    ],
    letters: &[
        letter("ita_auditors", "Gentlemen with Calculators", "Four polite auditors from Brussels have taken a hotel for three months. They ask which of the two budgets is the real one.", &[
            ("Show them the drawer", &[R::Gain(E::Income, 9), R::Gain(E::Approval, -6), R::Cohesion(4)]),
            ("Show them the Forum", &[R::Gain(E::Approval, 3), R::Gain(E::Cash, -30), R::Toward("DEU", -7)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("ita_scrap_the_old", STA, "Old Faces to the Attic", "hammer", 160, "A young mayor promises to send the whole class of politicians to the scrapyard. He is one.").any(&["ita_strong_premier", "ita_ballot"]).not(&["ita_professors"]).needs(&[C::Year(2013)])
            .gives(&[R::Party(12), R::Wing(Wing::Reform, 7), R::Wing(Wing::OldGuard, -6), R::Gain(E::LegislativeSupport, -5)]),
        focus("ita_professors", STA, "A Cabinet of Professors", "book", 140, "None of them was elected. All of them have marked your homework.").any(&["ita_grand_coalition", "ita_books"]).not(&["ita_scrap_the_old"]).needs(&[C::Year(2011)])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 9), R::Gain(E::Approval, -7), R::Letter("ita_minister_cries", 60)]),
        focus("ita_bridge", ECO, "The Bridge to Messina", "path", 210, "First proposed by a consul with elephants. The study is nearly finished.").any(&["ita_fast_line", "ita_south"]).not(&["ita_no_bridge"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, -55), R::Gain(E::Income, 8), R::Gain(E::Prestige, 5), R::Group(G::Labour, 6)]),
        focus("ita_no_bridge", ECO, "Mend the Old Ones First", "hard_hat", 180, "Every motorway viaduct is of the same age, the same concrete and the same firm.").any(&["ita_fast_line", "ita_grid"]).not(&["ita_bridge"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Administration, 3), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -30), R::Legitimacy(4)]).lean(5),
        focus("ita_sun_roof", ECO, "Every Barn a Power Station", "leaf", 180, "The south has two exports nobody taxes: sunlight and advice.").any(&["ita_grid", "ita_pipes"]).needs(&[C::Year(2011)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 6), R::Law(S::GreenTransition)]),
        focus("ita_grey_nation", SOC, "A Nation of Grandparents", "house", 190, "Half the voters remember black-and-white television, fondly and in detail.").any(&["ita_cradles", "ita_brains"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("telemedicine"), R::Law(S::LaterPension), R::Gain(E::Income, 7), R::Unrest(5)]),
        focus("ita_africa_plan", WOR, "Partners, Not Customers", "globe", 190, "A plan for a whole continent, named after a man who dealt in oil and kept his word.").any(&["ita_pipes", "ita_debt_of_empire", "ita_push_back"]).needs(&[C::Year(2019)])
            .gives(&[R::Region("africa", 4), R::Region("north_africa", 4), R::Gain(E::Cash, -20), R::Gain(E::EnergyCapacity, 3)]),
        focus("ita_beauty", SOC, "The Thing the World Comes For", "church", 210, "Restore it, open it, and for heaven's sake sell fewer plastic towers.").any(&["ita_grey_nation", "ita_africa_plan", "ita_sun_roof"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("ita_open_museum"), R::Gain(E::Prestige, 6), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("ita_open_museum", "The Open Museum", "bank", "Closed on Mondays, and on some Tuesdays, out of respect for Monday.", &[(E::Income, 9), (E::EnvoyEffect, 5)], End::Years(15)),
    ],
    letters: &[
        letter("ita_minister_cries", "The Minister Weeps", "While reading out the new pension age, the minister for labour stops, takes off her glasses and cannot say the word.", &[
            ("Go through with it", &[R::Gain(E::Income, 7), R::Unrest(8), R::Legitimacy(3)]),
            ("Take a year off the age", &[R::Gain(E::Approval, 5), R::Gain(E::Income, -5), R::Group(G::Labour, 5)]),
        ]),
    ],
};
