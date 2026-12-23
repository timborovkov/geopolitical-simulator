//! United Kingdom. Background: a large finance and services economy, old industrial towns
//! in decline, new devolved assemblies, North Sea output near its peak, and an old habit
//! of standing between Europe and America.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "GBR",
    motto: "A bridge, an island, or something new",
    limbs: ["City and Industry", "Towns and Services", "Westminster", "Europe and the Ocean", "The Forces"],
    trunk: [
        local("Prudence with a Purpose", "Rules for borrowing first, promises second. The Treasury has waited years to say this.", &[]),
        local("After the North Sea", "The platforms will not pump for ever. Plan the next supply while the last one still pays.", &[]),
        local("Farms Fit for the Shelf", "A bad decade of animal disease ends with cleaner farms and shorter lorry journeys.", &[R::Group(G::Farmers, 6)]),
        local("The City Sells the World", "Law, insurance, music and money: put the invisible exports on a visible stand.", &[R::Factory(Good::Services)]),
        local("Freedom of Information", "Files open, ministers wince, trust creeps upwards.", &[R::Group(G::Civic, 4)]),
        local("A Delivery Unit", "A small room near the prime minister counts what was promised and what arrived.", &[]),
        local("New Deal for the Young", "Training or work for everyone leaving school. No fifth option.", &[R::Group(G::Labour, 4)]),
        local("Our Man, and Woman, Abroad", "New posts in the places the old maps left out.", &[]),
        local("Commonwealth Weekend", "Fifty governments, one country house, very long dinners.", &[R::Region("africa", 2)]),
        local("The Listening Hill", "Mathematicians, antennas and a great deal of tea.", &[]),
        local("Strategic Defence Review", "Lighter, faster, further away. And cheaper, says the Treasury.", &[]),
        local("One Joint Headquarters", "Three proud services under one flat roof.", &[]),
    ],
    late: super::late::GBR,
    own: &[
        // City and industry
        focus("gbr_1", ECO, "Third Way", "scales", 100, "Neither the old left nor the old right: markets that pay for schools.").all(&["growth_compact"])
            .open(&[C::Elected]).gives(&[R::Spirit("gbr_third_way"), R::Wing(Wing::Centre, 6)]).lean(12),
        focus("gbr_light_touch", ECO, "Light Touch", "trend_up", 130, "Fewer inspectors, taller towers. The money comes at once; the bill may come later.").all(&["gbr_1"]).not(&["gbr_works"])
            .gives(&[R::Law(S::FreeMarket), R::Spirit("gbr_big_bang"), R::Group(G::Business, 8), R::Letter("gbr_bank", 1100)]).lean(8),
        focus("gbr_works", ECO, "Workshops Again", "wrench", 150, "Bring making back to the towns that remember how.").any(&["gbr_1", "gbr_martial"]).not(&["gbr_light_touch"])
            .gives(&[R::Law(S::SocialMarket), R::Factory(Good::Machinery), R::Factory(Good::Vehicles), R::EndSpirit("gbr_towns"), R::Group(G::Labour, 8), R::Group(G::Business, -4)]),
        focus("gbr_offshore_wind", ECO, "Wind on the Shallow Banks", "wind", 160, "The North Sea has one more harvest. It is noisy and free.").all(&["energy_security"])
            .gives(&[R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 5), R::Law(S::CleanAir)]),
        focus("gbr_science", ECO, "White Heat, Second Attempt", "atom", 140, "Laboratories next to lecture halls next to cheap offices.").any(&["export_offensive", "gbr_works"])
            .gives(&[R::Gain(E::Research, 4), R::Project("science_city")]),
        mission("gbr_drugs", ECO, "Medicine Cabinet of the World", "pill", "Sell more medicines abroad than the country buys.").all(&["gbr_science"])
            .needs(&[C::Exports(Good::Pharma), C::Industry(Good::Pharma, 8)]).gives(&[R::Gain(E::Income, 6), R::Tech("targeted_therapies"), R::Gain(E::Prestige, 3)]),
        focus("gbr_after_crash", ECO, "Never Again on Their Terms", "bank", 180, "Split the banks, sort the books, and put a lid on the bonus pool.").all(&["gbr_light_touch"]).needs(&[C::Year(2008)])
            .gives(&[R::EndSpirit("gbr_big_bang"), R::Gain(E::Income, 8), R::Group(G::Business, -6), R::Gain(E::Approval, 4)]),
        focus("gbr_northern", ECO, "Rails to the North", "train", 200, "A country is smaller when the trains are faster.").any(&["gbr_works", "gbr_science"]).needs(&[C::Year(2010), C::DebtBelow(110)])
            .gives(&[R::Project("rail_network"), R::Gain(E::Production, 2), R::EndSpirit("gbr_towns"), R::Unrest(-4)]),
        // Towns and services
        focus("gbr_2", SOC, "Cool Britannia", "music", 75, "Guitars, films and a very large dome. The dome is not the good part.").all(&["social_contract"])
            .gives(&[R::World(3), R::Gain(E::Prestige, 3), R::Factory(Good::Services)]),
        focus("gbr_hospitals", SOC, "Rebuild the Wards", "first_aid", 160, "New beds, more nurses, shorter corridors to wait in.").all(&["social_contract"])
            .gives(&[R::Law(S::UniversalCare), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, 6), R::Gain(E::Cash, -25)]),
        focus("gbr_melting_pot", SOC, "Open Door, Open Till", "door_open", 110, "Plumbers, coders and cooks arrive with one suitcase each.").all(&["gbr_2"]).not(&["gbr_borders"])
            .gives(&[R::Law(S::OpenDoor), R::Spirit("gbr_newcomers"), R::Group(G::Faith, -5)]).lean(4),
        focus("gbr_borders", SOC, "Points at the Port", "barricade", 110, "Fewer arrivals, more forms, happier back benches.").all(&["gbr_2"]).not(&["gbr_melting_pot"])
            .gives(&[R::Law(S::SkilledEntry), R::Group(G::Faith, 7), R::Group(G::Labour, 4), R::Group(G::Business, -4)]),
        focus("gbr_good_friday", SOC, "The Quiet Streets", "peace", 120, "Watchtowers come down one by one. Old enemies share an office and a kettle.").all(&["civil_service"])
            .open(&[C::Elected]).gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-6), R::Gain(E::Prestige, 4), R::Foothold("IRL", 12)]).lean(10),
        focus("gbr_long_lives", SOC, "The Hundred-Year Life", "heart", 190, "More pensioners than pupils. Work, care and housing are planned again.").any(&["gbr_hospitals", "gbr_melting_pot"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("telemedicine"), R::Gain(E::PublicMood, 1), R::Gain(E::Income, 5)]),
        // Westminster
        focus("gbr_devolution", STA, "Four Nations, One Kettle", "map", 120, "New assemblies get real money and real arguments.").all(&["open_government"]).not(&["gbr_strong_centre"])
            .open(&[C::Elected]).gives(&[R::Legitimacy(6), R::Unrest(-4), R::Wing(Wing::Reform, 5), R::Letter("gbr_vote", 2200)]).lean(10),
        focus("gbr_strong_centre", STA, "One Parliament", "gavel", 110, "What was handed out can be handed back. Expect rain in the north.").all(&["open_government"]).not(&["gbr_devolution"])
            .gives(&[R::Gain(E::Administration, 5), R::Unrest(5), R::Wing(Wing::OldGuard, 6)]),
        focus("gbr_fair_votes", STA, "Fair Votes", "scales", 150, "Seats that match the ballots. Every safe seat is suddenly nervous.").all(&["gbr_devolution"])
            .open(&[C::Elected]).gives(&[R::Law(S::ProportionalBallot), R::Legitimacy(6)]).lean(-12),
        focus("gbr_martial", STA, "Emergency Powers Act", "siren", 60, "The chamber is closed. The kettle, for now, still works.").open(&[C::Unelected])
            .gives(&[R::Law(S::NationalPolice), R::Unrest(-8), R::World(-4), R::Loyalty(8)]),
        focus("gbr_council", STA, "A Council of the Realm", "crown", 120, "Peers, generals and two bishops advise. Nobody voted for any of them.").all(&["gbr_martial"]).open(&[C::Unelected])
            .gives(&[R::Spirit("gbr_realm"), R::Succession(15), R::Group(G::Civic, -8)]),
        focus("gbr_restoration", STA, "The Chamber Reopens", "door_open", 100, "Dust off the green benches and call an election.").all(&["gbr_martial"]).open(&[C::Unelected]).not(&["gbr_council"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 6), R::World(4)]).lean(12),
        // Europe and the ocean
        focus("gbr_3", WOR, "Bridge Across the Atlantic", "handshake", 110, "Explain Europe to Washington and Washington to Europe. Both will complain.").all(&["foreign_service"]).not(&["gbr_alone"])
            .gives(&[R::Toward("USA", 8), R::Toward("FRA", 6), R::Toward("DEU", 6), R::Cohesion(5)]).lean(12),
        focus("gbr_heart_europe", WOR, "At the Heart of Europe", "flag", 150, "Sit at the table where the rules are written, and stay until the coffee.").all(&["gbr_3"]).not(&["gbr_ocean"])
            .open(&[C::Bloc(BlocKind::Economic)]).gives(&[R::Spirit("gbr_single_market"), R::Cohesion(8), R::Law(S::OpenTrade), R::Letter("gbr_referendum", 3000)]),
        focus("gbr_ocean", WOR, "The Special Relationship", "handshake", 150, "Closer to one capital, five hours further from the others.").all(&["gbr_3"]).not(&["gbr_heart_europe"])
            .open(&[C::Ally("USA")]).gives(&[R::Treaty("USA", D::Intelligence, D::Technology), R::Toward("FRA", -6), R::Service(B::Signals, 10)]).lean(4),
        focus("gbr_alone", WOR, "Splendid Isolation", "sailboat", 140, "No permanent friends, a permanent harbour and a very good navy.").any(&["gbr_strong_centre", "gbr_council"]).not(&["gbr_3"])
            .gives(&[R::Spirit("gbr_island"), R::Law(S::ManagedTrade), R::Toward("DEU", -8), R::Toward("FRA", -8)]),
        focus("gbr_commonwealth", WOR, "Commonwealth of Business", "globe", 140, "Old ties, new contracts and rather less brass.").all(&["summit_circuit"])
            .gives(&[R::Offer("IND", Pact::Trade), R::Offer("ZAF", Pact::Trade), R::Region("south_asia", 3)]),
        mission("gbr_family", WOR, "Family Photograph", "users_three", "Hold trade agreements with five powers at once.").all(&["gbr_commonwealth"])
            .needs(&[C::TradePartners(5)]).gives(&[R::Gain(E::Income, 6), R::Gain(E::Influence, 30)]),
        focus("gbr_debt_relief", WOR, "Drop the Debt", "hand_heart", 120, "Pop stars and finance ministers agree for one long weekend.").any(&["summit_circuit", "gbr_2"])
            .gives(&[R::Region("africa", 5), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -20)]).lean(5),
        mission("gbr_aid_circle", WOR, "Friends South of the Desert", "map_pin", "Bring three African states into the sphere.").all(&["gbr_debt_relief"])
            .needs(&[C::Region("africa", 3)]).gives(&[R::Gain(E::EnvoyEffect, 8), R::Gain(E::Prestige, 5)]),
        focus("gbr_new_deal", WOR, "A New Place in the World", "compass", 220, "Twenty years of arguments settle into a policy people can live with.").any(&["gbr_heart_europe", "gbr_ocean", "gbr_alone"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::EnvoySlots, 1), R::World(4)]),
        // Forces
        focus("gbr_carriers", ARM, "Two Carriers", "anchor", 200, "Four acres of deck each. The aircraft will follow, eventually.").all(&["force_review"]).not(&["gbr_peacekeepers"])
            .gives(&[R::Gain(E::Navy, 12), R::Tech("carrier_groups"), R::Gain(E::Procurement, -3)]),
        focus("gbr_peacekeepers", ARM, "Blue Berets First", "dove", 120, "An army built for bridges, clinics and road blocks.").all(&["force_review"]).not(&["gbr_carriers"])
            .gives(&[R::Talks(F::Balkans, 12), R::Heat(F::Balkans, -12), R::Gain(E::Procurement, 5), R::Gain(E::Prestige, 3)]).lean(4),
        focus("gbr_quiet_service", ARM, "The Firm Goes Digital", "fingerprint", 140, "Less trench coat, more keyboard.").all(&["listening_posts"])
            .gives(&[R::Service(B::CounterIntelligence, 10), R::Tech("cyber_defence"), R::Commander]),
        focus("gbr_deep_boats", ARM, "The Silent Deep", "waves", 210, "Someone is always at sea, and nobody knows where.").any(&["gbr_carriers", "gbr_quiet_service"]).needs(&[C::Year(2010)])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 8), R::Doctrine(Doctrine::Firepower)]),
    ],
    spirits: &[
        spirit("gbr_towns", "Towns Left Behind", "house", "The mills closed twenty years ago. Nothing opened.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("gbr_third_way", "The Third Way", "scales", "Markets and schools, and speeches about both.", &[(E::PublicMood, 1), (E::Income, 6)], End::Years(8)),
        spirit("gbr_big_bang", "Money Never Sleeps", "chart_line_up", "Every bank in the world wants a desk by the river.", &[(E::Income, 16), (E::PublicMood, -1)], End::Years(12)),
        spirit("gbr_newcomers", "City of Newcomers", "globe", "Three hundred languages on one bus.", &[(E::Research, 3), (E::Income, 6)], End::Years(15)),
        spirit("gbr_realm", "Order of the Realm", "crown", "Quiet streets and careful newspapers.", &[(E::Covert, 10), (E::PublicMood, -1)], End::Rule),
        spirit("gbr_single_market", "Single Market Champion", "package", "Lorries cross the Channel without stopping.", &[(E::Income, 12), (E::InfluenceGain, 3)], End::While(C::Bloc(BlocKind::Economic))),
        spirit("gbr_island", "Island Nation", "sailboat", "The Channel is wide when you want it to be.", &[(E::Covert, 8), (E::Combat, 3), (E::Income, -6)], End::Years(12)),
    ],
    letters: &[
        letter("gbr_bank", "A Bank Runs Out of Money", "Queues form outside a high-street bank on a Friday afternoon. The chancellor wants an answer before Monday.", &[
            ("Guarantee every deposit", &[R::Gain(E::Cash, -50), R::Gain(E::Approval, 3), R::EndSpirit("gbr_big_bang")]),
            ("Let it fail", &[R::Gain(E::Approval, -6), R::Group(G::Business, -8), R::Unrest(5)]),
        ]),
        letter("gbr_vote", "Edinburgh Asks a Question", "The northern assembly wants a vote on leaving the union.", &[
            ("Offer more powers instead", &[R::Gain(E::Administration, -3), R::Unrest(-3), R::Gain(E::Cash, -10)]),
            ("Let them vote", &[R::Legitimacy(8), R::Unrest(6), R::Gain(E::Prestige, -2)]),
        ]),
        letter("gbr_referendum", "In or Out?", "Your own back benches demand a vote on Europe.", &[
            ("Refuse, and spend the credit", &[R::Party(-20), R::Gain(E::Influence, -15)]),
            ("Promise reform from inside", &[R::Cohesion(-6), R::Party(10), R::Wing(Wing::OldGuard, 5)]),
        ]),
    ],
};
