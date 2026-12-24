//! World stories: every government gets the same news within a few weeks and answers it
//! in its own way. A story of this kind begins when the simulated world gives it a
//! cause, at most one every eighteen months. All of it is authored fiction; the crash, the virus, the
//! wave and the summit are none of the real ones of the years after January 2000.
//!
//! Causes and drives here may only look at the world (prices, tension, disputes, years),
//! because one story begins for everybody at once.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("world_crash", "The Day the Tills Stood Still", World, &[Over(G::Years, 2)], &[
        step("bank", "A Bank Does Not Open", "bank",
            "On Monday morning one of the oldest banks in the world did not unlock its doors. By noon other banks had stopped lending to each other. Your central banker explains that money is trust. Then he asks for a glass of water and how much money there is.",
            &[
                choose("Guarantee every deposit", "A sentence of nine words that is worth more than the whole budget. It must only never be tested.")
                    .pay(5, 0).odds(63, Home, &[(Under(G::Debt, 50), 10, "the state itself owes little"), (Over(G::Debt, 90), -15, "people wonder who guarantees the state")], &[Legit(6), Now(Approval, 2)], &[Now(Cash, -30), Legit(-5), For(Income, -12, 600)]).mark("world_guarantee").then("queue", 150, 300),
                choose("Rescue the banks and take shares", "You now own half a bank. It has a very nice staircase.")
                    .pay(10, 30).does(&[For(Income, 10, 1500), Mood(Of::Business, 5), Mood(Of::Labour, -5), Now(Approval, -2)]).mark("world_shares").then("queue", 150, 300),
                choose("Let the weak ones fall", "The textbook applauds. The queue in front of the counter has not read it.")
                    .does(&[For(Income, -20, 720), Mood(Of::Business, -9), People(Folk::Clerks, -6), Legit(1)]).then("queue", 150, 300),
            ]),
        step("queue", "The Queue at the Job Centre", "people",
            "The crisis has left the screens and come into the kitchens. Orders are drying up, machines stand still, and a man who has never been unemployed asks at the counter which queue is the right one for that. It is the long one.",
            &[
                choose("Spend against the storm", "Roads, schools, short-time work. Debts, too.")
                    .pay(0, 35).does(&[For(Income, 16, 1200), People(Folk::Workers, 7), Mood(Of::Labour, 6), Plant(Good::Machinery, 1)]).mark("world_spent").then("blame", 500, 800),
                choose("Save", "What one does not have, one cannot spend. Grandmother said so. She had no central bank.")
                    .does(&[Now(Cash, 12), For(Income, -10, 900), Unrest(6), People(Folk::Workers, -6)]).then("blame", 500, 800),
                choose("Protect your own market", "Buy at home. Your neighbours have the same idea at the same time.")
                    .does(&[With("all", -3), Mood(Of::Labour, 5), Mood(Of::Farmers, 4), For(Income, -5, 900)]).then("blame", 500, 800),
            ]),
        step("blame", "Whose Fault Was It?", "scales",
            "The worst is over and the reckoning begins. The bankers say that nobody could have seen it coming. A lecturer has published the letter in which she described it four years ago. It had been filed under Miscellaneous.",
            &[
                choose("Strict rules, and give the lecturer a post", "She arrives by bicycle and asks for the keys to the archive.")
                    .pay(20, 0).does(&[Legit(7), Mood(Of::Business, -6), Now(Administration, 2), For(Income, 5, 2000)]),
                choose("Taxes on the banks to pay for it", "They threaten to emigrate, and ask in the same breath about the school places there.")
                    .odds(57, Abroad, &[(Did("world_shares"), 15, "you are sitting on their board")], &[Now(Cash, 25), Legit(4)], &[Mood(Of::Business, -9), For(Income, -5, 900)]),
                choose("Look ahead", "The letter is filed again, under Miscellaneous.")
                    .does(&[Mood(Of::Business, 5), Legit(-4)]),
            ]).echo(&[(Did("world_guarantee"), "Your nine words held. You have had them framed, and turned to the wall."), (Did("world_spent"), "The new roads are good. The creditors use them, too.")]),
    ]).again(10).shakes(Shock::CreditSqueeze, 20),
    chain("world_oil", "The Tap and the Tanker", World, &[Over(G::Years, 1)], &[
        step("price", "The Price on the Board", "drop",
            "Oil has risen by a third within weeks. Lorry drivers sound their horns, airlines cancel flights and every energy minister in the world is learning the names of the straits. Whoever sells it calls it a correction. Whoever buys it has other words.",
            &[
                choose("Open the reserves", "Salt caverns that one normally only talks about.")
                    .odds(62, Desk, &[(Makes(Good::Oil, 15), 12, "there is oil of your own")], &[Now(Approval, 3), Legit(2)], &[Now(EnergyCapacity, -4)]).then("habit", 250, 450),
                choose("Subsidise the pump for a year", "Popular on the first day, dear on every other.")
                    .pay(0, 22).does(&[Now(Approval, 4), People(Folk::Workers, 4)]).then("habit", 250, 450),
                choose("Let the price work, and help those who cannot pay", "Cheques for the poor. For the rest: feet.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 4), People(Folk::Precarious, 4), Now(Approval, -2)]).mark("world_thrift").then("habit", 250, 450),
                choose("Blame the speculators", "They live in another country, conveniently.")
                    .does(&[Now(Approval, -1)]).then("habit", 250, 450),
            ]),
        step("habit", "Sunday Without Cars", "path",
            "On a Sunday without petrol children rode bicycles down the motorway. The sun shone. Now everyone has a favourite photograph of it, and a drawer full of plans that have been waiting for exactly such a photograph.",
            &[
                choose("Rails, insulation, other energy", "The programme that everyone wants to have started twenty years ago.")
                    .pay(5, 28).does(&[Now(EnergyCapacity, 10), Mood(Of::Civic, 7), Science(40)]),
                choose("Long contracts with producers", "Twenty years of oil for twenty years of politeness.")
                    .pay(20, 0).odds(60, Abroad, &[], &[Now(EnergyCapacity, 6), With("SAU", 5), With("RUS", 3)], &[Now(Prestige, -2)]),
                choose("Drill deeper", "Under the sea, under the ice, under a nature reserve with a very rare toad.")
                    .pay(5, 14).does(&[Plant(Good::Oil, 1), Plant(Good::Gas, 1), Mood(Of::Civic, -7)]),
                choose("Back to normal", "The bicycles go into the cellar. The photograph stays on the fridge.")
                    .does(&[Now(Approval, 1), Now(EnergyCapacity, -2)]),
            ]).echo(&[(Did("world_thrift"), "In your country, incidentally, half of them had got used to walking anyway.")]),
    ]).again(9).shakes(Shock::OilSqueeze, 30).driven(&[(Hot(At::Gulf, 50), 12), (Dear(Good::Oil, 112), 10), (Over(G::Tension, 35), 5)]),
    chain("world_fever", "The New Fever", World, &[Over(G::Years, 2)], &[
        step("ward", "Patient Number Four", "medic",
            "In {place} people are dying of a fever that is in no textbook. The doctor who reported it is now patient number four. The aeroplanes are still flying. There is a man coughing in Terminal 2, as there is every day. Today everyone turns round.",
            &[
                choose("Close the borders at once", "Hard, early and perhaps for nothing. That is precisely the nature of early.")
                    .does(&[For(Income, -16, 240), With("all", -1), Legit(3)]).mark("world_closed").then("spread", 60, 130),
                choose("Send doctors there", "Whoever puts out the fire at the neighbour's house does not have it at home.")
                    .pay(5, 10).odds(58, Abroad, &[], &[Now(Prestige, 7), With("all", 2), Science(40)], &[Mood(Of::Professionals, -5), Now(Prestige, 2)]).mark("world_helped").then("spread", 60, 130),
                choose("Fever clinics and honest figures", "Every evening at six, a doctor and a number.")
                    .pay(0, 14).does(&[Legit(5), Mood(Of::Professionals, 6)]).mark("world_honest").then("spread", 60, 130),
                choose("There is no reason for concern", "The sentence has been spoken before. It has an unlucky biography.")
                    .does(&[Legit(-3), Now(Approval, 1)]).then("spread", 60, 130),
            ]),
        step("spread", "Empty Squares", "house",
            "It is here. The theatres are shut, the crossroads are silent and people stand on balconies and look at each other as if for the first time. The nurses have been working double shifts for five weeks. The economics minister asks when. The health minister asks when what.",
            &[
                choose("Shut everything for six weeks", "Six weeks in which a country finds out who it lives with.")
                    .odds(66, Home, &[(Did("world_honest"), 12, "people believe the evening number"), (Did("world_closed"), 5, "it came late, and slowly")], &[Legit(6), For(Income, -18, 180), Now(Approval, 2)], &[Unrest(9), For(Income, -22, 260), Now(Approval, -4)]).then("jab", 250, 420),
                choose("Protect the old, keep the rest open", "It is a tightrope. The rope is made of nursing homes.")
                    .odds(47, Desk, &[(Did("world_honest"), 10, "the clinics know where it is")], &[For(Income, -7, 200), Legit(4)], &[People(Folk::Pensioners, -10), Legit(-7), Now(Approval, -4)]).then("jab", 250, 420),
                choose("Leave it to people's own judgement", "Some have an astonishing amount of it.")
                    .does(&[For(Income, -8, 260), Legit(-5), People(Folk::Pensioners, -7), Mood(Of::Professionals, -8)]).then("jab", 250, 420),
            ]),
        step("jab", "A Fridge Full of Hope", "flask",
            "There is a vaccine. There is not enough. It lies in a fridge in a guarded building, and the whole world has the telephone number of this building. An ambassador from a country without a fridge has asked for an appointment, and brought a list of names. They are children.",
            &[
                choose("Share it from the start", "Every tenth box goes to somebody who cannot pay.")
                    .pay(10, 5).does(&[Now(Prestige, 9), With("all", 3), Region("africa", 3), Region("south_asia", 2), Votes(-4)]),
                choose("Our own first, then the others", "Hardly anyone will say it aloud. Nearly everyone will do it.")
                    .does(&[Now(Approval, 3), With("all", -1), For(PublicMood, 2, 400)]),
                choose("Build a factory for everyone", "Late for this fever, in good time for the next.")
                    .pay(5, 20).does(&[Plant(Good::Pharma, 2), Science(70), Now(Prestige, 4)]),
            ]).echo(&[(Did("world_helped"), "The doctors you sent are on the banknotes there now. One of them has your country's most common surname, and it has caused great confusion.")]),
    ]).again(12).shakes(Shock::HealthScare, 25),
    chain("world_boom", "The Next Big Thing", World, &[Over(G::Years, 3)], &[
        step("garage", "It Fits in a Pocket", "cpu",
            "Within a year everybody wants the new device, and by the second year nobody can explain how they ever found their way home without it. The factories cannot keep up. A nineteen-year-old is richer than your Treasury and has asked whether you take interns.",
            &[
                choose("Bring the factories here", "Tax holidays, power, water and a road by Thursday.")
                    .pay(10, 18).odds(57, Desk, &[(Makes(Good::Electronics, 8), 12, "the trade already knows your workshops")], &[Plant(Good::Electronics, 2), For(Income, 10, 1500)], &[Now(Cash, -5), Mood(Of::Business, -3)]).mark("world_factory").then("bubble", 500, 900),
                choose("Teach every child to build one", "Soldering irons in primary schools. A small fire in the third form.")
                    .pay(5, 14).does(&[Science(90), People(Folk::Students, 7)]).then("bubble", 500, 900),
                choose("Tax the craze", "Ten percent on every one of them. People pay it without looking up.")
                    .does(&[Now(Cash, 14), Mood(Of::Business, -5), Plant(Good::Electronics, -1)]).then("bubble", 500, 900),
                choose("Wait until it has passed", "Your grandfather said that about the telephone.")
                    .does(&[Mood(Of::Professionals, -3)]).then("bubble", 500, 900),
            ]),
        step("bubble", "Everybody Is a Genius", "chart",
            "Taxi drivers give investment advice, and the terrible thing is that until now they have been right. A company without a product is worth more than the railways. The central banker has begun to sleep in his office.",
            &[
                choose("Let the air out slowly", "Everyone will be a little angry with you. Nobody will know what you prevented.")
                    .pay(20, 0).odds(58, Desk, &[], &[Legit(4), For(Income, 8, 1500), Now(Administration, 1)], &[Mood(Of::Business, -7), For(Income, -6, 500)]),
                choose("Dance while the music plays", "It is very good music.")
                    .odds(45, Luck, &[(Did("world_factory"), 12, "there is something real behind it here")], &[Now(Cash, 30), Now(Approval, 3)], &[For(Income, -16, 700), Mood(Of::Business, -8), Now(Approval, -3)]),
                choose("Put the extra taxes into laboratories", "One should buy the ladder before the ceiling comes down.")
                    .pay(0, 10).does(&[Science(110), Mood(Of::Professionals, 6)]),
                choose("Warn people in a speech", "The taxi driver switches to music.")
                    .does(&[Legit(1), Now(Approval, -1)]),
            ]),
    ]).again(10).shakes(Shock::TechBoom, 25),
    chain("world_wave", "The Ground Moved", World, &[Over(G::Years, 1)], &[
        step("night", "The First Pictures", "waves",
            "In {place} the ground moved at night, and then the sea or the hillside came. The first pictures arrive before the first figures. A wristwatch that has stopped. A dog that sits in front of a house that is not there. Your foreign minister asks what one says, and then what one does.",
            &[
                choose("Aeroplanes tonight, questions later", "Tents, water, dogs that can smell the living.")
                    .pay(5, 10).does(&[Now(Prestige, 6), With("all", 2), Legit(3)]).mark("world_first").then("rubble", 200, 400),
                choose("Match every private donation", "Schoolchildren are selling cake. The Treasury has underestimated cake.")
                    .pay(0, 7).odds(70, Home, &[], &[Now(Approval, 4), Now(Prestige, 4), Mood(Of::Civic, 7)], &[Now(Prestige, 1)]).then("rubble", 200, 400),
                choose("Send the navy with a hospital ship", "It is the best thing that a warship can be used for.")
                    .odds(60, Force, &[], &[Now(Prestige, 7), With("all", 1), Mood(Of::Security, 5)], &[Now(Prestige, -2), Now(Readiness, -3)]).then("rubble", 200, 400),
                choose("Send condolences", "They arrive promptly.")
                    .does(&[Now(Prestige, -2)]).then("rubble", 200, 400),
            ]),
        step("rubble", "When the Cameras Have Gone", "buildings",
            "Half a year later the tents are still standing. The world has moved on to something else. A teacher from {place} has come with a photograph of her class, taken in front of a wall. She does not ask for money, she says. She asks whether you remember.",
            &[
                choose("Build the schools you promised", "Eleven of them. With roofs that stay up.")
                    .pay(5, 10).does(&[Now(Prestige, 5), With("all", 1), For(InfluenceGain, 20, 1000)]),
                choose("Pay for sirens on every coast and valley", "Forty years of silence, one minute of noise, a hundred thousand lives.")
                    .pay(10, 6).does(&[Now(Prestige, 5), Science(40), Legit(2)]),
                choose("Say that you remember", "She looks at you for a moment longer than is polite.")
                    .does(&[Now(Prestige, -1), Legit(-1)]),
            ]).echo(&[(Did("world_first"), "On the wall in the photograph, small and crooked, somebody has painted your flag.")]),
    ]).again(9),
    chain("world_exodus", "People on the Road", World, &[Over(G::Years, 2)], &[
        step("road", "Along the Railway Line", "path",
            "Something has given way in {place}: the harvest, the government or the last hope of either. Hundreds of thousands of people are walking. They carry children, keys and telephones. The keys are to front doors, and that is what people cannot forget who have seen it.",
            &[
                choose("Take in a fixed number, and choose the most needy", "A number is cruel. No number is crueller.")
                    .pay(10, 12).does(&[Now(Prestige, 6), With("all", 1), Votes(-4), For(Income, 5, 1800)]).mark("world_doors").then("camp", 300, 550),
                choose("Pay the neighbours who shelter them", "They bear nine tenths of it, and are praised for it at conferences.")
                    .pay(5, 14).does(&[Now(Prestige, 4), For(InfluenceGain, 20, 900), With("all", 1)]).then("camp", 300, 550),
                choose("Close the border", "A fence is quickly built. What it does to the people on both sides takes longer.")
                    .does(&[Votes(5), Mood(Of::Security, 4), Now(Prestige, -5), Mood(Of::Civic, -7), People(Folk::Minorities, -5)]).then("camp", 300, 550),
            ]),
        step("camp", "A Town That Is Called Temporary", "house",
            "The camp now has streets, a hairdresser and a football league. The oldest pupil is sitting his school-leaving examination in a tent. He has nowhere to send the certificate, and asks whether one can put your country as the address.",
            &[
                choose("Work permits and school places", "He writes your address in block capitals.")
                    .pay(10, 6).odds(64, Desk, &[(Did("world_doors"), 10, "the offices know how to do it")], &[For(Income, 9, 2000), People(Folk::Minorities, 6), Now(Prestige, 4)], &[Votes(-7), Unrest(3)]),
                choose("Go to the root: a peace conference for the region", "Eleven delegations, nine of which refuse to use the same door.")
                    .pay(25, 0).odds(44, Abroad, &[], &[Now(Prestige, 9), Now(Tension, -4), With("all", 2)], &[Now(Prestige, -3)]),
                choose("Extend the camp by another year", "The hairdresser orders a second chair.")
                    .does(&[Now(Prestige, -1), Legit(-1)]),
            ]),
    ]).again(9).driven(&[(Over(G::Tension, 30), 10), (Dear(Good::Grain, 115), 8)]),
    chain("world_climate", "The Summit on the Weather", World, &[Over(G::Years, 4)], &[
        step("plane", "Twelve Thousand Delegates and a Glacier", "globe",
            "All the governments in the world are meeting to agree about the weather in fifty years' time. The host has had a block of glacier ice brought in as a symbol. It is standing in the foyer. It has already become clear that it will finish before the negotiators do.",
            &[
                choose("Go ahead with a promise of your own", "Without waiting for the others. Someone has to lose the first move.")
                    .pay(10, 10).does(&[Now(Prestige, 6), With("all", 2), Mood(Of::Civic, 9), Mood(Of::Business, -4)]).mark("world_pledge").then("bill", 700, 1100),
                choose("Only if everyone does", "A hundred and ninety governments are saying it at the same time, in six languages.")
                    .odds(42, Abroad, &[], &[Now(Prestige, 8), With("all", 2), Mood(Of::Civic, 5)], &[Mood(Of::Civic, -4)]).then("bill", 700, 1100),
                choose("Defend your industry", "The coal lobby has paid for the canapés. They are, admittedly, good canapés.")
                    .does(&[Mood(Of::Business, 7), Now(Prestige, -4), Mood(Of::Civic, -7), With("all", -1)]).then("bill", 700, 1100),
            ]),
        step("bill", "The Invoice from the Sky", "fire",
            "A summer such as nobody can remember. Rivers too warm to cool power stations, forests that catch fire of their own accord, and in the cities old people behind closed shutters. A farmer has sent you an ear of maize. It weighs about as much as the envelope.",
            &[
                choose("A price on smoke", "Whoever makes it, pays. Even the farmer. Even you, for the aeroplane.")
                    .pay(20, 0).odds(54, Home, &[(Did("world_pledge"), 10, "you have already begun with yourself")], &[Now(Cash, 20), Now(EnergyCapacity, 6), Mood(Of::Civic, 9), Science(40)], &[Unrest(9), Now(Approval, -4), Mood(Of::Labour, -5)]),
                choose("Trees, dykes, wells, cooler cities", "One no longer argues about the weather. One carries an umbrella.")
                    .pay(5, 22).does(&[Now(FoodCapacity, 7), Legit(4), People(Folk::Farmers, 5)]),
                choose("Pay for discoveries", "Somewhere a woman in a laboratory has the answer, and no funding.")
                    .pay(5, 14).does(&[Science(130), Now(EnergyCapacity, 2)]),
                choose("It was simply a hot summer", "The ear of maize lies on your desk. It is very light.")
                    .does(&[Mood(Of::Farmers, -6), Mood(Of::Civic, -5), Now(FoodCapacity, -3)]),
            ]),
    ]).again(9),
    chain("world_bread", "The Price of Bread", World, &[Over(G::Years, 2)], &[
        step("silo", "Three Bad Summers at Once", "grains",
            "In three of the world's granaries it has rained at the wrong time or not at all. The price of wheat has doubled. In rich countries people notice it at the bakery. In poor ones they notice it in the square, with stones in their hands. Traders have begun asking for passports along with the money.",
            &[
                choose("Ban exports", "What grows here is eaten here. Your neighbours read that at breakfast, without bread.")
                    .does(&[Now(FoodCapacity, 4), Now(Approval, 2), Mood(Of::Farmers, -7), With("all", -3)]).then("field", 300, 600),
                choose("Subsidise bread", "The cheapest loaf in the world, and soon the emptiest till.")
                    .pay(0, 18).does(&[People(Folk::Precarious, 8), Now(Approval, 3), Unrest(-4)]).then("field", 300, 600),
                choose("Sell from the reserves to those who are hungry", "At last year's price. The traders think it is a printing error.")
                    .odds(63, Desk, &[(Over(G::Food, 110), 15, "your own barns are full")], &[Now(Prestige, 8), With("all", 3), Now(Cash, 8)], &[Now(FoodCapacity, -4), Now(Approval, -3), Now(Prestige, 3)]).mark("world_grain").then("field", 300, 600),
                choose("Let the price find its level", "It is looking for it upwards.")
                    .does(&[Mood(Of::Farmers, 6), Unrest(5), People(Folk::Precarious, -7)]).then("field", 300, 600),
            ]),
        step("field", "The Farmer Is Seventy", "tractor",
            "The world's average farmer is about sixty, and yours is older. His son repairs computers in town. A small company promises tomatoes from a skyscraper. A large one promises to buy the farm. The farmer promises nothing. He says that he will see in the spring.",
            &[
                choose("Make farming worth a son's while", "Fair prices, good roads and broadband as far as the cowshed.")
                    .pay(5, 18).does(&[Mood(Of::Farmers, 10), Now(FoodCapacity, 8), People(Folk::Farmers, 6)]),
                choose("Bet on the skyscraper", "The tomatoes are perfect. They taste of the seventeenth floor.")
                    .pay(5, 12).odds(48, Luck, &[(Over(G::Science, 25), 12, "your laboratories are good at this")], &[Now(FoodCapacity, 10), Science(60)], &[Now(Cash, -3)]),
                choose("Let the large company buy", "Efficient fields to the horizon. The village shop closes on Friday.")
                    .does(&[Now(FoodCapacity, 5), Mood(Of::Farmers, -8), Mood(Of::Business, 5)]),
            ]).echo(&[(Did("world_grain"), "Letters still come from the countries to which you sold at the old price. In one of them a kind of bread is named after you. It is a flat one.")]),
    ]).again(10).shakes(Shock::HarvestFailure, 25).driven(&[(Dear(Good::Grain, 108), 12)]),
];
