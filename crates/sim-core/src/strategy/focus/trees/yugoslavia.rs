//! Yugoslavia, the federation of Serbia and Montenegro. Background: seven months after
//! the bombing of 1999, with Kosovo under United Nations administration, sanctions in
//! force, a Montenegrin government that uses the German mark and boycotts the federal
//! bodies, a divided opposition and hundreds of thousands of refugees.
//! The plan neither saves nor ends the federation: every road stands open, and what
//! becomes of the republics is decided by the campaign.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "SRB",
    motto: "A federation of two republics after a lost war",
    limbs: ["Rebuilding", "Homes and Refugees", "The Federation", "Out of Isolation", "The Yugoslav Army"],
    trunk: [
        local("Halt to Money Printing", "Stop covering wages and war costs with new dinars.", &[]),
        local("Repair of the Power Grid", "Replace transformers and lines that were bombed in 1999.", &[]),
        local("Vojvodina Grain Purchase", "Pay farmers on time so that wheat reaches the bakeries.", &[R::Group(G::Farmers, 4)]),
        local("Danube Reopened", "Clear fallen bridges from the river so that barges can pass again.", &[R::Toward("HUN", 3)]),
        local("Published Federal Accounts", "Say openly what the federation earns, owes and spends.", &[]),
        local("Pay Arrears for Officials", "Pay teachers, judges and clerks what they are owed.", &[]),
        local("Heating and Soup Kitchens", "Keep homes warm and feed pensioners through the winter.", &[]),
        local("Embassies Reopened", "Send ambassadors back to the capitals that broke off relations.", &[]),
        local("Danube States Meetings", "Invite the neighbours on the river to talk about ships and bridges.", &[]),
        local("Counter-Intelligence Review", "Find out who listens to whom in ministries and barracks.", &[]),
        local("Army After Kosovo", "Count what the army lost and where its units now stand.", &[]),
        local("Single Chain of Command", "Place army and police units under one accountable command.", &[]),
    ],
    late: LATE,
    own: &[
        focus("srb_3", ECO, "Bridges and Refineries", "hammer", 160, "Rebuild bridges, plants and heating works destroyed by the air strikes.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("srb_ruins"), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Income, 6), R::Gain(E::Cash, -30)]).lean(12),
        focus("srb_market", ECO, "Open Sale of State Firms", "handshake", 150, "Sell factories by public tender and accept that many workers will leave.").all(&["srb_3"]).not(&["srb_workers", "srb_circle"])
            .gives(&[R::Law(S::SocialMarket), R::Gain(E::Cash, 35), R::Gain(E::Income, 6), R::Group(G::Labour, -8)]).lean(2),
        focus("srb_workers", ECO, "Shares for the Workforce", "users_four", 150, "Transfer firms to their employees, with slower change and fewer lay-offs.").all(&["srb_3"]).not(&["srb_market", "srb_circle"])
            .gives(&[R::Law(S::BoardSeats), R::Group(G::Labour, 9), R::Gain(E::Production, 1), R::Group(G::Business, -5)]),
        focus("srb_circle", ECO, "Firms for Loyal Managers", "key", 110, "Leave the best companies with the friends of the leadership.").all(&["srb_3"]).not(&["srb_market", "srb_workers"])
            .gives(&[R::Loyalty(9), R::Gain(E::Cash, 20), R::Legitimacy(-7), R::Gain(E::Income, -5)]).lean(-4),
        focus("srb_banks", ECO, "Frozen Savings Repaid", "vault", 160, "Pay back the foreign currency that families lost in the banks in 1991.").any(&["srb_market", "srb_workers", "srb_circle"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Legitimacy(6), R::Gain(E::Cash, -35)]).lean(4),
        focus("srb_farm_exports", ECO, "Food for Export", "package", 150, "Meet foreign rules for fruit, meat and grain and sell beyond the region.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Grain), R::Gain(E::Income, 7), R::Toward("AUT", 4)]).lean(4),

        focus("srb_refugees", SOC, "Papers for Refugees", "house", 140, "Give citizenship and homes to refugees from Croatia, Bosnia and Kosovo.").all(&["social_contract"])
            .gives(&[R::EndSpirit("srb_displaced"), R::Unrest(-4), R::Gain(E::Production, 1), R::Gain(E::Cash, -20)]).lean(12),
        focus("srb_free_press", SOC, "Independent Broadcasting", "television", 130, "Lift fines on newspapers and return seized transmitters.").all(&["srb_refugees"]).not(&["srb_state_tv"])
            .gives(&[R::Law(S::FreePress), R::Group(G::Civic, 9), R::World(3), R::Loyalty(-6)]).lean(2),
        focus("srb_state_tv", SOC, "Control of Broadcasting", "broadcast", 100, "Keep the frequencies and the news in the hands of the state.").all(&["srb_refugees"]).not(&["srb_free_press"])
            .gives(&[R::Law(S::LicensedPress), R::Loyalty(6), R::Group(G::Civic, -8), R::Unrest(4)]).lean(2),
        focus("srb_doctors", SOC, "Medicines and Clinics", "first_aid", 150, "Restore the supply of medicines and stop doctors from leaving.").any(&["srb_free_press", "srb_state_tv"])
            .gives(&[R::Tech("modern_pharmacology"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -20)]).lean(4),
        focus("srb_minorities", SOC, "Rights of Minorities", "users_three", 140, "Schools, signs and councils for Hungarians, Bosniaks, Albanians and Roma.").all(&["harvest_guarantee"])
            .gives(&[R::Unrest(-7), R::Toward("HUN", 6), R::Toward("ALB", 4), R::Group(G::Faith, -5)]).lean(2),

        focus("srb_1", STA, "Future of the Federation", "tree_structure", 130, "Ask both republics in what kind of state they still wish to live.").all(&["open_government"])
            .gives(&[R::Gain(E::Influence, 15), R::Unrest(-3)]).lean(12),
        focus("srb_reform", STA, "Federation of Equals", "scales", 190, "Offer Montenegro equal votes, its own currency rules and a new constitution.").all(&["srb_1"]).not(&["srb_part", "srb_force"])
            .gives(&[R::Law(S::FederalStates), R::Unrest(-9), R::Legitimacy(5), R::Loyalty(-5), R::Letter("srb_podgorica", 400)]).lean(4),
        focus("srb_part", STA, "Right to Part by Agreement", "signature", 170, "Promise that a republic may leave after talks and a vote, without force.").all(&["srb_1"]).not(&["srb_reform", "srb_force"])
            .gives(&[R::Spirit("srb_status_talks"), R::Unrest(-12), R::World(5), R::Group(G::Security, -9), R::Party(-10)]),
        focus("srb_force", STA, "Unity by Force", "fist", 140, "Send army and police to hold the republics together, at a price abroad.").all(&["srb_1"]).not(&["srb_reform", "srb_part"])
            .gives(&[R::Law(S::CentralRule), R::Unrest(11), R::Infamy(6), R::World(-7), R::Group(G::Security, 8), R::Heat(F::Balkans, 9)]).lean(-2),
        focus("srb_ballot", STA, "Free Federal Elections", "calendar", 160, "Admit observers, clean the voter lists and accept the result.").all(&["srb_1"]).open(&[C::Unelected]).not(&["srb_loyal"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(6), R::Loyalty(-9)]).lean(2),
        focus("srb_loyal", STA, "Longer Rule of One Man", "crown", 120, "Change the election rules so that the leader can stay in office.").all(&["srb_1"]).open(&[C::Unelected]).not(&["srb_ballot"])
            .gives(&[R::Law(S::SecretPolice), R::Loyalty(8), R::Succession(5), R::Unrest(8), R::World(-4)]).lean(4),
        focus("srb_courts", STA, "Judges Free from Orders", "gavel", 160, "Dismiss judges who took orders and protect the others by law.").any(&["srb_reform", "srb_part", "srb_force"]).open(&[C::Elected])
            .gives(&[R::Law(S::IndependentCourts), R::Legitimacy(7), R::Group(G::Security, -5)]).lean(10),

        focus("srb_2", WOR, "End of Isolation", "door_open", 150, "Ask for a return to world bodies and banks and settle old debts.").all(&["foreign_service"])
            .gives(&[R::World(5), R::Gain(E::InfluenceGain, 5), R::Gain(E::Cash, 15)]).lean(12),
        focus("srb_europe", WOR, "Opening to Europe", "globe", 180, "Take over European rules on trade, courts and borders step by step.").all(&["srb_2"]).not(&["srb_east"])
            .gives(&[R::Law(S::OpenTrade), R::Toward("DEU", 8), R::Toward("FRA", 8), R::Toward("ITA", 6), R::Toward("RUS", -4)]).lean(4),
        focus("srb_east", WOR, "Moscow and Beijing", "compass", 140, "Rely on the two powers that opposed the bombing for gas, credit and votes.").all(&["srb_2"]).not(&["srb_europe"])
            .gives(&[R::Toward("RUS", 12), R::Toward("CHN", 9), R::Treaty("RUS", D::Trade, D::Energy), R::Toward("USA", -6)]).lean(2),
        focus("srb_hague", WOR, "Suspects Sent to The Hague", "gavel", 150, "Arrest those indicted for war crimes, also when they hold high office.").all(&["summit_circuit"]).not(&["srb_own_trials"])
            .gives(&[R::World(7), R::Toward("BIH", 9), R::Toward("HRV", 7), R::Unrest(6), R::Group(G::Security, -9), R::Letter("srb_archive", 420)]),
        focus("srb_own_trials", WOR, "War Crimes Trials at Home", "scales", 140, "Refuse transfers and try suspects before domestic courts.").all(&["summit_circuit"]).not(&["srb_hague"])
            .gives(&[R::Toward("USA", -5), R::Toward("NLD", -5), R::Party(6), R::Group(G::Security, 4), R::Legitimacy(2)]).lean(2),
        focus("srb_kosovo", WOR, "Direct Talks on Kosovo", "chats", 170, "Discuss missing persons, returns and power supply with the Kosovo Albanians.").any(&["srb_europe", "srb_east"])
            .gives(&[R::Talks(F::Balkans, 18), R::Heat(F::Balkans, -9), R::Toward("ALB", 7), R::Party(-6)]).lean(4),
        mission("srb_open_world", WOR, "Sanctions Lifted", "check_circle", "Have no sanctions against the country while it is at peace.").all(&["srb_2"])
            .needs(&[C::NoSanctions, C::Peace, C::Finished(6)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5)]),

        focus("srb_small_army", ARM, "Army for a Small State", "shield", 160, "Halve the tank units, close barracks and pay a smaller core on time.").all(&["force_review"]).not(&["srb_big_army"])
            .gives(&[R::Gain(E::Army, -8), R::Gain(E::Combat, 7), R::Gain(E::Income, 7), R::Group(G::Security, -6)]).lean(4),
        focus("srb_big_army", ARM, "Reserve Kept Ready", "users", 130, "Keep long service and large depots in case of another war.").all(&["force_review"]).not(&["srb_small_army"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 8), R::Gain(E::Readiness, 6), R::Gain(E::Income, -5)]),
        focus("srb_generals", ARM, "Generals Out of Politics", "medal", 140, "Retire commanders who act for a party and report to parliament.").any(&["srb_small_army", "srb_big_army"])
            .gives(&[R::Commander, R::Legitimacy(5), R::Group(G::Security, -5), R::World(2)]).lean(2),
        focus("srb_presevo", ARM, "Calm in the Presevo Valley", "peace", 150, "Withdraw special police and recruit local Albanians and Serbs together.").all(&["joint_command"])
            .gives(&[R::Law(S::CommunityPolicing), R::Unrest(-6), R::Heat(F::Balkans, -6)]).lean(4),
    ],
    spirits: &[
        spirit("srb_ruins", "Damage from the Bombing", "hammer", "Bridges, refineries and power stations were hit between March and June 1999.", &[(E::Income, -8), (E::Production, -2)], End::Open).opening(),
        spirit("srb_displaced", "Hundreds of Thousands Displaced", "suitcase", "Refugees from three wars live with relatives, in hotels and in barracks.", &[(E::PublicMood, -1), (E::Income, -3)], End::Open).opening(),
        spirit("srb_status_talks", "Status Talks", "chats", "Both republics and the United Nations mission discuss who will govern where.", &[(E::EnvoyEffect, 8), (E::InfluenceGain, 5), (E::Procurement, -4)], End::Years(8)),
    ],
    letters: &[
        letter("srb_podgorica", "Answer from Podgorica", "The Montenegrin government accepts equal votes, but asks to keep customs revenue and the foreign currency in use.", &[
            ("Accept both conditions", &[R::Unrest(-6), R::Gain(E::Income, -4), R::Party(-5)]),
            ("Offer customs revenue only", &[R::Unrest(3), R::Gain(E::Administration, 2), R::Legitimacy(2)]),
        ]),
        letter("srb_archive", "Request for Military Archives", "The tribunal asks for the war records of the general staff. Officers say that the papers were destroyed.", &[
            ("Search and hand them over", &[R::World(5), R::Legitimacy(4), R::Group(G::Security, -7)]),
            ("Support the officers", &[R::World(-5), R::Group(G::Security, 6), R::Legitimacy(-3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("srb_cars", ECO, "Partner for Kragujevac", "truck", 190, "Find a foreign partner for the car and arms town in central Serbia.").all(&["srb_banks"]).needs(&[C::Finished(14), C::Legitimacy(45)])
            .gives(&[R::Factory(Good::Vehicles), R::Group(G::Labour, 6), R::Gain(E::Income, 5), R::Gain(E::Cash, -25)]).lean(4),
        focus("srb_corridor", ECO, "Motorway and Rail Corridor", "path", 200, "Complete the route from Hungary to Greece and Bulgaria.").any(&["srb_banks", "srb_farm_exports"]).needs(&[C::Finished(17)])
            .gives(&[R::Tech("trunk_routes"), R::Gain(E::Income, 9), R::Toward("GRC", 4), R::Gain(E::Cash, -35)]).lean(4),
        focus("srb_emigrants", SOC, "Ties with the Diaspora", "envelope", 140, "Offer votes, bank accounts and research posts to citizens abroad.").all(&["srb_doctors"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Income, 7), R::Gain(E::Research, 2), R::Toward("DEU", 3)]),
        focus("srb_truth", STA, "Commission on the Wars", "book", 180, "Collect testimony from all sides about the wars of the 1990s.").any(&["srb_courts", "srb_ballot", "srb_loyal"]).not(&["srb_heroes"]).needs(&[C::Finished(16)])
            .gives(&[R::Toward("BIH", 8), R::Toward("HRV", 8), R::Legitimacy(4), R::Group(G::Faith, -6), R::Unrest(4)]),
        focus("srb_heroes", STA, "Honour for War Veterans", "medal", 130, "Pay pensions and build memorials without asking about the conduct of units.").any(&["srb_courts", "srb_ballot", "srb_loyal"]).not(&["srb_truth"]).needs(&[C::Finished(16)])
            .gives(&[R::Party(8), R::Group(G::Security, 7), R::Toward("BIH", -7), R::Toward("HRV", -6)]),
        focus("srb_union_rules", WOR, "Application to the Union", "users_three", 210, "Ask for membership of the European Union once courts and accounts are sound.").all(&["srb_europe"]).open(&[C::Elected]).needs(&[C::Finished(18), C::Friend("DEU", 20)])
            .gives(&[R::JoinOrg("eu"), R::Gain(E::Administration, 5), R::Toward("DEU", 5)]).lean(6),
        focus("srb_region", WOR, "Balkan Free Trade", "handshake", 170, "Remove tariffs among the states that once shared one market.").all(&["srb_kosovo"]).needs(&[C::Finished(15)])
            .gives(&[R::Offer("BIH", Pact::Trade), R::Offer("MKD", Pact::Trade), R::Offer("HRV", Pact::Trade), R::Gain(E::Income, 5)]).lean(4),
        focus("srb_neutral", ARM, "Neutrality by Law", "shield", 160, "Join no military bloc and train with partners on every side.").all(&["srb_generals"]).needs(&[C::Finished(19)])
            .gives(&[R::Gain(E::EnvoyEffect, 7), R::Gain(E::Readiness, 6), R::Toward("RUS", 4), R::Toward("AUT", 4)]),
    ],
    spirits: &[],
    letters: &[],
};
