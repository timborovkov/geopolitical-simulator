//! Turkey.
//!
//! Background around 1 January 2000: prices rose by more than half each year and banks
//! lived on lending to the state; an earthquake in August 1999 had shown how badly many
//! blocks were built; the shooting in the south-east had almost stopped while its
//! questions stayed open; the generals had a seat at the table of government; and Greece
//! and Turkey had begun to help each other after their earthquakes. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("tur_prices", "The Pencil Menu", Nation("TUR"), &[], &[
        step("menu", "Lunch for Two Million", "coins",
            "A restaurant owner in Ankara has sent you his menu. The prices are in pencil, and there are three layers of rubbed-out figures beneath them. He asks whether he should buy a new menu or a new eraser. The central bank would like to know too.",
            &[
                choose("Stop printing, whatever it costs", "The bank gets a lock, and the minister does not get the key.")
                    .pay(10, 0).does(&[For(Income, 14, 1500), Now(Approval, -5), Mood(Of::Labour, -7), Legit(3)]).mark("tur_lock").then("banks", 400, 700),
                choose("Freeze the price of bread, fuel and school shoes", "The baker makes the loaf a little smaller. Nobody can prohibit that.")
                    .does(&[Now(Approval, 4), For(Income, -9, 900), Mood(Of::Business, -7)]).mark("tur_freeze").then("banks", 400, 700),
                choose("Raise wages every month", "The prices hear about it on the same evening.")
                    .does(&[Mood(Of::Labour, 7), For(Income, -6, 800), People(Folk::Workers, 4), Mood(Of::Professionals, -4)]).then("banks", 400, 700),
            ]),
        step("banks", "The Man with Eleven Banks", "vault",
            "He bought the first with a loan from the second. All eleven lend to the state, to his cousins and to each other. Last night he sent his furniture abroad. This morning there are queues at every counter, and they are very quiet.",
            &[
                choose("The state guarantees every account", "The queues go home. The bill goes to the grandchildren.")
                    .does(&[Now(Cash, -40), Unrest(-6), Legit(3)]).then("bill", 500, 900),
                choose("Only the small savers", "Up to the price of a flat. Those above it have lawyers.")
                    .pay(10, 0).odds(55, Desk, &[(Did("tur_lock"), 14, "the central bank has reserves again")], &[Legit(6), Now(Cash, -12), Mood(Of::Labour, 5)], &[Unrest(7), For(Income, -10, 700)]).then("bill", 500, 900),
                choose("Arrest him at the airport, with cameras", "He has a cough and an excellent hospital.")
                    .odds(50, Luck, &[(Did("tur_freeze"), -8, "the ministry is busy counting loaves")], &[Now(Approval, 6), Now(Cash, 15), Mood(Of::Business, -5)], &[Now(Approval, -4), Legit(-4)]).then("bill", 500, 900),
            ]),
        step("bill", "Six Zeros", "coins",
            "The mint proposes new money without the last six zeros. Museums have already asked for the old notes. An elderly lady writes that she was a millionaire every single day of her life and does not see why this should end.",
            &[
                choose("Cut the zeros and let the bank decide the rest", "The new coin is small, heavy and slightly boring. That was the order.")
                    .pay(15, 6).does(&[For(Income, 10, 1800), Now(Prestige, 4), Legit(4), Now(LegislativeSupport, -4)]),
                choose("Cut the zeros and keep the printing press", "New notes, old habits.")
                    .does(&[Now(Approval, 4), For(Income, -7, 1200)]),
                choose("Let a public vote choose the face on the coin", "The founder wins. Second place goes to a cat.")
                    .only(VOTE).pay(5, 4).does(&[Votes(6), Legit(2)]),
                choose("Put today's leader on it", "He looks younger, and to the right.")
                    .only(CLOSED).pay(0, 4).does(&[Loyal(6), Legit(-3), Mood(Of::Civic, -5)]),
            ]).echo(&[(Did("tur_freeze"), "The loaf with the frozen price now fits into a teacup.")]),
    ]),
    chain("tur_village", "The Road to the Empty Village", Nation("TUR"), &[Over(G::Years, 1)], &[
        step("walnut", "The Walnut Tree", "grains",
            "In a village in the south-east nobody has lived for seven years. The houses have no roofs, the walnut tree still bears. Now forty families are standing at the checkpoint with mattresses on a tractor. The lieutenant on duty was twelve when they left. He asks for orders.",
            &[
                choose("Let them through, with roof tiles", "The first smoke rises on the same evening.")
                    .pay(5, 10).does(&[Unrest(-8), People(Folk::Minorities, 11), Mood(Of::Security, -5), Legit(4)]).mark("tur_home").then("song", 500, 900),
                choose("A new village by the main road", "White houses in straight rows. Everybody is counted. Nobody gets a walnut tree.")
                    .pay(0, 14).does(&[Unrest(-2), People(Folk::Minorities, 3), Now(Administration, 1)]).then("song", 500, 900),
                choose("Not yet", "The lieutenant writes the names in a book. It is the third book.")
                    .does(&[Mood(Of::Security, 5), People(Folk::Minorities, -10), Unrest(5)]).mark("tur_gate").then("song", 500, 900),
            ]),
        step("song", "The Cassette", "music",
            "A bus driver has played a song in the wrong language. A passenger complained, another sang along, and now there are two hundred people in front of the police station, half of them singing. The song is about a girl and a river. The prosecutor has asked for a translation.",
            &[
                choose("Songs, radio and lessons in any language", "Two hours a week, with subtitles for the prosecutor.")
                    .pay(15, 0).does(&[People(Folk::Minorities, 13), Mood(Of::Civic, 7), With("DEU", 5), With("FRA", 4), Mood(Of::Security, -7)]).mark("tur_song").then("mayor", 600, 1000),
                choose("Drop the charge and say nothing", "The driver gets his cassette back. The tape is worn thin in one place.")
                    .does(&[People(Folk::Minorities, 4), Legit(-1), Mood(Of::Security, -2)]).then("mayor", 600, 1000),
                choose("The law is the law", "The girl and the river receive eighteen months.")
                    .does(&[Mood(Of::Security, 6), People(Folk::Minorities, -11), Unrest(5), With("DEU", -5), Legit(-3)]).then("mayor", 600, 1000),
            ]),
        step("mayor", "The Mayor Signs in Two Languages", "scroll",
            "A mayor has put up signs for the waterworks in two languages. Water consumption has not changed. Three ministries have. One wants to remove her, one wants to copy her, and one wants to know who paid for the paint.",
            &[
                choose("Give town halls more to decide", "Water, buses, schools and paint.")
                    .pay(20, 0).odds(52, Home, &[(Did("tur_song"), 10, "after the radio nobody faints at a sign"), (Did("tur_home"), 8, "the returned families speak up for calm")], &[Unrest(-12), Legit(7), People(Folk::Minorities, 9), Now(Prestige, 5)], &[Now(EliteSupport, -5), Mood(Of::Security, -7)]),
                choose("Leave her the signs", "Paint is patient.")
                    .does(&[Unrest(-2), Mood(Of::Security, -3), People(Folk::Minorities, 3)]),
                choose("Send a trustee from the capital", "He is polite, tired and cannot find the waterworks.")
                    .does(&[Mood(Of::Security, 6), Unrest(8), People(Folk::Minorities, -12), With("DEU", -4), Loyal(3)]),
            ]).echo(&[(Did("tur_gate"), "At the checkpoint they are now on the ninth book.")]),
    ]),
    chain("tur_ferry", "The Ferry to the Island Opposite", Nation("TUR"), &[], &[
        step("rescue", "Dogs, Blankets and a Doctor", "handshake",
            "After the great earthquake the first foreign rescue team came from the other side of the Aegean. Three weeks later the ground shook there, and yours were the first to arrive. A rescuer from Izmir and one from Piraeus write to each other. They ask whether a ferry could run again, once a week.",
            &[
                choose("Every day, and take the visa stamp away", "The fishermen on both sides are surprised to discover the same swear words.")
                    .pay(10, 5).does(&[Land("GRC", 9, 3), Region("europe", 3), Mood(Of::Security, -4)]).mark("tur_ferry_daily").then("rock", 500, 900),
                choose("Once a week, as they ask", "Tuesdays. On Mondays the frigates pass.")
                    .does(&[Land("GRC", 4, 2), Now(Tension, 1)]).then("rock", 500, 900),
                choose("First the question of the islands", "The file has four hundred pages. The ferry is on none of them.")
                    .does(&[Mood(Of::Security, 5), Land("GRC", -7, 0), Now(Prestige, -1)]).then("rock", 500, 900),
            ]),
        step("rock", "Two Rocks and Eleven Goats", "flag",
            "On an uninhabited rock somebody has put up a flag. On the rock next to it stands another. Between them are eleven goats, a television crew and, since this morning, one frigate from each side. The admiral says he can wait. He does not say for what.",
            &[
                choose("No ships, no flags", "Both flags are taken down at noon, at the same speed.")
                    .pay(15, 0).odds(56, Abroad, &[(Did("tur_ferry_daily"), 14, "the ferry captains have each other's telephone number")], &[Now(Tension, -3), Land("GRC", 8, 2), Now(Prestige, 5)], &[Now(Approval, -4), Mood(Of::Security, -6)]).then("table", 600, 1000),
                choose("The frigate stays", "So does theirs. The goats move to the shady side.")
                    .does(&[Now(Tension, 3), Now(Approval, 4), Land("GRC", -9, 0), With("DEU", -3), Mood(Of::Security, 6)]).mark("tur_frigate").then("table", 600, 1000),
                choose("Send a vet", "He counts the goats, takes down the flags to bandage a leg, and is back for supper.")
                    .odds(45, Luck, &[], &[Now(Tension, -2), Now(Approval, 5), Land("GRC", 5, 1)], &[Now(Prestige, -4)]).then("table", 600, 1000),
            ]),
        step("table", "The Divided Island", "map",
            "On Cyprus a line has run through the capital since 1974. In a street beside it stands a café whose door has been on the wrong side for a generation. The United Nations have a plan with nine thousand pages. Everyone has read the page about property.",
            &[
                choose("Support a vote on both sides of the line", "The café owner hangs up a sign: open soon.")
                    .pay(25, 0).odds(40, Abroad, &[(Did("tur_ferry_daily"), 10, "people have met each other"), (Did("tur_frigate"), -12, "nobody there has forgotten the frigate")], &[Land("CYP", 12, 6), Region("europe", 6), Now(Prestige, 8), With("DEU", 6)], &[Region("europe", 3), Mood(Of::Security, -7)]),
                choose("Open the crossings and leave the plan", "On the first day four thousand people cross. Most of them want to look at a house.")
                    .pay(5, 5).does(&[Land("CYP", 6, 3), Mood(Of::Security, -4), Mood(Of::Civic, 4)]),
                choose("The line stays where it is", "The café owner takes a second shutter down to the cellar.")
                    .does(&[Mood(Of::Security, 6), Land("CYP", -6, 0), With("FRA", -5), With("DEU", -3)]),
            ]),
    ]),
    chain("tur_tea", "The Glasses on the Balcony", Nation("TUR"), &[Over(G::Years, 9)], &[
        step("cranes", "Two Hundred Cranes", "buildings",
            "From one balcony in Istanbul an old teacher can count two hundred cranes. He has lived there since 1961. The developer offers him three flats for his one, and has already named the tower after him. In the evening his neighbours stand at their windows and knock on their pots.",
            &[
                choose("The quarter decides for itself", "Forty meetings, eleven drafts, and a playground in the middle.")
                    .pay(10, 0).does(&[Mood(Of::Civic, 8), Legit(4), Mood(Of::Business, -6), For(Income, -4, 700)]).mark("tur_quarter").then("mine", 600, 1000),
                choose("Build, but with proper steel", "The inspectors carry magnets. Two of them have already been offered cars.")
                    .pay(5, 6).odds(55, Desk, &[(Over(G::Administration, 65), 10, "inspectors are paid on time")], &[For(Income, 10, 1200), Mood(Of::Business, 5), Now(Administration, 1)], &[Legit(-5), Mood(Of::Civic, -5)]).then("mine", 600, 1000),
                choose("Two hundred more", "The teacher moves to his daughter's. The tower has his name and a car park.")
                    .does(&[For(Income, 12, 1000), Mood(Of::Business, 7), Mood(Of::Civic, -9), Unrest(4)]).mark("tur_cranes").then("mine", 600, 1000),
            ]),
        step("mine", "Boots on the Stretcher", "fire",
            "There has been a fire in a coal mine in the west. A miner is carried out alive after a day. Before he lies down on the white stretcher he asks whether he should take off his boots, so as not to make it dirty. The whole country has heard the question.",
            &[
                choose("Close every pit that fails inspection", "Nineteen. The winter will be more expensive.")
                    .pay(10, 5).does(&[Legit(8), Mood(Of::Labour, 10), Now(EnergyCapacity, -4), Mood(Of::Business, -6)]).mark("tur_boots").then("glass", 600, 1000),
                choose("Compensation, at once and generously", "The envelopes are thick. Nobody opens them in front of the cameras.")
                    .pay(0, 10).does(&[Mood(Of::Labour, 3), Now(Approval, 1), Legit(-1)]).then("glass", 600, 1000),
                choose("Such things happen in this trade", "The sentence is still quoted ten years later.")
                    .does(&[Legit(-8), Mood(Of::Labour, -10), Now(Approval, -5), Mood(Of::Business, 3)]).then("glass", 600, 1000),
            ]),
        step("glass", "A Glass for the Neighbour", "people",
            "On the ground floor of the teacher's old house a family from Aleppo has opened a bakery. The bread is flat, good and cheaper than next door. Next door they have broken the window. That same evening somebody has put a tray of tea in front of it, eleven glasses, all different.",
            &[
                choose("Work permits and school places", "The baker next door asks for the recipe.")
                    .pay(10, 12).does(&[Legit(4), For(Income, 7, 1400), Mood(Of::Labour, -5), Land("SYR", 7, 0), With("DEU", 5)]),
                choose("Visit the bakery, both of them", "Two loaves, two photographs, and a long conversation about ovens.")
                    .odds(56, Home, &[(Did("tur_quarter"), 12, "the quarter has learned to talk")], &[Unrest(-6), Now(Approval, 3), Legit(3)], &[Now(Approval, -4), Mood(Of::Labour, -4)]),
                choose("Send them to camps by the border", "The oven is still warm when the bus leaves.")
                    .does(&[Now(Approval, 5), With("DEU", -5), Mood(Of::Civic, -7), Land("SYR", -7, 0), Legit(-3)]),
            ]).echo(&[(Did("tur_boots"), "One of the eleven glasses belongs to a retired miner. He takes his boots off at the door."), (Did("tur_cranes"), "The bakery lies in the shadow of the tower from ten o'clock.")]),
    ]).again(20),
];
