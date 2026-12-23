//! Saudi Arabia. Background: the largest known oil reserves, an ageing leadership, an
//! absolute monarchy resting on family, clergy and handouts, a very young population,
//! many foreign workers, desert farming on ancient water, and a tense Gulf.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "SAU",
    motto: "Under the sand, everything; above it, plans",
    limbs: ["The Wells", "Faith and Family", "The Throne", "The Peninsula and Beyond", "The Desert Shield"],
    trunk: [
        local("When Oil Was Nine Dollars", "It was only two years ago. The treasury still wakes at night.", &[]),
        local("Air Conditioning for Everyone", "Forty-five degrees outside, sixteen in the mall.", &[]),
        local("Wheat in the Sand", "Green circles, seen from the air. The water is ten thousand years old.", &[]),
        local("Plastic, Not Just Petrol", "The same barrel, sold as garden chairs, is worth three.", &[R::Factory(Good::Chemicals)]),
        local("The Open Audience", "Any citizen may come and ask. Most ask for land.", &[]),
        local("Officials Before Noon", "An experiment in arriving at work.", &[]),
        local("The Gift from the Well", "No tax, free clinics, cheap petrol, few questions.", &[]),
        local("The Kingdom Receives", "Marble halls, cardamom coffee, very soft carpets.", &[]),
        local("The Two Holy Cities", "Two million guests a year, and every one goes home to talk.", &[R::Region("south_asia", 2), R::Region("north_africa", 2)]),
        local("Ears in the Bazaar", "Gossip, graded by reliability.", &[R::Service(B::HumanSources, 5)]),
        local("Hangars Full of Boxes", "The aircraft are superb. Somebody should learn to fly them.", &[]),
        local("One Command, Many Cousins", "Three services, each with its own prince.", &[]),
    ],
    late: super::late::SAU,
    own: &[
        focus("sau_1", ECO, "Swing the Market", "lightning", 130, "Turn one valve and traders on four continents stop chewing.").all(&["growth_compact"])
            .gives(&[R::Spirit("sau_swing"), R::Factory(Good::Oil)]).lean(12),
        focus("sau_high_price", ECO, "Dear Oil", "trend_up", 100, "Pump less, earn more, apologise in English.").all(&["sau_1"]).not(&["sau_full_taps"])
            .gives(&[R::Gain(E::Income, 16), R::Toward("USA", -8), R::Toward("JPN", -6), R::Toward("RUS", 6), R::Toward("IRN", 5)]),
        focus("sau_full_taps", ECO, "Open Every Tap", "drop", 100, "Sell so much that the rivals run out of patience, and money.").all(&["sau_1"]).not(&["sau_high_price"])
            .gives(&[R::Factory(Good::Oil), R::Factory(Good::Oil), R::Toward("USA", 8), R::Toward("IRN", -10), R::Toward("RUS", -8)]),
        focus("sau_sea_water", ECO, "Drink the Sea", "waves", 160, "A river, made by machine, runs uphill to the capital.").all(&["energy_security"])
            .gives(&[R::Tech("drip_irrigation"), R::Project("desalination_works"), R::Gain(E::FoodCapacity, 4)]).lean(8),
        focus("sau_gas_law", ECO, "Invite the Drillers Back", "handshake", 130, "Nationalised in one generation, invited to dinner in the next.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Treaty("USA", D::Energy, D::Investment), R::Tech("horizontal_drilling")]),
        focus("sau_beyond", ECO, "A Vision without Oil", "eye", 200, "Every consultant in London is suddenly in Riyadh.").any(&["sau_high_price", "sau_full_taps", "export_offensive"]).needs(&[C::Year(2010)])
            .gives(&[R::Spirit("sau_vision"), R::Factory(Good::Services), R::Factory(Good::Machinery), R::Gain(E::Cash, -50)]).lean(8),
        focus("sau_line_city", ECO, "A City Drawn with a Ruler", "buildings", 220, "No cars, no streets, no residents yet.").all(&["sau_beyond"]).needs(&[C::Year(2018)])
            .gives(&[R::Project("great_port"), R::Tech("modular_construction"), R::Gain(E::Prestige, 6), R::Gain(E::Cash, -60)]),
        focus("sau_sun_export", ECO, "Export the Afternoon", "leaf", 200, "The other thing the desert has too much of.").all(&["sau_sea_water"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("cheap_solar"), R::Tech("green_hydrogen"), R::Gain(E::EnergyCapacity, 7)]),
        mission("sau_barrel_king", ECO, "The World's Filling Station", "gas_pump", "Bring the oil industry to level fifty-two and sell more abroad than you buy.").all(&["sau_1"])
            .needs(&[C::Industry(Good::Oil, 52), C::Exports(Good::Oil)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::InfluenceGain, 5)]),
        focus("sau_local_jobs", SOC, "Local Hands", "hard_hat", 130, "Behind every desk a foreigner, beside every desk a cousin. Swap them.").all(&["social_contract"]).not(&["sau_guest_hands"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Law(S::ClosedBorders), R::Group(G::Business, -7), R::Unrest(-4)]).lean(4),
        focus("sau_guest_hands", SOC, "Rights for the Guests", "handshake", 130, "They built the towers. Give back their passports.").all(&["social_contract"]).not(&["sau_local_jobs"])
            .gives(&[R::Law(S::OfficialUnions), R::World(4), R::Factory(Good::Consumer), R::Group(G::Business, -4), R::Region("south_asia", 3)]),
        focus("sau_clergy", SOC, "The Old Bargain", "book", 100, "The family rules, the scholars bless, and nobody opens a cinema.").all(&["social_contract"]).not(&["sau_cinema"])
            .gives(&[R::Law(S::FaithSchools), R::Group(G::Faith, 10), R::Loyalty(6), R::Group(G::Professionals, -5), R::Wing(Wing::OldGuard, 6)]),
        focus("sau_cinema", SOC, "Popcorn in Riyadh", "television", 140, "First the cinema, then the concert, then the girl who drives home from it.").all(&["social_contract"]).not(&["sau_clergy"])
            .gives(&[R::Spirit("sau_loosening"), R::Group(G::Faith, -11), R::Group(G::Professionals, 8), R::Wing(Wing::Reform, 7), R::Letter("sau_fatwa", 150)]),
        focus("sau_women_drive", SOC, "Women at the Wheel", "steering_wheel", 120, "Eight hundred thousand foreign chauffeurs hold their breath.").any(&["sau_cinema", "sau_beyond"]).needs(&[C::Year(2005)])
            .gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 5), R::Group(G::Faith, -6), R::Gain(E::PublicMood, 1)]),
        focus("sau_scholars", SOC, "A Hundred Thousand Scholarships", "graduation", 150, "They leave with a suitcase and return with questions.").any(&["sau_clergy", "sau_cinema"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 4), R::Tech("open_universities")]),
        focus("sau_allegiance", STA, "The Council of Allegiance", "users_four", 130, "Thirty-five princes, one ballot box, no microphones.").all(&["open_government"]).open(&[C::Rule(&[Regime::AbsoluteMonarchy])]).not(&["sau_one_heir"])
            .gives(&[R::Succession(25), R::Wing(Wing::Centre, 6), R::Loyalty(5)]).lean(8),
        focus("sau_one_heir", STA, "One Heir, One Hotel", "crown", 110, "Several cousins are invited to a very comfortable hotel and asked for their account numbers.").all(&["open_government"]).open(&[C::Rule(&[Regime::AbsoluteMonarchy])]).not(&["sau_allegiance"])
            .gives(&[R::Gain(E::Cash, 50), R::Succession(12), R::Loyalty(-10), R::Wing(Wing::Reform, 8), R::Group(G::Business, -7), R::Infamy(3)]),
        focus("sau_shura", STA, "A Council with Questions", "chats", 140, "Appointed members begin to ask the ministers things. Politely.").any(&["sau_allegiance", "sau_one_heir"]).open(&[C::Unelected])
            .gives(&[R::Law(S::ApprovedLists), R::Legitimacy(8), R::Group(G::Professionals, 5)]),
        focus("sau_charter", STA, "A Crown and a Charter", "scroll", 190, "The king reigns, the chamber argues. Other crowns have survived it.").all(&["sau_shura"]).open(&[C::Rule(&[Regime::AbsoluteMonarchy])]).needs(&[C::Year(2008), C::Legitimacy(45)])
            .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Loyalty(-14), R::Unrest(5)]).lean(-14),
        focus("sau_first_vote", STA, "The First Campaign Tents", "megaphone", 110, "Candidates serve lamb. The one with the best lamb leads the polls.").open(&[C::Elected])
            .gives(&[R::Legitimacy(10), R::Law(S::LicensedPress), R::Spirit("sau_new_house")]).lean(12),
        focus("sau_colonels", STA, "The House Falls", "siren", 80, "The portraits come down in one night. The oil flows on.").open(&[C::Rule(&[Regime::Military, Regime::Theocracy, Regime::Personalist, Regime::SingleParty])])
            .gives(&[R::Law(S::NationalPolice), R::Loyalty(10), R::Unrest(-6), R::Toward("USA", -8)]),
        focus("sau_2", WOR, "Custodian Diplomacy", "handshake", 120, "A quiet lunch in Jeddah has ended several wars and started one or two.").all(&["foreign_service"])
            .gives(&[R::Region("middle_east", 6), R::Talks(F::Levant, 10), R::Gain(E::EnvoyEffect, 6)]).lean(10),
        focus("sau_peace_plan", WOR, "Land for Peace", "dove", 150, "One page, two states, twenty-two signatures.").all(&["sau_2"]).not(&["sau_quiet_friend"])
            .gives(&[R::Talks(F::Levant, 20), R::Heat(F::Levant, -12), R::Gain(E::Prestige, 6), R::Toward("USA", 5)]).lean(5),
        focus("sau_quiet_friend", WOR, "The Enemy of My Enemy", "eye_slash", 140, "Meetings that did not happen, in a hotel that was not booked.").all(&["sau_2"]).not(&["sau_peace_plan"])
            .gives(&[R::Foothold("ISR", 14), R::Service(B::Signals, 10), R::Toward("IRN", -8), R::Group(G::Faith, -6), R::Region("middle_east", -2)]),
        focus("sau_gulf_calm", WOR, "Tea with Tehran", "handshake", 140, "Two neighbours, one gulf, forty years of slammed doors.").all(&["summit_circuit"]).not(&["sau_gulf_rival"])
            .gives(&[R::Toward("IRN", 14), R::Heat(F::Gulf, -14), R::Talks(F::Gulf, 14), R::Embassy("IRN")]).lean(2),
        focus("sau_gulf_rival", WOR, "Hold the Line in the Gulf", "shield", 120, "Every quarrel from Beirut to Aden has two paymasters.").all(&["summit_circuit"]).not(&["sau_gulf_calm"])
            .gives(&[R::Rivalry("IRN"), R::Heat(F::Gulf, 10), R::Foothold("BHR", 14), R::Foothold("YEM", 10), R::Toward("USA", 8)]),
        mission("sau_peninsula", WOR, "One Peninsula", "map", "Hold five Middle Eastern states in the sphere.").all(&["sau_2"])
            .needs(&[C::Region("middle_east", 5)]).gives(&[R::Gain(E::Income, 6), R::Gain(E::InfluenceGain, 5), R::Region("middle_east", 4)]),
        focus("sau_look_east", WOR, "New Customers, Further East", "globe", 160, "The tankers turn left instead of right.").any(&["sau_high_price", "sau_gulf_calm", "sau_quiet_friend"]).needs(&[C::Year(2006)])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Treaty("CHN", D::Energy, D::Technology), R::Offer("IND", Pact::Trade), R::Toward("USA", -4)]),
        focus("sau_3", ARM, "Desert Shield Programme", "airplane", 160, "The best that money can buy, and then the spare parts.").all(&["force_review"])
            .gives(&[R::Gain(E::Air, 12), R::Treaty("USA", D::Investment, D::Arms), R::Gain(E::Procurement, 3)]).lean(8),
        focus("sau_american_roof", ARM, "Under a Friendly Roof", "shield_star", 130, "Their soldiers, our sand. The preachers are not amused.").all(&["sau_3"]).not(&["sau_own_shield"])
            .gives(&[R::Offer("USA", Pact::Alliance), R::Group(G::Faith, -8), R::Toward("IRN", -6)]),
        focus("sau_own_shield", ARM, "Our Own Shield", "castle_turret", 170, "Wave the guests off at the airport. Then look at the horizon alone.").all(&["sau_3"]).not(&["sau_american_roof"])
            .gives(&[R::Law(S::NationalService), R::Factory(Good::Arms), R::Gain(E::Army, 9), R::Group(G::Faith, 5), R::Toward("USA", -5)]),
        focus("sau_border_war", ARM, "The Wall in the South", "barricade", 150, "Nine hundred kilometres of sand, sensors and second thoughts.").any(&["sau_american_roof", "sau_own_shield"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Service(B::Analysis, 8), R::Commander]),
        focus("sau_drones", ARM, "Roof against Small Things", "drone", 200, "A cheap toy can stop half the world's oil. Catch it.").all(&["sau_border_war"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("missile_defence"), R::Tech("drone_nets"), R::Gain(E::Combat, 3)]),
    ],
    spirits: &[
        spirit("sau_lean_years", "Lean Years", "trend_down", "The price fell, and with it the marble budget.", &[(E::Income, -8)], End::Years(4)).opening(),
        spirit("sau_swing", "Hand on the Valve", "gauge", "Nobody hangs up on you.", &[(E::InfluenceGain, 6), (E::Income, 6)], End::While(C::Exports(Good::Oil))),
        spirit("sau_vision", "The Vision", "eye", "There is an app, a logo and a deadline.", &[(E::Production, 3), (E::Income, 6)], End::Years(12)),
        spirit("sau_loosening", "The Loosening", "music", "Someone laughed in the food hall, and nothing happened.", &[(E::PublicMood, 1), (E::Income, 6)], End::Years(12)),
        spirit("sau_new_house", "A House with Windows", "house", "The debates run until the dawn prayer.", &[(E::PublicMood, 1), (E::EnvoyEffect, 6)], End::While(C::Elected)),
    ],
    letters: &[
        letter("sau_fatwa", "A Sermon Against the Screen", "A popular preacher tells a full mosque that the cinema is a door to ruin.", &[
            ("Invite him to court", &[R::Group(G::Faith, 5), R::Gain(E::Influence, -8)]),
            ("Take away his microphone", &[R::Group(G::Faith, -7), R::Unrest(5), R::Wing(Wing::Reform, 5)]),
        ]),
    ],
};
