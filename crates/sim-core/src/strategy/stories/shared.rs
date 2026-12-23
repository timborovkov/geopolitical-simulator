//! Stories any government can live through, whatever its system. All authored fiction:
//! no attack, illness or disaster here retells a real one, and no group is blamed.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("any_attack", "A Morning in the Capital", System(ANY), &[Over(G::Years, 1)], &[
        step("smoke", "Smoke over the Central Station", "warning",
            "At twenty past eight, in the busiest quarter of an hour of the week, something exploded in the central station. The hospitals are calling in everyone who can stand. Telephones ring in coats that nobody picks up. The whole country is looking at a door through which you will come out in ten minutes.",
            &[
                choose("Speak about the dead", "By name, as far as the names are known. Nothing else today.")
                    .does(&[Legit(6), Now(Approval, 3), Unrest(-3)]).mark("any_calm").then("cell", 60, 140),
                choose("Promise hard measures", "It is what people want to hear at noon. What it will mean by evening is unclear.")
                    .odds(55, Home, &[], &[Now(Approval, 4), Mood(Of::Security, 7)], &[Unrest(6), Legit(-3), People(Folk::Minorities, -6)]).then("cell", 60, 140),
                choose("Go to the hospital first", "Without a statement. The statement is a nurse in the background who nods.")
                    .does(&[Legit(4), Now(Approval, 2)]).mark("any_calm").then("cell", 60, 140),
            ]),
        step("cell", "Four Names on a Board", "detective",
            "The investigators have four names, a rented flat and a motive that is as small as a grudge and as large as an ideology. There is no army behind it and no country. There is an angry public, a frightened minority and a draft law that has been waiting in the drawer for years.",
            &[
                choose("Try them in open court", "Every piece of evidence, every defence, every tedious hour of it.")
                    .pay(10, 3).odds(68, Desk, &[(Did("any_calm"), 8, "the public is patient")], &[Legit(8), Now(Prestige, 4), Mood(Of::Civic, 6)], &[Legit(-4), Mood(Of::Security, -5)]).then("stone", 300, 420),
                choose("Pass the law from the drawer", "Longer detention, more microphones, fewer questions.")
                    .does(&[For(Covert, 12, 1500), Mood(Of::Security, 8), Mood(Of::Civic, -9), Legit(-3)]).mark("any_drawer").then("stone", 300, 420),
                choose("Reform the services that missed it", "Two offices knew half each. They share a car park.")
                    .pay(10, 8).does(&[Now(Administration, 2), Mood(Of::Security, -4), For(Covert, 8, 1200)]).then("stone", 300, 420),
                choose("Leave it to the police", "They are good at their job, when they are left to it.")
                    .does(&[Legit(1)]).then("stone", 300, 420),
            ]),
        step("stone", "One Year Later", "people",
            "On the anniversary the families have asked for no politicians and no band. They want a stone with the names on it, and an answer to a letter that they sent to three ministries. It asks what has become better.",
            &[
                choose("Answer the letter, line by line", "It takes a whole night. Some of the lines are admissions.")
                    .does(&[Legit(6), Mood(Of::Civic, 5)]),
                choose("Compensation, treatment, a school named after the youngest", "Late, and then all at once.")
                    .pay(0, 5).does(&[Legit(5), Now(Approval, 2), People(Folk::Clerks, 4)]),
                choose("Send a wreath", "The families lay it beside the stone, not in front of it.")
                    .does(&[Legit(-2)]),
            ]).echo(&[(Did("any_drawer"), "The emergency law was meant to last for six months. Nobody can remember who was supposed to end it.")]),
    ]).again(11).driven(&[(Over(G::Tension, 35), 8), (Over(G::Unrest, 30), 6)]),
    chain("any_illness", "The State of Your Health", System(ANY), &[Over(G::Years, 6), Over(G::Office, 4)], &[
        step("doctor", "The Doctor Closes the Door", "medic",
            "The doctor has closed the door himself. That is never good. He speaks of months of treatment, of good chances and of the word rest, which he stresses twice. Outside sit two advisers with the statement already drafted. It says: a cold.",
            &[
                choose("Tell the country the truth", "In two sentences. The second one is a joke. It is quite good.")
                    .odds(70, Home, &[], &[Legit(7), Now(Approval, 5)], &[Loyal(-7), Now(EliteSupport, -4), Now(LegislativeSupport, -3)]).mark("any_candid").then("deputy", 90, 200),
                choose("Say that it is a cold", "A long one. By the third week everybody in the country is a physician.")
                    .odds(45, Circle, &[], &[Loyal(3), Now(Influence, 5)], &[Legit(-8), Loyal(-6), Now(Prestige, -4)]).then("deputy", 90, 200),
                choose("Announce an extended working holiday", "It is nearly true. There will be files.")
                    .does(&[Legit(-2), Now(Influence, -10)]).then("deputy", 90, 200),
            ]),
        step("deputy", "Someone Is Sitting in Your Chair", "crown",
            "Your deputy has been running the meetings. Only provisionally, everyone says. The meetings are shorter, the coffee is better and two decisions were taken that you had been putting off for years. You are reading about it in bed.",
            &[
                choose("Settle in writing who takes over", "In a sealed envelope, with three witnesses who can keep a secret. You look for the third one for a long time.")
                    .pay(15, 0).does(&[Heir(22), Legit(4), Now(LegislativeSupport, 3)]).mark("any_envelope").then("return", 120, 260),
                choose("Let the people settle it when the time comes", "That is what elections are for. The deputy practises a face for the event that he loses.")
                    .only(VOTE).does(&[Legit(4), Mood(Of::Civic, 3), Now(LegislativeSupport, -2)]).then("return", 120, 260),
                choose("Have the files brought to your bed", "All of them. The nurse now has a security clearance.")
                    .only(CLOSED).odds(52, Circle, &[], &[Loyal(7)], &[Loyal(-7), Heir(-6)]).then("return", 120, 260),
                choose("Rest", "The country carries on. It is a little insulting.")
                    .does(&[Now(Administration, 1), Now(Influence, -5)]).then("return", 120, 260),
            ]),
        step("return", "Back at the Desk", "star",
            "The doctor says yes. He says it with a hand gesture that also means maybe. On the desk lies a stack of get-well cards, one of them from an opponent, handwritten. It says that things are dull without you.",
            &[
                choose("Hand over part of the work for good", "You keep the big questions. It turns out that there are four of them.")
                    .pay(10, 0).does(&[Now(Administration, 3), Heir(10), Legit(3)]),
                choose("Spend the scare on a health law", "Now you know how long the corridors are.")
                    .pay(5, 18).odds(66, Home, &[(Did("any_candid"), 10, "the country went through it with you")], &[Legit(6), People(Folk::Pensioners, 7), For(PublicMood, 2, 1500)], &[Now(LegislativeSupport, -4)]),
                choose("Carry on as before", "The doctor takes his hat.")
                    .does(&[Now(Influence, 10), Loyal(2), Heir(-6)]),
            ]).echo(&[(Did("any_envelope"), "The envelope is in the safe. Strangely, one works more easily beside it.")]),
    ]).again(15).driven(&[(Over(G::Office, 9), 8)]),
    chain("any_river", "The River Is Rising", System(ANY), &[], &[
        step("gauge", "The Old Man at the Gauge", "waves",
            "For forty years an old man has read the river gauge every morning and rung up a clerk. This morning he has not rung. He has come. The mark he points to has been under water only once, and that was before there were three hundred thousand people living behind it.",
            &[
                choose("Evacuate tonight", "Buses, boats, dogs, grandmothers. If the wave fails to come, they will laugh at you until winter.")
                    .pay(0, 10).odds(72, Desk, &[], &[Legit(9), Now(Approval, 4)], &[Now(Approval, -3)]).mark("any_buses").then("mud", 60, 160),
                choose("Raise the dykes with sandbags", "Eleven thousand volunteers in a chain. Professors next to pickpockets.")
                    .odds(52, Desk, &[(Happy(Of::Civic, 55), 8, "people turn up when they are called")], &[Now(Approval, 5), Legit(5), Mood(Of::Civic, 6)], &[Now(Approval, -4), Legit(-5), Now(Cash, -10)]).won("dyke", 300, 600).lost("mud", 60, 160),
                choose("Wait for the official forecast", "It comes at noon. So does the river.")
                    .does(&[Legit(-7), Now(Approval, -4), Now(Cash, -14), Now(FoodCapacity, -3)]).then("mud", 60, 160),
            ]),
        step("mud", "Mud to the First Floor", "house",
            "The water has gone and has left the mud. Whole streets have put their furniture outside: wet pianos, wet photographs, a wet wedding dress on a hanger. An insurance man is walking from door to door and shakes his head in advance.",
            &[
                choose("The state pays, without forms", "A cheque for every household, tomorrow. The auditors take their tablets.")
                    .pay(0, 18).does(&[Legit(7), Now(Approval, 4), People(Folk::Precarious, 7)]).then("dyke", 400, 700),
                choose("Loans without interest", "Fair, cheap and with forms.")
                    .pay(0, 6).odds(60, Desk, &[], &[Legit(4), For(Income, 4, 900)], &[Legit(-4), People(Folk::Precarious, -5)]).then("dyke", 400, 700),
                choose("Send the army with shovels", "A recruit carries the wedding dress to a line and hangs it in the sun.")
                    .does(&[Mood(Of::Security, 6), Now(Approval, 1), Now(Readiness, -3)]).then("dyke", 400, 700),
            ]),
        step("dyke", "Where the River Wants to Go", "map",
            "An engineer has laid an old map over a new one. The houses that were under water stand where there used to be meadows named after geese. She says that one can build a higher wall, or give the river its geese back. She has a preference.",
            &[
                choose("Give the meadows back to the river", "Four thousand families must move. You will have to look each of them in the eye.")
                    .pay(20, 18).does(&[Now(FoodCapacity, 2), Mood(Of::Civic, 8), Legit(3), Mood(Of::Farmers, -5), For(Income, 7, 2200)]),
                choose("A higher wall", "Concrete, on schedule, with a cycle path on top.")
                    .pay(0, 20).does(&[Now(Approval, 3), Mood(Of::Labour, 5), Plant(Good::Steel, 1)]),
                choose("Give the old man at the gauge an assistant", "It is something. He teaches her to read the river's face.")
                    .does(&[Now(Approval, 1), Legit(-1)]),
            ]).echo(&[(Did("any_buses"), "The people of the lower town still nod to you, because of the buses.")]),
    ]).again(9),
    chain("any_archive", "The Locked Archive", System(ANY), &[Over(G::Years, 3)], &[
        step("key", "A Key in an Envelope", "lock",
            "A retired archivist has died and left you a key. It fits a room in the cellar of the Interior Ministry that is on no plan. In it stand shelves with files from a time about which people lower their voices. The youngest victim in them would be sixty today. So would the youngest perpetrator.",
            &[
                choose("Open the room to everybody", "Reading desks, lamps and somebody who knows how to console people.")
                    .pay(20, 3).does(&[Legit(8), Mood(Of::Civic, 9), Now(EliteSupport, -5), Loyal(-6), Unrest(3)]).mark("any_opened").then("name", 400, 800),
                choose("A commission of historians", "Three years, five volumes and a summary that people will quote without having read.")
                    .pay(5, 2).does(&[Legit(4), Mood(Of::Professionals, 4)]).then("name", 400, 800),
                choose("Lock it again", "You put the key into the desk. It is a small key. The drawer closes badly from then on.")
                    .does(&[Loyal(4), Now(EliteSupport, 3), Mood(Of::Civic, -5)]).then("name", 400, 800),
            ]),
        step("name", "A Name You Know", "scroll",
            "One name in the files has a street, a school and a bust in your anteroom. Beside it, in a clear hand, stand forty other names, and what was done with them. The granddaughter of one of them teaches in that very school. She found it out on Thursday.",
            &[
                choose("Rename the school after the forty", "The new sign is so long that children learn to read from it.")
                    .pay(10, 0).odds(63, Home, &[(Did("any_opened"), 10, "everybody has been able to read the files")], &[Legit(8), Mood(Of::Civic, 8), People(Folk::Minorities, 6)], &[Mood(Of::Faith, -5), Unrest(4), Legit(2)]),
                choose("Keep the name, and put the truth next to it", "On a plate of the same size. That was the longest discussion.")
                    .does(&[Legit(4), Mood(Of::Faith, -2)]),
                choose("Remove the bust and hope nobody asks", "A pale rectangle stays on the wall. Every visitor asks.")
                    .does(&[Legit(-3)]),
            ]),
    ]).again(16),
    chain("any_line", "The Bridge That Needs a Name", System(ANY), &[Over(G::Years, 5), Peace], &[
        step("strait", "One Kilometre of Water", "boat",
            "On one side of the estuary there are jobs, on the other there are flats. Between them runs a ferry that breaks down when it rains. For ninety years there have been plans for a bridge. The best of them is a watercolour.",
            &[
                choose("Build it, large and beautiful", "The architect says that it will look like a harp. The accountant hears a different instrument.")
                    .pay(5, 30).odds(52, Desk, &[], &[For(Income, 16, 2400), Now(Prestige, 6), Now(Approval, 3)], &[Now(Cash, -18), For(Income, 8, 1800), Legit(-3)]).then("toll", 700, 1200),
                choose("Build it, plain", "Two piers, one roadway, no harp.")
                    .pay(0, 18).does(&[For(Income, 10, 2400), Now(Approval, 1), Plant(Good::Steel, 1)]).then("toll", 700, 1200),
                choose("Two new ferries", "They are called Patience and Patience II.")
                    .pay(0, 3).does(&[For(Income, 3, 1500)]),
                choose("Hang the watercolour in the ministry", "It has always looked good there.")
                    .does(&[Now(Approval, -1)]),
            ]),
        step("toll", "The Opening", "flag",
            "The bridge stands. The first person to cross was not a minister but a nurse who was late for work and simply went. There is a photograph of it. Now the bridge needs a name, a toll and a decision about the ferryman.",
            &[
                choose("Name it after the ferryman, and no toll", "He cuts the ribbon with the knife he used for ropes.")
                    .does(&[Now(Approval, 4), Legit(4), For(Income, -4, 1200)]),
                choose("Toll, until it is paid off", "Honest arithmetic, with a barrier.")
                    .does(&[Now(Cash, 14), People(Folk::Workers, -4)]),
                choose("Name it after yourself", "The nurse on the photograph is cropped out. It is a good photograph otherwise.")
                    .odds(40, Circle, &[(Ruled(CLOSED), 15, "it is the custom here")], &[Now(Prestige, 4), Loyal(5)], &[Now(Approval, -4), Legit(-4)]),
            ]),
    ]).again(14),
];
