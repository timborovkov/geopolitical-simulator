//! India. Background: the largest electorate, a coalition government, a young population,
//! half-opened markets, a rising software trade, weak roads and power, recent nuclear tests
//! and an unsettled dispute over Kashmir.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "IND",
    motto: "A billion opinions, one election commission",
    limbs: ["Fields and Fibre", "A Billion People", "The House", "Non-Aligned, Mostly", "Mountains and Sea"],
    trunk: [
        local("Goodbye to the Permit", "Forty stamps to open a workshop. Try four.", &[]),
        local("Lights in the Village", "The poles were planted years ago. Now for the wire.", &[]),
        local("The Second Green Revolution", "Better seed, less water, and storage without rats.", &[R::Tech("drip_irrigation")]),
        local("The Export Zones", "Inside the fence the power stays on.", &[R::Factory(Good::Pharma)]),
        local("The Right to Know", "A postcard, ten rupees, and the ministry must answer.", &[R::Group(G::Civic, 5)]),
        local("The Steel Frame", "The old service keeps the country standing. And waiting.", &[]),
        local("A Hundred Days of Work", "Every village household may ask for a spade and a wage.", &[R::Group(G::Farmers, 5)]),
        local("The Diaspora's Embassy", "Twenty million cousins abroad, most of them with advice.", &[]),
        local("Friends in Every Camp", "Tea at eleven with one side, tea at four with the other.", &[R::Toward("ZAF", 4), R::Toward("BRA", 4)]),
        local("The Research Wing", "A small office that does not exist, with a canteen that does.", &[]),
        local("Lessons from the Heights", "The last war was fought at five thousand metres, uphill.", &[]),
        local("One Chief for Three Services", "Three chiefs agree that it is a fine idea for the other two.", &[]),
    ],
    late: super::late::IND,
    own: &[
        focus("ind_1", ECO, "Golden Quadrilateral", "path", 170, "Four cities, one road, countless cows.").all(&["growth_compact"])
            .gives(&[R::Tech("container_logistics"), R::Gain(E::Production, 2), R::Factory(Good::Vehicles)]).lean(8),
        focus("ind_2", ECO, "Silicon Subcontinent", "cpu", 140, "The world's telephones are answered here at three in the morning.").all(&["growth_compact"]).not(&["ind_swadeshi"])
            .gives(&[R::Spirit("ind_back_office"), R::Factory(Good::Services), R::Law(S::ManagedTrade)]).lean(12),
        focus("ind_swadeshi", ECO, "Spin It at Home", "t_shirt", 140, "The wheel on the flag was a spinning wheel once.").all(&["growth_compact"]).not(&["ind_2"])
            .gives(&[R::Law(S::SelfReliance), R::Factory(Good::Consumer), R::Factory(Good::Steel), R::Group(G::Labour, 6), R::Group(G::Business, -5)]),
        focus("ind_pharmacy", ECO, "Pharmacy of the Poor", "pill", 140, "The same tablet for a fiftieth of the price. Lawyers are travelling.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Pharma), R::Region("africa", 4), R::Toward("USA", -4), R::Tech("genome_mapping")]).lean(6),
        focus("ind_one_tax", ECO, "One Nation, One Tax", "receipt", 170, "Lorries spend more time at state borders than on the road.").any(&["ind_1", "ind_swadeshi"]).needs(&[C::Year(2008)])
            .gives(&[R::Law(S::ConsumptionTax), R::Gain(E::Income, 14), R::Gain(E::Administration, 3), R::Group(G::Business, -3)]),
        focus("ind_sun_deserts", ECO, "Deserts of Glass", "leaf", 190, "The one thing the Thar has plenty of is afternoon.").all(&["energy_security"]).needs(&[C::Year(2010)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 8), R::Law(S::GreenTransition)]),
        focus("ind_make", ECO, "Made in India", "factory", 200, "A lion made of cogs. It has to do more than pose.").any(&["ind_2", "ind_one_tax"]).needs(&[C::Year(2014)])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Machinery), R::Method(Good::Vehicles, PlantMethod::Automated)]),
        focus("ind_schools", SOC, "Every Girl in School", "student", 150, "Bicycles, toilets and a midday meal. It is not complicated, only large.").all(&["social_contract"])
            .gives(&[R::Law(S::NationalSchools), R::Gain(E::PublicMood, 1), R::Gain(E::Research, 2)]).lean(8),
        focus("ind_many_faiths", SOC, "Many Faiths, One Republic", "users_four", 120, "The founders wrote it down. Read it out again.").all(&["social_contract"]).not(&["ind_majority"])
            .gives(&[R::Unrest(-7), R::Legitimacy(6), R::Group(G::Faith, -4), R::Region("south_asia", 3)]),
        focus("ind_majority", SOC, "Politics of the Majority", "megaphone", 110, "It fills the squares. It also empties some streets, and the courts will remember.").all(&["social_contract"]).not(&["ind_many_faiths"])
            .gives(&[R::Party(20), R::Group(G::Faith, 10), R::Group(G::Civic, -10), R::Unrest(9), R::Legitimacy(-6), R::Region("south_asia", -4)]).lean(-4),
        focus("ind_identity", SOC, "A Number for Everyone", "fingerprint", 170, "A billion fingerprints, and for the first time a bank account.").any(&["ind_schools", "ind_many_faiths", "ind_majority"]).needs(&[C::Year(2009)])
            .gives(&[R::Tech("electronic_government"), R::Gain(E::Administration, 5), R::Gain(E::Income, 7)]),
        focus("ind_dividend", SOC, "The Young Republic", "users", 200, "Half the country is under twenty-five and wants a job by Monday.").any(&["ind_identity", "ind_schools"]).needs(&[C::Year(2012)])
            .gives(&[R::Spirit("ind_youth"), R::Law(S::OpenUniversities)]),
        focus("ind_vaccines", SOC, "The Last Case of Polio", "first_aid", 150, "Two million volunteers with cool boxes walk to the last house.").all(&["ind_schools"])
            .gives(&[R::Tech("universal_vaccination"), R::Project("vaccine_programme"), R::Gain(E::Prestige, 5)]),
        focus("ind_coalition", STA, "Twenty-Four Parties, One Sofa", "handshake", 100, "Government by telephone call.").all(&["open_government"]).open(&[C::Elected]).not(&["ind_strong_centre"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Legitimacy(4), R::Wing(Wing::Centre, 6)]).lean(6),
        focus("ind_strong_centre", STA, "A Decisive Centre", "gavel", 120, "Delhi decides, the states applaud, some of them loudly.").all(&["open_government"]).not(&["ind_coalition"])
            .gives(&[R::Gain(E::Administration, 6), R::Party(8), R::Unrest(4), R::Law(S::Gendarmerie)]),
        focus("ind_midnight_order", STA, "The Order Signed at Midnight", "siren", 60, "It happened once before. The printers know the font.").open(&[C::Unelected])
            .gives(&[R::Spirit("ind_emergency"), R::Unrest(-8), R::World(-6)]),
        focus("ind_ballot_returns", STA, "The Ballot Boxes Return", "scroll", 90, "Six hundred million voters have waited politely. Not all of them politely.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 8), R::World(5)]).lean(18),
        focus("ind_3", WOR, "Look East", "globe", 130, "The monsoon knew the way long ago.").all(&["foreign_service"])
            .gives(&[R::Region("southeast_asia", 5), R::Toward("JPN", 8), R::Offer("JPN", Pact::Trade), R::Toward("MMR", 8)]).lean(8),
        focus("ind_strategic_partner", WOR, "The World's Two Largest Democracies", "handshake", 150, "Fifty years of polite irritation come to an end.").all(&["foreign_service"]).not(&["ind_old_friend"]).open(&[C::Elected])
            .gives(&[R::Toward("USA", 14), R::Treaty("USA", D::Trade, D::Technology), R::Toward("CHN", -6), R::Toward("RUS", -4)]),
        focus("ind_old_friend", WOR, "The Friend in Moscow", "handshake", 130, "Old tanks, old songs, old favours.").all(&["foreign_service"]).not(&["ind_strategic_partner"])
            .gives(&[R::Offer("RUS", Pact::Alliance), R::Treaty("RUS", D::Trade, D::Arms), R::Toward("USA", -4)]),
        focus("ind_bus", WOR, "The Bus Across the Line", "steering_wheel", 150, "Grandmothers on both sides pack sweets.").all(&["summit_circuit"]).not(&["ind_hard_line"])
            .gives(&[R::Talks(F::Kashmir, 20), R::Heat(F::Kashmir, -14), R::Foothold("PAK", 8), R::Letter("ind_attack", 700)]).lean(4),
        focus("ind_hard_line", WOR, "No Talks Under Fire", "barricade", 110, "The gates close, the guns stay oiled, the valley waits.").all(&["force_review"]).not(&["ind_bus"])
            .gives(&[R::Heat(F::Kashmir, 12), R::Gain(E::Readiness, 12), R::Group(G::Security, 6), R::Party(8), R::Infamy(4)]),
        focus("ind_neighbourhood", WOR, "Neighbours First", "house", 150, "Dams, doctors and cricket pitches, with no lectures attached.").any(&["ind_bus", "ind_3"])
            .gives(&[R::Region("south_asia", 7), R::Foothold("BGD", 10), R::Foothold("NPL", 10)]),
        mission("ind_ocean", WOR, "The Ocean with Our Name", "waves", "Hold three South Asian states in the sphere.").all(&["ind_neighbourhood"])
            .needs(&[C::Region("south_asia", 3)]).gives(&[R::Gain(E::Navy, 6), R::Gain(E::InfluenceGain, 5)]),
        mission("ind_valley", WOR, "Snow Without Smoke", "mountains", "See the Kashmir dispute cool below thirty, or settled.").all(&["ind_bus"])
            .needs(&[C::Quiet(F::Kashmir, 30)]).gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Prestige, 8), R::Gain(E::Procurement, 4)]),
        focus("ind_voice_south", WOR, "Voice of the South", "megaphone", 200, "A hundred and thirty countries, one microphone.").any(&["ind_pharmacy", "ind_old_friend", "ind_strategic_partner"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::EnvoySlots, 1), R::World(4), R::Region("africa", 4)]),
        focus("ind_restraint", ARM, "Credible and Minimum", "scales", 110, "Never first, says the paper. The paper is signed.").all(&["force_review"]).not(&["ind_open_test"])
            .gives(&[R::Heat(F::Kashmir, -6), R::Toward("USA", 6), R::Toward("JPN", 6), R::Gain(E::Prestige, 3)]).lean(5),
        focus("ind_open_test", ARM, "Thunder in the Desert", "warning", 120, "Seismographs on four continents take an interest.").all(&["force_review"]).not(&["ind_restraint"])
            .gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Combat, 3), R::Heat(F::Kashmir, 10), R::Toward("USA", -10), R::Toward("JPN", -12), R::Infamy(5)]),
        focus("ind_carrier", ARM, "A Navy That Travels", "anchor", 190, "Built in Kochi, launched twice, finished eventually.").any(&["joint_command", "ind_restraint"])
            .gives(&[R::Gain(E::Navy, 12), R::Tech("missile_ships")]),
        focus("ind_mountain_corps", ARM, "The Mountain Corps", "mountains", 150, "Oxygen, mules and an extremely good road.").all(&["joint_command"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Army, 6), R::Commander, R::Toward("CHN", -4)]),
        focus("ind_moon", ARM, "A Cheap Ride to the Moon", "rocket_launch", 200, "For less than the price of a film about it.").any(&["ind_carrier", "ind_mountain_corps", "ind_make"]).needs(&[C::Year(2008)])
            .gives(&[R::Tech("satellite_navigation"), R::Gain(E::Prestige, 7), R::Gain(E::Research, 3)]).lean(6),
    ],
    spirits: &[
        spirit("ind_permit", "The Permit Raj", "file_text", "The form has a form.", &[(E::Income, -6), (E::Production, -1)], End::Years(6)).opening(),
        spirit("ind_back_office", "The World's Back Office", "device_mobile", "Good morning, you are speaking to Kevin.", &[(E::Income, 12), (E::Research, 2)], End::Years(15)),
        spirit("ind_youth", "The Young Dividend", "users", "The queue outside the job fair has its own tea stalls.", &[(E::Production, 3), (E::PublicMood, 1)], End::Years(12)),
        spirit("ind_emergency", "The Emergency", "siren", "The trains run on time. Nobody writes about anything else.", &[(E::Covert, 10), (E::PublicMood, -2)], End::Rule),
    ],
    letters: &[
        letter("ind_attack", "Gunfire in the City", "Armed men have attacked a crowded station. The trail points across the border.", &[
            ("Share the evidence, keep talking", &[R::Talks(F::Kashmir, 6), R::Party(-10), R::Gain(E::Prestige, 5)]),
            ("Break off the talks", &[R::Heat(F::Kashmir, 14), R::Party(10), R::Gain(E::Readiness, 8)]),
        ]),
    ],
};
