//! Poland.
//!
//! Background around 1 January 2000: a cabinet of two parties that wanted different
//! things, a president from a third, farmers who had blocked roads the winter before,
//! mines and state farms closing, talks with the European Union in their second year, and
//! a border with Ukraine and Belarus that people crossed daily with bags. The rest is
//! fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("pol_cabinet", "Two Parties, One Lift", Nation("POL"), &[], &[
        step("letter", "The Resignation in Three Copies", "envelope",
            "The smaller partner's ministers have written their resignations. They have not sent them. They have merely left them, in three copies, in the cabinet's only lift, where you will be alone with them for four floors every morning.",
            &[
                choose("Give them the budget they want", "The deficit goes down. So does the lift, for the first time with everybody in it.")
                    .pay(15, 0).does(&[Now(LegislativeSupport, 5), For(Income, 9, 1000), Mood(Of::Labour, -7)]).mark("pol_thrift").then("night", 400, 800),
                choose("Let them go and govern alone", "There is more room in the lift. Every bill now needs a telephone call.")
                    .does(&[Now(LegislativeSupport, -8), Mood(Of::Labour, 6), Now(Approval, 2)]).mark("pol_alone").then("night", 400, 800),
                choose("Take the stairs", "Eleven days, forty floors, no answer. They begin to worry about you.")
                    .odds(50, Luck, &[(Over(G::Approval, 48), 10, "nobody wants to leave a popular government")], &[Now(LegislativeSupport, 3), Now(Prestige, 2)], &[Now(LegislativeSupport, -6), Now(Approval, -3)]).then("night", 400, 800),
            ]),
        step("night", "The Vote at Four in the Morning", "clock",
            "The tax bill comes to a vote at four in the morning. One of your deputies is asleep in the cloakroom, one is stuck in Radom, and one is awake and has begun to think. The opposition has ordered coffee for everybody, which is not kindness.",
            &[
                choose("Wake him and count again", "He votes with his coat on. It is the wrong coat.")
                    .only(VOTE).pay(5, 0).odds(54, Home, &[(Did("pol_alone"), -10, "you have no partner to lend you a vote")], &[Now(LegislativeSupport, 5), For(Income, 8, 1200), Votes(5)], &[Now(LegislativeSupport, -5), Votes(-5)]).then("palace", 600, 1000),
                choose("Withdraw the bill and go to bed", "The markets sleep badly. You sleep well.")
                    .does(&[For(Income, -6, 800), Now(LegislativeSupport, 2), Mood(Of::Labour, 3)]).then("palace", 600, 1000),
                choose("Sign it into force at breakfast", "Nobody has to be woken for that.")
                    .only(CLOSED).does(&[For(Income, 8, 1200), Loyal(3), Legit(-5)]).then("palace", 600, 1000),
            ]),
        step("palace", "The Pen in the Other Palace", "seal",
            "At the head of state's palace there is a pen that signs laws and a drawer for those it does not sign. The drawer now holds seven of yours. Its keeper lets you know that he is a reasonable person, that the drawer sticks, and that he would like to be asked.",
            &[
                choose("Ask him", "A long walk in the park, two bodyguards behind each of you, four laws the following Monday.")
                    .pay(20, 0).does(&[Now(Administration, 3), Legit(5), Now(LegislativeSupport, 4), Mood(Of::Faith, -5)]),
                choose("Publish the contents of the drawer", "The country reads seven laws. It rather likes the drawer.")
                    .odds(46, Home, &[(Did("pol_thrift"), 9, "your figures have been right before")], &[Now(Approval, 5), Legit(3)], &[Now(Approval, -5), Now(LegislativeSupport, -4)]),
                choose("Send no more laws for a while", "The civil servants discover the word serenity.")
                    .does(&[Now(Administration, -2), Mood(Of::CivilService, 4), Unrest(-2)]),
            ]).echo(&[(Did("pol_alone"), "The lift still has the marks where the smaller partner's ministers used to stand.")]),
    ]).driven(&[(Under(G::Approval, 45), 6)]).again(14),
    chain("pol_blockade", "Grain on the Road", Nation("POL"), &[], &[
        step("bridge", "The Tractor on the Bridge", "tractor",
            "There are eleven hundred tractors on the main road to the border, and one, turned sideways, on the bridge. The farmers are tipping imported wheat onto the asphalt. An old man is sweeping it up again with a broom because, he says, bread is bread. Both sides let him work.",
            &[
                choose("Buy the harvest at a fair price", "The stores are full in a week. Nobody has thought about where to put the potatoes.")
                    .pay(0, 22).does(&[Mood(Of::Farmers, 10), Unrest(-5), Mood(Of::Business, -4)]).mark("pol_bought").then("sash", 500, 900),
                choose("Clear the bridge", "The water cannon freezes. The photograph does not.")
                    .odds(48, Desk, &[(Over(G::Unrest, 30), -8, "the whole country is irritable")], &[Now(Approval, 2), Mood(Of::Farmers, -7), Now(Administration, 1)], &[Unrest(9), Mood(Of::Farmers, -9), Now(Approval, -5)]).mark("pol_cannon").then("sash", 500, 900),
                choose("Drive there and take a broom", "You sweep for an hour. The old man says you do it wrong.")
                    .pay(5, 0).odds(56, Luck, &[], &[Now(Approval, 5), Mood(Of::Farmers, 6), Unrest(-4)], &[Now(Prestige, -3), Now(Approval, -2)]).then("sash", 500, 900),
            ]),
        step("sash", "The Man in the Knitted Waistcoat", "megaphone",
            "The blockades have found a voice. He used to mend combine harvesters, wears a waistcoat knitted by his aunt, and says on every channel that everyone in Warsaw is a thief. He says it so cheerfully that some of the thieves have begun to like him.",
            &[
                choose("Debate him on television", "He brings a bag of grain. You bring a table of figures. The grain films better.")
                    .only(VOTE).pay(5, 0).odds(44, Home, &[(Did("pol_bought"), 10, "the farmers remember the harvest you bought")], &[Votes(9), Now(Approval, 4)], &[Votes(-8), Now(Approval, -4)]).then("field", 600, 1000),
                choose("Offer him a post", "Deputy minister for rural matters, with a car. The waistcoat stays.")
                    .does(&[Now(LegislativeSupport, 4), Legit(-4), Mood(Of::Farmers, 4), Mood(Of::Professionals, -5)]).then("field", 600, 1000),
                choose("Have the tax office look at his workshop", "The books are in order. The inspector leaves with his own car repaired.")
                    .does(&[Legit(-4), Unrest(3), Mood(Of::Security, 3)]).then("field", 600, 1000),
            ]),
        step("field", "Six Hectares and a Daughter in Dublin", "grains",
            "A farmer near Zamość has six hectares, eleven strips, two cows and a daughter who sorts mail in Dublin and earns more in a week than the farm in a season. He asks whether he should buy a new tractor or learn English. He would like an honest answer, by post.",
            &[
                choose("Join the strips and join the neighbours", "Four families, one tractor, and a contract that took longer than the harvest.")
                    .pay(5, 14).does(&[Now(FoodCapacity, 5), Plant(Good::Grain, 1), Mood(Of::Farmers, 4), People(Folk::Farmers, 6)]),
                choose("Pay him to keep the cows and the storks", "He becomes a landscape. It is steady work.")
                    .pay(0, 18).does(&[Mood(Of::Farmers, 9), Now(Approval, 3), For(Income, -4, 1200)]),
                choose("Write: learn English", "He frames the letter. It hangs in Dublin.")
                    .does(&[For(Income, 6, 900), Mood(Of::Farmers, -7), Now(Prestige, 1)]),
            ]).echo(&[(Did("pol_cannon"), "At the end he asks whether you are the one with the water cannon.")]),
    ]).driven(&[(Cheap(Good::Grain, 95), 9)]),
    chain("pol_border", "The Woman with Five Bags", Nation("POL"), &[Over(G::Years, 2)], &[
        step("stamp", "Forty Crossings a Month", "path",
            "Mrs Hanna from Lviv crosses the bridge at Medyka on foot forty times a month: vodka and irons one way, cheese and tights the other. Half of the border town lives off the ants, as they are called. Brussels has sent a drawing of a fence, and an expert to explain the drawing.",
            &[
                choose("Visas, free of charge, on the same day", "The consulate in Lviv hires forty people and one trumpet player to entertain the queue.")
                    .pay(10, 12).does(&[With("UKR", 9), With("DEU", -3), For(Income, 5, 1200)]).mark("pol_free_visa").then("fence", 600, 1000),
                choose("The fence, as drawn", "The expert measures it. It is four centimetres too low.")
                    .pay(0, 12).does(&[With("DEU", 6), With("FRA", 4), With("UKR", -8), Mood(Of::Security, 5)]).mark("pol_fence").then("fence", 600, 1000),
                choose("Lose the drawing", "It is found again each spring.")
                    .does(&[With("DEU", -4), With("UKR", 4), Now(Administration, -1)]).then("fence", 600, 1000),
            ]),
        step("fence", "The Bridge of One Family", "boat",
            "The river Bug runs through one family: two brothers, two banks, two countries since 1944. Every August they stand opposite each other and shout. This year the elder has lost his voice and has asked both governments for a small boat, for one day.",
            &[
                choose("One day, any boat, every family", "By evening there are nine hundred boats, a priest of each kind, and no customs officer who saw anything.")
                    .pay(10, 0).odds(62, Abroad, &[(Did("pol_free_visa"), 10, "both consulates know each other well"), (Did("pol_fence"), -8, "the fence has to be opened first")], &[With("UKR", 8), Now(Prestige, 4), Land("BLR", 5, 1), Now(Approval, 3)], &[With("DEU", -3), Mood(Of::Security, -4)]).then("road", 600, 1000),
                choose("A permit for the two brothers", "Four stamps, one boat. The younger brings a cake.")
                    .does(&[With("UKR", 3), Now(Administration, 1), Mood(Of::Civic, -2)]).then("road", 600, 1000),
                choose("Regulations are regulations", "They shout. One shouts, and the other waves.")
                    .does(&[Mood(Of::Security, 4), With("UKR", -4), Legit(-2)]).then("road", 600, 1000),
            ]),
        step("road", "Who Sits at the Table in Brussels", "scales",
            "Kyiv has asked Warsaw a simple question: if we did everything they ask, would they let us in? Four ambassadors have advised you to answer that the question is premature. The fifth is from Kyiv, and has not touched her tea.",
            &[
                choose("Say yes, and say it in Brussels too", "There is a silence in the room. It is noted in the minutes as a silence.")
                    .pay(20, 0).odds(52, Abroad, &[(Likes("DEU", 50), 9, "Berlin trusts your judgement"), (Did("pol_free_visa"), 6, "ten thousand visitors have made the case")], &[With("UKR", 12), Now(Prestige, 6), Region("eurasia", 3), With("RUS", -6)], &[With("FRA", -5), With("RUS", -5), With("UKR", 5)]),
                choose("Offer schools, roads and scholarships instead", "Two thousand students a year. Many of them learn the word for soon.")
                    .pay(5, 14).does(&[With("UKR", 8), Science(30), Mood(Of::Professionals, 4)]),
                choose("Premature", "She thanks you for the tea.")
                    .does(&[With("UKR", -7), With("RUS", 4), With("FRA", 3)]),
            ]).echo(&[(Did("pol_fence"), "The fence at Medyka is mentioned only once. It is the first word.")]),
    ]),
    chain("pol_home", "The Flat with the Light On", Nation("POL"), &[Over(G::Years, 8)], &[
        step("bus", "The Coach to Victoria", "people",
            "Every evening at seven a coach leaves the square of a small town in the Holy Cross hills. It takes twenty-six hours to London. In four years it has taken the dentist, both plumbers, the under-nineteen goalkeeper and the entire brass section. The mayor asks for a coach that comes back.",
            &[
                choose("A programme for those who return", "Tax relief, a loan and a stamp. The first applicant is the coach driver.")
                    .pay(5, 18).odds(50, Desk, &[(Over(G::Administration, 78), 9, "the offices answer letters")], &[For(Income, 10, 1500), People(Folk::Professionals, 6), Now(Approval, 4)], &[Now(Approval, -2), Now(Cash, -8)]).mark("pol_return").then("nurse", 600, 1000),
                choose("Let workers come from the east", "The new plumber is from Vinnytsia. He whistles the same song.")
                    .does(&[For(Income, 9, 1400), With("UKR", 7), Mood(Of::Labour, -7), Mood(Of::Business, 5)]).mark("pol_guests").then("nurse", 600, 1000),
                choose("People may go where they like", "They fought for it. The band now has a triangle and a tuba.")
                    .does(&[For(Income, 4, 900), Now(Approval, -3), Mood(Of::Farmers, -3)]).then("nurse", 600, 1000),
            ]),
        step("nurse", "The Ward with Two Nurses", "medic",
            "On the night shift of a district hospital two nurses look after sixty-four beds. One of them has a letter from Oslo in her apron. She has not opened it, she says, because she knows what is in it and her patients can read faces.",
            &[
                choose("Pay every nurse a third more", "She opens the letter in the staff room and reads it out loud, with an accent.")
                    .pay(0, 24).does(&[Now(Administration, 2), People(Folk::Pensioners, 9), Mood(Of::Professionals, 6), For(Income, -5, 1200)]).then("estate", 600, 1000),
                choose("Merge three hospitals into one", "The nights now have six nurses and a forty-minute drive.")
                    .does(&[Now(Administration, 2), Now(Approval, -4), For(Income, 6, 1200), Unrest(3)]).then("estate", 600, 1000),
                choose("A medal", "It is pinned next to the letter.")
                    .does(&[Now(Approval, 1), Mood(Of::Professionals, -6)]).then("estate", 600, 1000),
            ]),
        step("estate", "Forty Square Metres", "buildings",
            "A young couple in Kraków would like to live somewhere other than with her parents. A flat costs fourteen years of their wages. In the block opposite every second flat is dark: bought by a fund, by a dentist in Dublin, by nobody anyone has met. They have begun counting windows in the evening.",
            &[
                choose("The state builds, and rents", "Grey, warm and finished. The architects weep and the tenants do not.")
                    .pay(5, 26).does(&[People(Folk::Workers, 9), Now(Approval, 5), Mood(Of::Business, -6), For(PublicMood, 1, 1200)]),
                choose("Tax the dark windows", "All over town, timers switch on lamps at six.")
                    .pay(15, 0).odds(50, Desk, &[(Did("pol_return"), 9, "the returned dentist speaks up for it")], &[For(Income, 9, 1500), Mood(Of::Civic, 6), Legit(3)], &[Mood(Of::Business, -7), Now(LegislativeSupport, -4)]),
                choose("Hand the keys to those who are loyal", "The windows are lit, and the curtains are drawn.")
                    .only(CLOSED).does(&[Loyal(7), Legit(-5), Mood(Of::Civic, -5)]),
                choose("The market will find a level", "It does. It is on the ninth floor.")
                    .does(&[Mood(Of::Business, 5), People(Folk::Students, -8), For(Income, 4, 900)]),
            ]).echo(&[(Did("pol_guests"), "The plumber from Vinnytsia knows which flats are empty. He has fitted all of the taps."), (Did("pol_return"), "The brass section is back. It has learned to play in tune, and is not forgiven.")]),
    ]).again(20),
];
