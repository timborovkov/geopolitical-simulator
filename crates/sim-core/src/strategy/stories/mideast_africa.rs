//! Saudi Arabia, Iran and South Africa.
//!
//! Background around 1 January 2000: Saudi Arabia lived from oil, grew wheat on fossil
//! water, had a population of which about half was under twenty, hosted the pilgrimage
//! and did not let women drive. Iran had elected reformers beside clerical institutions,
//! sold petrol far below cost, was losing water and graduates, and left much of its
//! economy to large foundations. South Africa was six years past apartheid, with one of
//! the world's worst HIV epidemics, power and wealth still divided by its past, ageing
//! gold mines and a power company that asked for new stations. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Saudi Arabia ------------------------------------------------------------
    chain("sau_barrel", "The Budget in Barrels", Nation("SAU"), &[], &[
        step("price", "One Number for Everything", "drop",
            "The kingdom has a very simple budget: one number, set by strangers. When it is high there are hospitals. When it is low there are committees. The finance minister has brought two budgets and asks which weather you expect.",
            &[
                choose("Pump less, sell dearer", "A word with the other producers, one or two of whom will keep it.")
                    .pay(20, 0).odds(55, Abroad, &[(Likes("IRN", 0), 8, "Tehran will go along")], &[For(Income, 30, 900), With("USA", -5), Now(Prestige, 3)], &[For(Income, -12, 600), Now(Prestige, -3)]).then("palace", 600, 1000),
                choose("Pump more, own the market", "Whoever has the cheapest barrel can wait longest.")
                    .does(&[Plant(Good::Oil, 2), With("USA", 6), With("IRN", -6), With("RUS", -5), For(Income, -8, 600)]).mark("sau_volume").then("palace", 600, 1000),
                choose("Budget for bad weather", "The princes find the lower number discourteous.")
                    .does(&[Loyal(-5), For(Income, 8, 1200), Now(Administration, 1)]).mark("sau_prudent").then("palace", 600, 1000),
            ]),
        step("palace", "Seven Thousand Allowances", "crown",
            "The royal family has seven thousand members, and each of them has an allowance, a telephone and an opinion. An auditor has added up the allowances. He gave the sum to nobody but you and has since slept badly.",
            &[
                choose("Cut them by half", "Half a prince is still a prince.")
                    .pay(15, 0).does(&[For(Income, 14, 2000), Loyal(-10), Legit(7)]).then("fund", 800, 1200),
                choose("Work instead of allowance", "A ministry, a hospital, a desk. Attendance will be recorded.")
                    .odds(48, Circle, &[(Did("sau_prudent"), 10, "they have learned that you mean it")], &[Now(Administration, 3), Legit(4)], &[Loyal(-7)]).then("fund", 800, 1200),
                choose("Let parliament vote on the allowances", "It takes eleven minutes. It is the only unanimous vote of the session.")
                    .only(VOTE).pay(5, 0).does(&[For(Income, 10, 1800), Votes(7), Now(EliteSupport, -7)]).then("fund", 700, 1100),
                choose("A family council, with a book of rules", "The first rule concerns telephones.")
                    .only(CLOSED).pay(20, 0).odds(56, Circle, &[], &[Loyal(4), For(Income, 9, 1800), Heir(8)], &[Loyal(-6)]).then("fund", 700, 1100),
                choose("Thank the auditor", "And give him an allowance.")
                    .does(&[Loyal(5), Legit(-3)]).then("fund", 700, 1100),
            ]),
        step("fund", "Money for the Grandchildren", "vault",
            "There is a surplus. It lies in American bonds and earns a yawn. An energetic nephew proposes a fund that buys harbours, hotels and, this week, an airline. He has a presentation with music.",
            &[
                choose("A fund with professors on the board", "Dull, broad and guarded by people who dislike the nephew.")
                    .pay(10, 15).does(&[For(Income, 22, 2200), Legit(3)]),
                choose("Let the nephew do it", "The music is very good.")
                    .pay(5, 15).odds(40, Luck, &[], &[For(Income, 40, 1800), Now(Prestige, 6)], &[Now(Cash, -25), Now(Prestige, -4), Loyal(-3)]),
                choose("Leave it in bonds", "Washington is grateful, in its yawning way.")
                    .does(&[With("USA", 5), For(Income, 8, 1800)]),
            ]).echo(&[(Did("sau_volume"), "The rivals have not forgotten the year you flooded the market. They call the kingdom unpredictable, which is not said without respect.")]),
    ]).driven(&[(Cheap(Good::Oil, 92), 12)]),
    chain("sau_young", "Half the Country Is Under Twenty", Nation("SAU"), &[Over(G::Years, 1)], &[
        step("sofa", "The Sofa Generation", "users",
            "Six million foreigners drive the taxis, mend the pipes and teach the children. The kingdom's own graduates sit on the sofa with a degree and wait for an office with a tea boy. The offices are full. So are the sofas.",
            &[
                choose("Quotas: one in four jobs for Saudis", "Shopkeepers will hire a cousin to be Saudi in the back room.")
                    .does(&[People(Folk::Students, 6), Mood(Of::Business, -7), For(Income, -6, 1200), Now(Administration, 1)]).mark("sau_quota").then("wheel", 700, 1100),
                choose("Technical colleges, in overalls", "A prince will be photographed with a spanner. It is held the wrong way round.")
                    .pay(5, 18).odds(55, Desk, &[], &[Science(60), People(Folk::Students, 8), Plant(Good::Chemicals, 1)], &[Now(Cash, -4)]).then("wheel", 700, 1100),
                choose("More offices", "With more tea.")
                    .pay(0, 16).does(&[People(Folk::StateEmployees, 7), Loyal(4), Now(Administration, -2)]).then("wheel", 700, 1100),
            ]),
        step("wheel", "The Driving Licence", "path",
            "A professor of medicine flies to conferences on three continents, and at home needs a driver to go to work, because she may not take the wheel herself. She has sent you a calculation of what a million drivers cost the kingdom. It is signed with her full name.",
            &[
                choose("Give her the licence", "A decree of eleven lines. Then turn off the telephone.")
                    .pay(25, 0).does(&[Mood(Of::Civic, 12), Mood(Of::Professionals, 9), Mood(Of::Faith, -11), With("all", 2), For(Income, 10, 1800)]).mark("sau_wheel").then("night", 700, 1100),
                choose("Ask the scholars for an opinion", "They have one. The question is whether they can be given time to have another.")
                    .pay(10, 0).odds(45, Home, &[(Happy(Of::Faith, 65), 10, "the scholars trust the palace")], &[Mood(Of::Civic, 8), Mood(Of::Professionals, 6), Legit(4)], &[Mood(Of::Faith, -3), Mood(Of::Civic, -4)]).then("night", 700, 1100),
                choose("Society is not ready", "Society, writes the professor, is standing at the kerb.")
                    .does(&[Mood(Of::Faith, 6), Mood(Of::Civic, -8), Mood(Of::Professionals, -5)]).then("night", 700, 1100),
            ]),
        step("night", "Where Does One Go in the Evening?", "music",
            "There are no cinemas, few concerts and a great many cars. On Thursday nights young men skid across empty avenues at a hundred and eighty, on two wheels. The doctors in casualty have asked for either a racetrack or a third shift.",
            &[
                choose("Cinemas, concerts, a racetrack", "The first film will be about a camel. Nobody can object to a camel.")
                    .pay(10, 8).does(&[People(Folk::Students, 11), Mood(Of::Faith, -7), Now(Approval, 3), Plant(Good::Services, 1)]),
                choose("Just the racetrack", "With a prayer room and an ambulance.")
                    .pay(0, 4).does(&[People(Folk::Students, 5), Now(Approval, 1)]),
                choose("More patrols", "They are given faster cars. The young men are delighted.")
                    .does(&[Mood(Of::Security, 5), People(Folk::Students, -5)]),
            ]).echo(&[(Did("sau_wheel"), "The professor drives herself to work now. She has already been fined for speeding, and has framed the ticket.")]),
    ]),
    chain("sau_water", "Wheat in the Desert", Nation("SAU"), &[], &[
        step("circle", "Green Circles from the Air", "grains",
            "From the air you see green circles in the sand: wheat, watered from a sea that was filled in the ice age and will not be filled again. The kingdom pays five times the world price for it. The hydrologist has drawn a line on the blackboard and written a year at the end of it.",
            &[
                choose("End it", "Buy the bread. Keep the sea.")
                    .pay(20, 0).does(&[Now(Cash, 20), Now(FoodCapacity, -4), Loyal(-6), Legit(4), For(Income, 8, 2000)]).mark("sau_saved").then("coast", 700, 1100),
                choose("Halve the subsidy", "Half the circles, twice the letters from landowners.")
                    .does(&[Now(Cash, 8), Loyal(-3)]).then("coast", 700, 1100),
                choose("Hold hearings in the wheat towns", "The hydrologist brings the blackboard. The farmers bring bread.")
                    .only(VOTE).pay(5, 0).does(&[Votes(4), Mood(Of::Farmers, 3), Now(FoodCapacity, -1), Legit(2)]).then("coast", 700, 1100),
                choose("Buy out the great landowners in private", "Over dates. The sum is written on a napkin and then the napkin is eaten.")
                    .only(CLOSED).pay(5, 14).does(&[Loyal(4), For(Income, 7, 2000), Legit(-2)]).then("coast", 700, 1100),
                choose("A country must be able to feed itself", "It is a proud sentence, and drinks eight cubic kilometres a year.")
                    .pay(0, 10).does(&[Now(FoodCapacity, 6), Loyal(4), Mood(Of::Farmers, 7)]).mark("sau_wheat").then("coast", 700, 1100),
            ]),
        step("coast", "Drinking the Gulf", "waves",
            "Most of the kingdom's cities drink the sea. The desalination plants burn a small oilfield every day and are all visible from the water. The security council has drawn three circles on the map. In a week without these plants, Riyadh would have to be evacuated.",
            &[
                choose("Reservoirs for a month, under the city", "A cathedral of water that no one will ever see.")
                    .pay(0, 22).does(&[Legit(4), Now(Readiness, 4), Now(EnergyCapacity, 2)]).then("sun", 800, 1200),
                choose("Let the sun do it", "Of that, at least, there is no shortage.")
                    .pay(5, 26).odds(58, Desk, &[(Over(G::Science, 15), 8, "your engineers know the technology")], &[Now(EnergyCapacity, 11), Science(60), Now(Prestige, 4)], &[Now(EnergyCapacity, 3)]).then("sun", 800, 1200),
                choose("Air defence around every plant", "Somebody will want to sell you that.")
                    .pay(0, 18).does(&[Now(Air, 4), With("USA", 5), With("IRN", -4), Heat(At::Gulf, 4)]).then("sun", 800, 1200),
                choose("Water is cheap. Leave it at that", "A cubic metre costs less than the bottle on this table.")
                    .does(&[Now(Approval, 1), For(Income, -8, 1200)]).then("sun", 700, 1100),
            ]),
        step("sun", "Fields in Other Countries", "tractor",
            "An investment company proposes growing the kingdom's bread abroad: half a million hectares in Ethiopia or Sudan, on a long lease. The model farm has a fountain. The people who live there now are not in the model.",
            &[
                choose("Lease, but share the harvest", "Half the grain stays, and so do the people.")
                    .pay(10, 12).does(&[Now(FoodCapacity, 7), Land("ETH", 8, 4), Land("SDN", 6, 3), Now(Prestige, 3)]),
                choose("Lease it all", "What a government signs is signed. For how long that holds is another question.")
                    .pay(5, 15).odds(50, Abroad, &[], &[Now(FoodCapacity, 11)], &[Now(FoodCapacity, 2), Land("ETH", -8, -6), Now(Prestige, -5)]),
                choose("Buy on the world market, with a reserve of a year", "It is unromantic and it fills silos.")
                    .pay(0, 10).does(&[Now(FoodCapacity, 4), With("BRA", 3)]),
                choose("Nothing for now", "The hydrologist looks at his blackboard.")
                    .does(&[Legit(-2)]),
            ]).echo(&[
                (Did("sau_saved"), "The old wheat circles are sand again. The water table has stopped falling, the hydrologist says, and has to sit down."),
                (Did("sau_wheat"), "In the north the first wells are dry. The wheat stands around them like an audience."),
            ]),
    ]),
    chain("sau_guests", "The Guests", Nation("SAU"), &[Over(G::Years, 1)], &[
        step("tents", "Two Million People, One Bridge", "house",
            "Once a year two million people from every country on earth do the same thing in the same place within the same hours. It is the largest duty the kingdom has. The engineer responsible for the pedestrian bridge asks for an appointment. He says it is not about the bridge. It is about the bridge.",
            &[
                choose("Build a new one, twice as wide, with exits", "The most expensive footbridge in history. Rightly so.")
                    .pay(5, 28).does(&[Legit(8), Mood(Of::Faith, 8), Region("southeast_asia", 2), Region("south_asia", 2)]).mark("sau_bridge").then("quota", 500, 900),
                choose("Better signs and a thousand stewards", "In forty languages, by people who speak nine.")
                    .pay(0, 4).odds(66, Desk, &[], &[Legit(3), Mood(Of::Faith, 3)], &[Legit(-9), Now(Prestige, -7), Mood(Of::Faith, -7)]).then("quota", 500, 900),
                choose("It has held so far", "The engineer writes that sentence down, with the date.")
                    .odds(55, Luck, &[], &[], &[Legit(-12), Now(Prestige, -9), Mood(Of::Faith, -9), With("all", -2)]).then("quota", 500, 900),
            ]),
        step("quota", "Who May Come?", "globe",
            "A thousand visas for each million believers: that is the rule. Indonesia asks for more, Iran asks for respect, and everyone asks why the hotel with the view of the sanctuary costs as much as a car.",
            &[
                choose("More room for everyone", "Trains, tents, and a second and a third tier.")
                    .pay(5, 20).odds(65, Desk, &[(Did("sau_bridge"), 12, "the great bridge has proved itself")], &[For(Income, 16, 2000), Region("southeast_asia", 4), Region("south_asia", 4), Region("africa", 2)], &[Now(Approval, -2), For(Income, 5, 1200)]).then("old", 700, 1100),
                choose("Invite the Iranian delegation to dinner", "Pilgrims first. The rest can be cold.")
                    .pay(15, 0).odds(55, Abroad, &[(Dislikes("IRN", 40), -12, "the two capitals hardly speak")], &[With("IRN", 14), Heat(At::Gulf, -10), Now(Tension, -2)], &[With("IRN", -4)]).then("old", 700, 1100),
                choose("The rule is the rule", "It has the merit of being short.")
                    .does(&[Now(Administration, 1)]).then("old", 700, 1100),
            ]),
        step("old", "The Old Quarter", "buildings",
            "A developer wants to replace the old houses beside the sanctuary with a row of hotel towers. A historian has brought a photograph from 1885, in which every balcony is carved. Eleven of them still exist.",
            &[
                choose("Keep the eleven, build elsewhere", "The developer weeps. He has excellent handkerchiefs.")
                    .does(&[Mood(Of::Faith, 5), Now(Prestige, 4), Mood(Of::Business, -5)]),
                choose("Build the towers", "Ten thousand beds, and lifts that announce the hours of prayer.")
                    .does(&[For(Income, 18, 2000), Mood(Of::Business, 7), Mood(Of::Faith, -5), Now(Prestige, -2)]),
                choose("Move the balconies to a museum", "They are safe there, and have nothing to look at.")
                    .pay(0, 3).does(&[Now(Prestige, 1), For(Income, 10, 1500)]),
            ]),
    ]),
    chain("sau_after", "After Oil", Nation("SAU"), &[Over(G::Years, 10)], &[
        step("chart", "The Customers Buy Batteries", "lightning",
            "The oil will last for seventy years. The question put by the young woman from the planning ministry is another: whether anyone will still want it. She has brought photographs of filling stations with sockets.",
            &[
                choose("Become a country that makes things", "Aluminium, medicine, cars with sockets.")
                    .pay(10, 30).odds(52, Desk, &[(Did("sau_quota"), 6, "Saudis have got used to factory work")], &[Plant(Good::Metals, 2), Plant(Good::Chemicals, 2), Plant(Good::Pharma, 1), For(Income, 14, 2200)], &[Now(Cash, -10), Plant(Good::Chemicals, 1)]).mark("sau_makes").then("tax", 900, 1300),
                choose("Sell part of the oil company", "Five percent, to people who will ask to see the books.")
                    .pay(15, 0).does(&[Now(Cash, 90), Loyal(-6), Now(Administration, 2), With("USA", 4)]).then("tax", 900, 1300),
                choose("Sell faster", "Before the sockets reach Asia.")
                    .does(&[Plant(Good::Oil, 2), Now(Cash, 20), With("RUS", -5), With("IRN", -5), Mood(Of::Civic, -3)]).then("tax", 900, 1300),
            ]),
        step("tax", "The First Tax Return", "scroll",
            "For the first time in the kingdom's history there is to be a tax. It is small, five percent on shoes and telephones. Yet it changes a very old agreement: we give, you do not ask. A teacher in Jeddah has already asked.",
            &[
                choose("Then let them ask", "An elected council that sees the budget, all of it.")
                    .pay(30, 0).does(&[Legit(13), Mood(Of::Civic, 12), Loyal(-10), For(Income, 14, 2000)]),
                choose("The tax, and a cheque for poor families", "Take with one hand, give with the other, and count carefully in between.")
                    .pay(5, 8).odds(62, Desk, &[(Did("sau_makes"), 8, "there are wages to tax")], &[For(Income, 20, 2000), Now(Administration, 2)], &[Now(Approval, -4), Unrest(5)]),
                choose("No tax. Not yet", "The agreement holds. So does the deficit.")
                    .does(&[Loyal(4), Now(Approval, 2), For(Income, -12, 1500)]),
            ]),
    ]),
    // ---- Iran --------------------------------------------------------------------
    chain("irn_kiosk", "The Newspaper Kiosk", Nation("IRN"), &[], &[
        step("queue", "People Queue for Print", "newspaper",
            "At seven in the morning people queue at the kiosk by the university. There are thirty newspapers, half of them younger than their readers' shoes. They write about corruption, courts and poetry. The judiciary subscribes to all of them, and reads with a red pencil.",
            &[
                choose("Protect the papers", "A word from the top. The red pencil hesitates.")
                    .pay(20, 0).does(&[Mood(Of::Civic, 12), People(Folk::Students, 8), Mood(Of::Faith, -6), Loyal(-5), With("FRA", 4), With("DEU", 4)]).mark("irn_press").then("dorm", 400, 800),
                choose("Let the courts and the editors wrestle", "Whatever is closed on Monday reopens on Wednesday under a new name.")
                    .does(&[Mood(Of::Civic, 1), Legit(1)]).then("dorm", 400, 800),
                choose("Close the loudest twelve", "The kiosk now sells cigarettes, chewing gum and silence.")
                    .does(&[Loyal(6), Mood(Of::Faith, 4), Mood(Of::Civic, -12), People(Folk::Students, -9), Legit(-4)]).mark("irn_closed").then("dorm", 400, 800),
            ]),
        step("dorm", "Lights in the Dormitory", "graduation",
            "Students have occupied their canteen, first on account of the soup, then on account of everything. On the wall hangs a list of forty demands. Number one is freedom, number forty is a new cook.",
            &[
                choose("Go there and answer all forty", "Beginning with the cook. One has to win somewhere.")
                    .odds(58, Home, &[(Did("irn_press"), 10, "the papers have reported fairly on you"), (Did("irn_closed"), -10, "they have not forgotten the kiosk")], &[Legit(7), People(Folk::Students, 9), Unrest(-7)], &[Loyal(-5), Unrest(5)]).then("scarf", 700, 1100),
                choose("Send the cook, and wait", "By the third good soup the occupation has halved.")
                    .pay(0, 1).does(&[Unrest(-3), People(Folk::Students, 2)]).then("scarf", 700, 1100),
                choose("Send the militia", "They come on motorcycles, at night.")
                    .does(&[Unrest(-3), Loyal(5), Mood(Of::Security, 5), People(Folk::Students, -13), Legit(-8), Infamy(5)]).then("scarf", 700, 1100),
            ]),
        step("scarf", "Two Centimetres", "people",
            "In northern Tehran the scarves have slipped two centimetres in five years. A commander has measured it. He calls it a question of state. A woman, who is a judge's daughter and a surgeon, calls it a question of wind.",
            &[
                choose("Withdraw the patrols", "There is a great deal of real crime for them to discover.")
                    .pay(20, 0).does(&[Mood(Of::Civic, 10), Mood(Of::Professionals, 8), Mood(Of::Faith, -8), Loyal(-6), Now(Approval, 3)]),
                choose("Leave it to each city", "In one city wind is allowed, in the next it is not.")
                    .does(&[Mood(Of::Civic, 3), Mood(Of::Faith, -2)]),
                choose("Tighten the rules", "The commander is issued a longer ruler.")
                    .does(&[Mood(Of::Faith, 7), Loyal(5), Mood(Of::Civic, -11), Mood(Of::Professionals, -7), Unrest(5)]),
            ]),
    ]),
    chain("irn_petrol", "Petrol Cheaper Than Water", Nation("IRN"), &[], &[
        step("tanker", "A River Flowing Outwards", "drop",
            "A litre of petrol costs less than a litre of water. Therefore everyone drives, everywhere, always, and lorries with double floors cross the border by night. The country with the second-largest gas reserves on earth imports petrol, because the refineries were built by engineers now in Los Angeles.",
            &[
                choose("Raise the price and pay everyone the difference", "Money into every account first, then the new sign.")
                    .pay(20, 10).odds(56, Desk, &[(Over(G::Approval, 55), 6, "people believe the money will come")], &[For(Income, 26, 2000), Now(EnergyCapacity, 5), Legit(4)], &[Unrest(10), Now(Approval, -4)]).mark("irn_priced").then("gas", 700, 1100),
                choose("Build refineries", "With bolts from nine countries, two of which do not know that they supplied them.")
                    .pay(5, 26).does(&[Plant(Good::Oil, 1), Plant(Good::Chemicals, 2), Now(EnergyCapacity, 5)]).mark("irn_refined").then("gas", 700, 1100),
                choose("Ration it with a card", "Within a week there is a market in cards.")
                    .does(&[Now(EnergyCapacity, 3), Now(Approval, -3), Unrest(4), For(Income, 8, 1200)]).then("gas", 700, 1100),
                choose("Leave it", "The lorries with the double floors sound their horns.")
                    .does(&[For(Income, -12, 1200), Now(Approval, 1)]).then("gas", 700, 1100),
            ]),
        step("gas", "The Field Under Two Flags", "fire",
            "Under the Gulf lies the largest gas field in the world. Half of it is Iran's, half Qatar's, and the gas does not know that. Qatar has nine foreign companies there, and drinks from the common glass with nine straws.",
            &[
                choose("Good terms for foreign firms", "Parliament will call it a second colonisation. The straw will be longer.")
                    .pay(20, 0).odds(55, Abroad, &[(Sanctioned, -20, "banks will not touch the contracts"), (Likes("FRA", 10), 10, "Paris wants in")], &[Plant(Good::Gas, 3), For(Income, 22, 1800), With("FRA", 5), With("JPN", 4)], &[Loyal(-4), Mood(Of::Business, -4)]).then("bill", 800, 1200),
                choose("Do it ourselves", "Slower. When it is finished, though, nobody can switch it off by letter.")
                    .pay(5, 24).does(&[Plant(Good::Gas, 1), Science(50), Loyal(5), Now(Prestige, 3)]).mark("irn_selfmade").then("bill", 800, 1200),
                choose("Put the contracts before the voters", "Page after page is read out on the radio at night. It becomes a cult programme.")
                    .only(VOTE).pay(10, 0).does(&[Legit(5), Votes(4), Plant(Good::Gas, 1)]).then("bill", 800, 1200),
                choose("Give the field to the Guards' engineers", "They have never drilled for gas. They have never said so, either.")
                    .only(CLOSED).does(&[Loyal(6), Mood(Of::Security, 6), Plant(Good::Gas, 1), Mood(Of::Business, -7)]).then("bill", 800, 1200),
                choose("Agree with Qatar to drink more slowly", "Two neighbours, one glass, and a scale.")
                    .odds(42, Abroad, &[], &[Land("QAT", 10, 3), Heat(At::Gulf, -8), For(Income, 8, 1600)], &[Land("QAT", -2, 0)]).then("bill", 800, 1200),
            ]),
        step("bill", "Who Gets the Oil Money?", "scales",
            "Someone in the government has said on the radio that every family owns a share of the oil. It was the best sentence of the year, and now every family would like to see it. The central bank asks you to consider that money, too, can be spilt.",
            &[
                choose("Put it in a fund with two keys", "The parliament has one and the bank the other. Both are called stingy.")
                    .pay(15, 0).does(&[For(Income, 14, 2200), Legit(3), Now(Approval, -2)]),
                choose("Cash for every family", "On the first of the month the bakeries are full. By the twentieth so are the prices.")
                    .pay(0, 28).does(&[Now(Approval, 5), People(Folk::Precarious, 9), For(PublicMood, -2, 900)]),
                choose("Spend it on roads, wells and wages", "Whoever builds the roads happens to be someone's brother-in-law.")
                    .odds(50, Desk, &[(Did("irn_priced"), 8, "the ministries have learned to pay out fairly"), (Did("irn_selfmade"), 6, "there are engineers who can build")], &[People(Folk::Farmers, 7), For(Income, 12, 1600)], &[Legit(-5), Mood(Of::Business, 3)]),
            ]).echo(&[(Did("irn_refined"), "At least the petrol is your own by now. It smells, say patriots, distinctly better.")]),
    ]),
    chain("irn_lake", "The Salt Lake", Nation("IRN"), &[Over(G::Years, 2)], &[
        step("ship", "A Ferry on Dry Land", "waves",
            "In the north-west lies a ferry in the desert. Ten years ago it crossed a lake as big as Luxembourg. Forty dams and fifty thousand wells have drunk the lake for apples and sugar beet. When the wind blows, the salt comes to the villages, and coughs along with them.",
            &[
                choose("Open the dams in winter", "The apple growers stand on the dam wall. They have brought sticks, and apples.")
                    .pay(15, 6).does(&[Mood(Of::Civic, 8), Mood(Of::Farmers, -8), People(Folk::Minorities, 5), Legit(4)]).mark("irn_opened").then("river", 700, 1100),
                choose("Teach the farmers to use half the water", "Drip by drip, village by village, tea by tea.")
                    .pay(5, 12).odds(58, Desk, &[], &[Now(FoodCapacity, 6), Mood(Of::Farmers, 6), Mood(Of::Civic, 5)], &[Now(FoodCapacity, 1)]).mark("irn_drip").then("river", 700, 1100),
                choose("Let the lake towns vote on the water", "Eighty percent turn out. In one village the ferry captain takes the ballot box round.")
                    .only(VOTE).does(&[Legit(4), Votes(4), Mood(Of::Civic, 4), Now(FoodCapacity, -2)]).then("river", 700, 1100),
                choose("Have the leading preachers speak for the lake", "Water is mentioned sixty-three times, one of them has counted.")
                    .only(CLOSED).does(&[Mood(Of::Faith, 4), Mood(Of::Civic, 4), Legit(2), Mood(Of::Farmers, -5)]).then("river", 700, 1100),
                choose("Build another dam", "The Water Ministry has concrete, contracts and a great sense of tradition.")
                    .pay(0, 14).does(&[Now(FoodCapacity, 4), Mood(Of::Farmers, 5), Mood(Of::Civic, -8), Unrest(3)]).then("river", 700, 1100),
            ]),
        step("river", "The Bridge with Thirty-Three Arches", "path",
            "In Isfahan the river is gone. It has been piped to a steelworks and a neighbouring province. Under the famous bridge children play football, and in the evening the old men still come to sing under the arches, where it echoes, though it used to echo better.",
            &[
                choose("Let the river run for a month", "The whole city dances on the bank. The steelworks sends a bill.")
                    .does(&[Now(Approval, 4), Legit(3), Plant(Good::Steel, -1), Mood(Of::Business, -4)]).then("ground", 800, 1200),
                choose("Move the steelworks to the sea", "It should have been there from the start, but the sea had no member of parliament.")
                    .pay(10, 25).does(&[Plant(Good::Steel, 1), Mood(Of::Civic, 7), Legit(4)]).then("ground", 800, 1200),
                choose("Two provinces, one committee", "They meet halfway. There is a well there. It is dry.")
                    .odds(40, Desk, &[(Did("irn_drip"), 12, "the fields have learned to manage with less")], &[Unrest(-5), Now(Administration, 1)], &[Unrest(6), Mood(Of::Farmers, -5)]).then("ground", 800, 1200),
            ]),
        step("ground", "The City Is Sinking", "buildings",
            "Tehran is sinking by a hand's width a year, because the water beneath it has been drunk. Railway lines curl. A geologist has been warning about it for a decade, in ever smaller lecture halls. Now one of the lecture halls has a crack.",
            &[
                choose("Close the wells of the powerful first", "The foundations, the garrison, the golf course nobody talks about.")
                    .pay(25, 0).odds(48, Circle, &[(Did("irn_opened"), 10, "you have done it once already")], &[Legit(9), Mood(Of::Civic, 8), Now(FoodCapacity, 3)], &[Loyal(-9)]),
                choose("Pipe water from the sea", "Eight hundred kilometres uphill. Water does not care for it.")
                    .pay(0, 38).does(&[Now(FoodCapacity, 5), Now(EnergyCapacity, -3), Plant(Good::Machinery, 1)]),
                choose("Give the geologist a bigger lecture hall", "He asks for one on firm ground.")
                    .does(&[Mood(Of::Professionals, 3), Legit(-2)]),
            ]),
    ]),
    chain("irn_foundations", "The Foundations", Nation("IRN"), &[Over(G::Years, 3)], &[
        step("books", "A Charity with an Airline", "vault",
            "After the revolution the confiscated fortunes were given to foundations for the poor. They now own hotels, ports, a soft-drinks factory and perhaps a fifth of the economy. They pay no tax and answer to nobody. Your tax inspector knocked. He was given tea, and later his coat.",
            &[
                choose("Tax them like everyone else", "Like everyone else! The word goes round the bazaar like a rumour of rain.")
                    .pay(30, 0).odds(44, Circle, &[(Happy(Of::Faith, 60), 10, "the seminaries are on your side")], &[For(Income, 34, 2200), Legit(8), Mood(Of::Business, 8)], &[Loyal(-11), Now(EliteSupport, -6), Legit(1)]).mark("irn_taxed").then("tower", 700, 1100),
                choose("Ask them to build hospitals", "Large ones, with a plaque.")
                    .pay(10, 0).does(&[People(Folk::Precarious, 7), Now(Approval, 2), Loyal(1)]).then("tower", 700, 1100),
                choose("Drink the tea", "It is excellent tea.")
                    .does(&[Loyal(6), Mood(Of::Business, -5), For(Income, -6, 1200)]).then("tower", 700, 1100),
            ]),
        step("tower", "The Guards Build a Metro", "shield",
            "The Revolutionary Guard's construction company has won the contract for the metro, the dam and the telephone company. It was the only bidder, as the others remembered other appointments. The tunnels are good. The invoice is guarded.",
            &[
                choose("Open tenders, sealed envelopes", "The first envelope contains a photograph of the bidder's house. The second a price.")
                    .pay(20, 0).odds(46, Desk, &[(Did("irn_taxed"), 12, "they have seen that nobody is exempt")], &[Now(Administration, 4), Legit(6), Mood(Of::Business, 9), For(Income, 12, 1800)], &[Loyal(-8), Mood(Of::Security, -6)]),
                choose("Let them build", "It is being built. In this region that is a compliment.")
                    .does(&[Mood(Of::Security, 9), Loyal(6), Now(EnergyCapacity, 3), Mood(Of::Business, -8), Now(Administration, -1)]),
                choose("Split it: soldiers dig, others run it", "The trains are punctual, and the conductor salutes.")
                    .pay(10, 4).does(&[Mood(Of::Security, 3), Now(Approval, 2), For(Income, 6, 1500)]),
            ]),
    ]),
    chain("irn_lounge", "The Departure Lounge", Nation("IRN"), &[Over(G::Years, 8)], &[
        step("medal", "Gold in Mathematics", "medal",
            "The country's six best young mathematicians came home from the Olympiad with four gold medals. They were received at the airport with flowers. By autumn five of them were back at the airport, with luggage. Their professor accompanied them. He left his plants to the caretaker.",
            &[
                choose("An institute with no guards at the gate", "And one rule: whoever is curious may come in.")
                    .pay(15, 16).does(&[Science(130), Mood(Of::Professionals, 9), People(Folk::Students, 7), Loyal(-4)]).mark("irn_institute").then("bridge", 800, 1200),
                choose("Invite those abroad to teach for a month a year", "They come with chocolate, ideas and return tickets.")
                    .pay(15, 3).odds(60, Home, &[(Did("irn_press"), 10, "there is something to read at the kiosk")], &[Science(70), With("USA", 4), With("FRA", 4), Mood(Of::Professionals, 6)], &[Mood(Of::Professionals, -5), Loyal(-3)]).then("bridge", 800, 1200),
                choose("Ban the good ones from leaving", "Good at mathematics, they work out the way over the mountains.")
                    .does(&[Mood(Of::Professionals, -11), People(Folk::Students, -9), Loyal(3), Legit(-4)]).then("bridge", 800, 1200),
            ]),
        step("bridge", "A Letter Without a Letterhead", "envelope",
            "Through an embassy that belongs to neither side comes a sheet of paper without a letterhead. An American official asks whether there is anything one might talk about: earthquakes, perhaps, or drugs, or pistachios. Everyone at the table denies having seen the sheet. Everyone is holding a copy.",
            &[
                choose("Reply with a list of nine subjects", "The ninth is pistachios. The first eight are not.")
                    .pay(30, 0).odds(42, Abroad, &[(Dislikes("USA", 60), -12, "the hostility runs deep"), (Did("irn_institute"), 8, "scientists on both sides already write to each other")], &[With("USA", 28), Relief("USA"), Now(Tension, -5), Heat(At::Gulf, -14), Now(Prestige, 9), Loyal(-5)], &[Loyal(-9), With("USA", -4)]),
                choose("Earthquakes only", "The ground shakes for both faiths and for neither.")
                    .pay(10, 0).does(&[With("USA", 8), With("JPN", 4), Loyal(-2)]),
                choose("Publish the sheet", "On page one. It is the end of a conversation that had not begun.")
                    .does(&[Loyal(8), With("USA", -10), Mood(Of::Security, 5), Now(Tension, 2)]),
            ]),
    ]),
    // ---- South Africa ------------------------------------------------------------
    chain("zaf_clinic", "The Long Queue at the Clinic", Nation("ZAF"), &[], &[
        step("nurse", "A Nurse Counts", "medic",
            "One adult in five carries the virus. In a clinic near Durban a nurse keeps two books: one for births, one for funerals. The medicine that keeps people alive exists. It costs more in a month than her patients earn in a year. Some at your table wish to discuss whether the experts are right. The nurse has not got time.",
            &[
                choose("Treat everyone, now", "Buy, copy or beg for the pills. The court cases can queue behind the patients.")
                    .pay(20, 35).does(&[Legit(9), People(Folk::Precarious, 11), For(PublicMood, 3, 2000), With("USA", -3), Now(Prestige, 4)]).mark("zaf_treated").then("patent", 500, 900),
                choose("Mothers and children first", "A single tablet saves a newborn. It costs less than the form.")
                    .pay(5, 10).does(&[Legit(4), People(Folk::Precarious, 5)]).then("patent", 500, 900),
                choose("Commission a review of the science", "The report will be balanced. The two books will not.")
                    .does(&[Legit(-9), Mood(Of::Professionals, -10), Mood(Of::Civic, -10), For(Income, -10, 1500)]).mark("zaf_doubt").then("patent", 500, 900),
            ]),
        step("patent", "The Companies Against the Country", "gavel",
            "The makers of the drugs are taking you to court because you want to buy copies from India. They are defending the principle of invention. On the steps opposite stand several thousand people in white T-shirts, and defend the principle of breathing.",
            &[
                choose("Fight it out", "Let them explain it to the cameras, under oath.")
                    .pay(20, 0).odds(64, Home, &[(Did("zaf_treated"), 12, "patients are already on the pills"), (Did("zaf_doubt"), -20, "they quote your own review")], &[Legit(7), Now(Prestige, 8), With("IND", 6), With("BRA", 5), Region("africa", 4)], &[Legit(-5), Now(Cash, -8)]).then("orphan", 700, 1100),
                choose("Settle for a discount", "Ninety percent off, provided nobody mentions the other price.")
                    .pay(5, 8).does(&[People(Folk::Precarious, 5), Mood(Of::Business, 4), Now(Approval, 1)]).then("orphan", 700, 1100),
                choose("Make the drugs at home", "A factory in a province that needs both.")
                    .pay(5, 22).does(&[Plant(Good::Pharma, 1), Science(40), Mood(Of::Labour, 5)]).then("orphan", 700, 1100),
                choose("Withdraw the law", "The T-shirts are being reprinted.")
                    .does(&[Legit(-7), Mood(Of::Civic, -10), With("USA", 4)]).then("orphan", 700, 1100),
            ]),
        step("orphan", "The Head of the Household Is Eleven", "heart",
            "A social worker from KwaZulu-Natal presents a family: four children, the eldest is eleven and does the shopping. There are a hundred thousand such households. She has not come to complain, she says. She has come because the grant form requires an adult's signature.",
            &[
                choose("Change the form, then everything else", "Grants, grandmothers' pensions, a school meal that also works in the holidays.")
                    .pay(5, 18).does(&[People(Folk::Precarious, 9), Legit(6), Votes(8)]),
                choose("Pay the neighbours who already help", "Forty thousand women who have been doing it for nothing.")
                    .pay(5, 10).does(&[Mood(Of::Civic, 9), People(Folk::Precarious, 6), Mood(Of::Labour, 3)]),
                choose("Accept the eleven-year-old's signature", "She has very neat handwriting.")
                    .does(&[Legit(2), People(Folk::Precarious, 2)]),
            ]).echo(&[(Did("zaf_treated"), "The nurse near Durban has written. The second book is still open, but she started the first one's third volume in the spring.")]),
    ]),
    chain("zaf_grid", "The Reserve Margin", Nation("ZAF"), &[], &[
        step("memo", "A Memo with a Date", "lightning",
            "After apartheid the lines were extended to millions of homes. The power stations stayed the same. The electricity company now writes that, if nothing is built, the lights will start to go out, and it names the year. The Treasury has filed the memo. It is a very tidy file.",
            &[
                choose("Order two enormous coal stations", "The biggest in the hemisphere. It will be said later, in every sense.")
                    .pay(5, 35).odds(50, Desk, &[(Over(G::Administration, 75), 10, "there are enough engineers left")], &[Now(EnergyCapacity, 18), Plant(Good::Coal, 1)], &[Now(EnergyCapacity, 4), Legit(-5), For(Income, -6, 1500)]).mark("zaf_coal").then("shed", 700, 1200),
                choose("Let private firms build", "The unions strike on Tuesday. By Thursday there are nine bidders.")
                    .pay(20, 0).does(&[Now(EnergyCapacity, 9), Mood(Of::Business, 8), Mood(Of::Labour, -9)]).mark("zaf_private").then("shed", 700, 1200),
                choose("File it again", "Electricity is a long way down the list, and the list is long.")
                    .does(&[Now(EnergyCapacity, -8)]).then("shed", 700, 1100),
            ]),
        step("shed", "Two Hours Without", "clock",
            "There is a word for it now, and a timetable: today Soweto from six to eight, tomorrow Sandton. Restaurants cook on gas, mines pull their people out of the shaft and someone has made a very successful song of the timetable.",
            &[
                choose("Pay the big smelters to switch off", "Aluminium can wait for dinner.")
                    .pay(0, 12).does(&[Now(Approval, 3), Plant(Good::Metals, -1), Now(EnergyCapacity, 4)]).then("sunroof", 700, 1100),
                choose("Clean out the electricity company", "It has eleven levels of management and one spanner.")
                    .pay(20, 0).odds(50, Desk, &[(Did("zaf_coal"), -6, "the contractors have powerful friends"), (Did("zaf_private"), 8, "there is competition now")], &[Now(EnergyCapacity, 8), Now(Administration, 3), Legit(5)], &[Mood(Of::Labour, -7), Votes(-5)]).then("sunroof", 700, 1100),
                choose("Learn the song", "The people know it already.")
                    .does(&[Now(Approval, -4), For(Income, -12, 700)]).then("sunroof", 700, 1100),
            ]),
        step("sunroof", "The Sunniest Place on Earth", "star",
            "In the Northern Cape there are three hundred and thirty cloudless days a year and little else. A former miner has covered his goat shed with panels and now sells light to his neighbours. The company considers whether that is legal. The goats enjoy the shade.",
            &[
                choose("Make it legal, for everyone", "One sentence. It takes away a monopoly that is a hundred years old.")
                    .pay(20, 0).does(&[Now(EnergyCapacity, 10), Mood(Of::Business, 6), People(Folk::Precarious, 4), Mood(Of::Labour, -4)]),
                choose("Big solar farms, paid for by Berlin and Paris", "They have money and a guilty conscience about their own coal.")
                    .pay(10, 5).odds(60, Abroad, &[(Likes("DEU", 15), 10, "Berlin is keen")], &[Now(EnergyCapacity, 12), With("DEU", 5), With("FRA", 5), Science(30)], &[Now(EnergyCapacity, 3)]),
                choose("Fine the goat shed", "The song gets a third verse.")
                    .does(&[Now(Approval, -3), Mood(Of::Labour, 2)]),
            ]),
    ]).driven(&[(Under(G::Energy, 115), 8)]),
    chain("zaf_shaft", "The Deep Shafts", Nation("ZAF"), &[Over(G::Years, 1)], &[
        step("gold", "Four Kilometres Down", "mountains",
            "The richest reef in history built Johannesburg, and those who dug it live in hostels, sixteen to a room. The easy gold is gone. What remains lies four kilometres down, where the rock is as hot as a stove. The companies wish to talk about costs. The union wishes to talk about the lift.",
            &[
                choose("A law on lungs, lifts and wages", "And compensation for forty years of dust.")
                    .pay(15, 5).does(&[Mood(Of::Labour, 11), Mood(Of::Business, -7), Legit(5), Plant(Good::Metals, -1)]).mark("zaf_lungs").then("platinum", 600, 1000),
                choose("A quarter of every mine for black owners", "The question is which quarter, and which owners.")
                    .pay(15, 0).odds(52, Desk, &[], &[People(Folk::Owners, 5), Legit(6), Votes(6)], &[Legit(-5), Mood(Of::Labour, -5), Mood(Of::Business, -4)]).mark("zaf_shares").then("platinum", 600, 1000),
                choose("Bring mine owners and miners before a public hearing", "A widow speaks for four minutes. Nobody touches the biscuits.")
                    .only(VOTE).pay(12, 2).does(&[Legit(7), Votes(6), Mood(Of::Labour, 5), Mood(Of::Business, -3)]).then("platinum", 600, 1000),
                choose("Take the mines into state hands", "Four kilometres down it makes no difference at first.")
                    .only(CLOSED).pay(15, 20).does(&[Mood(Of::Labour, 8), Mood(Of::Business, -13), Loyal(4), Plant(Good::Metals, 1)]).then("platinum", 600, 1000),
                choose("Keep the companies happy", "They have moved their head offices to London. It is only an address, they say.")
                    .does(&[Mood(Of::Business, 8), Mood(Of::Labour, -8), For(Income, 8, 1200)]).then("platinum", 600, 1000),
            ]),
        step("platinum", "Singing at the Shaft Gate", "fist",
            "Three thousand platinum miners are camping at the shaft gate, singing in shifts, and are not going down. They have outgrown their union and do not trust the new one entirely either. Across the road there is wire, and behind the wire frightened policemen.",
            &[
                choose("Go to the gate yourself", "Without the convoy, in ordinary shoes.")
                    .odds(56, Home, &[(Did("zaf_lungs"), 15, "they remember the law on lungs")], &[Legit(10), Unrest(-9), Mood(Of::Labour, 9)], &[Now(Approval, -3), Unrest(3)]).then("museum", 700, 1100),
                choose("Withdraw the police, send a mediator", "A bishop, a thermos flask and four days' time.")
                    .pay(10, 3).does(&[Unrest(-4), Mood(Of::Labour, 4), Mood(Of::Business, -4), Legit(2)]).then("museum", 700, 1100),
                choose("Clear the road", "Everyone in the room knows what the word can mean.")
                    .odds(40, Force, &[], &[Unrest(-3), Mood(Of::Business, 5), Mood(Of::Labour, -10)], &[Legit(-15), Unrest(13), Mood(Of::Labour, -16), Now(Prestige, -9), Infamy(5)]).then("museum", 700, 1100),
            ]),
        step("museum", "What Is Left in the Rock", "package",
            "The country sells rock and buys back the things made of it, at forty times the price. A chemist holds up a catalytic converter: one day a car will come out of this tap and drip only water. South Africa has three quarters of the world's platinum. It has no such car.",
            &[
                choose("Refine and build it here", "Laboratories, factories and a decade of patience.")
                    .pay(10, 24).odds(54, Desk, &[(Over(G::Energy, 118), 12, "there is electricity for the furnaces")], &[Plant(Good::Chemicals, 2), Plant(Good::Vehicles, 1), Science(70), People(Folk::Workers, 7)], &[Now(Cash, -5)]),
                choose("Tax raw exports", "Beijing and Osaka study the small print.")
                    .does(&[Now(Cash, 18), Mood(Of::Business, -6), With("CHN", -4), With("JPN", -4)]),
                choose("Dig and sell", "As we always have. The hole is already there.")
                    .does(&[Plant(Good::Metals, 1), For(Income, 6, 1200)]),
            ]).echo(&[(Did("zaf_shares"), "The new owners of the quarter have asked that nothing be changed for the time being. They have become quite deaf in that ear.")]),
    ]),
    chain("zaf_claim", "A Farm Called Welgevonden", Nation("ZAF"), &[Over(G::Years, 1)], &[
        step("deed", "Two Deeds for One Farm", "tractor",
            "An old man lays two papers on the table: the title deed of his grandfather, and the letter by which it was taken from him in 1937. The farm is called Welgevonden, well found. The present owner was born there too. He has brought his own papers, and a tin of rusks.",
            &[
                choose("Buy it at a fair price and give it back", "Fair to both. Dear for you.")
                    .pay(10, 20).does(&[Legit(6), People(Folk::Farmers, 7), Mood(Of::Farmers, 2), Votes(5)]).mark("zaf_bought").then("harvest", 600, 1000),
                choose("Change the constitution, take it without payment", "The banks have the farm as collateral. They read quickly.")
                    .pay(30, 0).odds(45, Circle, &[], &[People(Folk::Precarious, 10), Votes(14), Mood(Of::Business, -13), Now(FoodCapacity, -5)], &[Votes(-6), Mood(Of::Business, -8), Legit(-3)]).then("harvest", 600, 1000),
                choose("Settle it village by village, in the open", "Under a tree, with a judge, a drum and two flasks of tea.")
                    .only(VOTE).pay(10, 6).does(&[Legit(5), Votes(5), People(Folk::Farmers, 5)]).then("harvest", 600, 1000),
                choose("Assign the farms by decree", "The list is ready by Monday. Several names on it are familiar.")
                    .only(CLOSED).does(&[People(Folk::Precarious, 5), Loyal(5), Now(FoodCapacity, -4), Mood(Of::Business, -8)]).then("harvest", 600, 1000),
                choose("Leave it to the claims court", "It has eighty thousand cases, and four judges with bad backs.")
                    .does(&[Legit(-3), People(Folk::Precarious, -4)]).then("harvest", 600, 1000),
            ]),
        step("harvest", "And Then Came the Drought", "grains",
            "The farm has new owners now, forty families. They have the land, but no tractor, no bank and no neighbour who will lend them one or explain the other. The maize is knee-high. It ought to be shoulder-high.",
            &[
                choose("Teachers, tractors and ten years of patience", "Including, if he is willing, the old owner with his rusks.")
                    .pay(5, 14).odds(64, Desk, &[(Did("zaf_bought"), 14, "the old owner stayed to help")], &[Now(FoodCapacity, 8), Legit(7), People(Folk::Farmers, 8)], &[Now(FoodCapacity, 1)]),
                choose("Merge them into large cooperatives", "With one manager for forty families, who has never grown maize, but has a car.")
                    .pay(0, 7).does(&[Now(FoodCapacity, 4), Mood(Of::Farmers, -5), Now(Administration, -1)]),
                choose("Whoever has land must manage alone", "It was said in 1913, too, by others.")
                    .does(&[Now(FoodCapacity, -3), People(Folk::Farmers, -6)]),
            ]),
    ]),
    chain("zaf_river", "Across the Limpopo", Nation("ZAF"), &[Over(G::Years, 7)], &[
        step("reeds", "They Come Through the Reeds", "people",
            "A neighbour to the north is falling apart, quietly and with elections. A million people have waded through the Limpopo at night, among them teachers, whom you need, and everyone else, who needs you. In the townships they say: there are not enough jobs for us.",
            &[
                choose("Papers for everyone who is here", "Whoever pays tax can also call the police.")
                    .pay(20, 8).does(&[For(Income, 9, 1800), People(Folk::Precarious, -5), Now(Prestige, 4), Region("africa", 4), Votes(-6)]).mark("zaf_papers").then("fire", 500, 900),
                choose("Go north and speak plainly", "To an old comrade, about old age.")
                    .pay(20, 0).odds(40, Abroad, &[(Over(G::Prestige, 55), 10, "the whole continent is listening")], &[Land("ZWE", 10, 14), Now(Prestige, 7), Region("africa", 3)], &[Land("ZWE", -4, -4), Now(Prestige, -3)]).then("fire", 500, 900),
                choose("Quiet diplomacy", "So quiet that one could mistake it for something else.")
                    .does(&[Land("ZWE", 2, -5), Mood(Of::Civic, -6)]).then("fire", 500, 900),
            ]),
        step("fire", "Burning Shops", "fire",
            "In a township near Johannesburg shops belonging to foreigners are burning. By evening it is eleven townships. An old woman stands in front of a Somali grocer's door with a frying pan and lets nobody through. She says that in 1985 a stranger hid her son.",
            &[
                choose("Stand next to her", "The frying pan stays with her. She insists.")
                    .odds(66, Home, &[(Did("zaf_papers"), 6, "the grocer has papers and neighbours who say so")], &[Legit(10), Unrest(-8), Now(Prestige, 6), Region("africa", 4)], &[Unrest(3), Votes(-5)]),
                choose("Send in the army", "For the first time in a township since those days. Everyone notices.")
                    .does(&[Unrest(-6), Mood(Of::Security, 5), Mood(Of::Civic, -5), Legit(-2)]),
                choose("Promise more jobs and fewer foreigners", "The pan would like a word with you.")
                    .does(&[Votes(8), Region("africa", -7), Now(Prestige, -7), People(Folk::Minorities, -9)]),
            ]),
    ]),
];
