//! The United States, Brazil and Cuba.
//!
//! Background around 1 January 2000: the United States ran a budget surplus, imported
//! more than half its oil, had tens of millions of people without health insurance and
//! was losing factory towns to cheaper imports. Brazil held one of the world's most
//! unequal land registers, most of the Amazon, a power system that depends on rain and
//! a large foreign debt. Cuba lived with an embargo, two currencies, old sugar mills
//! and an economy that had shrunk by about a third after 1990. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- United States -----------------------------------------------------------
    chain("usa_surplus", "What to Do with a Surplus", Nation("USA"), &[], &[
        step("jar", "The Jar on the Counter", "coins",
            "For the first time in a generation the federal government takes in more than it spends. Nobody in the room has practice with this. The economists speak of paying off the whole debt. A senator has already named three bridges after himself.",
            &[
                choose("Give it back in tax cuts", "It is their money. They would like it before November.")
                    .does(&[Votes(10), Mood(Of::Business, 8), For(Income, -10, 1800), People(Folk::Owners, 5)]).mark("usa_taxcut").then("bill", 700, 1100),
                choose("Put it aside for pensions", "Lock it in a box, and tell everybody about the box.")
                    .pay(20, 0).does(&[People(Folk::Pensioners, 7), Legit(4), For(Income, 4, 1800)]).mark("usa_box").then("bill", 700, 1100),
                choose("Fix the bridges", "Including, unavoidably, the senator's.")
                    .pay(5, 20).does(&[For(Income, 8, 2200), Mood(Of::Labour, 6)]).then("bill", 700, 1100),
            ]),
        step("bill", "The Jar Is Empty", "warning",
            "It turns out a surplus is a season, not a climate. The budget office has sent over a chart with a line that crosses another line. The Speaker would like to discuss whose fault the line is.",
            &[
                choose("A grand bargain", "Taxes from one side, cuts from the other, courage from neither.")
                    .pay(30, 0).odds(42, Circle, &[(Did("usa_box"), 12, "both sides voted for the box"), (Did("usa_taxcut"), -6, "nobody gives back a tax cut")], &[For(Income, 14, 2200), Legit(6), Now(LegislativeSupport, 4)], &[Now(LegislativeSupport, -7), Now(Approval, -2)]).then("ceiling", 800, 1300),
                choose("Borrow; the world is lending", "Beijing and Tokyo buy the paper and never mention it. Yet.")
                    .does(&[Now(Cash, 25), For(Income, -8, 1800), With("CHN", 2), With("JPN", 2)]).mark("usa_borrow").then("ceiling", 800, 1300),
                choose("Cut quietly where nobody votes", "Weather buoys, rural clinics, the people who inspect bridges.")
                    .does(&[For(Income, 5, 1200), Now(Administration, -2), People(Folk::Precarious, -5)]).then("ceiling", 800, 1300),
            ]),
        step("ceiling", "Midnight on the Hill", "clock",
            "Congress must vote to pay for what Congress has already bought. It would rather not. National parks are closing, and a panda has become a political symbol.",
            &[
                choose("Refuse to negotiate over old bills", "Wait. Watch the panda.")
                    .odds(55, Circle, &[(Over(G::Approval, 55), 8, "the public blames the other end of the avenue")], &[Legit(4), Votes(8)], &[Now(Approval, -4), For(Income, -8, 360), Now(Prestige, -4)]),
                choose("Trade something for it", "A pipeline, a park and somebody's nephew at the Export Bank.")
                    .pay(20, 0).does(&[Now(LegislativeSupport, 4), Mood(Of::Civic, -5)]),
                choose("Ask the voters for a different Congress", "They have sent you one before.")
                    .does(&[Now(LegislativeSupport, -5), Votes(3), Legit(-2)]),
            ]).echo(&[(Did("usa_borrow"), "The creditors have begun to send observers. They take notes, politely.")]),
    ]),
    chain("usa_gasoline", "Cheap Gasoline", Nation("USA"), &[Over(G::Years, 1)], &[
        step("pump", "The Number on the Sign", "drop",
            "Americans will forgive a president almost anything except the number on the sign at the filling station. It has gone up again. Your pollster has started driving a bicycle, and wants credit for it.",
            &[
                choose("Drill at home", "Under the tundra, off the coast, behind the elementary school.")
                    .does(&[Plant(Good::Oil, 1), Mood(Of::Business, 6), Mood(Of::Civic, -9)]).mark("usa_drill").then("rock", 800, 1300),
                choose("Make cars go further on a gallon", "Detroit says it is impossible. Tokyo says it is Tuesday.")
                    .pay(20, 0).does(&[Now(EnergyCapacity, 5), Mood(Of::Business, -5), Mood(Of::Civic, 7), With("JPN", 3), Plant(Good::Vehicles, -1)]).mark("usa_thrifty").then("rock", 800, 1300),
                choose("Telephone Riyadh", "The conversation begins with horses and ends with barrels.")
                    .pay(15, 0).odds(60, Abroad, &[(Likes("SAU", 25), 12, "the King is in a generous mood")], &[Now(Approval, 3), With("SAU", 5)], &[Now(Approval, -3)]).then("rock", 800, 1300),
            ]),
        step("rock", "Oil from a Stone", "gear",
            "A stubborn engineer in Texas has cracked open a kind of rock that everyone knew was useless. The wells are quick, the money is wild, and in one county the tap water has become interesting.",
            &[
                choose("Let it rip", "Rigs from Pennsylvania to the Dakotas, and a hat for everyone.")
                    .odds(65, Luck, &[(Did("usa_drill"), 10, "the crews already know the work"), (Dear(Good::Oil, 110), 10, "high prices pay for mistakes")], &[Plant(Good::Oil, 3), Plant(Good::Gas, 3), For(Income, 10, 1800)], &[Mood(Of::Civic, -10), Now(Cash, -5), Now(Approval, -2)]).mark("usa_shale").then("sheikhs", 900, 1400),
                choose("Allow it, with inspectors", "Slower, cleaner, and sued by both sides.")
                    .pay(10, 5).does(&[Plant(Good::Oil, 1), Plant(Good::Gas, 2), Legit(3)]).mark("usa_shale").then("sheikhs", 900, 1400),
                choose("Ban it until we know more", "The oil has waited three hundred million years.")
                    .does(&[Mood(Of::Civic, 8), Mood(Of::Business, -8), Votes(-4)]).then("sheikhs", 900, 1400),
            ]),
        step("sheikhs", "Do We Still Need the Gulf?", "globe",
            "Two carriers, forty thousand people and a great deal of sunscreen guard the sea lane that oil comes through. A young analyst asks whether it is still our oil. The room goes quiet, in the way rooms do.",
            &[
                choose("Bring half the fleet home", "The sunscreen, too.")
                    .pay(10, 0).does(&[Now(Cash, 20), Heat(At::Gulf, 10), With("SAU", -10), Mood(Of::Civic, 6), Region("middle_east", -4)]),
                choose("Stay, and send the customers a bill", "Tokyo, Beijing and Berlin drink from that straw.")
                    .odds(45, Abroad, &[(Did("usa_shale"), 12, "you can credibly leave")], &[Now(Cash, 15), Now(Prestige, 4)], &[With("JPN", -5), With("DEU", -5)]),
                choose("Nothing changes", "The sea lane is a habit, and habits are cheap until they are not.")
                    .does(&[Now(Readiness, 3), With("SAU", 4), For(Income, -4, 900)]),
            ]).echo(&[(Did("usa_thrifty"), "The country now burns less than it did ten years ago, and still complains more.")]),
    ]).driven(&[(Dear(Good::Oil, 112), 15)]),
    chain("usa_mill", "The Town the Factory Left", Nation("USA"), &[Over(G::Years, 2)], &[
        step("whistle", "The Last Shift", "factory",
            "The mill in a river town in Ohio blew its whistle for the last time on Friday. The same steel now arrives by ship at two thirds of the price. The Chamber of Commerce calls it efficiency. Nobody at the diner used that word.",
            &[
                choose("Tariffs on foreign steel", "The mill applauds. So does nobody who buys steel.")
                    .does(&[Plant(Good::Steel, 1), Plant(Good::Vehicles, -1), Mood(Of::Labour, 8), With("CHN", -6), With("JPN", -5), With("DEU", -4)]).mark("usa_tariff").then("diner", 800, 1200),
                choose("Retraining and wage insurance", "Two years of college for a fifty-two-year-old who can already do a thing.")
                    .pay(5, 18).odds(50, Desk, &[], &[People(Folk::Workers, 7), Science(40)], &[People(Folk::Workers, -4), Legit(-2)]).mark("usa_retrain").then("diner", 800, 1200),
                choose("Let the workers buy it", "They have a plan, a lawyer and a bake sale.")
                    .only(VOTE).pay(5, 8).odds(48, Desk, &[], &[Plant(Good::Steel, 1), Mood(Of::Labour, 9), Votes(7)], &[Mood(Of::Labour, -4)]).then("diner", 700, 1100),
                choose("Nationalise the mill", "The whistle blows again, at a loss, on time.")
                    .only(CLOSED).pay(5, 14).does(&[Plant(Good::Steel, 1), Mood(Of::Labour, 8), Mood(Of::Business, -8), Loyal(2)]).then("diner", 700, 1100),
                choose("The market has spoken", "It did not leave a forwarding address.")
                    .does(&[Mood(Of::Business, 5), People(Folk::Workers, -8), For(Income, 5, 1200)]).then("diner", 700, 1100),
            ]),
        step("diner", "Pills in Every Kitchen", "medic",
            "The county doctor has written to you, by hand. Since the mill closed she prescribes more painkillers than there are people in the county, and signs more death certificates than birth certificates.",
            &[
                choose("Go after the makers", "They have excellent lawyers and a museum wing.")
                    .pay(20, 0).odds(52, Desk, &[], &[Now(Cash, 12), Legit(5), Plant(Good::Pharma, -1)], &[Legit(-3), Mood(Of::Business, -4)]).then("rally", 800, 1200),
                choose("Clinics, not prisons", "Slow, unphotogenic and it works.")
                    .pay(5, 15).does(&[People(Folk::Workers, 6), People(Folk::Precarious, 6), Legit(3)]).then("rally", 800, 1200),
                choose("Longer sentences", "The prisons are the county's last growth industry.")
                    .does(&[Votes(4), People(Folk::Precarious, -7), Mood(Of::Security, 4)]).then("rally", 700, 1100),
            ]),
        step("rally", "Forgotten, They Say", "megaphone",
            "Twenty thousand people are waiting on an airfield for a radio host with a tuba player, who promises to bring back the mill, the whistle and the prices of his childhood. Your own strategist says not to worry. Your strategist is from Connecticut.",
            &[
                choose("Go to the same town first", "Stand in the diner. Order. Listen.")
                    .pay(10, 0).odds(50, Home, &[(Did("usa_retrain"), 10, "some of them have new jobs"), (Did("usa_tariff"), 8, "they remember the tariff")], &[Votes(12), Legit(6), Unrest(-5)], &[Votes(-5), Now(Approval, -2)]),
                choose("Build the green mill", "Electric furnaces, in the same shed, with the same men.")
                    .pay(10, 25).does(&[Plant(Good::Steel, 2), Mood(Of::Labour, 9), Mood(Of::Civic, 4)]),
                choose("Explain comparative advantage", "Slides are being prepared.")
                    .does(&[Votes(-10), Unrest(4), Mood(Of::Professionals, 3)]),
            ]),
    ]).driven(&[(Dislikes("CHN", 10), 4)]),
    chain("usa_envelope", "The Bill in the Envelope", Nation("USA"), &[Over(G::Years, 4)], &[
        step("kitchen", "Read at the Kitchen Table", "envelope",
            "The country spends more on health than anyone alive or dead, and some forty million people have no insurance at all. A nurse from Tennessee has sent you her own hospital bill. She works at the hospital.",
            &[
                choose("Insurance for everyone, whatever it takes", "It has ended several careers. The wing for them is getting crowded.")
                    .pay(35, 20).odds(48, Circle, &[(Over(G::Approval, 56), 8, "you are popular this year"), (Happy(Of::Business, 60), 5, "employers want the bill off their books")], &[People(Folk::Precarious, 10), Legit(7), For(PublicMood, 3, 2000)], &[Votes(-12), Now(LegislativeSupport, -6), Now(Approval, -3)]).mark("usa_cover").then("court", 600, 1000),
                choose("Children and the old first", "Who votes against children? You will have a list by Thursday.")
                    .pay(15, 12).does(&[People(Folk::Pensioners, 6), Legit(3), Votes(4)]).then("court", 700, 1100),
                choose("Let the states experiment", "Fifty laboratories, some without lights.")
                    .does(&[Mood(Of::Civic, -3), Now(LegislativeSupport, 3)]).then("court", 700, 1100),
            ]),
        step("court", "Nine People in Robes", "gavel",
            "The law is before the Supreme Court, where the argument has turned to whether the government could also order citizens to eat breakfast. The breakfast industry has declined to comment.",
            &[
                choose("Make the case in public", "Bring the nurse.")
                    .pay(15, 0).odds(60, Home, &[(Did("usa_cover"), 5, "millions already hold a card")], &[Legit(5), People(Folk::Precarious, 5)], &[Legit(-6), People(Folk::Precarious, -5)]).then("price", 800, 1200),
                choose("Lean on the Court", "Mention, lightly, that nine is just a number.")
                    .does(&[Legit(-8), Mood(Of::Civic, -6), Votes(3)]).then("price", 800, 1200),
                choose("Prepare a smaller law in a drawer", "Every good plan has a cousin.")
                    .does(&[Now(Administration, 1), Now(Approval, -1)]).then("price", 800, 1200),
            ]),
        step("price", "Four Hundred Dollars for a Vial", "flask",
            "A medicine that costs six dollars to make costs four hundred to buy. The company explains research. The bus to Canada explains the rest. It is full, it runs on Tuesdays, and the passengers are all over seventy.",
            &[
                choose("Negotiate the price for the whole country", "The largest customer on earth asks for a discount.")
                    .pay(20, 0).does(&[People(Folk::Pensioners, 9), Votes(8), Mood(Of::Business, -8), Plant(Good::Pharma, -1)]),
                choose("Pay for the research directly", "Public money, public patents, private sulking.")
                    .pay(5, 18).does(&[Science(120), Mood(Of::Professionals, 5)]),
                choose("Send more buses", "They could use a better heater.")
                    .does(&[Now(Approval, -2), Land("CAN", 2, 0), Mood(Of::Business, 4)]),
            ]),
    ]),
    chain("usa_mirror", "The Machines on the Night Shift", Nation("USA"), &[Over(G::Years, 10), Over(G::Science, 25)], &[
        step("valley", "Five Companies and a Senate Hearing", "cpu",
            "Five firms on one coast now know what the whole country buys, reads and searches for at three in the morning. Their founders have been called to testify. They have put on ties, as one puts on a cast.",
            &[
                choose("Break them up", "It was done to oil and to telephones. Both survived it.")
                    .pay(30, 0).odds(50, Desk, &[], &[For(Income, 10, 2000), Legit(6), Plant(Good::Electronics, 1)], &[Mood(Of::Business, -9), Plant(Good::Electronics, -1)]).then("shift", 800, 1200),
                choose("Write rules for data", "A senator asks which of the buttons is the internet.")
                    .pay(15, 0).does(&[Legit(4), Mood(Of::Civic, 7), Mood(Of::Business, -3)]).then("shift", 800, 1200),
                choose("Ask people whether they want to be watched", "Ballot measure number nine. It is worded by eleven lawyers.")
                    .only(VOTE).pay(5, 0).odds(60, Home, &[], &[Legit(6), Mood(Of::Civic, 8), Votes(4)], &[Votes(-4), Mood(Of::Business, 3)]).then("shift", 800, 1200),
                choose("Put a liaison officer in every company", "He is given a desk by the window, on both sides of it.")
                    .only(CLOSED).does(&[For(Covert, 14, 1500), Mood(Of::Civic, -9), Loyal(4), Mood(Of::Business, -3)]).then("shift", 800, 1200),
                choose("Leave them alone, they are winning", "They are ours, which is most of the argument.")
                    .does(&[Plant(Good::Services, 2), Mood(Of::Business, 6), Mood(Of::Civic, -7), Legit(-2)]).then("shift", 800, 1200),
            ]),
        step("shift", "Who Drives the Truck?", "gear",
            "A lorry has crossed Nevada with nobody in it. Three and a half million people drive for a living. The company's press release thanks all of them for their service.",
            &[
                choose("Tax the machines, pay the people", "A cheque for every citizen, signed by a robot, morally speaking.")
                    .pay(20, 10).does(&[People(Folk::Workers, 9), Votes(6), Mood(Of::Business, -8), For(Income, -4, 1200)]),
                choose("Let it come, and retrain", "They have heard this one before.")
                    .pay(0, 15).odds(50, Desk, &[(Did("usa_retrain"), 12, "the old programme taught us how")], &[For(Income, 18, 2000), People(Folk::Workers, 4)], &[For(Income, 12, 2000), Unrest(6), People(Folk::Workers, -8)]),
                choose("Require a human in every cab", "To hold the wheel, or its hand.")
                    .does(&[Mood(Of::Labour, 9), For(Income, -5, 1500)]),
            ]),
    ]),
    // ---- Brazil ------------------------------------------------------------------
    chain("bra_land", "The Land Question", Nation("BRA"), &[], &[
        step("fence", "A Fence at Dawn", "tractor",
            "Four hundred families cut a wire at dawn and put up black plastic tents on a ranch the size of Luxembourg. The owner lives in São Paulo and has not seen it since the wedding. He has seen the photographs of the tents.",
            &[
                choose("Buy the idle land and divide it", "Compensation for the owner, a title and a well for the families.")
                    .pay(10, 18).does(&[Mood(Of::Farmers, 6), People(Folk::Precarious, 9), Mood(Of::Business, -6), Now(FoodCapacity, 3)]).mark("bra_plots").then("soy", 700, 1100),
                choose("Evict them, lawfully", "With a judge, a doctor and no rifles, you insist.")
                    .odds(50, Desk, &[(Happy(Of::Security, 60), -5, "the local police have their own ideas")], &[Mood(Of::Business, 6), Legit(1)], &[Legit(-7), Unrest(8), Now(Prestige, -5)]).then("soy", 600, 1000),
                choose("Send a mediator with a thermos", "Coffee has solved more than courts here, and also less.")
                    .does(&[Unrest(-2), Mood(Of::Business, -2)]).then("soy", 600, 1000),
            ]),
        step("soy", "A Sea of Beans", "grains",
            "The interior has turned green to the horizon and China buys all of it. The harvesters steer by satellite. In the settlements next door, a schoolteacher asks for a bus.",
            &[
                choose("Roads and ports for the big farms", "The beans leave faster. So does everything else.")
                    .pay(5, 25).does(&[For(Income, 14, 2000), Mood(Of::Business, 8), Now(FoodCapacity, 5), With("CHN", 4)]).mark("bra_beans").then("table", 800, 1200),
                choose("Credit and cooperatives for the small ones", "They grow what Brazilians actually eat.")
                    .pay(5, 14).does(&[Mood(Of::Farmers, 9), Now(FoodCapacity, 4), People(Folk::Farmers, 6)]).then("table", 800, 1200),
                choose("Trade it across the floor of Congress", "A road for a school, a school for a port. The minutes read like a market.")
                    .only(VOTE).pay(20, 0).does(&[Now(LegislativeSupport, 6), Plant(Good::Grain, 1), Now(Administration, -1)]).then("table", 800, 1200),
                choose("Fix the quotas from the capital", "The beans have not been consulted.")
                    .only(CLOSED).does(&[Now(FoodCapacity, 5), Mood(Of::Farmers, -6), Loyal(3)]).then("table", 800, 1200),
                choose("Tax exports, fund the schools", "The teacher gets the bus. You get tractors on the avenue.")
                    .does(&[Mood(Of::Business, -8), Science(50), Legit(3), Unrest(3)]).then("table", 800, 1200),
            ]),
        step("table", "Lunch in the Backlands", "heart",
            "You promised lunch to every child. In the dry north-east a mother shows you the card that brings eighteen dollars a month and a school that takes attendance. She has framed the card.",
            &[
                choose("Double it", "The cheapest good idea in the budget.")
                    .pay(5, 15).does(&[People(Folk::Precarious, 12), Votes(12), Legit(5)]),
                choose("Tie it to jobs", "A ladder rather than a hammock, say people who own hammocks.")
                    .odds(55, Desk, &[(Did("bra_beans"), 8, "farms and ports are hiring"), (Did("bra_plots"), 6, "the settlements need hands")], &[For(Income, 9, 1600), People(Folk::Precarious, 6)], &[People(Folk::Precarious, -7), Votes(-5)]),
                choose("Keep it as it is", "The frame stays on the wall.")
                    .does(&[Now(Approval, 1)]),
            ]),
    ]),
    chain("bra_forest", "The Arc of Fire", Nation("BRA"), &[Over(G::Years, 1)], &[
        step("smoke", "Smoke You Can See from Space", "fire",
            "An area the size of a small European country burned this season. The satellite people sent the pictures to you and, by an unlucky mistake, to everyone. The governors in the Amazon say that Europe burned its own forest first. It did.",
            &[
                choose("Rangers with helicopters", "Forty men for an area the size of France. Make it four thousand.")
                    .pay(10, 15).does(&[With("DEU", 6), With("FRA", 5), Mood(Of::Business, -6), Mood(Of::Civic, 8), Now(Prestige, 3)]).mark("bra_rangers").then("offer", 700, 1100),
                choose("Give the river peoples their land titles", "The forest stands best where someone calls it home.")
                    .pay(15, 3).does(&[People(Folk::Minorities, 10), Mood(Of::Civic, 7), Mood(Of::Farmers, -5)]).mark("bra_titles").then("offer", 700, 1100),
                choose("It is ours to develop", "The applause comes from the sawmills.")
                    .does(&[Mood(Of::Business, 7), Now(FoodCapacity, 3), With("DEU", -7), With("FRA", -7), Now(Prestige, -3)]).then("offer", 700, 1100),
            ]),
        step("offer", "A Price for Standing Trees", "coins",
            "Berlin, Paris and Tokyo offer money to keep the forest standing. The Foreign Ministry admires the sum. The army admires the border, and suspects anyone who loves a jungle this much from this far away.",
            &[
                choose("Take it, on Brazilian terms", "Their money, your bank, your rules, your inspectors.")
                    .pay(15, 0).odds(62, Abroad, &[(Did("bra_rangers"), 14, "the burning has visibly slowed"), (Did("bra_titles"), 8, "the river peoples vouch for you")], &[Now(Cash, 25), With("DEU", 5), With("JPN", 4), Now(Prestige, 4)], &[Now(Prestige, -4)]).mark("bra_fund").then("road", 800, 1300),
                choose("Refuse; sovereignty is not for rent", "The generals stand up when you say it.")
                    .does(&[Mood(Of::Security, 7), Votes(5), With("DEU", -5), With("FRA", -5)]).then("road", 800, 1300),
                choose("Ask for technology instead", "Patents for the pharmacy that grows by the river.")
                    .odds(45, Abroad, &[], &[Science(90), Plant(Good::Pharma, 1)], &[Now(Influence, -10)]).then("road", 800, 1300),
            ]),
        step("road", "A Red Line on the Map", "path",
            "The governor wants to pave the last stretch of a road through the forest. It would cut a week from the journey of a sick child. It would also, on every previous occasion, bring sawmills within a year.",
            &[
                choose("Pave it, and guard both sides", "Checkpoints every fifty kilometres, and hope at each one.")
                    .pay(5, 15).odds(48, Desk, &[(Did("bra_rangers"), 18, "the rangers already know the ground")], &[For(Income, 10, 1600), Now(Approval, 3)], &[With("DEU", -6), With("FRA", -6), Mood(Of::Civic, -9)]),
                choose("A hospital boat instead of a road", "The river was here before the governor.")
                    .pay(0, 5).does(&[Mood(Of::Civic, 6), People(Folk::Minorities, 5)]),
                choose("Leave the line red", "The governor will name a different road after himself.")
                    .does(&[Mood(Of::Business, -4), With("DEU", 2)]),
            ]).echo(&[(Did("bra_fund"), "The donors have asked, very gently, to see the map.")]),
    ]),
    chain("bra_rain", "Waiting for Rain", Nation("BRA"), &[], &[
        step("level", "The Mark on the Dam Wall", "waves",
            "Nine tenths of the country's electricity falls from the sky first. This year the sky is late. Behind the great dams a church has reappeared that was flooded in 1974, and the engineers are not enjoying the architecture.",
            &[
                choose("Ration power now", "One lamp in five goes dark, starting with yours.")
                    .does(&[Now(Approval, -3), For(Income, -10, 240), Legit(3), Now(EnergyCapacity, 3)]).mark("bra_rationed").then("turbines", 500, 800),
                choose("Pray for rain", "The meteorologist has asked for that not to be minuted.")
                    .odds(45, Luck, &[], &[Now(Approval, 2)], &[Now(EnergyCapacity, -8), Now(Approval, -6), For(Income, -14, 300)]).then("turbines", 500, 800),
                choose("A competition: which town saves most?", "The mayor of the winning town takes cold showers on television.")
                    .only(VOTE).pay(3, 2).odds(62, Home, &[], &[Now(EnergyCapacity, 7), Votes(6), Mood(Of::Civic, 5)], &[Now(EnergyCapacity, 1), Now(Approval, -2)]).then("turbines", 500, 800),
                choose("Switch off district by district", "The list is secret. The ministry quarter is remarkably bright.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 5), Legit(-5), Loyal(2), Unrest(4)]).then("turbines", 500, 800),
                choose("Rent oil-fired barges", "They arrive smoking and leave rich.")
                    .pay(0, 16).does(&[Now(EnergyCapacity, 2)]).then("turbines", 500, 800),
            ]),
        step("turbines", "Never Trust a Cloud", "lightning",
            "It rained in the end, as it does. That gives you about one year before everyone forgets. The energy planners would like to use it.",
            &[
                choose("Gas plants as a backup", "Bolivia has the gas and an excellent memory for contracts.")
                    .pay(5, 15).does(&[Now(EnergyCapacity, 7), Land("BOL", 6, 3)]).then("dam", 900, 1300),
                choose("Cane, wind and sun", "Let the north-east sell the one thing it has too much of.")
                    .pay(10, 18).does(&[Now(EnergyCapacity, 7), Mood(Of::Farmers, 6), Mood(Of::Civic, 5), Plant(Good::Chemicals, 1)]).mark("bra_cane").then("dam", 900, 1300),
                choose("Wires from north to south", "It is always raining somewhere in Brazil.")
                    .pay(5, 12).odds(65, Desk, &[(Did("bra_rationed"), 8, "the dark year taught the engineers a lot")], &[Now(EnergyCapacity, 8), Now(Administration, 1)], &[Now(EnergyCapacity, 2)]).then("dam", 900, 1300),
                choose("It rained. Move on", "The church is underwater again. So is the subject.")
                    .does(&[Now(Approval, 1), Now(EnergyCapacity, -4)]).then("dam", 800, 1200),
            ]),
        step("dam", "One More Giant", "buildings",
            "There is one river left that could carry a truly enormous dam. There are also villages on it, a warrior chief with a gift for television, and a consortium with a gift for the opposite.",
            &[
                choose("Build it", "Concrete by the cubic kilometre.")
                    .pay(20, 35).does(&[Now(EnergyCapacity, 14), Mood(Of::Business, 7), People(Folk::Minorities, -12), Now(Prestige, -4)]),
                choose("Build it smaller, with their consent", "Half the lake, all of the meetings.")
                    .pay(25, 22).odds(52, Home, &[(Did("bra_titles"), 15, "they hold titles and trust your signature")], &[Now(EnergyCapacity, 9), Legit(5), Now(Prestige, 4)], &[Legit(-3), Mood(Of::Business, -4)]),
                choose("Leave the river alone", "Someone will put it on a banknote one day.")
                    .does(&[People(Folk::Minorities, 6), Mood(Of::Civic, 6), Mood(Of::Business, -5)]),
            ]).echo(&[(Did("bra_cane"), "The windmills in the north-east have made the arithmetic less desperate than it used to be.")]),
    ]).driven(&[(Under(G::Energy, 112), 8)]),
    chain("bra_creditors", "Visitors from Washington", Nation("BRA"), &[Under(G::Years, 12)], &[
        step("hotel", "Grey Suits, Seventh Floor", "bank",
            "The Fund's inspectors have taken the seventh floor of the hotel by the lake. They ask for the books, a glass of water and a surplus. Outside, a brass band plays something rude.",
            &[
                choose("Pay every cent, on time", "Dull enough to frighten nobody. That is the plan.")
                    .does(&[For(Income, -8, 720), Mood(Of::Business, 7), Mood(Of::Labour, -5), With("USA", 5)]).mark("bra_paid").then("rating", 600, 1000),
                choose("Renegotiate, with a smile", "Longer terms, lower rates, better coffee.")
                    .pay(20, 0).odds(50, Abroad, &[(Under(G::Debt, 60), 10, "the books look healthy")], &[Now(Cash, 20), Legit(3)], &[Mood(Of::Business, -8), For(Income, -8, 540)]).then("rating", 600, 1000),
                choose("Send them home", "The band follows them to the airport.")
                    .does(&[Votes(8), Mood(Of::Labour, 7), Mood(Of::Business, -12), With("USA", -8), For(Income, -12, 540)]).mark("bra_defied").then("rating", 600, 1000),
            ]),
        step("rating", "Three Letters and a Plus", "chart",
            "A man in New York, whom nobody elected, will decide on Thursday which letters describe a hundred and seventy-four million people. He has asked for a meeting. He would like to understand Brazil, he says, by lunchtime.",
            &[
                choose("Show him the accounts", "All of them. Even the ones that hurt.")
                    .odds(58, Desk, &[(Did("bra_paid"), 15, "you have never missed a payment"), (Did("bra_defied"), -20, "the last delegation still tells the story")], &[For(Income, 12, 1400), Now(Prestige, 4), Mood(Of::Business, 6)], &[For(Income, -6, 700), Now(Prestige, -2)]),
                choose("Build reserves until he does not matter", "A vault full of other people's money.")
                    .pay(5, 20).does(&[Now(Prestige, 4), Legit(4), For(Income, 5, 1500)]),
                choose("Show him the beach", "He has seen the accounts. He has never seen this.")
                    .odds(30, Luck, &[], &[For(Income, 8, 1200)], &[Now(Prestige, -2)]),
            ]),
    ]),
    chain("bra_favela", "The City on the Hill", Nation("BRA"), &[Over(G::Years, 9)], &[
        step("stairs", "Eight Hundred Steps", "buildings",
            "Above the hotels of Rio a hundred thousand people live up eight hundred steps, with a view that would cost millions if it had an address. A gang runs the light, the gas and the dispute resolution. The state visits by helicopter.",
            &[
                choose("Move in and stay", "A police post, a clinic, a cable car and street names.")
                    .pay(10, 20).odds(55, Desk, &[(Over(G::Approval, 55), 5, "people want this to succeed")], &[Legit(7), Unrest(-7), People(Folk::Precarious, 7)], &[Unrest(6), Legit(-4)]).mark("bra_hill").then("game", 800, 1200),
                choose("Give them deeds to their houses", "An address turns out to be a kind of weapon.")
                    .pay(15, 3).does(&[People(Folk::Precarious, 9), For(Income, 5, 1600), Mood(Of::Business, -2)]).mark("bra_deeds").then("game", 800, 1200),
                choose("More helicopters", "Loud, brief and popular below the first step.")
                    .does(&[Mood(Of::Security, 6), Votes(4), People(Folk::Precarious, -9), Infamy(1)]).then("game", 800, 1200),
            ]),
        step("game", "The World Wants to Come and Play", "trophy",
            "A sporting federation, whose members travel very well, offers Brazil the greatest tournament on earth. The nation is delirious. A nurse holds up a cardboard sign with the price of one stadium on it, counted in beds.",
            &[
                choose("Host it in twelve cities", "One of them has no football team, but it does have a governor.")
                    .pay(15, 35).odds(55, Desk, &[(Did("bra_hill"), 12, "the hillsides are calm")], &[Now(Prestige, 12), Now(Approval, 4), For(Income, 8, 900)], &[Unrest(12), Now(Approval, -5), Now(Prestige, 3)]),
                choose("Host it in six, and publish the bills", "A modest tournament. Nobody has ever seen one.")
                    .pay(15, 15).does(&[Now(Prestige, 6), Legit(4)]),
                choose("Build the hospitals", "The nurse has kept the sign. It is in a museum now.")
                    .does(&[Now(Approval, -3), Legit(5), Mood(Of::Professionals, 7), People(Folk::Precarious, 4)]),
            ]).echo(&[(Did("bra_deeds"), "The families on the hill have asked, now that they have an address, whether anyone will send them an invitation.")]),
    ]),
    // ---- Cuba --------------------------------------------------------------------
    chain("cub_two", "Two Currencies", Nation("CUB"), &[], &[
        step("doctor", "The Surgeon Who Drives a Taxi", "coins",
            "A heart surgeon earns twenty dollars a month. The man who carries the tourists' suitcases earns that by noon. The surgeon has resigned and bought a 1953 sedan. She is, the hospital notes, an excellent driver.",
            &[
                choose("Raise the surgeons", "With money that has to come from somewhere, and that somewhere is you.")
                    .pay(5, 20).does(&[Mood(Of::Professionals, 9), Legit(3)]).mark("cub_doctors").then("table", 700, 1100),
                choose("License small businesses", "Twelve chairs per restaurant, and not a thirteenth.")
                    .pay(15, 0).does(&[For(Income, 10, 1500), Mood(Of::Faith, 2), Mood(Of::CivilService, -7), People(Folk::Precarious, 5)]).mark("cub_shops").then("table", 700, 1100),
                choose("Appeal to conscience", "It has worked for forty years, on fewer people each time.")
                    .does(&[Mood(Of::Professionals, -5), Loyal(2)]).then("table", 600, 1000),
            ]),
        step("table", "The Thirteenth Chair", "scales",
            "The restaurant in the old quarter has put out a thirteenth chair, then a fortieth. It pays its taxes. It also feeds half the district committee, whose report finds nothing irregular and praises the lobster.",
            &[
                choose("Let it grow", "If someone must get rich, let it be the cook.")
                    .does(&[For(Income, 12, 1500), Loyal(-5), Legit(3), Mood(Of::Business, 8)]).mark("cub_open").then("one", 800, 1300),
                choose("Count the chairs", "Rules are what separate us from a market.")
                    .does(&[For(Income, -6, 700), Loyal(5), Mood(Of::Business, -8)]).then("one", 800, 1300),
                choose("Turn it into a cooperative", "The cook gets a vote. So does the dishwasher. The lobster does not.")
                    .pay(10, 3).odds(55, Desk, &[(Did("cub_shops"), 8, "licences already exist")], &[For(Income, 8, 1500), Mood(Of::Labour, 6), Loyal(3)], &[For(Income, -4, 600)]).then("one", 800, 1300),
            ]),
        step("one", "One Island, One Money", "bank",
            "There are pesos that buy bus tickets and pesos that buy shoes. The economists want to merge them. They have found the right moment, and it is always next year.",
            &[
                choose("Merge them in a single day", "Announce it at nine in the evening, when the shops are shut.")
                    .pay(20, 10).odds(46, Desk, &[(Did("cub_open"), 14, "there are goods on the shelves to buy")], &[For(Income, 18, 2000), Legit(6), Now(Administration, 2)], &[Now(Approval, -6), Unrest(8), People(Folk::Pensioners, -6)]),
                choose("Step by step, sector by sector", "Seven years. The pamphlet has seven chapters.")
                    .pay(10, 5).does(&[For(Income, 8, 1800), Now(Administration, 1)]),
                choose("Publish three plans and let the country choose", "Number two wins. It was the one with the worst drawing.")
                    .only(VOTE).pay(10, 0).does(&[Legit(6), Votes(5), For(Income, 8, 1200)]),
                choose("Discuss it in every workplace, for a year", "Eight million people speak. The stenographers ask for a rise.")
                    .only(CLOSED).pay(5, 2).odds(62, Home, &[], &[Legit(8), Loyal(4), For(Income, 9, 1500)], &[Loyal(-5), Legit(2)]),
                choose("Next year", "It is a fine tradition by now.")
                    .does(&[Legit(-3), Mood(Of::Professionals, -4)]),
            ]).echo(&[(Did("cub_doctors"), "The surgeon is back at the hospital. She kept the car.")]),
    ]),
    chain("cub_sugar", "The Last Harvest", Nation("CUB"), &[], &[
        step("mill", "The Whistle at the Mill", "grains",
            "Sugar built this island, enslaved people for it, freed it and paid for it. The mills are older than their operators' grandparents. The Soviet Union used to buy the harvest at a friendly price. It is no longer available for comment.",
            &[
                choose("Close half the mills and keep every wage", "Send the cutters to school. All of them.")
                    .pay(10, 18).does(&[Mood(Of::Labour, 4), Science(40), Now(FoodCapacity, 3), Loyal(3)]).mark("cub_school").then("fields", 700, 1100),
                choose("One more great harvest", "Soldiers, students and poets with machetes.")
                    .odds(38, Luck, &[(Dear(Good::Grain, 110), 10, "world prices are high")], &[Now(Cash, 30), Now(Prestige, 3)], &[For(Income, -12, 500), Mood(Of::Labour, -5)]).then("fields", 600, 1000),
                choose("Invite Brazilian partners", "They know cane, and they are paying.")
                    .pay(10, 0).does(&[For(Income, 10, 1500), With("BRA", 6), Mood(Of::CivilService, -4)]).mark("cub_partners").then("fields", 700, 1100),
            ]),
        step("fields", "Thorn Bushes", "tractor",
            "An African thornbush has moved into the abandoned cane. It is now the country's largest crop by area. It cannot be eaten, smoked or sung about. Meanwhile four fifths of the food on the ration card came by ship.",
            &[
                choose("Give the land to whoever clears it", "Ten hectares, a machete and a promise.")
                    .pay(10, 0).odds(62, Home, &[(Did("cub_shops"), 8, "people have seen that licences are honoured")], &[Now(FoodCapacity, 9), Mood(Of::Farmers, 10)], &[Now(FoodCapacity, 2), Mood(Of::Farmers, -4)]).mark("cub_plots").then("rum", 800, 1200),
                choose("City gardens on every roof", "Lettuce over Havana. The goats are a separate discussion.")
                    .pay(5, 3).does(&[Now(FoodCapacity, 5), Mood(Of::Civic, 5)]).then("rum", 800, 1200),
                choose("Keep buying abroad", "Cash on delivery. Yes, some of it from the enemy.")
                    .pay(0, 8).does(&[Now(Approval, 1), With("USA", 2)]).then("rum", 800, 1200),
                choose("Send the offices out to weed", "The Ministry of Culture clears four rows by noon, and needs a poem about it.")
                    .does(&[Now(FoodCapacity, 2), People(Folk::StateEmployees, -5), Now(Administration, -1)]).then("rum", 800, 1200),
            ]),
        step("rum", "What the World Buys Instead", "package",
            "The island's best exports turn out to be rum, cigars, music and people in white coats. A French company wants a contract for the first, a Spanish hotelier has plans for the beaches, and everyone wants the third for free.",
            &[
                choose("Doctors for oil", "Twenty thousand of them, to friends who pay in barrels.")
                    .pay(10, 0).does(&[Now(EnergyCapacity, 8), Land("VEN", 10, 5), Mood(Of::Professionals, -6), Now(Prestige, 4)]),
                choose("Hotels along the whole north coast", "The beach is public. The towels are not.")
                    .pay(5, 15).odds(60, Desk, &[(Did("cub_partners"), 8, "foreign partners report being paid")], &[For(Income, 24, 1800), With("FRA", 4)], &[For(Income, 6, 900), Mood(Of::Civic, -5)]),
                choose("Medicines from our own laboratories", "Vaccines made behind an embargo, by people who drive taxis at night.")
                    .pay(5, 10).does(&[Plant(Good::Pharma, 1), Science(60), Now(Prestige, 3)]),
                choose("Keep all of it in state hands", "The cigars, at least, will be the right shape.")
                    .does(&[Loyal(4), For(Income, 4, 900)]),
            ]).echo(&[(Did("cub_plots"), "There are onions in the market. People have stopped to photograph them.")]),
    ]),
    chain("cub_strait", "Ninety Miles", Nation("CUB"), &[Over(G::Years, 1)], &[
        step("raft", "A Raft with Chimes", "boat",
            "Six people left Matanzas on a raft built from an ice-cream van, with the chimes still playing. The American coast guard is said to have bought a cone before stopping them. In the plaza, your people are asking whether to laugh.",
            &[
                choose("Let whoever wants to go, go", "Open the port. Empty the queue, and the valve.")
                    .does(&[Unrest(-6), With("USA", -8), People(Folk::Students, -5), Legit(-2)]).mark("cub_port").then("letter", 600, 1000),
                choose("Negotiate visas with Washington", "Twenty thousand a year, by aeroplane, with shoes.")
                    .pay(20, 0).odds(52, Abroad, &[(Dislikes("USA", 60), -10, "the two capitals barely speak")], &[With("USA", 9), Legit(4), Unrest(-3)], &[Now(Prestige, -2)]).mark("cub_visas").then("letter", 700, 1100),
                choose("Ask the ones who stay what would keep them", "They have brought lists. The lists have footnotes.")
                    .only(VOTE).pay(5, 5).does(&[Legit(5), Votes(5), People(Folk::Students, 5)]).then("letter", 600, 1000),
                choose("Let the block committees talk to every family", "Over coffee, with a notebook. The coffee is not on the ration.")
                    .only(CLOSED).does(&[Loyal(5), Mood(Of::Civic, -5), Legit(-2)]).then("letter", 600, 1000),
                choose("Hold rallies at the sea wall", "A million people, facing north, in the sun.")
                    .does(&[Loyal(5), Now(Approval, 1), With("USA", -4), Mood(Of::Civic, -4)]).then("letter", 600, 1000),
            ]),
        step("letter", "A Farmer from Iowa", "envelope",
            "An American farmer has written to propose selling you maize. He has forty senators from farm states with him, and opposite him a city in Florida that has not forgotten anything since 1959. The embargo is older than both your interpreters.",
            &[
                choose("Buy his maize, in cash", "The most political breakfast on the island.")
                    .pay(5, 10).does(&[With("USA", 8), Now(FoodCapacity, 3), Trust("USA", 5)]).mark("cub_maize").then("flag", 900, 1400),
                choose("Trade prisoners first", "Theirs, yours, and a poet both sides claim.")
                    .pay(25, 0).odds(50, Abroad, &[(Did("cub_visas"), 12, "the visa talks built a channel")], &[With("USA", 14), Now(Prestige, 4), Mood(Of::Civic, 7)], &[With("USA", -5), Loyal(-3)]).then("flag", 900, 1400),
                choose("No trade under blackmail", "The farmer is disappointed. He had bought a guidebook.")
                    .does(&[Loyal(6), Mood(Of::Security, 4), With("USA", -4)]).then("flag", 800, 1300),
            ]),
        step("flag", "An Embassy with Dust Sheets", "flag",
            "On the sea wall stands a seven-storey building with no flag. A quiet envoy says that Washington is, at last, tired. He would need something to show at home. He would also like, off the record, the recipe for the pork.",
            &[
                choose("Open the door", "Flags, cruise ships and three hundred journalists. The old guard will need a chair.")
                    .pay(25, 0).odds(45, Abroad, &[(Did("cub_maize"), 12, "the farm states argue your case"), (Likes("USA", 0), 12, "relations have thawed")], &[Relief("USA"), With("USA", 25), For(Income, 25, 1500), Now(Prestige, 8), Loyal(-6)], &[With("USA", -5), Loyal(-4), Now(Prestige, -3)]),
                choose("Only business, no politics", "Aeroplanes and roaming charges. The flag can wait.")
                    .pay(10, 0).does(&[With("USA", 10), For(Income, 12, 1200)]),
                choose("Give him the recipe", "And nothing else.")
                    .does(&[Loyal(4), With("USA", 2)]),
            ]).echo(&[(Did("cub_port"), "In Florida they still talk about the summer you opened the port, not all of them unkindly.")]),
    ]),
    chain("cub_after", "Those Who Were Not There", Nation("CUB"), &[Over(G::Years, 8)], &[
        step("beards", "Grey Beards", "hourglass",
            "At the anniversary, the men who came down from the mountains needed help with the steps of the podium. Seven in ten Cubans were born afterwards. They know the speech by heart and check the time during it.",
            &[
                choose("Bring people under fifty into the leadership", "Three engineers and a woman who runs a province. The veterans applaud with one hand.")
                    .pay(20, 0).does(&[Heir(18), Loyal(-6), Legit(5), Votes(4), People(Folk::Students, 6)]).mark("cub_young").then("net", 700, 1100),
                choose("Term limits for everyone", "Ten years, then a rocking chair and a library card.")
                    .pay(25, 0).does(&[Legit(8), Heir(10), Loyal(-8)]).then("net", 700, 1100),
                choose("Experience is irreplaceable", "It is also asleep in the third row.")
                    .does(&[Loyal(6), Heir(-8), People(Folk::Students, -6)]).then("net", 700, 1100),
            ]),
        step("net", "The Travelling Disk", "cpu",
            "Every Tuesday someone carries a hard disk through every town, full of Korean dramas, football and price lists. It reaches further than the party newspaper. The newspaper has written an editorial about it. The editorial is on the disk.",
            &[
                choose("Bring the internet to every park", "Benches full of people talking to Miami, out loud.")
                    .pay(5, 12).does(&[People(Folk::Students, 9), Mood(Of::Civic, 8), Loyal(-4), Science(40)]),
                choose("Put our own series on the disk", "The one about the inspector is honestly good.")
                    .pay(10, 2).odds(58, Home, &[(Did("cub_young"), 10, "the new people know what is funny")], &[Now(Approval, 4), Now(Prestige, 3)], &[Now(Approval, -1)]),
                choose("Confiscate the disks", "There will be another one by Tuesday.")
                    .does(&[Loyal(4), People(Folk::Students, -8), Mood(Of::Security, 3)]),
            ]),
    ]),
];
