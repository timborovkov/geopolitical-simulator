//! Finland.
//!
//! Background around 1 January 2000: a presidential vote sixteen days away and a new
//! constitution two months away; a boom carried by telephones after the slump of the
//! nineties; one worker in ten without a job; young people leaving the north; talk of a
//! fifth reactor; no alliance and a long border with Russia. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("fin_winter", "The Winter Election", Nation("FIN"), &[], &[
        step("doors", "Two Candidates and a Snow Shovel", "envelope",
            "The country is choosing a head of state in the coldest weeks of the year. Both camps go from door to door. An old man in Kajaani lets each of them clear his path before he says that he has already voted by post. Your party asks what it should talk about.",
            &[
                choose("Talk about peace and small countries", "The hall is full. Somebody has knitted a dove.")
                    .pay(8, 0).does(&[Now(Prestige, 4), Mood(Of::Civic, 6), Mood(Of::Security, -4)]).mark("fin_dove").then("coat", 45, 90),
                choose("Talk about the villages that are emptying", "Eleven people come. Nine of them speak.")
                    .pay(5, 0).does(&[Mood(Of::Farmers, 7), People(Folk::Farmers, 5), Mood(Of::Business, -4)]).mark("fin_village").then("coat", 45, 90),
                choose("Say little, in good weather", "The slogan is a photograph of a lake.")
                    .does(&[Now(Approval, 2), Mood(Of::Civic, -2)]).then("coat", 45, 90),
            ]),
        step("coat", "A Constitution for the Coat Pocket", "scroll",
            "The new basic law takes effect with the thaw. It moves power from the palace to the cabinet, though not all of it, and the lawyers disagree on how much. Two aircraft are booked for the same summit. The pilot of the second one asks whether he should start the engines.",
            &[
                choose("One aircraft, and the cabinet sits in front", "The palace sends its best wishes and a very small suitcase.")
                    .pay(10, 0).does(&[Now(Administration, 3), Legit(4), Now(Approval, -3)]).mark("fin_front").then("chair", 700, 1100),
                choose("Two aircraft, one speech", "It is read twice. The interpreters go home early.")
                    .does(&[Now(Prestige, -2), Now(Approval, 3), Now(Cash, -2)]).then("chair", 700, 1100),
                choose("Let the constitutional committee decide", "It meets in a room without a clock.")
                    .pay(5, 0).odds(58, Desk, &[(Over(G::Legitimacy, 70), 10, "everybody trusts the committee")], &[Legit(6), Now(Administration, 2)], &[Now(LegislativeSupport, -5), Legit(-2)]).then("chair", 700, 1100),
            ]),
        step("chair", "The Empty Chair in Brussels", "users",
            "At the great table there is one chair per country. For the third time the president and the prime minister have both arrived. The usher, a Belgian of great experience, has fetched a piano stool. The photograph is in every paper, and the whole country has an opinion about the stool.",
            &[
                choose("The prime minister sits, always", "The president takes the guests to a concert, and is thanked more often.")
                    .does(&[Now(Administration, 2), Mood(Of::CivilService, 4), Now(Approval, -3)]),
                choose("The president sits when there is war", "Everyone nods. Now somebody has to define war.")
                    .pay(10, 0).odds(55, Home, &[(Did("fin_dove"), 9, "people know what the palace is for"), (Did("fin_front"), -6, "the cabinet has got used to the front seat")], &[Legit(6), Now(Prestige, 5)], &[Legit(-4), Now(LegislativeSupport, -4)]),
                choose("Ask the people to abolish one of the two", "It is a serious proposal. Both of them campaign against it.")
                    .only(VOTE).pay(15, 2).odds(38, Home, &[], &[Legit(8), Now(Administration, 3)], &[Votes(-8), Now(Approval, -4)]),
                choose("There is one leader, and one chair", "The stool is returned with thanks.")
                    .only(CLOSED).does(&[Loyal(5), Legit(-4), Now(Prestige, -3)]),
            ]).echo(&[(Did("fin_village"), "In Kajaani they say a stool is what they have been sitting on for years.")]),
    ]),
    chain("fin_atom", "The Fifth Reactor", Nation("FIN"), &[Over(G::Years, 1)], &[
        step("ask", "A Very Polite Application", "atom",
            "A power company owned by paper mills has asked for permission to build a reactor. The application is four hundred pages long and thanks you in advance. One party in the cabinet has already packed its boxes, in case the answer is yes. They were recycled boxes.",
            &[
                choose("Yes, on an island in the west", "The village next door votes in favour and asks for an ice rink.")
                    .pay(10, 10).does(&[Now(EnergyCapacity, 4), Mood(Of::Business, 6), Mood(Of::Labour, 4), Mood(Of::Civic, -9), Now(LegislativeSupport, -4)]).mark("fin_atom_yes").then("weld", 900, 1500),
                choose("No. Wood, wind and thicker walls", "The sawmills are delighted. The paper mills order coal.")
                    .pay(5, 8).does(&[Mood(Of::Civic, 8), Mood(Of::Farmers, 4), Mood(Of::Business, -7), Now(EnergyCapacity, 2)]).mark("fin_atom_no").then("weld", 900, 1500),
                choose("Send it back for a study", "The study will be five hundred pages long.")
                    .does(&[Mood(Of::Business, -3), Now(Administration, -1)]).then("weld", 900, 1500),
            ]),
        step("weld", "A Cold Week in January", "lightning",
            "It is minus thirty-four degrees and still. No wind turns, the rivers are asleep, and every sauna in the country is on. The grid manager rings from a room full of telephones. He can ask the eastern neighbour for more power, or he can ask people to put on a second sweater.",
            &[
                choose("Buy from the east", "The cable hums. The invoice is friendly.")
                    .pay(0, 8).does(&[With("RUS", 5), Now(EnergyCapacity, 2), Mood(Of::Security, -5)]).mark("fin_cable").then("cave", 900, 1500),
                choose("The nation puts on a second sweater", "The evening news shows the president in one. It has a reindeer.")
                    .odds(62, Home, &[(Did("fin_atom_no"), 8, "people chose this and mean it")], &[Legit(5), Now(Approval, 4)], &[Now(Approval, -5), Mood(Of::Business, -5)]).then("cave", 900, 1500),
                choose("Switch off one paper mill at a time", "The mills take turns, like children on a swing.")
                    .does(&[Mood(Of::Business, -5), Mood(Of::Labour, -3), Unrest(-1)]).then("cave", 900, 1500),
            ]),
        step("cave", "What to Write on the Door", "hourglass",
            "Whatever was built or not built, the old reactors have left something behind that must lie still for a hundred thousand years. The geologists have found the rock. A linguist, a priest and a comic artist now sit on a committee. They must warn people who will not speak any language we know.",
            &[
                choose("Draw a frightened face", "The artist needs forty attempts. The last one frightens the committee.")
                    .pay(5, 6).does(&[Legit(4), Now(Prestige, 3), Science(20), Mood(Of::Civic, -3)]),
                choose("Write nothing and let them forget", "The forest will grow over it. The priest finds this the best idea so far.")
                    .does(&[Now(Administration, 1), Mood(Of::Civic, -4), Mood(Of::Faith, 2)]),
                choose("Offer to keep other countries' waste too", "For a very serious sum. The island asks for a second ice rink.")
                    .pay(10, 0).odds(40, Abroad, &[(Did("fin_atom_yes"), 10, "the island knows the business")], &[Now(Cash, 40), Now(Prestige, 4), Mood(Of::Civic, -8)], &[Now(Approval, -7), Mood(Of::Civic, -7)]),
            ]).echo(&[(Did("fin_cable"), "The cable from the east still hums, and the invoice is a little less friendly.")]),
    ]),
    chain("fin_phone", "The Telephone Kingdom", Nation("FIN"), &[Over(G::Years, 1)], &[
        step("shares", "The Caretaker Is a Millionaire", "coins",
            "In a town of twenty thousand the school caretaker bought shares in the telephone factory in 1993, because his cousin worked there. He now owns the school's new roof, in the sense that he paid for it. The finance minister has built the budget on people like him and cannot sleep.",
            &[
                choose("Put the windfall in a fund and lose the key", "The key is lost by law, with a majority of three votes.")
                    .pay(15, 0).does(&[For(Income, 10, 1800), Now(Approval, -4), Legit(3), Mood(Of::Labour, -3)]).mark("fin_fund").then("tune", 700, 1200),
                choose("Lower taxes while it lasts", "The boat dealers send flowers.")
                    .does(&[Now(Approval, 5), Mood(Of::Business, 6), For(Income, -8, 1400), Mood(Of::Labour, -2)]).then("tune", 700, 1200),
                choose("Train ten thousand more engineers", "They all want the room with the window.")
                    .pay(5, 14).does(&[Science(60), Mood(Of::Professionals, 6), Mood(Of::Farmers, -4)]).mark("fin_engineers").then("tune", 700, 1200),
            ]),
        step("tune", "A Tune Everybody Knows", "music",
            "It is played two billion times a day, on trains, in churches and once during a heart operation. The firm that owns the tune now makes a quarter of the country's exports. Its directors come to tea. They do not threaten to leave. They only mention, with regret, how sunny it is elsewhere.",
            &[
                choose("Give them the tax rule they want", "They stay for a second cup.")
                    .does(&[Plant(Good::Electronics, 1), Mood(Of::Business, 6), Legit(-6), Mood(Of::Labour, -4)]).mark("fin_tea").then("quiet", 1100, 1800),
                choose("Wish them good weather", "A long silence follows. It is a comfortable one, for half of those present.")
                    .odds(58, Home, &[(Did("fin_fund"), 9, "the budget does not depend on them")], &[Legit(6), Now(Prestige, 3), Mood(Of::Labour, 4)], &[Plant(Good::Electronics, -1), Mood(Of::Business, -7)]).then("quiet", 1100, 1800),
                choose("Fund their rivals, quietly", "Forty small firms, thirty of them in the same basement.")
                    .pay(5, 10).does(&[Plant(Good::Services, 1), Mood(Of::Professionals, 5), Mood(Of::Business, -4)]).mark("fin_basement").then("quiet", 1100, 1800),
            ]),
        step("quiet", "The Car Park Is Half Empty", "factory",
            "The new telephones come from elsewhere and have no buttons. In the factory town the car park is half empty on a Monday. A woman who tested keypads for nineteen years can tell a good one with her eyes shut. She asks at the town hall who might need this.",
            &[
                choose("Pay her to teach the next trade", "It turns out medical instruments have keypads as well.")
                    .pay(8, 16).odds(60, Desk, &[(Did("fin_engineers"), 10, "there are teachers enough"), (Did("fin_basement"), 9, "the basement is hiring")], &[Plant(Good::Pharma, 1), Plant(Good::Services, 1), People(Folk::Workers, 9), Unrest(-4)], &[People(Folk::Workers, -5), Now(Approval, -3)]),
                choose("Buy the empty factory for the state", "It is warm, dry and very large. Nobody knows yet what for.")
                    .pay(0, 14).does(&[Mood(Of::Labour, 7), Legit(-2), Mood(Of::Business, -4)]),
                choose("Send her a kind letter", "It is signed by a machine that never had buttons.")
                    .does(&[People(Folk::Workers, -9), Unrest(4), Now(Approval, -3), Mood(Of::Business, 3)]),
            ]).echo(&[(Did("fin_tea"), "The directors who came to tea have moved to a country with a nicer view.")]),
    ]),
    chain("fin_school", "Nine Pupils and a Good Roof", Nation("FIN"), &[Over(G::Years, 7)], &[
        step("roof", "The School at the End of the Bus Line", "graduation",
            "The school has nine pupils, two teachers and the best roof in the district. The town council wants to close it and drive the children eighty kilometres. The children have written to you. The spelling is excellent. They add that the bus driver sings, and that this should be considered.",
            &[
                choose("The school stays, whatever it costs", "The teacher who was about to retire unpacks her piano.")
                    .pay(5, 10).does(&[Mood(Of::Farmers, 8), People(Folk::Farmers, 7), Now(Administration, -1), Mood(Of::Business, -3)]).mark("fin_school_stays").then("doctor", 500, 900),
                choose("Lessons over the cable, from the city", "The picture is sharp. The snowball fight is less convincing.")
                    .pay(0, 7).odds(56, Desk, &[(Over(G::Science, 60), 10, "the lines in the forest are good")], &[Science(35), Mood(Of::Farmers, 5), Now(Administration, 1)], &[Mood(Of::Farmers, -6), People(Folk::Students, -4)]).mark("fin_cable_class").then("doctor", 500, 900),
                choose("The council has decided", "The roof is sold to a man who restores tractors.")
                    .does(&[For(Income, 4, 1200), Mood(Of::Farmers, -8), People(Folk::Farmers, -6)]).then("doctor", 500, 900),
            ]),
        step("doctor", "A Doctor from Far Away", "medic",
            "For three years the health centre looked for a doctor. Now one has come from Aleppo, with four children. That makes thirteen pupils. In the shop someone has said he would rather drive two hundred kilometres to a Finn. The shopkeeper told him the petrol was over there.",
            &[
                choose("Make it easier for others like him", "His diploma was checked by four offices. Now by one.")
                    .pay(8, 4).does(&[Mood(Of::Civic, 6), For(Income, 6, 1500), Mood(Of::Faith, -4), People(Folk::Minorities, 8), Now(Approval, -3)]).mark("fin_doctor").then("light", 500, 900),
                choose("Visit the shop and say nothing about it", "You buy a sausage from the man who said it. It is a long minute.")
                    .odds(60, Home, &[(Did("fin_school_stays"), 9, "the village still has a place to meet")], &[Unrest(-5), Now(Approval, 4)], &[Now(Approval, -3), Mood(Of::Civic, -3)]).then("light", 500, 900),
                choose("Fewer from abroad, more pay for our own", "Two applicants. One of them wanted the fishing.")
                    .does(&[Now(Approval, 4), Mood(Of::Civic, -6), With("DEU", -3), For(Income, -4, 1000)]).then("light", 500, 900),
            ]),
        step("light", "Who Owns the Northern Lights?", "globe",
            "Glass huts have sprung up by the lake. Guests from Osaka and Dubai lie in bed and look at the sky. The reindeer herder next door has been photographed so often that he charges by the hour. He asks for a rule on where huts may stand, before the reindeer apply for jobs in reception.",
            &[
                choose("The herders decide on their own land", "The first decision takes two years. The reindeer are consulted by foot.")
                    .pay(10, 0).does(&[People(Folk::Minorities, 11), Legit(4), Mood(Of::Business, -6)]),
                choose("Build an airport and share the takings", "Thirty flights a day in December, all of them for one man in a red coat.")
                    .pay(0, 12).odds(58, Desk, &[(Did("fin_doctor"), 7, "somebody can treat the frostbite")], &[For(Income, 12, 1800), Mood(Of::Farmers, 5), Region("east_asia", 2)], &[Now(Cash, -8), Mood(Of::Civic, -5)]),
                choose("Leave the sky to the market", "It has been booked until March.")
                    .does(&[For(Income, 6, 1200), People(Folk::Minorities, -8), Mood(Of::Civic, -4)]),
            ]).echo(&[(Did("fin_cable_class"), "One of the pupils from the cable class now programmes the forecast for the lights.")]),
    ]),
    chain("fin_border", "Thirteen Hundred Kilometres", Nation("FIN"), &[Over(G::Years, 2)], &[
        step("elk", "The Elk Without a Passport", "shield",
            "At a border post in Karelia a wounded elk has walked across the line. Both commanders know the rules for smugglers, spies and lost tourists. For elks they have only each other's telephone number. They have now talked for forty minutes, and the fishing season opens next week.",
            &[
                choose("A standing treaty on elks, forests and fire", "It becomes the most boring and best kept treaty in Europe.")
                    .pay(10, 0).does(&[With("RUS", 7), Now(Tension, -1), Mood(Of::Security, -4)]).mark("fin_elk").then("trucks", 700, 1200),
                choose("Let the commanders sort it out", "They do. Nobody writes to the capital about it, except the elk's lawyer.")
                    .does(&[With("RUS", 2), Mood(Of::Security, 2)]).then("trucks", 700, 1200),
                choose("Rules are rules, on both sides", "The elk goes home on its own. The fishing is cancelled.")
                    .does(&[With("RUS", -5), Mood(Of::Security, 5), Now(Readiness, 2)]).mark("fin_rules").then("trucks", 700, 1200),
            ]),
        step("trucks", "Fifty Kilometres of Trucks", "jeep",
            "The queue at the crossing is fifty kilometres long. New cars go east, timber comes west. A customs officer on the other side has built a house with three chimneys. The drivers play cards on a snowdrift that has a name by now, and ask whether anybody is in charge.",
            &[
                choose("Build a bigger crossing, together", "Twelve lanes, two canteens and one scanner that both sides distrust equally.")
                    .pay(8, 12).odds(56, Abroad, &[(Did("fin_elk"), 11, "the two sides already have a treaty that works")], &[For(Income, 10, 1500), With("RUS", 5)], &[Now(Cash, -8), With("RUS", -3)]).then("night", 1000, 1700),
                choose("Send the trade round by sea", "The harbours are pleased. The snowdrift is lonely.")
                    .pay(0, 8).does(&[Now(Navy, 2), Mood(Of::Business, -4), With("RUS", -4), Mood(Of::Security, 4)]).mark("fin_sea").then("night", 1000, 1700),
                choose("Trucks can wait", "The canteen on the snowdrift opens a second branch.")
                    .does(&[For(Income, -4, 900), Mood(Of::Business, -3), With("RUS", 1)]).then("night", 1000, 1700),
            ]),
        step("night", "A Question for the Reservists", "star",
            "A reserve sergeant, in daily life a florist, writes to the paper. Her battery has trained for twenty years in case somebody comes. She does not ask who. She asks whether anyone would come to help. The letter is printed on page two, and on page one the next day.",
            &[
                choose("Our own hands, and more of them", "Call-up letters go out for a refresher. She brings tulips.")
                    .pay(5, 14).does(&[Now(Army, 5), Now(Readiness, 5), Mood(Of::Security, 6), Mood(Of::Civic, -3)]),
                choose("Train with the Swedes and Norwegians", "Three languages, one map, and an argument about the coffee.")
                    .pay(10, 5).does(&[Land("SWE", 8, 0), Land("NOR", 6, 0), Now(Readiness, 3), With("RUS", -4)]),
                choose("Say openly that nobody knows", "It is the first answer that everybody believes.")
                    .odds(52, Home, &[(Did("fin_elk"), 9, "the border has been dull for years"), (Did("fin_rules"), -5, "the border has not been dull")], &[Legit(6), Now(Approval, 3)], &[Now(Approval, -5), Mood(Of::Security, -6)]),
            ]).echo(&[(Did("fin_sea"), "The harbours are busy at night, and the coast guard has begun to count the ships.")]),
    ]).again(18),
];
