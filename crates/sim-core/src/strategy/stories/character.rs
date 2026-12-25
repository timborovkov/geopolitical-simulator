//! Stories that need a certain kind of country: poor or rich, small or large, one that
//! lives from oil, one whose faith fills the calendar. The cause names what must be true
//! of the country today, so a reform, a boom or a change of system closes one chain and
//! opens another. Everything told here is invented.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Poor countries ---------------------------------------------------------
    chain("poor_rains", "The Rains Fail", System(ANY), &[Under(G::Wealth, 3_000), Under(G::Towns, 65), Not(&["EGY"])], &[
        step("sky", "No Rain in the Growing Season", "drop",
            "The rains are six weeks late in the farming districts. Families are selling their cattle early, and grain traders have begun to hold back stocks. District officers ask what they may promise.",
            &[
                choose("Buy grain now", "Fill the public stores before prices rise further.")
                    .pay(0, 12).does(&[Now(FoodCapacity, 2), Legit(4), Mood(Of::Farmers, 5)]).mark("poor_stores").then("wells", 120, 260),
                choose("Fix the price of grain", "Protect buyers at once, at the risk that sellers hide their stocks.")
                    .odds(45, Desk, &[], &[Now(Approval, 5), Unrest(-3)], &[Now(FoodCapacity, -3), Unrest(5), Mood(Of::Business, -6)]).then("wells", 120, 260),
                choose("Ask for help from abroad", "Accept food aid and the visitors who come with it.")
                    .pay(8, 0).does(&[Now(FoodCapacity, 2), Now(Prestige, -3)]).then("wells", 120, 260),
                choose("Tell the districts to manage", "Leave the villages to help themselves.")
                    .does(&[Legit(-5), Unrest(5), Mood(Of::Farmers, -8)]).then("wells", 120, 260),
            ]),
        step("wells", "Wells or Roads", "tractor",
            "The dry season is over, and there is money for one large programme in the villages. The farmers want deep wells. The traders want a road that lorries can use all year.",
            &[
                choose("Dig the wells", "Protect the villages against the next dry year.")
                    .pay(0, 10).does(&[Now(FoodCapacity, 3), Mood(Of::Farmers, 8), People(Folk::Farmers, 5)]),
                choose("Build the road", "Bring grain to market faster and connect the villages with the towns.")
                    .pay(0, 14).does(&[For(Income, 6, 1800), Mood(Of::Business, 6), Mood(Of::Farmers, 2)]),
                choose("Give the money to the districts", "Let local councils decide, and accept that some money will disappear.")
                    .odds(50, Desk, &[], &[Legit(5), Mood(Of::Farmers, 5)], &[Legit(-4), Now(Administration, -1)]),
            ]).echo(&[(Did("poor_stores"), "The public stores fed three districts through the worst months.")]),
    ]).again(7).driven(&[(Under(G::Food, 95), 10), (Under(G::Wealth, 1_200), 6)]),
    chain("poor_clinic", "The Vaccination Teams", System(ANY), &[Under(G::Wealth, 2_500)], &[
        step("measles", "Measles in the Provinces", "medic",
            "Measles is spreading through provinces where few children have been vaccinated. The health ministry has enough vaccine for half of them. Rumours say that the injections make children ill.",
            &[
                choose("Send teams to every village", "Buy more vaccine and hire local nurses.")
                    .pay(0, 9).does(&[Legit(6), Now(Approval, 3), People(Folk::Farmers, 4)]).mark("poor_teams").then("nurses", 200, 420),
                choose("Work with religious leaders", "Ask trusted preachers to answer the rumours in public.")
                    .odds(64, Home, &[(Happy(Of::Faith, 55), 10, "good relations with religious leaders")], &[Legit(5), Mood(Of::Faith, 6)], &[Mood(Of::Faith, -4), Legit(-2)]).then("nurses", 200, 420),
                choose("Vaccinate in the towns only", "Use the stock where the teams can work quickly.")
                    .does(&[Legit(-3), Mood(Of::Farmers, -6), People(Folk::Workers, 3)]).then("nurses", 200, 420),
            ]),
        step("nurses", "The Nurses Leave", "aid",
            "Hospitals in richer countries are recruiting your nurses. They can earn eight times their present pay abroad, and a third of last year's graduates have already applied for passports.",
            &[
                choose("Raise their pay", "Keep more nurses and expect the same demand from teachers.")
                    .pay(0, 12).does(&[Mood(Of::Professionals, 7), Legit(4)]),
                choose("Require three years of service", "Tie the free training to work at home.")
                    .odds(52, Desk, &[], &[Now(Administration, 2)], &[Mood(Of::Professionals, -8), Mood(Of::Civic, -4)]),
                choose("Let them go and train more", "Accept shortages now and rely on the wages they send home.")
                    .does(&[For(Income, 3, 1500), Mood(Of::Professionals, 2), Legit(-3)]),
            ]).echo(&[(Did("poor_teams"), "Many of them learned their work in the vaccination teams.")]),
    ]).again(12),
    chain("poor_dark", "Power Cuts", System(ANY), &[Under(G::Wealth, 2_000), Under(G::Energy, 104)], &[
        step("generator", "Six Hours of Electricity", "lightning",
            "The capital has electricity for six hours a day. Shops, clinics and mills run on their own diesel generators. The power company says that half of its customers do not pay.",
            &[
                choose("Repair the old power stations", "Restore capacity that already exists.")
                    .pay(0, 16).does(&[Now(EnergyCapacity, 4), Now(Approval, 3)]).then("meter", 200, 420),
                choose("Let private firms sell power", "Attract investors who will charge the full price.")
                    .pay(8, 0).does(&[Now(EnergyCapacity, 3), Mood(Of::Business, 7), Mood(Of::Labour, -6)]).then("meter", 200, 420),
                choose("Publish a timetable of the cuts", "Let homes and firms plan around the cuts, which continue.")
                    .does(&[Now(Administration, 1), Now(Approval, -2)]).then("meter", 200, 420),
            ]),
        step("meter", "Who Pays the Bill", "coins",
            "New meters show who uses the most electricity without paying: ministries, barracks and the homes of senior officials. The power company asks for permission to disconnect them.",
            &[
                choose("Disconnect everyone who owes money", "Treat ministers like any other customer.")
                    .odds(60, Circle, &[], &[Legit(9), Now(EnergyCapacity, 2)], &[Now(EliteSupport, -5), Loyal(-6), Legit(3)]),
                choose("Pay the debts of the ministries", "Settle the bills and avoid a quarrel.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 2), Legit(1)]),
                choose("Keep the list secret", "Protect the officials and accept the risk that a newspaper reports it.")
                    .does(&[Legit(-5), Loyal(3), Mood(Of::Civic, -5)]),
            ]),
    ]).again(8).driven(&[(Under(G::Energy, 95), 10)]),
    chain("poor_pastures", "Herders and Farmers", System(ANY), &[Under(G::Wealth, 3_000), Under(G::Towns, 60), Over(G::Peoples, 3)], &[
        step("path", "A Fight over Grazing Land", "path",
            "Herders and farmers have fought over a cattle route that now crosses new fields. Eleven people are dead. Each side comes from a different community, and politicians from both regions are travelling there.",
            &[
                choose("Send mediators first", "Invite the elders of both communities before the police act.")
                    .pay(10, 0).odds(66, Home, &[], &[Unrest(-5), Legit(6), People(Folk::Minorities, 6)], &[Unrest(4), Legit(-2)]).mark("poor_elders").then("route", 150, 320),
                choose("Station police on the route", "Separate the two sides quickly.")
                    .does(&[Unrest(-3), Mood(Of::Security, 4), People(Folk::Minorities, -5)]).then("route", 150, 320),
                choose("Treat it as a local matter", "Leave the dispute to the district courts.")
                    .does(&[Unrest(5), Legit(-4)]).then("route", 150, 320),
            ]),
        step("route", "A Map of the Pastures", "map",
            "Surveyors have drawn a map that shows fields, wells and cattle routes. Whoever signs it decides who may use the land in the dry season. Both communities say that the map favours the other.",
            &[
                choose("Sign the map and pay for lost land", "Settle the question and compensate the losers.")
                    .pay(5, 9).does(&[Legit(7), Unrest(-4), Mood(Of::Farmers, 4)]),
                choose("Let the communities redraw it", "Take longer and gain more support for the result.")
                    .odds(58, Home, &[(Did("poor_elders"), 14, "the elders have worked together before")], &[Legit(8), People(Folk::Minorities, 7)], &[Unrest(6)]),
                choose("File the map away", "Avoid a decision until the next clash.")
                    .does(&[Legit(-4), Unrest(3)]),
            ]),
    ]).again(9).driven(&[(Over(G::Unrest, 30), 6)]),
    chain("poor_letters", "Money from Abroad", System(ANY), &[Under(G::Wealth, 7_000), Over(G::Course, 1), Lives(Statute::FreeDeparture)], &[
        step("queue", "The Queue at the Money Counter", "envelope",
            "Every month citizens who work abroad send home more money than all foreign aid together. The agencies that transfer it keep a tenth. Whole streets in small towns live on these payments.",
            &[
                choose("Open transfer counters in post offices", "Compete with the agencies and lower the fee.")
                    .pay(5, 5).does(&[Now(Approval, 3), People(Folk::Precarious, 6), Mood(Of::Business, -2)]).mark("poor_counter").then("house", 250, 500),
                choose("Tax the transfers", "Raise money from citizens abroad, who will send less home.")
                    .does(&[For(Income, 6, 1200), Now(Approval, -4), Legit(-3)]).then("house", 250, 500),
                choose("Leave the market alone", "Expect the agencies to compete by themselves.")
                    .does(&[Mood(Of::Business, 3)]).then("house", 250, 500),
            ]),
        step("house", "The Empty New Houses", "house",
            "Emigrants have built hundreds of houses that stand empty for eleven months a year. Building firms are busy, but local families can no longer afford land. Mayors ask for a rule.",
            &[
                choose("Offer land for returning families", "Give those who come back a plot and a loan.")
                    .pay(5, 8).does(&[For(Income, 4, 1500), Now(Approval, 2)]),
                choose("Tax houses that stand empty", "Help local buyers and annoy the emigrants.")
                    .odds(57, Desk, &[(Did("poor_counter"), 8, "emigrants already trust the post office")], &[People(Folk::Workers, 5), Legit(3)], &[Mood(Of::Business, -5), For(Income, -3, 900)]),
                choose("Welcome the building boom", "Protect the jobs of the building workers.")
                    .does(&[Mood(Of::Labour, 4), People(Folk::Precarious, -4)]),
            ]),
    ]).again(12),
    chain("poor_diggers", "The Unlicensed Mines", System(ANY), &[Under(G::Wealth, 4_000), Makes(Good::Metals, 1), Over(G::Course, 1)], &[
        step("pit", "Thousands Dig by Hand", "mountains",
            "Thousands of men dig for ore by hand beside a licensed mine. The tunnels have no supports, and traders pay them in cash at night. The mining company demands that the state clear the site.",
            &[
                choose("Give the diggers licences", "Register them, inspect the tunnels and buy their ore openly.")
                    .pay(8, 4).odds(60, Desk, &[], &[People(Folk::Precarious, 9), For(Income, 4, 1200)], &[Now(Administration, -2), Mood(Of::Business, -6)]).mark("poor_licence").then("collapse", 120, 300),
                choose("Clear the site", "Protect the company's concession with police.")
                    .does(&[Mood(Of::Business, 7), Unrest(6), People(Folk::Precarious, -8)]).then("collapse", 120, 300),
                choose("Look away", "Let people earn a living at their own risk.")
                    .does(&[People(Folk::Precarious, 3), Legit(-3)]).then("collapse", 120, 300),
            ]),
        step("collapse", "A Tunnel Collapses", "warning",
            "A tunnel has collapsed after heavy rain, and thirty men are underground. The company has the only drilling equipment in the province. Its manager waits for an official request.",
            &[
                choose("Take command of the rescue", "Order the company to help and go there yourself.")
                    .odds(55, Desk, &[(Did("poor_licence"), 14, "the inspectors have a plan of the tunnels")], &[Legit(9), Now(Approval, 5)], &[Legit(-3), Now(Approval, -2)]),
                choose("Pay the company to do it", "Avoid a dispute about who is responsible.")
                    .pay(0, 5).does(&[Legit(3), Mood(Of::Business, 3)]),
                choose("Send condolences", "Declare the site closed and promise an inquiry.")
                    .does(&[Legit(-6), Unrest(4)]),
            ]),
    ]).again(11),
    // ---- Countries that live from oil -------------------------------------------
    chain("oil_villages", "The Oil Villages", System(ANY), &[Makes(Good::Oil, 3), Under(G::Wealth, 6_000)], &[
        step("spill", "Oil in the River", "drop",
            "A pipeline has leaked into a river that feeds forty villages. The fishing season is lost. Young men have occupied a pumping station and say that the villages see the pipes but never the money.",
            &[
                choose("Promise the villages a share", "Give the producing districts a fixed part of the oil money.")
                    .pay(5, 14).does(&[Legit(6), Unrest(-6), People(Folk::Minorities, 8)]).mark("oil_share").then("night", 180, 380),
                choose("Make the company clean up", "Demand compensation and risk a dispute with investors.")
                    .odds(56, Abroad, &[], &[Legit(7), Mood(Of::Farmers, 6)], &[Mood(Of::Business, -7), For(Income, -4, 700)]).then("night", 180, 380),
                choose("Free the pumping station by force", "Restore production within days.")
                    .does(&[Mood(Of::Security, 5), Unrest(7), People(Folk::Minorities, -9)]).then("night", 180, 380),
            ]),
        step("night", "Oil Sold at Night", "boat",
            "Barges carry stolen oil down the river every night. Local gangs run the trade, and the coast guard's officers own new houses. The oil company estimates that one barrel in twelve disappears.",
            &[
                choose("Replace the coast guard's command", "Remove the officers who profit from the trade.")
                    .pay(15, 0).odds(58, Circle, &[], &[For(Income, 6, 1500), Legit(6)], &[Loyal(-6), Mood(Of::Security, -7)]),
                choose("Offer the gangs an amnesty", "Pay for weapons handed in and for training.")
                    .pay(0, 9).odds(60, Desk, &[(Did("oil_share"), 15, "the villages already receive a share")], &[Unrest(-6), For(Income, 4, 1200)], &[Legit(-4), Unrest(4)]),
                choose("Accept the losses", "Treat the theft as a cost of peace in the region.")
                    .does(&[For(Income, -4, 900), Legit(-4), Unrest(-2)]),
            ]),
    ]).again(8).driven(&[(Dear(Good::Oil, 120), 8), (Over(G::Unrest, 30), 6)]),
    chain("oil_heirs", "Jobs for the Young", System(ANY), &[Makes(Good::Oil, 3), Over(G::Wealth, 6_000), Under(G::Wealth, 25_000)], &[
        step("graduates", "Graduates without Work", "graduation",
            "Half of the population is under twenty, and the state can no longer hire every graduate. Private firms prefer foreign workers, who cost a third as much. Fathers bring their sons' diplomas to the ministries.",
            &[
                choose("Set quotas for citizens", "Require private firms to hire more nationals.")
                    .odds(52, Desk, &[], &[People(Folk::Students, 9), Legit(4)], &[Mood(Of::Business, -8), For(Income, -4, 900)]).mark("oil_quota").then("bill", 300, 600),
                choose("Open technical colleges", "Teach the trades that private firms need.")
                    .pay(5, 16).does(&[Science(60), People(Folk::Students, 6), Mood(Of::Business, 4)]).then("bill", 300, 600),
                choose("Create more state jobs", "Keep families content and enlarge the wage bill.")
                    .pay(0, 14).does(&[People(Folk::StateEmployees, 6), Unrest(-4), Now(Administration, -2)]).then("bill", 300, 600),
                choose("Ask the young to be patient", "Explain that state jobs were never guaranteed.")
                    .does(&[People(Folk::Students, -7), Unrest(4)]).then("bill", 300, 600),
            ]),
        step("bill", "Water, Petrol and Electricity", "coins",
            "Cheap petrol, water and electricity cost the state more than all its schools. The finance ministry proposes to raise the prices step by step. Merchants warn that people regard the low prices as their share of the oil.",
            &[
                choose("Raise prices and pay families cash", "Replace cheap fuel with a payment to every household.")
                    .pay(12, 6).odds(60, Home, &[], &[For(Income, 9, 1800), Legit(5)], &[Unrest(7), Now(Approval, -5)]),
                choose("Raise prices for firms only", "Spare the households and accept slower growth.")
                    .does(&[For(Income, 4, 1200), Mood(Of::Business, -8)]),
                choose("Keep everything cheap", "Avoid protests and pay the bill from the oil money.")
                    .does(&[Now(Approval, 3), Now(Cash, -14)]),
            ]).echo(&[(Did("oil_quota"), "Firms already complain about the quotas for citizens.")]),
    ]).again(9).driven(&[(Cheap(Good::Oil, 85), 10)]),
    // ---- Monarchies -------------------------------------------------------------
    chain("crown_builders", "The Workers' Camps", System(CROWN), &[Over(G::Wealth, 6_000)], &[
        step("camp", "Wages Unpaid since Spring", "people",
            "Foreign building workers have not been paid for five months. They live ten to a room outside the capital, and their employer holds their passports. The employer is a cousin of the ruling family.",
            &[
                choose("Order the employer to pay", "Enforce the law against a member of the family.")
                    .pay(8, 0).odds(62, Circle, &[], &[Legit(7), Now(Prestige, 5)], &[Loyal(-7), Legit(3)]).mark("crown_paid").then("guests", 200, 420),
                choose("Pay the wages from the treasury", "Settle the matter without naming the employer.")
                    .pay(0, 6).does(&[Now(Prestige, 2), Loyal(3)]).then("guests", 200, 420),
                choose("Send the workers home", "End the protest and the reports about it.")
                    .does(&[Now(Prestige, -6), Loyal(3), With("all", -2)]).then("guests", 200, 420),
            ]),
        step("guests", "A Law on Guest Workers", "scroll",
            "The council of ministers has drafted a law that would let guest workers change employers and keep their passports. The merchants say that wages will rise. The labour attachés of six embassies wait in the lobby.",
            &[
                choose("Approve the law", "Give the workers rights that the merchants dislike.")
                    .does(&[Now(Prestige, 7), With("all", 2), Mood(Of::Business, -9), Loyal(-3)]),
                choose("Approve it without inspectors", "Satisfy the embassies and change little.")
                    .odds(50, Luck, &[(Did("crown_paid"), 10, "the last case was settled openly")], &[Now(Prestige, 4)], &[Now(Prestige, -5), Legit(-3)]),
                choose("Return the draft", "Side with the merchants.")
                    .does(&[Mood(Of::Business, 5), Now(Prestige, -4)]),
            ]),
    ]).again(10),
    chain("crown_stipends", "The Family Allowances", System(CROWN), &[Over(G::Course, 1)], &[
        step("list", "Four Thousand Relatives", "crown",
            "The finance ministry pays monthly allowances to four thousand members of the ruling family. The list grows by two hundred names a year. An official asks, very politely, whether there is a limit.",
            &[
                choose("Limit the allowances", "Pay only the closest relatives in future.")
                    .odds(50, Circle, &[], &[For(Income, 6, 1800), Legit(6)], &[Loyal(-10), Heir(-8)]).mark("crown_limit").then("mosque", 200, 420),
                choose("Give them work instead", "Send the younger relatives to embassies and state firms.")
                    .pay(8, 0).does(&[Loyal(5), Now(Administration, -2)]).then("mosque", 200, 420),
                choose("Change nothing", "Keep the peace in the family.")
                    .does(&[Loyal(4), Now(Cash, -6), Legit(-3)]).then("mosque", 200, 420),
            ]),
        step("mosque", "A Leaflet in the Markets", "newspaper",
            "Leaflets in the markets compare the family's allowances with a teacher's pay. The figures are correct. The police have found the printing press, which belongs to a respected bookseller.",
            &[
                choose("Publish the true accounts", "Answer the leaflet with figures of your own.")
                    .odds(58, Home, &[(Did("crown_limit"), 16, "the allowances have already been limited")], &[Legit(9), Mood(Of::Civic, 7)], &[Loyal(-6), Legit(-3)]),
                choose("Invite the bookseller to an audience", "Listen to him and let him go home.")
                    .pay(6, 0).does(&[Legit(5), Loyal(-2)]),
                choose("Close the bookshop", "Show that the family is not a subject for leaflets.")
                    .does(&[Loyal(4), Mood(Of::Civic, -8), Legit(-4)]),
            ]),
    ]).again(12),
    // ---- One-party states ---------------------------------------------------------
    chain("party_land", "The Village Land", System(PARTY), &[Under(G::Wealth, 8_000)], &[
        step("fence", "Fields behind a Fence", "tractor",
            "A county committee has sold the fields of three villages to a developer. The farmers received a tenth of the price. Two hundred of them are walking to the provincial capital with a petition.",
            &[
                choose("Punish the county committee", "Cancel the sale and warn other counties.")
                    .pay(10, 0).does(&[Legit(8), Mood(Of::Farmers, 9), Loyal(-6)]).mark("party_returned").then("petition", 150, 360),
                choose("Raise the compensation", "Keep the project and pay the farmers more.")
                    .pay(0, 7).does(&[Mood(Of::Farmers, 4), Legit(2)]).then("petition", 150, 360),
                choose("Turn the marchers back", "Settle the matter where it began.")
                    .does(&[Loyal(4), Unrest(5), Mood(Of::Farmers, -8)]).then("petition", 150, 360),
            ]),
        step("petition", "The Petition Office", "envelope",
            "The central petition office now receives nine thousand letters a month, most of them about land. Provincial leaders ask that letters be sent back to the province they complain about.",
            &[
                choose("Let the centre answer them", "Hire inspectors and learn what the provinces hide.")
                    .pay(8, 5).does(&[Now(Administration, 3), Legit(5), Loyal(-4)]),
                choose("Give farmers land certificates", "Write their rights down and limit the counties.")
                    .odds(57, Desk, &[(Did("party_returned"), 12, "one county has already been punished")], &[Mood(Of::Farmers, 9), Now(FoodCapacity, 2)], &[Loyal(-6), Now(Administration, -2)]),
                choose("Send the letters back", "Trust the provinces to correct themselves.")
                    .does(&[Loyal(5), Legit(-6)]),
            ]),
    ]).again(9),
    chain("party_factory", "The Model Factory", System(PARTY), &[Over(G::Course, 1)], &[
        step("wages", "The Factory Cannot Pay", "factory",
            "The state factory that every textbook praises has lost money for nine years. Forty thousand people depend on it for work, housing and a hospital. The bank asks whether its next loan is also a gift.",
            &[
                choose("Close the worst workshops", "Pay those who leave and keep the rest open.")
                    .pay(0, 14).does(&[For(Income, 6, 1800), Mood(Of::Labour, -7)]).mark("party_closed").then("hall", 200, 450),
                choose("Let the managers buy it", "Turn officials into owners, in the hope of profit.")
                    .odds(48, Desk, &[], &[For(Income, 8, 1500), Loyal(4)], &[Legit(-8), Mood(Of::Labour, -8)]).then("hall", 200, 450),
                choose("Order the bank to lend", "Protect the factory and hide the loss.")
                    .does(&[Mood(Of::Labour, 5), Now(Cash, -10), Now(Administration, -1)]).then("hall", 200, 450),
            ]),
        step("hall", "A Meeting in the Workers' Hall", "megaphone",
            "Workers have filled the hall and elected speakers of their own, without asking the official union. They want to see the accounts. The local secretary asks for instructions before evening.",
            &[
                choose("Send a minister to answer", "Accept questions in public, from people nobody appointed.")
                    .odds(60, Home, &[], &[Legit(8), Unrest(-4)], &[Loyal(-6), Unrest(4)]),
                choose("Let the official union take over", "Meet some demands and dissolve the meeting.")
                    .pay(0, 5).does(&[Mood(Of::Labour, 3), Loyal(3)]),
                choose("Clear the hall", "Allow no speakers whom the party did not choose.")
                    .does(&[Loyal(5), Unrest(6), Mood(Of::Labour, -9)]),
            ]).echo(&[(Did("party_closed"), "Those who lost their jobs last year are in the hall as well.")]),
    ]).again(11),
    // ---- Faith -------------------------------------------------------------------
    chain("faith_pilgrims", "The Pilgrim Season", System(ANY), &[Under(G::Wealth, 20_000), Faithful(Family::Islam, 60), Not(&["SAU"])], &[
        step("tickets", "Too Few Places for the Pilgrimage", "airplane",
            "This year three times as many citizens want to make the pilgrimage as there are places. Travel agents have sold tickets that do not exist. Elderly people have spent their savings and are waiting at the airport.",
            &[
                choose("Hold a public draw", "Let chance decide in front of everybody.")
                    .does(&[Legit(5), Mood(Of::Faith, 3), Now(Influence, -5)]).mark("faith_draw").then("return", 60, 140),
                choose("Charter more aircraft", "Pay for extra flights and negotiate for places.")
                    .pay(6, 6).does(&[Mood(Of::Faith, 8), Now(Approval, 2)]).then("return", 60, 140),
                choose("Leave it to the travel agents", "Promise an inquiry after the season.")
                    .does(&[Mood(Of::Faith, -7), Legit(-3)]).then("return", 60, 140),
            ]),
        step("return", "The Pilgrims Come Home", "people",
            "The pilgrims have returned, and their families fill the streets. Preachers thank the state or criticise it, depending on the journey. The ministry for religious affairs proposes a permanent fund.",
            &[
                choose("Create a savings fund", "Let families save for the journey over many years.")
                    .pay(3, 4).does(&[Mood(Of::Faith, 7), For(Income, 3, 1800)]),
                choose("Prosecute the dishonest agents", "Return the money to those who were cheated.")
                    .odds(63, Desk, &[(Did("faith_draw"), 8, "the draw exposed the false tickets")], &[Legit(6), People(Folk::Believers, 5)], &[Legit(-3)]),
                choose("Let the preachers thank whom they like", "Keep the state out of the season.")
                    .does(&[Mood(Of::Civic, 3), Mood(Of::Faith, -2)]),
            ]),
    ]).again(8),
    chain("faith_bells", "The Parish School", System(ANY), &[Faithful(Family::Christian, 60), Under(G::Wealth, 12_000), Over(G::Course, 1)], &[
        step("bishop", "The Bishop's Request", "bell",
            "The church asks for the return of schools and hospitals that the state took over two generations ago. Many of them are the best in their towns. Parents' associations are divided.",
            &[
                choose("Return the buildings", "Give the church its property and a voice in education.")
                    .does(&[Mood(Of::Faith, 9), Mood(Of::Civic, -6), Now(Cash, -5)]).mark("faith_returned").then("lesson", 250, 500),
                choose("Pay compensation instead", "Keep the schools public and settle the claim with money.")
                    .pay(0, 12).does(&[Mood(Of::Faith, 4), Legit(3)]).then("lesson", 250, 500),
                choose("Refuse", "Treat the old decision as final.")
                    .does(&[Mood(Of::Faith, -8), Mood(Of::Civic, 4)]).then("lesson", 250, 500),
            ]),
        step("lesson", "One Hour a Week", "book",
            "The next question is one hour of religion in the timetable. Teachers ask who will choose the textbook. A village priest and an atheist biologist debate it on television, and four million people watch.",
            &[
                choose("Make the lesson voluntary", "Let every family decide for itself.")
                    .odds(65, Home, &[], &[Legit(6), Mood(Of::Civic, 3)], &[Mood(Of::Faith, -5), Now(Approval, -2)]),
                choose("Make it compulsory", "Satisfy the church and the older generation.")
                    .does(&[Mood(Of::Faith, 8), Mood(Of::Civic, -7), People(Folk::Students, -5)]),
                choose("Leave the timetable alone", "Postpone the question for another government.")
                    .does(&[Mood(Of::Faith, -4)]),
            ]).echo(&[(Did("faith_returned"), "The returned church schools have already printed a textbook of their own.")]),
    ]).again(14),
    // ---- Countries in between ------------------------------------------------------
    chain("middle_yard", "The Shipyard", System(VOTE), &[Over(G::Wealth, 3_000), Under(G::Wealth, 13_000), Makes(Good::Steel, 1)], &[
        step("order", "The Last Order", "anchor",
            "The country's largest shipyard has one ship left to build. Competitors offer the same work for half the price. The yard once employed eighteen thousand people, and its workers have changed governments before.",
            &[
                choose("Find an investor", "Offer the yard abroad, with a promise to keep half of the jobs.")
                    .pay(8, 0).odds(54, Abroad, &[], &[For(Income, 7, 1800), Mood(Of::Business, 5)], &[Mood(Of::Labour, -8), Legit(-3)]).then("gate", 200, 420),
                choose("Order ships for the navy", "Keep the yard busy at the taxpayers' expense.")
                    .pay(0, 18).does(&[Mood(Of::Labour, 8), Mood(Of::Security, 4)]).mark("middle_orders").then("gate", 200, 420),
                choose("Let the yard go bankrupt", "Accept the loss and save the money.")
                    .does(&[Mood(Of::Labour, -12), Unrest(6), Mood(Of::Business, 3)]).then("gate", 200, 420),
            ]),
        step("gate", "The Town after the Yard", "buildings",
            "The town around the yard is changing. Welders drive taxis or work abroad, and the young have moved to the capital. The mayor has a plan for workshops, a college and flats in the old halls.",
            &[
                choose("Pay for the mayor's plan", "Turn the halls into workshops and offices for new firms.")
                    .pay(5, 11).does(&[Legit(5), People(Folk::Workers, 7), For(Income, 4, 1800)]),
                choose("Offer early pensions", "Help the older workers and lose their skills.")
                    .pay(0, 9).does(&[People(Folk::Pensioners, 6), Mood(Of::Labour, 5), For(Income, -3, 1200)]),
                choose("Wait for private buyers", "Leave the halls to the market.")
                    .odds(42, Luck, &[(Did("middle_orders"), 10, "the yard is still partly at work")], &[For(Income, 4, 1200)], &[People(Folk::Workers, -7)]),
            ]),
    ]).again(12),
    chain("middle_queue", "Two Prices for a Doctor", System(ANY), &[Over(G::Wealth, 1_500), Under(G::Wealth, 13_000), Over(G::Course, 2), No(&Lives(Statute::StatePress))], &[
        step("envelope", "An Envelope for the Surgeon", "envelope",
            "Hospital treatment is free by law. In practice patients give the surgeon an envelope before the operation. A journalist has published the usual prices for every hospital in the capital.",
            &[
                choose("Raise doctors' pay and ban envelopes", "Spend money first and punish afterwards.")
                    .pay(0, 15).does(&[Mood(Of::Professionals, 7), Legit(6)]).mark("middle_pay").then("clinic", 250, 500),
                choose("Arrest some surgeons", "Make an example of the most expensive.")
                    .odds(45, Desk, &[], &[Legit(6), Now(Approval, 3)], &[Mood(Of::Professionals, -9), Legit(-3)]).then("clinic", 250, 500),
                choose("Introduce an official fee", "Set a public price, paid to the hospital and not to the surgeon.")
                    .does(&[For(Income, 4, 1500), Now(Approval, -4), People(Folk::Pensioners, -5)]).then("clinic", 250, 500),
            ]),
        step("clinic", "The Private Clinic", "medic",
            "A private clinic with foreign equipment has opened opposite the largest public hospital. Its waiting room is empty and clean, and its doctors also work across the street. The public hospital has lost its best anaesthetists.",
            &[
                choose("Let public hospitals treat private patients", "Earn money for the wards and accept two waiting lists.")
                    .does(&[For(Income, 4, 1200), Mood(Of::Professionals, 4), Legit(-3)]),
                choose("Make doctors choose one employer", "Keep the public hospital's staff to itself.")
                    .odds(55, Desk, &[(Did("middle_pay"), 16, "public pay has already risen")], &[Legit(6), People(Folk::Pensioners, 5)], &[Mood(Of::Professionals, -7)]),
                choose("Welcome the competition", "Let those who can pay leave the queue.")
                    .does(&[Mood(Of::Business, 4), People(Folk::Precarious, -4)]),
            ]),
    ]).again(13),
    // ---- Rich democracies -----------------------------------------------------------
    chain("rich_rails", "The Late Trains", System(VOTE), &[Over(G::Wealth, 15_000)], &[
        step("signal", "A Signal Fails", "clock",
            "A broken signal has stopped commuter trains for the ninth morning this winter. The track belongs to one company, the trains to another and the timetable to a third. Each has issued a statement about the others.",
            &[
                choose("Put one authority in charge", "End the division of responsibility and buy out contracts.")
                    .pay(12, 14).does(&[Now(Approval, 4), Now(Administration, 2), Mood(Of::Business, -5)]).mark("rich_one").then("line", 300, 600),
                choose("Fine the companies", "Use the contracts as they are written.")
                    .odds(55, Desk, &[], &[Now(Approval, 3), Votes(6)], &[Now(Approval, -3), Mood(Of::Business, -4)]).then("line", 300, 600),
                choose("Ask commuters to be patient", "Explain that repairs will take five years.")
                    .does(&[Now(Approval, -4), Votes(-5)]).then("line", 300, 600),
            ]),
        step("line", "A New Line through the Valley", "compass",
            "Engineers propose a fast line that would halve the journey between the two largest cities. It would cross a quiet valley. Its residents have hired an acoustics expert, a barrister and a brass band.",
            &[
                choose("Build the line", "Accept years of objections for a lasting gain.")
                    .pay(10, 22).odds(60, Desk, &[(Did("rich_one"), 12, "one authority now runs the railways")], &[For(Income, 9, 2500), Now(Prestige, 3)], &[Now(Cash, -15), Now(Approval, -3)]),
                choose("Repair the old line first", "Give commuters punctual trains instead of fast ones.")
                    .pay(0, 9).does(&[Now(Approval, 4), Votes(5)]),
                choose("Hold a public inquiry", "Let experts examine the plan for two years.")
                    .does(&[Mood(Of::Civic, 4), Mood(Of::Business, -3)]),
            ]),
    ]).again(11),
    chain("rich_ward", "The Waiting List", System(VOTE), &[Over(G::Wealth, 15_000), Over(G::Course, 1)], &[
        step("bed", "Fourteen Months for a New Hip", "medic",
            "A retired teacher has published a diary of her fourteen months on a hospital waiting list. Thousands of people have written to say that theirs was longer. The opposition reads from it in parliament.",
            &[
                choose("Hire nurses from abroad", "Shorten the lists quickly and start another debate.")
                    .pay(0, 12).does(&[Now(Approval, 4), People(Folk::Pensioners, 7), People(Folk::Workers, -3)]).mark("rich_nurses").then("home", 250, 500),
                choose("Pay private hospitals to help", "Buy treatment there for patients who have waited longest.")
                    .pay(0, 9).does(&[Now(Approval, 3), Mood(Of::Labour, -6)]).then("home", 250, 500),
                choose("Publish the lists of every hospital", "Show patients and managers which hospitals are slow.")
                    .odds(52, Desk, &[], &[Now(Administration, 2), Legit(4)], &[Mood(Of::Professionals, -6), Now(Approval, -3)]).then("home", 250, 500),
            ]),
        step("home", "The Cost of Care for the Elderly", "heart",
            "One bed in six is occupied by a patient who is well enough to leave but has nobody at home. Families, councils and hospitals each say that another should pay. The number will double in twenty years.",
            &[
                choose("Create an insurance for care", "Collect a small contribution from everyone at work.")
                    .pay(12, 0).odds(57, Home, &[], &[People(Folk::Pensioners, 9), Legit(6)], &[Now(Approval, -5), Votes(-6)]),
                choose("Pay relatives who stay at home", "Support families and accept that some will leave work.")
                    .pay(0, 10).does(&[Now(Approval, 3), For(Income, -3, 1200)]),
                choose("Leave it to the councils", "Keep the present rules and leave each council to pay for care.")
                    .does(&[Legit(-3), Now(Approval, -2)]),
            ]).echo(&[(Did("rich_nurses"), "Many of the nurses who came from abroad now work in private care.")]),
    ]).again(12),
    // ---- Small and large -------------------------------------------------------------
    chain("small_airline", "The National Airline", System(ANY), &[Under(G::People, 12), Over(G::Wealth, 1_000)], &[
        step("wings", "An Offer for the Airline", "airplane",
            "The national airline loses money every year, and part of its small fleet is waiting for repairs. A large foreign airline offers to buy it and close the least profitable routes.",
            &[
                choose("Sell with conditions", "Keep the name and a guaranteed number of flights.")
                    .odds(55, Abroad, &[], &[For(Income, 6, 1500), Mood(Of::Business, 6)], &[Now(Approval, -4), Now(Prestige, -3)]).then("fog", 200, 450),
                choose("Keep it and buy new aircraft", "Replace the oldest aircraft and keep every route.")
                    .pay(0, 16).does(&[Now(Prestige, 4), Now(Approval, 3)]).mark("small_own").then("fog", 200, 450),
                choose("Let it shrink", "Accept fewer flights and smaller losses.")
                    .does(&[Now(Approval, -3), For(Income, 2, 900)]).then("fog", 200, 450),
            ]),
        step("fog", "The Neighbour's Television", "newspaper",
            "Most citizens watch the television of a larger neighbour, because it is better. Young people know its politicians by name. The culture ministry asks for a budget and the finance ministry asks why.",
            &[
                choose("Pay for a channel of our own", "Support local films, news and children's programmes.")
                    .pay(4, 6).does(&[Legit(5), Mood(Of::Civic, 5)]),
                choose("Make programmes together", "Share costs with the neighbour and exchange broadcasts.")
                    .odds(62, Abroad, &[(Did("small_own"), 8, "pride in the national airline")], &[With("all", 1), Now(Prestige, 4)], &[Legit(-3)]),
                choose("Let people watch what they like", "Save the money.")
                    .does(&[Legit(-1)]),
            ]),
    ]).again(12),
    chain("large_city", "The City without a Plan", System(ANY), &[Over(G::People, 60), Under(G::Wealth, 9_000), Under(G::Towns, 70), Over(G::Course, 1)], &[
        step("arrivals", "A Thousand Arrivals a Day", "buildings",
            "A thousand people arrive in the largest city every day. They build houses from sheet metal along the railway line, on land that belongs to the state. A judge has ordered that the settlement be cleared.",
            &[
                choose("Give them title deeds", "Turn the settlement into a district with streets and taxes.")
                    .pay(8, 5).does(&[People(Folk::Precarious, 10), Legit(4), Mood(Of::Business, -4)]).mark("large_deeds").then("water", 200, 420),
                choose("Clear it and offer new flats", "Move the families to the edge of the city.")
                    .pay(0, 15).odds(50, Desk, &[], &[Now(Approval, 3), Mood(Of::Labour, 4)], &[Unrest(6), People(Folk::Precarious, -7)]).then("water", 200, 420),
                choose("Do nothing", "Leave the settlement in place and the judge's order unenforced.")
                    .does(&[Legit(-3), Now(Administration, -1)]).then("water", 200, 420),
            ]),
        step("water", "Water by the Bucket", "waves",
            "Families in the new districts buy water by the bucket and pay ten times the price of the old quarters. Lorry owners who sell it have become powerful. The waterworks could lay pipes within a year.",
            &[
                choose("Lay the pipes", "End the trade in water, against the will of its owners.")
                    .pay(6, 12).does(&[Legit(6), People(Folk::Precarious, 8), Unrest(-3)]),
                choose("License the lorry owners", "Fix a maximum price and inspect the tanks.")
                    .odds(50, Desk, &[(Did("large_deeds"), 12, "the districts now have addresses")], &[Now(Approval, 3), Now(Administration, 1)], &[Legit(-4), People(Folk::Precarious, -4)]),
                choose("Drill public wells", "Give families clean water nearby while the pipes wait.")
                    .does(&[Now(Approval, 1), Now(Cash, -4)]),
            ]),
    ]).again(10),
];
