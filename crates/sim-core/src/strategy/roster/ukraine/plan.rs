//! Ukraine. Background: a decade of shrinking output that has just reached its floor, a
//! disputed gas debt, wages paid late or in goods, collective farms dissolved by decree a
//! month ago, regional business houses, one last working reactor at Chornobyl, a large
//! army built for another state, Crimean Tatars who are coming home, a foreign fleet that
//! rents berths at Sevastopol, and two directions in which the road can lead.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "UKR",
    motto: "Everybody's road runs through it. Now for a road of its own",
    limbs: ["Steel, Gas and Black Earth", "Wages, Wards and Words", "Bankova and the Rada", "Many Vectors", "The Inherited Army"],
    trunk: [
        local("Wages in Money, Please", "Last month it was saucepans. The teacher now owns eleven of them.", &[]),
        local("The Meter at the Border", "Two countries read the same meter and see different numbers.", &[]),
        local("A Metre of Black Earth", "Put a stick in the ground and you get a tree. Put a decree in it and you get a committee.", &[R::Group(G::Farmers, 4)]),
        local("Steel by the Shipload", "Loaded at Mariupol, sold in Cyprus, unloaded in Izmir. The invoice has seen more of the world than the captain.", &[R::Factory(Good::Steel)]),
        local("The Stenographer's Copy", "She has written down everything since 1991. Somebody ought to read it.", &[]),
        local("One Inspector, Once a Year", "The baker had thirty-two visits last year, and only nine of them bought bread.", &[]),
        local("The Factory's Own Hospital", "The factory has closed. The hospital, the choir and the summer camp have not been told.", &[]),
        local("Embassies Opened Yesterday", "The brass plates are new. So are the ambassadors, and the idea.", &[]),
        local("The Compass with Four Norths", "It is called a many-sided policy. On bad days it is called Tuesday.", &[]),
        local("Walls with Good Memories", "The building on Volodymyrska changed its name, its flag and half of its files.", &[]),
        local("An Army Built for Another War", "Thousands of tanks, facing west. Nobody has asked them to turn round.", &[]),
        local("Orders in One Language", "The manual says one thing, the sergeant another. The recruits understand the sergeant.", &[]),
    ],
    late: LATE,
    own: &[
        focus("ukr_1", ECO, "Pay the Gas Bill", "receipt", 150, "It took eleven accountants to find out who owes whom. Three of them now live abroad.").all(&["energy_security"])
            .gives(&[R::EndSpirit("ukr_gas_debt"), R::Toward("RUS", 6), R::Gain(E::Cash, -30), R::Gain(E::EnergyCapacity, 3)]).lean(16),
        focus("ukr_cash_only", ECO, "Money for Current", "lightning", 140, "Until now a kilowatt cost two chickens and a favour. The favour was the expensive part.").all(&["ukr_1"]).not(&["ukr_barter"])
            .gives(&[R::Gain(E::Income, 12), R::Group(G::Business, -7), R::Legitimacy(4), R::Unrest(3)]).lean(12),
        focus("ukr_barter", ECO, "A Circle of Good Friends", "swap", 90, "Coal for steel, steel for gas, gas for sugar. At the end somebody has a villa.").all(&["ukr_1"]).not(&["ukr_cash_only"])
            .gives(&[R::Group(G::Business, 9), R::Party(6), R::Gain(E::Income, -4), R::Legitimacy(-5), R::Factory(Good::Coal)]).lean(-10),
        focus("ukr_3", ECO, "Land to Those Who Till It", "grains", 160, "Millions of certificates. Each is worth a few hectares, or a bottle, depending on who asks.").all(&["harvest_guarantee"])
            .gives(&[R::EndSpirit("ukr_kolkhoz"), R::Law(S::LandReform), R::Gain(E::FoodCapacity, 5), R::Group(G::Farmers, 4)]).lean(14),
        focus("ukr_family_fields", ECO, "A Horse, a Son and Forty Hectares", "plant", 140, "The bank asks for security. He offers the horse. The son is not for sale.").all(&["ukr_3"]).not(&["ukr_agroholding"])
            .gives(&[R::Group(G::Farmers, 9), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -18), R::Unrest(-3)]).lean(4),
        focus("ukr_agroholding", ECO, "A Field You Can See from Orbit", "tractor", 160, "Twelve kilometres of sunflowers in a single line. The owner has not met them.").all(&["ukr_3"]).not(&["ukr_family_fields"])
            .gives(&[R::Factory(Good::Grain), R::Factory(Good::Grain), R::Gain(E::Income, 5), R::Group(G::Farmers, -6), R::Group(G::Business, 5)]).lean(4),
        focus("ukr_open_sale", ECO, "The Auction on Television", "gavel", 130, "The bidding goes on for forty minutes. The country watches as if it were football, and understands the rules for once.").all(&["growth_compact"]).not(&["ukr_friendly_sale"])
            .gives(&[R::Gain(E::Cash, 60), R::Law(S::OpenRecords), R::Legitimacy(6), R::Group(G::Business, -6)]).lean(10),
        focus("ukr_friendly_sale", ECO, "One Bidder, Well Known", "briefcase", 80, "The other bidders were stuck in a lift. It was repaired at five past twelve.").all(&["growth_compact"]).not(&["ukr_open_sale"])
            .gives(&[R::Gain(E::Cash, 16), R::Group(G::Business, 10), R::Party(8), R::Legitimacy(-7)]).lean(-14),
        focus("ukr_rockets", ECO, "Rockets from a Closed City", "rocket_launch", 180, "They used to be aimed at Kansas. Now they launch from a platform in the ocean, with a television satellite on top.").any(&["export_offensive", "ukr_open_sale"])
            .gives(&[R::Tech("satellite_imaging"), R::Factory(Good::Electronics), R::Toward("USA", 4), R::Toward("BRA", 6), R::Gain(E::Prestige, 4)]).lean(6),
        focus("ukr_big_plane", ECO, "The Largest Aeroplane in the World", "airplane", 160, "There is one. It has six engines, thirty-two wheels, and a sister without a tail in the hangar.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Machinery), R::Gain(E::Prestige, 5), R::Gain(E::Air, 5), R::Gain(E::Cash, -20)]),
        mission("ukr_granary", ECO, "Granary of Three Continents", "grains", "Sell more grain than you buy, with an industry level of thirty.").all(&["ukr_3"])
            .needs(&[C::Exports(Good::Grain), C::Industry(Good::Grain, 30)]).gives(&[R::Gain(E::Income, 10), R::Region("north_africa", 3), R::Gain(E::InfluenceGain, 4)]),

        focus("ukr_arrears", SOC, "Eleven Months at Once", "coins", 120, "The pensioner counts it twice, then calls the postwoman back to ask whether it is a mistake.").all(&["social_contract"])
            .gives(&[R::EndSpirit("ukr_unpaid"), R::Gain(E::Approval, 7), R::Unrest(-7), R::Gain(E::Cash, -32), R::Party(6)]).lean(18),
        focus("ukr_last_reactor", SOC, "The Last Shift at Chornobyl", "radioactive", 160, "He turns the key to the left, and signs. Nobody in the control room says anything. The town next door loses its work.").all(&["social_contract"])
            .gives(&[R::World(5), R::Gain(E::EnergyCapacity, -4), R::Toward("DEU", 6), R::Toward("FRA", 5), R::Gain(E::Cash, 22), R::Gain(E::Prestige, 4)]).lean(10),
        focus("ukr_return", SOC, "Home to Bakhchysarai", "house", 150, "Deported in 1944, back since 1989. The key still fits. Somebody else lives behind the door.").all(&["ukr_arrears"])
            .gives(&[R::Unrest(-5), R::Legitimacy(6), R::Toward("TUR", 7), R::Law(S::EqualRights), R::Gain(E::Cash, -12), R::Group(G::Civic, 5)]).lean(8),
        focus("ukr_two_words", SOC, "Bread by Either Name", "chats", 110, "In the shop they ask in one language and answer in the other. The bread has never complained.").any(&["ukr_arrears", "ukr_return"]).not(&["ukr_one_word"])
            .gives(&[R::Unrest(-6), R::Toward("RUS", 4), R::Group(G::Civic, -4), R::Party(4), R::Gain(E::PublicMood, 1)]),
        focus("ukr_one_word", SOC, "A Language Fit for Contracts", "book", 140, "For three centuries it was a language for songs and kitchens. Now it must learn to write an invoice.").any(&["ukr_arrears", "ukr_return"]).not(&["ukr_two_words"])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Civic, 7), R::Legitimacy(4), R::Toward("RUS", -6), R::Unrest(3), R::Tech("mass_schooling")]),
        focus("ukr_canary", SOC, "The Pit with the Canary", "hard_hat", 150, "Every year hundreds of miners do not come up again. The price of a gas detector is known.").any(&["ukr_arrears", "ukr_cash_only"])
            .gives(&[R::Group(G::Labour, 9), R::Tech("clean_production"), R::Gain(E::Cash, -20), R::Letter("ukr_lamp", 180)]).lean(6),

        focus("ukr_strong_hand", STA, "Three Questions, One Answer", "castle_turret", 130, "The referendum asks whether parliament should be smaller. Nearly everybody would like it to be much smaller.").all(&["open_government"]).not(&["ukr_rada"])
            .gives(&[R::Law(S::PresidentialRule), R::Gain(E::Administration, 4), R::Party(6), R::Group(G::Civic, -7), R::World(-2)]).lean(-4),
        focus("ukr_rada", STA, "Give the Rada a Government", "bank", 160, "Four hundred and fifty members, fourteen groups, one microphone, and now also the responsibility.").all(&["open_government"]).not(&["ukr_strong_hand"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::LegislativeSupport, 7), R::Legitimacy(6), R::World(3), R::Gain(E::Administration, -2)]).lean(6),
        focus("ukr_prosecutor", STA, "A Prosecutor with No Cousins", "scales", 150, "They searched for one for three years. She grew up in an orphanage in Poltava.").all(&["civil_service"]).not(&["ukr_drawer"])
            .gives(&[R::EndSpirit("ukr_houses"), R::Law(S::WatchdogAgency), R::Legitimacy(8), R::Group(G::Business, -10), R::Toward("USA", 4)]).lean(12),
        focus("ukr_drawer", STA, "The Drawer Is Locked", "lock", 70, "Every file has been read carefully, returned to its folder and forgotten by order.").all(&["civil_service"]).not(&["ukr_prosecutor"])
            .gives(&[R::Group(G::Business, 8), R::Loyalty(5), R::Wing(Wing::OldGuard, 6), R::Legitimacy(-8), R::World(-3)]).lean(-16),
        focus("ukr_vertical", STA, "A Telephone in Every Oblast", "fingerprint", 45, "It rings at six in the morning. The governor is already standing.").open(&[C::Unelected])
            .gives(&[R::Spirit("ukr_silence"), R::Law(S::SecretPolice), R::World(-7), R::Unrest(6), R::Loyalty(7)]).lean(-10),
        focus("ukr_square", STA, "Tents on the Boulevard", "flag_banner", 90, "It is eleven below zero. An old woman brings four hundred sandwiches and tells the soldiers to take one too.").open(&[C::Unelected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::Approval, 10), R::World(9), R::Legitimacy(5)]).lean(20),

        focus("ukr_2", WOR, "Between Two Capitals", "compass", 140, "Both offer friendship. Both have enclosed a price list.").all(&["foreign_service"])
            .gives(&[R::Gain(E::EnvoyEffect, 6), R::Toward("RUS", 4), R::Toward("USA", 4), R::Gain(E::Prestige, 3)]).lean(14),
        focus("ukr_west", WOR, "The Road to the West", "flag", 170, "It has potholes, a queue and a very long questionnaire. People are walking along it already.").all(&["ukr_2"]).not(&["ukr_east", "ukr_both"])
            .gives(&[R::JoinOrg("eu"), R::Toward("DEU", 8), R::Toward("FRA", 6), R::Toward("POL", 6), R::Toward("RUS", -8), R::Group(G::Civic, 5)]).lean(8),
        focus("ukr_east", WOR, "A Customs Post Fewer", "handshake", 140, "The gas is half the price. The rest of the contract is in smaller letters.").all(&["ukr_2"]).not(&["ukr_west", "ukr_both"])
            .gives(&[R::Toward("RUS", 14), R::Gain(E::EnergyCapacity, 6), R::Gain(E::Income, 5), R::Toward("USA", -5), R::Toward("POL", -5), R::Group(G::Civic, -7)]).lean(-2),
        focus("ukr_both", WOR, "A Chair at Neither Table", "arrows_left_right", 130, "It is lonely in the middle, but everybody has to come past.").all(&["ukr_2"]).not(&["ukr_west", "ukr_east"])
            .gives(&[R::Gain(E::InfluenceGain, 8), R::Toward("CHN", 7), R::Toward("TUR", 6), R::Toward("IND", 5), R::Gain(E::Prestige, 4)]).lean(4),
        focus("ukr_five_letters", WOR, "Five Letters Around a Sea", "waves", 140, "An alliance whose name is its members' initials. It is hard to pronounce and harder to leave.").all(&["summit_circuit"])
            .gives(&[R::Foothold("GEO", 8), R::Foothold("AZE", 6), R::Foothold("MDA", 9), R::Foothold("UZB", 5), R::Toward("RUS", -4)]).lean(10),
        focus("ukr_lease", WOR, "The Tenant at Sevastopol", "anchor", 150, "The fleet pays its rent. Read it the house rules: whose harbour it is, whose lighthouses, whose law on the quay.").all(&["ukr_2"])
            .gives(&[R::Gain(E::Income, 5), R::Gain(E::Navy, 4), R::Legitimacy(5), R::Toward("RUS", -4), R::Toward("USA", 4)]).lean(8),
        focus("ukr_posts", WOR, "Posts, Paint and a Map", "map_pin", 160, "The longest border of all, respected by treaty and marked by nothing. Buy posts.").any(&["ukr_lease", "ukr_west"])
            .gives(&[R::Gain(E::Readiness, 6), R::Law(S::ClosedBorders), R::Legitimacy(4), R::Toward("RUS", -3), R::Service(B::CounterIntelligence, 1)]).lean(10),
        mission("ukr_middle_sea", WOR, "Harbourmaster of the Black Sea", "sailboat", "Hold two states of the former union in the sphere, and keep a friend in Ankara.").all(&["ukr_five_letters"])
            .needs(&[C::Region("eurasia", 2), C::Friend("TUR", 40)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Prestige, 5), R::Factory(Good::Services)]),

        focus("ukr_small_army", ARM, "Sell the Tanks, Pay the Tankers", "gear", 150, "The captain has not flown since spring. He drives a taxi, very precisely.").all(&["force_review"]).not(&["ukr_mass_army"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 5), R::Gain(E::Army, -7), R::Gain(E::Cash, 14), R::Doctrine(Doctrine::Manoeuvre)]).lean(6),
        focus("ukr_mass_army", ARM, "Keep the Engines Warm", "engine", 110, "Once a month each of them is started. On that day the sky over Zhytomyr is blue-grey.").all(&["force_review"]).not(&["ukr_small_army"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 9), R::Doctrine(Doctrine::Depth), R::Gain(E::Income, -5)]).lean(4),
        focus("ukr_export_desk", ARM, "Every Crate Has a Receipt", "package", 130, "The warehouses held enough for a million men. Four generals would rather not say how much is left.").any(&["ukr_small_army", "ukr_mass_army"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Income, 5), R::World(3), R::Treaty("IND", D::Arms, D::Trade)]).lean(6),
        focus("ukr_helmets", ARM, "Blue Helmets from Poltava", "peace", 120, "Pilots who can land anywhere, for people who need rice. The best reference an air force can have.").all(&["joint_command"])
            .gives(&[R::Commander, R::World(3), R::Region("africa", 2), R::Gain(E::Prestige, 4), R::Heat(F::Balkans, -5)]).lean(6),
    ],
    spirits: &[
        spirit("ukr_gas_debt", "The Disputed Bill", "receipt", "Moscow says two billion. Kyiv says less than half. Winter says nothing and comes.", &[(E::Income, -7), (E::EnvoyEffect, -3)], End::Open).opening(),
        spirit("ukr_unpaid", "Paid in Saucepans", "package", "Wages come late, or as sugar, tyres and kitchenware. People have become very good at swapping.", &[(E::PublicMood, -2), (E::Production, -2)], End::Open).opening(),
        spirit("ukr_kolkhoz", "The Farm Without an Owner", "tractor", "Dissolved by decree in December. In January the chairman still has the key to the barn.", &[(E::Income, -4)], End::Open).opening(),
        spirit("ukr_houses", "The Regional Houses", "buildings", "Three cities, three houses, three football clubs. Ministers are bought by the season.", &[(E::Procurement, -5), (E::InfluenceGain, -5)], End::Open).opening(),
        spirit("ukr_silence", "The Long Silence", "speaker", "People speak in the kitchen again, with the tap running.", &[(E::Covert, 10), (E::PublicMood, -4), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("ukr_lamp", "A Lamp on the Desk", "A miner's widow from the Donbas has sent her husband's lamp. It works. She writes that the gas detector at his seam was switched off because it rang all the time, and asks you to keep the lamp lit until it is switched on.", &[
            ("Keep it lit, and close the worst pits", &[R::Gain(E::EnergyCapacity, -4), R::Group(G::Labour, 8), R::Legitimacy(7)]),
            ("Send her a pension and a letter", &[R::Gain(E::Cash, -5), R::Group(G::Labour, -3), R::Gain(E::Approval, 1)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("ukr_code", ECO, "The Company Without a Sign", "device_mobile", 160, "Two hundred people in slippers in a former button factory. Half of Silicon Valley's homework is done here.").any(&["ukr_rockets", "ukr_one_word", "ukr_two_words"]).needs(&[C::Year(2011)])
            .gives(&[R::Tech("cloud_platforms"), R::Factory(Good::Services), R::Factory(Good::Electronics), R::Group(G::Professionals, 7)]),
        focus("ukr_own_gas", ECO, "Turn the Pipe Round", "gas_pump", 180, "The gas now comes from the west. It is the same gas. It has seen Slovakia.").any(&["ukr_cash_only", "ukr_west"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::EnergyCapacity, 7), R::Foothold("SVK", 7), R::Toward("DEU", 4), R::Toward("RUS", -6), R::Tech("horizontal_drilling")]),
        focus("ukr_town_money", STA, "The Village Buys a Bus", "coins", 170, "For the first time the tax stays where it was paid. In its third month the village has a bus, a nurse and an argument.").any(&["ukr_rada", "ukr_prosecutor", "ukr_square"]).not(&["ukr_one_centre"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::PublicMood, 1), R::Unrest(-6), R::Legitimacy(5)]).lean(8),
        focus("ukr_one_centre", STA, "The Map Has One Middle", "target", 130, "The regions may keep their folk costumes.").any(&["ukr_strong_hand", "ukr_drawer", "ukr_vertical"]).not(&["ukr_town_money"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::CentralRule), R::Gain(E::Administration, 5), R::Loyalty(5), R::Unrest(5)]),
        focus("ukr_workshop_wings", ARM, "Wings from the Garage", "drone", 170, "One of them made wedding videos. Another taught physics. The third will not give his name.").any(&["ukr_export_desk", "ukr_helmets"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Factory(Good::Arms), R::Gain(E::Readiness, 6)]).lean(8),
        focus("ukr_hedgehogs", ARM, "Fords, Bridges and Who Holds Them", "barricade", 180, "Every bridge has a name on a list, and every name has a telephone. Bakers, foresters, a choir.").any(&["ukr_posts", "ukr_mass_army"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Army, 9), R::Doctrine(Doctrine::Depth), R::Spirit("ukr_territorial"), R::Gain(E::Cash, -26)]).lean(10),
        focus("ukr_phone_state", STA, "The State in Your Pocket", "device_mobile", 160, "Passport, driving licence, birth certificate. The last clerk with a rubber stamp is on display in a museum, by her own wish.").any(&["civil_service", "ukr_code"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("electronic_government"), R::Gain(E::Administration, 5), R::Legitimacy(4), R::Group(G::CivilService, -4)]).lean(6),
        focus("ukr_land_for_sale", ECO, "The Price of a Hectare", "map_trifold", 150, "Nobody is allowed to sell it. In the village shop everybody has always known the price.").any(&["ukr_agroholding", "ukr_family_fields"]).needs(&[C::Year(2017)])
            .gives(&[R::Law(S::LandMarket), R::Gain(E::Income, 9), R::Unrest(4), R::Letter("ukr_foreign_field", 120)]),
        focus("ukr_jubilee", SOC, "A Generation Born Here", "confetti", 190, "They have never lived in another country, and find the question odd.").any(&["ukr_town_money", "ukr_one_centre", "ukr_phone_state"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("ukr_own_road"), R::Legitimacy(9), R::Unrest(-8), R::Gain(E::Prestige, 7)]),
    ],
    spirits: &[
        spirit("ukr_territorial", "Neighbours on the List", "users", "They meet on Saturdays, in the wood behind the brickworks. There is soup.", &[(E::Combat, 4), (E::PublicMood, 1)], End::Years(12)),
        spirit("ukr_own_road", "A Road of Its Own", "path", "It is not finished. Nobody asks any longer in which direction it goes.", &[(E::PublicMood, 2), (E::Income, 8)], End::Years(12)),
    ],
    letters: &[
        letter("ukr_foreign_field", "The Man with the Drone and the Chequebook", "A polite man has flown over nineteen villages and offered to buy all of them. He works for a company in Luxembourg that belongs to a company in Delaware. The village teacher has written to ask who that is, and whether he would keep the school.", &[
            ("Sell only to those who live there", &[R::Group(G::Farmers, 8), R::Gain(E::Income, -4), R::Group(G::Business, -5)]),
            ("Money is money", &[R::Gain(E::Cash, 32), R::Group(G::Farmers, -8), R::Legitimacy(-4)]),
        ]),
    ],
};
