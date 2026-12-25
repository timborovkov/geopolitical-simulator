//! Egypt.
//!
//! Background around 1 January 2000: the president had just begun a fourth term and had
//! named no deputy; an emergency law was in force since 1981; a court was about to rule on
//! who counts the votes; the pound was tied to the dollar and dollars were short; one
//! river feeds nearly everyone; and in the south church and mosque often share a square.
//! The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("egy_box", "Judges at the Ballot Box", Nation("EGY"), &[], &[
        step("ruling", "The Court Ruling on Elections", "gavel",
            "The highest court has ruled that judges must supervise every polling station. There are far more stations than judges. The interior minister suggests a loose reading of the ruling, while the judges ask for enough time to carry it out in full.",
            &[
                choose("Vote in stages under full supervision", "The election takes weeks, but a judge is present at every station.")
                    .pay(12, 4).does(&[Legit(7), Now(LegislativeSupport, -6), Mood(Of::Civic, 7), Mood(Of::Security, -5), With("USA", 3)]).mark("egy_chair").then("count", 200, 420),
                choose("Judges only in the cities", "Rural stations stay under the control of local officials.")
                    .does(&[Legit(-2), Mood(Of::CivilService, 4), Mood(Of::Civic, -3)]).then("count", 200, 420),
                choose("Interpret the ruling narrowly", "The ruling party keeps control of the count, and the court feels ignored.")
                    .does(&[Now(LegislativeSupport, 5), Legit(-7), Mood(Of::Civic, -7), Mood(Of::Security, 5)]).mark("egy_lamp").then("count", 200, 420),
            ]),
        step("count", "Independents Win Seats", "chart",
            "In half the districts, the ruling party's official candidates have lost to independents who were party members until recently. Most of these winners now ask to rejoin. The party leadership is divided on how to treat them.",
            &[
                choose("Accept them all back", "The party regains its majority, although voters had rejected its candidates.")
                    .does(&[Now(LegislativeSupport, 7), Legit(-4), Mood(Of::Business, 4)]).then("queue", 700, 1200),
                choose("Let them form their own group", "Parliament gains an independent bloc that may criticise the government.")
                    .pay(8, 0).odds(54, Home, &[(Did("egy_chair"), 11, "voters trust the count")], &[Legit(7), Mood(Of::Civic, 6), Now(Prestige, 3)], &[Now(LegislativeSupport, -7), Mood(Of::CivilService, -4)]).mark("egy_bench").then("queue", 700, 1200),
                choose("Ask why voters turned away", "Commission an honest internal report on the party's unpopularity.")
                    .pay(3, 0).does(&[Now(Administration, 2), Mood(Of::CivilService, -4), Mood(Of::Farmers, 3)]).then("queue", 700, 1200),
            ]),
        step("queue", "Blocked Polling Stations", "eye",
            "In a town in the Delta, police have closed the street to a polling station, and voters are climbing in through a back window. A photograph of an elderly woman on the ladder has been published around the world.",
            &[
                choose("Withdraw the police", "Reopen the station and receive the woman in public as a sign of respect.")
                    .pay(10, 0).odds(57, Circle, &[(Did("egy_bench"), 8, "parliament is used to independents"), (Did("egy_lamp"), -8, "judges were ignored before")], &[Legit(8), Unrest(-7), Mood(Of::Civic, 6)], &[Mood(Of::Security, -9), Now(EliteSupport, -5)]),
                choose("Repair the polling station", "Improve the building without addressing the conduct of the police.")
                    .pay(0, 3).does(&[Legit(1), Mood(Of::Farmers, 2)]),
                choose("Ban voters from using ladders", "Back the police and restrict access to the building further.")
                    .does(&[Mood(Of::Security, 5), Unrest(5), Legit(-5), Now(Prestige, -4)]),
            ]),
    ]),
    chain("egy_heir", "The Question of Succession", Nation("EGY"), &[Over(G::Course, 1)], &[
        step("office", "No Vice President", "crown",
            "The constitution provides for a vice president, but the post has been empty for nineteen years. Foreign visitors have begun to ask who would take over in an emergency. Several senior figures see themselves as candidates.",
            &[
                choose("Appoint a senior general", "The army is reassured, while business leaders are disappointed.")
                    .only(CLOSED).pay(5, 0).does(&[Heir(24), Loyal(6), Mood(Of::Security, 7), Mood(Of::Business, -5)]).mark("egy_general").then("committee", 700, 1200),
                choose("Appoint a younger civilian", "Business welcomes a familiar name, but the generals do not support him.")
                    .only(CLOSED).pay(5, 0).does(&[Heir(18), Mood(Of::Business, 8), Mood(Of::Security, -8), Legit(-4)]).mark("egy_face").then("committee", 700, 1200),
                choose("Write clear succession rules", "Set out in law who takes over and how a successor is chosen.")
                    .only(VOTE).pay(8, 0).does(&[Legit(5), Now(Administration, 2), Mood(Of::Security, -4)]).then("committee", 700, 1200),
                choose("Leave the post empty", "Avoid a conflict now and leave the question open.")
                    .does(&[Legit(-2), Mood(Of::CivilService, 2)]).then("committee", 700, 1200),
            ]),
        step("committee", "The Party Policy Committee", "briefcase",
            "A new policy committee of wealthy businessmen has been set up inside the ruling party. It proposes reforms of water, schools and the party itself. Older ministers fear that it will push them aside.",
            &[
                choose("Give the committee three ministries", "Reform speeds up and business gains, while workers and generals object.")
                    .does(&[For(Income, 12, 1500), Mood(Of::Business, 8), People(Folk::Workers, -8), Mood(Of::Security, -4)]).mark("egy_arrows").then("empty", 1000, 1700),
                choose("Limit it to an advisory role", "The ministries stay in charge, and the committee loses influence.")
                    .does(&[Mood(Of::CivilService, 5), Mood(Of::Business, -5), Now(Administration, -1)]).then("empty", 1000, 1700),
                choose("Let it publish state holdings", "The list would include the army's companies, which the generals want to keep secret.")
                    .pay(10, 0).odds(46, Desk, &[(Did("egy_general"), 8, "the general supports disclosure")], &[Legit(7), For(Income, 10, 1200), Mood(Of::Civic, 5)], &[Mood(Of::Security, -8), Now(EliteSupport, -6)]).then("empty", 1000, 1700),
            ]),
        step("empty", "The President in Hospital", "hourglass",
            "The head of state is being treated in a clinic abroad, officially for a minor illness. Rumours are spreading, share prices are falling, and the army asks for clear information. The government must decide what to tell the public.",
            &[
                choose("Show him live on television", "Prove that he is recovering with a short live broadcast from the clinic.")
                    .odds(63, Luck, &[(Over(G::Legitimacy, 50), 8, "public trust in official statements")], &[Legit(6), Unrest(-5), Now(Approval, 4)], &[Legit(-6), Now(Cash, -10)]),
                choose("Name a deputy at once", "Fill the vacant post to reassure the army and the markets.")
                    .only(CLOSED).pay(12, 0).does(&[Heir(30), Loyal(-5), Legit(5), Now(EliteSupport, -4)]),
                choose("Ban reports on his health", "Newspapers fall silent, but the rumours continue.")
                    .does(&[Legit(-6), Unrest(5), Mood(Of::Security, 5)]),
            ]).echo(&[(Did("egy_face"), "The younger civilian deputy has cancelled several public meetings."), (Did("egy_arrows"), "The policy committee is preparing its own plans for the time after the president.")]),
    ]),
    chain("egy_pound", "The Dollar Shortage", Nation("EGY"), &[], &[
        step("medicine", "Shortages of Medicine", "coins",
            "Pharmacies are running out of imported medicine because banks cannot supply dollars at the official rate. Street dealers have dollars at a higher price. Importers ask the government to choose between the rate and the supply.",
            &[
                choose("Devalue the pound in one step", "Prices rise sharply at once, but exports and dollar supplies recover.")
                    .pay(10, 0).does(&[For(Income, 14, 1600), Now(Approval, -6), People(Folk::Workers, -6), Mood(Of::Business, 5)]).mark("egy_fall").then("oven", 500, 900),
                choose("Lower the rate gradually", "The change is easier to bear, but traders profit by anticipating each step.")
                    .does(&[For(Income, 4, 1200), Mood(Of::Business, -4), Now(Approval, -1)]).then("oven", 500, 900),
                choose("Defend the official rate", "Spend reserves to protect national prestige, while shortages continue.")
                    .does(&[Now(Approval, 4), Now(Cash, -22), Mood(Of::Business, -5), Now(Prestige, 2)]).mark("egy_anthem").then("oven", 500, 900),
            ]),
        step("oven", "Smaller Loaves of Bread", "grains",
            "The official price of bread has not changed, but bakers have been making the loaves smaller. A teacher in Shubra has brought two loaves to the ministry to prove it. Newspapers have taken up the story.",
            &[
                choose("Inspect the bakeries", "Send thousands of inspectors to weigh loaves, some of whom may take bribes.")
                    .pay(5, 5).odds(52, Desk, &[(Over(G::Administration, 45), 8, "a capable administration")], &[Unrest(-7), Legit(5), Mood(Of::Labour, 5)], &[Now(Cash, -8), Legit(-3)]).then("remit", 600, 1100),
                choose("Pay bakers a higher subsidy", "The loaves return to their old size, and the budget carries the cost.")
                    .pay(0, 16).does(&[Unrest(-8), People(Folk::Precarious, 7), For(Income, -5, 900)]).mark("egy_cloth").then("remit", 600, 1100),
                choose("Explain the cost of wheat", "Tell the public about world prices, which few people find convincing.")
                    .does(&[Unrest(5), Now(Approval, -4), Mood(Of::Professionals, 3)]).then("remit", 600, 1100),
            ]),
        step("remit", "Money from Workers Abroad", "envelope",
            "Millions of Egyptians in the Gulf send money home, mostly through private couriers instead of banks. Officials estimate that these sums exceed the income of the Suez Canal. The treasury would like to bring them into the banking system.",
            &[
                choose("Offer attractive bank accounts", "Give workers abroad a simple account with a fair exchange rate.")
                    .pay(8, 4).odds(58, Desk, &[(Did("egy_fall"), 12, "the bank's rate is realistic"), (Did("egy_anthem"), -10, "the official rate is still too high")], &[For(Income, 14, 1800), Now(Cash, 12)], &[Now(Cash, -5), Mood(Of::Business, -3)]),
                choose("Give emigrants a vote", "Reserve seats in parliament for citizens who work abroad.")
                    .pay(8, 0).does(&[Legit(5), Mood(Of::Civic, 5), Now(LegislativeSupport, -4), With("SAU", 3)]),
                choose("Tax private money transfers", "The state gains a little revenue, and many couriers avoid the tax.")
                    .does(&[Now(Cash, 6), People(Folk::Workers, -5), Mood(Of::Farmers, -5)]),
            ]).echo(&[(Did("egy_cloth"), "The teacher in Shubra still checks the size of the loaf each week.")]),
    ]),
    chain("egy_river", "The Waters of the Nile", Nation("EGY"), &[Over(G::Course, 7)], &[
        step("gauge", "Construction Upstream", "waves",
            "The river station near Aswan reports unusual water levels, and satellite pictures confirm building work far upstream in Ethiopia. The ministry of irrigation believes that a large dam is being prepared. The Nile supplies nearly all of Egypt's water.",
            &[
                choose("Send engineers and aid", "Offer technical help to the upstream states and learn about their plans.")
                    .pay(12, 6).does(&[Land("ETH", 8, 2), Land("SDN", 5, 1), Mood(Of::Security, -5), Now(Administration, 1)]).mark("egy_drawings").then("dam", 700, 1200),
                choose("Insist on the existing treaty", "Remind Ethiopia of the 1959 agreement, which it never signed.")
                    .does(&[Land("ETH", -5, 0), Mood(Of::Farmers, 4), Now(Prestige, 1)]).then("dam", 700, 1200),
                choose("Hint at military action", "The warning is popular at home and damages relations upstream.")
                    .does(&[Now(Approval, 5), Land("ETH", -9, 0), Now(Tension, 2), Mood(Of::Security, 6)]).mark("egy_word").then("dam", 700, 1200),
            ]),
        step("dam", "Filling the Reservoir", "drop",
            "The upstream dam is complete. The speed at which its reservoir is filled will decide how much water reaches Egypt. Engineers from both countries have agreed on seven years, but their ministers have broken off the talks.",
            &[
                choose("Resume the engineers' talks", "Accept a seven-year schedule with shared measurements.")
                    .pay(15, 0).odds(55, Abroad, &[(Did("egy_drawings"), 13, "the engineers already work together"), (Did("egy_word"), -10, "earlier threats are remembered")], &[Land("ETH", 12, 4), Region("africa", 4), Legit(4), Now(Tension, -2)], &[Land("ETH", -5, 0), Now(Approval, -4)]).then("field", 700, 1200),
                choose("Take it to the Security Council", "Gain international attention, while the reservoir continues to fill.")
                    .pay(8, 0).does(&[Now(Prestige, 4), Land("ETH", -4, 0), With("RUS", 2)]).then("field", 700, 1200),
                choose("Prepare for less water", "Start saving water at home without waiting for an agreement.")
                    .does(&[Mood(Of::Farmers, -5), Now(FoodCapacity, 2), Legit(1)]).mark("egy_less").then("field", 700, 1200),
            ]),
        step("field", "Limits on Rice Farming", "tractor",
            "Rice needs more water than any other crop, and soil at the end of the canals is turning salty. A decree now limits where it may be planted. Many farmers in the northern Delta ignore it, and local inspectors look away.",
            &[
                choose("Pay farmers to change crops", "Subsidise sugar beet, beans and fruit in place of rice.")
                    .pay(0, 14).does(&[Mood(Of::Farmers, 7), Now(FoodCapacity, 3), For(Income, -4, 900)]),
                choose("Repair drains and reuse water", "Invest in drainage so that water can be used on more than one field.")
                    .pay(5, 10).odds(60, Desk, &[(Did("egy_less"), 10, "preparations began early")], &[Now(FoodCapacity, 6), Mood(Of::Farmers, 5), Science(25)], &[Now(FoodCapacity, -2), Mood(Of::Farmers, -5)]),
                choose("Fine farmers who break the decree", "Enforce the rule strictly, which angers the countryside.")
                    .does(&[Now(Cash, 4), Mood(Of::Farmers, -8), Unrest(4), Now(Administration, 1)]),
            ]),
    ]).again(20),
    chain("egy_square", "Christians and Muslims", Nation("EGY"), &[Over(G::Course, 1)], &[
        step("cloth", "Violence in a Southern Village", "people",
            "A dispute between a Christian shopkeeper and a Muslim customer in a southern village has led to violence. Several shops were burned. Local families are divided, and Christian leaders ask the state to protect them and to punish those responsible.",
            &[
                choose("Prosecute the attackers", "Hold regular trials instead of leaving the matter to village elders.")
                    .pay(10, 3).does(&[Legit(6), People(Folk::Minorities, 9), Mood(Of::Faith, -5), Mood(Of::Security, -4)]).mark("egy_midwife").then("permit", 500, 900),
                choose("Hold a reconciliation meeting", "Leaders of both sides appear together, but nobody is punished.")
                    .does(&[Unrest(-4), People(Folk::Minorities, -4), Now(Prestige, 1)]).then("permit", 500, 900),
                choose("Station troops in the village", "Order returns, although the causes of the conflict remain.")
                    .does(&[Unrest(-6), Mood(Of::Security, 5), People(Folk::Minorities, -6), Legit(-3), Now(Cash, -4)]).mark("egy_battalion").then("permit", 500, 900),
            ]),
        step("permit", "Permits for Church Repairs", "seal",
            "Even small repairs to a church require an official decree and the approval of many offices. A priest has waited years for permission to mend a hall. The imam next door supports his request, and the case has reached the cabinet.",
            &[
                choose("One law for all places of worship", "Apply the same building rules to mosques and churches.")
                    .pay(15, 0).odds(54, Home, &[(Did("egy_midwife"), 12, "the earlier trial was fair"), (Did("egy_battalion"), -6, "troops are still in the village")], &[People(Folk::Minorities, 12), Legit(7), Unrest(-5)], &[Mood(Of::Faith, -8), Unrest(4)]).then("school", 600, 1000),
                choose("Let governors approve repairs", "Shorten the procedure without changing the law.")
                    .does(&[People(Folk::Minorities, 4), Mood(Of::Faith, -2)]).then("school", 600, 1000),
                choose("Quietly tolerate small repairs", "The hall is mended, but the rule stays in force.")
                    .does(&[People(Folk::Minorities, 1), Legit(-1)]).then("school", 600, 1000),
            ]),
        step("school", "Religion Lessons in School", "graduation",
            "Village schools separate Christian and Muslim pupils for religion lessons. A headmaster reports that two friends have asked to attend each other's class. He asks the ministry whether a shared lesson would be possible.",
            &[
                choose("Introduce a shared lesson", "Teach ethics and history to all pupils together, against conservative criticism.")
                    .pay(8, 4).odds(58, Home, &[(Did("egy_midwife"), 8, "local support after the trial")], &[People(Folk::Minorities, 8), Mood(Of::Civic, 7), Unrest(-5)], &[Mood(Of::Faith, -7), Now(Approval, -3)]),
                choose("Provide a separate classroom", "Give the smaller group a proper room and keep the lessons apart.")
                    .pay(0, 2).does(&[People(Folk::Minorities, 2)]),
                choose("Keep the current timetable", "Avoid a dispute with religious leaders, disappointing reformers.")
                    .does(&[Mood(Of::Faith, 4), Mood(Of::Civic, -4)]),
            ]),
    ]).again(20),
];
