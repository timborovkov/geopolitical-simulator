//! Stories that belong to a system of rule rather than to a country.
//!
//! Every system is told from the inside, with its own logic, its own strengths and the
//! questions it finds hardest. All of it is authored fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Elected governments -----------------------------------------------------
    chain("vote_coalition", "The Honeymoon Is Over", System(VOTE), &[], &[
        step("leak", "Minutes of a Private Dinner", "newspaper",
            "What was said at last Tuesday's dinner is on page one, in the right order and with the right swear words. Nine people were at the table. All nine have called your chief of staff to say that it was not them.",
            &[
                choose("Laugh about it in public", "Read the worst line out yourself, with feeling.")
                    .odds(56, Circle, &[(Over(G::Approval, 55), 8, "people like you at the moment")], &[Now(Approval, 3), Votes(4)], &[Now(Approval, -2), Now(LegislativeSupport, -2)]).then("rival", 300, 600),
                choose("Find the leak", "Every guest is told a different secret, and then one waits.")
                    .pay(15, 0).odds(60, Desk, &[], &[Now(LegislativeSupport, 4), Now(Administration, 1)], &[Now(LegislativeSupport, -5)]).mark("vote_hunt").then("rival", 300, 600),
                choose("Say nothing", "It will be forgotten by Friday. It is Monday.")
                    .does(&[Now(Approval, -2)]).then("rival", 300, 600),
            ]),
        step("rival", "The Loyal Friend", "user",
            "Your most popular minister has declared, for the third time this month, that there is no question of a challenge for the leadership. Nobody had asked.",
            &[
                choose("Promote them to somewhere difficult", "Health. Nobody has ever come back from Health.")
                    .does(&[Now(LegislativeSupport, 2), Votes(-3), Now(Administration, 1)]).mark("vote_promoted").then("vote", 300, 600),
                choose("Dismiss them", "By telephone. It is the only thing they will ever forgive you less for.")
                    .odds(52, Circle, &[(Did("vote_hunt"), 6, "the party knows that you find out")], &[Now(LegislativeSupport, 5), Legit(2)], &[Now(LegislativeSupport, -7), Votes(-8)]).lost("vote", 120, 300),
                choose("Agree on a handover, one day", "The date is written on a napkin, and each of you takes half of it.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, 4), Legit(-1)]).then("vote", 400, 700),
                choose("Declare that you trust them completely", "The markets fall slightly.")
                    .does(&[Now(LegislativeSupport, -2)]).then("vote", 300, 600),
            ]),
        step("vote", "Confidence", "gavel",
            "The list has enough signatures. This evening your own members will vote on whether they still want you. In the corridor people who have owed you their careers are suddenly interested in the paintings.",
            &[
                choose("Speak without notes", "Tell them what you came for, and what is still missing.")
                    .odds(58, Circle, &[(Did("vote_promoted"), 5, "the obvious successor is busy with hospital beds")], &[Now(LegislativeSupport, 9), Legit(4), Now(Approval, 2)], &[Now(LegislativeSupport, -9), Legit(-4), Now(Approval, -3)]),
                choose("Buy the doubters one by one", "A bypass, a committee, a niece at the opera.")
                    .pay(25, 6).does(&[Now(LegislativeSupport, 5), Legit(-4)]),
                choose("Let them vote, and work through the files", "They find you at your desk. It is either composure or despair.")
                    .odds(50, Home, &[], &[Now(LegislativeSupport, 5), Legit(3)], &[Now(LegislativeSupport, -7), Now(Approval, -2)]),
            ]),
    ]).again(12).driven(&[(Under(G::Approval, 48), 12), (Over(G::Office, 3), 5)]),
    chain("vote_press", "The Fourth Estate", System(VOTE), &[Over(G::Years, 1)], &[
        step("folder", "Forty Pages from an Anonymous Friend", "envelope",
            "A reporter is sitting in your anteroom with forty pages about the procurement of helicopters. She will print it on Sunday. She would like a comment. Your Defence Minister would like a holiday.",
            &[
                choose("Confirm it, and open the files", "All of them. Also the ones she does not know about.")
                    .does(&[Legit(8), Now(Approval, -3), Now(LegislativeSupport, -3), Mood(Of::Civic, 6)]).mark("vote_open").then("trial", 400, 700),
                choose("Have the publication banned", "National security. The words have been worn smooth.")
                    .odds(38, Desk, &[(Lives(Statute::FreePress), -12, "the courts protect a free press")], &[Now(Influence, 10)], &[Legit(-9), Mood(Of::Civic, -9), Now(Approval, -4)]).lost("trial", 200, 400),
                choose("Give the scoop to her rival, in a friendlier version", "The helicopters now have a sad childhood.")
                    .pay(15, 0).odds(54, Luck, &[], &[Now(Approval, 1)], &[Legit(-6), Now(Approval, -3)]).then("trial", 400, 700),
                choose("No comment", "She writes it down, word for word.")
                    .does(&[Legit(-3), Now(Approval, -1)]).then("trial", 400, 700),
            ]),
        step("trial", "A Seat in the Witness Stand", "gavel",
            "A parliamentary inquiry has invited you. The chair is lower than those of the questioners; that is on purpose. Seventeen cameras. The first question concerns a telephone call that you remember very well.",
            &[
                choose("Tell the truth", "It takes four minutes. The room had set aside three days.")
                    .odds(70, Home, &[(Did("vote_open"), 15, "you opened the files yourself")], &[Legit(9), Now(Approval, 3)], &[Now(Approval, -4), Now(LegislativeSupport, -4), Legit(3)]),
                choose("Have no recollection", "Of the call, the helicopters or, on request, the year.")
                    .does(&[Legit(-6), Now(LegislativeSupport, 1)]),
                choose("Sacrifice the Defence Minister", "He had already packed.")
                    .does(&[Now(LegislativeSupport, -4), Now(Approval, 1), Mood(Of::Security, -4)]),
            ]),
    ]).again(13),
    chain("vote_outsider", "The Third Candidate", System(VOTE), &[Over(G::Years, 3)], &[
        step("comic", "Somebody Off the Television", "megaphone",
            "A television cook has founded a party. Her programme fits on a napkin and says that you are all the same. It polls at eleven percent. Your adviser says that nobody can govern with a napkin. Eleven percent have not asked for that.",
            &[
                choose("Take over her best two points", "The one about waiting times is honestly good.")
                    .pay(5, 10).does(&[Votes(8), For(PublicMood, 2, 720)]).mark("vote_borrowed").then("debate", 300, 600),
                choose("Take her seriously and debate with her", "In her kitchen. That was a mistake by the negotiators.")
                    .odds(47, Circle, &[(Over(G::Approval, 55), 8, "you have the public on your side")], &[Votes(12), Legit(4)], &[Votes(-12)]).then("debate", 300, 600),
                choose("Ignore her", "By Christmas it is nineteen percent.")
                    .does(&[Votes(-7)]).then("debate", 300, 600),
            ]),
        step("debate", "A Seat Too Few", "scales",
            "After the regional elections nobody can govern without the cook. Your party has sworn never to work with her. It swore that on a stage, in front of cameras and under a banner four metres long.",
            &[
                choose("A minority government", "A new majority for every law, like a market stall that opens every morning.")
                    .does(&[Now(LegislativeSupport, -5), Legit(4), Now(Influence, -5)]),
                choose("Give her the Ministry of Agriculture", "She knows about food. It is more than one can say of her predecessor.")
                    .pay(15, 0).odds(56, Home, &[(Did("vote_borrowed"), 10, "your programmes overlap already")], &[Now(LegislativeSupport, 7), Mood(Of::Farmers, 7)], &[Now(LegislativeSupport, -4), Votes(-8)]),
                choose("Change the voting rules", "Quite by chance a threshold of twelve percent is proposed.")
                    .pay(20, 0).does(&[Now(LegislativeSupport, 5), Legit(-9), Mood(Of::Civic, -8)]),
            ]),
    ]).again(14).driven(&[(Under(G::Legitimacy, 50), 10), (Over(G::Unrest, 25), 6)]),
    // ---- Single-party states -----------------------------------------------------
    chain("party_congress", "The Congress", System(PARTY), &[], &[
        step("list", "The Seating Plan", "users",
            "The party congress meets in the autumn. Officially it is about the future of the nation. In fact it is about the seating plan: who sits in the first row, who behind the pillar. The plan has been redrawn fourteen times. The pillar has not moved.",
            &[
                choose("Promote by results", "Provinces that grow, factories that deliver, wells with water in them.")
                    .pay(20, 0).does(&[Now(Administration, 3), Loyal(-6), Legit(4)]).mark("party_merit").then("theses", 200, 400),
                choose("Balance the factions", "Everyone gets a chair. Nobody gets two next to each other.")
                    .pay(10, 0).does(&[Loyal(6), Now(EliteSupport, 3)]).then("theses", 200, 400),
                choose("Only people of your own", "One could now also hold the congress in your living room.")
                    .odds(56, Circle, &[], &[Loyal(9), Now(Influence, 15)], &[Loyal(-9), Now(EliteSupport, -5)]).then("theses", 200, 400),
                choose("Leave the plan as it was last time", "Two of those seated have died. They keep their places.")
                    .does(&[Heir(-4)]).then("theses", 200, 400),
            ]),
        step("theses", "One Word in the Resolution", "scroll",
            "For eleven weeks the drafting committee has been arguing over whether private business is to be tolerated, permitted or encouraged. Between the second and the third word lie, by the reckoning of the Finance Ministry, nine million jobs.",
            &[
                choose("Encouraged", "In the back rows several people take out their pens.")
                    .pay(15, 0).does(&[For(Income, 14, 2000), Mood(Of::Business, 9), Loyal(-5), Mood(Of::Labour, -3)]).mark("party_market").then("hall", 60, 120),
                choose("Permitted", "The sort of word on which everyone agrees, because everyone reads it differently.")
                    .does(&[For(Income, 6, 1600), Loyal(1)]).then("hall", 60, 120),
                choose("Tolerated, under the leadership of the party", "The veterans applaud. The nine million wait.")
                    .does(&[Loyal(6), Mood(Of::Labour, 4), Mood(Of::Business, -7)]).then("hall", 60, 120),
            ]),
        step("hall", "An Abstention", "gavel",
            "Two thousand three hundred hands go up. Then the counter sees one that does not: a woman, row thirty-one, a delegate from a mining district. She is not against it, she tells the microphone. She has only not understood it, and asks for it to be explained.",
            &[
                choose("Explain it to her", "It takes nine minutes. It is the first real speech at a congress in twenty years.")
                    .odds(66, Home, &[(Did("party_merit"), 8, "the new delegates want to hear it as well")], &[Legit(9), Now(Approval, 3), Loyal(2)], &[Loyal(-5)]),
                choose("Record: adopted unanimously", "Row thirty-one was in the shade.")
                    .does(&[Loyal(3), Legit(-3)]),
                choose("Invite her into the Central Committee", "Someone there ought to ask that question once a month.")
                    .pay(10, 0).does(&[Legit(5), Heir(5), Now(Administration, 1), Loyal(-3)]),
            ]),
    ]).again(12),
    chain("party_numbers", "The Numbers Are Excellent", System(PARTY), &[Over(G::Years, 1)], &[
        step("harvest", "One Hundred and Twelve Percent", "chart",
            "All provinces have fulfilled the plan. All of them, to the same decimal place. A young statistician has added the reports together and compared them with the freight trains. According to the trains, a third of the harvest does not exist.",
            &[
                choose("Send inspectors with scales", "Unannounced. The road signs in three districts are turned round overnight.")
                    .pay(15, 4).odds(60, Desk, &[], &[Now(Administration, 4), Legit(5), Now(FoodCapacity, 3)], &[Loyal(-6), Now(Administration, 1)]).mark("party_scales").then("flood", 500, 900),
                choose("Forgive whoever corrects his figure by the first", "On the second a remarkable amount of humility arrives by telegram.")
                    .does(&[Now(Administration, 2), Loyal(2), Legit(1)]).then("flood", 500, 900),
                choose("Congratulate the provinces", "Next year it will be a hundred and fourteen.")
                    .does(&[Loyal(5), Now(Administration, -3), Now(FoodCapacity, -2)]).then("flood", 500, 900),
            ]),
        step("flood", "The Provincial Secretary Has a Cold", "warning",
            "A chemical works has poisoned a river, and it took nine days for the news to reach the capital. On the first day it was a smell, on the fourth a rumour and on the eighth an outbreak of colds in the provincial committee. A million people have been drinking from bottles since yesterday.",
            &[
                choose("Tell the public everything", "On the evening news, before the weather. People turn up the sound.")
                    .odds(68, Home, &[(Did("party_scales"), 8, "people have seen officials held to account")], &[Legit(9), Mood(Of::Civic, 7)], &[Unrest(6), Loyal(-4)]),
                choose("Clean the river, dismiss the secretary", "In this order. He asks whether it could also be done the other way round.")
                    .pay(0, 12).does(&[Legit(4), Loyal(-3), Now(Administration, 1)]),
                choose("Ban the word river", "In the search engine of the national library there is now a gap between rivet and road.")
                    .does(&[Loyal(3), Legit(-7), Mood(Of::Civic, -9), Mood(Of::Professionals, -5)]),
            ]),
    ]).again(12).driven(&[(Under(G::Administration, 72), 8)]),
    // ---- Monarchies --------------------------------------------------------------
    chain("crown_brothers", "A Matter of the Family", System(CROWN), &[], &[
        step("tent", "Brothers in the Tent", "crown",
            "Once a year the ruler receives the family in a tent in the desert. There are no minutes. There is lamb, a falcon and, under every polite sentence, a question: who comes after you? This year one brother has brought his grown-up sons. All six of them.",
            &[
                choose("Settle the succession by council", "The elders vote, by secret ballot, for the first time since the wells were dug.")
                    .pay(25, 0).does(&[Heir(28), Legit(5), Loyal(-4)]).mark("crown_council").then("wedding", 600, 1000),
                choose("Name your son", "The falcon looks away.")
                    .odds(50, Circle, &[], &[Heir(30), Loyal(3)], &[Loyal(-12), Heir(10)]).mark("crown_son").then("wedding", 600, 1000),
                choose("Praise the lamb", "It has been the answer of three generations.")
                    .does(&[Loyal(2), Heir(-8)]).then("wedding", 600, 1000),
            ]),
        step("wedding", "The Wedding of the Decade", "heart",
            "Two branches of the family that have not spoken since a dispute over a horse in 1964 want to marry. Three thousand guests, one gold-plated dinner service and a young couple who seem, inconveniently, to be really in love.",
            &[
                choose("Celebrate it with the whole city", "Tables in the streets, and nobody is turned away.")
                    .pay(5, 10).does(&[Loyal(8), Now(Approval, 3), Legit(3)]).then("cousin", 600, 1000),
                choose("Quietly, and give the money to a hospital", "The bride suggested it. She will go far.")
                    .does(&[Loyal(2), Legit(5), Now(Approval, 1)]).then("cousin", 600, 1000),
                choose("Attach conditions", "The oases to one side, the horses to the other. The horse of 1964 gets a paragraph.")
                    .pay(10, 0).odds(55, Circle, &[(Did("crown_council"), 10, "the order of succession is no longer in dispute")], &[Loyal(11), Heir(6)], &[Loyal(-8)]).then("cousin", 600, 1000),
            ]),
        step("cousin", "The Prince Who Reads", "book",
            "A cousin in Oxford has written a pamphlet: the monarchy could last forever, provided it were willing to be a little less one. He is polite, well read and quoted in every coffee house. The interior minister asks what is to be done about the coffee houses.",
            &[
                choose("Call him home and give him a ministry", "Let him find out how long a sentence takes to become a road.")
                    .pay(15, 0).odds(58, Desk, &[(Did("crown_son"), -6, "he does not get on with the heir")], &[Now(Administration, 3), Legit(6), Mood(Of::Civic, 7)], &[Loyal(-6)]),
                choose("Open an advisory council, partly elected", "It may ask questions. Answers are at your discretion.")
                    .pay(20, 0).does(&[Legit(8), Mood(Of::Civic, 8), Loyal(-7)]),
                choose("Let him write", "Oxford is wet, far away and full of cousins.")
                    .does(&[Mood(Of::Civic, 1), Loyal(1)]),
            ]),
    ]).again(12),
    chain("crown_audience", "The Open Door", System(CROWN), &[Over(G::Years, 2)], &[
        step("well", "A Petition About a Well", "scroll",
            "Every Tuesday anyone may come before the ruler and make a request. That is old, simple and nobody abroad understands it. Today a herdsman stands there. He has walked for eleven days. His well belongs to a prince now. He knows which one. The prince is standing behind you.",
            &[
                choose("Give him back the well, now, in front of everybody", "The prince learns something. So do the others.")
                    .does(&[Legit(9), Loyal(-6), People(Folk::Farmers, 7)]).mark("crown_well").then("court", 500, 900),
                choose("Dig him a new one", "Deeper, better, and paid for by you.")
                    .pay(0, 3).does(&[Legit(3), Now(Approval, 1)]).then("court", 500, 900),
                choose("Have the matter examined", "He nods. He will wait. He has brought dates for the purpose.")
                    .does(&[Legit(-3), Loyal(3)]).then("court", 500, 900),
            ]),
        step("court", "The Queue Reaches the Gate", "gavel",
            "Word of the well has got around. On Tuesdays the queue now reaches the city gate, and the grand chamberlain has calculated that at this rate you will have heard everyone in forty-one years. He suggests, in a very low voice, judges.",
            &[
                choose("Independent courts, with written laws", "For herdsmen and princes, on the same paper.")
                    .pay(25, 6).odds(56, Desk, &[(Did("crown_well"), 10, "everybody has seen that you mean it")], &[Legit(11), Mood(Of::Business, 8), Now(Administration, 3), Loyal(-5)], &[Loyal(-8), Legit(2)]),
                choose("Two Tuesdays a week", "You will get to know the country very well. You will hardly get to know your grandchildren.")
                    .does(&[Legit(4), Now(Influence, -10), Now(Approval, 2)]),
                choose("Let the chamberlain choose who comes in", "The queue becomes shorter. His house becomes larger.")
                    .does(&[Loyal(5), Legit(-6), Now(Administration, -1)]),
            ]),
    ]).again(12),
    // ---- Theocracies -------------------------------------------------------------
    chain("clergy_scholars", "The Scholars Disagree", System(CLERGY), &[], &[
        step("letter", "A Letter from the Seminary", "book",
            "The oldest scholar in the holy city has written to you. He has taught half of those who govern today. In eleven careful pages he asks whether a faith that administers the price of onions does not in the end get blamed for the onions.",
            &[
                choose("Go to him, and listen", "On foot from the gate. He serves tea and contradicts you for three hours.")
                    .pay(10, 0).does(&[Mood(Of::Faith, 9), Legit(7), Loyal(-4)]).mark("clergy_heard").then("exam", 500, 900),
                choose("Reply publicly, with quotations", "The seminaries have not had such an interesting week for decades.")
                    .odds(52, Home, &[], &[Legit(5), Mood(Of::Faith, 5), Loyal(3)], &[Mood(Of::Faith, -7), Legit(-3)]).then("exam", 500, 900),
                choose("Ask him to rest", "He is given guards for his protection. They ask him for advice at the door.")
                    .does(&[Loyal(6), Mood(Of::Faith, -9), Legit(-6)]).then("exam", 500, 900),
            ]),
        step("exam", "Who May Stand for Election?", "scales",
            "The council that examines candidates has rejected eight hundred of them, among them a former minister, a poet and a gentleman who had already been dead for a year. The reason in all cases was insufficient commitment. In the case of the dead man this cannot be ruled out.",
            &[
                choose("Admit all who are not under sentence", "The ballot paper now has nine pages. People take it home to read.")
                    .pay(20, 0).does(&[Legit(10), Mood(Of::Civic, 10), Loyal(-8), People(Folk::Students, 6)]).mark("clergy_ballot").then("friday", 600, 1000),
                choose("Restore the well-known ones", "Fifty names. The poet declines, in verse.")
                    .pay(10, 0).does(&[Legit(4), Loyal(-2), Mood(Of::Civic, 2)]).then("friday", 600, 1000),
                choose("Trust the council", "Its judgement is beyond question. Its card index is not.")
                    .does(&[Loyal(6), Legit(-6), Mood(Of::Civic, -7)]).then("friday", 600, 1000),
            ]),
        step("friday", "Empty Rows on Friday", "house",
            "A preacher in the provinces has written the truth in his report: fewer people come to prayers, and those who come are old. The young ones, he writes, do not doubt God. They doubt the parking regulations, and that both are issued by the same office.",
            &[
                choose("Separate the pulpit from the office", "Whoever preaches does not administer. The parking regulations become secular.")
                    .pay(25, 0).odds(54, Home, &[(Did("clergy_heard"), 12, "the oldest scholar supports it from his sickbed")], &[Mood(Of::Faith, 9), Legit(9), Mood(Of::Civic, 7), Loyal(-4)], &[Loyal(-9)]),
                choose("Send the clergy to flood zones and night shelters", "Rolled-up sleeves are the older sermon.")
                    .pay(0, 7).does(&[Mood(Of::Faith, 8), People(Folk::Precarious, 7), Legit(3)]),
                choose("Make attendance part of the civil service test", "The rows are full. The eyes in them are elsewhere.")
                    .does(&[Loyal(5), People(Folk::Believers, -5), Mood(Of::Civic, -7)]),
            ]).echo(&[(Did("clergy_ballot"), "Since the open election people at least come to argue on the steps afterwards, he adds. It is the best-attended part.")]),
    ]).again(12),
    chain("clergy_alms", "The Poor-Box", System(CLERGY), &[Over(G::Years, 2)], &[
        step("box", "Who Counts the Coins?", "coins",
            "The faithful give generously: for orphans, for the sick, for a roof over the shrine. A deputy has asked how much it is. Nobody knew. Then someone found out, and now everybody would prefer to go back to nobody knowing.",
            &[
                choose("Publish the accounts of the shrines", "Column by column, orphan by orphan.")
                    .pay(15, 0).does(&[Legit(8), Mood(Of::Civic, 6), Loyal(-7), People(Folk::Believers, 5)]).mark("clergy_books").then("doctor", 500, 900),
                choose("Appoint a pious accountant", "He prays, counts and prays again, more urgently.")
                    .odds(57, Desk, &[], &[Now(Cash, 12), Legit(3)], &[Loyal(-4), Legit(-2)]).won("doctor", 500, 900).lost("doctor", 300, 500),
                choose("God knows how much it is", "That is beyond doubt, and is noted in the minutes.")
                    .does(&[Loyal(5), Legit(-5)]).then("doctor", 500, 900),
            ]),
        step("doctor", "A Question for the Jurists", "medic",
            "A young doctor wants to transplant a kidney from a dead man into a living girl. It has never been done here. She does not ask whether it is possible. She asks whether it is permitted, and by tomorrow evening.",
            &[
                choose("Decide for the girl", "Whoever saves a life. The rest of the sentence is well known.")
                    .does(&[Mood(Of::Professionals, 9), Legit(6), Science(50), Mood(Of::Faith, -2)]),
                choose("Convene the jurists overnight", "Seven beards, four schools of thought, one clock.")
                    .pay(10, 0).odds(66, Home, &[(Did("clergy_books"), 6, "people trust the council's motives")], &[Mood(Of::Faith, 7), Mood(Of::Professionals, 7), Science(50), Now(Prestige, 4)], &[Mood(Of::Professionals, -6)]),
                choose("It needs further study", "The girl has a name. The doctor says it before she leaves.")
                    .does(&[Mood(Of::Professionals, -8), Legit(-4), Mood(Of::Faith, 1)]),
            ]),
    ]).again(12),
    // ---- Military governments ----------------------------------------------------
    chain("junta_barracks", "The Officers' Mess", System(JUNTA), &[], &[
        step("pay", "The Captains Are Not Eating", "medal",
            "The generals' mess serves lobster. In the captains' mess, two streets away, thirty officers have left their plates untouched since Monday and have said nothing whatever about it. Your head of intelligence says that thirty silent captains are the oldest warning in the profession.",
            &[
                choose("Eat with the captains", "Rice, lentils and three hours of frankness.")
                    .pay(5, 0).odds(64, Circle, &[], &[Loyal(10), Mood(Of::Security, 5)], &[Loyal(-6)]).mark("junta_ate").then("map", 400, 700),
                choose("Raise pay, close the lobster", "The generals learn about lentils.")
                    .pay(0, 14).does(&[Loyal(5), Mood(Of::Security, 7)]).then("map", 400, 700),
                choose("Post the thirty to thirty garrisons", "Each of them alone. Each of them with a story to tell.")
                    .does(&[Loyal(2), Now(Readiness, -4), Mood(Of::Security, -5)]).then("map", 400, 700),
            ]),
        step("map", "A Colonel Runs a Province", "map",
            "Since the takeover colonels have been governing provinces, schools and a shipping line. One of them does it well. His hospitals have medicines, his accounts add up and he has taken to wearing a cardigan. The other colonels find the cardigan provocative.",
            &[
                choose("Put him in charge of all the provinces", "He asks for eleven accountants and no tanks.")
                    .pay(15, 0).does(&[Now(Administration, 5), Loyal(-6), Legit(5)]).mark("junta_cardigan").then("cadet", 500, 900),
                choose("Replace the colonels by civil servants", "The shipping line reaches a harbour for the first time in months.")
                    .pay(20, 0).odds(55, Desk, &[], &[Now(Administration, 6), Legit(6), Mood(Of::CivilService, 8)], &[Loyal(-9)]).then("cadet", 500, 900),
                choose("Order him back into uniform", "The medicines take off theirs.")
                    .does(&[Loyal(5), Now(Administration, -2), Legit(-3)]).then("cadet", 500, 900),
            ]),
        step("cadet", "The Cadet's Question", "graduation",
            "At the academy a cadet asks the visitor from the capital: what are we taught to defend, when we govern what we defend? The commandant has turned to stone. The question is not in the syllabus. The visitor is you.",
            &[
                choose("Answer that you are asking yourself the same", "Two hundred cadets will tell their mothers this evening.")
                    .odds(60, Home, &[(Did("junta_ate"), 8, "the young officers trust you")], &[Legit(9), Mood(Of::Civic, 6), Heir(8)], &[Loyal(-7)]),
                choose("Set a year for the return to barracks", "You say it aloud. There is no way of unsaying it.")
                    .pay(20, 0).does(&[Legit(12), With("all", 2), Loyal(-11), Mood(Of::Civic, 10)]),
                choose("The nation, cadet", "Correct, brief and an evasion. He makes a note of all three.")
                    .does(&[Loyal(3), Mood(Of::Security, 2)]),
            ]).echo(&[(Did("junta_cardigan"), "Three cadets in the back row, you notice, are wearing cardigans.")]),
    ]).again(12),
    chain("junta_emergency", "Temporary Measures", System(JUNTA), &[Over(G::Years, 1)], &[
        step("curfew", "The Baker Wants to Bake", "clock",
            "The curfew was introduced for a fortnight. That was years ago. The baker is not allowed on the street before six, so there is no bread before nine, so nobody is at work before ten. He has drawn it as a diagram, with a loaf at the end.",
            &[
                choose("Lift the curfew", "On the first night people simply walk about, with no aim.")
                    .does(&[Legit(7), Now(Approval, 4), Mood(Of::Security, -7), For(Income, 7, 1500), Unrest(2)]).mark("junta_night").then("court", 500, 900),
                choose("Passes for bakers, nurses and drivers", "By the end of the month half the city are bakers.")
                    .does(&[Now(Approval, 1), For(Income, 3, 1200), Now(Administration, -1)]).then("court", 500, 900),
                choose("Security has its price", "The price is on the diagram, beside the loaf.")
                    .does(&[Mood(Of::Security, 5), Now(Approval, -2), Loyal(3)]).then("court", 500, 900),
            ]),
        step("court", "The Judge with the Suitcase", "gavel",
            "A judge has ruled that a man must be released from military custody because the law says so. It is an unusual argument. She has come to the ministry with the ruling in one hand, and in the other a small suitcase, just in case.",
            &[
                choose("Release the man", "And see to it that she is driven home. With the suitcase.")
                    .odds(70, Circle, &[(Did("junta_night"), 5, "nothing terrible has come of the open nights")], &[Legit(10), Mood(Of::Civic, 9), Mood(Of::Professionals, 6)], &[Loyal(-8), Legit(4)]),
                choose("Appeal, by the book", "To a higher court that has not met for six years. It is looking for its keys.")
                    .does(&[Legit(2), Loyal(1)]),
                choose("She will need the suitcase", "She nods as if she had won something.")
                    .does(&[Loyal(6), Legit(-9), Mood(Of::Civic, -10), Mood(Of::Professionals, -8), Infamy(3)]),
            ]),
    ]).again(12),
    // ---- Personal rule -----------------------------------------------------------
    chain("person_mirror", "The Hall of Mirrors", System(PERSON), &[], &[
        step("report", "Nobody Brings Bad News", "eye",
            "All the reports you receive are good. They have been good for years. This morning a paper was lying between them, unsigned, probably by mistake: the bridge in the north has been closed since spring. You opened it in the autumn. On that occasion you remarked how quiet the traffic was.",
            &[
                choose("Reward the author, whoever it is", "On the second day seventeen people come forward. One of them has the right handwriting.")
                    .pay(5, 0).does(&[Now(Administration, 4), Legit(3), Loyal(-3)]).mark("person_truth").then("statue", 400, 800),
                choose("Drive there unannounced", "The guard at the barrier does not recognise you, and explains everything.")
                    .odds(62, Luck, &[], &[Now(Administration, 3), Now(Approval, 3), Legit(4)], &[Loyal(-6)]).mark("person_truth").then("statue", 400, 800),
                choose("Find out who left it there", "The next day the reports are better than ever.")
                    .does(&[Loyal(6), Now(Administration, -3)]).then("statue", 400, 800),
            ]),
        step("statue", "Bronze for the Birthday", "trophy",
            "The birthday committee is planning a statue. Its arm would be longer than a bus. The sculptor, an honest craftsman, asks quietly whether you would prefer a likeness or the design. The bronze would otherwise go to eleven water pumps.",
            &[
                choose("Build the pumps", "On the smallest one there is a brass plate. It says: instead.")
                    .does(&[Now(FoodCapacity, 5), Legit(6), People(Folk::Farmers, 6), Loyal(-3)]).then("chair", 500, 900),
                choose("Build the statue", "It turns out splendidly. It looks at the place where the pumps would have been.")
                    .pay(0, 14).does(&[Loyal(8), Now(Prestige, 1), Legit(-3)]).then("chair", 500, 900),
                choose("A song contest instead", "There are four thousand entries and one rhyme.")
                    .does(&[Loyal(2), Now(Approval, 1)]).then("chair", 500, 900),
            ]),
        step("chair", "The Second Chair", "crown",
            "In the conference room there stands one chair with a high back and eleven with low ones. The protocol officer has put in a twelfth, half high. He says that it is for the event that there should ever be one. He has gone rather pale. Everyone looks at the half-high chair.",
            &[
                choose("Say whose it is", "The pen of the secretary stops. Then it begins to write very fast.")
                    .pay(20, 0).odds(54, Circle, &[(Did("person_truth"), 8, "you know now what people really think")], &[Heir(32), Loyal(3), Legit(4)], &[Heir(15), Loyal(-12)]),
                choose("Say that a council will decide", "Eleven low chairs become a little higher.")
                    .pay(10, 0).does(&[Heir(15), Loyal(-4), Now(EliteSupport, 5)]),
                choose("Have it taken away", "Four men are needed. It is not a heavy chair.")
                    .does(&[Loyal(3), Heir(-10)]),
            ]),
    ]).again(12),
    chain("person_court", "The Court", System(PERSON), &[Over(G::Years, 2)], &[
        step("birthday", "The Brother-in-Law's Bank", "vault",
            "Your brother-in-law has founded a bank. It has a marble hall, no customers and all the import licences for sugar. The price of sugar has doubled. The people make jokes about it. The interior minister has brought the eleven best, and does not know where to look.",
            &[
                choose("Close the bank", "The next family dinner takes place without dessert.")
                    .pay(15, 0).does(&[Legit(9), Now(Approval, 3), Loyal(-9), For(Income, 8, 1500)]).mark("person_strict").then("guard", 500, 900),
                choose("Make him return half", "He weeps, pays and opens an insurance company.")
                    .does(&[Now(Cash, 15), Loyal(-3), Legit(1)]).then("guard", 500, 900),
                choose("Laugh at the third joke", "The minister exhales. Sugar becomes dearer.")
                    .does(&[Loyal(6), Legit(-5), For(Income, -6, 1200)]).then("guard", 500, 900),
            ]),
        step("guard", "Two Guards Watch Each Other", "shield",
            "There is the army. There is the guard that protects you from the army. And since last year there is a directorate that keeps an eye on the guard. Last night the guard and the directorate arrested one another, at the same moment, in the same lift.",
            &[
                choose("One force, one law, one commander", "It is simple, cheap and takes away your night's sleep for a month.")
                    .pay(20, 0).odds(50, Circle, &[(Did("person_strict"), 8, "nobody thinks himself untouchable any longer")], &[Now(Readiness, 8), Now(Administration, 3), Legit(4)], &[Loyal(-13)]),
                choose("Keep them apart, on different floors", "And have the lift repaired.")
                    .pay(5, 5).does(&[Loyal(6), Now(Readiness, -2)]),
                choose("Found a fourth service", "It keeps an eye on the lift.")
                    .does(&[Loyal(4), Now(Administration, -2), Mood(Of::Security, -3)]),
            ]),
    ]).again(12),
    // ---- Every closed system ------------------------------------------------------
    chain("closed_joke", "The Man Who Told a Joke", System(CLOSED), &[], &[
        step("stage", "Eleven Seconds of Laughter", "megaphone",
            "A comedian on state television has read out the weather forecast in the tone of a victory bulletin. Rain, he said, had been defeated in all districts. The studio audience laughed for eleven seconds before it noticed. The head of broadcasting has sent you the recording and his resignation.",
            &[
                choose("Give him a weekly programme", "He asks for it in writing. Then he asks whether the writing is a joke.")
                    .pay(10, 0).does(&[Legit(6), Now(Approval, 3), Mood(Of::Civic, 6), Loyal(-5)]).mark("closed_laughter").then("copy", 400, 800),
                choose("Accept neither the resignation nor the recording", "Nothing happened. Eleven seconds are missing from the archive.")
                    .does(&[Loyal(1), Legit(-1)]).then("copy", 400, 800),
                choose("Move him to the weather service", "He reads the forecast now. People listen to it with great attention.")
                    .does(&[Loyal(4), Mood(Of::Civic, -6), Now(Approval, -1)]).then("copy", 400, 800),
            ]),
        step("copy", "Carbon Paper", "newspaper",
            "Somebody is copying out a little newspaper. Four pages, blue ink, passed from hand to hand and always folded the same way. It contains no slogans. It contains prices, bus times and the names of the streets without water. Your own ministry of supply has started to use it.",
            &[
                choose("Let it be printed properly", "The first legal issue apologises for the quality of the paper.")
                    .pay(15, 0).odds(60, Home, &[(Did("closed_laughter"), 10, "people have learned that a joke is not a crime")], &[Legit(8), Mood(Of::Civic, 9), Now(Administration, 2)], &[Unrest(5), Loyal(-6)]).mark("closed_paper").then("square", 500, 900),
                choose("Repair the streets it names", "The next issue thanks nobody and lists eleven more.")
                    .pay(0, 9).does(&[Now(Approval, 3), Legit(3), Loyal(-1)]).then("square", 500, 900),
                choose("Register every typewriter", "It is a large country. The forms are filled in by typewriter.")
                    .does(&[Loyal(5), Now(Administration, -3), Mood(Of::Civic, -8)]).then("square", 500, 900),
            ]),
        step("square", "They Are Only Standing There", "people",
            "Every evening at seven some two hundred people stand in the main square and do nothing. They hold no banners and answer every question politely. The chief of police has read the entire penal code. Standing, he reports, is mentioned once, in connection with horses.",
            &[
                choose("Go down and stand with them", "It is cold. Somebody lends you a scarf, and then they begin to talk after all.")
                    .odds(58, Home, &[(Did("closed_paper"), 10, "they have read that you can listen")], &[Legit(11), Now(Approval, 4), Unrest(-5)], &[Loyal(-8), Unrest(4)]),
                choose("Put up benches", "Forty of them, with backs. The movement splits over whether to sit.")
                    .pay(5, 2).does(&[Unrest(-3), Legit(2), Mood(Of::Security, -3)]),
                choose("Extend the paragraph about the horses", "The square is empty. From behind the curtains it is being looked at.")
                    .does(&[Loyal(6), Unrest(-4), Legit(-8), Mood(Of::Civic, -8), Infamy(2)]),
            ]),
    ]).again(12),
    chain("closed_list", "The List", System(CLOSED), &[Over(G::Years, 4)], &[
        step("mothers", "Thursday at the Ministry", "scroll",
            "Every Thursday nineteen women come to the Ministry of Justice and ask for their sons by name. The porter has kept a list for years, on his own account, because he thought that somebody ought to. It has reached you by mistake. It is written very neatly and it does not agree with the official one.",
            &[
                choose("Compare the two lists, name by name", "It takes a month. Four of the men have been in the wrong prison under the wrong name.")
                    .pay(15, 0).does(&[Legit(8), Now(Administration, 2), Loyal(-6), Mood(Of::Professionals, 5)]).mark("closed_names").then("amnesty", 500, 900),
                choose("Let the women visit", "On Thursdays, for an hour. They bring soup for people they have never met.")
                    .does(&[Legit(3), Mood(Of::Faith, 4), Loyal(-2)]).then("amnesty", 500, 900),
                choose("Give the porter another door", "He takes his pencil with him. On Thursday they ask for him as well.")
                    .does(&[Loyal(4), Legit(-6), Mood(Of::Civic, -5)]).then("amnesty", 500, 900),
            ]),
        step("amnesty", "A Holiday Is Coming", "heart",
            "For the national holiday an amnesty is customary: pickpockets, drunk drivers, a forger with good manners. This year the draft contains eighty names of a different kind. The security service has marked them in red. Three embassies have asked, quite by chance, how the preparations are going.",
            &[
                choose("Release all eighty", "They come out blinking. One of them turns back because he has forgotten his chess set.")
                    .pay(20, 0).does(&[Legit(9), Now(Prestige, 4), With("all", 2), Loyal(-9), Mood(Of::Civic, 10)]).mark("closed_released").then("teacher", 600, 1000),
                choose("Release those whom nobody would follow", "The service prepares an opinion on who that is. Two of them are offended.")
                    .does(&[Legit(3), Loyal(-2), With("all", 1)]).then("teacher", 600, 1000),
                choose("The forger and the drivers, as always", "The forger sends a card of thanks. The signature is yours.")
                    .does(&[Loyal(5), Legit(-4), Now(Prestige, -2)]).then("teacher", 600, 1000),
            ]),
        step("teacher", "The Chapter That Is Missing", "book",
            "In the new history textbook the years run from the great harvest straight to the great dam. A girl of twelve has asked her teacher what happened in between, since her grandfather was in it. The teacher has asked the headmaster, and he the ministry. The question has been climbing for six weeks and has now arrived.",
            &[
                choose("Print the chapter", "Fourteen pages. Many families read it aloud, and then for a while nobody says anything.")
                    .pay(20, 3).odds(56, Home, &[(Did("closed_names"), 8, "the lists have already been compared"), (Did("closed_released"), 6, "those concerned can tell it themselves")], &[Legit(12), Mood(Of::Civic, 8), Mood(Of::Professionals, 7)], &[Loyal(-10), Unrest(4)]),
                choose("Open the archive to scholars", "By appointment, in gloves. There is a waiting list before there is a door sign.")
                    .pay(10, 0).does(&[Legit(5), Science(30), Loyal(-3), Mood(Of::Professionals, 5)]),
                choose("Answer that it was raining", "She writes it down. She underlines it twice.")
                    .does(&[Loyal(4), Legit(-6), Mood(Of::Professionals, -5)]),
            ]).echo(&[(Did("closed_released"), "The grandfather, it turns out, is one of the eighty. He plays chess.")]),
    ]).again(12),
];
