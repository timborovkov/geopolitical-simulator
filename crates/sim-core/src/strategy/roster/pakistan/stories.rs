//! Pakistan.
//!
//! Background around 1 January 2000: a general had taken power in October 1999, courts
//! and assemblies waited to hear what they were now for; about half of the revenue went
//! to creditors; four in ten adults could read; canals from the nineteenth century
//! watered most of the harvest; dozens of army firms made cement and cereals; and at the
//! line of control in Kashmir soldiers faced each other on glaciers. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("pak_oath", "The Oath", Nation("PAK"), &[], &[
        step("judges", "Thirteen Chairs", "scales",
            "The judges of the highest court are asked to swear a new oath. It leaves out one word: constitution. Six have sent word that they have a cold. The clerk has laid out thirteen pens and asks how many chairs he should put out tomorrow.",
            &[
                choose("The old oath, with the old word", "It is read aloud. Somebody in the back row weeps, quite undignified.")
                    .pay(10, 0).does(&[Legit(8), Mood(Of::Professionals, 7), With("GBR", 4), Loyal(-6)]).mark("pak_old_oath").then("three", 400, 700),
                choose("The new oath, for whoever is healthy", "Seven chairs are used. The other six are carried out by daylight.")
                    .does(&[Loyal(5), Legit(-6), Mood(Of::Professionals, -8), Now(EliteSupport, 3)]).mark("pak_new_oath").then("three", 400, 700),
                choose("No oath for now", "The pens are collected. One is missing.")
                    .does(&[Legit(-2), Now(Administration, -1), Mood(Of::Civic, 2)]).then("three", 400, 700),
            ]),
        step("three", "Three Years", "calendar",
            "The court has decided. Necessity is a law of its own, it says, but it has an expiry date: three years. The adviser on constitutional matters has brought two drafts. The thin one names a day for elections. The thick one explains the word day.",
            &[
                choose("Name the day", "It is a Thursday in October. The printers are booked.")
                    .pay(15, 0).does(&[Legit(9), With("USA", 6), With("GBR", 6), Mood(Of::Civic, 7), Loyal(-7)]).mark("pak_day").then("uniform", 600, 1000),
                choose("Ask the people whether they are content", "One question, one box, and the answer yes is printed first.")
                    .only(CLOSED).pay(0, 8).odds(46, Home, &[(Over(G::Approval, 55), 14, "you are popular in the bazaars"), (Did("pak_new_oath"), -8, "the lawyers are watching the count")], &[Loyal(7), Now(Approval, 4)], &[Legit(-9), With("USA", -4)]).then("uniform", 600, 1000),
                choose("Read out the thick draft", "On page forty the radio fades to music.")
                    .does(&[Legit(-5), Loyal(4), Mood(Of::Professionals, -5)]).then("uniform", 600, 1000),
            ]),
        step("uniform", "The Tailor", "medal",
            "The tailor of the garrison has two orders from your office, one for a new dress uniform and one for a black coat of the kind worn by presidents. He has cloth for both and time for one. He would never ask. But he has asked.",
            &[
                choose("The coat", "The uniform goes into a glass case. The case has a small key.")
                    .pay(10, 0).odds(54, Home, &[(Did("pak_day"), 12, "you named the day yourself")], &[Legit(10), Now(Prestige, 6), With("all", 2)], &[Loyal(-12), Legit(4)]),
                choose("The uniform", "The medals are heavy. One does get used to it.")
                    .does(&[Loyal(8), Legit(-6), Mood(Of::Civic, -6), With("GBR", -4)]),
                choose("Both, for alternate days", "The guards at the gate no longer know whether to salute or bow.")
                    .does(&[Now(Administration, -2), Now(EliteSupport, 3), Legit(-1)]),
            ]).echo(&[(Did("pak_old_oath"), "The judge with the old oath now lives next door to the tailor. They speak about cloth.")]),
    ]),
    chain("pak_glacier", "The Highest Battlefield", Nation("PAK"), &[], &[
        step("glacier", "Six Thousand Metres", "flag",
            "On a glacier north of the last line on the map, soldiers of two armies have faced each other since 1984. The cold kills more of them than the enemy does. A captain has written home that he hears the others cough at night, and that lately he has begun to recognise them.",
            &[
                choose("Offer a joint withdrawal", "Both sides leave on the same morning, and somebody takes the kettle.")
                    .pay(20, 0).odds(42, Abroad, &[(Cool(At::Kashmir, 50), 12, "the line has been quiet")], &[Heat(At::Kashmir, -14), With("IND", 10), Now(Prestige, 6)], &[Loyal(-5), Mood(Of::Security, -7)]).mark("pak_kettle").then("letterbox", 500, 900),
                choose("Better tents, better boots", "Italian ones. The captain sends a photograph of his toes: complete.")
                    .pay(0, 10).does(&[Mood(Of::Security, 6), Now(Readiness, 3)]).then("letterbox", 500, 900),
                choose("Take the next ridge", "It is two hundred metres higher, and the view is of the next one.")
                    .does(&[Heat(At::Kashmir, 12), With("IND", -9), Loyal(5), Now(Tension, 3)]).mark("pak_ridge").then("letterbox", 500, 900),
            ]),
        step("letterbox", "A Letter Takes Eleven Weeks", "envelope",
            "A village on this side of the river writes to a village on the other side. The river is forty metres wide. The letter travels by way of Lahore, Delhi and Srinagar, is read by nine officials, and arrives after eleven weeks. It is an invitation to a wedding that took place in the third week.",
            &[
                choose("A bridge, open on Mondays", "On the first Monday two hundred people come. One has brought the wedding cake, or what is left.")
                    .pay(15, 5).odds(50, Abroad, &[(Did("pak_kettle"), 14, "the two staffs have learned to telephone"), (Did("pak_ridge"), -14, "nobody has forgotten the ridge")], &[Heat(At::Kashmir, -16), With("IND", 12), People(Folk::Minorities, 8), Legit(4)], &[With("IND", -4), Mood(Of::Security, -6)]).mark("pak_bridge").then("cricket", 600, 1000),
                choose("Let the shepherds carry the post", "They have been doing it for forty years. Now it is allowed.")
                    .does(&[Heat(At::Kashmir, -5), With("IND", 3), Mood(Of::Security, -5)]).then("cricket", 600, 1000),
                choose("Read more slowly", "Security has its reasons, and reasons have forms.")
                    .does(&[Loyal(3), Mood(Of::Civic, -4), Heat(At::Kashmir, 4)]).then("cricket", 600, 1000),
            ]),
        step("cricket", "The Last Over in Lahore", "star",
            "For the first time in years their team is playing here. Forty thousand in the stadium, a hundred thousand outside it. The taxi drivers refuse money from the guests. In the last over four runs are missing. Two chairs in the front row are empty; one of them is yours.",
            &[
                choose("Go, and invite him to the other chair", "They win by one wicket. Forty thousand people stand up and applaud them.")
                    .pay(15, 0).odds(58, Abroad, &[(Did("pak_bridge"), 12, "the bridge has made it easy to say yes")], &[With("IND", 14), Heat(At::Kashmir, -14), Now(Approval, 6), Now(Prestige, 5)], &[Now(Approval, -3), Mood(Of::Security, -5)]),
                choose("Go alone and shout for your own", "Four runs off the last ball. Your voice is gone for a week.")
                    .does(&[Now(Approval, 5), With("IND", -3), For(Income, -3, 200)]),
                choose("Let them play behind closed gates", "The taxi drivers listen to the radio with the engine off.")
                    .does(&[Mood(Of::Security, 4), Now(Approval, -5), With("IND", -5)]),
            ]),
    ]),
    chain("pak_bakery", "The Army's Bakery", Nation("PAK"), &[Over(G::Years, 1)], &[
        step("cornflakes", "Cornflakes with Epaulettes", "package",
            "An auditor has made a list of the firms that belong to the army's foundations. Cement, fertiliser, a bank, a bakery, cornflakes. They pay little tax and lose few tenders. The auditor has asked for early retirement, preferably abroad.",
            &[
                choose("Tax them like everybody else", "The cornflakes become four percent dearer. In the officers' mess nobody speaks at breakfast.")
                    .pay(20, 0).odds(48, Desk, &[(Over(G::Administration, 60), 10, "the tax office has found its own files")], &[For(Income, 14, 1600), Legit(7), Mood(Of::Business, 6)], &[Loyal(-9), Now(EliteSupport, -4)]).mark("pak_tax").then("plot", 500, 900),
                choose("Publish the list and nothing else", "It is reprinted eleven times. The bakery sells out.")
                    .does(&[Legit(4), Mood(Of::Civic, 5), Loyal(-5)]).then("plot", 500, 900),
                choose("Add a petrol station to the list", "And a housing estate, with lawns.")
                    .does(&[Loyal(7), Mood(Of::Business, -6), Legit(-4), Now(Cash, 8)]).mark("pak_lawns").then("plot", 500, 900),
            ]),
        step("plot", "Fifty Acres and a Tube Well", "grains",
            "A brigadier retires, and as thanks he receives fifty acres of canal land. On the land live sixty families who have been tilling it for a century as tenants of the army. They have painted a sentence on the wall: ownership or death. The brigadier only wanted to grow oranges.",
            &[
                choose("The fields belong to those who till them", "The brigadier is given a balcony, with one orange tree.")
                    .pay(15, 10).does(&[Unrest(-8), Mood(Of::Farmers, -5), People(Folk::Farmers, 10), Legit(6), Loyal(-6)]).mark("pak_fields").then("river", 600, 1000),
                choose("Half the harvest, on paper, with a stamp", "The paper is new. The half is the old one.")
                    .does(&[Unrest(-2), People(Folk::Farmers, 2), Loyal(1), Legit(-1)]).then("river", 600, 1000),
                choose("Surround the villages", "No milk comes out, no medicine goes in. After three months the brigadier says he no longer likes oranges.")
                    .does(&[Unrest(9), Legit(-7), Infamy(4), Loyal(5), People(Folk::Farmers, -11)]).then("river", 600, 1000),
            ]),
        step("river", "The Last Village on the River", "waves",
            "Where the great river used to meet the sea, the sea now meets the river, forty kilometres inland. The fishermen of the last village have brought a bucket. It is salt water, and it comes from their well. Upstream they say that a drop which reaches the sea is a drop wasted.",
            &[
                choose("Guarantee the delta its share", "Punjab shouts, Sindh weeps, and in the bucket something is swimming.")
                    .pay(25, 5).odds(47, Desk, &[(Did("pak_fields"), 10, "the farmers have reason to believe you")], &[Unrest(-9), Legit(8), Now(FoodCapacity, 3)], &[Mood(Of::Farmers, -8), Now(FoodCapacity, -3)]),
                choose("Line the canals and share what is saved", "Concrete for forty thousand kilometres. The frogs lodge a complaint.")
                    .pay(5, 24).does(&[Now(FoodCapacity, 7), Mood(Of::Farmers, 5), Plant(Good::Machinery, 1)]),
                choose("Move the village", "Every family gets a plot, a pump and a view of a car park.")
                    .does(&[Now(Cash, -5), Unrest(4), People(Folk::Minorities, -5), Legit(-2)]),
            ]).echo(&[(Did("pak_lawns"), "On the way here the fishermen passed the new estate. The lawns were being watered."), (Did("pak_tax"), "The bakery now pays tax, and has put the receipt in the window.")]),
    ]),
    chain("pak_channels", "Sixty Channels", Nation("PAK"), &[Over(G::Years, 8)], &[
        step("anchor", "Shouting After the Nine O'Clock News", "megaphone",
            "There used to be one channel, on which a man with a moustache read out who had received whom. Now there are sixty, and all of them are shouting. Yesterday a presenter asked a general, live, how much his house had cost. There was a silence of nine seconds. It has been watched eleven million times.",
            &[
                choose("Answer the question", "The figure is large. The presenter thanks him and shouts at somebody else.")
                    .pay(10, 0).does(&[Legit(7), Mood(Of::Civic, 7), Loyal(-6), Now(Approval, 2), Mood(Of::Security, -5)]).mark("pak_house").then("load", 500, 900),
                choose("A friendly word with the owners", "The advertising for cement disappears from one of the sixty.")
                    .does(&[Loyal(4), Mood(Of::Civic, -6), Legit(-3)]).then("load", 500, 900),
                choose("Take him off the air", "He goes on speaking in a car park, with a loudspeaker. The car park is full.")
                    .does(&[Loyal(6), Legit(-7), Unrest(6), With("USA", -4), Mood(Of::Professionals, -6)]).mark("pak_dark").then("load", 500, 900),
            ]),
        step("load", "Sixteen Hours", "lightning",
            "In Faisalabad the power is off for sixteen hours a day. The looms stand still, the weavers sit on the railway line and the students learn by the light of their telephones, as long as those last. The power stations have oil for four days, because nobody pays anyone: the mills do not pay, the ministries do not pay, and the state pays least of all.",
            &[
                choose("Pay off the whole chain in one night", "In the morning every light is on. The debt begins again at noon.")
                    .pay(0, 34).does(&[Unrest(-9), For(Income, 6, 600), Mood(Of::Labour, 7)]).then("girl", 600, 1000),
                choose("Cut off whoever does not pay, ministries first", "In the Ministry of Power there are candles on the desks.")
                    .pay(15, 0).odds(47, Desk, &[(Did("pak_house"), 10, "you have already paid your own bill in public")], &[Now(EnergyCapacity, 9), Legit(6), Now(Administration, 2)], &[Now(EliteSupport, -5), Unrest(5)]).mark("pak_candles").then("girl", 600, 1000),
                choose("Panels, batteries and no more grid", "The bazaar has been selling them for years. Now the state is a customer.")
                    .pay(5, 16).does(&[Now(EnergyCapacity, 5), Mood(Of::Business, 4), Now(Administration, -1)]).then("girl", 600, 1000),
                choose("Announce a commission", "It meets by daylight.")
                    .does(&[Unrest(7), Mood(Of::Labour, -7), Now(Approval, -4)]).then("girl", 600, 1000),
            ]),
        step("girl", "The Seat by the Window", "book",
            "In a valley in the north the armed men have been driven out, or have gone to sleep, nobody knows for certain. The girls' school is open again. In the third row the seat by the window stays empty. The girls ask whether they may leave it so, and whether the school bus could have a different driver every day.",
            &[
                choose("A guard at every school in the valley", "The guard is somebody's uncle and learns to read in passing.")
                    .pay(5, 14).does(&[Legit(5), People(Folk::Students, 8), Mood(Of::Security, 3), Science(30), With("GBR", 4)]),
                choose("A thousand schools like this one", "The builders come from the next valley, and bring their daughters.")
                    .pay(20, 26).odds(54, Desk, &[(Did("pak_candles"), 10, "bills are being paid")], &[Science(90), People(Folk::Farmers, 9), Now(Prestige, 6), Legit(6)], &[Now(Approval, -3), Mood(Of::Faith, -7)]),
                choose("Teach them at home, for the time being", "The window seat stays empty. Soon all of them do.")
                    .does(&[Mood(Of::Faith, 5), Legit(-6), People(Folk::Students, -8), Mood(Of::Civic, -7)]),
            ]).echo(&[(Did("pak_dark"), "The presenter from the car park has come too. He asks the girls questions, and does not shout.")]),
    ]).again(20),
];
