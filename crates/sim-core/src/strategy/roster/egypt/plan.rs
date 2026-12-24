//! Egypt. Background: the largest Arab country, one river with nearly all the people
//! beside it, an emergency law since 1981, a ruling party that wins every vote, no named
//! successor, a pound tied to the dollar, peace with Israel and close ties with the USA.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "EGY",
    motto: "Five thousand years old and still waiting for the permit",
    limbs: ["Pound and Canal", "Bread and School", "The President's Office", "Arabs and the River", "The Officers"],
    trunk: [
        local("The Pound in Your Pocket", "It has a pharaoh on one side and a mosque on the other. Both look worried.", &[]),
        local("Lights Along the Nile", "At night the whole country is one bright line. Keep it lit.", &[]),
        local("Wheat for the Oven", "Half the bread comes by ship. The baker only looks at the sky out of habit.", &[R::Group(G::Farmers, 4)]),
        local("Cotton with a Pedigree", "The best shirts in the world begin here. They are finished somewhere else.", &[R::Factory(Good::Consumer)]),
        local("The Ninth Page", "The first eight carry the president's day. Lately people start from the back.", &[]),
        local("Thirty Signatures", "The great office block has thirteen hundred rooms. Your stamp is in another one.", &[]),
        local("Sugar, Oil, Rice, Tea", "The ration card is the most carefully folded paper in the house.", &[]),
        local("Diplomats of the Old School", "They have outlasted eleven foreign ministers and one monarchy.", &[]),
        local("Peace Talks at the Beach Hotel", "Four delegations, one buffet. The snorkels are complimentary.", &[R::Region("middle_east", 3)]),
        local("The Doorman Knows", "He knows who came, when they left and what they carried. He is asked weekly.", &[]),
        local("Count the Generals", "It takes longer than counting the tanks.", &[]),
        local("The October Panorama", "Schoolchildren visit the great victory by coach. The four services share the car park.", &[]),
    ],
    late: LATE,
    own: &[
        focus("egy_judges", STA, "A Judge at Every Ballot Box", "gavel", 130, "The court has ruled it. The clerk who used to count alone has asked for early retirement.").all(&["open_government"]).not(&["egy_usual"])
            .gives(&[R::Legitimacy(9), R::World(4), R::Party(-6), R::Group(G::Civic, 5), R::Toward("FRA", 3)]).lean(6),
        focus("egy_usual", STA, "The Usual Result", "seal", 70, "The figures reach the newspaper before the boxes reach the count. It saves everyone an evening.").all(&["open_government"]).not(&["egy_judges"])
            .gives(&[R::Party(9), R::Loyalty(6), R::Legitimacy(-7), R::World(-3)]).lean(6),
        focus("egy_lapse", STA, "Let the Emergency Lapse", "door_open", 140, "Three officers are surprised to learn that there was another law underneath.").any(&["egy_judges", "egy_usual"]).not(&["egy_renew"])
            .gives(&[R::EndSpirit("egy_emergency"), R::Law(S::WarrantOnly), R::Legitimacy(8), R::Group(G::Security, -9), R::Toward("USA", 4)]).lean(2),
        focus("egy_renew", STA, "Three More Years", "clock", 60, "Temporary since 1981. The minister asks for one last time, as he did the last time.").any(&["egy_judges", "egy_usual"]).not(&["egy_lapse"])
            .gives(&[R::Service(B::CounterIntelligence, 10), R::Group(G::Security, 7), R::Legitimacy(-5), R::Group(G::Civic, -6), R::Letter("egy_cafe", 3000)]).lean(6),
        focus("egy_son", STA, "The Son Learns the Files", "crown", 160, "He was a banker in London. Now he chairs the committee on everything, purely as a volunteer.").all(&["civil_service"]).open(&[C::Unelected]).not(&["egy_officer", "egy_names"])
            .gives(&[R::Succession(14), R::Group(G::Business, 7), R::Group(G::Security, -8), R::Legitimacy(-5)]).lean(4),
        focus("egy_officer", STA, "A Uniform in the Wardrobe", "medal", 130, "Every president so far came with a pistol and a pension. The generals see no need for change.").all(&["civil_service"]).open(&[C::Unelected]).not(&["egy_son", "egy_names"])
            .gives(&[R::Succession(10), R::Loyalty(8), R::Group(G::Business, -5), R::Group(G::Security, 6)]).lean(6),
        focus("egy_names", STA, "More than One Name", "list", 180, "For the first time the paper has two boxes. An old man asks which one he is meant to tick.").all(&["civil_service"]).open(&[C::Unelected]).not(&["egy_son", "egy_officer"])
            .gives(&[R::Law(S::OpenBallot), R::Legitimacy(12), R::World(8), R::Loyalty(-10), R::Unrest(3)]).lean(-4),
        focus("egy_leaves", STA, "A President Who Goes Home", "house", 150, "He hands over the key and takes the metro. Three newspapers print the ticket.").all(&["civil_service"]).open(&[C::Elected])
            .gives(&[R::Legitimacy(10), R::Law(S::ConstitutionalCourt), R::Gain(E::Prestige, 6), R::Group(G::Security, -5)]).lean(14),
        focus("egy_governors", STA, "The Governor Has to Ask", "map_pin", 150, "Until now he was a retired general with a palm tree. Now there is a council, and it has questions.").any(&["egy_son", "egy_officer", "egy_names", "egy_leaves"])
            .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-5), R::Group(G::Farmers, 4), R::Loyalty(-3)]).lean(4),

        focus("egy_float", ECO, "Let the Pound Swim", "waves", 110, "It sinks, spits, and finds its own level. The importer of French cheese lies down.").all(&["growth_compact"]).not(&["egy_hold"])
            .gives(&[R::EndSpirit("egy_peg"), R::Gain(E::Income, 11), R::Gain(E::Approval, -7), R::Unrest(5), R::Factory(Good::Consumer)]).lean(8),
        focus("egy_hold", ECO, "Three Forty and Not a Piastre More", "anchor", 80, "The rate is a matter of honour. Honour is paid for in dollars, weekly.").all(&["growth_compact"]).not(&["egy_float"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Cash, -25), R::Law(S::ManagedTrade), R::Loyalty(4), R::Letter("egy_black_rate", 900)]).lean(4),
        focus("egy_sell_mills", ECO, "Three Hundred Public Firms", "receipt", 150, "One makes cars that need pushing, one makes excellent soap, and one nobody has been able to find.").any(&["egy_float", "egy_hold"]).not(&["egy_keep_mills"])
            .gives(&[R::Gain(E::Cash, 60), R::Law(S::SocialMarket), R::Group(G::Business, 7), R::Group(G::Labour, -9), R::Unrest(4)]).lean(4),
        focus("egy_keep_mills", ECO, "The Mill at Mahalla Stays Ours", "factory", 140, "Thousands of people and one siren. When it goes off, the town turns over in bed.").any(&["egy_float", "egy_hold"]).not(&["egy_sell_mills"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Consumer), R::Group(G::Labour, 8), R::Gain(E::Income, -3)]).lean(6),
        focus("egy_1", ECO, "The Canal at Toshka", "drop", 210, "Pumps the size of a cathedral lift the lake into the sand. Someone will still have to want to live there.").all(&["energy_security"]).not(&["egy_old_fields"])
            .gives(&[R::Gain(E::FoodCapacity, 10), R::Gain(E::Cash, -40), R::Gain(E::Prestige, 5), R::Letter("egy_toshka", 1800)]).lean(8),
        focus("egy_old_fields", ECO, "Drip by Drip in the Old Fields", "plant", 160, "The pharaohs flooded the field and prayed. Prayer remains allowed.").all(&["energy_security"]).not(&["egy_1"])
            .gives(&[R::Tech("drip_irrigation"), R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, 7)]).lean(8),
        focus("egy_toll", ECO, "The Toll Booth of the World", "boat", 180, "Fourteen thousand ships a year go past the window. Until now nobody has sold them anything.").all(&["export_offensive"])
            .gives(&[R::Project("great_port"), R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]).lean(14),
        focus("egy_gas", ECO, "Gas Under the Delta", "fire", 160, "Found under the rice, under the sea and, embarrassingly, under the ministry's own car park.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Factory(Good::Gas), R::Gain(E::EnergyCapacity, 6), R::Letter("egy_pipeline", 1500)]).lean(10),
        focus("egy_reef", ECO, "Sphinx, Reef and Breakfast Included", "binoculars", 140, "They come for one temple and see eleven. The twelfth has a gift shop on both sides.").all(&["egy_toll"])
            .gives(&[R::Gain(E::Income, 8), R::Tech("low_cost_aviation"), R::Group(G::Faith, -3), R::Toward("ITA", 4)]).lean(8),
        mission("egy_cloth", ECO, "A Better Class of Shirt", "t_shirt", "Export consumer goods with an industry level of twenty-seven.").any(&["egy_keep_mills", "egy_sell_mills"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 27)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 3)]),

        focus("egy_3", SOC, "A Job, Not a Chair", "briefcase", 160, "The engineer has waited nine years for the post he was promised. Today he drives your taxi, very precisely.").all(&["social_contract"])
            .gives(&[R::EndSpirit("egy_corridor"), R::Gain(E::Income, 6), R::Group(G::CivilService, -4), R::Unrest(-5)]).lean(14),
        focus("egy_loaf", SOC, "Five Piastres a Loaf", "grains", 90, "The price has not moved since anybody can remember. Neither will the government, if it moves.").all(&["harvest_guarantee"]).not(&["egy_card"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-8), R::Gain(E::Cash, -30), R::Group(G::Labour, 4)]).lean(6),
        focus("egy_card", SOC, "A Card Instead of a Queue", "hand_coins", 150, "The money goes to the mother and not to the miller. The miller calls it an attack on tradition.").all(&["harvest_guarantee"]).not(&["egy_loaf"])
            .gives(&[R::Gain(E::Income, 8), R::Tech("electronic_government"), R::Unrest(5), R::Legitimacy(3)]).lean(6),
        focus("egy_lesson", SOC, "The Lesson After the Lesson", "graduation", 160, "In the morning the teacher teaches sixty pupils nothing. In the evening he teaches six of them everything, for cash.").all(&["egy_3"])
            .gives(&[R::Tech("academy_cities"), R::Gain(E::Research, 4), R::Gain(E::Cash, -20), R::Group(G::Professionals, 5)]).lean(10),
        focus("egy_divorce", SOC, "A Wife May Leave", "scales", 120, "She gives back the dowry and keeps the sewing machine. The café has an opinion. She does not go to the café.").any(&["egy_loaf", "egy_card"])
            .gives(&[R::Law(S::EqualRights), R::Group(G::Civic, 7), R::Group(G::Faith, -7), R::World(3)]).lean(4),
        focus("egy_two_bells", SOC, "One Square, Two Towers", "church", 130, "The bell and the call to prayer have shared this square for thirteen centuries. Lately they are both louder.").any(&["egy_lesson", "egy_divorce"])
            .gives(&[R::Unrest(-7), R::Legitimacy(5), R::Group(G::Faith, 4), R::Group(G::Security, -3)]).lean(8),
        focus("egy_south", SOC, "The Train Goes South Too", "train", 170, "Eighteen hours, one fan and a man who sells tea on the roof. Begin with the brakes.").all(&["egy_3"])
            .gives(&[R::Project("rail_network"), R::Unrest(-6), R::Group(G::Farmers, 5), R::Gain(E::Cash, -15)]).lean(8),

        focus("egy_2", WOR, "The House of the Arabs", "buildings", 140, "The headquarters are on the square. Everyone agrees on the communiqué and on nothing in it.").all(&["foreign_service"])
            .gives(&[R::Region("middle_east", 4), R::Region("north_africa", 4), R::Toward("SAU", 6), R::Gain(E::Prestige, 4)]).lean(12),
        focus("egy_aid", WOR, "Friends with Tanks", "handshake", 110, "The cheque comes every autumn, and with it a list of things nobody will mention.").all(&["egy_2"]).not(&["egy_nobodys"])
            .gives(&[R::Toward("USA", 9), R::Gain(E::Army, 7), R::Gain(E::Cash, 30), R::Group(G::Faith, -5)]).lean(10),
        focus("egy_nobodys", WOR, "Nobody's Client", "globe", 130, "Moscow, Beijing, Paris and Delhi are all asked to dinner. Washington hears about it from the florist.").all(&["egy_2"]).not(&["egy_aid"])
            .gives(&[R::Toward("CHN", 7), R::Toward("RUS", 7), R::Toward("FRA", 5), R::Toward("USA", -8), R::Gain(E::Prestige, 5)]).lean(2),
        focus("egy_ten", WOR, "Ten Countries, One River", "waves", 170, "The engineers agree by Tuesday. They ask the ministers to stay away until Friday.").all(&["summit_circuit"]).not(&["egy_share"])
            .gives(&[R::Foothold("ETH", 9), R::Foothold("UGA", 7), R::Foothold("SDN", 6), R::Region("africa", 3), R::Gain(E::FoodCapacity, -2)]).lean(6),
        focus("egy_share", WOR, "Fifty-Five and a Half", "scroll", 80, "Billions of cubic metres a year, by the treaty of 1959. Upstream they were not invited to sign it.").all(&["summit_circuit"]).not(&["egy_ten"])
            .gives(&[R::Gain(E::FoodCapacity, 5), R::Loyalty(5), R::Foothold("ETH", -8), R::Group(G::Farmers, 5)]).lean(6),
        focus("egy_corniche", WOR, "The Third Floor on the Corniche", "chats", 130, "Two delegations refuse to share a lift. The general who runs the talks owns both keys.").all(&["foreign_service"])
            .gives(&[R::Talks(F::Levant, 16), R::Heat(F::Levant, -10), R::Service(B::HumanSources, 8), R::World(3)]).lean(12),
        mission("egy_levant_calm", WOR, "A Quiet Summer in Taba", "dove", "See the Levant cool below thirty, or settled.").all(&["egy_corniche"])
            .needs(&[C::Quiet(F::Levant, 30)]).gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Income, 9), R::World(4)]),
        focus("egy_partners", WOR, "Oranges for Europe", "swap", 150, "Free trade in everything except what Egypt actually grows. Read the annex on potatoes.").all(&["export_offensive"])
            .gives(&[R::Offer("ITA", Pact::Trade), R::Offer("FRA", Pact::Trade), R::Treaty("DEU", D::Investment, D::Technology), R::Gain(E::Income, 4)]).lean(8),

        focus("egy_one_tank", ARM, "One Kind of Tank", "shield", 160, "Assembled outside Cairo from an American kit. Two bolts are left over each time.").all(&["force_review"]).not(&["egy_mixed"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Army, 9), R::Toward("USA", 5), R::Doctrine(Doctrine::Firepower)]).lean(8),
        focus("egy_mixed", ARM, "Something from Everyone", "stack", 150, "Soviet guns, French jets, Chinese boats. The manual comes in six languages and one shrug.").all(&["force_review"]).not(&["egy_one_tank"])
            .gives(&[R::Gain(E::Air, 7), R::Gain(E::Navy, 4), R::Toward("RUS", 5), R::Toward("FRA", 4), R::Toward("USA", -4)]).lean(4),
        focus("egy_pasta", ARM, "Pasta, Cement and Shells", "factory", 120, "The army makes all three. Only one of them needs to be al dente.").any(&["egy_one_tank", "egy_mixed"]).not(&["egy_only_soldiers"])
            .gives(&[R::Gain(E::Cash, 35), R::Loyalty(9), R::Group(G::Security, 7), R::Group(G::Business, -7), R::Factory(Good::Consumer)]).lean(6),
        focus("egy_only_soldiers", ARM, "Soldiers Who Only Soldier", "target", 140, "The brigade has given up its petrol stations. It turns out to be quite good at being a brigade.").any(&["egy_one_tank", "egy_mixed"]).not(&["egy_pasta"])
            .gives(&[R::Tech("professional_core"), R::Gain(E::Readiness, 9), R::Loyalty(-6), R::Group(G::Business, 5)]).lean(2),
        focus("egy_sinai", ARM, "The Quiet Peninsula", "mountains", 150, "Roads, wells and a job for the Bedouin who knows both. The treaty limits the tanks, not the schools.").all(&["joint_command"])
            .gives(&[R::Commander, R::Unrest(-5), R::Heat(F::Levant, -5), R::Service(B::HumanSources, 6), R::Gain(E::Cash, -15)]).lean(10),
        focus("egy_two_seas", ARM, "Two Seas, One Fleet", "anchor", 160, "The shortest way between them is your own canal. The admiral still pays the toll, for form's sake.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 10), R::Heat(F::Horn, -5), R::Region("africa", 2)]).lean(6),
    ],
    spirits: &[
        spirit("egy_emergency", "The Law of Emergency", "warning", "Any officer may stop any three people. Families walk in pairs.", &[(E::Covert, 5), (E::PublicMood, -1), (E::EnvoyEffect, -4)], End::Open).opening(),
        spirit("egy_peg", "A Pound Nailed to the Dollar", "coins", "It stands perfectly straight. Behind it a great many people are holding a rope.", &[(E::Income, -7)], End::Open).opening(),
        spirit("egy_corridor", "A Chair in a Corridor", "users_three", "Every graduate was once promised a post. Six of them now share one desk.", &[(E::Production, -2), (E::Income, -4)], End::Open).opening(),
    ],
    letters: &[
        letter("egy_cafe", "Two Photographs", "Two policemen took a young man out of an internet café. His family has one photograph from before and one from after. By evening several hundred thousand people have put it where their own face used to be.", &[
            ("Put the two on trial", &[R::Legitimacy(8), R::Group(G::Security, -8), R::Unrest(-6)]),
            ("Call it an accident", &[R::Unrest(12), R::Legitimacy(-9), R::Group(G::Security, 5)]),
        ]),
        letter("egy_black_rate", "The Man Outside the Bank", "Inside, the dollar costs three forty and there are none. Outside stands a man with a bag who asks four. The queue has moved to him. Even the bank's own driver is in it.", &[
            ("Move the official price", &[R::EndSpirit("egy_peg"), R::Gain(E::Income, 7), R::Gain(E::Approval, -6)]),
            ("Arrest the man with the bag", &[R::Gain(E::Income, -6), R::Group(G::Security, 4), R::Gain(E::Cash, -15)]),
        ]),
        letter("egy_toshka", "Water, Sand and Nobody", "The pumps work. The canal is full for fifty kilometres. Of the three million settlers in the brochure, four hundred have arrived, and most of them work for the brochure.", &[
            ("Rent it to investors from the Gulf", &[R::Gain(E::Cash, 35), R::Toward("SAU", 6), R::Group(G::Farmers, -6)]),
            ("Give each graduate five acres", &[R::Gain(E::Cash, -30), R::Gain(E::FoodCapacity, 4), R::Unrest(-5), R::Group(G::Farmers, 4)]),
        ]),
        letter("egy_pipeline", "The Price of the Neighbour's Gas", "Gas is being sold through the Sinai at a price the opposition has found and printed. It is lower than what a baker pays in Giza. The contract runs for fifteen years, and a friend of the family wrote it.", &[
            ("Publish the contract and reopen it", &[R::Legitimacy(7), R::Group(G::Business, -6), R::Gain(E::Income, 5), R::Toward("USA", -4)]),
            ("A contract is a contract", &[R::Unrest(6), R::Legitimacy(-5), R::Toward("USA", 4), R::Gain(E::Cash, 15)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("egy_square", STA, "Bread, Freedom, a Broom", "fist", 60, "They stayed eighteen days. When they had won they stayed one more, to sweep up.").all(&["listening_posts"]).open(&[C::Unelected]).not(&["egy_clear"]).needs(&[C::Year(2011)])
            .gives(&[R::Law(S::OpenBallot), R::Loyalty(-12), R::Unrest(-12), R::World(6), R::Legitimacy(10)]).lean(-2),
        focus("egy_clear", STA, "The Square Is Open to Traffic", "barricade", 50, "The roundabout has been replanted. Sitting on the grass requires a permit, and there is no grass.").all(&["listening_posts"]).open(&[C::Unelected]).not(&["egy_square"]).needs(&[C::Year(2011)])
            .gives(&[R::Loyalty(8), R::Legitimacy(-10), R::World(-7), R::Group(G::Security, 8), R::Spirit("egy_silence")]).lean(4),
        focus("egy_second_lane", ECO, "A Second Lane for the Canal", "boat", 200, "Dug in one year. The ships now pass each other, and both captains take a photograph.").all(&["egy_toll"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Cash, -40), R::Gain(E::Prestige, 5), R::Tech("automated_ports")]).lean(10),
        focus("egy_new_capital", ECO, "A Capital in the Sand", "buildings", 210, "The tallest tower in Africa has a splendid view of where the people are not.").any(&["egy_governors", "egy_south"]).not(&["egy_old_capital"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("modular_construction"), R::Gain(E::Cash, -55), R::Loyalty(7), R::Gain(E::Prestige, 6), R::Group(G::Business, 6), R::Legitimacy(-3)]).lean(2),
        focus("egy_old_capital", ECO, "Mend the Old One", "hammer", 180, "Twenty million people, four metro lines and a flat roof with a sheep on it. Leave the sheep.").any(&["egy_governors", "egy_south"]).not(&["egy_new_capital"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::PublicHousing), R::Unrest(-8), R::Gain(E::Cash, -30), R::Group(G::Labour, 5)]).lean(6),
        focus("egy_mirrors", ECO, "Panels Near Aswan", "lightning", 170, "Seven million of them follow the sun. The old priests would have understood at once.").any(&["egy_gas", "egy_1", "egy_old_fields"]).needs(&[C::Year(2017)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 11), R::Gain(E::Income, 4)]).lean(10),
        focus("egy_dam_deal", WOR, "Fill It Slowly", "handshake", 160, "Upstream they have built the largest dam in Africa. Ask for a timetable instead of an apology.").any(&["egy_ten", "egy_share"]).not(&["egy_dam_threat"]).needs(&[C::Year(2020)])
            .gives(&[R::Foothold("ETH", 12), R::Foothold("SDN", 7), R::World(5), R::Tech("climate_proof_harvests"), R::Loyalty(-4)]).lean(6),
        focus("egy_dam_threat", WOR, "Every Drop Is a Red Line", "megaphone", 70, "The air force practises over the desert, at exactly that distance.").any(&["egy_ten", "egy_share"]).not(&["egy_dam_deal"]).needs(&[C::Year(2020)])
            .gives(&[R::Heat(F::Horn, 12), R::Loyalty(8), R::Foothold("ETH", -12), R::Gain(E::Air, 6), R::World(-4)]).lean(-4),
        focus("egy_hundred", SOC, "The Hundred Millionth", "users_four", 160, "She was born in a village in Minya. The minister sent flowers, and a leaflet.").any(&["egy_lesson", "egy_divorce"]).needs(&[C::Year(2020)])
            .gives(&[R::Law(S::NationalHealth), R::Spirit("egy_young"), R::Gain(E::FoodCapacity, 5), R::Gain(E::Cash, -25)]).lean(8),
        focus("egy_museum", SOC, "Moving the King's Furniture", "bank", 180, "Five thousand objects from one tomb, wrapped one by one. The driver has never driven so slowly.").all(&["egy_reef"]).needs(&[C::Year(2021)])
            .gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Income, 7), R::Region("europe", 2), R::Region("east_asia", 2)]).lean(8),
    ],
    spirits: &[
        spirit("egy_silence", "Nothing to See Here", "eye_slash", "The café has been repainted and the chess players have changed the subject.", &[(E::Covert, 6), (E::PublicMood, -1), (E::Research, -2)], End::Years(8)),
        spirit("egy_young", "Half of Them Under Twenty-Five", "student", "They queue for exams, visas and flats, and joke about all three.", &[(E::Production, 2), (E::Income, 6)], End::Years(12)),
    ],
    letters: &[],
};
