//! The Democratic Republic of Congo. Background: a ceasefire signed at Lusaka in July
//! 1999 and broken since, two rebel movements and the armies of half a dozen states on
//! its soil, rule by decree without a parliament, a small United Nations mission just
//! approved, ruined mines, and prices that multiply every year.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "COD",
    motto: "A divided country with foreign armies on its soil",
    limbs: ["Mines and Rivers", "Survival and Schools", "Kinshasa and the Provinces", "The Foreign Armies", "One Army"],
    trunk: [
        local("A Franc That Holds", "Stop printing money for soldiers' pay and end the fixed exchange rate.", &[]),
        local("Inga Turbines Repaired", "Repair the machines of the great dam, most of which stand still.", &[]),
        local("Cassava and River Barges", "Clear the river and feeder roads so that food reaches Kinshasa.", &[]),
        local("Copper and Cobalt Shipments", "Get ore by rail to a port again, through Angola or Zambia.", &[R::Factory(Good::Metals)]),
        local("Decrees Made Public", "Print every decree and let newspapers comment on it.", &[]),
        local("Payroll Without Ghosts", "Count teachers, clerks and soldiers and pay those who exist.", &[]),
        local("Vaccines Across Front Lines", "Agree on days without fighting so that children can be vaccinated.", &[]),
        local("Embassies Paid Again", "Pay the diplomats, some of whom have waited years for wages.", &[]),
        local("Central African Summits", "Meet the neighbours at one table instead of through their armies.", &[R::Region("africa", 2)]),
        local("Watch on the Eastern Border", "Learn who carries arms and ore across the eastern lakes.", &[]),
        local("Census of the Forces", "Find out how many soldiers, militias and allies there really are.", &[]),
        local("Command in Kinshasa", "Bring scattered brigades under orders from the capital.", &[]),
    ],
    late: LATE,
    own: &[
        focus("cod_3", ECO, "Audit of Mining Contracts", "file_text", 150, "List who holds which mine, under what terms, and what was ever paid.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("cod_plunder"), R::Gain(E::Income, 5), R::World(2), R::Loyalty(-3)]).lean(12),
        focus("cod_state_mines", ECO, "State Mining Company Rebuilt", "hammer", 180, "Repair the pits and smelters of Katanga under public ownership.").all(&["cod_3"]).not(&["cod_concessions", "cod_diggers"])
            .gives(&[R::Law(S::StateMonopoly), R::Factory(Good::Metals), R::Group(G::Labour, 6), R::Gain(E::Cash, -35)]),
        focus("cod_concessions", ECO, "Mines for Foreign Firms", "mountains", 140, "Offer long leases by tender in return for rail, power and royalties.").all(&["cod_3"]).not(&["cod_state_mines", "cod_diggers"])
            .gives(&[R::Law(S::Concessions), R::Factory(Good::Metals), R::Gain(E::Cash, 30), R::Unrest(4), R::Group(G::Labour, -5)]).lean(4),
        focus("cod_diggers", ECO, "Licences for Small Miners", "users", 140, "Register the many who dig by hand and buy their stones at fair prices.").all(&["cod_3"]).not(&["cod_state_mines", "cod_concessions"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Income, 5), R::Unrest(-4), R::Gain(E::Administration, -2)]).lean(2),
        focus("cod_certificates", ECO, "Certificates for Minerals", "seal", 160, "Tag diamonds and ore at the pit so that war cannot be paid with them.").any(&["cod_state_mines", "cod_concessions", "cod_diggers"])
            .gives(&[R::Gain(E::Income, 6), R::World(4), R::Heat(F::GreatLakes, -7), R::Toward("BEL", 5)]).lean(6),
        focus("cod_railway", ECO, "River and Rail Reopened", "train", 200, "Restore the link from Katanga to Kinshasa and the sea.").all(&["export_offensive"])
            .gives(&[R::Tech("trunk_routes"), R::Gain(E::Income, 7), R::Gain(E::Administration, 3), R::Gain(E::Cash, -35)]).lean(6),

        focus("cod_hospitals", SOC, "Hospitals and Clean Water", "first_aid", 150, "Supply hospitals with the help of churches and foreign doctors.").all(&["social_contract"])
            .gives(&[R::Tech("modern_pharmacology"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -15)]).lean(12),
        focus("cod_church_schools", SOC, "Schools Run by Churches", "church", 140, "Leave most schools to the churches and pay their teachers.").all(&["cod_hospitals"]).not(&["cod_state_schools"])
            .gives(&[R::Law(S::FaithSchools), R::Group(G::Faith, 8), R::Gain(E::Research, 2), R::Gain(E::Cash, -10)]).lean(4),
        focus("cod_state_schools", SOC, "Free Public Schools", "student", 170, "End school fees and take the schools back into public care.").all(&["cod_hospitals"]).not(&["cod_church_schools"])
            .gives(&[R::Law(S::NationalSchools), R::Gain(E::Research, 3), R::Group(G::Faith, -5), R::Gain(E::Cash, -30)]),
        focus("cod_women", SOC, "Justice for Women", "heart", 150, "Mobile courts and clinics for women attacked by armed men.").any(&["cod_church_schools", "cod_state_schools"])
            .gives(&[R::Law(S::EqualRights), R::Legitimacy(5), R::World(3), R::Group(G::Security, -4)]).lean(4),
        focus("cod_return", SOC, "Return of the Displaced", "house", 160, "Seed, tools and safe roads for the families driven from the east.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 7), R::Unrest(-5), R::Gain(E::Cash, -20)]).lean(6),

        focus("cod_1", STA, "National Dialogue", "chats", 140, "Bring government, rebels, parties and churches to one table.").all(&["open_government"])
            .gives(&[R::Legitimacy(5), R::World(3), R::Loyalty(-3)]).lean(12),
        focus("cod_transition", STA, "Elected Transition", "calendar", 200, "A new constitution shares power between a president and a parliament.").all(&["cod_1"]).open(&[C::Unelected]).not(&["cod_decree", "cod_federal"])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Legitimacy(9), R::Unrest(-5), R::Loyalty(-9), R::World(5)]).lean(2),
        focus("cod_federal", STA, "Federal Republic", "tree_structure", 210, "Elect a federal parliament and leave provinces a share of their mines.").all(&["cod_1"]).open(&[C::Unelected]).not(&["cod_decree", "cod_transition"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Law(S::FederalStates), R::Unrest(-9), R::Loyalty(-10), R::Gain(E::Income, -4)]),
        focus("cod_decree", STA, "Rule by Decree Continued", "crown", 120, "Delay elections until the war is won and give posts to loyal men.").all(&["cod_1"]).open(&[C::Unelected]).not(&["cod_transition", "cod_federal"])
            .gives(&[R::Loyalty(9), R::Succession(6), R::Unrest(7), R::World(-4), R::Legitimacy(-4)]).lean(4),
        focus("cod_census", STA, "Register of Voters", "list", 170, "Count citizens in every province and settle who holds which nationality.").any(&["cod_transition", "cod_federal", "cod_decree"])
            .gives(&[R::Gain(E::Administration, 6), R::Legitimacy(5), R::Gain(E::Cash, -20)]).lean(4),
        focus("cod_customs", STA, "Customs House in Matadi", "receipt", 150, "Collect duties at the main port and keep them out of private pockets.").all(&["civil_service"])
            .gives(&[R::Gain(E::Income, 10), R::Loyalty(-4), R::Group(G::Business, -3)]).lean(6),
        focus("cod_courts", STA, "Judges in the Provinces", "gavel", 160, "Send judges and police to the towns where commanders pass sentence.").open(&[C::Elected]).any(&["civil_service", "cod_census"])
            .gives(&[R::Law(S::IndependentCourts), R::Legitimacy(7), R::Unrest(-4), R::Gain(E::Cash, -15)]).lean(10),

        focus("cod_2", WOR, "The Lusaka Agreement", "scroll", 140, "Tell every signatory which clauses it has kept and which it has broken.").all(&["foreign_service"])
            .gives(&[R::Talks(F::GreatLakes, 8), R::Region("africa", 3), R::Gain(E::Prestige, 2)]).lean(14),
        focus("cod_talks", WOR, "Peace by Negotiation", "dove", 170, "Accept United Nations observers and share offices with the rebels.").all(&["cod_2"]).not(&["cod_offensive"])
            .gives(&[R::EndSpirit("cod_war"), R::Talks(F::GreatLakes, 20), R::Heat(F::GreatLakes, -12), R::Unrest(-8), R::Loyalty(-6), R::Letter("cod_vice", 420)]).lean(6),
        focus("cod_offensive", WOR, "Offensive in the East", "sword", 150, "Use allied troops and militias to retake Kisangani and the Kivus.").all(&["cod_2"]).not(&["cod_talks"])
            .gives(&[R::EndSpirit("cod_war"), R::Heat(F::GreatLakes, 13), R::Gain(E::Army, 7), R::Unrest(8), R::Infamy(3), R::Gain(E::Cash, -30)]).lean(2),
        focus("cod_all_out", WOR, "All Foreign Troops Out", "door_open", 180, "Ask enemies and allies alike to go home on the same timetable.").any(&["cod_talks", "cod_offensive"]).not(&["cod_allies_stay"])
            .gives(&[R::Heat(F::GreatLakes, -10), R::Legitimacy(7), R::Toward("RWA", 5), R::Toward("UGA", 5), R::Toward("ZWE", -5)]).lean(4),
        focus("cod_allies_stay", WOR, "Allies Stay in the Country", "handshake", 140, "Keep the troops of Zimbabwe and Angola and pay them with mining rights.").any(&["cod_talks", "cod_offensive"]).not(&["cod_all_out"])
            .gives(&[R::Offer("ZWE", Pact::Alliance), R::Offer("AGO", Pact::Alliance), R::Gain(E::Income, -6), R::Toward("RWA", -7)]).lean(2),
        focus("cod_rwanda", WOR, "Settlement with Kigali", "signature", 180, "Disarm the Hutu militias in the east in return for a sealed border.").any(&["cod_all_out", "cod_allies_stay"])
            .gives(&[R::Toward("RWA", 12), R::Offer("RWA", Pact::Nonaggression), R::Talks(F::GreatLakes, 12), R::Party(-5)]).lean(4),
        mission("cod_quiet", WOR, "The War Is Over", "peace", "See the war of the Great Lakes cool below twenty-five, or settled.").all(&["cod_2"])
            .needs(&[C::Quiet(F::GreatLakes, 25), C::Peace]).gives(&[R::Legitimacy(8), R::Gain(E::Income, 11)]),

        focus("cod_merge", ARM, "Rebels Join the Army", "users_four", 170, "Mix government troops and rebels in new brigades with regular pay.").all(&["force_review"]).not(&["cod_guard"])
            .gives(&[R::Gain(E::Army, 7), R::Unrest(-6), R::Loyalty(-6), R::Gain(E::Combat, -3), R::Gain(E::Cash, -20)]).lean(4),
        focus("cod_guard", ARM, "A Guard for the Leadership", "shield", 130, "Arm and pay one trusted division before all others.").all(&["force_review"]).not(&["cod_merge"])
            .gives(&[R::Loyalty(9), R::Gain(E::Combat, 6), R::Unrest(4), R::Group(G::Civic, -4)]).lean(2),
        focus("cod_children", ARM, "No More Child Soldiers", "graduation", 150, "Release children from every unit and send them to school.").any(&["cod_merge", "cod_guard"])
            .gives(&[R::World(5), R::Legitimacy(4), R::Gain(E::Army, -3), R::Gain(E::Prestige, 3)]).lean(6),
        focus("cod_training", ARM, "Training Mission from Abroad", "medal", 160, "Invite Belgian, South African and Angolan instructors.").all(&["joint_command"])
            .gives(&[R::Commander, R::Toward("BEL", 5), R::Toward("ZAF", 5), R::Gain(E::Combat, 5)]).lean(4),
    ],
    spirits: &[
        spirit("cod_war", "Africa's Great War", "sword", "Rebels and the armies of Rwanda and Uganda hold much of the north and east.", &[(E::Income, -9), (E::PublicMood, -2)], End::Open).opening(),
        spirit("cod_plunder", "Mines Without Accounts", "mountains", "Diamonds, gold and coltan leave the country and pay every side of the war.", &[(E::Income, -5), (E::Production, -1)], End::Open).opening(),
    ],
    letters: &[
        letter("cod_vice", "Demand for Vice-Presidents", "Each rebel movement asks for a vice-president, a ministry of its choice and its own guard in the capital.", &[
            ("Agree to share power", &[R::Unrest(-8), R::Loyalty(-6), R::Talks(F::GreatLakes, 8), R::Gain(E::Administration, -3)]),
            ("Offer ministries only", &[R::Unrest(5), R::Loyalty(3), R::Heat(F::GreatLakes, 4)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("cod_grand_inga", ECO, "Grand Inga", "lightning", 220, "Plan the world's largest hydropower works with partners across Africa.").all(&["cod_certificates", "energy_security"]).needs(&[C::Finished(18), C::Peace])
            .gives(&[R::Gain(E::EnergyCapacity, 14), R::Toward("ZAF", 6), R::Gain(E::Cash, -50), R::Gain(E::Prestige, 5)]).lean(4),
        focus("cod_cobalt", ECO, "Refining at Home", "factory", 190, "Refine copper and cobalt in Katanga before they are exported.").any(&["cod_certificates", "cod_railway"]).needs(&[C::Finished(16)])
            .gives(&[R::Factory(Good::Metals), R::Factory(Good::Chemicals), R::Gain(E::Income, 5), R::Gain(E::Cash, -30)]).lean(4),
        focus("cod_forest", SOC, "Forest Kept Standing", "tree", 170, "Limit logging in the second largest rainforest and seek payment for it.").all(&["cod_return"]).not(&["cod_timber"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::CleanAir), R::World(4), R::Gain(E::Prestige, 5), R::Group(G::Business, -4)]).lean(2),
        focus("cod_timber", SOC, "Logging Concessions", "truck", 150, "Lease forest to companies that build roads and pay per tree.").all(&["cod_return"]).not(&["cod_forest"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::ExtractFirst), R::Gain(E::Income, 9), R::Unrest(4), R::World(-3)]).lean(2),
        focus("cod_local_votes", STA, "Local Elections", "map_pin", 170, "Let towns and territories elect councils that answer for local taxes.").all(&["cod_census"]).needs(&[C::Finished(16)])
            .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-6), R::Legitimacy(5), R::Loyalty(-4)]).lean(4),
        focus("cod_truth", STA, "Record of the Wars", "book", 170, "Document the killings since 1993, whoever ordered them.").any(&["cod_courts", "cod_census"]).needs(&[C::Finished(18)])
            .gives(&[R::Legitimacy(6), R::Group(G::Security, -6), R::Toward("RWA", -4), R::Group(G::Civic, 6)]),
        focus("cod_creditors", WOR, "Relief from Old Debts", "receipt", 170, "Ask creditors to cancel loans that never reached the country.").any(&["cod_all_out", "cod_allies_stay"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Income, 12), R::Toward("BEL", 4), R::Toward("FRA", 4), R::Gain(E::Administration, 2)]).lean(6),
        focus("cod_river_force", ARM, "River and Lake Patrol", "boat", 170, "Patrol the river and the eastern lakes against arms and ore smugglers.").any(&["cod_children", "cod_training"]).needs(&[C::Finished(15)])
            .gives(&[R::Gain(E::Navy, 8), R::Gain(E::Administration, 3), R::Heat(F::GreatLakes, -5)]).lean(4),
    ],
    spirits: &[],
    letters: &[],
};
