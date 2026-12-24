//! Italy.
//!
//! Background around 1 January 2000: governments lasted about a year, public debt was
//! larger than the economy, half the country's workshops belonged to families, the
//! south had far more unemployed than the north, births were among the fewest in the
//! world, the judges were still at war with organised crime and with politicians, and
//! boats crossed the Adriatic from Albania. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("ita_majority", "A Majority of Three", Nation("ITA"), &[Over(G::Years, 1)], &[
        step("pivot", "The Senator with a Cold", "vault",
            "Your majority in the Senate is three votes. One of the three has a cold, one has a brother who would like a harbour, and one has discovered his conscience. The whips have booked an ambulance, a harbour architect and a priest.",
            &[
                choose("Build the harbour", "The brother's village is forty kilometres from the sea. A canal can be added.")
                    .pay(0, 14).does(&[Now(LegislativeSupport, 6), Legit(-4), Now(Administration, -1)]).mark("ita_harbour").then("small", 500, 900),
                choose("Put the question of confidence", "All in favour stand up. The senator with the cold is allowed to cough.")
                    .only(VOTE).pay(15, 0).odds(55, Home, &[(Over(G::Approval, 50), 10, "nobody wants to face the voters now")], &[Now(LegislativeSupport, 7), Votes(8), Legit(3)], &[Now(LegislativeSupport, -7), Votes(-6)]).then("small", 500, 900),
                choose("Send the senators home for good", "The chamber will make an excellent museum.")
                    .only(CLOSED).does(&[Loyal(6), Legit(-6), Mood(Of::Civic, -7)]).then("small", 500, 900),
                choose("Ask the opposition for three votes", "They will want something. They have brought a list, alphabetically.")
                    .does(&[Now(LegislativeSupport, 4), Mood(Of::Business, 4), Mood(Of::Labour, -5)]).then("small", 500, 900),
            ]),
        step("small", "The Party of Eleven", "users",
            "A party with eleven members, eight of them deputies, asks for a ministry. If it leaves, the government falls. If it stays, it will ask again in spring. Its founder is charming, and has been a founder five times.",
            &[
                choose("Give it a ministry without a budget", "The ministry for relations with the ministries.")
                    .does(&[Now(LegislativeSupport, 4), Now(Administration, -2)]).then("reform", 600, 1000),
                choose("Raise the hurdle for small parties", "The hurdle is measured against the founder.")
                    .only(VOTE).pay(20, 0).odds(48, Home, &[(Did("ita_harbour"), -10, "the newspapers still print photographs of the canal")], &[Legit(5), Votes(7), Now(Administration, 2)], &[Now(LegislativeSupport, -6), Votes(-5)]).then("reform", 600, 1000),
                choose("Let it go", "It leaves the government, the building, and by evening the party.")
                    .odds(50, Luck, &[], &[Legit(4), Now(Approval, 2)], &[Now(LegislativeSupport, -8)]).then("reform", 600, 1000),
            ]),
        step("reform", "One Chamber Too Many", "scales",
            "Two chambers with the same powers pass every law, sometimes in turn, until one of them gives up. A commission of forty has studied the matter for nine years. It recommends a commission.",
            &[
                choose("Cut the second chamber in half", "They will have to vote for it themselves, out loud.")
                    .only(VOTE).pay(25, 0).odds(42, Home, &[(Over(G::Legitimacy, 65), 12, "people trust the government with the constitution")], &[Now(Administration, 6), Legit(6), Votes(10)], &[Votes(-14), Legit(-4)]),
                choose("Write the new rules at the palace", "Forty articles, one evening, no commission.")
                    .only(CLOSED).pay(5, 0).does(&[Now(Administration, 3), Loyal(3), Legit(-5)]),
                choose("Leave it. It was built to be slow", "The men who wrote it had known a fast government.")
                    .does(&[Legit(2), Now(Administration, -1), Mood(Of::Civic, 3)]),
            ]).echo(&[(Did("ita_harbour"), "The canal has water in it now. There is a regatta, with one boat.")]),
    ]).driven(&[(Under(G::Approval, 42), 6)]).again(12),
    chain("ita_workshop", "The Last Tap in the Valley", Nation("ITA"), &[Over(G::Years, 2)], &[
        step("tap", "Two Hundred Taps an Hour", "gear",
            "In one valley near Brescia live nine thousand people, and seven thousand of them make taps. A container has arrived from Ningbo with taps that cost a third. The oldest manufacturer has unscrewed one, looked at it for a long time, and asked for an appointment with you.",
            &[
                choose("Tariffs, quietly, through Brussels", "The file will be called consumer safety.")
                    .pay(20, 0).odds(50, Abroad, &[(Likes("DEU", 45), 8, "Berlin has valleys of its own")], &[Mood(Of::Labour, 7), Mood(Of::Business, 4), With("CHN", -7)], &[With("CHN", -5), Now(Prestige, -2)]).mark("ita_wall").then("heirs", 600, 1000),
                choose("Teach the valley to make better taps", "A school of design, a laboratory, and one very thin tap.")
                    .pay(5, 18).does(&[Science(50), Plant(Good::Machinery, 1), Mood(Of::Business, 4)]).mark("ita_school").then("heirs", 600, 1000),
                choose("Move the ordinary taps to Romania", "The good ones stay. So do the people who made the ordinary ones.")
                    .does(&[For(Income, 12, 1200), Land("ROU", 8, 2), People(Folk::Workers, -7)]).mark("ita_moved").then("heirs", 600, 1000),
            ]),
        step("heirs", "The Founder's Three Sons", "users",
            "The founder is eighty-one. His first son wants to sell to a fund, the second wants to go to the stock exchange, and the third is a dentist. There are forty thousand firms like this one and all of them have dinner together on Sunday.",
            &[
                choose("Make handing over cheap", "No inheritance tax for those who keep the lathes running.")
                    .pay(0, 14).does(&[Mood(Of::Business, 8), For(Income, 8, 1500), Mood(Of::Labour, -4)]).then("label", 600, 1000),
                choose("Let the workers buy the firm", "The bank wants a guarantee. The workers want a new coffee machine. Both get one.")
                    .pay(10, 12).odds(52, Desk, &[(Did("ita_school"), 10, "the design school has trained their foremen")], &[Mood(Of::Labour, 9), People(Folk::Workers, 7), Legit(3)], &[Now(Cash, -8), Mood(Of::Business, -5)]).then("label", 600, 1000),
                choose("Find them a buyer who knows the minister", "The dentist signs first.")
                    .only(CLOSED).does(&[Loyal(6), Now(Cash, 6), Legit(-4)]).then("label", 600, 1000),
                choose("It is a private matter", "It is. Forty thousand private matters.")
                    .does(&[For(Income, -7, 1000)]).then("label", 600, 1000),
            ]),
        step("label", "What Does Made Here Mean?", "seal",
            "A tap may carry the national label if the last screw was turned in the country. An inspector has found a factory which does nothing but turn last screws. It employs two people and is highly profitable.",
            &[
                choose("The whole tap, or no label", "Half the taps lose the flag. The other half cost more, and sell.")
                    .pay(10, 0).does(&[Plant(Good::Consumer, 2), Now(Prestige, 3), Mood(Of::Business, -5), With("CHN", -3)]),
                choose("Two screws", "It is called a compromise and takes effect in January.")
                    .does(&[For(Income, 6, 900), Now(Prestige, -1)]),
                choose("Ask the voters what they would pay", "More, they say. At the till they say something else.")
                    .only(VOTE).does(&[Votes(5), Mood(Of::Civic, 3), For(Income, -3, 700)]),
            ]).echo(&[(Did("ita_moved"), "The Romanian factory has written to ask whether it may use the label too. It has enclosed a very good tap."), (Did("ita_wall"), "Since the tariffs, more last screws are being turned than ever before.")]),
    ]).driven(&[(Cheap(Good::Consumer, 95), 8)]),
    chain("ita_landing", "The Lighthouse Keeper's Radio", Nation("ITA"), &[Over(G::Years, 1)], &[
        step("night", "Three Hundred and Ten", "anchor",
            "At four in the morning a lighthouse keeper on a small island reports a boat with no engine and three hundred and ten people. The nearest patrol ship is an hour away. The next island belongs to Malta, which has asked which side of the line the boat is on.",
            &[
                choose("Bring them in", "The keeper has already put on the soup.")
                    .pay(0, 6).does(&[With("all", 2), Mood(Of::Faith, 7), Mood(Of::Civic, 6), Now(Approval, -3)]).mark("ita_soup").then("island", 400, 800),
                choose("Tow the boat to the line", "It is a line on a chart. The sea has not heard of it.")
                    .does(&[With("all", -3), Now(Approval, 3), Mood(Of::Faith, -8), Mood(Of::Security, 4)]).mark("ita_line").then("island", 400, 800),
                choose("Send a ship to the other shore", "Stop the boats before they are boats.")
                    .pay(15, 10).odds(50, Abroad, &[], &[Land("LBY", 7, 0), Land("TUN", 5, 2), Now(Approval, 2)], &[Land("LBY", -6, 0), Now(Prestige, -4)]).then("island", 400, 800),
            ]),
        step("island", "A Town Hall for Six Thousand", "people",
            "The island's mayor has come to Rome with a cardboard box. In it are the letters of thanks, the invoices and the resignation of the only doctor. He puts it on your table and asks you to choose what he should read out at home.",
            &[
                choose("A proper reception centre, on the mainland", "Doctors, lawyers, school, and a ferry that runs in winter.")
                    .pay(5, 18).does(&[Now(Administration, 2), Mood(Of::Civic, 5), Legit(4)]).then("fields", 600, 1000),
                choose("Share them out among the regions", "Twenty regions, twenty telephones that ring and ring.")
                    .pay(20, 0).odds(46, Desk, &[(Did("ita_soup"), 8, "the parishes are helping")], &[Legit(5), Now(Administration, 1)], &[Mood(Of::Farmers, -6), Now(LegislativeSupport, -5)]).then("fields", 600, 1000),
                choose("Fences, and a stamp in every passport", "The mayor goes home with the box.")
                    .does(&[Mood(Of::Security, 5), With("all", -2), Mood(Of::Civic, -5), Now(Approval, 2)]).then("fields", 600, 1000),
            ]),
        step("fields", "Who Picks the Tomatoes?", "grains",
            "The tomatoes of Apulia are picked at forty degrees by men without papers, for three euros a crate. An inspector has slept in their huts for a week and written eleven pages. Every kitchen in the country depends on page seven.",
            &[
                choose("Papers for those who work", "The crate will cost five euros. So will the tin.")
                    .pay(15, 0).does(&[Legit(5), Mood(Of::Labour, 6), Mood(Of::Farmers, -7), For(Income, 7, 1500)]),
                choose("Arrest the gang masters", "There are nine of them. Their lawyers arrive in better cars than yours.")
                    .pay(10, 5).odds(54, Desk, &[], &[Legit(6), Mood(Of::Civic, 6), Now(Administration, 1)], &[Legit(-3), Now(FoodCapacity, -2)]),
                choose("File page seven", "Pasta remains affordable.")
                    .does(&[Mood(Of::Farmers, 5), Legit(-4), For(Income, 4, 700)]),
            ]).echo(&[(Did("ita_line"), "One of the pickers was on the boat at the line. He swam."), (Did("ita_soup"), "The lighthouse keeper has retired. Two of the three hundred and ten were at the party.")]),
    ]),
    chain("ita_cradle", "The Last Pupil", Nation("ITA"), &[Over(G::Years, 10)], &[
        step("bell", "One Bell for One Girl", "graduation",
            "In a mountain village in Molise the school bell rings for one girl. She is class monitor, football team and choir. Next year she moves up, and the school will close after a hundred and forty years. The mayor, aged seventy-nine, is the third youngest person in the village.",
            &[
                choose("Pay families who move in", "A house for one euro, a roof for forty thousand.")
                    .pay(5, 18).odds(50, Desk, &[(Over(G::Administration, 80), 8, "the land registry answers letters")], &[For(PublicMood, 1, 900), Mood(Of::Farmers, 6), Now(Approval, 4)], &[Now(Approval, -2), Mood(Of::Civic, -3)]).mark("ita_euro_house").then("nurse", 600, 1000),
                choose("Money and nurseries for every child, everywhere", "The first applications come from grandmothers.")
                    .pay(0, 24).does(&[Mood(Of::Faith, 6), Mood(Of::Labour, 5), People(Folk::Workers, 5), For(Income, -4, 1000)]).mark("ita_nursery").then("nurse", 600, 1000),
                choose("Close it, with a brass band", "She plays the triangle.")
                    .does(&[Now(Administration, 1), Mood(Of::Farmers, -5), Now(Approval, -2)]).then("nurse", 600, 1000),
            ]),
        step("nurse", "Svetlana Knows Where the Pills Are", "medic",
            "A million old people are looked after by women from Ukraine, Moldova and Peru, who sleep in the small room and have no contract. One of them has gone home to bury her father. In the block of flats in Bologna, four families have stopped working to look for the pills.",
            &[
                choose("Contracts, papers and a pension for all of them", "She comes back with a stamp in her passport and a cake.")
                    .pay(15, 0).does(&[Legit(5), Land("UKR", 6, 0), Mood(Of::Labour, 6), For(Income, -4, 900), Now(Approval, -2)]).mark("ita_papers").then("vote", 600, 1000),
                choose("Build homes for the old", "White corridors, one canary and a waiting list.")
                    .pay(0, 25).does(&[People(Folk::Pensioners, 9), Now(Administration, 1), Mood(Of::Faith, -4)]).then("vote", 600, 1000),
                choose("That is a matter for families", "It is. The families are on the telephone to Chernivtsi.")
                    .does(&[For(Income, -8, 900), Mood(Of::Faith, 3), Mood(Of::Professionals, -5)]).then("vote", 600, 1000),
            ]),
        step("vote", "The Average Voter Is Fifty-Two", "hourglass",
            "The pension office has sent a graph. It looks like a tree that has been turned upside down. A delegation of eighteen-year-olds has seen it as well and asks for one minute. They have practised, and it takes fifty-eight seconds.",
            &[
                choose("Work longer, by two years", "The eighteen-year-olds nod. The sixty-one-year-olds take to the squares with drums.")
                    .pay(20, 0).odds(45, Home, &[(Over(G::Legitimacy, 60), 10, "people believe your figures"), (Did("ita_papers"), 6, "new contributors have made the sum smaller")], &[For(Income, 18, 2400), Legit(4), Science(40)], &[Unrest(9), Now(Approval, -7)]),
                choose("Let sixteen-year-olds vote", "The parties discover youth. It is embarrassing for all concerned.")
                    .only(VOTE).pay(15, 0).does(&[People(Folk::Students, 10), Votes(4), Now(LegislativeSupport, -4), Legit(3)]),
                choose("Put the graph the other way up", "It really does look better like that.")
                    .does(&[People(Folk::Pensioners, 5), For(Income, -9, 1800), Legit(-2)]),
            ]).echo(&[(Did("ita_euro_house"), "In the village in Molise there are now a potter from Rotterdam and twins."), (Did("ita_nursery"), "The eighteen-year-olds have brought a petition from a nursery. It is signed in finger paint.")]),
    ]).again(20),
];
