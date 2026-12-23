//! Cuba. Background: a one-party state ten years after losing its main trade partner,
//! under a long United States embargo, with excellent doctors and schools, old machines,
//! sugar in decline and tourism rising.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "CUB",
    motto: "Eleven million people who can repair anything",
    limbs: ["Sugar and Sea", "Doctors and Neighbours", "The Revolution", "Friends and the North", "The People in Arms"],
    trunk: [
        local("After the Special Period", "The bicycle was not a hobby.", &[]),
        local("Twelve Hours of Light", "Everyone knows which half of the city is dark tonight.", &[]),
        local("Gardens on the Roof", "Lettuce between the parked cars. It feeds half the capital.", &[R::Tech("drip_irrigation")]),
        local("Rum, Cigars, Nickel", "Three things the world buys without asking questions.", &[R::Factory(Good::Metals)]),
        local("The Neighbourhood Meeting", "It starts at eight, or at nine, and everyone has a point of order.", &[]),
        local("Fewer Stamps for a Bicycle", "Sixteen offices agree that there are too many offices.", &[]),
        local("The Ration Book", "Small, brown and never quite enough. Nobody goes without it.", &[]),
        local("An Island with Embassies", "One small country, a hundred and eighty flagpoles.", &[]),
        local("The Non-Aligned Table", "A hundred delegations and nine-hour speeches.", &[R::Region("africa", 2)]),
        local("The Man in the Florida Café", "He orders one coffee and stays all day.", &[R::Service(B::HumanSources, 8)]),
        local("Count What Still Drives", "Tanks from the sixties, polished like the taxis.", &[]),
        local("War of All the People", "Every village has a plan, a tunnel and a cook.", &[]),
    ],
    late: super::late::CUB,
    own: &[
        focus("cub_2", ECO, "Special Period Recovery", "grains", 140, "The oxen may retire. Slowly.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("cub_special_period"), R::Factory(Good::Grain), R::Gain(E::FoodCapacity, 4)]).lean(16),
        focus("cub_tourists", ECO, "Sun for Sale", "suitcase", 130, "The waiter is a nuclear engineer. The tips are better.").all(&["growth_compact"])
            .gives(&[R::Factory(Good::Services), R::Factory(Good::Services), R::Spirit("cub_two_moneys"), R::Group(G::Civic, -2)]).lean(6),
        focus("cub_own_account", ECO, "On One's Own Account", "storefront", 150, "Barbers, plumbers and restaurants with twelve chairs exactly.").any(&["cub_2", "cub_tourists"]).not(&["cub_battle"])
            .gives(&[R::Law(S::GuidedMarket), R::Gain(E::Income, 12), R::Wing(Wing::Reform, 7), R::Loyalty(-4)]),
        focus("cub_battle", ECO, "The Battle of Ideas", "megaphone", 120, "Close the hairdressers. The Revolution will cut hair.").any(&["cub_2", "cub_tourists"]).not(&["cub_own_account"])
            .gives(&[R::Law(S::CommandEconomy), R::Law(S::SelfReliance), R::Loyalty(8), R::Wing(Wing::OldGuard, 7), R::Gain(E::PublicMood, 1)]),
        focus("cub_vaccine_lab", ECO, "The Island of Vaccines", "flask", 160, "The laboratory has no paint and three patents.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Pharma), R::Tech("genome_mapping"), R::Gain(E::Research, 4)]).lean(10),
        focus("cub_sugar_end", ECO, "Close the Mills", "factory", 130, "Half the mills stop. A whole way of life goes quiet at five in the afternoon.").any(&["cub_own_account", "cub_battle"])
            .gives(&[R::Gain(E::Income, 9), R::Unrest(4), R::Group(G::Farmers, -6), R::Law(S::OpenUniversities)]),
        focus("cub_one_currency", ECO, "One Coin for One Island", "coins", 170, "A doctor earns in one money and buys soap in another.").all(&["cub_tourists"]).needs(&[C::Year(2008)])
            .gives(&[R::EndSpirit("cub_two_moneys"), R::Gain(E::Income, 8), R::Gain(E::Approval, -4), R::Gain(E::Administration, 3)]),
        focus("cub_energy_revolution", ECO, "A New Bulb in Every Lamp", "lightbulb", 140, "Teenagers go from door to door with ten million light bulbs.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 5), R::Tech("wind_farms"), R::Law(S::GreenTransition)]).lean(4),
        focus("cub_deep_port", ECO, "The Port for Bigger Ships", "anchor", 200, "Deep water, new cranes and ninety miles of silence to the north.").any(&["cub_own_account", "cub_one_currency"]).needs(&[C::Year(2012)])
            .gives(&[R::Project("great_port"), R::Offer("BRA", Pact::Trade), R::Offer("CHN", Pact::Trade)]),
        focus("cub_1", SOC, "Doctors Without Embargo", "heart", 130, "They arrive with one bag and stay two years.").all(&["social_contract"])
            .gives(&[R::Region("africa", 4), R::Region("caribbean", 6), R::Region("latin_america", 4), R::Gain(E::Income, 5)]).lean(14),
        focus("cub_school_seas", SOC, "The School by the Sea", "student", 140, "A naval base becomes a medical school for the poorest villages of a continent.").all(&["cub_1"])
            .gives(&[R::Gain(E::EnvoyEffect, 10), R::Gain(E::Prestige, 5), R::Foothold("HTI", 12), R::Tech("open_universities")]),
        focus("cub_hurricane", SOC, "Two Million to Shelter", "wind", 110, "The storm kills more in Florida. The neighbours carried the grandmothers.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Administration, 4), R::Legitimacy(3)]).lean(4),
        focus("cub_music", SOC, "The Old Men with Guitars", "music", 90, "Ninety years old, and sold out in Amsterdam.").all(&["social_contract"])
            .gives(&[R::Gain(E::Prestige, 5), R::World(3), R::Factory(Good::Consumer)]),
        focus("cub_faith", SOC, "Christmas Is Allowed Again", "church", 100, "Christmas is a holiday again. The orishas never left.").any(&["cub_music", "cub_hurricane"])
            .gives(&[R::Group(G::Faith, 10), R::Unrest(-3), R::Toward("BRA", 4), R::Toward("FRA", 4)]),
        focus("cub_grey_island", SOC, "An Island Growing Old", "hourglass", 190, "The young are in Miami, Madrid and the queue.").any(&["cub_school_seas", "cub_faith"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("telemedicine"), R::Law(S::FamilyCare), R::Gain(E::PublicMood, 1)]),
        focus("cub_order_house", STA, "The Generation of the Beards", "crown", 110, "They came down from the mountains together. They do not intend to leave separately.").all(&["open_government"]).open(&[C::Rule(&[Regime::SingleParty])]).not(&["cub_new_faces"])
            .gives(&[R::Loyalty(10), R::Wing(Wing::OldGuard, 7), R::Succession(8), R::Group(G::Civic, -4)]),
        focus("cub_new_faces", STA, "Faces Under Sixty", "user", 130, "A minister born after the Revolution. Someone checks the date twice.").all(&["open_government"]).open(&[C::Rule(&[Regime::SingleParty])]).not(&["cub_order_house"])
            .gives(&[R::Succession(20), R::Wing(Wing::Reform, 7), R::Legitimacy(5)]),
        focus("cub_word_free", STA, "Within the Revolution, More", "newspaper", 140, "The newspaper prints a complaint. Then it prints the reply to the complaint.").any(&["cub_new_faces", "cub_own_account"]).open(&[C::Unelected])
            .gives(&[R::Law(S::LicensedPress), R::Group(G::Civic, 8), R::Group(G::Professionals, 6), R::Loyalty(-6), R::Letter("cub_song", 400)]),
        focus("cub_watch_block", STA, "Eyes on Every Block", "eye", 90, "The lady on the third floor knows what you had for dinner.").any(&["cub_order_house", "cub_battle"]).open(&[C::Unelected])
            .gives(&[R::Service(B::CounterIntelligence, 12), R::Unrest(-5), R::Group(G::Civic, -7), R::Gain(E::PublicMood, -1)]),
        focus("cub_two_lists", STA, "Two Names for Every Seat", "scroll", 180, "Until now there was one candidate per seat. He usually won.").all(&["cub_word_free"]).open(&[C::Unelected]).needs(&[C::Year(2008)])
            .gives(&[R::Law(S::ParliamentaryRule), R::Loyalty(-14), R::Unrest(6), R::World(7)]).lean(-12),
        focus("cub_free_island", STA, "Many Parties, One Beach", "megaphone", 110, "Everyone has a party now. Some have two.").open(&[C::Elected])
            .gives(&[R::Law(S::OpenBallot), R::Legitimacy(10), R::Toward("USA", 18), R::Spirit("cub_reunion")]).lean(14),
        focus("cub_3", WOR, "Bolivarian Winds", "lightning", 140, "They have oil and no doctors. We have the other thing.").all(&["foreign_service"])
            .gives(&[R::Foothold("VEN", 18), R::Factory(Good::Chemicals), R::Gain(E::EnergyCapacity, 5), R::Toward("USA", -5)]).lean(12),
        focus("cub_red_tide", WOR, "A Pink Tide", "waves", 150, "One election after another. The telephone in Havana is warm.").all(&["cub_3"]).not(&["cub_thaw"])
            .gives(&[R::Region("latin_america", 6), R::Heat(F::Andes, 6), R::Toward("USA", -8), R::Toward("BRA", 6)]),
        focus("cub_thaw", WOR, "Flags on the Waterfront", "handshake", 170, "Three old marines who took the flag down ask to raise it again.").all(&["foreign_service"]).not(&["cub_red_tide"]).needs(&[C::Any(&[C::Friend("USA", -45), C::Year(2008), C::Elected])])
            .gives(&[R::Toward("USA", 22), R::Embassy("USA"), R::Loyalty(-5), R::Gain(E::Prestige, 4)]),
        mission("cub_open_harbour", WOR, "The Embargo Ends", "door_open", "Live without sanctions from any power.").any(&["cub_thaw", "cub_red_tide"])
            .needs(&[C::NoSanctions]).gives(&[R::Spirit("cub_open_water"), R::Gain(E::Approval, 6), R::Gain(E::Prestige, 6)]),
        focus("cub_old_friend_east", WOR, "Letters from Moscow and Beijing", "envelope", 130, "One old friend wrote off the past. Another sends buses.").any(&["summit_circuit", "cub_3"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Offer("RUS", Pact::Trade), R::Toward("PRK", 4)]).lean(4),
        focus("cub_peace_table", WOR, "The Table in Havana", "peace", 160, "Guerrillas and generals share a buffet, and then a pen.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Andes, 24), R::Heat(F::Andes, -12), R::Foothold("COL", 10), R::Gain(E::Prestige, 6)]).lean(6),
        mission("cub_caribbean", WOR, "The Clinic of the Caribbean", "first_aid", "Hold three Caribbean states in the sphere.").all(&["cub_1"])
            .needs(&[C::Region("caribbean", 3)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Income, 6)]),
        focus("cub_africa_again", WOR, "The Angola Veterans", "medal", 140, "Old soldiers are asked for directions. They remember every village.").any(&["cub_1", "joint_command"])
            .gives(&[R::Foothold("AGO", 14), R::Toward("ZAF", 10), R::Offer("ZAF", Pact::Trade)]),
        focus("cub_hedgehog", ARM, "The Hedgehog", "castle_turret", 150, "Not worth swallowing. That is the whole strategy.").all(&["force_review"]).not(&["cub_barracks_business"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Army, 9), R::Gain(E::Combat, 3)]),
        focus("cub_barracks_business", ARM, "Colonels in the Hotel Trade", "briefcase", 130, "The army runs the best hotels. The salute at breakfast is optional.").all(&["force_review"]).not(&["cub_hedgehog"])
            .gives(&[R::Gain(E::Procurement, 10), R::Gain(E::Income, 7), R::Group(G::Security, 6), R::Gain(E::Army, -4)]),
        focus("cub_wasps", ARM, "Five Quiet Tenants", "binoculars", 160, "Very ordinary flats in Florida, very ordinary jobs, very regular letters home.").all(&["listening_posts"])
            .gives(&[R::Service(B::CovertAction, 10), R::Service(B::Analysis, 8), R::Toward("USA", -4), R::Commander]),
        focus("cub_base", ARM, "The Rent Cheque Nobody Cashes", "map_pin", 200, "A foreign base on the south-east corner, and a drawer full of cheques.").any(&["cub_thaw", "cub_hedgehog", "cub_barracks_business"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Prestige, 5), R::Region("latin_america", 3), R::Legitimacy(4), R::Gain(E::Influence, 25)]),
    ],
    spirits: &[
        spirit("cub_special_period", "The Special Period", "lightbulb", "Dinner is by candlelight. It is not romantic.", &[(E::Income, -10), (E::PublicMood, -1)], End::Open).opening(),
        spirit("cub_two_moneys", "Two Moneys", "coins", "One for tourists, one for patience.", &[(E::Income, 10), (E::PublicMood, -1)], End::Open),
        spirit("cub_open_water", "Open Water", "sailboat", "The first ferry in fifty years is overbooked.", &[(E::Income, 16), (E::PublicMood, 1)], End::While(C::NoSanctions)),
        spirit("cub_reunion", "The Great Reunion", "airplane", "The arrivals hall smells of perfume, coffee and tears.", &[(E::Income, 10), (E::EnvoyEffect, 6)], End::While(C::Elected)),
    ],
    letters: &[
        letter("cub_song", "An Old Slogan, Turned Around", "A song from a back yard turns the oldest slogan on its head. Everyone under thirty knows the words.", &[
            ("Let them sing", &[R::Group(G::Civic, 7), R::Loyalty(-5), R::Gain(E::Prestige, 3)]),
            ("Turn the volume down", &[R::Unrest(6), R::Group(G::Civic, -7), R::Loyalty(4)]),
        ]),
    ],
};
