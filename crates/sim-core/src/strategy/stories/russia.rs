//! Russia.
//!
//! Background around 1 January 2000: a default behind it, most of the export income
//! from oil and gas, great companies bought cheaply in the 1990s, a war in the North
//! Caucasus, a population falling by hundreds of thousands a year, gas sold to Europe
//! through Ukraine, and a Black Sea Fleet that rents its main port on Ukrainian soil
//! under a treaty of 1997. Crimea is Ukrainian throughout. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("rus_tycoons", "The Men Who Bought Everything", Nation("RUS"), &[], &[
        step("dinner", "Seven Chairs at the Dacha", "briefcase",
            "Seven men own half of what the country exports. They bought it for the price of a good hotel. Tonight they are at your table, admiring the mushrooms and waiting to hear whether the past is past.",
            &[
                choose("Keep your companies, stay out of politics", "A sentence that sounds like a gift and fits like a collar.")
                    .odds(62, Home, &[(Happy(Of::Security, 55), 6, "they have noticed who guards the door")], &[Mood(Of::Business, 4), Legit(4), Now(Influence, 15)], &[Mood(Of::Business, -8), Legit(-3)]).mark("rus_deal").then("case", 700, 1100),
                choose("Make them pay the taxes they skipped", "The bill has nine zeros and a polite covering letter.")
                    .pay(15, 0).does(&[Now(Cash, 40), Mood(Of::Business, -10), Now(Approval, 3)]).mark("rus_paid").then("case", 700, 1100),
                choose("Take the oil back", "Prosecutors first, auction later, one bidder.")
                    .pay(20, 0).does(&[For(Income, 22, 1800), Mood(Of::Business, -15), Mood(Of::Security, 7), With("USA", -6), With("GBR", -5)]).mark("rus_seized").then("case", 700, 1100),
                choose("Eat the mushrooms, say nothing", "They will spend a month interpreting it.")
                    .does(&[Mood(Of::Business, 5), Legit(-3), Now(EliteSupport, 3)]).then("case", 600, 1000),
            ]),
        step("case", "One of Them Buys a Newspaper", "newspaper",
            "The richest of the seven has discovered public opinion. He has bought a newspaper, a chess club and a television channel that has begun to be funny about you. The Security Council does not laugh. It has brought a folder.",
            &[
                choose("Beat him on air", "Hire better jokes.")
                    .pay(20, 3).odds(48, Circle, &[(Lives(Statute::FreePress), 10, "people can compare both channels")], &[Now(Approval, 4), Legit(5)], &[Now(Approval, -4), Votes(-10)]).then("heirs", 800, 1200),
                choose("Open the folder", "Every fortune of that decade has a folder.")
                    .does(&[Mood(Of::Security, 8), Mood(Of::Civic, -10), Mood(Of::Business, -8), With("all", -2), Legit(-3), Now(Influence, 20)]).mark("rus_folder").then("heirs", 800, 1200),
                choose("Leave him alone", "It is, after all, not illegal. The folder's authors are looking at you strangely.")
                    .does(&[Mood(Of::Civic, 6), Mood(Of::Security, -6), Now(Approval, -1)]).then("heirs", 800, 1200),
            ]),
        step("heirs", "New Men, Old Appetite", "crown",
            "The owners have changed. The new ones used to carry your briefcase. An honest accountant at the Audit Chamber, there is always one, has sent you a table of what they pay for steel pipe and what steel pipe costs.",
            &[
                choose("Publish the table", "And find the accountant a bodyguard.")
                    .pay(25, 0).does(&[Legit(8), Now(Administration, 3), Now(EliteSupport, -10), Mood(Of::Civic, 8), Loyal(-8)]),
                choose("Have a private word with your friends", "They will return a third of it, in cash, offended.")
                    .odds(60, Circle, &[(Did("rus_folder"), 8, "they have seen what a folder can do")], &[Now(Cash, 25), Now(EliteSupport, -2)], &[Now(EliteSupport, -6), Loyal(-5)]),
                choose("Make every official publish what they own", "Several turn out to have very gifted mothers-in-law.")
                    .only(VOTE).pay(20, 0).odds(50, Home, &[], &[Legit(8), Now(Administration, 3), Votes(6)], &[Now(LegislativeSupport, -7)]),
                choose("Rotate them before they take root", "Every three years, a thousand kilometres. The removal firms belong to a friend.")
                    .only(CLOSED).pay(5, 0).does(&[Loyal(-3), Now(Administration, 2)]),
                choose("Promote the accountant to Vladivostok", "A fine city. Nine time zones of quiet.")
                    .does(&[Loyal(6), Now(EliteSupport, 5), Legit(-6), For(Income, -8, 1200)]),
            ]).echo(&[(Did("rus_deal"), "You promised once that the rules would be the same for everyone.")]),
    ]),
    chain("rus_mountains", "The Mountains", Nation("RUS"), &[], &[
        step("general", "The General Says Two Weeks", "mountains",
            "The war in the North Caucasus is, on the general's map, almost over. It was almost over in the last map too. The mothers of conscripts stand outside the ministry every Thursday, holding photographs, saying nothing.",
            &[
                choose("Talk to anyone who will put down a rifle", "An amnesty, a table, and tea with people who tried to kill you.")
                    .pay(25, 0).odds(45, Home, &[(Cool(At::Caucasus, 40), 8, "the region is calmer than it was")], &[Unrest(-6), Legit(6), Now(Prestige, 4), Heat(At::Caucasus, -8)], &[Mood(Of::Security, -8), Now(Approval, -3)]).mark("rus_talks").then("ruins", 500, 900),
                choose("Hand the job to a local strongman", "His men, his rules, your money.")
                    .pay(5, 12).does(&[Unrest(-4), Legit(-4), Mood(Of::Security, -3), Mood(Of::Civic, -6)]).mark("rus_strongman").then("ruins", 500, 900),
                choose("Finish it by force", "Two weeks, says the general.")
                    .does(&[Now(Army, -3), Mood(Of::Security, 7), Mood(Of::Civic, -8), Infamy(5), Heat(At::Caucasus, 8)]).then("ruins", 500, 900),
            ]),
        step("ruins", "A City Without Windows", "buildings",
            "The guns are quiet and the capital of the republic has no roofs, no water and a surprisingly good market. The reconstruction money has left Moscow. It has not arrived. It seems to be living in Cyprus.",
            &[
                choose("Send engineers and pay them directly", "Forty trainloads of glass and an accountant on each.")
                    .pay(10, 20).does(&[Unrest(-6), Legit(5), Now(Administration, 1), People(Folk::Minorities, 6)]).then("chair", 800, 1300),
                choose("Send the money again", "Perhaps it knows the way now.")
                    .pay(0, 12).odds(40, Desk, &[(Did("rus_talks"), 12, "the elders watch the contractors")], &[Unrest(-6), People(Folk::Minorities, 5)], &[Legit(-4)]).then("chair", 800, 1300),
                choose("Tell the television it is rebuilt", "The camera will need to stand in one particular spot.")
                    .does(&[Now(Approval, 1), Unrest(3), People(Folk::Minorities, -5)]).then("chair", 700, 1100),
            ]),
        step("chair", "Whose Mountains?", "shield",
            "Ten years of silence have grown over the war. Schoolchildren there have never heard a shell. The question left is who really governs: you, a constitution, or a commander whose portrait hangs in every classroom, slightly larger than yours.",
            &[
                choose("Bring back ordinary law", "Courts, ballots and a budget one can read.")
                    .pay(20, 5).odds(50, Desk, &[(Did("rus_strongman"), -15, "the strongman likes his palace"), (Did("rus_talks"), 10, "the elders were promised this")], &[Legit(8), Now(Administration, 2), With("all", 1)], &[Unrest(9), Mood(Of::Security, -4)]),
                choose("Pay for quiet", "It is the largest item in the budget that has no name.")
                    .pay(0, 14).does(&[Unrest(-4), Legit(-2)]),
                choose("Look away", "The view of the peaks is excellent.")
                    .does(&[Legit(-4), Mood(Of::Civic, -5)]),
            ]),
    ]).driven(&[(Hot(At::Caucasus, 45), 10)]),
    chain("rus_transit", "The Neighbour's Valve", Nation("RUS"), &[Over(G::Years, 1)], &[
        step("debt", "An Unpaid Bill in Kyiv", "drop",
            "Most of the gas you sell to Europe runs through Ukraine, which pays a brotherly price for its own share, late. The gas company would like to stop being a brother. The Foreign Ministry would like to remind it whose pipes they are.",
            &[
                choose("Agree a market price, phased over years", "Boring, signed, and kept in both capitals.")
                    .pay(15, 0).does(&[For(Income, 8, 1600), Land("UKR", 5, 3), With("DEU", 5), Trust("DEU", 5)]).mark("rus_fair_gas").then("route", 700, 1100),
                choose("Cut the flow until they pay", "In January, when a point is easily felt.")
                    .odds(50, Abroad, &[], &[Now(Cash, 25), Land("UKR", 4, -8)], &[Land("UKR", -10, -8), With("DEU", -8), Trust("DEU", -10), Now(Prestige, -5)]).mark("rus_cut_gas").then("route", 500, 900),
                choose("Forgive half for favours", "A discount with a memory.")
                    .does(&[For(Income, -6, 900), Land("UKR", 8, 0), Mood(Of::Business, -3)]).then("route", 700, 1100),
            ]),
        step("route", "Pipes Have No Reverse Gear", "path",
            "Engineers have three maps on the floor: one route north under the sea, one south under another sea, one east to customers who have never been late, because they have never been customers.",
            &[
                choose("Go under the northern sea", "Straight to the Germans, past everybody else's customs house.")
                    .pay(10, 25).odds(62, Abroad, &[(Did("rus_cut_gas"), -15, "Berlin remembers January"), (Likes("DEU", 15), 8, "Berlin is friendly")], &[For(Income, 18, 2200), With("DEU", 6), Land("POL", -5, 0)], &[Now(Cash, -10), With("DEU", -4)]).then("buyers", 900, 1400),
                choose("Go east", "Four thousand kilometres of frozen swamp, then China.")
                    .pay(15, 35).does(&[For(Income, 14, 2200), With("CHN", 10), Now(EnergyCapacity, 5)]).mark("rus_east").then("buyers", 900, 1400),
                choose("Repair what we have", "Some of it was welded by grandfathers.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 3), Land("UKR", 3, 2)]).then("buyers", 900, 1300),
                choose("Roll up the maps", "The pipes hold. The welds are inspected by looking the other way.")
                    .does(&[Now(EnergyCapacity, -4), With("DEU", -2)]).then("buyers", 800, 1200),
            ]),
        step("buyers", "The Customers Learn to Read", "scroll",
            "Brussels has new rules: whoever sells the gas may not own the pipe. Several customers have bought tankers of the stuff from warm countries. The gas company says it is a phase. It has said so for three quarters running.",
            &[
                choose("Accept the rules, keep the market", "Hand over the pipes, keep the gas, lose the leverage.")
                    .does(&[With("DEU", 7), With("FRA", 6), Trust("DEU", 8), Mood(Of::Business, -3), For(Income, 8, 1500)]),
                choose("Buy politicians, not pipes", "Retired statesmen are cheaper than steel.")
                    .pay(20, 6).odds(45, Luck, &[(Did("rus_cut_gas"), -10, "nobody wants to be photographed with you")], &[For(Income, 14, 1500), Region("europe", 4)], &[Now(Prestige, -5), With("DEU", -8), With("FRA", -6), Infamy(4)]),
                choose("Turn to other buyers", "The map to the east is still on the floor.")
                    .odds(50, Desk, &[(Did("rus_east"), 25, "the eastern line is already laid")], &[For(Income, 10, 1500), With("CHN", 6)], &[For(Income, -10, 800)]),
            ]).echo(&[(Did("rus_fair_gas"), "The oldest customers still mention, with some surprise, the contract that was simply kept.")]),
    ]).driven(&[(Dear(Good::Gas, 110), 8)]),
    chain("rus_villages", "Villages Without Children", Nation("RUS"), &[Over(G::Years, 3)], &[
        step("census", "The Census-Taker's Boots", "people",
            "The census-taker walked nine kilometres to a village of two old women who do not speak to each other. There are eleven thousand villages with nobody in them at all. Men here die, on average, before they can collect a pension.",
            &[
                choose("Tax vodka and train doctors", "The first will be hated by Friday. The second will be noticed in ten years.")
                    .does(&[Now(Approval, -4), Mood(Of::Professionals, 5), For(PublicMood, 2, 2400), Now(Cash, 8)]).mark("rus_sober").then("mothers", 900, 1300),
                choose("Pay for second children", "A cheque for every cradle after the first.")
                    .pay(5, 20).does(&[People(Folk::Workers, 6), Mood(Of::Faith, 5), Votes(5)]).mark("rus_cradle").then("mothers", 900, 1300),
                choose("Close the empty places kindly", "One bus, two old women, separate seats.")
                    .does(&[For(Income, 6, 1200), Mood(Of::Farmers, -7), Unrest(2)]).then("mothers", 800, 1200),
            ]),
        step("mothers", "Who Will Do the Work?", "users",
            "Moscow is being built by men from Tajikistan and Uzbekistan who sleep in the cellars of the towers they put up. The construction lobby finds them indispensable. A part of the public finds them on the metro.",
            &[
                choose("Give them papers and schools", "Whoever builds the city may live above the ground in it.")
                    .pay(15, 6).does(&[People(Folk::Minorities, 8), For(Income, 10, 2000), Votes(-6), Land("TJK", 6, 3), Land("UZB", 5, 2)]).mark("rus_papers").then("space", 900, 1400),
                choose("Work permits, renewed yearly", "The queue will create a small industry of men who sell places in it.")
                    .does(&[For(Income, 7, 1600), Now(Administration, -1), Land("UZB", 2, 0)]).then("space", 900, 1400),
                choose("Let the regions decide how many they need", "Eighty-nine answers, of which one is a poem.")
                    .only(VOTE).does(&[Votes(3), For(Income, 5, 1200), Now(Administration, -1)]).then("space", 900, 1400),
                choose("Organised recruitment, with barracks and return tickets", "Efficient. On the return ticket the date is already filled in.")
                    .only(CLOSED).pay(0, 5).does(&[For(Income, 9, 1200), People(Folk::Minorities, -6), Infamy(2)]).then("space", 900, 1400),
                choose("Send them home before the vote", "The towers will wait.")
                    .does(&[Votes(7), For(Income, -10, 700), Land("TJK", -6, -5), People(Folk::Minorities, -8)]).then("space", 900, 1400),
            ]),
        step("space", "Six Time Zones of Forest", "map",
            "East of the Yenisei there are fewer people than in one Chinese province's second city. A governor proposes to give a hectare to anyone who will come and stay five years. He has included a photograph of the hectare. It is winter in the photograph.",
            &[
                choose("Land, a road and a clinic", "People move for roads. They stay for clinics.")
                    .pay(10, 30).does(&[Now(FoodCapacity, 6), Plant(Good::Metals, 1), Legit(4)]),
                choose("Invite Asian investors", "Timber, soya and an argument about who is inviting whom.")
                    .odds(60, Abroad, &[(Likes("CHN", 20), 10, "Beijing is friendly")], &[For(Income, 14, 1800), With("CHN", 6), With("JPN", 4)], &[Votes(-7), Mood(Of::Security, -5)]),
                choose("Give away the hectare as it is", "Including the mosquitoes.")
                    .odds(35, Luck, &[(Did("rus_cradle"), 8, "young families are looking for room"), (Did("rus_papers"), 8, "newcomers are glad of the land")], &[Now(FoodCapacity, 4), Now(Approval, 2)], &[Now(Approval, -2)]),
            ]).echo(&[(Did("rus_sober"), "Men now live long enough to complain about their pensions, which the ministry counts as a triumph.")]),
    ]),
    chain("rus_fleet", "A Fleet in Someone Else's Harbour", Nation("RUS"), &[Over(G::Years, 7), Peace], &[
        step("lease", "The Lease on Sevastopol", "anchor",
            "The Black Sea Fleet lies in Sevastopol, in Crimea, on Ukrainian soil, under a lease with an end date. The admirals are attached to the harbour in the way people are attached to a childhood home that belongs to somebody else.",
            &[
                choose("Build a new base at Novorossiysk", "Your own coast, your own wind. The admirals say too much wind.")
                    .pay(5, 30).does(&[Now(Navy, 3), Land("UKR", 6, 4), Trust("GBR", 5), Trust("FRA", 5), Mood(Of::Security, -3)]).mark("rus_own_port").then("day", 900, 1300),
                choose("Offer cheap gas for a longer lease", "Thirty years of anchorage, paid in cubic metres.")
                    .pay(20, 10).odds(55, Abroad, &[(Did("rus_fair_gas"), 12, "Kyiv trusts your contracts"), (Did("rus_cut_gas"), -15, "Kyiv remembers a cold January")], &[Land("UKR", 4, 0), Now(Readiness, 3)], &[Land("UKR", -6, 0), Now(Prestige, -3)]).then("day", 900, 1300),
                choose("Hand out passports and flags", "Deniable, cheap, and everyone will know.")
                    .does(&[Land("UKR", -8, -12), Infamy(8), With("all", -3), Mood(Of::Security, 5), Now(Tension, 3)]).mark("rus_passports").then("day", 600, 1000),
            ]),
        step("day", "Navy Day", "boat",
            "Both countries hold their navy's parade in the same bay on the same Sunday. Last year the bands drowned each other out. This year someone has suggested that you attend, and has not said on which quay.",
            &[
                choose("Stand on the Ukrainian quay, as a guest", "Hat off at their anthem. Your own generals watch your hat.")
                    .pay(15, 0).does(&[Land("UKR", 10, 8), Now(Prestige, 4), Mood(Of::Security, -6), With("all", 1)]),
                choose("Stay in Moscow and send a wreath", "Nobody was ever offended by a wreath.")
                    .does(&[Legit(1)]),
                choose("Speak about history", "It is a subject with no closing hour.")
                    .does(&[Votes(6), Mood(Of::Security, 5), Land("UKR", -8, -6), With("GBR", -4), With("USA", -4), Now(Tension, 2)]),
            ]).echo(&[
                (Did("rus_own_port"), "Half the ships have already moved to Novorossiysk, where the officers complain about the wind and nothing else."),
                (Did("rus_passports"), "The Ukrainian foreign minister has not returned your last four calls. The matter of the passports is mentioned in every one of the letters."),
            ]),
    ]),
    chain("rus_curse", "The Curse of Good Years", Nation("RUS"), &[Over(G::Years, 9)], &[
        step("windfall", "Too Much Money", "coins",
            "The barrels have been kind. The Finance Minister, a pale person who distrusts sunshine, wants to bury the surplus in a fund and lose the key. Fourteen governors, three generals and a figure-skating federation have better ideas.",
            &[
                choose("Bury it", "For the day nobody at this table wants to imagine.")
                    .does(&[For(Income, -8, 900), Mood(Of::Security, -4), Now(Administration, 1)]).mark("rus_fund").then("crash", 700, 1300),
                choose("Rearm", "New tanks for a parade that is longer every year.")
                    .pay(5, 20).does(&[Now(Army, 4), Now(Air, 4), Plant(Good::Arms, 1), Now(Tension, 2)]).then("crash", 700, 1300),
                choose("Build something that is not a pipeline", "Laboratories, chip plants, a town of professors.")
                    .pay(15, 25).odds(45, Desk, &[(Over(G::Science, 40), 10, "the laboratories already have results")], &[Science(100), Plant(Good::Electronics, 2)], &[Legit(-3)]).mark("rus_diversify").then("crash", 700, 1300),
            ]),
        step("crash", "The Price on the Wall", "chart",
            "There is a screen with the oil price in every ministry corridor. This month people have started taking the stairs so as not to pass it.",
            &[
                choose("Open the fund", "If there is one.")
                    .odds(30, Desk, &[(Did("rus_fund"), 45, "the pale minister kept the key")], &[Now(Cash, 30), Legit(5), Now(Approval, 3)], &[Now(Approval, -4), Legit(-4)]),
                choose("Let the currency fall", "Exporters win, grandmothers with savings do not.")
                    .odds(55, Home, &[(Did("rus_diversify"), 12, "there is something to export besides oil")], &[For(Income, 12, 1200)], &[Now(Approval, -5), People(Folk::Pensioners, -7)]),
                choose("Cut the budget and mention the war", "It does not matter which war. There is always one.")
                    .does(&[Now(Approval, -3), Legit(-2), Now(Cash, 10)]),
            ]),
    ]).driven(&[(Dear(Good::Oil, 115), 10)]),
];
