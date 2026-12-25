//! South Korea.
//!
//! Background around 1 January 2000: an armistice of 1953 and no peace; hundreds of
//! thousands of families divided by the line; shots at the sea boundary in the west in
//! June 1999; the second largest of the family conglomerates bankrupt since November
//! 1999; presidents who may serve one term of five years; and children who study until
//! late in the evening. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("kor_table", "The Long Table", Nation("KOR"), &[], &[
        step("mic", "A Microphone on the Line", "handshake",
            "In the hut on the line stands a table, and the microphone cable in the middle of it is the border. The northern colonel has been silent through four hundred and sixty meetings. Yesterday, after the meeting had closed, he asked how one might invite a president. Then he asked for the question to be struck from the record.",
            &[
                choose("Say yes before he changes his mind", "The plane needs fifty minutes. It takes fifty years to get it into the air.")
                    .pay(20, 14).odds(58, Abroad, &[(Likes("PRK", -20), 12, "Pyongyang has been a little less rude of late"), (Hot(At::Korea, 60), -14, "the line is nervous")], &[With("PRK", 16), Heat(At::Korea, -16), Now(Prestige, 8)], &[Now(Approval, -4), Mood(Of::Security, -5)]).mark("kor_flew").then("list", 300, 600),
                choose("First a list of the families", "He takes the paper in both hands and folds it very small.")
                    .does(&[With("PRK", 5), Heat(At::Korea, -5), Mood(Of::Security, 2)]).then("list", 300, 600),
                choose("Strike it from the record", "The interpreter puts his pencil away and looks out of the window.")
                    .does(&[Mood(Of::Security, 5), With("PRK", -5), Legit(-3)]).mark("kor_struck").then("list", 300, 600),
            ]),
        step("list", "Number 63,411", "envelope",
            "A computer draws lots for who may see a brother again. There are a hundred places and seventy thousand names. Number 63,411 is ninety-one years old. She has packed a jacket for her son, in his size of 1950, when he was six. Every day some names leave the list by themselves.",
            &[
                choose("Ask for a permanent meeting house", "It gets forty rooms and a very long corridor, on which nobody walks slowly.")
                    .pay(25, 12).odds(48, Abroad, &[(Did("kor_flew"), 14, "you have sat at their table"), (Did("kor_struck"), -12, "the colonel has a good memory")], &[With("PRK", 10), Heat(At::Korea, -12), Legit(6), People(Folk::Pensioners, 10)], &[With("PRK", -4), Now(Approval, -3)]).mark("kor_house").then("line", 700, 1100),
                choose("The oldest first, no lottery", "She holds the jacket up against a man of fifty-six. It fits his grandson.")
                    .does(&[People(Folk::Pensioners, 6), Now(Approval, 2), Mood(Of::Professionals, -5)]).then("line", 700, 1100),
                choose("Letters by video, for everyone", "Seventy thousand short films. The first one lasts six seconds: he only breathes.")
                    .pay(0, 8).does(&[People(Folk::Pensioners, 5), Science(20), With("PRK", 2)]).then("line", 700, 1100),
            ]),
        step("line", "The Forest Nobody Planted", "path",
            "For fifty years no one has set foot in the strip between the two fences. Cranes nest there, and there are said to be bears. A railway engineer has worked out that two kilometres of track would join the two networks. He needs a gap in the fence, thirty mine clearers and somebody to sign.",
            &[
                choose("Sign, and lay the track", "The first train carries nothing but ministers. A crane looks up briefly.")
                    .pay(20, 26).odds(46, Abroad, &[(Did("kor_house"), 14, "the meeting house has made neighbours of clerks"), (Cool(At::Korea, 45), 10, "the guns have been quiet")], &[For(Income, 18, 1500), With("PRK", 12), Heat(At::Korea, -14), With("RUS", 5)], &[Now(Cash, -8), Mood(Of::Security, -7)]),
                choose("Leave the strip to the cranes", "It becomes a park with two million mines. Admission is free.")
                    .does(&[Now(Prestige, 3), Mood(Of::Civic, 4), Mood(Of::Business, -4)]),
                choose("A second fence, with better cameras", "The camera films a bear. The bear is very popular.")
                    .pay(0, 12).does(&[Mood(Of::Security, 7), Now(Readiness, 5), With("PRK", -6), Heat(At::Korea, 5)]),
            ]).echo(&[(Did("kor_flew"), "On the engineer's wall hangs a photograph of two men and a very long table."), (Did("kor_struck"), "The colonel has been promoted. He still does not say why he asked.")]),
    ]),
    chain("kor_keys", "The House of Debts", Nation("KOR"), &[], &[
        step("chairman", "The Chairman Is Travelling", "briefcase",
            "The founder began with one shirt factory and ended with ships, cars, hotels and debts the size of a small state. He is now abroad and sends greetings. The accountants have found a second set of books, and behind it a third. Four hundred thousand people get their wages from this house, on the twenty-fifth.",
            &[
                choose("Break it up and sell the rooms", "The cars go to the Americans, the ships stay, and the hotel piano goes to nobody.")
                    .pay(20, 0).does(&[For(Income, 14, 1500), Mood(Of::Labour, -9), Mood(Of::Business, -5), Unrest(5), Legit(5)]).mark("kor_broken").then("gate", 200, 420),
                choose("One more loan, the very last", "The banks sigh in unison. They have practised it.")
                    .pay(0, 38).does(&[Mood(Of::Business, 7), Mood(Of::Labour, 5), Legit(-6), For(Income, -6, 900)]).mark("kor_loan").then("gate", 200, 420),
                choose("Let the court decide", "The judge asks for a larger room for the files.")
                    .does(&[Legit(2), Now(Approval, -3), Unrest(3)]).then("gate", 200, 420),
            ]),
        step("gate", "Slingshots at Gate Three", "fist",
            "Seventeen hundred dismissal letters came by courier, all at the same hour. Now the men have welded the gate shut from the inside. They have steel bolts, slingshots and a kitchen run by their wives. The police have asked for helicopters. The oldest welder has asked whether anyone would like soup.",
            &[
                choose("Go in and eat the soup", "It takes nineteen hours. In the end a third of the letters are withdrawn.")
                    .pay(20, 8).odds(56, Home, &[(Happy(Of::Labour, 50), 12, "the unions still trust the ministry")], &[Unrest(-10), Mood(Of::Labour, 10), Legit(6)], &[Unrest(4), Mood(Of::Business, -5)]).mark("kor_soup").then("museum", 700, 1200),
                choose("Two years' wages and a course in welding robots", "They already know how to weld. They learn to say please to a machine.")
                    .pay(0, 24).does(&[Unrest(-7), Mood(Of::Labour, 3), People(Folk::Workers, 6), Plant(Good::Vehicles, 1)]).then("museum", 700, 1200),
                choose("Send the riot police at dawn", "The pictures go round the world before breakfast.")
                    .only(VOTE).does(&[Unrest(8), Mood(Of::Labour, -12), Mood(Of::Business, 6), Now(Approval, -5), Votes(-12)]).mark("kor_dawn").then("museum", 700, 1200),
                choose("Declare the gate a military area", "By noon there is no gate, and no strike, and no soup.")
                    .only(CLOSED).does(&[Loyal(6), Mood(Of::Labour, -13), Legit(-8), Infamy(3)]).mark("kor_dawn").then("museum", 700, 1200),
            ]),
        step("museum", "The First Shirt", "scroll",
            "The founder has come home, thinner and with a cane. He would like to see the first factory once more. It stands empty, the sewing machines are under sheets, and the city would like to build flats there. The old seamstresses want a museum. He has brought them the first shirt he ever sold. He bought it back.",
            &[
                choose("A museum, with the third set of books", "The books are the most popular exhibit. School classes check the sums.")
                    .pay(0, 7).does(&[Legit(7), Mood(Of::Civic, 6), Mood(Of::Business, -4), Now(Prestige, 3)]),
                choose("Pardon him, for the holiday", "He bows for a long time. It is hard to see whether it is his back.")
                    .does(&[Mood(Of::Business, 8), Mood(Of::Civic, -8), Legit(-6), Now(Approval, -2)]),
                choose("Rent it to three students and a server", "In five years they have four thousand staff and a slide.")
                    .pay(10, 9).odds(50, Desk, &[(Did("kor_broken"), 12, "the big house no longer eats every small one"), (Did("kor_loan"), -10, "the banks have nothing left to lend")], &[Plant(Good::Services, 2), Science(90), Mood(Of::Professionals, 7)], &[Now(Cash, -4), Mood(Of::Civic, -4)]),
            ]).echo(&[(Did("kor_soup"), "The oldest welder sits beside him. They argue about the soup."), (Did("kor_dawn"), "Nobody from Gate Three has come.")]),
    ]),
    chain("kor_crabs", "Crab Season", Nation("KOR"), &[Hot(At::Korea, 25)], &[
        step("nets", "The Line in the Water", "boat",
            "In June the blue crabs come, and they do not know where the boundary runs. The fishermen follow the crabs, the patrol boats follow the fishermen, and the northern boats follow the patrol boats. This morning two hulls touched. A young helmsman has asked over the radio whether bumping counts as shooting.",
            &[
                choose("Push back, hull against hull", "Steel on steel, and forty men leaning against a railing as if that would help.")
                    .odds(56, Force, &[(Over(G::Prestige, 45), 8, "they know who is standing behind you")], &[Mood(Of::Security, 7), Now(Approval, 4), Heat(At::Korea, 5)], &[Heat(At::Korea, 14), Now(Readiness, -5), Now(Approval, -5)]).mark("kor_pushed").then("wake", 250, 500),
                choose("A common fishing ground, by the calendar", "Odd days they fish, even days we do. On Sundays the crabs are alone.")
                    .pay(25, 4).odds(44, Abroad, &[(Did("kor_flew"), 14, "there is a telephone number now")], &[Heat(At::Korea, -14), With("PRK", 9), Mood(Of::Farmers, 5)], &[Mood(Of::Security, -7), With("PRK", -3)]).mark("kor_calendar").then("wake", 250, 500),
                choose("Keep our boats in port this season", "Crab is dear this year. The wives of the fishermen sell the nets.")
                    .does(&[Heat(At::Korea, -5), Mood(Of::Farmers, -6), Now(Approval, -3)]).then("wake", 250, 500),
            ]),
        step("wake", "Six Photographs with Black Ribbons", "medal",
            "There was a burst of fire that lasted nineteen minutes. Six sailors are dead, and on the same evening half a million people cheered a goal in the square. The mother of the youngest has written to you. She does not ask for revenge. She asks why the loudspeaker in the square was not turned off.",
            &[
                choose("Go to the funeral, without cameras", "She gives you his cap. You do not know where to put it.")
                    .does(&[Legit(5), Mood(Of::Security, 4), Now(Approval, -2)]).mark("kor_cap").then("rule", 500, 900),
                choose("Sink the next one that crosses", "The next one is a rusty trawler with two pumps and a cook.")
                    .does(&[Heat(At::Korea, 15), With("PRK", -12), Mood(Of::Security, 9), Now(Approval, 5), Infamy(3)]).then("rule", 500, 900),
                choose("A hotline between the two squadrons", "The first call is about the weather. The second one as well.")
                    .pay(20, 0).odds(50, Abroad, &[(Did("kor_calendar"), 14, "the two squadrons already share a calendar"), (Did("kor_pushed"), -8, "paint from their hull is still on ours")], &[Heat(At::Korea, -14), With("PRK", 6), Now(Prestige, 4)], &[Mood(Of::Security, -6)]).mark("kor_hotline").then("rule", 500, 900),
            ]),
        step("rule", "The Order in Five Parts", "sword",
            "The rule for a boat that crosses has five steps: show yourself, shout, block, fire a warning, fire. An admiral has timed it. By step three his men were dead. He would like to cut it to three. The lawyers say that with five steps one starts an incident, and with three a war.",
            &[
                choose("Three steps", "The laminated card gets smaller. So does the time to think.")
                    .does(&[Now(Readiness, 6), Mood(Of::Security, 7), Heat(At::Korea, 7), Mood(Of::Civic, -4)]),
                choose("Five steps, and faster boats", "The boats do forty knots. One can shout very quickly.")
                    .pay(0, 18).does(&[Now(Navy, 5), Heat(At::Korea, -4), Mood(Of::Security, 4)]),
                choose("Bring back the first step: talk", "The admiral reads the order twice. Then he asks what language.")
                    .pay(15, 0).odds(48, Abroad, &[(Did("kor_hotline"), 14, "the telephone has been answered before")], &[Heat(At::Korea, -14), With("PRK", 8), Now(Prestige, 5)], &[Mood(Of::Security, -9), Now(Approval, -3)]),
                choose("Leave it at five", "The card stays the same size. It is wiped clean every evening.")
                    .does(&[Heat(At::Korea, -2), Mood(Of::Security, -5)]),
            ]).echo(&[(Did("kor_cap"), "On your shelf lies a sailor's cap, a little too small.")]),
    ]).again(18),
    chain("kor_evening", "Eleven in the Evening", Nation("KOR"), &[Over(G::Years, 8)], &[
        step("bus", "The Yellow Bus at Midnight", "graduation",
            "The yellow buses bring the children home from the cram school at midnight. A ten-year-old has explained to a reporter that he has no time to be interviewed, only eleven minutes on Thursday. His mother spends half her wages on his evenings. She would stop at once, if the neighbour stopped first.",
            &[
                choose("Everyone stops at ten, on the same day", "At one minute past ten the street is dark. In the basement somebody is still reciting.")
                    .pay(15, 0).odds(50, Home, &[(Over(G::Approval, 50), 10, "parents believe you mean it")], &[People(Folk::Students, 10), Now(Approval, 5), Mood(Of::Civic, 4)], &[Mood(Of::Business, -6), Now(Approval, -4)]).mark("kor_ten").then("room", 450, 800),
                choose("Free evening classes in every school", "The teacher is the same. She now teaches at both ends of the day.")
                    .pay(0, 22).does(&[People(Folk::Students, 5), Science(50), Mood(Of::Professionals, 3), Votes(4)]).then("room", 450, 800),
                choose("It has brought us this far", "The boy keeps his appointment. He overruns by a minute.")
                    .does(&[Science(25), People(Folk::Students, -8), Mood(Of::Business, 3)]).then("room", 450, 800),
            ]),
        step("room", "Six Square Metres with a Window", "house",
            "He has passed every examination and now lives in a room of six square metres. The window costs extra. There are four hundred thousand like him in the capital, sitting the civil service test for the fourth time. They have a word for what they have given up: first dating, then marriage, then children, and lately hope. It makes a short word.",
            &[
                choose("A hundred thousand small flats at cost", "They have two rooms. Nobody knows at first what to do with the second.")
                    .pay(5, 34).does(&[People(Folk::Students, 9), Mood(Of::Business, -5), Unrest(-5), Votes(6)]).mark("kor_flats").then("crib", 600, 1000),
                choose("Three more ministries, further south", "Twelve thousand desks. The rents there have already gone up.")
                    .pay(10, 16).odds(52, Desk, &[(Over(G::Administration, 60), 10, "the ministries know how to move house")], &[Unrest(-6), Now(Administration, 2), Mood(Of::CivilService, 6), For(Income, 5, 900)], &[Now(Administration, -2), Mood(Of::CivilService, -6)]).then("crib", 600, 1000),
                choose("Tell them that you had it harder", "It is true. It is also seen eleven million times by the evening.")
                    .does(&[People(Folk::Pensioners, 4), People(Folk::Students, -10), Now(Approval, -4), Unrest(4)]).mark("kor_harder").then("crib", 600, 1000),
            ]),
        step("crib", "The School with One Pupil", "bell",
            "On the south coast a school opens for its last year, with nine teachers' desks and one pupil. She is class president, orchestra and football team. In the capital the pram department has begun to sell prams for small dogs. The statisticians have drawn a curve that touches the floor, and have asked whether they should publish it.",
            &[
                choose("Publish it, and give fathers a year at home", "Eleven ministers have children. Three of them know the shoe size.")
                    .pay(15, 24).odds(48, Home, &[(Did("kor_ten"), 8, "evenings already belong a little to families"), (Did("kor_flats"), 12, "there is a second room"), (Did("kor_harder"), -12, "nobody has forgotten the speech")], &[People(Folk::Clerks, 9), Now(Approval, 6), For(Production, 2, 2000), Legit(5)], &[Mood(Of::Business, -8), Now(Approval, -3)]),
                choose("Invite the world to the south coast", "The next year there are fourteen pupils, and the orchestra has a tuba.")
                    .pay(5, 10).does(&[Region("southeast_asia", 4), People(Folk::Minorities, 7), Mood(Of::Farmers, 3), Mood(Of::Faith, -5)]),
                choose("Robots for the old, silence about the curve", "The robot says good morning in a very kind voice. It is somebody's granddaughter, recorded.")
                    .does(&[Plant(Good::Electronics, 1), Legit(-5), Mood(Of::Civic, -5), People(Folk::Pensioners, -4)]),
            ]).echo(&[(Did("kor_flats"), "The boy from the yellow bus lives in one of the flats. He has bought a table for two.")]),
    ]).again(20),
];
