//! Turkey.
//!
//! Background around 1 January 2000: prices rose by more than half each year and banks
//! lived on lending to the state; an earthquake in August 1999 had shown how badly many
//! blocks were built; the shooting in the south-east had almost stopped while its
//! questions stayed open; the generals had a seat at the table of government; and Greece
//! and Turkey had begun to help each other after their earthquakes. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("tur_prices", "Inflation and the Banks", Nation("TUR"), &[], &[
        step("menu", "Prices Out of Control", "coins",
            "Prices are rising so quickly that shops and restaurants change them several times a month. Workers ask for higher wages, while lenders and savers ask for a stable currency. The central bank wants to know which goal the government will support.",
            &[
                choose("Stop printing money", "Give the central bank control and accept a painful slowdown.")
                    .pay(10, 0).does(&[For(Income, 14, 1500), Now(Approval, -5), Mood(Of::Labour, -7), Legit(3)]).mark("tur_lock").then("banks", 400, 700),
                choose("Freeze basic prices", "Bread and fuel stay cheap for now, but producers make losses.")
                    .does(&[Now(Approval, 4), For(Income, -9, 900), Mood(Of::Business, -7)]).mark("tur_freeze").then("banks", 400, 700),
                choose("Raise wages every month", "Workers keep up for a while, and prices rise even faster.")
                    .does(&[Mood(Of::Labour, 7), For(Income, -6, 800), People(Folk::Workers, 4), Mood(Of::Professionals, -4)]).then("banks", 400, 700),
            ]),
        step("banks", "A Banking Collapse", "vault",
            "A businessman who owns eleven banks has lent much of their money to his own companies. He has left his offices, and savers are queueing at every branch. The government must act before the panic spreads.",
            &[
                choose("Guarantee every account", "The panic ends, and the state takes on a very large debt.")
                    .does(&[Now(Cash, -40), Unrest(-6), Legit(3)]).then("bill", 500, 900),
                choose("Protect only small savers", "Limit the cost to the treasury and leave wealthy depositors to the courts.")
                    .pay(10, 0).odds(55, Desk, &[(Did("tur_lock"), 14, "the central bank has reserves")], &[Legit(6), Now(Cash, -12), Mood(Of::Labour, 5)], &[Unrest(7), For(Income, -10, 700)]).then("bill", 500, 900),
                choose("Arrest the owner", "Show determination and try to recover some of the missing money.")
                    .odds(50, Luck, &[(Did("tur_freeze"), -8, "officials are busy with price controls")], &[Now(Approval, 6), Now(Cash, 15), Mood(Of::Business, -5)], &[Now(Approval, -4), Legit(-4)]).then("bill", 500, 900),
            ]),
        step("bill", "A New Lira", "coins",
            "The mint proposes to remove six zeros from the currency. Everyday payments would become simpler, but the change will only last if inflation is kept low. The government must decide how far it will go.",
            &[
                choose("Reform with an independent bank", "Issue a new lira and leave interest rates to the central bank.")
                    .pay(15, 6).does(&[For(Income, 10, 1800), Now(Prestige, 4), Legit(4), Now(LegislativeSupport, -4)]),
                choose("Change only the notes", "The new currency is welcome, but the causes of inflation remain.")
                    .does(&[Now(Approval, 4), For(Income, -7, 1200)]),
                choose("Let voters choose the design", "A public vote on the coins makes the reform more popular.")
                    .only(VOTE).pay(5, 4).does(&[Votes(6), Legit(2)]),
                choose("Put today's leader on the coins", "Loyal supporters approve, while critics see a cult of personality.")
                    .only(CLOSED).pay(0, 4).does(&[Loyal(6), Legit(-3), Mood(Of::Civic, -5)]),
            ]).echo(&[(Did("tur_freeze"), "Bakers have reduced the size of loaves because of the price freeze.")]),
    ]),
    chain("tur_village", "Return to the South-East", Nation("TUR"), &[Over(G::Course, 1)], &[
        step("walnut", "Families at the Checkpoint", "grains",
            "A south-eastern village was emptied during the conflict seven years ago. Forty of its families have now arrived at an army checkpoint and ask to go home. The houses are in ruins, and the officer on duty has no orders.",
            &[
                choose("Let them return and rebuild", "Provide building material and end the restrictions on the village.")
                    .pay(5, 10).does(&[Unrest(-8), People(Folk::Minorities, 11), Mood(Of::Security, -5), Legit(4)]).mark("tur_home").then("song", 500, 900),
                choose("Build a new settlement", "House the families near the main road, where the state can watch over them.")
                    .pay(0, 14).does(&[Unrest(-2), People(Folk::Minorities, 3), Now(Administration, 1)]).then("song", 500, 900),
                choose("Refuse for now", "The army keeps control of the area, and resentment grows.")
                    .does(&[Mood(Of::Security, 5), People(Folk::Minorities, -10), Unrest(5)]).mark("tur_gate").then("song", 500, 900),
            ]),
        step("song", "A Song in Kurdish", "music",
            "A bus driver has been arrested for playing a Kurdish song. Two hundred people have gathered outside the police station to protest. The prosecutor asks whether the law on languages should be applied in full.",
            &[
                choose("Allow Kurdish media and lessons", "End the restrictions, which European partners support and the military opposes.")
                    .pay(15, 0).does(&[People(Folk::Minorities, 13), Mood(Of::Civic, 7), With("DEU", 5), With("FRA", 4), Mood(Of::Security, -7)]).mark("tur_song").then("mayor", 600, 1000),
                choose("Drop this case", "The driver goes free, but the law stays unchanged.")
                    .does(&[People(Folk::Minorities, 4), Legit(-1), Mood(Of::Security, -2)]).then("mayor", 600, 1000),
                choose("Apply the law in full", "A prison sentence follows, with protests at home and criticism from Europe.")
                    .does(&[Mood(Of::Security, 6), People(Folk::Minorities, -11), Unrest(5), With("DEU", -5), Legit(-3)]).then("mayor", 600, 1000),
            ]),
        step("mayor", "A Mayor's Bilingual Signs", "scroll",
            "The mayor of a south-eastern town has put up public signs in Turkish and Kurdish. One ministry wants to remove her from office, while another sees her as an example. The cabinet must settle the matter.",
            &[
                choose("Give town halls more powers", "Transfer water, transport and schools to elected local councils.")
                    .pay(20, 0).odds(52, Home, &[(Did("tur_song"), 10, "people are used to Kurdish media"), (Did("tur_home"), 8, "returned families support calm")], &[Unrest(-12), Legit(7), People(Folk::Minorities, 9), Now(Prestige, 5)], &[Now(EliteSupport, -5), Mood(Of::Security, -7)]),
                choose("Tolerate the signs", "Leave the mayor in office without changing the law.")
                    .does(&[Unrest(-2), Mood(Of::Security, -3), People(Folk::Minorities, 3)]),
                choose("Replace her with a trustee", "An official from Ankara takes over the town hall, and unrest grows.")
                    .does(&[Mood(Of::Security, 6), Unrest(8), People(Folk::Minorities, -12), With("DEU", -4), Loyal(3)]),
            ]).echo(&[(Did("tur_gate"), "Families are still waiting at the checkpoint for permission to go home.")]),
    ]),
    chain("tur_ferry", "Greece and Cyprus", Nation("TUR"), &[], &[
        step("rescue", "Help After the Earthquakes", "handshake",
            "After the earthquake in August 1999, Greek rescue teams came to Turkey, and Turkish teams helped Greece three weeks later. Relations have improved since. Rescue workers from both countries suggest a regular ferry across the Aegean.",
            &[
                choose("Run a daily ferry without visas", "Open the route to all travellers, although the military has concerns.")
                    .pay(10, 5).does(&[Land("GRC", 9, 3), Region("europe", 3), Mood(Of::Security, -4)]).mark("tur_ferry_daily").then("rock", 500, 900),
                choose("Run a weekly ferry", "Take a small step while the navy continues its patrols.")
                    .does(&[Land("GRC", 4, 2), Now(Tension, 1)]).then("rock", 500, 900),
                choose("Settle the island dispute first", "Refuse new links until the question of the Aegean islands is resolved.")
                    .does(&[Mood(Of::Security, 5), Land("GRC", -7, 0), Now(Prestige, -1)]).then("rock", 500, 900),
            ]),
        step("rock", "Flags on Two Rocks", "flag",
            "Greek and Turkish flags have been raised on two uninhabited rocks in the Aegean. Both navies have sent a frigate. Television crews are on the scene, and each side waits for the other to leave.",
            &[
                choose("Withdraw ships and flags", "Agree with Athens that both sides leave at the same time.")
                    .pay(15, 0).odds(56, Abroad, &[(Did("tur_ferry_daily"), 14, "regular contact between the two coasts")], &[Now(Tension, -3), Land("GRC", 8, 2), Now(Prestige, 5)], &[Now(Approval, -4), Mood(Of::Security, -6)]).then("table", 600, 1000),
                choose("Keep the frigate in place", "Voters approve, but the risk of a clash increases.")
                    .does(&[Now(Tension, 3), Now(Approval, 4), Land("GRC", -9, 0), With("DEU", -3), Mood(Of::Security, 6)]).mark("tur_frigate").then("table", 600, 1000),
                choose("Send a civilian team", "Remove the flags quietly without the involvement of the navy.")
                    .odds(45, Luck, &[], &[Now(Tension, -2), Now(Approval, 5), Land("GRC", 5, 1)], &[Now(Prestige, -4)]).then("table", 600, 1000),
            ]),
        step("table", "Divided Cyprus", "map",
            "Cyprus has been divided since 1974. The United Nations has presented a plan to reunite the island, and both communities are asked to vote on it. Property and the withdrawal of troops are the most disputed points.",
            &[
                choose("Support the vote", "Encourage Turkish Cypriots to accept the plan.")
                    .pay(25, 0).odds(40, Abroad, &[(Did("tur_ferry_daily"), 10, "contact between Greeks and Turks"), (Did("tur_frigate"), -12, "the naval dispute is remembered")], &[Land("CYP", 12, 6), Region("europe", 6), Now(Prestige, 8), With("DEU", 6)], &[Region("europe", 3), Mood(Of::Security, -7)]),
                choose("Open crossings without a deal", "Let people cross the line while the political question stays open.")
                    .pay(5, 5).does(&[Land("CYP", 6, 3), Mood(Of::Security, -4), Mood(Of::Civic, 4)]),
                choose("Keep the division", "Leave troops and borders as they are, to the disappointment of Europe.")
                    .does(&[Mood(Of::Security, 6), Land("CYP", -6, 0), With("FRA", -5), With("DEU", -3)]),
            ]),
    ]),
    chain("tur_tea", "Growth and Its Costs", Nation("TUR"), &[Over(G::Course, 9)], &[
        step("cranes", "The Building Boom in Istanbul", "buildings",
            "Developers are replacing old quarters of Istanbul with tower blocks. Residents protest every evening against the loss of their homes and open spaces. The government must decide how much to build and on what terms.",
            &[
                choose("Give residents a say", "Plan with the neighbourhood, which slows construction.")
                    .pay(10, 0).does(&[Mood(Of::Civic, 8), Legit(4), Mood(Of::Business, -6), For(Income, -4, 700)]).mark("tur_quarter").then("mine", 600, 1000),
                choose("Build under strict inspection", "Allow new towers but enforce the rules on steel and concrete.")
                    .pay(5, 6).odds(55, Desk, &[(Over(G::Administration, 65), 10, "well-paid inspectors")], &[For(Income, 10, 1200), Mood(Of::Business, 5), Now(Administration, 1)], &[Legit(-5), Mood(Of::Civic, -5)]).then("mine", 600, 1000),
                choose("Approve all the projects", "Growth is rapid, and long-time residents are pushed out.")
                    .does(&[For(Income, 12, 1000), Mood(Of::Business, 7), Mood(Of::Civic, -9), Unrest(4)]).mark("tur_cranes").then("mine", 600, 1000),
            ]),
        step("mine", "A Mining Disaster", "fire",
            "A fire in a coal mine in western Turkey has killed and injured many miners. Survivors say that safety rules were ignored to raise output. The country is in mourning and expects a clear response.",
            &[
                choose("Close every unsafe pit", "Nineteen mines shut, and energy becomes more expensive.")
                    .pay(10, 5).does(&[Legit(8), Mood(Of::Labour, 10), Now(EnergyCapacity, -4), Mood(Of::Business, -6)]).mark("tur_boots").then("glass", 600, 1000),
                choose("Pay generous compensation", "Families receive support, but conditions in the mines do not change.")
                    .pay(0, 10).does(&[Mood(Of::Labour, 3), Now(Approval, 1), Legit(-1)]).then("glass", 600, 1000),
                choose("Call it a risk of the trade", "Mine owners are spared, and the public is outraged.")
                    .does(&[Legit(-8), Mood(Of::Labour, -10), Now(Approval, -5), Mood(Of::Business, 3)]).then("glass", 600, 1000),
            ]),
        step("glass", "Refugees in the Neighbourhood", "people",
            "A family from Aleppo has opened a bakery in Istanbul. Local competitors complain about lower prices, and someone has broken its window. Other neighbours have come to the family's defence.",
            &[
                choose("Grant work and school permits", "Let refugees work legally, despite objections from trade unions.")
                    .pay(10, 12).does(&[Legit(4), For(Income, 7, 1400), Mood(Of::Labour, -5), Land("SYR", 7, 0), With("DEU", 5)]),
                choose("Visit the neighbourhood", "Meet both the refugees and the local shopkeepers to reduce tension.")
                    .odds(56, Home, &[(Did("tur_quarter"), 12, "residents are used to dialogue")], &[Unrest(-6), Now(Approval, 3), Legit(3)], &[Now(Approval, -4), Mood(Of::Labour, -4)]),
                choose("Move refugees to border camps", "Popular with many voters, but condemned by civic groups and Europe.")
                    .does(&[Now(Approval, 5), With("DEU", -5), Mood(Of::Civic, -7), Land("SYR", -7, 0), Legit(-3)]),
            ]).echo(&[(Did("tur_boots"), "Miners' families have thanked the government for closing the unsafe pits."), (Did("tur_cranes"), "New tower blocks now surround the old quarter on every side.")]),
    ]).again(20),
];
