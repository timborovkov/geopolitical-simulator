//! Kazakhstan. Background: a presidency that has grown strong by the constitution of
//! 1995 and the early election of January 1999, a capital moved to the steppe, a
//! pipeline from the Tengiz field to the Black Sea under construction, drilling in the
//! northern Caspian, a shrinking Aral Sea, a closed nuclear test site, and Russians and
//! Germans who are leaving.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "KAZ",
    motto: "Oil, steppe and a very strong presidency",
    limbs: ["Oil and Steppe", "Peoples and Health", "Astana", "Between Giants", "The Armed Forces"],
    trunk: [
        local("Tenge After the Float", "Keep prices steady after the currency was set free in 1999.", &[]),
        local("Ekibastuz Coal Power", "Repair the great coal plants and the lines that join north and south.", &[]),
        local("Wheat of the Virgin Lands", "Renew elevators, seed and machines on the northern grain farms.", &[R::Factory(Good::Grain)]),
        local("Metals to New Customers", "Sell copper, zinc and chrome beyond the old Soviet market.", &[]),
        local("Astana Public Reception", "Ministers hear citizens in the new capital on fixed days.", &[]),
        local("Smaller, Trained Ministries", "Cut offices and train young officials at home and abroad.", &[]),
        local("Pensions Paid on Time", "Clear arrears to pensioners in the towns of closed factories.", &[]),
        local("Many-Sided Diplomacy", "Keep missions of equal rank in Moscow, Beijing and Washington.", &[]),
        local("Asian Confidence Meetings", "Continue the security conference that the president proposed in 1992.", &[R::Region("eurasia", 3)]),
        local("Border Signals Service", "Watch the long southern borders for smugglers and armed groups.", &[]),
        local("Army of the Republic", "Turn units inherited from the Soviet army into national forces.", &[]),
        local("Four Regional Commands", "Divide the vast territory among four commands under one staff.", &[]),
    ],
    late: LATE,
    own: &[
        focus("kaz_3", ECO, "Caspian Oil Contracts", "drop", 150, "Review the state's share in Tengiz and in the new fields at sea.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("kaz_locked"), R::Factory(Good::Oil), R::Gain(E::Income, 4)]).lean(14),
        focus("kaz_foreign_oil", ECO, "Foreign Operators Welcome", "handshake", 140, "Guarantee contracts and taxes for foreign firms for thirty years.").all(&["kaz_3"]).not(&["kaz_state_oil"])
            .gives(&[R::Law(S::Concessions), R::Factory(Good::Oil), R::Toward("USA", 6), R::Gain(E::Income, 4), R::Letter("kaz_operators", 420)]).lean(4),
        focus("kaz_state_oil", ECO, "One National Oil Company", "factory", 170, "Merge the state's shares in one company that takes part in every field.").all(&["kaz_3"]).not(&["kaz_foreign_oil"])
            .gives(&[R::Law(S::NationalChampion), R::Loyalty(5), R::Gain(E::Income, 7), R::Toward("USA", -4), R::Group(G::Business, -4)]).lean(4),
        focus("kaz_fund", ECO, "Oil Fund for the Future", "vault", 150, "Save abroad what the treasury earns above a cautious oil price.").any(&["kaz_foreign_oil", "kaz_state_oil"]).not(&["kaz_build"])
            .gives(&[R::Spirit("kaz_savings"), R::Gain(E::Administration, 3), R::Gain(E::Cash, -20)]).lean(4),
        focus("kaz_build", ECO, "Oil Money for New Industry", "gear", 160, "Spend the oil income at home on plants, roads and the new capital.").any(&["kaz_foreign_oil", "kaz_state_oil"]).not(&["kaz_fund"])
            .gives(&[R::Factory(Good::Chemicals), R::Factory(Good::Machinery), R::Gain(E::Approval, 4), R::Gain(E::Cash, -40)]).lean(4),
        focus("kaz_pipes_west", ECO, "Pipelines Through Russia", "path", 170, "Finish the line to the Black Sea and send more oil through Russia.").all(&["energy_security"]).not(&["kaz_pipes_east"])
            .gives(&[R::Toward("RUS", 8), R::Gain(E::Income, 7), R::Tech("trunk_routes")]).lean(4),
        focus("kaz_pipes_east", ECO, "Pipeline to China", "arrows_left_right", 200, "Build a long line eastwards so that no neighbour can close every tap.").all(&["energy_security"]).not(&["kaz_pipes_west"])
            .gives(&[R::Toward("CHN", 9), R::Toward("RUS", -4), R::Gain(E::Income, 6), R::Gain(E::Cash, -30)]).lean(2),

        focus("kaz_peoples", SOC, "Assembly of Peoples", "users_three", 140, "Give Kazakhs, Russians, Germans, Uighurs and others a common forum.").all(&["social_contract"])
            .gives(&[R::EndSpirit("kaz_leaving"), R::Unrest(-4), R::Legitimacy(3)]).lean(12),
        focus("kaz_two_tongues", SOC, "Two Languages in Office", "book", 130, "Keep Russian beside Kazakh in schools, courts and offices.").all(&["kaz_peoples"]).not(&["kaz_kazakh_first"])
            .gives(&[R::Law(S::EqualRights), R::Unrest(-5), R::Toward("RUS", 5), R::Gain(E::Production, 1), R::Party(-3)]).lean(4),
        focus("kaz_kazakh_first", SOC, "Kazakh Language First", "flag", 150, "Move offices to Kazakh and invite Kazakhs from abroad to settle.").all(&["kaz_peoples"]).not(&["kaz_two_tongues"])
            .gives(&[R::Law(S::NationalSchools), R::Party(7), R::Legitimacy(4), R::Unrest(5), R::Toward("RUS", -6)]).lean(2),
        focus("kaz_semey", SOC, "Care for the Test Site Towns", "radioactive", 150, "Treat and compensate people around the closed Semipalatinsk test site.").any(&["kaz_two_tongues", "kaz_kazakh_first"])
            .gives(&[R::Gain(E::Prestige, 5), R::Gain(E::PublicMood, 1), R::Toward("JPN", 5), R::Gain(E::Cash, -20)]).lean(6),
        focus("kaz_aral", SOC, "Dam for the Northern Aral", "waves", 170, "Hold back the Syr Darya so that the northern part of the sea can fill.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 5), R::Gain(E::Prestige, 4), R::Toward("UZB", -3), R::Gain(E::Cash, -20)]).lean(6),

        focus("kaz_1", STA, "Order in the New Capital", "buildings", 130, "Finish ministries, homes and heating in Astana and publish the costs.").all(&["open_government"])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Prestige, 2), R::Gain(E::Cash, -15)]).lean(12),
        focus("kaz_parliament", STA, "Power Shared with Parliament", "scales", 200, "Free elections for a parliament that confirms and dismisses ministers.").all(&["kaz_1"]).not(&["kaz_leader", "kaz_party"]).open(&[C::Unelected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Legitimacy(9), R::World(5), R::Loyalty(-10)]),
        focus("kaz_leader", STA, "Lifelong Privileges", "crown", 130, "Give the first president immunity and a say in all affairs for life.").all(&["kaz_1"]).not(&["kaz_parliament", "kaz_party"]).open(&[C::Unelected])
            .gives(&[R::Loyalty(9), R::Succession(4), R::Unrest(5), R::World(-3), R::Legitimacy(-3)]).lean(4),
        focus("kaz_party", STA, "One Broad State Party", "users_four", 150, "Merge loyal parties and let them share posts and choose the next leader.").all(&["kaz_1"]).not(&["kaz_parliament", "kaz_leader"]).open(&[C::Unelected])
            .gives(&[R::Law(S::OnePartyRule), R::Succession(9), R::Loyalty(3), R::Gain(E::Administration, 3), R::World(-2)]).lean(2),
        focus("kaz_akims", STA, "Elected Governors", "map_pin", 160, "Let voters choose the governors whom the president appoints today.").any(&["kaz_parliament", "kaz_leader", "kaz_party"]).not(&["kaz_vertical"])
            .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-5), R::Legitimacy(4), R::Loyalty(-5)]),
        focus("kaz_vertical", STA, "Governors Named by Astana", "bank", 130, "Rotate governors every few years so that none builds his own power.").any(&["kaz_parliament", "kaz_leader", "kaz_party"]).not(&["kaz_akims"])
            .gives(&[R::Law(S::AppointedGovernors), R::Gain(E::Administration, 6), R::Loyalty(4), R::Unrest(3)]).lean(4),
        focus("kaz_bribes", STA, "Tenders Without Bribes", "detective", 150, "Publish tenders and try officials who sell licences.").all(&["civil_service"])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(6), R::Loyalty(-6), R::Gain(E::Income, 5)]).lean(2),
        focus("kaz_press", STA, "Independent Newspapers", "newspaper", 140, "Return licences and printing presses to papers closed since 1998.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Group(G::Civic, 8), R::Legitimacy(5), R::Party(-4)]).lean(10),

        focus("kaz_2", WOR, "Balance of Three Powers", "scales", 140, "Give Moscow, Beijing and Washington each a stake in the country's success.").all(&["foreign_service"])
            .gives(&[R::Toward("RUS", 4), R::Toward("CHN", 4), R::Toward("USA", 4), R::Gain(E::InfluenceGain, 5)]).lean(14),
        focus("kaz_eurasia", WOR, "Eurasian Customs Union", "users_three", 160, "Remove borders for trade with Russia, Belarus and Kyrgyzstan.").all(&["kaz_2"]).not(&["kaz_central_asia", "kaz_west"])
            .gives(&[R::Cohesion(5), R::Toward("RUS", 9), R::Offer("RUS", Pact::Trade), R::Toward("USA", -4), R::Gain(E::Income, 5)]).lean(4),
        focus("kaz_central_asia", WOR, "Union of Central Asia", "globe", 170, "Settle water, borders and tariffs with the southern neighbours first.").all(&["kaz_2"]).not(&["kaz_eurasia", "kaz_west"])
            .gives(&[R::Toward("UZB", 9), R::Toward("KGZ", 9), R::Toward("TKM", 5), R::Region("eurasia", 4), R::Toward("RUS", -3)]).lean(2),
        focus("kaz_west", WOR, "Partner of the West", "star", 160, "Seek investment, training and a voice in European institutions.").all(&["kaz_2"]).not(&["kaz_eurasia", "kaz_central_asia"])
            .gives(&[R::Toward("USA", 9), R::Toward("DEU", 6), R::Toward("GBR", 5), R::Toward("RUS", -7), R::Treaty("USA", D::Trade, D::Investment)]),
        focus("kaz_chinese_border", WOR, "Settled Border with China", "signature", 140, "Mark the border agreed in the 1990s and share the rivers that cross it.").any(&["kaz_eurasia", "kaz_central_asia", "kaz_west"])
            .gives(&[R::Toward("CHN", 9), R::Offer("CHN", Pact::Nonaggression), R::Party(-4), R::Gain(E::Income, 4)]).lean(4),
        focus("kaz_no_bombs", WOR, "Zone Without Nuclear Weapons", "peace", 150, "Persuade all of Central Asia to renounce nuclear arms, as this country did.").all(&["summit_circuit"])
            .gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Tension, -2), R::Toward("JPN", 4), R::Region("eurasia", 3)]).lean(6),
        mission("kaz_trusted", WOR, "Trusted by Every Neighbour", "globe", "Have four trade agreements and good relations with Russia and China.").all(&["kaz_2"])
            .needs(&[C::TradePartners(4), C::Friend("RUS", 40), C::Friend("CHN", 40)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 5)]),

        focus("kaz_collective", ARM, "Collective Security Treaty", "shield", 140, "Rely on the treaty with Russia for air defence and spare parts.").all(&["force_review"]).not(&["kaz_own_army"])
            .gives(&[R::Toward("RUS", 7), R::Gain(E::Air, 5), R::Gain(E::Procurement, 6), R::Cohesion(3)]).lean(4),
        focus("kaz_own_army", ARM, "Mobile Forces of Its Own", "parachute", 160, "Train light, fast units with instructors from several countries.").all(&["force_review"]).not(&["kaz_collective"])
            .gives(&[R::Doctrine(Doctrine::Manoeuvre), R::Gain(E::Combat, 6), R::Toward("TUR", 5), R::Toward("USA", 4), R::Gain(E::Cash, -20)]).lean(2),
        focus("kaz_caspian", ARM, "Caspian Patrol Boats", "boat", 160, "Guard platforms, pipelines and sturgeon with a small fleet at Aktau.").any(&["kaz_collective", "kaz_own_army"])
            .gives(&[R::Gain(E::Navy, 9), R::Gain(E::FoodCapacity, 2), R::Gain(E::Cash, -20)]).lean(4),
        focus("kaz_baikonur", ARM, "Baikonur Shared", "rocket", 180, "Train engineers and take part in launches from the leased cosmodrome.").all(&["joint_command"])
            .gives(&[R::Tech("satellite_imaging"), R::Toward("RUS", 4), R::Gain(E::Research, 3), R::Gain(E::Cash, -25)]).lean(4),
    ],
    spirits: &[
        spirit("kaz_locked", "Oil Far from the Sea", "path", "Oil must cross other states, and the first large export line is not finished.", &[(E::Income, -6)], End::Open).opening(),
        spirit("kaz_leaving", "Emigration of Skilled Workers", "suitcase", "Many Russians and Germans have left, among them engineers and doctors.", &[(E::Production, -2), (E::PublicMood, -1)], End::Open).opening(),
        spirit("kaz_savings", "National Oil Fund", "vault", "Savings abroad protect the budget from low oil prices.", &[(E::Income, 9), (E::InfluenceGain, 4)], End::Years(15)),
    ],
    letters: &[
        letter("kaz_operators", "Operators Ask for Delay", "The foreign operators at sea want two more years before the first oil and a larger share of the early profit.", &[
            ("Grant the delay", &[R::Toward("USA", 4), R::Gain(E::Income, -4), R::Legitimacy(-2)]),
            ("Charge them for it", &[R::Gain(E::Cash, 25), R::Toward("USA", -4), R::Party(3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("kaz_uranium", ECO, "Uranium for Civil Reactors", "atom", 180, "Mine uranium by solution and make fuel under inspection.").all(&["kaz_3"]).needs(&[C::Finished(15)])
            .gives(&[R::Factory(Good::Metals), R::Tech("advanced_reactors"), R::Toward("JPN", 4), R::Gain(E::Cash, -25)]).lean(4),
        focus("kaz_steppe_wind", ECO, "Wind on the Steppe", "wind", 180, "Place wind farms at the Dzungarian Gate and burn less coal.").any(&["kaz_fund", "kaz_build"]).needs(&[C::Finished(18)])
            .gives(&[R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 6), R::Gain(E::Prestige, 3), R::Gain(E::Cash, -30)]),
        focus("kaz_scholars", SOC, "Scholars Sent Abroad", "student", 160, "Pay for study at foreign universities if graduates return to work at home.").all(&["kaz_semey"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Research, 5), R::Gain(E::Administration, 3), R::Gain(E::Cash, -20)]).lean(6),
        focus("kaz_company_towns", SOC, "New Work in Company Towns", "house", 170, "Bring clinics and small firms to steppe towns with one employer.").any(&["kaz_semey", "kaz_aral"]).needs(&[C::Finished(16)])
            .gives(&[R::Unrest(-7), R::Group(G::Labour, 7), R::Gain(E::Production, 1), R::Gain(E::Cash, -25)]).lean(4),
        focus("kaz_handover", STA, "Orderly Change at the Top", "hourglass", 180, "Set down in law who takes over, and let the old circle keep its safety.").any(&["kaz_akims", "kaz_vertical"]).open(&[C::Unelected]).needs(&[C::Finished(17)])
            .gives(&[R::Succession(12), R::Legitimacy(4), R::Loyalty(-4)]).lean(6),
        focus("kaz_open_vote", STA, "A Contested Presidency", "check_circle", 190, "Let rivals stand without language tests and court bans.").all(&["kaz_press"]).open(&[C::Elected]).needs(&[C::Finished(17)])
            .gives(&[R::Law(S::OpenBallot), R::Legitimacy(8), R::World(4), R::Party(-5)]).lean(6),
        focus("kaz_mediator", WOR, "Neutral Ground for Talks", "chats", 160, "Offer Astana and Almaty to parties that cannot meet elsewhere.").any(&["kaz_chinese_border", "kaz_no_bombs"]).needs(&[C::Finished(16), C::Prestige(20)])
            .gives(&[R::Gain(E::Prestige, 7), R::Gain(E::EnvoyEffect, 6), R::World(3)]).lean(4),
        focus("kaz_silk_rail", WOR, "Rail from China to Europe", "train", 200, "Lay track and dry ports so that goods cross the continent in two weeks.").all(&["kaz_chinese_border"]).needs(&[C::Finished(19)])
            .gives(&[R::Project("rail_network"), R::Tech("container_logistics"), R::Gain(E::Income, 9), R::Gain(E::Cash, -35)]).lean(4),
        focus("kaz_blue_helmets", ARM, "First Peacekeeping Battalion", "peace", 150, "Train a battalion that can serve under the United Nations.").any(&["kaz_own_army", "kaz_collective"]).needs(&[C::Finished(14)])
            .gives(&[R::Commander, R::World(3), R::Gain(E::Combat, 4)]).lean(4),
    ],
    spirits: &[],
    letters: &[],
};
