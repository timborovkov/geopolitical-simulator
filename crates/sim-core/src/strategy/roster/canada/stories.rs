//! Canada.
//!
//! Background around 1 January 2000: a referendum in Quebec in 1995 that ended about a
//! point apart, and a bill on the rules of the next one before Parliament; five sixths of
//! the exports sold to one neighbour, and a lumber truce with it that runs out in 2001;
//! cod grounds closed since 1992; treaties with the First Nations still being written;
//! and a northern strait that ice has kept quiet. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("can_question", "Forty-three Words", Nation("CAN"), &[], &[
        step("words", "Forty-three Words", "scales",
            "The last question had forty-three words, two dates and a subordinate clause. A schoolteacher in Trois-Rivières had her class put it into plain French. She received nineteen different answers. Now your lawyers propose that Parliament decide beforehand what a clear question is, and what a clear majority. They have not found a clear way of saying it.",
            &[
                choose("Write the rules down, now", "In Quebec City a premier reads them aloud, very slowly, with pauses.")
                    .pay(20, 0).odds(56, Home, &[(Over(G::Legitimacy, 55), 10, "people trust the referee")], &[Legit(8), Mood(Of::Professionals, 5), Unrest(-4)], &[Unrest(6), Legit(-3)]).mark("can_rules").then("kitchen", 400, 750),
                choose("Offer Quebec a new deal instead", "The word distinct is used forty times. In Calgary they are counting along.")
                    .pay(30, 0).does(&[Unrest(-7), People(Folk::Minorities, 6), Mood(Of::Business, -5), Votes(-6)]).mark("can_deal").then("kitchen", 400, 750),
                choose("Say nothing and hope for a mild winter", "It is a method. It has been used before.")
                    .does(&[Unrest(3), Legit(-3), Now(Administration, 1)]).then("kitchen", 400, 750),
            ]),
        step("kitchen", "The Tremblays' Kitchen", "house",
            "In a kitchen in Chicoutimi a line of yellow tape runs across the floor. He votes yes, she votes no, and since 1995 he has cooked on his side and she on hers. The refrigerator stands on the border. A television crew has found them, and now the whole country knows them. They have been asked what they would like from you. Both said: a longer cable for the lamp.",
            &[
                choose("Move a ministry and two museums there", "The minister learns the word for snowdrift. There are eleven.")
                    .pay(5, 14).does(&[People(Folk::Minorities, 7), Unrest(-4), Mood(Of::CivilService, -4), Votes(4)]).then("night", 700, 1200),
                choose("A thousand schools swap a class for a term", "A boy from Moose Jaw comes home with an accent and a fiancée.")
                    .pay(10, 12).odds(60, Desk, &[(Did("can_deal"), 10, "somebody has already said something kind")], &[People(Folk::Students, 9), Legit(5), Mood(Of::Civic, 5)], &[Now(Approval, -2), Mood(Of::Farmers, -4)]).mark("can_swap").then("night", 700, 1200),
                choose("Send the flag, in a large size", "It is hung in the bathroom. That is on her side.")
                    .does(&[Unrest(4), Mood(Of::Security, 4), People(Folk::Minorities, -6)]).mark("can_flag").then("night", 700, 1200),
            ]),
        step("night", "The Night of the Third Count", "clock",
            "There has been another vote after all. At midnight the two bars on the screen are the same height, and the presenter has loosened his tie. In Montreal two crowds stand on two sides of one street and sing, against each other, and after a while in harmony. The last box is being driven in from a village by a woman with a snowplough.",
            &[
                choose("Whatever is in the box, we will respect it", "It says stay, by eleven hundred votes. She has kept the lights on for the car behind her.")
                    .pay(10, 0).odds(60, Home, &[(Did("can_rules"), 10, "everyone knows the rules"), (Did("can_swap"), 10, "there are eleven hundred fiancées"), (Did("can_flag"), -12, "somebody has not forgotten the flag")], &[Legit(12), Unrest(-12), Now(Prestige, 6)], &[Unrest(9), Legit(-7), For(Income, -10, 700)]),
                choose("Promise a real reform before the count", "It is one in the morning. Things are promised at that hour.")
                    .pay(20, 10).does(&[Unrest(-8), Votes(-8), Mood(Of::Business, -6), People(Folk::Minorities, 8)]),
                choose("Stop the snowplough, for safety's sake", "She arrives an hour later, on foot, with the box on her head.")
                    .only(CLOSED).does(&[Loyal(5), Legit(-12), Unrest(12), With("FRA", -6)]),
                choose("Go to bed", "At six somebody knocks. He is smiling, or it is only the light.")
                    .does(&[Legit(-3), Now(Approval, -3)]),
            ]).echo(&[(Did("can_deal"), "On the screen they keep showing the handshake by the lake.")]),
    ]),
    chain("can_plank", "The Plank", Nation("CAN"), &[Over(G::Years, 1)], &[
        step("duty", "Twenty-seven Percent on a Plank", "tractor",
            "The lumber truce has run out, and overnight the neighbour has put a duty of twenty-seven percent on every plank. In the interior of British Columbia the whistle at the mill did not blow this morning. The owner says he has never known how quiet the valley is. There are eleven hundred people in the car park, and they are all listening.",
            &[
                choose("To the court, with nine hundred binders", "The judges find for you. The neighbour finds another court.")
                    .pay(20, 5).odds(52, Abroad, &[(Likes("USA", 55), 8, "they would rather not quarrel")], &[For(Income, 10, 1200), Now(Prestige, 4), Mood(Of::Labour, 6)], &[With("USA", -5), Mood(Of::Labour, -6)]).mark("can_court").then("deal", 500, 900),
                choose("Put a price on their electricity too", "In three northern states the lamps grow a little dimmer, and the senators brighter.")
                    .pay(15, 0).does(&[With("USA", -10), Now(Approval, 5), For(Income, 5, 700), Mood(Of::Business, -5)]).mark("can_meter").then("deal", 500, 900),
                choose("Pay the mills until it is over", "It is not over soon.")
                    .pay(0, 22).does(&[Mood(Of::Labour, 7), Unrest(-3), With("USA", -2)]).then("deal", 500, 900),
                choose("Accept a quota", "It is one page long. The valley reads it aloud and folds it into a boat.")
                    .does(&[With("USA", 6), Mood(Of::Labour, -7), Now(Approval, -3)]).then("deal", 500, 900),
            ]),
        step("deal", "Four Billion in an Envelope", "envelope",
            "They will give the duties back, five billion of them. They would like to keep one. The senator who has brought the offer grew up in a wooden house and mentions it often. The mills say: take it. The lawyers say: we are winning. The lawyers are the only ones who can afford to say so.",
            &[
                choose("Take the four", "In the valley the whistle blows, twice, because somebody is out of practice.")
                    .does(&[Now(Cash, 14), With("USA", 7), Mood(Of::Labour, 4), Legit(-3), Now(Approval, -3)]).then("beetle", 500, 900),
                choose("All five, or see you in court", "See you in court, says the senator, and knocks on wood.")
                    .odds(44, Abroad, &[(Did("can_court"), 14, "nine hundred binders and a good judge"), (Did("can_meter"), -8, "the senators remember the lamps")], &[Now(Cash, 20), Now(Prestige, 6), Now(Approval, 4)], &[With("USA", -9), Mood(Of::Labour, -7)]).then("beetle", 500, 900),
                choose("Ship the planks to Osaka", "They have measured them there. They are four millimetres too honest.")
                    .pay(15, 10).odds(52, Desk, &[], &[With("JPN", 8), For(Income, 9, 1600), Region("east_asia", 2)], &[Now(Cash, -4), Mood(Of::Business, -4)]).mark("can_osaka").then("beetle", 500, 900),
            ]),
        step("beetle", "A Beetle the Size of a Grain of Rice", "warning",
            "The winters are no longer cold enough to kill it. It is as long as a grain of rice, it has eaten its way through a forest the size of Belgium, and the trees behind it are red. The foresters say: cut everything within three years, or watch it burn in five. The elders of the valley say that the forest has been trying to tell us something.",
            &[
                choose("Cut it all, day and night", "The mills have never run like this. Then they have never been so quiet.")
                    .does(&[For(Income, 9, 700), Mood(Of::Labour, 6), Mood(Of::Civic, -8), Now(FoodCapacity, -2)]),
                choose("Let the elders and the foresters burn it in strips", "In spring something green stands among the black. Nobody planted it.")
                    .pay(10, 12).odds(56, Desk, &[(Did("can_osaka"), 8, "the mills can live without the last plank")], &[People(Folk::Minorities, 9), Mood(Of::Civic, 7), Legit(5), Science(40)], &[Unrest(4), Now(Cash, -6)]),
                choose("Count the trees", "There are fewer each time. It does make the counting easier.")
                    .does(&[Mood(Of::Civic, -5), Now(Approval, -3), Now(Administration, 1)]),
            ]).echo(&[(Did("can_osaka"), "On the quay lie red planks, ordered in Osaka. There they think the colour is charming.")]),
    ]),
    chain("can_net", "The Empty Net", Nation("CAN"), &[], &[
        step("harbour", "Ninety Boats on the Lawn", "boat",
            "In the outport the boats have been lying on the lawns for eight years. The cod is gone, and the men have been paid to wait for it. The payments end in May. An old skipper has rowed out by night with a hand line. He brought in one fish, so big that he carried it to the police station himself, to be fined.",
            &[
                choose("Pay for five more years", "They repaint the boats. A painted boat is half a promise.")
                    .pay(0, 14).does(&[Mood(Of::Labour, 5), Unrest(-4), Mood(Of::Business, -3), Votes(3)]).mark("can_painted").then("road", 450, 800),
                choose("Open the ground, a very little", "Two hundred tonnes. There are nine thousand hooks.")
                    .odds(40, Luck, &[], &[Now(FoodCapacity, 3), Mood(Of::Farmers, 6), Now(Approval, 3)], &[Mood(Of::Civic, -7), Now(FoodCapacity, -2), Legit(-3)]).then("road", 450, 800),
                choose("Teach them to weld for the oil platform", "The platform sways more than the boat ever did. The pay is steadier.")
                    .pay(5, 16).does(&[Plant(Good::Oil, 1), People(Folk::Workers, 6), Mood(Of::Farmers, -4)]).mark("can_weld").then("road", 450, 800),
                choose("Let the payments end", "The bus to Alberta is full. The driver knows all the songs.")
                    .does(&[Now(Cash, 5), Unrest(6), Mood(Of::Labour, -8), People(Folk::Workers, -5)]).then("road", 450, 800),
            ]),
        step("road", "Everyone Must Vote to Leave", "map",
            "A village of eighty-three wants to be resettled. The rule says that nine in ten must agree. Eighty-two have signed. The eighty-third is the skipper with the hand line. He says that his wife is up on the hill, and that somebody has to leave a light on. The ferry costs the state a million a year.",
            &[
                choose("The ferry goes on, for one", "He is always on time. He brings the ferrywoman a fish.")
                    .pay(0, 6).does(&[Legit(5), Now(Approval, 3), Mood(Of::Business, -3)]).mark("can_ferry").then("table", 600, 1000),
                choose("Move the church, the graves and the light", "It takes four barges. At the new place the light can be seen from the motorway.")
                    .pay(5, 10).odds(58, Desk, &[], &[Legit(6), People(Folk::Pensioners, 7), Mood(Of::Faith, 5)], &[Now(Cash, -4), Mood(Of::Faith, -6)]).then("table", 600, 1000),
                choose("Ninety percent is ninety percent", "The power is cut on a Thursday. On Friday there is still a light on.")
                    .does(&[Now(Cash, 3), Legit(-5), Mood(Of::Civic, -5), Now(Administration, 1)]).then("table", 600, 1000),
            ]),
        step("table", "The Belt of Shells", "handshake",
            "A judge has ruled that a treaty of 1760 still holds. It gave the Mi'kmaq the right to fish and to trade, as long as the sun rises. Now lobster traps are burning at the wharf, and two sets of neighbours who have shared a school bus for years stand on two sides of a pickup truck. A chief has brought a belt of shells. It shows two boats side by side, and he asks whether you can read it.",
            &[
                choose("Ask him to read it to you", "Two boats, one river, and neither steers the other. The season is shared out by hand.")
                    .pay(20, 8).odds(54, Home, &[(Did("can_ferry"), 10, "the coast has seen that you keep small promises"), (Did("can_weld"), 6, "some of the welders no longer need the lobster")], &[People(Folk::Minorities, 13), Legit(9), Unrest(-7)], &[Mood(Of::Farmers, -7), Unrest(5)]),
                choose("Buy licences for the bands", "The lobster does not notice. The price of a licence does.")
                    .pay(0, 18).does(&[People(Folk::Minorities, 7), Mood(Of::Farmers, 2), Unrest(-3)]),
                choose("Send the coast guard to clear the traps", "There is a film of it, taken from a canoe.")
                    .does(&[Unrest(8), People(Folk::Minorities, -12), Mood(Of::Farmers, 5), Now(Prestige, -4)]),
            ]).echo(&[(Did("can_painted"), "The painted boats are out again. This time they are after lobster.")]),
    ]),
    chain("can_ice", "Open Water", Nation("CAN"), &[Over(G::Years, 9)], &[
        step("ship", "A Ship Without a Flag Up", "compass",
            "In the hamlet of two hundred people somebody has seen a light where there has never been one. In the strait lies a freighter as long as the village, its engine stopped, listening to the ice. On the radio the captain says that he is taking a short cut. He had not known that anyone lived here. The mayor has sent out two boys on snowmobiles with tea.",
            &[
                choose("A harbour, a tug and a customs officer", "The customs officer is the mayor's cousin. He stamps everything, including the tea.")
                    .pay(5, 28).does(&[Now(Navy, 5), Now(Prestige, 5), People(Folk::Minorities, 6), With("USA", -4)]).mark("can_harbour").then("seed", 500, 900),
                choose("Agree with Washington to disagree, in writing", "They ask, we allow, and neither side has said so.")
                    .pay(20, 0).odds(58, Abroad, &[(Likes("USA", 50), 10, "they still pick up the telephone")], &[With("USA", 9), For(Income, 6, 1500)], &[Now(Prestige, -4), Votes(-6)]).then("seed", 500, 900),
                choose("Ice breaks ships without our help", "It does. Then somebody has to fetch the crew.")
                    .does(&[Now(Prestige, -4), Mood(Of::Security, -5), Now(Cash, 2)]).then("seed", 500, 900),
            ]),
        step("seed", "The House Is Leaning", "warning",
            "The ground was frozen for ten thousand years, and people built on it as on rock. Now the school leans to the left, the fuel tanks to the right, and in the cemetery the crosses have begun to move. The elder says that they used to have a word for this month: when the ice speaks. It no longer says anything. A mining company has asked whether the melting could be hurried along.",
            &[
                choose("Lift the village, house by house", "Forty jacks and one song. The school stands straight, and is a little higher than the church.")
                    .pay(5, 20).does(&[People(Folk::Minorities, 9), Legit(5), Mood(Of::Civic, 4)]).mark("can_jacks").then("light", 600, 1000),
                choose("Let the mine pay for the new village", "Diamonds underneath, a swimming pool on top. The young stay. The caribou do not.")
                    .odds(52, Desk, &[(Did("can_harbour"), 12, "the ore can leave through a harbour")], &[Plant(Good::Metals, 2), For(Income, 9, 1500), Unrest(-3)], &[Mood(Of::Civic, -8), People(Folk::Minorities, -7)]).then("light", 600, 1000),
                choose("Study it", "The study is excellent. It is the only thing that stands straight.")
                    .does(&[Science(30), People(Folk::Minorities, -5), Now(Approval, -2)]).then("light", 600, 1000),
            ]),
        step("light", "Who Owns the Night", "star",
            "Three countries have sent submarines to plant flags on the sea floor at the top of the world. A conference is to decide who owns the darkness there. The girl from the leaning school is now nineteen and speaks for the north. She has eight minutes. She has asked your office whether she may say what she likes.",
            &[
                choose("Yes. All eight minutes", "She speaks for four of them and is silent for four. Nobody coughs.")
                    .does(&[Now(Prestige, 5), People(Folk::Minorities, 6), Mood(Of::Business, -5), Votes(-2)]),
                choose("Our claim, with nine metres of maps", "The commission will answer in due course. Due course is about thirty years.")
                    .pay(20, 8).odds(50, Abroad, &[(Did("can_harbour"), 14, "there is a harbour, and a stamp"), (Did("can_jacks"), 8, "people live there, and live well")], &[Now(Prestige, 9), For(Income, 8, 1800), Legit(4)], &[With("RUS", -8), With("USA", -4)]),
                choose("Send her a text", "She folds it into a small boat and leaves it on the lectern.")
                    .does(&[Legit(-4), Mood(Of::Civic, -5), Mood(Of::Business, 4)]),
            ]).echo(&[(Did("can_harbour"), "In the harbour now lie four ships. The tea has been paid for.")]),
    ]).again(20),
];
