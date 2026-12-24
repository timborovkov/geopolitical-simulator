//! Ukraine.
//!
//! Background around 1 January 2000: a parliament with a left-wing speaker and a centre
//! that no longer obeyed him, gas debts that Moscow and Kyiv counted differently, a last
//! reactor at Chornobyl that the state had promised to close, wages paid in goods,
//! regional business houses with newspapers of their own, Crimean Tatars returning to
//! Crimea from exile, and villages whose collective farm had just been dissolved. The
//! rest is fiction. Crimea is Ukrainian land in every line of it.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("ukr_two_halls", "One Parliament, Two Halls", Nation("UKR"), &[], &[
        step("hall", "The Speaker Will Not Leave the Chair", "gavel",
            "The majority has walked out and is meeting in the puppet theatre, between a cardboard wolf and a painted harvest. The minority has stayed in the Rada with the speaker, who controls the microphones, the seal and the canteen. Both halls passed laws this morning. Both send them to you.",
            &[
                choose("Sign the majority's laws", "The minority keeps the canteen. It proves to be the stronger position in the first week.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, 8), Mood(Of::Labour, -5), Legit(-2)]).mark("ukr_majority").then("seal", 400, 800),
                choose("Sign nothing until they sit in one room", "The theatre is unheated. Agreement approaches at about one degree a day.")
                    .odds(54, Home, &[(Over(G::Legitimacy, 45), 8, "both halls accept you as referee")], &[Now(LegislativeSupport, 5), Legit(5)], &[Now(LegislativeSupport, -5), Now(Administration, -1)]).then("seal", 400, 800),
                choose("Send both halls home", "The tram drivers wave. The ambassadors telephone.")
                    .does(&[Now(LegislativeSupport, -8), Now(Administration, 3), Legit(-6), With("USA", -4), With("DEU", -4)]).mark("ukr_closed_halls").then("seal", 400, 800),
            ]),
        step("seal", "Three Questions for the People", "scroll",
            "Somebody has collected a great many signatures in very few weeks, some of them from villages that no longer have inhabitants. The people are to be asked whether parliament should be smaller, whether it should sit less often, and whether you should be able to dissolve it. The third question is in small print.",
            &[
                choose("Hold the vote, and count it properly", "One of the three passes. The result is so believable that nobody knows what to do with it.")
                    .only(VOTE).pay(15, 0).does(&[Legit(7), Votes(6), Now(LegislativeSupport, -4)]).then("tape", 600, 1000),
                choose("Hold the vote, and announce it early", "Nine in ten say yes. In one district eleven in ten.")
                    .does(&[Now(Administration, 4), Legit(-6), Mood(Of::Civic, -8), With("all", -1)]).mark("ukr_eleven_in_ten").then("tape", 600, 1000),
                choose("Thank the signatories and close the file", "The villages without inhabitants do not object.")
                    .does(&[Legit(2), Now(LegislativeSupport, 4), Now(Administration, -1)]).then("tape", 600, 1000),
            ]),
        step("tape", "Something Under the Sofa", "ear",
            "The cleaner has found a small machine under the sofa in your office. It has been running since spring. She did not know what to do with the cassettes and gave them to her nephew, who has a radio station. The voices are hard to hear: a cup, a cough, a joke about a judge and a price. In the square the first tents are standing in the snow.",
            &[
                choose("Publish everything, and let a court listen", "Three weeks of coughing on the radio. Then two ministers resign on the same afternoon.")
                    .only(VOTE).pay(20, 0).does(&[Legit(9), Mood(Of::Civic, 8), Now(EliteSupport, -7), With("USA", 5), With("DEU", 4), Votes(-6)]),
                choose("The tapes are forged", "The expert says so. He is asked which university he belongs to, and coughs.")
                    .odds(42, Home, &[(Did("ukr_eleven_in_ten"), -12, "people remember the last thing you announced"), (Did("ukr_majority"), 6, "the majority stands by you")], &[Unrest(-3), Now(EliteSupport, 4)], &[Unrest(9), Legit(-8), With("USA", -6), Now(Approval, -5)]),
                choose("Clear the square", "The snow is swept as well. In the morning there are carnations in it.")
                    .does(&[Unrest(-3), Legit(-7), Mood(Of::Civic, -10), With("all", -3), Mood(Of::Security, 4)]),
                choose("Buy a new sofa", "It stands on very thin legs. One can see the wall behind it.")
                    .only(CLOSED).does(&[Loyal(5), Now(Prestige, -4), Mood(Of::Civic, -5)]),
            ]).echo(&[(Did("ukr_closed_halls"), "On one of the tapes you can hear yourself closing parliament. You sound well rested.")]),
    ]),
    chain("ukr_valve", "The Valve", Nation("UKR"), &[], &[
        step("bill", "Whose Gas Is It?", "fire",
            "The gas arrives in the east and leaves in the west, and on the way some of it grows cold and has to be warmed in Ukrainian kitchens. Moscow has sent a bill. The gas company says that it owes less than half of that, the deputy for energy says that it owes more than double, and all three have brought a graph.",
            &[
                choose("One bill, one figure, paid in ten years", "The figure pleases nobody. That is how it is recognised as the right one.")
                    .pay(15, 10).does(&[With("RUS", 8), Trust("RUS", 6), Now(EnergyCapacity, 2), Legit(3)]).mark("ukr_paid_gas").then("winter", 500, 900),
                choose("Pay with bombers and missiles", "They were built for the end of the world, and now they settle an invoice.")
                    .does(&[Now(Air, -3), With("RUS", 6), With("USA", 3), Now(Prestige, -3), Mood(Of::Security, -5)]).mark("ukr_paid_gas").then("winter", 500, 900),
                choose("Dispute it in Stockholm", "The court has long corridors and comfortable chairs. The first hearing is in two years.")
                    .pay(5, 5).odds(50, Desk, &[(Over(G::Administration, 60), 8, "the files are in order")], &[Now(Cash, 14), Now(Prestige, 3), With("RUS", -4)], &[Now(Cash, -14), With("RUS", -6)]).then("winter", 500, 900),
            ]),
        step("winter", "Minus Twenty-Two, and Falling", "drop",
            "It is the first week of January and the pressure is falling. Moscow says that it has reduced only your share. Vienna says that its share is missing. In a tower block in Kharkiv nine families have moved into the one flat with a tiled stove. They play cards for the place beside it.",
            &[
                choose("Keep the transit full, whatever it costs at home", "Vienna is warm. It writes a very courteous letter.")
                    .does(&[With("DEU", 8), With("FRA", 5), Region("europe", 2), Now(Approval, -7), Unrest(5)]).mark("ukr_reliable").then("store", 600, 1000),
                choose("Take what the houses need", "Everybody calls it theft except the nine families.")
                    .does(&[Now(Approval, 5), With("RUS", -7), With("DEU", -6), With("FRA", -4), Mood(Of::Labour, 5)]).then("store", 600, 1000),
                choose("Invite observers to every meter", "Forty people in borrowed fur hats read dials in the snow.")
                    .pay(20, 0).odds(56, Abroad, &[(Did("ukr_paid_gas"), 14, "your last bill was settled")], &[Now(Prestige, 7), With("DEU", 6), With("RUS", 2), Legit(4)], &[Now(EnergyCapacity, -4), Unrest(5), With("RUS", -4)]).then("store", 600, 1000),
            ]),
        step("store", "An Empty Field Under Lviv", "vault",
            "Under a beet field near Stryi there is room for more gas than France burns in a summer. It is the largest thing the country owns, and nobody has ever seen it. Three buyers would like it: one from the east, one from the west, and one whose address is a letterbox.",
            &[
                choose("Keep it, fill it, rent it out", "The field is still a beet field. It now earns more than the harbour.")
                    .pay(5, 26).does(&[Now(EnergyCapacity, 8), For(Income, 10, 2400), With("RUS", -3)]),
                choose("Share it, half east and half west", "At the first meeting they discuss the shape of the table for six hours. The gas stays warm.")
                    .pay(15, 0).odds(52, Abroad, &[(Did("ukr_reliable"), 12, "the west remembers who kept it warm")], &[With("RUS", 7), With("DEU", 7), Now(Cash, 25), Now(EnergyCapacity, 4)], &[Now(LegislativeSupport, -6), Mood(Of::Civic, -5)]),
                choose("Sell it to the letterbox", "The price is good. In spring the letterbox moves.")
                    .does(&[Now(Cash, 40), Legit(-7), Now(EnergyCapacity, -4), Mood(Of::Business, 6)]),
            ]),
    ]).driven(&[(Dear(Good::Gas, 110), 10)]).again(12),
    chain("ukr_reactor", "The Last Shift", Nation("UKR"), &[], &[
        step("key", "Unit Three Is Working Perfectly", "atom",
            "One reactor at Chornobyl still runs. It lights five per cent of the country, employs a whole town and shares a wall with the ruin of its brother. Paris, Berlin and Washington would like it closed and have promised money. The shift supervisor says that it has never run better, and that he would sleep in it.",
            &[
                choose("Close it on the promised day", "He turns the key himself. Afterwards he stands in the corridor with his hands in his pockets.")
                    .does(&[Now(EnergyCapacity, -4), With("DEU", 8), With("FRA", 7), With("USA", 6), Mood(Of::Labour, -5)]).mark("ukr_key_turned").then("town", 500, 900),
                choose("Close it when the money arrives", "Both sides say after you, and hold the door.")
                    .pay(10, 0).odds(50, Abroad, &[], &[Now(Cash, 40), Now(EnergyCapacity, -4), With("DEU", 3)], &[With("DEU", -6), With("FRA", -6), Now(Prestige, -4)]).then("town", 500, 900),
                choose("Let it run", "It does run perfectly. That was also said of the other one.")
                    .does(&[Now(EnergyCapacity, 2), With("DEU", -8), With("FRA", -7), With("USA", -5), Mood(Of::Labour, 5), Mood(Of::Civic, -5)]).mark("ukr_unit_runs").then("town", 500, 900),
            ]),
        step("town", "Slavutych, Population Twenty-Five Thousand", "buildings",
            "The town was built in two years after the accident for those who worked at the plant. It has eight quarters in the styles of eight republics, the best kindergartens in the country, and since Monday no idea what it is for. A girl has drawn it as a ship in a forest. The town council has sent you the drawing without a covering letter.",
            &[
                choose("A tax-free town in the forest", "The first firm makes office chairs. The second makes a chair for the first firm's director.")
                    .pay(5, 14).odds(54, Desk, &[(Over(G::Administration, 55), 8, "the rules fit on two pages")], &[Plant(Good::Electronics, 1), Mood(Of::Labour, 6), Now(Approval, 3)], &[Legit(-3), Now(Cash, -8)]).then("roof", 600, 1000),
                choose("They stay on, and guard the ruin", "It needs guarding for a hundred years. That is a steady job.")
                    .pay(0, 14).does(&[Mood(Of::Labour, 7), Science(40), With("all", 1)]).then("roof", 600, 1000),
                choose("Buses to the cities", "On the last bus there is nobody but the driver and a piano.")
                    .does(&[Mood(Of::Labour, -8), Unrest(3), For(Income, 4, 900)]).then("roof", 600, 1000),
            ]),
        step("roof", "A Roof for a Hundred Years", "house",
            "The concrete over the ruin was poured in six months by men who counted the seconds. Rain gets in, and so do swallows. Engineers propose an arch high enough for a cathedral, to be built beside it and pushed over it on rails. It would be the largest object people have ever moved. Forty countries are looking for their glasses in order to read the price.",
            &[
                choose("Collect the money, build the arch", "On the day it moves, half a metre a minute, retired firemen stand at the fence and take off their caps.")
                    .pay(25, 10).odds(60, Abroad, &[(Did("ukr_key_turned"), 15, "you kept your word about the key"), (Did("ukr_unit_runs"), -20, "the reactor beside it is still running")], &[Now(Prestige, 10), Legit(6), With("all", 4), Science(60)], &[Now(Cash, -20), Now(Prestige, -3)]),
                choose("Patch the old one", "It holds. The word used in the report is presently.")
                    .pay(0, 5).does(&[Now(Administration, 1), Mood(Of::Civic, -4), With("DEU", -3)]),
                choose("Open it to visitors, at a distance", "They photograph a doll on a window sill. Somebody has put it there for them.")
                    .does(&[For(Income, 5, 1200), Now(Prestige, -2), Mood(Of::Civic, -3)]),
            ]),
    ]),
    chain("ukr_key", "The Key to the House in Bakhchysarai", Nation("UKR"), &[Over(G::Years, 2)], &[
        step("tent", "A Field Without a Street Name", "house",
            "Outside Simferopol, in Ukraine's south, thousands of families are building houses of shell stone on fields for which nobody has a paper. Their grandparents were put into goods wagons in May 1944. An old woman shows the official from Kyiv a key. It fits a door two streets away, where a teacher has lived in good faith since 1953.",
            &[
                choose("Land, papers and a road for every field", "The first street is named after the surveyor, who protests.")
                    .pay(10, 16).does(&[People(Folk::Minorities, 13), Unrest(-7), With("TUR", 8), Legit(4), Mood(Of::CivilService, -4)]).mark("ukr_street").then("school", 600, 1000),
                choose("New flats at the edge of town", "Fifth floor, with a lift. She asks where the apricot tree would go.")
                    .pay(0, 12).does(&[People(Folk::Minorities, 5), Unrest(-2), With("TUR", 3)]).then("school", 600, 1000),
                choose("The courts will look at it", "They look at it. It is field number four hundred and eleven.")
                    .does(&[People(Folk::Minorities, -10), Unrest(5), With("TUR", -5), Mood(Of::CivilService, 3)]).then("school", 600, 1000),
            ]),
        step("school", "Six Pupils and a Dictionary", "book",
            "A school wants to teach in Crimean Tatar. It has six pupils, one teacher and a dictionary printed in 1937, whose authors did not live to see a second edition. The parents' council next door asks why there is money for six. The six have learned a poem and would like to recite it to somebody important.",
            &[
                choose("Fifteen schools and a new dictionary", "The word for computer is found after a long evening. It means the clever box.")
                    .pay(5, 12).does(&[People(Folk::Minorities, 10), Mood(Of::Civic, 7), Science(25), With("TUR", 4), Now(LegislativeSupport, -3)]).mark("ukr_dictionary").then("quay", 700, 1100),
                choose("Two hours a week, in every school that asks", "Two hours is long enough for one poem.")
                    .does(&[People(Folk::Minorities, 4), Mood(Of::Civic, 2), Mood(Of::Professionals, -2)]).then("quay", 700, 1100),
                choose("One state, one timetable", "They recite the poem at home, facing a wardrobe.")
                    .does(&[People(Folk::Minorities, -9), Mood(Of::Civic, -5), Mood(Of::CivilService, 3)]).then("quay", 700, 1100),
            ]),
        step("quay", "Two Flags in One Bay", "anchor",
            "In Sevastopol the Ukrainian navy and its Russian tenant share a bay, a tram and a tailor. In the summer months men with loudspeakers have come to the quay to tell people that they live somewhere else. The mayor of a village above the bay, the grandson of the woman with the key, asks whether Kyiv is thinking of opening an office as well.",
            &[
                choose("Courts, clinics, coastguards and a proper harbour", "The office opens on a Monday. By Friday there is a queue, which is taken as a declaration of love.")
                    .pay(10, 22).does(&[Unrest(-9), Legit(6), Now(Navy, 3), With("RUS", -5), People(Folk::Minorities, 6), Mood(Of::Security, 6)]),
                choose("Hold the tenant to the lease", "Page nine: no loudspeakers. Moscow has a page nine as well, with a different text.")
                    .pay(15, 0).odds(52, Abroad, &[(Likes("RUS", 25), 10, "Moscow would like to keep the peace"), (Did("ukr_street"), 7, "the hills above the bay speak up for Kyiv")], &[Now(Prestige, 6), Unrest(-5), With("RUS", 2), Legit(4)], &[With("RUS", -9), Unrest(5), Now(Tension, 2)]),
                choose("Loudspeakers wear out", "In autumn they are packed away. The crates are labelled for next year.")
                    .does(&[Unrest(5), With("RUS", 4), Mood(Of::Security, -5), Legit(-3)]),
            ]).echo(&[(Did("ukr_dictionary"), "The invitation to the school's concert in the village is printed in three languages. You are down to recite."), (Did("ukr_street"), "The apricot tree has been moved. It took nine men, a crane and the teacher.")]),
    ]),
    chain("ukr_grandchildren", "The House with the Blue Shutters", Nation("UKR"), &[Over(G::Years, 9)], &[
        step("shutters", "Letters from Bologna", "envelope",
            "In a village near Ternopil the grandmothers bring up the children. The mothers wash old gentlemen in Bologna and send three hundred euros and a chocolate egg. A ten-year-old has written to you. He asks how far it is to Bologna, and whether it would be possible to move it.",
            &[
                choose("A loan for whoever opens a business at home", "His mother comes back and opens a bakery. It sells, for some reason, piadina.")
                    .pay(5, 16).odds(52, Desk, &[(Over(G::Administration, 65), 9, "a permit takes a week, not a year")], &[For(Income, 11, 1600), People(Folk::Workers, 7), Now(Approval, 4)], &[Now(Cash, -8), Now(Approval, -2)]).mark("ukr_bakery").then("yard", 600, 1000),
                choose("Pensions and papers through Rome", "She now has a stamp, a holiday and a photograph of him at Christmas.")
                    .pay(15, 0).does(&[With("ITA", 8), With("DEU", 3), For(Income, 6, 1400), Mood(Of::Faith, -3)]).then("yard", 600, 1000),
                choose("Write him the distance", "One thousand six hundred kilometres. He has marked it on the wall in centimetres.")
                    .does(&[For(Income, 7, 1200), People(Folk::Farmers, -6), Now(Approval, -3)]).then("yard", 600, 1000),
            ]),
        step("yard", "The Factory Behind the Wall", "gear",
            "In Kryvyi Rih a steelworks has been standing since 1934, and beside it stands a wall that the owner has built around his own park. A welder has counted: sixty thousand people breathe for the one, and nine peacocks live in the other. He has a petition, a cough and an excellent speaking voice.",
            &[
                choose("Tax the works, filter the smoke", "The owner sends his peacocks to Monaco, and then his lawyers to you.")
                    .pay(20, 0).odds(50, Desk, &[(Over(G::Legitimacy, 55), 10, "judges believe that you are serious")], &[For(Income, 12, 2000), Legit(6), Mood(Of::Labour, 7), Mood(Of::Business, -7)], &[Now(EliteSupport, -6), Plant(Good::Steel, -1)]).then("square", 600, 1000),
                choose("Invite the owner to govern the region", "He is efficient. The roads are good. They all lead to the wall.")
                    .does(&[Mood(Of::Business, 8), Legit(-6), Plant(Good::Steel, 1), Mood(Of::Civic, -6)]).mark("ukr_peacock").then("square", 600, 1000),
                choose("Open the park to everybody on Sundays", "The peacocks discover children. A compromise has seldom been so loud.")
                    .does(&[Now(Approval, 2), Mood(Of::Labour, 2), Mood(Of::Business, -3)]).then("square", 600, 1000),
            ]),
        step("square", "The Night the Trams Stood Still", "people",
            "It began with a paragraph, a student and a thermos flask. Now there are a hundred thousand people on the square, and the boy with the blue shutters, eighteen years old, is one of them. They have a kitchen, a library, a piano and a lost-property office. They want an honest answer to a question that all governments before you have postponed.",
            &[
                choose("Go down and answer it", "You speak for four minutes. Then somebody hands you a broom, because it is your turn.")
                    .pay(20, 0).odds(56, Home, &[(Did("ukr_bakery"), 10, "the boy has been talking to those next to him"), (Did("ukr_peacock"), -12, "they are singing a song about a peacock")], &[Legit(10), Unrest(-12), Now(Prestige, 6), Mood(Of::Civic, 9)], &[Now(Approval, -6), Unrest(6)]),
                choose("Call new elections", "The library stays open until the count is over.")
                    .only(VOTE).does(&[Legit(6), Unrest(-8), Now(LegislativeSupport, -8), Votes(-5)]),
                choose("Wait for the frost", "The frost comes. So do sixty lorries of firewood.")
                    .does(&[Unrest(7), Legit(-5), Now(Administration, -1), Mood(Of::Security, 3)]),
                choose("Switch off the lamps", "A hundred thousand telephones light up. From above it looks like a second sky.")
                    .only(CLOSED).does(&[Loyal(-6), Unrest(9), Legit(-9), With("all", -4)]),
            ]),
    ]).again(20),
];
