//! Egypt.
//!
//! Background around 1 January 2000: the president had just begun a fourth term and had
//! named no deputy; an emergency law was in force since 1981; a court was about to rule on
//! who counts the votes; the pound was tied to the dollar and dollars were short; one
//! river feeds nearly everyone; and in the south church and mosque often share a square.
//! The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("egy_box", "The Judge and the Ballot Box", Nation("EGY"), &[], &[
        step("ruling", "One Judge per Box", "gavel",
            "The highest court has read the constitution again and found a sentence: a judge must watch over the vote. There are far more ballot boxes than judges. The interior minister suggests a wide reading of the word watch. A judge in Tanta has bought a folding chair and a lamp.",
            &[
                choose("Vote in stages, with a judge at each box", "It takes a month. The lamp in Tanta burns until four in the morning.")
                    .pay(12, 4).does(&[Legit(7), Now(LegislativeSupport, -6), Mood(Of::Civic, 7), Mood(Of::Security, -5), With("USA", 3)]).mark("egy_chair").then("count", 200, 420),
                choose("Judges in the city, clerks in the villages", "The villages vote with admirable unity.")
                    .does(&[Legit(-2), Mood(Of::CivilService, 4), Mood(Of::Civic, -3)]).then("count", 200, 420),
                choose("Read the sentence more slowly", "The court is thanked for its contribution. The lamp is confiscated.")
                    .does(&[Now(LegislativeSupport, 5), Legit(-7), Mood(Of::Civic, -7), Mood(Of::Security, 5)]).mark("egy_lamp").then("count", 200, 420),
            ]),
        step("count", "The Ruling Party Loses to Itself", "chart",
            "In half the districts the party's official candidate has been beaten by a man who was in the party until last month. He would like to come back now. There are a great many of him. They stand in the corridor of the headquarters, with flowers and their constituents' petitions.",
            &[
                choose("Take them all back", "The flowers are put in one large vase. Nobody asks what the voters meant.")
                    .does(&[Now(LegislativeSupport, 7), Legit(-4), Mood(Of::Business, 4)]).then("queue", 700, 1200),
                choose("Let them form a bench of their own", "They sit on the left, on the right and in the way.")
                    .pay(8, 0).odds(54, Home, &[(Did("egy_chair"), 11, "people believe the count")], &[Legit(7), Mood(Of::Civic, 6), Now(Prestige, 3)], &[Now(LegislativeSupport, -7), Mood(Of::CivilService, -4)]).mark("egy_bench").then("queue", 700, 1200),
                choose("Ask why the people voted that way", "The report is honest, short and marked secret.")
                    .pay(3, 0).does(&[Now(Administration, 2), Mood(Of::CivilService, -4), Mood(Of::Farmers, 3)]).then("queue", 700, 1200),
            ]),
        step("queue", "The Ladder at the Back Window", "eye",
            "At a polling station in the Delta the police have closed the street, so the voters have brought a ladder. An old woman climbs through the back window with her card between her teeth. The picture goes round the world. She says she has nothing against anybody. She only wanted to vote.",
            &[
                choose("Send the police home and invite her to tea", "She brings the ladder, in case.")
                    .pay(10, 0).odds(57, Circle, &[(Did("egy_bench"), 8, "the assembly has got used to strangers"), (Did("egy_lamp"), -8, "nobody has forgotten the lamp")], &[Legit(8), Unrest(-7), Mood(Of::Civic, 6)], &[Mood(Of::Security, -9), Now(EliteSupport, -5)]),
                choose("Buy the station a proper door", "It is wide, green and opens outwards.")
                    .pay(0, 3).does(&[Legit(1), Mood(Of::Farmers, 2)]),
                choose("Forbid ladders within a hundred metres", "The decree lists eleven kinds of ladder.")
                    .does(&[Mood(Of::Security, 5), Unrest(5), Legit(-5), Now(Prestige, -4)]),
            ]),
    ]),
    chain("egy_heir", "The Empty Office Next Door", Nation("EGY"), &[Over(G::Years, 1)], &[
        step("office", "The Nameplate Without a Name", "crown",
            "Next to the largest office in the palace is another, dusted every morning and used by nobody. The constitution provides for a deputy. For nineteen years the answer has been that the right person has not been found. Last week a visitor from abroad asked, and three men in the room stood a little straighter.",
            &[
                choose("Name an old general", "He already has the shoes for marble floors.")
                    .only(CLOSED).pay(5, 0).does(&[Heir(24), Loyal(6), Mood(Of::Security, 7), Mood(Of::Business, -5)]).mark("egy_general").then("committee", 700, 1200),
                choose("Name a young man with a familiar face", "He speaks excellent English and calls everybody by their first name. The generals have none.")
                    .only(CLOSED).pay(5, 0).does(&[Heir(18), Mood(Of::Business, 8), Mood(Of::Security, -8), Legit(-4)]).mark("egy_face").then("committee", 700, 1200),
                choose("Write clear rules on who follows whom", "One page. The last paragraph is about photographs.")
                    .only(VOTE).pay(8, 0).does(&[Legit(5), Now(Administration, 2), Mood(Of::Security, -4)]).then("committee", 700, 1200),
                choose("Keep dusting", "The cleaner is the best informed person in the building.")
                    .does(&[Legit(-2), Mood(Of::CivilService, 2)]).then("committee", 700, 1200),
            ]),
        step("committee", "The Committee for Everything", "briefcase",
            "A new committee has been set up in the party. Its members are forty, tanned and own steelworks. They have a plan for water, a plan for schools and a plan for the party, each with coloured arrows. The old ministers have seen many plans and note that none of the arrows points at them.",
            &[
                choose("Give the committee three ministries", "Growth goes up. So does the wall around the new suburb.")
                    .does(&[For(Income, 12, 1500), Mood(Of::Business, 8), People(Folk::Workers, -8), Mood(Of::Security, -4)]).mark("egy_arrows").then("empty", 1000, 1700),
                choose("Give it a building far from the river", "It has air conditioning, a canteen and no telephone.")
                    .does(&[Mood(Of::CivilService, 5), Mood(Of::Business, -5), Now(Administration, -1)]).then("empty", 1000, 1700),
                choose("Let it publish what the state owns", "The list is four hundred pages long. The generals have marked page ninety.")
                    .pay(10, 0).odds(46, Desk, &[(Did("egy_general"), 8, "the general has agreed to page ninety")], &[Legit(7), For(Income, 10, 1200), Mood(Of::Civic, 5)], &[Mood(Of::Security, -8), Now(EliteSupport, -6)]).then("empty", 1000, 1700),
            ]),
        step("empty", "Three Weeks in a Hospital Abroad", "hourglass",
            "The head of state has flown to a clinic in the Alps, for a small matter. The newspapers print a picture of him with a newspaper. The date cannot be read. In Cairo the stock exchange, the barracks and the fruit market all ask the same question, and the fruit market asks it loudest.",
            &[
                choose("Show him live, with today's paper", "He is pale, amused and asks about the football.")
                    .odds(63, Luck, &[(Over(G::Legitimacy, 50), 8, "people are inclined to believe it")], &[Legit(6), Unrest(-5), Now(Approval, 4)], &[Legit(-6), Now(Cash, -10)]),
                choose("Name a deputy tonight", "The nameplate has been ready for years. Only the screws were missing.")
                    .only(CLOSED).pay(12, 0).does(&[Heir(30), Loyal(-5), Legit(5), Now(EliteSupport, -4)]),
                choose("Forbid the question", "The fruit market now asks it in the price of melons.")
                    .does(&[Legit(-6), Unrest(5), Mood(Of::Security, 5)]),
            ]).echo(&[(Did("egy_face"), "The young man with the familiar face has cancelled three meetings."), (Did("egy_arrows"), "The committee has added an arrow. Nobody will say where it points.")]),
    ]),
    chain("egy_pound", "The Price of a Dollar", Nation("EGY"), &[], &[
        step("medicine", "The Chemist's Empty Drawer", "coins",
            "A chemist in Asyut can sell everything except what comes from abroad. For that she needs dollars, the bank has a list, and she is number four thousand on it. Outside the bank a man with a bag has no list at all. She asks which of the two is the official one.",
            &[
                choose("Let the pound fall, once and properly", "It falls in one night. In the morning every shop has a man with a pencil.")
                    .pay(10, 0).does(&[For(Income, 14, 1600), Now(Approval, -6), People(Folk::Workers, -6), Mood(Of::Business, 5)]).mark("egy_fall").then("oven", 500, 900),
                choose("Let it fall a little each month", "Everybody knows by how much. The man with the bag knows a day earlier.")
                    .does(&[For(Income, 4, 1200), Mood(Of::Business, -4), Now(Approval, -1)]).then("oven", 500, 900),
                choose("Defend it, down to the last dollar", "The anthem is played before the rate is read out.")
                    .does(&[Now(Approval, 4), Now(Cash, -22), Mood(Of::Business, -5), Now(Prestige, 2)]).mark("egy_anthem").then("oven", 500, 900),
            ]),
        step("oven", "The Loaf Has Shrunk", "grains",
            "Nobody has raised the price of bread. Nobody would dare. But a schoolteacher in Shubra has put this week's loaf on last year's, and one can see last year's all the way round. She has brought both to the ministry, on a tray, with a clean cloth.",
            &[
                choose("Weigh every loaf", "Six thousand inspectors with six thousand scales. The bakers offer them breakfast.")
                    .pay(5, 5).odds(52, Desk, &[(Over(G::Administration, 45), 8, "the inspectors have already eaten")], &[Unrest(-7), Legit(5), Mood(Of::Labour, 5)], &[Now(Cash, -8), Legit(-3)]).then("remit", 600, 1100),
                choose("Pay the baker more and say nothing", "The loaf grows back overnight. So does the bill.")
                    .pay(0, 16).does(&[Unrest(-8), People(Folk::Precarious, 7), For(Income, -5, 900)]).mark("egy_cloth").then("remit", 600, 1100),
                choose("Explain the world price of wheat", "The minister explains it for an hour. The teacher marks his paper.")
                    .does(&[Unrest(5), Now(Approval, -4), Mood(Of::Professionals, 3)]).then("remit", 600, 1100),
            ]),
        step("remit", "The Uncle in Kuwait", "envelope",
            "Every family has an uncle in the Gulf. He sends money each month with a friend of a friend, never through the bank. Added together the uncles earn more than the canal. A clerk has worked this out on the back of a ration form and would like to know whom to tell.",
            &[
                choose("Offer the uncles a decent bank account", "The form has one page. The clerk designed it and is promoted.")
                    .pay(8, 4).odds(58, Desk, &[(Did("egy_fall"), 12, "the bank's rate is now the real one"), (Did("egy_anthem"), -10, "the bank's rate is still a matter of honour")], &[For(Income, 14, 1800), Now(Cash, 12)], &[Now(Cash, -5), Mood(Of::Business, -3)]),
                choose("Give the uncles seats in the assembly", "They have opinions about roads, having seen some.")
                    .pay(8, 0).does(&[Legit(5), Mood(Of::Civic, 5), Now(LegislativeSupport, -4), With("SAU", 3)]),
                choose("Tax the friend of the friend", "He becomes a cousin.")
                    .does(&[Now(Cash, 6), People(Folk::Workers, -5), Mood(Of::Farmers, -5)]),
            ]).echo(&[(Did("egy_cloth"), "The teacher in Shubra still has the cloth. She uses it for exam papers.")]),
    ]),
    chain("egy_river", "One River", Nation("EGY"), &[Over(G::Years, 7)], &[
        step("gauge", "The Old Man at the Gauge", "waves",
            "On an island near Aswan steps go down into the water, with marks cut by the pharaohs. An old man reads them each morning, though a satellite does it too. Today he has telephoned. Upstream, he says, somebody is building something. The satellite sent the same news in March, to an office that was closed.",
            &[
                choose("Send engineers upstream, with a gift", "They take pumps and come back with drawings, malaria and three new friends.")
                    .pay(12, 6).does(&[Land("ETH", 8, 2), Land("SDN", 5, 1), Mood(Of::Security, -5), Now(Administration, 1)]).mark("egy_drawings").then("dam", 700, 1200),
                choose("Send a letter that mentions the treaty", "The answer mentions who was not asked to sign it.")
                    .does(&[Land("ETH", -5, 0), Mood(Of::Farmers, 4), Now(Prestige, 1)]).then("dam", 700, 1200),
                choose("Speak of war, but only a little", "The word is used once. It is quoted for a year.")
                    .does(&[Now(Approval, 5), Land("ETH", -9, 0), Now(Tension, 2), Mood(Of::Security, 6)]).mark("egy_word").then("dam", 700, 1200),
            ]),
        step("dam", "How Fast Do You Fill a Lake?", "drop",
            "The wall upstream is finished. Now comes the only question that matters: will they fill the lake in three years or in ten? The engineers of both countries have agreed on seven, over goat stew. The ministers were not at the stew, and have cancelled the engineers' visas.",
            &[
                choose("Give the engineers their visas back", "Seven years, a shared gauge, and a recipe.")
                    .pay(15, 0).odds(55, Abroad, &[(Did("egy_drawings"), 13, "they know each other's drawings"), (Did("egy_word"), -10, "one word is still being quoted")], &[Land("ETH", 12, 4), Region("africa", 4), Legit(4), Now(Tension, -2)], &[Land("ETH", -5, 0), Now(Approval, -4)]).then("field", 700, 1200),
                choose("Take it to the world's highest table", "Fifteen speeches. The lake rises two metres during the last one.")
                    .pay(8, 0).does(&[Now(Prestige, 4), Land("ETH", -4, 0), With("RUS", 2)]).then("field", 700, 1200),
                choose("Prepare for less water", "Nobody applauds. It is the first plan that works without anybody else.")
                    .does(&[Mood(Of::Farmers, -5), Now(FoodCapacity, 2), Legit(1)]).mark("egy_less").then("field", 700, 1200),
            ]),
        step("field", "The Rice Is Forbidden", "tractor",
            "Rice drinks more than any other crop, and at the end of the last canal there is salt in the soil. A decree now says who may plant it. A farmer near the coast has planted it anyway, in the middle, with maize around it for modesty. The inspector is his brother-in-law.",
            &[
                choose("Pay farmers to grow something else", "Sugar beet, beans, and for some reason a great many strawberries.")
                    .pay(0, 14).does(&[Mood(Of::Farmers, 7), Now(FoodCapacity, 3), For(Income, -4, 900)]),
                choose("Clean the drains and use the water twice", "What leaves one field enters the next. The brother-in-law is put in charge.")
                    .pay(5, 10).odds(60, Desk, &[(Did("egy_less"), 10, "the ministry began in time")], &[Now(FoodCapacity, 6), Mood(Of::Farmers, 5), Science(25)], &[Now(FoodCapacity, -2), Mood(Of::Farmers, -5)]),
                choose("Fine him, and a thousand others", "The maize is taller than ever.")
                    .does(&[Now(Cash, 4), Mood(Of::Farmers, -8), Unrest(4), Now(Administration, 1)]),
            ]),
    ]).again(20),
    chain("egy_square", "One Square, Two Towers", Nation("EGY"), &[Over(G::Years, 1)], &[
        step("cloth", "A Quarrel over a Roll of Cloth", "people",
            "In a village in the south a customer and a shopkeeper disagreed about a roll of cloth. One goes to the church, the other to the mosque. By evening the cloth had been forgotten and four shops had been burned. A midwife who delivered half of both sides walks down the middle of the street, scolding.",
            &[
                choose("Courts, not cousins: try those who did it", "Both families are offended equally. The midwife testifies.")
                    .pay(10, 3).does(&[Legit(6), People(Folk::Minorities, 9), Mood(Of::Faith, -5), Mood(Of::Security, -4)]).mark("egy_midwife").then("permit", 500, 900),
                choose("A reconciliation dinner with cameras", "Everyone embraces. The shops are still black.")
                    .does(&[Unrest(-4), People(Folk::Minorities, -4), Now(Prestige, 1)]).then("permit", 500, 900),
                choose("Station a battalion on the square", "It is quiet. It is the quiet of a waiting room.")
                    .does(&[Unrest(-6), Mood(Of::Security, 5), People(Folk::Minorities, -6), Legit(-3), Now(Cash, -4)]).mark("egy_battalion").then("permit", 500, 900),
            ]),
        step("permit", "A Permit for a Broken Tap", "seal",
            "To repair the tap in a church hall one needs a decree. It used to come from the president himself, and it still passes eleven desks. The priest has the tap in his pocket. The imam next door, tired of the dripping, has offered to lend him a wrench and to look away.",
            &[
                choose("One law for all houses of prayer", "Same form, same office, same smell of paint.")
                    .pay(15, 0).odds(54, Home, &[(Did("egy_midwife"), 12, "the village has seen a fair trial"), (Did("egy_battalion"), -6, "the soldiers are still in the square")], &[People(Folk::Minorities, 12), Legit(7), Unrest(-5)], &[Mood(Of::Faith, -8), Unrest(4)]).then("school", 600, 1000),
                choose("Let the governors sign", "Nine desks fewer. Two governors lose their pens.")
                    .does(&[People(Folk::Minorities, 4), Mood(Of::Faith, -2)]).then("school", 600, 1000),
                choose("Lend him the wrench and say nothing", "It drips no more. On paper it does.")
                    .does(&[People(Folk::Minorities, 1), Legit(-1)]).then("school", 600, 1000),
            ]),
        step("school", "Two Children and One Desk", "graduation",
            "In the village school the timetable parts the class twice a week: one group stays, the other goes to the corridor. Two friends, Mina and Ahmed, have asked whether they might swap for a day, out of curiosity. The headmaster has written to you. He has crossed out the word swap and written it again.",
            &[
                choose("A lesson that both of them attend", "It is about the river, the pharaohs and how to disagree. The corridor is painted.")
                    .pay(8, 4).odds(58, Home, &[(Did("egy_midwife"), 8, "the midwife sits in the first lesson")], &[People(Folk::Minorities, 8), Mood(Of::Civic, 7), Unrest(-5)], &[Mood(Of::Faith, -7), Now(Approval, -3)]),
                choose("Heat the corridor", "A practical solution. The two of them do their homework there.")
                    .pay(0, 2).does(&[People(Folk::Minorities, 2)]),
                choose("The timetable stays as it is", "They swap anyway. Nobody notices for a week.")
                    .does(&[Mood(Of::Faith, 4), Mood(Of::Civic, -4)]),
            ]),
    ]).again(20),
];
